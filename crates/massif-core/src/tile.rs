//! A 128×128 tile of one level, and its compressed ("cold") encoding.
//!
//! Cold layout, before zstd:
//!
//! ```text
//! u8  version (1)
//! repeated:  u8 tag · varint payload_len · payload
//! u8  0      end marker
//! ```
//!
//! Planes equal to their default are simply omitted, and unknown tags are
//! carried through untouched, so newer writers can add planes without
//! breaking older readers.

use crate::codec::{self, CodecError, Reader, Result};
use crate::coords::{TILE_AREA, TILE_SIZE};
use crate::plane::Plane;

/// Fluid plane value meaning "no fluid in this column".
pub const NO_FLUID: i16 = i16::MIN;

/// The colours of annotations 1 to 15, as WorldPainter's: the colours of
/// wool but grey — white, orange, magenta, light blue, yellow, lime, pink,
/// light grey, cyan, purple, blue, brown, green, red, black.
pub const ANNOTATION_COLORS: [[u8; 3]; 15] = [
    [233, 236, 236],
    [240, 118, 19],
    [189, 68, 179],
    [58, 175, 217],
    [248, 198, 39],
    [112, 185, 25],
    [237, 141, 172],
    [142, 142, 134],
    [21, 137, 145],
    [121, 42, 172],
    [53, 57, 157],
    [114, 71, 40],
    [84, 109, 27],
    [161, 39, 34],
    [20, 21, 25],
];

const VERSION: u8 = 1;
const TAG_END: u8 = 0;
const TAG_TOP: u8 = 1;
const TAG_BOTTOM: u8 = 2;
const TAG_TERRAIN: u8 = 3;
const TAG_FLUID: u8 = 4;
const TAG_BIOME: u8 = 5;
const TAG_COVER: u8 = 6;
const TAG_OBJECTS: u8 = 7;
const TAG_ANNOTATIONS: u8 = 8;
const TAG_UNDERSTORY: u8 = 9;
const TAG_SIZES: u8 = 10;
const TAG_POCKETS: u8 = 11;
const TAG_SLABS: u8 = 12;
const TAG_CAVES: u8 = 13;
/// Several layers of a slot on a column (see [`crate::layer_stack`]).
const TAG_STACKED: u8 = 14;
const TAG_CAVE_BIOMES: u8 = 15;
const TAG_STREAMS: u8 = 16;
const TAG_STREAM_CUT: u8 = 17;
const TAG_STREAM_WAS: u8 = 18;
const TAG_STREAM_MARKS: u8 = 19;
const TAG_FLUID_EIGHTHS: u8 = 20;

/// The tree sizes a column may ask for (see [`Tile::sizes`]): any size,
/// then bushes, small, medium and large trees.
pub const SIZE_ANY: u16 = 0;
pub const SIZE_BUSHES: u16 = 1;
pub const SIZE_LARGE: u16 = 4;
/// The most tree sizes a map may have (see
/// [`crate::registry::Registry::tree_sizes`]).
pub const SIZE_MAX: u16 = 32;

