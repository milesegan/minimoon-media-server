//! "oll", the start of the name, hanging from the top edge. The l's stay as they are. The o is a
//! ring that shows how much of what was chosen is being shared.
use super::look::{GOLD, LETTER_CREAM};
use rune::{el, Color, El, Pixels, Spring};
use std::{cell::Cell, f32::consts::TAU};

/// The name's proportions, from Ollumo's brand guide: the space between letters is 50 for a stem
/// of 116, the o is four stems across and its hole two.
const SPACE: f32 = 50. / 116.;
const RING: f32 = 4.;
const HOLE: f32 = 0.5;
/// What isn't shared, over the background.
const EMPTY: f32 = 0.25;

/// How long the ring takes to fill or empty, in seconds.
const SWEEP: f64 = 0.8;
/// How long covers take to lose or regain their color, to finish with the ring.
pub const FADE: Spring = Spring::new(0.8, 0.);

/// The letters' width when an l is `stem` wide.
pub const fn width(stem: f32) -> f32 {
    stem * (RING + 2. + 2. * SPACE)
}

#[derive(Clone, Copy)]
struct Sweep {
    from: f32,
    to: f32,
    start: f64,
}

/// The letters on screen, and how full their ring is now.
pub struct Letters {
    /// The width of an l in points, at its largest.
    stem: f32,
    ring: Pixels,
    drawn: Cell<Option<f32>>,
    sweep: Cell<Option<Sweep>>,
}

impl Letters {
    pub fn new(stem: f32) -> Self {
        Self {
            stem,
            ring: Pixels::new(),
            drawn: Cell::new(None),
            sweep: Cell::new(None),
        }
    }

    /// The letters standing `baseline` points down from an edge that's `above` the parent's top.
    /// [`Self::step`] moves the ring to a new share; the first time, or with `still`, it's there
    /// at once.
    pub fn view(&self, share: f32, stem: f32, baseline: f32, above: f32, still: bool) -> El {
        if still || self.drawn.get().is_none() {
            self.sweep.set(None);
            self.draw(share);
        }
        let ring = RING * stem;
        let l = |n: f32| {
            el().absolute(ring + SPACE * stem + n * (1. + SPACE) * stem, -above)
                .size(stem, baseline + above)
                .fill(Color::srgb(LETTER_CREAM))
        };
        el().key("letters")
            .size(width(stem), baseline)
            .a11y_hidden()
            .child(
                el().absolute(0., baseline - ring)
                    .size(ring, ring)
                    .pixels(&self.ring),
            )
            .child(l(0.))
            .child(l(1.))
    }

    /// Moves the ring on to `now`, in seconds. True while there's further to go.
    pub fn step(&self, share: f32, now: f64) -> bool {
        let Some(drawn) = self.drawn.get() else {
            return false;
        };
        let sweep = match self.sweep.get() {
            Some(sweep) if sweep.to == share => sweep,
            _ if drawn == share => {
                self.sweep.set(None);
                return false;
            }
            _ => Sweep {
                from: drawn,
                to: share,
                start: now,
            },
        };
        let done = ((now - sweep.start) / SWEEP) as f32;
        // A window that closed halfway may open with an earlier clock.
        let more = (0. ..1.).contains(&done);
        self.draw(if more {
            sweep.from + (share - sweep.from) * done * done * (3. - 2. * done)
        } else {
            share
        });
        self.sweep.set(more.then_some(sweep));
        more
    }

    fn draw(&self, share: f32) {
        if self.drawn.replace(Some(share)) == Some(share) {
            return;
        }
        // Sharp on a display with two pixels to the point.
        let width = (self.stem * RING * 2.) as u32;
        self.ring.set(width, width, ring(width, share));
    }
}

