//! slot_modded: PortMaster ports, from keeponjammin/slot-pico (GPL-3.0),
//! without its PICO-8 and floppies. Games packed as a bash script with their
//! files, which slot hands the device to.
//!
//! A port's script lies in `Games/PORTS`, beside the folder it runs from,
//! and the runtime ports need on BaseOS (bash, a 64-bit SDL2, PortMaster's
//! own files and slot's `control.txt` for them) in `BIOS/PORTS`. The
//! runtime is slot-pico's, built by its `cores/ports-runtime`, hosted on
//! slot_modded's own `ports-runtime-5` release and pinned here by its SHA-256.
//!
//! slot's own shortcuts keep working while a port plays: a port draws the
//! whole screen and plays its own sound, so slot sets the volume on the
//! codec's line out, and blue light and dim on the display engine, which
//! tints whatever is on the panel.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use slot_store::{BLUE_LIGHT_MAX, VOLUME_MAX};

#[cfg(unix)]
mod fb;
/// slot_modded: gen1recomp_slot_modded in one press.
pub mod install;
mod levels;
mod pads;

#[cfg(unix)]
pub use fb::Still;

/// The shelf's name in `Games`, `Labels` and `Saves`.
pub const PLATFORM_DIR: &str = "PORTS";

/// Where the runtime ports need is unpacked.
pub fn runtime_dir(root: &Path) -> PathBuf {
    crate::root::bios_dir(root).join(PLATFORM_DIR)
}

/// Where ports and their scripts are put.
pub fn ports_dir(root: &Path) -> PathBuf {
    root.join("Games").join(PLATFORM_DIR)
}

/// A port's `$HOME`, where some keep their settings.
pub fn home_dir(root: &Path) -> PathBuf {
    crate::root::saves_dir(root).join(PLATFORM_DIR)
}

/// The bash every port runs with.
pub fn bash(root: &Path) -> PathBuf {
    runtime_dir(root).join("bin").join("bash")
}

/// PortMaster's folder in the runtime: what ports call `$controlfolder`.
pub fn portmaster_dir(root: &Path) -> PathBuf {
    runtime_dir(root).join("PortMaster")
}

/// Put in the runtime last, once everything else in it is on the card: a
/// runtime without it was cut off as it went in.
pub const WHOLE: &str = ".whole";

/// Whether the runtime is on the card, whole, so a port can run.
pub fn installed(root: &Path) -> bool {
    let dir = runtime_dir(root);
    bash(root).is_file()
        && portmaster_dir(root).join("control.txt").is_file()
        && (dir.join(WHOLE).is_file() || unmarked_whole(&dir))
}

/// A runtime unpacked before slot marked them whole. Each went in whole, as
/// `PORTS.part` renamed into place, but was put on the card only after: one
/// a card lost power under can hold its files at no length. Taken as whole
/// when what slot reads of it holds something, so a card that has played
/// ports goes on playing them without Wi-Fi.
fn unmarked_whole(dir: &Path) -> bool {
    let full = |p: PathBuf| std::fs::metadata(p).is_ok_and(|m| m.is_file() && m.len() > 0);
    full(dir.join("bin").join("bash"))
        && full(dir.join("PortMaster").join("control.txt"))
        && full(dir.join("VERSION"))
}

/// The runtime's generation this slot was made with. A runtime of an older
/// one still runs ports, but lacks what newer slots need of it: the
/// PortMaster cart gets the runtime again first. The pinned runtime's
/// generation: raise it with `RUNTIME_TAG` and `RUNTIME_SHA256`.
pub const RUNTIME_GENERATION: u32 = 5;

/// The generation of the runtime on the card, from the first line of its
/// `VERSION`: "slot ports runtime 2". The first runtime said none, and is 1.
pub fn runtime_generation(root: &Path) -> u32 {
    if !installed(root) {
        return 0;
    }
    let version = std::fs::read_to_string(runtime_dir(root).join("VERSION")).unwrap_or_default();
    version
        .lines()
        .next()
        .and_then(|l| l.trim().strip_prefix("slot ports runtime "))
        .and_then(|n| n.trim().parse().ok())
        .unwrap_or(1)
}

/// Whether `script` can run with the runtime on the card: any port with
/// any runtime, the PortMaster cart only with one of this slot's generation.
pub fn ready_for(root: &Path, script: &Path) -> bool {
    match is_portmaster(script) {
        true => runtime_generation(root) >= RUNTIME_GENERATION,
        false => installed(root),
    }
}

/// The PortMaster cart: a script on the Ports shelf that opens PortMaster's
/// own app, to find and install ports with. It can be labelled and deleted
/// like any port; PortMaster leaves a `PortMaster.sh` in its ports folder
/// alone.
pub const PORTMASTER_CART: &[u8] = include_bytes!("../assets/PortMaster.sh");
/// Its label: PortMaster's own icon.
pub const PORTMASTER_LABEL: &[u8] = include_bytes!("../assets/PortMaster.png");
/// The stem of the PortMaster cart.
pub const PORTMASTER: &str = "PortMaster";
const PORTMASTER_FILE: &str = "PortMaster.sh";
/// Set once the PortMaster cart is first put on the shelf, so a deleted
/// one stays deleted.
pub const PORTMASTER_STOCKED: &str = "Config/ports_portmaster_stocked";

pub fn is_portmaster(path: &Path) -> bool {
    path.file_name()
        .is_some_and(|n| n.to_string_lossy().eq_ignore_ascii_case(PORTMASTER_FILE))
}

/// slot_modded: a cart slot put on the Ports shelf to do something with,
/// not a game: the PortMaster cart and the gen1recomp cart.
pub fn is_tool_cart(path: &Path) -> bool {
    is_portmaster(path) || install::is_tool(path)
}

/// Run on every boot: puts right a runtime cut off as it was replaced, and
/// puts the PortMaster cart on the Ports shelf once, on every card, and its
/// label beside it while it has none. Ports that have no label get theirs
/// from `Labelling`, which slot starts as it boots.
pub fn stock_shelf(root: &Path) {
    recover_runtime(root);
    let cart = ports_dir(root).join(PORTMASTER_FILE);
    let stocked = root.join(PORTMASTER_STOCKED);
    if !stocked.exists() {
        let _ = std::fs::create_dir_all(ports_dir(root));
        match cart.exists() || slot_store::atomic_write(&cart, PORTMASTER_CART).is_ok() {
            true => {
                let _ = std::fs::create_dir_all(root.join("Config"));
                let _ = std::fs::write(&stocked, b"");
            }
            false => eprintln!("slot: ports: could not write {}", cart.display()),
        }
    }
    let label = labels_dir(root).join(format!("{PORTMASTER}.png"));
    if cart.exists() && !label.exists() {
        let _ = std::fs::create_dir_all(labels_dir(root));
        if let Err(e) = slot_store::atomic_write(&label, PORTMASTER_LABEL) {
            eprintln!("slot: ports: {}: {e}", label.display());
        }
    }
    install::stock(root);
}

/// How long slot waits for the lid shut when the owner has not picked a
/// time: Base OS's lid.sh waits as long, and slot's own doze does too.
const LID_OFF_DEFAULT_MIN: u8 = 3;

/// Whether a port asleep for `asleep_for` has slept long enough to be quit
/// and the console powered off: as long as the Lid Off setting says, as
/// slot's own doze. Base OS's lid.sh powers off a minute later, with the
/// port stopped and its progress lost.
pub fn slept_long_enough(asleep_for: Duration, lid_off_min: Option<u8>) -> bool {
    let min = lid_off_min.unwrap_or(LID_OFF_DEFAULT_MIN);
    asleep_for >= Duration::from_secs(u64::from(min) * 60)
}

/// How a port ended, as slot is to go on after it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Played {
    /// It did not start.
    NotStarted,
    /// It quit, by itself or asked: slot carries on.
    Quit,
    /// It slept long enough to be quit: slot powers the console off.
    SleptOff,
}

/// The shelf as it can be played: the PortMaster cart joins a shelf but
/// never makes one. Without two other carts it is left off, so a card of
/// one game still starts straight into it and an empty card stays empty,
/// and in kid mode, where it is no game. Its file stays on the card.
///
/// slot_modded: and never with `shown` off, the PortMaster Cart setting.
pub fn playable(
    mut carts: Vec<slot_store::Cart>,
    kid_mode: bool,
    shown: bool,
) -> Vec<slot_store::Cart> {
    let portmaster =
        |c: &slot_store::Cart| c.platform == slot_store::Platform::Ports && is_portmaster(&c.rom);
    // slot_modded: the gen1recomp cart goes as the PortMaster cart does,
    // though the PortMaster Cart setting is the PortMaster cart's alone.
    let gen1recomp = |c: &slot_store::Cart| {
        c.platform == slot_store::Platform::Ports && install::is_tool(&c.rom)
    };
    let others = carts
        .iter()
        .filter(|c| !portmaster(c) && !gen1recomp(c))
        .count();
    if kid_mode || !shown || others < 2 {
        carts.retain(|c| !portmaster(c));
    }
    if kid_mode || others < 2 {
        carts.retain(|c| !gen1recomp(c));
    }
    slot_store::port_look::set(looks(&carts));
    carts
}

/// What each port in `carts` says of its cart in its `port.json`, by its stem.
fn looks(carts: &[slot_store::Cart]) -> HashMap<String, slot_store::port_look::PortLook> {
    let mut infos: HashMap<PathBuf, Vec<PortInfo>> = HashMap::new();
    let mut looks = HashMap::new();
    for cart in carts
        .iter()
        .filter(|c| c.platform == slot_store::Platform::Ports)
    {
        let Some(games) = cart.rom.parent() else {
            continue;
        };
        let infos = infos
            .entry(games.to_path_buf())
            .or_insert_with(|| port_infos(games));
        let json = info_for(infos, &cart.rom).map(|(_, json)| json);
        let look = slot_store::port_look::PortLook {
            cart: json.and_then(look_in),
            shell: json.and_then(|j| {
                slot_store::port_look::parse_shell(j["attr"]["slot_shell"].as_str()?)
            }),
        };
        looks.insert(cart.stem.clone(), look);
    }
    looks
}

