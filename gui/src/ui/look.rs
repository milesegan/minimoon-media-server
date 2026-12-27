//! Nocturne: the palette, type, and shared controls.
use super::{Pairing, State};
use crate::{i18n::current, icons};
use rune::{
    col, el, icon, row, text, tok::motion, Color, El, Icon, Pixels, Shadow, SurfaceFit, TextStyle,
    Tx,
};
use std::f32::consts::PI;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum Phase {
    /// A full moon with a glow: something is playing.
    Streaming,
    /// A full moon, as in the menu bar.
    Sharing,
    /// Partly eclipsed: some of what's shared is missing.
    Warning,
    /// A crescent, as in the menu bar.
    Paused,
    /// A new moon: nothing is shared yet.
    #[default]
    New,
    /// A red moon: the server isn't running.
    Error,
}

#[derive(Clone, Copy)]
pub struct Look {
    pub dark: bool,
    /// Behind the folders.
    pub main: Color,
    /// Behind the devices.
    pub side: Color,
    pub ink: Color,
    pub ink2: Color,
    pub dim: Color,
    pub line: Color,
    /// Buttons, glyph tiles, and whatever the pointer is over.
    pub fill: Color,
    pub edge: Color,
    pub tile: [Color; 2],
    pub tile_ink: Color,
    pub menu: Color,
    pub input: Color,
    pub veil: Color,
    pub live: Color,
    pub warn: Color,
    pub danger: Color,
    pub accent: Color,
    pub switch_on: Color,
    shade: Color,
}

/// Moonlight, from the top of a button to the bottom, and the ink on it.
const GOLD: [u32; 2] = [0xf8dc92, 0xecc365];
const ON_GOLD: u32 = 0x1d1730;
/// The button that does what can't be undone.
const RED: u32 = 0xb83b2b;
/// Behind what's playing, from left to right.
const STAGE: [u32; 3] = [0x1c5a68, 0x173450, 0x1b2747];
/// Behind a notice.
const NOTICE: u32 = 0x2a3358;

impl Look {
    pub fn new(dark: bool) -> Self {
        let c = Color::srgb;
        if dark {
            Self {
                dark,
                main: c(0x0e1120),
                side: c(0x141829),
                ink: c(0xf4f3ee),
                ink2: c(0xa9b0cb),
                dim: c(0x8790b0),
                line: c(0xbeccff).alpha(0.09),
                fill: c(0xbeccff).alpha(0.07),
                edge: c(0xc8d4ff).alpha(0.15),
                tile: [c(0x2b3667), c(0x1a2145)],
                tile_ink: c(0xc3cdf6),
                menu: c(0x1f2648),
                input: c(0x090b16),
                veil: c(0x05060c).alpha(0.62),
                live: c(0xf5e3b4),
                warn: c(0xf3b56a),
                danger: c(0xf29a85),
                accent: c(0xf1d48c),
                switch_on: c(0xe9c56c),
                shade: c(0x050716),
            }
        } else {
            Self {
                dark,
                main: c(0xffffff),
                side: c(0xf3f5fb),
                ink: c(0x141830),
                ink2: c(0x3d4564),
                dim: c(0x5b6382),
                line: c(0x182250).alpha(0.09),
                fill: c(0x283882).alpha(0.06),
                edge: c(0x182250).alpha(0.16),
                tile: [c(0xeef2fd), c(0xd5def5)],
                tile_ink: c(0x5866a0),
                menu: c(0xffffff),
                input: c(0xffffff),
                veil: c(0x141830).alpha(0.28),
                live: c(0x2c3566),
                warn: c(0x643c00),
                danger: c(0x8c1f13),
                accent: c(0x3f49b8),
                switch_on: c(0x4650cf),
                shade: c(0x141c46),
            }
        }
    }

    /// A small cover or thumbnail.
    pub fn small_tile(self, el: El) -> El {
        if self.dark {
            el.shadow(2., 7., self.shade.alpha(0.5))
        } else {
            el.shadow(2., 6., self.shade.alpha(0.28))
        }
    }

    /// The hairline that keeps a cover's edge visible against the surface.
    pub fn rim(self) -> Color {
        if self.dark {
            Color::srgb(0xffffff).alpha(0.10)
        } else {
            self.shade.alpha(0.10)
        }
    }

    /// The same controls on the dark stage of something playing.
    pub fn on_stage(self) -> Self {
        Self {
            dim: now_ink(),
            fill: Color::srgb(0xffffff).alpha(0.12),
            ..self
        }
    }

