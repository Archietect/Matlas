//! What shows that Massif is working: a small grid of dots lighting in a
//! pattern, in the accent colour, rather than a turning arc.
//!
//! The pattern is chosen in Settings ▸ Appearance. With Reduce motion on, a
//! loader is a still frame of its pattern and asks for no repaint.

use crate::theme::{self, Palette};
use egui::{Color32, Rect, Response, Sense, Ui, pos2, vec2};
use serde::{Deserialize, Serialize};

/// The dots on a side of the grid.
const N: usize = 5;

/// How the dots of a loader light.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Pattern {
    /// A dot running round the edge, a tail after it.
    #[default]
    Orbit,
    /// Rings going out from the middle.
    Ripple,
    /// A column of light sweeping to and fro.
    Scan,
    /// Drops falling down the columns, each at its pace.
    Rain,
    /// Columns rising and falling, as a sound meter's.
    Bars,
    /// A dot winding in from the corner to the middle.
    Spiral,
    /// Waves crossing it from corner to corner.
    Sweep,
    /// Dots lighting here and there.
    Twinkle,
}

impl Pattern {
    pub const ALL: [Pattern; 8] = [Pattern::Orbit, Pattern::Ripple, Pattern::Scan, Pattern::Rain, Pattern::Bars, Pattern::Spiral, Pattern::Sweep, Pattern::Twinkle];

    pub fn label(self) -> &'static str {
        match self {
            Pattern::Orbit => tr!("Orbit"),
            Pattern::Ripple => tr!("Ripple"),
            Pattern::Scan => tr!("Scan"),
            Pattern::Rain => tr!("Rain"),
            Pattern::Bars => tr!("Bars"),
            Pattern::Spiral => tr!("Spiral"),
            Pattern::Sweep => tr!("Sweep"),
            Pattern::Twinkle => tr!("Twinkle"),
        }
    }

    /// How lit the dot at column `x`, row `y` (from the top) is at `t`
    /// seconds: 0 dark to 1 fully lit.
    pub fn light(self, x: usize, y: usize, t: f64) -> f32 {
        let (fx, fy) = (x as f64, y as f64);
        let c = (N - 1) as f64 / 2.0;
        let v = match self {
            Pattern::Orbit => {
                let ring = perimeter();
                match ring.iter().position(|&p| p == (x, y)) {
                    Some(i) => tail(t * 11.0, i, ring.len(), 5.0),
                    // The middle breathes slowly.
                    None if (x, y) == (2, 2) => 0.25 + 0.25 * (t * 3.0).sin(),
                    None => 0.0,
                }
            }
            Pattern::Ripple => {
                let d = ((fx - c).powi(2) + (fy - c).powi(2)).sqrt();
                let w = (d / 3.0 - t * 0.9).rem_euclid(1.0);
                pulse(w, 0.28)
            }
            Pattern::Scan => {
                // A triangle wave over the columns, to and fro.
                let p = (t * 0.9).rem_euclid(2.0);
                let head = if p < 1.0 { p } else { 2.0 - p } * (N - 1) as f64;
                (1.0 - (fx - head).abs() / 1.4).max(0.0).powf(1.4)
            }
            Pattern::Rain => {
                let pace = 1.2 + 0.35 * hash(x, 7);
                let head = ((t * pace + hash(x, 3) * 2.0).rem_euclid(1.6)) * N as f64 - 1.0;
                let k = head - fy;
                if (0.0..3.2).contains(&k) { (1.0 - k / 3.2).powi(2) } else { 0.0 }
            }
            Pattern::Bars => {
                let h = 1.0 + 3.6 * (0.5 + 0.5 * (t * (3.0 + 1.3 * hash(x, 11)) + hash(x, 5) * 6.3).sin());
                let from_bottom = (N - 1 - y) as f64;
                if from_bottom + 1.0 <= h {
                    0.45 + 0.55 * (from_bottom + 1.0) / h
                } else if from_bottom < h {
                    (h - from_bottom) * 0.8
                } else {
                    0.0
                }
            }
            Pattern::Spiral => {
                let path = spiral();
                let i = path.iter().position(|&p| p == (x, y)).unwrap_or(0);
                tail(t * 14.0, i, path.len() + 6, 7.0)
            }
            Pattern::Sweep => {
                let w = ((fx + fy) / (2.0 * (N - 1) as f64) * 0.8 - t * 0.85).rem_euclid(1.0);
                pulse(w, 0.3)
            }
            Pattern::Twinkle => {
                let phase = hash(x, y * 13 + 1);
                let pace = 0.55 + 0.5 * hash(y, x * 17 + 2);
                let s = (std::f64::consts::TAU * (t * pace + phase)).sin().max(0.0);
                s.powi(4)
            }
        };
        v.clamp(0.0, 1.0) as f32
    }

    /// A moment that shows the pattern well, for a still loader.
    fn still_time(self) -> f64 {
        match self {
            Pattern::Orbit => 0.9,
            Pattern::Ripple => 0.5,
            Pattern::Scan => 0.4,
            Pattern::Rain => 0.7,
            Pattern::Bars => 0.6,
            Pattern::Spiral => 1.2,
            Pattern::Sweep => 0.5,
            Pattern::Twinkle => 0.8,
        }
    }
}