/// The cart a `port.json` asks its port to be drawn as: `attr.slot_cart`,
/// "gb", "gbc" or "gba".
fn look_in(json: &serde_json::Value) -> Option<slot_store::Platform> {
    slot_store::port_look::parse(json["attr"]["slot_cart"].as_str()?)
}

fn labels_dir(root: &Path) -> PathBuf {
    root.join("Labels").join(PLATFORM_DIR)
}

/// A port's folder, and the `port.json` PortMaster left in it.
type PortInfo = (PathBuf, serde_json::Value);

/// What PortMaster tells of the ports in `games`: each folder there with
/// its `port.json` (or older `<name>.port.json`).
fn port_infos(games: &Path) -> Vec<PortInfo> {
    let Ok(dirs) = std::fs::read_dir(games) else {
        return Vec::new();
    };
    let mut found = Vec::new();
    for dir in dirs
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.is_dir())
    {
        let Ok(files) = std::fs::read_dir(&dir) else {
            continue;
        };
        let infos = files.filter_map(Result::ok).map(|e| e.path()).filter(|p| {
            p.file_name()
                .is_some_and(|n| n.to_string_lossy().to_lowercase().ends_with("port.json"))
        });
        for info in infos {
            if let Some(json) = std::fs::read(&info)
                .ok()
                .and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok())
            {
                found.push((dir.clone(), json));
            }
        }
    }
    found
}

/// Of `infos`, the one whose `port.json` lists `script` among its items.
fn info_for<'a>(infos: &'a [PortInfo], script: &Path) -> Option<&'a PortInfo> {
    let name = script.file_name()?.to_string_lossy().to_lowercase();
    infos.iter().find(|(_, json)| {
        json["items"].as_array().is_some_and(|items| {
            items
                .iter()
                .filter_map(|i| i.as_str())
                .any(|i| i.to_lowercase() == name)
        })
    })
}

/// What PortMaster tells of the port `script` runs: the folder beside it
/// whose `port.json` lists the script, and that file.
fn port_info(script: &Path) -> Option<PortInfo> {
    let infos = port_infos(script.parent()?);
    info_for(&infos, script).cloned()
}

/// The screenshot PortMaster keeps of the port `script` runs: the one its
/// `port.json` names, or under the usual names, which older ones keep it by.
pub fn screenshot(script: &Path) -> Option<PathBuf> {
    let (dir, json) = port_info(script)?;
    screenshot_in(&dir, &json)
}

fn screenshot_in(dir: &Path, json: &serde_json::Value) -> Option<PathBuf> {
    let named = json["attr"]["image"]["screenshot"]
        .as_str()
        .map(|s| dir.join(s));
    named
        .into_iter()
        .chain(["screenshot.png", "screenshot.jpg", "screenshot.jpeg"].map(|s| dir.join(s)))
        .find(|path| path.is_file())
}

/// The cover about half of all ports come with besides their screenshot:
/// box art or a title screen, the game's name in its own lettering. Newer
/// `port.json`s list it under `covers`.
fn cover_in(dir: &Path, json: &serde_json::Value) -> Option<PathBuf> {
    let named = json["attr"]["image"]["covers"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|c| c.as_str())
        .map(|c| dir.join(c));
    named
        .chain(["cover.png", "cover.jpg", "cover.jpeg"].map(|s| dir.join(s)))
        .find(|path| path.is_file())
}

/// The art a port's cart wears on its label: its cover, which reads as
/// the game's own, or else its screenshot.
pub fn art(script: &Path) -> Option<PathBuf> {
    let (dir, json) = port_info(script)?;
    art_in(&dir, &json)
}

fn art_in(dir: &Path, json: &serde_json::Value) -> Option<PathBuf> {
    cover_in(dir, json).or_else(|| screenshot_in(dir, json))
}

/// The size a port's label is written at: twice a GBA cart's label, which a
/// port's cart is shaped as unless its `port.json` says otherwise.
pub const LABEL_W: u32 = slot_ui::LABEL_W * 2;
pub const LABEL_H: u32 = slot_ui::LABEL_H * 2;

/// The size a port's label is written at for a Game Boy or Game Boy Color
/// cart: twice its label.
pub const GB_LABEL_W: u32 = slot_ui::GB_LABEL_W * 2;
pub const GB_LABEL_H: u32 = slot_ui::GB_LABEL_H * 2;

/// The size a port drawn as a `look` cart has its label written at.
pub fn label_size(look: Option<slot_store::Platform>) -> (u32, u32) {
    match look {
        Some(slot_store::Platform::Gb | slot_store::Platform::Gbc) => (GB_LABEL_W, GB_LABEL_H),
        _ => (LABEL_W, LABEL_H),
    }
}

/// The picture at `path` (PNG, JPEG or WebP) as a port's label: cropped
/// to the label's shape, as a PNG.
pub fn label_of(path: &Path) -> Option<Vec<u8>> {
    label_sized(path, (LABEL_W, LABEL_H))
}

/// The picture at `path` as a port's label `w` by `h`, as a PNG.
fn label_sized(path: &Path, (w, h): (u32, u32)) -> Option<Vec<u8>> {
    let bytes = std::fs::read(path).ok()?;
    let png = crate::art::make::as_png(&bytes)?;
    let rgba = slot_ui::cover_bytes(&png, w, h)?;
    let rgb: Vec<u8> = rgba
        .chunks_exact(4)
        .flat_map(|p| [p[0], p[1], p[2]])
        .collect();
    crate::art::make::encoded(w, h, png::ColorType::Rgb, &rgb)
}

/// Whether the label at `path` is one `write_labels` cut for another cart
/// than `want`: so the port's `slot_cart` changed, and it is cut again. A
/// label of any other size was put there by hand, and stays.
fn cut_for_another(path: &Path, want: (u32, u32)) -> bool {
    let Some(size) = png_size(path) else {
        return false;
    };
    size != want && [(LABEL_W, LABEL_H), (GB_LABEL_W, GB_LABEL_H)].contains(&size)
}

/// The width and height a PNG's header gives.
fn png_size(path: &Path) -> Option<(u32, u32)> {
    use std::io::Read as _;
    let mut head = [0u8; 24];
    std::fs::File::open(path).ok()?.read_exact(&mut head).ok()?;
    if &head[..8] != b"\x89PNG\r\n\x1a\n" || &head[12..16] != b"IHDR" {
        return None;
    }
    let be = |at: usize| u32::from_be_bytes([head[at], head[at + 1], head[at + 2], head[at + 3]]);
    Some((be(16), be(20)))
}

/// The label the port `script` comes with, as `write_labels` puts it on
/// the shelf: its art on a cart's label, or for the PortMaster cart its
/// own.
pub fn label_png(script: &Path) -> Option<Vec<u8>> {
    if is_portmaster(script) {
        return Some(PORTMASTER_LABEL.to_vec());
    }
    let (dir, json) = port_info(script)?;
    label_sized(&art_in(&dir, &json)?, label_size(look_in(&json)))
}

/// Writes a label for every port in `Games/PORTS` that has none in
/// `Labels/PORTS`, from the art PortMaster put in its folder, and returns
/// them by the stem of the port each is for. A port without art keeps its
/// handwritten label.
pub fn write_labels(root: &Path) -> Vec<(String, PathBuf)> {
    let mut written = Vec::new();
    let games = ports_dir(root);
    let Ok(entries) = std::fs::read_dir(&games) else {
        return written;
    };
    let labels = labels_dir(root);
    let have = slot_store::listing(&labels);
    let mut infos = None;
    for script in entries.filter_map(|e| e.ok().map(|e| e.path())) {
        if slot_store::is_hidden(&script) || is_portmaster(&script) || !script.is_file() {
            continue;
        }
        if !slot_store::Platform::Ports.accepts(&script) {
            continue;
        }
        let Some(stem) = script.file_stem().and_then(|s| s.to_str()) else {
            continue;
        };
        let name = format!("{stem}.png");
        let infos = infos.get_or_insert_with(|| port_infos(&games));
        let Some((dir, json)) = info_for(infos, &script) else {
            continue;
        };
        let size = label_size(look_in(json));
        if let Some(had) = have.get(&name.to_lowercase()) {
            if !cut_for_another(&labels.join(had), size) {
                continue;
            }
        }
        let Some(png) = art_in(dir, json).and_then(|art| label_sized(&art, size)) else {
            continue;
        };
        let out = labels.join(name);
        let _ = std::fs::create_dir_all(&labels);
        match slot_store::atomic_write(&out, &png) {
            Ok(()) => written.push((stem.to_string(), out)),
            Err(e) => eprintln!("slot: ports: {}: {e}", out.display()),
        }
    }
    written
}

/// `write_labels` on a thread of its own, as slot boots and once PortMaster
/// quits: cutting a port's art to a label takes a while on the device, and
/// the shelf goes on meanwhile, with handwritten labels until then.
pub struct Labelling {
    job: Option<std::thread::JoinHandle<Vec<(String, PathBuf)>>>,
    done: Option<Vec<(String, PathBuf)>>,
}

impl Labelling {
    pub fn start(root: &Path) -> Labelling {
        let dir = root.to_path_buf();
        let job = std::thread::Builder::new()
            .name("slot-port-labels".into())
            .spawn(move || write_labels(&dir))
            .map_err(|e| eprintln!("slot: ports: {e}"))
            .ok();
        let done = job.is_none().then(|| write_labels(root));
        Labelling { job, done }
    }

    /// The labels written, by the stem of the port each is for, once all
    /// of them are.
    pub fn finished(&mut self) -> Option<Vec<(String, PathBuf)>> {
        if self.job.as_ref().is_some_and(|j| !j.is_finished()) {
            return None;
        }
        let joined = self.job.take().and_then(|j| j.join().ok());
        Some(joined.or_else(|| self.done.take()).unwrap_or_default())
    }
}

/// The port's name as PortMaster gives it, for "Alex vs Bus.sh" "Alex vs
/// Bus: The Race".
pub fn title(script: &Path) -> Option<String> {
    let (_, json) = port_info(script)?;
    json["attr"]["title"]
        .as_str()
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .map(str::to_string)
}