    /// The shadow the sheet casts on the sky.
    pub fn sheet_shadow(self) -> Shadow {
        let (x, blur, alpha) = if self.dark {
            (-18., 50., 0.42)
        } else {
            (-14., 44., 0.16)
        };
        Shadow {
            x,
            blur,
            color: self.shade.alpha(alpha),
            ..Default::default()
        }
    }

    /// A small raised card for what just happened.
    pub fn notice(self, el: El) -> El {
        el.radius(CARD_ROUND)
            .fill(Color::srgb(NOTICE))
            .border(1., self.rim())
            .shadow(6., 18., self.shade.alpha(0.35))
    }

    pub fn floating(self, el: El) -> El {
        let shadow = if self.dark { 0.6 } else { 0.22 };
        el.fill(self.menu)
            .radius(CARD_ROUND)
            .border(1., self.line)
            .shadow(12., 32., self.shade.alpha(shadow))
    }
}

// Three sizes. Weight and color tell the rest apart.
/// The server's name, and the digits of a code.
pub const DISPLAY: TextStyle = TextStyle::new(26., 600.).lh(31.);
pub const HEADING: TextStyle = TextStyle::new(16., 600.).lh(20.);
/// The first line of a row.
pub const NAME: TextStyle = TextStyle::new(13., 600.).lh(17.);
/// On buttons, and what the server is doing.
pub const LABEL: TextStyle = TextStyle::new(13., 500.).lh(17.);
pub const BODY: TextStyle = TextStyle::new(13., 400.).lh(17.);
/// Digits of one width, for numbers that change in place.
pub fn figures(style: TextStyle) -> TextStyle {
    style.features("'tnum' 1")
}

// Gaps are 4, 8, 12, 16 or 20.
/// How far cards, and the highlight under a row, are from a section's edge.
pub const INSET: f32 = 8.;
/// Inside a card or a row, and above and below what's in a list.
pub const PAD: f32 = 12.;
/// How far a section's words are from its edge, in a card or not.
pub const EDGE: f32 = INSET + PAD;
/// The height of a section's head, and of its foot.
pub const HEAD: f32 = 28. + 2. * PAD;
/// The corners of buttons, covers and rows.
pub const ROUND: f32 = 8.;
/// The corners of cards, and of the sheet they're on.
pub const CARD_ROUND: f32 = 12.;

pub fn heading(title: impl Into<String>, look: Look) -> El {
    text(title.into())
        .role("heading")
        .font(HEADING)
        .color(look.ink)
}

pub fn detail(words: impl Into<String>, color: Color) -> El {
    text(words.into()).font(BODY).color(color)
}

pub fn spacer() -> El {
    el().grow(1.)
}

/// A bold line over a quiet one, taking the space its neighbours leave.
pub fn lines(title: impl Into<String>, hint: impl Into<String>, look: Look) -> El {
    col()
        .grow(1.)
        .shrink()
        .min_w(0.)
        .child(text(title.into()).font(NAME).color(look.ink).wrap())
        .child(detail(hint, look.dim).wrap())
}

/// The top of a section. It moves the window.
pub fn head(title: impl Into<String>, look: Look) -> El {
    head_with_count(title, None, look)
}

pub fn head_with_count(title: impl Into<String>, count: Option<String>, look: Look) -> El {
    let title = text(title.into())
        .role("heading")
        .font(HEADING)
        .color(look.ink)
        .shrink()
        .truncate();
    let mut words = row().grow(1.).shrink().min_w(0.).gap(8.).child(title);
    if let Some(count) = count {
        words = words.child(text(count).font(HEADING).color(look.dim));
    }
    row()
        .w_full()
        .h(HEAD)
        .px(EDGE)
        .center_y()
        .gap(4.)
        .window_drag()
        .child(words)
}

/// A section's last row.
pub fn foot() -> El {
    row()
        .w_full()
        .min_h(HEAD)
        .px(EDGE)
        .py(PAD)
        .center_y()
        .gap(8.)
}

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    Raised,
    /// Over the sky.
    Glass,
    /// The primary action, in moonlight.
    Primary,
    /// Confirms something that can't be undone.
    Danger,
}

impl Kind {
    fn ink(self, look: Look) -> Color {
        match self {
            Self::Primary => Color::srgb(ON_GOLD),
            Self::Danger => Color::srgb(0xffffff),
            Self::Raised | Self::Glass => look.ink,
        }
    }

