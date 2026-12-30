//! slot_modded: gen1recomp_slot_modded in one press, from a cart on the Ports
//! shelf. "Get gen1recomp" before it is on the card, "gen1recomp Tools"
//! after: its page installs it, updates it, adds or removes its QoL mods and
//! opens its GAMES page.
//!
//! What to get is in `install.json`, an asset of gen1recomp_slot_modded's
//! latest release: each step a zip from its own official release page,
//! pinned by its SHA-256, and unzipped over `Games/PORTS`, or a file to
//! delete. Nothing of it is hosted here. A new pack, SuperVoxel69 or QoL mod
//! is a new `install.json`, not a new slot.
//!
//! Every zip is downloaded and checked first, then all of them are unpacked
//! into `Games/PORTS/.slot_install/staged`, and only once that is whole on
//! the card does it move in over what is there, files replaced and others
//! kept: saves, settings and imported games stay. A card pulled meanwhile
//! finishes the move as slot starts again.

use std::io::{Read as _, Write as _};
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicU64, AtomicU8, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use super::{check_download, download, hex, open_from, parse_checksum, ports_dir, write_out};

/// Where the newest `install.json` is.
pub const RECIPE_URL: &str =
    "https://github.com/marghost/gen1recomp_slot_modded/releases/latest/download/install.json";
/// Reads `install.json` from somewhere else, a URL or a file: for tests and
/// for trying a new one before its release.
pub const RECIPE_VAR: &str = "SLOT_INSTALL_RECIPE";
/// A folder of zips: a step whose zip, by the name at the end of its URL,
/// is in it is taken from there instead of downloaded. Still checked.
pub const FILES_VAR: &str = "SLOT_INSTALL_FILES";
/// The `install.json` format this slot reads.
pub const FORMAT: u64 = 1;

/// gen1recomp's script and folder in `Games/PORTS`.
pub const SCRIPT: &str = "Gen1recomp.sh";
pub const DIR: &str = "gen1recomp";
/// What is on the card, in gen1recomp's folder: `{pack, official, qol}`.
pub const RECORD: &str = ".slot_install.json";
/// The QoL Toggles mod, whose folder tells a hand-made install has QoL mods.
const QOL_SIGN: &str = "gen1recomp/lovegame/mods/qol_toggles";
/// What a hand-made install has once the official files are on it.
const OFFICIAL_SIGN: &str = "gen1recomp/bin/love.aarch64";

/// The cart's stem before gen1recomp is on the card, and after.
pub const GET: &str = "Get gen1recomp";
pub const TOOLS: &str = "gen1recomp Tools";
/// The cart's script, under either name: slot opens its page instead.
pub const CART: &[u8] = include_bytes!("../../assets/gen1recomp-tools.sh");
/// Its labels: our own art, drawn by gen1recomp_slot_modded's
/// `make_port_boxart.py` (GPL-3.0-or-later).
pub const GET_LABEL: &[u8] = include_bytes!("../../assets/Get gen1recomp.png");
pub const TOOLS_LABEL: &[u8] = include_bytes!("../../assets/gen1recomp Tools.png");
/// Set once the cart is first put on the shelf, so a deleted one stays deleted.
pub const STOCKED: &str = "Config/ports_gen1recomp_stocked";
/// What the pages say whose work gen1recomp is, until `install.json` says
/// it (licence term 1).
pub const CREDIT: &str = "Based on the Pokemon Gen 1 Recompilation Project by BOIS CLUB GAMES, LLC (https://github.com/bryanthaboi/gen1recomp)";

/// slot's own folder in `Games/PORTS`, hidden from the shelf.
const WORK: &str = ".slot_install";
/// Only these may be set for gen1recomp from `install.json`.
const ENV_PREFIX: &str = "POKEPORT_";
const RECIPE_MAX: u64 = 64 * 1024;
const ENTRY_MAX: u64 = 64 * 1024 * 1024;
const UNPACKED_MAX: u64 = 1024 * 1024 * 1024;
const CHECK_TIMEOUT: Duration = Duration::from_secs(20);

pub fn is_tool(path: &Path) -> bool {
    let Some(name) = path.file_name().map(|n| n.to_string_lossy().to_lowercase()) else {
        return false;
    };
    [GET, TOOLS]
        .iter()
        .any(|stem| name == format!("{}.sh", stem.to_lowercase()))
}

