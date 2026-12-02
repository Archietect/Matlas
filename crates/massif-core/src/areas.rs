//! Graph areas: the parts of a map a terrain graph is applied to, each
//! blended into the map around it.
//!
//! An area is a shape on the map (a rectangle, an ellipse, a drawn outline,
//! or a painted mask taken from a selection) with a border inside its
//! outline: the graph's result is applied whole in the middle and fades into
//! the map across the border, along a falloff curve. Nothing outside the
//! outline is ever written. A map holds any number of areas, each with its
//! own graph (kept in the map's settings, [`crate::world::WorldMeta::area_graphs`])
//! or the map's; a *protected* area holds no graph, and keeps
//! every Apply (the whole map's and the areas') out of its outline, fading
//! across its border the other way.
//!
//! The first Apply of an area keeps the map's ground under it as it was
//! (its [`GraphArea::base`]): later ones blend into that again, so that
//! applying twice gives the same map as applying once, and the graph's Map
//! node reads the map as it was before the area was ever applied.
//!
//! [`Weights`] give each column the share of the graph's result it takes,
//! 0 to 1, kept by tile: a tile wholly inside is one number, so an area
//! over a huge map costs little.

use crate::coords::{BlockRect, TILE_AREA, TILE_SIZE, TilePos, local_index};
use crate::level::Blob;
use crate::selection::{HALF, Selection, Shape};
use crate::tile::Tile;
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

/// The widest border, in blocks.
pub const MAX_BORDER: u32 = 512;

/// How the graph's result fades into the map across an area's border, from
/// its outline (0) to the inside of the border (1).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Falloff {
    /// Evenly.
    Linear,
    /// Slowly at both ends, so that the land meets the map without a crease.
    #[default]
    Smooth,
    /// Quickly near the outline, slowly inside: the graph's result reaches
    /// far out.
    Wide,
    /// Slowly near the outline, quickly inside: the map holds far in.
    Narrow,
}

impl Falloff {
    pub const ALL: [Falloff; 4] = [Falloff::Smooth, Falloff::Linear, Falloff::Wide, Falloff::Narrow];

    pub fn label(self) -> &'static str {
        match self {
            Falloff::Linear => "Linear",
            Falloff::Smooth => "Smooth",
            Falloff::Wide => "Wide",
            Falloff::Narrow => "Narrow",
        }
    }

    /// The share at `t` (0 at the outline, 1 at the inside of the border).
    #[inline]
    pub fn at(self, t: f32) -> f32 {
        let t = t.clamp(0.0, 1.0);
        let smooth = |t: f32| t * t * (3.0 - 2.0 * t);
        match self {
            Falloff::Linear => t,
            Falloff::Smooth => t * t * t * (t * (t * 6.0 - 15.0) + 10.0),
            Falloff::Wide => smooth(1.0 - (1.0 - t) * (1.0 - t)),
            Falloff::Narrow => smooth(t * t),
        }
    }
}

/// The outline of an area.
#[derive(Debug, Clone, PartialEq)]
pub enum AreaShape {
    Rect(BlockRect),
    /// The ellipse inscribed in a rectangle.
    Ellipse(BlockRect),
    /// A closed outline, in continuous blocks.
    Polygon(Vec<(f32, f32)>),
    /// A painted mask: the columns of a selection weighing at least half.
    Mask(Arc<Selection>),
}

impl AreaShape {
    /// The columns it may cover.
    pub fn bounds(&self) -> BlockRect {
        match self {
            AreaShape::Rect(r) | AreaShape::Ellipse(r) => *r,
            AreaShape::Polygon(p) => Shape::Polygon(p.clone()).bounds(),
            AreaShape::Mask(m) => m.column_bounds().unwrap_or(BlockRect::new(0, 0, 0, 0)),
        }
    }

    /// The columns inside, as a selection (255 inside, nothing outside).
    pub fn coverage(&self) -> Selection {
        match self {
            AreaShape::Rect(r) => Selection::shape(&Shape::Rect(*r)),
            AreaShape::Ellipse(r) => Selection::shape(&Shape::Ellipse(*r)),
            AreaShape::Polygon(p) => Selection::shape(&Shape::Polygon(p.clone())),
            AreaShape::Mask(m) => {
                let Some(rect) = m.column_bounds() else { return Selection::default() };
                Selection::rasterize(rect, |z, x0, row| {
                    for (k, v) in row.iter_mut().enumerate() {
                        *v = if m.get(x0 + k as i32, z) >= HALF { 255 } else { 0 };
                    }
                })
            }
        }
    }

