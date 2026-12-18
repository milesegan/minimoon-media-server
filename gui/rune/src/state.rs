use crate::backend::{now_ms, Command};
use crate::messages as m;
use minimoon_media_server_gui_types::{PairingEvent, ServerView, Status, StatusPhase};
use rune::{FileDialogOptions, TextEdit, Tx};
use std::collections::HashSet;
use std::time::{Duration, Instant};
use tokio::sync::mpsc;
use uuid::Uuid;

pub struct Pairing {
    pub request: PairingEvent,
    pub shown: u64,
}

impl Pairing {
    pub fn remaining(&self, now: u64) -> u64 {
        let elapsed = now.saturating_sub(self.shown) / 1000;
        self.request.expires_in_secs.saturating_sub(elapsed)
    }
}

pub struct Toast {
    pub message: String,
    pub error: bool,
    expires: Instant,
}

pub struct Rename {
    pub id: Uuid,
    pub edit: TextEdit,
    saved: String,
}

pub enum Confirmation {
    RemoveFolder(Uuid, String),
    Revoke(String, String),
}

#[derive(Default)]
pub struct UpdateCheck {
    pub checking: bool,
    pub manual: bool,
    pub available: Option<String>,
}

pub struct State {
    pub status: Status,
    pub pending: usize,
    pub native_window: bool,
    pub fitted_size: Option<(u32, u32)>,
    pub dialog: bool,
    pub pairings: Vec<Pairing>,
    pub now: u64,
    pub toast: Option<Toast>,
    pub name: TextEdit,
    pub rename: Option<Rename>,
    pub expanded_errors: HashSet<Uuid>,
    pub menu: Option<Uuid>,
    pub confirmation: Option<Confirmation>,
    pub update: UpdateCheck,
    commands: Option<mpsc::UnboundedSender<Command>>,
}

impl Default for State {
    fn default() -> Self {
        Self::new(String::new(), None)
    }
}

impl State {
    pub fn new(data_dir: String, commands: Option<mpsc::UnboundedSender<Command>>) -> Self {
        Self {
            status: Status {
                phase: StatusPhase::Starting,
                error: None,
                data_dir,
                server: None,
            },
            pending: 0,
            native_window: false,
            fitted_size: None,
            dialog: false,
            pairings: Vec::new(),
            now: now_ms(),
            toast: None,
            name: TextEdit::default(),
            rename: None,
            expanded_errors: HashSet::new(),
            confirmation: None,
            update: UpdateCheck::default(),
            menu: None,
            commands,
        }
    }

    pub fn server(&self) -> Option<&ServerView> {
        self.status.server.as_ref()
    }

    pub fn ready(&self) -> bool {
        self.server().is_some() && self.pending == 0 && !self.dialog && self.confirmation.is_none()
    }

    pub fn set_status(&mut self, status: Status, tx: &mut Tx) -> bool {
        let changed = self.status != status;
        if let Some(server) = &status.server {
            if self.server().map(|s| s.name.as_str()) != Some(server.name.as_str()) {
                tx.set_title(m::window_title(&server.name));
            }
            if !self.name.focused && self.pending == 0 {
                let value = server.custom_name.as_deref().unwrap_or_default();
                if self.name.text != value {
                    self.name = TextEdit::new(value);
                }
            }
            // A recently paired device answers its matching request (including fast responses).
            self.pairings.retain(|pairing| {
                !server.devices.iter().any(|device| {
                    device.client_name == pairing.request.client_name
                        && device.paired_at >= pairing.shown.saturating_sub(5000)
                })
            });
            self.expanded_errors
                .retain(|id| server.folders.iter().any(|f| f.id == id.to_string()));
            if self
                .rename
                .as_ref()
                .is_some_and(|rename| !server.folders.iter().any(|f| f.id == rename.id.to_string()))
            {
                self.rename = None;
            }
        }
        self.status = status;
        changed
    }

    pub fn add_pairing(&mut self, request: PairingEvent, shown: u64) {
        if self
            .pairings
            .iter()
            .any(|p| p.request.pairing_id == request.pairing_id)
        {
            return;
        }
        if self.server().is_some_and(|server| {
            server.devices.iter().any(|d| {
                d.client_name == request.client_name && d.paired_at >= shown.saturating_sub(5000)
            })
        }) {
            return;
        }
        self.now = now_ms();
        self.pairings.push(Pairing { request, shown });
    }

    pub fn toast(&mut self, message: impl Into<String>, error: bool) {
        self.toast = Some(Toast {
            message: message.into(),
            error,
            expires: Instant::now() + Duration::from_millis(if error { 6000 } else { 2500 }),
        });
    }

