mod artwork;
use crate::{display_path, i18n::current, icons, Command, Snapshot, TITLE};
use minimoon_media_server::{
    http::pairing::PairingRequest,
    library::{IndexActivity, SharedFolderStatus, NOT_INDEXED_YET},
    settings::default_server_name,
    volume::Unavailable,
};
use rune::{
    col, el, icon, row, text, text_input,
    tok::{self, type_, Theme},
    Color, Cx, El, ScrollSpec, TextEdit, TextStyle, Tx,
};
use rune::{PopupItem, PopupMenu};
use std::{
    path::PathBuf,
    time::{Instant, SystemTime, UNIX_EPOCH},
};
use tokio::sync::mpsc::UnboundedSender;
use uuid::Uuid;

const DRAG_HEIGHT: f32 = 32.;
pub const CHROME: rune::Chrome = rune::Chrome {
    full_size_content: true,
    traffic_lights: Some((14., (DRAG_HEIGHT - rune::Chrome::TRAFFIC_LIGHT) / 2.)),
    drag_regions: true,
};

struct Pairing {
    request: PairingRequest,
    expires: Instant,
    shown_ms: u64,
}

pub struct State {
    commands: UnboundedSender<Command>,
    data_dir: PathBuf,
    server: Option<Snapshot>,
    failure: Option<anyhow::Error>,
    details_open: bool,
    pub error: Option<String>,
    pub window: Option<rune::WindowHandle>,
    height_limit: f32,
    pub update: Option<crate::updates::Offer>,
    pub checking: bool,
    pub message: Option<String>,
    pending: Option<Command>,
    confirm: Option<Command>,
    native_menus: bool,
    expanded_menu: Option<String>,
    editing_name: bool,
    name: TextEdit,
    rename: Option<Uuid>,
    folder_name: TextEdit,
    pairings: Vec<Pairing>,
    errors_open: Option<Uuid>,
    copied: Option<Instant>,
}

impl State {
    pub fn new(data_dir: PathBuf, commands: UnboundedSender<Command>) -> Self {
        Self {
            data_dir,
            commands,
            server: None,
            failure: None,
            details_open: false,
            error: None,
            window: None,
            height_limit: 740.,
            update: None,
            checking: !cfg!(debug_assertions),
            message: None,
            pending: None,
            confirm: None,
            native_menus: rune::popup_menu_supported(),
            expanded_menu: None,
            editing_name: false,
            name: TextEdit::new(""),
            rename: None,
            folder_name: TextEdit::new(""),
            pairings: vec![],
            errors_open: None,
            copied: None,
        }
    }

    pub fn send(&mut self, command: Command) {
        if self.pending.is_some() {
            return;
        }
        self.error = None;
        if let Err(e) = self.commands.send(command.clone()) {
            self.error = Some(e.to_string())
        } else {
            self.pending = Some(command)
        }
    }
    pub fn finish(&mut self, result: anyhow::Result<()>) {
        let pending = self.pending.take();
        if matches!(pending, Some(Command::Start | Command::Pause(false))) {
            self.failure = result.err();
            self.details_open = false;
            return;
        }
        if let Err(e) = result {
            self.error = Some(format!("{e:#}"));
            return;
        }
        self.confirm = None;
        if matches!(pending, Some(Command::Rename(..) | Command::Remove(_))) {
            self.rename = None
        }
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
    }

    // Recheck on each status update so moving to another display also updates the cap.
    pub fn update_height_limit(&mut self) {
        if let Some(display) = self.window.as_ref().and_then(|w| w.display()) {
            let (_, (_, height)) = display.work_area();
            // Work area excludes the menu bar and Dock. Leave room for the native frame.
            self.height_limit = (height as f32 / display.scale as f32 - 64.).max(140.);
        }
    }

    pub fn server_name(&self) -> Option<&str> {
        self.server.as_ref().map(|v| v.name.as_str())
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
        // A poll or an earlier save must not replace edits made since submission.
        let saved = match &self.pending {
            Some(Command::Name(submitted)) => {
                self.name.text == *submitted
                    && submitted.trim() == server.custom_name.as_deref().unwrap_or_default()
            }
            _ => false,
        };
        if self.server.is_none() || saved {
            self.editing_name = false;
            self.name = TextEdit::new(server.custom_name.clone().unwrap_or_default());
        }
        self.server = Some(server);
    }
}

fn button(
    key: &str,
    label: &str,
    color: Color,
    action: impl Fn(&mut State, &mut Tx) + 'static,
) -> El {
    let mut control = row()
        .gap(6.)
        .key(key.to_owned())
        .role("button")
        .label(label.to_owned())
        .focusable(true)
        .h(29.)
        .px(10.)
        .center()
        .radius(7.)
        .fill(color.alpha(0.09))
        .hover(color.alpha(0.17))
        .press(color.alpha(0.25))
        .on_press(action);
    if matches!(key, "rescan-all" | "updates" | "add" | "edit-name") {
        control = control
            .fill(color.alpha(0.))
            .hover(color.alpha(0.08))
            .px(4.);
    }
    let glyph = match key {
        "add" => Some(&icons::PLUS),
        "pause" => Some(if label == current().pause_sharing() {
            &icons::PAUSE
        } else {
            &icons::PLAY
        }),
        "rescan-all" => Some(&icons::REFRESH),
        _ => None,
    };
    if let Some(glyph) = glyph {
        control = control.child(icon(glyph, 17.).color(color));
    }
    let mut control = control.child(
        text(label.to_owned())
            .shrink()
            .truncate_fade()
            .font(TextStyle::new(
                if matches!(key, "add" | "pause" | "edit-name") {
                    14.5
                } else {
                    13.5
                },
                if matches!(key, "add" | "edit-name") {
                    550.
                } else {
                    400.
                },
            ))
            .color(color),
    );
    if key == "edit-name" {
        control = control.child(icon(&icons::EDIT, 17.).color(color))
    }
    control
}

fn section() -> El {
    col().w_full().px(30.).py(16.).gap(12.)
}
fn divider(t: Theme) -> El {
    row()
        .w_full()
        .px(28.)
        .child(el().w_full().h(1.).fill(t.card_border))
}
fn actions(
    s: &State,
    key: String,
    label: String,
    color: Color,
    menu: PopupMenu,
    pick: impl Fn(&mut State, Option<&str>, &mut Tx) + 'static + Clone,
) -> El {
    let trigger = if key == "more" {
        row()
            .h(29.)
            .px(4.)
            .gap(6.)
            .child(
                text(label.clone())
                    .font(TextStyle::new(13.5, 400.))
                    .color(color),
            )
            .child(icon(&icons::DOWN, 16.).color(color))
    } else {
        row()
            .size(30., 30.)
            .child(icon(&icons::DOTS, 21.).color(color))
    };
    let trigger = trigger
        .key(key.clone())
        .role("button")
        .label(label)
        .focusable(true)
        .center()
        .radius(7.)
        .hover(color.alpha(0.09))
        .press(color.alpha(0.15));
    if s.native_menus {
        return trigger.on_press(move |_: &mut State, tx: &mut Tx| {
            tx.popup_menu(menu.clone(), key.clone(), pick.clone())
        });
    }
    // Rune has no native popup presenter on Linux. Expand the same actions in place.
    let expanded = s.expanded_menu.as_ref() == Some(&key);
    let trigger =
        trigger.on_press(move |s: &mut State| s.expanded_menu = (!expanded).then(|| key.clone()));
    if !expanded {
        return trigger;
    }
    let mut list = col().gap(4.).child(trigger);
    for entry in menu.entries() {
        if let rune::PopupEntry::Item(action) = entry {
            let pick = pick.clone();
            let id = action.id().to_owned();
            list = list.child(button(action.id(), action.title(), color, move |s, tx| {
                s.expanded_menu = None;
                pick(s, Some(&id), tx)
            }));
        }
    }
    list
}