    /// The same outline moved by `(dx, dz)` blocks.
    pub fn moved(&self, dx: i32, dz: i32) -> AreaShape {
        let shift = |r: &BlockRect| BlockRect::new(r.x0 + dx, r.z0 + dz, r.x1 + dx, r.z1 + dz);
        match self {
            AreaShape::Rect(r) => AreaShape::Rect(shift(r)),
            AreaShape::Ellipse(r) => AreaShape::Ellipse(shift(r)),
            AreaShape::Polygon(p) => AreaShape::Polygon(p.iter().map(|&(x, z)| (x + dx as f32, z + dz as f32)).collect()),
            AreaShape::Mask(m) => {
                let Some(rect) = m.column_bounds() else { return self.clone() };
                AreaShape::Mask(Arc::new(Selection::rasterize(shift(&rect), |z, x0, row| {
                    for (k, v) in row.iter_mut().enumerate() {
                        *v = m.get(x0 + k as i32 - dx, z - dz);
                    }
                })))
            }
        }
    }

    /// A rectangle or ellipse given the bounds `r` (its corners dragged);
    /// other shapes scaled into them.
    pub fn resized(&self, r: BlockRect) -> AreaShape {
        let old = self.bounds();
        match self {
            AreaShape::Rect(_) => AreaShape::Rect(r),
            AreaShape::Ellipse(_) => AreaShape::Ellipse(r),
            AreaShape::Polygon(p) => {
                let (sx, sz) = (r.width() as f32 / old.width().max(1) as f32, r.depth() as f32 / old.depth().max(1) as f32);
                AreaShape::Polygon(p.iter().map(|&(x, z)| (r.x0 as f32 + (x - old.x0 as f32) * sx, r.z0 as f32 + (z - old.z0 as f32) * sz)).collect())
            }
            AreaShape::Mask(m) => {
                let (sx, sz) = (old.width().max(1) as f32 / r.width().max(1) as f32, old.depth().max(1) as f32 / r.depth().max(1) as f32);
                AreaShape::Mask(Arc::new(Selection::rasterize(r, |z, x0, row| {
                    for (k, v) in row.iter_mut().enumerate() {
                        let x = old.x0 + (((x0 + k as i32 - r.x0) as f32 + 0.5) * sx) as i32;
                        let zz = old.z0 + (((z - r.z0) as f32 + 0.5) * sz) as i32;
                        *v = m.get(x, zz);
                    }
                })))
            }
        }
    }

    pub fn kind_label(&self) -> &'static str {
        match self {
            AreaShape::Rect(_) => "Rectangle",
            AreaShape::Ellipse(_) => "Ellipse",
            AreaShape::Polygon(_) => "Outline",
            AreaShape::Mask(_) => "Mask",
        }
    }
}

/// What an area does.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum AreaKind {
    /// A graph is applied inside.
    #[default]
    Graph,
    /// Kept from every Apply.
    Protected,
}

/// A part of the map a graph is applied to (see the module's notes).
#[derive(Debug, Clone, PartialEq)]
pub struct GraphArea {
    /// Its number on the map, from 1, never reused while the map has it.
    pub id: u32,
    pub name: String,
    pub kind: AreaKind,
    pub shape: AreaShape,
    /// How far in from the outline the graph's result is whole, in blocks.
    pub border: u32,
    pub falloff: Falloff,
    /// Whether the border is eroded: the graph's result and the map around
    /// it carved together by running water, so that valleys and rivers go
    /// on from the area into the map instead of a blur between them.
    pub erode: bool,
    /// The ground tiles under the area before its first Apply (`None`
    /// where the map had none), which later Applies blend into again.
    pub base: Arc<BTreeMap<TilePos, Option<Blob>>>,
}

impl GraphArea {
    pub fn new(id: u32, name: impl Into<String>, shape: AreaShape) -> Self {
        Self { id, name: name.into(), kind: AreaKind::Graph, shape, border: 32, falloff: Falloff::Smooth, erode: true, base: Arc::default() }
    }

