//! Travel in Minecraft terms: how long a distance takes on foot, on a
//! horse, in a boat, with an elytra…, and the Travel range tool, rings
//! around the pointer (or a point clicked) at the distance each way of
//! going covers in a given time, to lay out a map for its players.
//!
//! Distances are straight and flat, as the crow flies over the map, unless
//! a ring follows the land: then it is the edge of the land reached in its
//! time, slower uphill, swimming or stopped by cliffs on foot, on water
//! alone in a boat (see [`flood`]).

use crate::doc::Document;
use crate::theme::{self, Icon, Palette};
use crate::tools::ToolState;
use egui::{Color32, FontId, Pos2, Rect, Stroke, StrokeKind, Ui, vec2};
use massif_core::compose::block_top;
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, mpsc};

/// A Minecraft day, in seconds of real time: 20 minutes.
pub const DAY: f64 = 1200.0;

/// A way of going about the world.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Mode {
    Walk,
    Sprint,
    SprintJump,
    Horse,
    Boat,
    BoatIce,
    Minecart,
    Elytra,
}

impl Mode {
    pub const ALL: [Mode; 8] = [Mode::Walk, Mode::Sprint, Mode::SprintJump, Mode::Horse, Mode::Boat, Mode::BoatIce, Mode::Minecart, Mode::Elytra];

    /// Its speed on flat ground, in blocks a second. From the Minecraft
    /// Wiki (Java Edition): walking 4.317, sprinting 5.612, sprint-jumping
    /// about 7.127 ("Sprinting", "Movement"); a fast horse about 9.5 of the
    /// 4.8–14.2 horses have ("Horse"); a boat 8.0 on water and about 40 on
    /// packed ice ("Boat"); a minecart at most 8.0 on powered rails
    /// ("Minecart"); an elytra boosted by rockets about 33.5 in level
    /// flight ("Elytra").
    pub const fn speed(self) -> f64 {
        match self {
            Mode::Walk => 4.317,
            Mode::Sprint => 5.612,
            Mode::SprintJump => 7.127,
            Mode::Horse => 9.5,
            Mode::Boat => 8.0,
            Mode::BoatIce => 40.0,
            Mode::Minecart => 8.0,
            Mode::Elytra => 33.5,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Mode::Walk => tr!("Walking"),
            Mode::Sprint => tr!("Sprinting"),
            Mode::SprintJump => tr!("Sprint-jumping"),
            Mode::Horse => tr!("Fast horse"),
            Mode::Boat => tr!("Boat on water"),
            Mode::BoatIce => tr!("Boat on ice"),
            Mode::Minecart => tr!("Minecart"),
            Mode::Elytra => tr!("Elytra with rockets"),
        }
    }

    /// Whether the land changes how far this way gets: on foot, on a horse
    /// and in a boat on water; not on rails, ice roads or wings.
    pub const fn follows_land(self) -> bool {
        matches!(self, Mode::Walk | Mode::Sprint | Mode::SprintJump | Mode::Horse | Mode::Boat)
    }

    /// How long `blocks` take this way, in seconds.
    pub fn time(self, blocks: f64) -> f64 {
        blocks / self.speed()
    }
}

/// A span of time, as one reads it: "45 s", "2 min 30 s", "12 min",
/// "1 h 21 min".
pub fn duration(secs: f64) -> String {
    let s = secs.max(0.0).round() as u64;
    if s < 60 {
        tr!("{n} s", n = s)
    } else if s < 600 {
        if s.is_multiple_of(60) { tr!("{n} min", n = s / 60) } else { tr!("{m} min {s} s", m = s / 60, s = s % 60) }
    } else {
        let m = (secs / 60.0).round() as u64;
        if m < 60 { tr!("{n} min", n = m) } else if m.is_multiple_of(60) { tr!("{h} h", h = m / 60) } else { tr!("{h} h {m} min", h = m / 60, m = m % 60) }
    }
}

/// A number of Minecraft days, one decimal under ten: "1 MC day",
/// "2.5 MC days", "14 MC days".
pub fn days(n: f64) -> String {
    let rounded = if n < 10.0 { (n * 10.0).round() / 10.0 } else { n.round() };
    trn!("{n} MC day", "{n} MC days", n = rounded)
}

/// How long `blocks` take one way of going: "1 h 21 min (≈ 4 MC days)",
/// the days told from a day on.
pub fn time_to(mode: Mode, blocks: f64) -> String {
    let secs = mode.time(blocks);
    if secs >= DAY { tr!("{time} (≈ {days})", time = duration(secs), days = days(secs / DAY)) } else { duration(secs) }
}

// ------------------------------------------------------------- the rings --

/// What a ring's time is counted in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Unit {
    Minutes,
    #[default]
    Days,
}

/// A ring: how far one way of going gets in a time.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Ring {
    pub amount: f32,
    pub unit: Unit,
    pub mode: Mode,
    /// Follow the land (see [`flood`]) rather than a circle.
    #[serde(default)]
    pub terrain: bool,
}

impl Ring {
    /// Its time, in seconds.
    pub fn seconds(&self) -> f64 {
        match self.unit {
            Unit::Minutes => self.amount as f64 * 60.0,
            Unit::Days => self.amount as f64 * DAY,
        }
    }

    /// Its radius, in blocks.
    pub fn radius(&self) -> f64 {
        self.seconds() * self.mode.speed()
    }

    /// Its time as set: "5 min", "1 MC day".
    pub fn time_label(&self) -> String {
        match self.unit {
            Unit::Minutes => duration(self.seconds()),
            Unit::Days => days(self.amount as f64),
        }
    }

