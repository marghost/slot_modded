//! slot_modded: from keeponjammin/slot-pico. What the screen shows while a
//! port slot hands the device to starts. Once the cart is seated the screen powers on,
//! as it does for a game, onto the game's picture: sharp, as a card with
//! rounded corners lifted off a blurred and darkened copy of itself, its
//! title below, and three dots. It stays on screen until the program draws.
//!
//! It is made on a thread while the cart goes in. The power-on lights it as
//! a game frame (`still`), and slot then shows it whole (`screen`).

/// The game's picture: a port's screenshot, or the PortMaster cart's label.
pub struct Picture {
    pub rgba: Vec<u8>,
    pub w: u32,
    pub h: u32,
    /// Pixel art, scaled by whole steps without smoothing.
    pub pixel_art: bool,
}

pub struct Boot {
    /// The whole screen, `w` by `h`, RGBA.
    pub screen: Vec<u8>,
    pub w: u32,
    pub h: u32,
    /// The same as a game frame, `SRC_W` by `SRC_H`, BGRA: what the power-on
    /// lights the panel with before the whole screen shows.
    pub still: Vec<u8>,
}

/// Behind the card when there is no picture.
const GROUND: [u8; 3] = [0x14, 0x14, 0x18];
/// How bright the blurred copy behind the card is.
const BACKDROP: f32 = 0.38;
/// The card's height, at most, and where its top is, as parts of the screen's.
const CARD_H: f32 = 0.6;
const CARD_W: f32 = 0.84;
const CARD_TOP: f32 = 0.1;
const TITLE_PX: f32 = 34.0;
const TITLE_MIN_PX: f32 = 20.0;
const DOT: f32 = 4.5;
const DOT_GAP: f32 = 18.0;

pub fn compose(picture: Option<&Picture>, title: &str, w: u32, h: u32) -> Boot {
    let mut screen = match picture {
        Some(p) => backdrop(p, w, h),
        None => GROUND
            .iter()
            .copied()
            .chain([0xff])
            .collect::<Vec<u8>>()
            .repeat((w * h) as usize),
    };
    let (fw, fh) = (w as f32, h as f32);
    let mut bottom = fh * CARD_TOP;
    if let Some(p) = picture {
        let (card, cw, ch) = card_of(p, (fw * CARD_W) as u32, (fh * CARD_H) as u32);
        let x = (w - cw) / 2;
        let y = (fh * CARD_TOP) as u32;
        let radius = match p.pixel_art {
            true => 8.0,
            false => 14.0,
        };
        shadow(&mut screen, w, h, x, y, cw, ch, radius);
        paste_rounded(&mut screen, w, &card, cw, ch, x, y, radius);
        bottom = (y + ch) as f32;
    }
    let title_top = bottom + fh * 0.045;
    title_into(&mut screen, w, h, title, title_top, fw * 0.9);
    dots_into(&mut screen, w, h, fh * 0.915);
    let still = still_of(&screen, w, h);
    Boot {
        screen,
        w,
        h,
        still,
    }
}

/// `p`, as large as fits `max_w` by `max_h` keeping its shape: by whole steps
/// for pixel art, so every pixel stays square.
fn card_of(p: &Picture, max_w: u32, max_h: u32) -> (Vec<u8>, u32, u32) {
    let fit = (max_w as f32 / p.w as f32).min(max_h as f32 / p.h as f32);
    if p.pixel_art && fit >= 1.0 {
        let k = fit.floor() as u32;
        return (nearest(&p.rgba, p.w, p.h, k), p.w * k, p.h * k);
    }
    let (cw, ch) = (
        ((p.w as f32 * fit).round() as u32).max(1),
        ((p.h as f32 * fit).round() as u32).max(1),
    );
    let rgba = slot_ui::cover_rgba(&p.rgba, p.w, p.h, cw, ch)
        .unwrap_or_else(|| vec![0; (cw * ch * 4) as usize]);
    (rgba, cw, ch)
}