/// One tile of one level.
///
/// Heights are *surface elevations*: a column is solid for every block `y`
/// with `y < round(top)`, so `top = 64.0` means the highest block is at
/// `y = 63` and one stands at `y = 64`. Fluid uses the same convention.
#[derive(Debug, Clone, PartialEq)]
pub struct Tile {
    /// Upper surface of the level.
    pub top: Plane<f32>,
    /// Lower surface. `None` for the ground level, whose slab reaches the
    /// world floor. A column of a slab level exists iff `top > bottom`.
    pub bottom: Option<Plane<f32>>,
    /// Surface material ([`crate::TerrainId`]) per column.
    pub terrain: Plane<u16>,
    /// Elevation of the fluid surface, or [`NO_FLUID`].
    pub fluid: Plane<i16>,
    /// Painted biome ([`crate::BiomeId`]); 0 lets the exporter decide.
    pub biome: Plane<u16>,
    /// Painted ground cover: 0 for none, else the cover's number (see
    /// [`crate::registry::Registry::cover`]).
    pub cover: Plane<u16>,
    /// Painted object layer: 0 for none, else the layer's number (see
    /// [`crate::registry::Registry::object_layer`]).
    pub objects: Plane<u16>,
    /// Annotations, as WorldPainter's: 0 for none, else one of the
    /// [`ANNOTATION_COLORS`] (1 to 15). Shown on the map, never exported.
    pub annotations: Plane<u16>,
    /// The sub-canopy object layer painted, by number (0: none): it shares
    /// the column with the object layer of [`Tile::objects`], the base
    /// one, growing under its canopy.
    pub understory: Plane<u16>,
    /// The size of tree the objects standing here take: [`SIZE_ANY`], or
    /// [`SIZE_BUSHES`] up to [`SIZE_LARGE`] (bushes, small, medium, large
    /// trees), a quarter of a layer's objects each, by height.
    pub sizes: Plane<u16>,
    /// The layer of underground pockets painted, by number (0: none; see
    /// [`crate::pockets`]): on the ground level only.
    pub pockets: Plane<u16>,
    /// Where the one-block steps of the land are smoothed with slabs when
    /// it is exported (see [`crate::shapes`]): 0 for none, else the value
    /// [`crate::shapes::value`] makes. On the ground level only.
    pub slabs: Plane<u16>,
    /// The cave layer painted, by number (0: none; see [`crate::caves`]):
    /// on the ground level only.
    pub caves: Plane<u16>,
    /// The cave biomes painted in volume (see [`crate::caves::CaveBiomes`]):
    /// on the ground level only.
    pub cave_biomes: crate::caves::CaveBiomes,
    /// More layers of a slot on a column, with their strengths, as a
    /// WorldPainter map holds them (see [`crate::layer_stack`]).
    pub stacked: crate::layer_stack::LayerStacks,
    /// The eighths of a block the water stands over [`Tile::fluid`]'s whole
    /// blocks (0 to 7), for exporters that can make water of a part of a
    /// block (a mod's); the game's water leaves them out.
    pub fluid_eighths: Plane<u16>,
    /// The stream painted, by number (0: none; see [`crate::streams`]): on
    /// the ground level only.
    pub streams: Plane<u16>,
    /// How far a stream lowered each column, in 64ths of a block.
    pub stream_cut: Plane<u16>,
    /// The terrain a stream's column had before its bed's, plus one (0: not
    /// a stream's).
    pub stream_was: Plane<u16>,
    /// The columns smoothed for a stream: [`crate::streams::BED`] or
    /// [`crate::streams::BANK`].
    pub stream_marks: Plane<u16>,
    /// Planes written by a newer version, preserved verbatim.
    pub unknown: Vec<(u8, Vec<u8>)>,
}

impl Tile {
    /// A flat ground tile.
    pub fn ground(height: f32, terrain: u16, fluid: i16) -> Self {
        Self {
            top: Plane::Uniform(height),
            bottom: None,
            terrain: Plane::Uniform(terrain),
            fluid: Plane::Uniform(fluid),
            biome: Plane::Uniform(0),
            cover: Plane::Uniform(0),
            objects: Plane::Uniform(0),
            annotations: Plane::Uniform(0),
            understory: Plane::Uniform(0),
            sizes: Plane::Uniform(0),
            pockets: Plane::Uniform(0),
            slabs: Plane::Uniform(0),
            caves: Plane::Uniform(0),
            cave_biomes: Default::default(),
            stacked: crate::layer_stack::LayerStacks::new(),
            fluid_eighths: Plane::Uniform(0),
            streams: Plane::Uniform(0),
            stream_cut: Plane::Uniform(0),
            stream_was: Plane::Uniform(0),
            stream_marks: Plane::Uniform(0),
            unknown: Vec::new(),
        }
    }