/// Whether gen1recomp is on the card: its script is.
pub fn installed(root: &Path) -> bool {
    ports_dir(root).join(SCRIPT).is_file()
}

/// Whether `script` plays gen1recomp: its `port.json` is in gen1recomp's folder.
pub fn is_gen1recomp_port(script: &Path) -> bool {
    super::port_info(script).is_some_and(|(dir, _)| dir.file_name().is_some_and(|n| n == DIR))
}

/// What `install.json` asks for, checked.
#[derive(Clone, Debug, PartialEq)]
pub struct Recipe {
    pub pack: String,
    pub official: String,
    pub credit: String,
    pub steps: Vec<Step>,
    /// For gen1recomp, started right after an install and from GAMES.
    pub env: Vec<(String, String)>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Step {
    pub name: String,
    pub what: What,
    /// `when: "official"`: only on a first install, or for a new official version.
    pub official: bool,
    /// `group: "qol"`: only with QoL mods on.
    pub qol: bool,
    /// What it brings, in a short line, when `install.json` says.
    pub about: Option<String>,
    /// How big its zip is, in bytes, when `install.json` says.
    pub size: Option<u64>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum What {
    /// Download, check, unzip over `Games/PORTS/<into>`.
    Download {
        url: String,
        sha256: [u8; 32],
        into: PathBuf,
    },
    /// Remove `Games/PORTS/<path>` if it is there.
    Delete(PathBuf),
}

/// Why an `install.json` is not taken.
#[derive(Clone, Debug, PartialEq)]
pub enum Refused {
    /// A format this slot does not know: a newer slot_modded reads it.
    Newer,
    Bad(String),
}

/// Reads an `install.json`, refusing anything outside `Games/PORTS`, any
/// URL but HTTPS and any SHA-256 that is not one.
pub fn parse_recipe(bytes: &[u8]) -> Result<Recipe, Refused> {
    let bad = |why: &str| Refused::Bad(why.to_string());
    let json: serde_json::Value =
        serde_json::from_slice(bytes).map_err(|e| Refused::Bad(format!("not JSON: {e}")))?;
    if json["format"].as_u64() != Some(FORMAT) {
        return Err(Refused::Newer);
    }
    let text = |v: &serde_json::Value, what: &str| -> Result<String, Refused> {
        v.as_str()
            .map(str::to_string)
            .ok_or_else(|| Refused::Bad(format!("no {what}")))
    };
    let pack = text(&json["pack"], "pack")?;
    let official = text(&json["official"], "official")?;
    if json["port"]["script"].as_str() != Some(SCRIPT) || json["port"]["dir"].as_str() != Some(DIR)
    {
        return Err(Refused::Newer);
    }
    let credit = text(&json["credit"], "credit")?;
    let mut steps = Vec::new();
    for (i, step) in json["steps"]
        .as_array()
        .ok_or_else(|| bad("no steps"))?
        .iter()
        .enumerate()
    {
        let name = text(&step["name"], &format!("name in step {}", i + 1))?;
        let official = match step["when"].as_str() {
            None if step["when"].is_null() => false,
            Some("official") => true,
            _ => return Err(Refused::Newer),
        };
        let qol = match step["group"].as_str() {
            None if step["group"].is_null() => false,
            Some("qol") => true,
            _ => return Err(Refused::Newer),
        };
        let what = match (step["url"].as_str(), step["delete"].as_str()) {
            (Some(url), None) => {
                if !url.starts_with("https://") {
                    return Err(Refused::Bad(format!("{name}: not HTTPS")));
                }
                let sha256 = step["sha256"]
                    .as_str()
                    .filter(|s| s.len() == 64)
                    .and_then(parse_checksum)
                    .ok_or_else(|| Refused::Bad(format!("{name}: no SHA-256")))?;
                let into = step["into"]
                    .as_str()
                    .and_then(|p| inside(p, true))
                    .ok_or_else(|| Refused::Bad(format!("{name}: not inside Games/PORTS")))?;
                // Turning QoL mods off deletes this folder: never Games/PORTS itself.
                if qol && into.as_os_str().is_empty() {
                    return Err(Refused::Bad(format!("{name}: a QoL mod needs a folder")));
                }
                What::Download {
                    url: url.to_string(),
                    sha256,
                    into,
                }
            }
            (None, Some(path)) => What::Delete(
                inside(path, false)
                    .ok_or_else(|| Refused::Bad(format!("{name}: not inside Games/PORTS")))?,
            ),
            _ => return Err(Refused::Newer),
        };
        steps.push(Step {
            name,
            what,
            official,
            qol,
            about: step["about"].as_str().map(str::to_string),
            size: step["size"].as_u64(),
        });
    }
    let mut env = Vec::new();
    if let Some(vars) = json["after"]["env"].as_object() {
        for (key, value) in vars {
            let plain = key
                .bytes()
                .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_');
            if !key.starts_with(ENV_PREFIX) || !plain {
                return Err(Refused::Bad(format!("{key}: not a gen1recomp setting")));
            }
            env.push((key.clone(), text(value, key)?));
        }
    }
    Ok(Recipe {
        pack,
        official,
        credit,
        steps,
        env,
    })
}

/// `path` under `Games/PORTS`, written with `/`: no absolute path, no `..`,
/// no backslash. `""` is `Games/PORTS` itself, when `empty` allows it.
fn inside(path: &str, empty: bool) -> Option<PathBuf> {
    if path.is_empty() {
        return empty.then(PathBuf::new);
    }
    if path.contains('\\') || path.contains(':') {
        return None;
    }
    let mut out = PathBuf::new();
    for part in path.split('/') {
        match part {
            "" | "." | ".." => return None,
            part => out.push(part),
        }
    }
    Some(out)
}

/// What is on the card, as the last install or update left it.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Record {
    /// The pack version, `""` when not known (a hand-made install).
    pub pack: String,
    /// The official version, `""` when not known.
    pub official: String,
    pub qol: bool,
}

fn record_path(root: &Path) -> PathBuf {
    ports_dir(root).join(DIR).join(RECORD)
}

pub fn read_record(root: &Path) -> Option<Record> {
    let json: serde_json::Value =
        serde_json::from_slice(&std::fs::read(record_path(root)).ok()?).ok()?;
    Some(Record {
        pack: json["pack"].as_str().unwrap_or_default().to_string(),
        official: json["official"].as_str().unwrap_or_default().to_string(),
        qol: json["qol"].as_bool().unwrap_or(false),
    })
}

fn record_json(record: &Record) -> String {
    serde_json::json!({
        "pack": record.pack,
        "official": record.official,
        "qol": record.qol,
    })
    .to_string()
}

/// What is on the card now: the record, or for a hand-made install what its
/// files tell.
pub fn on_card(root: &Path) -> Record {
    read_record(root).unwrap_or_else(|| Record {
        qol: ports_dir(root).join(QOL_SIGN).is_dir(),
        ..Record::default()
    })
}

/// A step's name without its version and author: "QoL Toggles 1.31.1 (by
/// ShaneMcGovernIE)" is "QoL Toggles".
pub fn short_name(name: &str) -> &str {
    let name = name.split(" (").next().unwrap_or(name).trim();
    match name.rsplit_once(' ') {
        Some((head, version)) if version.starts_with(|c: char| c.is_ascii_digit()) => head,
        _ => name,
    }
}

/// Whose a step is, from its name: "QoL Toggles 1.31.1 (by
/// ShaneMcGovernIE)" is ShaneMcGovernIE's.
pub fn author(name: &str) -> Option<&str> {
    let (_, rest) = name.split_once("(by ")?;
    Some(rest.split(')').next()?.trim()).filter(|a| !a.is_empty())
}

/// The QoL mods `recipe` gets.
pub fn qol_mods(recipe: &Recipe) -> Vec<&Step> {
    recipe
        .steps
        .iter()
        .filter(|s| s.qol && matches!(s.what, What::Download { .. }))
        .collect()
}

/// How much an install downloads, QoL mods with it when `qol`: `None` when
/// `install.json` does not give every zip's size.
pub fn install_size(recipe: &Recipe, qol: bool) -> Option<u64> {
    recipe
        .steps
        .iter()
        .filter(|s| matches!(s.what, What::Download { .. }) && (!s.qol || qol))
        .map(|s| s.size)
        .sum()
}

/// Whether `recipe` is newer than what is on the card.
pub fn update_for(recipe: &Recipe, had: &Record) -> bool {
    recipe.pack != had.pack
}

/// What the page asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Job {
    /// gen1recomp is not on the card: everything, QoL mods if asked.
    Install { qol: bool },
    /// The pack, and the official files if they changed, over what is there.
    Update,
    /// QoL mods on (downloaded) or off (their folders deleted).
    Qol(bool),
}

