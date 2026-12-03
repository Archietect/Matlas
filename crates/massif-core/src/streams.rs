//! Streams: a layer painted like the others whose columns become the bed
//! of a stream, a brook or a pond, with its water.
//!
//! A stream's profile ([`StreamDef`]) says how deep it cuts into the land
//! (deeper the further from its banks, so deeper the wider it is, down to
//! its greatest depth), where its water stands (never higher than the land
//! at its banks, so that on layered ground it stays under the banks' own
//! layers; lower by a slider), whether its bed and its banks are smoothed
//! with partial blocks (layers, slabs, stairs: waterlogged under the
//! water), and the terrain of its bed.
//!
//! What the stream does is kept apart from the land it was painted on, in
//! each ground tile: how far each column was lowered ([`Tile::stream_cut`]),
//! the terrain it had before its bed's ([`Tile::stream_was`]) and which
//! columns are smoothed for it ([`Tile::stream_marks`]). So the stream is
//! made again from the land as it was whenever it is painted, widened or
//! rubbed out ([`apply`]): a column rubbed out gets its height and terrain
//! back, and its water goes.
//!
//! The water's height is kept to an eighth of a block: [`Tile::fluid`] is
//! the whole blocks of water (what the game's water can be), and
//! [`Tile::fluid_eighths`] the eighths over them, for exporters that can
//! make water of a part of a block (a mod's): the game's own water leaves
//! them out, so it never stands higher than the stream's banks.

use serde::{Deserialize, Serialize};

use crate::coords::{BlockRect, TilePos, local_index};
use crate::history::Edit;
use crate::tile::{NO_FLUID, Tile};

/// The profile of a stream: a brush of the Streams panel.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct StreamDef {
    pub name: String,
    /// The palette of the panel it is sorted into ("" for none).
    #[serde(skip_serializing_if = "String::is_empty")]
    pub palette: String,
    /// Its colour where it is painted on the map.
    pub color: [u8; 3],
    /// How far it cuts into the land a block in from its banks, in blocks;
    /// the further in, the deeper (as many times deeper as blocks in).
    pub cut: f32,
    /// The deepest it cuts, in blocks: a wide stream reaches it in its
    /// middle, a narrow one stays shallower.
    pub max_depth: f32,
    /// Its bed smoothed with partial blocks (layers for the mods that have
    /// them, slabs and stairs of the game's blocks), waterlogged.
    pub bed_partial: bool,
    /// Its banks smoothed with partial blocks.
    pub bank_partial: bool,
    /// How many blocks from the water the banks are smoothed (1 or more).
    pub bank_width: u8,
    /// Its water to an eighth of a block (for a mod that makes water of
    /// part of a block); else in whole blocks, as the game's.
    pub smooth_water: bool,
    /// How far under its banks its water stands, in blocks (whole blocks,
    /// or eighths with smooth water); 0 at the height of the lowest bank.
    pub water_drop: f32,
    /// The terrain of its bed ([`crate::TerrainId`]); `None` keeps the
    /// terrain painted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bed: Option<u16>,
    /// Deleted by the user: kept so the numbers of the others stay.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub removed: bool,
}

impl Default for StreamDef {
    fn default() -> Self {
        Self { name: "Stream".into(), palette: String::new(), color: [64, 140, 214], cut: 1.0, max_depth: 3.0, bed_partial: true, bank_partial: true, bank_width: 1, smooth_water: false, water_drop: 0.0, bed: None, removed: false }
    }
}

impl StreamDef {
    pub fn new(name: &str) -> Self {
        Self { name: name.into(), ..Self::default() }
    }

    /// How far the bed lies under the land at `d` blocks from the banks
    /// (1 for a column beside one).
    pub fn depth(&self, d: f32) -> f32 {
        (self.cut.max(0.0) * d).min(self.max_depth.max(0.0))
    }

    /// The height of its water under banks whose lowest is at `bank`: in
    /// whole blocks (the whole block under the bank, the drop rounded), or
    /// with smooth water to the eighth under the bank.
    pub fn water_at(&self, bank: f32) -> f32 {
        let drop = self.water_drop.max(0.0);
        if self.smooth_water {
            (((bank - drop) * 8.0) + 0.01).floor() / 8.0
        } else {
            (bank + 1.0 / 16.0).floor() - drop.round()
        }
    }

