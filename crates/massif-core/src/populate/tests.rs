use super::*;
use crate::auto::AutoRules;
use crate::history::History;
use crate::tile::{NO_FLUID, Tile};
use crate::world::{DimensionKind, World, WorldMeta};

/// Four tiles: a plain of grass with a lake, a forest, a sandy desert and
/// a steep stony slope; the forest painted as such, the rest automatic.
fn sample() -> World {
    let mut world = World::new(WorldMeta::default());
    let reg = world.registry.clone();
    let t = |name: &str| reg.terrain_by_name(name).unwrap().0;
    let forest = reg.biome_by_id("minecraft:forest").unwrap().0;
    let desert = reg.biome_by_id("minecraft:desert").unwrap().0;
    let mut dim = Dimension::new(DimensionKind::Overworld, -64, 320);
    for (tz, tx) in [(0, 0), (0, 1), (1, 0), (1, 1)] {
        let mut tile = Tile::ground(66.0, t("Grass"), NO_FLUID);
        for z in 0..128i32 {
            for x in 0..128i32 {
                let i = local_index(x, z);
                let (gx, gz) = (tx * 128 + x, tz * 128 + z);
                match (tx, tz) {
                    (0, 0) => {
                        if (gx - 64).pow(2) + (gz - 64).pow(2) < 30 * 30 {
                            tile.top.set(i, 58.0);
                            tile.fluid.set(i, 62);
                        } else if (gx - 64).pow(2) + (gz - 64).pow(2) < 36 * 36 {
                            tile.top.set(i, 62.0);
                        }
                    }
                    (1, 0) => tile.biome.set(i, forest),
                    (0, 1) => {
                        tile.terrain.set(i, t("Sand"));
                        tile.biome.set(i, desert);
                    }
                    _ => {
                        tile.top.set(i, 70.0 + x as f32 * 1.5);
                        tile.terrain.set(i, t("Stone"));
                    }
                }
            }
        }
        dim.ground_mut().insert(TilePos::new(tx, tz), tile);
    }
    world.dims = vec![dim];
    world
}

fn run(world: &mut World, settings: &Settings, area: Option<&Arc<Selection>>) -> Laid {
    let reg = world.registry.clone();
    let sea = world.meta.sea_level;
    let mut history = History::new(4);
    history.begin("Populate", 0);
    let laid = lay(&mut history.edit(world, 0), &reg, &AutoRules::default(), sea, settings, area, &Steps::default());
    history.commit();
    if let Some(r) = &laid.registry {
        world.registry = r.clone();
    }
    laid
}

/// A tile's cover, base object and sub-canopy planes.
type Planes = (TilePos, Vec<u16>, Vec<u16>, Vec<u16>);

fn planes(world: &World) -> Vec<Planes> {
    let mut out: Vec<_> = world.dims[0]
        .ground()
        .positions()
        .map(|p| {
            let t = world.dims[0].ground().view(p).unwrap();
            (p, (0..TILE_AREA).map(|i| t.cover.get(i)).collect(), (0..TILE_AREA).map(|i| t.objects.get(i)).collect(), (0..TILE_AREA).map(|i| t.understory.get(i)).collect())
        })
        .collect();
    out.sort_by_key(|p| (p.0.z, p.0.x));
    out
}

fn name_at(world: &World, pos: TilePos, x: i32, z: i32, objects: bool) -> Option<String> {
    let t = world.dims[0].ground().view(pos).unwrap();
    let i = local_index(x, z);
    if objects { world.registry.object_layer(t.objects.get(i)).map(|l| l.name.clone()) } else { world.registry.cover(t.cover.get(i)).map(|c| c.name.clone()) }
}

