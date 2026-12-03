//! Edit ▸ Populate whole map: what the game would grow on the land, laid by
//! Massif as ordinary layers, so that all of it can be painted over, rubbed
//! out or painted again afterwards.
//!
//! Each column is read as the automatic biomes read it (its biome painted,
//! else the one its land calls for; its height, slope and water), and is
//! given, as the game decorates that biome:
//!
//! - *trees*: an object layer of the [tree pack](crate::treepack) — oaks and
//!   birches in a forest, spruces in a taiga, acacias in a savanna —, in
//!   patches as large as the biome's woods, bushes under some of them;
//! - *ground plants*: a ground cover — grass, flowers in patches, ferns,
//!   mushrooms, dead bushes and cacti on sand, snow in snowy biomes;
//! - *water plants*: seagrass and kelp, coral in warm seas, sugar cane on
//!   the banks.
//!
//! Ores are the map's settings of Edit ▸ Ores (laid by Massif's export), and
//! villages are placed by the village brush (see the app); this module finds
//! the sites the game would choose for them ([`village_sites`]).
//!
//! What is painted already stays, unless [`Settings::replace`]; locked
//! layers always do. Everything depends on the seed alone: the same seed
//! over the same map lays the same layers.

use crate::auto::{Ground, Reader, Survey};
use crate::coords::{BlockRect, TILE_AREA, TILE_SIZE, TilePos, local_index};
use crate::history::Edit;
use crate::noise::Noise;
use crate::registry::{Locks, Registry, Slot};
use crate::selection::Selection;
use crate::treepack::TreeKind;
use crate::world::Dimension;
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

/// One family of what Populate lays: whether it is laid, and how much of
/// it, 1 being as the game has it.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Family {
    pub on: bool,
    /// From 0 to [`MAX_DENSITY`].
    pub density: f32,
}

/// The most a family's density goes to: half as much again as the game.
pub const MAX_DENSITY: f32 = 2.0;

impl Family {
    pub const fn new(on: bool) -> Self {
        Self { on, density: 1.0 }
    }

    fn amount(&self) -> f32 {
        if self.on { self.density.clamp(0.0, MAX_DENSITY) } else { 0.0 }
    }
}

/// What Populate lays, and how.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub trees: Family,
    pub plants: Family,
    pub water: Family,
    pub ores: Family,
    pub villages: Family,
    /// Lay over what is painted already (the families ticked repainted
    /// from scratch); otherwise painted columns are left as they are.
    pub replace: bool,
    /// In the selection alone (by its weight), rather than over the whole
    /// map.
    pub selection_only: bool,
    pub seed: u64,
    /// Lay nothing near these blocks, layers or structures (a village's
    /// fences and paths): see [`crate::keep_away`].
    pub keep_away: Option<crate::keep_away::KeepAway>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            trees: Family::new(true),
            plants: Family::new(true),
            water: Family::new(true),
            ores: Family::new(true),
            villages: Family::new(false),
            replace: false,
            selection_only: false,
            seed: 1,
            keep_away: None,
        }
    }
}

/// Whether column `(x, z)`, at weight `w` (0 to 255) of "Keep away
/// from…", is left as it is: always at 0, never at 255, in between as
/// often as the weight is low, the same columns each time.
fn kept_away(w: u8, x: i32, z: i32, seed: u64) -> bool {
    if w == 255 {
        return false;
    }
    let mut h = (x as u32 as u64) << 32 ^ z as u32 as u64 ^ seed.wrapping_mul(0x9E37_79B9_7F4A_7C15);
    h ^= h >> 33;
    h = h.wrapping_mul(0xff51_afd7_ed55_8ccd);
    h ^= h >> 33;
    (h & 255) as u8 >= w
}

impl Settings {
    /// The weights of "Keep away from…" over the columns of `rect`
    /// (row-major), when it is on.
    fn kept(&self, dim: &Dimension, rect: BlockRect) -> Option<Vec<u8>> {
        self.keep_away.as_ref().filter(|k| k.is_active()).map(|k| k.weights(dim, rect))
    }

    /// Whether it lays anything on the land's columns.
    pub fn lays_layers(&self) -> bool {
        self.trees.on || self.plants.on || self.water.on
    }
}

// ------------------------------------------------------------- recipes --

/// The trees of a biome: one kind of the pack, or a mix of kinds under a
/// name of its own.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TreeSet {
    pub name: &'static str,
    pub kinds: &'static [(TreeKind, u16)],
    /// Whether its trees stand on soil only (not on the snow of snowy
    /// biomes, painted as a terrain of snow).
    pub soil_only: bool,
}

const fn one(kind: TreeKind) -> TreeSet {
    TreeSet { name: kind.name(), kinds: one_kind(kind), soil_only: true }
}

const fn one_kind(kind: TreeKind) -> &'static [(TreeKind, u16)] {
    match kind {
        TreeKind::BigOak => &[(TreeKind::BigOak, 1)],
        TreeKind::Birch => &[(TreeKind::Birch, 1)],
        TreeKind::PaleOak => &[(TreeKind::PaleOak, 1)],
        TreeKind::Cherry => &[(TreeKind::Cherry, 1)],
        TreeKind::Acacia => &[(TreeKind::Acacia, 1)],
        TreeKind::Willow => &[(TreeKind::Willow, 1)],
        TreeKind::Rainforest => &[(TreeKind::Rainforest, 1)],
        TreeKind::SlenderSpruce => &[(TreeKind::SlenderSpruce, 1)],
        TreeKind::Fir => &[(TreeKind::Fir, 1)],
        TreeKind::Dead => &[(TreeKind::Dead, 1)],
        _ => &[(TreeKind::Bush, 1)],
    }
}

