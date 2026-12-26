//! MiniMoon Nocturne Broadcast Deck palette, typography, and shared controls.
use super::State;
use crate::icons;
use rune::{col, el, icon, row, text, tok::motion, Color, El, Icon, Shadow, TextStyle, Tx};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Streaming,
    Sharing,
    Warning,
    Paused,
    Error,
}

#[derive(Clone, Copy)]
pub struct Look {
    pub dark: bool,
    /// Recessed center bay (Shared Folders).
    pub main: Color,
    /// Left broadcast bay & right devices bay.
    pub side: Color,
    /// Top draggable titlebar.
    pub bar_fill: Color,
    pub ink: Color,
    pub ink2: Color,
    pub dim: Color,
    pub line: Color,
    pub button_fill: Color,
    pub button_edge: Color,
    pub tile: [Color; 2],
    pub tile_ink: Color,
    pub track: Color,
    pub menu: Color,
    pub live: Color,
    pub input: Color,
    pub input_edge: Color,
    pub pick: Color,
    pub tint: Color,
    pub dash: Color,
    pub veil: Color,
    pub danger: Color,
    pub warn: Color,
    pub accent: Color,
    pub gold: Color,
    pub on_gold: Color,
    pub switch_on: Color,
    pub resting: Color,
    pub sharing: Color,
    shade: Color,
}

impl Look {
    pub fn new(dark: bool) -> Self {
        let c = Color::srgb;
        if dark {
            Self {
                dark,
                main: c(0x0d0f18),
                side: c(0x121420),
                bar_fill: c(0x171a29),
                ink: c(0xf3f4fb),
                ink2: c(0x9097b5),
                dim: c(0x636b8a),
                line: c(0x252a40),
                button_fill: c(0x1c2033),
                button_edge: c(0x2d3452),
                tile: [c(0x1f2438), c(0x181c2e)],
                tile_ink: c(0x9da6c9),
                track: c(0x2d334c),
                menu: c(0x191d2e),
                live: c(0x42e0a5),
                input: c(0x0b0d15),
                input_edge: c(0x2f3654),
                pick: c(0x191d30),
                tint: c(0xa7b0ff).alpha(0.08),
                dash: c(0x9097b5).alpha(0.32),
                veil: c(0x05060c).alpha(0.62),
                danger: c(0xff8a8a),
                warn: c(0xf3d173),
                accent: c(0xa7b0ff),
                gold: c(0xf3d173),
                on_gold: c(0x14121d),
                switch_on: c(0x707bff),
                resting: c(0x636b8a),
                sharing: c(0x42e0a5),
                shade: c(0x04050a),
            }
        } else {
            Self {
                dark,
                main: c(0xffffff),
                side: c(0xeef0f6),
                bar_fill: c(0xe6e9f2),
                ink: c(0x151829),
                ink2: c(0x5b617d),
                dim: c(0x7c83a0),
                line: c(0xd3d8e6),
                button_fill: c(0xffffff),
                button_edge: c(0xc7cde0),
                tile: [c(0xf7f8fc), c(0xe9ecf5)],
                tile_ink: c(0x555d7d),
                track: c(0xc4cadb),
                menu: c(0xffffff),
                live: c(0x0b8f60),
                input: c(0xffffff),
                input_edge: c(0xbfc6db),
                pick: c(0xffffff),
                tint: c(0x4b52cc).alpha(0.07),
                dash: c(0x5b617d).alpha(0.32),
                veil: c(0x151829).alpha(0.28),
                danger: c(0xc4323e),
                warn: c(0x9e6500),
                accent: c(0x4b52cc),
                gold: c(0xf3cb63),
                on_gold: c(0x171422),
                switch_on: c(0x4b52cc),
                resting: c(0x7c83a0),
                sharing: c(0x0b8f60),
                shade: c(0x151829),
            }
        }
    }

