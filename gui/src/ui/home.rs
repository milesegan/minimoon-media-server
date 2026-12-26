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
/// More playing at once than this, and each gets an ordinary row.
const STAGES: usize = 2;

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

/// A few covers from the folder, each peeking out from behind the one in front. While they're
/// `asleep` their colour fades, as slowly as the moon turns.
fn fan(covers: &[Cover], many: bool, asleep: bool, look: Look) -> El {
    // The left, top and size of each, front to back.
    let (places, width, radius) = if many {
        ([(0., 0., 40.), (10., 2., 36.), (20., 5., 30.)], 52., 6.)
    } else {
        ([(0., 0., 72.), (20., 4., 64.), (38., 9., 54.)], 92., 7.)
    };
    let mut fan = el().size(width, places[0].2).a11y_hidden();
    for (n, (cover, (left, top, size))) in covers.iter().zip(places).enumerate().rev() {
        let color = el()
            .key("awake")
            .absolute(0., 0.)
            .size(size, size)
            .clip_rounded(radius)
            .pixels_fit(&cover.awake, SurfaceFit::Fill)
            .border(1., look.rim())
            .opacity(if asleep { 0. } else { 1. })
            .motion(moon::DRIFT)
            .frame_motion(rune::Anim::INSTANT);
        fan = fan.child(
            picture(&cover.asleep, size, radius, look)
                .key(format!("cover-{n}"))
                .child(color)
                .absolute(left, top)
                .opacity(if n == 2 { 0.75 } else { 1. }),
        );
    }
    fan
}