#[test]
fn biomes_get_their_own_trees_and_plants() {
    let mut world = sample();
    let laid = run(&mut world, &Settings::default(), None);
    assert!(laid.trees > 10_000 && laid.covers > 20_000, "{laid:?}");
    // The forest: oaks and birches.
    let count = |pos: TilePos, objects: bool, name: &str| (0..128).flat_map(|z| (0..128).map(move |x| (x, z))).filter(|&(x, z)| name_at(&world, pos, x, z, objects).as_deref() == Some(name)).count();
    assert!(count(TilePos::new(1, 0), true, "Oak and birch forest") > 12_000);
    // The desert: its plants on sand, no trees.
    assert!(count(TilePos::new(0, 1), false, "Dead bushes") + count(TilePos::new(0, 1), false, "Cacti") > 12_000);
    assert_eq!(count(TilePos::new(0, 1), true, "Oak and birch forest") + count(TilePos::new(0, 1), true, "Big oaks"), 0);
    // The lake: seagrass under water, cane on some of its bank.
    assert!(count(TilePos::new(0, 0), false, "Seagrass") > 300);
    assert!(count(TilePos::new(0, 0), false, "Sugar cane") > 5);
    // Every layer added is used: none left over, numbers in a row.
    let reg = &world.registry;
    let added: Vec<&str> = reg.object_layers.iter().map(|l| l.name.as_str()).collect();
    assert!(!added.contains(&"Rainforest giants") && !added.contains(&"Acacias"), "{added:?}");
    let all = planes(&world);
    for (_, c, o, u) in &all {
        assert!(c.iter().all(|&v| (v as usize) <= reg.covers.len()));
        assert!(o.iter().chain(u).all(|&v| (v as usize) <= reg.object_layers.len()));
    }
}

#[test]
fn the_same_seed_lays_the_same() {
    let (mut a, mut b, mut c) = (sample(), sample(), sample());
    let s = Settings::default();
    run(&mut a, &s, None);
    run(&mut b, &s, None);
    run(&mut c, &Settings { seed: 2, ..s }, None);
    assert_eq!(planes(&a), planes(&b));
    assert_eq!(a.registry, b.registry);
    assert_ne!(planes(&a), planes(&c));
}

#[test]
fn undo_puts_the_map_back_exactly() {
    let mut world = sample();
    let before = planes(&world);
    let reg = world.registry.clone();
    let mut history = History::new(4);
    history.begin("Populate", 0);
    let laid = lay(&mut history.edit(&mut world, 0), &reg, &AutoRules::default(), 62, &Settings::default(), None, &Steps::default());
    history.set_settings(&mut world, None, laid.registry.clone());
    history.commit();
    assert_ne!(planes(&world), before);
    assert_ne!(world.registry, reg);
    history.undo(&mut world);
    assert_eq!(planes(&world), before);
    assert_eq!(world.registry, reg);
    history.redo(&mut world);
    assert_eq!(Some(&world.registry), laid.registry.as_ref());
}

#[test]
fn painted_layers_stay_unless_replaced() {
    let mut world = sample();
    let flowers = world.registry.cover_by_name("Flowers").unwrap();
    let pos = TilePos::new(1, 0);
    {
        let level = world.dims[0].ground_mut();
        let mut t: Tile = (*level.view(pos).unwrap()).clone();
        for i in 0..TILE_AREA {
            t.cover.set(i, flowers);
        }
        level.insert(pos, t);
    }
    run(&mut world, &Settings::default(), None);
    let t = world.dims[0].ground().view(pos).unwrap();
    assert!((0..TILE_AREA).all(|i| t.cover.get(i) == flowers));
    run(&mut world, &Settings { replace: true, ..Settings::default() }, None);
    let t = world.dims[0].ground().view(pos).unwrap();
    assert!((0..TILE_AREA).filter(|&i| t.cover.get(i) != flowers).count() > 1000);
}

