//! Stage 6, the props: market stalls round the squares, lampposts and
//! benches along the roads, hay and carts by the farms, fences round the
//! fields. The pack's own (`props/`, `market/`) when it has them, Massif's
//! simple ones otherwise.

use super::buildings::{Buildings, Placement, fit};
use super::roads::{Cells, RoadKind, Roads};
use super::site::Site;
use super::{Area, Params, Side, Theme, height};
use crate::ground::Ground;
use crate::rng::Rng;
use crate::vanilla::Adapted;
use serde::{Deserialize, Serialize};

/// One of Massif's own props, built by [`super::lay`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Builtin {
    /// `lamppost`, `bench`, `hay_bales`, `cart`, `fence`.
    pub kind: String,
    /// The column it stands on, at its floor (the first free block).
    pub at: [i32; 3],
    pub facing: Side,
    /// For a fence: the rectangle it runs round (x0, z0, x1, z1, ends
    /// included), its gate on side `facing`.
    pub rect: Option<[i32; 4]>,
}

/// A village's props.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Props {
    /// The pack's: stalls and props from its schematics.
    pub placed: Vec<Placement>,
    pub builtin: Vec<Builtin>,
}

/// What is free for a prop: in the area, dry, off the roads, clear of the
/// buildings, the fields and the walls.
struct Free<'a> {
    area: &'a Area,
    ground: &'a dyn Ground,
    taken: Cells,
}

impl Free<'_> {
    fn ok(&self, x: i32, z: i32) -> bool {
        self.area.contains(x, z) && !self.taken.contains(&(x, z)) && !height(self.ground, x, z).1
    }

    fn rect_ok(&self, min: [i32; 3], max: [i32; 3]) -> bool {
        (min[2]..=max[2]).all(|z| (min[0]..=max[0]).all(|x| self.ok(x, z)))
    }

    fn take(&mut self, min: [i32; 3], max: [i32; 3], margin: i32) {
        for z in min[2] - margin..=max[2] + margin {
            for x in min[0] - margin..=max[0] + margin {
                self.taken.insert((x, z));
            }
        }
    }
}