fn panel(t: Theme) -> El {
    col()
        .w_full()
        .px(20.)
        .py(16.)
        .gap(14.)
        .fill(t.card)
        .border(1., t.card_border)
        .radius(14.)
}
fn line() -> El {
    row().w_full().center_y().gap(10.)
}
fn spacer() -> El {
    el().grow(1.)
}
fn heading(title: &str, t: Theme) -> El {
    text(title.to_owned())
        .font(TextStyle::new(16., 650.))
        .color(t.text)
}
fn section_heading(title: &str, accent: Color) -> El {
    text(title.to_uppercase())
        .font(TextStyle::new(13., 700.).tracking(1.8))
        .color(accent)
}

fn info(title: &str, detail: &str, t: Theme) -> El {
    col()
        .grow(1.)
        .shrink()
        .min_w(0.)
        .gap(2.)
        .child(
            text(title.to_owned())
                .font(TextStyle::new(15.5, 600.).tracking(0.15))
                .wrap_anywhere()
                .color(t.text),
        )
        .child(
            text(detail.to_owned())
                .font(TextStyle::new(13.5, 400.).tracking(0.15))
                .wrap_anywhere()
                .color(t.text_secondary),
        )
}

fn toggle(
    key: &str,
    title: &str,
    hint: &str,
    on: bool,
    t: Theme,
    command: fn(bool) -> Command,
) -> El {
    line().child(info(title, hint, t)).child(
        el().key(key.to_owned())
            .role("switch")
            .label(title.to_owned())
            .checked(on)
            .focusable(true)
            .size(41., 23.)
            .radius(11.)
            .fill(if on { t.indicator } else { t.control_off })
            .motion(tok::motion::SNAPPY)
            .on_press(move |s: &mut State| s.send(command(!on)))
            .child(
                el().key("knob")
                    .size(19., 19.)
                    .radius(9.)
                    .fill(Color::srgb(0xffffff))
                    .absolute(if on { 20. } else { 2. }, 2.),
            ),
    )
}

fn header(
    s: &State,
    v: &Snapshot,
    t: Theme,
    cx: &mut Cx<State>,
    dark: bool,
    l: crate::i18n::Locale,
) -> El {
    let ink = t.text;
    let white = Color::srgb(0xffffff);
    let muted = if dark {
        Color::srgb(0xd4ceff)
    } else {
        Color::srgb(0x25184f)
    };
    let mint = Color::srgb(if dark { 0x56e5ae } else { 0x008d66 });
    let paused = v.paused;
    let mut top = line().gap(15.).child(
        col()
            .grow(1.)
            .shrink()
            .min_w(0.)
            .gap(1.)
            .child(
                text(v.name.clone())
                    .font(TextStyle::new(31., 700.))
                    .color(ink)
                    .max_w(cx.window_width() * 0.55)
                    .truncate_fade()
                    .help_when_truncated(v.name.clone()),
            )
            .child(
                row()
                    .center_y()
                    .gap(6.)
                    .child(
                        el().size(9., 9.)
                            .radius(5.)
                            .fill(if paused { muted } else { mint }),
                    )
                    .child(
                        text(if paused { l.paused() } else { l.sharing() })
                            .font(TextStyle::new(15., 400.))
                            .color(muted),
                    ),
            ),
    );
    // Reserve the moon’s width even when translated sharing controls are long.
    top = top.child(artwork::moon(dark));
    if s.failure.is_none() {
        top = top.child(
            button(
                "pause",
                if s.pending == Some(Command::Pause(false)) {
                    l.starting()
                } else if paused {
                    l.resume_sharing()
                } else {
                    l.pause_sharing()
                },
                ink,
                move |s, _| s.send(Command::Pause(!paused)),
            )
            .disabled(s.pending.is_some())
            .h(33.)
            .px(13.)
            .border(1., white.alpha(if dark { 0.36 } else { 0.85 }))
            .fill(white.alpha(if dark { 0.15 } else { 0.48 }))
            .hover(white.alpha(0.3)),
        );
    }
    let playing = !paused && v.streams > 0;
    let meter = icon(&icons::METER, 18.).color(mint).icon_anim_fps(12.);
    let meter = if cx.is_reduced_motion() {
        meter.icon_progress(0.)
    } else {
        meter
    };
    let figure = |label: &str, value: String, copy: Option<bool>, meter: Option<El>| {
        let mut data = row().center_y().gap(7.);
        if let Some(m) = meter {
            data = data.child(m)
        }
        data = data.child(
            text(value)
                .font(TextStyle::new(17.5, 600.).tracking(0.25))
                .color(ink)
                .shrink()
                .wrap_anywhere(),
        );
        if let Some(copied) = copy {
            data = data
                .child(icon(if copied { &icons::CHECK } else { &icons::COPY }, 15.).color(muted));
        }
        col()
            .gap(2.)
            .shrink()
            .min_w(0.)
            .child(
                text(label.to_owned())
                    .font(TextStyle::new(13.5, 400.).tracking(0.15))
                    .color(muted),
            )
            .child(data)
    };
    let address = if let Some(url) = &v.address {
        let url = url.clone();
        let copied = s.copied.is_some_and(|at| at.elapsed().as_secs() < 2);
        figure(
            l.address(),
            url.trim_start_matches("http://").into(),
            Some(copied),
            None,
        )
        .key("address")
        .role("button")
        .label(l.copy_address_title())
        .focusable(true)
        .on_press(move |s: &mut State, tx: &mut Tx| {
            tx.copy(url.clone());
            s.copied = Some(Instant::now())
        })
    } else {
        figure(
            l.address(),
            if paused {
                l.off_while_paused()
            } else {
                l.not_available()
            }
            .into(),
            None,
            None,
        )
    };
    let mut shared = v.folders.iter().filter(|f| f.available).peekable();
    let files = if shared.peek().is_some() {
        l.files(shared.map(|f| f.files).sum())
    } else {
        l.nothing_shared().into()
    };
    let streams = if paused || v.streams == 0 {
        l.nothing().into()
    } else {
        l.streams(v.streams)
    };
    col()
        .key("summary")
        .w_full()
        .child(artwork::sky(dark))
        .child(
            col()
                .w_full()
                .px(30.)
                .pt(18.)
                .pb(22.)
                .gap(29.)
                .child(top)
                .child(
                    line()
                        .gap(20.)
                        .child(address.w(cx.window_width() * 0.3))
                        .child(
                            figure(l.playing_now(), streams, None, playing.then_some(meter))
                                .w(cx.window_width() * 0.225),
                        )
                        .child(figure(l.library(), files, None, None).grow(1.)),
                ),
        )
}

