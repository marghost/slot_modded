//! slot_modded: fb0 as a port leaves it, for slot to tell whether the port drew, to show a
//! message over it, and to power the port's last frame off into the seated cart as slot does
//! a game's. From keeponjammin/slot-pico (`pico8_menu.rs`, where PICO-8's menu shares it),
//! cut down to what ports need.

use std::os::unix::io::AsRawFd;

const FB: &str = "/dev/fb0";
const FB_SYS: &str = "/sys/class/graphics/fb0";
const FBIOGET_VSCREENINFO: u64 = 0x4600;
const FBIOPAN_DISPLAY: u64 = 0x4606;

/// The first row of the buffer not on screen, when fb0's `all` rows hold two
/// buffers of `rows` and the one on screen starts at row `front`: where the
/// next frame is written before it is shown. `None` with one buffer.
pub fn other_buffer(front: usize, rows: usize, all: usize) -> Option<usize> {
    if rows == 0 || all < rows * 2 {
        return None;
    }
    Some(if front >= rows {
        front - rows
    } else {
        front + rows
    })
}

/// fb0 mapped into memory, every row of its buffers.
///
/// Everything that reads or writes fb0 goes through this rather than
/// read(2) and write(2). On this display a write(2) to /dev/fb0 lands in
/// the CPU's cache while the display reads memory, so lines not yet
/// written back showed an older frame as 16-pixel dashes until they
/// were, a couple of seconds later. fb0's own mapping is write-combined:
/// what goes into it is what the display shows.
struct Mapped {
    ptr: *mut u8,
    len: usize,
}

impl Mapped {
    fn open() -> Option<Mapped> {
        let stride: usize = std::fs::read_to_string(format!("{FB_SYS}/stride"))
            .ok()?
            .trim()
            .parse()
            .ok()?;
        let len = stride.checked_mul(virtual_rows()?)?;
        if len == 0 {
            return None;
        }
        let fb = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(FB)
            .ok()?;
        let ptr = unsafe {
            libc::mmap(
                std::ptr::null_mut(),
                len,
                libc::PROT_READ | libc::PROT_WRITE,
                libc::MAP_SHARED,
                fb.as_raw_fd(),
                0,
            )
        };
        if ptr == libc::MAP_FAILED {
            eprintln!("slot: ports: could not map fb0");
            return None;
        }
        Some(Mapped {
            ptr: ptr.cast(),
            len,
        })
    }

    fn bytes(&self) -> &[u8] {
        unsafe { std::slice::from_raw_parts(self.ptr, self.len) }
    }

    fn bytes_mut(&mut self) -> &mut [u8] {
        unsafe { std::slice::from_raw_parts_mut(self.ptr, self.len) }
    }
}

impl Drop for Mapped {
    fn drop(&mut self) {
        unsafe { libc::munmap(self.ptr.cast(), self.len) };
    }
}

/// One frame as fb0 holds it: the rows of a buffer, graded the way they
/// were drawn, ready to go back into fb0 as they are.
pub struct Still {
    rows: Vec<u8>,
    stride: usize,
    w: usize,
    h: usize,
}

impl Still {
    /// The frame on screen now.
    pub fn take() -> Option<Still> {
        let (stride, y0) = front_buffer()?;
        let (w, h) = visible_size()?;
        let fb = Mapped::open()?;
        let rows = fb.bytes().get(y0 * stride..(y0 + h) * stride)?.to_vec();
        Some(Still { rows, stride, w, h })
    }

    /// Whether `other` is this very frame.
    pub fn same(&self, other: &Still) -> bool {
        self.rows == other.rows
    }

    /// This frame with `draw` done to it: its rows, how many bytes
    /// each, and how many pixels across and down, BGRA.
    pub fn drawn(&self, draw: impl FnOnce(&mut [u8], usize, usize, usize)) -> Still {
        let mut rows = self.rows.clone();
        draw(&mut rows, self.stride, self.w, self.h);
        Still { rows, ..*self }
    }

    /// Puts this frame in every buffer of fb0, so it stays on screen
    /// whichever buffer is shown and whatever the port last drew.
    pub fn show(&self) {
        let Some(mut fb) = Mapped::open() else {
            return;
        };
        let mem = fb.bytes_mut();
        let len = self.rows.len();
        let mut at = 0;
        while at + len <= mem.len() {
            mem[at..at + len].copy_from_slice(&self.rows);
            at += len;
        }
    }
}

