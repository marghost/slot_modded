//! slot_modded: the button cheat sheet's pages, written from the user's own
//! bindings (Settings > Controls), so a remapped key shows as remapped. An
//! action bound to nothing is left off. Gestures slot does not let the user
//! remap (MENU taps, A on the shelf, the switcher keys) are written as is.

use slot_store::{
    Binding, CarouselAction, CarouselKeys, Controls, Device, GameButton, Shortcut, ShortcutKeys,
};
use slot_ui::CheatPage;

/// The most rows a page holds above its legend.
pub const PAGE_ROWS: usize = 9;

/// The title of the page the switcher's START opens on.
pub const SWITCHER_TITLE: &str = "STATE SWITCHER";

/// The first page titled `title`, or the first page.
pub fn page_titled(pages: &[CheatPage], title: &str) -> usize {
    pages.iter().position(|p| p.title == title).unwrap_or(0)
}

/// Every page, in order: SHELF, SHELF TOOLS, IN GAME, SCREEN & SOUND,
/// STATE SWITCHER.
pub fn cheat_pages(
    carousel: &CarouselKeys,
    shortcuts: &ShortcutKeys,
    controls: &Controls,
) -> Vec<CheatPage> {
    let shelf = |a| carousel.get(a);
    let key = |s| shortcuts.get(s);
    let mut rows = Rows::default();
    let mut pages = Vec::new();

    rows.fixed("Left / Right", "Browse games");
    rows.fixed("Up / Down", "Jump to next letter");
    rows.pair(
        shelf(CarouselAction::PreviousShelf),
        shelf(CarouselAction::NextShelf),
        "Switch shelf",
    );
    rows.one(shelf(CarouselAction::Favorite), "Add / remove favorite");
    rows.held(shelf(CarouselAction::Favorite), "Add to a collection");
    rows.one(shelf(CarouselAction::ForgetRecent), "Remove from Recents");
    rows.fixed("Tap A", "Play game");
    rows.fixed("Hold A", "Start game fresh");
    rows.fixed("START", "Pick emulator");
    rows.pages("SHELF", &[], &mut pages);

    rows.fixed("MENU", "Settings");
    rows.fixed("Tap SELECT", "Cart Studio");
    rows.fixed("Hold SELECT", "Select games");
    rows.pair(
        shelf(CarouselAction::PreviousCollection),
        shelf(CarouselAction::NextCollection),
        "Switch collection",
    );
    rows.pages("SHELF TOOLS", &[], &mut pages);

    rows.fixed("MENU", "In-game menu");
    rows.fixed("Hold MENU", "Eject game");
    rows.fixed("MENU x2", "Save state switcher");
    rows.pair(
        key(Shortcut::SaveState),
        key(Shortcut::LoadState),
        "Save / load state",
    );
    rows.held(key(Shortcut::Rewind), "Rewind");
    rows.held(key(Shortcut::FastForward), "Fast-forward");
    if key(Shortcut::FastForward) == Binding::plain(Device::R2) {
        rows.fixed("R2 x2", "Lock fast-forward");
    }
    rows.one(key(Shortcut::FastForwardToggle), "Fast-forward on / off");
    rows.pair(
        controls.game(GameButton::TurboA),
        controls.game(GameButton::TurboB),
        "Turbo A / Turbo B",
    );
    rows.one(key(Shortcut::Reset), "Reset game");
    rows.one(key(Shortcut::Guide), "Guide");
    rows.fixed("SEL+MENU", "Game menu");
    rows.pages("IN GAME", &[], &mut pages);

    rows.pair(
        key(Shortcut::BrightnessUp),
        key(Shortcut::BrightnessDown),
        "Brightness",
    );
    rows.pair(
        key(Shortcut::BlueLightDown),
        key(Shortcut::BlueLightUp),
        "Blue light",
    );
    rows.pair(
        key(Shortcut::SunlightUp),
        key(Shortcut::SunlightDown),
        "Sunlight",
    );
    rows.pair(
        key(Shortcut::ShaderBack),
        key(Shortcut::ShaderNext),
        "Prev / next shader",
    );
    rows.one(key(Shortcut::ColorCorrection), "Color correction");
    rows.one(key(Shortcut::Screenshot), "Screenshot");
    rows.pair(
        key(Shortcut::PaletteBack),
        key(Shortcut::PaletteNext),
        "GB palette (if on)",
    );
    rows.fixed("L1 / R1", "GB/GBC stretch / 1:1");
    rows.fixed("VOL+ / VOL-", "Volume");
    rows.fixed("VOL+ + VOL-", "Mute");
    rows.pages("SCREEN & SOUND", &[], &mut pages);

    rows.fixed("Left / Right", "Browse states");
    rows.fixed("A", "Load this state");
    rows.fixed("Y", "Delete this state");
    rows.fixed("X", "Undo save / load");
    rows.fixed("B", "Back");
    rows.fixed("START", "Button cheat sheet");
    rows.pages(
        SWITCHER_TITLE,
        &[
            ("Close lid", "Sleep, screen off"),
            ("Hold POWER", "Power off"),
        ],
        &mut pages,
    );
    pages
}

