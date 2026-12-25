//! The everyday view: the shared folders, and the devices that play them.
use super::*;
use crate::{display_path, Playing};
use minimoon_media_server::{
    library::{IndexActivity, NOT_INDEXED_YET},
    settings::PairedDevice,
    volume::Unavailable,
};
use rune::{Icon, Pixels, SurfaceFit};
use std::path::{Component, Path};

const COVER: f32 = 52.;
/// How far each cover shows past the one in front of it.
const PEEK: f32 = 8.;
const ROW: f32 = 72.;
/// With fewer folders there's room to show where another would go.
const ROOMY: usize = 3;

pub fn home(s: &State, v: &Snapshot, look: Look, cx: &mut Cx<State>, l: Locale) -> (El, El) {
    (
        folders(s, v, look, l),
        side(s, v, look, cx.is_reduced_motion(), l),
    )
}

/// The drive an unavailable folder is on, when the drive is what's missing.
pub fn drive(f: &SharedFolderStatus) -> Option<String> {
    let gone = match &f.unavailable {
        Some(Unavailable::WrongVolume { .. }) => true,
        Some(Unavailable::Missing) => f.removable,
        _ => false,
    };
    if !gone {
        return None;
    }
    let mut parts = f.path.components().filter_map(|part| match part {
        Component::Normal(name) => Some(name.to_string_lossy().into_owned()),
        Component::Prefix(_) if cfg!(windows) => Some(
            display_path(&f.path)
                .components()
                .next()?
                .as_os_str()
                .to_string_lossy()
                .into_owned(),
        ),
        _ => None,
    });
    let first = parts.next()?;
    // Linux mounts drives under a folder named after the user.
    match first.as_str() {
        "Volumes" | "mnt" => parts.next(),
        "media" => parts.nth(1),
        "run" => parts.nth(2),
        _ => Some(first),
    }
}

/// The second choice when the first is too long to go under a folder's name.
fn shorter(words: String, otherwise: impl Into<String>) -> String {
    if words.chars().count() > 32 {
        otherwise.into()
    } else {
        words
    }
}

/// What a folder's second line says, and whether it needs attention.
pub fn folder_status(f: &SharedFolderStatus, l: Locale) -> (String, bool) {
    if let Some(reason) = &f.unavailable {
        let words = match (reason, drive(f)) {
            (_, Some(drive)) => shorter(l.plug_in(drive), l.unplugged()),
            (Unavailable::Missing | Unavailable::WrongVolume { .. }, None) => {
                l.folder_missing().into()
            }
            (Unavailable::Unreadable(_), None) => l.folder_unreadable().into(),
        };
        return (words, true);
    }
    if let Some((done, total)) = progress(f) {
        let (done, total) = (l.number(done), l.number(total));
        return (
            shorter(l.read_of(&done, &total), l.count_of(&done, &total)),
            false,
        );
    }
    if f.activity == IndexActivity::Listing && !f.indexed {
        return (l.looking().into(), false);
    }
    if !f.available {
        return match f.unavailable_reason.as_deref() {
            None | Some(NOT_INDEXED_YET) => (l.looking().into(), false),
            Some(_) => (l.folder_unreadable().into(), true),
        };
    }
    let bad = f.unreadable + f.scan_errors.len();
    if bad > 0 {
        return (
            shorter(l.unreadable_files(bad), l.unreadable_count(l.number(bad))),
            true,
        );
    }
    if f.songs + f.videos == 0 {
        return (l.empty_folder().into(), false);
    }
    (place(&f.path), false)
}

/// Where a folder is, with the home folder as `~` where that's the custom.
fn place(path: &Path) -> String {
    let home = dirs::home_dir().filter(|_| !cfg!(windows));
    match home.and_then(|home| path.strip_prefix(home).ok().map(Path::to_owned)) {
        Some(rest) if rest.as_os_str().is_empty() => "~".into(),
        Some(rest) => format!("~/{}", rest.display()),
        None => display_path(path).display().to_string(),
    }
}

fn progress(f: &SharedFolderStatus) -> Option<(usize, usize)> {
    match f.activity {
        IndexActivity::Reading { done, total } => Some((done, total)),
        IndexActivity::Idle if f.outdated > 0 => {
            let total = f.outdated.max(f.outdated_total);
            Some((total - f.outdated, total))
        }
        _ => None,
    }
}