    /// What the map writes on it: "1 MC day · Walking · 5.18 km".
    pub fn label(&self, imperial: bool) -> String {
        tr!("{time} · {mode} · {distance}", time = self.time_label(), mode = self.mode.name(), distance = distance(self.radius(), imperial))
    }

    /// Whether it follows the land: asked for, and a way of going the land
    /// changes.
    pub fn follows_land(&self) -> bool {
        self.terrain && self.mode.follows_land()
    }
}

/// The Travel range tool's settings: its rings, kept with the tools.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Travel {
    pub rings: Vec<Ring>,
    /// The way of going of a ring added.
    pub mode: Mode,
    /// Distances in feet and miles, speeds in miles an hour.
    pub imperial: bool,
    /// The centre, clicked: the rings stay there until Esc. Never saved.
    #[serde(skip)]
    pub pin: Option<(f32, f32)>,
}

impl Default for Travel {
    fn default() -> Self {
        Travel { rings: vec![Ring { amount: 1.0, unit: Unit::Days, mode: Mode::Walk, terrain: false }, Ring { amount: 2.0, unit: Unit::Days, mode: Mode::Walk, terrain: false }], mode: Mode::Walk, imperial: false, pin: None }
    }
}

/// A distance in metres (a block is a metre), or in feet and miles.
pub fn distance(blocks: f64, imperial: bool) -> String {
    if !imperial {
        return crate::measure::length(blocks);
    }
    let feet = blocks * 3.28084;
    if feet < 1000.0 { tr!("{value:.0} ft", value = feet) } else { tr!("{value:.2} mi", value = blocks / 1609.344) }
}

/// A speed in blocks a second, in km/h or in mph.
pub fn speed(blocks_per_second: f64, imperial: bool) -> String {
    if imperial { tr!("{value:.1} mph", value = blocks_per_second * 2.236_94) } else { tr!("{value:.1} km/h", value = blocks_per_second * 3.6) }
}

/// The most rings the tool draws.
pub const MAX_RINGS: usize = 8;

/// A label in a pill, centred on `at`.
fn pill(painter: &egui::Painter, pal: &Palette, at: Pos2, text: String) {
    let galley = painter.layout_no_wrap(text, FontId::proportional(11.5), pal.text);
    let r = Rect::from_center_size(at, galley.size() + vec2(14.0, 6.0));
    painter.rect(r, theme::PILL, pal.panel.gamma_multiply(0.94), Stroke::new(1.0, pal.border), StrokeKind::Inside);
    painter.galley(r.min + vec2(7.0, 3.0), galley, pal.text);
}

/// The rings, smaller first, each with its order (for its shade: the
/// nearer, the stronger) and its place in the tool's list.
fn sorted(rings: &[Ring]) -> Vec<(usize, usize, Ring)> {
    let mut v: Vec<(usize, Ring)> = rings.iter().copied().enumerate().take(MAX_RINGS).filter(|(_, r)| r.radius() > 0.0).collect();
    v.sort_by(|a, b| a.1.radius().total_cmp(&b.1.radius()));
    v.into_iter().enumerate().map(|(k, (i, r))| (k, i, r)).collect()
}

/// A ring's stroke: the accent, fainter outward, over a dark halo that
/// keeps it on light and dark land alike.
fn strokes(pal: &Palette, k: usize, n: usize) -> (Stroke, Stroke) {
    let fade = 1.0 - 0.45 * k as f32 / n.max(2).saturating_sub(1) as f32;
    (Stroke::new(4.0, Color32::from_black_alpha(110)), Stroke::new(2.0, pal.accent.gamma_multiply(fade)))
}

// ------------------------------------------------------ following the land --

/// A column of the grid the land is followed on: the top of its ground (or
/// of the water over it), and the water's depth; `NaN` off the map.
#[derive(Debug, Clone, Copy)]
pub struct Cell {
    pub top: f32,
    pub wet: f32,
}

impl Cell {
    pub const OFF: Cell = Cell { top: f32::NAN, wet: 0.0 };
}

/// Swimming, in blocks a second (the Minecraft Wiki's "Swimming": about 2.2
/// at the surface); a horse swims as slowly.
const SWIM: f32 = 2.2;
/// The steepest rise one climbs on foot or on a horse: a block up for a
/// block across, jumping; steeper is a cliff.
const CLIMB: f32 = 1.0;
/// The steepest drop taken: three blocks down for a block across.
const DROP: f32 = 3.0;

/// The seconds a step of `len` blocks takes this way from `a` to `b`;
/// `None` where there is no way: a cliff on foot, land in a boat, off the
/// map.
pub fn step_time(mode: Mode, len: f32, a: Cell, b: Cell) -> Option<f32> {
    if b.top.is_nan() {
        return None;
    }
    let wet = b.wet > 0.5;
    if mode == Mode::Boat {
        return wet.then(|| len / mode.speed() as f32);
    }
    if wet {
        return Some(len / SWIM);
    }
    let rise = (b.top - a.top) / len;
    if rise > CLIMB || rise < -DROP {
        return None;
    }
    // Slower uphill (a jump every few blocks), and down a steep slope.
    let pace = if rise > 0.0 { 1.0 + 2.5 * rise } else if rise < -1.0 { 1.0 + 0.5 * (-rise - 1.0) } else { 1.0 };
    Some(len * pace / mode.speed() as f32)
}