fn nearest(rgba: &[u8], w: u32, h: u32, k: u32) -> Vec<u8> {
    let (ow, oh) = (w * k, h * k);
    let mut out = vec![0u8; (ow * oh * 4) as usize];
    for y in 0..oh {
        for x in 0..ow {
            let s = (((y / k) * w + x / k) * 4) as usize;
            let d = ((y * ow + x) * 4) as usize;
            out[d..d + 4].copy_from_slice(&rgba[s..s + 4]);
        }
    }
    out
}

/// The picture filling the screen, blurred and darkened: made small, blurred
/// there, and drawn large again.
fn backdrop(p: &Picture, w: u32, h: u32) -> Vec<u8> {
    let (sw, sh) = ((w / 12).max(1), (h / 12).max(1));
    let small = slot_ui::cover_rgba(&p.rgba, p.w, p.h, sw, sh)
        .unwrap_or_else(|| vec![0; (sw * sh * 4) as usize]);
    let mut small = blur(&small, sw, sh, 2);
    for px in small.chunks_exact_mut(4) {
        for c in &mut px[..3] {
            *c = (f32::from(*c) * BACKDROP) as u8;
        }
        px[3] = 0xff;
    }
    bilinear(&small, sw, sh, w, h)
}

/// Three box blurs of `r` across and down: close to a gaussian.
fn blur(rgba: &[u8], w: u32, h: u32, r: i32) -> Vec<u8> {
    let mut a = rgba.to_vec();
    for _ in 0..3 {
        a = box_pass(&a, w, h, r, true);
        a = box_pass(&a, w, h, r, false);
    }
    a
}

fn box_pass(src: &[u8], w: u32, h: u32, r: i32, across: bool) -> Vec<u8> {
    let (w, h) = (w as i32, h as i32);
    let mut out = vec![0u8; src.len()];
    for y in 0..h {
        for x in 0..w {
            let mut sum = [0u32; 4];
            for d in -r..=r {
                let (sx, sy) = match across {
                    true => ((x + d).clamp(0, w - 1), y),
                    false => (x, (y + d).clamp(0, h - 1)),
                };
                let s = ((sy * w + sx) * 4) as usize;
                for c in 0..4 {
                    sum[c] += u32::from(src[s + c]);
                }
            }
            let n = (2 * r + 1) as u32;
            let o = ((y * w + x) * 4) as usize;
            for c in 0..4 {
                out[o + c] = (sum[c] / n) as u8;
            }
        }
    }
    out
}

fn bilinear(src: &[u8], sw: u32, sh: u32, w: u32, h: u32) -> Vec<u8> {
    let mut out = vec![0u8; (w * h * 4) as usize];
    let at = |x: u32, y: u32, c: usize| f32::from(src[((y * sw + x) * 4) as usize + c]);
    for y in 0..h {
        let fy = ((y as f32 + 0.5) * sh as f32 / h as f32 - 0.5).clamp(0.0, (sh - 1) as f32);
        let (y0, ty) = (fy.floor() as u32, fy.fract());
        let y1 = (y0 + 1).min(sh - 1);
        for x in 0..w {
            let fx = ((x as f32 + 0.5) * sw as f32 / w as f32 - 0.5).clamp(0.0, (sw - 1) as f32);
            let (x0, tx) = (fx.floor() as u32, fx.fract());
            let x1 = (x0 + 1).min(sw - 1);
            let o = ((y * w + x) * 4) as usize;
            for c in 0..4 {
                let top = at(x0, y0, c) * (1.0 - tx) + at(x1, y0, c) * tx;
                let low = at(x0, y1, c) * (1.0 - tx) + at(x1, y1, c) * tx;
                out[o + c] = (top * (1.0 - ty) + low * ty).round() as u8;
            }
        }
    }
    out
}

