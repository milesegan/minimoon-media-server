//! Small monochrome glyphs for the desktop controls.
use rune::Icon;

macro_rules! glyph {
    ($name:ident, $view:literal, $width:literal, $path:literal) => {
        pub static $name: Icon = Icon {
            name: concat!("minimoon-", stringify!($name)),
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
glyph!(SETTINGS, 20., "1.7", "M3 6h7.2M14.8 6H17M3 14h2.2M9.8 14H17M10.2 6a2.3 2.3 0 1 0 4.6 0a2.3 2.3 0 1 0-4.6 0M5.2 14a2.3 2.3 0 1 0 4.6 0a2.3 2.3 0 1 0-4.6 0");
glyph!(MUSIC, 28., "1.6", "M10 21V7l11-2.5v14M4.4 21a2.8 2.8 0 1 0 5.6 0a2.8 2.8 0 1 0-5.6 0M15.4 18.5a2.8 2.8 0 1 0 5.6 0a2.8 2.8 0 1 0-5.6 0");
glyph!(VIDEO, 28., "1.6", "M6.5 7h8a3.5 3.5 0 0 1 3.5 3.5v7a3.5 3.5 0 0 1-3.5 3.5h-8A3.5 3.5 0 0 1 3 17.5v-7A3.5 3.5 0 0 1 6.5 7zM18 12.5l6-3.5v10l-6-3.5z");
glyph!(FILM, 28., "1.9", "M7 6h14a3 3 0 0 1 3 3v10a3 3 0 0 1-3 3H7a3 3 0 0 1-3-3V9a3 3 0 0 1 3-3zM9 6v16M19 6v16M4 11.3h5M4 16.7h5M19 11.3h5M19 16.7h5");
glyph!(FOLDER, 28., "1.9", "M4 9.5a2.5 2.5 0 0 1 2.5-2.5h4.2l2.6 3h8.2a2.5 2.5 0 0 1 2.5 2.5v7a2.5 2.5 0 0 1-2.5 2.5h-15A2.5 2.5 0 0 1 4 19.5z");
glyph!(ADD_FOLDER, 28., "1.6", "M4 9.5a2.5 2.5 0 0 1 2.5-2.5h4.2l2.6 3h8.2a2.5 2.5 0 0 1 2.5 2.5v7a2.5 2.5 0 0 1-2.5 2.5h-15A2.5 2.5 0 0 1 4 19.5zM14 13v6M11 16h6");
glyph!(
    TV,
    28.,
    "1.9",
    "M6 6h16a3 3 0 0 1 3 3v8a3 3 0 0 1-3 3H6a3 3 0 0 1-3-3V9a3 3 0 0 1 3-3zM10 24h8"
);
glyph!(
    TABLET,
    28.,
    "1.9",
    "M9 3h10a3 3 0 0 1 3 3v16a3 3 0 0 1-3 3H9a3 3 0 0 1-3-3V6a3 3 0 0 1 3-3zM13 21.5h2"
);
glyph!(
    PHONE,
    28.,
    "1.9",
    "M11 3h6a3 3 0 0 1 3 3v16a3 3 0 0 1-3 3h-6a3 3 0 0 1-3-3V6a3 3 0 0 1 3-3zM13 6.5h2"
);

pub static DOTS: Icon = Icon {
    name: "minimoon-options",
    view: 18.,
    body: r#"<g fill="currentColor"><circle cx="3.5" cy="9" r="1.6"/><circle cx="9" cy="9" r="1.6"/><circle cx="14.5" cy="9" r="1.6"/></g>"#,
};

// Rune samples this icon independently, without rebuilding the window on every beat.
pub static METER: Icon = Icon {
    name: "minimoon-meter",
    view: 11.,
    body: r#"<g fill="currentColor" transform="translate(0 11) scale(1 -1)">
<rect x="0" y="0" width="2.5" height="5" rx="1"><animate attributeName="height" values="5;11;3.5;8;5" dur="1.1s" repeatCount="indefinite"/></rect>
<rect x="4" y="0" width="2.5" height="11" rx="1"><animate attributeName="height" values="11;4;9;3.5;11" dur="1.1s" repeatCount="indefinite"/></rect>
<rect x="8" y="0" width="2.5" height="7" rx="1"><animate attributeName="height" values="7;3.5;11;6;7" dur="1.1s" repeatCount="indefinite"/></rect>
</g>"#,
};
