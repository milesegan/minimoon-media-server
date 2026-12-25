//! The first launch, settings, and what to do when the server can't start.
use super::home::{address, copy_button, step};
use super::*;
use minimoon_media_server::server::BindError;
use rune::Icon;
use std::path::Path;

pub const INPUT: TextStyle = TextStyle::new(14.5, 400.);

/// The box around a text field.
pub fn field(look: Look) -> El {
    row()
        .h(34.)
        .center_y()
        .px(11.)
        .radius(8.)
        .fill(look.input)
        .border(1., look.input_edge)
}

fn setting(title: &str, hint: &str, first: bool, look: Look, control: El) -> El {
    let top = if first { 0. } else { 1. };
    row()
        .w_full()
        .min_h(72.)
        .center_y()
        .gap(14.)
        .border_sides([top, 0., 0., 0.], look.line)
        .child(lines(title, hint, look))
        .child(control)
}

/// `~/Music` for a folder in the user's home.
fn short_path(path: &Path) -> String {
    match dirs::home_dir().and_then(|home| Some(path.strip_prefix(home).ok()?.to_owned())) {
        Some(rest) if !cfg!(windows) => format!("~/{}", rest.display()),
        _ => crate::display_path(path).display().to_string(),
    }
}

pub fn first_launch(s: &State, v: &Snapshot, look: Look, l: Locale) -> (El, El) {
    let offer = |glyph: &'static Icon, title: &str, hint: String, action: El| {
        row()
            .w_full()
            .min_h(72.)
            .center_y()
            .gap(14.)
            .child(tile(glyph, look))
            .child(lines(title, hint, look))
            .child(action)
    };
    let mut choices = col();
    for (key, glyph, title, path) in [
        ("share-music", &icons::MUSIC, l.music(), &s.music),
        ("share-videos", &icons::FILM, l.videos_folder(), &s.videos),
    ] {
        let Some(path) = path.clone() else { continue };
        let hint = short_path(&path);
        choices = choices.child(offer(
            glyph,
            title,
            hint,
            button(key, l.share(), Kind::Primary, look, move |s, _| {
                s.send(Command::Add(vec![path.clone()]))
            })
            .label(format!("{} {title}", l.share()))
            .px(14.)
            .disabled(s.pending.is_some()),
        ));
    }
    choices = choices.child(offer(
        &icons::FOLDER,
        l.another_folder(),
        l.another_folder_hint().into(),
        button("add", l.choose(), Kind::Raised, look, |_, tx| {
            add_folder(tx)
        }),
    ));
    let main = main_section(l.choose_what())
        .key("first-launch")
        .child(head(l.choose_what(), look))
        .child(middle("choices", choices))
        .child(spacer())
        .child(notice(s, look, note(l.files_stay_here(), look)));

    let mut access = col()
        .pt(6.)
        .gap(12.)
        .role("radiogroup")
        .label(l.who_connects());
    for (key, asks, title, hint) in [
        ("anyone", false, l.anyone(), l.anyone_hint()),
        ("approved", true, l.approved(), l.approved_hint()),
    ] {
        access = access.child(choice(key, asks, v.pairing == asks, title, hint, look));
    }
    let side = side_section(l.who_connects(), look)
        .child(head(l.who_connects(), look))
        .child(middle("access", access))
        .child(spacer())
        .child(note(l.change_any_time(), look));
    (main, side)
}

fn choice(
    key: &str,
    asks: bool,
    on: bool,
    title: &'static str,
    hint: &'static str,
    look: Look,
) -> El {
    let dot = el().size(18., 18.).mt(1.).radius(9.).border(
        if on { 5. } else { 1.5 },
        if on { look.accent } else { look.ink2 },
    );
    let dot = if on {
        dot.fill(Color::srgb(if look.dark { 0x2a1d00 } else { 0xffffff }))
    } else {
        dot
    };
    let card = row()
        .key(key.to_owned())
        .role("radio")
        .label(title)
        .checked(on)
        .focusable(true)
        .w_full()
        .items_start()
        .px(14.)
        .py(15.)
        .gap(12.)
        .radius(10.)
        .border(
            if on { 2. } else { 1. },
            if on { look.accent } else { look.line },
        )
        .on_press(move |s: &mut State, _: &mut Tx| {
            if !on {
                s.send(Command::Pairing(asks))
            }
        })
        .child(dot)
        .child(lines(title, hint, look));
    if on {
        card.fill(look.pick)
    } else {
        card.hover(look.tint)
    }
}

