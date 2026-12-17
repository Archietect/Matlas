//! Villages: an area filled with a village — a square in each district,
//! main roads that follow the land and join them, side roads off them,
//! plots along both, buildings of a theme on them facing the road, on
//! levelled ground, props along the roads and by the buildings, and walls
//! round it all if asked.
//!
//! The work is done in six stages, each a function of plain data to plain
//! data, so that each can be tested on its own and become a node of the
//! terrain graph's Village Generator:
//!
//! 1. [`site::site`] — the squares of the districts, in the area;
//! 2. [`roads::roads`] — main roads joining them, side roads off them;
//! 3. [`walls::walls`] — the ramparts' line, towers and gates (before the
//!    plots, which keep clear of it);
//! 4. [`plots::plots`] — plots along both sides of the roads, each its size
//!    and the side its door faces;
//! 5. [`buildings::buildings`] — a building of the theme on each plot that
//!    has room, turned to face the road, the land levelled under it, a
//!    field beside a farm;
//! 6. [`props::props`] — market stalls round the square, lampposts and
//!    benches along the roads, hay and carts by the farms, fences round
//!    the fields.
//!
//! No stage reads the disk: a theme's schematics are read with its pack
//! ([`pack::read_pack`]) and their blocks handed to [`lay::lay`] through a
//! [`lay::PlanSource`], which turns the stages into blocks. [`build`] runs them all, as
//! the village brush does.
//!
//! A theme is either one of the game's villages, assembled by the jigsaw
//! engine in each district, or a builder's pack ([`pack`], documented in
//! `docs/village-packs.md`).

pub mod buildings;
pub mod edits;
pub mod from_game;
pub mod from_world;
pub mod geometry;
pub mod graph;
pub mod lay;
pub mod layout;
pub mod medieval;
pub mod plan;
pub mod pack;
pub mod plots;
pub mod props;
pub mod roads;
pub mod site;
pub mod japanese;
pub mod testpack;
pub mod walls;

pub use pack::{BuildingType, Problem, RoadStyle, SizeClass, Theme, Variant, WallStyle, built_in, read_pack, read_pack_checked};

use crate::geom::Dir;
use crate::ground::Ground;
use crate::library::Library;
use crate::vanilla::{Adapted, Built};
use std::collections::HashMap;
use massif_core::coords::BlockRect;
use serde::{Deserialize, Serialize};

/// A side of a building or of a road, on the map.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Side {
    North,
    East,
    South,
    West,
}

impl Side {
    pub const ALL: [Side; 4] = [Side::North, Side::East, Side::South, Side::West];

    pub fn parse(s: &str) -> Option<Side> {
        Some(match s.to_ascii_lowercase().as_str() {
            "north" | "n" => Side::North,
            "east" | "e" => Side::East,
            "south" | "s" => Side::South,
            "west" | "w" => Side::West,
            _ => return None,
        })
    }

    pub fn name(self) -> &'static str {
        match self {
            Side::North => "north",
            Side::East => "east",
            Side::South => "south",
            Side::West => "west",
        }
    }

    /// One block that way, in x and z.
    pub fn step(self) -> [i32; 2] {
        match self {
            Side::North => [0, -1],
            Side::East => [1, 0],
            Side::South => [0, 1],
            Side::West => [-1, 0],
        }
    }

    pub fn opposite(self) -> Side {
        match self {
            Side::North => Side::South,
            Side::East => Side::West,
            Side::South => Side::North,
            Side::West => Side::East,
        }
    }

    /// Quarter turns clockwise from north.
    pub fn quarter(self) -> u8 {
        match self {
            Side::North => 0,
            Side::East => 1,
            Side::South => 2,
            Side::West => 3,
        }
    }

    pub fn dir(self) -> Dir {
        match self {
            Side::North => Dir::North,
            Side::East => Dir::East,
            Side::South => Dir::South,
            Side::West => Dir::West,
        }
    }
}

/// The area a village may take: a rectangle of the map and which of its
/// columns are in (a selection, a mask of the graph).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Area {
    /// x0, z0, x1, z1, the ends excluded.
    pub rect: [i32; 4],
    /// Row by row (z, then x), one bit a column.
    bits: Vec<u64>,
}

