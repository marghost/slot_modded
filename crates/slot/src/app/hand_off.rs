//! slot_modded: handing the device to a port and taking it back, from
//! keeponjammin/slot-pico (`app/hand_off.rs`) without its PICO-8. The cart is
//! seated as any other, its boot screen comes on, and slot stands still on
//! that frame until the port quits and the cart is ejected.

use super::*;

/// The longest first step a cart takes into the slot: one frame.
pub(super) const FIRST_STEP_S: f32 = 1.0 / 60.0;

/// When slot hands a port the device: once the cart is seated and its screen
/// has powered on, as a game's does, onto the port's boot screen (see
/// `boot_screen`), which then sharpens and is seen whole. It stays on screen
/// while the port starts.
pub const HAND_OFF_AT: f32 = INSERT_S + POWER_ON_S + BOOT_SHARPEN_S + BOOT_HOLD_S;

/// The boot screen shows first as a game frame, which the power-on lights,
/// then whole, over this long.
const BOOT_SHARPEN_S: f32 = 0.15;
const BOOT_HOLD_S: f32 = 0.05;

/// What the app keeps for the hand-off.
#[derive(Default)]
pub(super) struct HandOff {
    /// What slot hands the device to next, set once the seated cart is held
    /// in the slot: the frontend runs it and calls `back_from_outside`.
    outside: Option<crate::outside::Outside>,
    /// What the screen shows while a port starts: made on a thread of its own
    /// while the cart goes in, numbered so the frontend uploads each once,
    /// and the texture it is in.
    boot: Option<(u64, crate::boot_screen::Boot)>,
    boot_job: Option<(u64, std::thread::JoinHandle<crate::boot_screen::Boot>)>,
    boot_face: Option<(u64, TexId)>,
    boot_next: u64,
    /// Whether the cart in the slot is a port, played by handing the device
    /// over instead of by a core. Set as it goes in.
    pub(super) seated: bool,
}

/// The boot screen of the port `cart` on a `w` by `h` screen: its screenshot
/// and its name.
fn boot_screen_of(cart: &Cart, w: u32, h: u32) -> crate::boot_screen::Boot {
    let picture = crate::ports::boot_picture(&cart.rom);
    let title = crate::ports::title(&cart.rom).unwrap_or_else(|| cart.stem.clone());
    crate::boot_screen::compose(picture.as_ref(), &title, w, h)
}

impl App {
    /// slot starts again with a port still in the slot, at `i` on shelf `at`,
    /// after a crash or a power cut: picks up from there and ejects it.
    pub(super) fn eject_seated(&mut self, at: usize, i: usize) {
        self.shelf_at = at;
        self.shelf_mut().select(i);
        self.eject_on_return(i);
    }

    /// Notes whether the cart at `at`, going in, is a port, and if it is,
    /// starts making its boot screen.
    pub(super) fn seat_outside(&mut self, at: usize, outside: bool) {
        self.hand_off.seated = outside;
        self.hand_off.boot = None;
        self.hand_off.boot_job = None;
        if outside {
            let id = self.hand_off.boot_next;
            self.hand_off.boot_next += 1;
            let canvas = self.canvas();
            let (w, h) = (canvas.w.round() as u32, canvas.h.round() as u32);
            // slot_modded: the gen1recomp cart starts gen1recomp, and shows its screen.
            let cart = self.gen1_boot_cart(self.shelf().carts[at].clone());
            self.hand_off.boot_job = std::thread::Builder::new()
                .name("slot-boot-screen".into())
                .spawn(move || boot_screen_of(&cart, w, h))
                .ok()
                .map(|job| (id, job));
        }
    }

    /// A port gave the device back: the screen shows the cart seated in the
    /// slot, as slot left it, so slot picks up from there and ejects the cart
    /// onto the shelf.
    fn eject_on_return(&mut self, i: usize) {
        let cart = self.shelf().carts[i].clone();
        eprintln!(
            "slot: {} came back from {}, ejecting",
            cart.stem,
            cart.platform.name()
        );
        self.seated_platform = Some(cart.platform);
        self.hand_off.seated = true;
        self.phase = Phase::Ejecting {
            cart: cart.stem,
            t: -EJECT_HOLD_S,
        };
    }