/// The steps `job` runs of `recipe`, in order, with `had` on the card and
/// `official_there` when a hand-made install already holds the official files.
pub fn chosen<'a>(
    recipe: &'a Recipe,
    job: Job,
    had: &Record,
    official_there: bool,
) -> Vec<&'a Step> {
    let official = match had.official.is_empty() {
        false => had.official != recipe.official,
        true => !official_there,
    };
    recipe
        .steps
        .iter()
        .filter(|s| match job {
            Job::Install { qol } => !s.qol || qol,
            Job::Update => (!s.official || official) && (!s.qol || had.qol),
            Job::Qol(on) => on && s.qol,
        })
        .collect()
}

/// What the record says once `job` is done.
fn after(recipe: &Recipe, job: Job, had: &Record) -> Record {
    match job {
        Job::Install { qol } => Record {
            pack: recipe.pack.clone(),
            official: recipe.official.clone(),
            qol,
        },
        Job::Update => Record {
            pack: recipe.pack.clone(),
            official: recipe.official.clone(),
            qol: had.qol,
        },
        Job::Qol(qol) => Record { qol, ..had.clone() },
    }
}

/// How far a job is, as its thread says it.
#[derive(Default)]
pub struct Progress {
    stage: AtomicU8,
    step: AtomicUsize,
    steps: AtomicUsize,
    name: Mutex<String>,
    got: AtomicU64,
    size: AtomicU64,
    unpacked: AtomicUsize,
    entries: AtomicUsize,
}

