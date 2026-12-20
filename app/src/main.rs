//! Composition root: single-instance guard, F007 config/schedule wiring,
//! chained panic hook, single gamma writer thread, tray icon, and Iced daemon.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod bg;
#[cfg(target_os = "windows")]
mod tray;

use bg::{Debouncer, SystemClock};
use ezeyes::config;
use ezeyes::ui::theme::{self, Variant};
use ezeyes::ui::{self, Cmd, Msg, State, view as ui_view};
use ezeyes::worker::{self, WriterEvent, WriterHandle};
use ezeyes_core::Engine;
use iced::futures::channel::mpsc as async_mpsc;
use iced::futures::stream;
use iced::{Element, Subscription, Task, Theme, window};
use std::hash::{Hash, Hasher};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::thread::{self, JoinHandle};

const SINGLE_INSTANCE_ID: &str = "ezeyes-single-instance";

#[derive(Clone)]
struct MsgBridge(Arc<Mutex<Option<async_mpsc::Receiver<Msg>>>>);

impl Hash for MsgBridge {
    fn hash<H: Hasher>(&self, state: &mut H) {
        0_u8.hash(state);
    }
}

struct App {
    ui: State,
    window_id: Option<window::Id>,
    config_path: Option<PathBuf>,
    writer: WriterHandle,
    writer_join: Option<JoinHandle<()>>,
    debouncer: Arc<Debouncer>,
    stop_flag: Arc<AtomicBool>,
    #[cfg(target_os = "windows")]
    _tray: Option<tray::Tray>,
    bridge: MsgBridge,
}

fn main() {
    if std::env::args().any(|arg| arg == "--version" || arg == "-V") {
        println!("ezeyes {}", env!("CARGO_PKG_VERSION"));
        return;
    }

    let Ok(instance) = single_instance::SingleInstance::new(SINGLE_INSTANCE_ID) else {
        eprintln!("ezeyes: failed to acquire single-instance lock");
        return;
    };
    if !instance.is_single() {
        return;
    }

    if let Err(err) = iced::daemon(boot, update, view)
        .title(title)
        .theme(app_theme)
        .subscription(subscription)
        .run()
    {
        eprintln!("ezeyes: GUI exited with error: {err}");
    }
}

fn boot() -> (App, Task<Msg>) {
    let config_path = config::default_path().ok();
    let (loaded, load_err) = match &config_path {
        Some(path) => config::load_or_default(path),
        None => (config::Config::default(), None),
    };
    let mut ui_state = State::new(loaded);
    if let Some(err) = load_err {
        ui_state.error = Some(err.to_string());
    }

    let (writer, writer_rx) = WriterHandle::new();
    let (evt_tx, evt_rx) = mpsc::sync_channel(64);
    install_panic_hook(writer.clone());

    let writer_join = spawn_writer(writer_rx, evt_tx);
    let (msg_tx, msg_rx) = async_mpsc::channel(64);
    let stop_flag = Arc::new(AtomicBool::new(false));
    let debouncer = Debouncer::new();

    bg::spawn_writer_bridge(evt_rx, msg_tx.clone());
    bg::spawn_debouncer(Arc::clone(&debouncer), msg_tx.clone());
    bg::spawn_schedule_ticker(Arc::clone(&stop_flag), msg_tx.clone());

    #[cfg(target_os = "windows")]
    let tray_handle = match tray::Tray::init(msg_tx) {
        Ok(t) => Some(t),
        Err(msg) => {
            ui_state.error = Some(msg);
            None
        }
    };

    let initial_task = if ui_state.config.enabled {
        let local_secs = bg::current_local_secs();
        Task::done(Msg::ScheduleTick { local_secs })
    } else {
        Task::none()
    };

    (
        App {
            ui: ui_state,
            window_id: None,
            config_path,
            writer,
            writer_join,
            debouncer,
            stop_flag,
            #[cfg(target_os = "windows")]
            _tray: tray_handle,
            bridge: MsgBridge(Arc::new(Mutex::new(Some(msg_rx)))),
        },
        initial_task,
    )
}

fn update(app: &mut App, msg: Msg) -> Task<Msg> {
    let cmds = ui::update(&mut app.ui, msg);
    let tasks = cmds.iter().map(|cmd| run_cmd(app, cmd)).collect::<Vec<_>>();
    Task::batch(tasks)
}

