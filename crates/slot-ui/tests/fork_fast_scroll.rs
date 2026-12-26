//! slot_modded: faster scrolling on long shelves, adapted from stevolarn/slot.

use slot_store::{Cart, Platform};
use slot_ui::{Canvas, Draw, Shelf, OUT_W};

fn shelf_with(n: usize) -> Shelf {
    Shelf::new(
        (0..n)
            .map(|i| Cart {
                platform: Platform::Gba,
                stem: format!("Game {i}"),
                rom: format!("Games/GBA/Game {i}.gba").into(),
                label: None,
                code: String::new(),
                shell: None,
                title: format!("GAME {i}"),
                tags: Vec::new(),
            })
            .collect(),
    )
}

#[test]
fn a_long_shelf_held_for_two_seconds_goes_three_carts_a_step() {
    let mut s = shelf_with(200);
    s.hold_right(0);
    let mut at = 400;
    let mut last = s.index;
    let mut strides = Vec::new();
    for _ in 0..40 {
        s.tick(at);
        strides.push(s.index - last);
        last = s.index;
        at += 110;
    }
    assert!(strides[..30].iter().all(|n| *n == 1), "{strides:?}");
    assert!(strides[30..].iter().all(|n| *n == 3), "{strides:?}");
}

#[test]
fn a_short_shelf_never_speeds_up() {
    let mut s = shelf_with(40);
    s.hold_right(0);
    let mut at = 400;
    for _ in 0..80 {
        let before = s.index;
        s.tick(at);
        assert_eq!((before + 1) % 40, s.index, "a short shelf skipped a cart");
        at += 110;
    }
}

#[test]
fn letting_go_ends_the_fast_steps() {
    let mut s = shelf_with(200);
    s.hold_right(0);
    let mut at = 400;
    for _ in 0..40 {
        s.tick(at);
        at += 110;
    }
    s.release_right();
    s.hold_right(at);
    at += 400;
    for _ in 0..5 {
        let before = s.index;
        s.tick(at);
        assert_eq!(s.index, before + 1, "a new hold kept the fast steps");
        at += 110;
    }
}

#[test]
fn a_fast_held_shelf_always_has_carts_on_screen() {
    let mut s = shelf_with(71);
    s.hold_right(0);
    for frame in 0..1200 {
        s.tick(frame * 16);
        s.update(1.0 / 60.0);
        let mut out = Vec::new();
        s.draw_row(Canvas::FRAMED, None, 0.0, 0.0, 1.0, &mut out);
        let carts = out
            .iter()
            .filter(|d| {
                matches!(d, Draw::Rect { x, w, h, .. } | Draw::Tex { x, w, h, .. } | Draw::Part { x, w, h, .. }
                    if *h > 100.0 && *x < OUT_W as f32 && x + w > 0.0)
            })
            .count();
        assert!(
            carts > 0,
            "frame {frame}: an empty shelf while scrolling fast"
        );
    }
}

#[test]
fn the_carts_asked_for_are_the_ones_drawn_while_the_shelf_catches_up() {
    let mut s = shelf_with(71);
    s.hold_right(0);
    for frame in 0..200 {
        s.tick(frame * 16);
        s.update(1.0 / 60.0);
    }
    let lag = (s.scroll - s.scroll_target()).round() as i32;
    assert!(lag < -1, "the test never made the shelf lag: {lag}");
    let behind = s.cart_at_offset(lag).unwrap();
    assert!(
        s.on_screen().contains(&behind),
        "the cart in the middle was not asked for"
    );
}
