//! The land cover of a real place: ESA WorldCover's classes (trees,
//! shrubland, grassland, bare land, snow…), read a few blocks of its
//! Cloud-Optimised GeoTIFFs at a time, made the map's biomes and a
//! vegetation layer Edit ▸ Populate follows (see [`crate::populate`]).
//!
//! ESA WorldCover 10 m 2021 v200, © ESA WorldCover project, contains
//! modified Copernicus Sentinel data (2021) processed by the ESA
//! WorldCover consortium, CC BY 4.0. Its tiles are 3° on a side, 36 000
//! pixels (1/12 000 of a degree), with five overviews each half as fine;
//! each is cut in squares of 1024 pixels, compressed apart, so that the
//! squares an area needs are all that is read ([`Cog`]).

use crate::coords::{BlockRect, TILE_AREA, TILE_SIZE, TilePos};
use crate::history::Edit;
use crate::real::{Area, Fit};
use crate::registry::Registry;
use std::io::Read;
use std::sync::atomic::Ordering;

/// Where the tiles are.
pub const BASE_URL: &str = "https://esa-worldcover.s3.eu-central-1.amazonaws.com/v200/2021/map";

/// What the credits say.
pub const ATTRIBUTION: &str = "Land cover: ESA WorldCover 10 m 2021 v200, © ESA WorldCover project / Contains modified Copernicus Sentinel data (2021) processed by ESA WorldCover consortium, CC BY 4.0";

/// Pixels a degree at full resolution.
const PX_PER_DEGREE: f64 = 12_000.0;
/// Degrees a tile covers on a side.
const TILE_DEGREES: i32 = 3;

/// The classes of WorldCover.
pub mod class {
    pub const TREES: u8 = 10;
    pub const SHRUBLAND: u8 = 20;
    pub const GRASSLAND: u8 = 30;
    pub const CROPLAND: u8 = 40;
    pub const BUILT_UP: u8 = 50;
    pub const BARE: u8 = 60;
    pub const SNOW: u8 = 70;
    pub const WATER: u8 = 80;
    pub const WETLAND: u8 = 90;
    pub const MANGROVES: u8 = 95;
    pub const MOSS: u8 = 100;
}

/// The name of the tile whose south-west corner is at `lat`, `lon` (whole
/// multiples of 3): `N18W156`.
pub fn tile_name(lat: i32, lon: i32) -> String {
    let (ns, ew) = (if lat < 0 { 'S' } else { 'N' }, if lon < 0 { 'W' } else { 'E' });
    format!("{ns}{:02}{ew}{:03}", lat.abs(), lon.abs())
}

/// The address of tile `name`.
pub fn tile_url(name: &str) -> String {
    format!("{BASE_URL}/ESA_WorldCover_10m_2021_v200_{name}_Map.tif")
}

/// The south-west corners of the tiles over `bounds`.
pub fn tiles_over(b: &crate::real::Bounds) -> Vec<(i32, i32)> {
    let snap = |v: f64| (v / TILE_DEGREES as f64).floor() as i32 * TILE_DEGREES;
    let mut out = Vec::new();
    let mut lat = snap(b.south);
    while (lat as f64) < b.north {
        let mut lon = snap(b.west);
        while (lon as f64) < b.east {
            out.push((lat, lon));
            lon += TILE_DEGREES;
        }
        lat += TILE_DEGREES;
    }
    out
}

/// One resolution of a tile: its size, its squares' size, and where each
/// square's bytes are in the file.
#[derive(Debug, Clone)]
pub struct Level {
    pub width: u32,
    pub height: u32,
    pub square: u32,
    pub offsets: Vec<u64>,
    pub counts: Vec<u64>,
}

/// A Cloud-Optimised GeoTIFF of WorldCover, its resolutions, finest first.
#[derive(Debug, Clone)]
pub struct Cog {
    pub levels: Vec<Level>,
}

