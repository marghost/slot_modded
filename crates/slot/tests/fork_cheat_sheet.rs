//! slot_modded: the button cheat sheet, written from the user's bindings.

mod common;

use common::{app_in_switcher, boot, tmp_root_with_carts};
use slot::app::{App, Phase};
use slot::cheat_pages::{cheat_pages, pair_text, PAGE_ROWS, SWITCHER_TITLE};
use slot_input::{Action, Btn};
use slot_store::{
    write_shortcuts, Binding, CarouselKeys, Controls, Core, Device, Modifier, Platform, Shortcut,
    ShortcutKeys,
};
use slot_ui::{CheatPage, QuickRow};

fn press(a: &mut App, btn: Btn) {
    a.apply(Action::GbaDown(btn));
    a.apply(Action::GbaUp(btn));
}

fn row<'a>(pages: &'a [CheatPage], what: &str) -> Option<&'a str> {
    pages
        .iter()
        .flat_map(|p| p.rows.iter().chain(&p.after_rule))
        .find(|(_, w)| w == what)
        .map(|(k, _)| k.as_str())
}

fn defaults() -> Vec<CheatPage> {
    cheat_pages(
        &CarouselKeys::default(),
        &ShortcutKeys::default(),
        &Controls::default(),
    )
}

#[test]
fn the_default_bindings_read_as_before() {
    let pages = defaults();
    assert_eq!(row(&pages, "Switch shelf"), Some("L1 / R1"));
    assert_eq!(row(&pages, "Add / remove favorite"), Some("Y"));
    assert_eq!(row(&pages, "Save / load state"), Some("SEL+R1/L1"));
    assert_eq!(row(&pages, "Rewind"), Some("Hold L2"));
    assert_eq!(row(&pages, "Fast-forward"), Some("Hold R2"));
    assert_eq!(row(&pages, "Lock fast-forward"), Some("R2 x2"));
    assert_eq!(row(&pages, "Turbo A / Turbo B"), Some("X / Y"));
    assert_eq!(row(&pages, "Brightness"), Some("SEL+UP/DOWN"));
    assert_eq!(row(&pages, "Power off"), Some("Hold POWER"));
}

#[test]
fn a_remapped_shortcut_shows_its_new_keys() {
    let mut keys = ShortcutKeys::default();
    keys.set(
        Shortcut::SaveState,
        Binding::with(Modifier::Menu, Device::A),
    );
    keys.set(
        Shortcut::Reset,
        Binding::with(Modifier::Select, Device::Start),
    );
    keys.set(Shortcut::FastForward, Binding::plain(Device::L1));
    let pages = cheat_pages(&CarouselKeys::default(), &keys, &Controls::default());
    assert_eq!(row(&pages, "Save / load state"), Some("MENU+A / SEL+L1"));
    assert_eq!(row(&pages, "Reset game"), Some("SEL+START"));
    assert_eq!(row(&pages, "Fast-forward"), Some("Hold L1"));
    assert_eq!(
        row(&pages, "Lock fast-forward"),
        None,
        "the double tap is R2's alone"
    );
}

#[test]
fn an_action_bound_to_nothing_is_left_off() {
    let pages = defaults();
    assert_eq!(row(&pages, "Reset game"), None);
    assert_eq!(row(&pages, "Guide"), None);
    let mut keys = ShortcutKeys::default();
    keys.set(Shortcut::Screenshot, None);
    keys.set(Shortcut::LoadState, None);
    let pages = cheat_pages(&CarouselKeys::default(), &keys, &Controls::default());
    assert_eq!(row(&pages, "Screenshot"), None);
    assert_eq!(row(&pages, "Save / load state"), Some("SEL+R1"));
    assert_eq!(pair_text(None, None), None);
}

#[test]
fn no_page_runs_into_its_legend_even_with_every_shortcut_bound() {
    let mut keys = ShortcutKeys::default();
    for (i, s) in Shortcut::ALL.into_iter().enumerate() {
        if keys.get(s).is_none() {
            keys.set(s, Binding::with(Modifier::Menu, Device::ALL[i % 4]));
        }
    }
    for pages in [
        defaults(),
        cheat_pages(&CarouselKeys::default(), &keys, &Controls::default()),
    ] {
        for p in &pages {
            let extra = if p.after_rule.is_empty() {
                0
            } else {
                p.after_rule.len() + 1
            };
            assert!(
                p.rows.len() + extra <= PAGE_ROWS,
                "{} holds {} rows",
                p.title,
                p.rows.len() + extra
            );
        }
        let (_, block) = slot_ui::cheat_columns(&pages);
        assert!(block <= 600.0, "the rows are {block} px wide");
    }
}

