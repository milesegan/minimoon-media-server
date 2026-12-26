//! Center & Right bays of the Nocturne Broadcast Deck: shared folders, devices, and pairing plates.
use super::*;
use crate::{display_path, Playing};
use minimoon_media_server::{
    library::{IndexActivity, NOT_INDEXED_YET},
    settings::PairedDevice,
    volume::Unavailable,
};
use rune::{Pixels, SurfaceFit};
use std::path::{Component, Path};

const COVER: f32 = 38.;
/// How far each cover peeks past the one in front of it.
const PEEK: f32 = 5.;
const ROW: f32 = 58.;
/// With fewer folders there's room to show the drop target underneath.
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

/// Compact cover stack when album/film art is available.
fn cover_stack(covers: &[Pixels], look: Look) -> El {
    let mut stack = el().size(COVER + 2. * PEEK, COVER).a11y_hidden();
    for (behind, cover) in covers.iter().take(3).enumerate().rev() {
        let inset = behind as f32 * 4.;
        let size = COVER - 2. * inset;
        let left = COVER + behind as f32 * PEEK - size;
        stack = stack.child(
            look.small_tile(el().size(size, size).radius(6.))
                .absolute(left, inset)
                .child(
                    el().size(size, size)
                        .clip_rounded(6.)
                        .pixels_fit(cover, SurfaceFit::Fill)
                        .border(1., look.rim()),
                ),
        );
    }
    stack
}

/// Right-aligned item counts for a folder row.
fn counts(f: &SharedFolderStatus, look: Look, l: Locale) -> El {
    let mut lines = Vec::new();
    if f.songs > 0 {
        lines.push(l.songs(f.songs))
    }
    if f.videos > 0 {
        lines.push(l.videos(f.videos))
    }
    col().children(lines.into_iter().map(|line| {
        row().w_full().child(spacer()).child(
            text(line)
                .font(figures(TextStyle::new(12., 500.).lh(16.)))
                .color(if f.unavailable.is_some() {
                    look.dim
                } else {
                    look.ink2
                }),
        )
    }))
}

fn folder(s: &State, v: &Snapshot, f: &SharedFolderStatus, look: Look, l: Locale) -> El {
    let id = f.id;
    let offline = f.unavailable.is_some();
    let prog = progress(f);
    let (status, warn) = folder_status(f, l);
    let covers = v.art.get(&id).map_or(&[][..], |art| &art.covers);

    let dot_color = if offline || v.paused {
        look.dim
    } else if warn || prog.is_some() {
        look.warn
    } else {
        look.sharing
    };

    // Show sleek cover stack if art exists, otherwise a crisp non-boxy status dot.
    let leading = if !covers.is_empty() {
        let mut face = cover_stack(covers, look);
        if offline {
            face = face.opacity(0.45).grayscale(1.);
        } else if v.paused {
            face = face.opacity(0.45).saturate(0.6);
        }
        let mut art = el().size(COVER + 2. * PEEK, COVER).child(face);
        if warn {
            art = art.child(
                el().absolute(-3., -3.)
                    .size(10., 10.)
                    .radius(5.)
                    .fill(look.gold)
                    .border(1.5, look.main),
            );
        }
        art
    } else {
        row()
            .size(14., 14.)
            .center()
            .a11y_hidden()
            .child(el().size(7., 7.).radius(3.5).fill(dot_color))
    };

    let ink = if warn || prog.is_some() {
        look.warn
    } else {
        look.dim
    };
    let mut second = detail(status.clone(), ink)
        .key(format!("status-{id}"))
        .truncate()
        .help_when_truncated(status.clone());
    if !offline && f.unreadable + f.scan_errors.len() > 0 && prog.is_none() {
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
    let words = col()
        .grow(1.)
        .shrink()
        .min_w(0.)
        .gap(1.)
        .child(
            text(name.clone())
                .font(NAME)
                .color(if offline { look.ink2 } else { look.ink })
                .truncate()
                .help_when_truncated(name.clone()),
        )
        .child(second);

    let main_row = row()
        .w_full()
        .h(ROW)
        .px(16.)
        .gap(12.)
        .center_y()
        .hover(look.tint)
        .child(leading.help(shown))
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
        ));

    let mut container = col()
        .key(id.to_string())
        .w_full()
        .border_sides([0., 0., 1., 0.], look.line)
        .child(main_row);

    // Flush 2px hairline gold progress bar along the bottom edge while indexing.
    if let Some((done, total)) = prog {
        let share = (done as f32 / total.max(1) as f32).clamp(0.02, 1.);
        container = container.child(
            row()
                .w_full()
                .h(2.5)
                .fill(look.line)
                .role("progressbar")
                .label(status)
                .child(el().grow(share).h(2.5).fill(look.warn))
                .child(el().grow(1. - share)),
        );
    }

    container
}