    fn dress(self, button: El, look: Look) -> El {
        let c = Color::srgb;
        let white = c(0xffffff);
        let top = |alpha| Shadow {
            y: 1.,
            color: white.alpha(alpha),
            inset: true,
            ..Default::default()
        };
        match (self, look.dark) {
            (Self::Primary, _) => button
                .gradient(c(GOLD[0]), c(GOLD[1]))
                .box_shadow(top(0.55))
                .shadow(1., 2., look.shade.alpha(0.28)),
            (Self::Danger, _) => button.fill(c(RED)).box_shadow(top(0.16)),
            (Self::Raised, true) => button.fill(look.fill).border(1., look.line),
            (Self::Raised, false) => button.fill(white).border(1., look.edge),
            (Self::Glass, true) => button
                .fill(c(0xc8d4ff).alpha(0.12))
                .border(1., c(0xd2dcff).alpha(0.13)),
            (Self::Glass, false) => button.fill(white.alpha(0.78)).border(1., look.line).shadow(
                1.,
                2.,
                look.shade.alpha(0.10),
            ),
        }
        .hover(if self == Self::Primary {
            white.alpha(0.18)
        } else {
            look.fill
        })
        .press(look.edge)
    }
}

/// Something to press that shows its own words, for any app state.
fn pressable<S: 'static>(
    key: impl Into<String>,
    label: String,
    action: impl Fn(&mut S, &mut Tx) + 'static,
) -> El {
    row()
        .key(key.into())
        .role("button")
        .label(label)
        .focusable(true)
        .center()
        .on_press(action)
}

/// Any app state's button, with an icon in front; the menu bar panel has its own.
pub fn button_with<S: 'static>(
    key: impl Into<String>,
    glyph: Option<&'static Icon>,
    label: impl Into<String>,
    kind: Kind,
    look: Look,
    action: impl Fn(&mut S, &mut Tx) + 'static,
) -> El {
    let label = label.into();
    let mut button = pressable(key, label.clone(), action)
        .h(28.)
        .px(12.)
        .gap(4.)
        .radius(ROUND);
    if let Some(glyph) = glyph {
        button = button.pl(8.).child(icon(glyph, 12.).color(kind.ink(look)));
    }
    kind.dress(
        button.child(text(label).font(LABEL).color(kind.ink(look))),
        look,
    )
}

pub fn button(
    key: impl Into<String>,
    label: impl Into<String>,
    kind: Kind,
    look: Look,
    action: impl Fn(&mut State, &mut Tx) + 'static,
) -> El {
    button_with(key, None, label, kind, look, action)
}