    /// A small cover or thumbnail.
    pub fn small_tile(self, el: El) -> El {
        if self.dark {
            el.shadow(1., 4., self.shade.alpha(0.5))
        } else {
            el.shadow(1., 3., self.shade.alpha(0.18))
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

    /// The top bar of the window and menu bar panel.
    pub fn bar(self, el: El) -> El {
        el.fill(self.bar_fill)
            .border_sides([0., 0., 1., 0.], self.line)
    }

    pub fn floating(self, el: El) -> El {
        let shadow = if self.dark { 0.6 } else { 0.22 };
        el.fill(self.menu).radius(12.).border(1., self.line).shadow(
            12.,
            32.,
            self.shade.alpha(shadow),
        )
    }
}

/// Headings and digits.
pub fn display(size: f32, line: f32) -> TextStyle {
    TextStyle::new(size, 700.).tracking(-0.015 * size).lh(line)
}
pub const NAME: TextStyle = TextStyle::new(13.5, 600.).lh(18.);
pub const DETAIL: TextStyle = TextStyle::new(12., 400.).lh(16.);
pub fn figures(style: TextStyle) -> TextStyle {
    style.features("'tnum' 1")
}

/// Tracked uppercase bay label (`SHARED FOLDERS`, `DEVICES`).
pub fn bay_label(label: impl Into<String>, color: Color) -> El {
    text(label.into().to_uppercase())
        .role("heading")
        .font(figures(TextStyle::new(11., 650.).tracking(1.1).lh(15.)))
        .color(color)
}

pub fn heading(title: impl Into<String>, look: Look) -> El {
    text(title.into())
        .role("heading")
        .font(display(16., 21.))
        .color(look.ink)
}

pub fn detail(words: impl Into<String>, color: Color) -> El {
    text(words.into()).font(figures(DETAIL)).color(color)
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
        .gap(1.)
        .child(text(title.into()).font(NAME).color(look.ink).wrap())
        .child(detail(hint, look.ink2).wrap())
}

/// A 38-point bay sub-header with a crisp bottom hairline.
pub fn head(title: impl Into<String>, look: Look) -> El {
    row()
        .w_full()
        .h(38.)
        .px(16.)
        .center_y()
        .gap(8.)
        .border_sides([0., 0., 1., 0.], look.line)
        .child(bay_label(title, look.ink2).grow(1.).shrink().truncate())
}

/// A section's last row, under a crisp hairline.
pub fn foot(look: Look) -> El {
    row()
        .w_full()
        .min_h(48.)
        .px(16.)
        .py(8.)
        .center_y()
        .gap(8.)
        .border_sides([1., 0., 0., 0.], look.line)
}

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    Raised,
    Quiet,
    /// The primary action (moonlight gold fill).
    Primary,
    /// Substantial deck control (e.g. Pause sharing).
    Solid,
    /// Destructive confirmation action (e.g. Disconnect).
    Danger,
}

/// Any app state's button; the menu bar panel has its own.
pub fn button_for<S: 'static>(
    key: impl Into<String>,
    label: impl Into<String>,
    kind: Kind,
    look: Look,
    action: impl Fn(&mut S, &mut Tx) + 'static,
) -> El {
    let label = label.into();
    let ink = match kind {
        Kind::Primary => look.on_gold,
        Kind::Solid if !look.dark => Color::srgb(0xf7f8fc),
        Kind::Danger => Color::srgb(0xffffff),
        Kind::Solid | Kind::Raised | Kind::Quiet => look.ink,
    };
    let mut base = row()
        .key(key.into())
        .role("button")
        .label(label.clone())
        .focusable(true)
        .h(30.)
        .px(12.)
        .gap(6.)
        .center()
        .radius(7.)
        .hover_brightness(1.07)
        .press_brightness(0.93)
        .on_press(action);
    if !label.is_empty() {
        base = base.child(
            text(label)
                .font(TextStyle::new(12.5, 600.).lh(17.))
                .color(ink),
        );
    }
    match kind {
        Kind::Quiet => base.fill(look.tint),
        Kind::Primary => base.fill(look.gold),
        Kind::Danger => base.fill(Color::srgb(if look.dark { 0xc93b44 } else { 0xc4323e })),
        Kind::Solid if look.dark => base
            .fill(Color::srgb(0x252b45))
            .border(1., Color::srgb(0x3f4870))
            .box_shadow(Shadow {
                y: 1.,
                color: Color::srgb(0xffffff).alpha(0.08),
                inset: true,
                ..Default::default()
            }),
        Kind::Solid => base.fill(Color::srgb(0x1b2036)),
        Kind::Raised => base
            .fill(look.button_fill)
            .border(1., look.button_edge)
            .box_shadow(Shadow {
                y: 1.,
                color: Color::srgb(0xffffff).alpha(if look.dark { 0.05 } else { 0.6 }),
                inset: true,
                ..Default::default()
            }),
    }
}

