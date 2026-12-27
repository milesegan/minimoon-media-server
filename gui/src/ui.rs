//! The window: the server under its moon, then the folders it shares and the devices it knows.
mod home;
mod look;
mod moon;
mod pages;
#[cfg(test)]
pub mod tests;

pub use look::*;
use moon::{rim_light, spill, stars};
pub use moon::{sky, Moon};

use crate::{
    i18n::{current, Locale},
    icons,
    tray::Background,
    Command, Done, Failure, Outcome, Snapshot, TITLE,
};
use minimoon_media_server::{
    http::pairing::PairingRequest,
    library::{RemovedFolder, SharedFolderStatus},
    settings::default_server_name,
};
use rune::{
    col, el, icon, row, text, text_input, Color, Cx, El, PopupItem, PopupMenu, ScrollSpec,
    TextEdit, TextStyle, Tx,
};
use std::{
    collections::VecDeque,
    path::PathBuf,
    rc::Rc,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use tokio::sync::mpsc::UnboundedSender;
use uuid::Uuid;

pub const WIDTH: f32 = 900.;
pub const HEIGHT: f32 = 460.;
const LEFT: f32 = 278.;
/// The moon's width, and its left and top. It sets behind the folders.
const MOON: f32 = 250.;
const MOON_AT: (f32, f32) = (47., 14.);
const SIDE: f32 = 278.;
/// The sky that shows around the folders and devices.
const GAP: f32 = 8.;
/// Beyond this the lists scroll.
const TALLEST: f32 = 600.;
pub const CHROME: rune::Chrome = rune::Chrome {
    full_size_content: true,
    traffic_lights: Some((18., 18.)),
    drag_regions: true,
};

/// A code a new device is waiting for someone to read.
#[derive(Clone)]
pub struct Pairing {
    pub request: PairingRequest,
    pub expires: Instant,
    shown_ms: u64,
}

impl Pairing {
    pub fn left(&self) -> (String, f32) {
        let left = self.expires.saturating_duration_since(Instant::now());
        let secs = left.as_secs();
        let whole = self.request.expires_in.as_secs_f32().max(1.);
        (
            current().time_left(format!("{}:{:02}", secs / 60, secs % 60)),
            (left.as_secs_f32() / whole).min(1.),
        )
    }
}

type Pick = Rc<dyn Fn(&mut State, &str, &mut Tx)>;

/// A menu drawn in the window, where the system has none to offer.
struct OpenMenu {
    key: String,
    header: Option<String>,
    items: Vec<(String, String, bool)>,
    pick: Pick,
}

pub struct State {
    commands: UnboundedSender<Command>,
    data_dir: PathBuf,
    /// The saved name, for the moments before the server is up.
    saved_name: Option<String>,
    /// The user's own music and video folders, offered on the first launch.
    music: Option<PathBuf>,
    videos: Option<PathBuf>,
    server: Option<Snapshot>,
    failure: Option<Failure>,
    pub error: Option<String>,
    pub message: Option<String>,
    /// The window, while it's open.
    pub window: Option<rune::WindowHandle>,
    native: Option<rune::WindowHandle>,
    pub background: Option<Background>,
    height_limit: f32,
    pub update: Option<crate::updates::Offer>,
    pub checking: bool,
    /// Someone asked for the check that's running, so it says what it found.
    pub asked: bool,
    /// What the server hasn't finished, oldest first.
    pending: VecDeque<Command>,
    native_menus: bool,
    menu: Option<OpenMenu>,
    settings_open: bool,
    connect_open: bool,
    /// The device about to be disconnected.
    disconnecting: Option<String>,
    /// The folder whose unreadable files are listed.
    files_open: Option<Uuid>,
    name: TextEdit,
    rename: Option<Uuid>,
    folder_name: TextEdit,
    pairings: Vec<Pairing>,
    /// The folder that just stopped being shared.
    removed: Option<RemovedFolder>,
    copied: Option<Instant>,
    dropping: bool,
    moon: Moon,
}

impl State {
    pub fn new(data_dir: PathBuf, commands: UnboundedSender<Command>) -> Self {
        let there = |dir: Option<PathBuf>| dir.filter(|dir| dir.is_dir());
        Self {
            saved_name: minimoon_media_server::settings::Settings::peek(&data_dir)
                .filter(|settings| !settings.shared_folders.is_empty())
                .map(|settings| settings.display_name()),
            music: there(dirs::audio_dir()),
            videos: there(dirs::video_dir()),
            data_dir,
            commands,
            server: None,
            failure: None,
            error: None,
            message: None,
            window: None,
            native: None,
            background: None,
            height_limit: 740.,
            update: None,
            checking: !cfg!(debug_assertions),
            asked: false,
            pending: VecDeque::new(),
            native_menus: rune::popup_menu_supported(),
            menu: None,
            settings_open: false,
            connect_open: false,
            disconnecting: None,
            files_open: None,
            name: TextEdit::new(""),
            rename: None,
            folder_name: TextEdit::new(""),
            pairings: vec![],
            removed: None,
            copied: None,
            dropping: false,
            moon: Moon::new(MOON),
        }
    }

    /// Runs one command at a time. A typed name waits its turn and holds nothing up: leaving its
    /// field is what saves it, so the press that did so has a command of its own.
    pub fn send(&mut self, command: Command) {
        let name = is_name(&command);
        if self.pending.back() == Some(&command) || !name && self.busy() {
            return;
        }
        self.error = None;
        self.message = None;
        if !name {
            self.removed = None;
        }
        if let Err(e) = self.commands.send(command.clone()) {
            self.error = Some(e.to_string())
        } else {
            self.pending.push_back(command)
        }
    }

    pub fn finish(&mut self, result: Outcome) {
        let pending = self.pending.pop_front();
        let starting = pending.as_ref().is_some_and(is_start);
        match &pending {
            // Another folder's name may be open by now.
            Some(Command::Rename(id, _)) if self.rename == Some(*id) => self.rename = None,
            Some(Command::Revoke(_)) => self.disconnecting = None,
            _ => {}
        }
        match result {
            Ok(done) => {
                if starting {
                    self.failure = None;
                }
                match done {
                    Done::Nothing => {}
                    Done::Removed(folder) => self.removed = Some(folder),
                    Done::NeedsApproval => self.message = Some(current().approve_login().into()),
                }
            }
            Err(failure) if starting => {
                self.failure = Some(failure);
                self.settings_open = false;
            }
            Err(failure) => {
                if let Some(Command::Restore(folder)) = pending {
                    self.removed = Some(folder);
                }
                self.error = Some(format!("{:#}", failure.error))
            }
        }
        self.sync();
    }

    pub fn pair(&mut self, request: PairingRequest) {
        if self
            .pairings
            .iter()
            .any(|p| p.request.pairing_id == request.pairing_id)
        {
            return;
        }
        if let Some(window) = &self.window {
            window.request_attention(Some(rune::Attention::Critical))
        }
        let shown_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as u64;
        self.pairings.insert(
            0,
            Pairing {
                expires: Instant::now() + request.expires_in,
                request,
                shown_ms,
            },
        );
        // The code has to be on screen; a name being typed is kept.
        if self.settings_open {
            self.close_settings();
        }
        self.sync();
        if self.window.is_none() {
            let shown = self.background.as_mut().is_some_and(|b| b.show_code());
            // Without a panel, or a place to put it, the window shows the code.
            if !shown {
                self.open_window();
            }
        }
    }

    pub fn dismiss_code(&mut self, id: &str) {
        self.pairings.retain(|p| p.request.pairing_id != id);
        self.sync();
    }

    /// The system made the window. Closing only hides it, except on Wayland.
    pub fn window_opened(&mut self, window: rune::WindowHandle) {
        self.native = Some(window);
        self.window_shows();
    }

    fn window_shows(&mut self) {
        self.window = self.native.clone();
        self.update_height_limit();
        if let Some(background) = &mut self.background {
            background.window_shows();
        }
    }

    /// Opens the window after it closed. Every way of doing that comes through here, because
    /// Rune doesn't announce a hidden window that shows again.
    pub fn open_window(&mut self) -> bool {
        let Some(app) = self.background.as_ref().map(|b| b.app.clone()) else {
            return false;
        };
        self.window_shows();
        app.open();
        true
    }

    pub fn press_tray(&mut self, token: Option<String>) {
        if self.background.as_mut().is_some_and(|b| b.press()) {
            return;
        }
        self.open_window();
        if let (Some(token), Some(background)) = (token, &self.background) {
            background.app.activate(token);
        }
    }

    /// Leaves whatever was open, so the window comes back to the folders.
    pub fn window_closed(&mut self) {
        self.window = None;
        if self.settings_open {
            self.close_settings();
        }
        self.menu = None;
        self.save_folder_name();
        self.rename = None;
        self.files_open = None;
        self.disconnecting = None;
        self.connect_open = false;
        self.dropping = false;
    }

    // Recheck on each status update so moving to another display also updates the cap.
    pub fn update_height_limit(&mut self) {
        if let Some(display) = self.window.as_ref().and_then(|w| w.display()) {
            let (_, (_, height)) = display.work_area();
            // Work area excludes the menu bar and Dock. Leave room for the native frame.
            self.height_limit = (height as f32 / display.scale as f32 - 64.).max(HEAD + 140.);
        }
    }

    pub fn server(&self) -> Option<&Snapshot> {
        self.server.as_ref()
    }

    pub fn paused(&self) -> bool {
        self.server.as_ref().is_some_and(|v| v.paused)
    }

    pub fn code(&self) -> Option<&Pairing> {
        self.pairings.first()
    }

    pub fn failure(&self) -> Option<&Failure> {
        self.failure.as_ref()
    }

    pub fn busy(&self) -> bool {
        self.pending.iter().any(|command| !is_name(command))
    }

    /// The server's name, or the app's until something is shared.
    pub fn title(&self) -> &str {
        match &self.server {
            Some(v) if !v.folders.is_empty() => &v.name,
            None => self.saved_name.as_deref().unwrap_or(TITLE),
            _ => TITLE,
        }
    }

    pub fn refresh(&mut self, server: Snapshot) {
        self.update_height_limit();
        self.pairings.retain(|p| {
            server.pairing
                && p.expires > Instant::now()
                && !server.devices.iter().any(|d| {
                    d.client_name == p.request.client_name
                        && d.app == p.request.app
                        && d.platform == p.request.platform
                        && d.paired_at >= p.shown_ms.saturating_sub(5000)
                })
        });
        let known = self.server.as_ref().map_or(0, |v| v.devices.len());
        if server.devices.len() > known {
            self.connect_open = false;
        }
        if let Some(id) = self.rename.or(self.files_open) {
            if !server.folders.iter().any(|f| f.id == id) {
                self.rename = None;
                self.files_open = None;
            }
        }
        self.server = Some(server);
        self.sync();
    }

    /// Brings the menu bar icon and its panel up to date.
    pub fn sync(&mut self) {
        if let Some(mut background) = self.background.take() {
            background.sync(self);
            self.background = Some(background);
        }
    }

    /// Keeps the folder name being typed, unless it's empty or the same.
    fn save_folder_name(&mut self) {
        let Some(id) = self.rename else { return };
        let name = self.folder_name.text.trim();
        let folders = self.server.as_ref().map_or(&[][..], |v| &v.folders);
        if name.is_empty() || folders.iter().any(|f| f.id == id && f.name == name) {
            self.rename = None;
        } else {
            self.send(Command::Rename(id, name.to_owned()));
        }
    }

    /// Looks for a newer version, unless one is already installing.
    fn check_for_updates(&mut self) {
        if self.update.as_ref().is_some_and(|offer| offer.busy()) {
            return;
        }
        if !self.checking && self.commands.send(Command::Check).is_err() {
            return;
        }
        self.checking = true;
        self.asked = true;
        self.error = None;
        self.message = None;
    }

    /// Checks from a menu, and opens the window where the answer shows.
    pub fn check_from_menu(&mut self) {
        // It may be open behind other apps.
        self.open_window();
        // A code that's waiting stays on screen, and so does the first launch.
        let sharing = self.server().is_some_and(|v| !v.folders.is_empty());
        if sharing && self.failure.is_none() && self.code().is_none() && !self.settings_open {
            self.open_settings();
        }
        self.check_for_updates();
    }

    fn open_settings(&mut self) {
        self.save_folder_name();
        let name = self.server.as_ref().and_then(|v| v.custom_name.clone());
        self.name = TextEdit::new(name.unwrap_or_default());
        self.settings_open = true;
        self.menu = None;
    }

    fn close_settings(&mut self) {
        self.save_name();
        self.settings_open = false;
    }

    fn save_name(&mut self) {
        let Some(v) = &self.server else { return };
        if self.name.text.trim() == v.custom_name.as_deref().unwrap_or_default() {
            return;
        }
        self.send(Command::Name(self.name.text.clone()));
    }

    fn just_copied(&self) -> bool {
        self.copied.is_some_and(|at| at.elapsed().as_secs() < 2)
    }

    /// How the server is doing, in a few words and a colour.
    pub fn status(&self, look: Look) -> (String, Color) {
        let l = current();
        if self.failure.is_some() {
            return (l.not_running().into(), look.danger);
        }
        let Some(v) = &self.server else {
            return (l.starting().into(), look.ink2);
        };
        if v.folders.is_empty() {
            return (l.nothing_shared().into(), look.ink2);
        }
        if v.paused {
            return (l.paused_status().into(), look.ink2);
        }
        if let Some(f) = v.folders.iter().find(|f| f.unavailable.is_some()) {
            let words = if home::drive(f).is_some() {
                l.drive_unplugged(&f.name)
            } else {
                l.folder_unavailable(&f.name)
            };
            return (words, look.warn);
        }
        match v.playing.len() {
            0 => (l.sharing_status().into(), look.ink2),
            n => (l.devices_playing(n), look.live),
        }
    }

    /// Whether the moon is full.
    pub fn is_sharing(&self) -> bool {
        self.failure.is_none()
            && self
                .server
                .as_ref()
                .is_some_and(|v| !v.paused && !v.folders.is_empty())
    }

    pub fn phase(&self) -> Phase {
        if self.failure.is_some() {
            return Phase::Error;
        }
        let Some(v) = &self.server else {
            return Phase::New;
        };
        if v.folders.is_empty() {
            Phase::New
        } else if v.paused {
            Phase::Paused
        } else if v.folders.iter().any(|f| f.unavailable.is_some()) {
            Phase::Warning
        } else if !v.playing.is_empty() {
            Phase::Streaming
        } else {
            Phase::Sharing
        }
    }
}

fn is_name(command: &Command) -> bool {
    matches!(command, Command::Name(_) | Command::Rename(..))
}

fn is_start(command: &Command) -> bool {
    matches!(
        command,
        Command::Start | Command::Pause(false) | Command::Port(_)
    )
}

fn add_folder(tx: &mut Tx) {
    tx.open_folder(
        Default::default(),
        |s: &mut State, result, _| match result {
            Ok(Some(path)) => s.send(Command::Add(vec![path])),
            Ok(None) => {}
            Err(e) => s.error = Some(e.to_string()),
        },
    )
}

/// The "…" beside a folder or device, and the menu it opens under an optional `header`.
fn options(
    s: &State,
    key: String,
    name: &str,
    header: Option<String>,
    items: Vec<(&'static str, &'static str, bool)>,
    look: Look,
    pick: impl Fn(&mut State, &str, &mut Tx) + 'static,
) -> El {
    let trigger = icon_button(
        &key,
        &icons::DOTS,
        16.,
        current().options_for(name),
        look.dim,
        look,
    );
    let pick: Pick = Rc::new(pick);
    if s.native_menus {
        let mut menu = PopupMenu::new();
        if let Some(header) = header {
            menu = menu.item(PopupItem::new("header", header).enabled(false));
        }
        for (id, label, destructive) in &items {
            if *destructive && items.len() > 1 {
                menu = menu.separator();
            }
            menu = menu.item(PopupItem::new(*id, *label).destructive(*destructive));
        }
        return trigger.on_press(move |_: &mut State, tx: &mut Tx| {
            let pick = pick.clone();
            tx.popup_menu(
                menu.clone(),
                key.clone(),
                move |s: &mut State, picked: Option<&str>, tx: &mut Tx| {
                    if let Some(id) = picked {
                        pick(s, id, tx)
                    }
                },
            )
        });
    }
    // Rune has no native popup presenter on Linux.
    trigger.on_press(move |s: &mut State, _: &mut Tx| {
        s.menu = Some(OpenMenu {
            key: key.clone(),
            header: header.clone(),
            items: items
                .iter()
                .map(|(id, label, destructive)| (id.to_string(), label.to_string(), *destructive))
                .collect(),
            pick: pick.clone(),
        })
    })
}

fn open_menu(menu: &OpenMenu, look: Look) -> El {
    let mut list = look.floating(col()).w(220.).px(5.).py(5.).radius(10.);
    if let Some(header) = &menu.header {
        list = list.child(
            detail(header.clone(), look.dim)
                .px(10.)
                .pt(4.)
                .pb(6.)
                .truncate(),
        );
    }
    for (id, label, destructive) in &menu.items {
        let pick = menu.pick.clone();
        let id = id.clone();
        list = list.child(
            row()
                .key(id.clone())
                .role("menuitem")
                .label(label.clone())
                .focusable(true)
                .w_full()
                .h(28.)
                .px(10.)
                .center_y()
                .radius(6.)
                .hover(look.fill)
                .child(
                    text(label.clone())
                        .font(TextStyle::new(13., 400.))
                        .color(if *destructive { look.danger } else { look.ink }),
                )
                .on_press(move |s: &mut State, tx: &mut Tx| {
                    s.menu = None;
                    pick(s, &id, tx)
                }),
        );
    }
    list.anchored(menu.key.clone(), rune::Side::Bottom, rune::Align::End, 4.)
        .raise()
        .modal(true, |s: &mut State| s.menu = None)
}

/// A card over the dimmed window.
fn dialog(card: El, look: Look, cx: &mut Cx<State>, dismiss: fn(&mut State)) -> El {
    row()
        .absolute(0., 0.)
        .size(cx.window_width(), cx.window_height())
        .fill(look.veil)
        .center()
        .raise()
        .child(
            look.floating(col())
                .w(380.)
                .max_h((cx.window_height() - 48.).max(120.))
                .px(20.)
                .pt(18.)
                .pb(16.)
                .child(card.shrink().min_h(0.))
                .modal(true, dismiss),
        )
}

/// What just happened, or a new version, on a small raised card under the folders or settings.
fn notice(s: &State) -> Option<El> {
    let l = current();
    // It reads the same by day and by night.
    let look = Look::new(true);
    let words = |words: String| {
        text(words)
            .font(TextStyle::new(13., 450.).lh(17.))
            .color(look.ink)
            .grow(1.)
            .shrink()
            .min_w(0.)
            .wrap_anywhere()
            .selectable(true)
    };
    let action = |key: &str, label: &str, act: fn(&mut State, &mut Tx)| {
        row()
            .key(key.to_owned())
            .role("button")
            .label(label.to_owned())
            .focusable(true)
            .h(28.)
            .px(9.)
            .center()
            .radius(6.)
            .hover(look.fill)
            .press(look.edge)
            .on_press(act)
            .child(
                text(label.to_owned())
                    .font(TextStyle::new(12.5, 620.).lh(17.))
                    .color(look.accent),
            )
    };
    let card = |inside: El| {
        inside
            .key("notice")
            .role("status")
            .min_h(44.)
            .mx(12.)
            .mt(4.)
            .mb(12.)
            .py(8.)
            .pl(14.)
            .pr(8.)
            .radius(10.)
            .fill(Color::srgb(0x2a3358))
            .border(1., Color::srgb(0xffffff).alpha(0.10))
            .shadow(6., 18., Color::srgb(0x050716).alpha(0.35))
    };
    if let Some(e) = s.error.as_ref().or(s.message.as_ref()) {
        return Some(card(
            row()
                .center_y()
                .gap(8.)
                .child(words(e.clone()))
                .child(action("dismiss-error", l.dismiss(), |s, _| {
                    s.error = None;
                    s.message = None
                })),
        ));
    }
    if let Some(folder) = &s.removed {
        return Some(card(
            row()
                .center_y()
                .gap(8.)
                .child(words(l.stopped_sharing(folder.name())))
                .child(action("undo", l.undo(), |s, _| {
                    if let Some(folder) = s.removed.clone() {
                        s.send(Command::Restore(folder))
                    }
                })),
        ));
    }
    let offer = s.update.as_ref()?;
    let mut top = row()
        .w_full()
        .min_h(28.)
        .center_y()
        .gap(8.)
        .child(words(l.update_ready(&offer.version)));
    let mut actions = row().w_full().min_h(28.).center_y().gap(8.);
    if !offer.busy() {
        top = top.child(action("dismiss-update", l.dismiss(), |s, _| {
            s.update = None
        }));
        actions = actions.child(
            action("release", l.releases(), |s, tx| {
                if let Err(e) = tx.open_url(crate::updates::RELEASES) {
                    s.error = Some(e.to_string())
                }
            })
            .ml(-9.),
        );
    }
    #[cfg(feature = "self-update")]
    {
        use crate::updates::Phase;
        let install = |s: &mut State, _: &mut Tx| {
            let Some(offer) = &mut s.update else { return };
            if !s.checking
                && offer.phase == Phase::Ready
                && s.commands
                    .send(Command::Install(offer.version.clone()))
                    .is_ok()
            {
                offer.phase = Phase::Installing;
            }
        };
        actions = match offer.phase {
            Phase::Manual => actions,
            Phase::Ready => actions.child(spacer()).child(
                button("install", l.install_update(), Kind::Primary, look, install)
                    .disabled(s.checking),
            ),
            Phase::Installing => actions.child(detail(l.installing(), look.ink2)),
            Phase::Installed => {
                let playing = s.server.as_ref().is_some_and(|v| v.streams > 0);
                let label = if playing {
                    l.wait_for_idle()
                } else {
                    l.restart()
                };
                actions.child(spacer()).child(
                    button("restart", label, Kind::Primary, look, |s, _| {
                        let _ = s.commands.send(Command::Restart);
                    })
                    .disabled(playing),
                )
            }
        };
    }
    Some(card(col().child(top).child(actions)))
}

fn note(words: &str, look: Look) -> El {
    foot().child(detail(words, look.dim).shrink().wrap())
}

/// The middle of the window: folders, settings, or what went wrong.
fn main_section(label: &str) -> El {
    col()
        .role("region")
        .label(label.to_owned())
        .grow(1.)
        .shrink()
        .min_w(0.)
        .min_h(0.)
}

/// The right of the window: devices and codes, or help.
fn side_section(label: &str, look: Look) -> El {
    col()
        .role("region")
        .label(label.to_owned())
        .w(SIDE)
        .min_h(0.)
        .fill(look.side)
}

/// Scrollable region between a section's head and foot.
fn middle(key: &str, content: El) -> El {
    content
        .key(key.to_owned())
        .w_full()
        .shrink()
        .min_h(0.)
        .frame_motion(rune::Anim::INSTANT)
        .scroll(ScrollSpec::default())
}

/// The folders and devices on one sheet, floating over the sky with the moon behind its edge.
fn sheet(phase: Phase, main: El, side: El, look: Look) -> El {
    let shadow = if look.dark {
        rune::Shadow {
            x: -18.,
            blur: 50.,
            color: Color::srgb(0x050716).alpha(0.42),
            ..Default::default()
        }
    } else {
        rune::Shadow {
            x: -14.,
            blur: 44.,
            color: Color::srgb(0x28468c).alpha(0.20),
            ..Default::default()
        }
    };
    row()
        .grow(1.)
        .shrink()
        .min_w(0.)
        .min_h(0.)
        .items_stretch()
        .mt(GAP)
        .mr(GAP)
        .mb(GAP)
        .radius(10.)
        .box_shadow(shadow)
        .box_shadow(rune::Shadow {
            spread: 1.,
            color: look.line,
            ..Default::default()
        })
        .child(
            row()
                .key("sheet")
                .grow(1.)
                .shrink()
                .min_w(0.)
                .min_h(0.)
                .items_stretch()
                .clip_rounded(10.)
                .fill(look.main)
                .child(spill(phase, look))
                .child(main)
                .child(side)
                .child(rim_light(phase, look)),
        )
}

/// Over the folders while something is dragged across the window.
fn landing_place(look: Look, l: Locale) -> El {
    col()
        .key("landing")
        .absolute(0., 0.)
        .w_full()
        .h_full()
        .px(GAP)
        .py(GAP)
        .raise()
        .child(
            col()
                .w_full()
                .grow(1.)
                .center()
                .radius(9.)
                .fill(look.main)
                .border(2., look.accent)
                .child(landing(look).mb(14.))
                .child(
                    text(l.drop_here())
                        .font(TextStyle::new(17., 640.).tracking(-0.2).lh(24.))
                        .color(look.ink),
                )
                .child(
                    text(l.files_stay())
                        .font(TextStyle::new(13., 400.).lh(18.))
                        .color(look.dim),
                ),
        )
}

/// Everything shared, counted.
fn library_summary(v: &Snapshot, l: Locale) -> String {
    let songs: usize = v
        .folders
        .iter()
        .filter(|f| f.available)
        .map(|f| f.songs)
        .sum();
    let videos: usize = v
        .folders
        .iter()
        .filter(|f| f.available)
        .map(|f| f.videos)
        .sum();
    match (songs, videos) {
        (0, 0) => l.files(
            v.folders
                .iter()
                .filter(|f| f.available)
                .map(|f| f.files)
                .sum(),
        ),
        (s, 0) => l.songs(s),
        (0, v) => l.videos(v),
        (s, v) => l.both(l.songs(s), l.videos(v)),
    }
}

/// The left of the window: the moon, the server under it, and what to do with it.
fn server(s: &State, size: f32, look: Look, cx: &mut Cx<State>, l: Locale) -> El {
    let (status, color) = s.status(look);
    let playing = s.phase() == Phase::Streaming;
    let mut status = row().w_full().items_start().gap(7.).child(
        text(status)
            .key("status")
            .role("status")
            .font(figures(TextStyle::new(13., 500.).lh(18.)))
            .color(color)
            .shrink()
            .wrap(),
    );
    if playing {
        status = status.child(
            row()
                .pt(2.5)
                .child(meter(look.live, cx.is_reduced_motion())),
        );
    }
    let name = s.title();
    let font = if long(name, 22) {
        display(22., 26.)
    } else {
        display(28., 33.)
    };
    let mut identity = col()
        .w_full()
        .gap(4.)
        .child(
            text(name.to_owned())
                .key("title")
                .role("heading")
                .font(font)
                .color(look.ink)
                .max_lines(2)
                .help_when_truncated(name.to_owned()),
        )
        .child(status);
    let address = s
        .server
        .as_ref()
        .filter(|v| !v.folders.is_empty() && !v.paused && s.failure.is_none())
        .and_then(home::address);
    if let Some(address) = address {
        identity = identity.child(copy_address(s, address, look, l));
    }

    let action =
        |key, glyph: Option<&'static rune::Icon>, label, kind, act: fn(&mut State, &mut Tx)| {
            big_button(key, glyph.map(|glyph| (glyph, 12.)), label, kind, look, act)
                .grow(1.)
                .disabled(s.busy())
        };
    let main = if s.failure.is_some() {
        let starting = s.pending.iter().any(is_start);
        let label = if starting { l.starting() } else { l.retry() };
        Some(action("retry", None, label, Kind::Primary, |s, _| {
            s.send(if s.server.is_some() {
                Command::Pause(false)
            } else {
                Command::Start
            })
        }))
    } else {
        s.server
            .as_ref()
            .filter(|v| !v.folders.is_empty())
            .map(|v| {
                if !v.paused {
                    action(
                        "pause",
                        Some(&icons::PAUSE),
                        l.pause_sharing(),
                        Kind::Glass,
                        |s, _| s.send(Command::Pause(true)),
                    )
                } else {
                    let label = if s.pending.contains(&Command::Pause(false)) {
                        l.starting()
                    } else {
                        l.resume_sharing()
                    };
                    action("pause", Some(&icons::PLAY), label, Kind::Primary, |s, _| {
                        s.send(Command::Pause(false))
                    })
                }
            })
    };
    let mut controls = row().w_full().mt(20.).gap(8.);
    let alone = main.is_none();
    if let Some(main) = main {
        controls = controls.child(main);
    }
    if s.server.is_some() {
        let label = if alone { l.settings() } else { "" };
        let glyph = Some((&icons::SETTINGS, 17.));
        let mut settings = big_button("settings", glyph, label, Kind::Glass, look, |s, _| {
            if s.settings_open {
                s.close_settings()
            } else {
                s.open_settings()
            }
        })
        .label(l.settings());
        settings = if alone {
            settings.grow(1.)
        } else {
            settings.w(38.).px(0.).help(l.settings())
        };
        controls = controls.child(settings);
    }

    let [left, top] = moon_at(size);
    let mut column = col();
    if look.dark {
        let centre = [left + size / 2., top + size / 2.];
        column = column.child(stars([LEFT, 300.], centre, size));
    }
    column
        .key("server")
        .role("region")
        .label(s.title().to_owned())
        .w(LEFT)
        .min_h(0.)
        .pl(24.)
        .pr(20.)
        .pt(HEAD)
        .pb(20.)
        .window_drag()
        .child(
            s.moon
                .view(s.phase(), size, look, cx.is_reduced_motion())
                .absolute(left, top),
        )
        .child(spacer())
        .child(identity)
        .child(controls)
}