/// A few of a folder's covers, one behind the other, or a sign for what's in it.
fn stack(f: &SharedFolderStatus, covers: &[Pixels], look: Look) -> El {
    let square = |size: f32| el().size(size, size).radius(8.);
    let mut stack = el().size(COVER + 2. * PEEK, COVER).a11y_hidden();
    if covers.is_empty() {
        let glyph = if f.videos > f.songs {
            &icons::VIDEO
        } else if f.songs > 0 {
            &icons::MUSIC
        } else {
            &icons::FOLDER
        };
        return stack.child(
            look.small_tile(square(COVER))
                .gradient(look.tile[0], look.tile[1])
                .border(1., look.rim())
                .center()
                .child(icon(glyph, 28.).color(look.tile_ink)),
        );
    }
    for (behind, cover) in covers.iter().take(3).enumerate().rev() {
        let inset = behind as f32 * 5.;
        let size = COVER - 2. * inset;
        // Each one ends `PEEK` past the one in front.
        let left = COVER + behind as f32 * PEEK - size;
        stack = stack.child(
            look.small_tile(square(size)).absolute(left, inset).child(
                el().size(size, size)
                    .clip_rounded(8.)
                    .pixels_fit(cover, SurfaceFit::Fill)
                    .border(1., look.rim()),
            ),
        );
    }
    stack
}

/// How much is in a folder: what someone looks for first.
fn counts(f: &SharedFolderStatus, look: Look, l: Locale) -> El {
    let mut lines = Vec::new();
    if f.songs > 0 {
        lines.push(l.songs(f.songs))
    }
    if f.videos > 0 {
        lines.push(l.videos(f.videos))
    }
    let style = if lines.len() > 1 { DETAIL } else { NAME };
    col().children(lines.into_iter().map(|line| {
        row()
            .w_full()
            .child(spacer())
            .child(
                text(line)
                    .font(figures(style))
                    .color(if f.unavailable.is_some() {
                        look.ink2
                    } else {
                        look.ink
                    }),
            )
    }))
}

fn folder(s: &State, v: &Snapshot, f: &SharedFolderStatus, look: Look, l: Locale) -> El {
    let id = f.id;
    let offline = f.unavailable.is_some();
    let (status, warn) = folder_status(f, l);
    let art = v.art.get(&id);
    let covers = art.map_or(&[][..], |art| &art.covers);
    let mut face = stack(f, covers, look);
    if offline {
        face = face.opacity(0.5).grayscale(1.);
    } else if v.paused {
        face = face.opacity(0.45).saturate(0.6);
    }
    let mut picture = el().size(COVER + 2. * PEEK, COVER).child(face);
    if warn {
        picture = picture.child(
            row()
                .absolute(-6., -6.)
                .size(20., 20.)
                .radius(10.)
                .center()
                .fill(Color::srgb(0xffcf63))
                .shadow(1., 4., Color::srgb(0x050710).alpha(0.45))
                .a11y_hidden()
                .child(
                    text("!")
                        .font(display(14., 20.))
                        .color(Color::srgb(0x2a1d00)),
                ),
        );
    }
    let ink = if warn { look.warn } else { look.ink2 };
    let mut second = detail(status.clone(), ink)
        .key(format!("status-{id}"))
        .truncate()
        .help_when_truncated(status.clone());
    if !offline && f.unreadable + f.scan_errors.len() > 0 && progress(f).is_none() {
        second = second
            .role("button")
            .label(status.clone())
            .focusable(true)
            .text_decoration(rune::TextDecoration::new(
                0..status.len(),
                rune::DecorationLine::Underline,
            ))
            .on_press(move |s: &mut State, _: &mut Tx| s.files_open = Some(id));
    }
    let path = f.path.clone();
    let name = f.name.clone();
    let shown = display_path(&f.path).display().to_string();
    let mut words = col()
        .grow(1.)
        .shrink()
        .min_w(0.)
        .child(
            text(name.clone())
                .font(NAME)
                .color(look.ink)
                .truncate()
                .help_when_truncated(name.clone()),
        )
        .child(second);
    if let Some((done, total)) = progress(f) {
        let share = (done as f32 / total.max(1) as f32).clamp(0., 1.);
        words = words.child(
            row()
                .w_full()
                .h(4.)
                .mt(5.)
                .clip_rounded(2.)
                .fill(look.line)
                .role("progressbar")
                .label(status.clone())
                .child(el().grow(share).h(4.).radius(2.).fill(look.ok))
                .child(el().grow(1. - share)),
        );
    }
    row()
        .key(id.to_string())
        .w_full()
        .h(ROW)
        .gap(14.)
        .center_y()
        .child(picture.help(shown))
        .child(words)
        .child(counts(f, look, l))
        .child(options(
            s,
            format!("folder-{id}"),
            &f.name,
            vec![
                ("rename", l.rename(), false),
                ("rescan", l.scan_changes(), false),
                ("open", l.show_in_files(), false),
                ("remove", l.stop_sharing(), true),
            ],
            look,
            move |s, pick, tx| match pick {
                "rename" => {
                    s.rename = Some(id);
                    s.folder_name = TextEdit::new(name.clone());
                    tx.focus_when_shown("folder-name", true)
                }
                "rescan" => s.send(Command::Rescan(Some(id))),
                "open" => s.send(Command::Open(path.clone())),
                "remove" => s.send(Command::Remove(id)),
                _ => {}
            },
        ))
}