/// Reads `len` bytes of a file from `at`.
pub type ReadAt<'a> = dyn FnMut(u64, usize) -> Result<Vec<u8>, String> + 'a;

impl Cog {
    /// Read the layout of the file (its header and directories) through
    /// `read`: a classic TIFF, little-endian, of 8-bit squares compressed
    /// with Deflate.
    pub fn read(read: &mut ReadAt) -> Result<Cog, String> {
        let head = read(0, 16)?;
        if head.len() < 8 || &head[0..4] != b"II*\0" {
            return Err("not a little-endian TIFF".into());
        }
        let u16_at = |b: &[u8], k: usize| u16::from_le_bytes([b[k], b[k + 1]]);
        let u32_at = |b: &[u8], k: usize| u32::from_le_bytes([b[k], b[k + 1], b[k + 2], b[k + 3]]);
        let mut next = u32_at(&head, 4) as u64;
        let mut levels = Vec::new();
        while next != 0 && levels.len() < 12 {
            let n = u16_at(&read(next, 2)?, 0) as usize;
            let dir = read(next + 2, n * 12 + 4)?;
            let (mut width, mut height, mut square, mut compression, mut bits) = (0, 0, 0, 1, 8);
            let (mut offsets, mut counts) = (Vec::new(), Vec::new());
            for e in 0..n {
                let k = e * 12;
                let (tag, kind, count) = (u16_at(&dir, k), u16_at(&dir, k + 2), u32_at(&dir, k + 4) as usize);
                let one = if kind == 3 { u16_at(&dir, k + 8) as u32 } else { u32_at(&dir, k + 8) };
                match tag {
                    256 => width = one,
                    257 => height = one,
                    258 => bits = one,
                    259 => compression = one,
                    322 => square = one,
                    324 | 325 => {
                        let size = if kind == 16 { 8 } else { 4 };
                        let bytes = if count * size <= 4 { dir[k + 8..k + 12].to_vec() } else { read(u32_at(&dir, k + 8) as u64, count * size)? };
                        let values: Vec<u64> = (0..count).map(|i| if size == 8 { u64::from_le_bytes(bytes[i * 8..i * 8 + 8].try_into().expect("8 bytes")) } else { u32_at(&bytes, i * 4) as u64 }).collect();
                        if tag == 324 { offsets = values } else { counts = values }
                    }
                    _ => {}
                }
            }
            if bits != 8 || compression != 8 || square == 0 || offsets.len() != counts.len() {
                return Err(format!("an unexpected TIFF: {bits} bits, compression {compression}, squares of {square}"));
            }
            levels.push(Level { width, height, square, offsets, counts });
            next = u32_at(&dir, n * 12) as u64;
        }
        if levels.is_empty() {
            return Err("a TIFF without images".into());
        }
        Ok(Cog { levels })
    }
}

/// The pixels of a square, from its bytes as the file has them.
pub fn decode_square(bytes: &[u8], square: u32) -> Result<Vec<u8>, String> {
    let mut out = Vec::with_capacity((square * square) as usize);
    flate2::read::ZlibDecoder::new(bytes).read_to_end(&mut out).map_err(|e| e.to_string())?;
    out.resize((square * square) as usize, 0);
    Ok(out)
}

/// The classes over an area, a pixel every `deg` degrees from its
/// north-west corner (0: no data).
#[derive(Debug, Clone)]
pub struct Raster {
    pub west: f64,
    pub north: f64,
    pub deg: f64,
    pub width: usize,
    pub height: usize,
    pub classes: Vec<u8>,
}

impl Raster {
    /// The level of the tiles to read for an area of `bounds` at
    /// `blocks_per_metre`: as fine as a block, coarser while it would be
    /// more than `max_px` pixels.
    pub fn level_for(bounds: &crate::real::Bounds, blocks_per_metre: f64, max_px: usize) -> u32 {
        let block_metres = 1.0 / blocks_per_metre;
        let mut level = 0;
        while level < 5 && 10.0 * 2f64.powi(level as i32 + 1) <= block_metres {
            level += 1;
        }
        while level < 5 && Self::size(bounds, level).0 * Self::size(bounds, level).1 > max_px {
            level += 1;
        }
        level
    }

