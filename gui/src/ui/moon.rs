//! The moon: a small sphere whose surface is worked out once and then lit from wherever the
//! phase puts the sun, so a change of phase plays out as light moving across it.
use super::{Look, Phase};
use rune::{el, Color, El, Pixels, Shadow, Spring};
use std::{cell::Cell, f32::consts::PI, ops::Range, sync::Mutex};

/// How long a change of phase takes, in seconds.
const SWEEP: f64 = 1.15;
/// How long the sky and the glow take, to finish with the moon.
pub const DRIFT: Spring = Spring::new(1.1, 0.);

/// Where the light comes from, and its colour.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Light {
    /// From 0, behind the viewer, to 1, behind the moon.
    turn: f32,
    /// How far into the Earth's shadow the moon is.
    red: f32,
}

impl Light {
    fn of(phase: Phase) -> Self {
        let (turn, red) = match phase {
            Phase::Streaming | Phase::Sharing => (0.075, 0.),
            Phase::Warning => (0.36, 0.),
            Phase::Paused => (0.70, 0.),
            Phase::New => (1., 0.),
            Phase::Error => (0.075, 1.),
        };
        Self { turn, red }
    }

    fn towards(self, to: Self, share: f32) -> Self {
        let mix = |a: f32, b: f32| a + (b - a) * share;
        Self {
            turn: mix(self.turn, to.turn),
            red: mix(self.red, to.red),
        }
    }
}

#[derive(Clone, Copy)]
struct Sweep {
    from: Light,
    to: Light,
    start: f64,
}

/// A moon on screen, and the light on it now.
pub struct Moon {
    /// Its width in points.
    size: f32,
    image: Pixels,
    /// The light it was last drawn in, and whether that was by day.
    drawn: Cell<Option<(Light, bool)>>,
    sweep: Cell<Option<Sweep>>,
}

impl Moon {
    pub fn new(size: f32) -> Self {
        Self {
            size,
            image: Pixels::new(),
            drawn: Cell::new(None),
            sweep: Cell::new(None),
        }
    }

    /// The moon as it is now, for the view. [`Self::step`] moves it to a new phase; the first
    /// time, or with `still`, it's there at once.
    pub fn view(&self, phase: Phase, size: f32, look: Look, still: bool) -> El {
        match self.drawn.get() {
            Some((now, _)) if !still => self.draw(now, !look.dark),
            _ => {
                self.sweep.set(None);
                self.draw(Light::of(phase), !look.dark)
            }
        }
        glow(el(), phase, size / 250., look)
            .key("moon")
            .size(size, size)
            .radius(size / 2.)
            .motion(DRIFT)
            .a11y_hidden()
            .child(el().size(size, size).pixels(&self.image))
    }

    /// Moves the light on to `now`, in seconds. True while there's further to go.
    pub fn step(&self, phase: Phase, now: f64) -> bool {
        let Some((light, day)) = self.drawn.get() else {
            return false;
        };
        let to = Light::of(phase);
        let sweep = match self.sweep.get() {
            Some(sweep) if sweep.to == to => sweep,
            _ if light == to => {
                self.sweep.set(None);
                return false;
            }
            _ => Sweep {
                from: light,
                to,
                start: now,
            },
        };
        let share = ((now - sweep.start) / SWEEP) as f32;
        // A window that closed halfway may open with an earlier clock.
        let more = (0. ..1.).contains(&share);
        self.draw(
            if more {
                sweep.from.towards(to, ease(share))
            } else {
                to
            },
            day,
        );
        self.sweep.set(more.then_some(sweep));
        more
    }

    fn draw(&self, light: Light, day: bool) {
        if self.drawn.replace(Some((light, day))) == Some((light, day)) {
            return;
        }
        // Sharp on a display with two pixels to the point.
        let width = (self.size * 2.) as usize;
        let pixels = surface(width).lit(light, day);
        self.image.set(width as u32, width as u32, pixels);
    }
}

fn ease(x: f32) -> f32 {
    if x < 0.5 {
        4. * x * x * x
    } else {
        1. - (2. - 2. * x).powi(3) / 2.
    }
}