impl Area {
    /// The columns of `rect` for which `inside` holds.
    pub fn new(rect: BlockRect, inside: &(dyn Fn(i32, i32) -> bool + Sync)) -> Area {
        let (w, h) = ((rect.x1 - rect.x0).max(0) as usize, (rect.z1 - rect.z0).max(0) as usize);
        let mut bits = vec![0u64; (w * h).div_ceil(64)];
        for z in 0..h {
            for x in 0..w {
                if inside(rect.x0 + x as i32, rect.z0 + z as i32) {
                    let k = z * w + x;
                    bits[k / 64] |= 1 << (k % 64);
                }
            }
        }
        Area { rect: [rect.x0, rect.z0, rect.x1, rect.z1], bits }
    }

    /// The whole rectangle.
    pub fn full(rect: BlockRect) -> Area {
        Area::new(rect, &|_, _| true)
    }

    pub fn block_rect(&self) -> BlockRect {
        BlockRect::new(self.rect[0], self.rect[1], self.rect[2], self.rect[3])
    }

    pub fn contains(&self, x: i32, z: i32) -> bool {
        let [x0, z0, x1, z1] = self.rect;
        if x < x0 || z < z0 || x >= x1 || z >= z1 {
            return false;
        }
        let k = (z - z0) as usize * (x1 - x0) as usize + (x - x0) as usize;
        self.bits[k / 64] >> (k % 64) & 1 == 1
    }

    /// The columns in, every `step` blocks.
    pub fn samples(&self, step: i32) -> Vec<[i32; 2]> {
        let [x0, z0, x1, z1] = self.rect;
        (z0..z1).step_by(step as usize).flat_map(|z| (x0..x1).step_by(step as usize).map(move |x| [x, z])).filter(|&[x, z]| self.contains(x, z)).collect()
    }
}

/// The blocks roads are laid in: the theme's own, or one of four styles.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum RoadType {
    /// The theme's (the pack's manifest, or the game's dirt path).
    #[default]
    Theme,
    /// Dirt path, a little coarse dirt.
    Dirt,
    /// Dirt path and gravel, coarse dirt on the edges.
    Premium,
    /// Cobblestone, andesite and stone bricks.
    Stone,
    /// Spruce and oak planks.
    Planks,
}

/// Which mill a village has.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum MillMode {
    /// A watermill when there is water near and the pack has one, else a
    /// windmill.
    #[default]
    Auto,
    Wind,
    Water,
    None,
}

/// What the village is to be like: the settings the Village Generator
/// shows (plan §7.1), with the brush's defaults.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Params {
    /// How many houses (buildings that are not wells, stalls, mills or
    /// towers), 3 to 120; `None`: as many as the area holds.
    pub houses: Option<u32>,
    /// From small houses (−1) to large ones and manors (+1).
    pub size_bias: f32,
    pub road: RoadType,
    /// Whether something runs round it, and what (`enclosure`).
    pub walls: bool,
    /// What runs round it when `walls`: a fence, a hedge, a low wall… or
    /// the theme's ramparts (which villages placed before 1.2.1 had).
    #[serde(default = "walls::Enclosure::before")]
    pub enclosure: walls::Enclosure,
    /// How built up: 0.2 (airy) to 1 (tight).
    pub density: f32,
    /// From a compact hamlet (0) to a village strung out along its roads
    /// (1).
    pub spread: f32,
    /// How much the squares prefer flat land (0–1).
    pub flat: f32,
    /// The share of farms that keep a field (0 for no fields), 0–1.
    pub fields: f32,
    /// How many props: none (0) to many (1).
    pub props: f32,
    pub mill: MillMode,
    /// The steepest a plot may be: its highest and lowest columns apart.
    pub max_slope: i32,
    /// Blocks kept free round each building, at least.
    pub margin: i32,
    /// The width of the main roads, if not the theme's.
    pub street_width: Option<i32>,
    /// Layers of foundation, if not the theme's.
    pub foundation: Option<i32>,
    /// Villagers in each house, if not the theme's.
    pub villagers: Option<u32>,
    /// How many buildings of each type (`church`, `farm`, `market`…) the
    /// village has, where told: those many, as far as there is room, rather
    /// than as the pack's shares draw them.
    pub counts: Vec<(String, u32)>,
    /// Whether `houses` was typed by hand (kept as the village is resized),
    /// rather than worked out from its area and density.
    pub houses_by_hand: bool,
    /// Changes made by hand to single buildings, made again each time it
    /// is built.
    pub edits: Vec<edits::BuildingEdit>,
    /// What was drawn for the steps of its pack's layout: built from when
    /// it has a main road, in place of roads of its own.
    pub plan: Option<Box<plan::Plan>>,
}

