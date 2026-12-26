//! slot_modded: the fork's wordmark replaces any other in `System`.

use slot::bootlogo::{seed_fork_logo, CARD_LOGO, FORK_LOGO};

#[test]
fn an_upstream_logo_on_the_card_is_replaced_by_the_forks() {
    let d = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(d.path().join("System")).unwrap();
    std::fs::write(d.path().join(CARD_LOGO), b"upstream").unwrap();
    seed_fork_logo(d.path());
    assert_eq!(std::fs::read(d.path().join(CARD_LOGO)).unwrap(), FORK_LOGO);
}

#[test]
fn a_card_without_a_logo_gets_the_forks() {
    let d = tempfile::tempdir().unwrap();
    seed_fork_logo(d.path());
    assert_eq!(std::fs::read(d.path().join(CARD_LOGO)).unwrap(), FORK_LOGO);
}

#[test]
fn the_forks_logo_fits_a_640x480_panel() {
    let m = slot::bootlogo::decode(FORK_LOGO).unwrap();
    assert!(slot::bootlogo::compose(&m, (640, 480)).is_some());
}