/// What the moon gives off, as seen `scale` times its full size.
fn glow(moon: El, phase: Phase, scale: f32, look: Look) -> El {
    let c = Color::srgb;
    let full = matches!(phase, Phase::Streaming | Phase::Sharing);
    let [near, far] = match (phase, look.dark) {
        (Phase::Error, true) => [c(0xe0644a).alpha(0.20), c(0xb4466e).alpha(0.14)],
        (Phase::Error, false) => [c(0xffffff).alpha(0.22), c(0xffffff).alpha(0.)],
        (_, true) if full => [c(0xf0e2be).alpha(0.20), c(0xa0b4ff).alpha(0.13)],
        (_, false) if full => [c(0xffffff).alpha(0.34), c(0xffffff).alpha(0.)],
        (_, true) => [c(0xf0e2be).alpha(0.), c(0xa0b4ff).alpha(0.)],
        (_, false) => [c(0xffffff).alpha(0.), c(0xffffff).alpha(0.)],
    };
    [(near, 70., 6.), (far, 150., 30.)]
        .into_iter()
        .fold(moon, |moon, (color, blur, spread)| {
            moon.box_shadow(Shadow {
                blur: blur * scale,
                spread: spread * scale,
                color,
                ..Default::default()
            })
        })
}

/// The sky, filling the element it's the first child of, lit to `radius` points around a moon
/// centred at `centre`, a share of the way across and down. Nothing goes inside it, or it would
/// move as slowly.
pub fn sky(phase: Phase, centre: [f32; 2], radius: f32, look: Look) -> El {
    let c = Color::srgb;
    let dim = matches!(phase, Phase::Paused | Phase::New);
    let (light, haze, top, bottom) = match (look.dark, phase) {
        (true, Phase::Error) => (0x4a2338, 0x2a1a38, 0x17132c, 0x0d0c1e),
        (true, _) if dim => (0x232c5a, 0x181e42, 0x11152f, 0x0c0f22),
        (true, _) => (0x3a4a8c, 0x253065, 0x151b3d, 0x0d1026),
        (false, Phase::Error) => (0xb3c4e2, 0xa7bbdd, 0x93abd2, 0xdde5f2),
        (false, _) if dim => (0xb3c4e2, 0xa7bbdd, 0x93abd2, 0xdde5f2),
        (false, _) => (0xa9c8f6, 0x9bbcf0, 0x86ace8, 0xdbe8fb),
    };
    el().key("sky")
        .absolute(0., 0.)
        .w_full()
        .h_full()
        .a11y_hidden()
        .fill(c(bottom))
        .gradient(c(top), c(bottom))
        .radial_gradient(
            centre,
            radius,
            [(0., c(light)), (0.4, c(haze)), (1., c(haze).alpha(0.))],
        )
        .motion(DRIFT)
}

/// Moonlight falling on the near corner of the folders. By day there's none.
pub fn spill(phase: Phase, look: Look) -> El {
    const CENTRE: [f32; 2] = [-40., 110.];
    const REACH: [f32; 2] = [330., 260.];
    let light = match phase {
        _ if !look.dark => Color::srgb(0xffffff).alpha(0.),
        Phase::Streaming | Phase::Sharing => Color::srgb(0xf6e8c4).alpha(0.13),
        Phase::Warning => Color::srgb(0xf6e8c4).alpha(0.07),
        Phase::Error => Color::srgb(0xe66e50).alpha(0.10),
        Phase::Paused | Phase::New => Color::srgb(0xf6e8c4).alpha(0.),
    };
    el().key("spill")
        .absolute(CENTRE[0] - REACH[0], CENTRE[1] - REACH[1])
        .size(2. * REACH[0], 2. * REACH[1])
        .a11y_hidden()
        .radial_gradient([0.5, 0.5], REACH, [(0., light), (1., light.alpha(0.))])
        .motion(DRIFT)
}