/// How many houses a village of `area` holds at `density` (0.2 sparse … 1
/// tight): about one for every 1,800 blocks of its area at full density, as
/// many as its roads find room for on flat land (a square of 112 blocks at
/// 0.35, 3; of 192 at 0.6, 12; of 320 at 0.85, 48).
pub fn houses_for(area: massif_core::coords::BlockRect, density: f32) -> u32 {
    let blocks = ((area.x1 - area.x0).max(0) as f32) * ((area.z1 - area.z0).max(0) as f32);
    ((blocks * density.clamp(0.2, 1.0) / 1800.0).round() as u32).clamp(3, 120)
}

impl Default for Params {
    fn default() -> Self {
        Params { houses: None, size_bias: 0.0, road: RoadType::Theme, walls: false, enclosure: walls::Enclosure::WoodenFence, density: 0.6, spread: 0.5, flat: 0.7, fields: 1.0, props: 0.5, mill: MillMode::Auto, max_slope: 10, margin: 1, street_width: None, foundation: None, villagers: None, counts: Vec::new(), houses_by_hand: false, edits: Vec::new(), plan: None }
    }
}

/// What to build, and where: the village brush's request.
pub struct Request<'a> {
    pub theme: &'a Theme,
    /// The selection: its bounds and whether a column is in it.
    pub rect: BlockRect,
    pub inside: &'a (dyn Fn(i32, i32) -> bool + Sync),
    pub seed: u64,
    pub params: Params,
    pub id: u32,
}

/// Every stage's result, for one village.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Stages {
    pub area: Area,
    pub site: site::Site,
    pub roads: roads::Roads,
    pub walls: Option<walls::Walls>,
    pub plots: Vec<plots::Plot>,
    pub buildings: buildings::Buildings,
    pub props: props::Props,
}

/// A cell's height (the first free block above the ground) and whether
/// water lies on it.
pub(crate) fn height(ground: &dyn Ground, x: i32, z: i32) -> (i32, bool) {
    let (f, s) = (ground.floor(x, z), ground.surface(x, z));
    (f, s > f)
}

pub(crate) fn dist2(a: [i32; 2], b: [i32; 2]) -> i64 {
    let (dx, dz) = ((a[0] - b[0]) as i64, (a[1] - b[1]) as i64);
    dx * dx + dz * dz
}