#[test]
fn only_the_selection() {
    let mut world = sample();
    let sel = Arc::new(Selection::from_tiles([(TilePos::new(1, 0), (0..TILE_AREA).map(|i| if i % 128 < 64 { 255 } else { 0 }).collect())]));
    run(&mut world, &Settings { selection_only: true, ..Settings::default() }, Some(&sel));
    for (pos, c, o, _) in planes(&world) {
        for i in 0..TILE_AREA {
            let (x, z) = (pos.x * 128 + (i % 128) as i32, pos.z * 128 + (i / 128) as i32);
            if !(128..192).contains(&x) {
                assert!(c[i] == 0 && o[i] == 0, "{x},{z} outside the selection");
            }
        }
    }
    let forest = planes(&world).into_iter().find(|p| p.0 == TilePos::new(1, 0)).unwrap();
    assert!(forest.2.iter().filter(|&&v| v != 0).count() > 4000);
}

#[test]
fn ores_follow_the_density() {
    let now = crate::ores::OreSettings { on: false, ..Default::default() };
    let s = Settings { ores: Family { on: true, density: 1.5 }, ..Settings::default() };
    let next = ores(&now, &s, -64).unwrap();
    assert!(next.on && next.richness == 1.5 && next.preset() == Some(crate::ores::Preset::Modern));
    assert_eq!(ores(&next, &s, -64), None);
    assert_eq!(ores(&now, &Settings { ores: Family::new(false), ..s }, -64), None);
}

#[test]
fn preview_agrees_with_the_pass() {
    let world = sample();
    let p = preview(&world.dims[0], &world.registry, &AutoRules::default(), 62, &Settings::default(), None, 64);
    assert!(p.columns > 3000);
    assert!(p.trees > 0.15 && p.trees < 0.5, "{p:?}");
    assert!(p.layers.iter().any(|l| l == "Oak and birch forest"), "{p:?}");
}

/// A canyon's arid land, as a Terrain graph writes it: red sand and
/// terracotta with patches of coarse dirt and of grass, painted savanna,
/// a jungle along its river; and a sea of sand left automatic. Populate
/// with its settings as they come grows what the game grows in a
/// badlands and a desert there (dead bushes, cacti): no trees but a
/// badlands' sparse acacias. The same
/// land of grass is wooded.
#[test]
fn deserts_get_no_trees_badlands_sparse_acacias() {
    let land = |arid: bool| {
        let mut world = World::new(WorldMeta::default());
        let reg = world.registry.clone();
        let t = |name: &str| reg.terrain_by_name(name).unwrap().0;
        let b = |id: &str| reg.biome_by_id(id).unwrap().0;
        let mut dim = Dimension::new(DimensionKind::Overworld, -64, 320);
        for (tz, tx) in [(0, 0), (0, 1), (1, 0), (1, 1)] {
            let mut tile = Tile::ground(90.0, t("Grass"), NO_FLUID);
            for z in 0..128i32 {
                for x in 0..128i32 {
                    let i = local_index(x, z);
                    let (gx, gz) = (tx * 128 + x, tz * 128 + z);
                    // Patches 12 blocks wide: one in three of coarse dirt,
                    // one in seven of grass, the rest red sand and
                    // terracotta.
                    let patch = (gx / 12 * 7 + gz / 12 * 3) % 21;
                    let ground = if !arid { "Grass" } else if (tx, tz) == (1, 1) { "Sand" } else if patch % 3 == 0 { "Coarse Dirt" } else if patch % 7 == 1 { "Grass" } else if patch % 2 == 0 { "Red Sand" } else { "Terracotta" };
                    tile.terrain.set(i, t(ground));
                    let biome = if (tx, tz) == (1, 1) { 0 } else if (60..68).contains(&(gz % 128)) { b("minecraft:jungle") } else { b("minecraft:savanna") };
                    tile.biome.set(i, biome);
                }
            }
            dim.ground_mut().insert(TilePos::new(tx, tz), tile);
        }
        world.dims = vec![dim];
        world
    };
    let mut desert = land(true);
    let laid = run(&mut desert, &Settings::default(), None);
    let trees = planes(&desert).iter().map(|p| p.2.iter().filter(|o| **o != 0).count()).sum::<usize>();
    eprintln!("on arid land: {} columns of trees, {} of bushes, {} of plants, layers {:?}", laid.trees, laid.bushes, laid.covers, laid.layers);
    // A badlands' sparse acacias here and there, nothing in the desert.
    let in_desert = planes(&desert).iter().filter(|p| p.0 == TilePos::new(1, 1)).map(|p| p.2.iter().filter(|o| **o != 0).count()).sum::<usize>();
    // (a desert's edge, by the badlands, may be read as badlands)
    assert_eq!((laid.bushes, trees), (0, laid.trees));
    assert!(in_desert < 10, "no trees in the desert: {in_desert}");
    assert!(laid.trees < 4 * TILE_AREA / 50, "sparse acacias on the badlands: {}", laid.trees);
    assert!(laid.covers > 10_000, "dead bushes and cacti: {}", laid.covers);
    let mut wooded = land(false);
    let laid = run(&mut wooded, &Settings::default(), None);
    eprintln!("on grass: {} columns of trees", laid.trees);
    assert!(laid.trees > 1000, "the same land of grass is wooded: {}", laid.trees);
}