/// The tree sets, in the order they are added to a map.
pub const TREE_SETS: [TreeSet; 13] = [
    one(TreeKind::BigOak),
    TreeSet { name: "Oak and birch forest", kinds: &[(TreeKind::BigOak, 4), (TreeKind::Birch, 1)], soil_only: true },
    one(TreeKind::Birch),
    TreeSet { name: "Dark forest", kinds: &[(TreeKind::BigOak, 3), (TreeKind::PaleOak, 1)], soil_only: true },
    one(TreeKind::PaleOak),
    one(TreeKind::Cherry),
    TreeSet { name: "Taiga forest", kinds: &[(TreeKind::TallSpruce, 2), (TreeKind::Fir, 2)], soil_only: true },
    TreeSet { name: "Old-growth taiga", kinds: &[(TreeKind::Redwood, 1), (TreeKind::TallSpruce, 2)], soil_only: true },
    TreeSet { name: "Snowy firs", kinds: &[(TreeKind::Fir, 1)], soil_only: false },
    one(TreeKind::SlenderSpruce),
    one(TreeKind::Acacia),
    one(TreeKind::Rainforest),
    one(TreeKind::Willow),
];
const OAKS: u8 = 0;
const OAK_BIRCH: u8 = 1;
const BIRCHES: u8 = 2;
const DARK: u8 = 3;
const PALE: u8 = 4;
const CHERRY: u8 = 5;
const TAIGA: u8 = 6;
const OLD_TAIGA: u8 = 7;
const SNOWY_FIRS: u8 = 8;
const SLENDER: u8 = 9;
const ACACIA: u8 = 10;
const JUNGLE: u8 = 11;
const WILLOW: u8 = 12;

/// The ground covers Populate paints, by name: a new map's own, or one of
/// the plant presets (see [`crate::packs`]), in the order they are added.
pub const COVERS: [&str; 17] = [
    "Grass",
    "Tall grass",
    "Flowers",
    "Ferns",
    "Mushrooms",
    "Dead bushes",
    "Snow",
    "Seagrass",
    "Sunflower field",
    "Flower mix",
    "Pink petals",
    "Swamp flowers",
    "Pale garden",
    "Dry grass",
    "Desert plants",
    "Seagrass and kelp",
    "Sugar cane",
];
const GRASS: u8 = 0;
const TALL_GRASS: u8 = 1;
const FLOWERS: u8 = 2;
const FERNS: u8 = 3;
const MUSHROOMS: u8 = 4;
const DEAD_BUSHES: u8 = 5;
const SNOW: u8 = 6;
const SEAGRASS: u8 = 7;
const SUNFLOWERS: u8 = 8;
const FLOWER_MIX: u8 = 9;
const PETALS: u8 = 10;
const SWAMP_FLOWERS: u8 = 11;
const PALE_GARDEN: u8 = 12;
const DRY_GRASS: u8 = 13;
const DESERT: u8 = 14;
const KELP: u8 = 15;
const CANE: u8 = 16;
const CORAL: &str = "Coral garden";

/// What lies under a biome's water.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Water {
    /// Seagrass and kelp, as the game's oceans and cold oceans.
    Kelp,
    /// Coral, as in warm oceans.
    Coral,
    /// Seagrass, as in rivers, lakes and lukewarm seas.
    Seagrass,
    /// Nothing (frozen seas).
    Bare,
}

/// How the game decorates a biome.
#[derive(Debug, Clone, Copy)]
struct Recipe {
    /// Its trees, and the share of its land they stand on.
    trees: Option<(u8, f32)>,
    /// Bushes under the trees, and the share of the woods they grow in.
    bushes: f32,
    /// Its ground covers, with weights: each patch grows one.
    plants: &'static [(u8, u16)],
    /// The share of its ground that grows something.
    plant_share: f32,
    /// Plants on any ground (sand, snow), not on soil alone.
    any_ground: bool,
    water: Water,
    /// No sugar cane on its banks (snowy, frozen).
    cold: bool,
}

const NONE: Recipe = Recipe { trees: None, bushes: 0.0, plants: &[], plant_share: 0.0, any_ground: false, water: Water::Seagrass, cold: false };

/// Land is arid, a desert or a badlands for Populate whatever its biome,
/// where this share of the dry ground around is sand, red sand or
/// terracotta (see [`crate::auto::Facts::arid`]).
const ARID_SHARE: f32 = 0.5;

