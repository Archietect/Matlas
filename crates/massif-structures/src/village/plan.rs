//! What was drawn for the steps of a pack's layout (main and secondary
//! roads, squares, gates, walls, painted zones), in blocks: the village is
//! built from it rather than from roads of its own.

use super::roads::{Cells, Road, RoadKind, Roads, route};
use super::walls::Walls;
use super::{Area, dist2};
use crate::ground::Ground;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

/// A zone painted in cells of `size` blocks, and what it does.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Zone {
    /// The tag of the variants built only there ("rich", "harbour").
    pub tag: String,
    pub size: i32,
    /// Its cells' corners, in blocks.
    pub cells: Vec<[i32; 2]>,
    /// The share of its land built on, 0–1, if not the village's.
    pub density: Option<f32>,
    /// The building types built in it, with their weights, in place of
    /// the village's shares; none: the village's.
    pub types: Vec<(String, f32)>,
}

impl Zone {
    /// Whether column (x, z) is in it.
    pub fn contains(&self, x: i32, z: i32) -> bool {
        let s = self.size.max(1);
        self.cells.contains(&[x.div_euclid(s) * s, z.div_euclid(s) * s])
    }

    /// The middles of its cells.
    fn middles(&self) -> impl Iterator<Item = [i32; 2]> + '_ {
        let h = self.size.max(1) / 2;
        self.cells.iter().map(move |c| [c[0] + h, c[1] + h])
    }
}

/// What was drawn for a village's steps.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Plan {
    /// The main roads, each the points clicked.
    pub main: Vec<Vec<[i32; 2]>>,
    /// The secondary roads; none: Massif routes lanes off the main ones.
    pub side: Vec<Vec<[i32; 2]>>,
    /// The squares; none: one in the middle of the first main road.
    pub squares: Vec<[i32; 2]>,
    /// The gates in the walls.
    pub gates: Vec<[i32; 2]>,
    /// The walls, the points clicked round (closed).
    pub walls: Vec<[i32; 2]>,
    pub zones: Vec<Zone>,
}

impl Plan {
    /// Whether there is enough to build from: a main road.
    pub fn usable(&self) -> bool {
        self.main.iter().any(|l| l.len() >= 2)
    }

    /// The zone column (x, z) is in, the last painted first.
    pub fn zone_at(&self, x: i32, z: i32) -> Option<&Zone> {
        self.zones.iter().rev().find(|zn| zn.contains(x, z))
    }

    /// The middles of the village's districts: its squares, else the
    /// middle of its first main road.
    pub fn centres(&self) -> Vec<[i32; 2]> {
        if !self.squares.is_empty() {
            return self.squares.clone();
        }
        let line = self.main.iter().find(|l| l.len() >= 2).map(|l| blocks(l)).unwrap_or_default();
        line.get(line.len() / 2).copied().into_iter().collect()
    }
}

/// The columns of the line through `points`, block by block.
pub fn blocks(points: &[[i32; 2]]) -> Vec<[i32; 2]> {
    let mut out: Vec<[i32; 2]> = Vec::new();
    for w in points.windows(2) {
        let (p, q) = (w[0], w[1]);
        let n = (q[0] - p[0]).abs().max((q[1] - p[1]).abs()).max(1);
        for s in 0..=n {
            let t = s as f32 / n as f32;
            let c = [(p[0] as f32 + (q[0] - p[0]) as f32 * t).round() as i32, (p[1] as f32 + (q[1] - p[1]) as f32 * t).round() as i32];
            if out.last() != Some(&c) {
                out.push(c);
            }
        }
    }
    if points.len() == 1 {
        out.push(points[0]);
    }
    out
}

