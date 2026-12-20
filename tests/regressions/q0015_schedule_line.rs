//! Issue: UI did not show whether the filter follows the schedule or manual mode.
//! Root cause: no schedule status text helper existed in the pure view model.
//! Fixed in: fix/ui-polish (adds pure `schedule_line`).

use ezeyes::ui::schedule_line;
use ezeyes_core::Schedule;

#[test]
fn q0015_schedule_line() {
    let schedule = Schedule::default();
    // 15:00 local -> next entry is Evening at 18:00.
    assert_eq!(
        schedule_line(&schedule, 15 * 3600, true, true),
        "Following schedule · Evening at 18:00"
    );
    // 23:30 local -> wraps to Day at 07:00.
    assert_eq!(
        schedule_line(&schedule, 23 * 3600 + 1800, true, true),
        "Following schedule · Day at 07:00"
    );
    assert_eq!(schedule_line(&schedule, 15 * 3600, false, true), "Manual");
    assert_eq!(schedule_line(&schedule, 15 * 3600, true, false), "Manual");
}