    /// Take the columns `x0..x1` × `z0..z1` of the tile (0 to 128) from
    /// `from`, everything a column holds: heights, water, terrain, biome,
    /// layers, caves and their biomes (by the cells of 4 × 4 the range
    /// covers), streams. A version's chunks put back in the map. Every
    /// plane is named, so that one added later cannot be left out.
    pub fn copy_columns(&mut self, from: &Tile, (x0, x1): (usize, usize), (z0, z1): (usize, usize)) {
        let Tile {
            top,
            bottom,
            terrain,
            fluid,
            biome,
            cover,
            objects,
            annotations,
            understory,
            sizes,
            pockets,
            slabs,
            caves,
            cave_biomes,
            stacked,
            fluid_eighths,
            streams,
            stream_cut,
            stream_was,
            stream_marks,
            unknown: _,
        } = from;
        fn copy<T: Copy + PartialEq>(to: &mut Plane<T>, from: &Plane<T>, x: (usize, usize), z: (usize, usize)) {
            if from.uniform_value().is_some() && *to == *from {
                return;
            }
            let (src, dst) = (from.dense(), to.dense_mut());
            for row in z.0..z.1 {
                let (a, b) = (row * TILE_SIZE as usize + x.0, row * TILE_SIZE as usize + x.1);
                dst[a..b].copy_from_slice(&src[a..b]);
            }
        }
        copy(&mut self.top, top, (x0, x1), (z0, z1));
        if let (Some(to), Some(from)) = (&mut self.bottom, bottom) {
            copy(to, from, (x0, x1), (z0, z1));
        }
        for (to, from) in [
            (&mut self.terrain, terrain),
            (&mut self.biome, biome),
            (&mut self.cover, cover),
            (&mut self.objects, objects),
            (&mut self.annotations, annotations),
            (&mut self.understory, understory),
            (&mut self.sizes, sizes),
            (&mut self.pockets, pockets),
            (&mut self.slabs, slabs),
            (&mut self.caves, caves),
            (&mut self.fluid_eighths, fluid_eighths),
            (&mut self.streams, streams),
            (&mut self.stream_cut, stream_cut),
            (&mut self.stream_was, stream_was),
            (&mut self.stream_marks, stream_marks),
        ] {
            copy(to, from, (x0, x1), (z0, z1));
        }
        copy(&mut self.fluid, fluid, (x0, x1), (z0, z1));
        for row in z0..z1 {
            for x in x0..x1 {
                let i = row * TILE_SIZE as usize + x;
                if self.stacked.has(i) || stacked.has(i) {
                    let entries: Vec<_> = stacked.entries(i).collect();
                    self.stacked.set(i, &entries);
                }
            }
        }
        self.cave_biomes.copy_cells(cave_biomes, (x0 / 4, x1.div_ceil(4)), (z0 / 4, z1.div_ceil(4)));
        self.compact();
    }

    /// Whether the cell of 4 × 4 columns `(cx, cz)` (0 to 32) holds the
    /// same in both tiles, everything a column holds as
    /// [`Tile::copy_columns`] takes it: the unit a live merge works by (see
    /// [`crate::live`]). Every plane is named, so that one added later
    /// cannot be left out.
    pub fn cell_eq(&self, other: &Tile, cx: usize, cz: usize) -> bool {
        let Tile {
            top,
            bottom,
            terrain,
            fluid,
            biome,
            cover,
            objects,
            annotations,
            understory,
            sizes,
            pockets,
            slabs,
            caves,
            cave_biomes,
            stacked,
            fluid_eighths,
            streams,
            stream_cut,
            stream_was,
            stream_marks,
            unknown: _,
        } = other;
        let columns = || (cz * 4..cz * 4 + 4).flat_map(move |z| (cx * 4..cx * 4 + 4).map(move |x| z * TILE_SIZE as usize + x));
        fn same<T: Copy + PartialEq>(a: &Plane<T>, b: &Plane<T>, mut at: impl Iterator<Item = usize>) -> bool {
            (a.uniform_value().is_some() && a == b) || at.all(|i| a.get(i) == b.get(i))
        }
        let bottoms = match (&self.bottom, bottom) {
            (Some(a), Some(b)) => same(a, b, columns()),
            (a, b) => a.is_none() == b.is_none(),
        };
        let (mut ca, mut cb) = (Vec::new(), Vec::new());
        self.cave_biomes.column(cx, cz, &mut ca);
        cave_biomes.column(cx, cz, &mut cb);
        bottoms
            && same(&self.top, top, columns())
            && same(&self.fluid, fluid, columns())
            && [
                (&self.terrain, terrain),
                (&self.biome, biome),
                (&self.cover, cover),
                (&self.objects, objects),
                (&self.annotations, annotations),
                (&self.understory, understory),
                (&self.sizes, sizes),
                (&self.pockets, pockets),
                (&self.slabs, slabs),
                (&self.caves, caves),
                (&self.fluid_eighths, fluid_eighths),
                (&self.streams, streams),
                (&self.stream_cut, stream_cut),
                (&self.stream_was, stream_was),
                (&self.stream_marks, stream_marks),
            ]
            .into_iter()
            .all(|(a, b)| same(a, b, columns()))
            && columns().all(|i| self.stacked.entries(i).eq(stacked.entries(i)))
            && ca == cb
    }

