//! slot_modded: PortMaster ports on a shelf of their own, from
//! keeponjammin/slot-pico: GBA-shaped carts wearing their PortMaster cover,
//! the PortMaster cart beside them, and slot-pico's runtime pinned on slot_modded's release.

mod common;

use std::path::Path;

use common::{boot, tmp_root_with_carts};
use slot_store::{read_slot_state, write_slot_state, KidMode, Platform};

/// A card with two GBA carts, where slot stocks the PortMaster cart as it
/// boots, as on a real card.
fn card() -> tempfile::TempDir {
    let d = tmp_root_with_carts(&["Alpha", "Beta"]);
    std::fs::remove_file(d.path().join(slot::ports::PORTMASTER_STOCKED)).unwrap();
    d
}

/// Puts a port on the card as PortMaster installs one: its script beside a
/// folder holding `port.json` and its pictures.
fn install_port(root: &Path, title: &str, folder: &str, cover: bool) {
    let games = root.join("Games/PORTS");
    std::fs::create_dir_all(games.join(folder)).unwrap();
    let script = format!("{title}.sh");
    std::fs::write(games.join(&script), "#!/bin/bash\n").unwrap();
    let mut covers = Vec::new();
    if cover {
        covers.push("cover.png");
        picture(
            &games.join(folder).join("cover.png"),
            300,
            200,
            [200, 40, 40],
        );
    }
    picture(
        &games.join(folder).join("screenshot.png"),
        320,
        240,
        [40, 40, 200],
    );
    let json = serde_json::json!({
        "version": 2,
        "name": format!("{folder}.zip"),
        "items": [script, format!("{folder}/")],
        "attr": {"title": title, "image": {"screenshot": "screenshot.png", "covers": covers}},
    });
    std::fs::write(games.join(folder).join("port.json"), json.to_string()).unwrap();
}

fn picture(path: &Path, w: u32, h: u32, rgb: [u8; 3]) {
    let file = std::fs::File::create(path).unwrap();
    let mut enc = png::Encoder::new(file, w, h);
    enc.set_color(png::ColorType::Rgb);
    enc.set_depth(png::BitDepth::Eight);
    let mut writer = enc.write_header().unwrap();
    writer
        .write_image_data(&rgb.repeat((w * h) as usize))
        .unwrap();
}

