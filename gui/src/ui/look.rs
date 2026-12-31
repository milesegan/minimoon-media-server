//! Pine, Ollumo's design system: the palette, type, spacing and shared controls.
use super::{Pairing, State};
use crate::{i18n::current, icons};
use rune::{
    col, el, icon, row, text, tok::motion, Color, El, Icon, Pixels, SurfaceFit, TextStyle, Tx,
};

// The brand's colors, for the letters and what stands in for a missing cover. They're the same in
// light and dark.
/// Behind the letters, and nowhere without them.
pub const PINE: u32 = 0x1f4b41;
pub const GOLD: u32 = 0xf3bd4b;
pub const LETTER_CREAM: u32 = 0xf5ecdd;
/// Pine, moss and fir, each with the lighter tone a piece of the letters is drawn in.
const CARDS: [[u32; 2]; 3] = [[PINE, 0x2f6557], [0x3b5233, 0x526d47], [0x163a33, 0x25554c]];

const GROUND: u32 = 0x0c1311;
const WHITE: u32 = 0xffffff;
/// Behind the button that does what can't be undone.
const RED: u32 = 0x993324;

/// The colors of one appearance, by what they're for.
#[derive(Clone, Copy)]
pub struct Look {
    /// The page: behind the folders.
    pub ground: Color,
    /// Behind the devices, and menus.
    pub panel: Color,
    /// Buttons, and small shapes on a panel.
    pub control: Color,
    pub input: Color,
    pub ink: Color,
    pub muted: Color,
    /// Dividers and borders.
    pub rule: Color,
    /// What isn't filled yet, and switches that are off.
    pub track: Color,
    /// Laid over whatever the pointer is on.
    pub hover: Color,
    pub press: Color,
    /// The main action, progress, focus and what's playing.
    pub accent: Color,
    accent_hover: Color,
    accent_press: Color,
    pub on_accent: Color,
    pub warn: Color,
    pub danger: Color,
    /// Over the window, behind a dialog.
    pub veil: Color,
    shadow: Color,
}

impl Look {
    pub fn new(dark: bool) -> Self {
        let c = Color::srgb;
        if dark {
            let cream = c(0xf1f1e8);
            Self {
                ground: c(GROUND),
                panel: c(0x1a2824),
                control: c(0x2f433b),
                input: c(GROUND),
                ink: cream,
                muted: c(0xa3b0a8),
                rule: c(0x36493f),
                track: c(0x5f7669),
                hover: cream.alpha(0.08),
                press: cream.alpha(0.14),
                accent: c(GOLD),
                accent_hover: c(0xffd273),
                accent_press: c(0xdba538),
                on_accent: c(GROUND),
                warn: c(0xffd95c),
                danger: c(0xffac99),
                veil: c(GROUND).alpha(0.75),
                shadow: c(0).alpha(0.5),
            }
        } else {
            let ink = c(0x17211d);
            Self {
                ground: c(0xf5f4ec),
                panel: c(WHITE),
                control: c(0xe6e8dc),
                input: c(WHITE),
                ink,
                muted: c(0x55635b),
                rule: c(0xcad0c0),
                track: c(0x88948a),
                hover: ink.alpha(0.06),
                press: ink.alpha(0.12),
                // Gold can't be read on a pale page, so Fern stands in for it.
                accent: c(0x1f5a4a),
                accent_hover: c(0x286d5b),
                accent_press: c(0x174438),
                on_accent: c(WHITE),
                warn: c(0x6e4a00),
                danger: c(RED),
                veil: c(GROUND).alpha(0.4),
                shadow: c(GROUND).alpha(0.22),
            }
        }
    }

    /// Beside the letters, on pine, in either appearance.
    pub fn on_pine() -> Self {
        let cream = Color::srgb(LETTER_CREAM);
        Self {
            ground: Color::srgb(PINE),
            control: cream.alpha(0.14),
            ink: cream,
            muted: cream.alpha(0.75),
            rule: cream.alpha(0.14),
            ..Self::new(true)
        }
    }

    /// The hairline that keeps a cover's edge visible against the surface.
    pub fn rim(self) -> Color {
        self.press
    }

    pub fn floating(self, el: El) -> El {
        el.fill(self.panel)
            .radius(CARD_ROUND)
            .border(HAIRLINE, self.rule)
            .shadow(L, 2. * L, self.shadow)
    }
}

// Three sizes. Weight and color tell the rest apart.
/// The server's name, and the digits of a code.
pub const DISPLAY: TextStyle = TextStyle::new(26., 700.).lh(31.);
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

// Every gap is one of these.
/// Parts of one label, and a title and the line under it.
pub const XS: f32 = 4.;
/// An icon and its words, neighbouring buttons.
pub const S: f32 = 8.;
/// A cover and its title, and the inside of cards.
pub const M: f32 = 12.;
pub const L: f32 = 16.;
/// Separate blocks.
pub const XL: f32 = 20.;