/// The recipe of a biome, by its id (`minecraft:forest`). A biome the
/// game does not have (a mod's) grows grass, as a plain.
fn recipe(id: &str) -> Recipe {
    let name = id.strip_prefix("minecraft:").unwrap_or(id);
    let grassy: &'static [(u8, u16)] = &[(GRASS, 6), (TALL_GRASS, 2), (FLOWERS, 2)];
    let snowy = Recipe { plants: &[(SNOW, 1)], plant_share: 1.0, any_ground: true, cold: true, water: Water::Bare, ..NONE };
    match name {
        "plains" => Recipe { trees: Some((OAKS, 0.03)), plants: grassy, plant_share: 1.0, ..NONE },
        "sunflower_plains" => Recipe { trees: Some((OAKS, 0.02)), plants: &[(GRASS, 5), (TALL_GRASS, 2), (SUNFLOWERS, 3), (FLOWERS, 1)], plant_share: 1.0, ..NONE },
        "meadow" => Recipe { trees: Some((OAKS, 0.01)), plants: &[(TALL_GRASS, 3), (FLOWERS, 3), (FLOWER_MIX, 2), (GRASS, 2)], plant_share: 1.0, ..NONE },
        "forest" => Recipe { trees: Some((OAK_BIRCH, 1.0)), bushes: 0.25, plants: &[(GRASS, 6), (FERNS, 2), (FLOWERS, 1), (MUSHROOMS, 1)], plant_share: 0.9, ..NONE },
        "flower_forest" => Recipe { trees: Some((OAK_BIRCH, 0.45)), bushes: 0.15, plants: &[(FLOWER_MIX, 4), (FLOWERS, 3), (GRASS, 2)], plant_share: 1.0, ..NONE },
        "birch_forest" | "old_growth_birch_forest" => Recipe { trees: Some((BIRCHES, 1.0)), bushes: 0.15, plants: &[(GRASS, 5), (FLOWERS, 1), (FERNS, 1)], plant_share: 0.9, ..NONE },
        "dark_forest" => Recipe { trees: Some((DARK, 1.0)), bushes: 0.4, plants: &[(GRASS, 3), (MUSHROOMS, 2), (FERNS, 1)], plant_share: 0.8, ..NONE },
        "pale_garden" => Recipe { trees: Some((PALE, 1.0)), plants: &[(PALE_GARDEN, 1)], plant_share: 0.9, ..NONE },
        "cherry_grove" => Recipe { trees: Some((CHERRY, 0.7)), plants: &[(PETALS, 3), (GRASS, 2)], plant_share: 1.0, ..NONE },
        "taiga" => Recipe { trees: Some((TAIGA, 0.85)), bushes: 0.15, plants: &[(FERNS, 3), (GRASS, 2), (MUSHROOMS, 1)], plant_share: 0.9, ..NONE },
        "old_growth_pine_taiga" | "old_growth_spruce_taiga" => Recipe { trees: Some((OLD_TAIGA, 0.95)), bushes: 0.2, plants: &[(FERNS, 4), (MUSHROOMS, 1), (GRASS, 1)], plant_share: 0.9, ..NONE },
        "snowy_taiga" => Recipe { trees: Some((SNOWY_FIRS, 0.75)), ..snowy },
        "grove" => Recipe { trees: Some((SNOWY_FIRS, 0.6)), ..snowy },
        "snowy_plains" | "ice_spikes" => Recipe { trees: Some((SNOWY_FIRS, 0.02)), ..snowy },
        "snowy_slopes" | "frozen_peaks" | "jagged_peaks" | "snowy_beach" | "frozen_river" => snowy,
        "windswept_hills" | "windswept_gravelly_hills" => Recipe { trees: Some((SLENDER, 0.12)), plants: &[(GRASS, 1)], plant_share: 0.7, ..NONE },
        "windswept_forest" => Recipe { trees: Some((SLENDER, 0.6)), plants: &[(GRASS, 3), (FERNS, 1)], plant_share: 0.8, ..NONE },
        "savanna" | "savanna_plateau" | "windswept_savanna" => Recipe { trees: Some((ACACIA, 0.15)), plants: &[(GRASS, 3), (TALL_GRASS, 3), (DRY_GRASS, 2)], plant_share: 1.0, ..NONE },
        "desert" => Recipe { plants: &[(DESERT, 1)], plant_share: 1.0, any_ground: true, ..NONE },
        "badlands" | "eroded_badlands" => Recipe { plants: &[(DEAD_BUSHES, 1)], plant_share: 1.0, any_ground: true, ..NONE },
        "wooded_badlands" => Recipe { trees: Some((OAKS, 0.25)), plants: &[(DEAD_BUSHES, 1), (GRASS, 1)], plant_share: 1.0, any_ground: true, ..NONE },
        "jungle" => Recipe { trees: Some((JUNGLE, 1.0)), bushes: 0.5, plants: &[(FERNS, 3), (GRASS, 2), (TALL_GRASS, 1)], plant_share: 1.0, ..NONE },
        "sparse_jungle" => Recipe { trees: Some((JUNGLE, 0.3)), bushes: 0.3, plants: &[(FERNS, 2), (GRASS, 3)], plant_share: 1.0, ..NONE },
        "bamboo_jungle" => Recipe { trees: Some((JUNGLE, 0.4)), bushes: 0.4, plants: &[(FERNS, 3), (GRASS, 2)], plant_share: 1.0, ..NONE },
        "swamp" => Recipe { trees: Some((WILLOW, 0.35)), plants: &[(GRASS, 3), (SWAMP_FLOWERS, 1), (MUSHROOMS, 1)], plant_share: 0.9, ..NONE },
        "mangrove_swamp" => Recipe { trees: Some((WILLOW, 0.6)), plants: &[(GRASS, 1)], plant_share: 0.7, ..NONE },
        "mushroom_fields" => Recipe { plants: &[(MUSHROOMS, 1)], plant_share: 1.0, any_ground: true, ..NONE },
        "beach" | "stony_shore" | "stony_peaks" | "river" => NONE,
        "warm_ocean" => Recipe { water: Water::Coral, ..NONE },
        "lukewarm_ocean" | "deep_lukewarm_ocean" => NONE,
        "ocean" | "deep_ocean" | "cold_ocean" | "deep_cold_ocean" => Recipe { water: Water::Kelp, ..NONE },
        "frozen_ocean" | "deep_frozen_ocean" => Recipe { water: Water::Bare, cold: true, ..NONE },
        _ if name.starts_with("snowy") || name.starts_with("frozen") => snowy,
        _ => Recipe { plants: &[(GRASS, 1)], plant_share: 1.0, ..NONE },
    }
}

// ------------------------------------------------------------ the layers --

/// The layers Populate may paint, by their numbers in a registry: the ones
/// of the map, or added to it.
#[derive(Debug, Clone)]
struct Kit {
    trees: Vec<u16>,
    bushes: u16,
    covers: Vec<u16>,
    coral: u16,
}

/// Install everything Populate may paint into `reg`, in a fixed order.
fn install_all(reg: &mut Registry) -> Kit {
    let trees = TREE_SETS.iter().map(|set| install_set(set, reg)).collect();
    let bushes = TreeKind::Bush.install(reg);
    let covers = COVERS.iter().map(|name| install_cover(name, reg)).collect();
    let coral = install_cover(CORAL, reg);
    Kit { trees, bushes, covers, coral }
}

/// The object layer of `set` in `reg`, added if it has none.
fn install_set(set: &TreeSet, reg: &mut Registry) -> u16 {
    if let [(kind, _)] = set.kinds
        && set.soil_only
        && set.name == kind.name()
    {
        return kind.install(reg);
    }
    let before = reg.object_layers.len();
    let n = crate::treepack::install_mix(set.name, set.kinds, reg);
    if reg.object_layers.len() > before {
        let layer = &mut reg.object_layers[n as usize - 1];
        layer.soil_only = set.soil_only;
        if set.kinds.len() > 1 {
            layer.color = mix_color(set.kinds);
        }
    }
    n
}

fn mix_color(kinds: &[(TreeKind, u16)]) -> [u8; 3] {
    let total: u32 = kinds.iter().map(|k| k.1 as u32).sum::<u32>().max(1);
    std::array::from_fn(|c| (kinds.iter().map(|k| k.0.color()[c] as u32 * k.1 as u32).sum::<u32>() / total) as u8)
}

/// The cover named `name` in `reg`: the map's, a new map's own, or a plant
/// preset's, added if it has none.
fn install_cover(name: &str, reg: &mut Registry) -> u16 {
    if let Some(n) = reg.cover_by_name(name) {
        return n;
    }
    if let Some(def) = crate::registry::vanilla_covers().into_iter().find(|c| c.name == name) {
        return reg.add_cover(def);
    }
    let preset = crate::packs::PLANT_PRESETS.iter().find(|p| p.name == name).expect("Populate's covers are a new map's or presets");
    preset.install(reg)
}

// ------------------------------------------------------------- the noise --

/// Noise in patches, made even: a share `s` of the land is under `s`,
/// whatever the share.
struct Patches {
    noise: Noise,
    sorted: Vec<f64>,
}