/// A light at the head of a run of `len` places, at `head` (wrapping), a
/// tail `length` long after it: how lit place `i` is.
fn tail(head: f64, i: usize, len: usize, length: f64) -> f64 {
    let k = (head - i as f64).rem_euclid(len as f64);
    if k < length { (1.0 - k / length).powf(1.5) } else { 0.0 }
}

/// A band of light at the start of each turn of `w` (0 to 1), `width` wide.
fn pulse(w: f64, width: f64) -> f64 {
    if w < width { (std::f64::consts::PI * w / width).sin() } else { 0.0 }
}

/// A number from 0 to 1 that looks random, the same for the same `a`, `b`.
fn hash(a: usize, b: usize) -> f64 {
    let mut h = (a as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (b as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F);
    h ^= h >> 29;
    h = h.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h ^= h >> 32;
    (h % 10_000) as f64 / 10_000.0
}

/// The dots of the edge, clockwise from the top left.
fn perimeter() -> Vec<(usize, usize)> {
    let m = N - 1;
    let mut v: Vec<(usize, usize)> = (0..m).map(|x| (x, 0)).collect();
    v.extend((0..m).map(|y| (m, y)));
    v.extend((0..m).map(|k| (m - k, m)));
    v.extend((0..m).map(|k| (0, m - k)));
    v
}

/// Every dot, winding clockwise from the top left to the middle.
fn spiral() -> Vec<(usize, usize)> {
    let mut v = Vec::with_capacity(N * N);
    let (mut lo, mut hi) = (0usize, N - 1);
    while lo <= hi {
        for x in lo..=hi {
            v.push((x, lo));
        }
        for y in lo + 1..=hi {
            v.push((hi, y));
        }
        if lo < hi {
            for x in (lo..hi).rev() {
                v.push((x, hi));
            }
            for y in (lo + 1..hi).rev() {
                v.push((lo, y));
            }
        }
        lo += 1;
        if hi == 0 {
            break;
        }
        hi -= 1;
    }
    v
}

fn key() -> egui::Id {
    egui::Id::unique("massif loader pattern")
}

/// The pattern the loaders of `ctx` show.
pub fn pattern(ctx: &egui::Context) -> Pattern {
    ctx.data(|d| d.get_temp(key())).unwrap_or_default()
}

pub fn set_pattern(ctx: &egui::Context, p: Pattern) {
    ctx.data_mut(|d| d.insert_temp(key(), p));
}

/// A loader `size` points square, in the pattern of the settings.
pub fn loader(ui: &mut Ui, size: f32) -> Response {
    let p = pattern(ui.ctx());
    loader_of(ui, size, p)
}

/// A loader `size` points square, in pattern `p`.
pub fn loader_of(ui: &mut Ui, size: f32, p: Pattern) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(size, size), Sense::hover());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ProgressIndicator, true, tr!("Working")));
    paint(ui, rect, p);
    response
}

/// A loader drawn over `rect` (a square in its middle), in pattern `p`.
pub fn paint(ui: &Ui, rect: Rect, p: Pattern) {
    if !ui.is_rect_visible(rect) {
        return;
    }
    let pal = Palette::of(ui);
    let still = theme::reduce_motion(ui.ctx());
    let t = if still { p.still_time() } else { ui.input(|i| i.time) };
    if !still {
        ui.ctx().request_repaint();
    }
    let side = rect.width().min(rect.height());
    let cell = side / N as f32;
    let r = (cell * 0.31).max(0.8);
    let origin = rect.center() - vec2(side, side) / 2.0;
    let dark = dim(&pal);
    let painter = ui.painter();
    for y in 0..N {
        for x in 0..N {
            let l = p.light(x, y, t);
            let c = pos2(origin.x + (x as f32 + 0.5) * cell, origin.y + (y as f32 + 0.5) * cell);
            painter.circle_filled(c, r, theme::mix(dark, pal.accent, l));
        }
    }
}