    /// The square of the world its graph is computed over: the outline's
    /// bounds, on the bounds of tiles. `(x0, z0, side)`.
    pub fn square(&self) -> (i32, i32, u32) {
        let b = self.shape.bounds();
        let t = TILE_SIZE;
        let (x0, z0) = (b.x0.div_euclid(t) * t, b.z0.div_euclid(t) * t);
        let (x1, z1) = ((b.x1 + t - 1).div_euclid(t) * t, (b.z1 + t - 1).div_euclid(t) * t);
        let side = (x1 - x0).max(z1 - z0).max(t);
        (x0, z0, side as u32)
    }

    /// Its weights over the map.
    pub fn weights(&self) -> Weights {
        Weights::of(&self.shape.coverage(), self.border, self.falloff)
    }

    /// The ground tiles under it before its first Apply, decoded: those it
    /// has kept.
    pub fn base_tiles(&self) -> HashMap<TilePos, Tile> {
        self.base.iter().filter_map(|(p, b)| Some((*p, Tile::decode(b.as_ref()?).ok()?))).collect()
    }

    /// The area with `tiles` (the map's ground, `blob` giving each) kept as
    /// its base where it has none yet.
    pub fn with_base(&self, tiles: &[TilePos], mut blob: impl FnMut(TilePos) -> Option<Blob>) -> GraphArea {
        let mut base = (*self.base).clone();
        for &p in tiles {
            base.entry(p).or_insert_with(|| blob(p));
        }
        GraphArea { base: Arc::new(base), ..self.clone() }
    }
}

/// The number the next area takes.
pub fn next_id(areas: &[Arc<GraphArea>]) -> u32 {
    areas.iter().map(|a| a.id).max().unwrap_or(0) + 1
}

/// The weights of one tile.
#[derive(Debug, Clone, PartialEq)]
pub enum Cells {
    Uniform(f32),
    /// By column ([`local_index`] order).
    Part(Arc<[f32]>),
}

impl Cells {
    #[inline]
    pub fn get(&self, i: usize) -> f32 {
        match self {
            Cells::Uniform(v) => *v,
            Cells::Part(w) => w[i],
        }
    }

    fn of(w: Vec<f32>) -> Cells {
        let first = w[0];
        if w.iter().all(|&v| v == first) { Cells::Uniform(first) } else { Cells::Part(w.into()) }
    }
}

/// The share of a graph's result each column of the map takes, 0 to 1. See
/// the module's notes.
#[derive(Debug, Clone, PartialEq)]
pub struct Weights {
    tiles: HashMap<TilePos, Cells>,
    /// The weight of the tiles not kept.
    elsewhere: f32,
}

impl Weights {
    /// Every column whole: the whole map's Apply.
    pub fn everywhere() -> Self {
        Self { tiles: HashMap::new(), elsewhere: 1.0 }
    }

    /// Nothing anywhere.
    pub fn nowhere() -> Self {
        Self { tiles: HashMap::new(), elsewhere: 0.0 }
    }

