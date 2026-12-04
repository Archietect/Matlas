//! A schematic (a Workshop package's or the user's own) placed with the
//! Structure tool as the game's structures are: centred on the column
//! clicked, turned, its bottom layer set into the ground, the land under
//! it levelled first if asked.

use crate::build::Builder;
use crate::geom::BBox;
use crate::ground::Ground;
use crate::vanilla::{Adapted, Built};
use massif_core::objects::{ObjectDef, transform_state};
use std::collections::HashMap;

/// How far round its footprint the land slopes to the levelled floor.
const MARGIN: i32 = 3;

/// Where block `(x, z)` of `def` lands, turned `turn` quarter turns about
/// the middle of its footprint, that middle at column `(0, 0)`.
fn turned(def: &ObjectDef, x: i32, z: i32, turn: u8) -> (i32, i32) {
    let (cx, cz) = (def.size[0] as i32 / 2, def.size[2] as i32 / 2);
    massif_core::objects::turn_xz(x - cx, z - cz, turn)
}

/// The box `def` takes, turned, about column `(0, 0)`, its bottom layer at
/// height 0.
pub fn footprint(def: &ObjectDef, turn: u8) -> BBox {
    let [w, h, l] = def.size.map(|v| v as i32 - 1);
    let (a, b) = (turned(def, 0, 0, turn), turned(def, w.max(0), l.max(0), turn));
    BBox::new([a.0, 0, a.1], [b.0, h.max(0), b.1])
}

/// The floor the schematic stands on: the height most of the columns of
/// its footprint have (the first free block above the ground).
fn floor_under(ground: &dyn Ground, b: &BBox, at: [i32; 2]) -> i32 {
    let mut counts: HashMap<i32, u32> = HashMap::new();
    for z in b.min[2]..=b.max[2] {
        for x in b.min[0]..=b.max[0] {
            *counts.entry(ground.floor(at[0] + x, at[1] + z)).or_default() += 1;
        }
    }
    counts.into_iter().max_by_key(|&(h, n)| (n, h)).map_or_else(|| ground.floor(at[0], at[1]), |(h, _)| h)
}

/// Build `def` centred on column `at`, turned `turn` quarter turns: its
/// bottom layer goes in the top block of the ground, so that a foundation
/// sits flush; with `flatten`, the land under it is levelled to the floor
/// most of it stands on, sloping back over a few blocks round it.
#[allow(clippy::too_many_arguments)]
pub fn build(def: &ObjectDef, ground: &dyn Ground, at: [i32; 2], turn: u8, flatten: bool, id: u32, seed: u64, data_version: i32) -> Result<Built, String> {
    let fp = footprint(def, turn);
    let floor = floor_under(ground, &fp, at);
    let mut heights = HashMap::new();
    if flatten {
        for z in fp.min[2] - MARGIN..=fp.max[2] + MARGIN {
            for x in fp.min[0] - MARGIN..=fp.max[0] + MARGIN {
                let dx = (fp.min[0] - x).max(x - fp.max[0]).max(0);
                let dz = (fp.min[2] - z).max(z - fp.max[2]).max(0);
                let d = ((dx * dx + dz * dz) as f32).sqrt();
                let w = 1.0 - d / (MARGIN as f32 + 1.0);
                if w <= 0.0 {
                    continue;
                }
                let (wx, wz) = (at[0] + x, at[1] + z);
                let here = ground.floor(wx, wz);
                let h = if d <= 0.0 { floor } else { (here as f32 + (floor - here) as f32 * w).round() as i32 };
                if h != here {
                    heights.insert((wx, wz), h);
                }
            }
        }
    }
    let adapted = Adapted { inner: ground, heights };
    let mut b = Builder::new(&adapted, seed);
    let [w, h, l] = def.size.map(|v| v as i32);
    let states: Vec<String> = def.palette.iter().map(|s| transform_state(s, turn, false)).collect();
    for y in 0..h {
        for z in 0..l {
            for x in 0..w {
                let k = def.blocks[(x + z * w + y * w * l) as usize] as usize;
                if k == 0 || k >= states.len() {
                    continue;
                }
                let (tx, tz) = turned(def, x, z, turn);
                b.set([at[0] + tx, floor - 1 + y, at[1] + tz], &states[k], None);
            }
        }
    }
    let name = if def.name.is_empty() { "Schematic" } else { &def.name };
    let s = b.finish(id, name, "", false, data_version);
    if s.sections.is_empty() {
        return Err(format!("{name} has no blocks"));
    }
    Ok(Built { structure: s, heights: adapted.heights, unknown: Vec::new() })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ground::Flat;

    #[test]
    fn a_schematic_stands_on_the_land_turned_about_its_middle() {
        // 3 wide, 2 high, 5 long: a floor of stone, a log at one end.
        let mut blocks = vec![0u16; 30];
        for b in blocks.iter_mut().take(15) {
            *b = 1;
        }
        blocks[15] = 2;
        let def = ObjectDef::new("Hut", [3, 2, 5], vec!["minecraft:air".into(), "minecraft:stone".into(), "minecraft:oak_log[axis=z]".into()], blocks);
        let ground = Flat { height: 64, water: None };
        let built = build(&def, &ground, [100, 200], 1, true, 7, 1, 4671).unwrap();
        let s = &built.structure;
        assert_eq!(s.id, 7);
        assert_eq!(s.name, "Hut");
        // A quarter turn: 5 across, 3 long; the stone in the ground's top
        // block, the log above it, turned to run along x.
        assert_eq!((s.max[0] - s.min[0] + 1, s.max[2] - s.min[2] + 1), (5, 3));
        assert_eq!((s.min[1], s.max[1]), (63, 64));
        assert!(s.palette.iter().any(|p| p == "minecraft:oak_log[axis=x]"));
        assert!(built.heights.is_empty(), "flat land needs no levelling");
        assert_eq!(footprint(&def, 1).span(0), 5);
    }
}