impl Patches {
    fn new(seed: u64, salt: u64) -> Self {
        let noise = Noise::new(seed).derive(salt);
        let mut sorted: Vec<f64> = (0..4096).map(|i| fbm(&noise, i as f64 * 7.318_712_3 + 0.37, i as f64 * 3.143_915_1 + 0.71)).collect();
        sorted.sort_unstable_by(f64::total_cmp);
        Self { noise, sorted }
    }

    /// The patches at `(x, z)`, `scale` blocks across, from 0 to 1, even.
    fn at(&self, x: i32, z: i32, scale: f64) -> f32 {
        let v = fbm(&self.noise, x as f64 / scale, z as f64 / scale);
        self.sorted.partition_point(|&s| s < v) as f32 / self.sorted.len() as f32
    }
}

fn fbm(noise: &Noise, x: f64, z: f64) -> f64 {
    noise.get(x, z) + 0.5 * noise.get(x * 2.03 + 11.1, z * 2.03 - 5.3)
}

/// A number from 0 to 1 for column `(x, z)`, its own.
fn grain(seed: u64, x: i32, z: i32, salt: u64) -> f32 {
    let mut h = seed ^ salt.wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ (x as u32 as u64).wrapping_mul(0xbf58_476d_1ce4_e5b9) ^ (z as u32 as u64).wrapping_mul(0x94d0_49bb_1331_11eb);
    h ^= h >> 31;
    h = h.wrapping_mul(0xd6e8_feb8_6659_fd93);
    h ^= h >> 32;
    (h >> 40) as f32 / (1u64 << 24) as f32
}

// -------------------------------------------------------------- deciding --

/// A plane value meaning "leave the column as it is".
const LEAVE: u16 = u16::MAX;

/// The planes Populate paints: cover, base object layer, sub-canopy.
const PLANES: usize = 3;

/// Everything a column's choice needs, read once for a pass.
struct Chooser<'a> {
    reader: &'a Reader<'a>,
    settings: &'a Settings,
    sea: f32,
    /// The recipe of each biome of the registry, by its number.
    recipes: Vec<Recipe>,
    /// A desert's and a badlands' recipes, for arid land whatever its
    /// biome.
    arid: [Recipe; 2],
    grounds: Vec<Ground>,
    kit: Kit,
    /// Where structures stand: no trees nor plants there.
    taken: Vec<BlockRect>,
    woods: Patches,
    clumps: Patches,
    kinds: Patches,
    bush: Patches,
    canes: Patches,
    /// The heights of the hills, mountains and peaks over the sea.
    mountains: f32,
    peaks: f32,
}

impl<'a> Chooser<'a> {
    fn new(reader: &'a Reader<'a>, rules: &crate::auto::AutoRules, reg: &Registry, sea: i32, settings: &'a Settings, kit: Kit, dim: &Dimension) -> Self {
        let seed = settings.seed;
        Self {
            reader,
            settings,
            sea: sea as f32,
            recipes: reg.biomes.iter().map(|b| recipe(&b.id)).collect(),
            arid: [recipe("minecraft:desert"), recipe("minecraft:badlands")],
            grounds: Ground::of_terrains(reg),
            kit,
            taken: dim.structures.iter().map(|s| BlockRect::new(s.min[0] - 2, s.min[2] - 2, s.max[0] + 3, s.max[2] + 3)).collect(),
            woods: Patches::new(seed, 1),
            clumps: Patches::new(seed, 2),
            kinds: Patches::new(seed, 3),
            bush: Patches::new(seed, 4),
            canes: Patches::new(seed, 5),
            mountains: rules.land.mountains,
            peaks: rules.land.peaks,
        }
    }

    /// What column `(x, z)` is given, plane by plane ([`LEAVE`]: left as
    /// it is; 0: nothing, where a family ticked has it).
    fn choose(&self, s: &Survey, x: i32, z: i32) -> [u16; PLANES] {
        let mut out = [LEAVE; PLANES];
        let Some(f) = s.facts(x, z) else { return out };
        let biome = if f.biome != 0 { f.biome } else { self.reader.biome(s, x, z).map_or(0, |b| b.0) };
        let Some(r) = self.recipes.get(biome as usize) else { return out };
        // Land mostly of sand, red sand and terracotta around is a desert
        // or a badlands whatever biome it was painted (a Terrain graph's
        // savanna on the coarse dirt of a canyon, a jungle by its river):
        // what the game grows there, no trees.
        let r = if f.arid >= ARID_SHARE { &self.arid[f.red as usize] } else { r };
        if self.taken.iter().any(|t| t.contains(x, z)) {
            return out;
        }
        let st = self.settings;
        let seed = st.seed;
        let (trees, plants, water) = (st.trees.amount(), st.plants.amount(), st.water.amount());
        if f.depth > 0.0 {
            if st.water.on {
                let cover = match r.water {
                    _ if f.depth < 1.5 || f.slope > 60.0 => None,
                    Water::Bare => None,
                    Water::Coral if f.depth <= 12.0 => Some(self.kit.coral),
                    Water::Kelp if f.depth >= 6.0 => Some(self.kit.covers[KELP as usize]),
                    _ => Some(self.kit.covers[SEAGRASS as usize]),
                };
                // Meadows of seagrass, kelp forests: in patches.
                out[0] = cover.filter(|_| self.clumps.at(x, z, 40.0) < 0.6 * water).unwrap_or(0);
            }
            if st.trees.on {
                out[1] = 0;
                out[2] = 0;
            }
            return out;
        }
        let ground = self.grounds.get(f.terrain as usize).copied().unwrap_or(Ground::Grass);
        let soil = matches!(ground, Ground::Grass | Ground::ForestFloor | Ground::Moss | Ground::Mud | Ground::Mycelium);
        // Sugar cane: on a bank, by water at its foot.
        let bank = st.water.on && !r.cold && f.slope < 40.0 && matches!(ground, Ground::Grass | Ground::Sand | Ground::RedSand | Ground::Mud | Ground::ForestFloor | Ground::Moss) && {
            [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|&(dx, dz)| s.facts(x + dx, z + dz).is_some_and(|n| n.depth > 0.0 && (n.level - f.height).abs() < 0.5))
        };
        if bank && self.canes.at(x, z, 12.0) < 0.35 * water {
            out[0] = self.kit.covers[CANE as usize];
        } else if st.plants.on {
            let grows = (soil || r.any_ground) && f.slope < 50.0 && !(r.any_ground && r.plants == [(SNOW, 1)] && ground == Ground::Snow);
            let share = r.plant_share * plants;
            out[0] = if grows && !r.plants.is_empty() && (share >= 1.0 || grain(seed, x, z, 11) < share) {
                let pick = self.kinds.at(x, z, 18.0);
                let total: u32 = r.plants.iter().map(|p| p.1 as u32).sum();
                let mut at = (pick * total as f32) as u32;
                let mut cover = r.plants[r.plants.len() - 1].0;
                for &(c, w) in r.plants {
                    if at < w as u32 {
                        cover = c;
                        break;
                    }
                    at -= w as u32;
                }
                self.kit.covers[cover as usize]
            } else {
                0
            };
        }
        if st.trees.on {
            out[1] = 0;
            out[2] = 0;
            if let Some((set, share)) = r.trees {
                let over = f.height - self.sea;
                // Thinning out towards the tree line, none on the peaks.
                let high = if over >= self.peaks {
                    0.0
                } else if over >= self.mountains {
                    1.0 - (over - self.mountains) / (self.peaks - self.mountains).max(1.0)
                } else {
                    1.0
                };
                let stands = f.slope < 38.0 && (soil || (!TREE_SETS[set as usize].soil_only && ground == Ground::Snow));
                let share = share * trees * high;
                // A share of 2 % is clumps of a few trees here and there,
                // one of 100 % a forest with its clearings.
                let scale = if share < 0.2 { 14.0 } else { 56.0 };
                if stands && share > 0.0 && self.woods.at(x, z, scale) < share {
                    out[1] = self.kit.trees[set as usize];
                    if r.bushes > 0.0 && self.bush.at(x, z, 24.0) < r.bushes * trees.min(1.0) {
                        out[2] = self.kit.bushes;
                    }
                }
            }
        }
        out
    }
}