/// How far cards, and the highlight under a row, are from a section's edge.
pub const INSET: f32 = S;
/// Inside a card or a row, and above and below what's in a list.
pub const PAD: f32 = M;
/// How far a section's words are from its edge, in a card or not.
pub const EDGE: f32 = INSET + PAD;
/// The height of a section's head, and of its foot.
pub const HEAD: f32 = CONTROL + 2. * PAD;

/// The corners of buttons, covers and rows.
pub const ROUND: f32 = 8.;
/// The corners of cards, and of the sheet they're on.
pub const CARD_ROUND: f32 = 12.;

// Sizes that more than one thing shares.
pub const HAIRLINE: f32 = 1.;
/// The outline of what's chosen, focused or waiting for a drop.
pub const OUTLINE: f32 = 2.;
/// The thickness of a progress bar.
pub const BAR: f32 = 4.;
/// The height of buttons and fields: small, ordinary and under the server's name.
pub const SMALL_CONTROL: f32 = 24.;
pub const CONTROL: f32 = 28.;
pub const BIG_CONTROL: f32 = 36.;
/// Covers, and the rows they're in: small and large.
pub const THUMB: f32 = 32.;
pub const COVER: f32 = 72.;
pub const ROW: f32 = 56.;
pub const COVER_ROW: f32 = COVER + 2. * PAD;
/// Icons on buttons.
pub const GLYPH: f32 = 12.;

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
        .child(detail(hint, look.muted).wrap())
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
    let mut words = row().grow(1.).shrink().min_w(0.).gap(S).child(title);
    if let Some(count) = count {
        words = words.child(text(count).font(HEADING).color(look.muted));
    }
    row()
        .w_full()
        .h(HEAD)
        .px(EDGE)
        .center_y()
        .gap(XS)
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
        .gap(S)
}

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    Raised,
    /// The main action, in the accent.
    Primary,
    /// Confirms something that can't be undone.
    Danger,
}

impl Kind {
    fn ink(self, look: Look) -> Color {
        match self {
            Self::Primary => look.on_accent,
            Self::Danger => Color::srgb(WHITE),
            Self::Raised => look.ink,
        }
    }

    fn dress(self, button: El, look: Look) -> El {
        let button = button.focus_ring(OUTLINE, OUTLINE, look.accent);
        match self {
            Self::Primary => button
                .fill(look.accent)
                .hover_fill(look.accent_hover)
                .press_fill(look.accent_press),
            Self::Danger => button
                .fill(Color::srgb(RED))
                .hover(look.hover)
                .press(look.press),
            Self::Raised => button
                .fill(look.control)
                .hover(look.hover)
                .press(look.press),
        }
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
        .h(CONTROL)
        .px(M)
        .gap(XS)
        .radius(ROUND);
    if let Some(glyph) = glyph {
        button = button.pl(S).child(icon(glyph, GLYPH).color(kind.ink(look)));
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
        .h(BIG_CONTROL)
        .px(S)
        .gap(S)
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
        .size(CONTROL, CONTROL)
        .center()
        .radius(ROUND)
        .hover(look.hover)
        .press(look.press)
        .child(icon(glyph, size).color(ink))
}

/// An action with a plus in front, sized for a section's head.
pub fn adder(
    key: &str,
    label: impl Into<String>,
    look: Look,
    action: impl Fn(&mut State, &mut Tx) + 'static,
) -> El {
    button_with(key, Some(&icons::PLUS), label, Kind::Raised, look, action)
}

/// A switch's track and its knob, which has the same room on every side.
const SWITCH: (f32, f32) = (36., 20.);
const KNOB_GAP: f32 = 2.;

pub fn switch(
    key: &str,
    label: &str,
    on: bool,
    look: Look,
    flip: impl Fn(&mut State, &mut Tx) + 'static,
) -> El {
    let knob = SWITCH.1 - 2. * KNOB_GAP;
    el().key(key.to_owned())
        .role("switch")
        .label(label.to_owned())
        .checked(on)
        .focusable(true)
        .size(SWITCH.0, SWITCH.1)
        .radius(SWITCH.1 / 2.)
        .fill(if on { look.accent } else { look.track })
        .motion(motion::SNAPPY)
        .on_press(flip)
        .child(
            el().key(format!("{key}-knob"))
                .size(knob, knob)
                .radius(knob / 2.)
                .fill(if on {
                    look.on_accent
                } else {
                    Color::srgb(WHITE)
                })
                .absolute(
                    if on {
                        SWITCH.0 - KNOB_GAP - knob
                    } else {
                        KNOB_GAP
                    },
                    KNOB_GAP,
                ),
        )
}

/// Stands in for a missing cover: an icon over one piece of the letters. The name picks the piece
/// and its color, as it does for a film without a poster in the apps, so it keeps them.
pub fn tile(glyph: &'static Icon, size: f32, name: &str) -> El {
    let hash = name.chars().fold(2_166_136_261u32, |hash, c| {
        (hash ^ c as u32).wrapping_mul(16_777_619)
    });
    let [ground, tone] = CARDS[hash as usize % CARDS.len()].map(Color::srgb);
    let piece = icons::PIECES[(hash >> 18) as usize % icons::PIECES.len()];
    row()
        .size(size, size)
        .clip_rounded(ROUND)
        .center()
        .fill(ground)
        .a11y_hidden()
        .child(icon(piece, size).color(tone).absolute(0., 0.))
        .child(icon(glyph, size * 0.4).color(Color::srgb(LETTER_CREAM)))
}

/// A square picture.
pub fn picture(art: &Pixels, size: f32, look: Look) -> El {
    el().size(size, size)
        .clip_rounded(ROUND)
        .a11y_hidden()
        .pixels_fit(art, SurfaceFit::Fill)
        .border(HAIRLINE, look.rim())
}

/// What a device is playing, on a dark card like the player's, with `more` at its end.
pub fn now_playing(
    title: &str,
    device: &str,
    art: Option<&Pixels>,
    still: bool,
    more: Option<El>,
) -> El {
    let look = Look::new(true);
    let art = match art {
        Some(art) => picture(art, COVER, look),
        None => tile(&icons::MUSIC, COVER, title),
    };
    row()
        .px(PAD)
        .py(PAD)
        .gap(M)
        .center_y()
        .radius(CARD_ROUND)
        .fill(look.control)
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
                        .color(look.ink)
                        .max_lines(2)
                        .help_when_truncated(title.to_owned()),
                )
                .child(
                    row()
                        .w_full()
                        .center_y()
                        .gap(S)
                        .child(
                            detail(device, look.muted)
                                .shrink()
                                .truncate()
                                .help_when_truncated(device.to_owned()),
                        )
                        .child(meter(look.accent, still)),
                ),
        )
        .children(more)
}

