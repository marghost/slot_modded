//! slot_modded: Check for Updates offers BaseOS updates only. A slot update
//! would install upstream's slot over the fork, so it is never offered.

mod common;

use std::sync::{Arc, Mutex};

use common::{app_booting_at, connect, tmp_root_with_carts, CLOCK_IS_SET};
use slot::app::{App, Phase};
use slot::update::{check_baseos_with, Kind, UpdateEvent, UpdateFail, UpdateJob, UpdateJobs};
use slot_input::{Action, Btn};
use slot_store::{write_slot_state, SlotState};
use slot_ui::QuickRow;

const DIGEST: &str = "e78b2771abbc41a07774fe870e08d3d870c1a06c6db42a1d799626190156aba5";
const NOW: u64 = u64::MAX / 2;

/// A versions.json with slot `slot` (or a broken slot entry) and BaseOS 1.4.0.
fn versions(slot: Option<&str>) -> String {
    let stable = match slot {
        Some(v) => format!(
            r#"{{"version": "{v}", "tag": "v{v}", "zip": "slot-v{v}-h700.zip", "size": 6919551, "sha256": "{DIGEST}"}}"#
        ),
        None => r#"{"version": 12}"#.to_string(),
    };
    format!(
        r#"{{
  "stable": {stable},
  "baseos": {{
    "version": "1.4.0",
    "tag": "v1.4.0",
    "files": {{
      "rgsp": {{"name": "baseos-rgsp-1.4.0.bosupd", "size": 54917120, "sha256": "{DIGEST}"}}
    }}
  }}
}}"#
    )
}

fn check(json: String, baseos: Option<(&str, &str)>) -> UpdateEvent {
    let mut fetch = |_: &str| Ok(json.clone().into_bytes());
    check_baseos_with(NOW, &mut fetch, baseos)
}

#[test]
fn a_newer_slot_and_a_newer_baseos_offer_only_baseos() {
    match check(versions(Some("9.0.0")), Some(("rgsp", "1.3.0"))) {
        UpdateEvent::Available(v) => {
            assert_eq!(v.iter().map(|r| r.kind).collect::<Vec<_>>(), [Kind::BaseOs]);
            assert_eq!(v[0].version, "1.4.0");
            assert_eq!(v[0].running, "1.3.0");
        }
        other => panic!("got {other:?}"),
    }
}

#[test]
fn a_newer_slot_alone_is_up_to_date() {
    assert_eq!(
        check(versions(Some("9.0.0")), Some(("rgsp", "1.4.0"))),
        UpdateEvent::UpToDate
    );
}

#[test]
fn a_broken_slot_entry_still_lets_baseos_through() {
    assert!(matches!(
        check(versions(None), Some(("rgsp", "1.3.0"))),
        UpdateEvent::Available(v) if v.len() == 1 && v[0].kind == Kind::BaseOs
    ));
}

#[test]
fn no_baseos_is_up_to_date_without_connecting() {
    let mut fetch = |_: &str| -> Result<Vec<u8>, UpdateFail> { panic!("connected") };
    assert_eq!(
        check_baseos_with(NOW, &mut fetch, None),
        UpdateEvent::UpToDate
    );
}

#[test]
fn a_wrong_clock_fails_without_connecting() {
    let mut fetch = |_: &str| -> Result<Vec<u8>, UpdateFail> { panic!("connected") };
    assert_eq!(
        check_baseos_with(0, &mut fetch, Some(("rgsp", "1.3.0"))),
        UpdateEvent::Failed(UpdateFail::Clock)
    );
}

#[derive(Clone, Default)]
struct FakeJobs(Arc<Mutex<Vec<UpdateJob>>>);

impl UpdateJobs for FakeJobs {
    fn ask(&mut self, job: UpdateJob) {
        self.0.lock().unwrap().push(job);
    }

    fn take(&mut self) -> Option<UpdateEvent> {
        None
    }

    fn cancel(&mut self) -> bool {
        true
    }
}

fn press(a: &mut App, btn: Btn) {
    a.apply(Action::GbaDown(btn));
    a.apply(Action::GbaUp(btn));
}

#[test]
fn check_for_updates_starts_a_check_again() {
    let d = tmp_root_with_carts(&["Emerald", "Fusion"]);
    write_slot_state(
        d.path(),
        &SlotState {
            clock_set: true,
            ..SlotState::default()
        },
    )
    .unwrap();
    std::fs::write(d.path().join("Config/wifi.conf"), b"network={}\n").unwrap();
    let (mut a, _clock) = app_booting_at(d.path(), CLOCK_IS_SET);
    let jobs = FakeJobs::default();
    a.set_update_jobs(Box::new(jobs.clone()));
    assert!(matches!(a.phase(), Phase::Shelf), "{:?}", a.phase());
    connect(&mut a);
    a.apply(Action::QuickMenu);
    for row in [QuickRow::System, QuickRow::CheckUpdates] {
        for _ in 0..12 {
            if a.quick_menu() == Some(row) {
                break;
            }
            press(&mut a, Btn::Down);
        }
        assert_eq!(a.quick_menu(), Some(row), "{:?}", a.hidden_rows());
        press(&mut a, Btn::A);
    }
    assert!(matches!(
        jobs.0.lock().unwrap().as_slice(),
        [UpdateJob::Check]
    ));
    assert!(a.update_shown());
}

#[test]
fn check_for_updates_says_slot_update_disabled() {
    let d = tmp_root_with_carts(&["Emerald"]);
    let (a, _clock) = app_booting_at(d.path(), CLOCK_IS_SET);
    assert_eq!(
        a.quick_value(QuickRow::CheckUpdates),
        Some(slot_ui::QuickValue::SlotUpdateDisabled)
    );
}

#[test]
fn the_updater_notes_fit_beside_its_label_on_a_640_screen() {
    use slot_ui::{quick_label_face, quick_updater_face, MENU_PAD, QUICK_EDGE, QUICK_LABEL_X};
    // The gap the menu keeps between a label and its value.
    const QUICK_VALUE_GAP: f32 = 24.0;
    // The menu shrinks a value that is too wide, down to this scale; below
    // it the value would run into its label.
    const VALUE_MIN_SCALE: f32 = 0.6;
    let pad = MENU_PAD as f32;
    let label = quick_label_face(QuickRow::CheckUpdates, true);
    let value = quick_updater_face(true);
    let label_end = QUICK_LABEL_X - pad + label.w as f32 - pad;
    let room = 640.0 - QUICK_EDGE - label_end - QUICK_VALUE_GAP;
    let scale = room / (value.w as f32 - 2.0 * pad);
    assert!(scale >= VALUE_MIN_SCALE, "scale {scale}");
}