/// What the screen shows as a port starts: its screenshot, or for the
/// PortMaster cart its label. `None` when there is none, or it is no PNG,
/// JPEG or WebP slot reads: ports come with all three.
pub fn boot_picture(script: &Path) -> Option<crate::boot_screen::Picture> {
    let bytes = match is_portmaster(script) {
        true => PORTMASTER_LABEL.to_vec(),
        false => std::fs::read(screenshot(script)?).ok()?,
    };
    let png = crate::art::make::as_png(&bytes)?;
    let (rgba, w, h) = slot_ui::decode_png_bytes(&png)?;
    Some(crate::boot_screen::Picture {
        rgba,
        w,
        h,
        pixel_art: false,
    })
}

/// PortMaster updates itself by unpacking its release over its folder, and
/// so over slot's `control.txt` and `mod_slot.txt`. The runtime keeps them
/// in `PortMaster/slot` too: put back whichever differs. Returns how many.
pub fn restore_control(root: &Path) -> usize {
    let dir = portmaster_dir(root);
    let mut restored = 0;
    for name in ["control.txt", "mod_slot.txt"] {
        // What ports do differently under slot comes with slot, so a slot
        // update changes it without a new runtime.
        let ours = match name {
            "mod_slot.txt" if dir.is_dir() => Ok(MOD_SLOT.to_vec()),
            _ => std::fs::read(dir.join("slot").join(name)),
        };
        let Ok(ours) = ours else {
            continue;
        };
        let live = dir.join(name);
        if std::fs::read(&live).is_ok_and(|l| l == ours) {
            continue;
        }
        match slot_store::atomic_write(&live, &ours) {
            Ok(()) => restored += 1,
            Err(e) => eprintln!("slot: ports: {}: {e}", live.display()),
        }
    }
    restored
}

/// `mapping`, an SDL controller mapping, with A and B and X and Y swapped:
/// the pad as its labels read rather than as its buttons sit. Games want the
/// latter; PortMaster's app shows "A" for what it calls a.
pub fn as_labelled(mapping: &str) -> String {
    mapping
        .split(',')
        .map(|field| {
            let swapped = match field.split_once(':') {
                Some(("a", rest)) => Some(("b", rest)),
                Some(("b", rest)) => Some(("a", rest)),
                Some(("x", rest)) => Some(("y", rest)),
                Some(("y", rest)) => Some(("x", rest)),
                _ => None,
            };
            match swapped {
                Some((key, rest)) => format!("{key}:{rest}"),
                None => field.to_string(),
            }
        })
        .collect::<Vec<_>>()
        .join(",")
}

/// What a port runs with, besides slot's own environment: what the
/// runtime's `control.txt` takes from slot.
/// slot's `mod_slot.txt`, which ports source after `control.txt`.
pub const MOD_SLOT: &[u8] = include_bytes!("../assets/ports_mod_slot.txt");

/// Where a port's `pm_message` puts its message, for slot to show.
pub fn message_path() -> PathBuf {
    PathBuf::from("/tmp/slot-port-message")
}

/// A port's message, as `pm_message` left it: none once it is closed.
pub fn read_message(path: &Path) -> Option<String> {
    let text = std::fs::read_to_string(path).ok()?;
    let text = text.trim();
    (!text.is_empty()).then(|| text.to_string())
}

/// What a port that stopped before it showed anything last said, from its
/// output: the last line with words in it, without colour codes or the
/// "script.sh: line 31: 9630" bash puts before a crash.
pub fn last_words(log: &str) -> Option<String> {
    let line = log
        .lines()
        .rev()
        .map(|l| strip_colours(l).trim().to_string())
        .find(|l| l.chars().any(char::is_alphabetic))?;
    let line = match line.split_once(": line ") {
        Some((_, rest)) => match rest.split_once(": ") {
            Some((n, rest)) if n.chars().all(|c| c.is_ascii_digit()) => rest.trim().to_string(),
            _ => line.clone(),
        },
        None => line,
    };
    let line = match line.split_once(' ') {
        Some((pid, rest)) if !pid.is_empty() && pid.chars().all(|c| c.is_ascii_digit()) => {
            rest.trim().to_string()
        }
        _ => line,
    };
    Some(line)
}

/// Where a port's output goes: `Logs/ports.log`, last game only.
pub fn log_path(root: &Path) -> PathBuf {
    crate::root::logs_dir(root).join("ports.log")
}

/// How big a port's log may grow while it plays: one that prints all the
/// time would otherwise fill the card.
pub const LOG_CAP: u64 = 4 * 1024 * 1024;

/// How much of the end of a port's log is read for its last words, and kept
/// when the log is cut back.
pub const LOG_TAIL: u64 = 64 * 1024;

/// The last `LOG_TAIL` bytes of the log at `path`, as text: a port prints
/// whatever its game does, which need not be UTF-8.
pub fn log_tail(path: &Path) -> Option<String> {
    use std::io::{Read as _, Seek as _, SeekFrom};

    let mut file = std::fs::File::open(path).ok()?;
    let len = file.metadata().ok()?.len();
    file.seek(SeekFrom::Start(len.saturating_sub(LOG_TAIL)))
        .ok()?;
    let mut bytes = Vec::with_capacity(len.min(LOG_TAIL) as usize);
    file.take(LOG_TAIL).read_to_end(&mut bytes).ok()?;
    Some(String::from_utf8_lossy(&bytes).into_owned())
}

/// Cuts the log at `path` back to its last `LOG_TAIL` bytes once it is over
/// `cap`. The port writes to it appending, so what it writes next goes
/// after what is kept. Returns whether it cut.
pub fn cap_log(path: &Path, cap: u64) -> bool {
    use std::io::{Read as _, Seek as _, SeekFrom, Write as _};

    let Ok(mut file) = std::fs::OpenOptions::new()
        .read(true)
        .append(true)
        .open(path)
    else {
        return false;
    };
    let Ok(len) = file.metadata().map(|m| m.len()) else {
        return false;
    };
    if len <= cap {
        return false;
    }
    let keep = LOG_TAIL.min(cap);
    let mut tail = Vec::with_capacity(keep as usize);
    let read = file
        .seek(SeekFrom::Start(len - keep))
        .and_then(|_| (&mut file).take(keep).read_to_end(&mut tail));
    if read.is_err() {
        return false;
    }
    let cut = file.set_len(0).and_then(|()| file.write_all(&tail));
    if let Err(e) = cut {
        eprintln!("slot: ports: {}: {e}", path.display());
    }
    true
}

fn strip_colours(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut chars = line.chars();
    while let Some(c) = chars.next() {
        if c == '\x1b' {
            // ESC [ ... letter
            for c in chars.by_ref() {
                if c.is_ascii_alphabetic() {
                    break;
                }
            }
            continue;
        }
        out.push(c);
    }
    out
}

pub fn environment(root: &Path, mappings: &[String], pads: &str) -> Vec<(&'static str, String)> {
    let labelled: Vec<String> = mappings.iter().map(|m| as_labelled(m)).collect();
    let mut env = vec![
        ("SLOT_ROOT", root.display().to_string()),
        // Ports look for PortMaster in $XDG_DATA_HOME/PortMaster.
        ("XDG_DATA_HOME", runtime_dir(root).display().to_string()),
        ("HOME", home_dir(root).display().to_string()),
        ("SDL_GAMECONTROLLERCONFIG", mappings.join("\n")),
        // For PortMaster's own app: see `as_labelled`.
        ("SLOT_GUI_GAMECONTROLLERCONFIG", labelled.join("\n")),
        ("SLOT_PORT_MESSAGE", message_path().display().to_string()),
    ];
    if !pads.is_empty() {
        env.push(("SDL_JOYSTICK_DEVICE", pads.to_string()));
    }
    env
}

/// The codec's line out runs 0 to 31: 31 is 0 dB, each step 1.5 dB down,
/// and 0 is silence.
pub const LINEOUT_MAX: u8 = 31;
const LINEOUT_DB_STEP: f32 = 1.5;

/// slot's output volume, 0 to 100, as a step of the line out. slot plays
/// its own games at (volume / 100)^2, so the line out takes the same curve
/// in decibels: 40 log10(volume / 100).
pub fn lineout_step(volume: u8) -> u8 {
    if volume == 0 {
        return 0;
    }
    let v = f32::from(volume.min(VOLUME_MAX)) / f32::from(VOLUME_MAX);
    let db = 40.0 * v.log10();
    let step = f32::from(LINEOUT_MAX) + db / LINEOUT_DB_STEP;
    step.round().clamp(1.0, f32::from(LINEOUT_MAX)) as u8
}

/// The display engine's colour temperature, -256 to 256, warmer above 0.
pub const COLOUR_TEMPERATURE_MAX: i32 = 256;

/// slot's blue light filter as the display engine's colour temperature:
/// none at 0, the warmest the engine goes at slot's warmest.
pub fn colour_temperature(blue_light: u8) -> i32 {
    i32::from(blue_light.min(BLUE_LIGHT_MAX)) * COLOUR_TEMPERATURE_MAX / i32::from(BLUE_LIGHT_MAX)
}

/// The display engine's brightness, 0 to 100, as BaseOS leaves it.
pub const ENHANCE_BRIGHT_NORMAL: u8 = 50;

/// slot's dim steps below the lowest backlight as the display engine's
/// brightness: slot dims its own games by the same gain.
pub fn enhance_bright(dim: u8) -> u8 {
    (f32::from(ENHANCE_BRIGHT_NORMAL) * slot_gfx::dim_gain(dim)).round() as u8
}

/// The runtime's zip, as the release carries it.
pub const RUNTIME_ZIP: &str = "ports-runtime.zip";
/// slot_modded: slot_modded does not build the runtime: it gets a copy of
/// slot-pico's v1.16.0.14 runtime from slot_modded's own release below, which
/// also hosts its sources, and refuses any zip but the one whose SHA-256 is
/// `RUNTIME_SHA256`.
const RELEASES: &str = "https://github.com/marghost/slot_modded/releases";
pub const RUNTIME_TAG: &str = "ports-runtime-5";
pub const RUNTIME_SHA256: &str = "181ad008e576266bee0712cbcd82b75648676e057997f19c16486bcdb56ff11c";
/// Gets the runtime from releases somewhere else, with the same layout and a
/// `.sha256` beside the zip: for a mirror, or a server of a test's own.
pub const RELEASES_VAR: &str = "SLOT_PORTS_RELEASES";