fn folder_status(f: &SharedFolderStatus) -> String {
    let l = current();
    if !f.available && (f.indexed || f.unavailable.is_some()) {
        let reason = match &f.unavailable {
            Some(Unavailable::Missing) => l.missing().into(),
            Some(e) => e.to_string(),
            None => f.unavailable_reason.clone().unwrap_or_default(),
        };
        return format!(
            "{} · {reason}",
            if f.indexed {
                l.offline()
            } else {
                l.not_shared()
            }
        );
    }
    match f.activity {
        IndexActivity::Reading { done, total } => format!(
            "{} · {done} / {total}",
            if f.indexed {
                l.reading_new_files()
            } else {
                l.indexing()
            }
        ),
        IndexActivity::Listing => if f.indexed {
            l.checking_for_changes()
        } else {
            l.listing_files()
        }
        .into(),
        IndexActivity::Idle if f.outdated > 0 => {
            let total = f.outdated.max(f.outdated_total);
            format!(
                "{} · {} / {total}",
                l.updating_metadata(),
                total - f.outdated
            )
        }
        IndexActivity::Idle if !f.available => match f.unavailable_reason.as_deref() {
            None | Some(NOT_INDEXED_YET) => l.not_shared_until_indexed().into(),
            Some(reason) => format!("{} · {reason}", l.not_shared()),
        },
        IndexActivity::Idle if f.unreadable > 0 => {
            format!("{} · {}", l.files(f.files), l.unreadable(f.unreadable))
        }
        IndexActivity::Idle => l.files(f.files),
    }
}

fn editor(s: &State, id: Option<Uuid>, t: Theme, accent: Color) -> El {
    let l = current();
    let save = move |s: &mut State, _: &mut Tx| {
        s.send(match id {
            Some(id) => Command::Rename(id, s.folder_name.text.clone()),
            None => Command::Name(s.name.text.clone()),
        })
    };
    let input = if id.is_some() {
        text_input(&s.folder_name, type_::BODY)
            .label(l.folder_name_label())
            .on_edit(|s: &mut State| &mut s.folder_name)
    } else {
        text_input(&s.name, type_::BODY)
            .label(l.name_label())
            .placeholder(default_server_name(), t.text_secondary)
            .on_edit(|s: &mut State| &mut s.name)
    };
    let unchanged = id.is_none()
        && s.name.text.trim()
            == s.server
                .as_ref()
                .and_then(|v| v.custom_name.as_deref())
                .unwrap_or_default();
    let field = row()
        .center_y()
        .gap(7.)
        .child(
            el().w(215.)
                .h(31.)
                .center_y()
                .px(8.)
                .radius(6.)
                .fill(t.bg)
                .border(1., t.card_border)
                .child(
                    input
                        .key(if id.is_some() {
                            "folder-name"
                        } else {
                            "server-name"
                        })
                        .w_full()
                        .color(t.text)
                        .on_submit(save),
                ),
        )
        .child(
            button(
                "save",
                l.save(),
                if unchanged { t.text_secondary } else { accent },
                save,
            )
            .disabled(unchanged),
        );
    field.child(button("cancel", l.cancel(), t.text, move |s, _| {
        if id.is_some() {
            s.rename = None
        } else {
            s.editing_name = false
        }
    }))
}

fn confirm(message: String, ok: &str, command: Command, t: Theme) -> El {
    line()
        .child(
            text(message)
                .font(type_::BODY)
                .color(t.text)
                .grow(1.)
                .shrink()
                .wrap(),
        )
        .child(button("cancel", current().cancel(), t.text, |s, _| {
            s.confirm = None
        }))
        .child(button("confirm", ok, Color::srgb(0xd64a50), move |s, _| {
            s.send(command.clone())
        }))
}

fn folders(s: &State, v: &Snapshot, t: Theme, accent: Color) -> El {
    let l = current();
    let mut section = section().gap(10.).child(
        line()
            .child(section_heading(l.folders(), accent))
            .child(spacer())
            .child(button("add", l.add_folder(), accent, |_, tx| {
                tx.open_folder(
                    Default::default(),
                    |s: &mut State, result, _| match result {
                        Ok(Some(path)) => s.send(Command::Add(path)),
                        Ok(None) => {}
                        Err(e) => s.error = Some(e.to_string()),
                    },
                )
            })),
    );
    if v.folders.is_empty() {
        section = section.child(info(l.empty_title(), l.folder_hint(), t))
    }
    for f in &v.folders {
        let id = f.id;
        let path = f.path.clone();
        let name = f.name.clone();
        let remove = Command::Remove(id);
        let mut detail = display_path(&path).display().to_string();
        if f.removable {
            detail.push_str(&format!(" · {}", l.removable_drive()));
        }
        let mut item = col().key(id.to_string()).gap(8.);
        let mut main = line()
            .gap(17.)
            .child(artwork::folder_icon())
            .child(info(&name, &detail, t))
            .child(
                text(folder_status(f))
                    .font(TextStyle::new(15., 400.))
                    .wrap_anywhere()
                    .max_w(270.)
                    .color(if f.available {
                        t.text
                    } else {
                        t.text_secondary
                    }),
            );
        if s.confirm.as_ref() == Some(&remove) {
            item = item.child(main).child(confirm(
                l.stop_sharing_message(&name),
                l.stop_sharing_ok(),
                remove,
                t,
            ))
        } else if s.rename == Some(id) {
            item = item.child(main).child(editor(s, Some(id), t, accent))
        } else {
            let menu = PopupMenu::new()
                .item(PopupItem::new("rename", l.rename()))
                .item(PopupItem::new("rescan", l.rescan()))
                .item(PopupItem::new("open", l.open_folder()))
                .separator()
                .item(PopupItem::new("remove", l.stop_sharing()).destructive(true));
            main = main.child(actions(
                s,
                format!("folder-{id}"),
                format!("{} · {}", name, l.more()),
                t.text,
                menu,
                move |s, pick, tx| match pick {
                    Some("rename") => {
                        s.rename = Some(id);
                        s.folder_name = TextEdit::new(name.clone());
                        tx.focus_when_shown("folder-name", true)
                    }
                    Some("rescan") => s.send(Command::Rescan(Some(id))),
                    Some("open") => s.send(Command::Open(path.clone())),
                    Some("remove") => s.confirm = Some(remove.clone()),
                    _ => {}
                },
            ));
            item = item.child(main);
        }
        if !f.scan_errors.is_empty() {
            let open = s.errors_open == Some(id);
            item = item.child(button(
                "errors",
                &format!(
                    "{} {} · {}",
                    if open { "▾" } else { "▸" },
                    l.not_shared(),
                    f.scan_errors.len()
                ),
                t.text,
                move |s, _| s.errors_open = (!open).then_some(id),
            ));
            if open {
                for e in &f.scan_errors {
                    item = item.child(
                        text(format!("{} · {}", e.path, e.message))
                            .wrap_anywhere()
                            .color(t.text_secondary)
                            .font(type_::BODY),
                    )
                }
            }
        }
        section = section.child(item);
    }
    section
}