/// The colour of a dot not lit: a faint grey over what is under it.
fn dim(pal: &Palette) -> Color32 {
    theme::mix(pal.panel, pal.text, if pal.dark { 0.16 } else { 0.13 })
}

/// The side of a dot of a progress bar, and the gap between two.
pub const BAR_DOT: f32 = 3.0;
pub const BAR_GAP: f32 = 2.0;
/// The height of a progress bar of two rows of dots.
pub const BAR_H: f32 = 2.0 * BAR_DOT + BAR_GAP;

/// How far a twinkling dot is lit at `t`: 0 to 1, each dot at its pace.
fn twinkle(x: usize, y: usize, t: f64) -> f64 {
    let phase = hash(x, y * 13 + 1);
    let pace = 0.7 + 0.6 * hash(y, x * 17 + 2);
    (std::f64::consts::TAU * (t * pace + phase)).sin().max(0.0).powi(2)
}

/// How lit dot `x` of `n` columns, row `y`, of a progress bar is: 0 dark,
/// 1 the accent. The columns fill from the left with `fraction`, the few
/// at the leading edge twinkling; with no fraction, a soft wave travels
/// along. `t` is the time in seconds, none for a still bar (Reduce motion):
/// a plain fill, the wave where it stands. `waiting`: no new figure has come
/// for a while, and a soft glint runs over the lit dots so that the bar does
/// not look stopped.
pub fn bar_light(x: usize, y: usize, n: usize, fraction: Option<f32>, t: Option<f64>, waiting: bool) -> f32 {
    let fx = x as f64;
    let v = match fraction {
        Some(f) => {
            let f = f.clamp(0.0, 1.0) as f64;
            let lit = f * n as f64;
            // Twinkling only while the work runs.
            let tw = match t {
                Some(t) if f < 1.0 => twinkle(x, y, t),
                _ => 0.0,
            };
            if fx + 1.0 <= lit {
                // Lit; the three columns behind the edge flicker, less and
                // less away from it.
                let d = lit - (fx + 1.0);
                let glint = match t {
                    Some(t) if waiting && f < 1.0 => {
                        // Across the lit dots in two seconds, then a pause.
                        let head = (t * 0.5).rem_euclid(1.6) / 1.2 * (lit + 6.0) - 3.0;
                        let g = (fx + 0.8 * y as f64 - head) / 2.5;
                        0.35 * (-g * g).exp()
                    }
                    _ => 0.0,
                };
                1.0 - 0.5 * (1.0 - d / 3.0).max(0.0) * tw - glint
            } else if fx < lit {
                // The column the edge is in: as lit as it is filled.
                (lit - fx) * (0.55 + 0.45 * tw)
            } else {
                // A glimmer in the two columns ahead.
                let k = fx - lit;
                0.3 * (1.0 - k / 2.0).max(0.0) * tw
            }
        }
        None => {
            let span = n as f64 + 12.0;
            let head = match t {
                Some(t) => (t * 16.0).rem_euclid(span) - 6.0,
                None => n as f64 * 0.4,
            };
            // A little slanted, the lower row behind.
            let d = (fx + 0.8 * y as f64 - head) / 3.0;
            (-d * d).exp()
        }
    };
    v.clamp(0.0, 1.0) as f32
}

/// A progress bar of dots drawn over `rect`: as many rows of square dots as
/// its height holds, filled from the left in the accent up to `fraction`,
/// or a wave travelling along them when the end is not known. Asks for
/// repaints while it moves, none with Reduce motion or once full.
pub fn paint_bar(ui: &Ui, rect: Rect, fraction: Option<f32>) {
    paint_bar_waiting(ui, rect, fraction, false);
}

/// [`paint_bar`], a glint over its lit dots while `waiting` for a figure.
pub fn paint_bar_waiting(ui: &Ui, rect: Rect, fraction: Option<f32>, waiting: bool) {
    if !ui.is_rect_visible(rect) {
        return;
    }
    let pal = Palette::of(ui);
    let still = theme::reduce_motion(ui.ctx());
    let moving = !still && fraction.is_none_or(|f| f < 1.0);
    let t = (!still).then(|| ui.input(|i| i.time));
    if moving {
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(33));
    }
    let pitch = BAR_DOT + BAR_GAP;
    let n = (((rect.width() + BAR_GAP) / pitch).floor() as usize).max(1);
    let rows = (((rect.height() + BAR_GAP) / pitch).floor() as usize).max(1);
    // Centred in the rect, the dots on whole points.
    let used = vec2(n as f32 * pitch - BAR_GAP, rows as f32 * pitch - BAR_GAP);
    let ppp = ui.ctx().pixels_per_point();
    let o = rect.center() - used / 2.0;
    let origin = pos2((o.x * ppp).round() / ppp, (o.y * ppp).round() / ppp);
    // In high contrast the dots to come stand out more, so the bar's end shows.
    let dark = if pal.high { theme::mix(pal.panel, pal.text, 0.3) } else { dim(&pal) };
    let radius = (BAR_DOT * 0.25) as u8;
    let painter = ui.painter();
    for y in 0..rows {
        for x in 0..n {
            let l = bar_light(x, y, n, fraction, t, waiting);
            let r = Rect::from_min_size(origin + vec2(x as f32 * pitch, y as f32 * pitch), vec2(BAR_DOT, BAR_DOT));
            painter.rect_filled(r, radius, theme::mix(dark, pal.accent, l));
        }
    }
}