/// How much of the pixel at `x`, `y` lies inside a `w` by `h` rectangle with
/// corners rounded by `r`, 0 to 1.
fn inside(x: f32, y: f32, w: f32, h: f32, r: f32) -> f32 {
    let (cx, cy) = (x + 0.5, y + 0.5);
    let dx = (r - cx).max(cx - (w - r)).max(0.0);
    let dy = (r - cy).max(cy - (h - r)).max(0.0);
    let out = (dx * dx + dy * dy).sqrt() - r;
    (0.5 - out).clamp(0.0, 1.0)
}

#[allow(clippy::too_many_arguments)]
fn paste_rounded(
    dst: &mut [u8],
    dst_w: u32,
    card: &[u8],
    w: u32,
    h: u32,
    x0: u32,
    y0: u32,
    r: f32,
) {
    for y in 0..h {
        for x in 0..w {
            let a = inside(x as f32, y as f32, w as f32, h as f32, r);
            if a <= 0.0 {
                continue;
            }
            let s = ((y * w + x) * 4) as usize;
            let a = a * f32::from(card[s + 3]) / 255.0;
            let d = (((y0 + y) * dst_w + x0 + x) * 4) as usize;
            for c in 0..3 {
                dst[d + c] =
                    (f32::from(card[s + c]) * a + f32::from(dst[d + c]) * (1.0 - a)).round() as u8;
            }
        }
    }
}

/// A soft shadow under the card: a darkened, blurred rounded rectangle, a
/// little below it.
#[allow(clippy::too_many_arguments)]
fn shadow(dst: &mut [u8], w: u32, h: u32, x: u32, y: u32, cw: u32, ch: u32, r: f32) {
    const SCALE: u32 = 4;
    const DROP: u32 = 10;
    const DARK: f32 = 0.7;
    let (sw, sh) = ((w / SCALE).max(1), (h / SCALE).max(1));
    let mut mask = vec![0u8; (sw * sh * 4) as usize];
    let (mx, my) = (x / SCALE, (y + DROP) / SCALE);
    let (mw, mh) = ((cw / SCALE).max(1), (ch / SCALE).max(1));
    for yy in 0..mh {
        for xx in 0..mw {
            let a = inside(xx as f32, yy as f32, mw as f32, mh as f32, r / SCALE as f32);
            let (px, py) = (mx + xx, my + yy);
            if px < sw && py < sh {
                mask[((py * sw + px) * 4 + 3) as usize] = (a * 255.0) as u8;
            }
        }
    }
    let soft = bilinear(&blur(&mask, sw, sh, 2), sw, sh, w, h);
    for (d, s) in dst.chunks_exact_mut(4).zip(soft.chunks_exact(4)) {
        let k = 1.0 - DARK * f32::from(s[3]) / 255.0;
        for c in &mut d[..3] {
            *c = (f32::from(*c) * k) as u8;
        }
    }
}

fn title_into(dst: &mut [u8], w: u32, h: u32, title: &str, top: f32, max_w: f32) {
    let Some(font) = slot_ui::text::label_font() else {
        return;
    };
    let mut px = TITLE_PX;
    while px > TITLE_MIN_PX && slot_ui::text::line_width(font, title, px, 0.0) > max_w {
        px -= 1.0;
    }
    let layout = slot_ui::text::Layout {
        lines: vec![title.to_string()],
        px,
        tracking: 0.0,
    };
    let band = (TITLE_PX * 1.6) as u32;
    let top = top.max(0.0) as u32;
    if top + band > h {
        return;
    }
    let cover = slot_ui::text::coverage(w, band, &layout);
    for (i, a) in cover.into_iter().enumerate().filter(|(_, a)| *a > 0) {
        let d = (((top + i as u32 / w) * w + i as u32 % w) * 4) as usize;
        let a = f32::from(a) / 255.0;
        for c in 0..3 {
            dst[d + c] = (255.0 * a + f32::from(dst[d + c]) * (1.0 - a)).round() as u8;
        }
    }
}

