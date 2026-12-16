//! The houses of the cells: a building's rooms laid as a timber-framed
//! house — a stone plinth, log posts at its corners and where its cells
//! meet, beams round each storey, an infill of planks or plaster with a
//! window in each cell's face — under a pitched roof of stairs: one over
//! each rectangle of its top cells, its ridge along the longer side, a
//! block of overhang all round, the gables closed. An L or a T of cells
//! takes two roofs, which meet in valleys.

use crate::settlements::{Building, CellKind};
use std::collections::{HashMap, HashSet};

/// The blocks of a house, by what they are to it.
pub struct Style {
    pub plinth: &'static str,
    /// The posts and beams: a log, `axis=` added for the beams.
    pub frame: &'static str,
    pub infill: &'static str,
    pub floor: &'static str,
    /// The roof's stairs, `[facing=…,half=bottom]` added, and its ridge.
    pub roof: &'static str,
    pub ridge: &'static str,
    pub gable: &'static str,
}

/// The style of a building of `wealth` (the Designer's 1–5) drawn by
/// `seed`: spruce or oak roofs over planks or plaster at the first levels,
/// a stone roof over a stone ground floor from the fourth.
pub fn style(wealth: f32, seed: u64) -> Style {
    let rich = wealth >= 3.5;
    let infill = ["minecraft:oak_planks", "minecraft:white_terracotta", "minecraft:spruce_planks", "minecraft:birch_planks"][(seed % 4) as usize];
    let oak = (seed / 4).is_multiple_of(2);
    Style {
        plinth: if rich { "minecraft:stone_bricks" } else { "minecraft:cobblestone" },
        frame: if oak { "minecraft:dark_oak_log" } else { "minecraft:spruce_log" },
        infill: if rich { "minecraft:white_terracotta" } else { infill },
        floor: "minecraft:spruce_planks",
        roof: if rich { "minecraft:deepslate_tile_stairs" } else if oak { "minecraft:oak_stairs" } else { "minecraft:spruce_stairs" },
        ridge: if rich { "minecraft:deepslate_tiles" } else if oak { "minecraft:oak_planks" } else { "minecraft:spruce_planks" },
        gable: if rich { "minecraft:stone_bricks" } else if oak { "minecraft:oak_planks" } else { "minecraft:spruce_planks" },
    }
}

const FACINGS: [&str; 4] = ["north", "east", "south", "west"];

