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

/// Says in a port's `port.json` which cart it is drawn as, as gen1recomp
/// does for each game it imports.
fn set_slot_cart(root: &Path, folder: &str, look: Option<&str>) {
    set_attr(root, folder, "slot_cart", look);
}

fn set_attr(root: &Path, folder: &str, key: &str, value: Option<&str>) {
    let path = root.join("Games/PORTS").join(folder).join("port.json");
    let mut json: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    match value {
        Some(value) => json["attr"][key] = value.into(),
        None => {
            json["attr"].as_object_mut().unwrap().remove(key);
        }
    }
    std::fs::write(&path, json.to_string()).unwrap();
}

fn port<'a>(a: &'a slot::app::App, stem: &str) -> &'a slot_store::Cart {
    a.carts().find(|c| c.stem == stem).unwrap()
}

#[test]
fn a_port_is_drawn_as_the_cart_its_port_json_names() {
    let d = card();
    install_port(d.path(), "Look Red", "lookred", true);
    install_port(d.path(), "Look Crystal", "lookcrystal", true);
    install_port(d.path(), "Look FireRed", "lookfirered", true);
    install_port(d.path(), "Look Plain", "lookplain", true);
    install_port(d.path(), "Look Odd", "lookodd", true);
    set_slot_cart(d.path(), "lookred", Some("gb"));
    set_slot_cart(d.path(), "lookcrystal", Some("GBC"));
    set_slot_cart(d.path(), "lookfirered", Some("gba"));
    set_slot_cart(d.path(), "lookodd", Some("n64"));
    let a = boot(d.path());
    let looks = [
        ("Look Red", Platform::Gb, Some(slot_ui::GbShell::Notched)),
        (
            "Look Crystal",
            Platform::Gbc,
            Some(slot_ui::GbShell::Rounded),
        ),
        ("Look FireRed", Platform::Gba, None),
        ("Look Plain", Platform::Gba, None),
        ("Look Odd", Platform::Gba, None),
    ];
    for (stem, look, outline) in looks {
        let cart = port(&a, stem);
        assert_eq!(cart.platform, Platform::Ports, "{stem}");
        assert_eq!(cart.look(), look, "{stem}");
        assert_eq!(slot_ui::gb_shell_of(cart), outline, "{stem}");
        assert_eq!(slot_ui::shelf_shape(cart).0, outline, "{stem}");
        assert_eq!(
            slot_ui::cart_box(cart.look()),
            slot_ui::cart_box(look),
            "{stem}"
        );
    }
    let gb = slot_ui::label_size(port(&a, "Look Red"));
    assert_eq!(gb, (slot_ui::GB_LABEL_W, slot_ui::GB_LABEL_H));
    let gba = slot_ui::label_size(port(&a, "Look Plain"));
    assert_eq!(gba, (slot_ui::LABEL_W, slot_ui::LABEL_H));
}

#[test]
fn a_game_boy_port_gets_its_label_cut_at_a_game_boy_label_shape() {
    let d = card();
    install_port(d.path(), "Shape Red", "shapered", true);
    install_port(d.path(), "Shape Plain", "shapeplain", true);
    set_slot_cart(d.path(), "shapered", Some("gb"));
    let size = |stem: &str| {
        let png = std::fs::read(d.path().join(format!("Labels/PORTS/{stem}.png"))).unwrap();
        let (_, w, h) = slot_ui::decode_png_bytes(&png).unwrap();
        (w, h)
    };
    assert_eq!(slot::ports::write_labels(d.path()).len(), 2);
    let gb = (slot::ports::GB_LABEL_W, slot::ports::GB_LABEL_H);
    assert_eq!(size("Shape Red"), gb);
    assert_eq!(
        size("Shape Plain"),
        (slot::ports::LABEL_W, slot::ports::LABEL_H)
    );
    assert_eq!(
        slot::ports::label_png(&d.path().join("Games/PORTS/Shape Red.sh"))
            .and_then(|png| slot_ui::decode_png_bytes(&png))
            .map(|(_, w, h)| (w, h)),
        Some(gb)
    );
    assert!(slot::ports::write_labels(d.path()).is_empty());

    // The port.json changing its cart cuts the label slot cut again...
    set_slot_cart(d.path(), "shapered", None);
    let again = slot::ports::write_labels(d.path());
    assert_eq!(again.len(), 1);
    assert_eq!(again[0].0, "Shape Red");
    assert_eq!(
        size("Shape Red"),
        (slot::ports::LABEL_W, slot::ports::LABEL_H)
    );

    // ...but never one put there by hand.
    picture(
        &d.path().join("Labels/PORTS/Shape Red.png"),
        400,
        300,
        [9, 9, 9],
    );
    set_slot_cart(d.path(), "shapered", Some("gb"));
    assert!(slot::ports::write_labels(d.path()).is_empty());
    assert_eq!(size("Shape Red"), (400, 300));
}