    /// Whether smooth water over a bed a block deep or less takes the place
    /// of its partial blocks (a mod's water of part of a block is not
    /// waterlogged into them): said by the panel.
    pub fn drowns_partial_beds(&self) -> bool {
        self.smooth_water && self.bed_partial
    }
}

/// A mark of [`Tile::stream_marks`]: the column is a stream's bed, smoothed
/// with partial blocks.
pub const BED: u16 = 1;
/// A mark of [`Tile::stream_marks`]: the column is a stream's bank,
/// smoothed with partial blocks.
pub const BANK: u16 = 2;

/// A mark of [`Tile::stream_marks`]: the water over the column is a lake's,
/// there before the stream, and stays.
pub const LAKE: u16 = 4;

/// A cut of [`Tile::stream_cut`] is in these parts of a block.
pub const CUT_SCALE: f32 = 64.0;

/// How far from a column painted (or rubbed out) the stream may change: the
/// depth reaches its greatest within this many blocks of the banks, and
/// the water follows the banks within it.
pub const REACH: i32 = 24;

/// Whether column `i` of `tile` is smoothed for a stream (its bed or its
/// banks), whatever the map's switch.
pub fn smoothed(tile: &Tile, i: usize) -> bool {
    tile.stream_marks.get(i) & (BED | BANK) != 0
}

/// Make the streams painted around `rect` again, from the land as it was
/// before them: the columns of the streams lowered as their profiles ask,
/// their water, their bed's terrain and the marks of their smoothed bed
/// and banks; the columns rubbed out given back their height, terrain and
/// no water. On the ground level only. Columns changed.
pub fn apply(edit: &mut Edit, rect: BlockRect, defs: &[StreamDef]) -> usize {
    if edit.level_index() != 0 || rect.is_empty() {
        return 0;
    }
    let write = rect.expand(REACH);
    let read = write.expand(REACH);
    let (w, d) = ((read.x1 - read.x0) as usize, (read.z1 - read.z0) as usize);
    let n = w * d;
    // The land as it was, the streams painted.
    let mut id = vec![0u16; n];
    let mut land = vec![f32::NAN; n];
    let ground = edit.dim().ground();
    let mut any = false;
    for pos in read.tiles() {
        let Some(t) = ground.view(pos) else { continue };
        let any_here = t.streams.uniform_value() != Some(0) || t.stream_cut.uniform_value() != Some(0) || t.stream_was.uniform_value() != Some(0) || t.stream_marks.uniform_value() != Some(0);
        any |= any_here;
        let (ox, oz) = pos.origin();
        let r = BlockRect::new(ox, oz, ox + crate::TILE_SIZE, oz + crate::TILE_SIZE).intersect(&read);
        for z in r.z0..r.z1 {
            for x in r.x0..r.x1 {
                let i = local_index(x, z);
                let k = (z - read.z0) as usize * w + (x - read.x0) as usize;
                land[k] = t.top.get(i) + t.stream_cut.get(i) as f32 / CUT_SCALE;
                let s = t.streams.get(i);
                id[k] = if defs.get(s.wrapping_sub(1) as usize).is_some_and(|d| !d.removed) { s } else { 0 };
            }
        }
    }
    if !any {
        return 0;
    }
    // How far each column of a stream is from its banks, and the height of
    // the land at the nearest bank (the lowest of those as near).
    let inf = f32::INFINITY;
    let mut dist: Vec<f32> = id.iter().map(|&s| if s == 0 { 0.0 } else { inf }).collect();
    let mut bank: Vec<f32> = (0..n).map(|k| if id[k] == 0 && !land[k].is_nan() { land[k] } else { inf }).collect();
    chamfer(&mut dist, Some(&mut bank), w, d);
    // How far each column off the streams is from one whose banks are
    // smoothed.
    let mut near: Vec<f32> = id.iter().map(|&s| if s != 0 && defs[s as usize - 1].bank_partial { 0.0 } else { inf }).collect();
    let mut widths: Vec<f32> = id.iter().map(|&s| if s != 0 && defs[s as usize - 1].bank_partial { defs[s as usize - 1].bank_width.max(1) as f32 } else { inf }).collect();
    chamfer(&mut near, Some(&mut widths), w, d);
    // The water of each column of a stream, under the lowest bank around
    // (its own and those of the columns beside it in the stream); then
    // lowered until none stands a block over a dry column beside it, as
    // on a slope, where the banks drop along the stream.
    let mut bed = vec![f32::NAN; n];
    let mut water = vec![f32::NEG_INFINITY; n];
    for k in 0..n {
        if id[k] == 0 {
            continue;
        }
        let def = &defs[id[k] as usize - 1];
        bed[k] = crate::codec::snap_height(land[k] - def.depth(dist[k]));
        let mut lowest = bank[k];
        for kk in beside(k, w, n) {
            if id[kk] != 0 {
                lowest = lowest.min(bank[kk]);
            }
        }
        if lowest.is_finite() {
            water[k] = def.water_at(lowest);
        }
    }
    let wet = |water: &[f32], k: usize| water[k] > bed[k] + 1.0 / 16.0;
    for _ in 0..4 * REACH {
        let mut lowered = false;
        for k in 0..n {
            if id[k] == 0 || !wet(&water, k) {
                continue;
            }
            for kk in beside(k, w, n) {
                let dry = if id[kk] != 0 { (!wet(&water, kk)).then_some(bed[kk]) } else { (!land[kk].is_nan()).then_some(land[kk]) };
                let Some(top) = dry else { continue };
                let smooth = defs[id[k] as usize - 1].smooth_water;
                let cap = (crate::ops::wet_top(top) + 1) as f32 + if smooth { 0.875 } else { 0.0 };
                if water[k] > cap {
                    water[k] = cap;
                    lowered = true;
                }
            }
        }
        if !lowered {
            break;
        }
    }
    let mut changed = 0;
    for pos in write.tiles() {
        if edit.dim().ground().view(pos).is_none() {
            continue;
        }
        let (ox, oz) = pos.origin();
        let r = BlockRect::new(ox, oz, ox + crate::TILE_SIZE, oz + crate::TILE_SIZE).intersect(&write);
        let Some(t) = edit.tile_mut(pos) else { continue };
        for z in r.z0..r.z1 {
            for x in r.x0..r.x1 {
                let i = local_index(x, z);
                let k = (z - read.z0) as usize * w + (x - read.x0) as usize;
                if column(t, i, k, &id, &land, &bed, &water, &near, &widths, defs) {
                    changed += 1;
                }
            }
        }
        t.compact();
    }
    changed
}