/// The steps from a cell: its eight neighbours and the eight a knight's
/// move away, so that the reach on level ground is round within 3 %.
const STEPS: [(i32, i32); 16] = [(1, 0), (0, 1), (-1, 0), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1), (1, 2), (2, 1), (-1, 2), (-2, 1), (1, -2), (2, -1), (-1, -2), (-2, -1)];

/// The seconds it takes to reach each cell of an `n` × `n` grid of cells
/// `cell` blocks wide from cell `start`, this way of going, up to `cap`
/// (`INFINITY` past it or out of reach): Dijkstra's shortest paths over
/// the grid. `None` when `cancel` is set before the end.
pub fn flood(cells: &[Cell], n: usize, cell: f32, start: (usize, usize), mode: Mode, cap: f32, cancel: &AtomicBool) -> Option<Vec<f32>> {
    use std::cmp::Reverse;
    use std::collections::BinaryHeap;
    let mut secs = vec![f32::INFINITY; n * n];
    let s = start.1 * n + start.0;
    if s >= secs.len() {
        return Some(secs);
    }
    secs[s] = 0.0;
    let lens: [f32; 16] = STEPS.map(|(dx, dz)| cell * ((dx * dx + dz * dz) as f32).sqrt());
    // Positive floats order as their bits do.
    let mut heap = BinaryHeap::new();
    heap.push(Reverse((0u32, s as u32)));
    let mut popped = 0u32;
    while let Some(Reverse((t, i))) = heap.pop() {
        let (t, i) = (f32::from_bits(t), i as usize);
        if t > secs[i] {
            continue;
        }
        popped += 1;
        if popped.is_multiple_of(16_384) && cancel.load(Ordering::Relaxed) {
            return None;
        }
        let (x, z) = ((i % n) as i32, (i / n) as i32);
        let a = cells[i];
        for (k, (dx, dz)) in STEPS.iter().enumerate() {
            let (bx, bz) = (x + dx, z + dz);
            if bx < 0 || bz < 0 || bx >= n as i32 || bz >= n as i32 {
                continue;
            }
            let j = bz as usize * n + bx as usize;
            // A knight's move goes between two cells: both must let it by.
            if k >= 8 {
                let by = |mx: i32, mz: i32| {
                    let m = cells[mz as usize * n + mx as usize];
                    step_time(mode, lens[k] / 2.0, a, m).is_some() && step_time(mode, lens[k] / 2.0, m, cells[(bz * n as i32 + bx) as usize]).is_some()
                };
                if !by(x + dx / 2, z + dz / 2) || !by(x + dx - dx / 2, z + dz - dz / 2) {
                    continue;
                }
            }
            let Some(dt) = step_time(mode, lens[k], a, cells[j]) else { continue };
            let tb = t + dt;
            if tb < secs[j] && tb <= cap {
                secs[j] = tb;
                heap.push(Reverse((tb.to_bits(), j as u32)));
            }
        }
    }
    Some(secs)
}

/// A piece of a line, in blocks.
pub type Segment = [(f32, f32); 2];

/// Where the time reaches `t` over a grid of times (marching squares):
/// pieces of line between the centres of the cells, `(x0, z0)` the centre
/// of the first.
pub fn contour(secs: &[f32], n: usize, x0: f32, z0: f32, cell: f32, t: f32) -> Vec<Segment> {
    let mut out = Vec::new();
    let v = |x: usize, z: usize| secs[z * n + x].min(1e30);
    for z in 0..n.saturating_sub(1) {
        for x in 0..n - 1 {
            let c = [(x, z), (x + 1, z), (x + 1, z + 1), (x, z + 1)];
            let vals = c.map(|(x, z)| v(x, z));
            let inside = vals.map(|v| v <= t);
            if inside.iter().all(|&b| b) || inside.iter().all(|&b| !b) {
                continue;
            }
            let mut pts: Vec<(f32, f32)> = Vec::with_capacity(4);
            for e in 0..4 {
                let (a, b) = (e, (e + 1) % 4);
                if inside[a] != inside[b] {
                    // Out of reach on one side: halfway.
                    let f = if vals[b] >= 1e30 || vals[a] >= 1e30 { 0.5 } else { ((t - vals[a]) / (vals[b] - vals[a])).clamp(0.0, 1.0) };
                    let (ax, az) = (c[a].0 as f32, c[a].1 as f32);
                    let (bx, bz) = (c[b].0 as f32, c[b].1 as f32);
                    pts.push((x0 + (ax + (bx - ax) * f) * cell, z0 + (az + (bz - az) * f) * cell));
                }
            }
            for p in pts.as_chunks::<2>().0 {
                out.push([p[0], p[1]]);
            }
        }
    }
    out
}

/// The cells the grid is sampled at most on a side.
const GRID: f64 = 512.0;

/// What the ground of the grid is read for: the place, the size of its
/// cells and the map as of a revision.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct GridKey {
    /// The first cell, counted in cells from the map's origin.
    ox: i64,
    oz: i64,
    cell: u32,
    n: usize,
    generation: u64,
    revision: u64,
    dim: usize,
}

/// The ground of a grid, kept to be read again where the next one overlaps
/// it: the pointer moving, most of it is already read.
struct Heights {
    key: GridKey,
    cells: Arc<Vec<Cell>>,
}

/// What a computation is for.
#[derive(Debug, Clone, PartialEq)]
struct Key {
    grid: GridKey,
    /// The rings, as `(place in the list, ring)`, of those following the land.
    rings: Vec<(usize, Ring)>,
}

