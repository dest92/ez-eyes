//! Application infrastructure, startup policy, messages, UI, and single-writer worker.

pub mod config;
pub mod messages;
pub mod startup;
pub mod ui;
pub mod worker;
mod worker_fallback;
