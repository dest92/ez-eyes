//! Wayland gamma backend using `wlr-gamma-control-unstable-v1` (pure Rust).

use std::collections::BTreeMap;
use std::fs::{File, OpenOptions, remove_file};
use std::io::{Seek, Write};
use std::os::fd::AsFd;
use std::sync::atomic::{AtomicU64, Ordering};

use ezeyes_core::{Error, Gamma, Ramp};
use wayland_client::protocol::wl_output::WlOutput;
use wayland_client::protocol::wl_registry::{self, WlRegistry};
use wayland_client::{Connection, Dispatch, EventQueue, Proxy, QueueHandle, delegate_noop};
use wayland_protocols_wlr::gamma_control::v1::client::zwlr_gamma_control_manager_v1::ZwlrGammaControlManagerV1 as Manager;
use wayland_protocols_wlr::gamma_control::v1::client::zwlr_gamma_control_v1::{
    self, ZwlrGammaControlV1 as Control,
};

static TEMP_SEQ: AtomicU64 = AtomicU64::new(0);

#[derive(Default)]
struct OutputState {
    gamma_size: Option<u32>,
    failed: bool,
    active: bool,
}

#[derive(Default)]
struct RegistryState {
    has_manager: bool,
    outputs: BTreeMap<u32, OutputState>,
}

impl RegistryState {
    fn ensure_supported(&self) -> Result<(), Error> {
        self.has_manager.then_some(()).ok_or(Error::Unsupported)
    }

    fn display_ids(&self) -> Result<Vec<u32>, Error> {
        self.ensure_supported()?;
        Ok(self
            .outputs
            .iter()
            .filter_map(|(id, o)| (!o.failed).then_some(*id))
            .collect())
    }

    fn mark_failed(&mut self, id: u32) {
        if let Some(out) = self.outputs.get_mut(&id) {
            out.failed = true;
            out.active = false;
        }
    }

    fn mark_restored(&mut self, id: u32) -> Result<(), Error> {
        let out = self.outputs.get_mut(&id).ok_or(Error::NoDisplay)?;
        out.active = false;
        Ok(())
    }

    fn expected_size(&self, id: u32) -> Result<usize, Error> {
        let out = self.outputs.get(&id).ok_or(Error::NoDisplay)?;
        if out.failed {
            return Err(Error::Unsupported);
        }
        usize::try_from(out.gamma_size.ok_or(Error::Unsupported)?).map_err(|_| Error::BadRamp)
    }
}

fn validate_ramp(ramp: &Ramp, expected_len: usize) -> Result<(), Error> {
    let ok = expected_len >= 2
        && ramp.r().len() == expected_len
        && ramp.g().len() == expected_len
        && ramp.b().len() == expected_len;
    ok.then_some(()).ok_or(Error::BadRamp)
}

fn encode_ramp(ramp: &Ramp, expected_len: usize) -> Result<Vec<u8>, Error> {
    validate_ramp(ramp, expected_len)?;
    let cap = expected_len.checked_mul(6).ok_or(Error::BadRamp)?;
    let mut bytes = Vec::with_capacity(cap);
    for v in ramp.r().iter().chain(ramp.g()).chain(ramp.b()) {
        bytes.extend_from_slice(&v.to_ne_bytes());
    }
    Ok(bytes)
}

fn write_temp_fd(bytes: &[u8]) -> Result<File, Error> {
    let seq = TEMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let path = std::env::temp_dir().join(format!("ezeyes-gamma-{}-{seq}", std::process::id()));
    let mut file = OpenOptions::new()
        .read(true)
        .write(true)
        .create_new(true)
        .open(&path)
        .map_err(|_| Error::Unsupported)?;
    remove_file(&path).map_err(|_| Error::Unsupported)?;
    file.write_all(bytes).map_err(|_| Error::Unsupported)?;
    file.rewind().map_err(|_| Error::Unsupported)?;
    Ok(file)
}

struct OutputEntry {
    output: WlOutput,
    control: Option<Control>,
}

#[derive(Default)]
struct AppState {
    registry: RegistryState,
    manager: Option<Manager>,
    entries: BTreeMap<u32, OutputEntry>,
}

impl AppState {
    fn acquire_control(&mut self, id: u32, qh: &QueueHandle<Self>) -> Result<(), Error> {
        let manager = self.manager.as_ref().ok_or(Error::Unsupported)?;
        let entry = self.entries.get_mut(&id).ok_or(Error::NoDisplay)?;
        if entry.control.is_none() {
            entry.control = Some(manager.get_gamma_control(&entry.output, qh, id));
        }
        Ok(())
    }

    fn destroy_control(&mut self, id: u32) {
        if let Some(ctrl) = self.entries.get_mut(&id).and_then(|e| e.control.take()) {
            ctrl.destroy();
        }
    }
}