#[test]
fn a_port_json_losing_its_slot_cart_makes_the_port_a_gba_cart_again() {
    let d = card();
    install_port(d.path(), "Again Red", "againred", true);
    set_slot_cart(d.path(), "againred", Some("gb"));
    assert_eq!(port(&boot(d.path()), "Again Red").look(), Platform::Gb);
    set_slot_cart(d.path(), "againred", None);
    assert_eq!(port(&boot(d.path()), "Again Red").look(), Platform::Gba);
}

#[test]
fn a_port_wears_the_plastic_its_port_json_names() {
    use slot_ui::Finish;
    let d = card();
    install_port(d.path(), "Plastic Red", "plasticred", true);
    install_port(d.path(), "Plastic Crystal", "plasticcrystal", true);
    install_port(d.path(), "Plastic Ruby", "plasticruby", true);
    install_port(d.path(), "Plastic Odd", "plasticodd", true);
    install_port(d.path(), "Plastic Mine", "plasticmine", true);
    set_slot_cart(d.path(), "plasticred", Some("gb"));
    set_attr(d.path(), "plasticred", "slot_shell", Some("c72129 solid"));
    set_slot_cart(d.path(), "plasticcrystal", Some("gbc"));
    set_attr(
        d.path(),
        "plasticcrystal",
        "slot_shell",
        Some("85C4E6 Glitter"),
    );
    set_attr(d.path(), "plasticruby", "slot_shell", Some("b3293 clear"));
    set_attr(d.path(), "plasticodd", "slot_shell", Some("b32930 shiny"));
    set_attr(d.path(), "plasticmine", "slot_shell", Some("b32930 clear"));
    std::fs::write(
        d.path().join(slot_store::LABELS_SHELL_FILE),
        "Plastic Mine = auto 112233 solid\n",
    )
    .unwrap();
    let a = boot(d.path());
    let plain = slot_ui::shell_for(port(&a, "Plastic Odd"));
    let shells = [
        ("Plastic Red", [0xc7, 0x21, 0x29], Finish::Solid),
        ("Plastic Crystal", [0x85, 0xc4, 0xe6], Finish::Glitter),
        // Not six hex digits, or no finish slot knows: the plain plastic.
        ("Plastic Ruby", plain.colour, plain.finish),
        // The player's own cart_shell.txt wins over the port.json.
        ("Plastic Mine", [0x11, 0x22, 0x33], Finish::Solid),
    ];
    for (stem, colour, finish) in shells {
        let shell = slot_ui::shell_for(port(&a, stem));
        assert_eq!((shell.colour, shell.finish), (colour, finish), "{stem}");
    }
    let clear = slot_ui::shelf_shape(port(&a, "Plastic Crystal")).1;
    assert!(clear, "a glitter shell shows the cart's inside");
}

#[test]
fn a_hearted_port_keeps_its_cart_and_plastic_on_the_favorites_shelf() {
    let d = card();
    install_port(d.path(), "Fav Red", "favred", true);
    set_slot_cart(d.path(), "favred", Some("gb"));
    set_attr(d.path(), "favred", "slot_shell", Some("c72129 solid"));
    let mut state = read_slot_state(d.path());
    state.clock_set = true;
    state.favorites = vec![slot_store::Recent {
        platform: Platform::Ports,
        stem: "Fav Red".into(),
    }];
    write_slot_state(d.path(), &state).unwrap();
    let mut a = slot::app::App::boot(d.path());
    for _ in 0..12 {
        if a.shelf_platform_name() == Some("Favorites") {
            break;
        }
        common::through(&mut a, slot_input::Btn::R1);
    }
    assert_eq!(a.shelf_platform_name(), Some("Favorites"));
    let cart = a.selected_cart().unwrap();
    assert_eq!(cart.stem, "Fav Red");
    assert_eq!(cart.look(), Platform::Gb);
    assert_eq!(
        slot_ui::shelf_shape(cart).0,
        Some(slot_ui::GbShell::Notched)
    );
    assert_eq!(slot_ui::shell_for(cart).colour, [0xc7, 0x21, 0x29]);
    assert!(a.is_favorite(Platform::Ports, "Fav Red"));
}
