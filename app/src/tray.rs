//! System tray icon and menu using `tray-icon` (with re-exported `muda`).

use ezeyes::ui::Msg;
use ezeyes_core::Preset;
use std::collections::BTreeMap;
use std::sync::Arc;
use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};

/// Owned tray icon handle.
pub struct Tray {
    _icon: TrayIcon,
}

impl Tray {
    /// Creates the system tray icon with menu items for presets, pause/resume,
    /// open settings, and quit, registering a push-based event handler.
    pub fn init(tx: iced::futures::channel::mpsc::Sender<Msg>) -> Result<Self, String> {
        let menu = Menu::new();
        let day = MenuItem::new("Day (6500 K)", true, None);
        let evening = MenuItem::new("Evening (3500 K)", true, None);
        let night = MenuItem::new("Night (2700 K)", true, None);
        let late = MenuItem::new("Late night (1900 K)", true, None);
        let toggle = MenuItem::new("Pause / Resume", true, None);
        let settings = MenuItem::new("Open settings", true, None);
        let quit = MenuItem::new("Quit", true, None);

        let mut actions = BTreeMap::new();
        actions.insert(day.id().clone(), Msg::TrayPreset(Preset::Day));
        actions.insert(evening.id().clone(), Msg::TrayPreset(Preset::Evening));
        actions.insert(night.id().clone(), Msg::TrayPreset(Preset::Night));
        actions.insert(late.id().clone(), Msg::TrayPreset(Preset::LateNight));
        actions.insert(toggle.id().clone(), Msg::TrayTogglePause);
        actions.insert(settings.id().clone(), Msg::TrayOpenSettings);
        actions.insert(quit.id().clone(), Msg::TrayQuit);
        let actions = Arc::new(actions);

        let items: [&dyn tray_icon::menu::IsMenuItem; 9] = [
            &day,
            &evening,
            &night,
            &late,
            &PredefinedMenuItem::separator(),
            &toggle,
            &settings,
            &PredefinedMenuItem::separator(),
            &quit,
        ];
        menu.append_items(&items)
            .map_err(|err| format!("tray menu error: {err}"))?;

        let icon = build_icon().map_err(|err| format!("tray icon error: {err}"))?;
        let tray_icon = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_tooltip("ezeyes")
            .with_icon(icon)
            .build()
            .map_err(|err| format!("tray build error: {err}"))?;

        let map = Arc::clone(&actions);
        let sender = std::sync::Mutex::new(tx);
        MenuEvent::set_event_handler(Some(Arc::new(move |event: MenuEvent| {
            if let Some(msg) = map.get(&event.id)
                && let Ok(mut guard) = sender.lock()
            {
                let _ = guard.try_send(msg.clone());
            }
        })));

        Ok(Self { _icon: tray_icon })
    }
}

fn build_icon() -> Result<Icon, tray_icon::BadIcon> {
    const SIZE: u32 = 16;
    let mut rgba = Vec::with_capacity((SIZE * SIZE * 4) as usize);
    for y in 0..SIZE {
        for x in 0..SIZE {
            let dx = i32::try_from(x).unwrap_or(0) - 7;
            let dy = i32::try_from(y).unwrap_or(0) - 7;
            let inside = dx * dx + dy * dy <= 49;
            if inside {
                // Warm amber dot.
                rgba.extend_from_slice(&[245, 166, 35, 255]);
            } else {
                rgba.extend_from_slice(&[0, 0, 0, 0]);
            }
        }
    }
    Icon::from_rgba(rgba, SIZE, SIZE)
}