fn devices(s: &State, v: &Snapshot, t: Theme, accent: Color) -> El {
    let l = current();
    let mut section = section()
        .child(section_heading(l.devices(), accent))
        .child(toggle(
            "pairing",
            l.require_pairing_title(),
            l.require_pairing_hint(),
            v.pairing,
            t,
            Command::Pairing,
        ));
    if v.pairing && v.devices.is_empty() {
        section = section.child(
            text(l.device_hint())
                .font(type_::BODY)
                .wrap()
                .color(t.text_secondary),
        )
    }
    for d in &v.devices {
        let revoke = Command::Revoke(d.client_id.clone());
        let device = if s.confirm.as_ref() == Some(&revoke) {
            confirm(
                l.revoke_device_message(&d.client_name),
                l.revoke_ok(),
                revoke,
                t,
            )
        } else {
            let menu =
                PopupMenu::new().item(PopupItem::new("revoke", l.revoke()).destructive(true));
            line()
                .gap(17.)
                .child(icon(&icons::PHONE, 26.).color(accent))
                .child(info(
                    &d.client_name,
                    &format!("{} · {} · {}", d.app, d.platform, l.paired(d.paired_at)),
                    t,
                ))
                .child(actions(
                    s,
                    format!("device-{}", d.client_id),
                    format!(
                        "{} · {} · {}",
                        d.client_name,
                        l.paired(d.paired_at),
                        l.more()
                    ),
                    t.text,
                    menu,
                    move |s, pick, _| {
                        if pick == Some("revoke") {
                            s.confirm = Some(revoke.clone())
                        }
                    },
                ))
        };
        section = section.child(device.key(d.client_id.clone()));
    }
    section
}

fn failure_panel(s: &State, error: &anyhow::Error, t: Theme, danger: Color) -> El {
    let l = current();
    let failure = error.downcast_ref::<minimoon_media_server::server::BindError>();
    let (title, reason) = failure
        .map(|e| l.bind_message(e))
        .unwrap_or_else(|| (l.failed().into(), ""));
    let mut body = col().grow(1.).shrink().min_w(0.).gap(8.).child(
        text(title)
            .font(TextStyle::new(19., 650.))
            .color(t.text)
            .wrap(),
    );
    if failure.is_some() {
        body = body.child(
            text(reason)
                .font(TextStyle::new(14., 400.).lh(21.))
                .color(t.text_secondary)
                .wrap(),
        );
    }
    if s.details_open || failure.is_none() {
        body = body.child(
            text(format!("{error:#}"))
                .font(type_::BODY)
                .wrap_anywhere()
                .selectable(true)
                .color(t.text_secondary),
        );
    }
    let mut actions = line();
    if failure.is_some() {
        let label = format!("{} {}", if s.details_open { "▾" } else { "▸" }, l.details());
        actions = actions.child(
            button("details", &label, t.text_secondary, |s, _| {
                s.details_open = !s.details_open
            })
            .fill(t.card),
        );
    }
    let busy = matches!(s.pending, Some(Command::Start | Command::Pause(false)));
    actions = actions.child(spacer()).child(
        button(
            "retry",
            if busy { l.starting() } else { l.retry() },
            Color::srgb(0xffffff),
            |s, _| {
                s.send(if s.server.is_some() {
                    Command::Pause(false)
                } else {
                    Command::Start
                });
            },
        )
        .disabled(s.pending.is_some())
        .h(33.)
        .px(16.)
        .fill(if busy {
            t.control_off
        } else {
            Color::srgb(0x5954ca)
        })
        .hover_fill(Color::srgb(0x6c66dc))
        .press_fill(Color::srgb(0x4945ae)),
    );
    panel(t)
        .key("failure")
        .role("alert")
        .py(21.)
        .gap(17.)
        .child(
            row()
                .w_full()
                .gap(15.)
                .child(
                    el().size(42., 42.)
                        .radius(12.)
                        .fill(danger.alpha(0.10))
                        .center()
                        .child(icon(&icons::WARNING, 24.).color(danger)),
                )
                .child(body),
        )
        .child(el().h(1.).w_full().fill(t.card_border))
        .child(actions)
}

fn pairing_strip(p: &Pairing, t: Theme, dark: bool) -> El {
    let l = current();
    let r = &p.request;
    let id = r.pairing_id.clone();
    let remaining = p.expires.saturating_duration_since(Instant::now());
    let secs = remaining.as_secs();
    let fraction = (remaining.as_secs_f32() / r.expires_in.as_secs_f32().max(1.)).min(1.);
    let gold = Color::srgb(if dark { 0xffde71 } else { 0x985800 });
    let ring = artwork::timer(fraction, dark);
    row().w_full().px(18.).pt(5.).key(id.clone()).child(
        line()
            .gap(15.)
            .py(10.)
            .px(15.)
            .radius(10.)
            .fill(Color::srgb(if dark { 0x332b30 } else { 0xfff4dc }))
            .child(icon(&icons::PHONE, 31.).color(gold))
            .child(info(
                &l.pairing_title(&r.client_name),
                &l.instruction(&r.app, &r.platform),
                t,
            ))
            .child(
                text(r.code.clone())
                    .font(TextStyle::new(26., 700.).tracking(2.5))
                    .color(gold),
            )
            .child(ring)
            .child(
                text(format!("{}:{:02}", secs / 60, secs % 60))
                    .font(TextStyle::new(15., 400.))
                    .color(t.text),
            )
            .child(
                row()
                    .size(26., 26.)
                    .radius(6.)
                    .center()
                    .key("dismiss")
                    .focusable(true)
                    .role("button")
                    .label(l.dismiss())
                    .hover(t.text.alpha(0.09))
                    .child(icon(&icons::CLOSE, 18.).color(t.text))
                    .on_press(move |s: &mut State| {
                        s.pairings.retain(|p| p.request.pairing_id != id)
                    }),
            ),
    )
}

fn server_name(s: &State, v: &Snapshot, t: Theme, accent: Color) -> El {
    let l = current();
    if s.editing_name {
        line()
            .child(info(l.name_label(), l.name_hint(), t))
            .child(editor(s, None, t, accent))
    } else {
        let custom = v.custom_name.clone().unwrap_or_default();
        line()
            .child(
                text(l.name_label())
                    .font(TextStyle::new(15.5, 600.).tracking(0.15))
                    .color(t.text),
            )
            .child(spacer())
            .child(
                button("edit-name", &v.name, accent, move |s, tx| {
                    s.name = TextEdit::new(custom.clone());
                    s.editing_name = true;
                    tx.focus_when_shown("server-name", true);
                })
                .max_w(345.)
                .help(l.rename()),
            )
    }
}

