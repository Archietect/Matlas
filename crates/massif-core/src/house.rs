//! The houses of the cells: a building's rooms laid as a timber-framed
//! house under a roof by the Medieval pack's rules.
//!
//! - Cells side by side share the wall between them, so that a house of n
//!   cells is 4n + 1 blocks across: always odd, its doors, windows and
//!   ridge on a middle column.
//! - A stone plinth, spruce posts at the corners and wherever two cells
//!   meet, beams round each storey, a white infill with a window in the
//!   middle of each cell's face, a door at the front.
//! - Over each rectangle of the top cells, a roof along its longer side:
//!   one spruce eave row a block out, then deepslate tiles up to a slab at
//!   the apex. The roof runs over the gables, and a block out from each a
//!   spruce barge board of stairs stacked bottom and top up the slope, an
//!   upside-down stair facing the house and a slab at its apex. The gables
//!   under it are timber, a spruce post in the middle and the infill round
//!   it. A wing that meets the rest of the house has its ridge away from
//!   it and no gable on that end.

use crate::settlements::{Building, CellKind};
use std::collections::{HashMap, HashSet};

/// The blocks of a house, by what they are to it.
pub struct Style {
    pub plinth: &'static str,
    /// The posts and beams: a log, `axis=` added.
    pub frame: &'static str,
    pub infill: &'static str,
    pub floor: &'static str,
}

/// The roof's blocks, the same for every house: the pack's rule.
const EAVE: &str = "minecraft:spruce_stairs";
const TILES: &str = "minecraft:deepslate_tile_stairs";
const APEX: &str = "minecraft:deepslate_tile_slab[type=bottom]";
const BARGE: &str = "minecraft:spruce_stairs";
const BARGE_APEX: &str = "minecraft:spruce_slab[type=bottom]";

/// The style of a building of `wealth` (the Designer's 1–5) drawn by
/// `seed`: spruce frames over white plaster or planks at the first levels,
/// a stone ground floor from the fourth.
pub fn style(wealth: f32, seed: u64) -> Style {
    let rich = wealth >= 3.5;
    let infill = ["minecraft:calcite", "minecraft:calcite", "minecraft:birch_planks", "minecraft:calcite"][(seed % 4) as usize];
    Style {
        plinth: if rich { "minecraft:stone_bricks" } else { "minecraft:cobblestone" },
        frame: if (seed / 4) % 3 == 2 { "minecraft:dark_oak_log" } else { "minecraft:spruce_log" },
        infill,
        floor: "minecraft:spruce_planks",
    }
}

const FACINGS: [&str; 4] = ["north", "east", "south", "west"];