/// The edge of the folders that faces the moon.
pub fn rim_light(phase: Phase, look: Look) -> El {
    let strength = match phase {
        _ if !look.dark => 0.,
        Phase::Streaming | Phase::Sharing => 0.75,
        Phase::Warning => 0.4,
        _ => 0.,
    };
    let light = |share: f32| Color::srgb(0xfff0cd).alpha(strength * share);
    el().key("rim-light")
        .absolute(0., 8.)
        .size(1., 300.)
        .a11y_hidden()
        .linear_gradient(
            std::f32::consts::PI,
            [
                (0., light(0.)),
                (0.15, light(1.)),
                (0.6, light(1.)),
                (1., light(0.)),
            ],
        )
        .motion(DRIFT)
}

/// A few stars in the top `area` of the sky, clear of a moon `moon` points wide around `centre`.
pub fn stars(area: [f32; 2], centre: [f32; 2], moon: f32) -> El {
    let mut random = Random(23);
    let mut stars = el().absolute(0., 0.).size(area[0], area[1]).a11y_hidden();
    for _ in 0..34 {
        let (x, y, bright) = (
            random.next() * area[0],
            random.next() * area[1],
            random.next(),
        );
        if (x - centre[0]).hypot(y - centre[1]) < moon / 2. + 8. {
            continue;
        }
        let r = 0.35 + bright * 0.55;
        stars = stars.child(
            el().absolute(x - r, y - r)
                .size(2. * r, 2. * r)
                .radius(r)
                .fill(Color::srgb(0xdfe6ff).alpha(0.18 + bright * 0.5)),
        );
    }
    stars
}

/// The dark plains of the near side, roughly as they are, with x to the right and y down:
/// centre, radii, turn, and how dark.
#[rustfmt::skip]
const SEAS: [[f32; 6]; 12] = [
    [-0.27, -0.52, 0.30, 0.25, 0., 1.],
    [0.20, -0.44, 0.185, 0.165, 0., 1.],
    [0.40, -0.14, 0.225, 0.18, 0.5, 1.],
    [0.80, -0.27, 0.085, 0.115, 0.1, 1.],
    [0.63, 0.11, 0.12, 0.19, -0.2, 0.85],
    [0.45, 0.26, 0.105, 0.10, 0., 0.8],
    [-0.62, -0.16, 0.24, 0.44, 0.25, 0.86],
    [-0.38, 0.10, 0.27, 0.17, 0.2, 0.72],
    [-0.20, 0.33, 0.21, 0.16, 0., 0.78],
    [-0.55, 0.41, 0.115, 0.11, 0., 0.95],
    [-0.05, -0.82, 0.44, 0.045, -0.05, 0.55],
    [0.04, -0.12, 0.13, 0.09, 0.3, 0.5],
];

/// The craters people know, Tycho first: centre, radius, and how far their rays show.
#[rustfmt::skip]
const CRATERS: [[f32; 4]; 10] = [
    [-0.14, 0.70, 0.046, 1.],
    [-0.33, -0.16, 0.042, 0.62],
    [-0.60, -0.13, 0.024, 0.5],
    [-0.66, -0.40, 0.026, 0.45],
    [-0.15, 0.05, 0.05, 0.],
    [-0.03, 0.16, 0.045, 0.],
    [-0.07, 0.52, 0.055, 0.],
    [-0.02, 0.88, 0.05, 0.],
    [0.44, 0.50, 0.04, 0.],
    [-0.12, -0.76, 0.045, 0.],
];

struct Crater {
    at: [f32; 3],
    radius: f32,
    rays: f32,
}

fn craters() -> Vec<Crater> {
    let mut random = Random(8);
    let mut craters: Vec<_> = (0..210)
        .map(|_| {
            let (sin, cos) = (random.next() * 2. * PI).sin_cos();
            let out = random.next().sqrt() * 0.985;
            Crater {
                at: on_sphere(out * cos, out * sin),
                radius: 0.010 + 0.062 * random.next().powf(4.4),
                rays: 0.,
            }
        })
        .collect();
    craters.extend(CRATERS.map(|[x, y, radius, rays]| Crater {
        at: on_sphere(x, y),
        radius,
        rays,
    }));
    craters
}

