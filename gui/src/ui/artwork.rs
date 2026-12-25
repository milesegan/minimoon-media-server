//! Stretch the ridges with the window, keeping the moon at a fixed diameter.
use rune::{el, El, Pixels};
use std::sync::OnceLock;

fn raster(svg: &str, size: u32) -> Pixels {
    let (w, h, rgba) =
        rune::image::svg_rgba(svg.as_bytes(), size).expect("embedded MiniMoon artwork");
    Pixels::from_rgba(w, h, rgba)
}

pub fn zenith(dark: bool) -> u32 {
    if dark {
        0x100e2b
    } else {
        0x8eaaff
    }
}

pub fn sky(dark: bool) -> El {
    static SKY: [OnceLock<Pixels>; 2] = [const { OnceLock::new() }; 2];
    let pixels = SKY[dark as usize].get_or_init(|| {
        let zenith = zenith(dark);
        let [mid, horizon, back, ridge, front, base, star] = if dark {
            ["312563", "9477ce", "9367da", "473783", "231d50", "0d0d20", "ced7ff"]
        } else {
            ["ead6ef", "ffebd2", "b3a0e7", "c2afeb", "c9b6ec", "fdfbfc", "ffffff"]
        };
        raster(&format!(r##"<svg xmlns="http://www.w3.org/2000/svg" width="780" height="166">
<defs>
<linearGradient id="sky" x2="0" y2="1">
<stop stop-color="#{zenith:06x}"/><stop offset=".35" stop-color="#{mid}"/><stop offset=".58" stop-color="#{horizon}"/>
</linearGradient>
<linearGradient id="far" x2="0" y2="1">
<stop stop-color="#{back}"/><stop offset=".6" stop-color="#{front}"/>
</linearGradient>
<linearGradient id="middle" x2="0" y2="1">
<stop stop-color="#{ridge}"/><stop offset=".52" stop-color="#{front}"/>
</linearGradient>
<linearGradient id="near" x2="0" y2="1">
<stop stop-color="#{front}"/><stop offset=".83" stop-color="#{base}"/>
</linearGradient>
</defs>
<path fill="url(#sky)" d="M0 0H780V166H0Z"/>
<g fill="#{star}">
<circle cx="241" cy="35" r=".8"/><circle cx="257" cy="47" r=".7"/><circle cx="292" cy="15" r=".9"/>
<circle cx="360" cy="30" r=".9"/><circle cx="436" cy="18" r=".8"/><circle cx="450" cy="56" r=".9"/><circle cx="615" cy="9" r=".9"/>
</g>
<path fill="url(#far)" d="M0 97Q45 103 93 89T172 98L346 80C385 76 391 56 450 70S557 113 626 90S692 111 780 80V166H0Z"/>
<path fill="url(#middle)" d="M0 84C39 86 51 124 171 96S268 53 357 80S430 56 529 94C597 64 598 113 710 103L780 94V166H0Z"/>
<path fill="url(#near)" d="M0 84C23 86 33 92 43 95C92 76 117 132 240 96S398 115 490 102S651 140 780 108V166H0Z"/>
</svg>"##), 1560)
    });
    el().w_full().h(166.).absolute(0., 0.).pixels(pixels)
}

pub fn moon(dark: bool) -> El {
    static MOON: [OnceLock<Pixels>; 2] = [const { OnceLock::new() }; 2];
    let pixels = MOON[dark as usize].get_or_init(|| {
        let glow = if dark { "#ffb16a" } else { "#fff4ce" };
        raster(&format!(r##"<svg xmlns="http://www.w3.org/2000/svg" width="96" height="96">
<defs><radialGradient id="halo"><stop stop-color="{glow}" stop-opacity=".67"/><stop offset=".53" stop-color="{glow}" stop-opacity=".16"/><stop offset="1" stop-color="{glow}" stop-opacity="0"/></radialGradient></defs>
<circle cx="45" cy="51" r="42" fill="url(#halo)"/>
<path fill="#fff6d2" d="M48 28A20 20 0 1 0 65 60A18 18 0 0 1 48 28M75 29Q76 34 81 35Q76 36 75 41Q74 36 69 35Q74 34 75 29"/>
</svg>"##), 288)
    });
    el().size(96., 56.).child(
        el().key("moon")
            .size(96., 96.)
            .absolute(0., -28.)
            .pixels(pixels),
    )
}

pub fn folder_icon() -> El {
    static ICON: OnceLock<Pixels> = OnceLock::new();
    let pixels = ICON.get_or_init(|| raster(r##"<svg xmlns="http://www.w3.org/2000/svg" width="32" height="32">
    <defs><linearGradient id="face" x2=".3" y2="1"><stop stop-color="#9995ff"/><stop offset="1" stop-color="#7166ff"/></linearGradient></defs>
    <path fill="#b9b5ff" d="M2 8Q2 5 5 5H12L16 8H27Q30 8 30 11V22H2Z"/>
    <rect x="2" y="11" width="28" height="16" rx="3" fill="url(#face)"/></svg>"##, 96));
    el().size(32., 32.).pixels(pixels)
}

pub fn timer(fraction: f32, dark: bool) -> El {
    // Cache one circumference of discrete positions across all pairing requests.
    static RINGS: [[OnceLock<Pixels>; 61]; 2] = [const { [const { OnceLock::new() }; 61] }; 2];
    let step = (fraction * 60.).round() as usize;
    let pixels = RINGS[dark as usize][step].get_or_init(|| {
        let color = if dark { "#ffdb63" } else { "#ed8b00" };
        let length = step as f32 * std::f32::consts::PI / 3.;
        raster(
            &format!(
                r##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24">
<g fill="none" stroke="{color}" stroke-width="3" transform="rotate(-90 12 12)">
<circle cx="12" cy="12" r="10" stroke-opacity=".22"/>
<circle cx="12" cy="12" r="10" stroke-dasharray="{length} 64"/>
</g></svg>"##
            ),
            48,
        )
    });
    el().size(22., 22.).pixels(pixels)
}
