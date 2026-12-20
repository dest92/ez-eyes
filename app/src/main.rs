//! Composition root: single-instance guard, F007 config/schedule wiring,
//! chained panic hook, single gamma writer thread, tray icon, and Iced daemon.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod bg;
#[cfg(target_os = "windows")]
mod tray;

use bg::{Debouncer, MsgBridge};
use ezeyes::config;
use ezeyes::messages::{self, Notice};
use ezeyes::startup::{self, InstanceAction, LaunchMode};
use ezeyes::ui::theme::{self, Variant};
use ezeyes::ui::{self, Cmd, Msg, State, view as ui_view};
use ezeyes::worker::WriterHandle;
use iced::futures::channel::mpsc as async_mpsc;
use iced::{Element, Subscription, Task, window};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::thread::JoinHandle;

#[derive(Debug, Clone)]
enum AppMsg {
    Ui(Msg),
    CloseReq(window::Id),
    Closed(window::Id),
}

struct App {
    ui: State,
    window_id: Option<window::Id>,
    font_loaded: bool,
    config_path: Option<PathBuf>,
    writer: WriterHandle,
    writer_join: Option<JoinHandle<()>>,
    debouncer: Arc<Debouncer>,
    stop_flag: Arc<AtomicBool>,
    #[cfg(target_os = "windows")]
    tray: Option<tray::Tray>,
    bridge: MsgBridge,
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let refs: Vec<&str> = args.iter().map(String::as_str).collect();
    let mode = startup::parse_args(&refs);
    if mode == LaunchMode::Version {
        return println!("ezeyes {}", env!("CARGO_PKG_VERSION"));
    }
    if mode == LaunchMode::UnknownArg {
        eprintln!("ezeyes: {}", Notice::UnknownCliArg.text());
        std::process::exit(2);
    }
    let Ok(instance) = ezeyes_platform::SingleInstance::acquire() else {
        eprintln!("ezeyes: {}", Notice::SingleInstanceFailed.text());
        std::process::exit(1);
    };
    let open_window = match mode {
        LaunchMode::Reset if startup::reset_allowed(instance.is_single()) => return run_reset(),
        LaunchMode::Reset => {
            eprintln!("ezeyes: {}", Notice::ResetInstanceActive.text());
            std::process::exit(1);
        }
        LaunchMode::Run { open_window } => open_window,
        LaunchMode::Version | LaunchMode::UnknownArg => return,
    };
    match startup::instance_action(instance.is_single(), open_window) {
        InstanceAction::Start => {}
        InstanceAction::SignalFocusAndExit => {
            let _ = ezeyes_platform::signal_focus_window();
            return;
        }
        InstanceAction::ExitSilently => return,
    }

    let boot_fn = move || boot(open_window);
    if let Err(err) = iced::daemon(boot_fn, update, view)
        .executor::<bg::SmallExecutor>()
        .title(|_app: &App, _| "ezeyes".to_string())
        .theme(|_app: &App, _| theme::iced_theme(Variant::default()))
        .subscription(subscription)
        .run()
    {
        eprintln!("ezeyes: GUI exited with error: {err}");
    }
}
#[cfg(target_os = "windows")]
fn run_reset() {
    let mut backend = ezeyes_platform::WindowsGamma::new();
    if let Ok(count) = startup::reset_displays(&mut backend, 256) {
        println!("ezeyes: reset gamma on {count} display(s)");
    } else {
        eprintln!("ezeyes: {}", Notice::ResetFailed.text());
        std::process::exit(1);
    }
}
#[cfg(not(target_os = "windows"))]
fn run_reset() {
    eprintln!("ezeyes: {}", Notice::ResetUnsupported.text());
    std::process::exit(1);
}
fn load_initial_ui() -> (Option<PathBuf>, State) {
    let config_path = config::default_path().ok();
    let (loaded, load_err) = match &config_path {
        Some(path) => config::load_or_default(path),
        None => (config::Config::default(), None),
    };
    let mut ui_state = State::new(loaded);
    if let Some(err) = load_err {
        ui_state.error = Some(messages::from_config_error(&err).text().to_string());
    }
    (config_path, ui_state)
}

fn boot(open_on_start: bool) -> (App, Task<AppMsg>) {
    // Only the Windows tray path records an init error on the state.
    #[cfg_attr(not(target_os = "windows"), allow(unused_mut))]
    let (config_path, mut ui_state) = load_initial_ui();
    let (writer, writer_rx) = WriterHandle::new();
    let (evt_tx, evt_rx) = mpsc::sync_channel(64);
    bg::install_panic_hook(writer.clone());
    let writer_join = bg::spawn_writer(writer_rx, evt_tx);
    let (msg_tx, msg_rx) = async_mpsc::channel(64);
    let stop_flag = Arc::new(AtomicBool::new(false));
    let debouncer = Debouncer::new();
    bg::spawn_writer_bridge(evt_rx, msg_tx.clone());
    bg::spawn_timer(Arc::clone(&debouncer), msg_tx.clone());
    bg::spawn_focus_listener(Arc::clone(&stop_flag), msg_tx.clone());

    #[cfg(target_os = "windows")]
    let tray_handle = match tray::Tray::init(msg_tx, !ui_state.config.enabled) {
        Ok(t) => Some(t),
        Err(msg) => {
            ui_state.error = Some(msg);
            None
        }
    };

    let mut initial_tasks = Vec::new();
    if ui_state.config.enabled {
        let local_secs = bg::current_local_secs();
        initial_tasks.push(Task::done(Msg::ScheduleTick { local_secs }));
    }
    if open_on_start {
        initial_tasks.push(Task::done(Msg::TrayOpenSettings));
    } else {
        ezeyes_platform::trim_working_set();
    }
    let initial_task = Task::batch(initial_tasks).map(AppMsg::Ui);

    (
        App {
            ui: ui_state,
            window_id: None,
            font_loaded: false,
            config_path,
            writer,
            writer_join,
            debouncer,
            stop_flag,
            #[cfg(target_os = "windows")]
            tray: tray_handle,
            bridge: MsgBridge(Arc::new(Mutex::new(msg_rx))),
        },
        initial_task,
    )
}