/// A job's progress as the page shows it.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Seen {
    pub stage: Stage,
    /// The step downloading, from 1, of how many.
    pub step: usize,
    pub steps: usize,
    pub name: String,
    /// How far the stage is, 0 to 1.
    pub done: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Stage {
    #[default]
    Starting,
    Downloading,
    Installing,
}

impl Progress {
    fn stage(&self, stage: Stage) {
        self.stage.store(stage as u8, Ordering::Relaxed);
    }

    fn step(&self, step: usize, steps: usize, name: &str) {
        self.step.store(step, Ordering::Relaxed);
        self.steps.store(steps, Ordering::Relaxed);
        self.got.store(0, Ordering::Relaxed);
        self.size.store(0, Ordering::Relaxed);
        if let Ok(mut n) = self.name.lock() {
            *n = name.to_string();
        }
    }

    pub fn seen(&self) -> Seen {
        let stage = match self.stage.load(Ordering::Relaxed) {
            1 => Stage::Downloading,
            2 => Stage::Installing,
            _ => Stage::Starting,
        };
        let done = match stage {
            Stage::Starting => 0.0,
            Stage::Downloading => {
                let size = self.size.load(Ordering::Relaxed) as f32;
                match size > 0.0 {
                    true => (self.got.load(Ordering::Relaxed) as f32 / size).min(1.0),
                    false => 0.0,
                }
            }
            Stage::Installing => {
                let of = self.entries.load(Ordering::Relaxed).max(1) as f32;
                (self.unpacked.load(Ordering::Relaxed) as f32 / of).min(1.0)
            }
        };
        Seen {
            stage,
            step: self.step.load(Ordering::Relaxed),
            steps: self.steps.load(Ordering::Relaxed),
            name: self.name.lock().map(|n| n.clone()).unwrap_or_default(),
            done,
        }
    }
}

fn work_dir(root: &Path) -> PathBuf {
    ports_dir(root).join(WORK)
}

fn staged_dir(root: &Path) -> PathBuf {
    work_dir(root).join("staged")
}

fn downloads_dir(root: &Path) -> PathBuf {
    work_dir(root).join("downloads")
}

/// Written once everything is staged and on the card: what to delete after
/// the move, and the record to write.
fn ready_path(root: &Path) -> PathBuf {
    work_dir(root).join("staged.json")
}

