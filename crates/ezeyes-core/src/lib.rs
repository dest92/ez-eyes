//! Pure business rules, use cases and the gamma port.

mod clock;
mod color;
mod engine;
mod gamma;
mod preset;
mod schedule;
#[cfg(feature = "testing")]
pub mod testing;

pub use clock::Clock;
pub use color::{MAX_KELVIN, MIN_KELVIN, kelvin_to_rgb};
pub use engine::{ApplyOutcome, Engine, EngineError};
pub use gamma::{Error, Gamma, Ramp};
pub use preset::{MAX_BRIGHTNESS, MIN_BRIGHTNESS, Preset, Tone, ToneError};
pub use schedule::{
    DEFAULT_TRANSITION_MINUTES, MAX_SCHEDULE_ENTRIES, MAX_TRANSITION_MINUTES, SECS_PER_DAY,
    Schedule, ScheduleEntry, ScheduleError, ScheduleRunner, TimeOfDay, local_secs_of_day,
};