    /// The pixels across and down of an area at `level`.
    fn size(b: &crate::real::Bounds, level: u32) -> (usize, usize) {
        let deg = (1 << level) as f64 / PX_PER_DEGREE;
        (((b.east - b.west) / deg).ceil() as usize + 2, ((b.north - b.south) / deg).ceil() as usize + 2)
    }

    /// An empty raster over `bounds` at `level` (with a pixel's margin).
    pub fn new(b: &crate::real::Bounds, level: u32) -> Raster {
        let deg = (1 << level) as f64 / PX_PER_DEGREE;
        let (width, height) = Self::size(b, level);
        Raster { west: b.west - deg, north: b.north + deg, deg, width, height, classes: vec![0; width * height] }
    }

    /// The squares of tile `corner` (south-west, in degrees) at `level`
    /// that cover this raster: their numbers in the level.
    pub fn squares(&self, corner: (i32, i32), level: &Level) -> Vec<usize> {
        let (lat0, lon0) = corner;
        let top = (lat0 + TILE_DEGREES) as f64;
        let px = self.deg;
        let sq = level.square as f64;
        let across = level.width.div_ceil(level.square) as usize;
        let down = level.height.div_ceil(level.square) as usize;
        let col = |lon: f64| ((lon - lon0 as f64) / px / sq).floor().clamp(0.0, across as f64 - 1.0) as usize;
        let row = |lat: f64| ((top - lat) / px / sq).floor().clamp(0.0, down as f64 - 1.0) as usize;
        let (east, south) = (self.west + self.width as f64 * px, self.north - self.height as f64 * px);
        if east <= lon0 as f64 || self.west >= (lon0 + TILE_DEGREES) as f64 || south >= top || self.north <= lat0 as f64 {
            return Vec::new();
        }
        let mut out = Vec::new();
        for r in row(self.north)..=row(south) {
            for c in col(self.west)..=col(east) {
                out.push(r * across + c);
            }
        }
        out
    }

    /// Copy square `k` of tile `corner` at `level`, its pixels `pixels`,
    /// into the raster.
    pub fn put(&mut self, corner: (i32, i32), level: &Level, k: usize, pixels: &[u8]) {
        let (lat0, lon0) = corner;
        let top = (lat0 + TILE_DEGREES) as f64;
        let across = level.width.div_ceil(level.square) as usize;
        let (sr, sc) = (k / across, k % across);
        let sq = level.square as usize;
        for y in 0..self.height {
            let lat = self.north - (y as f64 + 0.5) * self.deg;
            let py = ((top - lat) / self.deg).floor() as i64 - (sr * sq) as i64;
            if py < 0 || py >= sq as i64 || (sr * sq) as i64 + py >= level.height as i64 {
                continue;
            }
            for x in 0..self.width {
                let lon = self.west + (x as f64 + 0.5) * self.deg;
                let px = ((lon - lon0 as f64) / self.deg).floor() as i64 - (sc * sq) as i64;
                if px < 0 || px >= sq as i64 || (sc * sq) as i64 + px >= level.width as i64 {
                    continue;
                }
                self.classes[y * self.width + x] = pixels[py as usize * sq + px as usize];
            }
        }
    }

    /// The class at `lat`, `lon` (0: none).
    pub fn at(&self, lat: f64, lon: f64) -> u8 {
        let x = ((lon - self.west) / self.deg).floor();
        let y = ((self.north - lat) / self.deg).floor();
        if x < 0.0 || y < 0.0 || x >= self.width as f64 || y >= self.height as f64 {
            return 0;
        }
        self.classes[y as usize * self.width + x as usize]
    }