/// The lines each ring following the land reaches, by its place in the
/// tool's list.
pub struct Reached {
    key: Key,
    pub lines: Vec<(usize, Vec<Segment>)>,
    /// How long flooding the land took.
    pub flood: std::time::Duration,
}

/// The rings following the land: worked out away from the interface,
/// the last done shown until the next is.
#[derive(Default)]
pub struct Reach {
    heights: Option<Heights>,
    /// The ground being read, a few milliseconds a frame.
    reading: Option<(Key, Vec<Cell>, std::time::Duration)>,
    working: Option<(Key, Arc<AtomicBool>, mpsc::Receiver<Reached>)>,
    shown: Option<Arc<Reached>>,
}

/// The grid around `centre` for rings reaching `radius` blocks at most.
fn grid_key(doc: &Document, centre: (f32, f32), radius: f64) -> GridKey {
    let cell = ((2.0 * radius / GRID).ceil().max(1.0) as u32).next_power_of_two();
    let half = (radius / cell as f64).ceil() as i64 + 1;
    let (cx, cz) = ((centre.0 as f64 / cell as f64).floor() as i64, (centre.1 as f64 / cell as f64).floor() as i64);
    GridKey { ox: cx - half, oz: cz - half, cell, n: (2 * half + 1) as usize, generation: doc.generation, revision: doc.revision, dim: doc.dim }
}

/// Read the ground of a grid, reusing what `old` read of it.
#[cfg(test)]
fn read_heights(doc: &Document, key: GridKey, old: Option<&Heights>) -> Vec<Cell> {
    let mut cells = Vec::with_capacity(key.n * key.n);
    read_some(doc, key, old, &mut cells, None);
    cells
}

/// Go on reading the ground of a grid into `cells`, until it is whole or
/// `until` is past; whether it is whole.
fn read_some(doc: &Document, key: GridKey, old: Option<&Heights>, cells: &mut Vec<Cell>, until: Option<std::time::Instant>) -> bool {
    use crate::measure::Ground;
    let n = key.n;
    let c = key.cell as i64;
    let mut ground = crate::measure::DocGround::new(doc);
    let same = old.filter(|o| o.key.cell == key.cell && o.key.generation == key.generation && o.key.revision == key.revision && o.key.dim == key.dim);
    while cells.len() < n * n {
        if until.is_some_and(|u| cells.len().is_multiple_of(64) && std::time::Instant::now() >= u) {
            return false;
        }
        let (x, z) = ((cells.len() % n) as i64, (cells.len() / n) as i64);
        let (gx, gz) = (key.ox + x, key.oz + z);
        if let Some(o) = same {
            let (ox, oz) = (gx - o.key.ox, gz - o.key.oz);
            if ox >= 0 && oz >= 0 && (ox as usize) < o.key.n && (oz as usize) < o.key.n {
                cells.push(o.cells[oz as usize * o.key.n + ox as usize]);
                continue;
            }
        }
        // The cell's middle column stands for it.
        let (bx, bz) = (gx * c + c / 2, gz * c + c / 2);
        cells.push(match ground.col(bx as i32, bz as i32, false) {
            Some(col) => {
                let top = block_top(col.height) as f32;
                let wet = col.water.map_or(0.0, |w| (w as f32 + 1.0 - top).max(0.0));
                Cell { top: top + wet, wet }
            }
            None => Cell::OFF,
        });
    }
    true
}

impl Reach {
    /// The lines of the rings following the land around `centre`: the last
    /// worked out (for this centre or one before), a new one started when
    /// the centre, the rings or the map changed.
    pub fn get(&mut self, ctx: &egui::Context, doc: &Document, centre: (f32, f32), rings: &[Ring]) -> Option<Arc<Reached>> {
        let following: Vec<(usize, Ring)> = rings.iter().copied().enumerate().take(MAX_RINGS).filter(|(_, r)| r.follows_land() && r.radius() > 0.0).collect();
        if following.is_empty() {
            return None;
        }
        let radius = following.iter().map(|(_, r)| r.radius()).fold(0.0, f64::max);
        let key = Key { grid: grid_key(doc, centre, radius), rings: following };
        // Done?
        if let Some((_, _, rx)) = &self.working
            && let Ok(done) = rx.try_recv()
        {
            self.shown = Some(Arc::new(done));
            self.working = None;
        }
        let known = self.shown.as_ref().is_some_and(|s| s.key == key) || self.working.as_ref().is_some_and(|w| w.0 == key);
        if !known {
            if let Some((_, cancel, _)) = self.working.take() {
                cancel.store(true, Ordering::Relaxed);
            }
            if self.reading.as_ref().is_none_or(|r| r.0 != key) {
                self.reading = Some((key.clone(), Vec::with_capacity(key.grid.n * key.grid.n), std::time::Duration::ZERO));
            }
        }
        // Read the ground a few milliseconds a frame, so that a map whose
        // tiles are not decoded yet never holds the interface up.
        if let Some((k, cells, spent)) = &mut self.reading {
            let t = std::time::Instant::now();
            let whole = read_some(doc, k.grid, self.heights.as_ref(), cells, Some(t + std::time::Duration::from_millis(6)));
            *spent += t.elapsed();
            if !whole {
                ctx.request_repaint();
                return self.shown.clone();
            }
            if std::env::var_os("MASSIF_PERF").is_some() {
                eprintln!("travel: ground of {}² cells read in {:.1?}", k.grid.n, spent);
            }
            let (key, cells, _) = self.reading.take()?;
            let cells = Arc::new(cells);
            self.heights = Some(Heights { key: key.grid, cells: cells.clone() });
            let cancel = Arc::new(AtomicBool::new(false));
            let (tx, rx) = mpsc::channel();
            let (job_key, stop, ctx) = (key.clone(), cancel.clone(), ctx.clone());
            std::thread::spawn(move || {
                if let Some(done) = reach(&cells, job_key, &stop) {
                    if std::env::var_os("MASSIF_PERF").is_some() {
                        eprintln!("travel: land flooded in {:.1?}", done.flood);
                    }
                    let _ = tx.send(done);
                    ctx.request_repaint();
                }
            });
            self.working = Some((key.clone(), cancel, rx));
        }
        // Until the new one is done, the last, wherever it was.
        self.shown.clone()
    }
}