/// A new device's code, in the accent over everything else, with the codes of any others under it. Its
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
    let on = look.on_accent;
    let subtle = on.alpha(0.8);
    let well = on.alpha(0.12);
    let r = &code.request;
    let (left, fraction) = code.left();

    let mut digits = row()
        .w_full()
        .mt(S)
        .gap(XS)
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
                .ml(if n == half { S } else { 0. })
                .fill(well)
                .child(text(digit.to_string()).font(figures(DISPLAY)).color(on)),
        );
    }

    let id = r.pairing_id.clone();
    let dismiss = pressable(key, l.dismiss_code().to_owned(), move |s: &mut S, _| {
        dismiss(s, &id)
    })
    .help(l.not_yours())
    .h(SMALL_CONTROL)
    .px(S)
    .radius(ROUND)
    .fill(well)
    .hover(well)
    .press(on.alpha(0.24))
    .focus_ring(OUTLINE, OUTLINE, on)
    .child(text(l.dismiss_code()).font(LABEL).color(on));

    // The time left, draining towards its words.
    let drain = row()
        .w_full()
        .h(BAR)
        .my(S)
        .radius(BAR / 2.)
        .fill(on.alpha(0.24))
        .a11y_hidden()
        .child(el().grow(fraction).h(BAR).radius(BAR / 2.).fill(on))
        .child(el().grow(1. - fraction));

    let mut words = col()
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
                .gap(S)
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
                .pt(S)
                .mt(S)
                .gap(S)
                .border_sides([HAIRLINE, 0., 0., 0.], on.alpha(0.24))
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
    words
        .key(r.pairing_id.clone())
        .role("alert")
        .radius(CARD_ROUND)
        .fill(look.accent)
}

/// The round mark over the folders while something is dragged in.
pub fn landing(look: Look) -> El {
    const SIZE: f32 = 64.;
    row()
        .size(SIZE, SIZE)
        .radius(SIZE / 2.)
        .center()
        .fill(look.accent)
        .child(icon(&icons::LAND, 28.).color(look.on_accent))
}

/// What to call an app. Ours send `minimoon`, `minimoon-tv` and `ollumo`; others go by whatever
/// they say.
pub fn app_name(app: &str) -> &str {
    // Before Ollumo had its name, the app that's out sent this one, and paired devices keep it.
    const OLLUMO_BEFORE: &str = "matinee";
    let is = |ours: &str| {
        app.get(..ours.len())
            .is_some_and(|start| start.eq_ignore_ascii_case(ours))
    };
    [
        ("minimoon", "MiniMoon"),
        ("ollumo", "Ollumo"),
        (OLLUMO_BEFORE, "Ollumo"),
    ]
    .into_iter()
    .find_map(|(sent, name)| is(sent).then_some(name))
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
