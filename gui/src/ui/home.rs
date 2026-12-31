//! The folders, the devices, and new devices' codes.
use super::*;
use crate::{covers::Cover, display_path, Playing};
use minimoon_media_server::{
    library::{IndexActivity, NOT_INDEXED_YET},
    settings::PairedDevice,
    volume::Unavailable,
};
use rune::SurfaceFit;
use std::path::{Component, Path};

/// More folders than this get smaller rows, and a line that counts what's in them.
const FEW: usize = 4;

pub fn home(s: &State, v: &Snapshot, look: Look, cx: &mut Cx<State>, l: Locale) -> (El, El) {
    // Touch never hovers, so what hovering shows has to be there already.
    let touch = cx.hover_none();
    (
        folders(s, v, touch, look, l),
        side(s, v, touch, look, cx.is_reduced_motion(), l),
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
    (contents(f.songs, f.videos, l), false)
}

/// "212 songs and 48 videos"
fn contents(songs: usize, videos: usize, l: Locale) -> String {
    match (songs, videos) {
        (songs, 0) => l.songs(songs),
        (0, videos) => l.videos(videos),
        (songs, videos) => l.both(l.songs(songs), l.videos(videos)),
    }
}

/// Where a folder is, with the home folder as `~` where that's the custom.
pub fn place(path: &Path) -> String {
    let home = dirs::home_dir().filter(|_| !cfg!(windows));
    match home.and_then(|home| path.strip_prefix(home).ok().map(Path::to_owned)) {
        Some(rest) if rest.as_os_str().is_empty() => "~".into(),
        Some(rest) => format!("~/{}", rest.display()),
        None => display_path(path).display().to_string(),
    }
}

/// How much of a folder devices can get at.
pub fn share(f: &SharedFolderStatus) -> f32 {
    match progress(f) {
        _ if f.unavailable.is_some() => 0.,
        _ if f.available => 1.,
        Some((done, total)) => done as f32 / total.max(1) as f32,
        None => 0.,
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

const PROGRESS: f32 = 170.;
/// How far a list fades out where more of it is hidden.
const FADE_EDGE: f32 = 32.;
/// Beyond this a dialog's list of files scrolls.
const FILES: f32 = 260.;
/// The width of a folder's covers, large and small.
const FAN: f32 = COVER + 2. * S;
const FAN_SMALL: f32 = THUMB + 2. * XS;

/// The left, top and size of each cover in a stack, front to back, and how wide they are together.
/// The edges of those behind show evenly.
fn places(many: bool) -> ([(f32, f32, f32); 3], f32) {
    let (size, edge, width) = if many {
        (THUMB, XS, FAN_SMALL)
    } else {
        (COVER, S, FAN)
    };
    let place = |n: f32| {
        let smaller = size - 2. * n * (edge - HAIRLINE);
        (size + n * edge - smaller, (size - smaller) / 2., smaller)
    };
    ([place(0.), place(1.), place(2.)], width)
}

/// Stands in for the covers of a folder that has none.
fn blank_fan(name: &str, many: bool, look: Look) -> El {
    let (places, width) = places(many);
    let mut fan = el().size(width, places[0].2).a11y_hidden();
    for (n, (left, top, size)) in places.into_iter().enumerate().rev() {
        let tile = match n {
            0 => tile(size, name),
            depth => back_tile(size, name, depth),
        };
        fan = fan.child(look.lifted(tile).absolute(left, top));
    }
    fan
}

/// A few covers from the folder, each peeking out from behind the one in front. While they're
/// `asleep` their color fades, as slowly as the ring empties.
fn fan(covers: &[Cover], many: bool, asleep: bool, look: Look) -> El {
    let (places, width) = places(many);
    let mut fan = el().size(width, places[0].2).a11y_hidden();
    for (n, (cover, (left, top, size))) in covers.iter().zip(places).enumerate().rev() {
        let color = el()
            .key("awake")
            .absolute(0., 0.)
            .size(size, size)
            .clip_rounded(ROUND)
            .pixels_fit(&cover.awake, SurfaceFit::Fill)
            .border(HAIRLINE, look.rim())
            .opacity(if asleep { 0. } else { 1. })
            .motion(letters::FADE)
            .frame_motion(rune::Anim::INSTANT);
        fan = fan.child(
            picture(&cover.asleep, size, look)
                .key(format!("cover-{n}"))
                .child(color)
                .absolute(left, top),
        );
    }
    fan
}

fn folder(
    s: &State,
    v: &Snapshot,
    f: &SharedFolderStatus,
    touch: bool,
    look: Look,
    l: Locale,
) -> El {
    let id = f.id;
    let many = v.folders.len() > FEW;
    let offline = f.unavailable.is_some();
    let asleep = offline || v.paused;
    let prog = progress(f);
    let (status, warn) = folder_status(f, l);
    let covers = v.art.get(&id).map_or(&[][..], |art| &art.covers);

    let mut leading = if covers.is_empty() {
        blank_fan(&f.name, many, look)
    } else {
        fan(covers, many, asleep, look)
    };
    if asleep {
        leading = leading.grayscale(1.).opacity(0.65);
    }

    let mut second = text(status.clone())
        .key(format!("status-{id}"))
        .font(if prog.is_some() { figures(BODY) } else { BODY })
        .color(if warn { look.warn } else { look.muted })
        .help_when_truncated(status.clone());
    second = if many {
        second.truncate()
    } else {
        second.max_lines(2)
    };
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
    let title = if s.rename == Some(id) {
        rename(s, f, look, l)
    } else {
        let title = text(name.clone())
            .color(if v.paused || offline {
                look.muted
            } else {
                look.ink
            })
            .help_when_truncated(name.clone());
        let title = title.font(NAME);
        if many {
            title.truncate()
        } else {
            title.max_lines(2)
        }
    };
    let mut words = col()
        .grow(1.)
        .shrink()
        .min_w(0.)
        .items_start()
        .child(title)
        .child(second);
    if let Some((done, total)) = prog {
        let share = (done as f32 / total.max(1) as f32).clamp(0.02, 1.);
        words = words.child(
            row()
                .w_full()
                .max_w(PROGRESS)
                .h(BAR)
                .mt(if many { XS } else { S })
                .clip_rounded(BAR / 2.)
                .fill(look.track)
                .role("progressbar")
                .label(status)
                .child(el().grow(share).h(BAR).radius(BAR / 2.).fill(look.accent))
                .child(el().grow(1. - share)),
        );
    }

    let row = row()
        .key(id.to_string())
        .h(if many { ROW } else { COVER_ROW })
        .mx(INSET)
        .pl(PAD)
        .pr(XS)
        .radius(ROUND)
        .gap(M)
        .center_y()
        .hover(look.hover)
        .child(leading.help(place(&f.path)))
        .child(words);
    with_options(
        row,
        s,
        Options {
            key: format!("folder-{id}"),
            name: &f.name,
            header: Some(place(&f.path)),
            items: vec![
                ("rename", l.rename(), false),
                ("rescan", l.scan_changes(), false),
                ("open", l.show_in_files(), false),
                ("remove", l.stop_sharing(), true),
            ],
            shown: warn || touch,
        },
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
    )
}

/// A folder's name while it's being changed. Return, or leaving it, keeps the new name.
fn rename(s: &State, f: &SharedFolderStatus, look: Look, l: Locale) -> El {
    pages::field(look).w_full().ml(-S).mb(XS).child(
        text_input(&s.folder_name, NAME)
            .key("folder-name")
            .label(l.rename_title(&f.name))
            .w_full()
            .color(look.ink)
            .select_all_on_focus(true)
            .on_edit(|s: &mut State| &mut s.folder_name)
            .on_submit(|s: &mut State, _: &mut Tx| s.save_folder_name())
            .on_focus_lost(|s: &mut State, _: &mut Tx| s.save_folder_name())
            .on_escape(|s: &mut State, _: &mut Tx| s.rename = None),
    )
}

/// The last row, where an added folder will go.
fn add_here(look: Look, l: Locale) -> El {
    row()
        .key("add")
        .role("button")
        .label(l.add_folder())
        .focusable(true)
        .h(COVER_ROW)
        .mx(INSET)
        .px(PAD)
        // To where the other folders' names start.
        .gap(FAN + M - COVER)
        .radius(ROUND)
        .center_y()
        .hover(look.hover)
        .on_press(|_: &mut State, tx: &mut Tx| add_folder(tx))
        .child(
            row()
                .size(COVER, COVER)
                .center()
                .radius(ROUND)
                .border(HAIRLINE, look.rule)
                .child(icon(&icons::PLUS, GLYPH).color(look.muted)),
        )
        .child(
            col()
                .grow(1.)
                .shrink()
                .min_w(0.)
                .child(text(l.add_folder()).font(NAME).color(look.ink).wrap())
                .child(detail(l.or_drop(), look.muted).truncate()),
        )
}

fn folders(s: &State, v: &Snapshot, touch: bool, look: Look, l: Locale) -> El {
    let many = v.folders.len() > FEW;
    let notice = notice(s, look);
    let mut list = col().w_full();
    for f in &v.folders {
        list = list.child(folder(s, v, f, touch, look, l));
    }
    // What just happened takes the empty place at the bottom.
    let room = v.folders.len() < FEW && notice.is_none();
    if room {
        list = list.child(add_here(look, l));
    }

    let rescan = icon_button(
        "quick-rescan",
        &icons::REFRESH,
        14.,
        l.look_for_new().into(),
        look.muted,
        look,
    )
    .help(l.look_for_new())
    .disabled(s.busy())
    .on_press(|s: &mut State, _: &mut Tx| s.send(Command::Rescan(None)));

    let count = many.then(|| l.number(v.folders.len()));
    let bar = head_with_count(l.folders(), count, look);
    let bar = if room {
        bar.child(rescan.mr(-S))
    } else {
        let add = adder("add", l.add_folder(), look, |_, tx| add_folder(tx));
        bar.child(rescan).child(add.help(l.can_drop()))
    };

    let mut section = main_section(l.folders())
        .key("folders")
        .child(bar)
        .child(middle("folder-list", list).scroll_edge_fade(FADE_EDGE))
        .child(spacer());
    if let Some(notice) = notice {
        section = section.child(notice);
    } else if many {
        section = section.child(note(&library_summary(v, l), look).key("total"));
    }
    section
}

/// What a device looks like, as far as its app says.
fn device_glyph(name: &str, platform: &str) -> &'static rune::Icon {
    let is = |word: &str| platform.to_lowercase().contains(word);
    if is("tv") {
        &icons::TV
    } else if is("mac") || is("windows") || is("linux") {
        &icons::COMPUTER
    } else if is("ipad") || name.contains("iPad") {
        &icons::TABLET
    } else {
        &icons::PHONE
    }
}

fn device_row(
    name: String,
    glyph: &'static rune::Icon,
    app: String,
    playing: Option<&Playing>,
    look: Look,
    still: bool,
    l: Locale,
) -> El {
    let leading = match playing {
        Some(Playing { art: Some(art), .. }) => picture(art, THUMB, look),
        _ => row()
            .size(THUMB, THUMB)
            .center()
            .radius(ROUND)
            .fill(look.card)
            .a11y_hidden()
            .child(icon(glyph, 19.).color(look.muted)),
    };
    let second = match playing {
        Some(p) => row()
            .w_full()
            .center_y()
            .gap(S)
            .child(
                text(p.title.clone())
                    .label(l.playing(&p.title))
                    .font(LABEL)
                    .color(look.accent)
                    .shrink()
                    .truncate()
                    .help_when_truncated(p.title.clone()),
            )
            .child(meter(look.accent, still)),
        None => detail(app.clone(), look.muted)
            .truncate()
            .help_when_truncated(app),
    };
    row()
        .h(ROW)
        .mx(INSET)
        .pl(PAD)
        .pr(XS)
        .radius(ROUND)
        .center_y()
        .gap(M)
        .hover(look.hover)
        .child(leading)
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

/// A device that has a code of its own, and what it's playing.
fn paired(
    s: &State,
    d: &PairedDevice,
    playing: Option<&Playing>,
    touch: bool,
    look: Look,
    still: bool,
    l: Locale,
) -> El {
    let id = d.client_id.clone();
    let row = device_row(
        d.client_name.clone(),
        device_glyph(&d.client_name, &d.platform),
        l.app_on(app_name(&d.app), &d.platform),
        playing,
        look,
        still,
        l,
    )
    .key(id.clone());
    with_options(
        row,
        s,
        Options {
            key: format!("device-{id}"),
            name: &d.client_name,
            header: None,
            items: vec![("revoke", l.disconnect(), true)],
            shown: touch,
        },
        look,
        move |s, pick, tx| {
            if pick == "revoke" {
                s.disconnecting = Some(id.clone());
                tx.focus_when_shown("cancel", false)
            }
        },
    )
}

fn side(s: &State, v: &Snapshot, touch: bool, look: Look, still: bool, l: Locale) -> El {
    let playing = |d: &PairedDevice| {
        v.playing
            .iter()
            .find(|p| p.client.as_deref() == Some(&d.client_id))
    };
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

    let device = |d: &PairedDevice| {
        if s.disconnecting.as_ref() == Some(&d.client_id) {
            disconnect(s, v, d, look, l)
        } else {
            paired(s, d, playing(d), touch, look, still, l)
        }
    };
    let (busy, idle): (Vec<_>, Vec<_>) = v.devices.iter().partition(|d| playing(d).is_some());
    let mut list = col().w_full().children(busy.into_iter().map(device));
    for (n, p) in strangers.into_iter().enumerate() {
        let name = l.device_at(p.address.map(|a| a.to_string()).unwrap_or_default());
        let el = device_row(name, &icons::PHONE, String::new(), Some(p), look, still, l);
        list = list.child(el.key(format!("stranger-{n}")));
    }
    list = list.children(idle.into_iter().map(device));

    let mut bay = side_section(l.devices()).key("devices");
    let bar = head(l.devices(), look);
    if let Some(code) = s.code() {
        let dismiss = |s: &mut State, id: &str| s.dismiss_code(id);
        bay = bay
            .child(bar)
            .child(code_card(code, &s.pairings[1..], 2, "dismiss", look, dismiss).mx(INSET));
    } else {
        bay = bay.child(
            bar.child(adder("connect", l.connect_device(), look, |s, _| {
                s.connect_open = true
            })),
        );
    }
    bay.child(middle("device-list", list).scroll_edge_fade(FADE_EDGE))
        .child(spacer())
        .child(ask_code_row(s, v, look, l))
}

/// Takes the device's place until it's decided.
fn disconnect(s: &State, v: &Snapshot, d: &PairedDevice, look: Look, l: Locale) -> El {
    let id = d.client_id.clone();
    let title = l.disconnect_title(&d.client_name);
    let hint = if v.pairing {
        l.needs_new_code()
    } else {
        l.connects_without_code()
    };
    col()
        .key(format!("leaving-{id}"))
        .role("alertdialog")
        .label(title.clone())
        .mx(INSET)
        .mb(S)
        .px(PAD)
        .py(PAD)
        .radius(CARD_ROUND)
        .border(HAIRLINE, look.rule)
        .on_escape(|s: &mut State, _: &mut Tx| s.disconnecting = None)
        .child(lines(title, hint, look))
        .child(
            row()
                .w_full()
                .mt(M)
                .gap(S)
                .child(
                    button("cancel", l.cancel(), Kind::Raised, look, |s, _| {
                        s.disconnecting = None
                    })
                    .grow(1.),
                )
                .child(
                    button(
                        "confirm",
                        l.disconnect_ok(),
                        Kind::Danger,
                        look,
                        move |s, _| s.send(Command::Revoke(id.clone())),
                    )
                    .grow(1.)
                    .disabled(s.busy()),
                ),
        )
}

fn ask_code_row(s: &State, v: &Snapshot, look: Look, l: Locale) -> El {
    let on = v.pairing;
    let mut words = col()
        .grow(1.)
        .shrink()
        .min_w(0.)
        .child(text(l.ask_code()).font(NAME).color(look.ink).wrap());
    // With a code in view there's no need to say where it will be.
    if s.pairings.is_empty() {
        let hint = if on {
            l.code_shown_here()
        } else {
            l.anyone_connects()
        };
        words = words.child(detail(hint, look.muted).wrap());
    }
    row()
        .mx(EDGE)
        .py(PAD)
        .center_y()
        .gap(M)
        .border_sides([HAIRLINE, 0., 0., 0.], look.rule)
        .child(words)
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
        .px(EDGE)
        .py(PAD)
        .items_start()
        .gap(M)
        .child(
            row()
                .size(SMALL_CONTROL, SMALL_CONTROL)
                .radius(SMALL_CONTROL / 2.)
                .center()
                .fill(look.card)
                .child(text(n.to_string()).font(LABEL).color(look.muted)),
        )
        .child(lines(title, hint, look))
}

/// The address, to read or to copy.
pub fn address_line(s: &State, address: String, look: Look, l: Locale) -> El {
    row()
        .w_full()
        .mt(S)
        .center_y()
        .gap(S)
        .child(
            text(address.clone())
                .key("address")
                .grow(1.)
                .shrink()
                .font(NAME)
                .color(look.ink)
                .selectable(true),
        )
        .child(copy_button(s, "copy", address, look, l))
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
    let step = |n, title: String, hint| step(n, title, hint, look);
    let mut section = side_section(l.connect_device())
        .key("connect-panel")
        .child(title)
        .child(middle(
            "steps",
            col()
                .w_full()
                .child(step(1, l.step_open().into(), l.step_open_hint()))
                .child(step(2, l.choose_server(&v.name), l.step_choose_hint()))
                .child(step(3, last.0.into(), last.1)),
        ));
    if let Some(address) = address(v) {
        section = section.child(spacer()).child(
            col()
                .mx(EDGE)
                .py(PAD)
                .border_sides([HAIRLINE, 0., 0., 0.], look.rule)
                .child(detail(l.type_this(), look.muted).wrap())
                .child(address_line(s, address, look, l)),
        );
    }
    section
}

/// The card over the window, if one is open.
pub fn dialogs(s: &State, look: Look, cx: &mut Cx<State>, l: Locale) -> Option<El> {
    let v = s.server.as_ref()?;
    let f = s
        .files_open
        .and_then(|id| v.folders.iter().find(|f| f.id == id))?;
    Some(dialog(files(v, f, look, l), look, cx, |s| {
        s.files_open = None
    }))
}

fn files(v: &Snapshot, f: &SharedFolderStatus, look: Look, l: Locale) -> El {
    let unread = v.art.get(&f.id).map_or(&[][..], |art| &art.unreadable);
    let path = f.path.clone();
    let entry = |name: &str, why: &str| {
        col()
            .w_full()
            .py(S)
            .border_sides([HAIRLINE, 0., 0., 0.], look.rule)
            .child(
                text(name.to_owned())
                    .font(NAME)
                    .color(look.ink)
                    .wrap_anywhere(),
            )
            .child(detail(why, look.muted).wrap_anywhere())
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
        .child(detail(l.rest_is_shared(&f.name), look.muted).wrap().mt(XS))
        .child(middle("file-list", list).mt(M).mb(M).max_h(FILES))
        .child(
            row()
                .w_full()
                .gap(S)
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