/// A desert of sand around a pond: dead bushes and cacti (a share of
/// them as the Deserts' Cacti says), never grass; its Desert oasis group
/// (palms, dead bushes, cacti) by the pond alone, kept in the map.
#[test]
fn deserts_grow_cacti_and_dead_bushes_no_grass() {
    let desert = |cacti: f32| {
        let mut world = World::new(WorldMeta::default());
        let reg = world.registry.clone();
        let sand = reg.terrain_by_name("Sand").unwrap().0;
        let b = reg.biome_by_id("minecraft:desert").unwrap().0;
        let mut dim = Dimension::new(DimensionKind::Overworld, -64, 320);
        for (tz, tx) in [(0, 0), (0, 1), (1, 0), (1, 1)] {
            let mut tile = Tile::ground(70.0, sand, NO_FLUID);
            for i in 0..TILE_AREA {
                tile.biome.set(i, b);
                let (gx, gz) = (tx * 128 + (i % 128) as i32, tz * 128 + (i / 128) as i32);
                if (gx - 128).pow(2) + (gz - 128).pow(2) < 12 * 12 {
                    tile.top.set(i, 67.0);
                    tile.fluid.set(i, 69);
                }
            }
            dim.ground_mut().insert(TilePos::new(tx, tz), tile);
        }
        world.dims = vec![dim];
        let mut settings = Settings::default();
        settings.tuning_mut(Group::Desert).extra = cacti;
        run(&mut world, &settings, None);
        world
    };
    let world = desert(0.3);
    let mut names: HashMap<String, usize> = HashMap::new();
    let mut palms_far = 0;
    for (pos, c, o, _) in planes(&world) {
        for i in 0..TILE_AREA {
            if let Some(cover) = world.registry.cover(c[i]) {
                *names.entry(cover.name.clone()).or_default() += 1;
            }
            if let Some(l) = world.registry.object_layer(o[i]) {
                *names.entry(l.name.clone()).or_default() += 1;
                let (gx, gz) = (pos.x * 128 + (i % 128) as i32, pos.z * 128 + (i / 128) as i32);
                if (gx - 128).pow(2) + (gz - 128).pow(2) > 24 * 24 {
                    palms_far += 1;
                }
            }
        }
    }
    eprintln!("desert: {names:?}");
    for grass in ["Grass", "Tall grass", "Dry grass", "Flowers", "Desert plants"] {
        assert!(!names.contains_key(grass), "no {grass} in a desert: {names:?}");
    }
    let (cacti, dead) = (names.get("Cacti").copied().unwrap_or(0), names.get("Dead bushes").copied().unwrap_or(0));
    let share = cacti as f32 / (cacti + dead) as f32;
    assert!((share - 0.3).abs() < 0.08, "cacti are 30 % of the plants: {share}");
    assert!(names.get("Desert oasis").is_some_and(|&n| n > 20), "palms at the oasis: {names:?}");
    assert_eq!(palms_far, 0, "no palms away from the water");
    assert_eq!(world.registry.vegetation_groups.iter().map(|g| g.name.as_str()).collect::<Vec<_>>(), ["Desert oasis"]);
    // No cacti asked: none.
    let world = desert(0.0);
    assert!(world.registry.cover_by_name("Cacti").is_none());
}

