//! `massif-cli render`, `spawn` and `stats`: a finished world seen from
//! above, its spawn set where a player can stand, and what it is made of,
//! for people and for models checking a map without opening the editor.
//! Each prints one JSON object on the standard output.

use super::{Args, Res};
use massif_core::compose::{AutoBiomes, BiomeColumn, TileStack, block_top};
use massif_core::coords::{TILE_SIZE, TilePos, local_index};
use massif_core::registry::{BiomeId, TerrainId};
use massif_core::tile::NO_FLUID;
use massif_core::world::World;
use rayon::prelude::*;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::path::PathBuf;

/// What a column holds, seen from above.
#[derive(Clone, Copy)]
struct Column {
    /// The top of its ground (NaN: no ground, outside the map).
    top: f32,
    terrain: u16,
    /// The depth of the fluid over it (0: dry).
    depth: f32,
    biome: u16,
    /// 2: a trunk stands in it, 1: a tree layer is painted on it, 0: neither.
    trees: u8,
}

const NONE: Column = Column { top: f32::NAN, terrain: 0, depth: 0.0, biome: 0, trees: 0 };

/// A square of the map sampled a column a pixel, `step` blocks apart.
struct Samples {
    x0: i32,
    z0: i32,
    step: f64,
    w: usize,
    h: usize,
    cols: Vec<Column>,
}

impl Samples {
    fn at(&self, x: usize, z: usize) -> &Column {
        &self.cols[z * self.w + x]
    }

    /// The height at a pixel, its own where a neighbour has no ground.
    fn top_or(&self, x: isize, z: isize, own: f32) -> f32 {
        let (x, z) = (x.clamp(0, self.w as isize - 1) as usize, z.clamp(0, self.h as isize - 1) as usize);
        let t = self.at(x, z).top;
        if t.is_nan() { own } else { t }
    }

    /// The slope at a pixel, in degrees.
    fn slope(&self, x: usize, z: usize) -> f32 {
        let own = self.at(x, z).top;
        let (xi, zi) = (x as isize, z as isize);
        let dx = (self.top_or(xi + 1, zi, own) - self.top_or(xi - 1, zi, own)) / (2.0 * self.step as f32);
        let dz = (self.top_or(xi, zi + 1, own) - self.top_or(xi, zi - 1, own)) / (2.0 * self.step as f32);
        (dx * dx + dz * dz).sqrt().atan().to_degrees()
    }
}

/// A square of blocks: `X,Z,SIZE` (its north-west corner and side), or the
/// whole map.
fn area(world: &World, given: Option<String>) -> Res<(i32, i32, i32, i32)> {
    match given {
        Some(a) => {
            let v: Vec<i32> = a.split(',').map(|v| v.trim().parse().map_err(|_| format!("--area X,Z,SIZE in blocks, not {a}"))).collect::<Res<_>>()?;
            match v[..] {
                [x, z, s] if s > 0 => Ok((x, z, s, s)),
                [x, z, w, d] if w > 0 && d > 0 => Ok((x, z, w, d)),
                _ => Err(format!("--area X,Z,SIZE in blocks (the north-west corner, then the side), not {a}")),
            }
        }
        None => {
            let (lo, hi) = world.dims.first().and_then(|d| d.bounds()).ok_or("the map has no ground")?;
            Ok((lo.x * TILE_SIZE, lo.z * TILE_SIZE, (hi.x - lo.x + 1) * TILE_SIZE, (hi.z - lo.z + 1) * TILE_SIZE))
        }
    }
}