/// Where the pinned runtime is.
pub fn runtime_url() -> String {
    url_at(RELEASES)
}

fn url_at(releases: &str) -> String {
    format!("{releases}/download/{RUNTIME_TAG}/{RUNTIME_ZIP}")
}

/// Where the SHA-256 of the zip at `url` is: beside it, as each release
/// carries `ports-runtime.zip.sha256` with the zip. The newest release's
/// zip is checked against the newest release's own.
pub fn checksum_url(url: &str) -> String {
    format!("{url}.sha256")
}

/// The SHA-256 in a file `sha256sum` wrote: 64 hex digits, then the name of
/// the file it is of.
pub fn parse_checksum(text: &str) -> Option<[u8; 32]> {
    let hex = text.split_whitespace().next()?;
    if hex.len() != 64 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let mut sum = [0u8; 32];
    for (i, byte) in sum.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&hex[i * 2..i * 2 + 2], 16).ok()?;
    }
    Some(sum)
}

fn hex(sum: &[u8; 32]) -> String {
    sum.iter().map(|b| format!("{b:02x}")).collect()
}

/// The most one file of the runtime may unpack to, and all of it together:
/// well over what the runtime is, well short of filling a card.
pub const ENTRY_MAX: u64 = 64 * 1024 * 1024;
pub const UNPACKED_MAX: u64 = 512 * 1024 * 1024;

/// Puts right what replacing the runtime was cut off in, as slot starts and
/// before it replaces one again. The new runtime goes in whole as
/// `PORTS.part`; the old one steps aside as `PORTS.old` and the new one
/// takes its place; then what PortMaster got since moves over from the old.
/// So `PORTS.part` never holds more than the zip did, and goes; `PORTS.old`
/// without `PORTS` is the runtime that was, which comes back; and
/// `PORTS.old` beside `PORTS` still holds some of what PortMaster got, which
/// moves over as it would have before the old one goes.
pub fn recover_runtime(root: &Path) {
    let dir = runtime_dir(root);
    let part = dir.with_extension("part");
    let old = dir.with_extension("old");
    if part.exists() {
        eprintln!("slot: ports: removing a runtime cut off as it went in");
        let _ = std::fs::remove_dir_all(&part);
    }
    if !old.is_dir() {
        return;
    }
    if !dir.exists() {
        match std::fs::rename(&old, &dir) {
            Ok(()) => eprintln!("slot: ports: put the runtime back from {}", old.display()),
            Err(e) => eprintln!("slot: ports: {}: {e}", old.display()),
        }
        return;
    }
    if carry_over(&old.join("PortMaster"), &dir.join("PortMaster")) {
        let _ = std::fs::remove_dir_all(&old);
    }
    write_out(&dir);
}

/// Unpacks the runtime's zip, whose every entry lies in `BIOS/PORTS`, into
/// `BIOS/PORTS.part`, and only once that is whole and on the card puts it in
/// place of `BIOS/PORTS`: a card pulled halfway never holds half a runtime.
/// Returns how many files it wrote.
pub fn unpack_runtime(root: &Path, zip: &[u8]) -> Result<usize, String> {
    unpack_runtime_from(root, std::io::Cursor::new(zip), &mut |_, _| {})
}

/// `unpack_runtime` of a zip read as it goes, as from its file, saying after
/// each entry how many of how many are done.
pub fn unpack_runtime_from<R: std::io::Read + std::io::Seek>(
    root: &Path,
    zip: R,
    report: &mut dyn FnMut(usize, usize),
) -> Result<usize, String> {
    recover_runtime(root);
    let dir = runtime_dir(root);
    let part = dir.with_extension("part");
    let unpacked = unpack_into(&part, zip, report).and_then(|files| {
        // Everything on the card before it is marked whole, and the mark on
        // the card before the runtime takes the old one's place.
        write_out(&part);
        std::fs::write(part.join(WHOLE), b"whole\n")
            .map_err(|e| format!("{}: {e}", part.join(WHOLE).display()))?;
        write_out(&part);
        Ok(files)
    });
    let files = match unpacked {
        Ok(files) => files,
        Err(e) => {
            let _ = std::fs::remove_dir_all(&part);
            return Err(e);
        }
    };
    let old = dir.with_extension("old");
    let had = dir.exists();
    if had {
        if let Err(e) = std::fs::rename(&dir, &old) {
            let _ = std::fs::remove_dir_all(&part);
            return Err(format!("{}: {e}", dir.display()));
        }
    }
    if let Err(e) = std::fs::rename(&part, &dir) {
        if had {
            let _ = std::fs::rename(&old, &dir);
        }
        let _ = std::fs::remove_dir_all(&part);
        return Err(format!("{}: {e}", part.display()));
    }
    // What PortMaster got since, its settings, the runtimes ports asked
    // for, its themes, goes on in the new runtime. Only once all of it has
    // moved does the old one go: until then `recover_runtime` finishes it.
    if had && carry_over(&old.join("PortMaster"), &dir.join("PortMaster")) {
        let _ = std::fs::remove_dir_all(&old);
    }
    write_out(&dir);
    Ok(files)
}

/// Unpacks the runtime's zip into `part`, which it may leave half written.
fn unpack_into<R: std::io::Read + std::io::Seek>(
    part: &Path,
    zip: R,
    report: &mut dyn FnMut(usize, usize),
) -> Result<usize, String> {
    use std::io::{Read as _, Write as _};

    let mut archive = zip::ZipArchive::new(zip).map_err(|e| format!("not a zip: {e}"))?;
    let _ = std::fs::remove_dir_all(part);
    let prefix = Path::new("BIOS").join(PLATFORM_DIR);
    let mut files = 0;
    let mut total = 0u64;
    // FAT keeps a name as it is written but finds it in any case: two that
    // differ only in case would be one file, the second over the first.
    let mut names: std::collections::HashMap<String, PathBuf> = Default::default();
    let entries = archive.len();
    for i in 0..entries {
        report(i, entries);
        let mut entry = archive.by_index(i).map_err(|e| format!("entry {i}: {e}"))?;
        let Some(name) = entry.enclosed_name() else {
            return Err(format!("{}: not a plain path", entry.name()));
        };
        // `BIOS/` itself, as zip lists it.
        if entry.is_dir() && prefix.starts_with(&name) {
            continue;
        }
        let Ok(rest) = name.strip_prefix(&prefix) else {
            return Err(format!("{}: not in {}", name.display(), prefix.display()));
        };
        let mut at = PathBuf::new();
        for part in rest.components() {
            at.push(part);
            let key = at.to_string_lossy().to_lowercase();
            match names.get(&key) {
                Some(was) if *was != at => {
                    return Err(format!(
                        "{} and {} would be one file on the card",
                        was.display(),
                        at.display()
                    ))
                }
                Some(_) if !entry.is_dir() && at == rest => {
                    return Err(format!("{} is in the zip twice", rest.display()))
                }
                Some(_) => {}
                None => {
                    names.insert(key, at.clone());
                }
            }
        }
        let out = part.join(rest);
        let io = |e: std::io::Error| format!("{}: {e}", out.display());
        if entry.is_dir() {
            std::fs::create_dir_all(&out).map_err(io)?;
            continue;
        }
        if entry.size() > ENTRY_MAX {
            return Err(format!(
                "{}: {} bytes is too big",
                rest.display(),
                entry.size()
            ));
        }
        if let Some(parent) = out.parent() {
            std::fs::create_dir_all(parent).map_err(io)?;
        }
        let mut file = std::fs::File::create(&out).map_err(io)?;
        let wrote = std::io::copy(&mut (&mut entry).take(ENTRY_MAX + 1), &mut file).map_err(io)?;
        file.flush().map_err(io)?;
        total += wrote;
        if wrote > ENTRY_MAX || total > UNPACKED_MAX {
            return Err(format!("{}: unpacks to too much", rest.display()));
        }
        files += 1;
    }
    let whole = part.join("bin").join("bash").is_file()
        && part.join("PortMaster").join("control.txt").is_file();
    match whole {
        true => Ok(files),
        false => Err("the zip holds no ports runtime".into()),
    }
}

/// Waits until what is written under `dir` is on the card.
fn write_out(dir: &Path) {
    let Ok(d) = std::fs::File::open(dir) else {
        return;
    };
    #[cfg(target_os = "linux")]
    // SAFETY: syncfs only reads the descriptor, which `d` keeps open.
    unsafe {
        libc::syncfs(std::os::fd::AsRawFd::as_raw_fd(&d));
    }
    #[cfg(not(target_os = "linux"))]
    let _ = d.sync_all();
}

/// Moves what is in `old` and not in `new` into `new`, a folder at a time,
/// looking inside folders both have: what the new runtime brings wins.
/// False when something could not move, and is still in `old`.
fn carry_over(old: &Path, new: &Path) -> bool {
    let Ok(entries) = std::fs::read_dir(old) else {
        return true;
    };
    let mut all = true;
    for entry in entries.filter_map(Result::ok) {
        let to = new.join(entry.file_name());
        let from = entry.path();
        if !to.exists() {
            if let Err(e) = std::fs::rename(&from, &to) {
                eprintln!("slot: ports: keeping {}: {e}", from.display());
                all = false;
            }
        } else if from.is_dir() && to.is_dir() {
            all &= carry_over(&from, &to);
        }
    }
    all
}

/// Where the runtime's zip is downloaded to, named by its SHA-256, and kept
/// until it is unpacked: a download cut off goes on from where it was.
pub fn download_dir(root: &Path) -> PathBuf {
    runtime_dir(root).with_extension("download")
}

/// The SHA-256 of the file at `path`, read a piece at a time.
fn sha256_of(path: &Path) -> std::io::Result<[u8; 32]> {
    use sha2::Digest as _;
    let mut hash = sha2::Sha256::new();
    std::io::copy(&mut std::fs::File::open(path)?, &mut hash)?;
    Ok(hash.finalize().into())
}

/// Whether the downloaded zip at `zip` is the one whose SHA-256 the release
/// gave. One that is not is thrown away, to be got again whole.
pub fn check_download(zip: &Path, sha256: &[u8; 32]) -> Result<(), String> {
    let got = sha256_of(zip).map_err(|e| format!("{}: {e}", zip.display()))?;
    if got == *sha256 {
        return Ok(());
    }
    let _ = std::fs::remove_file(zip);
    Err(format!(
        "{}: its SHA-256 is {}, not {}",
        zip.display(),
        hex(&got),
        hex(sha256)
    ))
}

