//! slot_modded (from keeponjammin/slot-pico): a new window surface on fb0, for after a port
//! has drawn into it.

use super::*;

/// An EGL window surface on fb0, through `window` when the driver takes it.
unsafe fn window_surface(
    egl: &Egl,
    display: Ptr,
    config: Ptr,
    window: &mut FbdevWindow,
) -> Result<Ptr, GfxError> {
    let native = window as *mut FbdevWindow as Ptr;
    let mut surface = (egl.create_window_surface)(display, config, native, std::ptr::null());
    if surface.is_null() {
        surface =
            (egl.create_window_surface)(display, config, std::ptr::null_mut(), std::ptr::null());
    }
    match surface.is_null() {
        true => Err(egl.fail("eglCreateWindowSurface")),
        false => Ok(surface),
    }
}

/// A new window surface for `s` on fb0, keeping its context and everything in it: see
/// `Surface::renew`.
pub(super) fn renew(s: &mut FbdevSurface) -> Result<(), GfxError> {
    unsafe {
        let none = std::ptr::null_mut();
        (s.egl.make_current)(s.display, none, none, none);
        (s.egl.destroy_surface)(s.display, s.surface);
        s.surface = window_surface(&s.egl, s.display, s.config, &mut s.window)?;
        if (s.egl.make_current)(s.display, s.surface, s.surface, s.context) == 0 {
            return Err(s.egl.fail("eglMakeCurrent"));
        }
        (s.egl.swap_interval)(s.display, 1);
    }
    Ok(())
}
