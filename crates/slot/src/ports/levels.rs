//! slot_modded: the volume keys, mute and the brightness and blue light shortcuts while a
//! port plays, with slot's own rules and steps. From keeponjammin/slot-pico (`pico8_hud.rs`,
//! where PICO-8 shares them), cut down to what ports need.

use slot_input::{Action, Millis, MUTE_CHORD_MS};
use slot_store::{SlotState, BLUE_LIGHT_MAX, BRIGHTNESS_MAX, DIM_MAX, VOLUME_MAX};
use slot_ui::HudKind;

/// slot's volume step, as in its games.
pub const VOLUME_STEP: u8 = 5;

/// What to put on the HUD after a change.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct Shown {
    pub kind: HudKind,
    pub value: u8,
    pub muted: bool,
}

fn up(v: u8, step: u8, max: u8) -> u8 {
    v.saturating_add(step).min(max)
}

pub fn level(s: &SlotState, headphones: bool) -> u8 {
    match headphones {
        true => s.volume_hp,
        false => s.volume,
    }
}

fn level_mut(s: &mut SlotState, headphones: bool) -> &mut u8 {
    match headphones {
        true => &mut s.volume_hp,
        false => &mut s.volume,
    }
}

pub fn muted(s: &SlotState, headphones: bool) -> bool {
    match headphones {
        true => s.muted_hp,
        false => s.muted,
    }
}

fn muted_mut(s: &mut SlotState, headphones: bool) -> &mut bool {
    match headphones {
        true => &mut s.muted_hp,
        false => &mut s.muted,
    }
}

/// The volume the speaker or headphones play at, 0 to 100.
pub fn output_volume(s: &SlotState, headphones: bool) -> u8 {
    match muted(s, headphones) {
        true => 0,
        false => level(s, headphones),
    }
}

/// What the brightness bar shows: the dim steps below the backlight, then
/// the backlight's own.
pub fn brightness_level(s: &SlotState) -> u8 {
    DIM_MAX - s.dim.min(DIM_MAX) + s.brightness
}

/// slot's rules for the volume keys and the brightness and blue light
/// shortcuts, as `App::adjust` has them.
#[derive(Default, Debug)]
pub struct Levels {
    vol_before: Vec<(u8, bool, Millis)>,
}

impl Levels {
    pub fn act(
        &mut self,
        s: &mut SlotState,
        headphones: bool,
        action: Action,
        now: Millis,
    ) -> Option<Shown> {
        match action {
            Action::MuteToggle => {
                if let Some((volume, was_muted, _)) = self
                    .vol_before
                    .iter()
                    .find(|(_, _, at)| now.saturating_sub(*at) <= MUTE_CHORD_MS)
                    .copied()
                {
                    *level_mut(s, headphones) = volume;
                    *muted_mut(s, headphones) = was_muted;
                }
                self.vol_before.clear();
                let to = !muted(s, headphones);
                *muted_mut(s, headphones) = to;
                Some(Shown {
                    kind: HudKind::Volume,
                    value: output_volume(s, headphones),
                    muted: to,
                })
            }
            Action::BlueLightUp | Action::BlueLightDown => {
                s.blue_light = match action {
                    Action::BlueLightUp => up(s.blue_light, 1, BLUE_LIGHT_MAX),
                    _ => s.blue_light.saturating_sub(1),
                };
                Some(Shown {
                    kind: HudKind::BlueLight,
                    value: s.blue_light,
                    muted: muted(s, headphones),
                })
            }
            Action::BrightnessUp | Action::BrightnessDown => {
                step_brightness(s, action == Action::BrightnessUp);
                Some(Shown {
                    kind: HudKind::Brightness,
                    value: brightness_level(s),
                    muted: muted(s, headphones),
                })
            }
            Action::VolumeUp | Action::VolumeDown => {
                let was = level(s, headphones);
                let to = match action {
                    Action::VolumeUp => up(was, VOLUME_STEP, VOLUME_MAX),
                    _ => was.saturating_sub(VOLUME_STEP),
                };
                if self.vol_before.len() == 2 {
                    self.vol_before.remove(0);
                }
                self.vol_before.push((was, muted(s, headphones), now));
                *muted_mut(s, headphones) = false;
                *level_mut(s, headphones) = to;
                Some(Shown {
                    kind: HudKind::Volume,
                    value: output_volume(s, headphones),
                    muted: false,
                })
            }
            _ => None,
        }
    }
}

fn step_brightness(s: &mut SlotState, brighter: bool) {
    let dim = match brighter {
        true => s.dim.saturating_sub(1),
        false if s.brightness == 0 => up(s.dim, 1, DIM_MAX),
        false => s.dim,
    };
    if dim != s.dim {
        s.dim = dim;
        return;
    }
    s.brightness = match brighter {
        true => up(s.brightness, 1, BRIGHTNESS_MAX),
        false => s.brightness.saturating_sub(1),
    };
}