    /// What slot is handing the device to, once the seated cart is held in
    /// the slot. slot keeps running meanwhile, stopped on that frame.
    pub fn handing_off(&self) -> Option<&crate::outside::Outside> {
        self.hand_off.outside.as_ref()
    }

    /// Takes what to hand the device to, for the frontend to run.
    pub fn take_hand_off(&mut self) -> Option<crate::outside::Outside> {
        self.hand_off.outside.take()
    }

    /// For a frontend that cannot run a port itself, as on a PC: says so and
    /// ejects the cart.
    pub fn hand_off_by_relaunch(&mut self, outside: &crate::outside::Outside) {
        let crate::outside::Outside::Port(script, _) = outside;
        eprintln!(
            "slot: ports: {} plays on the console only",
            script.display()
        );
        self.hud.toast(Toast::PortsConsoleOnly, self.now());
        self.back_from_outside();
    }

    /// The port slot handed the device to has given it back, with the seated
    /// cart on screen as slot left it: pick up the levels it may have
    /// changed, and eject the cart onto the shelf.
    pub fn back_from_outside(&mut self) {
        self.hand_off.outside = None;
        self.hand_off.boot = None;
        self.hand_off.boot_job = None;
        // The frame that handed off had just begun to light the screen; the
        // one on screen is the seated cart before that, as slot left it.
        self.screen = 0.0;
        let Some(root) = self.root.clone() else {
            return;
        };
        let disk = read_slot_state(&root);
        self.state.volume = disk.volume;
        self.state.volume_hp = disk.volume_hp;
        self.state.muted = disk.muted;
        self.state.muted_hp = disk.muted_hp;
        self.state.brightness = disk.brightness;
        self.state.dim = disk.dim;
        // The blue light shortcut works in a port too.
        self.state.blue_light = disk.blue_light;
        if let Some(power) = &mut self.power {
            power.set_backlight(self.state.brightness + 1);
        }
        let Some(cart) = self.seated_cart().cloned() else {
            self.phase = Phase::Shelf;
            return;
        };
        // PortMaster may have installed ports: put them on the shelf, and cut
        // their labels. slot_modded: and gen1recomp, from its GAMES page.
        if crate::ports::is_tool_cart(&cart.rom) {
            self.start_port_labels();
            if let Ok(carts) = scan(&root) {
                self.adopt_rescan(carts);
            }
        }
        match self
            .shelf()
            .carts
            .iter()
            .position(|c| c.stem == cart.stem && c.platform == cart.platform)
        {
            Some(i) => self.eject_on_return(i),
            None => {
                self.phase = Phase::Ejecting {
                    cart: cart.stem,
                    t: -EJECT_HOLD_S,
                }
            }
        }
    }

    /// Whether playing `cart` hands the device to another program instead of
    /// loading a core: a port always does.
    pub(super) fn hands_off(&self, cart: &Cart) -> bool {
        cart.platform == Platform::Ports
    }

    /// Whether the cart in the slot is played by handing the device over, not by a core.
    pub fn seated_outside(&self) -> bool {
        self.hand_off.seated && self.seated_cart().is_some()
    }

    /// Whether a port is in the slot with the screen still off: the frame the
    /// port powers off into when it leaves, and slot ejects the cart from.
    pub fn seated_dark(&self) -> bool {
        self.seated_outside()
            && self.screen <= 0.0
            && matches!(
                self.phase,
                Phase::Inserting { t, resumed: false, .. } if (SEATED_AT..INSERT_S).contains(&t)
            )
    }

    /// A port plays the insert like any other cart: once it is seated and
    /// held, slot hands the device over, leaving that frame on screen while
    /// the port starts.
    pub(super) fn hand_off_when_seated(&mut self) {
        if self.relaunching || self.hand_off.outside.is_some() {
            return;
        }
        let Phase::Inserting {
            t, resumed: false, ..
        } = self.phase
        else {
            return;
        };
        // The screen powers on first, as a game's does, onto the boot
        // screen, which then stays while the port starts. It is made while
        // the cart goes in; one not made by now is waited for here.
        if t >= HAND_OFF_AT && self.hand_off.seated {
            if let Some((id, job)) = self.hand_off.boot_job.take() {
                self.hand_off.boot = job.join().ok().map(|boot| (id, boot));
            }
            self.hand_off();
        }
    }