/// The cells beside cell `k` of a grid `w` wide and `n` long.
fn beside(k: usize, w: usize, n: usize) -> impl Iterator<Item = usize> {
    let x = k % w;
    [(x > 0).then(|| k - 1), (x + 1 < w).then(|| k + 1), k.checked_sub(w), (k + w < n).then_some(k + w)].into_iter().flatten()
}

/// Make column `i` of `t` (`k` in the arrays of [`apply`]) as its stream
/// asks, or as it was without one. Whether it changed.
#[allow(clippy::too_many_arguments)]
fn column(t: &mut Tile, i: usize, k: usize, id: &[u16], land: &[f32], bed: &[f32], water: &[f32], near: &[f32], widths: &[f32], defs: &[StreamDef]) -> bool {
    let before = (t.top.get(i), t.terrain.get(i), t.fluid.get(i), t.fluid_eighths.get(i), t.stream_cut.get(i), t.stream_was.get(i), t.stream_marks.get(i));
    let (cut0, was) = (before.4, before.5);
    let land_here = land[k];
    let s = id[k];
    if s == 0 {
        // Off the streams: as it was, a bank smoothed or not.
        if cut0 != 0 || was != 0 {
            t.top.set(i, crate::codec::snap_height(land_here));
            if was != 0 {
                t.terrain.set(i, was - 1);
            }
            // The water of the stream goes; that of a lake over the land
            // stays.
            if t.fluid.get(i) != NO_FLUID && (t.fluid.get(i) as i32) <= crate::ops::wet_top(land_here) + 1 {
                t.fluid.set(i, NO_FLUID);
            }
            t.fluid_eighths.set(i, 0);
            t.stream_cut.set(i, 0);
            t.stream_was.set(i, 0);
        }
        t.stream_marks.set(i, if near[k].is_finite() && near[k] <= widths[k] + 0.01 { BANK } else { 0 });
    } else {
        let def = &defs[s as usize - 1];
        let top = bed[k];
        t.top.set(i, top);
        t.stream_cut.set(i, ((land_here - top) * CUT_SCALE).round().clamp(0.0, u16::MAX as f32) as u16);
        let was_before = was;
        let was = if was == 0 { t.terrain.get(i) + 1 } else { was };
        t.stream_was.set(i, was);
        t.terrain.set(i, def.bed.unwrap_or(was - 1));
        let water = water[k];
        // A lake over the land here stays: a stream painted into it only
        // deepens its bed.
        // Told when the stream first comes (its own water is never over its
        // land) and kept in its marks.
        let lake = if cut0 == 0 && was_before == 0 { t.fluid.get(i) != NO_FLUID && (t.fluid.get(i) as i32) > crate::ops::wet_top(land_here) + 1 } else { before.6 & LAKE != 0 };
        if lake {
            t.fluid_eighths.set(i, 0);
        } else if water > top + 1.0 / 16.0 {
            let whole = water.floor();
            t.fluid.set(i, whole as i16);
            t.fluid_eighths.set(i, ((water - whole) * 8.0).round().clamp(0.0, 7.0) as u16);
        } else {
            t.fluid.set(i, NO_FLUID);
            t.fluid_eighths.set(i, 0);
        }
        t.stream_marks.set(i, if def.bed_partial { BED } else { 0 } | if lake { LAKE } else { 0 });
    }
    before != (t.top.get(i), t.terrain.get(i), t.fluid.get(i), t.fluid_eighths.get(i), t.stream_cut.get(i), t.stream_was.get(i), t.stream_marks.get(i))
}

