//! Colours, type and the few controls every view shares.
use super::State;
use crate::icons;
use rune::{col, el, icon, row, text, tok::motion, Color, El, Icon, Shadow, TextStyle, Tx};

const GOLD: [u32; 2] = [0xffdc85, 0xffcb57];
const ON_GOLD: u32 = 0x2a1d00;

#[derive(Clone, Copy)]
pub struct Look {
    pub dark: bool,
    pub main: Color,
    pub side: Color,
    bar: [Color; 2],
    pub ink: Color,
    pub ink2: Color,
    pub line: Color,
    button: [Color; 2],
    pub tile: [Color; 2],
    pub tile_ink: Color,
    digit: [Color; 2],
    mark_shade: Color,
    pub track: Color,
    pub menu: Color,
    pub live: Color,
    pub ok: Color,
    pub input: Color,
    pub input_edge: Color,
    pub pick: Color,
    pub tint: Color,
    pub dash: Color,
    pub badge: Color,
    pub veil: Color,
    pub danger: Color,
    pub warn: Color,
    pub accent: Color,
    switch_on: Color,
    pub resting: Color,
    pub sharing: Color,
    shade: Color,
}

impl Look {
    pub fn new(dark: bool) -> Self {
        let c = Color::srgb;
        if dark {
            let mist = c(0xbecaec);
            Self {
                dark,
                main: c(0x212536),
                side: c(0x1a1d2c),
                bar: [c(0x30364c), c(0x292e42)],
                ink: c(0xf3f5fb),
                ink2: c(0xa9b1c9),
                line: mist.alpha(0.12),
                button: [c(0x474f6b), c(0x3c435d)],
                tile: [c(0x3b4259), c(0x2f3549)],
                tile_ink: c(0xb6c0dd),
                digit: [c(0x3f4660), c(0x333950)],
                mark_shade: c(0x1e2233),
                track: c(0x4b5370),
                menu: c(0x343a51),
                live: c(0x7fe3ac),
                ok: c(0x3fc083),
                input: c(0x171a28),
                input_edge: mist.alpha(0.24),
                pick: c(0x262b40),
                tint: mist.alpha(0.13),
                dash: mist.alpha(0.38),
                badge: c(0x4a5270),
                veil: c(0x0c0e1a).alpha(0.5),
                danger: c(0xffb4ac),
                warn: c(0xf6cf85),
                accent: c(0xf6cf85),
                switch_on: c(0x2fb777),
                resting: c(0x8d96b2),
                sharing: c(0x5fdb98),
                shade: c(0x050710),
            }
        } else {
            let slate = c(0x28325a);
            Self {
                dark,
                main: c(0xffffff),
                side: c(0xf1f3f9),
                bar: [c(0xfafbfd), c(0xedf0f6)],
                ink: c(0x1c2136),
                ink2: c(0x5a6280),
                line: slate.alpha(0.11),
                button: [c(0xffffff), c(0xf3f5fa)],
                tile: [c(0xffffff), c(0xe9edf6)],
                tile_ink: c(0x5a6690),
                digit: [c(0xffffff), c(0xffffff)],
                mark_shade: c(0xd6dcea),
                track: c(0xa9b1c9),
                menu: c(0xffffff),
                live: c(0x0b6e48),
                ok: c(0x1fa868),
                input: c(0xffffff),
                input_edge: slate.alpha(0.34),
                pick: c(0xffffff),
                tint: slate.alpha(0.08),
                dash: slate.alpha(0.36),
                badge: c(0xffffff),
                veil: slate.alpha(0.22),
                danger: c(0xa32a2a),
                warn: c(0x7a4a00),
                accent: c(0xc98a12),
                switch_on: c(0x1e9a62),
                resting: c(0x7c85a3),
                sharing: c(0x1fa868),
                shade: c(0x1e264a),
            }
        }
    }