/// What a column becomes on a plane: `want` (or [`LEAVE`]) where it is
/// `now`. A painted layer stays unless `replace`; a locked one always does.
#[inline]
fn decide(now: u16, want: u16, replace: bool, locks: &Locks, slot: Slot) -> Option<u16> {
    if want == LEAVE || want == now || (now != 0 && (!replace || locks.holds(slot, now))) {
        return None;
    }
    Some(want)
}

// -------------------------------------------------------------- the pass --

/// How far a pass is, and how to stop it (the automatic tools' own).
pub use crate::auto::Steps;

/// What Populate laid on the land.
#[derive(Debug, Default)]
pub struct Laid {
    /// The tiles it changed.
    pub tiles: Vec<TilePos>,
    /// Columns given a cover, trees, bushes (0: cleared, with Replace).
    pub covers: usize,
    pub trees: usize,
    pub bushes: usize,
    /// The map's registry with the layers it added, if it added any.
    pub registry: Option<Registry>,
    /// The names of the layers it painted, and on how many columns.
    pub layers: Vec<(String, usize)>,
    pub cancelled: bool,
}

/// Tiles read together, as squares this many tiles on a side.
const BLOCK: i32 = 4;
/// Squares worked on together, between two coolings of the map.
const BATCH: usize = 32;
const KEEP_HOT: usize = 2048;