fn run_cmd(app: &mut App, cmd: &Cmd) -> Task<Msg> {
    match cmd {
        Cmd::Apply {
            tone,
            preview: true,
            generation,
        } => {
            app.writer.send_preview(*generation, *tone);
            Task::none()
        }
        Cmd::Apply {
            tone,
            preview: false,
            generation,
        } => {
            if !app.writer.send_apply(*generation, *tone) {
                app.ui.pending = None;
                app.ui.error = Some("Writer is busy; please try again".to_string());
            }
            Task::none()
        }
        Cmd::Restore => {
            if !app.writer.send_restore() {
                app.ui.error = Some("Writer is busy; please try again".to_string());
            }
            Task::none()
        }
        Cmd::SchedulePreview => {
            app.debouncer.arm();
            Task::none()
        }
        Cmd::CancelPreview => {
            app.debouncer.cancel();
            Task::none()
        }
        Cmd::SaveConfig => save_config(app),
        Cmd::OpenWindow => open_settings(app),
        Cmd::CloseWindow => app.window_id.take().map_or_else(Task::none, window::close),
        Cmd::Quit => shutdown_app(app),
    }
}

fn save_config(app: &mut App) -> Task<Msg> {
    if let Some(path) = &app.config_path
        && let Err(err) = config::save(path, &app.ui.config)
    {
        app.ui.error = Some(err.to_string());
    }
    Task::none()
}

fn open_settings(app: &mut App) -> Task<Msg> {
    if app.window_id.is_some() {
        return Task::none();
    }
    let (id, task) = window::open(window::Settings {
        size: ui_view::WINDOW_SIZE,
        resizable: false,
        ..window::Settings::default()
    });
    app.window_id = Some(id);
    task.discard()
}

fn shutdown_app(app: &mut App) -> Task<Msg> {
    app.stop_flag.store(true, Ordering::Release);
    app.debouncer.stop();
    let _ = app.writer.send_shutdown();
    if let Some(join) = app.writer_join.take() {
        let _ = join.join();
    }
    iced::exit()
}

fn view(app: &App, _window: window::Id) -> Element<'_, Msg> {
    ui_view::settings_view(&app.ui)
}

fn app_theme(_app: &App, _window: window::Id) -> Theme {
    theme::iced_theme(Variant::default())
}

fn title(_app: &App, _window: window::Id) -> String {
    "ezeyes".to_string()
}

fn subscription(app: &App) -> Subscription<Msg> {
    let close = window::close_requests().map(|_| Msg::WindowClosed);
    let bridge = Subscription::run_with(app.bridge.clone(), |b| {
        let taken = b.0.lock().ok().and_then(|mut g| g.take());
        stream::unfold(taken, |mut opt| async move {
            let rx = opt.as_mut()?;
            let msg = iced::futures::StreamExt::next(rx).await?;
            Some((msg, opt))
        })
    });
    Subscription::batch([close, bridge])
}

fn install_panic_hook(writer: WriterHandle) {
    let prev = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        writer.trigger_panic_shutdown();
        eprintln!("ezeyes panic (gamma restore signaled): {info}");
        prev(info);
    }));
}

#[cfg(target_os = "windows")]
fn spawn_writer(
    rx: worker::WriterRx,
    evt_tx: mpsc::SyncSender<WriterEvent>,
) -> Option<JoinHandle<()>> {
    let backend = ezeyes_platform::WindowsGamma::new();
    let engine = Engine::new(backend, SystemClock, 256).ok()?;
    Some(thread::spawn(move || worker::run(engine, rx, evt_tx)))
}

#[cfg(not(target_os = "windows"))]
fn spawn_writer(
    rx: worker::WriterRx,
    evt_tx: mpsc::SyncSender<WriterEvent>,
) -> Option<JoinHandle<()>> {
    struct Unsupported;
    impl ezeyes_core::Gamma for Unsupported {
        fn displays(&mut self) -> Result<Vec<u32>, ezeyes_core::Error> {
            Err(ezeyes_core::Error::Unsupported)
        }
        fn apply(&mut self, _id: u32, _ramp: &ezeyes_core::Ramp) -> Result<(), ezeyes_core::Error> {
            Err(ezeyes_core::Error::Unsupported)
        }
        fn restore(&mut self, _id: u32) -> Result<(), ezeyes_core::Error> {
            Err(ezeyes_core::Error::Unsupported)
        }
    }
    let engine = Engine::new(Unsupported, SystemClock, 256).ok()?;
    Some(thread::spawn(move || worker::run(engine, rx, evt_tx)))
}
