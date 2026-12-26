//! slot_modded: Startup Screen, the shelf slot opens on when no cart is in
//! the slot.

mod common;

use common::{boot, tmp_root_with_carts, write_gb_cart};
use slot::app::{App, Phase};
use slot_input::{Action, Btn};
use slot_store::{read_slot_state, write_slot_state, StartupScreen};
use slot_ui::{QuickRow, QuickValue};

fn press(a: &mut App, btn: Btn) {
    a.apply(Action::GbaDown(btn));
    a.apply(Action::GbaUp(btn));
}

fn card() -> tempfile::TempDir {
    let d = tmp_root_with_carts(&["Alpha", "Beta"]);
    write_gb_cart(&d, "Tetris", "TETRIS");
    std::fs::create_dir_all(d.path().join("Config")).unwrap();
    d
}

fn boot_with(d: &tempfile::TempDir, start: StartupScreen, cart: Option<&str>) -> App {
    let mut s = read_slot_state(d.path());
    s.startup_screen = start;
    s.show_recents = true;
    s.cart = cart.map(Into::into);
    write_slot_state(d.path(), &s).unwrap();
    boot(d.path())
}

#[test]
fn the_shelf_opens_on_the_chosen_startup_screen() {
    let d = card();
    std::fs::write(d.path().join("Config/favorites.txt"), "gba/Beta\n").unwrap();
    std::fs::write(d.path().join("Config/recents.txt"), "gba/Alpha\n").unwrap();
    for (start, key) in [
        (StartupScreen::Gb, "gb"),
        (StartupScreen::Gba, "gba"),
        (StartupScreen::Favorites, "favorites"),
        (StartupScreen::Recents, "recents"),
    ] {
        let a = boot_with(&d, start, None);
        assert_eq!(a.shelf_key(), key, "{start:?}");
    }
}

#[test]
fn an_empty_startup_screen_opens_the_next_shelf_with_games() {
    let d = card();
    let a = boot_with(&d, StartupScreen::Gbc, None);
    assert_ne!(a.shelf_key(), "gbc");
    assert!(a.selected_cart().is_some(), "landed on an empty shelf");
}

#[test]
fn last_used_keeps_the_shelf_slot_was_left_on() {
    let d = card();
    {
        let mut a = boot_with(&d, StartupScreen::Last, None);
        while a.shelf_key() != "gb" {
            a.apply(Action::NextShelf);
        }
        a.apply(Action::PowerHold);
    }
    let a = boot(d.path());
    assert_eq!(a.shelf_key(), "gb");
}

#[test]
fn a_game_left_in_the_slot_still_resumes_over_the_startup_screen() {
    let d = card();
    let a = boot_with(&d, StartupScreen::Gb, Some("Beta"));
    assert!(
        matches!(a.phase(), Phase::Inserting { .. }),
        "{:?}",
        a.phase()
    );
    assert_eq!(a.selected_cart().unwrap().stem, "Beta");
}

#[test]
fn the_startup_screen_row_cycles_and_saves() {
    let d = card();
    let mut a = boot(d.path());
    assert_eq!(
        a.quick_value(QuickRow::StartupScreen),
        Some(QuickValue::Last)
    );
    a.apply(Action::QuickMenu);
    press(&mut a, Btn::A);
    for _ in 0..QuickRow::GENERAL.len() {
        if a.quick_menu() == Some(QuickRow::StartupScreen) {
            break;
        }
        press(&mut a, Btn::Down);
    }
    assert_eq!(a.quick_menu(), Some(QuickRow::StartupScreen));
    press(&mut a, Btn::Right);
    a.flush_state();
    assert_eq!(
        read_slot_state(d.path()).startup_screen,
        StartupScreen::Recents
    );
    for _ in 0..3 {
        press(&mut a, Btn::Left);
    }
    a.flush_state();
    assert_eq!(a.quick_value(QuickRow::StartupScreen), Some(QuickValue::Gb));
    assert_eq!(read_slot_state(d.path()).startup_screen, StartupScreen::Gb);
}