/// Runs `job` of `recipe` on the card at `root`: downloads (or takes from
/// `files`) every zip it needs, checks them all, and only then puts them in.
pub fn run(
    root: &Path,
    recipe: &Recipe,
    job: Job,
    files: Option<&Path>,
    progress: &Progress,
) -> Result<(), String> {
    finish(root)?;
    let had = on_card(root);
    let official_there = ports_dir(root).join(OFFICIAL_SIGN).is_file();
    let record = after(recipe, job, &had);
    if job == Job::Qol(false) {
        for step in recipe.steps.iter().filter(|s| s.qol) {
            if let What::Download { into, .. } = &step.what {
                let dir = ports_dir(root).join(into);
                if dir.exists() {
                    std::fs::remove_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
                }
            }
        }
        return write_record(root, &record);
    }
    let steps = chosen(recipe, job, &had, official_there);
    let zips = fetch_all(root, &steps, files, progress)?;
    progress.stage(Stage::Installing);
    stage(root, &steps, &zips, &record, progress)?;
    finish(root)?;
    let _ = std::fs::remove_dir_all(work_dir(root));
    Ok(())
}

/// Downloads every zip of `steps` into slot's folder, named by its SHA-256,
/// and checks each: a download cut off goes on from where it was next time.
fn fetch_all(
    root: &Path,
    steps: &[&Step],
    files: Option<&Path>,
    progress: &Progress,
) -> Result<Vec<PathBuf>, String> {
    let downloads = downloads_dir(root);
    std::fs::create_dir_all(&downloads).map_err(|e| format!("{}: {e}", downloads.display()))?;
    let wanted: Vec<(&Step, &str, [u8; 32])> = steps
        .iter()
        .filter_map(|s| match &s.what {
            What::Download { url, sha256, .. } => Some((*s, url.as_str(), *sha256)),
            What::Delete(_) => None,
        })
        .collect();
    let zips: Vec<PathBuf> = wanted
        .iter()
        .map(|(_, _, sum)| downloads.join(format!("{}.zip", hex(sum))))
        .collect();
    // Others are of an older install.json: no use going on with them.
    if let Ok(entries) = std::fs::read_dir(&downloads) {
        for path in entries.filter_map(|e| e.ok().map(|e| e.path())) {
            if !zips.contains(&path) {
                let _ = std::fs::remove_file(&path);
            }
        }
    }
    progress.stage(Stage::Downloading);
    let mut agent = None;
    for (i, ((step, url, sum), zip)) in wanted.iter().zip(&zips).enumerate() {
        progress.step(i + 1, wanted.len(), &step.name);
        if zip.is_file() && check_download(zip, sum).is_ok() {
            continue;
        }
        let local = files
            .zip(url.rsplit('/').next())
            .map(|(dir, name)| dir.join(name))
            .filter(|p| p.is_file());
        if let Some(local) = local {
            eprintln!("slot: gen1recomp: {} from {}", step.name, local.display());
            std::fs::copy(&local, zip).map_err(|e| format!("{}: {e}", local.display()))?;
        } else {
            let agent = match &mut agent {
                Some(agent) => agent,
                None => agent.insert(online()?),
            };
            eprintln!("slot: gen1recomp: getting {} from {url}", step.name);
            let mut report = |got: u64, size: Option<u64>| {
                progress.got.store(got, Ordering::Relaxed);
                progress.size.store(size.unwrap_or(0), Ordering::Relaxed);
            };
            download(
                zip,
                &mut |from| open_from(agent, url, from),
                &mut report,
                super::STALL,
                super::DOWNLOAD_CAP,
            )
            .map_err(|e| format!("{}: {e}", step.name))?;
        }
        check_download(zip, sum).map_err(|e| format!("{}: {e}", step.name))?;
    }
    Ok(zips)
}

/// An agent for GitHub, once the clock can check HTTPS and the network is up.
fn online() -> Result<ureq::Agent, String> {
    use crate::update;
    if update::clock_is_wrong(update::now_unix()) {
        return Err("the clock is wrong".into());
    }
    update::wait_online().map_err(|e| format!("offline: {e:?}"))?;
    // Each request of a download stops after `STALL`, and the next goes on.
    Ok(update::agent(super::STALL))
}