fn on_sphere(x: f32, y: f32) -> [f32; 3] {
    [x, y, (1. - x * x - y * y).max(0.).sqrt()]
}

/// Mulberry32: the same moon every time.
struct Random(u32);

impl Random {
    fn next(&mut self) -> f32 {
        self.0 = self.0.wrapping_add(0x6d2b_79f5);
        let s = self.0;
        let mut t = (s ^ (s >> 15)).wrapping_mul(1 | s);
        t = t.wrapping_add((t ^ (t >> 7)).wrapping_mul(61 | t)) ^ t;
        ((t ^ (t >> 14)) as f64 / 4_294_967_296.) as f32
    }
}

struct Noise(Vec<f32>);

impl Noise {
    fn new() -> Self {
        let mut random = Random(11);
        Self((0..4096).map(|_| random.next()).collect())
    }

    fn corner(&self, x: i32, y: i32, z: i32) -> f32 {
        let mut h = (x as u32)
            .wrapping_mul(374_761_393)
            .wrapping_add((y as u32).wrapping_mul(668_265_263))
            .wrapping_add((z as u32).wrapping_mul(1_274_126_177));
        h = (h ^ (h >> 13)).wrapping_mul(1_103_515_245);
        self.0[((h ^ (h >> 16)) & 4095) as usize]
    }

    fn at(&self, [x, y, z]: [f32; 3]) -> f32 {
        let cell = [x, y, z].map(|n| n.floor());
        let [i, j, k] = cell.map(|n| n as i32);
        let [u, v, w] = [x - cell[0], y - cell[1], z - cell[2]].map(|f| f * f * (3. - 2. * f));
        let mix = |a: f32, b: f32, t: f32| a + (b - a) * t;
        let edge = |j, k| mix(self.corner(i, j, k), self.corner(i + 1, j, k), u);
        mix(
            mix(edge(j, k), edge(j + 1, k), v),
            mix(edge(j, k + 1), edge(j + 1, k + 1), v),
            w,
        )
    }

    /// Several layers, each finer and fainter than the last.
    fn layers(&self, [mut x, mut y, mut z]: [f32; 3], count: usize) -> f32 {
        let (mut strength, mut sum) = (0.5, 0.);
        for _ in 0..count {
            sum += strength * self.at([x, y, z]);
            (x, y) = (x * 1.6 + y * 1.2 + 1.7, y * 1.6 - x * 1.2 + 3.1);
            z = z * 2.03 + 5.3;
            strength *= 0.5;
        }
        sum
    }
}

fn smooth(from: f32, to: f32, x: f32) -> f32 {
    let x = ((x - from) / (to - from)).clamp(0., 1.);
    x * x * (3. - 2. * x)
}

/// One pixel of the surface, before any light.
#[derive(Clone, Copy, Default)]
struct Point {
    /// Which way the ground faces, craters and all.
    normal: [f32; 3],
    /// Which way the sphere under it faces.
    round: [f32; 3],
    albedo: f32,
    warmth: f32,
    /// How much of the pixel the moon covers.
    cover: f32,
}

struct Surface {
    points: Vec<Point>,
    /// Brightness by how squarely the sun strikes, flatter than a plain ball's.
    shade: Vec<f32>,
}

/// The surface at the width it's drawn, worked out the first time and kept: the window and the
/// menu bar panel each have a moon of one size.
fn surface(width: usize) -> &'static Surface {
    static MADE: Mutex<Vec<(usize, &'static Surface)>> = Mutex::new(Vec::new());
    let mut made = MADE.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((_, surface)) = made.iter().find(|(made, _)| *made == width) {
        return surface;
    }
    let surface: &'static Surface = Box::leak(Box::new(Surface::new(width)));
    made.push((width, surface));
    surface
}

/// Splits `out` into bands of whole rows, and fills them all at once.
fn in_bands<T: Send>(out: &mut [T], width: usize, fill: impl Fn(Range<usize>, &mut [T]) + Sync) {
    let bands = std::thread::available_parallelism().map_or(1, |n| n.get().min(8));
    let rows = width.div_ceil(bands);
    std::thread::scope(|threads| {
        for (n, band) in out.chunks_mut(rows * width).enumerate() {
            let fill = &fill;
            threads.spawn(move || fill(n * rows * width..n * rows * width + band.len(), band));
        }
    });
}