    /// The columns of `coverage` (those weighing at least half), fading
    /// from their edge over `border` blocks along `falloff`. Each tile is
    /// worked out from the columns within `border` of it: the distance to
    /// the nearest column outside is exact up to the border.
    pub fn of(coverage: &Selection, border: u32, falloff: Falloff) -> Self {
        let border = border.min(MAX_BORDER) as i32;
        let inside = |x: i32, z: i32| coverage.get(x, z) >= HALF;
        let tile_in = |p: TilePos| coverage.tile(p).is_some_and(|c| matches!(c, crate::selection::Cells::Full));
        let positions: Vec<TilePos> = coverage.positions().collect();
        // Tiles whose neighbours as far as the border reaches are all
        // inside are whole.
        let reach = (border + TILE_SIZE - 1) / TILE_SIZE;
        let whole = |p: TilePos| (-reach..=reach).all(|dz| (-reach..=reach).all(|dx| tile_in(p.offset(dx, dz))));
        let tiles: HashMap<TilePos, Cells> = positions
            .par_iter()
            .filter_map(|&p| {
                if whole(p) {
                    return Some((p, Cells::Uniform(1.0)));
                }
                let (x0, z0) = p.origin();
                // The tile and the border around it, plus a column outside
                // the border as the nearest outside when none is nearer.
                let m = border + 1;
                let side = (TILE_SIZE + 2 * m) as usize;
                let big = 4.0 * (side * side) as f64;
                let mut grid = vec![0.0_f64; side * side];
                for gz in 0..side {
                    for gx in 0..side {
                        let (x, z) = (x0 - m + gx as i32, z0 - m + gz as i32);
                        grid[gz * side + gx] = if inside(x, z) { big } else { 0.0 };
                    }
                }
                distance_transform(&mut grid, side);
                let mut w = vec![0.0_f32; TILE_AREA];
                for lz in 0..TILE_SIZE {
                    for lx in 0..TILE_SIZE {
                        let d2 = grid[(lz + m) as usize * side + (lx + m) as usize];
                        let v = if d2 <= 0.0 {
                            0.0
                        } else if border == 0 {
                            1.0
                        } else {
                            falloff.at((d2.sqrt() as f32 - 0.5) / border as f32).max(f32::MIN_POSITIVE)
                        };
                        w[local_index(x0 + lx, z0 + lz)] = v;
                    }
                }
                let cells = Cells::of(w);
                (cells != Cells::Uniform(0.0)).then_some((p, cells))
            })
            .collect();
        Self { tiles, elsewhere: 0.0 }
    }

    /// The weight of column `(x, z)`.
    #[inline]
    pub fn get(&self, x: i32, z: i32) -> f32 {
        match self.tiles.get(&TilePos::containing(x, z)) {
            Some(c) => c.get(local_index(x, z)),
            None => self.elsewhere,
        }
    }

    /// The weights of tile `p`.
    pub fn tile(&self, p: TilePos) -> Cells {
        self.tiles.get(&p).cloned().unwrap_or(Cells::Uniform(self.elsewhere))
    }

    /// Whether tile `p` takes anything.
    pub fn reaches(&self, p: TilePos) -> bool {
        self.tile(p) != Cells::Uniform(0.0)
    }

    /// Whether every column of tile `p` takes all of it.
    pub fn whole(&self, p: TilePos) -> bool {
        self.tile(p) == Cells::Uniform(1.0)
    }

    /// The tiles taking anything, of `candidates` (those kept when the
    /// weights are 0 elsewhere).
    pub fn tiles_in(&self, candidates: impl IntoIterator<Item = TilePos>) -> Vec<TilePos> {
        candidates.into_iter().filter(|p| self.reaches(*p)).collect()
    }

    /// The tiles kept apart from the weight elsewhere.
    pub fn kept(&self) -> impl Iterator<Item = TilePos> + '_ {
        self.tiles.keys().copied()
    }

    /// The bounds of the columns taking anything, when the weights are 0
    /// elsewhere.
    pub fn bounds(&self) -> Option<BlockRect> {
        if self.elsewhere > 0.0 {
            return None;
        }
        let mut r: Option<BlockRect> = None;
        for p in self.tiles.keys() {
            let t = p.rect();
            r = Some(match r {
                None => t,
                Some(r) => BlockRect::new(r.x0.min(t.x0), r.z0.min(t.z0), r.x1.max(t.x1), r.z1.max(t.z1)),
            });
        }
        r
    }

    /// Each weight raised to reach 1 at `2 / k`, `k` times as steep at 0 and
    /// level where it reaches 1 (no crease): the graph's result reaching
    /// further out (an eroded border's, which meets the map itself).
    pub fn boosted(&self, k: f32) -> Weights {
        let up = |v: f32| {
            let t = (v * k / 2.0).min(1.0);
            if v <= 0.0 { 0.0 } else { 1.0 - (1.0 - t) * (1.0 - t) }
        };
        let tiles = self
            .tiles
            .iter()
            .map(|(p, c)| {
                (*p, match c {
                    Cells::Uniform(v) => Cells::Uniform(up(*v)),
                    Cells::Part(w) => Cells::of(w.iter().map(|&v| up(v)).collect()),
                })
            })
            .collect();
        Weights { tiles, elsewhere: up(self.elsewhere) }
    }

    /// These weights kept out of `protected`'s columns: each multiplied by
    /// one less the protected weight there.
    pub fn without(&self, protected: &Weights) -> Weights {
        let mut out = self.clone();
        for p in protected.kept() {
            let keep = protected.tile(p);
            let mine = self.tile(p);
            let cells = match (&mine, &keep) {
                (Cells::Uniform(a), Cells::Uniform(b)) => Cells::Uniform(a * (1.0 - b)),
                _ => Cells::of((0..TILE_AREA).map(|i| mine.get(i) * (1.0 - keep.get(i))).collect()),
            };
            out.tiles.insert(p, cells);
        }
        out.tiles.retain(|_, c| *c != Cells::Uniform(out.elsewhere));
        out
    }
}