pub fn settings(s: &State, v: &Snapshot, look: Look, l: Locale) -> (El, El) {
    let save = |s: &mut State, _: &mut Tx| s.save_name();
    let name = field(look).w(210.).child(
        text_input(&s.name, INPUT)
            .key("server-name")
            .label(l.name())
            .placeholder(default_server_name(), look.ink2)
            .w_full()
            .color(look.ink)
            .on_edit(|s: &mut State| &mut s.name)
            .on_submit(save),
    );
    let mut rows = col().child(setting(l.name(), l.name_hint(), true, look, name));
    if let Some(on) = v.login {
        rows = rows.child(setting(
            l.at_login(),
            l.at_login_hint(),
            false,
            look,
            switch("login", l.at_login(), on, look, move |s, _| {
                s.send(Command::Login(!on))
            }),
        ));
    }
    let awake = v.awake;
    rows = rows.child(setting(
        l.never_sleep(),
        l.never_sleep_hint(),
        false,
        look,
        switch("awake", l.never_sleep(), awake, look, move |s, _| {
            s.send(Command::Awake(!awake))
        }),
    ));
    let version = foot(look)
        .child(
            detail(l.this_version(env!("CARGO_PKG_VERSION")), look.ink2)
                .key("version")
                .grow(1.)
                .shrink(),
        )
        .child(
            button(
                "updates",
                if s.checking {
                    "…"
                } else {
                    l.check_for_updates()
                },
                Kind::Raised,
                look,
                |s, _| {
                    let busy = s.update.as_ref().is_some_and(|offer| offer.busy());
                    if !busy && !s.checking && s.commands.send(Command::Check).is_ok() {
                        s.checking = true;
                        s.error = None;
                        s.message = None;
                    }
                },
            )
            .disabled(s.checking),
        );
    let main = main_section(l.settings())
        .key("settings-page")
        .child(head(l.settings(), look))
        .child(middle("settings-list", rows))
        .child(spacer())
        .child(notice(s, look, version));

    let mut help = col();
    if let Some(address) = address(v) {
        help = help.child(
            col()
                .w_full()
                .pt(6.)
                .pb(13.)
                .gap(8.)
                .child(lines(l.cant_find(), l.type_address(), look))
                .child(
                    row()
                        .w_full()
                        .center_y()
                        .child(
                            text(address.clone())
                                .key("address")
                                .grow(1.)
                                .shrink()
                                .font(figures(TextStyle::new(14., 600.).lh(20.)))
                                .color(look.ink)
                                .selectable(true),
                        )
                        .child(copy_button(s, "copy", address, look, l)),
                ),
        );
    }
    help = help.child(
        col()
            .w_full()
            .pt(12.)
            .pb(12.)
            .gap(10.)
            .border_sides([1., 0., 0., 0.], look.line)
            .child(lines(l.something_wrong(), l.something_wrong_hint(), look))
            .child(
                row()
                    .flex_wrap()
                    .gap(8.)
                    .child(button(
                        "rescan-all",
                        l.look_for_new(),
                        Kind::Raised,
                        look,
                        |s, _| s.send(Command::Rescan(None)),
                    ))
                    .child(button(
                        "reindex",
                        l.read_all(),
                        Kind::Raised,
                        look,
                        |s, _| s.send(Command::Reindex),
                    )),
            ),
    );
    let side = side_section(l.troubleshooting(), look)
        .child(head(l.troubleshooting(), look))
        .child(middle("help", help))
        .child(spacer())
        .child(foot(look).child(data_folder(look, l)));
    (main, side)
}

fn data_folder(look: Look, l: Locale) -> El {
    button("data", l.show_data_folder(), Kind::Quiet, look, |s, _| {
        s.send(Command::Open(s.data_dir.clone()))
    })
}

pub fn failed(s: &State, failure: &Failure, look: Look, l: Locale) -> (El, El) {
    use std::io::ErrorKind;
    let bind = failure.error.downcast_ref::<BindError>();
    let reason = bind.map(|e| l.bind_message(e));
    let title = if failure.already_running {
        l.already_running().to_owned()
    } else {
        reason
            .as_ref()
            .map_or_else(|| l.failed().into(), |(title, _)| title.clone())
    };
    let mut steps = col().mt(-8.);
    let mut n = 0;
    let mut add = |steps: El, title: String, hint: &str| {
        n += 1;
        steps.child(step(n, title, hint, look))
    };
    match (bind, &reason) {
        _ if failure.already_running => {
            steps = add(steps, l.look_for_copy().into(), l.already_running_hint());
            steps = add(steps, l.use_this_copy().into(), l.then_retry());
        }
        (Some(e), _) if e.kind == ErrorKind::AddrInUse => {
            steps = add(steps, l.look_for_copy().into(), l.other_copy_hint());
            steps = add(steps, l.quit_port_app(e.port), l.then_retry());
        }
        (Some(_), Some((_, advice))) => {
            steps = steps.child(detail(*advice, look.ink2).wrap().pt(16.).pb(8.));
        }
        _ => {
            steps = steps.child(
                detail(format!("{:#}", failure.error), look.ink)
                    .wrap_anywhere()
                    .selectable(true)
                    .pt(16.),
            );
        }
    }
    if let Some(port) = failure.other_port {
        steps = steps.child(
            step(
                if bind.is_some_and(|e| e.kind == ErrorKind::AddrInUse) {
                    3
                } else {
                    1
                },
                l.another_port().into(),
                l.another_port_hint(),
                look,
            )
            .child(
                button(
                    "other-port",
                    l.use_port(port),
                    Kind::Raised,
                    look,
                    move |s, _| s.send(Command::Port(port)),
                )
                .disabled(s.pending.is_some()),
            ),
        );
    }
    let main = main_section(&title)
        .key("failure")
        .role("alert")
        .child(head(title.clone(), look))
        .child(middle("failure-steps", steps))
        .child(spacer())
        .child(notice(s, look, note(l.saved_note(), look)));

    let cause = failure.error.root_cause().to_string();
    let mut facts = vec![
        (l.error(), cause),
        (l.version(), env!("CARGO_PKG_VERSION").into()),
    ];
    if let Some(e) = bind {
        facts.insert(0, (l.port(), e.port.to_string()));
    }
    let all = facts
        .iter()
        .map(|(name, value)| format!("{name}: {value}"))
        .collect::<Vec<_>>()
        .join("\n");
    let mut list = col();
    for (name, value) in facts {
        list = list.child(
            col().w_full().py(9.).child(detail(name, look.ink2)).child(
                text(value)
                    .font(TextStyle::new(14., 500.).lh(20.))
                    .color(look.ink)
                    .wrap_anywhere()
                    .selectable(true),
            ),
        );
    }
    let side = side_section(l.details(), look)
        .child(head(l.details(), look).child(copy_button(s, "copy-details", all, look, l)))
        .child(middle("details", list))
        .child(spacer())
        .child(foot(look).child(data_folder(look, l)));
    (main, side)
}