/// Lay trees, plants and water plants over the ground of the dimension
/// `edit` works on — within `area` by its weight, when given — as
/// `settings` asks, its land read with `rules`. The registry `reg` is the
/// map's: the layers it needs are added to a copy of it, returned in
/// [`Laid::registry`], which the map must take with the tiles.
pub fn lay(edit: &mut Edit, reg: &Registry, rules: &crate::auto::AutoRules, sea: i32, settings: &Settings, area: Option<&Arc<Selection>>, steps: &Steps) -> Laid {
    let mut laid = Laid::default();
    if !settings.lays_layers() {
        return laid;
    }
    let mut all = reg.clone();
    let kit = install_all(&mut all);
    let base = crate::auto::base_terrain(edit.dim(), reg);
    let reader = Reader::new(rules, reg, sea).with_base(base);
    let chooser = Chooser::new(&reader, rules, reg, sea, settings, kit.clone(), edit.dim());
    let locks = Locks::of(reg);
    // The tiles by squares, the squares row by row (see `auto`).
    let mut squares: HashMap<(i32, i32), Vec<TilePos>> = HashMap::new();
    for pos in edit.dim().ground().positions().filter(|p| area.is_none_or(|s| s.tile(*p).is_some())) {
        squares.entry((pos.x.div_euclid(BLOCK), pos.z.div_euclid(BLOCK))).or_default().push(pos);
    }
    let mut squares: Vec<((i32, i32), Vec<TilePos>)> = squares.into_iter().collect();
    squares.sort_unstable_by_key(|((x, z), _)| (*z, *x));
    steps.total.store(squares.iter().map(|s| s.1.len()).sum(), Ordering::Relaxed);
    steps.done.store(0, Ordering::Relaxed);
    let everywhere = BlockRect::new(i32::MIN, i32::MIN, i32::MAX, i32::MAX);
    // Columns painted with each value of each plane, to name the layers
    // and to drop those added but not used.
    let used: [Vec<AtomicUsize>; PLANES] = [
        (0..=all.covers.len()).map(|_| AtomicUsize::new(0)).collect(),
        (0..=all.object_layers.len()).map(|_| AtomicUsize::new(0)).collect(),
        (0..=all.object_layers.len()).map(|_| AtomicUsize::new(0)).collect(),
    ];
    let reach = (reader.margin() + TILE_SIZE - 1) / TILE_SIZE;
    for batch in squares.chunks(BATCH) {
        if steps.cancel.load(Ordering::Relaxed) {
            laid.cancelled = true;
            break;
        }
        let mut wanted: Vec<TilePos> = Vec::new();
        for ((sx, sz), _) in batch {
            for z in sz * BLOCK - reach..(sz + 1) * BLOCK + reach {
                for x in sx * BLOCK - reach..(sx + 1) * BLOCK + reach {
                    wanted.push(TilePos::new(x, z));
                }
            }
        }
        wanted.sort_unstable_by_key(|p| (p.z, p.x));
        wanted.dedup();
        edit.warm(&wanted);
        let chosen: HashMap<TilePos, Vec<[u16; PLANES]>> = batch
            .par_iter()
            .flat_map_iter(|((sx, sz), tiles)| {
                let (x0, z0) = (sx * BLOCK * TILE_SIZE, sz * BLOCK * TILE_SIZE);
                let side = BLOCK * TILE_SIZE;
                let square = BlockRect::new(x0, z0, x0 + side, z0 + side);
                let survey = reader.survey(edit.dim(), square);
                let kept = settings.kept(edit.dim(), square);
                let out: Vec<(TilePos, Vec<[u16; PLANES]>)> = tiles
                    .iter()
                    .map(|&pos| {
                        let rect = pos.rect();
                        let mut out = vec![[LEAVE; PLANES]; TILE_AREA];
                        for z in rect.z0..rect.z1 {
                            for x in rect.x0..rect.x1 {
                                if let Some(k) = &kept
                                    && kept_away(k[((z - z0) * side + x - x0) as usize], x, z, settings.seed)
                                {
                                    continue;
                                }
                                out[local_index(x, z)] = chooser.choose(&survey, x, z);
                            }
                        }
                        (pos, out)
                    })
                    .collect();
                steps.done.fetch_add(tiles.len(), Ordering::Relaxed);
                out
            })
            .collect();
        let positions: Vec<TilePos> = batch.iter().flat_map(|s| s.1.iter().copied()).collect();
        let edited = std::sync::Mutex::new(Vec::new());
        let counts = [AtomicUsize::new(0), AtomicUsize::new(0), AtomicUsize::new(0)];
        edit.par_tiles(positions, everywhere, false, |pos, _, tile| {
            let Some(values) = chosen.get(&pos) else { return };
            let cells = area.and_then(|s| s.tile(pos));
            let (ox, oz) = pos.origin();
            let mut n = 0;
            for (i, want) in values.iter().enumerate() {
                if let Some(c) = cells
                    && !crate::selection::lets(c.get(i), ox + (i % TILE_SIZE as usize) as i32, oz + (i / TILE_SIZE as usize) as i32)
                {
                    continue;
                }
                if !tile.present(i) {
                    continue;
                }
                for (k, plane) in [&mut tile.cover, &mut tile.objects, &mut tile.understory].into_iter().enumerate() {
                    let slot = if k == 0 { Slot::Cover } else { Slot::Objects };
                    if let Some(v) = decide(plane.get(i), want[k], settings.replace, &locks, slot) {
                        plane.set(i, v);
                        counts[k].fetch_add(1, Ordering::Relaxed);
                        if let Some(u) = used[k].get(v as usize) {
                            u.fetch_add(1, Ordering::Relaxed);
                        }
                        n += 1;
                    }
                }
            }
            if n > 0 {
                tile.compact();
                edited.lock().expect("no panic while held").push(pos);
            }
        });
        laid.covers += counts[0].load(Ordering::Relaxed);
        laid.trees += counts[1].load(Ordering::Relaxed);
        laid.bushes += counts[2].load(Ordering::Relaxed);
        laid.tiles.extend(edited.into_inner().expect("no panic while held"));
        edit.cool(KEEP_HOT);
    }
    if laid.cancelled {
        return laid;
    }
    // The layers it added and used, added again to the map's registry in
    // the same order: numbers taken by those not used are given to the
    // next, and the tiles told.
    let count = |k: usize, n: u16| used[k].get(n as usize).map_or(0, |u| u.load(Ordering::Relaxed));
    let mut fin = reg.clone();
    let mut covers: Vec<u16> = (0..=all.covers.len() as u16).collect();
    let mut objects: Vec<u16> = (0..=all.object_layers.len() as u16).collect();
    let fin_kit = {
        let mut trees = Vec::new();
        for (set, &n) in TREE_SETS.iter().zip(&kit.trees) {
            let used = count(1, n) + count(2, n) > 0;
            trees.push(if (n as usize) <= reg.object_layers.len() || !used { n } else { install_set(set, &mut fin) });
        }
        let bushes = if (kit.bushes as usize) <= reg.object_layers.len() || count(1, kit.bushes) + count(2, kit.bushes) == 0 { kit.bushes } else { TreeKind::Bush.install(&mut fin) };
        let mut cov = Vec::new();
        for (name, &n) in COVERS.iter().zip(&kit.covers) {
            cov.push(if (n as usize) <= reg.covers.len() || count(0, n) == 0 { n } else { install_cover(name, &mut fin) });
        }
        let coral = if (kit.coral as usize) <= reg.covers.len() || count(0, kit.coral) == 0 { kit.coral } else { install_cover(CORAL, &mut fin) };
        Kit { trees, bushes, covers: cov, coral }
    };
    for (&from, &to) in kit.trees.iter().zip(&fin_kit.trees).chain(std::iter::once((&kit.bushes, &fin_kit.bushes))) {
        objects[from as usize] = to;
    }
    for (&from, &to) in kit.covers.iter().zip(&fin_kit.covers).chain(std::iter::once((&kit.coral, &fin_kit.coral))) {
        covers[from as usize] = to;
    }
    let moved = covers.iter().enumerate().any(|(k, &v)| k as u16 != v) || objects.iter().enumerate().any(|(k, &v)| k as u16 != v);
    if moved {
        let tiles = laid.tiles.clone();
        for batch in tiles.chunks(BATCH * 16) {
            edit.warm(batch);
            edit.par_tiles(batch.iter().copied(), everywhere, false, |_, _, tile| {
                for plane in [&mut tile.objects, &mut tile.understory] {
                    if plane.dense().iter().any(|&v| objects.get(v as usize).is_some_and(|&to| to != v)) {
                        for i in 0..TILE_AREA {
                            let v = plane.get(i);
                            plane.set(i, objects.get(v as usize).copied().unwrap_or(v));
                        }
                    }
                }
                if tile.cover.dense().iter().any(|&v| covers.get(v as usize).is_some_and(|&to| to != v)) {
                    for i in 0..TILE_AREA {
                        let v = tile.cover.get(i);
                        tile.cover.set(i, covers.get(v as usize).copied().unwrap_or(v));
                    }
                }
                tile.compact();
            });
            edit.cool(KEEP_HOT);
        }
    }
    for (k, plane) in used.iter().enumerate() {
        for (n, c) in plane.iter().enumerate() {
            let c = c.load(Ordering::Relaxed);
            if c == 0 || n == 0 {
                continue;
            }
            let name = if k == 0 { all.covers.get(n - 1).map(|d| d.name.clone()) } else { all.object_layers.get(n - 1).map(|d| d.name.clone()) };
            if let Some(name) = name {
                match laid.layers.iter_mut().find(|l| l.0 == name) {
                    Some(l) => l.1 += c,
                    None => laid.layers.push((name, c)),
                }
            }
        }
    }
    laid.layers.sort_by_key(|l| std::cmp::Reverse(l.1));
    if fin != *reg {
        laid.registry = Some(fin);
    }
    laid
}