/// The distance of each cell to the nearest at 0 (`dist`: 0 there, else
/// infinite), along the grid's sides and diagonals, and the value of that
/// nearest cell carried along (`carry`: the lowest of those as near).
fn chamfer(dist: &mut [f32], mut carry: Option<&mut [f32]>, w: usize, d: usize) {
    const DIAG: f32 = std::f32::consts::SQRT_2;
    let relax = |dist: &mut [f32], carry: &mut Option<&mut [f32]>, k: usize, from: usize, step: f32| {
        let nd = dist[from] + step;
        if nd < dist[k] - 1e-3 {
            dist[k] = nd;
            if let Some(c) = carry.as_deref_mut() {
                c[k] = c[from];
            }
        } else if nd < dist[k] + 1e-3
            && let Some(c) = carry.as_deref_mut()
        {
            c[k] = c[k].min(c[from]);
        }
    };
    for z in 0..d {
        for x in 0..w {
            let k = z * w + x;
            if x > 0 {
                relax(dist, &mut carry, k, k - 1, 1.0);
            }
            if z > 0 {
                relax(dist, &mut carry, k, k - w, 1.0);
                if x > 0 {
                    relax(dist, &mut carry, k, k - w - 1, DIAG);
                }
                if x + 1 < w {
                    relax(dist, &mut carry, k, k - w + 1, DIAG);
                }
            }
        }
    }
    for z in (0..d).rev() {
        for x in (0..w).rev() {
            let k = z * w + x;
            if x + 1 < w {
                relax(dist, &mut carry, k, k + 1, 1.0);
            }
            if z + 1 < d {
                relax(dist, &mut carry, k, k + w, 1.0);
                if x + 1 < w {
                    relax(dist, &mut carry, k, k + w + 1, DIAG);
                }
                if x > 0 {
                    relax(dist, &mut carry, k, k + w - 1, DIAG);
                }
            }
        }
    }
}

/// Paint stream `n` (0 rubs streams out) under the brush, and make the
/// streams around it again. `salt` should change from dab to dab.
pub fn paint(edit: &mut Edit, brush: &crate::Brush, cx: f32, cz: f32, n: u16, salt: u64, defs: &[StreamDef]) {
    crate::ops::paint_streams(edit, brush, cx, cz, n, salt);
    let r = brush.radius.ceil() as i32 + 1;
    let (x, z) = (cx.floor() as i32, cz.floor() as i32);
    apply(edit, BlockRect::new(x - r, z - r, x + r + 1, z + r + 1), defs);
}