    /// An empty tile of a slab (solid or carve) level: no column exists yet.
    pub fn empty_slab() -> Self {
        Self {
            top: Plane::Uniform(0.0),
            bottom: Some(Plane::Uniform(0.0)),
            terrain: Plane::Uniform(0),
            fluid: Plane::Uniform(NO_FLUID),
            biome: Plane::Uniform(0),
            cover: Plane::Uniform(0),
            objects: Plane::Uniform(0),
            annotations: Plane::Uniform(0),
            understory: Plane::Uniform(0),
            sizes: Plane::Uniform(0),
            pockets: Plane::Uniform(0),
            slabs: Plane::Uniform(0),
            caves: Plane::Uniform(0),
            cave_biomes: Default::default(),
            stacked: crate::layer_stack::LayerStacks::new(),
            fluid_eighths: Plane::Uniform(0),
            streams: Plane::Uniform(0),
            stream_cut: Plane::Uniform(0),
            stream_was: Plane::Uniform(0),
            stream_marks: Plane::Uniform(0),
            unknown: Vec::new(),
        }
    }

    /// Whether the slab exists in column `i` (always true for ground tiles).
    #[inline]
    pub fn present(&self, i: usize) -> bool {
        match &self.bottom {
            None => true,
            Some(b) => self.top.get(i) > b.get(i),
        }
    }