/// A gold ring filled clockwise from the top, as straight RGBA.
fn ring(width: u32, share: f32) -> Vec<u8> {
    let radius = width as f32 / 2.;
    let [_, r, g, b] = GOLD.to_be_bytes();
    let [_, er, eg, eb] = LETTER_CREAM.to_be_bytes();
    let mut out = Vec::with_capacity((width * width * 4) as usize);
    for n in 0..width * width {
        let x = (n % width) as f32 + 0.5 - radius;
        let y = (n / width) as f32 + 0.5 - radius;
        let from_centre = x.hypot(y);
        let cover = (radius - from_centre + 0.5).clamp(0., 1.)
            * (from_centre - radius * HOLE + 0.5).clamp(0., 1.);
        // The ends are smoothed over a pixel, like the edges.
        let turn = x.atan2(-y).rem_euclid(TAU);
        let filled = match share {
            s if s <= 0. => 0.,
            s if s >= 1. => 1.,
            s => {
                let past_start = turn.min(TAU - turn) * from_centre;
                let before_end = (s * TAU - turn) * from_centre;
                (before_end + 0.5).clamp(0., 1.) * (past_start + 0.5).min(1.)
            }
        };
        let alpha = filled + EMPTY * (1. - filled);
        let mix = |gold: u8, empty: u8| {
            let gold = gold as f32 * filled;
            ((gold + empty as f32 * EMPTY * (1. - filled)) / alpha).round() as u8
        };
        out.extend([
            mix(r, er),
            mix(g, eg),
            mix(b, eb),
            (alpha * cover * 255.).round() as u8,
        ]);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn letters() -> Letters {
        let letters = Letters::new(8.);
        letters.view(1., 8., 60., 0., false);
        letters
    }

    #[test]
    fn a_change_sweeps_and_then_rests() {
        let letters = letters();
        assert!(!letters.step(1., 5.));
        assert!(letters.step(0., 6.));
        let mut last = 1.;
        for frame in 1..48 {
            assert!(letters.step(0., 6. + frame as f64 / 60.));
            let now = letters.drawn.get().unwrap();
            assert!(now < last, "frame {frame}: {now} after {last}");
            last = now;
        }
        assert!(!letters.step(0., 6. + SWEEP));
        assert_eq!(letters.drawn.get(), Some(0.));
        assert!(!letters.step(0., 9.));
    }

    #[test]
    fn a_sweep_can_turn_back_from_where_it_is() {
        let letters = letters();
        letters.step(0., 0.);
        letters.step(0., SWEEP / 2.);
        assert_eq!(letters.drawn.get(), Some(0.5));
        assert!(letters.step(1., 0.41));
        assert_eq!(letters.drawn.get(), Some(0.5));
        assert!(!letters.step(1., 0.41 + SWEEP));
        assert_eq!(letters.drawn.get(), Some(1.));
    }

    #[test]
    fn an_earlier_clock_finishes_the_sweep() {
        let letters = letters();
        letters.step(0., 60.);
        letters.step(0., 60.4);
        assert!(!letters.step(0., 0.));
        assert_eq!(letters.drawn.get(), Some(0.));
    }

    #[test]
    fn reduced_motion_lands_at_once() {
        let letters = letters();
        letters.step(0., 1.);
        letters.view(0., 8., 60., 0., true);
        assert_eq!(letters.drawn.get(), Some(0.));
        assert!(!letters.step(0., 1.1));
    }

    #[test]
    fn the_ring_fills_clockwise_and_its_hole_stays_open() {
        let at = |share, x: usize, y: usize| {
            let pixels = ring(64, share);
            let n = (y * 64 + x) * 4;
            <[u8; 4]>::try_from(&pixels[n..n + 4]).unwrap()
        };
        let [_, r, g, b] = GOLD.to_be_bytes();
        let gold = [r, g, b, 255];
        for share in [0., 0.5, 1.] {
            assert_eq!(at(share, 32, 32)[3], 0, "the hole");
            assert_eq!(at(share, 0, 0)[3], 0, "the corner");
        }
        assert_eq!((at(1., 56, 32), at(1., 8, 32)), (gold, gold));
        assert_eq!(at(0.5, 56, 32), gold);
        assert_eq!(at(0.5, 8, 32)[3], 64);
        assert_eq!(at(0., 56, 32)[3], 64);
    }
}