/// Samples `(x0, z0, w, d)` at most `max` pixels on its longer side, never
/// finer than a block a pixel.
fn sample(world: &World, (x0, z0, w, d): (i32, i32, i32, i32), max: u32) -> Samples {
    let dim = &world.dims[0];
    let step = (w.max(d) as f64 / max.max(1) as f64).max(1.0);
    let (pw, ph) = (((w as f64 / step).round() as usize).max(1), ((d as f64 / step).round() as usize).max(1));
    let at = |p: usize, origin: i32| (origin as f64 + (p as f64 + 0.5) * step).floor() as i32;
    let reg = &world.registry;
    let auto = AutoBiomes::new(reg, world.meta.sea_level, dim.min_y);
    let rows: Vec<Vec<Column>> = (0..ph)
        .into_par_iter()
        .map(|py| {
            let z = at(py, z0);
            let mut row = Vec::with_capacity(pw);
            let mut stack: Option<(TilePos, Option<TileStack>)> = None;
            let (mut spans, mut biomes) = (Vec::new(), BiomeColumn::default());
            for px in 0..pw {
                let x = at(px, x0);
                let pos = TilePos::containing(x, z);
                if stack.as_ref().is_none_or(|(p, _)| *p != pos) {
                    stack = Some((pos, TileStack::from_above(dim, pos, false)));
                }
                let Some(s) = stack.as_ref().and_then(|(_, s)| s.as_ref()) else {
                    row.push(NONE);
                    continue;
                };
                let cell = local_index(x, z);
                let Some((top, terrain)) = s.surface(cell, &mut spans) else {
                    row.push(NONE);
                    continue;
                };
                let fluid = s.ground().fluid.get(cell);
                let depth = if fluid != NO_FLUID { (fluid as f32 - top).max(0.0) } else { 0.0 };
                s.biome_column(cell, reg, &auto, || Some((block_top(top), terrain)), &mut biomes);
                let trees = u8::from(s.ground().objects.get(cell) != 0);
                row.push(Column { top, terrain: terrain.0, depth, biome: biomes.base, trees });
            }
            row
        })
        .collect();
    let mut s = Samples { x0, z0, step, w: pw, h: ph, cols: rows.into_iter().flatten().collect() };
    for t in dim.forest.trees() {
        let (px, pz) = (((t.x - x0) as f64 / step).floor(), ((t.z - z0) as f64 / step).floor());
        if px >= 0.0 && pz >= 0.0 && (px as usize) < s.w && (pz as usize) < s.h {
            let i = pz as usize * s.w + px as usize;
            s.cols[i].trees = 2;
        }
    }
    s
}

fn hex(c: [u8; 3]) -> String {
    format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2])
}

fn mix(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [0, 1, 2].map(|k| a[k] + (b[k] - a[k]) * t.clamp(0.0, 1.0))
}

/// Heights in colour: blues under the sea, greens to browns to white above.
fn height_colour(h: f32, sea: f32, hi: f32) -> [f32; 3] {
    if h < sea {
        return mix([70.0, 130.0, 200.0], [10.0, 30.0, 90.0], (sea - h) / 64.0);
    }
    let t = ((h - sea) / (hi - sea).max(1.0)).clamp(0.0, 1.0);
    let stops = [(0.0, [70.0, 140.0, 60.0]), (0.35, [200.0, 190.0, 90.0]), (0.7, [130.0, 90.0, 60.0]), (1.0, [250.0, 250.0, 250.0])];
    for w in stops.windows(2) {
        if t <= w[1].0 {
            return mix(w[0].1, w[1].1, (t - w[0].0) / (w[1].0 - w[0].0));
        }
    }
    stops[3].1
}

const VIEWS: &str = "height, biome, terrain, water, trees, slope or relief";
const VOID: [u8; 3] = [24, 24, 27];