fn folders(s: &State, v: &Snapshot, look: Look, l: Locale) -> El {
    let mut list = col().mt(-12.);
    for f in &v.folders {
        list = list.child(folder(s, v, f, look, l));
    }
    if v.folders.len() < ROOMY {
        list = list.child(
            row()
                .key("add-here")
                .role("button")
                .label(l.add_folder())
                .focusable(true)
                .w_full()
                .h(ROW - 12.)
                .my(6.)
                .px(14.)
                .gap(14.)
                .radius(10.)
                .center_y()
                .border(1.5, look.dash)
                .border_dash(5., 4.)
                .hover(look.tint)
                .on_press(|_: &mut State, tx: &mut Tx| add_folder(tx))
                .child(icon(&icons::ADD_FOLDER, 28.).color(look.ink2))
                .child(
                    col()
                        .child(detail(l.drop_here(), look.ink2))
                        .child(detail(l.or_choose(), look.ink2)),
                ),
        );
    }
    let mut title = head(l.folders(), look);
    if v.folders.len() > ROOMY {
        title = row()
            .w_full()
            .h(52.)
            .center_y()
            .gap(6.)
            .child(heading(l.folders(), look))
            .child(
                text(v.folders.len().to_string())
                    .font(display(18., 24.))
                    .color(look.ink2),
            )
            .child(spacer());
    }
    let hint = if v.folders.len() < ROOMY {
        l.files_stay()
    } else {
        l.can_drop()
    };
    main_section(l.folders())
        .key("folders")
        .child(title.child(adder("add", l.add_folder(), look, |_, tx| add_folder(tx))))
        .child(middle("folder-list", list))
        .child(spacer())
        .child(notice(s, look, note(hint, look)))
}

fn device_icon(name: &str, platform: &str) -> &'static Icon {
    let words = format!("{name} {platform}").to_lowercase();
    let has = |any: &[&str]| any.iter().any(|word| words.contains(word));
    if has(&["ipad", "tablet"]) {
        &icons::TABLET
    } else if has(&["tv", "mac", "windows", "linux"]) {
        &icons::TV
    } else {
        &icons::PHONE
    }
}

fn device(
    name: String,
    detail_line: String,
    glyph: &'static Icon,
    playing: Option<&Playing>,
    look: Look,
    still: bool,
) -> El {
    let picture = match playing.and_then(|p| p.art.as_ref()) {
        Some(art) => el()
            .size(48., 48.)
            .a11y_hidden()
            .child(
                look.small_tile(el().size(48., 48.).radius(8.)).child(
                    el().size(48., 48.)
                        .clip_rounded(8.)
                        .pixels_fit(art, SurfaceFit::Fill)
                        .border(1., look.rim()),
                ),
            )
            .child(
                row()
                    .absolute(30., 29.)
                    .size(26., 26.)
                    .radius(13.)
                    .center()
                    .fill(look.side)
                    .child(
                        row()
                            .size(22., 22.)
                            .radius(11.)
                            .center()
                            .fill(look.badge)
                            .child(icon(glyph, 15.).color(look.ink)),
                    ),
            ),
        None => tile(glyph, look),
    };
    let ink = if playing.is_some() {
        look.live
    } else {
        look.ink2
    };
    let mut second = row().w_full().center_y().gap(6.).child(
        detail(detail_line.clone(), ink)
            .shrink()
            .truncate()
            .help_when_truncated(detail_line),
    );
    if playing.is_some() {
        second = second.child(meter(ink, still));
    }
    row()
        .w_full()
        .h(72.)
        .center_y()
        .gap(13.)
        .child(picture)
        .child(
            col()
                .grow(1.)
                .shrink()
                .min_w(0.)
                .child(
                    text(name.clone())
                        .font(NAME)
                        .color(look.ink)
                        .truncate()
                        .help_when_truncated(name),
                )
                .child(second),
        )
}