/// The tiles a stream's change around `rect` may touch.
pub fn reach(rect: BlockRect) -> impl Iterator<Item = TilePos> {
    rect.expand(REACH).tiles()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::{World, WorldMeta};

    fn flat(h: f32) -> World {
        let mut w = World::new(WorldMeta::default());
        for z in -1..1 {
            for x in -1..1 {
                w.dims[0].ground_mut().insert(TilePos::new(x, z), Tile::ground(h, 1, NO_FLUID));
            }
        }
        w
    }

    fn paint_rect(w: &mut World, r: BlockRect, n: u16, defs: &[StreamDef]) {
        let mut h = crate::History::new(4);
        h.begin("stream", 0);
        {
            let mut e = h.edit(w, 0);
            for pos in r.tiles() {
                let (ox, oz) = pos.origin();
                if let Some(t) = e.tile_mut(pos) {
                    for z in r.z0.max(oz)..r.z1.min(oz + 128) {
                        for x in r.x0.max(ox)..r.x1.min(ox + 128) {
                            t.streams.set(local_index(x, z), n);
                        }
                    }
                }
            }
            apply(&mut e, r, defs);
        }
        h.commit();
    }

    fn at(w: &World, x: i32, z: i32) -> (f32, i16, u16, u16) {
        let t = w.dims[0].ground().view(TilePos::containing(x, z)).unwrap();
        let i = local_index(x, z);
        (t.top.get(i), t.fluid.get(i), t.fluid_eighths.get(i), t.stream_marks.get(i))
    }

    /// A stream over flat land: a pool, deeper in its middle, its water at
    /// the land's height, its banks marked to smooth; rubbed out, the land
    /// is as it was.
    #[test]
    fn a_stream_over_flat_land_is_a_still_pool() {
        let defs = vec![StreamDef::default()];
        let mut w = flat(64.0);
        paint_rect(&mut w, BlockRect::new(-10, -3, 10, 4), 1, &defs);
        // Seven wide: a block, two, three deep, the most.
        assert_eq!(at(&w, 0, -3).0, 63.0);
        assert_eq!(at(&w, 0, -2).0, 62.0);
        assert_eq!(at(&w, 0, 0).0, 61.0);
        for z in -3..4 {
            let (_, fluid, eighths, marks) = at(&w, 0, z);
            assert_eq!((fluid, eighths, marks), (64, 0, BED), "z {z}");
        }
        assert_eq!(at(&w, 0, 4).3, BANK);
        assert_eq!(at(&w, 0, 5).3, 0);
        // Rubbed out: the land back, no water.
        paint_rect(&mut w, BlockRect::new(-10, -3, 10, 4), 0, &defs);
        for z in -4..6 {
            assert_eq!(at(&w, 0, z), (64.0, NO_FLUID, 0, 0), "z {z}");
        }
    }

    /// On layered land (its height in eighths), the water stands no higher
    /// than the lowest bank: in whole blocks under it, or to the eighth with
    /// smooth water, the eighths kept apart.
    #[test]
    fn the_water_never_stands_over_the_banks() {
        let mut defs = vec![StreamDef { cut: 0.5, max_depth: 1.0, ..StreamDef::default() }];
        let mut w = flat(64.0);
        // The land beside it at 63.625 on one side, 64 on the other.
        let mut h = crate::History::new(4);
        h.begin("land", 0);
        {
            let mut e = h.edit(&mut w, 0);
            let t = e.tile_mut(TilePos::new(-1, -1)).unwrap();
            for x in 0..128 {
                for z in 100..124 {
                    t.top.set(local_index(x, z), 63.625);
                }
            }
        }
        h.commit();
        paint_rect(&mut w, BlockRect::new(-40, -20, -20, -10), 1, &defs);
        // Its bed half a block to a block under the land: a pond shallower
        // than a block (its top block layers, waterlogged), in whole blocks
        // no water over 63.
        let (top, fluid, eighths, _) = at(&w, -30, -15);
        assert!((62.5..63.0).contains(&top), "{top}");
        assert_eq!((fluid, eighths), (63, 0));
        defs[0].smooth_water = true;
        paint_rect(&mut w, BlockRect::new(-40, -20, -20, -10), 1, &defs);
        let (_, fluid, eighths, _) = at(&w, -30, -15);
        assert_eq!((fluid, eighths), (63, 5), "five eighths over 63, the bank's height");
    }

    /// Its bed's terrain, then the terrain painted given back.
    #[test]
    fn a_stream_painted_into_a_lake_leaves_its_water() {
        let mut w = flat(63.0);
        for pos in [TilePos::new(-1, -1), TilePos::new(0, -1), TilePos::new(-1, 0), TilePos::new(0, 0)] {
            let t = w.dims[0].ground_mut().tile_mut(pos).unwrap();
            for i in 0..crate::TILE_AREA {
                t.fluid.set(i, 66);
            }
        }
        let defs = vec![StreamDef::default()];
        let mut h = crate::History::default();
        h.begin("s", 0);
        {
            let mut edit = h.edit(&mut w, 0);
            let brush = crate::Brush { radius: 3.0, ..Default::default() };
            for x in -20..20 {
                paint(&mut edit, &brush, x as f32, 0.5, 1, 0, &defs);
            }
        }
        let g = w.dims[0].ground();
        for (x, z) in [(0, 0), (0, 3), (0, 8)] {
            let t = g.view(TilePos::containing(x, z)).unwrap();
            assert_eq!(t.fluid.get(crate::coords::local_index(x, z)), 66, "the lake's water at {x} {z}");
        }
        assert!(g.view(TilePos::containing(0, 0)).unwrap().top.get(crate::coords::local_index(0, 0)) < 63.0, "its bed cut");
    }

    #[test]
    fn on_a_slope_no_water_stands_over_a_dry_column() {
        let mut w = flat(63.0);
        for pos in [TilePos::new(-1, -1), TilePos::new(0, -1), TilePos::new(-1, 0), TilePos::new(0, 0)] {
            let (ox, _) = pos.origin();
            let t = w.dims[0].ground_mut().tile_mut(pos).unwrap();
            for i in 0..crate::TILE_AREA {
                t.top.set(i, 80.0 - (ox + (i % 128) as i32) as f32 * 0.3);
            }
        }
        let defs = vec![StreamDef { cut: 1.0, max_depth: 3.0, ..Default::default() }];
        paint_rect(&mut w, BlockRect::new(-40, -3, 40, 4), 1, &defs);
        let g = w.dims[0].ground();
        let at = |x: i32, z: i32| {
            let t = g.view(TilePos::containing(x, z)).unwrap();
            let i = crate::coords::local_index(x, z);
            (t.top.get(i), t.fluid.get(i) as i32)
        };
        let mut wet = 0;
        for z in -8..8 {
            for x in -45..45 {
                let (h, f) = at(x, z);
                if f <= crate::ops::wet_top(h) {
                    continue;
                }
                wet += 1;
                for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    let (nh, nf) = at(x + dx, z + dz);
                    assert!(nf > crate::ops::wet_top(nh) || f <= crate::ops::wet_top(nh) + 1, "water at {x} {z} (y {f}) over a dry column beside it (top {nh})");
                }
            }
        }
        assert!(wet > 100, "water in the stream: {wet}");
    }

    #[test]
    fn the_bed_has_its_terrain() {
        let defs = vec![StreamDef { bed: Some(7), ..StreamDef::default() }];
        let mut w = flat(64.0);
        paint_rect(&mut w, BlockRect::new(0, 0, 3, 3), 1, &defs);
        let t = w.dims[0].ground().view(TilePos::new(0, 0)).unwrap();
        assert_eq!(t.terrain.get(local_index(1, 1)), 7);
        paint_rect(&mut w, BlockRect::new(0, 0, 3, 3), 0, &defs);
        let t = w.dims[0].ground().view(TilePos::new(0, 0)).unwrap();
        assert_eq!(t.terrain.get(local_index(1, 1)), 1);
    }
}