/// `massif-cli render <world.massif> <out.png> [--view V] [--area X,Z,SIZE] [--pixels N]`
pub fn cmd_render(mut args: Args) -> Res<()> {
    let view = args.option("--view")?.unwrap_or_else(|| "relief".into());
    let given = args.option("--area")?;
    let pixels: Option<u32> = args.option("--pixels")?.map(|p| p.parse().map_err(|_| "--pixels: a whole number")).transpose()?;
    let [path, out] = args.positional(["<world.massif>", "<out.png>"])?;
    if !VIEWS.replace(" or", ",").split(", ").any(|v| v == view) {
        return Err(format!("--view: {VIEWS}, not {view}"));
    }
    let world = massif_format::load(&path).map_err(|e| e.to_string())?;
    let rect = area(&world, given)?;
    // A block a pixel up to 1024 blocks, the whole map in 1024 pixels past.
    let max = pixels.unwrap_or(rect.2.max(rect.3).min(1024) as u32).clamp(1, 8192);
    let s = sample(&world, rect, max);
    let reg = &world.registry;
    let sea = world.meta.sea_level as f32;
    let hi = s.cols.iter().map(|c| c.top).filter(|t| !t.is_nan()).fold(sea + 1.0, f32::max);
    let light = [-0.5f32, std::f32::consts::FRAC_1_SQRT_2, -0.5];
    let mut counts: HashMap<u16, usize> = HashMap::new();
    let mut img = image::RgbImage::new(s.w as u32, s.h as u32);
    for z in 0..s.h {
        for x in 0..s.w {
            let c = *s.at(x, z);
            if c.top.is_nan() {
                img.put_pixel(x as u32, z as u32, image::Rgb(VOID));
                continue;
            }
            let (xi, zi) = (x as isize, z as isize);
            let dx = (s.top_or(xi + 1, zi, c.top) - s.top_or(xi - 1, zi, c.top)) / (2.0 * s.step as f32);
            let dz = (s.top_or(xi, zi + 1, c.top) - s.top_or(xi, zi - 1, c.top)) / (2.0 * s.step as f32);
            let lit = ((-dx * light[0] + light[1] - dz * light[2]) / (dx * dx + 1.0 + dz * dz).sqrt() / light[1]).clamp(0.3, 1.3);
            let water = |base: [f32; 3]| if c.depth > 0.0 { mix(base, if world.meta.lava { [238.0, 112.0, 22.0] } else { [48.0, 96.0, 200.0] }, 0.5 + 0.42 * (c.depth / 18.0).min(1.0)) } else { base };
            let rgb: [f32; 3] = match view.as_str() {
                "height" => height_colour(c.top, sea, hi),
                "biome" => {
                    *counts.entry(c.biome).or_default() += 1;
                    reg.biome(BiomeId(c.biome)).color.map(|v| v as f32 * (0.85 + 0.15 * lit))
                }
                "terrain" => {
                    *counts.entry(c.terrain).or_default() += 1;
                    water(reg.terrain(TerrainId(c.terrain)).color.map(|v| v as f32 * (0.7 + 0.3 * lit)))
                }
                "water" => match c.depth {
                    d if d > 0.0 => mix([120.0, 170.0, 230.0], [10.0, 30.0, 110.0], d / 32.0),
                    _ => [200.0, 196.0, 186.0].map(|v| v * (0.8 + 0.2 * lit)),
                },
                "trees" => match (c.trees, c.depth > 0.0) {
                    (2, _) => [20.0, 90.0, 30.0],
                    (1, _) => [110.0, 180.0, 90.0],
                    (_, true) => [150.0, 180.0, 220.0],
                    _ => [205.0, 200.0, 190.0].map(|v| v * (0.8 + 0.2 * lit)),
                },
                "slope" => {
                    let a = s.slope(x, z);
                    let t = (a / 60.0).clamp(0.0, 1.0);
                    if t < 0.5 { mix([60.0, 160.0, 70.0], [230.0, 210.0, 60.0], t * 2.0) } else { mix([230.0, 210.0, 60.0], [200.0, 40.0, 40.0], t * 2.0 - 1.0) }
                }
                _ => water(reg.terrain(TerrainId(c.terrain)).color.map(|v| v as f32 * lit)),
            };
            img.put_pixel(x as u32, z as u32, image::Rgb(rgb.map(|v| v.round().clamp(0.0, 255.0) as u8)));
        }
    }
    img.save(&out).map_err(|e| format!("{}: {e}", out.display()))?;
    let total = counts.values().sum::<usize>().max(1) as f64;
    let mut legend: Vec<(u16, usize)> = counts.into_iter().collect();
    legend.sort_by_key(|b| std::cmp::Reverse(b.1));
    let legend: Vec<Value> = legend
        .iter()
        .take(32)
        .map(|&(id, n)| {
            let pct = (n as f64 * 1000.0 / total).round() / 10.0;
            if view == "biome" {
                let b = reg.biome(BiomeId(id));
                json!({ "biome": b.id, "colour": hex(b.color), "pct": pct })
            } else {
                let t = reg.terrain(TerrainId(id));
                json!({ "terrain": t.name, "colour": hex(t.color), "pct": pct })
            }
        })
        .collect();
    let key = match view.as_str() {
        "height" => json!(format!("blue under the sea ({sea}), green to yellow to brown to white from the sea up to {hi:.0}")),
        "water" => json!("blue: water, darker the deeper (32 blocks and more darkest); grey: dry"),
        "trees" => json!("dark green: a trunk; light green: a painted tree layer; pale blue: water; grey: neither"),
        "slope" => json!("green: flat, yellow: 30°, red: 60° and steeper"),
        "relief" => json!("terrain colours lit from the north-west, water in blue"),
        _ => Value::Array(legend),
    };
    println!(
        "{}",
        json!({ "out": out.display().to_string(), "view": view, "area": [rect.0, rect.1, rect.2, rect.3], "pixels": [s.w, s.h], "blocks_per_pixel": s.step, "north": "up", "key": key, "void": hex(VOID) })
    );
    Ok(())
}