    /// True if no column of a slab tile exists; such tiles can be dropped.
    /// The annotations of column `i`: the colour of its plane (one of
    /// WorldPainter's fifteen, or a plain colour of the map's own), then
    /// the annotation layers over it, as they were painted.
    pub fn notes(&self, i: usize) -> impl Iterator<Item = u16> + '_ {
        let plane = self.annotations.get(i);
        (plane != 0).then_some(plane).into_iter().chain(self.stacked.notes(i).filter(move |&n| n != plane))
    }

    /// Whether annotation `n` is on column `i`.
    pub fn has_note(&self, i: usize, n: u16) -> bool {
        n != 0 && (self.annotations.get(i) == n || (!self.stacked.is_empty() && self.stacked.notes(i).any(|m| m == n)))
    }

    /// Put annotation layer `n` on column `i`, over the annotations there.
    pub fn add_note(&mut self, i: usize, n: u16) {
        if n != 0 && !self.has_note(i, n) {
            self.stacked.add(i, crate::layer_stack::Entry::new(crate::layer_stack::Kind::Note, n, 255));
        }
    }

    /// Take annotation `n` out of column `i`, the others left.
    pub fn remove_note(&mut self, i: usize, n: u16) {
        if n == 0 {
            return;
        }
        if self.annotations.get(i) == n {
            self.annotations.set(i, 0);
        }
        if self.stacked.has(i) {
            self.stacked.remove(i, crate::layer_stack::Kind::Note, n);
        }
    }

    /// Column `i` as `from` has it, but for what only the map holds: its
    /// annotations and the cave biomes painted (see `game_sync`, where a
    /// chunk the game wrote comes into the map).
    pub fn take_column(&mut self, from: &Tile, i: usize) {
        // Only where it differs: a plane written unpacks, and the tile taken as it was would no longer compare equal.
        fn take<T: Copy + PartialEq>(to: &mut Plane<T>, from: &Plane<T>, i: usize) {
            let v = from.get(i);
            if to.get(i) != v {
                to.set(i, v);
            }
        }
        take(&mut self.top, &from.top, i);
        if let (Some(b), Some(f)) = (&mut self.bottom, &from.bottom) {
            take(b, f, i);
        }
        for (to, from) in [(&mut self.terrain, &from.terrain), (&mut self.biome, &from.biome), (&mut self.cover, &from.cover), (&mut self.objects, &from.objects), (&mut self.understory, &from.understory), (&mut self.sizes, &from.sizes), (&mut self.pockets, &from.pockets), (&mut self.slabs, &from.slabs), (&mut self.caves, &from.caves), (&mut self.fluid_eighths, &from.fluid_eighths), (&mut self.streams, &from.streams), (&mut self.stream_cut, &from.stream_cut), (&mut self.stream_was, &from.stream_was), (&mut self.stream_marks, &from.stream_marks)] {
            take(to, from, i);
        }
        take(&mut self.fluid, &from.fluid, i);
        if self.stacked.has(i) || from.stacked.has(i) {
            use crate::layer_stack::Kind;
            let notes: Vec<_> = self.stacked.entries(i).filter(|e| e.kind == Kind::Note).collect();
            let entries: Vec<_> = from.stacked.entries(i).filter(|e| e.kind != Kind::Note).chain(notes).collect();
            self.stacked.set(i, &entries);
        }
    }

    pub fn is_empty_slab(&self) -> bool {
        let Some(bottom) = &self.bottom else {
            return false;
        };
        match (&self.top, bottom) {
            (Plane::Uniform(t), Plane::Uniform(b)) => t <= b,
            _ => {
                let top = self.top.dense();
                let bot = bottom.dense();
                top.iter().zip(bot.iter()).all(|(t, b)| t <= b)
            }
        }
    }

    /// Re-pack every plane after an edit.
    pub fn compact(&mut self) {
        self.top.compact();
        if let Some(b) = &mut self.bottom {
            b.compact();
        }
        self.terrain.compact();
        self.fluid.compact();
        self.biome.compact();
        self.cover.compact();
        self.objects.compact();
        self.annotations.compact();
        self.understory.compact();
        self.sizes.compact();
        self.pockets.compact();
        self.slabs.compact();
        self.caves.compact();
        self.stacked.compact();
        self.fluid_eighths.compact();
        self.streams.compact();
        self.stream_cut.compact();
        self.stream_was.compact();
        self.stream_marks.compact();
    }

    pub fn heap_bytes(&self) -> usize {
        self.top.heap_bytes()
            + self.bottom.as_ref().map_or(0, Plane::heap_bytes)
            + self.terrain.heap_bytes()
            + self.fluid.heap_bytes()
            + self.biome.heap_bytes()
            + self.cover.heap_bytes()
            + self.objects.heap_bytes()
            + self.annotations.heap_bytes()
            + self.understory.heap_bytes()
            + self.sizes.heap_bytes()
            + self.pockets.heap_bytes()
            + self.slabs.heap_bytes()
            + self.caves.heap_bytes()
            + self.cave_biomes.heap_bytes()
            + self.stacked.heap_bytes()
            + self.fluid_eighths.heap_bytes()
            + self.streams.heap_bytes()
            + self.stream_cut.heap_bytes()
            + self.stream_was.heap_bytes()
            + self.stream_marks.heap_bytes()
    }

    /// Encode to the compressed cold form (a zstd frame).
    pub fn encode(&self) -> Vec<u8> {
        let mut raw = Vec::with_capacity(TILE_AREA + 256);
        let mut scratch = Vec::new();
        raw.push(VERSION);

        let mut plane = |tag: u8, fill: &mut dyn FnMut(&mut Vec<u8>)| {
            scratch.clear();
            fill(&mut scratch);
            raw.push(tag);
            codec::put_varu(&mut raw, scratch.len() as u64);
            raw.extend_from_slice(&scratch);
        };

        if self.top.uniform_value() != Some(0.0) {
            plane(TAG_TOP, &mut |o| codec::encode_heights(&self.top, o));
        }
        if let Some(bottom) = &self.bottom {
            plane(TAG_BOTTOM, &mut |o| codec::encode_heights(bottom, o));
        }
        if self.terrain.uniform_value() != Some(0) {
            plane(TAG_TERRAIN, &mut |o| {
                codec::encode_categorical(&self.terrain, o)
            });
        }
        if self.fluid.uniform_value() != Some(NO_FLUID) {
            let as_u16 = map_plane(&self.fluid, |v| v as u16);
            plane(TAG_FLUID, &mut |o| codec::encode_categorical(&as_u16, o));
        }
        if self.biome.uniform_value() != Some(0) {
            plane(TAG_BIOME, &mut |o| codec::encode_categorical(&self.biome, o));
        }
        if self.cover.uniform_value() != Some(0) {
            plane(TAG_COVER, &mut |o| codec::encode_categorical(&self.cover, o));
        }
        if self.objects.uniform_value() != Some(0) {
            plane(TAG_OBJECTS, &mut |o| codec::encode_categorical(&self.objects, o));
        }
        if self.annotations.uniform_value() != Some(0) {
            plane(TAG_ANNOTATIONS, &mut |o| codec::encode_categorical(&self.annotations, o));
        }
        if self.understory.uniform_value() != Some(0) {
            plane(TAG_UNDERSTORY, &mut |o| codec::encode_categorical(&self.understory, o));
        }
        if self.sizes.uniform_value() != Some(0) {
            plane(TAG_SIZES, &mut |o| codec::encode_categorical(&self.sizes, o));
        }
        if self.pockets.uniform_value() != Some(0) {
            plane(TAG_POCKETS, &mut |o| codec::encode_categorical(&self.pockets, o));
        }
        if self.slabs.uniform_value() != Some(0) {
            plane(TAG_SLABS, &mut |o| codec::encode_categorical(&self.slabs, o));
        }
        if self.caves.uniform_value() != Some(0) {
            plane(TAG_CAVES, &mut |o| codec::encode_categorical(&self.caves, o));
        }
        if !self.cave_biomes.is_empty() {
            plane(TAG_CAVE_BIOMES, &mut |o| self.cave_biomes.encode(o));
        }
        if !self.stacked.is_empty() {
            plane(TAG_STACKED, &mut |o| self.stacked.encode(o));
        }
        for (tag, p) in [(TAG_FLUID_EIGHTHS, &self.fluid_eighths), (TAG_STREAMS, &self.streams), (TAG_STREAM_CUT, &self.stream_cut), (TAG_STREAM_WAS, &self.stream_was), (TAG_STREAM_MARKS, &self.stream_marks)] {
            if p.uniform_value() != Some(0) {
                plane(tag, &mut |o| codec::encode_categorical(p, o));
            }
        }
        for (tag, payload) in &self.unknown {
            plane(*tag, &mut |o| o.extend_from_slice(payload));
        }
        raw.push(TAG_END);
        codec::zstd_compress(&raw)
    }

    /// Decode a cold blob produced by [`Tile::encode`].
    pub fn decode(blob: &[u8]) -> Result<Self> {
        let raw = codec::zstd_decompress(blob)?;
        let mut r = Reader::new(&raw);
        let version = r.u8()?;
        if version != VERSION {
            return Err(CodecError::Version(version));
        }
        let mut tile = Tile {
            top: Plane::Uniform(0.0),
            bottom: None,
            terrain: Plane::Uniform(0),
            fluid: Plane::Uniform(NO_FLUID),
            biome: Plane::Uniform(0),
            cover: Plane::Uniform(0),
            objects: Plane::Uniform(0),
            annotations: Plane::Uniform(0),
            understory: Plane::Uniform(0),
            sizes: Plane::Uniform(0),
            pockets: Plane::Uniform(0),
            slabs: Plane::Uniform(0),
            caves: Plane::Uniform(0),
            cave_biomes: Default::default(),
            stacked: crate::layer_stack::LayerStacks::new(),
            fluid_eighths: Plane::Uniform(0),
            streams: Plane::Uniform(0),
            stream_cut: Plane::Uniform(0),
            stream_was: Plane::Uniform(0),
            stream_marks: Plane::Uniform(0),
            unknown: Vec::new(),
        };
        loop {
            let tag = r.u8()?;
            if tag == TAG_END {
                break;
            }
            let len = r.varu()? as usize;
            let payload = r.bytes(len)?;
            let mut p = Reader::new(payload);
            match tag {
                TAG_TOP => tile.top = codec::decode_heights(&mut p)?,
                TAG_BOTTOM => tile.bottom = Some(codec::decode_heights(&mut p)?),
                TAG_TERRAIN => tile.terrain = codec::decode_categorical(&mut p)?,
                TAG_FLUID => {
                    tile.fluid = map_plane(&codec::decode_categorical(&mut p)?, |v| v as i16)
                }
                TAG_BIOME => tile.biome = codec::decode_categorical(&mut p)?,
                TAG_COVER => tile.cover = codec::decode_categorical(&mut p)?,
                TAG_OBJECTS => tile.objects = codec::decode_categorical(&mut p)?,
                TAG_ANNOTATIONS => tile.annotations = codec::decode_categorical(&mut p)?,
                TAG_UNDERSTORY => tile.understory = codec::decode_categorical(&mut p)?,
                TAG_SIZES => tile.sizes = codec::decode_categorical(&mut p)?,
                TAG_POCKETS => tile.pockets = codec::decode_categorical(&mut p)?,
                TAG_SLABS => tile.slabs = codec::decode_categorical(&mut p)?,
                TAG_CAVES => tile.caves = codec::decode_categorical(&mut p)?,
                TAG_CAVE_BIOMES => tile.cave_biomes = crate::caves::CaveBiomes::decode(&mut p)?,
                TAG_STACKED => tile.stacked = crate::layer_stack::LayerStacks::decode(&mut p)?,
                TAG_FLUID_EIGHTHS => tile.fluid_eighths = codec::decode_categorical(&mut p)?,
                TAG_STREAMS => tile.streams = codec::decode_categorical(&mut p)?,
                TAG_STREAM_CUT => tile.stream_cut = codec::decode_categorical(&mut p)?,
                TAG_STREAM_WAS => tile.stream_was = codec::decode_categorical(&mut p)?,
                TAG_STREAM_MARKS => tile.stream_marks = codec::decode_categorical(&mut p)?,
                _ => tile.unknown.push((tag, payload.to_vec())),
            }
        }
        Ok(tile)
    }
}