pub fn button(
    key: impl Into<String>,
    label: impl Into<String>,
    kind: Kind,
    look: Look,
    action: impl Fn(&mut State, &mut Tx) + 'static,
) -> El {
    button_for(key, label, kind, look, action)
}

/// A crisp accent action with a plus in front, sized for bay headers.
pub fn adder(
    key: &str,
    label: impl Into<String>,
    look: Look,
    action: impl Fn(&mut State, &mut Tx) + 'static,
) -> El {
    let label = label.into();
    row()
        .key(key.to_owned())
        .role("button")
        .label(label.clone())
        .focusable(true)
        .h(26.)
        .px(7.)
        .gap(4.)
        .center()
        .radius(6.)
        .hover(look.tint)
        .press(look.line)
        .on_press(action)
        .child(icon(&icons::PLUS, 12.).color(look.accent))
        .child(
            text(label)
                .font(TextStyle::new(12., 600.).lh(16.))
                .color(look.accent),
        )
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
        .size(34., 19.)
        .radius(9.5)
        .fill(if on { look.switch_on } else { look.track })
        .motion(motion::SNAPPY)
        .on_press(flip)
        .child(
            el().key(format!("{key}-knob"))
                .size(15., 15.)
                .radius(7.5)
                .fill(Color::srgb(0xffffff))
                .shadow(1., 2., Color::srgb(0).alpha(0.32))
                .absolute(if on { 17. } else { 2. }, 2.),
        )
}

/// A 38-point picture tile with an icon in it (used in first-launch offers).
pub fn tile(glyph: &'static Icon, look: Look) -> El {
    look.small_tile(
        row()
            .size(38., 38.)
            .radius(7.)
            .center()
            .gradient(look.tile[0], look.tile[1])
            .border(1., look.rim())
            .a11y_hidden()
            .child(icon(glyph, 22.).color(look.tile_ink)),
    )
}

/// Signature 18px lunar-phase status mark:
/// - `Streaming`: glowing full disc
/// - `Sharing`: crisp crescent
/// - `Paused`: hollow eclipsed ring
/// - `Error`: alert ring with dot
pub fn moon_phase(phase: Phase, look: Look) -> El {
    let inner = match phase {
        Phase::Streaming => el()
            .size(18., 18.)
            .radius(9.)
            .fill(look.sharing.alpha(0.20))
            .center()
            .child(el().size(11., 11.).radius(5.5).fill(look.sharing)),
        Phase::Sharing => el()
            .size(16., 16.)
            .clip_rounded(8.)
            .fill(look.sharing)
            .child(
                el().absolute(6.5, -2.0)
                    .size(14.5, 14.5)
                    .radius(7.25)
                    .fill(look.side),
            ),
        Phase::Warning => el()
            .size(18., 18.)
            .radius(9.)
            .fill(look.warn.alpha(0.22))
            .center()
            .child(el().size(11., 11.).radius(5.5).fill(look.warn)),
        Phase::Paused => el().size(15., 15.).radius(7.5).border(1.8, look.resting),
        Phase::Error => el()
            .size(16., 16.)
            .radius(8.)
            .border(1.8, look.danger)
            .center()
            .child(el().size(4., 4.).radius(2.).fill(look.danger)),
    };
    row()
        .key("moon")
        .size(18., 18.)
        .center()
        .a11y_hidden()
        .child(inner)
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