/// Flood the grid for each way of going of `key`'s rings, as far as the
/// longest of them, and draw each ring's line.
fn reach(cells: &[Cell], key: Key, cancel: &AtomicBool) -> Option<Reached> {
    let t = std::time::Instant::now();
    let g = key.grid;
    let cell = g.cell as f32;
    let half = g.n / 2;
    let (x0, z0) = ((g.ox as f32 + 0.5) * cell, (g.oz as f32 + 0.5) * cell);
    let mut lines = Vec::new();
    let mut modes: Vec<Mode> = key.rings.iter().map(|(_, r)| r.mode).collect();
    modes.dedup();
    let mut done: Vec<Mode> = Vec::new();
    for mode in modes {
        if done.contains(&mode) {
            continue;
        }
        done.push(mode);
        let cap = key.rings.iter().filter(|(_, r)| r.mode == mode).map(|(_, r)| r.seconds() as f32).fold(0.0, f32::max);
        let secs = flood(cells, g.n, cell, (half, half), mode, cap, cancel)?;
        for (i, r) in key.rings.iter().filter(|(_, r)| r.mode == mode) {
            lines.push((*i, contour(&secs, g.n, x0, z0, cell, r.seconds() as f32)));
        }
    }
    Some(Reached { key, lines, flood: t.elapsed() })
}

/// The tool's work on the rings following the land, kept with the
/// interface.
fn reach_state(ctx: &egui::Context) -> Arc<Mutex<Reach>> {
    ctx.data_mut(|d| d.get_temp_mut_or_default::<Arc<Mutex<Reach>>>(egui::Id::unique("travel reach")).clone())
}

/// The lines of a ring following the land, if worked out.
fn ring_lines(reached: &Option<Arc<Reached>>, i: usize) -> Option<&[Segment]> {
    reached.as_ref()?.lines.iter().find(|(k, _)| *k == i).map(|(_, l)| l.as_slice())
}

/// The rings over the map around `centre` (in blocks); `to_screen` maps
/// blocks to points.
pub fn draw_map(ui: &Ui, painter: &egui::Painter, to_screen: &dyn Fn(f64, f64) -> Pos2, doc: &Document, centre: (f32, f32), travel: &Travel) {
    let pal = Palette::of(ui);
    let (cx, cz) = (centre.0 as f64, centre.1 as f64);
    let c = to_screen(cx, cz);
    let rings = sorted(&travel.rings);
    let clip = painter.clip_rect();
    let reached = reach_state(ui.ctx()).lock().ok().and_then(|mut r| r.get(ui.ctx(), doc, centre, &travel.rings));
    for &(k, i, ring) in rings.iter().rev() {
        let (under, line) = strokes(&pal, k, rings.len());
        if ring.follows_land() {
            let Some(segs) = ring_lines(&reached, i) else { continue };
            let mut top: Option<Pos2> = None;
            for s in segs {
                let (a, b) = (to_screen(s[0].0 as f64, s[0].1 as f64), to_screen(s[1].0 as f64, s[1].1 as f64));
                painter.line_segment([a, b], under);
                painter.line_segment([a, b], line);
                if clip.contains(a) && top.is_none_or(|t| a.y < t.y) {
                    top = Some(a);
                }
            }
            if let Some(t) = top {
                pill(painter, &pal, t, ring.label(travel.imperial));
            }
            continue;
        }
        let r = (to_screen(cx + ring.radius(), cz).x - c.x).abs();
        // Far out of sight, or smaller than a dot: nothing to draw.
        if r < 2.0 || (c.distance(clip.center()) - r).abs() > clip.size().length() {
            continue;
        }
        painter.circle_stroke(c, r, under);
        painter.circle_stroke(c, r, line);
        // Its label at its top, or where the top is out of sight, at the
        // top of what shows of it.
        let top = if c.y - r >= clip.top() + 12.0 { egui::pos2(c.x, c.y - r) } else { egui::pos2(c.x.clamp(clip.left() + 80.0, clip.right() - 80.0), clip.top() + 14.0 + 22.0 * k as f32) };
        pill(painter, &pal, top, ring.label(travel.imperial));
    }
    painter.circle(c, 4.0, pal.accent, Stroke::new(2.0, Color32::WHITE));
}