/// What a progress bar shows of the figures a piece of work reports: it
/// eases toward each new one rather than jumping, and while none comes it
/// creeps on slowly, never as far as the next figure is likely to be and
/// never back, so that it does not look stopped; done, it is full at once.
/// From its pace it reckons the time left, once that is worth saying.
#[derive(Debug, Clone, Copy, Default)]
pub struct Smooth {
    /// What the bar shows, and the last figure reported.
    shown: f32,
    target: f32,
    /// When the figure last moved, and the last frame.
    changed: f64,
    frame: f64,
    /// When the bar first showed, with its figure then.
    first: (f64, f32),
    /// The size of a step of the figure, and the time between two, on
    /// average.
    step: f32,
    every: f64,
    /// When the work should end, as reckoned so far.
    end: Option<f64>,
}

impl Smooth {
    /// A bar first shown at `now`, `reported` done.
    pub fn new(reported: f32, now: f64) -> Smooth {
        let r = reported.clamp(0.0, 1.0);
        Smooth { shown: r, target: r, changed: now, frame: now, first: (now, r), step: 0.0, every: 0.0, end: None }
    }

    /// What to show at `now` of `reported`; `still` (Reduce motion): the
    /// figure itself.
    pub fn show(&mut self, reported: f32, now: f64, still: bool) -> f32 {
        let r = reported.clamp(0.0, 1.0);
        // Another piece of work, or one shown again after a while.
        if now - self.frame > 2.0 || r < self.target - 0.02 {
            *self = Smooth::new(r, now);
        }
        let dt = (now - self.frame).clamp(0.0, 0.1);
        self.frame = now;
        if r >= 1.0 {
            self.target = 1.0;
            self.shown = 1.0;
            return 1.0;
        }
        if r > self.target + 1e-4 {
            let (inc, gap) = (r - self.target, now - self.changed);
            self.step = if self.step == 0.0 { inc } else { 0.7 * self.step + 0.3 * inc };
            self.every = if self.every == 0.0 { gap } else { 0.7 * self.every + 0.3 * gap };
            self.target = r;
            self.changed = now;
            self.reckon(now);
        }
        if still {
            self.shown = self.target;
            return self.shown;
        }
        // Creep toward most of the way to where the next figure should be.
        let gap = if self.step > 0.0 { self.step } else { 0.05 }.min((1.0 - self.target) * 0.5);
        let cap = self.target + 0.8 * gap;
        let tau = self.every.max(2.0);
        let aim = self.target + (cap - self.target) * (1.0 - (-(now - self.changed) / tau).exp()) as f32;
        let next = self.shown + (aim - self.shown) * (1.0 - (-dt / 0.25).exp()) as f32;
        self.shown = self.shown.max(next).max(self.target - 0.25).min(0.999);
        self.shown
    }

    /// Whether no figure has come for a while: the bar glints meanwhile.
    pub fn waiting(&self, now: f64) -> bool {
        self.target < 1.0 && now - self.changed > 1.5
    }

    fn reckon(&mut self, now: f64) {
        let (t0, f0) = self.first;
        let (spent, done) = (now - t0, (self.target - f0) as f64);
        if done < 0.1 || spent < 3.0 {
            return;
        }
        let end = now + spent * (1.0 - self.target as f64) / done;
        self.end = Some(self.end.map_or(end, |e| 0.7 * e + 0.3 * end));
    }

    /// The seconds left, once the work is a tenth done and has run a few
    /// seconds.
    pub fn left(&self, now: f64) -> Option<f64> {
        self.end.filter(|_| self.target < 1.0).map(|e| (e - now).max(0.0))
    }
}

