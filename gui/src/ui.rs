//! The window: a 3-bay MiniMoon Nocturne Broadcast Deck.
mod home;
mod look;
mod pages;
#[cfg(test)]
pub mod tests;

pub use look::*;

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
    path::PathBuf,
    rc::Rc,
    time::{Instant, SystemTime, UNIX_EPOCH},
};
use tokio::sync::mpsc::UnboundedSender;
use uuid::Uuid;

pub const WIDTH: f32 = 890.;
/// Low-slung horizontal deck height (titlebar + 3-bay body).
pub const HEIGHT: f32 = HEADER + BODY;
const HEADER: f32 = 38.;
const BODY: f32 = 378.;
const LEFT: f32 = 236.;
const SIDE: f32 = 286.;
/// Beyond this the lists scroll.
const TALLEST: f32 = 600.;
pub const CHROME: rune::Chrome = rune::Chrome {
    full_size_content: true,
    traffic_lights: Some((14., (HEADER - rune::Chrome::TRAFFIC_LIGHT) / 2.)),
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
    pending: Option<Command>,
    native_menus: bool,
    menu: Option<OpenMenu>,
    settings_open: bool,
    connect_open: bool,
    /// The device about to be disconnected.
    disconnecting: Option<String>,
    /// The folder whose unreadable files are listed.
    files_open: Option<Uuid>,
    name: TextEdit,
    /// The name was edited while another command was running.
    name_waiting: bool,
    rename: Option<Uuid>,
    folder_name: TextEdit,
    pairings: Vec<Pairing>,
    /// The folder that just stopped being shared.
    removed: Option<RemovedFolder>,
    copied: Option<Instant>,
    dropping: bool,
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
            pending: None,
            native_menus: rune::popup_menu_supported(),
            menu: None,
            settings_open: false,
            connect_open: false,
            disconnecting: None,
            files_open: None,
            name: TextEdit::new(""),
            name_waiting: false,
            rename: None,
            folder_name: TextEdit::new(""),
            pairings: vec![],
            removed: None,
            copied: None,
            dropping: false,
        }
    }

    pub fn send(&mut self, command: Command) {
        if self.pending.is_some() {
            return;
        }
        self.error = None;
        self.message = None;
        self.removed = None;
        if let Err(e) = self.commands.send(command.clone()) {
            self.error = Some(e.to_string())
        } else {
            self.pending = Some(command)
        }
    }

    pub fn finish(&mut self, result: Outcome) {
        let pending = self.pending.take();
        let starting = matches!(
            pending,
            Some(Command::Start | Command::Pause(false) | Command::Port(_))
        );
        // An error shows in the window, where a dialog would cover it.
        match &pending {
            Some(Command::Rename(..)) => self.rename = None,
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
        if std::mem::take(&mut self.name_waiting) {
            self.save_name()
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
            self.height_limit = (height as f32 / display.scale as f32 - 64.).max(HEADER + 140.);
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
        self.pending.is_some()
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

    fn open_settings(&mut self) {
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
        if self.pending.is_some() {
            self.name_waiting = true;
        } else {
            self.send(Command::Name(self.name.text.clone()));
        }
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
            return (l.starting().into(), look.resting);
        };
        if v.folders.is_empty() {
            return (l.nothing_shared().into(), look.resting);
        }
        if v.paused {
            return (l.paused_status().into(), look.resting);
        }
        if let Some(f) = v.folders.iter().find(|f| f.unavailable.is_some()) {
            let words = if home::drive(f).is_some() {
                l.drive_unplugged(&f.name)
            } else {
                l.folder_unavailable(&f.name)
            };
            return (words, look.warn);
        }
        let words = match v.playing.len() {
            0 => l.sharing_status().into(),
            n => l.devices_playing(n),
        };
        (words, look.sharing)
    }

    /// Whether the moon is full.
    pub fn is_sharing(&self) -> bool {
        self.failure.is_none()
            && self
                .server
                .as_ref()
                .is_some_and(|v| !v.paused && !v.folders.is_empty())
    }

    fn phase(&self) -> Phase {
        if self.failure.is_some() {
            return Phase::Error;
        }
        let Some(v) = &self.server else {
            return Phase::Paused;
        };
        if v.paused || v.folders.is_empty() {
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

/// The "…" beside a folder or device.
fn options(
    s: &State,
    key: String,
    name: &str,
    items: Vec<(&'static str, &'static str, bool)>,
    look: Look,
    pick: impl Fn(&mut State, &str, &mut Tx) + 'static,
) -> El {
    let trigger = row()
        .key(key.clone())
        .role("button")
        .label(current().options_for(name))
        .focusable(true)
        .size(26., 28.)
        .mr(-4.)
        .center()
        .radius(6.)
        .hover(look.tint)
        .press(look.line)
        .child(icon(&icons::DOTS, 16.).color(look.ink2));
    let pick: Pick = Rc::new(pick);
    if s.native_menus {
        let mut menu = PopupMenu::new();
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
            items: items
                .iter()
                .map(|(id, label, destructive)| (id.to_string(), label.to_string(), *destructive))
                .collect(),
            pick: pick.clone(),
        })
    })
}

fn open_menu(menu: &OpenMenu, look: Look) -> El {
    let mut list = look.floating(col()).w(200.).px(5.).py(5.);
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
                .hover(look.tint)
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

/// The last row of the center bay: what just happened, or else a quiet note.
fn notice(s: &State, look: Look, otherwise: El) -> El {
    let l = current();
    let words = |words: String| {
        detail(words, look.ink)
            .grow(1.)
            .shrink()
            .min_w(0.)
            .wrap_anywhere()
            .selectable(true)
    };
    let foot = foot(look).key("notice");
    if let Some(e) = s.error.as_ref().or(s.message.as_ref()) {
        return foot.role("status").child(words(e.clone())).child(button(
            "dismiss-error",
            l.dismiss(),
            Kind::Raised,
            look,
            |s, _| {
                s.error = None;
                s.message = None
            },
        ));
    }
    if let Some(folder) = &s.removed {
        return foot
            .role("status")
            .child(words(l.stopped_sharing(folder.name())))
            .child(button("undo", l.undo(), Kind::Raised, look, |s, _| {
                if let Some(folder) = s.removed.clone() {
                    s.send(Command::Restore(folder))
                }
            }));
    }
    let Some(offer) = &s.update else {
        return otherwise.key("notice");
    };
    let mut foot = foot
        .fill(look.gold.alpha(if look.dark { 0.10 } else { 0.18 }))
        .child(words(l.update_ready(&offer.version)));
    #[cfg(feature = "self-update")]
    {
        use crate::updates::Phase;
        foot = match offer.phase {
            Phase::Manual => foot,
            Phase::Ready => foot.child(
                button(
                    "install",
                    l.install_update(),
                    Kind::Primary,
                    look,
                    |s, _| {
                        if let Some(offer) = &mut s.update {
                            if !s.checking
                                && offer.phase == Phase::Ready
                                && s.commands
                                    .send(Command::Install(offer.version.clone()))
                                    .is_ok()
                            {
                                offer.phase = Phase::Installing;
                            }
                        }
                    },
                )
                .disabled(s.checking),
            ),
            Phase::Installing => foot.child(detail(l.installing(), look.ink2)),
            Phase::Installed => {
                let playing = s.server.as_ref().is_some_and(|v| v.streams > 0);
                foot.child(
                    button(
                        "restart",
                        if playing {
                            l.wait_for_idle()
                        } else {
                            l.restart()
                        },
                        Kind::Primary,
                        look,
                        |s, _| {
                            let _ = s.commands.send(Command::Restart);
                        },
                    )
                    .disabled(playing),
                )
            }
        };
    }
    if !offer.busy() {
        foot = foot
            .child(button(
                "release",
                l.releases(),
                Kind::Raised,
                look,
                |s, tx| {
                    if let Err(e) = tx.open_url(crate::updates::RELEASES) {
                        s.error = Some(e.to_string())
                    }
                },
            ))
            .child(button(
                "dismiss-update",
                l.dismiss(),
                Kind::Quiet,
                look,
                |s, _| s.update = None,
            ));
    }
    foot
}

fn note(words: &str, look: Look) -> El {
    foot(look).child(detail(words, look.dim).shrink().wrap())
}

/// The recessed center bay.
fn main_section(label: &str, look: Look) -> El {
    col()
        .role("region")
        .label(label.to_owned())
        .grow(1.)
        .shrink()
        .min_w(0.)
        .min_h(0.)
        .fill(look.main)
}

/// The right-hand bay (Devices, Pairing, Connect, Troubleshooting).
fn side_section(label: &str, look: Look) -> El {
    col()
        .role("region")
        .label(label.to_owned())
        .w(SIDE)
        .min_h(0.)
        .fill(look.side)
        .border_sides([0., 0., 0., 1.], look.line)
}

/// Scrollable region between a bay's header and footer.
fn middle(key: &str, content: El) -> El {
    content
        .key(key.to_owned())
        .w_full()
        .shrink()
        .min_h(0.)
        .frame_motion(rune::Anim::INSTANT)
        .scroll(ScrollSpec::default())
}

/// Slim 38px machined titlebar & drag region.
fn header(cx: &mut Cx<State>, look: Look) -> El {
    let lights = cx.titlebar_inset() > 0.;
    look.bar(row())
        .key("header")
        .w_full()
        .h(HEADER)
        .center_y()
        .pl(if lights { 86. } else { 16. })
        .pr(16.)
        .gap(10.)
        .window_drag()
        .child(
            text(TITLE.to_uppercase())
                .key("brand")
                .font(figures(TextStyle::new(11., 650.).tracking(1.2).lh(14.)))
                .color(look.ink2)
                .truncate(),
        )
        .child(spacer())
        .child(
            text(env!("CARGO_PKG_VERSION"))
                .font(figures(TextStyle::new(11.5, 500.).lh(14.)))
                .color(look.dim),
        )
}

/// Compact library summary for the Left Broadcast Bay.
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
        (s, v) => format!("{} · {}", l.songs(s), l.videos(v)),
    }
}

