//! slot_modded: the cart a port is drawn as. A port's `port.json` may say
//! `"attr": {"slot_cart": "gb" | "gbc" | "gba"}`, for a port that plays a
//! Game Boy, Game Boy Color or GBA game to sit on the shelf as that cart,
//! and `"slot_shell": "c72129 clear"` for its plastic: a colour, then solid,
//! clear or glitter, as a `Labels/cart_shell.txt` line gives it. Without
//! them, a port is a GBA cart of the default plastic. slot reads the
//! port.json files as it scans the card and keeps what they say here, by
//! each port's stem.

use std::collections::HashMap;
use std::sync::RwLock;

use crate::{Cart, Platform, Recent, ShellChoice};

/// What a port's `port.json` says of its cart.
#[derive(Copy, Clone, PartialEq, Eq, Debug, Default)]
pub struct PortLook {
    /// The platform whose cart it is drawn as (`slot_cart`).
    pub cart: Option<Platform>,
    /// Its plastic (`slot_shell`).
    pub shell: Option<ShellChoice>,
}

static LOOKS: RwLock<Option<HashMap<String, PortLook>>> = RwLock::new(None);

/// The platform a `slot_cart` value names.
pub fn parse(value: &str) -> Option<Platform> {
    match value.trim().to_ascii_lowercase().as_str() {
        "gb" => Some(Platform::Gb),
        "gbc" => Some(Platform::Gbc),
        "gba" => Some(Platform::Gba),
        _ => None,
    }
}

/// The plastic a `slot_shell` value names: "c72129 clear", a colour and
/// solid, clear or glitter.
pub fn parse_shell(value: &str) -> Option<ShellChoice> {
    ShellChoice::parse(&format!("auto {}", value.trim().to_ascii_lowercase()))
}

/// Keeps, by port stem, what each port a scan found says of its cart: a
/// port saying nothing is a plain GBA cart again.
pub fn set(looks: HashMap<String, PortLook>) {
    if let Ok(mut held) = LOOKS.write() {
        let held = held.get_or_insert_with(HashMap::new);
        for (stem, look) in looks {
            match look == PortLook::default() {
                false => held.insert(stem, look),
                true => held.remove(&stem),
            };
        }
    }
}

fn look_of(platform: Platform, stem: &str) -> PortLook {
    if platform != Platform::Ports {
        return PortLook::default();
    }
    LOOKS
        .read()
        .ok()
        .and_then(|held| held.as_ref()?.get(stem).copied())
        .unwrap_or_default()
}

/// The platform whose cart a game of `platform` called `stem` is drawn as:
/// its own, or for a port the one its port.json names, else GBA.
pub fn drawn_as(platform: Platform, stem: &str) -> Platform {
    match platform {
        Platform::Ports => look_of(platform, stem).cart.unwrap_or(Platform::Gba),
        p => p,
    }
}

/// The plastic the port called `stem` asks for in its port.json.
pub fn shell_of(stem: &str) -> Option<ShellChoice> {
    look_of(Platform::Ports, stem).shell
}

impl Cart {
    /// The platform whose cart this one is drawn as: see `drawn_as`.
    pub fn look(&self) -> Platform {
        drawn_as(self.platform, &self.stem)
    }
}

impl Recent {
    /// The platform whose cart this game is drawn as: see `drawn_as`.
    pub fn look(&self) -> Platform {
        drawn_as(self.platform, &self.stem)
    }
}