fn ports(a: &slot::app::App) -> Vec<String> {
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
fn ports_and_the_portmaster_cart_get_a_shelf_of_their_own() {
    let d = card();
    install_port(d.path(), "Meritous", "meritous", true);
    let a = boot(d.path());
    assert_eq!(ports(&a), ["Meritous", "PortMaster"]);
    assert!(d.path().join("Games/PORTS/PortMaster.sh").is_file());
    assert!(d.path().join("Labels/PORTS/PortMaster.png").is_file());
}

#[test]
fn the_portmaster_cart_is_stocked_once_and_stays_gone_once_deleted() {
    let d = card();
    drop(boot(d.path()));
    std::fs::remove_file(d.path().join("Games/PORTS/PortMaster.sh")).unwrap();
    let a = boot(d.path());
    assert!(ports(&a).is_empty(), "the PortMaster cart came back");
}

#[test]
fn the_portmaster_cart_setting_takes_the_cart_off_but_not_the_ports() {
    let d = card();
    install_port(d.path(), "Meritous", "meritous", true);
    let mut s = read_slot_state(d.path());
    assert!(s.ports_shelf, "the PortMaster cart is on by default");
    s.ports_shelf = false;
    write_slot_state(d.path(), &s).unwrap();
    let a = boot(d.path());
    assert_eq!(ports(&a), ["Meritous"]);
}

#[test]
fn kid_mode_never_shows_the_portmaster_cart() {
    let d = card();
    let mut s = read_slot_state(d.path());
    s.kid_mode = KidMode::Shelves;
    write_slot_state(d.path(), &s).unwrap();
    let a = boot(d.path());
    assert!(ports(&a).is_empty());
}

#[test]
fn a_card_of_one_game_does_not_get_the_portmaster_cart() {
    let d = tmp_root_with_carts(&["Alpha"]);
    std::fs::remove_file(d.path().join(slot::ports::PORTMASTER_STOCKED)).unwrap();
    let a = boot(d.path());
    assert!(
        ports(&a).is_empty(),
        "one game should still start straight into it"
    );
}

#[test]
fn a_port_label_is_cut_from_its_cover_at_a_gba_label_shape() {
    let d = card();
    install_port(d.path(), "Meritous", "meritous", true);
    install_port(d.path(), "Blobby Volley 2", "blobbyvolley2", false);
    let mut written = slot::ports::write_labels(d.path());
    written.sort();
    let stems: Vec<&str> = written.iter().map(|(s, _)| s.as_str()).collect();
    assert_eq!(stems, ["Blobby Volley 2", "Meritous"]);
    for (stem, path) in &written {
        let png = std::fs::read(path).unwrap();
        let (rgba, w, h) = slot_ui::decode_png_bytes(&png).unwrap();
        assert_eq!(
            (w, h),
            (slot::ports::LABEL_W, slot::ports::LABEL_H),
            "{stem}"
        );
        assert_eq!(
            (w * slot_ui::LABEL_H) as f32 / (h * slot_ui::LABEL_W) as f32,
            1.0,
            "{stem}: not a GBA label's shape"
        );
        // The cover wins over the screenshot; without one, the screenshot.
        let want = match stem.as_str() {
            "Meritous" => [200, 40, 40],
            _ => [40, 40, 200],
        };
        assert_eq!(rgba[..3], want, "{stem}");
    }
    assert!(
        slot::ports::write_labels(d.path()).is_empty(),
        "a label already there was cut again"
    );
}

#[test]
fn the_runtime_comes_from_slot_moddeds_own_pinned_release() {
    assert_eq!(
        slot::ports::runtime_url(),
        "https://github.com/marghost/slot_modded/releases/download/ports-runtime-5/ports-runtime.zip"
    );
    assert_eq!(
        slot::ports::RUNTIME_SHA256,
        "181ad008e576266bee0712cbcd82b75648676e057997f19c16486bcdb56ff11c",
        "the hosted zip is a byte-for-byte copy of slot-pico's v1.16.0.14 runtime"
    );
    assert!(slot::ports::parse_checksum(slot::ports::RUNTIME_SHA256).is_some());
}

#[test]
fn ports_never_get_a_core_to_pick() {
    for core in [
        slot_store::Core::Mgba,
        slot_store::Core::Gpsp,
        slot_store::Core::Gambatte,
    ] {
        assert!(!core.runs(Platform::Ports), "{core:?}");
    }
}

fn press(a: &mut slot::app::App, btn: slot_input::Btn) {
    a.apply(slot_input::Action::GbaDown(btn));
    a.apply(slot_input::Action::GbaUp(btn));
}

/// Opens the quick menu on `row`, as kid_mode.rs does.
fn open_at(a: &mut slot::app::App, row: slot_ui::QuickRow) {
    a.apply(slot_input::Action::QuickMenu);
    let mut path = vec![row];
    while let Some(parent) = path.last().and_then(|r| r.parent()) {
        path.push(parent);
    }
    for (depth, step) in path.iter().rev().enumerate() {
        if depth > 0 {
            press(a, slot_input::Btn::A);
        }
        for _ in 0..step.position(&a.hidden_rows()) {
            press(a, slot_input::Btn::Down);
        }
    }
    assert_eq!(a.quick_menu(), Some(row), "the bar never reached {row:?}");
}

#[test]
fn turning_kid_mode_on_and_off_takes_the_portmaster_cart_off_and_back() {
    let d = card();
    install_port(d.path(), "Meritous", "meritous", true);
    let mut a = boot(d.path());
    assert_eq!(ports(&a), ["Meritous", "PortMaster"]);
    open_at(&mut a, slot_ui::QuickRow::KidMode);
    press(&mut a, slot_input::Btn::Right);
    press(&mut a, slot_input::Btn::A);
    assert_ne!(read_slot_state(d.path()).kid_mode, KidMode::Off);
    assert_eq!(ports(&a), ["Meritous"], "Kid Mode left the PortMaster cart");
    press(&mut a, slot_input::Btn::Left);
    assert_eq!(read_slot_state(d.path()).kid_mode, KidMode::Off);
    assert_eq!(ports(&a), ["Meritous", "PortMaster"]);
}

#[test]
fn a_port_asleep_as_long_as_lid_off_says_is_quit_to_power_off() {
    use slot::ports::slept_long_enough;
    use std::time::Duration;
    let min = |m: u64| Duration::from_secs(m * 60);
    assert!(!slept_long_enough(min(1) - Duration::from_secs(1), Some(1)));
    assert!(slept_long_enough(min(1), Some(1)));
    assert!(!slept_long_enough(min(10), Some(15)));
    assert!(slept_long_enough(min(30), Some(30)));
    // No Lid Off picked: three minutes, as Base OS's lid.sh and slot's doze.
    assert!(!slept_long_enough(min(3) - Duration::from_secs(1), None));
    assert!(slept_long_enough(min(3), None));
}
