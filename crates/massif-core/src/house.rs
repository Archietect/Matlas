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
    /// The stone of the plinth and the ground floor, a mix drawn block by
    /// block; and that of their corners and round the door.
    pub stone: [&'static str; 4],
    pub corner_stone: &'static str,
    /// The whole ground floor of stone (wealth 2), else a plinth two
    /// blocks high under the timber (wealth 1).
    pub stone_ground: bool,
    /// The posts and beams: a log, `axis=` added.
    pub frame: &'static str,
    pub infill: &'static str,
    pub floor: &'static str,
    /// The roof's tiles: stairs, the apex's slab and a whole block (the
    /// courses and the ridge's sides); deepslate on a rich house, oak on
    /// the others.
    pub tiles: &'static str,
    pub apex: &'static str,
    pub tile_block: &'static str,
}

/// The roof's blocks, the same for every house: the pack's rule.
const EAVE: &str = "minecraft:spruce_stairs";
const BARGE: &str = "minecraft:spruce_stairs";
const BARGE_APEX: &str = "minecraft:spruce_slab[type=bottom]";
/// The stone foot of a post.
const WALL_FOOT: &str = "minecraft:stone_brick_wall[east=none,north=none,south=none,up=true,waterlogged=false,west=none]";

/// The style of a building of `wealth` (the Designer's 1–5: under 2.5 the
/// pack's wealth 1, from 2.5 its wealth 2) drawn by `seed`. Wealth 1: a
/// plinth of cobblestone (a little mossy cobblestone and andesite) two
/// blocks high under the timber; wealth 2: a ground floor of stone bricks
/// and polished andesite, chiseled stone at its corners and round the door.
/// Spruce or stripped spruce posts; oak planks between them (calcite one
/// house in four).
pub fn style(wealth: f32, seed: u64) -> Style {
    let rich = wealth >= 2.5;
    let middle = !rich && wealth >= 1.75;
    Style {
        stone: if rich {
            ["minecraft:stone_bricks", "minecraft:stone_bricks", "minecraft:polished_andesite", "minecraft:stone_bricks"]
        } else if middle {
            ["minecraft:stone_bricks", "minecraft:cobblestone", "minecraft:mossy_stone_bricks", "minecraft:stone_bricks"]
        } else {
            ["minecraft:cobblestone", "minecraft:cobblestone", "minecraft:mossy_cobblestone", "minecraft:andesite"]
        },
        corner_stone: if rich { "minecraft:chiseled_stone_bricks" } else { "minecraft:cobblestone" },
        stone_ground: rich,
        tiles: if rich { "minecraft:deepslate_tile_stairs" } else { "minecraft:oak_stairs" },
        apex: if rich { "minecraft:deepslate_tile_slab[type=bottom]" } else { "minecraft:oak_slab[type=bottom]" },
        tile_block: if rich { "minecraft:deepslate_tiles" } else { "minecraft:oak_planks" },
        frame: if seed.is_multiple_of(2) { "minecraft:spruce_log" } else { "minecraft:stripped_spruce_log" },
        infill: if seed % 4 == 3 { "minecraft:calcite" } else { "minecraft:oak_planks" },
        floor: "minecraft:spruce_planks",
    }
}