/// What a server sends when asked for a file's bytes from some point on.
pub enum Answer {
    /// Those bytes, of a file `size` long when it says.
    From {
        size: Option<u64>,
        body: Box<dyn std::io::Read>,
    },
    /// The whole file from its start, as a server that takes no ranges
    /// sends it, `size` long when it says.
    Whole {
        size: Option<u64>,
        body: Box<dyn std::io::Read>,
    },
    /// Nothing: the file ends there.
    Past,
}

/// How long a download goes without a byte before it is given up, and how
/// long it may take in all: slow is fine, stopped is not.
pub const STALL: Duration = Duration::from_secs(60);
pub const DOWNLOAD_CAP: Duration = Duration::from_secs(30 * 60);
/// The most a download may be.
const DOWNLOAD_MAX: u64 = 256 * 1024 * 1024;
/// How much of the file each request asks for. A request that has not
/// brought it all within `STALL` stops, and the next goes on from there.
const CHUNK: u64 = 4 * 1024 * 1024;
const RETRY_PAUSE: Duration = Duration::from_secs(2);

/// Downloads into the file at `path`, going on from what it already holds,
/// a piece at a time: `open` asks for the bytes from a point on. Gives up
/// once no byte came for `stall`, or it took `cap` in all. Returns how big
/// the file is.
pub fn download(
    path: &Path,
    open: &mut dyn FnMut(u64) -> Result<Answer, String>,
    report: &mut dyn FnMut(u64, Option<u64>),
    stall: Duration,
    cap: Duration,
) -> Result<u64, String> {
    let io = |e: std::io::Error| format!("{}: {e}", path.display());
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(path)
        .map_err(io)?;
    let mut got = file.metadata().map_err(io)?.len();
    let began = Instant::now();
    let mut heard = Instant::now();
    loop {
        let before = got;
        let answer = open(got);
        let why = match take(&mut file, &mut got, answer, report) {
            Ok(true) => return Ok(got),
            Ok(false) => None,
            Err(Taken::Card(e)) => return Err(io(e)),
            Err(Taken::Server(e)) => Some(e),
        };
        if got != before {
            heard = Instant::now();
        }
        if began.elapsed() >= cap {
            return Err(format!("{got} bytes in {} s, too slow", cap.as_secs()));
        }
        if got == before {
            let waited = heard.elapsed();
            if waited >= stall {
                return Err(why.unwrap_or_else(|| format!("nothing for {} s", waited.as_secs())));
            }
            std::thread::sleep(RETRY_PAUSE.min(stall - waited));
        }
    }
}

/// Why a piece of a download did not come in.
enum Taken {
    /// Writing it on the card failed: no use asking for it again.
    Card(std::io::Error),
    Server(String),
}

/// Writes what `answer` brings into `file` at `got`, true once that is all
/// of it.
fn take(
    file: &mut std::fs::File,
    got: &mut u64,
    answer: Result<Answer, String>,
    report: &mut dyn FnMut(u64, Option<u64>),
) -> Result<bool, Taken> {
    use std::io::{Read as _, Seek as _, Write as _};

    let (size, mut body, whole) = match answer.map_err(Taken::Server)? {
        Answer::Past if *got > 0 => return Ok(true),
        Answer::Past => return Err(Taken::Server("an empty file".into())),
        Answer::From { size, body } => (size, body, false),
        Answer::Whole { size, body } => {
            file.set_len(0).map_err(Taken::Card)?;
            *got = 0;
            (size, body, true)
        }
    };
    file.seek(std::io::SeekFrom::Start(*got))
        .map_err(Taken::Card)?;
    let mut buf = vec![0u8; 64 * 1024];
    loop {
        let n = match body.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => n,
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(Taken::Server(e.to_string())),
        };
        if *got + n as u64 > DOWNLOAD_MAX {
            return Err(Taken::Server("too big".into()));
        }
        file.write_all(&buf[..n]).map_err(Taken::Card)?;
        *got += n as u64;
        report(*got, size);
    }
    Ok(match size {
        Some(size) => *got >= size,
        // A whole file without a size is all there is once it ends; a
        // piece of one is asked on from until the server has no more.
        None => whole,
    })
}

/// "bytes 100-199/37450464": where the bytes sent start, and how big the
/// whole file is, when the server says.
pub fn parse_content_range(value: &str) -> Option<(u64, Option<u64>)> {
    let (span, size) = value.trim().strip_prefix("bytes ")?.split_once('/')?;
    let (start, _) = span.split_once('-')?;
    Some((start.trim().parse().ok()?, size.trim().parse().ok()))
}

/// Asks `url` for its bytes from `from` on, a `CHUNK` at a time. GitHub
/// sends a release's files from a server that takes ranges.
fn open_from(agent: &ureq::Agent, url: &str, from: u64) -> Result<Answer, String> {
    let asked = agent
        .get(url)
        .header("Range", format!("bytes={from}-{}", from + CHUNK - 1))
        .call();
    let response = match asked {
        Ok(response) => response,
        Err(ureq::Error::StatusCode(416)) => return Ok(Answer::Past),
        Err(e) => return Err(e.to_string()),
    };
    let status = response.status().as_u16();
    let range = response
        .headers()
        .get("content-range")
        .and_then(|v| v.to_str().ok())
        .and_then(parse_content_range);
    let length = response.body().content_length();
    let body = |limit: u64| -> Box<dyn std::io::Read> {
        Box::new(
            response
                .into_body()
                .into_with_config()
                .limit(limit)
                .reader(),
        )
    };
    match (status, range) {
        (206, Some((start, size))) if start == from => Ok(Answer::From {
            size,
            body: body(CHUNK + 1),
        }),
        (206, _) => Err(format!("{url}: not the bytes from {from}")),
        (200, _) => Ok(Answer::Whole {
            size: length,
            body: body(DOWNLOAD_MAX),
        }),
        (status, _) => Err(format!("{url}: {status}")),
    }
}

/// The SHA-256 the release gives of the zip at `url`.
fn fetch_checksum(agent: &ureq::Agent, url: &str) -> Result<[u8; 32], String> {
    let url = checksum_url(url);
    let text = agent
        .get(&url)
        .call()
        .map_err(|e| format!("{url}: {e}"))?
        .into_body()
        .into_with_config()
        .limit(4096)
        .read_to_string()
        .map_err(|e| format!("{url}: {e}"))?;
    parse_checksum(&text).ok_or_else(|| format!("{url}: no SHA-256 in it"))
}

/// Throws away every download in `dir` but `keep`: one of another zip is no
/// use to go on with.
fn tidy_downloads(dir: &Path, keep: &Path) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for path in entries.filter_map(|e| e.ok().map(|e| e.path())) {
        if path != keep {
            let _ = std::fs::remove_file(&path);
        }
    }
}

/// Getting the runtime, on a thread of its own: download, then unpack.
pub struct Fetch {
    job: Option<std::thread::JoinHandle<Result<usize, String>>>,
    progress: std::sync::Arc<Progress>,
}

/// How far a `Fetch` is, as its thread says it.
#[derive(Default)]
struct Progress {
    got: AtomicU64,
    size: AtomicU64,
    unpacked: AtomicU64,
    entries: AtomicU64,
    /// Set once what was unpacked is on the card, not only in memory.
    written_out: std::sync::atomic::AtomicBool,
}

/// How much of the checking pass the unpacking is: the rest is waiting for
/// it to be on the card.
const UNPACK_SHARE: f32 = 0.85;

/// What a download of unknown size counts as half: the runtime is about this.
const SIZE_GUESS: f32 = 36.0 * 1024.0 * 1024.0;

impl Fetch {
    pub fn start(root: PathBuf) -> Fetch {
        let progress = std::sync::Arc::new(Progress::default());
        let shared = progress.clone();
        let job = std::thread::Builder::new()
            .name("slot-ports-runtime".into())
            .spawn(move || fetch_runtime(&root, &shared))
            .map_err(|e| eprintln!("slot: ports: {e}"))
            .ok();
        Fetch { job, progress }
    }

    /// How much of the download is in, 0 to 1, and then how much of it is
    /// unpacked.
    pub fn progress(&self) -> (f32, f32) {
        let p = &self.progress;
        let got = p.got.load(Ordering::Relaxed) as f32;
        let size = p.size.load(Ordering::Relaxed) as f32;
        let written = match size > 0.0 {
            true => (got / size).min(1.0),
            false => 1.0 - (-got / SIZE_GUESS * std::f32::consts::LN_2).exp(),
        };
        let entries = p.entries.load(Ordering::Relaxed);
        let verified = match (entries, p.written_out.load(Ordering::Relaxed)) {
            (0, _) => 0.0,
            (_, true) => 1.0,
            (n, false) => {
                UNPACK_SHARE * (p.unpacked.load(Ordering::Relaxed) as f32 / n as f32).min(1.0)
            }
        };
        match entries {
            0 => (written, 0.0),
            _ => (1.0, verified.max(f32::EPSILON)),
        }
    }

    /// How it went, once it has: the files unpacked, or why not.
    pub fn finished(&mut self) -> Option<Result<usize, String>> {
        if self.job.as_ref().is_some_and(|j| !j.is_finished()) {
            return None;
        }
        Some(match self.job.take() {
            Some(job) => job
                .join()
                .unwrap_or_else(|_| Err("the download stopped".into())),
            None => Err("the download did not start".into()),
        })
    }
}

