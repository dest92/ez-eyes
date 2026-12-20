//! Issue F8C-01: schedule used hardcoded UTC offset 0 instead of OS local UTC offset.
//! Root cause: `bg::current_local_secs` passed literal `0` to `local_secs_of_day`.
//! Fixed in: feat/ui-integration (uses `ezeyes_platform::local_utc_offset_secs` via injectable seam).

use ezeyes::config::Config;
use ezeyes::ui::{Cmd, Msg, State, local_secs_at, update};
use ezeyes_core::testing::FakeClock;
use std::time::Duration;

#[test]
fn q0008_schedule_uses_local_offset() {
    // 20:00 UTC on Unix epoch day.
    let clock = FakeClock::at(20 * 3600);
    // UTC-3 (e.g. Argentina) -> 17:00 local (still Day, NOT Evening).
    let local_secs = local_secs_at(&clock, || -3 * 3600);
    assert_eq!(local_secs, 17 * 3600);

    // UTC+3 -> 23:00 local (LateNight transition start).
    let east_secs = local_secs_at(&clock, || 3 * 3600);
    assert_eq!(east_secs, 23 * 3600);

    // Midnight wrap: 01:00 UTC with UTC-3 -> 22:00 previous local day.
    let early_clock = FakeClock::at(3600);
    assert_eq!(local_secs_at(&early_clock, || -3 * 3600), 22 * 3600);

    // Verify schedule evaluation differs from UTC 0 when offset is -3h.
    let cfg = Config::default();
    let mut state = State::new(cfg.clone());
    let Ok(five_pm) = ezeyes_core::TimeOfDay::new(17, 0) else {
        panic!("invalid TimeOfDay(17, 0)");
    };
    let expected = cfg.schedule.tone_at(five_pm);
    let cmds = update(&mut state, Msg::ScheduleTick { local_secs });
    assert!(cmds.iter().any(|c| matches!(
        c,
        Cmd::Apply { tone, preview: false, .. } if *tone == expected
    )));
    let utc_secs = u32::try_from(Duration::from_secs(20 * 3600).as_secs()).unwrap_or(0);
    assert_ne!(expected, cfg.schedule.tone_at_secs(utc_secs));
}