/// The blocks of the rooms of `b` (its other cells are laid apart), from
/// its corner before it is turned, and the door at the front of its first
/// room on the ground. `b.cell` is a cell's size, walls included: cells
/// side by side are `cell - 1` apart, sharing a wall.
pub fn rooms(b: &Building) -> Vec<([i32; 3], String)> {
    let (lo, _) = b.cell_bounds();
    let [cw, ch, cd] = b.cell;
    let (px, pz) = ((cw - 1).max(1), (cd - 1).max(1));
    let s = style(b.params.get("wealth").copied().unwrap_or(2.0), b.seed);
    let room: HashSet<[i32; 3]> = b.cells.iter().filter(|c| c.kind == CellKind::Room).map(|c| [c.at[0] - lo[0], c.at[1] - lo[1], c.at[2] - lo[2]]).collect();
    if room.is_empty() {
        return Vec::new();
    }
    let mut out: HashMap<[i32; 3], String> = HashMap::new();
    let floors: HashSet<i32> = room.iter().map(|c| c[1]).collect();
    for &f in &floors {
        // The columns of a floor: each cell's, shared walls included.
        let cols: HashSet<[i32; 2]> = room.iter().filter(|c| c[1] == f).flat_map(|c| (0..cw).flat_map(move |x| (0..cd).map(move |z| [c[0] * px + x, c[2] * pz + z]))).collect();
        let inside = |x: i32, z: i32| cols.contains(&[x, z]);
        let y0 = f * ch;
        for &[x, z] in &cols {
            let out_x = !inside(x - 1, z) || !inside(x + 1, z);
            let out_z = !inside(x, z - 1) || !inside(x, z + 1);
            let diag = [(-1, -1), (1, -1), (-1, 1), (1, 1)].iter().any(|(dx, dz)| !inside(x + dx, z + dz));
            let edge = out_x || out_z;
            // A post at the corners (inner ones too) and where two cells
            // meet along a wall.
            let corner = (out_x && out_z) || (!edge && diag);
            let along = if out_z { x } else { z };
            let pitch = if out_z { px } else { pz };
            let post = corner || (edge && along.rem_euclid(pitch) == 0);
            let axis = if out_z { "x" } else { "z" };
            let beam = format!("{}[axis={axis}]", s.frame);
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
                } else if y == 2 && along.rem_euclid(pitch) == pitch / 2 {
                    "minecraft:glass_pane".to_owned()
                } else if f == 0 && b.params.get("wealth").copied().unwrap_or(2.0) >= 3.5 {
                    s.plinth.to_owned()
                } else {
                    s.infill.to_owned()
                };
                out.insert([x, y0 + y, z], state);
            }
        }
    }
    // The door, in the middle of the front of the first room on the
    // ground: before the roofs, which give way to it.
    if let Some(c) = room.iter().filter(|c| c[1] == 0).min_by_key(|c| (c[2], c[0])) {
        let (x, z) = (c[0] * px + px / 2, c[2] * pz);
        out.insert([x, 1, z], "minecraft:spruce_door[half=lower,facing=north,hinge=left]".to_owned());
        out.insert([x, 2, z], "minecraft:spruce_door[half=upper,facing=north,hinge=left]".to_owned());
    }
    // The roofs: over each rectangle of the top cells, the largest first.
    let top: HashSet<[i32; 3]> = room.iter().filter(|c| !room.contains(&[c[0], c[1] + 1, c[2]])).copied().collect();
    let mut rects = rectangles(&top);
    rects.sort_by_key(|(a, b2)| (-a[1], -((b2[0] - a[0] + 1) * (b2[2] - a[2] + 1))));
    for (a, b2) in rects {
        let f = a[1];
        // The rest of the house round it: cells beside it at its level or
        // above, which a roof's end must not stand in.
        let other = |x: i32, z: i32| (f..f + 8).any(|y| room.contains(&[x, y, z])) && !(a[0] <= x && x <= b2[0] && a[2] <= z && z <= b2[2] && top.contains(&[x, f, z]));
        let west = (a[2]..=b2[2]).any(|z| other(a[0] - 1, z));
        let east = (a[2]..=b2[2]).any(|z| other(b2[0] + 1, z));
        let north = (a[0]..=b2[0]).any(|x| other(x, a[2] - 1));
        let south = (a[0]..=b2[0]).any(|x| other(x, b2[2] + 1));
        let (across, deep) = (b2[0] - a[0] + 1, b2[2] - a[2] + 1);
        // The ridge along the longer side; a wing's away from what it meets.
        let along_z = if (north || south) && !(west || east) {
            true
        } else if (west || east) && !(north || south) {
            false
        } else {
            deep > across
        };
        let (x0, x1, z0, z1) = (a[0] * px, (b2[0] + 1) * px, a[2] * pz, (b2[2] + 1) * pz);
        let ytop = (f + 1) * ch - 1;
        let ends = if along_z { [!north, !south] } else { [!west, !east] };
        roof(&mut out, (x0, x1, z0, z1), ytop, along_z, ends, &s);
    }
    let mut v: Vec<([i32; 3], String)> = out.into_iter().collect();
    v.sort_by_key(|(p, _)| *p);
    v
}