/// "About 40 s left", "about 3 min left", for `secs` left.
pub fn time_left(secs: f64) -> String {
    if secs < 10.0 {
        tr!("a few seconds left").to_owned()
    } else if secs < 90.0 {
        tr!("about {s} s left", s = ((secs / 5.0).round() * 5.0) as u32)
    } else {
        tr!("about {m} min left", m = (secs / 60.0).round() as u32)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each pattern lights some dots and leaves some dark, now and then,
    /// and moves: the dots differ from one moment to the next.
    #[test]
    fn every_pattern_moves() {
        for p in Pattern::ALL {
            let frame = |t: f64| -> Vec<f32> { (0..N * N).map(|k| p.light(k % N, k / N, t)).collect() };
            let mut lit = 0.0f32;
            for k in 0..40 {
                let f = frame(k as f64 * 0.1);
                lit = lit.max(f.iter().copied().fold(0.0, f32::max));
                assert!(f.iter().all(|v| (0.0..=1.0).contains(v)), "{p:?} out of range");
            }
            assert!(lit > 0.8, "{p:?} never lights fully");
            assert_ne!(frame(0.0), frame(0.15), "{p:?} does not move");
            assert!(frame(p.still_time()).iter().any(|v| *v > 0.5), "{p:?} is dark when still");
        }
    }

    /// A bar is lit up to its fraction and dark beyond, still or moving;
    /// full, it is all lit; the wave lights some dots and moves.
    #[test]
    fn a_bar_fills_to_its_fraction() {
        let n = 40;
        for t in [None, Some(0.0), Some(1.3), Some(7.7)] {
            for f in [0.0f32, 0.27, 0.5, 1.0] {
                let lit = (f * n as f32).floor() as usize;
                for y in 0..2 {
                    for x in 0..n {
                        let v = bar_light(x, y, n, Some(f), t, false);
                        assert!((0.0..=1.0).contains(&v));
                        if x < lit {
                            assert!(v >= 0.5, "{f} {t:?} column {x}: {v}");
                        }
                        if x >= lit + 3 {
                            assert_eq!(v, 0.0, "{f} {t:?} column {x}");
                        }
                    }
                }
            }
            assert!((0..n).all(|x| bar_light(x, 0, n, Some(1.0), t, true) == 1.0));
        }
        // Still, the fill is plain: the lit columns fully lit.
        assert!((0..10).all(|x| bar_light(x, 1, n, Some(0.27), None, true) == 1.0));
        let wave = |t: f64| -> Vec<f32> { (0..n).map(|x| bar_light(x, 0, n, None, Some(t), false)).collect() };
        assert!(wave(1.0).iter().any(|v| *v > 0.9));
        assert!(wave(1.0).iter().any(|v| *v < 0.05));
        assert_ne!(wave(1.0), wave(1.2));
    }

    /// The shown share eases toward each figure, creeps on while none comes
    /// but never past the next, never goes back, and is full at the end;
    /// still, it is the figure itself. The time left comes once the work is
    /// a tenth done.
    #[test]
    fn a_bar_eases_and_creeps() {
        let mut s = Smooth::new(0.0, 0.0);
        let mut t = 0.0;
        let mut last = 0.0;
        let frame = |s: &mut Smooth, r: f32, t: &mut f64| {
            *t += 1.0 / 30.0;
            s.show(r, *t, false)
        };
        // A quarter every five seconds.
        for k in 0..4 {
            let r = k as f32 * 0.25;
            for _ in 0..150 {
                let v = frame(&mut s, r, &mut t);
                assert!(v >= last, "{v} after {last}");
                assert!(v < r + 0.25, "{v} past the next figure {}", r + 0.25);
                last = v;
            }
            if k == 1 {
                assert!(s.waiting(t));
            }
            // Eased: it is near the figure soon after it came.
            assert!(last >= r - 0.01, "{last} behind {r}");
        }
        assert!(last > 0.76, "it crept on: {last}");
        assert!(s.left(t).is_some());
        assert_eq!(frame(&mut s, 1.0, &mut t), 1.0);
        let mut still = Smooth::new(0.0, 0.0);
        assert_eq!(still.show(0.27, 0.5, true), 0.27);
        assert_eq!(still.show(0.27, 9.0, true), 0.27);
        assert!(still.left(9.0).is_none());
        // Another piece of work: from its start.
        assert_eq!(still.show(0.0, 9.5, true), 0.0);
    }

    #[test]
    fn the_spiral_and_the_edge_cover_their_dots() {
        let s = spiral();
        assert_eq!(s.len(), N * N);
        assert_eq!(s.last(), Some(&(2, 2)));
        let mut sorted = s.clone();
        sorted.sort();
        sorted.dedup();
        assert_eq!(sorted.len(), N * N);
        assert_eq!(perimeter().len(), 4 * (N - 1));
    }
}