/// The roads drawn, within the area: the main ones `main_w` wide, the
/// secondary ones `side_w`, a square round each centre; then lanes
/// routed into the zones where the roads leave much of one out.
/// How many of them were drawn (the first ones), which are kept as they
/// are when the lanes no door opens on go.
pub fn roads(ground: &dyn Ground, area: &Area, blocked: &Cells, plan: &Plan, centres: &[[i32; 2]], main_w: i32, side_w: i32) -> (Roads, usize) {
    let inside = |l: Vec<[i32; 2]>| l.into_iter().filter(|p| area.contains(p[0], p[1])).collect::<Vec<_>>();
    let mut lines: Vec<Road> = Vec::new();
    for l in plan.main.iter().filter(|l| l.len() >= 2) {
        lines.push(Road { points: inside(blocks(l)), kind: RoadKind::Main, width: main_w });
    }
    for l in plan.side.iter().filter(|l| l.len() >= 2) {
        lines.push(Road { points: inside(blocks(l)), kind: RoadKind::Side, width: side_w });
    }
    lines.retain(|r| r.points.len() >= 2);
    for &c in centres {
        lines.push(Road { points: vec![c], kind: RoadKind::Square, width: 9 });
    }
    let drawn = lines.len();
    // Lanes into each zone, from the nearest road to the part of it
    // farthest from any, as long as some of it is more than 24 blocks
    // from a road (three at most).
    for zone in &plan.zones {
        for _ in 0..3 {
            let near = |p: [i32; 2]| lines.iter().filter(|r| r.kind != RoadKind::Square).flat_map(|r| &r.points).map(|q| dist2(p, *q)).min().unwrap_or(i64::MAX);
            let Some(far) = zone.middles().filter(|m| area.contains(m[0], m[1])).max_by_key(|m| near(*m)) else { break };
            if near(far) <= 24 * 24 {
                break;
            }
            let Some(from) = lines.iter().filter(|r| r.kind != RoadKind::Square).flat_map(|r| r.points.iter().copied()).min_by_key(|q| dist2(*q, far)) else { break };
            let line = route(ground, area, blocked, from, far, 2);
            if line.len() < 6 {
                break;
            }
            lines.push(Road { points: line, kind: RoadKind::Side, width: side_w });
        }
    }
    (Roads { lines, extra: Vec::new() }, drawn)
}

/// The walls drawn: the line through the points clicked round, closed, a
/// tower at each, a gate at each gate drawn near the line and wherever a
/// main road crosses it.
pub fn walls(area: &Area, roads: &Roads, plan: &Plan) -> Option<Walls> {
    if plan.walls.len() < 3 {
        return None;
    }
    let mut ring = plan.walls.clone();
    ring.push(plan.walls[0]);
    let mut line = blocks(&ring);
    line.pop();
    let mut gates: Vec<[i32; 2]> = Vec::new();
    let add = |g: [i32; 2], gates: &mut Vec<[i32; 2]>| {
        if gates.iter().all(|h| (h[0] - g[0]).abs() + (h[1] - g[1]).abs() > 6) {
            gates.push(g);
        }
    };
    for g in &plan.gates {
        if let Some(p) = line.iter().copied().min_by_key(|p| dist2(*p, *g))
            && dist2(p, *g) <= 8 * 8
        {
            add(p, &mut gates);
        }
    }
    let cells = roads.cells(area);
    let main: HashSet<(i32, i32)> = cells.iter().filter(|(_, k)| **k == RoadKind::Main).map(|(c, _)| *c).collect();
    for p in &line {
        if main.contains(&(p[0], p[1])) {
            add(*p, &mut gates);
        }
    }
    let mut corners: Vec<[i32; 2]> = Vec::new();
    for &p in &plan.walls {
        if corners.iter().all(|&q| dist2(p, q) >= 144) {
            corners.push(p);
        }
    }
    Some(Walls { line, corners, gates })
}

#[cfg(test)]
mod tests {
    use super::*;
    use massif_core::coords::BlockRect;

    #[test]
    fn a_line_is_laid_block_by_block_and_zones_hold_their_cells() {
        assert_eq!(blocks(&[[0, 0], [3, 0], [3, 2]]), vec![[0, 0], [1, 0], [2, 0], [3, 0], [3, 1], [3, 2]]);
        let z = Zone { tag: "rich".into(), size: 4, cells: vec![[8, -4]], ..Zone::default() };
        assert!(z.contains(8, -4) && z.contains(11, -1) && !z.contains(12, -1) && !z.contains(8, 0));
        let plan = Plan { main: vec![vec![[0, 0], [100, 0]]], ..Plan::default() };
        assert!(plan.usable());
        assert_eq!(plan.centres(), vec![[50, 0]]);
    }

    #[test]
    fn drawn_walls_close_with_gates_on_the_main_roads_and_where_drawn() {
        let area = Area::full(BlockRect::new(-10, -10, 120, 120));
        let plan = Plan { main: vec![vec![[0, 50], [110, 50]]], walls: vec![[10, 10], [100, 10], [100, 100], [10, 100]], gates: vec![[55, 12]], ..Plan::default() };
        let ground = crate::ground::Flat { height: 64, water: None };
        let (roads, drawn) = roads(&ground, &area, &Cells::new(), &plan, &plan.centres(), 5, 3);
        assert_eq!(drawn, 2);
        let w = walls(&area, &roads, &plan).unwrap();
        assert_eq!((w.line.first(), w.corners.len()), (Some(&[10, 10]), 4));
        assert!(w.gates.contains(&[55, 10]), "{:?}", w.gates);
        assert!(w.gates.iter().any(|g| g[0] == 10 && (48..=52).contains(&g[1])) && w.gates.iter().any(|g| g[0] == 100 && (48..=52).contains(&g[1])), "{:?}", w.gates);
    }
}