/// The top cells as rectangles: from the lowest, along x as far as each
/// goes, then as many rows of that run.
fn rectangles(top: &HashSet<[i32; 3]>) -> Vec<([i32; 3], [i32; 3])> {
    let mut left = top.clone();
    let mut rects = Vec::new();
    while let Some(&start) = left.iter().min_by_key(|c| (c[1], c[2], c[0])) {
        let f = start[1];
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
    rects
}

/// A roof over walls `x0..=x1`, `z0..=z1` whose top row is `ytop`, its
/// ridge along z (else x): an eave row of spruce a block out, then
/// deepslate tiles rising a block for each inward, a slab at the apex (the
/// width odd, the apex one row). It runs to the gable walls, and at each
/// end of the ridge `ends` asks for, a block out, a barge board of spruce
/// stairs (bottom up the slope, an upside-down one under each, an
/// upside-down stair under the apex's slab) over a timber gable: a spruce
/// post in the middle, the infill round it. What stands already (a storey
/// above, the door) is left as it is.
fn roof(out: &mut HashMap<[i32; 3], String>, (x0, x1, z0, z1): (i32, i32, i32, i32), ytop: i32, along_z: bool, ends: [bool; 2], s: &Style) {
    // In the roof's own frame: `u` across the slope, `v` along the ridge.
    let (u0, u1, v0, v1) = if along_z { (x0, x1, z0, z1) } else { (z0, z1, x0, x1) };
    let at = |u: i32, y: i32, v: i32| if along_z { [u, y, v] } else { [v, y, u] };
    // Facings in the roof's frame: up the slope from the low side (u0),
    // from the high side (u1), and out of each end (v0, v1).
    let (up_lo, up_hi, out_v0, out_v1) = if along_z { (1, 3, 0, 2) } else { (2, 0, 3, 1) };
    let mid = (u0 + u1) / 2;
    let mut put = |p: [i32; 3], state: String| {
        out.entry(p).or_insert(state);
    };
    for k in 0..64 {
        let (ul, ur, y) = (u0 - 1 + k, u1 + 1 - k, ytop + k);
        if ul > ur {
            break;
        }
        let m = if k == 0 { EAVE } else { TILES };
        for v in v0..=v1 {
            if ul == ur {
                put(at(ul, y, v), APEX.to_owned());
            } else {
                put(at(ul, y, v), format!("{m}[facing={},half=bottom]", FACINGS[up_lo]));
                put(at(ur, y, v), format!("{m}[facing={},half=bottom]", FACINGS[up_hi]));
            }
        }
        for (end, (vg, vb, outward)) in [(v0, v0 - 1, out_v0), (v1, v1 + 1, out_v1)].into_iter().enumerate() {
            if !ends[end] {
                continue;
            }
            let inward = FACINGS[(outward + 2) % 4];
            if ul == ur {
                put(at(ul, y, vb), BARGE_APEX.to_owned());
                put(at(ul, y - 1, vb), format!("{BARGE}[facing={inward},half=top]"));
            } else {
                put(at(ul, y, vb), format!("{BARGE}[facing={},half=bottom]", FACINGS[up_lo]));
                put(at(ul, y - 1, vb), format!("{BARGE}[facing={},half=top]", FACINGS[up_hi]));
                put(at(ur, y, vb), format!("{BARGE}[facing={},half=bottom]", FACINGS[up_hi]));
                put(at(ur, y - 1, vb), format!("{BARGE}[facing={},half=top]", FACINGS[up_lo]));
            }
            // The timber gable under this row of the roof.
            if y > ytop {
                for u in (ul + 1).max(u0)..=(ur - 1).min(u1) {
                    let block = if u == mid { format!("{}[axis=y]", s.frame) } else { s.infill.to_owned() };
                    put(at(u, y, vg), block);
                }
            }
        }
    }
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
    fn cells_share_their_walls_and_the_roof_follows_the_pack_s_rules() {
        // Two cells along x: 9 × 5 blocks, one storey, the ridge along x.
        let b = house(&[[0, 0, 0], [1, 0, 0]]);
        assert_eq!(b.size(), [9, 5, 5]);
        let blocks: HashMap<[i32; 3], String> = rooms(&b).into_iter().collect();
        let at = |x: i32, y: i32, z: i32| blocks.get(&[x, y, z]).map(String::as_str).unwrap_or("");
        assert!(at(0, 2, 0).ends_with("_log[axis=y]") && at(8, 3, 4).ends_with("_log[axis=y]"), "corner posts");
        assert!(at(4, 2, 0).ends_with("_log[axis=y]"), "a post on the shared wall");
        assert_eq!(at(2, 2, 4), "minecraft:glass_pane", "a window in the middle of each cell's face");
        assert!(at(2, 1, 0).contains("_door[half=lower"), "the door on the middle column");
        // The eave row of spruce, a block out at the walls' top; then tiles.
        assert_eq!(at(3, 4, -1), "minecraft:spruce_stairs[facing=south,half=bottom]");
        assert_eq!(at(3, 5, 0), "minecraft:deepslate_tile_stairs[facing=south,half=bottom]");
        assert_eq!(at(3, 5, 4), "minecraft:deepslate_tile_stairs[facing=north,half=bottom]");
        // An odd width: one apex row, a slab.
        assert_eq!(at(3, 7, 2), "minecraft:deepslate_tile_slab[type=bottom]");
        // The barge boards a block out from the gables: stairs stacked
        // bottom over top, a slab over an upside-down stair at the apex.
        assert_eq!(at(-1, 5, 0), "minecraft:spruce_stairs[facing=south,half=bottom]");
        assert_eq!(at(-1, 4, 0), "minecraft:spruce_stairs[facing=north,half=top]");
        assert_eq!(at(-1, 7, 2), "minecraft:spruce_slab[type=bottom]");
        assert_eq!(at(-1, 6, 2), "minecraft:spruce_stairs[facing=east,half=top]");
        assert_eq!(at(9, 6, 2), "minecraft:spruce_stairs[facing=west,half=top]");
        // The timber gable: a post in the middle, the infill round it, no
        // stone.
        assert!(at(0, 5, 2).ends_with("_log[axis=y]"), "{}", at(0, 5, 2));
        assert!(!at(0, 5, 1).is_empty() && !at(0, 5, 1).contains("stone"));
        assert!(blocks.values().all(|s| !s.contains("stone_brick_stairs")));
    }

    #[test]
    fn a_wing_meets_the_house_with_its_ridge_away_from_it() {
        // An L: two cells along x, a wing south of the first; a storey over
        // the main part.
        let b = house(&[[0, 0, 0], [1, 0, 0], [0, 0, 1], [0, 1, 0], [1, 1, 0]]);
        let blocks: HashMap<[i32; 3], String> = rooms(&b).into_iter().collect();
        let at = |x: i32, y: i32, z: i32| blocks.get(&[x, y, z]).map(String::as_str).unwrap_or("");
        // The wing (x 0..4, z 4..8) has its ridge along z, away from the
        // house: its slopes face east and west, a barge board at its south
        // end, none against the house.
        assert!(at(-1, 4, 6).contains("spruce_stairs[facing=east"), "{}", at(-1, 4, 6));
        assert_eq!(at(2, 7, 9), "minecraft:spruce_slab[type=bottom]");
        assert!(!at(2, 7, 3).contains("spruce_slab"), "no barge board in the house: {}", at(2, 7, 3));
        // The upper storey's floor is a beam round it, its roof over it.
        assert!(at(0, 5, 0).contains("_log[axis="));
        let top = blocks.iter().filter(|(p, s)| p[2] <= 4 && s.contains("deepslate")).map(|(p, _)| p[1]).max().unwrap();
        assert!(top >= 11, "{top}");
    }
}