#[derive(Default)]
struct Rows(Vec<(String, String)>);

impl Rows {
    fn fixed(&mut self, keys: &str, what: &str) {
        self.0.push((keys.into(), what.into()));
    }

    fn one(&mut self, binding: Option<Binding>, what: &str) {
        if binding.is_some() {
            self.0.push((Binding::text(binding), what.into()));
        }
    }

    fn held(&mut self, binding: Option<Binding>, what: &str) {
        if binding.is_some() {
            self.0
                .push((format!("Hold {}", Binding::text(binding)), what.into()));
        }
    }

    fn pair(&mut self, first: Option<Binding>, second: Option<Binding>, what: &str) {
        if let Some(keys) = pair_text(first, second) {
            self.0.push((keys, what.into()));
        }
    }

    /// The rows so far as pages titled `title`, as many as they need, with
    /// `after_rule` under a rule on the last.
    fn pages(
        &mut self,
        title: &'static str,
        after_rule: &[(&str, &str)],
        out: &mut Vec<CheatPage>,
    ) {
        let rows = std::mem::take(&mut self.0);
        let last_room = PAGE_ROWS.saturating_sub(after_rule.len() + 1).max(1);
        let mut rest = rows.as_slice();
        loop {
            let room = if rest.len() <= last_room {
                rest.len()
            } else {
                rest.len().min(PAGE_ROWS)
            };
            let (now, later) = rest.split_at(room);
            rest = later;
            let last = rest.is_empty();
            out.push(CheatPage {
                title,
                rows: now.to_vec(),
                after_rule: match last {
                    true => after_rule
                        .iter()
                        .map(|(k, w)| (k.to_string(), w.to_string()))
                        .collect(),
                    false => Vec::new(),
                },
            });
            if last {
                break;
            }
        }
    }
}

/// Two bindings in one chip: `SEL+UP/DOWN` when they share a modifier,
/// `L1 / R1` otherwise, the one alone when the other is unbound.
pub fn pair_text(first: Option<Binding>, second: Option<Binding>) -> Option<String> {
    match (first, second) {
        (None, None) => None,
        (Some(_), None) => Some(Binding::text(first)),
        (None, Some(_)) => Some(Binding::text(second)),
        (Some(a), Some(b)) if a.modifier.is_some() && a.modifier == b.modifier => {
            let lead = Binding::text(first);
            let (lead, _) = lead.rsplit_once('+')?;
            Some(format!("{lead}+{}/{}", a.button.label(), b.button.label()))
        }
        _ => Some(format!(
            "{} / {}",
            Binding::text(first),
            Binding::text(second)
        )),
    }
}