/// Squared Euclidean distance transform of a square grid in place: each
/// cell given the squared distance to the nearest cell holding 0 (cells to
/// measure hold a large value). Felzenszwalb and Huttenlocher's, by rows
/// then columns.
fn distance_transform(grid: &mut [f64], side: usize) {
    let mut f = vec![0.0_f64; side];
    let mut d = vec![0.0_f64; side];
    let mut v = vec![0_usize; side];
    let mut z = vec![0.0_f64; side + 1];
    for row in 0..side {
        f.copy_from_slice(&grid[row * side..(row + 1) * side]);
        edt_1d(&f, &mut d, &mut v, &mut z);
        grid[row * side..(row + 1) * side].copy_from_slice(&d);
    }
    for col in 0..side {
        for k in 0..side {
            f[k] = grid[k * side + col];
        }
        edt_1d(&f, &mut d, &mut v, &mut z);
        for k in 0..side {
            grid[k * side + col] = d[k];
        }
    }
}

fn edt_1d(f: &[f64], d: &mut [f64], v: &mut [usize], z: &mut [f64]) {
    let n = f.len();
    let cut = |q: usize, p: usize| ((f[q] + (q * q) as f64) - (f[p] + (p * p) as f64)) / (2.0 * q as f64 - 2.0 * p as f64);
    let mut k = 0;
    v[0] = 0;
    z[0] = f64::NEG_INFINITY;
    z[1] = f64::INFINITY;
    for q in 1..n {
        let mut s = cut(q, v[k]);
        while s <= z[k] {
            k -= 1;
            s = cut(q, v[k]);
        }
        k += 1;
        v[k] = q;
        z[k] = s;
        z[k + 1] = f64::INFINITY;
    }
    k = 0;
    for (q, out) in d.iter_mut().enumerate().take(n) {
        while z[k + 1] < q as f64 {
            k += 1;
        }
        let dq = q as f64 - v[k] as f64;
        *out = dq * dq + f[v[k]];
    }
}

/// A value 0 to 1 that changes over a few blocks: where a weight between
/// 0 and 1 chooses the graph's terrain or the map's, in patches rather than
/// speckles.
#[inline]
pub fn patches(x: i32, z: i32, salt: u64) -> f32 {
    let octave = |scale: f32, seed: u64| {
        let (fx, fz) = (x as f32 / scale, z as f32 / scale);
        let (ix, iz) = (fx.floor() as i32, fz.floor() as i32);
        let (tx, tz) = (fx - ix as f32, fz - iz as f32);
        let s = |t: f32| t * t * (3.0 - 2.0 * t);
        let h = |a: i32, b: i32| crate::compose::hash2(a, b, seed) as f32 / u32::MAX as f32;
        let top = h(ix, iz) + (h(ix + 1, iz) - h(ix, iz)) * s(tx);
        let bottom = h(ix, iz + 1) + (h(ix + 1, iz + 1) - h(ix, iz + 1)) * s(tx);
        top + (bottom - top) * s(tz)
    };
    let v = (octave(7.0, salt) * 0.7 + octave(2.7, salt ^ 0x9e37_79b9) * 0.3 - 0.5) * 1.9 + 0.5;
    v.clamp(0.0, 1.0)
}

/// The share of a graph area's border a column of weight `w` lies in: 0 at
/// the outline (and outside), rising over the first steps of the border,
/// 1 across it, back to 0 where the area is whole.
#[inline]
pub fn border_band(w: f32) -> f32 {
    let step = |a: f32, b: f32, x: f32| {
        let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    };
    if w <= 0.0 || w >= 1.0 { 0.0 } else { step(0.0, 0.3, w) * (1.0 - step(0.7, 1.0, w)) }
}

