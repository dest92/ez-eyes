//! Pure business rules, use cases and the gamma port.

mod clock;
mod gamma;
#[cfg(feature = "testing")]
pub mod testing;

pub use clock::Clock;
pub use gamma::{Error, Gamma, Ramp};