fn paired(s: &State, v: &Snapshot, d: &PairedDevice, look: Look, still: bool, l: Locale) -> El {
    let playing = v
        .playing
        .iter()
        .find(|p| p.client.as_deref() == Some(&d.client_id));
    let id = d.client_id.clone();
    device(
        d.client_name.clone(),
        match playing {
            Some(p) => l.playing(&p.title),
            None => l.app_on(&d.app, &d.platform),
        },
        device_icon(&d.client_name, &d.platform),
        playing,
        look,
        still,
    )
    .key(id.clone())
    .child(options(
        s,
        format!("device-{id}"),
        &d.client_name,
        vec![("revoke", l.disconnect(), true)],
        look,
        move |s, pick, _| {
            if pick == "revoke" {
                s.disconnecting = Some(id.clone())
            }
        },
    ))
}

fn side(s: &State, v: &Snapshot, look: Look, still: bool, l: Locale) -> El {
    if let Some(pairing) = s.code() {
        return code(pairing, &s.pairings[1..], look, l);
    }
    let strangers: Vec<&Playing> = v
        .playing
        .iter()
        .filter(|p| {
            !v.devices
                .iter()
                .any(|d| p.client.as_deref() == Some(&d.client_id))
        })
        .collect();
    let nobody = v.devices.is_empty() && strangers.is_empty();
    if nobody || s.connect_open {
        return connect(s, v, !nobody, look, l);
    }
    let mut list = col().mt(-12.);
    if v.paused {
        list = list.opacity(0.68);
    }
    for d in &v.devices {
        list = list.child(paired(s, v, d, look, still, l));
    }
    for p in strangers {
        let address = p.address.map(|a| a.to_string()).unwrap_or_default();
        list = list.child(
            device(
                l.device_at(address),
                l.playing(&p.title),
                &icons::PHONE,
                Some(p),
                look,
                still,
            )
            .pr(5.),
        );
    }
    side_section(l.devices(), look)
        .key("devices")
        .child(
            head(l.devices(), look).child(adder("connect", l.connect_button(), look, |s, _| {
                s.connect_open = true
            })),
        )
        .child(middle("device-list", list))
        .child(spacer())
        .child(ask_code(v, look, l))
}

fn disconnect(v: &Snapshot, d: &PairedDevice, look: Look, l: Locale) -> El {
    let id = d.client_id.clone();
    let hint = if v.pairing {
        l.needs_new_code()
    } else {
        l.connects_without_code()
    };
    col()
        .w_full()
        .child(heading(l.disconnect_title(&d.client_name), look).wrap())
        .child(detail(hint, look.ink2).wrap())
        .child(
            row()
                .w_full()
                .mt(18.)
                .gap(8.)
                .child(spacer())
                .child(button("cancel", l.cancel(), Kind::Quiet, look, |s, _| {
                    s.disconnecting = None
                }))
                .child(button(
                    "confirm",
                    l.disconnect_ok(),
                    Kind::Raised,
                    look,
                    move |s, _| s.send(Command::Revoke(id.clone())),
                )),
        )
}

fn ask_code(v: &Snapshot, look: Look, l: Locale) -> El {
    let on = v.pairing;
    foot(look)
        .child(
            col()
                .grow(1.)
                .shrink()
                .min_w(0.)
                .child(
                    text(l.ask_code())
                        .font(TextStyle::new(14., 600.).lh(19.))
                        .color(look.ink)
                        .wrap(),
                )
                .child(
                    detail(
                        if on {
                            l.code_shown_here()
                        } else {
                            l.anyone_connects()
                        },
                        look.ink2,
                    )
                    .wrap(),
                ),
        )
        .child(switch("pairing", l.ask_code(), on, look, move |s, _| {
            s.send(Command::Pairing(!on))
        }))
}