/// Stage 6: the props, as many as `params.props` asks (none at 0).
#[allow(clippy::too_many_arguments)]
pub fn props(ground: &dyn Ground, area: &Area, site: &Site, roads: &Roads, reserved: &Cells, buildings: &Buildings, theme: &Theme, params: &Params, seed: u64) -> Props {
    let mut out = Props::default();
    let amount = params.props.clamp(0.0, 1.0);
    if theme.vanilla.is_some() {
        return out;
    }
    let mut rng = Rng::new(seed ^ 0x7072_6f70);
    let levelled = Adapted { inner: ground, heights: buildings.height_map() };
    let road_cells = roads.cells(area);
    let mut free = Free { area, ground: &levelled, taken: reserved.clone() };
    free.taken.extend(road_cells.keys().copied());
    for p in &buildings.placed {
        free.take(p.min, p.max, 1);
        // The way in stays clear.
        let s = p.facing.step();
        for k in 1..=2 {
            free.taken.insert((p.door[0] + s[0] * k, p.door[2] + s[1] * k));
        }
    }
    for f in &buildings.fields {
        free.take([f.rect[0], 0, f.rect[1]], [f.rect[2], 0, f.rect[3]], 1);
    }
    let floor = |x: i32, z: i32| levelled.floor(x, z);

    // Market stalls round each square, facing it (a market is the square's
    // whatever the props setting).
    if let Some(market) = theme.kind("market").filter(|t| t.share <= 0.0) {
        let max = params.counts.iter().find(|(k, _)| k == "market").map_or(market.max.unwrap_or(4), |c| c.1) as usize;
        // The buildings' footprints and the stalls laid: never under a stall.
        let mut solid: std::collections::HashSet<(i32, i32)> = buildings.placed.iter().flat_map(|p| (p.min[2]..=p.max[2]).flat_map(move |z| (p.min[0]..=p.max[0]).map(move |x| (x, z)))).collect();
        // The lanes across a square: its paths, which stalls keep off.
        let lanes: std::collections::HashSet<(i32, i32)> = roads
            .lines
            .iter()
            .filter(|r| r.kind != RoadKind::Square)
            .flat_map(|r| {
                let (lo, hi) = (-(r.width - 1) / 2, r.width / 2);
                r.points.iter().flat_map(move |&[x, z]| (lo..=hi).flat_map(move |dz| (lo..=hi).map(move |dx| (x + dx, z + dz))))
            })
            .collect();
        for &c in &site.centres {
            if theme.paving.is_some() {
                let taken: Vec<Side> = params.plan.as_ref().map(|pl| super::plan::centre_sides(&pl.centre, seed).into_iter().map(|s| s.1).collect()).unwrap_or_default();
                market_rows(&mut out, &mut free, &mut solid, &lanes, buildings, area, theme, market, max, c, &taken, &floor, &mut rng);
                continue;
            }
            let mut n = 0;
            // Evenly round the square, on its edge, facing its middle: one
            // on each side in turn (alternately left and right of the
            // middle), then the other half of each side; then, where its
            // edges are taken (the lanes out of it), the old spots further
            // out and along them.
            let h = theme.square_width() / 2;
            let q = (h / 2).max(2);
            // First one stall a side, each side trying its spots along it
            // in turn; then a second on each side.
            let sides = [Side::North, Side::South, Side::East, Side::West];
            let e = (h - 2).max(q);
            let ring: Vec<(Side, i32, u8)> = sides.iter().flat_map(|&side| [-q, q, -e, e, 0].map(|along| (side, along, 0))).chain(sides.iter().flat_map(|&side| [q, -q, e, -e].map(|along| (side, along, 1)))).collect();
            // A ring spot moves in from the edge until the stall fits.
            // A pack without a paving keeps the stalls' old spots, as the
            // released village node laid them.
            let even = theme.paving.is_some();
            let old = Side::ALL.iter().flat_map(|&side| [0, -5, 5].map(|along| (side, 5, along, 2))).chain(Side::ALL.iter().flat_map(|&side| [(7, 0), (7, -6), (7, 6), (9, -9), (9, 9), (5, -9), (5, 9)].map(|(off, along)| (side, off, along, 2))));
            let spots: Vec<(Side, i32, i32, u8)> = if !even {
                old.collect()
            } else {
                ring
                .iter()
                .flat_map(|&(side, along, pass)| ((h - 2).max(2)..h).rev().map(move |off| (side, off, along, pass)))
                .chain(Side::ALL.iter().flat_map(|&side| [(7, 0), (7, -6), (7, 6)].map(|(off, along)| (side, off, along, 2))))
                .collect()
            };
            let mut done: Vec<(Side, i32)> = Vec::new();
            let mut sided: Vec<(Side, u8)> = Vec::new();
            'sides: for (side, off, along, pass) in spots {
                {
                    if n >= max {
                        break 'sides;
                    }
                    // One a side in each pass, never twice on one spot.
                    if even && done.contains(&(side, along)) || (pass < 2 && sided.contains(&(side, pass))) || (pass == 1 && done.iter().any(|d| d.0 == side && (d.1 - along).abs() < q)) {
                        continue;
                    }
                    let s = side.step();
                    let door = [c[0] + s[0] * off + s[1].abs() * along, c[1] + s[1] * off + s[0].abs() * along];
                    let Some(v) = rng.pick(&market.variants) else { break 'sides };
                    let (origin, turn, b) = fit(v, door, floor(door[0], door[1]), side.opposite());
                    // Stalls stand on the square's edge, not on its roads.
                    // On the square (clear of the buildings and the other
                    // stalls), or on free ground.
                    let clear = (b.min[2]..=b.max[2]).all(|z| (b.min[0]..=b.max[0]).all(|x| if even { area.contains(x, z) && !solid.contains(&(x, z)) && !lanes.contains(&(x, z)) && (!free.taken.contains(&(x, z)) || road_cells.get(&(x, z)) == Some(&RoadKind::Square)) } else { area.contains(x, z) && !free.taken.contains(&(x, z)) || road_cells.get(&(x, z)) == Some(&RoadKind::Square) }));
                    if !clear {
                        continue;
                    }
                    done.push((side, along));
                    sided.push((side, pass));
                    free.take(b.min, b.max, 1);
                    for z in b.min[2] - 1..=b.max[2] + 1 {
                        for x in b.min[0] - 1..=b.max[0] + 1 {
                            solid.insert((x, z));
                        }
                    }
                    let d = crate::geom::place(v.door, origin, turn);
                    out.placed.push(Placement { kind: "market".into(), file: v.file.clone(), origin, turn, min: b.min, max: b.max, door: d, facing: side.opposite(), size: v.class, villagers: 0, key: None });
                    n += 1;
                }
            }
        }
    }
    if amount <= 0.0 {
        return out;
    }
    // A prop: the pack's if it has one by that name, else Massif's.
    let put = |out: &mut Props, free: &mut Free, rng: &mut Rng, kind: &str, at: [i32; 2], facing: Side| -> bool {
        let vs = theme.prop(kind);
        if let Some(v) = rng.pick(vs) {
            let (origin, turn, b) = fit(v, at, floor(at[0], at[1]), facing);
            if !free.rect_ok(b.min, b.max) {
                return false;
            }
            free.take(b.min, b.max, 1);
            let d = crate::geom::place(v.door, origin, turn);
            out.placed.push(Placement { kind: format!("prop:{kind}"), file: v.file.clone(), origin, turn, min: b.min, max: b.max, door: d, facing, size: v.class, villagers: 0, key: None });
            return true;
        }
        // Massif's: a lamppost of one column, a bench of three, hay and
        // carts of two by two.
        let (w, d) = match kind {
            "lamppost" => (1, 1),
            "bench" => (3, 1),
            "hay_bales" | "cart" => (2, 2),
            _ => return false,
        };
        let (w, d) = if matches!(facing, Side::East | Side::West) { (d, w) } else { (w, d) };
        let min = [at[0] - (w - 1) / 2, 0, at[1] - (d - 1) / 2];
        let max = [min[0] + w - 1, 0, min[2] + d - 1];
        if !free.rect_ok(min, max) {
            return false;
        }
        free.take(min, max, 1);
        out.builtin.push(Builtin { kind: kind.into(), at: [at[0], floor(at[0], at[1]), at[1]], facing, rect: None });
        true
    };
    // Along the roads: every 14 (many) to 40 (few) blocks, either side in
    // turn.
    let every = (40.0 - 26.0 * amount) as usize;
    let along = &theme.prop_rules.along_roads;
    if !along.is_empty() {
        for (k, r) in roads.lines.iter().filter(|r| r.kind != RoadKind::Square).enumerate() {
            let mut i = every / 2 + k % 3;
            let mut flip = rng.chance(0.5);
            while i + 1 < r.points.len() {
                let (p, q) = (r.points[i], r.points[i + 1]);
                let along_x = (q[0] - p[0]).abs() >= (q[1] - p[1]).abs();
                let side = match (along_x, flip) {
                    (true, true) => Side::North,
                    (true, false) => Side::South,
                    (false, true) => Side::West,
                    (false, false) => Side::East,
                };
                let s = side.step();
                let off = (r.width - 1) / 2 + 1 + (side == Side::South || side == Side::East) as i32 * ((r.width + 1) % 2);
                let at = [p[0] + s[0] * off, p[1] + s[1] * off];
                // Lampposts mostly, a bench now and then; facing the road.
                let kind = if along.len() > 1 && rng.chance(0.25) { &along[1 + rng.below(along.len() as u32 - 1) as usize] } else { &along[0] };
                put(&mut out, &mut free, &mut rng, kind, at, side.opposite());
                flip = !flip;
                i += every;
            }
        }
    }
    // By the buildings the rules name: one or two, beside them.
    for p in buildings.placed.clone() {
        let Some((_, kinds)) = theme.prop_rules.near.iter().find(|(t, _)| *t == p.kind) else { continue };
        if kinds.is_empty() || !rng.chance(0.4 + 0.6 * amount) {
            continue;
        }
        let n = 1 + rng.chance(amount) as usize;
        let sides: Vec<Side> = Side::ALL.into_iter().filter(|s| *s != p.facing && *s != p.facing.opposite()).collect();
        for k in 0..n {
            let side = sides[k % sides.len()];
            let s = side.step();
            // Three blocks off that side, by its middle.
            let mid = [(p.min[0] + p.max[0]) / 2, (p.min[2] + p.max[2]) / 2];
            let reach = if s[0] != 0 { (p.max[0] - p.min[0]) / 2 + 3 } else { (p.max[2] - p.min[2]) / 2 + 3 };
            let at = [mid[0] + s[0] * reach, mid[1] + s[1] * reach];
            let kind = kinds[rng.below(kinds.len() as u32) as usize].clone();
            put(&mut out, &mut free, &mut rng, &kind, at, p.facing);
        }
    }
    // Fences round the fields, their gate toward the farm.
    for f in &buildings.fields {
        let farm = &buildings.placed[f.farm];
        let mid = [(farm.min[0] + farm.max[0]) / 2, (farm.min[2] + farm.max[2]) / 2];
        let fm = [(f.rect[0] + f.rect[2]) / 2, (f.rect[1] + f.rect[3]) / 2];
        let (dx, dz) = (mid[0] - fm[0], mid[1] - fm[1]);
        let facing = if dx.abs() > dz.abs() { if dx > 0 { Side::East } else { Side::West } } else if dz > 0 { Side::South } else { Side::North };
        out.builtin.push(Builtin { kind: "fence".into(), at: [fm[0], f.floor, fm[1]], facing, rect: Some([f.rect[0] - 1, f.rect[1] - 1, f.rect[2] + 1, f.rect[3] + 1]) });
    }
    out
}