/// The rings in a 3D view, laid on the ground; `to_screen` maps a point of
/// the world to the view, `None` behind the eyes.
pub fn draw_3d(ui: &Ui, painter: &egui::Painter, to_screen: &dyn Fn([f32; 3]) -> Option<Pos2>, doc: &Document, centre: (f32, f32), travel: &Travel) {
    let pal = Palette::of(ui);
    let reached = reach_state(ui.ctx()).lock().ok().and_then(|mut r| r.get(ui.ctx(), doc, centre, &travel.rings));
    let mut ground = crate::measure::DocGround::new(doc);
    let mut height = |x: f32, z: f32| crate::measure::Ground::col(&mut ground, x.floor() as i32, z.floor() as i32, false).map(|c| block_top(c.height) as f32 + 0.15);
    let rings = sorted(&travel.rings);
    for &(k, i, ring) in rings.iter().rev() {
        let (under, line) = strokes(&pal, k, rings.len());
        if ring.follows_land() {
            let Some(segs) = ring_lines(&reached, i) else { continue };
            let mut label: Option<Pos2> = None;
            for s in segs {
                let p = |(x, z): (f32, f32), height: &mut dyn FnMut(f32, f32) -> Option<f32>| height(x, z).and_then(|y| to_screen([x, y, z]));
                if let (Some(a), Some(b)) = (p(s[0], &mut height), p(s[1], &mut height)) {
                    painter.line_segment([a, b], under);
                    painter.line_segment([a, b], line);
                    label.get_or_insert(a);
                }
            }
            if let Some(p) = label {
                pill(painter, &pal, p - vec2(0.0, 12.0), ring.label(travel.imperial));
            }
            continue;
        }
        let r = ring.radius() as f32;
        // A point every few blocks, 64 to 720 of them.
        let n = ((r * std::f32::consts::TAU / 4.0) as usize).clamp(64, 720);
        let mut run: Vec<Pos2> = Vec::new();
        let mut label = None;
        let flush = |run: &mut Vec<Pos2>| {
            if run.len() > 1 {
                painter.add(egui::Shape::line(run.clone(), under));
                painter.add(egui::Shape::line(std::mem::take(run), line));
            }
            run.clear();
        };
        for i in 0..=n {
            let a = i as f32 / n as f32 * std::f32::consts::TAU;
            let (x, z) = (centre.0 + r * a.sin(), centre.1 - r * a.cos());
            match height(x, z).and_then(|y| to_screen([x, y, z])) {
                Some(p) => {
                    label.get_or_insert(p);
                    run.push(p);
                }
                None => flush(&mut run),
            }
        }
        flush(&mut run);
        if let Some(p) = label {
            pill(painter, &pal, p - vec2(0.0, 12.0), ring.label(travel.imperial));
        }
    }
    if let Some(p) = height(centre.0, centre.1).and_then(|y| to_screen([centre.0, y, centre.1])) {
        painter.circle(p, 4.0, pal.accent, Stroke::new(2.0, Color32::WHITE));
    }
}

/// Where the rings are: the pin, or else the pointer.
pub fn centre(travel: &Travel, pointer: Option<(f32, f32)>) -> Option<(f32, f32)> {
    travel.pin.or(pointer)
}

// ---------------------------------------------------------------- panels --