/// A larger button, for under the server's name.
pub fn big_button(
    key: &str,
    glyph: Option<(&'static Icon, f32)>,
    label: &str,
    kind: Kind,
    look: Look,
    action: impl Fn(&mut State, &mut Tx) + 'static,
) -> El {
    let mut button = pressable(key, label.to_owned(), action)
        .h(36.)
        .px(8.)
        .gap(8.)
        .radius(ROUND);
    if let Some((glyph, size)) = glyph {
        button = button.child(icon(glyph, size).color(kind.ink(look)));
    }
    if !label.is_empty() {
        button = button.child(
            text(label.to_owned())
                .font(LABEL)
                .color(kind.ink(look))
                .shrink()
                .truncate(),
        );
    }
    kind.dress(button, look)
}

/// A quiet square button with only an icon.
pub fn icon_button(
    key: &str,
    glyph: &'static Icon,
    size: f32,
    label: String,
    ink: Color,
    look: Look,
) -> El {
    row()
        .key(key.to_owned())
        .role("button")
        .label(label)
        .focusable(true)
        .size(28., 28.)
        .center()
        .radius(ROUND)
        .hover(look.fill)
        .press(look.edge)
        .child(icon(glyph, size).color(ink))
}

/// An action with a plus in front, sized for a section's head.
pub fn adder(
    key: &str,
    label: impl Into<String>,
    look: Look,
    action: impl Fn(&mut State, &mut Tx) + 'static,
) -> El {
    let label = label.into();
    pressable(key, label.clone(), action)
        .h(28.)
        .pl(8.)
        .pr(12.)
        .gap(4.)
        .radius(ROUND)
        .fill(look.fill)
        .hover(look.fill)
        .press(look.edge)
        .child(icon(&icons::PLUS, 12.).color(look.ink2))
        .child(text(label).font(LABEL).color(look.ink))
}

pub fn switch(
    key: &str,
    label: &str,
    on: bool,
    look: Look,
    flip: impl Fn(&mut State, &mut Tx) + 'static,
) -> El {
    el().key(key.to_owned())
        .role("switch")
        .label(label.to_owned())
        .checked(on)
        .focusable(true)
        .size(36., 21.)
        .radius(10.5)
        .fill(if on { look.switch_on } else { look.edge })
        .motion(motion::SNAPPY)
        .on_press(flip)
        .child(
            el().key(format!("{key}-knob"))
                .size(17., 17.)
                .radius(8.5)
                .fill(Color::srgb(0xffffff))
                .shadow(1., 3., Color::srgb(0).alpha(0.35))
                .absolute(if on { 17. } else { 2. }, 2.),
        )
}

/// A picture tile with an icon in it, where there's no cover to show.
pub fn tile(glyph: &'static Icon, size: f32, look: Look) -> El {
    look.small_tile(
        row()
            .size(size, size)
            .radius(ROUND)
            .center()
            .gradient(look.tile[0], look.tile[1])
            .border(1., look.rim())
            .a11y_hidden()
            .child(icon(glyph, size * 0.46).color(look.tile_ink)),
    )
}

/// A square picture.
pub fn picture(art: &Pixels, size: f32, look: Look) -> El {
    look.small_tile(el().size(size, size).radius(ROUND))
        .a11y_hidden()
        .child(
            el().size(size, size)
                .clip_rounded(ROUND)
                .pixels_fit(art, SurfaceFit::Fill)
                .border(1., look.rim()),
        )
}

/// What a device is playing, as a small stage of its own, with `more` at its end.
pub fn now_playing(
    title: &str,
    device: &str,
    art: Option<&Pixels>,
    look: Look,
    more: Option<El>,
) -> El {
    let c = Color::srgb;
    let white = c(0xffffff);
    // The stage is dark whatever is around it.
    let art = match art {
        Some(art) => picture(art, 72., Look::new(true)),
        None => row()
            .size(72., 72.)
            .radius(ROUND)
            .center()
            .fill(white.alpha(0.08))
            .border(1., white.alpha(0.08))
            .a11y_hidden()
            .child(icon(&icons::MUSIC, 32.).color(now_ink())),
    };
    let stage = row()
        .px(PAD)
        .py(PAD)
        .gap(12.)
        .center_y()
        .radius(CARD_ROUND)
        .fill(c(STAGE[1]))
        .linear_gradient(
            PI * 100. / 180.,
            [(0., c(STAGE[0])), (0.6, c(STAGE[1])), (1., c(STAGE[2]))],
        )
        .border(1., white.alpha(0.09))
        .shadow(1., 3., look.shade.alpha(0.2))
        .role("group")
        .label(current().playing(title))
        .child(art)
        .child(
            col()
                .grow(1.)
                .shrink()
                .min_w(0.)
                .child(
                    text(title.to_owned())
                        .font(NAME)
                        .color(Look::new(true).ink)
                        .max_lines(2)
                        .help_when_truncated(title.to_owned()),
                )
                .child(
                    detail(device, now_ink())
                        .truncate()
                        .help_when_truncated(device.to_owned()),
                ),
        );
    match more {
        Some(more) => stage.child(more),
        None => stage,
    }
}

/// The quieter ink on [`now_playing`].
pub fn now_ink() -> Color {
    Color::srgb(0xb5d6d8)
}

/// A new device's code, in gold over everything else, with the codes of any others under it. Its
/// title takes up to `title_lines`.
pub fn code_card<S: 'static>(
    code: &Pairing,
    waiting: &[Pairing],
    title_lines: usize,
    key: &str,
    look: Look,
    dismiss: impl Fn(&mut S, &str) + 'static,
) -> El {
    let l = current();
    let c = Color::srgb;
    let white = c(0xffffff);
    let on = c(ON_GOLD);
    let subtle = on.alpha(0.76);
    let r = &code.request;
    let (left, fraction) = code.left();

    let mut digits = row()
        .w_full()
        .mt(8.)
        .gap(4.)
        .role("img")
        .label(l.code_label(split_code(&r.code)));
    let half = r.code.chars().count() / 2;
    for (n, digit) in r.code.chars().enumerate() {
        digits = digits.child(
            row()
                .grow(1.)
                .min_w(0.)
                .h(44.)
                .center()
                .radius(ROUND)
                .ml(if n == half { 8. } else { 0. })
                .fill(white.alpha(0.42))
                .border(1., on.alpha(0.09))
                .child(text(digit.to_string()).font(figures(DISPLAY)).color(on)),
        );
    }

    let id = r.pairing_id.clone();
    let dismiss = pressable(key, l.dismiss_code().to_owned(), move |s: &mut S, _| {
        dismiss(s, &id)
    })
    .help(l.not_yours())
    .h(24.)
    .px(8.)
    .radius(ROUND)
    .fill(on.alpha(0.09))
    .hover(on.alpha(0.09))
    .press(on.alpha(0.18))
    .child(text(l.dismiss_code()).font(LABEL).color(on));

    // The time left, draining towards its words. At the card's edge it looked like a shadow.
    let drain = row()
        .w_full()
        .h(4.)
        .my(8.)
        .radius(2.)
        .fill(white.alpha(0.5))
        .a11y_hidden()
        .child(el().grow(fraction).h(4.).radius(2.).fill(on.alpha(0.72)))
        .child(el().grow(1. - fraction));

    let mut words = col()
        .w_full()
        .px(PAD)
        .py(PAD)
        .child(
            text(l.wants_to_connect(&r.client_name))
                .font(NAME)
                .color(on)
                .max_lines(title_lines)
                .help_when_truncated(l.wants_to_connect(&r.client_name)),
        )
        .child(detail(l.enter_code(), subtle).max_lines(title_lines))
        .child(digits)
        .child(drain)
        .child(
            row()
                .w_full()
                .center_y()
                .gap(8.)
                .child(
                    text(left)
                        .font(figures(BODY))
                        .color(subtle)
                        .grow(1.)
                        .shrink()
                        .truncate(),
                )
                .child(dismiss),
        );
    for other in waiting.iter().take(2) {
        words = words.child(
            row()
                .w_full()
                .pt(8.)
                .mt(8.)
                .gap(8.)
                .border_sides([1., 0., 0., 0.], on.alpha(0.14))
                .child(
                    text(other.request.client_name.clone())
                        .font(LABEL)
                        .color(on)
                        .grow(1.)
                        .shrink()
                        .truncate(),
                )
                .child(
                    text(split_code(&other.request.code))
                        .font(figures(NAME))
                        .color(on),
                ),
        );
    }
    let glow = if look.dark { 0.16 } else { 0.30 };
    el().key(r.pairing_id.clone())
        .role("alert")
        .radius(CARD_ROUND)
        .shadow(8., 24., c(GOLD[1]).alpha(glow))
        .child(
            col()
                .w_full()
                .clip_rounded(CARD_ROUND)
                .fill(c(GOLD[1]))
                .linear_gradient(
                    PI * 165. / 180.,
                    [(0., c(GOLD[0])), (0.75, c(GOLD[1])), (1., c(GOLD[1]))],
                )
                .child(words),
        )
}