/// The address to type into an app, without what a person wouldn't type.
pub fn address(v: &Snapshot) -> Option<String> {
    v.address
        .as_ref()
        .map(|url| url.trim_start_matches("http://").to_owned())
}

pub fn copy_button(s: &State, key: &str, what: String, look: Look, l: Locale) -> El {
    let label = if s.just_copied() {
        l.copied()
    } else {
        l.copy()
    };
    button(key, label, Kind::Raised, look, move |s, tx| {
        tx.copy(what.clone());
        s.copied = Some(Instant::now())
    })
}

/// A numbered step.
pub fn step(n: usize, title: String, hint: &str, look: Look) -> El {
    row()
        .w_full()
        .min_h(72.)
        .center_y()
        .gap(13.)
        .child(
            look.small_tile(
                row()
                    .size(30., 30.)
                    .radius(15.)
                    .center()
                    .gradient(look.tile[0], look.tile[1])
                    .border(1., look.rim())
                    .child(text(n.to_string()).font(display(16., 24.)).color(look.ink)),
            ),
        )
        .child(lines(title, hint, look))
}

fn connect(s: &State, v: &Snapshot, closes: bool, look: Look, l: Locale) -> El {
    let mut title = head(l.connect_device(), look);
    if closes {
        title = title.child(button(
            "connect-done",
            l.done(),
            Kind::Raised,
            look,
            |s, _| s.connect_open = false,
        ));
    }
    let last = if v.pairing {
        (l.step_code(), l.step_code_hint())
    } else {
        (l.step_play(), l.step_play_hint())
    };
    let mut section = side_section(l.connect_device(), look)
        .key("connect-panel")
        .child(title)
        .child(middle(
            "steps",
            col()
                .mt(-10.)
                .child(step(1, l.step_open().into(), l.step_open_hint(), look))
                .child(step(
                    2,
                    l.choose_server(&v.name),
                    l.step_choose_hint(),
                    look,
                ))
                .child(step(3, last.0.into(), last.1, look)),
        ));
    if let Some(address) = address(v) {
        section = section.child(spacer()).child(
            foot(look)
                .child(
                    col()
                        .grow(1.)
                        .shrink()
                        .min_w(0.)
                        .child(detail(l.type_this(), look.ink2).wrap())
                        .child(
                            text(address.clone())
                                .key("address")
                                .font(figures(TextStyle::new(14., 600.).lh(19.)))
                                .color(look.ink)
                                .selectable(true),
                        ),
                )
                .child(copy_button(s, "copy", address, look, l)),
        );
    }
    section
}

/// How much of a code's time is left, drawn.
pub fn countdown(fraction: f32, width: f32, look: Look) -> El {
    el().w_full()
        .h(4.)
        .clip_rounded(2.)
        .fill(look.line)
        .a11y_hidden()
        .child(
            el().absolute(0., 0.)
                .size(width * fraction, 4.)
                .radius(2.)
                .fill(look.ink2),
        )
}

fn code(p: &Pairing, waiting: &[Pairing], look: Look, l: Locale) -> El {
    let r = &p.request;
    let id = r.pairing_id.clone();
    let title = l.wants_to_connect(&r.client_name);
    let (left, fraction) = p.left();
    let mut middle = col()
        .grow(1.)
        .shrink()
        .min_h(0.)
        .w_full()
        .child(spacer())
        .child(
            text(l.enter_code_in(&r.app))
                .font(TextStyle::new(14., 400.).lh(20.))
                .color(look.ink2)
                .wrap(),
        )
        .child(spacer())
        .child(digits(
            &r.code,
            l.code_label(&r.code),
            (39., 62.),
            38.,
            look,
        ))
        .child(spacer())
        .child(countdown(fraction, SIDE - 40., look))
        .child(detail(left, look.ink2).mt(8.));
    // Somebody else asked first; their code still works.
    for other in waiting.iter().take(2) {
        middle = middle.child(
            row()
                .w_full()
                .mt(8.)
                .gap(8.)
                .child(
                    detail(other.request.client_name.clone(), look.ink)
                        .grow(1.)
                        .shrink()
                        .truncate(),
                )
                .child(
                    text(other.request.code.clone())
                        .font(figures(TextStyle::new(14., 600.).lh(18.).tracking(1.5)))
                        .color(look.ink),
                ),
        );
    }
    side_section(&title, look)
        .key(id.clone())
        .child(head(title, look).role("alert"))
        .child(middle.child(spacer()))
        .child(
            foot(look)
                .child(detail(l.not_yours(), look.ink2).grow(1.).shrink().wrap())
                .child(button(
                    "dismiss",
                    l.dismiss_code(),
                    Kind::Raised,
                    look,
                    move |s, _| s.dismiss_code(&id),
                )),
        )
}