/// Blocks a player should not stand on nor in.
const UNSAFE: &[&str] = &["lava", "magma", "cactus", "powder_snow", "fire", "campfire", "sweet_berry", "pointed_dripstone", "water", "wither_rose", "sculk_sensor", "sculk_shrieker"];

/// Whether a player stands safely on column `(x, z)`: the spawn's `y` (the
/// block over its ground), or why not.
fn safe_at(world: &World, mat: &massif_core::compose::Materializer, x: i32, z: i32) -> Result<i32, String> {
    let dim = &world.dims[0];
    let stack = TileStack::new(dim, TilePos::containing(x, z), false).ok_or("outside the map")?;
    let cell = local_index(x, z);
    let (mut spans, mut fluids) = (Vec::new(), Vec::new());
    stack.spans(cell, &mut spans);
    let top = *spans.last().ok_or("no ground")?;
    stack.fluids(cell, &spans, &mut fluids);
    if fluids.last().is_some_and(|f| f.0 >= top.y1 && f.1 > f.0) {
        return Err(if world.meta.lava { "under lava".into() } else { "under water".into() });
    }
    let y = top.y1;
    if y + 2 > dim.max_y {
        return Err("no room above the ground".into());
    }
    let block = &world.registry.block(mat.block(&top, x, y - 1, z, false)).state;
    if let Some(bad) = UNSAFE.iter().find(|b| block.contains(**b)) {
        return Err(format!("stands on {block} ({bad})"));
    }
    // Ground under the feet of the neighbours too: never on the edge of a drop.
    for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
        let (nx, nz) = (x + dx, z + dz);
        let Some(n) = TileStack::new(dim, TilePos::containing(nx, nz), false) else { return Err("at the edge of the map".into()) };
        n.spans(local_index(nx, nz), &mut spans);
        let ny = spans.last().map_or(dim.min_y, |s| s.y1);
        if (ny - y).abs() > 2 {
            return Err(format!("a drop or a wall of {} blocks beside it", (ny - y).abs()));
        }
    }
    if dim.forest.in_tile(TilePos::containing(x, z)).iter().any(|t| (t.x - x).abs() <= 2 && (t.z - z).abs() <= 2) {
        return Err("a tree stands within 2 blocks".into());
    }
    Ok(y)
}