fn folders(s: &State, v: &Snapshot, look: Look, l: Locale) -> El {
    let mut list = col().w_full();
    if v.paused {
        list = list.opacity(0.68);
    }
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
                .mx(16.)
                .my(12.)
                .h(48.)
                .px(14.)
                .gap(10.)
                .radius(8.)
                .center_y()
                .border(1., look.dash)
                .border_dash(4., 4.)
                .hover(look.tint)
                .on_press(|_: &mut State, tx: &mut Tx| add_folder(tx))
                .child(icon(&icons::PLUS, 14.).color(look.ink2))
                .child(
                    col()
                        .shrink()
                        .min_w(0.)
                        .child(detail(l.drop_here(), look.ink2).truncate())
                        .child(detail(l.or_choose(), look.dim).truncate()),
                ),
        );
    }

    let heading_text = if v.folders.len() > ROOMY {
        format!("{} · {:02}", l.folders(), v.folders.len())
    } else {
        l.folders().into()
    };
    let rescan_btn = row()
        .key("quick-rescan")
        .role("button")
        .label(l.look_for_new())
        .help(l.look_for_new())
        .focusable(true)
        .disabled(s.pending.is_some())
        .size(26., 26.)
        .center()
        .radius(6.)
        .hover(look.tint)
        .press(look.line)
        .on_press(|s: &mut State, _: &mut Tx| s.send(Command::Rescan(None)))
        .child(icon(&icons::REFRESH, 14.).color(look.ink2));

    let bar = head(heading_text, look).child(rescan_btn).child(adder(
        "add",
        l.add_folder(),
        look,
        |_, tx| add_folder(tx),
    ));

    let hint = if v.folders.len() < ROOMY {
        l.files_stay()
    } else {
        l.can_drop()
    };

    main_section(l.folders(), look)
        .key("folders")
        .child(bar)
        .child(middle("folder-list", list))
        .child(spacer())
        .child(notice(s, look, note(hint, look)))
}