fn update(app: &mut App, msg: AppMsg) -> Task<AppMsg> {
    match msg {
        AppMsg::Ui(inner) => update_ui(app, inner).map(AppMsg::Ui),
        AppMsg::CloseReq(id) if app.window_id == Some(id) => {
            update_ui(app, Msg::WindowClosed).map(AppMsg::Ui)
        }
        AppMsg::CloseReq(_) => Task::none(),
        AppMsg::Closed(id) => {
            if app.window_id == Some(id) {
                app.window_id = None;
                app.ui.window_open = false;
            }
            if app.window_id.is_none() {
                ezeyes_platform::trim_working_set();
            }
            Task::none()
        }
    }
}

fn update_ui(app: &mut App, msg: Msg) -> Task<Msg> {
    if matches!(msg, Msg::TrayOpenSettings)
        && let Some(id) = app.window_id
    {
        return window::gain_focus(id);
    }
    let cmds = ui::update(&mut app.ui, msg);
    #[cfg(target_os = "windows")]
    if let Some(t) = &mut app.tray {
        t.set_paused(!app.ui.config.enabled);
    }
    let tasks = cmds.iter().map(|cmd| run_cmd(app, cmd)).collect::<Vec<_>>();
    Task::batch(tasks)
}

fn run_cmd(app: &mut App, cmd: &Cmd) -> Task<Msg> {
    match cmd {
        Cmd::Apply {
            tone,
            preview: true,
            generation,
        } => app.writer.send_preview(*generation, *tone),
        Cmd::Apply {
            tone,
            preview: false,
            generation,
        } => {
            if !app.writer.send_apply(*generation, *tone) {
                app.ui.pending = None;
                app.ui.error = Some(Notice::WriterBusy.text().to_string());
            }
        }
        Cmd::Restore => {
            if !app.writer.send_restore() {
                app.ui.error = Some(Notice::WriterBusy.text().to_string());
            }
        }
        Cmd::SchedulePreview => app.debouncer.arm(),
        Cmd::CancelPreview => app.debouncer.cancel(),
        Cmd::SaveConfig => return save_config(app),
        Cmd::UnlockFullRange => {
            let res = ezeyes_platform::unlock_gamma_range()
                .map_err(|_| Notice::UnlockFailed.text().to_string());
            return Task::done(Msg::UnlockResult(res));
        }
        Cmd::OpenWindow => return open_settings(app),
        Cmd::CloseWindow => return app.window_id.take().map_or_else(Task::none, window::close),
        Cmd::Quit => return shutdown_app(app),
    }
    Task::none()
}

fn save_config(app: &mut App) -> Task<Msg> {
    if let Some(path) = &app.config_path
        && let Err(err) = config::save(path, &app.ui.config)
    {
        app.ui.error = Some(messages::from_config_error(&err).text().to_string());
    }
    Task::none()
}

fn open_settings(app: &mut App) -> Task<Msg> {
    if let Some(id) = app.window_id {
        return window::gain_focus(id);
    }
    let icon_rgba = ui::icon::app_icon_rgba(!app.ui.config.enabled);
    let icon = window::icon::from_rgba(icon_rgba, ui::icon::ICON_SIZE, ui::icon::ICON_SIZE).ok();
    let (id, task) = window::open(window::Settings {
        size: ui_view::WINDOW_SIZE,
        resizable: false,
        icon,
        ..window::Settings::default()
    });
    app.window_id = Some(id);
    if !app.font_loaded {
        app.font_loaded = true;
        let load = iced::font::load(theme::DISPLAY_FONT_BYTES).discard();
        return Task::batch([load, task.discard()]);
    }
    task.discard()
}

fn shutdown_app(app: &mut App) -> Task<Msg> {
    app.stop_flag.store(true, Ordering::Release);
    let _ = ezeyes_platform::signal_focus_window();
    app.debouncer.stop();
    let _ = app.writer.send_shutdown();
    if let Some(join) = app.writer_join.take() {
        let _ = join.join();
    }
    iced::exit()
}

fn view(app: &App, _window: window::Id) -> Element<'_, AppMsg> {
    ui_view::settings_view(&app.ui).map(AppMsg::Ui)
}

fn subscription(app: &App) -> Subscription<AppMsg> {
    let close = window::close_requests().map(AppMsg::CloseReq);
    let closed = window::close_events().map(AppMsg::Closed);
    let bridge = Subscription::run_with(app.bridge.clone(), MsgBridge::stream).map(AppMsg::Ui);
    if app.ui.is_animating() {
        let frames = window::frames().map(|_| AppMsg::Ui(Msg::AnimTick { elapsed_ms: 16 }));
        return Subscription::batch([close, closed, bridge, frames]);
    }
    Subscription::batch([close, closed, bridge])
}