/// `massif-cli spawn <world.massif> [<x> <z>] [--out FILE] [--exact] [--radius R]`
pub fn cmd_spawn(mut args: Args) -> Res<()> {
    let out = args.option("--out")?.map(PathBuf::from);
    let exact = args.flag("--exact");
    let radius: i32 = args.option("--radius")?.map(|p| p.parse().map_err(|_| "--radius: blocks")).transpose()?.unwrap_or(64).clamp(0, 1024);
    let mut rest = args.0.into_iter();
    let path = PathBuf::from(rest.next().ok_or("spawn needs <world.massif>")?);
    let coords: Vec<i32> = rest.map(|a| a.parse::<i32>().map_err(|_| format!("not a block coordinate: {a}"))).collect::<Res<_>>()?;
    let mut world = massif_format::load(&path).map_err(|e| e.to_string())?;
    let before = world.meta.spawn;
    let (x, z) = match coords[..] {
        [] => (before[0], before[2]),
        [x, z] => (x, z),
        _ => return Err("spawn takes <x> <z>, or nothing to check the spawn the world has".into()),
    };
    let mat = massif_core::compose::Materializer::new(&world.registry, world.meta.seed, world.dims[0].min_y);
    let asked = safe_at(&world, &mat, x, z);
    let found = match (&asked, exact) {
        (Ok(y), _) => Some((x, *y, z)),
        (Err(_), true) => None,
        // The nearest safe column, ring by ring.
        (Err(_), false) => (1..=radius).find_map(|r| {
            let ring = (-r..=r).flat_map(|d| [(x + d, z - r), (x + d, z + r), (x - r, z + d), (x + r, z + d)]);
            let mut best: Option<(i32, i32, i32, i32)> = None;
            for (cx, cz) in ring {
                if let Ok(y) = safe_at(&world, &mat, cx, cz) {
                    let d2 = (cx - x).pow(2) + (cz - z).pow(2);
                    if best.is_none_or(|b| d2 < b.3) {
                        best = Some((cx, y, cz, d2));
                    }
                }
            }
            best.map(|(a, b, c, _)| (a, b, c))
        }),
    };
    let reason = asked.as_ref().err().cloned();
    let Some((sx, sy, sz)) = found else {
        println!("{}", json!({ "asked": [x, z], "safe": false, "why": reason, "spawn": before, "written": false }));
        return Err(match exact {
            true => "the column asked is not safe (--exact): nothing written".into(),
            false => format!("no safe column within {radius} blocks: nothing written"),
        });
    };
    let checking = coords.is_empty() && out.is_none();
    let mut written = false;
    if !checking {
        world.meta.spawn = [sx, sy, sz];
        let target = out.unwrap_or_else(|| path.clone());
        massif_format::save(&world.snapshot(), &target).map_err(|e| e.to_string())?;
        written = true;
    }
    println!(
        "{}",
        json!({ "asked": [x, z], "safe": reason.is_none(), "why": reason, "spawn": [sx, sy, sz], "moved_by": (((sx - x).pow(2) + (sz - z).pow(2)) as f64).sqrt().round(), "was": before, "written": written })
    );
    Ok(())
}