fn fetch_runtime(root: &Path, progress: &Progress) -> Result<usize, String> {
    use crate::update;

    // The release is on HTTPS, which a clock years out cannot check.
    if update::clock_is_wrong(update::now_unix()) {
        return Err("the clock is wrong".into());
    }
    update::wait_online().map_err(|e| format!("offline: {e:?}"))?;
    // Each request of the download stops after `STALL`, and the next goes
    // on from where it did.
    let agent = update::agent(STALL);
    // slot_modded: the pinned runtime and its built-in SHA-256, or a mirror's
    // zip and the SHA-256 beside it.
    let (url, pinned) = match std::env::var(RELEASES_VAR) {
        Ok(releases) => (url_at(&releases), None),
        Err(_) => (runtime_url(), parse_checksum(RUNTIME_SHA256)),
    };
    let downloads = download_dir(root);
    eprintln!("slot: ports: getting the runtime from {url}");
    let sum = match pinned {
        Some(sum) => sum,
        None => fetch_checksum(&agent, &url).inspect_err(|e| eprintln!("slot: ports: {e}"))?,
    };
    let zip = downloads.join(format!("{}.zip", hex(&sum)));
    let _ = std::fs::create_dir_all(&downloads);
    tidy_downloads(&downloads, &zip);
    let mut report = |got: u64, size: Option<u64>| {
        progress.got.store(got, Ordering::Relaxed);
        progress.size.store(size.unwrap_or(0), Ordering::Relaxed);
    };
    let downloaded = download(
        &zip,
        &mut |from| open_from(&agent, &url, from),
        &mut report,
        STALL,
        DOWNLOAD_CAP,
    )
    .and_then(|_| check_download(&zip, &sum));
    if let Err(e) = downloaded {
        let why = format!("{url}: {e}");
        eprintln!("slot: ports: {why}");
        return Err(why);
    }
    let file = std::fs::File::open(&zip).map_err(|e| format!("{}: {e}", zip.display()))?;
    // The card takes a while to write it all: unpacking waits for that
    // here, not where slot next saves something and would stall as the
    // cart goes in.
    let files = unpack_runtime_from(root, std::io::BufReader::new(file), &mut |done, of| {
        progress.entries.store(of as u64, Ordering::Relaxed);
        progress.unpacked.store(done as u64, Ordering::Relaxed);
    })?;
    eprintln!("slot: ports: runtime unpacked, {files} files");
    let _ = std::fs::remove_dir_all(&downloads);
    progress.written_out.store(true, Ordering::Relaxed);
    Ok(files)
}

#[cfg(unix)]
pub use group::{
    drain, forget_group, group_path, reap_orphan, record_group, running, Quitting, QUIT_GRACE,
};
#[cfg(unix)]
pub use runner::play;

/// A port runs in a process group of its own: its script's bash leads it,
/// with the game, gptokeyb and whatever else the script starts.
#[cfg(unix)]
mod group {
    use std::path::{Path, PathBuf};
    use std::time::{Duration, Instant};

    /// How long a port has to quit once asked, before it is killed: for the
    /// game to save and its script to tidy up after it.
    pub const QUIT_GRACE: Duration = Duration::from_secs(3);
    /// How long what a script left running has to go once the script ended.
    const LEFT_GRACE: Duration = Duration::from_secs(1);
    /// How long to wait for a killed group to be gone.
    const KILLED_WAIT: Duration = Duration::from_millis(500);
    const POLL: Duration = Duration::from_millis(20);

    /// What is asked to quit is the game, and not the shells that run it:
    /// a script that is signalled stops at once, without its own tidying up
    /// after the game (unmounting the runtimes it mounted, `pm_finish`).
    /// Nor `tee`, which ports log through: the script writing on after it
    /// went would die of a broken pipe. Both end by themselves once the game
    /// has.
    const SPARED: &[&str] = &["bash", "sh", "dash", "ash", "tee"];

    pub fn signal(pgid: libc::pid_t, sig: libc::c_int) {
        unsafe { libc::kill(-pgid, sig) };
    }

    /// A process in a group: its pid, its name, and whether it is only a
    /// zombie no one has reaped yet.
    struct Member {
        pid: libc::pid_t,
        comm: String,
        zombie: bool,
    }

    /// What is in the group `pgid`, from /proc. `None` without /proc.
    fn members(pgid: libc::pid_t) -> Option<Vec<Member>> {
        let dir = std::fs::read_dir("/proc").ok()?;
        let mut found = Vec::new();
        for entry in dir.filter_map(Result::ok) {
            let Some(pid) = entry.file_name().to_str().and_then(|n| n.parse().ok()) else {
                continue;
            };
            let Ok(stat) = std::fs::read_to_string(entry.path().join("stat")) else {
                continue;
            };
            // "pid (comm) state ppid pgrp ...": the name may hold anything,
            // parentheses too, so it ends at the last one.
            let (Some(open), Some(close)) = (stat.find('('), stat.rfind(')')) else {
                continue;
            };
            let mut rest = stat[close + 1..].split_whitespace();
            let state = rest.next().unwrap_or("");
            let pgrp = rest.nth(1).and_then(|p| p.parse::<libc::pid_t>().ok());
            if pgrp == Some(pgid) {
                found.push(Member {
                    pid,
                    comm: stat[open + 1..close].to_string(),
                    zombie: state == "Z",
                });
            }
        }
        Some(found)
    }

    /// Whether anything of the group `pgid` still runs. A zombie does not:
    /// once its script is gone, what it left is reaped by whoever took it.
    pub fn running(pgid: libc::pid_t) -> bool {
        if unsafe { libc::kill(-pgid, 0) } != 0 {
            return false;
        }
        members(pgid).is_none_or(|m| m.iter().any(|m| !m.zombie))
    }

    /// The port in the group `pgid`, asked to quit: it has `grace` to, and
    /// is killed after, once.
    pub struct Quitting {
        pgid: libc::pid_t,
        at: Instant,
        grace: Duration,
        killed: Option<Instant>,
    }

    impl Quitting {
        /// Asks the port to quit: SIGTERM to all of the group but its
        /// shells and `tee`, or to all of it when there is nothing else.
        pub fn begin(pgid: libc::pid_t, grace: Duration) -> Quitting {
            signal(pgid, libc::SIGCONT);
            let games: Vec<libc::pid_t> = members(pgid)
                .unwrap_or_default()
                .into_iter()
                .filter(|m| !m.zombie && !SPARED.contains(&m.comm.as_str()))
                .map(|m| m.pid)
                .collect();
            match games.is_empty() {
                true => signal(pgid, libc::SIGTERM),
                false => {
                    for pid in games {
                        unsafe { libc::kill(pid, libc::SIGTERM) };
                    }
                }
            }
            Quitting {
                pgid,
                at: Instant::now(),
                grace,
                killed: None,
            }
        }

        /// `begin` with slot's grace.
        pub fn asked(pgid: libc::pid_t) -> Quitting {
            Quitting::begin(pgid, QUIT_GRACE)
        }

        /// Kills the group once its grace is over. Returns whether it did
        /// so now; it does only once.
        pub fn tick(&mut self) -> bool {
            if self.killed.is_some() || self.at.elapsed() < self.grace {
                return false;
            }
            eprintln!("slot: ports: did not quit, killing it");
            signal(self.pgid, libc::SIGKILL);
            self.killed = Some(Instant::now());
            true
        }

        /// Whether it had to be killed.
        pub fn killed(&self) -> bool {
            self.killed.is_some()
        }
    }

    /// Once the script of the group `pgid` has ended, waits for the rest of
    /// the group to go, as long as `quitting` grants, and kills it after.
    /// Without, the script ended by itself: what it left running, gptokeyb
    /// as often as not, is asked to quit now and has a moment to.
    pub fn drain(pgid: libc::pid_t, quitting: Option<&mut Quitting>) {
        let mut left;
        let quitting = match quitting {
            Some(q) => q,
            None => {
                if !running(pgid) {
                    return;
                }
                signal(pgid, libc::SIGCONT);
                signal(pgid, libc::SIGTERM);
                left = Quitting {
                    pgid,
                    at: Instant::now(),
                    grace: LEFT_GRACE,
                    killed: None,
                };
                &mut left
            }
        };
        while running(pgid) {
            quitting.tick();
            if quitting.killed.is_some_and(|at| at.elapsed() > KILLED_WAIT) {
                eprintln!("slot: ports: its group is still there after being killed");
                return;
            }
            std::thread::sleep(POLL);
        }
    }

    /// Where slot notes the group of the port it is running, so that a slot
    /// started again after it died stops a port left running without it,
    /// holding the screen, the sound and the buttons.
    pub fn group_path() -> PathBuf {
        PathBuf::from("/tmp/slot-port-group")
    }

    pub fn record_group(path: &Path, pgid: libc::pid_t) {
        if let Err(e) = std::fs::write(path, format!("{pgid}\n")) {
            eprintln!("slot: ports: {}: {e}", path.display());
        }
    }

    pub fn forget_group(path: &Path) {
        let _ = std::fs::remove_file(path);
    }

    /// Run as slot starts: stops the port a slot before this one left
    /// running, as `record_group` noted it, if it still runs and is a port,
    /// one with slot's environment. Returns whether there was one.
    pub fn reap_orphan(path: &Path) -> bool {
        let Ok(text) = std::fs::read_to_string(path) else {
            return false;
        };
        forget_group(path);
        let Ok(pgid) = text.trim().parse::<libc::pid_t>() else {
            return false;
        };
        if pgid <= 1 || pgid == unsafe { libc::getpgrp() } || !running(pgid) {
            return false;
        }
        let a_port = members(pgid).unwrap_or_default().iter().any(|m| {
            std::fs::read(format!("/proc/{}/environ", m.pid)).is_ok_and(|env| {
                env.split(|&b| b == 0)
                    .any(|v| v.starts_with(b"SLOT_PORT_MESSAGE="))
            })
        });
        if !a_port {
            return false;
        }
        eprintln!("slot: ports: a port was left running, stopping it");
        drain(pgid, Some(&mut Quitting::asked(pgid)));
        true
    }
}

#[cfg(unix)]
mod runner {
    use std::fs::File;
    use std::io::Read;
    use std::os::unix::io::AsRawFd;
    use std::os::unix::process::CommandExt;
    use std::path::{Path, PathBuf};
    use std::process::{Child, Command, Stdio};
    use std::time::{Duration, Instant};

    use slot_input::{Action, Btn, Gestures, Millis, RawEvent};
    use slot_power::Platform as _;
    use slot_store::SlotState;

    use super::fb::{power_off, Still};
    use super::group::signal;
    use super::levels::{output_volume, Levels};
    use super::*;
    use crate::input::evdev::{decode, Hat, Keymap, EVENT_BYTES, EV_SW, SW_LID};