/// The card over the window, if one is open.
pub fn dialogs(s: &State, look: Look, cx: &mut Cx<State>, l: Locale) -> Option<El> {
    let v = s.server.as_ref()?;
    let find = |id: Uuid| v.folders.iter().find(|f| f.id == id);
    if let Some(f) = s.rename.and_then(find) {
        return Some(dialog(rename(s, f, look, l), look, cx, |s| s.rename = None));
    }
    let leaving = s
        .disconnecting
        .as_ref()
        .and_then(|id| v.devices.iter().find(|d| d.client_id == *id));
    if let Some(d) = leaving {
        return Some(dialog(disconnect(v, d, look, l), look, cx, |s| {
            s.disconnecting = None
        }));
    }
    let f = s.files_open.and_then(find)?;
    Some(dialog(files(v, f, look, l), look, cx, |s| {
        s.files_open = None
    }))
}

fn rename(s: &State, f: &SharedFolderStatus, look: Look, l: Locale) -> El {
    let id = f.id;
    let save = move |s: &mut State, _: &mut Tx| {
        if !s.folder_name.text.trim().is_empty() {
            s.send(Command::Rename(id, s.folder_name.text.clone()));
        }
    };
    col()
        .w_full()
        .gap(14.)
        .child(heading(l.rename_title(&f.name), look).truncate())
        .child(
            pages::field(look).w_full().child(
                text_input(&s.folder_name, pages::INPUT)
                    .key("folder-name")
                    .label(l.folder_name_label())
                    .w_full()
                    .color(look.ink)
                    .on_edit(|s: &mut State| &mut s.folder_name)
                    .on_submit(save),
            ),
        )
        .child(
            row()
                .w_full()
                .gap(8.)
                .child(spacer())
                .child(button("cancel", l.cancel(), Kind::Quiet, look, |s, _| {
                    s.rename = None
                }))
                .child(
                    button("save", l.save(), Kind::Raised, look, save)
                        .disabled(s.folder_name.text.trim().is_empty()),
                ),
        )
}

fn files(v: &Snapshot, f: &SharedFolderStatus, look: Look, l: Locale) -> El {
    let unread = v.art.get(&f.id).map_or(&[][..], |art| &art.unreadable);
    let path = f.path.clone();
    let entry = |name: &str, why: &str| {
        col()
            .w_full()
            .py(8.)
            .border_sides([1., 0., 0., 0.], look.line)
            .child(
                text(name.to_owned())
                    .font(TextStyle::new(14., 600.).lh(20.))
                    .color(look.ink)
                    .wrap_anywhere(),
            )
            .child(detail(why, look.ink2).wrap_anywhere())
    };
    let mut list = col();
    for e in &f.scan_errors {
        list = list.child(entry(&e.path, &e.message));
    }
    for path in unread {
        list = list.child(entry(path, l.unreadable_file()));
    }
    col()
        .key("files")
        .w_full()
        .child(heading(l.couldnt_read(f.unreadable + f.scan_errors.len()), look).wrap())
        .child(detail(l.rest_is_shared(&f.name), look.ink2).wrap())
        .child(middle("file-list", list).mt(10.).mb(14.).max_h(260.))
        .child(
            row()
                .w_full()
                .gap(8.)
                .child(spacer())
                .child(button(
                    "show-files",
                    l.show_in_files(),
                    Kind::Raised,
                    look,
                    move |s, _| {
                        s.files_open = None;
                        s.send(Command::Open(path.clone()))
                    },
                ))
                .child(button(
                    "files-done",
                    l.done(),
                    Kind::Raised,
                    look,
                    |s, _| s.files_open = None,
                )),
        )
}