    pub(super) fn poll_boot_screen(&mut self) {
        if self
            .hand_off
            .boot_job
            .as_ref()
            .is_some_and(|(_, j)| j.is_finished())
        {
            if let Some((id, job)) = self.hand_off.boot_job.take() {
                self.hand_off.boot = job.join().ok().map(|boot| (id, boot));
            }
        }
    }

    /// The boot screen as a game frame, while the screen powers on onto it:
    /// what goes on the panel in place of a game's. `None` while it is still
    /// being made, and the panel powers on dark.
    pub fn panel_still(&self) -> Option<&[u8]> {
        if !self.powering_up() || !self.hand_off.seated {
            return None;
        }
        self.hand_off.boot.as_ref().map(|(_, b)| b.still.as_slice())
    }

    /// The boot screen whole, for the frontend to upload once, by its
    /// number: RGBA, `w` by `h`.
    pub fn boot_screen(&self) -> Option<(u64, &[u8], u32, u32)> {
        self.hand_off
            .boot
            .as_ref()
            .map(|(id, b)| (*id, b.screen.as_slice(), b.w, b.h))
    }

    /// The texture the frontend put boot screen `id` in.
    pub fn set_boot_face(&mut self, id: u64, face: TexId) {
        self.hand_off.boot_face = Some((id, face));
    }

    /// The boot screen whole over the powered panel, once it is lit: it
    /// sharpens out of the game frame the power-on lit.
    pub(super) fn draw_boot_screen(&self, out: &mut Vec<Draw>) {
        let Phase::Inserting { t, .. } = self.phase else {
            return;
        };
        let (Some((id, _)), Some((face_id, tex))) = (&self.hand_off.boot, self.hand_off.boot_face)
        else {
            return;
        };
        if *id != face_id || !self.hand_off.seated {
            return;
        }
        let alpha = ((t - INSERT_S - POWER_ON_S) / BOOT_SHARPEN_S).clamp(0.0, 1.0);
        if alpha <= 0.0 {
            return;
        }
        let canvas = self.canvas();
        out.push(Draw::Tex {
            x: 0.0,
            y: 0.0,
            w: canvas.w,
            h: canvas.h,
            tex,
            alpha,
        });
    }

    /// A port runs as its own program: remember where the shelf was and that
    /// the cart is in the slot, so slot starting after a crash or a power cut
    /// ejects it, and leave what to run for the frontend. slot stays up,
    /// stopped on the seated cart, while the port has the device.
    fn hand_off(&mut self) {
        self.play_held = None;
        let Some(cart) = self.seated_cart().cloned() else {
            return;
        };
        eprintln!(
            "slot: handing off {} at {:.1} ms",
            cart.stem,
            crate::boot_time::ms()
        );
        self.stop_romm();
        self.remember_shelf();
        self.state.played(cart.platform, &cart.stem);
        self.state.cart = Some(cart.stem);
        self.state.cart_platform = Some(cart.platform);
        self.persist();
        // slot stands still while the port runs: hold the radio now, for
        // PortMaster, rather than once the shelf would have settled.
        if self.wifi_wanted() {
            self.hold_wifi();
        }
        let outside = self
            .gen1_hand_off(&cart.rom)
            .unwrap_or_else(|| crate::outside::Outside::Port(cart.rom.clone(), Vec::new()));
        self.hand_off.outside = Some(outside);
    }

    /// Whether the PortMaster cart is in the slot. PortMaster finds and
    /// installs ports over the network, and looks for it only as it starts:
    /// the radio stays held while it has the device.
    pub(super) fn portmaster_seated(&self) -> bool {
        self.seated_cart()
            .is_some_and(|c| c.platform == Platform::Ports && crate::ports::is_portmaster(&c.rom))
    }
}