/// Unpacks the zips of `steps` in order into the staging folder, as they
/// would go over `Games/PORTS`, then marks it ready, with what to delete.
fn stage(
    root: &Path,
    steps: &[&Step],
    zips: &[PathBuf],
    record: &Record,
    progress: &Progress,
) -> Result<(), String> {
    let staged = staged_dir(root);
    if staged.exists() {
        std::fs::remove_dir_all(&staged).map_err(|e| format!("{}: {e}", staged.display()))?;
    }
    std::fs::create_dir_all(&staged).map_err(|e| format!("{}: {e}", staged.display()))?;
    let mut archives = Vec::new();
    for zip in zips {
        let file = std::fs::File::open(zip).map_err(|e| format!("{}: {e}", zip.display()))?;
        let archive = zip::ZipArchive::new(std::io::BufReader::new(file))
            .map_err(|e| format!("{}: not a zip: {e}", zip.display()))?;
        archives.push(archive);
    }
    let entries = archives.iter().map(|a| a.len()).sum();
    progress.entries.store(entries, Ordering::Relaxed);
    let mut archives = archives.into_iter();
    let mut deletes = Vec::new();
    let mut total = 0u64;
    let mut unpacked = 0usize;
    for step in steps {
        match &step.what {
            What::Download { into, .. } => {
                let Some(mut archive) = archives.next() else {
                    return Err("a zip went missing".into());
                };
                unpack(
                    &mut archive,
                    into,
                    &staged,
                    &mut total,
                    &mut deletes,
                    &mut || {
                        unpacked += 1;
                        progress.unpacked.store(unpacked, Ordering::Relaxed);
                    },
                )
                .map_err(|e| format!("{}: {e}", step.name))?;
            }
            What::Delete(path) => {
                let _ = std::fs::remove_file(staged.join(path));
                deletes.push(path.clone());
            }
        }
    }
    write_out(&staged);
    let ready = serde_json::json!({
        "delete": deletes.iter().map(|d| d.to_string_lossy()).collect::<Vec<_>>(),
        "record": serde_json::from_str::<serde_json::Value>(&record_json(record)).unwrap_or_default(),
    });
    slot_store::atomic_write(&ready_path(root), ready.to_string().as_bytes())
        .map_err(|e| format!("{}: {e}", ready_path(root).display()))?;
    write_out(&work_dir(root));
    Ok(())
}

/// Unzips `archive` into `staged/<into>`, refusing any entry that would land
/// outside it. A file a later zip brings is no longer one to delete.
fn unpack<R: std::io::Read + std::io::Seek>(
    archive: &mut zip::ZipArchive<R>,
    into: &Path,
    staged: &Path,
    total: &mut u64,
    deletes: &mut Vec<PathBuf>,
    tick: &mut dyn FnMut(),
) -> Result<usize, String> {
    let mut files = 0;
    for i in 0..archive.len() {
        tick();
        let mut entry = archive.by_index(i).map_err(|e| format!("entry {i}: {e}"))?;
        let raw = entry.name().to_string();
        let name = entry
            .enclosed_name()
            .filter(|n| {
                !raw.contains('\\') && n.components().all(|c| matches!(c, Component::Normal(_)))
            })
            .ok_or_else(|| format!("{raw}: not a plain path"))?;
        let rel = into.join(&name);
        let out = staged.join(&rel);
        let io = |e: std::io::Error| format!("{}: {e}", out.display());
        if entry.is_dir() {
            std::fs::create_dir_all(&out).map_err(io)?;
            continue;
        }
        if entry.size() > ENTRY_MAX {
            return Err(format!("{raw}: {} bytes is too big", entry.size()));
        }
        if let Some(parent) = out.parent() {
            std::fs::create_dir_all(parent).map_err(io)?;
        }
        let mut file = std::fs::File::create(&out).map_err(io)?;
        let wrote = std::io::copy(&mut (&mut entry).take(ENTRY_MAX + 1), &mut file).map_err(io)?;
        file.flush().map_err(io)?;
        *total += wrote;
        if wrote > ENTRY_MAX || *total > UNPACKED_MAX {
            return Err(format!("{raw}: unpacks to too much"));
        }
        #[cfg(unix)]
        if entry.unix_mode().is_some_and(|m| m & 0o111 != 0) {
            use std::os::unix::fs::PermissionsExt as _;
            let _ = std::fs::set_permissions(&out, std::fs::Permissions::from_mode(0o755));
        }
        deletes.retain(|d| *d != rel);
        files += 1;
    }
    Ok(files)
}