    /// A small tile or cover.
    pub fn small_tile(self, el: El) -> El {
        if self.dark {
            el.shadow(2., 5., self.shade.alpha(0.45))
        } else {
            el.shadow(1., 4., self.shade.alpha(0.26))
        }
    }

    /// The hairline that keeps a cover's edge visible against the window.
    pub fn rim(self) -> Color {
        if self.dark {
            Color::srgb(0xffffff).alpha(0.1)
        } else {
            self.shade.alpha(0.1)
        }
    }

    /// The bar across the top of the window and of the menu bar panel.
    pub fn bar(self, el: El) -> El {
        let edge = if self.dark {
            Color::srgb(0).alpha(0.45)
        } else {
            Color::srgb(0x28325a).alpha(0.16)
        };
        el.gradient(self.bar[0], self.bar[1])
            .border_sides([0., 0., 1., 0.], edge)
    }

    pub fn floating(self, el: El) -> El {
        let (shadow, edge) = if self.dark {
            (0.55, Color::srgb(0xffffff).alpha(0.1))
        } else {
            (0.26, Color::srgb(0x28325a).alpha(0.12))
        };
        el.fill(self.menu)
            .radius(12.)
            .border(1., edge)
            .shadow(12., 32., self.shade.alpha(shadow))
    }
}

/// Headings and digits.
pub fn display(size: f32, line: f32) -> TextStyle {
    TextStyle::new(size, 680.).tracking(-0.01 * size).lh(line)
}
pub const NAME: TextStyle = TextStyle::new(15., 600.).lh(20.);
pub const DETAIL: TextStyle = TextStyle::new(13., 400.).lh(18.);
pub fn figures(style: TextStyle) -> TextStyle {
    style.features("'tnum' 1")
}

pub fn heading(title: impl Into<String>, look: Look) -> El {
    text(title.into())
        .role("heading")
        .font(display(18., 24.))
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
        .child(text(title.into()).font(NAME).color(look.ink).wrap())
        .child(detail(hint, look.ink2).wrap())
}

/// A section's title row.
pub fn head(title: impl Into<String>, look: Look) -> El {
    row()
        .w_full()
        .h(52.)
        .center_y()
        .gap(10.)
        .child(heading(title, look).grow(1.).shrink().truncate())
}