/// The round gold mark over the folders while something is dragged in.
pub fn landing(look: Look) -> El {
    look.small_tile(
        row()
            .size(64., 64.)
            .radius(32.)
            .center()
            .gradient(Color::srgb(GOLD[0]), Color::srgb(GOLD[1]))
            .child(icon(&icons::LAND, 28.).color(Color::srgb(ON_GOLD))),
    )
}

/// What to call an app. Ours send `matinee` and `minimoon-tv`; others go by whatever they say.
pub fn app_name(app: &str) -> &str {
    let is = |ours: &str| {
        app.get(..ours.len())
            .is_some_and(|start| start.eq_ignore_ascii_case(ours))
    };
    ["MiniMoon", "Matinee"]
        .into_iter()
        .find(|ours| is(ours))
        .unwrap_or(app)
}

/// Formats a six-digit pairing code into two readable groups (`521 864`).
pub fn split_code(code: &str) -> String {
    let chars: Vec<char> = code.chars().collect();
    if chars.len() == 6 {
        format!(
            "{} {}",
            chars[..3].iter().collect::<String>(),
            chars[3..].iter().collect::<String>()
        )
    } else {
        code.to_owned()
    }
}

/// Three bars that move while something plays.
pub fn meter(color: Color, still: bool) -> El {
    let meter = icon(&icons::METER, 11.).color(color).icon_anim_fps(12.);
    if still {
        meter.icon_progress(0.)
    } else {
        meter
    }
}