    /// Running sums of its bare land (one row and one column more than
    /// it), for [`Raster::bare_around`].
    pub fn bare_sums(&self) -> Vec<u32> {
        let w = self.width + 1;
        let mut sums = vec![0u32; w * (self.height + 1)];
        for y in 0..self.height {
            let mut run = 0;
            for x in 0..self.width {
                run += (self.classes[y * self.width + x] == class::BARE) as u32;
                sums[(y + 1) * w + x + 1] = sums[y * w + x + 1] + run;
            }
        }
        sums
    }

    /// The share of bare land within `reach` pixels of `lat`, `lon`, from
    /// its running sums `sums`.
    pub fn bare_around(&self, sums: &[u32], lat: f64, lon: f64, reach: usize) -> f32 {
        let x = ((lon - self.west) / self.deg).floor() as i64;
        let y = ((self.north - lat) / self.deg).floor() as i64;
        let r = reach as i64;
        let (x0, x1) = ((x - r).clamp(0, self.width as i64) as usize, (x + r + 1).clamp(0, self.width as i64) as usize);
        let (y0, y1) = ((y - r).clamp(0, self.height as i64) as usize, (y + r + 1).clamp(0, self.height as i64) as usize);
        let n = (x1 - x0) * (y1 - y0);
        if n == 0 {
            return 0.0;
        }
        let w = self.width + 1;
        (sums[y1 * w + x1] + sums[y0 * w + x0] - sums[y0 * w + x1] - sums[y1 * w + x0]) as f32 / n as f32
    }

    /// The share of the raster that has data.
    pub fn covered(&self) -> f32 {
        self.classes.iter().filter(|&&c| c != 0).count() as f32 / self.classes.len().max(1) as f32
    }
}

// --------------------------------------------------------------- climate --

/// About the mean temperature of the year, °C, at latitude `lat` and
/// `metres` over the sea: 28 °C in the tropics, 13 °C at 45°, cooler toward the poles,
/// 6.5 °C less a kilometre up.
pub fn temperature(lat: f64, metres: f32) -> f32 {
    let base = 28.0 - 0.5 * (lat.abs() as f32 - 15.0).max(0.0);
    base - 6.5 * metres.max(0.0) / 1000.0
}

/// The biome of a class at `temp` °C (see [`temperature`]); `None` for
/// water and no data, where the automatic biomes stay.
pub fn biome_of(class: u8, temp: f32) -> Option<&'static str> {
    use class::*;
    Some(match class {
        TREES => match temp {
            t if t >= 20.0 => "minecraft:jungle",
            t if t >= 12.0 => "minecraft:forest",
            t if t >= 7.0 => "minecraft:birch_forest",
            t if t >= 1.0 => "minecraft:taiga",
            _ => "minecraft:snowy_taiga",
        },
        SHRUBLAND => match temp {
            t if t >= 17.0 => "minecraft:savanna",
            t if t >= 2.0 => "minecraft:plains",
            _ => "minecraft:snowy_plains",
        },
        GRASSLAND | CROPLAND => match temp {
            t if t >= 21.0 => "minecraft:savanna",
            t if t >= 9.0 => "minecraft:plains",
            t if t >= 0.0 => "minecraft:meadow",
            _ => "minecraft:snowy_plains",
        },
        BUILT_UP => {
            if temp >= 0.0 {
                "minecraft:plains"
            } else {
                "minecraft:snowy_plains"
            }
        }
        BARE => match temp {
            t if t >= 16.0 => "minecraft:desert",
            t if t >= 3.0 => "minecraft:windswept_hills",
            _ => "minecraft:stony_peaks",
        },
        SNOW => {
            if temp < -8.0 {
                "minecraft:frozen_peaks"
            } else {
                "minecraft:snowy_slopes"
            }
        }
        WETLAND => {
            if temp >= 2.0 {
                "minecraft:swamp"
            } else {
                "minecraft:snowy_plains"
            }
        }
        MANGROVES => "minecraft:mangrove_swamp",
        MOSS => {
            if temp >= 3.0 {
                "minecraft:windswept_hills"
            } else {
                "minecraft:snowy_plains"
            }
        }
        _ => return None,
    })
}