/// Leaves a game the way slot leaves one: `game` powers off over
/// `under`, squashing to a line and then a dot, a little bright at the
/// end, on slot's own curve and time. `under` is the frame slot showed
/// as it handed over, the cart seated in the slot; it stays on screen
/// after, so slot can start again on it and eject the cart.
pub fn power_off(game: &Still, under: &Still) {
    let same = (game.stride, game.w, game.h) == (under.stride, under.w, under.h)
        && game.rows.len() == under.rows.len();
    if !same {
        return under.show();
    }
    let (w, h, stride) = (under.w, under.h, under.stride);
    let mut frame = vec![0u8; under.rows.len()];
    let began = std::time::Instant::now();
    loop {
        let k = (began.elapsed().as_secs_f32() / crate::app::POWER_OFF_S).min(1.0);
        let power = 1.0 - k;
        if power <= 0.0 {
            break;
        }
        frame.copy_from_slice(&under.rows);
        let (sx, sy) = slot_gfx::screen_squash(w as f32, h as f32, power);
        let rw = ((w as f32 * sx).round() as usize).clamp(1, w);
        let rh = ((h as f32 * sy).round() as usize).clamp(1, h);
        let (rx, ry) = ((w - rw) / 2, (h - rh) / 2);
        let gain = slot_gfx::screen_brightness(power);
        for y in 0..rh {
            let src = &game.rows[(y * h / rh) * stride..];
            let dst = (ry + y) * stride + rx * 4;
            for x in 0..rw {
                let s = (x * w / rw) * 4;
                let d = dst + x * 4;
                for c in 0..3 {
                    frame[d + c] = (f32::from(src[s + c]) * gain).min(255.0) as u8;
                }
                frame[d + 3] = src[s + 3];
            }
        }
        flip_rows(&frame, h);
    }
    under.show();
}

/// fb0's visible size, xres by yres.
fn visible_size() -> Option<(usize, usize)> {
    let fb = std::fs::OpenOptions::new().read(true).open(FB).ok()?;
    let mut info = [0u32; 40];
    let got = unsafe { libc::ioctl(fb.as_raw_fd(), FBIOGET_VSCREENINFO as _, info.as_mut_ptr()) };
    (got == 0 && info[0] > 0 && info[1] > 0).then(|| (info[0] as usize, info[1] as usize))
}

/// Writes `rows`, fb0's own layout, into the buffer not on screen and
/// shows it; over the buffer on screen when there is only one.
fn flip_rows(rows: &[u8], h: usize) {
    let Some((stride, front)) = front_buffer() else {
        return;
    };
    let Some(mut fb) = Mapped::open() else {
        return;
    };
    let target = back_buffer(front, h).unwrap_or(front);
    let at = target * stride;
    let Some(dst) = fb.bytes_mut().get_mut(at..at + rows.len()) else {
        return;
    };
    dst.copy_from_slice(rows);
    if target != front {
        pan_to(target);
    }
}

/// fb0's row stride, and the first row of the buffer on screen, when it
/// is 32-bit.
fn front_buffer() -> Option<(usize, usize)> {
    let sys = |name: &str| std::fs::read_to_string(format!("{FB_SYS}/{name}")).ok();
    if sys("bits_per_pixel")?.trim() != "32" {
        return None;
    }
    let stride = sys("stride")?.trim().parse().ok()?;
    let y0 = sys("pan")?.trim().split(',').nth(1)?.parse().ok()?;
    Some((stride, y0))
}

/// How many rows fb0 has in all, its buffers stacked one under another.
fn virtual_rows() -> Option<usize> {
    let text = std::fs::read_to_string(format!("{FB_SYS}/virtual_size")).ok()?;
    text.trim().split(',').nth(1)?.parse().ok()
}

/// The first row of the buffer that is not on screen, when fb0 has two
/// buffers of `rows`: where the next frame is written before it is shown.
fn back_buffer(front: usize, rows: usize) -> Option<usize> {
    other_buffer(front, rows, virtual_rows()?)
}

/// Puts the buffer starting at row `y0` on screen. The display changes
/// buffers between refreshes, so a frame is never shown half written.
fn pan_to(y0: usize) -> bool {
    let Ok(fb) = std::fs::OpenOptions::new().read(true).write(true).open(FB) else {
        return false;
    };
    // struct fb_var_screeninfo: 40 words, yoffset the sixth.
    let mut info = [0u32; 40];
    let got = unsafe { libc::ioctl(fb.as_raw_fd(), FBIOGET_VSCREENINFO as _, info.as_mut_ptr()) };
    if got != 0 {
        return false;
    }
    info[4] = 0;
    info[5] = y0 as u32;
    unsafe { libc::ioctl(fb.as_raw_fd(), FBIOPAN_DISPLAY as _, info.as_ptr()) == 0 }
}