/// Where a moon `size` points wide goes: a smaller one keeps to the right of the window's buttons.
fn moon_at(size: f32) -> [f32; 2] {
    [MOON_AT.0 + (MOON - size) * 0.8, MOON_AT.1]
}

/// The server's address, which copies itself.
fn copy_address(s: &State, address: String, look: Look, l: Locale) -> El {
    let copied = s.just_copied();
    let (words, glyph, color) = if copied {
        (l.copied().to_owned(), &icons::CHECK, look.live)
    } else {
        (address.clone(), &icons::COPY, look.ink2)
    };
    row().child(
        row()
            .key("server-address")
            .role("button")
            .label(l.copy())
            .focusable(true)
            .h(22.)
            .px(6.)
            .ml(-6.)
            .gap(6.)
            .center_y()
            .radius(6.)
            .hover(look.fill)
            .press(look.edge)
            .on_press(move |s: &mut State, tx: &mut Tx| {
                tx.copy(address.clone());
                s.copied = Some(Instant::now());
            })
            .child(
                text(words)
                    .font(figures(TextStyle::new(12.5, 450.).lh(16.)))
                    .color(color)
                    .shrink()
                    .truncate(),
            )
            .child(icon(glyph, 13.).color(color)),
    )
}

/// Keeps a hint's last word from standing alone. Call before anything is drawn.
pub fn set_up_text() {
    rune::text::set_pretty_wrap(true);
}