/// Three dots, the middle one lit: something is on its way.
fn dots_into(dst: &mut [u8], w: u32, h: u32, cy: f32) {
    let cx = w as f32 / 2.0;
    for (i, bright) in [(-1.0, 0.35), (0.0, 1.0), (1.0, 0.35)] {
        let x0 = cx + i * DOT_GAP;
        let (lx, hx) = ((x0 - DOT - 1.0).max(0.0) as u32, (x0 + DOT + 1.0) as u32);
        let (ly, hy) = ((cy - DOT - 1.0).max(0.0) as u32, (cy + DOT + 1.0) as u32);
        for y in ly..=hy.min(h - 1) {
            for x in lx..=hx.min(w - 1) {
                let d = ((x as f32 + 0.5 - x0).powi(2) + (y as f32 + 0.5 - cy).powi(2)).sqrt();
                let a = (DOT + 0.5 - d).clamp(0.0, 1.0) * bright;
                if a <= 0.0 {
                    continue;
                }
                let o = ((y * w + x) * 4) as usize;
                for c in 0..3 {
                    dst[o + c] = (255.0 * a + f32::from(dst[o + c]) * (1.0 - a)).round() as u8;
                }
            }
        }
    }
}

/// Where a starting program's message goes on its loading screen, as parts
/// of the screen: a dark band over the dots, below the title.
const MESSAGE_TOP: f32 = 0.86;
const MESSAGE_BOTTOM: f32 = 0.985;
const MESSAGE_W: f32 = 0.9;
const MESSAGE_PX: f32 = 19.0;
const MESSAGE_MIN_PX: f32 = 12.0;

/// A message the starting program gives, as a port's "Game files not
/// found", over its loading screen in place of the dots: on a dark band, in
/// up to three lines. `rows` is the screen as fb0 holds it, `stride` bytes a
/// row, `w` by `h`, BGRA.
pub fn message_into(rows: &mut [u8], stride: usize, w: usize, h: usize, text: &str) {
    let Some(font) = slot_ui::text::label_font() else {
        return;
    };
    let (fw, fh) = (w as f32, h as f32);
    let (bw, bh) = (
        (fw * MESSAGE_W) as usize,
        (fh * (MESSAGE_BOTTOM - MESSAGE_TOP)) as usize,
    );
    let (bx, by) = ((w - bw) / 2, (fh * MESSAGE_TOP) as usize);
    if by + bh > h || bw == 0 || bh == 0 {
        return;
    }
    let radius = 12.0;
    for y in 0..bh {
        for x in 0..bw {
            let a = inside(x as f32 + 0.5, y as f32 + 0.5, bw as f32, bh as f32, radius) * 0.92;
            if a <= 0.0 {
                continue;
            }
            let o = (by + y) * stride + (bx + x) * 4;
            for c in 0..3 {
                rows[o + c] = (f32::from(rows[o + c]) * (1.0 - a)).round() as u8;
            }
        }
    }
    let layout = slot_ui::text::fit(font, text, bw as f32 - 32.0, 3, MESSAGE_PX, MESSAGE_MIN_PX);
    let cover = slot_ui::text::coverage(bw as u32, bh as u32, &layout);
    for (i, a) in cover.into_iter().enumerate().filter(|(_, a)| *a > 0) {
        let (x, y) = (i % bw, i / bw);
        let o = (by + y) * stride + (bx + x) * 4;
        let a = f32::from(a) / 255.0;
        for c in 0..3 {
            rows[o + c] = (255.0 * a + f32::from(rows[o + c]) * (1.0 - a)).round() as u8;
        }
    }
}

/// The screen as a game frame: `SRC_W` by `SRC_H`, BGRA.
fn still_of(screen: &[u8], w: u32, h: u32) -> Vec<u8> {
    let (sw, sh) = (slot_gfx::SRC_W, slot_gfx::SRC_H);
    let mut still = slot_ui::cover_rgba(screen, w, h, sw, sh)
        .unwrap_or_else(|| vec![0; (sw * sh * 4) as usize]);
    for px in still.chunks_exact_mut(4) {
        px.swap(0, 2);
        px[3] = 0xff;
    }
    still
}