/// A section's last row, under a hairline.
pub fn foot(look: Look) -> El {
    row()
        .w_full()
        .min_h(62.)
        .py(8.)
        .center_y()
        .gap(10.)
        .border_sides([1., 0., 0., 0.], look.line)
}

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    Raised,
    Quiet,
    /// The one thing to do next.
    Primary,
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
    let ink = if kind == Kind::Primary {
        Color::srgb(ON_GOLD)
    } else {
        look.ink
    };
    let base = row()
        .key(key.into())
        .role("button")
        .label(label.clone())
        .focusable(true)
        .h(30.)
        .px(12.)
        .gap(6.)
        .center()
        .radius(8.)
        .hover_brightness(1.06)
        .press_brightness(0.94)
        .on_press(action)
        .child(
            text(label)
                .font(TextStyle::new(13.5, 600.).lh(20.))
                .color(ink),
        );
    let ring = |color| Shadow {
        spread: 1.,
        color,
        ..Default::default()
    };
    let shine = |alpha| Shadow {
        y: 1.,
        color: Color::srgb(0xffffff).alpha(alpha),
        inset: true,
        ..Default::default()
    };
    match kind {
        Kind::Quiet => base.fill(look.tint),
        Kind::Primary => base
            .gradient(Color::srgb(GOLD[0]), Color::srgb(GOLD[1]))
            .box_shadow(shine(0.5))
            .box_shadow(ring(Color::srgb(0x8c5f0a).alpha(0.5)))
            .shadow(1., 3., Color::srgb(0x281e00).alpha(0.25)),
        Kind::Raised if look.dark => base
            .gradient(look.button[0], look.button[1])
            .box_shadow(shine(0.12))
            .box_shadow(ring(Color::srgb(0x0a0c18).alpha(0.4)))
            .shadow(1., 2., look.shade.alpha(0.3)),
        Kind::Raised => base
            .gradient(look.button[0], look.button[1])
            .box_shadow(ring(Color::srgb(0x28325a).alpha(0.18)))
            .shadow(1., 2., Color::srgb(0x28325a).alpha(0.12)),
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

/// A quiet button with a plus in front.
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
        .h(30.)
        .pl(9.)
        .pr(12.)
        .gap(6.)
        .center()
        .radius(8.)
        .fill(look.tint)
        .hover_brightness(1.06)
        .press_brightness(0.94)
        .on_press(action)
        .child(icon(&icons::PLUS, 14.).color(look.ink))
        .child(
            text(label)
                .font(TextStyle::new(13.5, 600.).lh(20.))
                .color(look.ink),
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
        .size(42., 25.)
        .radius(12.5)
        .fill(if on { look.switch_on } else { look.track })
        .motion(motion::SNAPPY)
        .on_press(flip)
        .child(
            el().key(format!("{key}-knob"))
                .size(20., 20.)
                .radius(10.)
                .fill(Color::srgb(0xffffff))
                .shadow(1., 3., Color::srgb(0).alpha(0.35))
                .absolute(if on { 19.5 } else { 2.5 }, 2.5),
        )
}

/// A 48-point picture tile with an icon in it.
pub fn tile(glyph: &'static Icon, look: Look) -> El {
    look.small_tile(
        row()
            .size(48., 48.)
            .radius(8.)
            .center()
            .gradient(look.tile[0], look.tile[1])
            .border(1., look.rim())
            .a11y_hidden()
            .child(icon(glyph, 28.).color(look.tile_ink)),
    )
}

/// The app's small moon: full while sharing, a crescent otherwise.
pub fn moon(full: bool, look: Look) -> El {
    let crater = |x: f32, y: f32, r: f32| {
        el().absolute(x - r, y - r)
            .size(r * 2., r * 2.)
            .radius(r)
            .fill(Color::srgb(0xe8a93f).alpha(0.6))
    };
    let disc = el()
        .key("moon")
        .size(30., 30.)
        .clip_rounded(15.)
        .gradient(Color::srgb(0xfff3bf), Color::srgb(0xffc957))
        .child(crater(14.5, 9.5, 3.9))
        .child(crater(22., 15., 2.3))
        .child(crater(15., 21.5, 2.8))
        .child(
            el().key("moon-shade")
                .absolute(if full { 32. } else { 9. }, 0.)
                .size(30., 30.)
                .radius(15.)
                .fill(look.mark_shade)
                .motion(motion::SNAPPY),
        );
    let edge = if look.dark {
        el().shadow(1., 3., look.shade.alpha(0.4))
    } else {
        el().shadow(1., 3., look.shade.alpha(0.2))
            .border(1., Color::srgb(0xaa7814).alpha(0.28))
    };
    edge.size(30., 30.).radius(15.).a11y_hidden().child(disc)
}

/// A pairing code, one card a digit.
pub fn digits(code: &str, label: String, size: (f32, f32), font: f32, look: Look) -> El {
    let mut cards = row().w_full().role("img").label(label);
    for (i, digit) in code.chars().enumerate() {
        if i > 0 {
            // Two groups are easier to read out.
            let middle = i == code.chars().count() / 2;
            cards = cards.child(el().grow(if middle { 2.8 } else { 1. }));
        }
        cards = cards.child(
            look.small_tile(
                row()
                    .size(size.0, size.1)
                    .center()
                    .radius(8.)
                    .gradient(look.digit[0], look.digit[1])
                    .border(1., look.rim())
                    .child(
                        text(digit.to_string())
                            .font(figures(display(font, size.1)))
                            .color(look.ink),
                    ),
            ),
        );
    }
    cards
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