pub fn view(s: &State, cx: &mut Cx<State>) -> El {
    themed_view(s, cx, cx.system_dark())
}
fn footer(s: &State, t: Theme, l: crate::i18n::Locale) -> El {
    let busy = s.update.as_ref().is_some_and(|offer| offer.busy());
    let mut footer = line();
    if s.server.is_some() {
        footer = footer
            .child(button("rescan-all", l.rescan_all(), t.text, |s, _| {
                s.send(Command::Rescan(None))
            }))
            .child(actions(
                s,
                "more".into(),
                l.more().into(),
                t.text,
                PopupMenu::new()
                    .item(PopupItem::new("reindex", l.reindex_everything()))
                    .item(PopupItem::new("data", l.show_data_folder())),
                |s, pick, _| match pick {
                    Some("reindex") => s.send(Command::Reindex),
                    Some("data") => s.send(Command::Open(s.data_dir.clone())),
                    _ => {}
                },
            ));
    } else {
        footer = footer.child(button("data", l.show_data_folder(), t.text, |s, _| {
            s.send(Command::Open(s.data_dir.clone()))
        }));
    }
    // Expanded in-window actions may be much wider than the More trigger.
    let footer = if s.expanded_menu.as_deref() == Some("more") {
        col().w_full().child(footer.gap(14.))
    } else {
        footer
    };
    footer.px(26.).py(10.).gap(14.).child(
        row()
            .grow(1.)
            .center_y()
            .gap(14.)
            .child(spacer())
            .child(
                button(
                    "updates",
                    if s.checking {
                        "…"
                    } else {
                        l.check_for_updates()
                    },
                    t.text,
                    move |s, _| {
                        if !busy && !s.checking && s.commands.send(Command::Check).is_ok() {
                            s.checking = true;
                            s.error = None;
                            s.message = None;
                        }
                    },
                )
                .disabled(busy || s.checking),
            )
            .child(
                text(env!("CARGO_PKG_VERSION"))
                    .key("version")
                    .color(t.text_secondary)
                    .font(type_::LABEL),
            ),
    )
}