/// The sides of a square its market's rows stand on: the free ones (no
/// building of the centre on them), the one facing the first building
/// first, two at most.
pub fn market_sides(taken: &[Side]) -> Vec<Side> {
    let mut sides: Vec<Side> = taken.first().map(|s| s.opposite()).into_iter().chain(Side::ALL).filter(|s| !taken.contains(s)).collect();
    sides.dedup();
    let mut seen = Vec::new();
    sides.retain(|s| if seen.contains(s) { false } else { seen.push(*s); true });
    sides.truncate(2);
    sides
}

/// A paved square's market: the stalls in a row along one side, then along
/// a second, on one line, evenly spaced (two blocks between their
/// plinths), all facing the middle; never within four blocks of a door,
/// on a lane or in the middle, a stall dropped rather than crowded.
#[allow(clippy::too_many_arguments)]
fn market_rows(out: &mut Props, free: &mut Free, solid: &mut std::collections::HashSet<(i32, i32)>, lanes: &std::collections::HashSet<(i32, i32)>, buildings: &Buildings, area: &Area, theme: &Theme, market: &super::pack::BuildingType, max: usize, c: [i32; 2], taken: &[Side], floor: &dyn Fn(i32, i32) -> i32, rng: &mut Rng) {
    let h = theme.square_width() / 2;
    // (The doors of the buildings round the square; what stands in its
    // middle, a fountain, only kept clear of.)
    let middle = |p: &&super::buildings::Placement| theme.kind(&p.kind).is_some_and(|t| t.middle);
    let doors: Vec<[i32; 2]> = buildings.placed.iter().filter(|p| !middle(p)).map(|p| [p.door[0], p.door[2]]).collect();
    let mids: Vec<[i32; 4]> = buildings.placed.iter().filter(middle).map(|p| [p.min[0] - 1, p.min[2] - 1, p.max[0] + 1, p.max[2] + 1]).collect();
    // One slot for every stall: the widest and deepest of them, facing in.
    let (w, d) = market.variants.iter().fold((1, 1), |(w, d), v| {
        let (_, _, b) = fit(v, [0, 0], 0, Side::North);
        (w.max(b.max[0] - b.min[0] + 1), d.max(b.max[2] - b.min[2] + 1))
    });
    let pitch = w + 4;
    let span = 2 * h - 1;
    let most = ((span + 4) / pitch).max(0) as usize;
    let mut n = 0;
    for side in market_sides(taken) {
        let s = side.step();
        let l = [s[1].abs(), s[0].abs()];
        // The middle of a slot along the side, its back on the square's
        // last row inside the edge.
        let off = h - 1 - (d - 1) / 2 - (d - 1) % 2;
        'rows: for k in (1..=most.min(max - n)).rev() {
            let length = k as i32 * pitch - 4;
            let slack = (span - length) / 2;
            for shift in std::iter::once(0).chain((1..=slack).flat_map(|t| [t, -t])) {
                let start = -(length - 1) / 2 + shift;
                let mut row = Vec::new();
                for i in 0..k as i32 {
                    let along = start + i * pitch + (w - 1) / 2;
                    let at = [c[0] + s[0] * off + l[0] * along, c[1] + s[1] * off + l[1] * along];
                    let Some(v) = rng.pick(&market.variants) else { return };
                    let (origin, turn, mut b) = fit(v, at, floor(at[0], at[1]), side.opposite());
                    // Moved so that its back lies on the square's last row
                    // inside the edge, its middle on its slot's.
                    let (back, mid) = match side {
                        Side::North => (b.min[2] - (c[1] - (h - 1)), (b.min[0] + b.max[0]) / 2 - at[0]),
                        Side::South => (b.max[2] - (c[1] + h - 1), (b.min[0] + b.max[0]) / 2 - at[0]),
                        Side::West => (b.min[0] - (c[0] - (h - 1)), (b.min[2] + b.max[2]) / 2 - at[1]),
                        Side::East => (b.max[0] - (c[0] + h - 1), (b.min[2] + b.max[2]) / 2 - at[1]),
                    };
                    let mv = [-(s[0].abs() * back + l[0] * mid), -(s[1].abs() * back + l[1] * mid)];
                    let origin = [origin[0] + mv[0], origin[1], origin[2] + mv[1]];
                    b.min = [b.min[0] + mv[0], b.min[1], b.min[2] + mv[1]];
                    b.max = [b.max[0] + mv[0], b.max[1], b.max[2] + mv[1]];
                    // Its plinth, a block round it.
                    let (x0, z0, x1, z1) = (b.min[0] - 1, b.min[2] - 1, b.max[0] + 1, b.max[2] + 1);
                    let ok = (z0..=z1).all(|z| (x0..=x1).all(|x| area.contains(x, z) && !solid.contains(&(x, z)) && !lanes.contains(&(x, z)) && (x - c[0]).abs().max((z - c[1]).abs()) <= h && (x - c[0]).abs().max((z - c[1]).abs()) > 2))
                        && doors.iter().all(|dr| dr[0] < x0 - 4 || dr[0] > x1 + 4 || dr[1] < z0 - 4 || dr[1] > z1 + 4)
                        && mids.iter().all(|m| x1 < m[0] || x0 > m[2] || z1 < m[1] || z0 > m[3]);
                    if !ok {
                        continue;
                    }
                    row.push((v, origin, turn, b));
                }
                if row.len() < k {
                    continue;
                }
                for (v, origin, turn, b) in row {
                    free.take(b.min, b.max, 1);
                    // Two blocks clear round its plinth.
                    for z in b.min[2] - 3..=b.max[2] + 3 {
                        for x in b.min[0] - 3..=b.max[0] + 3 {
                            solid.insert((x, z));
                        }
                    }
                    let dr = crate::geom::place(v.door, origin, turn);
                    out.placed.push(Placement { kind: "market".into(), file: v.file.clone(), origin, turn, min: b.min, max: b.max, door: dr, facing: side.opposite(), size: v.class, villagers: 0, key: None });
                    n += 1;
                }
                break 'rows;
            }
        }
        if n >= max {
            return;
        }
    }
}