impl Surface {
    fn new(width: usize) -> Self {
        let noise = Noise::new();
        let craters = craters();
        let place = |n: usize| {
            let at = |n: usize| (n as f32 + 0.5) / width as f32 * 2. - 1.;
            (at(n % width), at(n / width))
        };
        // Height, albedo and warmth.
        let mut ground = vec![[0f32; 3]; width * width];
        in_bands(&mut ground, width, |range, band| {
            for (out, n) in band.iter_mut().zip(range) {
                let (x, y) = place(n);
                if x * x + y * y <= 1.01 {
                    *out = ground_at(on_sphere(x, y), &noise, &craters);
                }
            }
        });
        let mut points = vec![Point::default(); width * width];
        in_bands(&mut points, width, |range, band| {
            for (out, n) in band.iter_mut().zip(range) {
                let (x, y) = place(n);
                let cover = ((1. - x.hypot(y)) * width as f32 / 2. + 0.5).clamp(0., 1.);
                if cover == 0. {
                    continue;
                }
                let round = on_sphere(x, y);
                // Slopes near the edge are seen too obliquely to be worth much.
                let relief = width as f32 / 4. * smooth(0.10, 0.60, round[2]);
                let (column, row) = (n % width, n / width);
                let height = |column: usize, row: usize| {
                    ground[row.min(width - 1) * width + column.min(width - 1)][0]
                };
                let across = height(column + 1, row) - height(column.saturating_sub(1), row);
                let down = height(column, row + 1) - height(column, row.saturating_sub(1));
                let normal = [x - across * relief, y - down * relief, round[2]];
                let length = dot(normal, normal).sqrt().max(f32::EPSILON);
                *out = Point {
                    normal: normal.map(|n| n / length),
                    round,
                    albedo: ground[n][1],
                    warmth: ground[n][2],
                    cover,
                };
            }
        });
        Self {
            points,
            shade: (0..=1024).map(|n| (n as f32 / 1024.).powf(0.56)).collect(),
        }
    }