    pub fn send(&mut self, command: Command) {
        if let Some(sender) = &self.commands {
            if sender.send(command).is_ok() {
                self.pending += 1;
                return;
            }
        }
        self.toast(m::worker_unavailable(), true);
    }

    pub fn check_updates(&mut self, manual: bool) {
        if self.update.checking {
            self.update.manual |= manual;
            return;
        }
        self.update.available = None;
        if let Some(sender) = &self.commands {
            if sender.send(Command::CheckUpdates).is_ok() {
                self.update.checking = true;
                self.update.manual = manual;
                return;
            }
        }
        if manual {
            self.toast(m::worker_unavailable(), true);
        }
    }

    pub fn update_checked(&mut self, result: Result<Option<String>, String>) {
        let manual = self.update.manual;
        self.update.checking = false;
        self.update.manual = false;
        match result {
            Ok(Some(version)) => self.update.available = Some(version),
            Ok(None) if manual => self.toast(
                minimoon_media_server_gui_types::i18n::current().up_to_date(),
                false,
            ),
            Err(error) if manual => self.toast(
                minimoon_media_server_gui_types::i18n::current().check_updates_failed(&error),
                true,
            ),
            _ => {}
        }
    }

    pub fn shutdown(&self, cleanup: rune::QuitCleanup) {
        if let Some(sender) = &self.commands {
            let _ = sender.send(Command::Shutdown(Some(cleanup)));
            return;
        }
        cleanup.finish();
    }

    pub fn pick_folder(&mut self, tx: &mut Tx) {
        if !self.ready() {
            return;
        }
        self.dialog = true;
        let options = FileDialogOptions {
            title: minimoon_media_server_gui_types::i18n::current()
                .choose_folder_to_share()
                .into(),
            ..Default::default()
        };
        tx.open_folder(options, |s: &mut Self, result, _| {
            s.dialog = false;
            match result {
                Ok(Some(path)) => s.send(Command::AddFolder(path)),
                Ok(None) => {}
                Err(error) => s.toast(error.to_string(), true),
            }
        });
    }

    pub fn start_rename(&mut self, id: Uuid, tx: &mut Tx) {
        if !self.ready() {
            return;
        }
        let Some(folder) = self
            .server()
            .and_then(|server| server.folders.iter().find(|f| f.id == id.to_string()))
        else {
            return;
        };
        let saved = folder.name.clone();
        let mut edit = TextEdit::new(&saved);
        edit.anchor = 0;
        edit.focus = saved.len();
        self.rename = Some(Rename { id, edit, saved });
        let key = format!("rename-{id}");
        tx.focus_when_shown(&key, true);
    }

    pub fn finish_rename(&mut self, save: bool, tx: &mut Tx) {
        let Some(rename) = self.rename.take() else {
            return;
        };
        let name = rename.edit.text.trim();
        if save && !name.is_empty() && name != rename.saved {
            self.send(Command::RenameFolder(rename.id, name.to_owned()));
        }
        tx.blur();
    }

    pub fn save_name(&mut self, save: bool) {
        let saved = self
            .server()
            .and_then(|server| server.custom_name.as_deref())
            .unwrap_or_default()
            .to_owned();
        let name = self.name.text.trim();
        if save && name != saved {
            self.send(Command::SetName(name.to_owned()));
        } else if self.name.text != saved {
            self.name = TextEdit::new(saved);
        }
    }

    pub fn confirm(&mut self) {
        if let Some(confirmation) = self.confirmation.take() {
            match confirmation {
                Confirmation::RemoveFolder(id, _) => self.send(Command::RemoveFolder(id)),
                Confirmation::Revoke(id, _) => self.send(Command::Revoke(id)),
            }
        }
    }
}

/// Timers for visible pairing countdowns and brief command feedback. No frames while idle.
pub fn poll(s: &mut State, _: f64, tx: &mut Tx) -> bool {
    let mut changed = false;
    if !s.pairings.is_empty() {
        let now = now_ms();
        changed |= s
            .pairings
            .iter()
            .any(|p| p.remaining(now) != p.remaining(s.now));
        s.now = now;
        s.pairings.retain(|p| p.remaining(now) > 0);
        if !s.pairings.is_empty() {
            tx.wake_after(Duration::from_millis(250));
        }
    }
    if let Some(toast) = &s.toast {
        if let Some(left) = toast.expires.checked_duration_since(Instant::now()) {
            tx.wake_after(left);
        } else {
            s.toast = None;
            changed = true;
        }
    }
    changed
}
