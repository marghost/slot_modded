//! slot_modded: the fork's pixel heart, which `System/favorite.png` can
//! replace. Only the picture changes: upstream still draws it at its own size
//! in the label's top right corner.

use std::path::Path;

use crate::art;
use crate::CartFace;

pub const FAVORITE_FILE: &str = "System/favorite.png";
/// The side of the square a card image is fitted into.
pub const FAVORITE_PX: u32 = 24;

/// Screen pixels per heart pixel: 13x12 drawn 26x24.
const CELL: u32 = 2;

const HEART: [&str; 12] = [
    "..KKK...KKK..",
    ".KRRRK.KRRDK.",
    "KRWWRRKRRRRDK",
    "KRWRRRRRRRRDK",
    "KRRRRRRRRRRDK",
    "KRWRRRRRRRRDK",
    ".KRRRRRRRRDK.",
    "..KRRRRRRDK..",
    "...KRRRRDK...",
    "....KRRDK....",
    ".....KDK.....",
    "......K......",
];

const OUTLINE: [u8; 4] = [24, 18, 20, 255];
const RED: [u8; 4] = [255, 24, 24, 255];
const SHINE: [u8; 4] = [255, 236, 236, 255];
const SHADE: [u8; 4] = [176, 0, 0, 255];

pub fn favorite_face(root: Option<&Path>) -> CartFace {
    root.map(|r| r.join(FAVORITE_FILE))
        .and_then(|p| art::sticker(&p, FAVORITE_PX))
        .map(|rgba| CartFace {
            rgba,
            w: FAVORITE_PX,
            h: FAVORITE_PX,
        })
        .unwrap_or_else(favorite_heart_face)
}

pub fn favorite_heart_face() -> CartFace {
    let (cols, rows) = (HEART[0].len() as u32, HEART.len() as u32);
    let (n, h) = (cols * CELL, rows * CELL);
    let (x0, y0) = (0, 0);
    let mut rgba = vec![0u8; (n * h * 4) as usize];
    for (row, line) in HEART.iter().enumerate() {
        for (col, cell) in line.bytes().enumerate() {
            let colour = match cell {
                b'K' => OUTLINE,
                b'R' => RED,
                b'W' => SHINE,
                b'D' => SHADE,
                _ => continue,
            };
            for dy in 0..CELL {
                for dx in 0..CELL {
                    let x = x0 + col as u32 * CELL + dx;
                    let y = y0 + row as u32 * CELL + dy;
                    let o = ((y * n + x) * 4) as usize;
                    rgba[o..o + 4].copy_from_slice(&colour);
                }
            }
        }
    }
    CartFace { rgba, w: n, h }
}