/// Whether a column of weight `w` takes the graph's terrain (or biome,
/// with another `salt`): always at 1, never at 0, in patches between.
#[inline]
pub fn takes(w: f32, x: i32, z: i32, salt: u64) -> bool {
    w >= 1.0 || (w > 0.0 && patches(x, z, salt) < w)
}

/// How a graph's result meets the map, for the map's writers
/// ([`crate::graph::apply`] and its kin): the weights, and the ground as it
/// was under the area (where the area keeps it), which the result blends
/// into.
pub struct Blend<'a> {
    pub weights: &'a Weights,
    pub base: &'a HashMap<TilePos, Tile>,
}

impl Blend<'_> {
    #[inline]
    pub fn weight(&self, x: i32, z: i32) -> f32 {
        self.weights.get(x, z)
    }
}

// --------------------------------------------------------------- the file --

#[derive(Serialize, Deserialize)]
struct Head {
    id: u32,
    name: String,
    #[serde(default)]
    kind: AreaKind,
    /// "rect", "ellipse", "polygon", "mask".
    shape: String,
    #[serde(default)]
    rect: [i32; 4],
    #[serde(default)]
    points: Vec<(f32, f32)>,
    border: u32,
    #[serde(default)]
    falloff: Falloff,
    #[serde(default = "yes")]
    erode: bool,
}

fn yes() -> bool {
    true
}

fn put(out: &mut Vec<u8>, bytes: &[u8]) {
    out.extend_from_slice(&(bytes.len() as u32).to_le_bytes());
    out.extend_from_slice(bytes);
}

fn take<'a>(raw: &'a [u8], at: &mut usize) -> Result<&'a [u8], String> {
    let bad = || "the graph areas are damaged".to_owned();
    let len = u32::from_le_bytes(raw.get(*at..*at + 4).ok_or_else(bad)?.try_into().unwrap()) as usize;
    let bytes = raw.get(*at + 4..*at + 4 + len).ok_or_else(bad)?;
    *at += 4 + len;
    Ok(bytes)
}

/// A dimension's areas as bytes, for the file.
pub fn encode(areas: &[Arc<GraphArea>]) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(b"GAR1");
    out.extend_from_slice(&(areas.len() as u32).to_le_bytes());
    for a in areas {
        let (shape, rect, points, mask) = match &a.shape {
            AreaShape::Rect(r) => ("rect", [r.x0, r.z0, r.x1, r.z1], Vec::new(), None),
            AreaShape::Ellipse(r) => ("ellipse", [r.x0, r.z0, r.x1, r.z1], Vec::new(), None),
            AreaShape::Polygon(p) => ("polygon", [0; 4], p.clone(), None),
            AreaShape::Mask(m) => ("mask", [0; 4], Vec::new(), Some(m.encode())),
        };
        let head = Head { id: a.id, name: a.name.clone(), kind: a.kind, shape: shape.to_owned(), rect, points, border: a.border, falloff: a.falloff, erode: a.erode };
        put(&mut out, &serde_json::to_vec(&head).unwrap_or_default());
        put(&mut out, mask.as_deref().unwrap_or(&[]));
        out.extend_from_slice(&(a.base.len() as u32).to_le_bytes());
        for (p, blob) in a.base.iter() {
            out.extend_from_slice(&p.x.to_le_bytes());
            out.extend_from_slice(&p.z.to_le_bytes());
            match blob {
                Some(b) => {
                    out.push(1);
                    put(&mut out, b);
                }
                None => out.push(0),
            }
        }
    }
    out
}