/// The vegetation annotations a real place's land cover writes: nothing
/// grows under No vegetation, trees under Dense vegetation.
#[test]
fn the_vegetation_layer_rules() {
    let mut world = World::new(WorldMeta::default());
    let mut reg = world.registry.clone();
    let veg = install_vegetation(&mut reg);
    assert_eq!(veg, install_vegetation(&mut reg.clone()), "added once");
    world.registry = reg.clone();
    let grass = reg.terrain_by_name("Grass").unwrap().0;
    let forest = reg.biome_by_id("minecraft:forest").unwrap().0;
    let mut dim = Dimension::new(DimensionKind::Overworld, -64, 320);
    for tx in 0..2 {
        let mut tile = Tile::ground(70.0, grass, NO_FLUID);
        for i in 0..TILE_AREA {
            tile.biome.set(i, forest);
            tile.annotations.set(i, if tx == 0 { veg[0] } else { veg[4] });
        }
        dim.ground_mut().insert(TilePos::new(tx, 0), tile);
    }
    world.dims = vec![dim];
    run(&mut world, &Settings::default(), None);
    let all = planes(&world);
    let trees = |k: usize| all[k].2.iter().filter(|&&o| o != 0).count();
    let plants = |k: usize| all[k].1.iter().filter(|&&o| o != 0).count();
    assert!(trees(0) > 8000, "dense: {}", trees(0));
    assert_eq!((trees(1), plants(1)), (0, 0), "no vegetation: bare");
}

/// A tree layer of the map's own picked for a family grows in its place.
#[test]
fn a_family_grows_the_tree_layer_picked() {
    let mut world = sample();
    let mut reg = world.registry.clone();
    let own = TreeKind::Palm.install(&mut reg);
    let name = reg.object_layer(own).unwrap().name.clone();
    world.registry = reg;
    let mut settings = Settings::default();
    settings.tuning_mut(Group::Forest).layer = name.clone();
    run(&mut world, &settings, None);
    let n = (0..128).flat_map(|z| (0..128).map(move |x| (x, z))).filter(|&(x, z)| name_at(&world, TilePos::new(1, 0), x, z, true).as_deref() == Some(name.as_str())).count();
    assert!(n > 12_000, "{n}");
}

/// A group listed by two families grows in both, over its share of their
/// land, as one layer.
#[test]
fn a_group_is_reused_across_families() {
    let mut world = sample();
    let mut settings = Settings::default();
    for g in [Group::Forest, Group::Plains] {
        settings.tuning_mut(g).groups = vec![GroupUse { name: "Cherry grove".into(), weight: 0.4 }];
    }
    run(&mut world, &settings, None);
    let count = |pos: TilePos, objects: bool, name: &str| (0..128).flat_map(|z| (0..128).map(move |x| (x, z))).filter(|&(x, z)| name_at(&world, pos, x, z, objects).as_deref() == Some(name)).count();
    let (forest, plain) = (count(TilePos::new(1, 0), true, "Cherry grove"), count(TilePos::new(0, 0), true, "Cherry grove"));
    let petals = count(TilePos::new(1, 0), false, "Cherry grove plants");
    eprintln!("cherries: {forest} in the forest, {plain} on the plain, petals {petals}");
    assert!(forest > 2000 && forest < 12_000, "{forest}");
    assert!(plain > 0, "{plain}");
    assert!(petals > 1000, "{petals}");
    assert_eq!(world.registry.object_layers.iter().filter(|l| l.name == "Cherry grove").count(), 1);
}