/// `massif-cli stats <world.massif> [--area X,Z,SIZE] [--step N] [--bin N]`
pub fn cmd_stats(mut args: Args) -> Res<()> {
    let given = args.option("--area")?;
    let step: Option<u32> = args.option("--step")?.map(|p| p.parse().map_err(|_| "--step: blocks between samples")).transpose()?;
    let bin: i32 = args.option("--bin")?.map(|p| p.parse().map_err(|_| "--bin: blocks a bar of the histogram")).transpose()?.unwrap_or(16).max(1);
    let [path] = args.positional(["<world.massif>"])?;
    let world = massif_format::load(&path).map_err(|e| e.to_string())?;
    let rect = area(&world, given)?;
    let side = rect.2.max(rect.3) as u32;
    // A block a sample up to 4096 blocks: past that, every few blocks.
    let max = match step {
        Some(s) => side.div_ceil(s.max(1)),
        None => side.min(4096),
    };
    let s = sample(&world, rect, max);
    let reg = &world.registry;
    let sea = world.meta.sea_level as f32;
    let cell = s.step * s.step;
    let blocks = |n: usize| (n as f64 * cell).round();
    let pct = |n: usize, of: usize| (n as f64 * 1000.0 / of.max(1) as f64).round() / 10.0;
    let ground: Vec<&Column> = s.cols.iter().filter(|c| !c.top.is_nan()).collect();
    let n = ground.len();
    let wet = ground.iter().filter(|c| c.depth > 0.0).count();
    let land = n - wet;
    // Heights of the ground, wet or dry.
    let mut tops: Vec<f32> = ground.iter().map(|c| c.top).collect();
    tops.sort_by(f32::total_cmp);
    let q = |f: f64| tops.get(((tops.len().max(1) - 1) as f64 * f).round() as usize).copied().unwrap_or(f32::NAN);
    let mut hist: std::collections::BTreeMap<i32, usize> = Default::default();
    for t in &tops {
        *hist.entry((block_top(*t) - 1).div_euclid(bin) * bin).or_default() += 1;
    }
    let histogram: Vec<Value> = hist.iter().map(|(lo, k)| json!({ "from": lo, "to": lo + bin - 1, "pct": pct(*k, n) })).collect();
    let mut biomes: HashMap<u16, usize> = HashMap::new();
    let mut terrains: HashMap<u16, usize> = HashMap::new();
    for c in &ground {
        *biomes.entry(c.biome).or_default() += 1;
        *terrains.entry(c.terrain).or_default() += 1;
    }
    let ranked = |m: HashMap<u16, usize>| {
        let mut v: Vec<(u16, usize)> = m.into_iter().collect();
        v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        v
    };
    let biomes: Vec<Value> = ranked(biomes).into_iter().map(|(id, k)| json!({ "biome": reg.biome(BiomeId(id)).id, "blocks": blocks(k), "pct": pct(k, n) })).collect();
    let terrains: Vec<Value> = ranked(terrains).into_iter().map(|(id, k)| json!({ "terrain": reg.terrain(TerrainId(id)).name, "blocks": blocks(k), "pct": pct(k, n) })).collect();
    // Landmasses: dry columns joined by their sides.
    let mut mark = vec![u32::MAX; s.cols.len()];
    let mut masses: Vec<(usize, [usize; 4], f64, f64, f32)> = Vec::new();
    let dry = |i: usize| !s.cols[i].top.is_nan() && s.cols[i].depth <= 0.0;
    let mut todo = Vec::new();
    for start in 0..s.cols.len() {
        if mark[start] != u32::MAX || !dry(start) {
            continue;
        }
        let id = masses.len() as u32;
        let (mut count, mut bb, mut sx, mut sz, mut peak) = (0usize, [usize::MAX, usize::MAX, 0, 0], 0.0f64, 0.0f64, f32::MIN);
        mark[start] = id;
        todo.push(start);
        while let Some(i) = todo.pop() {
            let (x, z) = (i % s.w, i / s.w);
            count += 1;
            bb = [bb[0].min(x), bb[1].min(z), bb[2].max(x), bb[3].max(z)];
            sx += x as f64;
            sz += z as f64;
            peak = peak.max(s.cols[i].top);
            let mut go = |j: usize| {
                if mark[j] == u32::MAX && dry(j) {
                    mark[j] = id;
                    todo.push(j);
                }
            };
            if x > 0 { go(i - 1) }
            if x + 1 < s.w { go(i + 1) }
            if z > 0 { go(i - s.w) }
            if z + 1 < s.h { go(i + s.w) }
        }
        masses.push((count, bb, sx / count as f64, sz / count as f64, peak));
    }
    masses.sort_by_key(|m| std::cmp::Reverse(m.0));
    let block = |p: f64, o: i32| (o as f64 + (p + 0.5) * s.step).floor() as i64;
    let listed: Vec<Value> = masses
        .iter()
        .take(24)
        .map(|(k, bb, cx, cz, peak)| {
            json!({ "blocks": blocks(*k), "pct_of_land": pct(*k, land), "pct_of_area": pct(*k, n), "centre": [block(*cx, s.x0), block(*cz, s.z0)],
                    "box": [block(bb[0] as f64, s.x0), block(bb[1] as f64, s.z0), block(bb[2] as f64, s.x0), block(bb[3] as f64, s.z0)], "highest": peak.round() })
        })
        .collect();
    let small = masses.iter().filter(|m| (m.0 as f64 * cell) < 64.0).count();
    let trunks = world.dims[0].forest.trees().filter(|t| t.x >= rect.0 && t.z >= rect.1 && t.x < rect.0 + rect.2 && t.z < rect.1 + rect.3).count();
    let painted = ground.iter().filter(|c| c.trees == 1).count();
    let mean = tops.iter().map(|t| *t as f64).sum::<f64>() / n.max(1) as f64;
    println!(
        "{}",
        json!({
            "area": [rect.0, rect.1, rect.2, rect.3],
            "blocks_per_sample": s.step,
            "sea_level": sea,
            "columns": blocks(n),
            "void_pct": pct(s.cols.len() - n, s.cols.len()),
            "land_pct": pct(land, n),
            "water_pct": pct(wet, n),
            "height": { "min": q(0.0).round(), "p10": q(0.1).round(), "median": q(0.5).round(), "mean": mean.round(), "p90": q(0.9).round(), "max": q(1.0).round(), "bin": bin, "histogram": histogram },
            "landmasses": { "count": masses.len(), "under_64_blocks": small, "largest": listed },
            "biomes": biomes,
            "terrains": terrains,
            "trees": { "trunks": trunks, "painted_tree_layer_pct": pct(painted, n) }
        })
    );
    Ok(())
}