/// The vegetation layer of a class: its place in
/// [`crate::populate::VEGETATION`].
pub fn vegetation_of(class: u8) -> Option<usize> {
    use class::*;
    Some(match class {
        TREES | MANGROVES => 0,
        SHRUBLAND | WETLAND => 1,
        GRASSLAND | CROPLAND | MOSS => 2,
        BARE => 3,
        BUILT_UP | SNOW => 4,
        _ => return None,
    })
}

/// Every biome [`biome_of`] gives.
const BIOMES: [&str; 16] = [
    "minecraft:jungle",
    "minecraft:forest",
    "minecraft:birch_forest",
    "minecraft:taiga",
    "minecraft:snowy_taiga",
    "minecraft:savanna",
    "minecraft:plains",
    "minecraft:snowy_plains",
    "minecraft:meadow",
    "minecraft:desert",
    "minecraft:windswept_hills",
    "minecraft:stony_peaks",
    "minecraft:frozen_peaks",
    "minecraft:snowy_slopes",
    "minecraft:swamp",
    "minecraft:mangrove_swamp",
];

/// Green land this hot (°C), with at least this share of bare land
/// around (some 1.5 km), is a desert's oasis.
pub const OASIS_HEAT: f32 = 18.0;
pub const OASIS_BARE: f32 = 0.55;

/// What [`paint`] did.
#[derive(Debug, Default)]
pub struct Painted {
    pub tiles: Vec<TilePos>,
    /// Columns given a biome and a vegetation layer.
    pub columns: usize,
    /// Columns of each class, by class / 10 (95 with 90).
    pub classes: [usize; 11],
    pub registry: Option<Registry>,
    pub cancelled: bool,
}