/// Ground plants at their most cover nearly every grass block of the
/// forest's floor with a plant: the covers' own plants as dense as the
/// slider asks past the game's amount, and back at 1.
#[test]
fn ground_plants_at_their_most_cover_the_grass() {
    let grown = |density: f32| {
        let mut world = sample();
        let settings = Settings { plants: Family { on: true, density }, ..Settings::default() };
        run(&mut world, &settings, None);
        let reg = &world.registry;
        let seed = world.meta.seed as u64;
        let pos = TilePos::new(1, 0);
        let tile = world.dims[0].ground().view(pos).unwrap();
        let (mut painted, mut growing) = (0, 0);
        for (x, z) in (0..128).flat_map(|z| (0..128).map(move |x| (x, z))) {
            let c = tile.cover.get(local_index(x, z));
            let Some(def) = reg.cover(c).filter(|d| d.name == "Grass") else { continue };
            painted += 1;
            let (x, z) = (pos.x * 128 + x, pos.z * 128 + z);
            growing += def.growth(x, z, seed).is_some() as usize;
        }
        (painted, growing as f32 / painted.max(1) as f32)
    };
    let (painted, at_one) = grown(1.0);
    let (_, at_most) = grown(2.0);
    assert!(painted > 1000, "Grass painted: {painted}");
    assert!((at_one - 0.5).abs() < 0.05, "the game's half at 1: {at_one}");
    assert!(at_most > 0.95, "nearly all at 2: {at_most}");
}

/// Ground plants grow on moss as on grass: a forest half of grass, half of
/// moss blocks, populated, has as many of them on either half.
#[test]
fn ground_plants_grow_on_moss_as_on_grass() {
    let mut world = sample();
    let reg = world.registry.clone();
    let moss = reg.terrain_by_name("Moss").unwrap().0;
    let pos = TilePos::new(1, 0);
    {
        let tile = world.dims[0].ground_mut().tile_mut(pos).unwrap();
        for z in 0..128 {
            for x in 64..128 {
                tile.terrain.set(local_index(x, z), moss);
            }
        }
    }
    run(&mut world, &Settings::default(), None);
    let reg = &world.registry;
    let seed = world.meta.seed as u64;
    let tile = world.dims[0].ground().view(pos).unwrap();
    let mut grown = [0usize; 2];
    for (x, z) in (0..128).flat_map(|z| (0..128).map(move |x| (x, z))) {
        let c = tile.cover.get(local_index(x, z));
        let Some(def) = reg.cover(c) else { continue };
        if !def.underwater && def.growth(pos.x * 128 + x, pos.z * 128 + z, seed).is_some() {
            grown[(x >= 64) as usize] += 1;
        }
    }
    eprintln!("plants on grass {}, on moss {}", grown[0], grown[1]);
    assert!(grown[0] > 500, "plants on the grass: {grown:?}");
    assert!(grown[1] as f32 > grown[0] as f32 * 0.6, "as many on the moss: {grown:?}");
}

/// A terrain mostly of rock with moss and grass in it (a mossy rock) gets
/// ground plants, which the export lays on its moss and grass alone.
#[test]
fn a_mossy_rock_gets_ground_plants() {
    let count = |mossy: bool| {
        let mut world = sample();
        let (stone, moss) = (world.registry.terrain_by_name("Stone").unwrap().0, world.registry.intern_block("minecraft:moss_block", [89, 109, 45]));
        if mossy {
            let t = &mut world.registry.terrains[stone as usize];
            t.strata[0].blocks = vec![(t.strata[0].blocks[0].0, 60), (moss, 40)];
        }
        let pos = TilePos::new(1, 0);
        {
            let tile = world.dims[0].ground_mut().tile_mut(pos).unwrap();
            for i in 0..128 * 128 {
                tile.terrain.set(i, stone);
            }
        }
        run(&mut world, &Settings::default(), None);
        let tile = world.dims[0].ground().view(pos).unwrap();
        (0..128 * 128).filter(|&i| world.registry.cover(tile.cover.get(i)).is_some_and(|d| d.soil_only && !d.underwater)).count()
    };
    let (bare, mossy) = (count(false), count(true));
    eprintln!("plants painted on stone {bare}, on mossy stone {mossy}");
    assert!(mossy > 2000 && mossy > bare * 4 + 1000, "{bare} on stone, {mossy} on mossy stone");
}
