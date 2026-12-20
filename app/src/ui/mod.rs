//! Iced UI presentation modules: state, labels, icon, hero, horizon presets, sliders, theme, views.

pub mod hero;
pub mod horizon_presets;
pub mod icon;
mod labels;
mod msg;
pub mod slider_track;
mod state;
pub mod theme;
pub mod view;
mod view_model;

pub use labels::{active_preset_name, local_secs_at, preset_label, schedule_line};
pub use msg::{Cmd, Msg};
pub use state::{DEBOUNCE, State, update};
pub use view_model::{ViewModel, view_model};
