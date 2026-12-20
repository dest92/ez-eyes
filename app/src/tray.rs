//! System tray icon and menu using `tray-icon` (with re-exported `muda`).

use ezeyes::messages::Notice;
use ezeyes::ui::Msg;
use ezeyes_core::Preset;
use std::collections::BTreeMap;
use std::sync::Arc;
use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};

/// Owned tray icon handle.
pub struct Tray {
    icon: TrayIcon,
    paused: bool,
}

impl Tray {
    /// Creates the system tray icon with menu items for presets, pause/resume,
    /// open settings, and quit, registering a push-based event handler.
    pub fn init(
        tx: iced::futures::channel::mpsc::Sender<Msg>,
        paused: bool,
    ) -> Result<Self, String> {
        let (menu, actions) = build_menu()?;

        let icon = build_icon(paused).map_err(|_| failed())?;
        let tray_icon = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_tooltip(Notice::TrayTooltip.text())
            .with_icon(icon)
            .build()
            .map_err(|_| failed())?;

        let map = Arc::clone(&actions);
        let sender = std::sync::Mutex::new(tx);
        MenuEvent::set_event_handler(Some(Arc::new(move |event: MenuEvent| {
            if let Some(msg) = map.get(&event.id)
                && let Ok(mut guard) = sender.lock()
            {
                let _ = guard.try_send(msg.clone());
            }
        })));

        Ok(Self {
            icon: tray_icon,
            paused,
        })
    }

    /// Updates the tray icon between active and paused visual variants.
    pub fn set_paused(&mut self, paused: bool) {
        if self.paused == paused {
            return;
        }
        if let Ok(icon) = build_icon(paused) {
            let _ = self.icon.set_icon(Some(icon));
            self.paused = paused;
        }
    }
}

/// Builds the tray menu and the map from item ids to UI messages.
fn build_menu() -> Result<(Menu, Arc<BTreeMap<tray_icon::menu::MenuId, Msg>>), String> {
    let menu = Menu::new();
    let day = MenuItem::new(Notice::TrayDay.text(), true, None);
    let soft = MenuItem::new(Notice::TraySoft.text(), true, None);
    let evening = MenuItem::new(Notice::TrayEvening.text(), true, None);
    let night = MenuItem::new(Notice::TrayNight.text(), true, None);
    let late = MenuItem::new(Notice::TrayLateNight.text(), true, None);
    let toggle = MenuItem::new(Notice::TrayTogglePause.text(), true, None);
    let settings = MenuItem::new(Notice::TrayOpenSettings.text(), true, None);
    let quit = MenuItem::new(Notice::TrayQuit.text(), true, None);

    let mut actions = BTreeMap::new();
    actions.insert(day.id().clone(), Msg::TrayPreset(Preset::Day));
    actions.insert(soft.id().clone(), Msg::TrayPreset(Preset::Soft));
    actions.insert(evening.id().clone(), Msg::TrayPreset(Preset::Evening));
    actions.insert(night.id().clone(), Msg::TrayPreset(Preset::Night));
    actions.insert(late.id().clone(), Msg::TrayPreset(Preset::LateNight));
    actions.insert(toggle.id().clone(), Msg::TrayTogglePause);
    actions.insert(settings.id().clone(), Msg::TrayOpenSettings);
    actions.insert(quit.id().clone(), Msg::TrayQuit);

    let items: [&dyn tray_icon::menu::IsMenuItem; 10] = [
        &day,
        &soft,
        &evening,
        &night,
        &late,
        &PredefinedMenuItem::separator(),
        &toggle,
        &settings,
        &PredefinedMenuItem::separator(),
        &quit,
    ];
    menu.append_items(&items).map_err(|_| failed())?;
    Ok((menu, Arc::new(actions)))
}

fn failed() -> String {
    ezeyes::messages::Notice::TrayFailed.text().to_string()
}

fn build_icon(paused: bool) -> Result<Icon, tray_icon::BadIcon> {
    let rgba = ezeyes::ui::icon::app_icon_rgba(paused);
    Icon::from_rgba(
        rgba,
        ezeyes::ui::icon::ICON_SIZE,
        ezeyes::ui::icon::ICON_SIZE,
    )
}
