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
use std::{
    path::PathBuf,
    time::{Instant, SystemTime, UNIX_EPOCH},
};
use tokio::sync::mpsc::UnboundedSender;
use uuid::Uuid;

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
    pub update: Option<semver::Version>,
    pub checking: bool,
    pub message: Option<String>,
    pending: Option<Command>,
    confirm: Option<Command>,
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

    pub fn refresh(&mut self, server: Snapshot, tx: &mut Tx) {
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
        if self
            .server
            .as_ref()
            .is_none_or(|old| old.name != server.name)
        {
            tx.set_title(format!("{} – {TITLE}", server.name))
        }
        // A poll or an earlier save must not replace edits made since submission.
        let saved = match &self.pending {
            Some(Command::Name(submitted)) => {
                self.name.text == *submitted
                    && submitted.trim() == server.custom_name.as_deref().unwrap_or_default()
            }
            _ => false,
        };
        if self.server.is_none() || saved {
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
    if matches!(
        key,
        "data" | "reindex" | "rescan-all" | "updates" | "rename" | "open" | "rescan" | "remove"
    ) {
        control = control
            .fill(color.alpha(0.))
            .hover(color.alpha(0.09))
            .px(7.);
    }
    let glyph = match key {
        "add" => Some(&icons::PLUS),
        "pause" => Some(if label == current().pause_sharing() {
            &icons::PAUSE
        } else {
            &icons::PLAY
        }),
        "rescan-all" => Some(&icons::REFRESH),
        "reindex" => Some(&icons::INDEX),
        "data" => Some(&icons::FOLDER),
        "updates" => Some(&icons::UPDATE),
        _ => None,
    };
    if let Some(glyph) = glyph {
        control = control.child(icon(glyph, 15.).color(color));
    }
    control.child(
        text(label.to_owned())
            .font(TextStyle::new(12., 550.))
            .color(color),
    )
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
fn section_heading(title: &str, glyph: &'static rune::Icon, t: Theme, accent: Color) -> El {
    row()
        .center_y()
        .gap(9.)
        .child(icon(glyph, 20.).color(accent))
        .child(heading(title, t))
}

fn info(title: &str, detail: &str, t: Theme) -> El {
    col()
        .grow(1.)
        .shrink()
        .min_w(0.)
        .gap(4.)
        .child(
            text(title.to_owned())
                .font(type_::TITLE)
                .wrap_anywhere()
                .color(t.text),
        )
        .child(
            text(detail.to_owned())
                .font(type_::BODY)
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
            .size(38., 22.)
            .radius(11.)
            .fill(if on {
                Color::srgb(0x6260db)
            } else {
                t.control_off
            })
            .motion(tok::motion::SNAPPY)
            .on_press(move |s: &mut State| s.send(command(!on)))
            .child(
                el().key("knob")
                    .size(18., 18.)
                    .radius(9.)
                    .fill(t.knob)
                    .absolute(if on { 18. } else { 2. }, 2.),
            ),
    )
}

fn header(s: &State, v: &Snapshot) -> El {
    let l = current();
    let navy = Color::srgb(0x1c2144);
    let white = Color::srgb(0xffffff);
    let cream = Color::srgb(0xffe7af);
    let muted = Color::srgb(0xcdd2f3);
    let paused = v.paused;
    let mut top = line()
        .gap(15.)
        .child(icon(&icons::MOON, 42.).color(cream))
        .child(
            col()
                .grow(1.)
                .shrink()
                .min_w(0.)
                .gap(4.)
                .child(
                    text(v.name.clone())
                        .font(TextStyle::new(22., 650.))
                        .color(white)
                        .wrap_anywhere()
                        .max_lines(2),
                )
                .child(
                    row()
                        .center_y()
                        .gap(6.)
                        .child(el().size(7., 7.).radius(4.).fill(if paused {
                            cream
                        } else {
                            Color::srgb(0x73dfb2)
                        }))
                        .child(
                            text(if paused { l.paused() } else { l.sharing() })
                                .font(type_::BODY)
                                .color(muted),
                        ),
                ),
        );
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
                white,
                move |s, _| s.send(Command::Pause(!paused)),
            )
            .disabled(s.pending.is_some())
            .h(33.)
            .px(13.)
            .border(1., white.alpha(0.19))
            .fill(white.alpha(0.12)),
        );
    }
    let figure = |label: &str, value: String, copy: Option<bool>| {
        let mut data = row()
            .center_y()
            .gap(7.)
            .child(text(value).font(TextStyle::new(15., 550.)).color(white));
        if let Some(copied) = copy {
            data = data
                .child(icon(if copied { &icons::CHECK } else { &icons::COPY }, 15.).color(muted));
        }
        col()
            .grow(1.)
            .gap(4.)
            .child(text(label.to_owned()).font(type_::LABEL).color(muted))
            .child(data)
    };
    let address = if let Some(url) = &v.address {
        let url = url.clone();
        let copied = s.copied.is_some_and(|at| at.elapsed().as_secs() < 2);
        figure(
            l.address(),
            url.trim_start_matches("http://").into(),
            Some(copied),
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
        .radius(16.)
        .linear_gradient(
            1.15,
            [
                (0., navy),
                (0.65, Color::srgb(0x303467)),
                (1., Color::srgb(0x484484)),
            ],
        )
        .border(1., white.alpha(0.1))
        .px(22.)
        .py(18.)
        .gap(14.)
        .child(top)
        .child(el().w_full().h(1.).fill(white.alpha(0.15)))
        .child(
            line()
                .child(address)
                .child(figure(l.playing_now(), streams, None))
                .child(figure(l.library(), files, None)),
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
    let mut field = row()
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
    if id.is_some() {
        field = field.child(button("cancel", l.cancel(), t.text, |s, _| s.rename = None))
    }
    field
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

fn folders(s: &State, v: &Snapshot, t: Theme, accent: Color, danger: Color) -> El {
    let l = current();
    let mut section = panel(t).child(
        line()
            .child(section_heading(l.folders(), &icons::FOLDER, t, accent))
            .child(spacer())
            .child(
                button("add", l.add_folder(), Color::srgb(0xffffff), |_, tx| {
                    tx.open_folder(
                        Default::default(),
                        |s: &mut State, result, _| match result {
                            Ok(Some(path)) => s.send(Command::Add(path)),
                            Ok(None) => {}
                            Err(e) => s.error = Some(e.to_string()),
                        },
                    )
                })
                .h(31.)
                .px(12.)
                .fill(Color::srgb(0x5954ca))
                .hover_fill(Color::srgb(0x6c66dc))
                .press_fill(Color::srgb(0x4945ae)),
            ),
    );
    if v.folders.is_empty() {
        section = section.child(info(l.empty_title(), l.folder_hint(), t))
    }
    for f in &v.folders {
        let id = f.id;
        let path = f.path.clone();
        let name = f.name.clone();
        let remove = Command::Remove(id);
        let mut item = col()
            .key(id.to_string())
            .gap(8.)
            .child(el().w_full().h(1.).fill(t.card_border))
            .child(
                line()
                    .child(info(&name, &display_path(&path).display().to_string(), t))
                    .child(
                        text(folder_status(f))
                            .font(type_::LABEL)
                            .wrap_anywhere()
                            .max_w(290.)
                            .color(if f.available {
                                accent
                            } else {
                                t.text_secondary
                            }),
                    ),
            );
        let actions = if s.confirm.as_ref() == Some(&remove) {
            confirm(
                l.stop_sharing_message(&name),
                l.stop_sharing_ok(),
                remove,
                t,
            )
        } else if s.rename == Some(id) {
            editor(s, Some(id), t, accent)
        } else {
            let mut actions = line();
            if f.removable {
                actions = actions.child(
                    text(l.removable_drive())
                        .color(t.text_secondary)
                        .font(type_::LABEL),
                )
            }
            actions
                .child(spacer())
                .child(button("rename", l.rename(), accent, move |s, tx| {
                    s.rename = Some(id);
                    s.folder_name = TextEdit::new(name.clone());
                    tx.focus_when_shown("folder-name", true)
                }))
                .child(button("rescan", l.rescan(), accent, move |s, _| {
                    s.send(Command::Rescan(Some(id)))
                }))
                .child(button("open", l.open_folder(), accent, move |s, _| {
                    s.send(Command::Open(path.clone()))
                }))
                .child(button("remove", l.stop_sharing(), danger, move |s, _| {
                    s.confirm = Some(remove.clone())
                }))
        };
        item = item.child(actions);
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
    let mut section = panel(t)
        .child(section_heading(l.devices(), &icons::DEVICES, t, accent))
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
            line()
                .child(info(
                    &d.client_name,
                    &format!("{} · {} · {}", d.app, d.platform, l.paired(d.paired_at)),
                    t,
                ))
                .child(button("revoke", l.revoke(), accent, move |s, _| {
                    s.confirm = Some(revoke.clone())
                }))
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

pub fn view(s: &State, cx: &mut Cx<State>) -> El {
    let l = current();
    let dark = cx.system_dark();
    let t = Theme {
        bg: Color::srgb(if dark { 0x13141b } else { 0xf3f4f9 }),
        card: Color::srgb(if dark { 0x1e202a } else { 0xffffff }),
        card_border: Color::srgb(if dark { 0x30323e } else { 0xe1e3ed }),
        text: Color::srgb(if dark { 0xf3f4fc } else { 0x202237 }),
        text_secondary: Color::srgb(if dark { 0xb1b5c9 } else { 0x62687d }),
        ..tok::theme(dark)
    };
    let accent = Color::srgb(if dark { 0xb1afff } else { 0x4946bc });
    let danger = Color::srgb(if dark { 0xff9b9b } else { 0xb63944 });
    let mut page = col().w_full().px(20.).py(18.).gap(13.);
    if let Some(e) = s.error.as_ref().or(s.message.as_ref()) {
        page = page.child(
            line()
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
    } else if let Some(version) = &s.update {
        page = page.child(
            line()
                .key("notice")
                .child(heading(&format!("{TITLE} {version}"), t))
                .child(spacer())
                .child(button("release", l.releases(), accent, |s, tx| {
                    if let Err(e) = tx.open_url(crate::updates::RELEASES) {
                        s.error = Some(e.to_string())
                    }
                }))
                .child(button("dismiss-update", l.dismiss(), t.text, |s, _| {
                    s.update = None
                })),
        );
    }
    let mut footer = line().gap(4.);
    if let Some(v) = &s.server {
        page = page.child(header(s, v));
        if let Some(failure) = &s.failure {
            page = page.child(failure_panel(s, failure, t, danger));
        } else if v.paused {
            page = page.child(
                text(l.paused_detail())
                    .key("paused-detail")
                    .font(type_::BODY)
                    .color(t.text_secondary)
                    .wrap(),
            )
        }
        for p in &s.pairings {
            let r = &p.request;
            let id = r.pairing_id.clone();
            let secs = p
                .expires
                .saturating_duration_since(Instant::now())
                .as_secs();
            page = page.child(
                panel(t).key(id.clone()).child(
                    line()
                        .child(info(&r.client_name, &l.instruction(&r.app, &r.platform), t))
                        .child(
                            text(r.code.clone())
                                .font(TextStyle::new(24., 650.))
                                .color(accent),
                        )
                        .child(
                            text(format!("{}:{:02}", secs / 60, secs % 60))
                                .font(type_::BODY)
                                .color(t.text_secondary),
                        )
                        .child(button("dismiss", l.dismiss(), accent, move |s, _| {
                            s.pairings.retain(|p| p.request.pairing_id != id)
                        })),
                ),
            );
        }
        page = page
            .child(folders(s, v, t, accent, danger).key("folders"))
            .child(devices(s, v, t, accent).key("devices"))
            .child(
                panel(t)
                    .key("server")
                    .child(section_heading(l.server(), &icons::SERVER, t, accent))
                    .child(
                        line()
                            .child(info(l.name_label(), l.name_hint(), t))
                            .child(editor(s, None, t, accent)),
                    )
                    .child(el().w_full().h(1.).fill(t.card_border))
                    .child(toggle(
                        "awake",
                        l.keep_awake_title(),
                        l.keep_awake_hint(),
                        v.awake,
                        t,
                        Command::Awake,
                    )),
            );
        footer = footer
            .child(button("rescan-all", l.rescan_all(), t.text, |s, _| {
                s.send(Command::Rescan(None))
            }))
            .child(button("reindex", l.reindex_everything(), t.text, |s, _| {
                s.send(Command::Reindex)
            }));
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
    // Leave space for longer translated button labels at the minimum width.
    if s.server.is_some() && cx.window_width() < 900. && l != crate::i18n::Locale::En {
        page = page.child(footer.key("maintenance"));
        footer = line().gap(4.);
    }
    footer = footer
        .child(button("data", l.show_data_folder(), t.text, |s, _| {
            s.send(Command::Open(s.data_dir.clone()))
        }))
        .child(spacer())
        .child(button(
            "updates",
            if s.checking {
                "…"
            } else {
                l.check_for_updates()
            },
            accent,
            |s, _| {
                if !s.checking && s.commands.send(Command::Check).is_ok() {
                    s.checking = true;
                    s.error = None;
                    s.message = None;
                }
            },
        ))
        .child(
            text(env!("CARGO_PKG_VERSION"))
                .color(t.text_secondary)
                .font(type_::LABEL),
        );
    // Let Rune measure the natural height. The scroller shrinks only at the display
    // limit or when the system owns the window size.
    let root = col()
        .key("root")
        .w_full()
        .fill(t.bg)
        .pt(cx.full_screen_top_inset());
    let root = if cx.is_full_screen() || cx.is_maximized() {
        root.h(cx.window_height())
    } else {
        root.max_h(s.height_limit)
    };
    root.child(
        page.child(footer.key("footer"))
            .key("page")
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
        let folder = rt.content_height();
        assert!(
            normal > 440. && pairing > normal && folder > normal,
            "{normal} {pairing} {folder}"
        );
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
        rt.state.server = None;
        assert!(rt.content_height() < 520.);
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
        for inset in [48., 0.] {
            rt.set_full_screen_top_inset(inset);
            // Rune animates layout changes, including window inset changes.
            for _ in 0..60 {
                rt.frame(1. / 60.);
            }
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
        state.refresh(server, &mut Tx::default());
        state.finish(Ok(()));
        assert_eq!(state.name.text, "Studio B");
    }

    #[test]
    fn removing_a_folder_requires_confirmation() {
        let (mut state, mut commands) = sample();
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
            rt.frame(0.02);
            let (x, y) = rt.find(key).unwrap();
            rt.pointer_down(x, y);
            rt.pointer_up(x, y);
            rt.frame(0.02);
        };
        click("remove");
        assert!(commands.try_recv().is_err());
        click("cancel");
        assert!(commands.try_recv().is_err());
        click("remove");
        click("confirm");
        assert_eq!(commands.try_recv().unwrap(), Command::Remove(Uuid::nil()));
    }

    #[test]
    fn pairing_deduplicates_and_expires() {
        let (mut state, _) = sample();
        state.pair(request());
        state.pair(request());
        assert_eq!(state.pairings.len(), 1);
        state.pairings[0].expires = Instant::now();
        let server = state.server.take().unwrap();
        state.refresh(server, &mut Tx::default());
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
        state.server.as_mut().unwrap().folders.push(music());
        state.name = TextEdit::new("Living Room");
        state.pair(request());
        rune::App::new(rune::AppSpec::without_init(TITLE, (780., 820.), view))
            .with_state(state)
            .chrome(rune::Chrome {
                full_size_content: false,
                ..Default::default()
            })
            .args([
                "--snap".into(),
                std::env::temp_dir()
                    .join("minimoon.png")
                    .display()
                    .to_string(),
                "--scale".into(),
                "1".into(),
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
        rt.update(|s, tx| {
            s.refresh(snapshot, tx);
            s.finish(Ok(()))
        });
        rt.frame(0.02);
        assert!(rt.state.failure.is_none());
        assert_eq!(server.local_addr().await, Some(addr));

        server.set_paused(true).await?;
        let occupied = TcpListener::bind(addr)?;
        let snapshot = Snapshot::read(&server).await;
        rt.update(|s, tx| s.refresh(snapshot, tx));
        click(&mut rt, "pause");
        let result = commands.try_recv()?.apply(&server).await;
        let snapshot = Snapshot::read(&server).await;
        rt.update(|s, tx| {
            s.refresh(snapshot, tx);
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
        rt.update(|s, tx| {
            s.refresh(snapshot, tx);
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
            .chrome(rune::Chrome {
                full_size_content: false,
                ..Default::default()
            })
            .args([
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
