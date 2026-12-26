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