/// The blocks of the rooms of `b` (its other cells are laid apart), from
/// its corner before it is turned, and the door at the front of its first
/// room on the ground.
pub fn rooms(b: &Building) -> Vec<([i32; 3], String)> {
    let (lo, _) = b.cell_bounds();
    let [cw, ch, cd] = b.cell;
    let s = style(b.params.get("wealth").copied().unwrap_or(2.0), b.seed);
    let room: HashSet<[i32; 3]> = b.cells.iter().filter(|c| c.kind == CellKind::Room).map(|c| [c.at[0] - lo[0], c.at[1] - lo[1], c.at[2] - lo[2]]).collect();
    if room.is_empty() {
        return Vec::new();
    }
    let mut out: HashMap<[i32; 3], String> = HashMap::new();
    let cell_of = |x: i32, z: i32| [x.div_euclid(cw), z.div_euclid(cd)];
    let floors: HashSet<i32> = room.iter().map(|c| c[1]).collect();
    for &f in &floors {
        let inside = |x: i32, z: i32| {
            let [a, c] = cell_of(x, z);
            room.contains(&[a, f, c])
        };
        let y0 = f * ch;
        let cols: Vec<[i32; 2]> = room.iter().filter(|c| c[1] == f).flat_map(|c| (0..cw).flat_map(move |x| (0..cd).map(move |z| [c[0] * cw + x, c[2] * cd + z]))).collect();
        for &[x, z] in &cols {
            let out_x = !inside(x - 1, z) || !inside(x + 1, z);
            let out_z = !inside(x, z - 1) || !inside(x, z + 1);
            let diag = [(-1, -1), (1, -1), (-1, 1), (1, 1)].iter().any(|(dx, dz)| !inside(x + dx, z + dz));
            let edge = out_x || out_z;
            // A post at the corners, inner ones too, and where two cells
            // meet along a wall.
            let corner = (out_x && out_z) || (!edge && diag);
            let along = if out_z { x } else { z };
            let post = corner || (edge && along.rem_euclid(cw) == 0);
            let axis = if out_z { "x" } else { "z" };
            let beam = format!("{}[axis={axis}]", s.frame);
            // The floor: the plinth on the ground, a beam round an upper
            // storey.
            let floor = if f == 0 { s.plinth.to_owned() } else if edge { beam.clone() } else { s.floor.to_owned() };
            out.insert([x, y0, z], floor);
            if !(edge || corner) {
                continue;
            }
            for y in 1..ch {
                let state = if post {
                    format!("{}[axis=y]", s.frame)
                } else if y == ch - 1 {
                    beam.clone()
                } else if y == 2 && along.rem_euclid(cw) == cw / 2 {
                    "minecraft:glass_pane".to_owned()
                } else {
                    s.infill.to_owned()
                };
                out.insert([x, y0 + y, z], state);
            }
        }
    }
    // The roof: over each rectangle of the top cells, the largest first.
    let top: Vec<[i32; 3]> = room.iter().filter(|c| !room.contains(&[c[0], c[1] + 1, c[2]])).copied().collect();
    let mut left: HashSet<[i32; 3]> = top.iter().copied().collect();
    let mut rects: Vec<([i32; 3], [i32; 3])> = Vec::new();
    while let Some(&start) = left.iter().min_by_key(|c| (c[1], c[2], c[0])) {
        let f = start[1];
        // As far along x as it goes, then as many rows of that run.
        let mut x1 = start[0];
        while left.contains(&[x1 + 1, f, start[2]]) {
            x1 += 1;
        }
        let mut z1 = start[2];
        while (start[0]..=x1).all(|x| left.contains(&[x, f, z1 + 1])) {
            z1 += 1;
        }
        for x in start[0]..=x1 {
            for z in start[2]..=z1 {
                left.remove(&[x, f, z]);
            }
        }
        rects.push((start, [x1, f, z1]));
    }
    // Each level's roofs as one: each column's height the highest of the
    // roofs of that level over it (an L's two meet in valleys), its
    // gables closed from the walls' top up under it. A lower roof gives
    // way to what stands there already: the walls of a storey above.
    let levels: HashSet<i32> = rects.iter().map(|r| r.0[1]).collect();
    let mut levels: Vec<i32> = levels.into_iter().collect();
    levels.sort_unstable_by(|a, b| b.cmp(a));
    for f in levels {
        let base = (f + 1) * ch - 1;
        let mut height: HashMap<[i32; 2], i32> = HashMap::new();
        let mut gables: Vec<([i32; 2], i32)> = Vec::new();
        for (a, b2) in rects.iter().filter(|r| r.0[1] == f) {
            let (x0, x1, z0, z1) = (a[0] * cw - 1, (b2[0] + 1) * cw, a[2] * cd - 1, (b2[2] + 1) * cd);
            let along_x = x1 - x0 >= z1 - z0;
            for x in x0..=x1 {
                for z in z0..=z1 {
                    let h = if along_x { (z - z0).min(z1 - z) } else { (x - x0).min(x1 - x) };
                    let e = height.entry([x, z]).or_insert(i32::MIN);
                    *e = (*e).max(base + h);
                    let end = if along_x { x == x0 + 1 || x == x1 - 1 } else { z == z0 + 1 || z == z1 - 1 };
                    let within = if along_x { z > z0 && z < z1 } else { x > x0 && x < x1 };
                    if end && within {
                        gables.push(([x, z], base + h));
                    }
                }
            }
        }
        for ([x, z], y) in gables {
            for yy in base + 1..y {
                out.entry([x, yy, z]).or_insert_with(|| s.gable.to_owned());
            }
        }
        for (&[x, z], &y) in &height {
            if out.contains_key(&[x, y, z]) {
                continue;
            }
            // Up the slope: toward the higher neighbour; none, the ridge.
            let up = [(0, -1), (1, 0), (0, 1), (-1, 0)].iter().enumerate().filter_map(|(k, (dx, dz))| height.get(&[x + dx, z + dz]).filter(|h| **h > y).map(|h| (k, *h))).max_by_key(|(_, h)| *h);
            let state = match up {
                Some((k, _)) => format!("{}[facing={},half=bottom]", s.roof, FACINGS[k]),
                None => s.ridge.to_owned(),
            };
            out.insert([x, y, z], state);
        }
    }
    // The door, in the middle of the front of the first room on the
    // ground.
    if let Some(c) = room.iter().filter(|c| c[1] == 0).min_by_key(|c| (c[2], c[0])) {
        let (x, z) = (c[0] * cw + cw / 2, c[2] * cd);
        out.insert([x, 1, z], "minecraft:spruce_door[half=lower,facing=north,hinge=left]".to_owned());
        out.insert([x, 2, z], "minecraft:spruce_door[half=upper,facing=north,hinge=left]".to_owned());
    }
    let mut v: Vec<([i32; 3], String)> = out.into_iter().collect();
    v.sort_by_key(|(p, _)| *p);
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settlements::{BuildingSource, Cell};

    fn house(cells: &[[i32; 3]]) -> Building {
        let mut b = Building::new(1, [0, 64, 0], BuildingSource::Architecture { pack: String::new(), style: "House".into() });
        b.cells = cells.iter().map(|&at| Cell { at, kind: CellKind::Room }).collect();
        b
    }

    #[test]
    fn a_house_has_posts_beams_and_a_pitched_roof() {
        // Two cells along x: 10 × 5 blocks, one storey.
        let b = house(&[[0, 0, 0], [1, 0, 0]]);
        let blocks: HashMap<[i32; 3], String> = rooms(&b).into_iter().collect();
        let at = |x: i32, y: i32, z: i32| blocks.get(&[x, y, z]).map(String::as_str).unwrap_or("");
        assert!(at(0, 2, 0).ends_with("[axis=y]") && at(9, 3, 4).ends_with("[axis=y]"), "corner posts");
        assert!(at(5, 2, 0).ends_with("[axis=y]"), "a post where the cells meet");
        assert_eq!(at(2, 4, 0), "minecraft:spruce_log[axis=x]".replace("spruce", if at(0, 2, 0).contains("dark_oak") { "dark_oak" } else { "spruce" }));
        assert_eq!(at(7, 2, 0), "minecraft:glass_pane");
        assert!(at(2, 1, 0).contains("_door[half=lower"));
        // The roof: its eaves a block out at the wall's top, rising a block
        // for each inward, the ridge along x in the middle.
        assert!(at(3, 4, -1).contains("stairs[facing=south"), "eave over the north wall: {}", at(3, 4, -1));
        assert!(at(3, 5, 0).contains("stairs[facing=south"));
        assert!(at(3, 5, 4).contains("stairs[facing=north"));
        assert!(at(3, 7, 2).contains("planks") || at(3, 7, 2).contains("tiles"), "the ridge: {}", at(3, 7, 2));
        // The gables at its ends, closed under the roof.
        assert!(!at(0, 6, 2).is_empty() && !at(9, 6, 2).is_empty());
        // Nothing of the roof inside the walls' rows.
        assert!((1..4).all(|y| !at(3, y, 0).contains("stairs")));
    }

    #[test]
    fn an_l_takes_two_roofs_and_an_upper_storey_its_own() {
        let b = house(&[[0, 0, 0], [1, 0, 0], [0, 0, 1], [0, 1, 0]]);
        let blocks = rooms(&b);
        let stairs = blocks.iter().filter(|(_, s)| s.contains("stairs")).count();
        assert!(stairs > 40, "{stairs} stairs");
        // The upper storey's floor is a beam round it.
        let beam = blocks.iter().find(|(p, _)| *p == [0, 5, 0]).map(|(_, s)| s.clone()).unwrap();
        assert!(beam.contains("_log[axis="), "{beam}");
        // Its roof is over its own walls, higher than the wing's.
        let top = blocks.iter().filter(|(p, s)| p[0] < 5 && p[2] < 5 && s.contains("stairs")).map(|(p, _)| p[1]).max().unwrap();
        assert!(top >= 10, "{top}");
    }
}
