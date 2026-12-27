//! slot_modded (from keeponjammin/slot-pico, without its PICO-8): handing the
//! device to a port and taking it back, and the boot screen shown meanwhile,
//! as the frontend sees them.

use super::*;

/// The boot screen's texture, and which one is in it.
#[derive(Default)]
pub(super) struct BootFace {
    tex: Option<TexId>,
    sent: Option<u64>,
}

impl Frontend {
    /// Puts each boot screen in its texture once, and tells the app which.
    pub(super) fn sync_boot_screen(&mut self, compositor: &mut Compositor) {
        let mut uploaded = None;
        if let Some((id, rgba, w, h)) = self.session.app().boot_screen() {
            if self.boot.sent != Some(id) {
                uploaded = Some((id, upload_rgba(compositor, &mut self.boot.tex, w, h, rgba)));
            }
        }
        if let Some((id, tex)) = uploaded {
            self.boot.sent = Some(id);
            self.session.app_mut().set_boot_face(id, tex);
        }
    }

    /// What slot is handing the device to, now that the seated cart is held
    /// in the slot. slot's sound is let go meanwhile: the device takes a
    /// quarter of a second to close.
    pub fn take_hand_off(&mut self) -> Option<crate::outside::Outside> {
        let launch = self.session.app_mut().take_hand_off()?;
        self.session.close_audio_soon();
        Some(launch)
    }

    /// The device is slot's again. The presses made while it was not are
    /// dropped, though slot learns which buttons are still down, and time
    /// picks up from now rather than jumping over the port.
    pub fn back_from_outside(&mut self, input: &mut dyn InputSource) {
        let stale = input.poll(self.now());
        self.session.observe(stale);
        self.session.reopen_audio();
        self.last = Instant::now();
        self.session.app_mut().back_from_outside();
    }

    /// For a frontend that cannot run a port, as on a PC: says so and ejects.
    pub fn hand_off_by_relaunch(&mut self, outside: &crate::outside::Outside) {
        self.session.app_mut().hand_off_by_relaunch(outside);
        // `take_hand_off` let slot's sound go for the port: take it back.
        self.session.reopen_audio();
    }
}