/// A block of `mix` for column `x`, `z` at `y`: the same each time.
fn pick(mix: &[&'static str; 4], x: i32, y: i32, z: i32, seed: u64) -> &'static str {
    let h = (x as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ (y as u64).wrapping_mul(0xc2b2_ae3d_27d4_eb4f) ^ (z as u64).wrapping_mul(0x1656_67b1_9e37_79f9) ^ seed;
    mix[((h >> 29) % 4) as usize]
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
    // The door's column, in the middle of the front of the first room on
    // the ground; shutters on two houses in three.
    let door_at = room.iter().filter(|c| c[1] == 0).min_by_key(|c| (c[2], c[0])).map(|c| (c[0] * px + px / 2, c[2] * pz));
    let shutters = !(b.seed / 2).is_multiple_of(3);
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
            let floor = if f == 0 { pick(&s.stone, x, y0, z, b.seed).to_owned() } else if edge { beam.clone() } else { s.floor.to_owned() };
            out.insert([x, y0, z], floor);
            if !(edge || corner) {
                continue;
            }
            let window = along.rem_euclid(pitch) == pitch / 2;
            for y in 1..ch {
                // The ground floor's stone: all of it (wealth 2), its corners
                // chiseled; or a plinth row under the timber (wealth 1).
                let stone = f == 0 && y < ch - 1 && (s.stone_ground || y == 1);
                let state = if y == 2 && window && !post {
                    "minecraft:glass_pane".to_owned()
                } else if stone && post && s.stone_ground {
                    s.corner_stone.to_owned()
                } else if stone {
                    pick(&s.stone, x, y0 + y, z, b.seed).to_owned()
                } else if post {
                    format!("{}[axis=y]", s.frame)
                } else if y == ch - 1 {
                    beam.clone()
                } else {
                    s.infill.to_owned()
                };
                out.insert([x, y0 + y, z], state);
            }
            // Before each window, as the game places them against the wall
            // (`facing` away from it): an awning, a trapdoor shut in its
            // top half, level with the window's head; shutters beside it,
            // open flat on the wall; or, under one in four, a flower box.
            if window && !post
                && let Some((dx, dz, facing)) = [(0, -1, "north"), (1, 0, "east"), (0, 1, "south"), (-1, 0, "west")].into_iter().find(|(dx, dz, _)| !inside(x + dx, z + dz))
            {
                let at_door = f == 0 && door_at == Some((x, z));
                if shutters && !at_door {
                    for k in [-1, 1] {
                        out.insert([x + dx + dz.abs() * k, y0 + 2, z + dz + dx.abs() * k], format!("minecraft:spruce_trapdoor[facing={facing},half=bottom,open=true]"));
                    }
                }
                let roll = pick(&[0, 1, 2, 3].map(|k| ["", "", "box", ""][k]), x, f, z, b.seed ^ 0x0062_6f78);
                if !at_door && roll == "box" {
                    out.insert([x + dx, y0 + 1, z + dz], "minecraft:moss_block".to_owned());
                    out.insert([x + dx, y0 + 2, z + dz], pick(&["minecraft:red_tulip", "minecraft:cornflower", "minecraft:poppy", "minecraft:azure_bluet"], x, f + 1, z, b.seed).to_owned());
                } else if !at_door {
                    out.insert([x + dx, y0 + 2, z + dz], format!("minecraft:spruce_trapdoor[facing={facing},half=top,open=false]"));
                }
            }
        }
    }
    // The door, in the middle of the front of the first room on the
    // ground: before the roofs, which give way to it.
    if let Some((x, z)) = door_at {
        out.insert([x, 1, z], "minecraft:spruce_door[half=lower,facing=north,hinge=left]".to_owned());
        out.insert([x, 2, z], "minecraft:spruce_door[half=upper,facing=north,hinge=left]".to_owned());
        // Chiseled stone round the door of a stone ground floor; no awning
        // over it.
        out.remove(&[x, 3, z - 1]);
        if s.stone_ground {
            for p in [[x - 1, 1, z], [x - 1, 2, z], [x + 1, 1, z], [x + 1, 2, z], [x, 3, z]] {
                out.insert(p, s.corner_stone.to_owned());
            }
            // A porch before the door of a richer house: a slab roof on two
            // spruce posts standing on stone feet, and beside it a lantern
            // on a stone foot.
            for dz in 1..=2 {
                for dx in -1..=1 {
                    out.insert([x + dx, 3, z - dz], "minecraft:spruce_slab[type=bottom]".to_owned());
                }
            }
            for dx in [-1, 1] {
                out.insert([x + dx, 1, z - 2], WALL_FOOT.to_owned());
                out.insert([x + dx, 2, z - 2], "minecraft:spruce_fence".to_owned());
            }
            out.insert([x + 2, 1, z - 2], WALL_FOOT.to_owned());
            out.insert([x + 2, 2, z - 2], "minecraft:spruce_fence".to_owned());
            out.insert([x + 2, 3, z - 2], "minecraft:lantern[hanging=false]".to_owned());
        }
    }
    // The roofs: over each rectangle of the top cells, the largest first.
    let top: HashSet<[i32; 3]> = room.iter().filter(|c| !room.contains(&[c[0], c[1] + 1, c[2]])).copied().collect();
    // Those with an end open to the rest of the house after the others:
    // their rows run on into the roofs they meet, the valleys.
    let mut roofs = Vec::new();
    // The largest of several at a level is the main body: its ridge along
    // its longer side, closed at both ends; the others are its wings.
    let rects = rectangles(&top);
    let area = |r: &([i32; 3], [i32; 3])| (r.1[0] - r.0[0] + 1) * (r.1[2] - r.0[2] + 1);
    let main_of = |f: i32| -> Option<([i32; 3], [i32; 3])> {
        let at: Vec<_> = rects.iter().filter(|r| r.0[1] == f).collect();
        if at.len() < 2 { None } else { at.into_iter().max_by_key(|r| (area(r), -r.0[2], -r.0[0])).copied() }
    };
    // A block column under a roof of the top cells at level `f`, eaves
    // included: where a wing's roof may run on to meet it.
    let roofed = |x: i32, z: i32, f: i32| top.iter().any(|c| c[1] == f && x >= c[0] * px - 1 && x <= (c[0] + 1) * px + 1 && z >= c[2] * pz - 1 && z <= (c[2] + 1) * pz + 1);
    for &(a, b2) in &rects {
        let f = a[1];
        let main = main_of(f) == Some((a, b2));
        // The rest of the house round it: cells beside it at its level or
        // above, which a roof's end must not stand in.
        let other = |x: i32, z: i32| (f..f + 8).any(|y| room.contains(&[x, y, z])) && !(a[0] <= x && x <= b2[0] && a[2] <= z && z <= b2[2] && top.contains(&[x, f, z]));
        let west = (a[2]..=b2[2]).any(|z| other(a[0] - 1, z));
        let east = (a[2]..=b2[2]).any(|z| other(b2[0] + 1, z));
        let north = (a[0]..=b2[0]).any(|x| other(x, a[2] - 1));
        let south = (a[0]..=b2[0]).any(|x| other(x, b2[2] + 1));
        let (across, deep) = (b2[0] - a[0] + 1, b2[2] - a[2] + 1);
        // The ridge along the longer side; a wing's away from what it meets.
        let along_z = if main {
            deep > across
        } else if (north || south) && !(west || east) {
            true
        } else if (west || east) && !(north || south) {
            false
        } else {
            deep > across
        };
        let (x0, x1, z0, z1) = (a[0] * px, (b2[0] + 1) * px, a[2] * pz, (b2[2] + 1) * pz);
        let ytop = (f + 1) * ch - 1;
        let ends = if main { [true, true] } else if along_z { [!north, !south] } else { [!west, !east] };
        roofs.push(((x0, x1, z0, z1), ytop, along_z, ends, f, across * deep));
    }
    roofs.sort_by_key(|r| (-r.4, r.3.iter().filter(|e| !**e).count(), -r.5));
    for (walls, ytop, along_z, ends, f, _) in roofs {
        roof(&mut out, walls, ytop, along_z, ends, &s, &|x, z| roofed(x, z, f));
    }
    // A brick chimney in the back wall of the house, beside the middle of
    // its last cell on the ground, up through the roof over it (a gable or
    // a slope), a campfire smoking on top.
    if let Some(c) = room.iter().filter(|c| c[1] == 0).max_by_key(|c| (c[2], -c[0])) {
        let (x, z) = (c[0] * px + px / 2 + 1, (c[2] + 1) * pz);
        let top = out.keys().filter(|p| (p[0] - x).abs() <= 1 && (p[2] - z).abs() <= 1).map(|p| p[1]).max().unwrap_or(ch);
        for y in 0..=top + 1 {
            out.insert([x, y, z], "minecraft:bricks".to_owned());
        }
        out.insert([x, top + 2, z], "minecraft:campfire[lit=true,signal_fire=false]".to_owned());
    }
    // Panes joined to their walls, fences and walls to what is beside them.
    crate::connect::connect(&mut out);
    let mut v: Vec<([i32; 3], String)> = out.into_iter().collect();
    v.sort_by_key(|(p, _)| *p);
    v
}

/// A roof by the pack's rules over walls `x0..=x1`, `z0..=z1` (an odd
/// width across its ridge) whose top row is `ytop`, its ridge along z
/// (else x), closed at both ends: for a well or a stall. Its gables are
/// `infill` round a post of `frame`.
pub fn roof_blocks(walls: (i32, i32, i32, i32), ytop: i32, along_z: bool, frame: &'static str, infill: &'static str, rich: bool) -> Vec<([i32; 3], String)> {
    let t = style(if rich { 3.0 } else { 2.0 }, 0);
    let s = Style { stone: [infill; 4], corner_stone: infill, stone_ground: false, frame, infill, floor: infill, ..t };
    let mut out = HashMap::new();
    roof(&mut out, walls, ytop, along_z, [true, true], &s, &|_, _| false);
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
fn roof(out: &mut HashMap<[i32; 3], String>, (x0, x1, z0, z1): (i32, i32, i32, i32), ytop: i32, along_z: bool, ends: [bool; 2], s: &Style, roofed: &dyn Fn(i32, i32) -> bool) {
    // In the roof's own frame: `u` across the slope, `v` along the ridge.
    let (u0, u1, v0, v1) = if along_z { (x0, x1, z0, z1) } else { (z0, z1, x0, x1) };
    let at = |u: i32, y: i32, v: i32| if along_z { [u, y, v] } else { [v, y, u] };
    // Facings in the roof's frame: up the slope from the low side (u0),
    // from the high side (u1), and out of each end (v0, v1).
    let (up_lo, up_hi, out_v0, out_v1) = if along_z { (1, 3, 0, 2) } else { (2, 0, 3, 1) };
    let mid = (u0 + u1) / 2;
    fn put(out: &mut HashMap<[i32; 3], String>, p: [i32; 3], state: String) {
        out.entry(p).or_insert(state);
    }
    for k in 0..64 {
        let (ul, ur, y) = (u0 - 1 + k, u1 + 1 - k, ytop + k);
        if ul > ur {
            break;
        }
        let m = if k == 0 { EAVE } else { s.tiles };
        // An end open to the rest of the house runs on into the roof it
        // meets, until it reaches it: the valley.
        let open = |v: i32| [at(ul, y, v), at(ur, y, v)].iter().all(|p| !out.contains_key(p) && roofed(p[0], p[2]));
        let lo = if ends[0] { v0 } else { (1..16).map(|d| v0 - d).take_while(|&v| open(v)).last().unwrap_or(v0) };
        let hi = if ends[1] { v1 } else { (1..16).map(|d| v1 + d).take_while(|&v| open(v)).last().unwrap_or(v1) };
        // A course of whole blocks every third row, short of the apex, and
        // the ridge's sides whole beside the apex's slab: every stair the
        // right way up, facing up the slope.
        let whole = k >= 2 && ((k % 3 == 2 && ur - ul >= 4) || ur - ul == 2);
        for v in lo..=hi {
            if ul == ur {
                put(out, at(ul, y, v), s.apex.to_owned());
            } else if whole {
                put(out, at(ul, y, v), s.tile_block.to_owned());
                put(out, at(ur, y, v), s.tile_block.to_owned());
            } else {
                put(out, at(ul, y, v), format!("{m}[facing={},half=bottom]", FACINGS[up_lo]));
                put(out, at(ur, y, v), format!("{m}[facing={},half=bottom]", FACINGS[up_hi]));
            }
        }
        for (end, (vg, vb, outward)) in [(v0, v0 - 1, out_v0), (v1, v1 + 1, out_v1)].into_iter().enumerate() {
            if !ends[end] {
                continue;
            }
            let inward = FACINGS[(outward + 2) % 4];
            if ul == ur {
                put(out, at(ul, y, vb), BARGE_APEX.to_owned());
                put(out, at(ul, y - 1, vb), format!("{BARGE}[facing={inward},half=top]"));
            } else {
                put(out, at(ul, y, vb), format!("{BARGE}[facing={},half=bottom]", FACINGS[up_lo]));
                put(out, at(ur, y, vb), format!("{BARGE}[facing={},half=bottom]", FACINGS[up_hi]));
                // The board ends at the eave row: nothing under its foot.
                if k > 0 {
                    put(out, at(ul, y - 1, vb), format!("{BARGE}[facing={},half=top]", FACINGS[up_hi]));
                    put(out, at(ur, y - 1, vb), format!("{BARGE}[facing={},half=top]", FACINGS[up_lo]));
                }
            }
            // The timber gable under this row of the roof.
            if y > ytop {
                for u in (ul + 1).max(u0)..=(ur - 1).min(u1) {
                    let block = if u == mid { format!("{}[axis=y]", s.frame) } else { s.infill.to_owned() };
                    put(out, at(u, y, vg), block);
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

    /// Before a window on each side, as the game lays them against that
    /// wall: an awning shut in its top half (or a flower box), and open
    /// shutters flat on the wall either side, all facing away from it.
    #[test]
    fn trapdoors_face_away_from_each_wall() {
        let mut b = house(&[[0, 0, 0]]);
        b.seed = 2;
        let blocks: HashMap<[i32; 3], String> = rooms(&b).into_iter().collect();
        let at = |x: i32, y: i32, z: i32| blocks.get(&[x, y, z]).map(String::as_str).unwrap_or("");
        // The door's on the north; east, south and west each have a window.
        for (front, beside, facing) in [([5, 2, 2], [[5, 2, 1], [5, 2, 3]], "east"), ([2, 2, 5], [[1, 2, 5], [3, 2, 5]], "south"), ([-1, 2, 2], [[-1, 2, 1], [-1, 2, 3]], "west")] {
            let f = at(front[0], front[1], front[2]);
            assert!(f == format!("minecraft:spruce_trapdoor[facing={facing},half=top,open=false]") || at(front[0], 1, front[2]) == "minecraft:moss_block", "{facing}: {f}");
            for s in beside {
                assert_eq!(at(s[0], s[1], s[2]), format!("minecraft:spruce_trapdoor[facing={facing},half=bottom,open=true]"), "{facing} shutter");
            }
            assert_eq!(at(front[0], 3, front[2]), "", "{facing}: nothing over the window");
        }
        assert!(!at(2, 2, -1).contains("trapdoor"), "no awning before the door: {}", at(2, 2, -1));
    }

    /// A rich house's roof is of deepslate tiles, the others' of oak.
    #[test]
    fn rich_houses_have_deepslate_roofs() {
        let mut b = house(&[[0, 0, 0]]);
        b.params.insert("wealth".into(), 3.0);
        assert!(rooms(&b).iter().any(|(_, s)| s.starts_with("minecraft:deepslate_tile_stairs[")));
        b.params.insert("wealth".into(), 1.0);
        let poor = rooms(&b);
        assert!(poor.iter().any(|(_, s)| s.starts_with("minecraft:oak_stairs[")) && !poor.iter().any(|(_, s)| s.contains("deepslate")));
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
        assert_eq!(at(2, 2, 4), "minecraft:glass_pane[east=true,north=false,south=false,waterlogged=false,west=true]", "a window in the middle of each cell's face, joined to its wall");
        assert!(at(2, 1, 0).contains("_door[half=lower"), "the door on the middle column");
        // The eave row of spruce, a block out at the walls' top; then tiles.
        assert_eq!(at(3, 4, -1), "minecraft:spruce_stairs[facing=south,half=bottom]");
        // A house of the middle: oak tiles, a plinth of stone bricks.
        assert_eq!(at(3, 5, 0), "minecraft:oak_stairs[facing=south,half=bottom]");
        assert_eq!(at(6, 5, 4), "minecraft:oak_stairs[facing=north,half=bottom]");
        assert!(blocks.values().all(|s| !s.contains("_stairs") || s.contains("half=bottom") || s.starts_with("minecraft:spruce_stairs")), "every tile the right way up");
        // The plinth of stone, the awnings, the chimney through the roof.
        assert!(["minecraft:stone_bricks", "minecraft:cobblestone", "minecraft:mossy_stone_bricks"].contains(&at(1, 1, 0)), "{}", at(1, 1, 0));
        assert_eq!(at(1, 2, 0), "minecraft:oak_planks");
        assert!(at(6, 2, -1) == "minecraft:spruce_trapdoor[facing=north,half=top,open=false]" || at(6, 1, -1) == "minecraft:moss_block", "an awning or a flower box: {}", at(6, 2, -1));
        assert_eq!(at(6, 3, -1), "", "nothing floating over the window");
        assert_eq!(at(3, 7, 4), "minecraft:bricks");
        assert!(at(3, 8, 4).starts_with("minecraft:campfire"), "{}", at(3, 8, 4));
        // An odd width: one apex row, a slab; the ridge three wide, whole
        // blocks beside it.
        assert_eq!(at(3, 7, 2), "minecraft:oak_slab[type=bottom]");
        assert_eq!(at(3, 6, 1), "minecraft:oak_planks");
        assert_eq!(at(3, 7, 1), "");
        // The barge boards a block out from the gables: stairs stacked
        // bottom over top, a slab over an upside-down stair at the apex.
        assert_eq!(at(-1, 5, 0), "minecraft:spruce_stairs[facing=south,half=bottom]");
        assert_eq!(at(-1, 4, 0), "minecraft:spruce_stairs[facing=north,half=top]");
        // It ends at the eave row: nothing under its foot.
        assert_eq!(at(-1, 4, -1), "minecraft:spruce_stairs[facing=south,half=bottom]");
        assert_eq!(at(-1, 3, -1), "");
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
        let top = blocks.iter().filter(|(p, s)| p[2] <= 4 && (s.contains("oak_stairs") || s.contains("oak_slab"))).map(|(p, _)| p[1]).max().unwrap();
        assert!(top >= 11, "{top}");
    }

    #[test]
    fn roofs_step_out_and_meet_in_valleys_and_richer_houses_have_porches() {
        // A square of four cells: its roof 9 deep steps out at its fourth
        // row; shutters beside its windows (seed 2).
        let mut b = house(&[[0, 0, 0], [1, 0, 0], [0, 0, 1], [1, 0, 1]]);
        b.seed = 2;
        let blocks: HashMap<[i32; 3], String> = rooms(&b).into_iter().collect();
        let at = |x: i32, y: i32, z: i32| blocks.get(&[x, y, z]).map(String::as_str).unwrap_or("");
        assert_eq!(at(4, 6, 1), "minecraft:oak_planks", "a course of whole blocks");
        assert!(at(1, 2, 9).contains("spruce_trapdoor[facing=south,half=bottom,open=true]"), "a shutter: {}", at(1, 2, 9));
        // An L of one storey: the wing's ridge runs on into the house's
        // roof, its apex meeting the other's, no barge board between them.
        let b = house(&[[0, 0, 0], [1, 0, 0], [0, 0, 1]]);
        let blocks: HashMap<[i32; 3], String> = rooms(&b).into_iter().collect();
        let at = |x: i32, y: i32, z: i32| blocks.get(&[x, y, z]).map(String::as_str).unwrap_or("");
        assert_eq!(at(2, 7, 3), "minecraft:oak_slab[type=bottom]", "the valley's ridge");
        assert!(!at(2, 7, 3).contains("spruce"));
        // A richer house: a porch on posts on stone feet, a lantern beside.
        let mut b = house(&[[0, 0, 0], [1, 0, 0]]);
        b.params.insert("wealth".into(), 3.0);
        let blocks: HashMap<[i32; 3], String> = rooms(&b).into_iter().collect();
        let at = |x: i32, y: i32, z: i32| blocks.get(&[x, y, z]).map(String::as_str).unwrap_or("");
        assert_eq!(at(2, 3, -2), "minecraft:spruce_slab[type=bottom]");
        assert!(at(1, 1, -2).starts_with("minecraft:stone_brick_wall") && at(1, 2, -2).starts_with("minecraft:spruce_fence["));
        assert!(at(4, 3, -2).starts_with("minecraft:lantern"));
    }
}