fn device_row(
    name: String,
    detail_line: String,
    playing: Option<&Playing>,
    look: Look,
    still: bool,
) -> El {
    let leading = match playing.and_then(|p| p.art.as_ref()) {
        Some(art) => look
            .small_tile(el().size(34., 34.).radius(6.))
            .a11y_hidden()
            .child(
                el().size(34., 34.)
                    .clip_rounded(6.)
                    .pixels_fit(art, SurfaceFit::Fill)
                    .border(1., look.rim()),
            ),
        None => row().size(12., 12.).center().a11y_hidden().child(
            el().size(6.5, 6.5).radius(3.25).fill(if playing.is_some() {
                look.sharing
            } else {
                look.line
            }),
        ),
    };
    let ink = if playing.is_some() {
        look.live
    } else {
        look.dim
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
        .min_h(48.)
        .px(16.)
        .py(6.)
        .center_y()
        .gap(10.)
        .hover(look.tint)
        .border_sides([0., 0., 1., 0.], look.line)
        .child(leading)
        .child(
            col()
                .grow(1.)
                .shrink()
                .min_w(0.)
                .gap(1.)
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
    device_row(
        d.client_name.clone(),
        match playing {
            Some(p) => l.playing(&p.title),
            None => l.app_on(&d.app, &d.platform),
        },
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

/// Solid moonlight-gold pairing plate mounted at the top of the Right Bay.
fn pairing_plate(p: &Pairing, waiting: &[Pairing], look: Look, l: Locale) -> El {
    let r = &p.request;
    let id = r.pairing_id.clone();
    let title = l.wants_to_connect(&r.client_name);
    let (left, fraction) = p.left();
    let on = look.on_gold;
    let subtle = on.alpha(0.72);
    let bar_w = SIDE - 32.;

    let dismiss_btn = row()
        .key("dismiss")
        .role("button")
        .label(l.dismiss_code())
        .help(l.not_yours())
        .focusable(true)
        .h(22.)
        .px(7.)
        .center()
        .radius(5.)
        .fill(on.alpha(0.11))
        .hover(on.alpha(0.19))
        .press(on.alpha(0.28))
        .on_press(move |s: &mut State, _: &mut Tx| s.dismiss_code(&id))
        .child(
            text(l.dismiss_code())
                .font(TextStyle::new(11., 650.).lh(14.))
                .color(on),
        );

    let mut plate = col()
        .key(r.pairing_id.clone())
        .role("alert")
        .w_full()
        .px(16.)
        .pt(10.)
        .pb(12.)
        .gap(4.)
        .fill(look.gold)
        .border_sides([0., 0., 1., 0.], on.alpha(0.18))
        .child(
            row()
                .w_full()
                .center_y()
                .gap(8.)
                .child(
                    text(left)
                        .font(figures(TextStyle::new(11., 700.).tracking(0.6).lh(14.)))
                        .color(subtle)
                        .grow(1.)
                        .shrink()
                        .truncate(),
                )
                .child(dismiss_btn),
        )
        .child(
            col()
                .w_full()
                .child(
                    text(title)
                        .font(TextStyle::new(13., 700.).lh(17.))
                        .color(on)
                        .truncate(),
                )
                .child(
                    text(l.enter_code_in(&r.app))
                        .font(TextStyle::new(11.5, 500.).lh(15.))
                        .color(subtle)
                        .truncate(),
                ),
        )
        .child(
            text(split_code(&r.code))
                .role("img")
                .label(l.code_label(&r.code))
                .font(figures(TextStyle::new(28., 800.).tracking(2.2).lh(31.)))
                .color(on)
                .mt(1.),
        )
        .child(
            el().w_full()
                .h(3.)
                .mt(2.)
                .clip_rounded(1.5)
                .fill(on.alpha(0.18))
                .a11y_hidden()
                .child(
                    el().absolute(0., 0.)
                        .size(bar_w * fraction, 3.)
                        .radius(1.5)
                        .fill(on),
                ),
        );

    for other in waiting.iter().take(2) {
        plate = plate.child(
            row()
                .w_full()
                .pt(6.)
                .mt(2.)
                .gap(8.)
                .border_sides([1., 0., 0., 0.], on.alpha(0.14))
                .child(
                    text(other.request.client_name.clone())
                        .font(TextStyle::new(12., 600.).lh(16.))
                        .color(on)
                        .grow(1.)
                        .shrink()
                        .truncate(),
                )
                .child(
                    text(split_code(&other.request.code))
                        .font(figures(TextStyle::new(13., 750.).tracking(1.2).lh(16.)))
                        .color(on),
                ),
        );
    }

    plate
}

fn side(s: &State, v: &Snapshot, look: Look, still: bool, l: Locale) -> El {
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
    if (nobody || s.connect_open) && s.pairings.is_empty() {
        return connect(s, v, !nobody, look, l);
    }

    let mut list = col().w_full();
    if v.paused {
        list = list.opacity(0.65);
    }
    for d in &v.devices {
        list = list.child(paired(s, v, d, look, still, l));
    }
    for p in strangers {
        let address = p.address.map(|a| a.to_string()).unwrap_or_default();
        list = list.child(device_row(
            l.device_at(address),
            l.playing(&p.title),
            Some(p),
            look,
            still,
        ));
    }

    let mut bay = side_section(l.devices(), look).key("devices");
    if let Some(pairing) = s.code() {
        bay = bay.child(pairing_plate(pairing, &s.pairings[1..], look, l));
    }

    let header_title = if !v.devices.is_empty() {
        format!("{} · {:02}", l.devices(), v.devices.len())
    } else {
        l.devices().into()
    };

    let mut devices_head = head(header_title, look);
    if s.pairings.is_empty() {
        devices_head = devices_head.child(adder("connect", l.connect_button(), look, |s, _| {
            s.connect_open = true
        }));
    }

    bay.child(devices_head)
        .child(ask_code_row(v, look, l))
        .child(middle("device-list", list))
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
        .child(detail(hint, look.ink2).wrap().mt(4.))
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
                    Kind::Danger,
                    look,
                    move |s, _| s.send(Command::Revoke(id.clone())),
                )),
        )
}

fn ask_code_row(v: &Snapshot, look: Look, l: Locale) -> El {
    let on = v.pairing;
    row()
        .w_full()
        .px(16.)
        .py(8.)
        .center_y()
        .gap(10.)
        .border_sides([0., 0., 1., 0.], look.line)
        .child(
            col()
                .grow(1.)
                .shrink()
                .min_w(0.)
                .gap(1.)
                .child(
                    text(l.ask_code())
                        .font(TextStyle::new(12.5, 600.).lh(17.))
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
                        look.dim,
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
        .px(16.)
        .py(11.)
        .center_y()
        .gap(11.)
        .border_sides([0., 0., 1., 0.], look.line)
        .child(
            row()
                .size(22., 22.)
                .radius(11.)
                .center()
                .fill(look.tint)
                .child(
                    text(n.to_string())
                        .font(figures(TextStyle::new(11.5, 700.).lh(14.)))
                        .color(look.accent),
                ),
        )
        .child(lines(title, hint, look))
}

fn connect(s: &State, v: &Snapshot, closes: bool, look: Look, l: Locale) -> El {
    let mut title = head(l.connect_device(), look);
    if closes {
        title = title.child(
            button("connect-done", l.done(), Kind::Raised, look, |s, _| {
                s.connect_open = false
            })
            .h(24.)
            .px(9.),
        );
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
                .w_full()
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
                        .child(detail(l.type_this(), look.dim).wrap())
                        .child(
                            text(address.clone())
                                .key("address")
                                .font(figures(TextStyle::new(13., 600.).lh(18.)))
                                .color(look.ink)
                                .selectable(true),
                        ),
                )
                .child(copy_button(s, "copy", address, look, l)),
        );
    }
    section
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
                    button("save", l.save(), Kind::Primary, look, save)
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
                    .font(TextStyle::new(13., 600.).lh(18.))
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
        .child(detail(l.rest_is_shared(&f.name), look.ink2).wrap().mt(2.))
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
                    Kind::Primary,
                    look,
                    |s, _| s.files_open = None,
                )),
        )
}