#[test]
fn the_settings_row_opens_the_sheet_and_b_goes_back_to_it() {
    let d = tmp_root_with_carts(&["Alpha", "Beta"]);
    let mut s = slot_store::read_slot_state(d.path());
    s.cart = None;
    slot_store::write_slot_state(d.path(), &s).unwrap();
    let mut a = boot(d.path());
    assert!(matches!(a.phase(), Phase::Shelf), "{:?}", a.phase());
    a.apply(Action::QuickMenu);
    for _ in 0..QuickRow::MAIN.len() {
        if a.quick_menu() == Some(QuickRow::CheatSheet) {
            break;
        }
        press(&mut a, Btn::Down);
    }
    assert_eq!(a.quick_menu(), Some(QuickRow::CheatSheet));
    press(&mut a, Btn::A);
    assert_eq!(a.cheat_sheet_page(), Some(0));
    press(&mut a, Btn::Right);
    assert_eq!(a.cheat_sheet_page(), Some(1));
    press(&mut a, Btn::Left);
    press(&mut a, Btn::Left);
    assert_eq!(a.cheat_sheet_page(), Some(a.cheat_sheet_pages().len() - 1));
    press(&mut a, Btn::B);
    assert_eq!(a.cheat_sheet_page(), None);
    assert_eq!(a.quick_menu(), Some(QuickRow::CheatSheet));
}

#[test]
fn start_in_the_switcher_opens_its_page_and_start_closes_it() {
    let d = tmp_root_with_carts(&["Emerald"]);
    slot_store::StateRing::new(d.path(), Platform::Gba, Core::Mgba, "Emerald")
        .push(&[1u8; 64], b"png", "2026-08-09_00-00-00")
        .unwrap();
    let mut a = app_in_switcher(d.path(), "Emerald");
    press(&mut a, Btn::Start);
    let page = a.cheat_sheet_page().expect("the sheet opened");
    assert_eq!(a.cheat_sheet_pages()[page].title, SWITCHER_TITLE);
    press(&mut a, Btn::A);
    assert!(
        matches!(a.phase(), Phase::Polaroids { .. }),
        "A loaded a state"
    );
    press(&mut a, Btn::Start);
    assert_eq!(a.cheat_sheet_page(), None);
    assert!(matches!(a.phase(), Phase::Polaroids { .. }));
}

#[test]
fn the_in_game_menu_opens_the_in_game_page() {
    let d = tmp_root_with_carts(&["Emerald"]);
    let mut a = boot(d.path());
    a.apply(Action::Insert);
    a.on_core_ready();
    for _ in 0..120 {
        a.update(1.0 / 60.0);
    }
    assert!(
        matches!(a.phase(), Phase::Playing { .. }),
        "{:?}",
        a.phase()
    );
    a.apply(Action::QuickMenu);
    for _ in 0..QuickRow::PLAY.len() {
        if a.in_game_menu() == Some(QuickRow::PlayCheatSheet) {
            break;
        }
        press(&mut a, Btn::Down);
    }
    assert_eq!(a.in_game_menu(), Some(QuickRow::PlayCheatSheet));
    press(&mut a, Btn::A);
    let page = a.cheat_sheet_page().expect("the sheet opened");
    assert_eq!(a.cheat_sheet_pages()[page].title, "IN GAME");
    press(&mut a, Btn::B);
    assert_eq!(a.cheat_sheet_page(), None);
    assert_eq!(a.in_game_menu(), Some(QuickRow::PlayCheatSheet));
}

#[test]
fn the_sheet_follows_a_shortcuts_file_on_the_card() {
    let d = tmp_root_with_carts(&["Alpha"]);
    let mut keys = ShortcutKeys::default();
    keys.set(
        Shortcut::Screenshot,
        Binding::with(Modifier::Select, Device::Start),
    );
    write_shortcuts(d.path(), &keys).unwrap();
    let a = boot(d.path());
    assert_eq!(row(&a.cheat_sheet_pages(), "Screenshot"), Some("SEL+START"));
}