/// Runs at the start of each frame, and again after any change to the state.
pub fn poll(s: &mut State, now: f64, tx: &mut Tx) -> bool {
    if s.moon.step(s.phase(), now) {
        tx.wake_after(Duration::ZERO);
    }
    // The moon redraws by itself; the view hasn't changed.
    false
}

pub fn view(s: &State, cx: &mut Cx<State>) -> El {
    themed_view(s, cx, cx.system_dark())
}

fn themed_view(s: &State, cx: &mut Cx<State>, dark: bool) -> El {
    let look = Look::new(dark);
    let l = current();
    cx.focus_ring(2., 2., look.accent);
    let fills = cx.is_full_screen() || cx.is_maximized();
    let (main, side) = if let Some(failure) = s.failure.as_ref().filter(|_| !s.settings_open) {
        pages::failed(s, failure, look, l)
    } else if let Some(v) = &s.server {
        if s.settings_open {
            pages::settings(s, v, look, l)
        } else if v.folders.is_empty() {
            pages::first_launch(s, v, look, l)
        } else {
            home::home(s, v, look, cx, l)
        }
    } else {
        (main_section(TITLE), side_section("", look))
    };
    let main = if s.dropping {
        main.child(landing_place(look, l))
    } else {
        main
    };
    // A short display leaves less sky.
    let size = if s.height_limit < HEIGHT {
        MOON * 0.6
    } else {
        MOON
    };
    let [left, top] = moon_at(size);
    let centre = [left + size / 2., top + size / 2.];
    let inset = cx.full_screen_top_inset();
    let mut body = row()
        .key("body")
        .w_full()
        .items_stretch()
        .min_h(HEIGHT)
        .shrink()
        .child(server(s, size, look, cx, l))
        .child(sheet(s.phase(), main, side, look));
    let mut root = col()
        .key("root")
        .w_full()
        .child(sky(
            s.phase(),
            [
                centre[0] / cx.window_width().max(1.),
                (centre[1] + inset) / cx.window_height().max(1.),
            ],
            420.,
            look,
        ))
        .pt(inset);
    if fills {
        body = body.grow(1.).min_h(0.);
        root = root.h(cx.window_height());
    } else {
        let limit = s.height_limit.min(TALLEST);
        body = body.max_h(limit).min_h(HEIGHT.min(limit));
        root = root.max_h(limit);
    }
    root = root.child(body);
    if s.server.is_some() {
        root = root
            .on_drop_files(|s: &mut State, paths, _| {
                s.dropping = false;
                s.send(Command::Add(paths.to_vec()))
            })
            .accepts_files(|path| path.is_dir())
            .on_drop_hover(|s: &mut State, over, _| s.dropping = over);
    }
    if let Some(menu) = &s.menu {
        root = root.child(open_menu(menu, look));
    }
    if !s.settings_open {
        if let Some(overlay) = home::dialogs(s, look, cx, l) {
            root = root.child(overlay);
        }
    }
    root
}
