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

glyph!(
    FOLDER,
    "M2 7 V6 Q2 4 4 4 H9 L12 7 H20 Q22 7 22 9 V18 Q22 20 20 20 H4 Q2 20 2 18 Z M2 10 H22"
);
glyph!(DEVICES,"M11 17 H4 Q2 17 2 15 V6 Q2 4 4 4 H18 Q20 4 20 6 V7 M9 17 V20 M6 20 H11 M16 10 H20 Q22 10 22 12 V19 Q22 21 20 21 H16 Q14 21 14 19 V12 Q14 10 16 10 Z M17.5 18 H18.5");
glyph!(SERVER,"M5 3 H19 Q21 3 21 5 V8 Q21 10 19 10 H5 Q3 10 3 8 V5 Q3 3 5 3 Z M5 14 H19 Q21 14 21 16 V19 Q21 21 19 21 H5 Q3 21 3 19 V16 Q3 14 5 14 Z M7 6.5 H8 M7 17.5 H8");
glyph!(PLUS, "M12 4 V20 M4 12 H20");
glyph!(COPY,"M15 6 V5 Q15 3 13 3 H5 Q3 3 3 5 V13 Q3 15 5 15 H6 M11 9 H19 Q21 9 21 11 V19 Q21 21 19 21 H11 Q9 21 9 19 V11 Q9 9 11 9 Z");
glyph!(CHECK, "M4 12 L10 18 L21 6");
glyph!(PAUSE, "M8 5 V19 M16 5 V19");
glyph!(PLAY, "M6 4 L19 12 L6 20 Z");
glyph!(REFRESH, "M21 4 V10 H15 M20 9 A8.5 8.5 0 1 0 20 16");
glyph!(
    INDEX,
    "M2 7 L12 2 L22 7 L12 12 Z M2 12 L12 17 L22 12 M2 17 L12 22 L22 17"
);
glyph!(UPDATE, "M12 2 V16 M6 10 L12 16 L18 10 M4 17 V21 H20 V17");
glyph!(
    WARNING,
    "M10.3 4 Q12 1 13.7 4 L22 18 Q23.5 21 20 21 H4 Q0.5 21 2 18 Z M12 9 V13 M12 17 V17.2"
);