    const DEV: &str = "/dev/input";
    const SYS: &str = "/sys/class/input";
    const PSY: &str = "/sys/class/power_supply";
    const DISP: &str = "/sys/class/disp/disp/attr";
    const LINEOUT: &str = "lineout volume";
    const SAVE_AFTER_MS: Millis = 1000;

    /// Plays the port `script` and returns once it has quit, with the line
    /// out and the display engine as they were, and how it ended. slot_modded:
    /// `extra` is set for it too, as gen1recomp's `POKEPORT_OPEN_IMPORT`.
    /// `seated` is the frame slot showed with the cart in the slot and the
    /// screen still off: leaving the port powers off into it, as leaving a
    /// game does, and slot ejects the cart from it.
    pub fn play(
        root: &Path,
        script: &Path,
        extra: &[(String, String)],
        seated: Option<Still>,
    ) -> Played {
        if !installed(root) {
            eprintln!("slot: ports: no runtime in {}", runtime_dir(root).display());
            Message::default().last_say("The ports runtime is not on the card.");
            if let Some(s) = &seated {
                s.show();
            }
            return Played::NotStarted;
        }
        let _ = std::fs::create_dir_all(home_dir(root));
        if restore_control(root) > 0 {
            eprintln!("slot: ports: PortMaster had replaced slot's control.txt, put it back");
        }
        if is_portmaster(script) {
            wait_online(root);
        }
        let keymap = Keymap::of_system();
        let mappings = super::pads::controller_mappings(keymap, Path::new(DEV), Path::new(SYS));
        let pads = super::pads::joystick_devices(keymap, Path::new(DEV), Path::new(SYS));
        let mut platform = slot_power::DevicePlatform::new(root.to_path_buf());
        let mut state = slot_store::read_slot_state(root);
        let screen = Screen::take();
        let sound = Sound::take();
        screen.apply(&state);
        sound.apply(&state, platform.headphones());

        let mut command = Command::new(bash(root));
        command
            .arg(script)
            .current_dir(ports_dir(root))
            .env_remove("LD_PRELOAD")
            .env_remove("LD_LIBRARY_PATH")
            .envs(environment(root, &mappings, &pads))
            .envs(extra.iter().map(|(k, v)| (k.as_str(), v.as_str())))
            .stdin(Stdio::null())
            // Its own group, so sleep, waking and quitting reach the game
            // and gptokeyb as well as the script.
            .process_group(0);
        if let Some(log) = log_file(root) {
            if let Ok(err) = log.try_clone() {
                command.stderr(err);
            }
            command.stdout(log);
        }
        eprintln!("slot: ports: {}", script.display());
        let _ = std::fs::remove_file(message_path());
        // The loading screen, to tell later whether the port ever drew.
        let loading = Still::take();
        let mut message = Message::default();
        let mut child = match command.spawn() {
            Ok(child) => child,
            Err(e) => {
                eprintln!("slot: ports: {}: {e}", bash(root).display());
                message.last_say(&format!("The port could not start: {e}"));
                if let Some(s) = &seated {
                    s.show();
                }
                screen.restore();
                sound.restore();
                return Played::NotStarted;
            }
        };
        let pgid = child.id() as libc::pid_t;
        record_group(&group_path(), pgid);
        let Ended {
            status,
            powered_off,
            slept_off,
            mut quitting,
        } = watch(
            &mut child,
            pgid,
            keymap,
            &mut platform,
            root,
            &mut state,
            &screen,
            &sound,
            seated.as_ref(),
            &mut message,
        );
        // gptokeyb and whatever else the script left running go with it,
        // and a port asked to quit has the rest of its grace to.
        drain(pgid, quitting.as_mut());
        forget_group(&group_path());
        eprintln!("slot: ports: exited {status}");
        // It stopped before it showed anything, and said nothing about why:
        // show what it last printed, as a crash or a missing library. Not
        // when it was asked to stop before it got that far.
        let drew = match (&loading, Still::take()) {
            (Some(loading), Some(now)) => !loading.same(&now),
            _ => true,
        };
        if !powered_off && quitting.is_none() && !drew && message.shown.is_none() {
            let words = log_tail(&log_path(root))
                .and_then(|log| last_words(&log))
                .unwrap_or_else(|| "It stopped before it started.".into());
            eprintln!("slot: ports: it stopped saying: {words}");
            message.last_say(&words);
        }
        // slot_modded: slept long enough, the console powers off with the
        // screen as it is, off.
        if slept_off {
            screen.restore();
            sound.restore();
            save_state(root, &state);
            return Played::SleptOff;
        }
        if let Some(s) = &seated {
            match (powered_off, Still::take()) {
                // Already powered off into the seated cart: put it back
                // over anything the port drew on its way out.
                (true, _) | (false, None) => s.show(),
                // The port quit by itself: power its last frame off now.
                (false, Some(game)) => power_off(&game, s),
            }
        }
        screen.restore();
        sound.restore();
        platform.set_backlight(state.brightness + 1);
        save_state(root, &state);
        Played::Quit
    }

    /// How long PortMaster waits for the network slot holds for it: about
    /// as long as joining a saved network and getting a lease take.
    const ONLINE_WAIT: Duration = Duration::from_secs(15);
    /// A wait shorter than this goes unsaid.
    const ONLINE_QUIET: Duration = Duration::from_millis(500);
    const JOINING: &str = "Joining Wi-Fi for PortMaster. B starts it offline.";

    /// PortMaster looks for the network once, as it starts, and stays
    /// offline if it is not there yet: wait for it, while the seated cart
    /// is on screen, unless slot has no network to join. A wait that goes
    /// on says so over the cart, and B ends it.
    fn wait_online(root: &Path) {
        let state = slot_store::read_slot_state(root);
        if state.wifi_off || !crate::update::wifi_conf(root) {
            return;
        }
        let began = Instant::now();
        let keymap = Keymap::of_system();
        let files: Vec<File> = keymap
            .pick_devices(Path::new(DEV), Path::new(SYS))
            .iter()
            .filter_map(|n| File::open(n).ok())
            .collect();
        for f in &files {
            set_nonblocking(f);
        }
        let mut under: Option<Option<Still>> = None;
        let how = loop {
            if crate::wifi::online() {
                break "online";
            }
            let waited = began.elapsed();
            if waited >= ONLINE_WAIT {
                break "starting PortMaster offline, no network yet";
            }
            if waited >= ONLINE_QUIET && under.is_none() {
                let still = Still::take();
                if let Some(s) = &still {
                    s.drawn(|rows, stride, w, h| {
                        crate::boot_screen::message_into(rows, stride, w, h, JOINING)
                    })
                    .show();
                }
                under = Some(still);
            }
            if pressed(&files, keymap, Btn::B) {
                break "starting PortMaster offline, as B asked";
            }
        };
        if let Some(Some(s)) = &under {
            s.show();
        }
        eprintln!("slot: ports: {how} after {:?}", began.elapsed());
    }

    /// Whether `btn` went down on any of `files` within the next 50 ms.
    fn pressed(files: &[File], keymap: Keymap, btn: Btn) -> bool {
        let mut fds: Vec<libc::pollfd> = files
            .iter()
            .map(|f| libc::pollfd {
                fd: f.as_raw_fd(),
                events: libc::POLLIN,
                revents: 0,
            })
            .collect();
        let ready = unsafe { libc::poll(fds.as_mut_ptr(), fds.len() as libc::nfds_t, 50) };
        if ready <= 0 {
            return false;
        }
        let mut buf = [0u8; EVENT_BYTES * 16];
        fds.iter()
            .zip(files)
            .filter(|(fd, _)| fd.revents & libc::POLLIN != 0)
            .any(|(_, mut file)| match file.read(&mut buf) {
                Ok(read) => buf[..read]
                    .chunks_exact(EVENT_BYTES)
                    .filter_map(decode)
                    .any(|ev| keymap.to_raw(ev) == Some(RawEvent::Down(btn))),
                Err(_) => false,
            })
    }

    /// The port's output, `log_path`, emptied for it. It appends, so that
    /// `cap_log` can cut it back while it plays.
    fn log_file(root: &Path) -> Option<File> {
        let _ = std::fs::create_dir_all(crate::root::logs_dir(root));
        std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(log_path(root))
            .and_then(|log| log.set_len(0).map(|()| log))
            .map_err(|e| eprintln!("slot: ports: log: {e}"))
            .ok()
    }

    /// How often the log is looked at while the port plays.
    const LOG_CHECK: Duration = Duration::from_secs(1);

    /// A port's message on its loading screen: shown when the port gives
    /// one, taken off again when it closes it.
    #[derive(Default)]
    struct Message {
        shown: Option<String>,
        /// The screen as it was before the message: the loading screen.
        under: Option<Still>,
    }

    /// How long a port's last words stay up when it stopped before it drew.
    const LAST_WORDS: Duration = Duration::from_secs(5);

    impl Message {
        fn follow(&mut self, path: &Path) {
            let now = read_message(path);
            if now != self.shown {
                self.say(now);
            }
        }

        /// Says `text` and leaves it up a while, as the last thing before
        /// slot is back.
        fn last_say(&mut self, text: &str) {
            self.say(Some(text.to_string()));
            if self.under.is_some() {
                std::thread::sleep(LAST_WORDS);
            }
        }

        fn say(&mut self, now: Option<String>) {
            match &now {
                Some(text) => {
                    if self.under.is_none() {
                        self.under = Still::take();
                    }
                    if let Some(under) = &self.under {
                        eprintln!("slot: ports: the port says: {text}");
                        under
                            .drawn(|rows, stride, w, h| {
                                crate::boot_screen::message_into(rows, stride, w, h, text)
                            })
                            .show();
                    }
                }
                None => {
                    if let Some(under) = &self.under {
                        under.show();
                    }
                }
            }
            self.shown = now;
        }
    }

    /// How a port ended: bash's exit code, whether it already powered off
    /// into the seated cart, whether it was quit for sleeping long enough,
    /// and whether it was asked to quit.
    struct Ended {
        status: i32,
        powered_off: bool,
        slept_off: bool,
        quitting: Option<Quitting>,
    }