/// The tool's options, in Tool Settings: its rings, each a time, a unit
/// and a way of going.
pub fn settings(ui: &mut Ui, tools: &mut ToolState) {
    use crate::widgets::{Field, button, button_group, combo, row, switch, well};
    let travel = &mut tools.travel;
    let imperial = travel.imperial;
    well(ui, |ui| {
        row(ui, tr!("Distances"), |ui| {
            let on = [!travel.imperial, travel.imperial];
            if let Some(k) = button_group(ui, "travel units", &[tr!("Metric"), tr!("Imperial")], &on) {
                travel.imperial = k == 1;
            }
        });
    });
    let mut remove = None;
    for (i, ring) in travel.rings.iter_mut().enumerate() {
        ui.add_space(6.0);
        // A well a ring: its time, its way of going, whether it follows the
        // land, and how far it reaches.
        well(ui, |ui| {
            row(ui, tr!("Duration"), |ui| {
                let max = if ring.unit == Unit::Days { 100.0 } else { 600.0 };
                ui.add(Field::new(&mut ring.amount, 0.1..=max).max_decimals(1).width(56.0));
            });
            row(ui, tr!("Unit"), |ui| {
                let units = [Unit::Minutes, Unit::Days];
                if let Some(k) = button_group(ui, &format!("travel unit {i}"), &[tr!("min"), tr!("MC days")], &units.map(|u| ring.unit == u)) {
                    ring.unit = units[k];
                }
            });
            row(ui, tr!("Way"), |ui| {
                let width = (ui.available_width() - 60.0).clamp(80.0, 170.0);
                combo(("travel mode", i)).width(width).selected_text(ring.mode.name()).show_ui(ui, |ui| {
                    for m in Mode::ALL {
                        ui.selectable_value(&mut ring.mode, m, tr!("{mode} · {speed}", mode = m.name(), speed = speed(m.speed(), imperial)));
                    }
                });
            });
            if ring.mode.follows_land() {
                row(ui, tr!("Follow the land"), |ui| {
                    switch(ui, &mut ring.terrain).on_hover_text(tr!("Slower uphill, swimming across water, stopped by cliffs on foot; a boat stays on water"));
                });
            }
            let reach = if ring.follows_land() { tr!("At most {distance}", distance = distance(ring.radius(), imperial)) } else { distance(ring.radius(), imperial) };
            row(ui, &reach, |ui| {
                if ui.add(egui::Button::new(theme::glyph(Icon::X).to_string()).frame(false)).on_hover_text(tr!("Remove this ring")).clicked() {
                    remove = Some(i);
                }
            });
        });
    }
    if travel.rings.is_empty() {
        ui.add_space(6.0);
        ui.label(egui::RichText::new(tr!("No ring")).color(Palette::of(ui).weak));
    }
    if let Some(i) = remove {
        travel.rings.remove(i);
    }
    ui.add_space(6.0);
    ui.horizontal_wrapped(|ui| {
        let add = ui.add_enabled_ui(travel.rings.len() < MAX_RINGS, |ui| button(ui, theme::with_icon(Icon::Plus, tr!("Add")))).inner;
        if add.on_hover_text(tr!("Add a ring")).clicked() {
            let last = travel.rings.last().copied();
            travel.rings.push(last.unwrap_or(Ring { amount: 5.0, unit: Unit::Minutes, mode: travel.mode, terrain: false }));
        }
        if ui.add_enabled_ui(travel.pin.is_some(), |ui| button(ui, theme::with_icon(Icon::X, tr!("Unpin")))).inner.clicked() {
            travel.pin = None;
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn durations_read_as_one_says_them() {
        assert_eq!(duration(0.4), "0 s");
        assert_eq!(duration(45.0), "45 s");
        assert_eq!(duration(150.0), "2 min 30 s");
        assert_eq!(duration(300.0), "5 min");
        assert_eq!(duration(12.0 * 60.0 + 20.0), "12 min");
        assert_eq!(duration(3600.0), "1 h");
        assert_eq!(duration(81.0 * 60.0), "1 h 21 min");
        assert_eq!(days(1.0), "1 MC day");
        assert_eq!(days(2.5), "2.5 MC days");
        assert_eq!(days(4.04), "4 MC days");
        assert_eq!(days(14.4), "14 MC days");
    }

    /// 21 km walked: 81 minutes, about four Minecraft days; a short way
    /// tells no days.
    #[test]
    fn travel_times() {
        let km21 = 21_060.0;
        assert_eq!(time_to(Mode::Walk, km21), "1 h 21 min (≈ 4.1 MC days)");
        assert_eq!(time_to(Mode::Elytra, km21), "10 min");
        assert_eq!(time_to(Mode::Sprint, 100.0), "18 s");
        assert_eq!(time_to(Mode::Boat, 8.0 * 1200.0), "20 min (≈ 1 MC day)");
        for m in Mode::ALL {
            assert!(m.speed() > 4.0 && m.speed() < 50.0, "{m:?}");
        }
    }

    /// A ring's radius is its time by its speed: a Minecraft day's walk
    /// is 1,200 s × 4.317 b/s.
    #[test]
    fn ring_radii() {
        let day = Ring { amount: 1.0, unit: Unit::Days, mode: Mode::Walk, terrain: false };
        assert!((day.radius() - 5180.4).abs() < 1e-6, "{}", day.radius());
        let elytra = Ring { amount: 3.0, unit: Unit::Minutes, mode: Mode::Elytra, terrain: false };
        assert!((elytra.radius() - 6030.0).abs() < 1e-6);
        assert_eq!(day.label(false), "1 MC day · Walking · 5.18 km");
        assert_eq!(Ring { amount: 5.0, unit: Unit::Minutes, mode: Mode::Walk, terrain: false }.label(false), "5 min · Walking · 1.30 km");
        let t = Travel::default();
        assert_eq!(t.rings.len(), 2);
        let s = sorted(&[elytra, day, Ring { amount: 0.0, ..day }]);
        assert_eq!(s.iter().map(|(k, i, r)| (*k, *i, r.mode)).collect::<Vec<_>>(), vec![(0, 1, Mode::Walk), (1, 0, Mode::Elytra)], "smaller first, none empty");
    }

    fn flat(n: usize) -> Vec<Cell> {
        vec![Cell { top: 64.0, wet: 0.0 }; n * n]
    }

    /// On level ground the land's reach is the ring: round within 3 %.
    #[test]
    fn reach_on_level_ground_is_round() {
        let n = 201;
        let secs = flood(&flat(n), n, 4.0, (100, 100), Mode::Walk, 1e9, &AtomicBool::new(false)).unwrap();
        for (x, z) in [(200, 100), (100, 0), (200, 200), (150, 0), (0, 125)] {
            let d = 4.0 * (((x as f32 - 100.0).powi(2) + (z as f32 - 100.0).powi(2)).sqrt());
            let straight = d / Mode::Walk.speed() as f32;
            let t = secs[z * n + x];
            assert!(t >= straight * 0.999 && t <= straight * 1.03, "({x}, {z}): {t} against {straight}");
        }
        // The contour at a minute is about 259 blocks from the centre.
        let line = contour(&secs, n, 0.0, 0.0, 4.0, 60.0);
        assert!(!line.is_empty());
        for s in &line {
            let r = ((s[0].0 - 400.0).powi(2) + (s[0].1 - 400.0).powi(2)).sqrt();
            assert!((r - 259.0).abs() < 10.0, "{r}");
        }
    }

    /// A wall on foot is a cliff: the way round it; a hill is slower; water
    /// is swum; a boat keeps to the water.
    #[test]
    fn the_land_slows_and_stops() {
        let n = 101;
        let stop = AtomicBool::new(false);
        // A cliff 20 blocks high across the grid, a gap at its south end.
        let mut cells = flat(n);
        for z in 0..90 {
            cells[z * n + 60].top = 84.0;
        }
        let secs = flood(&cells, n, 1.0, (50, 50), Mode::Walk, 1e9, &stop).unwrap();
        let open = flood(&flat(n), n, 1.0, (50, 50), Mode::Walk, 1e9, &stop).unwrap();
        assert!(secs[50 * n + 70] > open[50 * n + 70] * 2.0, "round the cliff: {} against {}", secs[50 * n + 70], open[50 * n + 70]);
        // A slope of one in two up to the east: slower than level.
        let hill: Vec<Cell> = (0..n * n).map(|i| Cell { top: 64.0 + (i % n) as f32 * 0.5, wet: 0.0 }).collect();
        let up = flood(&hill, n, 1.0, (50, 50), Mode::Walk, 1e9, &stop).unwrap();
        assert!(up[50 * n + 90] > open[50 * n + 90] * 2.0);
        assert!((up[50 * n + 10] - open[50 * n + 10]).abs() < 0.01, "down a gentle slope as fast as level");
        // A lake to the east: swum, slower; a boat crosses it, not the land.
        let lake: Vec<Cell> = (0..n * n).map(|i| if i % n >= 50 { Cell { top: 62.0, wet: 4.0 } } else { Cell { top: 64.0, wet: 0.0 } }).collect();
        let swim = flood(&lake, n, 1.0, (50, 50), Mode::Walk, 1e9, &stop).unwrap();
        assert!(swim[50 * n + 90] > open[50 * n + 90] * 1.9);
        let boat = flood(&lake, n, 1.0, (50, 50), Mode::Boat, 1e9, &stop).unwrap();
        assert!(boat[50 * n + 90].is_finite() && boat[50 * n + 10].is_infinite());
        // Capped: nothing past the time asked.
        let capped = flood(&flat(n), n, 1.0, (50, 50), Mode::Walk, 5.0, &stop).unwrap();
        assert!(capped[50 * n + 100 - 1].is_infinite() && capped[50 * n + 60].is_finite());
        // Stopped when asked.
        assert!(flood(&flat(513), 513, 1.0, (256, 256), Mode::Walk, 1e9, &AtomicBool::new(true)).is_none());
    }

    #[test]
    fn imperial_units() {
        assert_eq!(distance(100.0, true), "328 ft");
        assert_eq!(distance(5180.4, true), "3.22 mi");
        assert_eq!(distance(5180.4, false), "5.18 km");
        assert_eq!(speed(4.317, false), "15.5 km/h");
        assert_eq!(speed(4.317, true), "9.7 mph");
        let day = Ring { amount: 1.0, unit: Unit::Days, mode: Mode::Walk, terrain: true };
        assert_eq!(day.label(true), "1 MC day · Walking · 3.22 mi");
        assert!(day.follows_land() && !Ring { mode: Mode::Elytra, ..day }.follows_land());
    }

    /// The time the land's reach takes: the whole grid flooded (512 cells
    /// on a side, rough land), and on a real map (`MASSIF_TRAVEL_WORLD`)
    /// reading its ground and flooding it for a day's walk and a horse's.
    #[test]
    #[ignore]
    fn reach_timings() {
        let n = 515;
        let cells: Vec<Cell> = (0..n * n).map(|i| {
            let (x, z) = ((i % n) as f32, (i / n) as f32);
            Cell { top: 80.0 + 30.0 * (x * 0.05).sin() * (z * 0.04).cos() + 8.0 * (x * 0.31 + z * 0.17).sin(), wet: 0.0 }
        }).collect();
        let best = (0..5).map(|_| {
            let t = std::time::Instant::now();
            flood(&cells, n, 16.0, (257, 257), Mode::Walk, 2400.0, &AtomicBool::new(false)).unwrap();
            t.elapsed()
        }).min().unwrap();
        eprintln!("flood of {n}² cells: {best:.1?}");
        let Some(path) = std::env::var_os("MASSIF_TRAVEL_WORLD") else { return };
        let world = massif_format::load(std::path::Path::new(&path)).unwrap();
        let doc = Document::new(world, None, 1);
        let ((a, b), centre) = {
            let (lo, hi) = doc.dimension().bounds().unwrap();
            let s = massif_core::coords::TILE_SIZE as f32;
            ((lo, hi), ((lo.x + hi.x + 1) as f32 * s / 2.0, (lo.z + hi.z + 1) as f32 * s / 2.0))
        };
        eprintln!("map {}×{} tiles", b.x - a.x + 1, b.z - a.z + 1);
        for ring in [Ring { amount: 1.0, unit: Unit::Days, mode: Mode::Walk, terrain: true }, Ring { amount: 10.0, unit: Unit::Minutes, mode: Mode::Walk, terrain: true }, Ring { amount: 1.0, unit: Unit::Days, mode: Mode::Horse, terrain: true }] {
            let key = Key { grid: grid_key(&doc, centre, ring.radius()), rings: vec![(0, ring)] };
            let t = std::time::Instant::now();
            let cells = read_heights(&doc, key.grid, None);
            let read = t.elapsed();
            // Moved by a cell: most of it read already.
            let moved = GridKey { ox: key.grid.ox + 1, ..key.grid };
            let t = std::time::Instant::now();
            read_heights(&doc, moved, Some(&Heights { key: key.grid, cells: Arc::new(cells.clone()) }));
            let again = t.elapsed();
            let done = reach(&cells, key.clone(), &AtomicBool::new(false)).unwrap();
            let reached = done.lines[0].1.iter().map(|s| (s[0].0 - centre.0).hypot(s[0].1 - centre.1)).fold(0.0f32, f32::max);
            eprintln!("{}: grid {}² of {} blocks; ground read {read:.1?} ({again:.1?} moved a cell), flood {:.1?}; {} pieces, farthest {:.0} of {:.0} blocks", ring.label(false), key.grid.n, key.grid.cell, done.flood, done.lines[0].1.len(), reached, ring.radius());
        }
    }
}