/// The ores of the map once populated, if they change: the game's for the
/// map's depth, as rich as `settings` asks; a map's own ores kept (made
/// laid, as rich as asked) unless [`Settings::replace`].
pub fn ores(now: &crate::ores::OreSettings, settings: &Settings, min_y: i32) -> Option<crate::ores::OreSettings> {
    if !settings.ores.on {
        return None;
    }
    let richness = settings.ores.density.clamp(0.0, MAX_DENSITY);
    let mut next = if settings.replace || !now.on || now.preset().is_some() { crate::ores::Preset::for_floor(min_y).settings() } else { now.clone() };
    next.on = true;
    next.richness = richness;
    (next != *now).then_some(next)
}

// ------------------------------------------------------------ a preview --

/// What Populate would lay, from a sample of the map's tiles.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Preview {
    /// Columns of the land sampled.
    pub columns: usize,
    /// The shares of them given trees, ground plants and water plants.
    pub trees: f32,
    pub plants: f32,
    pub water: f32,
    /// The layers it would paint, the most painted first.
    pub layers: Vec<String>,
}

/// What one tile of a preview found: columns sampled, with trees, plants
/// and water plants; and the columns of each layer.
type Sampled = ([usize; 4], HashMap<(usize, u16), usize>);

/// What [`lay`] would do, from up to `tiles` of the map's tiles evenly
/// spread, every fourth column read.
pub fn preview(dim: &Dimension, reg: &Registry, rules: &crate::auto::AutoRules, sea: i32, settings: &Settings, area: Option<&Arc<Selection>>, tiles: usize) -> Preview {
    let mut positions: Vec<TilePos> = dim.ground().positions().filter(|p| area.is_none_or(|s| s.tile(*p).is_some())).collect();
    positions.sort_unstable_by_key(|p| (p.z, p.x));
    let step = (positions.len() / tiles.max(1)).max(1);
    let sample: Vec<TilePos> = positions.into_iter().step_by(step).take(tiles.max(1)).collect();
    let mut all = reg.clone();
    let kit = install_all(&mut all);
    let base = crate::auto::base_terrain(dim, reg);
    let reader = Reader::new(rules, reg, sea).with_base(base);
    let chooser = Chooser::new(&reader, rules, reg, sea, settings, kit, dim);
    let locks = Locks::of(reg);
    let found: Vec<Sampled> = sample
        .par_iter()
        .map(|&pos| {
            let mut n = [0usize; 4];
            let mut names = HashMap::new();
            let Some(tile) = dim.ground().view(pos) else { return (n, names) };
            let rect = pos.rect();
            let survey = reader.survey(dim, rect);
            let cells = area.and_then(|s| s.tile(pos));
            let kept = settings.kept(dim, rect);
            for z in (rect.z0..rect.z1).step_by(4) {
                for x in (rect.x0..rect.x1).step_by(4) {
                    let i = local_index(x, z);
                    if cells.is_some_and(|c| !crate::selection::lets(c.get(i), x, z)) {
                        continue;
                    }
                    if kept.as_ref().is_some_and(|k| kept_away(k[i], x, z, settings.seed)) {
                        continue;
                    }
                    n[0] += 1;
                    let want = chooser.choose(&survey, x, z);
                    let wet = survey.facts(x, z).is_some_and(|f| f.depth > 0.0);
                    for (k, now) in [tile.cover.get(i), tile.objects.get(i)].into_iter().enumerate() {
                        let slot = if k == 0 { Slot::Cover } else { Slot::Objects };
                        let v = decide(now, want[k], settings.replace, &locks, slot).unwrap_or(now);
                        if v != 0 && v != LEAVE {
                            n[if k == 1 { 1 } else if wet || v == chooser.kit.covers[CANE as usize] { 3 } else { 2 }] += 1;
                            *names.entry((k, v)).or_default() += 1;
                        }
                    }
                }
            }
            (n, names)
        })
        .collect();
    let mut n = [0usize; 4];
    let mut names: HashMap<(usize, u16), usize> = HashMap::new();
    for (m, found) in found {
        for k in 0..4 {
            n[k] += m[k];
        }
        for (key, c) in found {
            *names.entry(key).or_default() += c;
        }
    }
    let mut names: Vec<((usize, u16), usize)> = names.into_iter().collect();
    names.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let share = |c: usize| if n[0] == 0 { 0.0 } else { c as f32 / n[0] as f32 };
    Preview {
        columns: n[0],
        trees: share(n[1]),
        plants: share(n[2]),
        water: share(n[3]),
        layers: names
            .into_iter()
            .filter_map(|((k, v), _)| if k == 0 { all.cover(v).map(|c| c.name.clone()) } else { all.object_layer(v).map(|l| l.name.clone()) })
            .collect(),
    }
}

// ------------------------------------------------------------ villages --

/// Where a village would stand: the middle of its square, its side, and
/// the game's theme of its biome (`Plains`, `Desert`, `Savanna`, `Taiga`,
/// `Snowy`).
#[derive(Debug, Clone, PartialEq)]
pub struct Site {
    pub centre: (i32, i32),
    pub side: i32,
    pub theme: &'static str,
    /// Its village's seed.
    pub seed: u64,
}

/// The side of a village's square, as the village brush's medium size.
pub const VILLAGE_SIDE: i32 = 192;
/// The game's villages: one in each square of 34 chunks, at least 8
/// chunks from the next one's.
const VILLAGE_SPACING: f32 = 544.0;

/// The game's theme of a village in biome `id`, if villages grow there.
pub fn village_theme(id: &str) -> Option<&'static str> {
    Some(match id.strip_prefix("minecraft:").unwrap_or(id) {
        "plains" | "sunflower_plains" | "meadow" => "Plains",
        "desert" => "Desert",
        "savanna" | "savanna_plateau" => "Savanna",
        "taiga" => "Taiga",
        "snowy_plains" => "Snowy",
        _ => return None,
    })
}

