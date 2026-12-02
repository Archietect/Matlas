//! The real blocks colour palettes lay: each palette of a colour node
//! (SatMap) names Minecraft blocks for its zones, and its Terrain output
//! gives each column one of them. A block that is no terrain of the world
//! yet is given a terrain id of its own above [`PENDING`], which Apply
//! turns into a terrain of the world made of that block
//! ([`resolve_pending`]).

use super::{Field, Outputs};
use crate::TerrainId;
use crate::registry::{BiomeDef, Registry, Stratum, TerrainDef};
use std::sync::Arc;

/// Terrain ids from here up stand for the block of [`MATERIALS`] at
/// `id - PENDING`, not yet a terrain of the world.
pub const PENDING: u16 = 0xF000;

/// A block palettes lay: its id, the colour it is shown in before the
/// game's own is known (sRGB), and the biome it suggests where the map's
/// biome is left automatic.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Material {
    pub block: &'static str,
    pub name: &'static str,
    pub color: [u8; 3],
    pub biome: Option<&'static str>,
}

const fn m(block: &'static str, name: &'static str, color: [u8; 3], biome: Option<&'static str>) -> Material {
    Material { block, name, color, biome }
}

const BADLANDS: Option<&str> = Some("minecraft:badlands");
const DESERT: Option<&str> = Some("minecraft:desert");

/// Every block a palette lays. Only ever added to at the end: the pending
/// ids of graphs being made are their places in it.
pub static MATERIALS: &[Material] = &[
    m("minecraft:grass_block", "Grass Block", [104, 156, 64], None),
    m("minecraft:dirt", "Dirt", [134, 96, 67], None),
    m("minecraft:coarse_dirt", "Coarse Dirt", [119, 85, 59], None),
    m("minecraft:podzol", "Podzol", [91, 63, 24], None),
    m("minecraft:moss_block", "Moss Block", [89, 109, 45], None),
    m("minecraft:mud", "Mud", [60, 57, 61], None),
    m("minecraft:packed_mud", "Packed Mud", [142, 106, 79], None),
    m("minecraft:sand", "Sand", [219, 207, 163], DESERT),
    m("minecraft:red_sand", "Red Sand", [190, 102, 33], BADLANDS),
    m("minecraft:sandstone", "Sandstone", [216, 203, 155], DESERT),
    m("minecraft:red_sandstone", "Red Sandstone", [186, 99, 29], BADLANDS),
    m("minecraft:gravel", "Gravel", [131, 127, 126], None),
    m("minecraft:stone", "Stone", [125, 125, 125], None),
    m("minecraft:andesite", "Andesite", [136, 136, 136], None),
    m("minecraft:diorite", "Diorite", [188, 188, 188], None),
    m("minecraft:granite", "Granite", [149, 103, 85], None),
    m("minecraft:tuff", "Tuff", [108, 109, 102], None),
    m("minecraft:calcite", "Calcite", [223, 224, 220], None),
    m("minecraft:smooth_basalt", "Smooth Basalt", [72, 72, 78], None),
    m("minecraft:basalt", "Basalt", [80, 81, 86], None),
    m("minecraft:blackstone", "Blackstone", [42, 36, 41], None),
    m("minecraft:snow_block", "Snow Block", [249, 254, 254], None),
    m("minecraft:terracotta", "Terracotta", [152, 94, 67], BADLANDS),
    m("minecraft:white_terracotta", "White Terracotta", [209, 178, 161], BADLANDS),
    m("minecraft:orange_terracotta", "Orange Terracotta", [161, 83, 37], BADLANDS),
    m("minecraft:yellow_terracotta", "Yellow Terracotta", [186, 133, 35], BADLANDS),
    m("minecraft:red_terracotta", "Red Terracotta", [143, 61, 46], BADLANDS),
    m("minecraft:brown_terracotta", "Brown Terracotta", [77, 51, 35], BADLANDS),
    m("minecraft:light_gray_terracotta", "Light Gray Terracotta", [135, 106, 97], BADLANDS),
    m("minecraft:dripstone_block", "Dripstone Block", [134, 107, 92], None),
    m("minecraft:cobblestone", "Cobblestone", [127, 127, 127], None),
    m("minecraft:deepslate", "Deepslate", [80, 80, 82], None),
    m("minecraft:ice", "Ice", [145, 183, 253], None),
    m("minecraft:packed_ice", "Packed Ice", [141, 180, 250], None),
    m("minecraft:blue_ice", "Blue Ice", [116, 167, 253], None),
    m("minecraft:mossy_cobblestone", "Mossy Cobblestone", [110, 118, 94], None),
];

/// The pending id of `block` (a Minecraft id), if palettes lay it.
pub fn pending(block: &str) -> Option<u16> {
    MATERIALS.iter().position(|m| m.block == block).map(|k| PENDING + k as u16)
}

/// The block a pending id stands for.
pub fn material(id: u16) -> Option<&'static Material> {
    id.checked_sub(PENDING).and_then(|k| MATERIALS.get(k as usize))
}