/// Moves a staged install in over `Games/PORTS`, deletes what it said to,
/// and writes its record. Run before each job and as slot starts: one cut
/// off halfway is finished, one cut off before it was ready is thrown away
/// (its downloads stay, to go on with).
pub fn finish(root: &Path) -> Result<(), String> {
    let staged = staged_dir(root);
    let ready = std::fs::read(ready_path(root))
        .ok()
        .and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok());
    let Some(ready) = ready else {
        if staged.exists() {
            eprintln!("slot: gen1recomp: removing an install cut off before it was ready");
            let _ = std::fs::remove_dir_all(&staged);
        }
        return Ok(());
    };
    let ports = ports_dir(root);
    if staged.exists() {
        merge(&staged, &ports)?;
    }
    for path in ready["delete"].as_array().into_iter().flatten() {
        if let Some(path) = path.as_str().and_then(|p| inside(p, false)) {
            let _ = std::fs::remove_file(ports.join(path));
        }
    }
    let record = &ready["record"];
    let record = Record {
        pack: record["pack"].as_str().unwrap_or_default().to_string(),
        official: record["official"].as_str().unwrap_or_default().to_string(),
        qol: record["qol"].as_bool().unwrap_or(false),
    };
    write_record(root, &record)?;
    let _ = std::fs::remove_dir_all(&staged);
    let _ = std::fs::remove_file(ready_path(root));
    eprintln!("slot: gen1recomp: {} is in", record.pack);
    Ok(())
}

/// Moves every file under `from` to the same place under `to`, over what is
/// there, keeping what is not.
fn merge(from: &Path, to: &Path) -> Result<(), String> {
    std::fs::create_dir_all(to).map_err(|e| format!("{}: {e}", to.display()))?;
    let entries = std::fs::read_dir(from).map_err(|e| format!("{}: {e}", from.display()))?;
    for entry in entries.filter_map(Result::ok) {
        let (src, dst) = (entry.path(), to.join(entry.file_name()));
        let io = |e: std::io::Error| format!("{}: {e}", dst.display());
        if entry.file_type().map_err(io)?.is_dir() {
            if dst.exists() && !dst.is_dir() {
                std::fs::remove_file(&dst).map_err(io)?;
            }
            merge(&src, &dst)?;
        } else {
            if dst.is_dir() {
                return Err(format!("{}: a folder where a file goes", dst.display()));
            }
            std::fs::rename(&src, &dst).map_err(io)?;
        }
    }
    write_out(to);
    Ok(())
}

fn write_record(root: &Path, record: &Record) -> Result<(), String> {
    let path = record_path(root);
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    slot_store::atomic_write(&path, record_json(record).as_bytes())
        .map_err(|e| format!("{}: {e}", path.display()))
}

/// Run as slot starts: finishes an install cut off as it moved in, and puts
/// the cart on the Ports shelf once, named for what is on the card: "Get
/// gen1recomp" before gen1recomp is there, "gen1recomp Tools" after. Run
/// again after an install, to rename it.
pub fn stock(root: &Path) {
    if let Err(e) = finish(root) {
        eprintln!("slot: gen1recomp: {e}");
    }
    let (want, other) = match installed(root) {
        true => (TOOLS, GET),
        false => (GET, TOOLS),
    };
    let ports = ports_dir(root);
    let labels = super::labels_dir(root);
    let (want_sh, other_sh) = (
        ports.join(format!("{want}.sh")),
        ports.join(format!("{other}.sh")),
    );
    let (want_png, other_png) = (
        labels.join(format!("{want}.png")),
        labels.join(format!("{other}.png")),
    );
    let built_in = |stem: &str| match stem == GET {
        true => GET_LABEL,
        false => TOOLS_LABEL,
    };
    if other_sh.is_file() && !want_sh.exists() {
        match std::fs::rename(&other_sh, &want_sh) {
            Ok(()) => eprintln!("slot: gen1recomp: the cart is {want} now"),
            Err(e) => eprintln!("slot: gen1recomp: {}: {e}", other_sh.display()),
        }
        // A label of the owner's own goes along; ours is drawn again.
        match std::fs::read(&other_png) {
            Ok(png) if png == built_in(other) => {
                let _ = std::fs::remove_file(&other_png);
            }
            Ok(_) if !want_png.exists() => {
                let _ = std::fs::rename(&other_png, &want_png);
            }
            _ => {}
        }
    }
    let stocked = root.join(STOCKED);
    if !stocked.exists() {
        let _ = std::fs::create_dir_all(&ports);
        match want_sh.exists() || slot_store::atomic_write(&want_sh, CART).is_ok() {
            true => {
                let _ = std::fs::create_dir_all(root.join("Config"));
                let _ = std::fs::write(&stocked, b"");
            }
            false => eprintln!("slot: gen1recomp: could not write {}", want_sh.display()),
        }
    }
    if want_sh.exists() && !want_png.exists() {
        let _ = std::fs::create_dir_all(&labels);
        if let Err(e) = slot_store::atomic_write(&want_png, built_in(want)) {
            eprintln!("slot: gen1recomp: {}: {e}", want_png.display());
        }
    }
}