/// Areas from [`encode`]'s bytes.
pub fn decode(raw: &[u8]) -> Result<Vec<Arc<GraphArea>>, String> {
    let bad = || "the graph areas are damaged".to_owned();
    if raw.len() < 8 || &raw[..4] != b"GAR1" {
        return Err(bad());
    }
    let count = u32::from_le_bytes(raw[4..8].try_into().unwrap()) as usize;
    let mut at = 8;
    let mut out = Vec::with_capacity(count.min(1024));
    for _ in 0..count {
        let head: Head = serde_json::from_slice(take(raw, &mut at)?).map_err(|e| format!("the graph areas: {e}"))?;
        let mask = take(raw, &mut at)?;
        let r = BlockRect::new(head.rect[0], head.rect[1], head.rect[2], head.rect[3]);
        let shape = match head.shape.as_str() {
            "rect" => AreaShape::Rect(r),
            "ellipse" => AreaShape::Ellipse(r),
            "polygon" => AreaShape::Polygon(head.points),
            "mask" => AreaShape::Mask(Arc::new(Selection::decode(mask)?)),
            _ => return Err(bad()),
        };
        let n = u32::from_le_bytes(raw.get(at..at + 4).ok_or_else(bad)?.try_into().unwrap()) as usize;
        at += 4;
        let mut base = BTreeMap::new();
        for _ in 0..n {
            let h = raw.get(at..at + 9).ok_or_else(bad)?;
            let pos = TilePos::new(i32::from_le_bytes(h[0..4].try_into().unwrap()), i32::from_le_bytes(h[4..8].try_into().unwrap()));
            at += 9;
            let blob = match h[8] {
                1 => Some(Blob::from(take(raw, &mut at)?)),
                _ => None,
            };
            base.insert(pos, blob);
        }
        out.push(Arc::new(GraphArea { id: head.id, name: head.name, kind: head.kind, shape, border: head.border, falloff: head.falloff, erode: head.erode, base: Arc::new(base) }));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_border_fades_from_the_outline_inwards() {
        let a = GraphArea::new(1, "A", AreaShape::Rect(BlockRect::new(0, 0, 512, 512)));
        let w = a.weights();
        assert_eq!(w.get(-1, 100), 0.0);
        assert_eq!(w.get(512, 100), 0.0);
        assert!(w.get(0, 100) > 0.0 && w.get(0, 100) < 0.01);
        assert_eq!(w.get(256, 256), 1.0);
        assert!(w.get(40, 256) >= 0.999);
        let mut last = 0.0;
        for x in 0..40 {
            let v = w.get(x, 256);
            assert!(v >= last, "rises inward");
            last = v;
        }
        // A tile far inside is one number.
        assert!(w.whole(TilePos::new(1, 1)));
    }

    #[test]
    fn the_distance_is_exact_along_a_diagonal() {
        let a = GraphArea { border: 64, falloff: Falloff::Linear, ..GraphArea::new(1, "A", AreaShape::Ellipse(BlockRect::new(-300, -300, 300, 300))) };
        let w = a.weights();
        // 30 blocks in from the circle's edge, along the diagonal.
        let r = 300.0 - 30.0;
        let p = (r / 2f32.sqrt()) as i32;
        let v = w.get(p, p);
        assert!((v - 30.0 / 64.0).abs() < 0.03, "{v}");
    }

    #[test]
    fn protected_columns_take_nothing() {
        let p = GraphArea::new(2, "P", AreaShape::Rect(BlockRect::new(100, 100, 200, 200))).weights();
        let w = Weights::everywhere().without(&p);
        assert_eq!(w.get(150, 150), 0.0);
        assert_eq!(w.get(-5000, 3), 1.0);
        assert!(w.get(101, 150) > 0.9);
    }

    #[test]
    fn areas_come_back_from_the_file() {
        let mask = Selection::shape(&Shape::Ellipse(BlockRect::new(0, 0, 300, 200)));
        let mut a = GraphArea::new(3, "Mountain", AreaShape::Mask(Arc::new(mask)));
        a.base = Arc::new(BTreeMap::from([(TilePos::new(0, 0), Some(Blob::from(&b"abc"[..]))), (TilePos::new(1, 0), None)]));
        let b = GraphArea { kind: AreaKind::Protected, ..GraphArea::new(4, "Keep", AreaShape::Polygon(vec![(0.0, 0.0), (10.0, 0.0), (5.0, 9.0)])) };
        let areas = vec![Arc::new(a), Arc::new(b)];
        let back = decode(&encode(&areas)).unwrap();
        assert_eq!(back, areas);
    }

    #[test]
    fn patches_are_not_speckles() {
        // Neighbours mostly agree.
        let mut same = 0;
        for x in 0..1000 {
            same += (takes(0.5, x, 7, 1) == takes(0.5, x + 1, 7, 1)) as u32;
        }
        assert!(same > 850, "{same}");
        let share = (0..10_000).filter(|k| takes(0.3, k % 100, k / 100, 1)).count();
        assert!((2000..4000).contains(&share), "{share}");
    }
}
