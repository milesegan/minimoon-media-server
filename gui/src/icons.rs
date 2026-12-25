//! Small monochrome glyphs for the desktop controls.
use rune::Icon;

pub static MOON: Icon = Icon {
    name: "minimoon",
    view: 48.,
    body: r#"<path fill="currentColor" d="M28 3 A21 21 0 1 0 45 30 A17 17 0 0 1 28 3 Z M35 5 Q36 12 42 13 Q36 14 35 21 Q34 14 28 13 Q34 12 35 5 Z M43 19 L44 22 L47 23 L44 24 L43 27 L42 24 L39 23 L42 22 Z"/>"#,
};

macro_rules! glyph {
    ($name:ident, $path:literal) => {
        pub static $name: Icon = Icon {
            name: concat!("minimoon-",stringify!($name)),
            view:24.,
            body:concat!(r#"<path fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" d=""#,$path,r#""/>"#),
        };
    };
}

glyph!(PLUS, "M12 4 V20 M4 12 H20");
glyph!(COPY,"M15 6 V5 Q15 3 13 3 H5 Q3 3 3 5 V13 Q3 15 5 15 H6 M11 9 H19 Q21 9 21 11 V19 Q21 21 19 21 H11 Q9 21 9 19 V11 Q9 9 11 9 Z");
glyph!(CHECK, "M4 12 L10 18 L21 6");
glyph!(PAUSE, "M8 5 V19 M16 5 V19");
glyph!(PLAY, "M6 4 L19 12 L6 20 Z");
glyph!(REFRESH, "M21 4 V10 H15 M20 9 A8.5 8.5 0 1 0 20 16");
glyph!(
    WARNING,
    "M10.3 4 Q12 1 13.7 4 L22 18 Q23.5 21 20 21 H4 Q0.5 21 2 18 Z M12 9 V13 M12 17 V17.2"
);
glyph!(
    PHONE,
    "M8 2H16Q18 2 18 4V20Q18 22 16 22H8Q6 22 6 20V4Q6 2 8 2ZM12 18V18.3"
);
glyph!(
    EDIT,
    "M3 21L4 16L17 3Q18 2 19 3L21 5Q22 6 21 7L8 20ZM15 5L19 9"
);
glyph!(DOWN, "M5 9L12 16L19 9");
glyph!(CLOSE, "M6 6L18 18M18 6L6 18");
pub static DOTS: Icon = Icon {
    name: "minimoon-actions",
    view: 24.,
    body: r#"<g fill="currentColor"><circle cx="5" cy="12" r="2"/><circle cx="12" cy="12" r="2"/><circle cx="19" cy="12" r="2"/></g>"#,
};

// Rune samples this icon independently, without rebuilding the library on every beat.
pub static METER: Icon = Icon {
    name: "minimoon-meter",
    view: 18.,
    body: r#"<g fill="currentColor" transform="translate(0 17) scale(1 -1)">
<rect x="0" y="0" width="3" height="6" rx="1.5"><animate attributeName="height" values="6;9;15;7;6" dur="0.8s" repeatCount="indefinite"/></rect>
<rect x="5" y="0" width="3" height="9" rx="1.5"><animate attributeName="height" values="9;15;7;6;9" dur="0.8s" repeatCount="indefinite"/></rect>
<rect x="10" y="0" width="3" height="15" rx="1.5"><animate attributeName="height" values="15;7;6;9;15" dur="0.8s" repeatCount="indefinite"/></rect>
<rect x="15" y="0" width="3" height="7" rx="1.5"><animate attributeName="height" values="7;6;9;15;7" dur="0.8s" repeatCount="indefinite"/></rect>
</g>"#,
};