    /// The moon in this light, as straight RGBA.
    fn lit(&self, light: Light, day: bool) -> Vec<u8> {
        let (sin, cos) = (light.turn * PI).sin_cos();
        let lift = if light.turn < 0.2 { 0.10 } else { 0. };
        let sun = [-sin * 0.93, -sin * 0.367 - lift, cos];
        // A new moon keeps a faint edge, so it can be found at all.
        let dark = smooth(0.55, 1., light.turn);
        let mut out = vec![0; self.points.len() * 4];
        for (pixel, p) in out.as_chunks_mut::<4>().0.iter_mut().zip(&self.points) {
            if p.cover == 0. {
                continue;
            }
            let sphere = dot(p.round, sun);
            let mut sunlit = 0.;
            if sphere > -0.05 {
                let slope = dot(p.normal, sun).clamp(0., 1.);
                sunlit = self.shade[(slope * 1024.) as usize] * smooth(-0.05, 0.10, sphere);
            }
            let color = if day {
                by_day(p, sunlit, light.red)
            } else {
                by_night(p, sunlit, light.red, dark)
            };
            let [r, g, b, a] = color;
            for (out, n) in pixel.iter_mut().zip([r, g, b, a * p.cover]) {
                *out = (n * 255. + 0.5) as u8;
            }
        }
        out
    }
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn by_night(p: &Point, sunlit: f32, red: f32, dark: f32) -> [f32; 4] {
    let bright = sunlit * p.albedo * 1.17;
    let [x, y, z] = p.round;
    // The Earth lights what the sun doesn't.
    let earth = (0.095 + 0.05 * z) * (0.42 + 0.62 * p.albedo) * (1. - (bright * 1.7).min(1.));
    let rim = 0.5 * dark * (1. - z).powi(5) * smooth(0.25, -0.9, x * 0.5 + y * 0.7);
    let plain = [
        bright * (0.985 + 0.02 * p.warmth) + earth * 1.12 + rim * 0.8,
        bright * (0.955 + 0.004 * p.warmth) + earth * 1.34 + rim * 0.86,
        bright * (0.905 - 0.055 * p.warmth) + earth * 2.65 + rim,
    ];
    let u = sunlit * p.albedo;
    let eclipsed = [u * 0.95 + 0.05, u * u * 0.44 + 0.02, u * u * 0.27 + 0.035];
    let [r, g, b] = blend(plain, eclipsed, red);
    [r, g, b, 1.]
}

/// By day the sky shows through whatever the sun doesn't reach.
fn by_day(p: &Point, sunlit: f32, red: f32) -> [f32; 4] {
    let bright = sunlit * p.albedo * 1.17;
    let sea = 1. - p.albedo;
    let pale = 1. - 0.16 * sea;
    let plain = [pale, pale * 1.004, (pale * 1.03).min(1.)];
    let relief = 0.42 + 0.68 * bright.min(1.);
    let eclipsed = [
        (0.90 - 0.34 * sea) * relief,
        (0.43 - 0.36 * sea) * relief,
        (0.34 - 0.24 * sea) * relief,
    ];
    let shows = (bright * 0.98).clamp(0., 1.).powf(0.8) * 0.99;
    let shows = (0.05 + shows * (1. - 0.60 * (0.93 - p.albedo).max(0.))).clamp(0., 1.);
    let solid = (0.12 + bright * 2.2).clamp(0., 1.);
    let [r, g, b] = blend(plain, eclipsed, red);
    [r, g, b, shows + (solid - shows) * red]
}

fn blend(from: [f32; 3], to: [f32; 3], share: f32) -> [f32; 3] {
    std::array::from_fn(|n| from[n] + (to[n] - from[n]) * share)
}

/// The ground's height, albedo and warmth at a place on the sphere.
fn ground_at(at: [f32; 3], noise: &Noise, craters: &[Crater]) -> [f32; 3] {
    let [x, y, z] = at;
    let scaled = |by: f32, dx: f32, dy: f32, dz: f32| [x * by + dx, y * by + dy, z * by + dz];
    // The seas' shores wander.
    let wander_x = (noise.layers(scaled(2.6, 7., 0., 0.), 6) - 0.49) * 0.36;
    let wander_y = (noise.layers(scaled(2.6, 0., 19., 0.), 6) - 0.49) * 0.36;
    let mut sea = 0.;
    for [cx, cy, rx, ry, turn, depth] in SEAS {
        let (dx, dy) = (x + wander_x - cx, y + wander_y - cy);
        let (sin, cos) = turn.sin_cos();
        let out = ((dx * cos + dy * sin) / rx).hypot((dy * cos - dx * sin) / ry);
        sea = 1. - (1. - sea) * (1. - depth * (1. - smooth(0.62, 1.22, out)));
    }
    let land = 1. - 0.8 * sea;
    let broad = noise.layers(scaled(2.2, 31., 0., 0.), 4) - 0.48;
    let middling = noise.layers(scaled(8., 0., 0., 3.), 5) - 0.48;
    let fine = noise.layers(scaled(15., 3., 0., 0.), 5) - 0.48;
    let mut albedo =
        0.90 + broad * 0.16 + middling * 0.20 * (1. - 0.35 * sea) - sea * (0.37 + broad * 0.30);
    let mut height = (fine * 0.022 + middling * 0.012) * land;

    for crater in craters {
        let [dx, dy, dz] = [0, 1, 2].map(|n| at[n] - crater.at[n]);
        let out = (dx * dx + dy * dy + dz * dz).sqrt() / crater.radius;
        if out < 1.6 {
            let deep = crater.radius * 0.21 * (1. - 0.55 * sea);
            let rim = 1. - smooth(1., 1.6, out);
            if out < 1. {
                height += deep * (out * out * 1.15 - 0.80);
                albedo -= 0.03 * (1. - 0.5 * sea);
            } else {
                height += deep * 0.35 * rim;
                albedo += 0.05 * rim * (1. - 0.5 * sea);
            }
        }
        let rays = crater.rays;
        if rays == 0. || out > 30. {
            continue;
        }
        let away = dx.hypot(dy).max(f32::EPSILON);
        let (u, v) = (dx / away, dy / away);
        let streaks = noise.at([u * 5. + rays * 90., v * 5., 3.]) * 0.6
            + noise.at([u * 13., v * 13. + rays * 50., 9.]) * 0.55;
        let streak = ((streaks - 0.50) * 2.6).clamp(0., 1.).powf(1.3)
            * (0.55 + 0.9 * noise.at(scaled(9., 0., 0., rays * 7.)));
        let reach = if rays > 0.9 { 26. } else { 8. };
        albedo += (0.24 * streak * (1. - smooth(1., reach, out))
            + 0.20 * (1. - smooth(0.6, 2.6, out)))
            * (0.5 + 0.5 * rays);
    }
    [
        height,
        albedo.clamp(0.3, 1.12),
        smooth(-0.1, 0.2, broad) * (1. - sea) + 0.25 * sea,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    const NIGHT: bool = false;

    fn moon() -> Moon {
        let moon = Moon::new(20.);
        moon.view(Phase::Sharing, 20., Look::new(true), false);
        moon
    }

    #[test]
    fn a_change_of_phase_sweeps_and_then_rests() {
        let moon = moon();
        assert!(!moon.step(Phase::Sharing, 5.));
        assert!(moon.step(Phase::Paused, 6.));
        let mut last = Light::of(Phase::Sharing).turn;
        for frame in 1..69 {
            assert!(moon.step(Phase::Paused, 6. + frame as f64 / 60.));
            let turn = moon.drawn.get().unwrap().0.turn;
            assert!(turn > last, "frame {frame}: {turn} after {last}");
            last = turn;
        }
        assert!(!moon.step(Phase::Paused, 6. + SWEEP));
        assert_eq!(moon.drawn.get(), Some((Light::of(Phase::Paused), NIGHT)));
        assert!(!moon.step(Phase::Paused, 9.));
    }

    #[test]
    fn a_sweep_can_turn_back_from_where_it_is() {
        let moon = moon();
        moon.step(Phase::Error, 0.);
        moon.step(Phase::Error, 0.6);
        let halfway = moon.drawn.get().unwrap().0;
        assert!(halfway.red > 0.3 && halfway.red < 0.9);
        assert!(moon.step(Phase::Sharing, 0.61));
        assert_eq!(moon.drawn.get().unwrap().0, halfway);
        assert!(!moon.step(Phase::Sharing, 0.61 + SWEEP));
        assert_eq!(moon.drawn.get().unwrap().0, Light::of(Phase::Sharing));
    }

    #[test]
    fn an_earlier_clock_finishes_the_sweep() {
        let moon = moon();
        moon.step(Phase::Paused, 60.);
        moon.step(Phase::Paused, 60.5);
        assert!(!moon.step(Phase::Paused, 0.));
        assert_eq!(moon.drawn.get().unwrap().0, Light::of(Phase::Paused));
    }

    #[test]
    fn reduced_motion_lands_at_once() {
        let moon = moon();
        moon.step(Phase::Paused, 1.);
        moon.view(Phase::Paused, 20., Look::new(true), true);
        assert_eq!(moon.drawn.get(), Some((Light::of(Phase::Paused), NIGHT)));
        assert!(!moon.step(Phase::Paused, 1.1));
    }

    #[test]
    fn the_light_shrinks_from_full_to_new() {
        let width = 64;
        let surface = Surface::new(width);
        let brightness = |phase| {
            let pixels = surface.lit(Light::of(phase), false);
            assert_eq!(pixels[3], 0, "the corner is sky");
            pixels.iter().map(|n| *n as usize).sum::<usize>()
        };
        let phases = [Phase::Sharing, Phase::Warning, Phase::Paused, Phase::New];
        assert!(phases.map(brightness).is_sorted_by(|a, b| a > b));
    }
}
