//! Iced UI presentation modules: pure state machine, labels, icon, theme tokens, and views.

pub mod icon;
mod labels;
mod state;
pub mod theme;
pub mod view;
mod view_model;

pub use labels::{active_preset_name, local_secs_at, preset_label, schedule_line};
pub use state::{Cmd, DEBOUNCE, Msg, State, update};
pub use view_model::{ViewModel, view_model};