fn themed_view(s: &State, cx: &mut Cx<State>, dark: bool) -> El {
    let l = current();
    let t = Theme {
        bg: Color::srgb(if dark { 0x0d0d20 } else { 0xfdfbfc }),
        card: Color::srgb(if dark { 0x1e202a } else { 0xffffff }),
        card_border: Color::srgb(if dark { 0x393951 } else { 0xdedbe6 }),
        text: Color::srgb(if dark { 0xf7f6ff } else { 0x171033 }),
        text_secondary: Color::srgb(if dark { 0xbcbddc } else { 0x514e6b }),
        indicator: Color::srgb(if dark { 0x7474ff } else { 0x503aff }),
        control_off: Color::srgb(if dark { 0x343446 } else { 0xd4d1db }),
        ..tok::theme(dark)
    };
    let accent = Color::srgb(if dark { 0xbab5ff } else { 0x4932bb });
    let danger = Color::srgb(if dark { 0xff9b9b } else { 0xb63944 });
    let mut page = col().w_full();
    if let Some(v) = &s.server {
        page = page.child(header(s, v, t, cx, dark, l));
    }
    if let Some(e) = s.error.as_ref().or(s.message.as_ref()) {
        page = page.child(
            line()
                .px(30.)
                .py(10.)
                .key("notice")
                .child(
                    text(e.clone())
                        .color(t.text)
                        .font(type_::BODY)
                        .grow(1.)
                        .shrink()
                        .wrap_anywhere(),
                )
                .child(button("dismiss-error", l.dismiss(), accent, |s, _| {
                    s.error = None;
                    s.message = None
                })),
        );
    } else if let Some(offer) = &s.update {
        let mut notice = line()
            .px(30.)
            .py(10.)
            .key("notice")
            .child(heading(&format!("{TITLE} {}", offer.version), t))
            .child(spacer());
        #[cfg(feature = "self-update")]
        {
            use crate::updates::Phase;
            notice = match offer.phase {
                Phase::Manual => notice,
                Phase::Ready => notice.child(
                    button("install", l.install_update(), accent, |s, _| {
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
                    })
                    .disabled(s.checking),
                ),
                Phase::Installing => notice.child(
                    text(l.installing())
                        .color(t.text_secondary)
                        .font(type_::BODY),
                ),
                Phase::Installed => {
                    let playing = s.server.as_ref().is_some_and(|v| v.streams > 0);
                    notice.child(
                        button(
                            "restart",
                            if playing {
                                l.wait_for_idle()
                            } else {
                                l.restart()
                            },
                            accent,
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
            notice = notice
                .child(button("release", l.releases(), accent, |s, tx| {
                    if let Err(e) = tx.open_url(crate::updates::RELEASES) {
                        s.error = Some(e.to_string())
                    }
                }))
                .child(button("dismiss-update", l.dismiss(), t.text, |s, _| {
                    s.update = None
                }));
        }
        page = page.child(notice);
    }

    if let Some(v) = &s.server {
        if let Some(failure) = &s.failure {
            page = page.child(failure_panel(s, failure, t, danger));
        } else if v.paused {
            page = page.child(
                row().w_full().px(30.).child(
                    text(l.paused_detail())
                        .key("paused-detail")
                        .font(type_::BODY)
                        .color(t.text_secondary)
                        .wrap(),
                ),
            )
        }
        for p in &s.pairings {
            page = page.child(pairing_strip(p, t, dark));
        }
        page = page
            .child(folders(s, v, t, accent).key("folders"))
            .child(divider(t))
            .child(devices(s, v, t, accent).key("devices"))
            .child(divider(t))
            .child(
                section()
                    .key("server")
                    .child(section_heading(l.server(), accent))
                    .child(server_name(s, v, t, accent))
                    .child(toggle(
                        "awake",
                        l.keep_awake_title(),
                        l.keep_awake_hint(),
                        v.awake,
                        t,
                        Command::Awake,
                    )),
            );
    } else {
        page = page.child(
            panel(t).key("startup").child(
                line()
                    .child(icon(&icons::MOON, 37.).color(accent))
                    .child(heading(TITLE, t))
                    .child(spacer())
                    .child(
                        text(if s.failure.is_some() {
                            l.failed()
                        } else {
                            l.starting()
                        })
                        .font(type_::TITLE)
                        .color(t.text_secondary),
                    ),
            ),
        );
        if let Some(failure) = &s.failure {
            page = page.child(failure_panel(s, failure, t, danger));
        }
    }
    page = page.child(divider(t));
    let footer = footer(s, t, l);
    // Let Rune measure the natural height. The scroller shrinks only at the display
    // limit or when the system owns the window size.
    // Keep the traffic lights outside the scroll viewport, including during startup.
    // AppKit removes them in full screen, where Rune supplies the system inset.
    let mut root = col().key("root").w_full().fill(t.bg);
    if cx.titlebar_inset() > 0. {
        let background = if s.server.is_some() {
            Color::srgb(artwork::zenith(dark))
        } else {
            t.card
        };
        root = root.child(
            el().key("window-drag")
                .w_full()
                .h(DRAG_HEIGHT)
                .fill(background)
                .window_drag(),
        );
    } else {
        root = root.pt(cx.full_screen_top_inset());
    }
    let root = if cx.is_full_screen() || cx.is_maximized() {
        root.h(cx.window_height())
    } else {
        root.max_h(s.height_limit)
    };
    root.child(
        page.child(footer.key("footer"))
            .key("page")
            .frame_motion(rune::Anim::INSTANT)
            .scroll(ScrollSpec::default())
            .shrink()
            .min_h(0.),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Env, Runtime};
    use tokio::sync::mpsc;

    fn sample() -> (State, mpsc::UnboundedReceiver<Command>) {
        let (sender, receiver) = mpsc::unbounded_channel();
        let mut s = State::new(PathBuf::from("data"), sender);
        s.native_menus = true;
        s.server = Some(Snapshot {
            name: "Living Room".into(),
            address: Some("http://192.168.1.20:8080".into()),
            pairing: true,
            ..Default::default()
        });
        (s, receiver)
    }

    #[test]
    fn window_follows_content_until_the_display_limit() {
        let (mut state, _commands) = sample();
        state.height_limit = 900.;
        let mut rt = Runtime::new(
            state,
            view,
            (780., 440.),
            Env {
                system_dark: false,
                scale: 2.,
            },
        );
        rt.core_mut().host.set_fit_height(true);
        let normal = rt.content_height();
        rt.state.pair(request());
        let pairing = rt.content_height();
        rt.state.pairings.clear();
        assert_eq!(rt.content_height(), normal);
        rt.state.server.as_mut().unwrap().folders.push(music());
        let first = rt.content_height();
        rt.state
            .server
            .as_mut()
            .unwrap()
            .folders
            .push(SharedFolderStatus {
                id: Uuid::from_u128(1),
                ..music()
            });
        let folder = rt.content_height();
        assert!(
            normal > 440. && pairing > normal && folder > first && folder > normal,
            "{normal} {pairing} {folder}"
        );
        rt.set_titlebar_inset(CHROME.titlebar_inset());
        rt.state.height_limit = 520.;
        assert_eq!(rt.content_height(), 520.);
        rt.set_viewport((780., 520.), 2.);
        rt.frame(0.);
        rt.update(|_, tx| tx.scroll_to_bottom("page"));
        for _ in 0..60 {
            rt.frame(1. / 60.);
        }
        assert!(rt.scroll_offset_f64("page").unwrap().1 > 0.);
        let [_, y, _, height] = rt.presented("footer").unwrap().0;
        assert!(
            y > 0. && y + height <= 520.,
            "footer at {y} with height {height}"
        );
        assert_eq!(rt.presented("page").unwrap().0[1], DRAG_HEIGHT);
        rt.set_titlebar_inset(0.);
        rt.set_full_screen_top_inset(48.);
        rt.frame(1. / 60.);
        assert_eq!(rt.presented("page").unwrap().0[1], 48.);
        assert!(rt.scroll_offset_f64("page").unwrap().1 > 0.);
        rt.set_full_screen_top_inset(0.);
        rt.set_titlebar_inset(CHROME.titlebar_inset());
        rt.frame(1. / 60.);
        assert_eq!(rt.presented("page").unwrap().0[1], DRAG_HEIGHT);
        rt.state.server = None;
        assert!(rt.content_height() < 520.);
    }

    #[test]
    fn translated_inline_footer_fits_minimum_width() {
        let (mut state, _) = sample();
        state.native_menus = false;
        state.expanded_menu = Some("more".into());
        let mut rt = Runtime::new(
            state,
            |s: &State, _: &mut Cx<State>| footer(s, tok::theme(false), crate::i18n::Locale::Fr),
            (740., 300.),
            Env {
                system_dark: false,
                scale: 1.,
            },
        );
        rt.frame(0.);
        let [x, _, width, _] = rt.presented("version").unwrap().0;
        assert!(x + width <= 740. - 26., "version ends at {}", x + width);
    }

    #[test]
    fn full_screen_chrome_moves_the_scroll_viewport() {
        let (state, _commands) = sample();
        let mut rt = Runtime::new(
            state,
            view,
            (780., 440.),
            Env {
                system_dark: false,
                scale: 2.,
            },
        );
        rt.frame(0.);
        let top = |rt: &Runtime<State>| rt.presented("summary").unwrap().0[1];
        let normal = top(&rt);
        rt.set_titlebar_inset(CHROME.titlebar_inset());
        rt.frame(1. / 60.);
        assert_eq!(top(&rt), normal + DRAG_HEIGHT);
        let [_, y, _, height] = rt.presented("window-drag").unwrap().0;
        for [_, light_y, _, light_h] in CHROME.traffic_light_rects().unwrap() {
            assert!(light_y >= y && light_y + light_h <= y + height);
        }
        rt.set_titlebar_inset(0.);
        for inset in [48., 0.] {
            rt.set_full_screen_top_inset(inset);
            rt.frame(1. / 60.);
            assert!((top(&rt) - normal - inset).abs() < 0.1);
        }
    }

    #[test]
    fn controls_send_commands_and_wait_for_completion() {
        let (state, mut commands) = sample();
        let mut rt = Runtime::new(
            state,
            view,
            (780., 700.),
            Env {
                system_dark: false,
                scale: 1.,
            },
        );
        let mut click = |key: &str, finish: bool| {
            rt.frame(0.);
            let (x, y) = rt.find(key).unwrap();
            rt.pointer_move(x, y);
            rt.frame(0.1);
            rt.pointer_down(x, y);
            rt.pointer_up(x, y);
            rt.frame(0.02);
            if finish {
                rt.state.finish(Ok(()))
            }
        };
        click("pause", false);
        click("pairing", true);
        assert_eq!(commands.try_recv().unwrap(), Command::Pause(true));
        assert!(commands.try_recv().is_err());
        click("pairing", true);
        assert_eq!(commands.try_recv().unwrap(), Command::Pairing(false));
        click("awake", true);
        assert_eq!(commands.try_recv().unwrap(), Command::Awake(true));
    }

    fn request() -> PairingRequest {
        PairingRequest {
            pairing_id: "pair-1".into(),
            code: "521864".into(),
            client_name: "Kitchen".into(),
            app: "MiniMoon".into(),
            platform: "iOS".into(),
            expires_in: std::time::Duration::from_secs(120),
        }
    }
    fn music() -> SharedFolderStatus {
        SharedFolderStatus {
            id: Uuid::nil(),
            name: "Music".into(),
            path: "/Volumes/Library/Music".into(),
            removable: true,
            available: true,
            unavailable_reason: None,
            unavailable: None,
            indexed: true,
            scanning: false,
            activity: IndexActivity::Idle,
            outdated: 0,
            outdated_total: 0,
            scan_errors: vec![],
            failed_scans: 0,
            files: 812,
            temporary_failures: 0,
            unreadable: 0,
        }
    }
    #[test]
    fn polls_and_save_acknowledgements_preserve_newer_edits() {
        let (mut state, _commands) = sample();
        state.name = TextEdit::new("Studio");
        state.send(Command::Name("Studio".into()));
        state.name = TextEdit::new("Studio B");
        let server = Snapshot {
            custom_name: Some("Studio".into()),
            ..Default::default()
        };
        state.refresh(server);
        state.finish(Ok(()));
        assert_eq!(state.name.text, "Studio B");
    }

    fn press(rt: &mut Runtime<State>, key: &str) {
        for _ in 0..30 {
            rt.frame(1. / 60.);
        }
        let (x, y) = rt.find(key).unwrap();
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.02);
    }
    fn phone(id: &str) -> minimoon_media_server::settings::PairedDevice {
        minimoon_media_server::settings::PairedDevice {
            client_id: id.into(),
            client_name: "Maya’s iPhone".into(),
            app: "MiniMoon".into(),
            platform: "iOS".into(),
            token_hash: String::new(),
            generation: 0,
            paired_at: 0,
            revoked: false,
        }
    }

    #[test]
    fn spanish_resume_clears_moon() {
        let (mut state, _) = sample();
        state.server.as_mut().unwrap().paused = true;
        let mut rt = Runtime::new(
            state,
            |s: &State, cx: &mut Cx<State>| {
                header(
                    s,
                    s.server.as_ref().unwrap(),
                    tok::theme(false),
                    cx,
                    false,
                    crate::i18n::Locale::Es,
                )
            },
            (740., 200.),
            Env {
                system_dark: false,
                scale: 1.,
            },
        );
        rt.frame(0.);
        let right = rt.presented("moon").unwrap().0[0] + 81.;
        let left = rt.presented("pause").unwrap().0[0];
        assert!(
            right <= left,
            "sparkle ends at {right}, resume starts at {left}"
        );
    }

    #[test]
    fn device_and_maintenance_menus_dispatch_the_selected_action() {
        for native in [true, false] {
            let (mut state, mut commands) = sample();
            state.native_menus = native;
            state.server.as_mut().unwrap().devices = vec![phone("first"), phone("second")];
            let mut rt = Runtime::new(
                state,
                view,
                (740., 960.),
                Env {
                    system_dark: false,
                    scale: 1.,
                },
            );
            rt.state.height_limit = 960.;
            let pick = |rt: &mut Runtime<State>, key: &str, action: &str| {
                press(rt, key);
                if native {
                    rt.resolve_popup(Some(action)).unwrap()
                } else {
                    press(rt, action)
                }
            };
            pick(&mut rt, "device-second", "revoke");
            press(&mut rt, "cancel");
            assert!(commands.try_recv().is_err());
            pick(&mut rt, "device-second", "revoke");
            press(&mut rt, "confirm");
            assert_eq!(
                commands.try_recv().unwrap(),
                Command::Revoke("second".into())
            );
            rt.update(|s, _| s.finish(Ok(())));
            pick(&mut rt, "more", "reindex");
            assert_eq!(commands.try_recv().unwrap(), Command::Reindex);
        }
    }

    #[test]
    fn system_sized_windows_keep_footer_reachable() {
        for full in [true, false] {
            let (mut state, _) = sample();
            state.height_limit = 800.;
            let mut rt = Runtime::new(
                state,
                view,
                (740., 400.),
                Env {
                    system_dark: false,
                    scale: 1.,
                },
            );
            rt.set_full_screen(full);
            rt.set_maximized(!full);
            if full {
                rt.set_full_screen_top_inset(48.)
            } else {
                rt.set_titlebar_inset(CHROME.titlebar_inset())
            }
            rt.frame(0.);
            rt.update(|_, tx| tx.scroll_to_bottom("page"));
            for _ in 0..60 {
                rt.frame(1. / 60.);
            }
            let [_, y, _, h] = rt.presented("footer").unwrap().0;
            assert!(y > 48. && y + h <= 400., "footer at {y}, height {h}");
            assert!(rt.scroll_offset_f64("page").unwrap().1 > 0.);
        }
    }

    #[test]
    fn removing_a_folder_requires_confirmation() {
        for native in [true, false] {
            remove_folder(native);
        }
    }

    fn remove_folder(native: bool) {
        let (mut state, mut commands) = sample();
        state.native_menus = native;
        state.server.as_mut().unwrap().folders.push(music());
        let mut rt = Runtime::new(
            state,
            view,
            (780., 700.),
            Env {
                system_dark: true,
                scale: 1.,
            },
        );
        let mut click = |key: &str| {
            for _ in 0..30 {
                rt.frame(0.02);
            }
            let (x, y) = rt.find(key).unwrap();
            rt.pointer_down(x, y);
            rt.pointer_up(x, y);
            rt.frame(0.02);
            if native && key.starts_with("folder-") {
                rt.resolve_popup(Some("remove")).unwrap();
            }
        };
        click(&format!("folder-{}", Uuid::nil()));
        if !native {
            click("remove");
        }
        assert!(commands.try_recv().is_err());
        click("cancel");
        assert!(commands.try_recv().is_err());
        click(&format!("folder-{}", Uuid::nil()));
        if !native {
            click("remove");
        }
        click("confirm");
        assert_eq!(commands.try_recv().unwrap(), Command::Remove(Uuid::nil()));
    }

    #[cfg(feature = "self-update")]
    #[test]
    fn installing_blocks_duplicate_checks_and_playback_blocks_restart() {
        use crate::updates::{Offer, Phase};
        let (mut state, mut commands) = sample();
        state.checking = false;
        let version = semver::Version::new(99, 0, 0);
        state.update = Some(Offer {
            version: version.clone(),
            phase: Phase::Ready,
        });
        let mut rt = Runtime::new(
            state,
            view,
            (740., 740.),
            Env {
                system_dark: false,
                scale: 1.,
            },
        );
        press(&mut rt, "install");
        assert_eq!(commands.try_recv().unwrap(), Command::Install(version));
        assert!(rt.find("dismiss-update").is_none());
        press(&mut rt, "updates");
        assert!(commands.try_recv().is_err());
        rt.update(|s, _| {
            s.update.as_mut().unwrap().phase = Phase::Installed;
            s.server.as_mut().unwrap().streams = 1;
        });
        press(&mut rt, "restart");
        assert!(commands.try_recv().is_err());
        rt.update(|s, _| s.server.as_mut().unwrap().streams = 0);
        press(&mut rt, "restart");
        assert_eq!(commands.try_recv().unwrap(), Command::Restart);
    }

    #[test]
    fn inline_name_and_maintenance_actions_follow_the_system_theme() {
        let (state, mut commands) = sample();
        let mut rt = Runtime::new(
            state,
            view,
            (740., 740.),
            Env {
                system_dark: false,
                scale: 1.,
            },
        );
        press(&mut rt, "edit-name");
        rt.update(|s, _| s.name = TextEdit::new("Draft"));
        rt.set_system_dark(true);
        rt.frame(0.02);
        assert_eq!(rt.state.name.text, "Draft");
        press(&mut rt, "cancel");
        assert!(!rt.state.editing_name);
        press(&mut rt, "edit-name");
        assert_eq!(rt.state.name.text, "");
        rt.update(|s, _| s.name = TextEdit::new("Studio"));
        press(&mut rt, "save");
        assert_eq!(commands.try_recv().unwrap(), Command::Name("Studio".into()));
        rt.state.refresh(Snapshot {
            name: "Studio".into(),
            custom_name: Some("Studio".into()),
            ..Default::default()
        });
        rt.state.finish(Ok(()));
        assert!(!rt.state.editing_name);
        press(&mut rt, "more");
        rt.resolve_popup(Some("data")).unwrap();
        assert_eq!(commands.try_recv().unwrap(), Command::Open("data".into()));
    }

    #[test]
    fn pairing_deduplicates_and_expires() {
        let (mut state, _) = sample();
        state.pair(request());
        state.pair(request());
        assert_eq!(state.pairings.len(), 1);
        state.pairings[0].expires = Instant::now();
        let server = state.server.take().unwrap();
        state.refresh(server);
        assert!(state.pairings.is_empty());
    }

    #[test]
    fn folder_status_tracks_work_and_availability() {
        let mut f = music();
        f.activity = IndexActivity::Reading { done: 5, total: 42 };
        assert!(folder_status(&f).contains("5 / 42"));
        f.available = false;
        f.unavailable = Some(Unavailable::Missing);
        assert!(folder_status(&f).contains(current().offline()));
    }

    #[test]
    #[ignore = "manual visual check"]
    fn snapshot() {
        let (mut state, _) = sample();
        state.height_limit += DRAG_HEIGHT;
        let v = state.server.as_mut().unwrap();
        v.address = Some("http://192.168.1.20:41325".into());
        v.folders = vec![
            SharedFolderStatus {
                files: 634,
                removable: false,
                ..music()
            },
            SharedFolderStatus {
                id: Uuid::from_u128(1),
                name: "Films".into(),
                path: "/Volumes/Library/Films".into(),
                files: 178,
                removable: false,
                ..music()
            },
        ];
        v.streams = 1;
        v.devices
            .push(minimoon_media_server::settings::PairedDevice {
                paired_at: 1_775_822_400_000,
                ..phone("phone")
            });
        state.pair(request());
        let dark = std::env::var_os("MINIMOON_SNAP_DARK").is_some();
        let name = if dark {
            "minimoon-dark.png"
        } else {
            "minimoon-light.png"
        };
        fn night(s: &State, cx: &mut Cx<State>) -> El {
            themed_view(s, cx, true)
        }
        fn day(s: &State, cx: &mut Cx<State>) -> El {
            themed_view(s, cx, false)
        }
        rune::App::new(rune::AppSpec::without_init(
            TITLE,
            (780., 740. + DRAG_HEIGHT),
            if dark { night } else { day },
        ))
        .with_state(state)
        .chrome(CHROME)
        .args([
            "--chrome".into(),
            "--snap".into(),
            std::env::temp_dir().join(name).display().to_string(),
            "--scale".into(),
            "2".into(),
        ])
        .try_run()
        .unwrap();
    }

    #[tokio::test]
    async fn retry_recovers_startup_and_resume_on_the_same_port() -> anyhow::Result<()> {
        use minimoon_media_server::{
            server::BindError, LibraryOptions, MediaServer, ServerOptions,
        };
        use std::net::TcpListener;
        let data = tempfile::tempdir()?;
        let occupied = TcpListener::bind("127.0.0.1:0")?;
        let addr = occupied.local_addr()?;
        let mut options = ServerOptions::new(LibraryOptions::new(data.path()));
        options.bind = addr.ip();
        options.port = addr.port();
        options.library.watch = false;
        options.advertise = false;
        let (sender, mut commands) = mpsc::unbounded_channel();
        let mut state = State::new(data.path().to_owned(), sender);
        state.send(Command::Start);
        assert_eq!(commands.try_recv()?, Command::Start);
        let result = MediaServer::start(options.clone()).await;
        let failure = result
            .as_ref()
            .err()
            .unwrap()
            .downcast_ref::<BindError>()
            .unwrap();
        assert_eq!(failure.kind, std::io::ErrorKind::AddrInUse);
        assert_eq!(failure.port, addr.port());
        assert_eq!(data.path().read_dir()?.count(), 0);
        state.finish(result.map(|_| ()));
        let mut rt = Runtime::new(
            state,
            view,
            (740., 640.),
            Env {
                system_dark: false,
                scale: 1.,
            },
        );
        let click = |rt: &mut Runtime<State>, key: &str| {
            for _ in 0..45 {
                rt.frame(1. / 60.);
            }
            let (x, y) = rt.find(key).unwrap();
            rt.pointer_down(x, y);
            rt.pointer_up(x, y);
            rt.frame(0.02);
        };
        click(&mut rt, "details");
        assert!(rt.state.details_open);
        drop(occupied);
        click(&mut rt, "retry");
        assert_eq!(commands.try_recv()?, Command::Start);
        let server = MediaServer::start(options).await?;
        let snapshot = Snapshot::read(&server).await;
        rt.update(|s, _| {
            s.refresh(snapshot);
            s.finish(Ok(()))
        });
        rt.frame(0.02);
        assert!(rt.state.failure.is_none());
        assert_eq!(server.local_addr().await, Some(addr));

        server.set_paused(true).await?;
        let occupied = TcpListener::bind(addr)?;
        let snapshot = Snapshot::read(&server).await;
        rt.update(|s, _| s.refresh(snapshot));
        click(&mut rt, "pause");
        let result = commands.try_recv()?.apply(&server).await;
        let snapshot = Snapshot::read(&server).await;
        rt.update(|s, _| {
            s.refresh(snapshot);
            s.finish(result)
        });
        rt.frame(0.02);
        assert!(rt.state.failure.is_some());
        assert!(server.is_paused().await);
        drop(occupied);
        click(&mut rt, "retry");
        let resume = commands.try_recv().expect("retry resume");
        assert_eq!(resume, Command::Pause(false));
        resume.apply(&server).await?;
        let snapshot = Snapshot::read(&server).await;
        rt.update(|s, _| {
            s.refresh(snapshot);
            s.finish(Ok(()))
        });
        rt.frame(0.02);
        assert!(rt.state.failure.is_none());
        assert_eq!(server.local_addr().await, Some(addr));
        server.shutdown().await;
        Ok(())
    }

    #[test]
    #[ignore = "manual visual check"]
    fn port_snapshot() {
        let (mut state, _) = sample();
        state.server = None;
        state.failure = Some(
            anyhow::Error::new(std::io::Error::from(std::io::ErrorKind::AddrInUse)).context(
                minimoon_media_server::server::BindError {
                    port: 41325,
                    kind: std::io::ErrorKind::AddrInUse,
                },
            ),
        );
        rune::App::new(rune::AppSpec::without_init(TITLE, (780., 420.), view))
            .with_state(state)
            .chrome(CHROME)
            .args([
                "--chrome".into(),
                "--snap".into(),
                std::env::temp_dir()
                    .join("minimoon-port.png")
                    .display()
                    .to_string(),
                "--scale".into(),
                "1".into(),
            ])
            .try_run()
            .unwrap();
    }
}
