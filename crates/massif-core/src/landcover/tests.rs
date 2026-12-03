use super::*;
use crate::auto::Steps;
use crate::coords::local_index;
use crate::history::History;
use crate::tile::{NO_FLUID, Tile};
use crate::world::{Dimension, DimensionKind, World, WorldMeta};

#[test]
fn classes_become_the_biomes_of_their_climate() {
    use class::*;
    // Hawaii: wet forest low, shrubland higher, bare lava at the summit.
    let hilo = temperature(19.7, 100.0);
    assert_eq!(biome_of(TREES, hilo), Some("minecraft:jungle"));
    assert_eq!(biome_of(SHRUBLAND, temperature(19.7, 2500.0)), Some("minecraft:plains"));
    assert_eq!(biome_of(BARE, temperature(19.8, 4200.0)), Some("minecraft:stony_peaks"));
    // A hot desert, a temperate forest, a boreal one.
    assert_eq!(biome_of(BARE, temperature(25.0, 300.0)), Some("minecraft:desert"));
    assert_eq!(biome_of(TREES, temperature(50.0, 100.0)), Some("minecraft:birch_forest"));
    assert_eq!(biome_of(TREES, temperature(43.0, 200.0)), Some("minecraft:forest"));
    assert_eq!(biome_of(TREES, temperature(62.0, 200.0)), Some("minecraft:taiga"));
    assert_eq!(biome_of(SHRUBLAND, temperature(10.0, 400.0)), Some("minecraft:savanna"));
    assert_eq!(biome_of(SNOW, temperature(46.0, 4000.0)), Some("minecraft:frozen_peaks"));
    assert_eq!(biome_of(WETLAND, 15.0), Some("minecraft:swamp"));
    assert_eq!(biome_of(MANGROVES, 25.0), Some("minecraft:mangrove_swamp"));
    assert_eq!((biome_of(WATER, 15.0), biome_of(0, 15.0)), (None, None));
    // Every biome named is the game's.
    let reg = Registry::vanilla();
    for class in [10, 20, 30, 40, 50, 60, 70, 90, 95, 100] {
        for t in [-20.0, -5.0, 1.0, 5.0, 10.0, 15.0, 20.0, 27.0] {
            let id = biome_of(class, t).unwrap();
            assert!(reg.biome_by_id(id).is_some(), "{id}");
        }
    }
    assert_eq!(tile_name(18, -156), "N18W156");
    assert_eq!(tile_name(-3, 9), "S03E009");
}

/// A raster laid over a map: trees in the west, bare land in the east,
/// a lake left as it is; biomes and vegetation layers by class, the edge
/// between them ragged.
#[test]
fn a_land_cover_paints_biomes_and_vegetation() {
    let mut world = World::new(WorldMeta::default());
    let reg = world.registry.clone();
    let grass = reg.terrain_by_name("Grass").unwrap().0;
    let mut dim = Dimension::new(DimensionKind::Overworld, -64, 320);
    for tx in 0..2 {
        let mut tile = Tile::ground(70.0, grass, NO_FLUID);
        if tx == 0 {
            for z in 0..8 {
                for x in 0..8 {
                    let i = local_index(x, z);
                    tile.top.set(i, 60.0);
                    tile.fluid.set(i, 62);
                }
            }
        }
        dim.ground_mut().insert(TilePos::new(tx, 0), tile);
    }
    world.dims = vec![dim];
    // 256 × 128 blocks at a block a metre, around 25° N.
    let area = Area { lat: 25.0, lon: 10.0, blocks_per_metre: 1.0, width: 256, depth: 128 };
    let b = area.bounds();
    let mut raster = Raster::new(&b, 0);
    let mid = (b.west + b.east) / 2.0;
    for y in 0..raster.height {
        for x in 0..raster.width {
            let lon = raster.west + (x as f64 + 0.5) * raster.deg;
            raster.classes[y * raster.width + x] = if lon < mid { class::TREES } else { class::BARE };
        }
    }
    let fit = Fit { datum: 0.0, sea: 62.0, up: 1.0, down: 1.0, low: -64.0, high: 320.0 };
    let mut history = History::new(2);
    history.begin("land cover", 0);
    let painted = paint(&mut history.edit(&mut world, 0), &reg, &raster, &area, (0, 0), &fit, BlockRect::new(0, 0, 256, 128), &Steps::default());
    history.commit();
    world.registry = painted.registry.clone().unwrap();
    assert!(painted.columns > 32_000, "{}", painted.columns);
    let jungle = reg.biome_by_id("minecraft:jungle").unwrap().0;
    let desert = reg.biome_by_id("minecraft:desert").unwrap().0;
    let veg = crate::populate::install_vegetation(&mut world.registry.clone());
    let at = |x: i32, z: i32| {
        let t = world.dims[0].ground().view(TilePos::new(x / 128, 0)).unwrap();
        let i = local_index(x % 128, z);
        (t.biome.get(i), t.annotations.get(i))
    };
    assert_eq!(at(30, 60), (jungle, veg[0]));
    assert_eq!(at(220, 60), (desert, veg[3]));
    assert_eq!(at(3, 3).1, 0, "the lake left as it is");
    // The edge is ragged: along it, the columns a few blocks either side
    // are mixed.
    let row: Vec<u16> = (0..128).map(|z| at(128, z).0).collect();
    assert!(row.contains(&jungle) && row.contains(&desert), "a ragged edge");
}

/// Trees in a hot desert are an oasis: a desert, its vegetation dense.
#[test]
fn green_land_in_a_hot_desert_is_an_oasis() {
    let area = Area { lat: 23.1, lon: 53.8, blocks_per_metre: 0.125, width: 256, depth: 128 };
    let b = area.bounds();
    let mut raster = Raster::new(&b, 0);
    let (w, h) = (raster.width, raster.height);
    for y in 0..h {
        for x in 0..w {
            let grove = (x as i64 - w as i64 / 2).abs() < 20 && (y as i64 - h as i64 / 2).abs() < 20;
            raster.classes[y * w + x] = if grove { class::TREES } else { class::BARE };
        }
    }
    let mut world = World::new(WorldMeta::default());
    let reg = world.registry.clone();
    let mut dim = Dimension::new(DimensionKind::Overworld, -64, 320);
    for tx in 0..2 {
        dim.ground_mut().insert(TilePos::new(tx, 0), Tile::ground(70.0, reg.terrain_by_name("Sand").unwrap().0, NO_FLUID));
    }
    world.dims = vec![dim];
    let fit = Fit { datum: 0.0, sea: 62.0, up: 0.125, down: 0.125, low: -64.0, high: 320.0 };
    let mut history = History::new(2);
    history.begin("land cover", 0);
    let painted = paint(&mut history.edit(&mut world, 0), &reg, &raster, &area, (0, 0), &fit, BlockRect::new(0, 0, 256, 128), &Steps::default());
    history.commit();
    let veg = crate::populate::install_vegetation(&mut painted.registry.clone().unwrap());
    let t = world.dims[0].ground().view(TilePos::new(1, 0)).unwrap();
    let i = local_index(0, 64);
    assert_eq!(t.biome.get(i), reg.biome_by_id("minecraft:desert").unwrap().0, "the grove is the desert's");
    assert_eq!(t.annotations.get(i), veg[0], "its vegetation dense");
}
