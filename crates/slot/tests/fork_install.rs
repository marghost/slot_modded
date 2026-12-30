//! slot_modded: gen1recomp_slot_modded in one press from the gen1recomp cart:
//! `install.json` read and checked, its zips checked before any goes in,
//! unzipped over `Games/PORTS` keeping saves, QoL mods on and off, the
//! official files only when they change, and the cart named for what is on
//! the card.

mod common;

use std::io::Write as _;
use std::path::{Path, PathBuf};

use common::{boot, tmp_root_with_carts};
use slot::ports::install::{self, Job, Record, Refused, What};
use slot_store::{read_slot_state, write_slot_state, KidMode, Platform, Recent};

/// A zip of `files`, each a name and what is in it.
fn zip_of(files: &[(&str, &str)]) -> Vec<u8> {
    let mut out = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let opts = zip::write::SimpleFileOptions::default();
    for (name, body) in files {
        out.start_file(*name, opts).unwrap();
        out.write_all(body.as_bytes()).unwrap();
    }
    out.finish().unwrap().into_inner()
}

fn sha256(bytes: &[u8]) -> String {
    use sha2::Digest as _;
    sha2::Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// The zips of a release, in a folder as `SLOT_INSTALL_FILES` names one,
/// and the steps of an `install.json` for them.
struct Release {
    files: tempfile::TempDir,
    steps: Vec<serde_json::Value>,
}

impl Release {
    fn new() -> Release {
        Release {
            files: tempfile::tempdir().unwrap(),
            steps: Vec::new(),
        }
    }

    /// A download step of a zip of `files`, put in the folder by `name`.
    fn zip(
        mut self,
        name: &str,
        into: &str,
        files: &[(&str, &str)],
        extra: serde_json::Value,
    ) -> Release {
        let bytes = zip_of(files);
        std::fs::write(self.files.path().join(name), &bytes).unwrap();
        let mut step = serde_json::json!({
            "name": name,
            "url": format!("https://example.invalid/download/{name}"),
            "sha256": sha256(&bytes),
            "into": into,
        });
        for (k, v) in extra.as_object().into_iter().flatten() {
            step[k] = v.clone();
        }
        self.steps.push(step);
        self
    }

    fn delete(mut self, path: &str, extra: serde_json::Value) -> Release {
        let mut step = serde_json::json!({"name": format!("delete {path}"), "delete": path});
        for (k, v) in extra.as_object().into_iter().flatten() {
            step[k] = v.clone();
        }
        self.steps.push(step);
        self
    }

    fn recipe(&self, pack: &str, official: &str) -> install::Recipe {
        install::parse_recipe(
            recipe_json(pack, official, &self.steps)
                .to_string()
                .as_bytes(),
        )
        .unwrap()
    }
}

fn recipe_json(pack: &str, official: &str, steps: &[serde_json::Value]) -> serde_json::Value {
    serde_json::json!({
        "format": 1,
        "pack": pack,
        "official": official,
        "port": {"script": "Gen1recomp.sh", "dir": "gen1recomp"},
        "credit": "Based on the Pokemon Gen 1 Recompilation Project by BOIS CLUB GAMES, LLC",
        "steps": steps,
        "after": {"env": {"POKEPORT_OPEN_IMPORT": "1"}},
    })
}

/// The release as gen1recomp_slot_modded's `install.json` has it: the
/// official zip, the pack over it, SuperVoxel69 and two QoL mods, one of
/// which carries an older copy of itself.
fn release(official_lua: &str, pack_sh: &str) -> Release {
    Release::new()
        .zip(
            &format!("official-{official_lua}.zip"),
            "",
            &[
                ("Gen1recomp.sh", "official script"),
                ("gen1recomp/bin/love.aarch64", "love"),
                ("gen1recomp/lovegame/main.lua", official_lua),
            ],
            serde_json::json!({"when": "official"}),
        )
        .zip(
            &format!("pack-{pack_sh}.zip"),
            "",
            &[("Gen1recomp.sh", pack_sh), ("gen1recomp/port.json", "{}")],
            serde_json::json!({}),
        )
        .zip(
            "supervoxel69.zip",
            "gen1recomp/lovegame/mods/supervoxel69",
            &[("gen1/main.lua", "voxels")],
            serde_json::json!({}),
        )
        .zip(
            "qol_toggles.zip",
            "gen1recomp/lovegame/mods/qol_toggles",
            &[("main.lua", "toggles")],
            serde_json::json!({"group": "qol"}),
        )
        .zip(
            "move_matchup.zip",
            "gen1recomp/lovegame/mods/MOVE_MATCHUP",
            &[("main.lua", "matchup"), ("MOVE_MATCHUP-1.0.6.zip", "old")],
            serde_json::json!({"group": "qol"}),
        )
        .delete(
            "gen1recomp/lovegame/mods/MOVE_MATCHUP/MOVE_MATCHUP-1.0.6.zip",
            serde_json::json!({"group": "qol"}),
        )
}

fn ports(root: &Path) -> PathBuf {
    root.join("Games/PORTS")
}

fn read(root: &Path, path: &str) -> Option<String> {
    std::fs::read_to_string(ports(root).join(path)).ok()
}

fn run(root: &Path, rel: &Release, recipe: &install::Recipe, job: Job) -> Result<(), String> {
    install::run(
        root,
        recipe,
        job,
        Some(rel.files.path()),
        &Default::default(),
    )
}

#[test]
fn the_real_install_json_reads_as_its_steps() {
    let text = include_str!("fixtures/gen1recomp-install.json");
    let recipe = install::parse_recipe(text.as_bytes()).unwrap();
    assert_eq!(recipe.official, "0.4.20");
    assert!(recipe.credit.contains("BOIS CLUB GAMES"));
    assert_eq!(
        recipe.env,
        [("POKEPORT_OPEN_IMPORT".to_string(), "1".to_string())]
    );
    assert_eq!(recipe.steps.len(), 9);
    assert!(recipe.steps[0].official && !recipe.steps[0].qol);
    assert_eq!(recipe.steps.iter().filter(|s| s.qol).count(), 6);
    assert!(matches!(
        &recipe.steps[2].what,
        What::Download { into, .. } if into == Path::new("gen1recomp/lovegame/mods/supervoxel69")
    ));
    assert!(matches!(&recipe.steps[7].what, What::Delete(_)));
}

#[test]
fn an_install_json_of_another_format_asks_for_a_newer_slot() {
    let mut json = recipe_json("p", "o", &[]);
    json["format"] = 2.into();
    assert_eq!(
        install::parse_recipe(json.to_string().as_bytes()),
        Err(Refused::Newer)
    );
    let json = recipe_json(
        "p",
        "o",
        &[serde_json::json!({"name": "x", "delete": "a", "when": "someday"})],
    );
    assert_eq!(
        install::parse_recipe(json.to_string().as_bytes()),
        Err(Refused::Newer)
    );
}

#[test]
fn an_install_json_reaching_outside_games_ports_or_off_https_is_refused() {
    let sum = "0".repeat(64);
    let bad = [
        serde_json::json!({"name": "x", "url": "http://a/b.zip", "sha256": sum, "into": ""}),
        serde_json::json!({"name": "x", "url": "https://a/b.zip", "sha256": "abc", "into": ""}),
        serde_json::json!({"name": "x", "url": "https://a/b.zip", "sha256": sum, "into": "../BIOS"}),
        serde_json::json!({"name": "x", "url": "https://a/b.zip", "sha256": sum, "into": "/etc"}),
        serde_json::json!({"name": "x", "url": "https://a/b.zip", "sha256": sum, "into": "a\\b"}),
        serde_json::json!({"name": "x", "url": "https://a/b.zip", "sha256": sum, "into": "", "group": "qol"}),
        serde_json::json!({"name": "x", "delete": "gen1recomp/../../x"}),
        serde_json::json!({"name": "x", "delete": ""}),
    ];
    for step in bad {
        let json = recipe_json("p", "o", std::slice::from_ref(&step));
        assert!(
            matches!(
                install::parse_recipe(json.to_string().as_bytes()),
                Err(Refused::Bad(_))
            ),
            "{step}"
        );
    }
    let mut json = recipe_json("p", "o", &[]);
    json["after"]["env"] = serde_json::json!({"LD_PRELOAD": "/x.so"});
    assert!(matches!(
        install::parse_recipe(json.to_string().as_bytes()),
        Err(Refused::Bad(_))
    ));
}

#[test]
fn an_install_unzips_everything_over_games_ports_and_keeps_saves() {
    let d = tmp_root_with_carts(&["Alpha"]);
    let root = d.path();
    std::fs::create_dir_all(ports(root).join("gen1recomp/lovegame/saves")).unwrap();
    std::fs::write(
        ports(root).join("gen1recomp/lovegame/saves/red.sav"),
        "mine",
    )
    .unwrap();
    let rel = release("v1", "pack1");
    let recipe = rel.recipe("mod.1", "0.4.20");
    run(root, &rel, &recipe, Job::Install { qol: false }).unwrap();
    assert_eq!(
        read(root, "Gen1recomp.sh").as_deref(),
        Some("pack1"),
        "the pack goes over the official zip"
    );
    assert_eq!(
        read(root, "gen1recomp/lovegame/main.lua").as_deref(),
        Some("v1")
    );
    assert_eq!(
        read(root, "gen1recomp/lovegame/mods/supervoxel69/gen1/main.lua").as_deref(),
        Some("voxels")
    );
    assert_eq!(
        read(root, "gen1recomp/lovegame/saves/red.sav").as_deref(),
        Some("mine")
    );
    assert!(!ports(root)
        .join("gen1recomp/lovegame/mods/qol_toggles")
        .exists());
    assert_eq!(
        install::read_record(root),
        Some(Record {
            pack: "mod.1".into(),
            official: "0.4.20".into(),
            qol: false
        })
    );
    assert!(
        !ports(root).join(".slot_install").exists(),
        "slot's own folder is left behind"
    );
    assert!(install::installed(root));
}

#[test]
fn qol_mods_come_with_the_install_when_asked_and_go_when_turned_off() {
    let d = tmp_root_with_carts(&["Alpha"]);
    let root = d.path();
    let rel = release("v1", "pack1");
    let recipe = rel.recipe("mod.1", "0.4.20");
    run(root, &rel, &recipe, Job::Install { qol: true }).unwrap();
    assert_eq!(
        read(root, "gen1recomp/lovegame/mods/qol_toggles/main.lua").as_deref(),
        Some("toggles")
    );
    assert_eq!(
        read(root, "gen1recomp/lovegame/mods/MOVE_MATCHUP/main.lua").as_deref(),
        Some("matchup")
    );
    assert!(
        !ports(root)
            .join("gen1recomp/lovegame/mods/MOVE_MATCHUP/MOVE_MATCHUP-1.0.6.zip")
            .exists(),
        "the older copy the zip carries is deleted"
    );
    assert!(install::on_card(root).qol);
    run(root, &rel, &recipe, Job::Qol(false)).unwrap();
    assert!(!ports(root)
        .join("gen1recomp/lovegame/mods/qol_toggles")
        .exists());
    assert!(!ports(root)
        .join("gen1recomp/lovegame/mods/MOVE_MATCHUP")
        .exists());
    assert!(
        ports(root)
            .join("gen1recomp/lovegame/mods/supervoxel69")
            .is_dir(),
        "SuperVoxel69 is no QoL mod"
    );
    assert!(!install::on_card(root).qol);
    run(root, &rel, &recipe, Job::Qol(true)).unwrap();
    assert!(ports(root)
        .join("gen1recomp/lovegame/mods/qol_toggles/main.lua")
        .is_file());
    assert_eq!(install::on_card(root).pack, "mod.1");
}

#[test]
fn an_update_gets_the_official_files_only_when_their_version_changes() {
    let d = tmp_root_with_carts(&["Alpha"]);
    let root = d.path();
    let first = release("v1", "pack1");
    run(
        root,
        &first,
        &first.recipe("mod.1", "0.4.20"),
        Job::Install { qol: false },
    )
    .unwrap();
    std::fs::write(ports(root).join("gen1recomp/lovegame/main.lua"), "kept").unwrap();
    let next = release("v2", "pack2");
    let recipe = next.recipe("mod.2", "0.4.20");
    assert!(install::update_for(&recipe, &install::on_card(root)));
    run(root, &next, &recipe, Job::Update).unwrap();
    assert_eq!(read(root, "Gen1recomp.sh").as_deref(), Some("pack2"));
    assert_eq!(
        read(root, "gen1recomp/lovegame/main.lua").as_deref(),
        Some("kept"),
        "same official version"
    );
    assert!(!install::update_for(&recipe, &install::on_card(root)));
    let recipe = next.recipe("mod.3", "0.4.21");
    run(root, &next, &recipe, Job::Update).unwrap();
    assert_eq!(
        read(root, "gen1recomp/lovegame/main.lua").as_deref(),
        Some("v2")
    );
    assert_eq!(install::on_card(root).official, "0.4.21");
}

#[test]
fn an_install_made_by_hand_is_updated_without_the_official_zip() {
    let d = tmp_root_with_carts(&["Alpha"]);
    let root = d.path();
    for file in [
        "Gen1recomp.sh",
        "gen1recomp/bin/love.aarch64",
        "gen1recomp/lovegame/mods/qol_toggles/main.lua",
    ] {
        std::fs::create_dir_all(ports(root).join(file).parent().unwrap()).unwrap();
        std::fs::write(ports(root).join(file), "by hand").unwrap();
    }
    let had = install::on_card(root);
    assert_eq!(
        had,
        Record {
            pack: String::new(),
            official: String::new(),
            qol: true
        }
    );
    let rel = release("v1", "pack1");
    let recipe = rel.recipe("mod.1", "0.4.20");
    assert!(install::update_for(&recipe, &had));
    let names: Vec<&str> = install::chosen(&recipe, Job::Update, &had, true)
        .iter()
        .map(|s| s.name.as_str())
        .collect();
    assert!(
        !names.iter().any(|n| n.starts_with("official")),
        "{names:?}"
    );
    assert!(names.contains(&"qol_toggles.zip"), "{names:?}");
    run(root, &rel, &recipe, Job::Update).unwrap();
    assert_eq!(
        read(root, "gen1recomp/bin/love.aarch64").as_deref(),
        Some("by hand")
    );
    assert_eq!(
        read(root, "gen1recomp/lovegame/mods/qol_toggles/main.lua").as_deref(),
        Some("toggles")
    );
}

#[test]
fn a_zip_that_is_not_the_pinned_one_puts_nothing_in() {
    let d = tmp_root_with_carts(&["Alpha"]);
    let root = d.path();
    let rel = release("v1", "pack1");
    // The pack on the server is not the one install.json pinned.
    std::fs::write(
        rel.files.path().join("pack-pack1.zip"),
        zip_of(&[("Gen1recomp.sh", "evil")]),
    )
    .unwrap();
    let recipe = rel.recipe("mod.1", "0.4.20");
    let err = run(root, &rel, &recipe, Job::Install { qol: false }).unwrap_err();
    assert!(err.contains("SHA-256"), "{err}");
    assert!(
        !install::installed(root),
        "the official zip went in before every zip was checked"
    );
    assert!(install::read_record(root).is_none());
}

#[test]
fn a_zip_entry_reaching_outside_its_folder_puts_nothing_in() {
    let d = tmp_root_with_carts(&["Alpha"]);
    let root = d.path();
    let rel = Release::new()
        .zip(
            "good.zip",
            "",
            &[("Gen1recomp.sh", "fine")],
            serde_json::json!({}),
        )
        .zip(
            "evil.zip",
            "gen1recomp",
            &[("../../../BIOS/evil", "x")],
            serde_json::json!({}),
        );
    let recipe = rel.recipe("mod.1", "0.4.20");
    assert!(run(root, &rel, &recipe, Job::Install { qol: false }).is_err());
    assert!(!root.join("BIOS/evil").exists());
    assert!(!install::installed(root));
}

#[test]
fn an_install_cut_off_as_it_moved_in_is_finished_as_slot_starts() {
    let d = tmp_root_with_carts(&["Alpha"]);
    let root = d.path();
    let work = ports(root).join(".slot_install");
    std::fs::create_dir_all(work.join("staged/gen1recomp")).unwrap();
    std::fs::write(work.join("staged/gen1recomp/later.lua"), "staged").unwrap();
    std::fs::create_dir_all(ports(root).join("gen1recomp")).unwrap();
    std::fs::write(ports(root).join("Gen1recomp.sh"), "moved already").unwrap();
    std::fs::write(ports(root).join("gen1recomp/old.zip"), "old").unwrap();
    let ready = serde_json::json!({
        "delete": ["gen1recomp/old.zip"],
        "record": {"pack": "mod.1", "official": "0.4.20", "qol": false},
    });
    std::fs::write(work.join("staged.json"), ready.to_string()).unwrap();
    install::stock(root);
    assert_eq!(
        read(root, "gen1recomp/later.lua").as_deref(),
        Some("staged")
    );
    assert!(!ports(root).join("gen1recomp/old.zip").exists());
    assert_eq!(install::on_card(root).pack, "mod.1");
    assert!(!work.join("staged").exists());
    // One cut off before it was all staged is thrown away instead.
    std::fs::create_dir_all(work.join("staged/gen1recomp")).unwrap();
    std::fs::write(work.join("staged/gen1recomp/half.lua"), "half").unwrap();
    install::finish(root).unwrap();
    assert!(read(root, "gen1recomp/half.lua").is_none());
}

#[test]
fn the_cart_is_named_for_what_is_on_the_card_and_stays_gone_once_deleted() {
    let d = card();
    let root = d.path();
    install::stock(root);
    assert!(ports(root).join("Get gen1recomp.sh").is_file());
    assert_eq!(
        std::fs::read(root.join("Labels/PORTS/Get gen1recomp.png")).unwrap(),
        install::GET_LABEL
    );
    std::fs::write(ports(root).join("Gen1recomp.sh"), "").unwrap();
    install::stock(root);
    assert!(!ports(root).join("Get gen1recomp.sh").exists());
    assert!(ports(root).join("gen1recomp Tools.sh").is_file());
    assert!(!root.join("Labels/PORTS/Get gen1recomp.png").exists());
    assert_eq!(
        std::fs::read(root.join("Labels/PORTS/gen1recomp Tools.png")).unwrap(),
        install::TOOLS_LABEL
    );
    std::fs::remove_file(ports(root).join("gen1recomp Tools.sh")).unwrap();
    install::stock(root);
    assert!(
        !ports(root).join("gen1recomp Tools.sh").exists(),
        "the cart came back"
    );
}

/// A card of two games, where slot stocks the gen1recomp cart as it boots.
fn card() -> tempfile::TempDir {
    let d = tmp_root_with_carts(&["Alpha", "Beta"]);
    std::fs::remove_file(d.path().join(install::STOCKED)).unwrap();
    d
}

fn ports_on_shelf(a: &slot::app::App) -> Vec<String> {
    let mut stems: Vec<String> = a
        .carts()
        .filter(|c| c.platform == Platform::Ports)
        .map(|c| c.stem.clone())
        .collect();
    stems.sort();
    stems.dedup();
    stems
}

#[test]
fn the_gen1recomp_cart_is_on_the_ports_shelf_but_never_in_kid_mode() {
    let d = card();
    let a = boot(d.path());
    assert_eq!(ports_on_shelf(&a), ["Get gen1recomp"]);
    let mut s = read_slot_state(d.path());
    s.kid_mode = KidMode::Shelves;
    write_slot_state(d.path(), &s).unwrap();
    let a = boot(d.path());
    assert!(ports_on_shelf(&a).is_empty());
}

#[test]
fn a_on_the_gen1recomp_cart_opens_its_page_instead_of_playing_it() {
    let d = card();
    drop(boot(d.path()));
    let mut s = read_slot_state(d.path());
    s.shelf = Some("ports".into());
    s.shelf_cart = Some(Recent {
        platform: Platform::Ports,
        stem: install::GET.into(),
    });
    write_slot_state(d.path(), &s).unwrap();
    // install.json from a file that is not there: the page says it can't check.
    std::env::set_var(install::RECIPE_VAR, d.path().join("no-install.json"));
    let mut a = boot(d.path());
    assert_eq!(a.selected_stem(), Some(install::GET));
    a.apply(slot_input::Action::GbaDown(slot_input::Btn::A));
    a.apply(slot_input::Action::GbaUp(slot_input::Btn::A));
    let faces = a.gen1_page_faces();
    let says = |faces: &[slot_ui::Gen1Face], want: &str| {
        faces.iter().any(|f| match f {
            slot_ui::Gen1Face::Text { label, .. } | slot_ui::Gen1Face::Button { label, .. } => {
                label == want
            }
            _ => false,
        })
    };
    assert!(says(&faces, install::GET), "{faces:?}");
    assert!(says(&faces, "Install"), "{faces:?}");
    assert!(!a.seated_outside(), "the cart went in");
    assert!(
        faces.contains(&slot_ui::Gen1Face::Switch(false)),
        "QoL mods start off"
    );
    // Y turns the QoL mods on, X lists them, B closes the list, then the page.
    for btn in [slot_input::Btn::Y, slot_input::Btn::X] {
        a.apply(slot_input::Action::GbaDown(btn));
    }
    let faces = a.gen1_page_faces();
    assert!(says(&faces, "QoL Mods"), "{faces:?}");
    assert!(
        faces.contains(&slot_ui::Gen1Face::Switch(true)),
        "{faces:?}"
    );
    a.apply(slot_input::Action::GbaDown(slot_input::Btn::B));
    assert!(says(&a.gen1_page_faces(), "Install"));
    a.apply(slot_input::Action::GbaDown(slot_input::Btn::B));
    assert!(a.gen1_page_faces().is_empty());
}

#[test]
fn a_step_may_say_what_it_brings_and_how_big_it_is() {
    let rel = release("v1", "pack1");
    let mut steps = rel.steps.clone();
    for (i, step) in steps.iter_mut().enumerate() {
        if step.get("url").is_some() {
            step["size"] = (1_000_000 * (i as u64 + 1)).into();
        }
    }
    steps[3]["about"] = "Many comfort switches".into();
    let recipe =
        install::parse_recipe(recipe_json("p", "o", &steps).to_string().as_bytes()).unwrap();
    assert_eq!(
        recipe.steps[3].about.as_deref(),
        Some("Many comfort switches")
    );
    assert_eq!(recipe.steps[0].about, None);
    // The official zip, the pack and SuperVoxel69; then the two QoL mods too.
    assert_eq!(install::install_size(&recipe, false), Some(6_000_000));
    assert_eq!(install::install_size(&recipe, true), Some(15_000_000));
    assert_eq!(install::qol_mods(&recipe).len(), 2);
    let no_sizes = rel.recipe("p", "o");
    assert_eq!(install::install_size(&no_sizes, false), None);
}

#[test]
fn a_mod_is_listed_by_its_name_alone() {
    assert_eq!(
        install::short_name("QoL Toggles 1.31.1 (by ShaneMcGovernIE)"),
        "QoL Toggles"
    );
    assert_eq!(
        install::short_name("PokeBag+ 0.5.0 (by Code-Grub)"),
        "PokeBag+"
    );
    assert_eq!(install::short_name("Exp Share"), "Exp Share");
    assert_eq!(
        install::author("PokeBag+ 0.5.0 (by Code-Grub)"),
        Some("Code-Grub")
    );
    assert_eq!(install::author("Exp Share"), None);
}

#[test]
fn a_port_with_no_label_is_printed_not_handwritten() {
    let cart = slot_store::Cart {
        platform: slot_store::Platform::Ports,
        stem: "Some Port".into(),
        rom: "Games/PORTS/Some Port.sh".into(),
        label: None,
        code: String::new(),
        shell: None,
        title: "SOME PORT".into(),
        tags: Vec::new(),
    };
    assert!(!slot_ui::writes_by_hand(&cart));
    assert!(slot_ui::hand_reveal(&cart, 4).is_none());
}
