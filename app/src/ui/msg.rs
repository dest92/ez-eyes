//! UI messages and side-effect command intents for the Elm state machine.

use ezeyes_core::{Preset, Tone};

/// All user, tray, schedule, window, and writer events handled by `update`.
#[derive(Debug, Clone, PartialEq)]
pub enum Msg {
    SelectPreset(Preset),
    KelvinChanged(u16),
    BrightnessChanged(f32),
    DebounceFired,
    SliderReleased,
    SetEnabled(bool),
    ScheduleTick {
        local_secs: u32,
    },
    AnimTick {
        elapsed_ms: u32,
    },
    WriterApplied {
        tone: Tone,
        generation: u64,
        limited: bool,
    },
    WriterRestored,
    WriterFailed {
        message: String,
    },
    UnlockFullRange,
    UnlockResult(Result<(), String>),
    TrayOpenSettings,
    TrayPreset(Preset),
    TrayTogglePause,
    TrayQuit,
    WindowClosed,
}

/// Side-effect intents emitted by `update` and executed by the shell.
#[derive(Debug, Clone, PartialEq)]
pub enum Cmd {
    Apply {
        tone: Tone,
        preview: bool,
        generation: u64,
    },
    Restore,
    SchedulePreview,
    CancelPreview,
    SaveConfig,
    UnlockFullRange,
    OpenWindow,
    CloseWindow,
    Quit,
}