/// The Left Broadcast Bay: lunar status, VU meter, server identity, IP, and primary controls.
fn left_bay(s: &State, look: Look, cx: &mut Cx<State>, l: Locale) -> El {
    let (status, led) = s.status(look);
    let phase = s.phase();
    let title = s.title().to_owned();
    let playing = s.failure.is_none()
        && s.server
            .as_ref()
            .is_some_and(|v| !v.paused && !v.playing.is_empty());

    // Top row: lunar phase mark + status + hardware VU bars.
    let status_row = row()
        .w_full()
        .items_start()
        .gap(8.)
        .child(moon_phase(phase, look))
        .child(
            text(status.clone())
                .key("status")
                .role("status")
                .font(figures(TextStyle::new(11.5, 650.).lh(15.)))
                .color(led)
                .mt(1.5)
                .grow(1.)
                .shrink()
                .wrap(),
        )
        .child(row().pt(3.).child(if playing {
            meter(look.sharing, cx.is_reduced_motion())
        } else {
            meter(look.line, true)
        }));

    // Server title + click-to-copy address + library tally.
    let mut identity = col().w_full().gap(6.).child(
        text(title.clone())
            .key("title")
            .role("heading")
            .font(display(20., 25.))
            .color(look.ink)
            .wrap(),
    );

    if let Some(v) = &s.server {
        if let Some(addr) =
            home::address(v).filter(|_| !v.folders.is_empty() && !v.paused && s.failure.is_none())
        {
            let copied = s.just_copied();
            let copy_val = addr.clone();
            identity = identity.child(
                row()
                    .key("deck-address")
                    .role("button")
                    .label(l.copy())
                    .focusable(true)
                    .h(24.)
                    .px(6.)
                    .mx(-6.)
                    .gap(6.)
                    .center_y()
                    .radius(6.)
                    .hover(look.tint)
                    .press(look.line)
                    .on_press(move |s: &mut State, tx: &mut Tx| {
                        tx.copy(copy_val.clone());
                        s.copied = Some(Instant::now());
                    })
                    .child(
                        text(if copied {
                            l.copied().into()
                        } else {
                            addr.clone()
                        })
                        .font(figures(TextStyle::new(12.5, 500.).lh(16.)))
                        .color(if copied { look.sharing } else { look.ink2 })
                        .shrink()
                        .truncate(),
                    )
                    .child(
                        icon(if copied { &icons::CHECK } else { &icons::COPY }, 13.)
                            .color(if copied { look.sharing } else { look.dim }),
                    ),
            );
        }
        if !v.folders.is_empty() {
            identity = identity.child(detail(library_summary(v, l), look.dim).truncate());
        }
    }

    // Bottom controls anchored cleanly above a hairline.
    let mut controls = col()
        .w_full()
        .pt(12.)
        .gap(8.)
        .border_sides([1., 0., 0., 0.], look.line);
    let action = |key: &str, label: &str, kind, act: fn(&mut State, &mut Tx)| {
        button(key, label, kind, look, act)
            .w_full()
            .h(32.)
            .px(12.)
            .disabled(s.pending.is_some())
    };
    let mut has_controls = false;
    if s.settings_open {
        controls = controls.child(
            button("done", l.done(), Kind::Primary, look, |s, _| {
                s.close_settings()
            })
            .w_full()
            .h(32.),
        );
        has_controls = true;
    } else if s.failure.is_some() {
        let busy = matches!(
            s.pending,
            Some(Command::Start | Command::Pause(false) | Command::Port(_))
        );
        controls = controls.child(action(
            "retry",
            if busy { l.starting() } else { l.retry() },
            Kind::Primary,
            |s, _| {
                s.send(if s.server.is_some() {
                    Command::Pause(false)
                } else {
                    Command::Start
                })
            },
        ));
        has_controls = true;
    } else if let Some(v) = s.server.as_ref().filter(|v| !v.folders.is_empty()) {
        controls = controls.child(if v.paused {
            let label = if s.pending == Some(Command::Pause(false)) {
                l.starting()
            } else {
                l.resume_sharing()
            };
            action("pause", label, Kind::Primary, |s, _| {
                s.send(Command::Pause(false))
            })
        } else {
            action("pause", l.pause_sharing(), Kind::Solid, |s, _| {
                s.send(Command::Pause(true))
            })
        });
        has_controls = true;
    }

    if s.server.is_some() && !s.settings_open {
        controls = controls.child(
            row()
                .key("settings")
                .role("button")
                .label(l.settings())
                .help(l.settings())
                .focusable(true)
                .w_full()
                .h(30.)
                .px(10.)
                .gap(7.)
                .center()
                .radius(7.)
                .fill(look.button_fill)
                .border(1., look.button_edge)
                .hover_brightness(1.07)
                .press_brightness(0.93)
                .on_press(|s: &mut State, _: &mut Tx| s.open_settings())
                .child(icon(&icons::SETTINGS, 15.).color(look.ink2))
                .child(
                    text(l.settings())
                        .font(TextStyle::new(12.5, 550.).lh(16.))
                        .color(look.ink),
                ),
        );
        has_controls = true;
    }

    let mut bay = col()
        .key("deck-left")
        .role("region")
        .label(s.title().to_owned())
        .w(LEFT)
        .min_h(0.)
        .px(18.)
        .pt(16.)
        .pb(14.)
        .gap(14.)
        .fill(look.side)
        .border_sides([0., 1., 0., 0.], look.line)
        .child(status_row)
        .child(identity)
        .child(spacer());
    if has_controls {
        bay = bay.child(controls);
    }
    bay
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
        (main_section(TITLE, look), side_section("", look))
    };
    let mut body = row()
        .key("body")
        .w_full()
        .items_stretch()
        .min_h(BODY)
        .shrink()
        .child(left_bay(s, look, cx, l))
        .child(main)
        .child(side);
    let mut root = col()
        .key("root")
        .w_full()
        .fill(look.side)
        .pt(cx.full_screen_top_inset());
    if fills {
        body = body.grow(1.).min_h(0.);
        root = root.h(cx.window_height());
    } else {
        let limit = s.height_limit.min(TALLEST);
        body = body.max_h(limit - HEADER).min_h(BODY.min(limit - HEADER));
        root = root.max_h(limit);
    }
    root = root.child(header(cx, look)).child(body);
    if s.server.is_some() {
        root = root
            .on_drop_files(|s: &mut State, paths, _| {
                s.dropping = false;
                s.send(Command::Add(paths.to_vec()))
            })
            .accepts_files(|path| path.is_dir())
            .on_drop_hover(|s: &mut State, over, _| s.dropping = over);
    }
    if s.dropping {
        root = root.child(
            el().absolute(8., HEADER + 8.)
                .size(cx.window_width() - 16., cx.window_height() - HEADER - 16.)
                .radius(10.)
                .fill(look.accent.alpha(0.12))
                .border(2., look.accent)
                .raise(),
        );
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