/// Whether a build lays blocks not yet terrains of the world.
pub fn has_pending(outputs: &Outputs) -> bool {
    outputs.terrains.iter().any(|(t, _)| t.0 >= PENDING)
}

/// Turns the pending ids of `outputs`' terrains into terrains of the world,
/// `make` giving each block's (made the first time). Masks of blocks that
/// become the same terrain are merged.
pub fn resolve_pending(outputs: &mut Outputs, mut make: impl FnMut(&'static Material) -> TerrainId) {
    if !has_pending(outputs) {
        return;
    }
    let mut merged: Vec<(TerrainId, Arc<Field>)> = Vec::with_capacity(outputs.terrains.len());
    for (t, mask) in std::mem::take(&mut outputs.terrains) {
        let id = match material(t.0) {
            Some(m) => make(m),
            None => t,
        };
        match merged.iter_mut().find(|(o, _)| *o == id) {
            Some((_, have)) => {
                let both: Vec<f32> = have.data.iter().zip(&mask.data).map(|(a, b)| a.max(*b)).collect();
                *have = Arc::new(Field { n: have.n, data: both });
            }
            None => merged.push((id, mask)),
        }
    }
    outputs.terrains = merged;
}

/// The group of the terrains made of one block.
pub const BLOCK_GROUP: &str = "Blocks";

/// The terrain of `reg` made of `m`'s block alone, made (in the Blocks
/// group, in the material's colour) when there is none: for a world
/// without the game's block list at hand ([`suggest_biome`] after).
pub fn material_terrain(reg: &mut Registry, m: &Material) -> TerrainId {
    let alone = reg.terrains.iter().position(|t| t.strata.len() == 1 && t.strata[0].blocks.len() == 1 && reg.blocks[t.strata[0].blocks[0].0.index()].name() == m.block);
    let t = match alone {
        Some(k) => TerrainId(k as u16),
        None => {
            let block = reg.intern_block(m.block, m.color);
            reg.terrains.push(TerrainDef {
                name: m.name.to_owned(),
                group: BLOCK_GROUP.to_owned(),
                color: m.color,
                strata: vec![Stratum { blocks: vec![(block, 1)], depth: (3, 5), mix: Default::default() }],
                submerged_top: None,
                biome_hint: None,
            });
            TerrainId((reg.terrains.len() - 1) as u16)
        }
    };
    suggest_biome(reg, t, m);
    t
}

/// Gives terrain `t`, made of `m`'s block for a palette, the biome `m`
/// suggests (terracotta the badlands, sand the desert) where the map's
/// biome is left automatic, unless it has one or is a terrain of the
/// world's own (not of the Blocks group).
pub fn suggest_biome(reg: &mut Registry, t: TerrainId, m: &Material) {
    let Some(biome) = m.biome else { return };
    let def = reg.terrain(t);
    if def.biome_hint.is_some() || def.group != BLOCK_GROUP {
        return;
    }
    let b = reg.intern_biome(BiomeDef::of_id(biome));
    reg.terrains[t.0 as usize].biome_hint = Some(b);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pending_ids_name_their_blocks() {
        let id = pending("minecraft:red_terracotta").unwrap();
        assert!(id >= PENDING);
        assert_eq!(material(id).unwrap().block, "minecraft:red_terracotta");
        assert_eq!(material(3), None);
        assert_eq!(pending("minecraft:diamond_block"), None);
        let mut seen = std::collections::HashSet::new();
        assert!(MATERIALS.iter().all(|m| seen.insert(m.block)), "each block once");
    }

    #[test]
    fn pending_terrains_become_the_worlds_merged() {
        let (a, b) = (pending("minecraft:sand").unwrap(), pending("minecraft:red_sand").unwrap());
        let mask = |v: &[f32]| Arc::new(Field { n: 2, data: v.to_vec() });
        let mut out = Outputs { terrains: vec![(TerrainId(4), mask(&[1.0, 0.0, 0.0, 0.0])), (TerrainId(a), mask(&[0.0, 1.0, 0.0, 0.0])), (TerrainId(b), mask(&[0.0, 0.0, 1.0, 1.0]))], ..Default::default() };
        // Sand is terrain 4 already; red sand a new one.
        resolve_pending(&mut out, |m| if m.block == "minecraft:sand" { TerrainId(4) } else { TerrainId(9) });
        assert_eq!(out.terrains.len(), 2);
        assert_eq!(out.terrains[0].0, TerrainId(4));
        assert_eq!(out.terrains[0].1.data, vec![1.0, 1.0, 0.0, 0.0]);
        assert_eq!(out.terrains[1].0, TerrainId(9));
    }

    #[test]
    fn a_material_becomes_a_terrain_once_with_its_biome() {
        let mut reg = Registry::vanilla();
        let m = material(pending("minecraft:orange_terracotta").unwrap()).unwrap();
        let t = material_terrain(&mut reg, m);
        assert_eq!(material_terrain(&mut reg, m), t, "made once");
        let def = reg.terrain(t);
        assert_eq!(def.group, BLOCK_GROUP);
        assert_eq!(reg.biome(def.biome_hint.unwrap()).id, "minecraft:badlands");
    }
}