    /// Waits for the port's script, reading the buttons it leaves alone, as
    /// slot-pico's PICO-8 runner does: holding MENU asks it to quit,
    /// POWER and the lid stop it with the screen off, and the volume keys
    /// and the brightness and blue light shortcuts work as in slot.
    #[allow(clippy::too_many_arguments)]
    fn watch(
        child: &mut Child,
        pgid: libc::pid_t,
        keymap: Keymap,
        platform: &mut slot_power::DevicePlatform,
        root: &Path,
        state: &mut SlotState,
        screen: &Screen,
        sound: &Sound,
        seated: Option<&Still>,
        message: &mut Message,
    ) -> Ended {
        let mut powered_off = false;
        let mut slept_off = false;
        let nodes: Vec<PathBuf> = keymap.pick_devices(Path::new(DEV), Path::new(SYS));
        let files: Vec<File> = nodes.iter().filter_map(|n| File::open(n).ok()).collect();
        for f in &files {
            set_nonblocking(f);
        }
        let mut hats: Vec<Hat> = files.iter().map(|_| Hat::new(keymap)).collect();
        let hall = crate::input::device::find_hall(Path::new(PSY));
        let mut lid_shut: Option<bool> = None;
        let mut sleep = Sleep {
            pgid,
            asleep: false,
            since: None,
        };
        let mut gestures = Gestures::new();
        gestures.set_entries(
            crate::input::Table::new(
                &slot_store::read_controls(root),
                &slot_store::read_shortcuts(root),
                &slot_store::read_carousel(root),
            )
            .entries(),
        );
        let mut levels = Levels::default();
        let mut unsaved: Option<Millis> = None;
        let mut quitting: Option<Quitting> = None;
        let began = Instant::now();
        let mut log_checked = began;
        let mut buf = [0u8; EVENT_BYTES * 16];
        loop {
            if let Ok(Some(status)) = child.try_wait() {
                return Ended {
                    status: status.code().unwrap_or(-1),
                    powered_off,
                    slept_off,
                    quitting,
                };
            }
            if !sleep.asleep && quitting.is_none() {
                message.follow(&message_path());
            }
            if let Some(q) = &mut quitting {
                q.tick();
            }
            // slot_modded: asleep long enough, the port is asked to quit, so
            // it can save, and the console powers off after it, before
            // lid.sh powers it off with the port stopped. The screen stays
            // off, and the lid or POWER no longer wake it.
            if let Some(since) = sleep.since {
                if quitting.is_none() && slept_long_enough(since.elapsed(), state.lid_off_min) {
                    eprintln!(
                        "slot: ports: asleep {} min, quitting to power off",
                        since.elapsed().as_secs() / 60
                    );
                    quitting = Some(Quitting::asked(pgid));
                    slept_off = true;
                }
            }
            if log_checked.elapsed() >= LOG_CHECK {
                log_checked = Instant::now();
                if cap_log(&log_path(root), LOG_CAP) {
                    eprintln!("slot: ports: its log grew past {LOG_CAP} bytes, cut it back");
                }
            }
            // A port quitting is not put to sleep: stopped, it could not
            // save in its grace.
            if let Some(shut) = hall.as_deref().and_then(read_hall) {
                if lid_moved(&mut lid_shut, shut) && quitting.is_none() {
                    sleep.set(shut, platform, state);
                }
            }
            let mut fds: Vec<libc::pollfd> = files
                .iter()
                .map(|f| libc::pollfd {
                    fd: f.as_raw_fd(),
                    events: libc::POLLIN,
                    revents: 0,
                })
                .collect();
            let ready = unsafe { libc::poll(fds.as_mut_ptr(), fds.len() as libc::nfds_t, 50) };
            let now = began.elapsed().as_millis() as Millis;
            let mut actions = gestures.tick(now);
            for (i, fd) in fds.iter().enumerate().filter(|_| ready > 0) {
                if fd.revents & libc::POLLIN == 0 {
                    continue;
                }
                let Ok(read) = (&files[i]).read(&mut buf) else {
                    continue;
                };
                for ev in buf[..read].chunks_exact(EVENT_BYTES).filter_map(decode) {
                    if ev.kind == EV_SW && ev.code == SW_LID {
                        let shut = ev.value != 0;
                        if lid_moved(&mut lid_shut, shut) && quitting.is_none() {
                            sleep.set(shut, platform, state);
                        }
                        continue;
                    }
                    let raws = match hats[i].takes(ev) {
                        true => hats[i].feed(ev),
                        false => keymap.to_raw(ev).into_iter().collect(),
                    };
                    for raw in raws {
                        if raw == RawEvent::Down(Btn::Power) {
                            if quitting.is_none() {
                                sleep.set(!sleep.asleep, platform, state);
                            }
                            continue;
                        }
                        actions.extend(gestures.feed(raw, now));
                    }
                }
            }
            if let Some(at) = unsaved {
                if now.saturating_sub(at) >= SAVE_AFTER_MS {
                    save_state(root, state);
                    unsaved = None;
                }
            }
            if sleep.asleep || quitting.is_some() {
                continue;
            }
            for action in actions {
                if action == Action::Eject {
                    eprintln!("slot: ports: back to slot");
                    // Stopped, so its last frame stays put while it powers
                    // off into the seated cart, as a game's does.
                    if let Some(s) = seated {
                        signal(pgid, libc::SIGSTOP);
                        match Still::take() {
                            Some(game) => power_off(&game, s),
                            None => s.show(),
                        }
                        powered_off = true;
                    }
                    // The game is asked, and the script lives on to tidy up
                    // after it: see `Quitting`.
                    quitting = Some(Quitting::asked(pgid));
                    break;
                }
                let headphones = platform.headphones();
                if levels.act(state, headphones, action, now).is_some() {
                    platform.set_backlight(state.brightness + 1);
                    screen.apply(state);
                    sound.apply(state, headphones);
                    unsaved = Some(now);
                }
            }
        }
    }

    /// The port asleep: stopped, all of its group, with the screen off,
    /// since when.
    struct Sleep {
        pgid: libc::pid_t,
        asleep: bool,
        since: Option<Instant>,
    }

    impl Sleep {
        fn set(
            &mut self,
            asleep: bool,
            platform: &mut slot_power::DevicePlatform,
            state: &SlotState,
        ) {
            if asleep == self.asleep {
                return;
            }
            self.asleep = asleep;
            self.since = asleep.then(Instant::now);
            eprintln!("slot: ports: {}", if asleep { "sleep" } else { "wake" });
            match asleep {
                true => {
                    signal(self.pgid, libc::SIGSTOP);
                    platform.set_backlight(0);
                }
                false => {
                    platform.set_backlight(state.brightness + 1);
                    signal(self.pgid, libc::SIGCONT);
                }
            }
        }
    }

    fn save_state(root: &Path, state: &SlotState) {
        if let Err(e) = slot_store::write_slot_state(root, state) {
            eprintln!("slot: ports: could not save volume and brightness: {e}");
        }
    }

    /// The SP-style hall sensor: 0 is shut, 1 is open.
    fn read_hall(path: &Path) -> Option<bool> {
        match std::fs::read_to_string(path).ok()?.trim() {
            "0" => Some(true),
            "1" => Some(false),
            _ => None,
        }
    }

    /// Whether the lid has moved since it was last seen; shut when first
    /// seen counts too.
    fn lid_moved(seen: &mut Option<bool>, shut: bool) -> bool {
        let was = seen.replace(shut);
        was.is_some_and(|w| w != shut) || (was.is_none() && shut)
    }

    fn set_nonblocking(file: &File) {
        let fd = file.as_raw_fd();
        unsafe {
            let flags = libc::fcntl(fd, libc::F_GETFL);
            libc::fcntl(fd, libc::F_SETFL, flags | libc::O_NONBLOCK);
        }
    }

    /// The display engine's colour temperature and brightness, as they were
    /// before the port, put back after it.
    struct Screen {
        temperature: Option<String>,
        bright: Option<String>,
    }

    impl Screen {
        fn take() -> Screen {
            Screen {
                temperature: read_attr("color_temperature"),
                bright: read_attr("enhance_bright"),
            }
        }

        fn apply(&self, state: &SlotState) {
            write_attr(
                "color_temperature",
                &colour_temperature(state.blue_light).to_string(),
            );
            write_attr("enhance_bright", &enhance_bright(state.dim).to_string());
        }

        fn restore(&self) {
            if let Some(t) = &self.temperature {
                write_attr("color_temperature", t);
            }
            if let Some(b) = &self.bright {
                write_attr("enhance_bright", b);
            }
        }
    }

    /// The first number in a display engine attribute: `enhance_bright`
    /// reads back as "50 50".
    fn read_attr(name: &str) -> Option<String> {
        let text = std::fs::read_to_string(Path::new(DISP).join(name)).ok()?;
        text.split_whitespace().next().map(str::to_string)
    }

    fn write_attr(name: &str, value: &str) {
        if let Err(e) = std::fs::write(Path::new(DISP).join(name), value) {
            eprintln!("slot: ports: {name}: {e}");
        }
    }

    /// The codec's line out, as it was before the port, put back after it.
    struct Sound {
        lineout: Option<u8>,
    }

    impl Sound {
        fn take() -> Sound {
            let read = Command::new("amixer").args(["sget", LINEOUT]).output();
            let lineout = read
                .ok()
                .and_then(|o| String::from_utf8(o.stdout).ok())
                .and_then(|text| parse_lineout(&text));
            Sound { lineout }
        }

        fn apply(&self, state: &SlotState, headphones: bool) {
            set_lineout(lineout_step(output_volume(state, headphones)));
        }

        fn restore(&self) {
            if let Some(step) = self.lineout {
                set_lineout(step);
            }
        }
    }

    fn set_lineout(step: u8) {
        let set = Command::new("amixer")
            .args(["-q", "sset", LINEOUT, &step.to_string()])
            .status();
        if !set.is_ok_and(|s| s.success()) {
            eprintln!("slot: ports: could not set the line out to {step}");
        }
    }

    /// The step in `amixer sget` output: "  Mono: 31 [100%]".
    fn parse_lineout(text: &str) -> Option<u8> {
        text.lines()
            .find_map(|l| l.trim().strip_prefix("Mono:"))
            .and_then(|rest| rest.split_whitespace().next())
            .and_then(|n| n.parse().ok())
    }
}