/// Getting `install.json`, on a thread of its own, as a page opens.
pub struct Check {
    job: Option<std::thread::JoinHandle<Result<Recipe, CheckFail>>>,
}

/// Why `install.json` could not be read.
#[derive(Clone, Debug, PartialEq)]
pub enum CheckFail {
    Offline,
    /// A format only a newer slot_modded reads.
    Newer,
    Failed(String),
}

impl Check {
    pub fn start() -> Check {
        let job = std::thread::Builder::new()
            .name("slot-gen1recomp-check".into())
            .spawn(fetch_recipe)
            .map_err(|e| eprintln!("slot: gen1recomp: {e}"))
            .ok();
        Check { job }
    }

    pub fn finished(&mut self) -> Option<Result<Recipe, CheckFail>> {
        if self.job.as_ref().is_some_and(|j| !j.is_finished()) {
            return None;
        }
        Some(match self.job.take() {
            Some(job) => job
                .join()
                .unwrap_or_else(|_| Err(CheckFail::Failed("the check stopped".into()))),
            None => Err(CheckFail::Failed("the check did not start".into())),
        })
    }
}

/// Reads `install.json` from its release, or from where `RECIPE_VAR` says.
pub fn fetch_recipe() -> Result<Recipe, CheckFail> {
    let from = std::env::var(RECIPE_VAR).unwrap_or_else(|_| RECIPE_URL.to_string());
    let bytes = match from.starts_with("https://") || from.starts_with("http://") {
        false => std::fs::read(&from).map_err(|e| CheckFail::Failed(format!("{from}: {e}")))?,
        true => {
            use crate::update;
            if update::clock_is_wrong(update::now_unix()) {
                return Err(CheckFail::Failed("the clock is wrong".into()));
            }
            update::wait_online().map_err(|_| CheckFail::Offline)?;
            update::agent(CHECK_TIMEOUT)
                .get(&from)
                .call()
                .map_err(|e| CheckFail::Failed(format!("{from}: {e}")))?
                .into_body()
                .into_with_config()
                .limit(RECIPE_MAX)
                .read_to_vec()
                .map_err(|e| CheckFail::Failed(format!("{from}: {e}")))?
        }
    };
    parse_recipe(&bytes).map_err(|e| match e {
        Refused::Newer => CheckFail::Newer,
        Refused::Bad(why) => CheckFail::Failed(why),
    })
}

/// A job on a thread of its own.
pub struct Install {
    pub job: Job,
    thread: Option<std::thread::JoinHandle<Result<(), String>>>,
    progress: Arc<Progress>,
}

impl Install {
    pub fn start(root: PathBuf, recipe: Recipe, job: Job) -> Install {
        let progress = Arc::new(Progress::default());
        let shared = progress.clone();
        let files = std::env::var_os(FILES_VAR).map(PathBuf::from);
        let thread = std::thread::Builder::new()
            .name("slot-gen1recomp".into())
            .spawn(move || {
                let done = run(&root, &recipe, job, files.as_deref(), &shared);
                if let Err(e) = &done {
                    eprintln!("slot: gen1recomp: {e}");
                }
                stock(&root);
                done
            })
            .map_err(|e| eprintln!("slot: gen1recomp: {e}"))
            .ok();
        Install {
            job,
            thread,
            progress,
        }
    }

    pub fn seen(&self) -> Seen {
        self.progress.seen()
    }

    pub fn finished(&mut self) -> Option<Result<(), String>> {
        if self.thread.as_ref().is_some_and(|j| !j.is_finished()) {
            return None;
        }
        Some(match self.thread.take() {
            Some(job) => job
                .join()
                .unwrap_or_else(|_| Err("the install stopped".into())),
            None => Err("the install did not start".into()),
        })
    }
}
