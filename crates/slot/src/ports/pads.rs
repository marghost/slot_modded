//! slot_modded: the gamepads a port's SDL is told of, from keeponjammin/slot-pico
//! (`pico8.rs`, where PICO-8 shares them), cut down to what ports need.

use std::path::{Path, PathBuf};

use slot_input::Btn;

use crate::input::evdev::Keymap;

/// What SDL learns about a gamepad from sysfs, enough to name it in a
/// `SDL_GAMECONTROLLERCONFIG` mapping.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Pad {
    pub name: String,
    pub bus: u16,
    pub vendor: u16,
    pub product: u16,
    pub version: u16,
    /// Key codes the device reports, lowest first.
    pub keys: Vec<u16>,
    /// Absolute axes the device reports, lowest first.
    pub axes: Vec<u16>,
}

const BTN_JOYSTICK: u16 = 0x120;
const KEY_MAX: u16 = 0x2ff;
const ABS_MAX: u16 = 0x3f;
const ABS_HAT0X: u16 = 0x10;
const ABS_HAT3Y: u16 = 0x17;

impl Pad {
    pub fn read(sys_device: &Path) -> Option<Pad> {
        let text = |p: &str| {
            std::fs::read_to_string(sys_device.join(p))
                .ok()
                .map(|s| s.trim().to_string())
        };
        let hex = |p: &str| text(p).and_then(|s| u16::from_str_radix(&s, 16).ok());
        let bits = |p: &str, max: u16| {
            let mask = text(p).unwrap_or_default();
            (0..=max)
                .filter(|b| slot_power::has_bit(&mask, *b))
                .collect::<Vec<u16>>()
        };
        Some(Pad {
            name: text("name")?,
            bus: hex("id/bustype").unwrap_or(0),
            vendor: hex("id/vendor").unwrap_or(0),
            product: hex("id/product").unwrap_or(0),
            version: hex("id/version").unwrap_or(0),
            keys: bits("capabilities/key", KEY_MAX),
            axes: bits("capabilities/abs", ABS_MAX),
        })
    }

    /// SDL's joystick GUID for this device, as SDL 2.0 builds before 2.26
    /// write it. Later SDL adds a name checksum in bytes 2 and 3 but still
    /// matches a mapping that leaves them zero.
    pub fn guid(&self) -> String {
        let mut g = [0u8; 16];
        g[0..2].copy_from_slice(&self.bus.to_le_bytes());
        if self.vendor != 0 && self.product != 0 {
            g[4..6].copy_from_slice(&self.vendor.to_le_bytes());
            g[8..10].copy_from_slice(&self.product.to_le_bytes());
            g[12..14].copy_from_slice(&self.version.to_le_bytes());
        } else {
            let name = self.name.as_bytes();
            let n = name.len().min(12);
            g[4..4 + n].copy_from_slice(&name[..n]);
        }
        g.iter().map(|b| format!("{b:02x}")).collect()
    }

    /// SDL numbers buttons from BTN_JOYSTICK up, then the codes below it.
    fn button(&self, code: u16) -> Option<usize> {
        let order = self
            .keys
            .iter()
            .filter(|&&k| k >= BTN_JOYSTICK)
            .chain(self.keys.iter().filter(|&&k| k < BTN_JOYSTICK));
        order.enumerate().find(|(_, &k)| k == code).map(|(i, _)| i)
    }

    /// SDL numbers every absolute axis but the hats in code order.
    fn axis(&self, code: u16) -> Option<usize> {
        self.axes
            .iter()
            .filter(|&&a| !(ABS_HAT0X..=ABS_HAT3Y).contains(&a))
            .position(|&a| a == code)
    }

    fn has_hat(&self) -> bool {
        self.axes.contains(&ABS_HAT0X) && self.axes.contains(&(ABS_HAT0X + 1))
    }

    /// One `SDL_GAMECONTROLLERCONFIG` line. Buttons are placed by where they
    /// sit, as SDL expects: the bottom face button is SDL's `a` and the
    /// right one is `b`.
    pub fn mapping(&self, keymap: Keymap) -> Option<String> {
        let code_of = |btn: Btn| {
            self.keys
                .iter()
                .copied()
                .find(|&code| keymap.btn(code) == Some(btn))
        };
        let mut fields = vec![self.guid(), self.name.replace(',', " ")];
        let buttons = [
            ("a", Btn::B),
            ("b", Btn::A),
            ("x", Btn::Y),
            ("y", Btn::X),
            ("back", Btn::Select),
            ("start", Btn::Start),
            ("leftshoulder", Btn::L1),
            ("rightshoulder", Btn::R1),
            ("lefttrigger", Btn::L2),
            ("righttrigger", Btn::R2),
        ];
        let mut mapped = 0;
        for (field, btn) in buttons {
            if let Some(index) = code_of(btn).and_then(|code| self.button(code)) {
                fields.push(format!("{field}:b{index}"));
                mapped += 1;
            }
        }
        if mapped < 2 {
            return None;
        }
        if self.has_hat() {
            fields.extend(
                ["dpup:h0.1", "dpright:h0.2", "dpdown:h0.4", "dpleft:h0.8"].map(String::from),
            );
        } else {
            for (field, btn) in [
                ("dpup", Btn::Up),
                ("dpdown", Btn::Down),
                ("dpleft", Btn::Left),
                ("dpright", Btn::Right),
            ] {
                if let Some(index) = code_of(btn).and_then(|code| self.button(code)) {
                    fields.push(format!("{field}:b{index}"));
                }
            }
        }
        let [x, y] = keymap.stick_axes();
        if let (Some(x), Some(y)) = (self.axis(x), self.axis(y)) {
            fields.push(format!("leftx:a{x}"));
            fields.push(format!("lefty:a{y}"));
        }
        fields.push("platform:Linux".into());
        Some(fields.join(",") + ",")
    }
}

/// Every gamepad the keymap reads, with its device node and SDL mapping line.
fn controllers(keymap: Keymap, dev: &Path, sys: &Path) -> Vec<(PathBuf, String)> {
    keymap
        .pick_devices(dev, sys)
        .into_iter()
        .filter_map(|node| {
            let pad = Pad::read(&sys.join(node.file_name()?).join("device"))?;
            let line = pad.mapping(keymap)?;
            Some((node, line))
        })
        .collect()
}

/// Every gamepad the keymap reads, as SDL mapping lines.
pub fn controller_mappings(keymap: Keymap, dev: &Path, sys: &Path) -> Vec<String> {
    let mut lines: Vec<String> = controllers(keymap, dev, sys)
        .into_iter()
        .map(|(_, line)| line)
        .collect();
    lines.dedup();
    lines
}

/// The gamepads for `SDL_JOYSTICK_DEVICE`, colon separated. BaseOS runs no
/// udevd, so nothing tags a device as a joystick and SDL 2.0.12's udev scan
/// finds none. Named here, SDL opens each and checks its buttons itself.
pub fn joystick_devices(keymap: Keymap, dev: &Path, sys: &Path) -> String {
    controllers(keymap, dev, sys)
        .iter()
        .map(|(node, _)| node.display().to_string())
        .collect::<Vec<_>>()
        .join(":")
}
