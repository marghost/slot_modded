//! slot_modded: the faces of the gen1recomp cart's pages, "Get gen1recomp"
//! and "gen1recomp Tools": lines of text in a size and colour, button hints,
//! the big button and the QoL Mods switch. The app lays them out.

use crate::bitmaps::ButtonLegend;
use crate::plate::UndoFace;
use crate::quick_menu::{button_face, with_hint};
use crate::text;

/// The page's colours: its ink, the dimmer lines, what needs doing, warnings.
pub const GEN1_INK: [u8; 3] = [0xf6, 0xf4, 0xef];
pub const GEN1_DIM: [u8; 3] = [0xa0, 0x9c, 0x96];
pub const GEN1_RED: [u8; 3] = [0xf0, 0x5a, 0x50];
pub const GEN1_DARK: [u8; 3] = [0x28, 0x1e, 0x18];
const SWITCH_ON: [u8; 3] = [0x6e, 0xc8, 0x6e];
const SWITCH_OFF: [u8; 3] = [0x5a, 0x56, 0x52];

/// One face of the page.
#[derive(Clone, Debug, PartialEq)]
pub enum Gen1Face {
    /// A line of text, `px` tall, in `ink`.
    Text { label: String, px: u8, ink: [u8; 3] },
    /// A button and what it does: 'A', 'B', 'X', 'Y' or 'S' (START).
    Hint { button: char, label: String },
    /// The big button: a pill `w` by `h` with its label, grey when it
    /// cannot be pressed.
    Button {
        label: String,
        w: u32,
        h: u32,
        on: bool,
    },
    /// The QoL Mods switch, on or off.
    Switch(bool),
}

const PAD: u32 = 6;

pub fn gen1_face(face: &Gen1Face) -> UndoFace {
    match face {
        Gen1Face::Text { label, px, ink } => text_face(label, f32::from(*px), *ink),
        Gen1Face::Hint { button, label } => {
            let which = match button {
                'A' => ButtonLegend::A,
                'B' => ButtonLegend::B,
                'X' => ButtonLegend::X,
                'Y' => ButtonLegend::Y,
                _ => ButtonLegend::Start,
            };
            with_hint(button_face(which), label, Some(GEN1_INK), true)
        }
        Gen1Face::Button { label, w, h, on } => button(label, *w, *h, *on),
        Gen1Face::Switch(on) => switch(*on),
    }
}

fn empty() -> UndoFace {
    UndoFace {
        rgba: Vec::new(),
        w: 0,
        h: 0,
    }
}

fn text_face(label: &str, px: f32, ink: [u8; 3]) -> UndoFace {
    let Some(font) = text::label_font() else {
        return empty();
    };
    let shown = label.to_uppercase();
    let ink_w = text::line_width(font, &shown, px, text::tracking_for(px)).ceil() as u32;
    let (w, h) = (ink_w + 2 * PAD, (px * 1.4).ceil() as u32);
    let mut rgba = vec![0u8; (w * h * 4) as usize];
    let layout = text::fit(font, label, w as f32, 1, px, px);
    text::draw_centred(&mut rgba, w, h, &layout, ink);
    UndoFace { rgba, w, h }
}

/// A shape `w` by `h` with round ends, `fill` inside, smoothed at its edge.
fn pill(w: u32, h: u32, fill: [u8; 3]) -> Vec<u8> {
    let mut rgba = vec![0u8; (w * h * 4) as usize];
    let r = h as f32 / 2.0;
    for y in 0..h {
        for x in 0..w {
            let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
            let cx = px.clamp(r, w as f32 - r);
            let d = ((px - cx).powi(2) + (py - r).powi(2)).sqrt();
            let a = (r - d + 0.5).clamp(0.0, 1.0);
            if a > 0.0 {
                let i = ((y * w + x) * 4) as usize;
                rgba[i..i + 3].copy_from_slice(&fill);
                rgba[i + 3] = (a * 255.0) as u8;
            }
        }
    }
    rgba
}

fn button(label: &str, w: u32, h: u32, on: bool) -> UndoFace {
    let mut rgba = pill(w, h, if on { GEN1_INK } else { SWITCH_OFF });
    if let Some(font) = text::label_font() {
        let px = h as f32 * 0.48;
        let layout = text::fit(font, label, w as f32, 1, px, px * 0.6);
        let ink = if on { GEN1_DARK } else { GEN1_DIM };
        text::draw_centred(&mut rgba, w, h, &layout, ink);
    }
    UndoFace { rgba, w, h }
}

const SWITCH_W: u32 = 44;
const SWITCH_H: u32 = 24;

fn switch(on: bool) -> UndoFace {
    let (w, h) = (SWITCH_W, SWITCH_H);
    let mut rgba = pill(w, h, if on { SWITCH_ON } else { SWITCH_OFF });
    let knob = h - 6;
    let dot = pill(knob, knob, GEN1_INK);
    let x0 = if on { w - knob - 3 } else { 3 };
    for y in 0..knob {
        for x in 0..knob {
            let s = ((y * knob + x) * 4) as usize;
            let a = u32::from(dot[s + 3]);
            if a == 0 {
                continue;
            }
            let d = (((y + 3) * w + x0 + x) * 4) as usize;
            for c in 0..3 {
                rgba[d + c] =
                    ((u32::from(dot[s + c]) * a + u32::from(rgba[d + c]) * (255 - a)) / 255) as u8;
            }
        }
    }
    UndoFace { rgba, w, h }
}