/// Convert a plane cell by cell, keeping its representation.
pub(crate) fn map_plane<A: Copy + PartialEq, B: Copy + PartialEq>(
    p: &Plane<A>,
    f: impl Fn(A) -> B,
) -> Plane<B> {
    match p {
        Plane::Uniform(v) => Plane::Uniform(f(*v)),
        Plane::Rle { values, ends } => Plane::Rle {
            values: values.iter().map(|&v| f(v)).collect(),
            ends: ends.clone(),
        },
        Plane::Dense(d) => Plane::from_vec(d.iter().map(|&v| f(v)).collect()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::codec::snap_height;

    fn sample_tile() -> Tile {
        let mut t = Tile::ground(64.0, 1, 63);
        let top = t.top.dense_mut();
        for (i, h) in top.iter_mut().enumerate() {
            let x = (i % 128) as f32;
            let z = (i / 128) as f32;
            *h = snap_height(64.0 + 20.0 * (x * 0.05).sin() * (z * 0.04).cos());
        }
        for i in 4000..6000 {
            t.terrain.set(i, 5);
        }
        for i in 0..300 {
            t.fluid.set(i, NO_FLUID);
        }
        t.biome.set(9, 3);
        for i in 500..900 {
            t.cover.set(i, 2);
        }
        for i in 700..1200 {
            t.objects.set(i, 1);
        }
        for i in 1000..1100 {
            t.annotations.set(i, 14);
        }
        for i in 700..800 {
            t.understory.set(i, 2);
        }
        for i in 0..400 {
            t.sizes.set(i, 1 + (i % 4) as u16);
        }
        for i in 3000..3300 {
            t.pockets.set(i, 2);
            t.slabs.set(i, 0x8001);
        }
        for i in 3200..3900 {
            t.caves.set(i, 1 + (i % 2) as u16);
        }
        t.cave_biomes.paint((1, 9), (-16, -6), (4, 20), 40, |_, _, _| true);
        for i in 5000..5100 {
            t.streams.set(i, 2);
            t.stream_cut.set(i, 96);
            t.stream_was.set(i, 4);
            t.stream_marks.set(i, 1);
            t.fluid_eighths.set(i, 3);
        }
        t
    }

    #[test]
    fn tiles_round_trip() {
        let t = sample_tile();
        let blob = t.encode();
        let back = Tile::decode(&blob).unwrap();
        assert_eq!(back.top.dense(), t.top.dense());
        assert_eq!(back.bottom, None);
        assert_eq!(back.terrain.dense(), t.terrain.dense());
        assert_eq!(back.fluid.dense(), t.fluid.dense());
        assert_eq!(back.biome.dense(), t.biome.dense());
        assert_eq!(back.cover.dense(), t.cover.dense());
        assert_eq!(back.objects.dense(), t.objects.dense());
        assert_eq!(back.annotations.dense(), t.annotations.dense());
        assert_eq!(back.understory.dense(), t.understory.dense());
        assert_eq!(back.sizes.dense(), t.sizes.dense());
        assert_eq!(back.pockets.dense(), t.pockets.dense());
        assert_eq!(back.slabs.dense(), t.slabs.dense());
        assert_eq!(back.caves.dense(), t.caves.dense());
        assert_eq!(back.cave_biomes, t.cave_biomes);
        assert_eq!((back.streams.get(5050), back.stream_cut.get(5050), back.stream_was.get(5050), back.stream_marks.get(5050), back.fluid_eighths.get(5050)), (2, 96, 4, 1, 3));
        // Encoding is canonical: re-encoding the decoded tile is identical.
        assert_eq!(back.encode(), blob);
    }

    /// Annotations are a plane of their own, written only where there are
    /// some: a tile without them is written as before they existed (and a
    /// version that knows nothing of them keeps them, as it keeps every
    /// plane it does not know).
    #[test]
    fn annotations_are_a_plane_of_their_own() {
        let mut t = sample_tile();
        t.annotations = Plane::Uniform(0);
        let plain = t.encode();
        let back = Tile::decode(&plain).unwrap();
        assert_eq!(back.annotations, Plane::Uniform(0));
        assert!(back.unknown.is_empty());
        t.annotations.set(3, 7);
        let marked = Tile::decode(&t.encode()).unwrap();
        assert_eq!((marked.annotations.get(3), marked.annotations.get(4)), (7, 0));
        // An older Massif reads the plane as one it does not know, and
        // writes it back as it was.
        let mut old = marked.clone();
        let payload = {
            let mut o = Vec::new();
            codec::encode_categorical(&marked.annotations, &mut o);
            o
        };
        old.annotations = Plane::Uniform(0);
        old.unknown.push((TAG_ANNOTATIONS, payload));
        assert_eq!(Tile::decode(&old.encode()).unwrap().annotations.get(3), 7);
    }

    #[test]
    fn flat_tiles_are_tiny() {
        let blob = Tile::ground(64.0, 1, 63).encode();
        assert!(blob.len() < 40, "{} bytes", blob.len());
        let blob = Tile::empty_slab().encode();
        assert!(blob.len() < 24, "{} bytes", blob.len());
        let back = Tile::decode(&blob).unwrap();
        assert!(back.bottom.is_some());
        assert!(back.is_empty_slab());
    }

    #[test]
    fn slab_presence() {
        let mut t = Tile::empty_slab();
        assert!(!t.present(10));
        t.top.set(10, 90.0);
        t.bottom.as_mut().unwrap().set(10, 80.0);
        assert!(t.present(10));
        assert!(!t.present(11));
        assert!(!t.is_empty_slab());
        let back = Tile::decode(&t.encode()).unwrap();
        assert!(back.present(10) && !back.present(11));
    }

    #[test]
    fn unknown_planes_survive_a_round_trip() {
        let mut t = sample_tile();
        t.unknown.push((200, vec![1, 2, 3, 4]));
        let back = Tile::decode(&t.encode()).unwrap();
        assert_eq!(back.unknown, vec![(200, vec![1, 2, 3, 4])]);
    }

    #[test]
    fn garbage_is_an_error_not_a_panic() {
        assert!(Tile::decode(&[]).is_err());
        assert!(Tile::decode(&[0u8; 64]).is_err());
        let mut blob = sample_tile().encode();
        let n = blob.len();
        blob.truncate(n / 2);
        assert!(Tile::decode(&blob).is_err());
    }
}