/// Run the six stages for `req` on `ground` (`lib`: the game's files, for
/// the game's themes).
pub fn stages(lib: Option<&Library>, ground: &dyn Ground, req: &Request) -> Result<(Stages, Option<buildings::Jigsaw>), String> {
    let theme = req.theme;
    let p = &req.params;
    let area = Area::new(req.rect, req.inside);
    let first = site::site(ground, &area, p, req.seed)?;
    // The game's villages: assembled in each district first, their
    // buildings then kept clear of by the roads.
    let jigsaw = match &theme.vanilla {
        Some(kind) => Some(buildings::game_districts(lib.ok_or("the game's villages need the game: no Minecraft was found")?, ground, &area, &first, kind, req.seed)?),
        None => None,
    };
    let blocked = jigsaw.as_ref().map(|j| j.taken.clone()).unwrap_or_default();
    // With a number of houses asked for, the village reaches further until
    // it holds them (or the area is full).
    // What was drawn for the pack's layout, if enough to build from.
    let plan = p.plan.as_deref().filter(|pl| pl.usable() && theme.vanilla.is_none());
    let mut drawn = 0;
    let mut k = 0;
    let (site, roads, walls, plots, buildings) = loop {
        let mut site = first.clone();
        site.reach = (site.reach as f32 * 1.4f32.powi(k)) as i32;
        let mut roads = match plan {
            Some(pl) => {
                site.centres = pl.centres();
                let main_w = p.street_width.unwrap_or(theme.main.width).clamp(1, 9);
                let side_w = theme.side.width.min(main_w);
                let (mut r, n) = plan::roads(ground, &area, &blocked, pl, &site.centres, main_w, side_w, theme.square_width());
                drawn = n;
                if !pl.squares.is_empty() && pl.side.iter().all(|l| l.len() < 2) {
                    // Grown round its square: winding lanes out of it,
                    // between the buildings of the centre, and one to the
                    // main road if it does not pass by.
                    let taken: Vec<Side> = plan::centre_sides(&pl.centre, req.seed).into_iter().map(|c| c.1).collect();
                    let c = site.centres[0];
                    let mains: Vec<[i32; 2]> = r.lines.iter().filter(|l| l.kind == roads::RoadKind::Main).flat_map(|l| l.points.iter().copied()).collect();
                    if let Some(m) = mains.iter().copied().min_by_key(|m| dist2(*m, c))
                        && dist2(m, c) > 12 * 12
                    {
                        let link = roads::route(ground, &area, &blocked, c, m, 2);
                        if link.len() >= 2 {
                            r.lines.push(roads::Road { points: link, kind: roads::RoadKind::Main, width: side_w });
                        }
                    }
                    // The lanes go round the ground kept for the centre's
                    // buildings: their largest, in front of the square.
                    let mut kept = blocked.clone();
                    let sides = plan::centre_sides(&pl.centre, req.seed);
                    let all: Vec<Side> = sides.iter().map(|s| s.1).collect();
                    for (kind, side) in &sides {
                        let Some(t) = theme.kind(kind) else { continue };
                        // Turned either way: its longest side both ways, a
                        // lane's half width more.
                        let long = t.variants.iter().map(|v| v.size[0].max(v.size[2])).max().unwrap_or(0);
                        let (wide, deep) = (long + main_w / 2 * 2, long + main_w / 2);
                        let door = plan::centre_door(c, *side, &all, theme.square_width());
                        let (n, l) = (side.step(), [side.step()[1], side.step()[0]]);
                        for d in -1..=deep + 2 {
                            for e in -(wide / 2 + 2)..=wide / 2 + 2 {
                                kept.insert((door[0] + n[0] * d + l[0] * e, door[1] + n[1] * d + l[1] * e));
                            }
                        }
                    }
                    // With a paved square, the sides its market's rows
                    // stand on keep their room, which the lanes go round,
                    // leaving by the corners.
                    if theme.paving.is_some() && theme.kind("market").is_some() {
                        let h = theme.square_width() / 2;
                        for side in props::market_sides(&all) {
                            let (n, l) = (side.step(), [side.step()[1].abs(), side.step()[0].abs()]);
                            for d in 1..=h + 2 {
                                for along in -h..=h {
                                    kept.insert((c[0] + n[0] * d + l[0] * along, c[1] + n[1] * d + l[1] * along));
                                }
                            }
                        }
                    }
                    let lanes = plan::organic(ground, &area, &kept, c, pl.reach.max(40), &taken, main_w, req.seed);
                    r.lines.extend(lanes);
                    // Lanes running beside another end where they meet it.
                    roads::merge_side_by_side(&mut r.lines, drawn, 3);
                } else if pl.side.iter().all(|l| l.len() < 2) {
                    let lanes = roads::side_roads(ground, &area, &blocked, &r.lines, p.spread.clamp(0.0, 1.0), side_w, req.seed);
                    r.lines.extend(lanes);
                }
                r
            }
            None => roads::roads(ground, &area, &site, &blocked, theme, p, req.seed),
        };
        if let Some(j) = &jigsaw {
            roads.extra.extend(j.streets.iter().copied());
        }
        let walls = match plan {
            Some(pl) => plan::walls(&area, &roads, pl),
            None => p.walls.then(|| walls::walls(&area, &roads, p.houses.is_some().then_some(&site))),
        };
        if let Some(w) = &walls {
            walls::trim(&mut roads, w);
        }
        let mut plots = if theme.vanilla.is_some() { Vec::new() } else { plots::plots(&roads, &site, p, req.seed) };
        // The buildings of the centre first, each on its side of the
        // first square, its door to it.
        if let Some(pl) = plan.filter(|pl| !pl.squares.is_empty()) {
            let c = site.centres[0];
            let sides = plan::centre_sides(&pl.centre, req.seed);
            let all: Vec<Side> = sides.iter().map(|s| s.1).collect();
            let centre: Vec<plots::Plot> = sides
                .into_iter()
                .filter(|(kind, _)| theme.kind(kind).is_some())
                .map(|(kind, side)| {
                    plots::Plot { door: plan::centre_door(c, side, &all, theme.square_width()), side, size: pack::SizeClass::Large, district: 0, from_centre: 0.0, main: true, kind: Some(kind) }
                })
                .collect();
            plots.splice(0..0, centre);
        }
        let reserved = walls.as_ref().map(|w| w.reserved()).unwrap_or_default();
        // Drawn walls keep what is built outside them: the town's suburbs.
        let within = match (&walls, plan) {
            (Some(w), None) => w.plots_within(&plots),
            _ => plots.clone(),
        };
        // A village laid from its steps: its paths at the land's height,
        // smoothed, and its doors at their level.
        let path_h = if plan.is_some() { roads::path_heights(ground, &roads.cells(&area), &HashMap::new()) } else { HashMap::new() };
        let pathed = Adapted { inner: ground, heights: path_h };
        let buildings = buildings::buildings(&pathed, &area, &site, &roads, &reserved, &blocked, &within, theme, p, req.seed);
        let short = buildings.notes.iter().any(|n| n.contains("houses asked for"));
        k += 1;
        if !short || k >= 4 || theme.vanilla.is_some() || plan.is_some() {
            break (site, roads, walls, plots, buildings);
        }
    };
    // The changes made by hand to single buildings.
    let mut roads = roads;
    let mut buildings = buildings;
    let notes = edits::apply(&p.edits, ground, &area, &mut roads, theme, p.villagers.unwrap_or(theme.villagers), req.seed, &mut buildings);
    buildings.notes.extend(notes);
    // Walls drawn again round what was built (moved by hand included), so
    // that they enclose every building rather than the area's ring.
    let mut walls = walls;
    if p.walls && theme.vanilla.is_none() && plan.is_none() {
        let mut boxes: Vec<([i32; 2], [i32; 2])> = buildings.placed.iter().map(|b| ([b.min[0], b.min[2]], [b.max[0], b.max[2]])).collect();
        boxes.extend(buildings.fields.iter().map(|f| ([f.rect[0] - 1, f.rect[1] - 1], [f.rect[2] + 1, f.rect[3] + 1])));
        if let Some(w) = walls::round_buildings(&area, &roads, &boxes) {
            walls::trim(&mut roads, &w);
            walls = Some(w);
        }
    }
    // Side roads no door opens on go (the game's villages keep their own).
    if theme.vanilla.is_none() {
        let doors: Vec<[i32; 2]> = buildings.placed.iter().map(|b| [b.door[0], b.door[2]]).collect();
        // Those drawn stay as drawn.
        let kept: Vec<roads::Road> = roads.lines.drain(..drawn.min(roads.lines.len())).collect();
        roads::prune(&mut roads, &doors);
        roads.lines.splice(0..0, kept);
    }
    if plan.is_some() {
        // Lanes cut where a building of the centre stands over them, the
        // pieces long enough kept.
        let inside = |p: &[i32; 2]| buildings.placed.iter().any(|b| p[0] >= b.min[0] - 1 && p[0] <= b.max[0] + 1 && p[1] >= b.min[2] - 1 && p[1] <= b.max[2] + 1);
        let mut cut = Vec::new();
        for (i, r) in std::mem::take(&mut roads.lines).into_iter().enumerate() {
            if i < drawn || r.kind == roads::RoadKind::Square || !r.points.iter().any(inside) {
                cut.push(r);
                continue;
            }
            for piece in r.points.split(inside) {
                if piece.len() >= 6 {
                    cut.push(roads::Road { points: piece.to_vec(), kind: r.kind, width: r.width });
                }
            }
        }
        roads.lines = cut;
        // A door with no path at it: a path to the nearest road.
        let cells = roads.cells(&area);
        let mut links = Vec::new();
        for b in &buildings.placed {
            let front = b.front();
            if (-2..=2).any(|k| (-2..=2).any(|j| cells.contains_key(&(front[0] + k, front[1] + j)))) {
                continue;
            }
            let Some(&(x, z)) = cells.keys().min_by_key(|c| (dist2([c.0, c.1], front), **c)) else { continue };
            if dist2([x, z], front) > 40 * 40 {
                continue;
            }
            let taken: roads::Cells = buildings.placed.iter().flat_map(|p| (p.min[2]..=p.max[2]).flat_map(move |z| (p.min[0]..=p.max[0]).map(move |x| (x, z)))).collect();
            let path = roads::route(ground, &area, &taken, front, [x, z], 1);
            if path.len() >= 2 {
                links.push(roads::Road { points: path, kind: roads::RoadKind::Side, width: 2 });
            }
        }
        roads.lines.extend(links);
        // The paths at their smoothed heights, whatever the land under the
        // buildings beside them was levelled to.
        // Each building's door at the height of the path, as smoothed, in
        // front of it (a block or two up or down), the land under it
        // levelled again.
        let cells = roads.cells(&area);
        let smooth = roads::path_heights(ground, &cells, &HashMap::new());
        let mut moved = false;
        for b in buildings.placed.iter_mut() {
            let f = b.front();
            let at = (-1..=1).flat_map(|k| (-1..=1).map(move |j| (f[0] + k, f[1] + j))).find(|c| cells.contains_key(c));
            let Some(c) = at else { continue };
            let dy = smooth.get(&c).copied().unwrap_or_else(|| ground.floor(c.0, c.1)) - b.door[1];
            if dy != 0 && dy.abs() <= 2 {
                b.origin[1] += dy;
                b.min[1] += dy;
                b.max[1] += dy;
                b.door[1] += dy;
                moved = true;
            }
        }
        if moved {
            buildings.heights = buildings::levelled(&buildings.placed, &buildings.fields, ground);
        }
        // The path at each door, and the land just in front of it, at the
        // door's level.
        let mut pins: HashMap<(i32, i32), i32> = HashMap::new();
        for b in &buildings.placed {
            let s = b.facing.step();
            let f = b.front();
            let front = (f[0], f[1]);
            for c in [front, (front.0 + s[0], front.1 + s[1]), (front.0 + s[1].abs(), front.1 + s[0].abs()), (front.0 - s[1].abs(), front.1 - s[0].abs())] {
                pins.entry(c).or_insert(b.door[1]);
            }
        }
        // The stalls on the square as it is graded, each on its floor.
        let reserved = walls.as_ref().map(|w| w.reserved()).unwrap_or_default();
        let mut graded = buildings.height_map();
        graded.extend(roads::path_heights(ground, &cells, &pins));
        let mut props = props::props(&Adapted { inner: ground, heights: graded.clone() }, &area, &site, &roads, &reserved, &buildings, theme, p, req.seed);
        // Each stall at the mean height of the square under it: the least
        // cut and fill.
        for b in props.placed.iter_mut().filter(|b| b.kind == "market").chain(buildings.placed.iter_mut().filter(|b| theme.kind(&b.kind).is_some_and(|t| t.middle))) {
            let (mut sum, mut n) = (0, 0);
            for z in b.min[2]..=b.max[2] {
                for x in b.min[0]..=b.max[0] {
                    sum += graded.get(&(x, z)).copied().unwrap_or_else(|| ground.floor(x, z));
                    n += 1;
                }
            }
            let dy = (sum as f32 / n.max(1) as f32).round() as i32 - b.door[1];
            b.origin[1] += dy;
            b.min[1] += dy;
            b.max[1] += dy;
            b.door[1] += dy;
        }
        for b in props.placed.iter().filter(|b| b.kind == "market").chain(buildings.placed.iter().filter(|b| theme.kind(&b.kind).is_some_and(|t| t.middle))) {
            for z in b.min[2]..=b.max[2] {
                for x in b.min[0]..=b.max[0] {
                    pins.insert((x, z), b.door[1]);
                }
            }
        }
        let path_h = roads::path_heights(ground, &cells, &pins);
        buildings.heights.retain(|e| !cells.contains_key(&(e.0[0], e.0[1])) && !pins.contains_key(&(e.0[0], e.0[1])));
        buildings.heights.extend(path_h.iter().map(|(c, h)| ([c.0, c.1], *h)));
        buildings.heights.extend(pins.iter().filter(|(c, h)| !cells.contains_key(c) && ground.floor(c.0, c.1) != **h).map(|(c, h)| ([c.0, c.1], *h)));
        buildings.heights.sort();
        return Ok((Stages { area, site, roads, walls, plots, buildings, props }, jigsaw));
    }
    let reserved = walls.as_ref().map(|w| w.reserved()).unwrap_or_default();
    let props = props::props(ground, &area, &site, &roads, &reserved, &buildings, theme, p, req.seed);
    Ok((Stages { area, site, roads, walls, plots, buildings, props }, jigsaw))
}

/// Build the village `req` asks for on `ground`: the six stages, laid.
pub fn build(lib: Option<&Library>, ground: &dyn Ground, req: &Request) -> Result<Built, String> {
    let (stages, jigsaw) = stages(lib, ground, req)?;
    lay::lay(lib, &lay::DiskPlans::default(), ground, req.theme, &req.params, &stages, jigsaw.as_ref(), req.seed, req.id)
}

#[cfg(test)]
mod tests;