/// Wayland gamma adapter backed by `wlr-gamma-control-unstable-v1`.
pub struct WaylandGamma {
    conn: Connection,
    queue: EventQueue<AppState>,
    state: AppState,
}

impl WaylandGamma {
    /// Connects to the active Wayland display and verifies protocol support.
    ///
    /// # Errors
    /// Returns [`Error::Unsupported`] if no Wayland session is available or the
    /// compositor does not expose `zwlr_gamma_control_manager_v1`.
    pub fn connect() -> Result<Self, Error> {
        let conn = Connection::connect_to_env().map_err(|_| Error::Unsupported)?;
        let mut queue = conn.new_event_queue();
        let qh = queue.handle();
        let mut state = AppState::default();
        let _registry = conn.display().get_registry(&qh, ());
        queue
            .roundtrip(&mut state)
            .map_err(|_| Error::Unsupported)?;
        state.registry.ensure_supported()?;

        let ids: Vec<u32> = state.entries.keys().copied().collect();
        for id in ids {
            state.acquire_control(id, &qh)?;
        }
        queue
            .roundtrip(&mut state)
            .map_err(|_| Error::Unsupported)?;
        Ok(Self { conn, queue, state })
    }

    fn sync_events(&mut self) -> Result<(), Error> {
        self.queue
            .roundtrip(&mut self.state)
            .map_err(|_| Error::Unsupported)
            .map(|_| ())
    }
}

impl Gamma for WaylandGamma {
    fn displays(&mut self) -> Result<Vec<u32>, Error> {
        self.sync_events()?;
        self.state.registry.display_ids()
    }

    fn apply(&mut self, id: u32, ramp: &Ramp) -> Result<(), Error> {
        self.sync_events()?;
        self.state.registry.ensure_supported()?;
        let expected = self.state.registry.expected_size(id)?;
        let bytes = encode_ramp(ramp, expected)?;

        let qh = self.queue.handle();
        self.state.acquire_control(id, &qh)?;
        self.sync_events()?;
        validate_ramp(ramp, self.state.registry.expected_size(id)?)?;

        let file = write_temp_fd(&bytes)?;
        let ctrl = self.state.entries.get(&id).and_then(|e| e.control.as_ref());
        ctrl.ok_or(Error::Unsupported)?.set_gamma(file.as_fd());
        self.conn.flush().map_err(|_| Error::Unsupported)?;
        self.sync_events()?;

        let out = self
            .state
            .registry
            .outputs
            .get_mut(&id)
            .ok_or(Error::NoDisplay)?;
        if out.failed {
            return Err(Error::Unsupported);
        }
        out.active = true;
        Ok(())
    }

    fn restore(&mut self, id: u32) -> Result<(), Error> {
        self.sync_events()?;
        self.state.registry.mark_restored(id)?;
        self.state.destroy_control(id);
        self.conn.flush().map_err(|_| Error::Unsupported)?;
        Ok(())
    }
}

impl Drop for WaylandGamma {
    fn drop(&mut self) {
        for entry in self.state.entries.values_mut() {
            if let Some(ctrl) = entry.control.take() {
                ctrl.destroy();
            }
        }
        let _ = self.conn.flush();
    }
}

impl Dispatch<WlRegistry, ()> for AppState {
    fn event(
        state: &mut Self,
        registry: &WlRegistry,
        event: wl_registry::Event,
        (): &(),
        _: &Connection,
        qh: &QueueHandle<Self>,
    ) {
        match event {
            wl_registry::Event::Global {
                name,
                interface,
                version,
            } => {
                if interface == Manager::interface().name {
                    let mgr: Manager = registry.bind(name, version.min(1), qh, ());
                    state.manager = Some(mgr);
                    state.registry.has_manager = true;
                } else if interface == WlOutput::interface().name {
                    let output: WlOutput = registry.bind(name, version.min(4), qh, ());
                    let entry = OutputEntry {
                        output,
                        control: None,
                    };
                    state.entries.insert(name, entry);
                    state.registry.outputs.insert(name, OutputState::default());
                }
            }
            wl_registry::Event::GlobalRemove { name } => {
                state.destroy_control(name);
                state.entries.remove(&name);
                state.registry.outputs.remove(&name);
            }
            _ => {}
        }
    }
}

delegate_noop!(AppState: ignore Manager);
delegate_noop!(AppState: ignore WlOutput);

impl Dispatch<Control, u32> for AppState {
    fn event(
        state: &mut Self,
        _: &Control,
        event: zwlr_gamma_control_v1::Event,
        id: &u32,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        match event {
            zwlr_gamma_control_v1::Event::GammaSize { size } => {
                if let Some(out) = state.registry.outputs.get_mut(id) {
                    out.gamma_size = Some(size);
                }
            }
            zwlr_gamma_control_v1::Event::Failed => {
                state.registry.mark_failed(*id);
                state.destroy_control(*id);
            }
            _ => {}
        }
    }
}

#[cfg(test)]
#[path = "wayland_tests.rs"]
mod tests;
