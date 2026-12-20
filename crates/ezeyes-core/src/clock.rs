use std::time::Duration;

/// Source of wall-clock time. Production reads the OS; tests use `testing::FakeClock`.
pub trait Clock {
    /// Time elapsed since the Unix epoch.
    fn now(&self) -> Duration;
}