fn folder(s: &State, v: &Snapshot, f: &SharedFolderStatus, look: Look, l: Locale) -> El {
    let id = f.id;
    let many = v.folders.len() > FEW;
    let offline = f.unavailable.is_some();
    let asleep = offline || v.paused;
    let prog = progress(f);
    let (status, warn) = folder_status(f, l);
    let covers = v.art.get(&id).map_or(&[][..], |art| &art.covers);

    let mut leading = if covers.is_empty() {
        let glyph = match (f.songs, f.videos) {
            (1.., 0) => &icons::MUSIC,
            (0, 1..) => &icons::FILM,
            _ => &icons::FOLDER,
        };
        let (width, size) = if many { (52., 40.) } else { (92., 72.) };
        el().size(width, size).child(tile(glyph, size, 7., look))
    } else {
        fan(covers, many, asleep, look)
    };
    if asleep {
        leading = leading.grayscale(1.).opacity(0.65);
    }

    let mut second = text(status.clone())
        .key(format!("status-{id}"))
        .font(figures(if many {
            DETAIL
        } else {
            TextStyle::new(12.5, 400.).lh(18.)
        }))
        .color(if warn { look.warn } else { look.dim })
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
                look.ink2
            } else {
                look.ink
            })
            .help_when_truncated(name.clone());
        if many {
            title.font(NAME).truncate()
        } else {
            title
                .font(TextStyle::new(15.5, 620.).tracking(-0.2).lh(20.))
                .max_lines(2)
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
                .max_w(170.)
                .h(3.)
                .mt(if many { 3. } else { 6. })
                .clip_rounded(1.5)
                .fill(look.edge)
                .role("progressbar")
                .label(status)
                .child(el().grow(share).h(3.).radius(1.5).fill(look.accent))
                .child(el().grow(1. - share)),
        );
    }

    row()
        .key(id.to_string())
        .h(if many { 56. } else { 94. })
        .mx(8.)
        .pl(12.)
        .pr(4.)
        .radius(9.)
        .gap(if many { 12. } else { 14. })
        .center_y()
        .hover(look.fill)
        .child(leading.help(place(&f.path)))
        .child(words)
        .child(options(
            s,
            format!("folder-{id}"),
            &f.name,
            Some(place(&f.path)),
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

/// A folder's name while it's being changed. Return, or leaving it, keeps the new name.
fn rename(s: &State, f: &SharedFolderStatus, look: Look, l: Locale) -> El {
    pages::field(look)
        .w_full()
        .h(28.)
        .ml(-8.)
        .mb(2.)
        .px(8.)
        .child(
            text_input(&s.folder_name, TextStyle::new(14.5, 600.))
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

/// The place an added folder will take.
fn add_here(look: Look, l: Locale) -> El {
    row()
        .key("add-here")
        .role("button")
        .label(l.add_folder())
        .focusable(true)
        .h(94.)
        .mx(8.)
        .pl(12.)
        .pr(4.)
        .gap(34.)
        .radius(9.)
        .center_y()
        .hover(look.fill)
        .on_press(|_: &mut State, tx: &mut Tx| add_folder(tx))
        .child(
            row()
                .size(72., 72.)
                .center()
                .radius(7.)
                .border(1.5, look.edge)
                .border_dash(4., 4.)
                .child(icon(&icons::PLUS, 18.).color(look.dim)),
        )
        .child(
            col()
                .grow(1.)
                .shrink()
                .min_w(0.)
                .child(
                    text(l.drop_here())
                        .font(TextStyle::new(14., 560.).tracking(-0.1).lh(20.))
                        .color(look.ink2)
                        .wrap(),
                )
                .child(
                    text(l.or_choose())
                        .font(TextStyle::new(12.5, 400.).lh(18.))
                        .color(look.dim)
                        .truncate(),
                ),
        )
}

fn folders(s: &State, v: &Snapshot, look: Look, l: Locale) -> El {
    let many = v.folders.len() > FEW;
    let notice = notice(s);
    let mut list = col().w_full();
    for f in &v.folders {
        list = list.child(folder(s, v, f, look, l));
    }
    // What just happened takes the empty place at the bottom.
    if v.folders.len() < FEW && notice.is_none() {
        list = list.child(add_here(look, l));
    }

    let rescan = icon_button(
        "quick-rescan",
        &icons::REFRESH,
        14.,
        l.look_for_new().into(),
        look.ink2,
        look,
    )
    .help(l.look_for_new())
    .disabled(s.busy())
    .on_press(|s: &mut State, _: &mut Tx| s.send(Command::Rescan(None)));

    let count = many.then(|| l.number(v.folders.len()));
    let bar = head_with_count(l.folders(), count, look)
        .child(rescan)
        .child(adder("add", l.add_folder(), look, |_, tx| add_folder(tx)).help(l.can_drop()));

    let mut section = main_section(l.folders())
        .key("folders")
        .child(bar)
        .child(middle("folder-list", list).scroll_edge_fade(32.))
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
    detail_line: String,
    playing: Option<&Playing>,
    look: Look,
    still: bool,
) -> El {
    let leading = match playing.and_then(|p| p.art.as_ref()) {
        Some(art) => picture(art, 32., 6., look),
        None => row()
            .size(32., 32.)
            .center()
            .radius(8.)
            .fill(look.fill)
            .a11y_hidden()
            .child(icon(glyph, 19.).color(look.ink2)),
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
        .h(54.)
        .mx(8.)
        .pl(12.)
        .pr(4.)
        .radius(9.)
        .center_y()
        .gap(12.)
        .hover(look.fill)
        .child(leading)
        .child(
            col()
                .grow(1.)
                .shrink()
                .min_w(0.)
                .child(
                    text(name.clone())
                        .font(SMALL_NAME)
                        .color(look.ink)
                        .truncate()
                        .help_when_truncated(name),
                )
                .child(second),
        )
}

/// A device that has a code of its own, and what it's playing. `staged` gives that more room.
fn paired(
    s: &State,
    d: &PairedDevice,
    playing: Option<&Playing>,
    staged: bool,
    look: Look,
    still: bool,
    l: Locale,
) -> El {
    let id = d.client_id.clone();
    let menu = |look: Look| {
        let id = id.clone();
        options(
            s,
            format!("device-{id}"),
            &d.client_name,
            None,
            vec![("revoke", l.disconnect(), true)],
            look,
            move |s, pick, tx| {
                if pick == "revoke" {
                    s.disconnecting = Some(id.clone());
                    tx.focus_when_shown("cancel", false)
                }
            },
        )
    };
    let el = match playing {
        Some(p) if staged => {
            let more = menu(look.on_stage()).mr(-6.);
            stage(&p.title, &d.client_name, p, look, Some(more))
        }
        _ => device_row(
            d.client_name.clone(),
            device_glyph(&d.client_name, &d.platform),
            match playing {
                Some(p) => l.playing(&p.title),
                None => l.app_on(app_name(&d.app), &d.platform),
            },
            playing,
            look,
            still,
        )
        .child(menu(look)),
    };
    el.key(id)
}

fn stage(title: &str, device: &str, p: &Playing, look: Look, more: Option<El>) -> El {
    now_playing(title, device, p.art.as_ref(), look, more)
        .mx(12.)
        .mb(8.)
}

fn side(s: &State, v: &Snapshot, look: Look, still: bool, l: Locale) -> El {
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

    // A code needs the room.
    let staged = v.playing.len() <= STAGES && s.pairings.is_empty();
    let device = |d: &PairedDevice| {
        if s.disconnecting.as_ref() == Some(&d.client_id) {
            disconnect(s, v, d, look, l)
        } else {
            paired(s, d, playing(d), staged, look, still, l)
        }
    };
    let (busy, idle): (Vec<_>, Vec<_>) = v.devices.iter().partition(|d| playing(d).is_some());
    let mut list = col().w_full().children(busy.into_iter().map(device));
    for (n, p) in strangers.into_iter().enumerate() {
        let name = l.device_at(p.address.map(|a| a.to_string()).unwrap_or_default());
        let el = if staged {
            stage(&p.title, &name, p, look, None)
        } else {
            let line = l.playing(&p.title);
            device_row(name, &icons::PHONE, line, Some(p), look, still)
        };
        list = list.child(el.key(format!("stranger-{n}")));
    }
    list = list.children(idle.into_iter().map(device));

    let mut bay = side_section(l.devices(), look).key("devices");
    let mut bar = head(l.devices(), look);
    if let Some(code) = s.code() {
        let dismiss = |s: &mut State, id: &str| s.dismiss_code(id);
        bay = bay.child(
            code_card(code, &s.pairings[1..], 2, "dismiss", look, dismiss)
                .mx(8.)
                .mt(8.)
                .mb(4.),
        );
    } else {
        bar = bar.child(adder("connect", l.connect_button(), look, |s, _| {
            s.connect_open = true
        }));
    }
    bay.child(bar)
        .child(middle("device-list", list).scroll_edge_fade(32.))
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
        .mx(12.)
        .mb(8.)
        .px(12.)
        .py(12.)
        .radius(10.)
        .fill(look.fill)
        .border(1., look.edge)
        .on_escape(|s: &mut State, _: &mut Tx| s.disconnecting = None)
        .child(lines(title, hint, look))
        .child(
            row()
                .w_full()
                .mt(10.)
                .gap(8.)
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
    let mut words = col().grow(1.).shrink().min_w(0.).child(
        text(l.ask_code())
            .font(TextStyle::new(12.5, 600.).lh(17.))
            .color(look.ink)
            .wrap(),
    );
    // With a code in view there's no need to say where it will be.
    if s.pairings.is_empty() {
        let hint = if on {
            l.code_shown_here()
        } else {
            l.anyone_connects()
        };
        words = words.child(detail(hint, look.dim).wrap());
    }
    row()
        .mx(EDGE)
        .pt(11.)
        .pb(14.)
        .center_y()
        .gap(12.)
        .border_sides([1., 0., 0., 0.], look.line)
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
pub fn step(n: usize, title: String, hint: &str, font: TextStyle, look: Look) -> El {
    row()
        .w_full()
        .px(EDGE)
        .py(if font == NAME { 11. } else { 9. })
        .items_start()
        .gap(13.)
        .child(
            row()
                .size(24., 24.)
                .mt(1.)
                .radius(12.)
                .center()
                .fill(look.fill)
                .child(
                    text(n.to_string())
                        .font(figures(TextStyle::new(12., 650.).lh(16.)))
                        .color(look.ink2),
                ),
        )
        .child(lines_in(font, title, hint, look))
}

/// The address, to read or to copy.
pub fn address_line(s: &State, address: String, look: Look, l: Locale) -> El {
    row()
        .w_full()
        .mt(6.)
        .center_y()
        .gap(8.)
        .child(
            text(address.clone())
                .key("address")
                .grow(1.)
                .shrink()
                .font(figures(TextStyle::new(13., 600.).lh(18.)))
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
    let step = |n, title: String, hint| step(n, title, hint, SMALL_NAME, look);
    let mut section = side_section(l.connect_device(), look)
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
                .pt(12.)
                .pb(14.)
                .border_sides([1., 0., 0., 0.], look.line)
                .child(detail(l.type_this(), look.dim).wrap())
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
