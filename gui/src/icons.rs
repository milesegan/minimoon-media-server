//! Small monochrome glyphs for the desktop controls.
use rune::Icon;

macro_rules! glyph {
    ($name:ident, $view:literal, $width:literal, $path:literal) => {
        pub static $name: Icon = Icon {
            name: concat!("ollumo-", stringify!($name)),
            view: $view,
            body: concat!(
                r#"<path fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" stroke-width=""#,
                $width,
                r#"" d=""#,
                $path,
                r#""/>"#
            ),
        };
    };
}

glyph!(PLUS, 14., "1.9", "M7 2.2v9.6M2.2 7h9.6");
glyph!(
    REFRESH,
    16.,
    "1.7",
    "M13.5 8a5.5 5.5 0 1 1-1.6-3.9M13.5 2.5v3.2h-3.2"
);
glyph!(COPY, 16., "1.6", "M6 6h7.5a1 1 0 0 1 1 1v6.5a1 1 0 0 1-1 1H6a1 1 0 0 1-1-1V7a1 1 0 0 1 1-1zM3.5 10.5H3a1 1 0 0 1-1-1V3a1 1 0 0 1 1-1h6.5a1 1 0 0 1 1 1v.5");
glyph!(CHECK, 16., "2.1", "M3.2 8.5l3.2 3.2L13 4.8");
glyph!(SETTINGS, 20., "1.7", "M3 6h7.2M14.8 6H17M3 14h2.2M9.8 14H17M10.2 6a2.3 2.3 0 1 0 4.6 0a2.3 2.3 0 1 0-4.6 0M5.2 14a2.3 2.3 0 1 0 4.6 0a2.3 2.3 0 1 0-4.6 0");
glyph!(MUSIC, 28., "1.6", "M10 21V7l11-2.5v14M4.4 21a2.8 2.8 0 1 0 5.6 0a2.8 2.8 0 1 0-5.6 0M15.4 18.5a2.8 2.8 0 1 0 5.6 0a2.8 2.8 0 1 0-5.6 0");
glyph!(FILM, 28., "1.9", "M7 6h14a3 3 0 0 1 3 3v10a3 3 0 0 1-3 3H7a3 3 0 0 1-3-3V9a3 3 0 0 1 3-3zM9 6v16M19 6v16M4 11.3h5M4 16.7h5M19 11.3h5M19 16.7h5");
glyph!(FOLDER, 28., "1.9", "M4 9.5a2.5 2.5 0 0 1 2.5-2.5h4.2l2.6 3h8.2a2.5 2.5 0 0 1 2.5 2.5v7a2.5 2.5 0 0 1-2.5 2.5h-15A2.5 2.5 0 0 1 4 19.5z");

glyph!(PHONE, 24., "1.7", "M8.5 3h7A1.5 1.5 0 0 1 17 4.5v15a1.5 1.5 0 0 1-1.5 1.5h-7A1.5 1.5 0 0 1 7 19.5v-15A1.5 1.5 0 0 1 8.5 3zM11 18h2");
glyph!(TABLET, 24., "1.7", "M6 3h12a1.5 1.5 0 0 1 1.5 1.5v15A1.5 1.5 0 0 1 18 21H6a1.5 1.5 0 0 1-1.5-1.5v-15A1.5 1.5 0 0 1 6 3zM10.5 18h3");
glyph!(TV, 24., "1.7", "M4 5h16a1.5 1.5 0 0 1 1.5 1.5v9A1.5 1.5 0 0 1 20 17H4a1.5 1.5 0 0 1-1.5-1.5v-9A1.5 1.5 0 0 1 4 5zM8.5 20.5h7");
glyph!(
    COMPUTER,
    24.,
    "1.7",
    "M6 5h12a1.5 1.5 0 0 1 1.5 1.5V16h-15V6.5A1.5 1.5 0 0 1 6 5zM2.5 19h19"
);

glyph!(LAND, 24., "1.8", "M12 4v12M6.5 11l5.5 5.5L17.5 11M5 20h14");

pub static PAUSE: Icon = Icon {
    name: "ollumo-pause",
    view: 12.,
    body: r#"<g fill="currentColor"><rect x="1.5" y="1" width="3" height="10" rx="1"/><rect x="7.5" y="1" width="3" height="10" rx="1"/></g>"#,
};

pub static PLAY: Icon = Icon {
    name: "ollumo-play",
    view: 12.,
    body: r#"<path fill="currentColor" d="M2.5 1.7v8.6c0 .6.6.9 1.1.6l6.8-4.3c.5-.3.5-1 0-1.3L3.6 1.1c-.5-.3-1.1 0-1.1.6z"/>"#,
};

pub static DOTS: Icon = Icon {
    name: "ollumo-options",
    view: 18.,
    body: r#"<g fill="currentColor"><circle cx="3.5" cy="9" r="1.6"/><circle cx="9" cy="9" r="1.6"/><circle cx="14.5" cy="9" r="1.6"/></g>"#,
};

// Rune samples this icon independently, without rebuilding the window on every beat.
pub static METER: Icon = Icon {
    name: "ollumo-meter",
    view: 11.,
    body: r#"<g fill="currentColor" transform="translate(0 11) scale(1 -1)">
<rect x="0" y="0" width="2.5" height="5" rx="1"><animate attributeName="height" values="5;11;3.5;8;5" dur="1.1s" repeatCount="indefinite"/></rect>
<rect x="4" y="0" width="2.5" height="11" rx="1"><animate attributeName="height" values="11;4;9;3.5;11" dur="1.1s" repeatCount="indefinite"/></rect>
<rect x="8" y="0" width="2.5" height="7" rx="1"><animate attributeName="height" values="7;3.5;11;6;7" dur="1.1s" repeatCount="indefinite"/></rect>
</g>"#,
};

macro_rules! piece {
    ($name:literal, $path:literal) => {
        &Icon {
            name: concat!("ollumo-piece-", $name),
            view: 1000.,
            body: concat!(
                r#"<path fill="currentColor" fill-rule="evenodd" d=""#,
                $path,
                r#""/>"#
            ),
        }
    };
}

/// One piece of the letters each, cropped by a square card: the o, the l's, the u and the start of
/// the m. The shapes are the ones in `docs/brand/cards.mjs` beside Ollumo's design guide.
pub static PIECES: [&Icon; 4] = [
    piece!("o", "M280 330a540 540 0 1 0 1080 0a540 540 0 1 0-1080 0zM550 330a270 270 0 1 0 540 0a270 270 0 1 0-540 0z"),
    piece!("l", "M560 0h232v820h-232zM892 0h232v820h-232z"),
    piece!("u", "M420 0h232v472a116 116 0 0 0 232 0v-472h232v472a348 348 0 0 1-696 0z"),
    piece!("m", "M420 820v-352a348 348 0 0 1 696 0v352h-232v-352a116 116 0 0 0-232 0v352z"),
];