/// Paint the land of `rect` from the land cover `raster`: each dry column
/// given the biome of its class in its climate, and a vegetation layer
/// (annotations of [`crate::populate::VEGETATION`]); water, beaches and
/// shores keep the biomes they have. Column `(bx, bz)` is the point
/// `bx - origin.0 + 0.5` blocks east of the area's west edge, and so on;
/// its height above `fit`'s sea makes its climate cooler. The classes
/// are read with the edges between them made ragged, a pixel or so either
/// way, as land cover is. Where the selection lets it.
#[allow(clippy::too_many_arguments)]
pub fn paint(edit: &mut Edit, reg: &Registry, raster: &Raster, area: &Area, origin: (i32, i32), fit: &Fit, rect: BlockRect, steps: &crate::auto::Steps) -> Painted {
    let mut out = Painted::default();
    let mut fin = reg.clone();
    let veg = crate::populate::install_vegetation(&mut fin);
    // The biomes the classes may be, by their numbers in the registry.
    let biome_ids: Vec<(&str, u16)> = BIOMES.iter().filter_map(|&id| reg.biome_by_id(id).map(|b| (id, b.0))).collect();
    let keep: Vec<bool> = reg.biomes.iter().map(|b| ["ocean", "river", "beach", "shore"].iter().any(|k| b.id.contains(k))).collect();
    let selection = edit.dim().selection.clone();
    let positions: Vec<TilePos> = edit.dim().ground().positions().filter(|p| !rect.intersect(&p.rect()).is_empty()).filter(|p| selection.as_ref().is_none_or(|s| s.tile(*p).is_some())).collect();
    steps.total.store(positions.len().max(1), Ordering::Relaxed);
    steps.done.store(0, Ordering::Relaxed);
    let ragged = crate::noise::Noise::new(0x6c61_6e64).derive(7);
    let (w, d) = area.metres();
    let bpm = area.blocks_per_metre;
    // A pixel of the raster, in blocks: the edges ragged by about as much.
    let px_blocks = (raster.deg.to_radians() * 6_371_000.0 * bpm).max(1.0);
    // Green land in a hot desert is an oasis (palm groves, fields): a
    // desert whose vegetation layer says it grows.
    let bare = raster.bare_sums();
    let oasis_reach = (1500.0 / (raster.deg.to_radians() * 6_371_000.0)).ceil().max(2.0) as usize;
    let desert = reg.biome_by_id("minecraft:desert").map(|b| b.0);
    let counts = std::sync::Mutex::new([0usize; 11]);
    let columns = std::sync::atomic::AtomicUsize::new(0);
    let touched = std::sync::Mutex::new(Vec::new());
    let everywhere = BlockRect::new(i32::MIN, i32::MIN, i32::MAX, i32::MAX);
    for batch in positions.chunks(256) {
        if steps.cancel.load(Ordering::Relaxed) {
            out.cancelled = true;
            return out;
        }
        edit.warm(batch);
        edit.par_tiles(batch.iter().copied(), everywhere, false, |pos, _, tile| {
            let cells = selection.as_ref().and_then(|s| s.tile(pos));
            let (ox, oz) = pos.origin();
            let mut local = [0usize; 11];
            let mut n = 0;
            for i in 0..TILE_AREA {
                let (bx, bz) = (ox + (i % TILE_SIZE as usize) as i32, oz + (i / TILE_SIZE as usize) as i32);
                if !rect.contains(bx, bz) || !tile.present(i) {
                    continue;
                }
                if let Some(c) = cells
                    && !crate::selection::lets(c.get(i), bx, bz)
                {
                    continue;
                }
                let top = tile.top.get(i);
                let level = tile.fluid.get(i);
                if level != crate::tile::NO_FLUID && level as f32 > top {
                    continue;
                }
                if keep.get(tile.biome.get(i) as usize).copied().unwrap_or(false) {
                    continue;
                }
                // Ragged edges: the point read moved by a noise a pixel or
                // so wide.
                let (fx, fz) = (bx as f64 / (px_blocks * 2.5), bz as f64 / (px_blocks * 2.5));
                let jx = ragged.get(fx, fz) * px_blocks * 1.6;
                let jz = ragged.get(fx + 31.7, fz - 17.3) * px_blocks * 1.6;
                let east = (bx - origin.0) as f64 + 0.5 + jx;
                let south = (bz - origin.1) as f64 + 0.5 + jz;
                let (lat, lon) = area.lat_lon(east / bpm - w / 2.0, south / bpm - d / 2.0);
                let class = raster.at(lat, lon);
                let metres = if fit.up > 0.0 { (top - fit.sea) / fit.up } else { 0.0 };
                let temp = temperature(lat, metres);
                let Some(id) = biome_of(class, temp) else { continue };
                let Some(&(_, mut b)) = biome_ids.iter().find(|(i, _)| *i == id) else { continue };
                if temp >= OASIS_HEAT
                    && matches!(class, class::TREES | class::SHRUBLAND | class::GRASSLAND | class::CROPLAND)
                    && raster.bare_around(&bare, lat, lon, oasis_reach) >= OASIS_BARE
                    && let Some(d) = desert
                {
                    b = d;
                }
                tile.biome.set(i, b);
                if let Some(v) = vegetation_of(class) {
                    tile.annotations.set(i, veg[v]);
                }
                local[(class / 10).min(10) as usize] += 1;
                n += 1;
            }
            if n > 0 {
                tile.compact();
                touched.lock().expect("no panic while held").push(pos);
                columns.fetch_add(n, Ordering::Relaxed);
                let mut c = counts.lock().expect("no panic while held");
                for k in 0..11 {
                    c[k] += local[k];
                }
            }
        });
        steps.done.fetch_add(batch.len(), Ordering::Relaxed);
        edit.cool(2048);
    }
    out.tiles = touched.into_inner().expect("no panic while held");
    out.columns = columns.into_inner();
    out.classes = counts.into_inner().expect("no panic while held");
    if out.columns > 0 && fin != *reg {
        out.registry = Some(fin);
    }
    out
}

#[cfg(test)]
mod tests;