/// The sites the game would choose for villages over the map — within
/// `area` when given —: one in each square of the game's spacing (closer
/// together for a density over 1), on flat dry land, in a biome villages
/// grow in, clear of the structures standing.
pub fn village_sites(dim: &Dimension, reg: &Registry, rules: &crate::auto::AutoRules, sea: i32, settings: &Settings, area: Option<&Arc<Selection>>) -> Vec<Site> {
    if !settings.villages.on || settings.villages.density <= 0.0 {
        return Vec::new();
    }
    let Some((lo, hi)) = dim.bounds() else { return Vec::new() };
    let map = BlockRect::new(lo.x * TILE_SIZE, lo.z * TILE_SIZE, (hi.x + 1) * TILE_SIZE, (hi.z + 1) * TILE_SIZE);
    let bounds = area.and_then(|a| a.bounds()).map_or(map, |b| BlockRect::new(b.x0.max(map.x0), b.z0.max(map.z0), b.x1.min(map.x1), b.z1.min(map.z1)));
    let spacing = (VILLAGE_SPACING / settings.villages.density.clamp(0.1, MAX_DENSITY).sqrt()).clamp(VILLAGE_SIDE as f32 * 1.25, 4096.0) as i32;
    let free = spacing - VILLAGE_SIDE;
    let base = crate::auto::base_terrain(dim, reg);
    let reader = Reader::new(rules, reg, sea).with_base(base);
    let taken: Vec<BlockRect> = dim.structures.iter().map(|s| BlockRect::new(s.min[0] - 16, s.min[2] - 16, s.max[0] + 17, s.max[2] + 17)).collect();
    let cells: Vec<(i32, i32)> = (bounds.z0.div_euclid(spacing)..=(bounds.z1 - 1).div_euclid(spacing)).flat_map(|cz| (bounds.x0.div_euclid(spacing)..=(bounds.x1 - 1).div_euclid(spacing)).map(move |cx| (cx, cz))).collect();
    let mut sites: Vec<Site> = cells
        .par_iter()
        .filter_map(|&(cx, cz)| {
            let cell_seed = settings.seed ^ (cx as u32 as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ (cz as u32 as u64).wrapping_mul(0xc2b2_ae3d_27d4_eb4f);
            for attempt in 0..6u64 {
                let ox = (grain(cell_seed, cx, cz, 100 + attempt * 2) * free.max(1) as f32) as i32;
                let oz = (grain(cell_seed, cx, cz, 101 + attempt * 2) * free.max(1) as f32) as i32;
                let (x0, z0) = (cx * spacing + ox, cz * spacing + oz);
                let square = BlockRect::new(x0, z0, x0 + VILLAGE_SIDE, z0 + VILLAGE_SIDE);
                if square.x0 < bounds.x0 || square.z0 < bounds.z0 || square.x1 > bounds.x1 || square.z1 > bounds.z1 || taken.iter().any(|t| t.x0 < square.x1 && square.x0 < t.x1 && t.z0 < square.z1 && square.z0 < t.z1) {
                    continue;
                }
                if let Some(theme) = site_fits(dim, reg, &reader, square, area) {
                    let centre = (x0 + VILLAGE_SIDE / 2, z0 + VILLAGE_SIDE / 2);
                    return Some(Site { centre, side: VILLAGE_SIDE, theme, seed: cell_seed.wrapping_add(attempt) & 0xffff_ffff });
                }
            }
            None
        })
        .collect();
    sites.sort_by_key(|s| (s.centre.1, s.centre.0));
    sites
}

/// Whether a village fits in `square`: in the area, on dry land flat
/// enough, in a biome villages grow in; its theme if it does.
fn site_fits(dim: &Dimension, reg: &Registry, reader: &Reader, square: BlockRect, area: Option<&Arc<Selection>>) -> Option<&'static str> {
    // Nine by nine points of the square, tile by tile, each tile read once.
    const N: i32 = 9;
    let points: Vec<(i32, i32)> = (0..N).flat_map(|j| (0..N).map(move |i| (square.x0 + 8 + i * (square.width() - 16) / (N - 1), square.z0 + 8 + j * (square.depth() - 16) / (N - 1)))).collect();
    if let Some(a) = area
        && points.iter().filter(|&&(x, z)| crate::selection::lets(a.get(x, z), x, z)).count() < points.len() * 95 / 100
    {
        return None;
    }
    let mut by_tile: HashMap<TilePos, Vec<(i32, i32)>> = HashMap::new();
    for &(x, z) in &points {
        by_tile.entry(TilePos::new(x.div_euclid(TILE_SIZE), z.div_euclid(TILE_SIZE))).or_default().push((x, z));
    }
    let mut heights = Vec::with_capacity(points.len());
    let mut wet = 0;
    for (pos, pts) in by_tile {
        let tile = dim.ground().view(pos)?;
        for (x, z) in pts {
            let i = local_index(x, z);
            let top = tile.top.get(i);
            let fluid = tile.fluid.get(i);
            if fluid != crate::tile::NO_FLUID && fluid as f32 > top {
                wet += 1;
            }
            heights.push(top);
        }
    }
    if wet * 20 > points.len() {
        return None;
    }
    heights.sort_unstable_by(f32::total_cmp);
    let (p10, p90) = (heights[heights.len() / 10], heights[heights.len() * 9 / 10]);
    if p90 - p10 > 10.0 {
        return None;
    }
    // The biome at its middle, as the land calls for it.
    let (cx, cz) = ((square.x0 + square.x1) / 2, (square.z0 + square.z1) / 2);
    let survey = reader.survey(dim, BlockRect::new(cx - 8, cz - 8, cx + 8, cz + 8));
    let mut themes: HashMap<&'static str, usize> = HashMap::new();
    for (x, z) in [(cx, cz), (cx - 6, cz - 6), (cx + 6, cz - 6), (cx - 6, cz + 6), (cx + 6, cz + 6)] {
        let f = survey.facts(x, z)?;
        let biome = if f.biome != 0 { Some(crate::registry::BiomeId(f.biome)) } else { reader.biome(&survey, x, z) };
        if let Some(theme) = biome.and_then(|b| reg.biomes.get(b.0 as usize)).map(|b| b.id.as_str()).and_then(village_theme) {
            *themes.entry(theme).or_default() += 1;
        }
    }
    themes.into_iter().filter(|t| t.1 >= 3).max_by_key(|t| (t.1, t.0)).map(|t| t.0)
}

#[cfg(test)]
mod tests;
