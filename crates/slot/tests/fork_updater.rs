//! slot_modded: Check for Updates is shown greyed out with "(feature
//! disabled)" and pressing it does nothing, because the updater would
//! install upstream's releases over the fork.

mod common;

use std::sync::{Arc, Mutex};

use common::{app_booting_at, connect, tmp_root_with_carts, CLOCK_IS_SET};
use slot::app::{App, Phase};
use slot::update::{UpdateEvent, UpdateJob, UpdateJobs};
use slot_input::{Action, Btn};
use slot_store::{write_slot_state, SlotState};
use slot_ui::{QuickRow, QuickValue};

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
fn check_for_updates_is_greyed_out_and_does_nothing() {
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
    assert!(QuickRow::CheckUpdates.disabled());
    assert_eq!(
        a.quick_value(QuickRow::CheckUpdates),
        Some(QuickValue::FeatureDisabled)
    );
    assert!(jobs.0.lock().unwrap().is_empty());
    assert!(!a.update_shown());
    assert_eq!(a.quick_menu(), Some(QuickRow::CheckUpdates));
}

#[test]
fn feature_disabled_fits_beside_its_label_on_a_640_screen() {
    use slot_ui::{quick_disabled_face, quick_label_face, MENU_PAD, QUICK_EDGE, QUICK_LABEL_X};
    // The gap the menu keeps between a label and its value.
    const QUICK_VALUE_GAP: f32 = 24.0;
    let pad = MENU_PAD as f32;
    let label = quick_label_face(QuickRow::CheckUpdates, true);
    let value = quick_disabled_face(QuickValue::FeatureDisabled.text(), true);
    let label_end = QUICK_LABEL_X - pad + label.w as f32 - pad;
    let room = 640.0 - QUICK_EDGE - label_end - QUICK_VALUE_GAP;
    assert!(value.w as f32 - 2.0 * pad <= room, "{} > {room}", value.w);
}
