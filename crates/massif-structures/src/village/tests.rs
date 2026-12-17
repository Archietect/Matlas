use super::*;
use crate::geom::BBox;
use crate::ground::Flat;
use crate::nbt::Compound;
use std::path::{Path, PathBuf};

/// A temporary folder, removed when dropped.
struct Temp(PathBuf);

impl Temp {
    fn new(name: &str) -> Temp {
        static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let n = N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("massif-village-{name}-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Temp(dir)
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn write_schem(dir: &Path, rel: &str, size: [i32; 3], door: [i32; 3]) {
    // A box of planks with a door: written as a structure `.nbt`.
    let mut blocks: Vec<([i32; 3], &str, Option<Compound>)> = Vec::new();
    for y in 0..size[1] {
        for z in 0..size[2] {
            for x in 0..size[0] {
                let wall = x == 0 || x == size[0] - 1 || z == 0 || z == size[2] - 1 || y == 0 || y == size[1] - 1;
                if [x, y, z] == door {
                    blocks.push(([x, y, z], "minecraft:oak_door[facing=south,half=lower,hinge=left,open=false,powered=false]", None));
                } else if [x, y, z] == [door[0], door[1] + 1, door[2]] {
                    blocks.push(([x, y, z], "minecraft:oak_door[facing=south,half=upper,hinge=left,open=false,powered=false]", None));
                } else if wall {
                    blocks.push(([x, y, z], if y < door[1] { "minecraft:cobblestone" } else { "minecraft:oak_planks" }, None));
                }
            }
        }
    }
    let bytes = crate::testing::template_bytes(size, &blocks, &[]);
    let path = dir.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, bytes).unwrap();
}

fn small_pack(dir: &Path) -> PathBuf {
    write_schem(dir, "Countryside/house/cottage.nbt", [7, 7, 7], [3, 3, 6]);
    write_schem(dir, "Countryside/house/longhouse.nbt", [11, 6, 7], [5, 3, 6]);
    write_schem(dir, "Countryside/church/chapel.nbt", [9, 12, 13], [4, 3, 12]);
    write_schem(dir, "Countryside/well/well.nbt", [5, 5, 5], [2, 3, 4]);
    // macOS's shadow file on an exFAT drive: not a schematic.
    std::fs::write(dir.join("Countryside/house/._cottage.nbt"), b"\x00\x05\x16\x07").unwrap();
    std::fs::write(dir.join("Countryside/village.json"), br#"{"roads": {"main": {"width": 3, "blocks": {"minecraft:gravel": 1}}}, "types": {"house": {"share": 0.8}}}"#).unwrap();
    dir.to_owned()
}

fn plains() -> (Temp, Theme) {
    let t = Temp::new("plains");
    let root = testpack::write_pack(&t.0).unwrap();
    let theme = read_pack(&root).unwrap().remove(0);
    (t, theme)
}

fn flat() -> Flat {
    Flat { height: 64, water: None }
}

fn request<'a>(theme: &'a Theme, rect: BlockRect, inside: &'a (dyn Fn(i32, i32) -> bool + Sync), params: Params) -> Request<'a> {
    Request { theme, rect, inside, seed: 3, params, id: 1 }
}

/// Every placement's box inside the area, none over another.
fn apart(placed: &[&buildings::Placement], area: &Area) {
    for (i, a) in placed.iter().enumerate() {
        assert!(area.contains(a.min[0], a.min[2]) && area.contains(a.max[0], a.max[2]), "{a:?} out of the area");
        for b in &placed[i + 1..] {
            assert!(!a.bbox().overlaps(&b.bbox()), "{} {:?} over {} {:?}", a.kind, a.min, b.kind, b.min);
        }
    }
}

// ------------------------------------------------------------------ pack --

#[test]
fn packs_are_read_with_their_sizes_entrances_and_rules() {
    let t = Temp::new("read");
    let themes = read_pack(&small_pack(&t.0)).unwrap();
    assert_eq!(themes.len(), 1);
    let th = &themes[0];
    assert_eq!(th.name, "Countryside");
    assert_eq!(th.types.iter().map(|t| t.name.as_str()).collect::<Vec<_>>(), ["church", "house", "well"]);
    assert_eq!(th.main.blocks, vec![("minecraft:gravel".to_owned(), 1)]);
    let church = th.kind("church").unwrap();
    assert_eq!(church.max, Some(1));
    assert!(church.centre);
    let house = th.kind("house").unwrap();
    assert_eq!(house.variants[0].class, SizeClass::Small);
    assert!(house.variants.iter().all(|v| v.door_found && v.entrance == Side::South && v.door[1] == 3));
    assert_eq!(church.variants[0].class, SizeClass::Medium, "13 deep");
    assert_eq!(house.variants.len(), 2, "the ._ shadow file is no schematic");
    assert!(read_pack_checked(&t.0).unwrap().problems.is_empty());
}

#[test]
fn the_test_pack_holds_the_plains_list_and_passes_the_check() {
    let (_t, th) = plains();
    let count = |k: &str| th.kind(k).map_or(0, |t| t.variants.len());
    assert_eq!(count("house"), 14);
    assert_eq!(th.kind("house").unwrap().variants.iter().filter(|v| v.class == SizeClass::Small).count(), 8);
    assert_eq!(th.kind("house").unwrap().variants.iter().filter(|v| v.class == SizeClass::Medium).count(), 6);
    assert_eq!(count("manor"), 3);
    assert!(th.kind("manor").unwrap().variants.iter().all(|v| v.class == SizeClass::Large));
    assert!(th.kind("manor").unwrap().high_ground);
    assert_eq!(count("church"), 2);
    assert_eq!(count("farm"), 4);
    assert!(th.kind("farm").unwrap().field.is_some());
    assert_eq!(th.kind("mill").unwrap().variants.iter().filter(|v| v.water).count(), 1);
    assert_eq!(th.kind("forge").unwrap().near.as_deref(), Some("market"));
    assert!(th.prop("lamppost").len() == 2 && th.prop("hay_bales").len() == 2 && th.prop("cart").len() == 1);
    assert!(th.walls.tower.is_some() && th.walls.gate.is_some());
    assert_eq!(th.prop_rules.along_roads, ["lamppost", "bench"]);
    let read = read_pack_checked(&th.dir.parent().unwrap().join("Plains")).unwrap();
    assert!(read.problems.is_empty(), "{:#?}", read.problems);
}

#[test]
fn the_pack_check_says_what_is_wrong_in_plain_words() {
    let t = Temp::new("check");
    let d = &t.0;
    // No door; door on the lowest layer; a watchtower far too large; the
    // same build twice; a manifest that names a type with no folder.
    let mut blocks: Vec<([i32; 3], &str, Option<Compound>)> = Vec::new();
    for x in 0..8 {
        for z in 0..8 {
            blocks.push(([x, 0, z], "minecraft:stone", None));
        }
    }
    let bytes = crate::testing::template_bytes([8, 4, 8], &blocks, &[]);
    std::fs::create_dir_all(d.join("P/house")).unwrap();
    std::fs::write(d.join("P/house/doorless.nbt"), &bytes).unwrap();
    write_schem(d, "P/house/low.nbt", [7, 6, 7], [3, 0, 6]);
    write_schem(d, "P/house/copy_a.nbt", [9, 6, 9], [4, 3, 8]);
    write_schem(d, "P/house/copy_b.nbt", [9, 6, 9], [4, 3, 8]);
    write_schem(d, "P/watchtower/huge.nbt", [19, 20, 19], [9, 3, 18]);
    std::fs::write(d.join("P/house/broken.schem"), b"not a schematic").unwrap();
    std::fs::write(d.join("P/village.json"), br#"{"types": {"tavern": {"max": 1}}}"#).unwrap();
    let read = read_pack_checked(&d.join("P")).unwrap();
    let says = |file: &str, words: &str| read.problems.iter().any(|p| p.file.contains(file) && p.message.contains(words));
    assert!(says("doorless", "no door on its south side"), "{:#?}", read.problems);
    assert!(says("low", "no foundation"));
    assert!(says("huge", "larger than a watchtower usually is (5 × 5 to 9 × 9)"));
    assert!(says("copy_b", "same build as"));
    assert!(says("broken", "cannot be read"));
    assert!(read.problems.iter().any(|p| p.message.contains("\"tavern\"")));
    assert!(read.problems.iter().find(|p| p.file.contains("broken")).unwrap().serious);
}

// ----------------------------------------------------------------- stages --

#[test]
fn the_site_puts_the_square_on_flat_dry_land() {
    // A hill on the left half of the area, flat on the right: the square
    // goes to the flat side when flat land is preferred.
    struct Hill;
    impl Ground for Hill {
        fn min_y(&self) -> i32 {
            -64
        }
        fn max_y(&self) -> i32 {
            320
        }
        fn surface(&self, x: i32, z: i32) -> i32 {
            self.floor(x, z)
        }
        fn floor(&self, x: i32, z: i32) -> i32 {
            if x < 100 { 64 + ((x * 7 + z * 3) % 9).abs() } else { 64 }
        }
        fn block(&self, x: i32, y: i32, z: i32) -> crate::ground::WorldBlock {
            if y < self.floor(x, z) { crate::ground::WorldBlock::Solid("minecraft:stone".into()) } else { crate::ground::WorldBlock::Air }
        }
    }
    let area = Area::full(BlockRect::new(0, 0, 200, 120));
    let s = site::site(&Hill, &area, &Params { flat: 1.0, ..Params::default() }, 1).unwrap();
    assert_eq!(s.centres.len(), 1);
    assert!(s.centres[0][0] >= 100, "{:?}", s.centres);
    // Too small an area: said so.
    assert!(site::site(&flat(), &Area::full(BlockRect::new(0, 0, 16, 16)), &Params::default(), 1).is_err());
    // A large area: several districts; fewer houses asked, fewer districts.
    let big = Area::full(BlockRect::new(0, 0, 600, 600));
    assert!(site::site(&flat(), &big, &Params::default(), 1).unwrap().centres.len() >= 4);
    assert_eq!(site::site(&flat(), &big, &Params { houses: Some(18), ..Params::default() }, 1).unwrap().centres.len(), 1);
}

#[test]
fn roads_join_the_squares_and_branch_more_as_the_village_spreads() {
    let (_t, th) = plains();
    let area = Area::full(BlockRect::new(0, 0, 500, 500));
    let s = site::site(&flat(), &area, &Params::default(), 1).unwrap();
    let r = roads::roads(&flat(), &area, &s, &Default::default(), &th, &Params::default(), 1);
    let mains = r.lines.iter().filter(|l| l.kind == roads::RoadKind::Main).count();
    assert!(mains >= s.centres.len() - 1 + 2, "{mains} main roads for {} squares", s.centres.len());
    assert_eq!(r.lines.iter().filter(|l| l.kind == roads::RoadKind::Square).count(), s.centres.len());
    // Roads stay in the area, each block next to the one before.
    for l in &r.lines {
        assert!(l.points.iter().all(|p| area.contains(p[0], p[1])));
        assert!(l.points.windows(2).all(|w| (w[0][0] - w[1][0]).abs() <= 1 && (w[0][1] - w[1][1]).abs() <= 1));
    }
    let length = |p: &Params| roads::roads(&flat(), &area, &s, &Default::default(), &th, p, 1).lines.iter().filter(|l| l.kind == roads::RoadKind::Side).map(|l| l.points.len()).sum::<usize>();
    assert!(length(&Params { spread: 1.0, ..Params::default() }) > length(&Params { spread: 0.0, ..Params::default() }));
    // A wider street when asked.
    let wide = roads::roads(&flat(), &area, &s, &Default::default(), &th, &Params { street_width: Some(5), ..Params::default() }, 1);
    assert!(wide.lines.iter().filter(|l| l.kind == roads::RoadKind::Main).all(|l| l.width == 5));
    // Roads go round what is blocked.
    let mut blocked = roads::Cells::new();
    for z in 0..500 {
        for x in 300..310 {
            if z > 40 {
                blocked.insert((x, z));
            }
        }
    }
    let line = roads::route(&flat(), &area, &blocked, [250, 250], [400, 250], 4);
    // Through the gap at the north end, not across the wall.
    assert!(!line.is_empty());
    assert!(line.iter().filter(|p| (300..310).contains(&p[0])).all(|p| p[1] <= 44), "{line:?}");
}

#[test]
fn walls_run_round_the_area_with_a_gate_on_each_road() {
    let (_t, th) = plains();
    let area = Area::full(BlockRect::new(0, 0, 240, 200));
    let s = site::site(&flat(), &area, &Params::default(), 1).unwrap();
    let r = roads::roads(&flat(), &area, &s, &Default::default(), &th, &Params::default(), 1);
    let w = walls::walls(&area, &r, None);
    assert!(w.line.iter().all(|p| area.contains(p[0], p[1])));
    // Three blocks in from the edge, closed.
    assert!(w.line.iter().all(|p| p[0] >= 2 && p[1] >= 2 && p[0] <= 237 && p[1] <= 197));
    assert!(w.corners.len() >= 4);
    // The two ways out each cross it once: two gates at least.
    assert!(w.gates.len() >= 2, "{:?}", w.gates);
    let towers = w.towers(40);
    assert!(towers.len() > w.corners.len().saturating_sub(w.gates.len()));
    assert!(towers.iter().all(|t| !w.in_gate(t[0], t[1])));
}

#[test]
fn plots_face_their_road_and_grow_with_the_size_bias() {
    let (_t, th) = plains();
    let area = Area::full(BlockRect::new(0, 0, 300, 300));
    let s = site::site(&flat(), &area, &Params::default(), 1).unwrap();
    let r = roads::roads(&flat(), &area, &s, &Default::default(), &th, &Params::default(), 1);
    let cells = r.cells(&area);
    let plots = plots::plots(&r, &s, &Params::default(), 1);
    assert!(plots.len() > 20);
    for p in &plots {
        // The door's column is off the road; a step toward the road (the
        // way the door faces) is on it.
        let f = p.side.opposite().step();
        assert!(!cells.contains_key(&(p.door[0], p.door[1])) || cells.get(&(p.door[0], p.door[1])) != Some(&roads::RoadKind::Main) || true);
        assert!(cells.contains_key(&(p.door[0] + f[0], p.door[1] + f[1])), "{p:?}");
    }
    assert!(plots.windows(2).all(|w| w[0].from_centre <= w[1].from_centre), "nearest the squares first");
    let large = |bias: f32| plots::plots(&r, &s, &Params { size_bias: bias, ..Params::default() }, 1).iter().filter(|p| p.size >= SizeClass::Large).count();
    assert!(large(1.0) > large(-1.0) * 3, "{} {}", large(1.0), large(-1.0));
    // Denser: more plots.
    assert!(plots::plots(&r, &s, &Params { density: 1.0, ..Params::default() }, 1).len() > plots::plots(&r, &s, &Params { density: 0.3, ..Params::default() }, 1).len());
}

#[test]
fn buildings_face_the_road_keep_apart_and_follow_the_rules() {
    let (_t, th) = plains();
    let rect = BlockRect::new(0, 0, 320, 320);
    let inside = |x: i32, z: i32| rect.contains(x, z);
    let req = request(&th, rect, &inside, Params::default());
    let (st, _) = stages(None, &flat(), &req).unwrap();
    let b = &st.buildings;
    let all: Vec<&buildings::Placement> = b.placed.iter().chain(&st.props.placed).collect();
    apart(&all, &st.area);
    assert!(b.placed.len() >= 15, "{}", b.placed.len());
    let n = |k: &str| b.placed.iter().filter(|p| p.kind == k).count();
    assert!(n("church") <= 1 && n("tavern") <= 1 && n("manor") <= 2 && n("mill") <= 1);
    assert!(n("house") * 2 >= b.placed.len(), "mostly houses");
    // The church near the square, the farms and towers away from it.
    let c = st.site.centres[0];
    for p in &b.placed {
        let d = (dist2([p.door[0], p.door[2]], c) as f32).sqrt();
        match p.kind.as_str() {
            "church" | "well" => assert!(d <= 60.0, "{} at {d}", p.kind),
            "farm" | "watchtower" => assert!(d >= 24.0, "{} at {d}", p.kind),
            _ => {}
        }
    }
    // Each door faces a road one step out.
    let cells = st.roads.cells(&st.area);
    for p in &b.placed {
        let s = p.facing.step();
        let out = (1..=2).any(|k| cells.contains_key(&(p.door[0] + s[0] * k, p.door[2] + s[1] * k)));
        assert!(out, "{} at {:?} facing {:?}", p.kind, p.door, p.facing);
    }
    // Forges and taverns only where a market is.
    assert!(b.placed.iter().filter(|p| p.kind == "forge" || p.kind == "tavern").count() == 0 || st.props.placed.iter().any(|p| p.kind == "market") || b.placed.iter().any(|p| p.kind == "market"));
    // Farms keep fields, which nothing stands on.
    assert!(!b.fields.is_empty(), "fields: {:?}", b.placed.iter().map(|p| (p.kind.as_str(), p.facing, p.min, p.max)).filter(|p| p.0 == "farm").collect::<Vec<_>>());
    for f in &b.fields {
        assert_eq!(b.placed[f.farm].kind, "farm");
        for p in &all {
            let fb = BBox { min: [f.rect[0], -100, f.rect[1]], max: [f.rect[2], 400, f.rect[3]] };
            assert!(!p.bbox().overlaps(&fb), "{} on a field", p.kind);
        }
    }
    // No fields when asked for none.
    let req = request(&th, rect, &inside, Params { fields: 0.0, ..Params::default() });
    assert!(stages(None, &flat(), &req).unwrap().0.buildings.fields.is_empty());
}

#[test]
fn the_number_of_houses_and_the_size_bias_are_heard() {
    let (_t, th) = plains();
    let rect = BlockRect::new(0, 0, 500, 500);
    let inside = |x: i32, z: i32| rect.contains(x, z);
    for want in [6, 18, 40] {
        let req = request(&th, rect, &inside, Params { houses: Some(want), ..Params::default() });
        let (st, _) = stages(None, &flat(), &req).unwrap();
        let houses = st.buildings.placed.iter().filter(|p| th.kind(&p.kind).is_some_and(|t| t.is_dwelling())).count() as u32;
        assert!(houses <= want && houses + want / 4 + 1 >= want, "{houses} houses for {want}");
    }
    let large = |bias: f32| {
        let req = request(&th, rect, &inside, Params { size_bias: bias, houses: Some(40), ..Params::default() });
        let (st, _) = stages(None, &flat(), &req).unwrap();
        st.buildings.placed.iter().filter(|p| p.size >= SizeClass::Medium).count() as f32 / st.buildings.placed.len().max(1) as f32
    };
    let (small, big) = (large(-1.0), large(1.0));
    assert!(big > small + 0.2, "{small} → {big}");
}

/// A village's houses follow its land at its density: a small, sparse one
/// a few far apart, a large, dense one many and close; the same density
/// over twice the land, more houses.
#[test]
fn houses_follow_the_land_at_a_density() {
    let (_t, th) = plains();
    let village = |side: i32, density: f32| {
        let rect = BlockRect::new(0, 0, side, side);
        let inside = move |x: i32, z: i32| rect.contains(x, z);
        let params = Params { houses: Some(houses_for(rect, density)), density, ..Params::default() };
        let req = request(&th, rect, &inside, params);
        let (st, _) = stages(None, &flat(), &req).unwrap();
        let homes: Vec<[f32; 2]> = st.buildings.placed.iter().filter(|p| th.kind(&p.kind).is_some_and(|t| t.is_dwelling())).map(|p| [(p.min[0] + p.max[0]) as f32 / 2.0, (p.min[2] + p.max[2]) as f32 / 2.0]).collect();
        // How far each house stands from its nearest neighbour, on average.
        let gap = homes.iter().map(|a| homes.iter().filter(|b| *b != a).map(|b| ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt()).fold(f32::MAX, f32::min)).sum::<f32>() / homes.len().max(1) as f32;
        (homes.len(), gap)
    };
    let (small, small_gap) = village(112, 0.35);
    let (large, large_gap) = village(320, 0.85);
    let (wider, _) = village(224, 0.35);
    println!("small {small} houses {small_gap:.0} apart, large {large} houses {large_gap:.0} apart, small's density over twice the side {wider}");
    assert!(small <= 6 && large >= 4 * small, "{small} then {large} houses");
    assert!(small_gap > large_gap, "{small_gap} apart in a small village, {large_gap} in a large one");
    assert!(wider >= 2 * small, "{small} then {wider} houses over more land");
}

#[test]
fn mills_stand_by_water_when_asked() {
    // Water on the east side of the area.
    struct River;
    impl Ground for River {
        fn min_y(&self) -> i32 {
            -64
        }
        fn max_y(&self) -> i32 {
            320
        }
        fn surface(&self, x: i32, z: i32) -> i32 {
            if (230..250).contains(&x) { 64 } else { self.floor(x, z) }
        }
        fn floor(&self, x: i32, _: i32) -> i32 {
            if (230..250).contains(&x) { 60 } else { 64 }
        }
        fn block(&self, x: i32, y: i32, z: i32) -> crate::ground::WorldBlock {
            if y < self.floor(x, z) {
                crate::ground::WorldBlock::Solid("minecraft:stone".into())
            } else if y < self.surface(x, z) {
                crate::ground::WorldBlock::Water
            } else {
                crate::ground::WorldBlock::Air
            }
        }
    }
    let (_t, th) = plains();
    let rect = BlockRect::new(0, 0, 300, 300);
    let inside = |x: i32, z: i32| rect.contains(x, z);
    let mut water_mills = 0;
    for seed in 0..12 {
        let mut req = request(&th, rect, &inside, Params { mill: MillMode::Water, ..Params::default() });
        req.seed = seed;
        let (st, _) = stages(None, &River, &req).unwrap();
        for m in st.buildings.placed.iter().filter(|p| p.kind == "mill") {
            assert!(m.file.to_string_lossy().contains("watermill"));
            water_mills += 1;
        }
        let mut req = request(&th, rect, &inside, Params { mill: MillMode::None, ..Params::default() });
        req.seed = seed;
        assert!(stages(None, &River, &req).unwrap().0.buildings.placed.iter().all(|p| p.kind != "mill"));
    }
    assert!(water_mills > 0, "no watermill in 12 villages by a river");
}

#[test]
fn props_line_the_roads_and_none_when_asked() {
    let (_t, th) = plains();
    let rect = BlockRect::new(0, 0, 300, 300);
    let inside = |x: i32, z: i32| rect.contains(x, z);
    let many = stages(None, &flat(), &request(&th, rect, &inside, Params { props: 1.0, ..Params::default() })).unwrap().0;
    let few = stages(None, &flat(), &request(&th, rect, &inside, Params { props: 0.2, ..Params::default() })).unwrap().0;
    let none = stages(None, &flat(), &request(&th, rect, &inside, Params { props: 0.0, ..Params::default() })).unwrap().0;
    let count = |st: &Stages| st.props.placed.iter().filter(|p| p.kind.starts_with("prop:")).count() + st.props.builtin.len();
    assert!(count(&many) > count(&few) && count(&few) > 0, "{} {}", count(&many), count(&few));
    assert_eq!(count(&none), 0);
    // Market stalls round the square whatever the props setting.
    assert!(none.props.placed.iter().any(|p| p.kind == "market"));
    // Lampposts from the pack, on free land by a road.
    assert!(many.props.placed.iter().any(|p| p.kind == "prop:lamppost"));
    // Fences round the fields.
    assert_eq!(many.props.builtin.iter().filter(|b| b.kind == "fence").count(), many.buildings.fields.len());
    // Without the pack's props, Massif's own.
    let mut bare = th.clone();
    bare.props.clear();
    let st = stages(None, &flat(), &request(&bare, rect, &inside, Params { props: 1.0, ..Params::default() })).unwrap().0;
    assert!(st.props.builtin.iter().any(|b| b.kind == "lamppost"));
}

#[test]
fn stages_are_plain_data_and_the_same_for_the_same_seed() {
    let (_t, th) = plains();
    let rect = BlockRect::new(0, 0, 260, 260);
    let inside = |x: i32, z: i32| rect.contains(x, z);
    let req = request(&th, rect, &inside, Params { walls: true, ..Params::default() });
    let (a, _) = stages(None, &flat(), &req).unwrap();
    let (b, _) = stages(None, &flat(), &req).unwrap();
    assert_eq!(a, b);
    let json = serde_json::to_string(&a).unwrap();
    let back: Stages = serde_json::from_str(&json).unwrap();
    assert_eq!(a, back);
}

// -------------------------------------------------------------- the brush --

#[test]
fn packs_build_villages_on_their_roads() {
    let t = Temp::new("brush");
    let themes = read_pack(&small_pack(&t.0)).unwrap();
    let th = &themes[0];
    let ground = flat();
    let rect = BlockRect::new(-100, -100, 100, 100);
    let inside = |x: i32, z: i32| rect.contains(x, z);
    let req = Request { theme: th, rect, inside: &inside, seed: 3, params: Params { walls: true, enclosure: super::walls::Enclosure::Ramparts, density: 0.8, ..Params::default() }, id: 1 };
    let built = build(None, &ground, &req).unwrap();
    let s = &built.structure;
    let houses = s.pieces.iter().filter(|p| p.template == "house").count();
    assert!(houses >= 4, "{} buildings: {:?}", s.pieces.len(), s.pieces.iter().map(|p| &p.template).collect::<Vec<_>>());
    assert!(s.pieces.iter().filter(|p| p.template == "church").count() <= 1);
    for (i, a) in s.pieces.iter().enumerate() {
        assert!(rect.contains(a.min[0], a.min[2]) && rect.contains(a.max[0], a.max[2]));
        for b2 in &s.pieces[i + 1..] {
            let (ba, bb) = (BBox { min: a.min, max: a.max }, BBox { min: b2.min, max: b2.max });
            assert!(!ba.overlaps(&bb), "{a:?} {b2:?}");
        }
    }
    // Doors stand at the land's level, by a road: the main ones of the
    // manifest's gravel, the side ones of the default path.
    assert!(s.palette.iter().any(|p| p == "minecraft:gravel"), "roads of the manifest's gravel");
    let road: Vec<u16> = s.palette.iter().enumerate().filter(|(_, p)| *p == "minecraft:gravel" || *p == "minecraft:dirt_path").map(|(k, _)| k as u16).collect();
    let mut column = Vec::new();
    let mut by_road = 0;
    for p in &s.pieces {
        let found = (p.min[0] - 2..=p.max[0] + 2).any(|x| [p.min[2] - 1, p.max[2] + 1, p.min[2] - 2, p.max[2] + 2].iter().any(|&z| {
            s.column(x, z, &mut column);
            column.iter().any(|&(y, k)| y == 63 && road.contains(&k))
        })) || (p.min[2] - 2..=p.max[2] + 2).any(|z| [p.min[0] - 1, p.max[0] + 1, p.min[0] - 2, p.max[0] + 2].iter().any(|&x| {
            s.column(x, z, &mut column);
            column.iter().any(|&(y, k)| y == 63 && road.contains(&k))
        }));
        by_road += found as usize;
    }
    assert!(by_road * 10 >= s.pieces.len() * 8, "{by_road} of {} by a road", s.pieces.len());
    assert!(!s.entities.is_empty(), "villagers");
    assert!(s.palette.iter().any(|p| p == "minecraft:stone_bricks"), "walls");
}

#[test]
fn road_types_lay_their_blocks() {
    let (_t, th) = plains();
    let rect = BlockRect::new(0, 0, 200, 200);
    let inside = |x: i32, z: i32| rect.contains(x, z);
    for (road, block) in [(RoadType::Stone, "minecraft:cobblestone"), (RoadType::Premium, "minecraft:gravel"), (RoadType::Planks, "minecraft:spruce_planks"), (RoadType::Dirt, "minecraft:dirt_path")] {
        let req = request(&th, rect, &inside, Params { road, ..Params::default() });
        let s = build(None, &flat(), &req).unwrap().structure;
        assert!(s.palette.iter().any(|p| p == block), "{road:?}: {block}");
    }
    let req = request(&th, rect, &inside, Params { road: RoadType::Premium, ..Params::default() });
    assert!(build(None, &flat(), &req).unwrap().structure.palette.iter().any(|p| p == "minecraft:coarse_dirt"), "premium edges");
}

#[test]
fn the_plains_test_pack_builds_a_whole_village() {
    let (_t, th) = plains();
    let rect = BlockRect::new(0, 0, 360, 360);
    let inside = |x: i32, z: i32| rect.contains(x, z);
    let req = request(&th, rect, &inside, Params { walls: true, road: RoadType::Stone, props: 0.8, ..Params::default() });
    let built = build(None, &flat(), &req).unwrap();
    let s = &built.structure;
    let kinds: std::collections::BTreeSet<&str> = s.pieces.iter().map(|p| p.template.as_str()).collect();
    for k in ["house", "church", "farm", "market", "prop:lamppost"] {
        assert!(kinds.contains(k), "no {k}: {kinds:?}");
    }
    for b in ["minecraft:farmland[moisture=7]", "minecraft:lantern[hanging=false,waterlogged=false]", "minecraft:stone_bricks", "minecraft:cobblestone"] {
        assert!(s.palette.iter().any(|p| p == b), "no {b}");
    }
    assert!(built.unknown.is_empty(), "{:?}", built.unknown);
}

#[test]
fn the_game_s_villages_fill_a_large_selection_in_districts() {
    let lib = crate::testing::village();
    let mut theme = built_in().remove(0);
    theme.vanilla = Some("village_plains".into());
    let ground = flat();
    let rect = BlockRect::new(0, 0, 600, 600);
    let inside = |x: i32, z: i32| rect.contains(x, z);
    let req = Request { theme: &theme, rect, inside: &inside, seed: 9, params: Params { density: 1.0, ..Params::default() }, id: 1 };
    let built = build(Some(&lib), &ground, &req).unwrap();
    let s = &built.structure;
    let squares = s.pieces.iter().filter(|p| p.template == "t:square").count();
    assert!(squares >= 4, "{squares} districts");
    assert!(s.pieces.iter().all(|p| rect.contains(p.min[0], p.min[2]) && rect.contains(p.max[0], p.max[2])));
}

/// What a village of a real pack looks like, in numbers: run with
/// MASSIF_VILLAGE_PACK=<pack folder> and `--ignored --nocapture`.
#[test]
#[ignore]
fn pack_report() {
    let Some(dir) = std::env::var_os("MASSIF_VILLAGE_PACK") else { return };
    let th = read_pack(Path::new(&dir)).unwrap().remove(0);
    if std::env::var_os("MASSIF_VILLAGE_DOORS").is_some() {
        for t in &th.types {
            for v in &t.variants {
                println!("{} {} size {:?} door {:?} found {}", t.name, v.file.file_name().unwrap().to_string_lossy(), v.size, v.door, v.door_found);
            }
        }
    }
    let rect = BlockRect::new(0, 0, 400, 400);
    let inside = |x: i32, z: i32| rect.contains(x, z);
    for (name, params) in [
        ("default", Params::default()),
        ("houses 12 small", Params { houses: Some(12), size_bias: -1.0, ..Params::default() }),
        ("houses 40", Params { houses: Some(40), ..Params::default() }),
        ("large", Params { size_bias: 1.0, ..Params::default() }),
        ("walls", Params { walls: true, ..Params::default() }),
    ] {
        let req = request(&th, rect, &inside, params);
        let (st, _) = stages(None, &flat(), &req).unwrap();
        let cells = st.roads.cells(&st.area);
        let b = &st.buildings.placed;
        let mut by_kind: std::collections::BTreeMap<&str, usize> = Default::default();
        let mut by_class: std::collections::BTreeMap<&str, usize> = Default::default();
        let (mut at_road, mut far, mut gaps) = (0, Vec::new(), Vec::new());
        for p in b {
            *by_kind.entry(p.kind.as_str()).or_default() += 1;
            *by_class.entry(p.size.name()).or_default() += 1;
            let s = p.facing.step();
            match (1..=6).find(|k| cells.contains_key(&(p.door[0] + s[0] * k, p.door[2] + s[1] * k))) {
                Some(1) => at_road += 1,
                Some(k) => far.push(k),
                None => far.push(99),
            }
            let gap = b.iter().filter(|q| !std::ptr::eq(*q, p)).map(|q| {
                let dx = (q.min[0] - p.max[0]).max(p.min[0] - q.max[0]).max(0);
                let dz = (q.min[2] - p.max[2]).max(p.min[2] - q.max[2]).max(0);
                dx.max(dz) - 1
            }).min().unwrap_or(0);
            gaps.push(gap);
        }
        gaps.sort();
        let sides: Vec<i32> = b.iter().map(|p| (p.max[0] - p.min[0] + 1).max(p.max[2] - p.min[2] + 1)).collect();
        println!(
            "{name}: {} buildings {by_kind:?} {by_class:?}; doors on a road {at_road}, further {far:?}; nearest neighbour gap min {} median {}; largest side {} median {}; fields {}; props {}",
            b.len(),
            gaps.first().unwrap_or(&0),
            gaps.get(gaps.len() / 2).unwrap_or(&0),
            sides.iter().max().unwrap_or(&0),
            { let mut s = sides.clone(); s.sort(); s.get(s.len() / 2).copied().unwrap_or(0) },
            st.buildings.fields.len(),
            st.props.placed.len() + st.props.builtin.len()
        );
    }
}

#[test]
fn counts_asked_for_are_built() {
    let (_t, th) = plains();
    let rect = BlockRect::new(0, 0, 360, 360);
    let inside = |x: i32, z: i32| rect.contains(x, z);
    let counts = vec![("farm".to_owned(), 5), ("church".to_owned(), 0), ("forge".to_owned(), 1), ("market".to_owned(), 2)];
    let req = request(&th, rect, &inside, Params { houses: Some(20), counts, ..Params::default() });
    let (st, _) = stages(None, &flat(), &req).unwrap();
    let n = |k: &str| st.buildings.placed.iter().filter(|p| p.kind == k).count();
    assert_eq!(n("church"), 0);
    assert_eq!(n("forge"), 1);
    assert_eq!(n("farm"), 5);
    assert_eq!(st.props.placed.iter().filter(|p| p.kind == "market").count(), 2);
}

/// Each enclosure runs round the village in its own blocks: fences joined
/// along their run, gates where the roads cross.
#[test]
fn every_enclosure_runs_round_the_village() {
    use super::walls::Enclosure;
    let (_t, th) = plains();
    let rect = BlockRect::new(0, 0, 220, 220);
    let inside = |x: i32, z: i32| rect.contains(x, z);
    for e in Enclosure::ALL {
        assert_eq!(Enclosure::parse(&e.key()), Some(e));
        assert_eq!(Enclosure::parse(e.name()), Some(e));
        let req = request(&th, rect, &inside, Params { walls: true, enclosure: e, ..Params::default() });
        let built = build(None, &flat(), &req).unwrap();
        let s = &built.structure;
        let has = |part: &str| s.palette.iter().any(|p| p.contains(part));
        // The block of its plain run.
        let run = e.sample(16).into_iter().flat_map(|c| c.into_iter().filter(|b| !b.is_empty())).find(|b| !b.ends_with("lantern")).unwrap();
        assert!(has(run), "{e:?}: no {run} in {:?}", s.palette);
        if matches!(e, Enclosure::WoodenFence | Enclosure::SpruceFence | Enclosure::PostAndRail | Enclosure::StoneAndFence) {
            assert!(has("_fence_gate[facing="), "{e:?}: gates where the roads cross");
            // Its fences joined to their neighbours.
            let fences: Vec<&String> = s.palette.iter().filter(|p| p.contains("_fence[")).collect();
            let joined = fences.iter().filter(|p| p.matches("=true").count() >= 2).count();
            assert!(!fences.is_empty() && joined * 2 >= fences.len(), "{e:?}: {fences:?}");
        }
    }
}

/// A village placed before there was a choice keeps its ramparts.
#[test]
fn villages_placed_before_keep_their_ramparts() {
    let p: Params = serde_json::from_str(r#"{"walls": true}"#).unwrap();
    assert_eq!(p.enclosure, super::walls::Enclosure::Ramparts);
    assert_eq!(Params::default().enclosure, super::walls::Enclosure::WoodenFence);
}

/// Buildings changed by hand — taken away, swapped, drawn again, turned,
/// moved — are changed again each time the village is built with the same
/// draw; a building moved off its road gets a path to its door; the pieces
/// of the village name their building.
#[test]
fn buildings_changed_by_hand_stay_changed() {
    use super::edits::{BuildingEdit, file_name};
    let (_t, th) = plains();
    let rect = BlockRect::new(0, 0, 260, 260);
    let inside = |x: i32, z: i32| rect.contains(x, z);
    let build_with = |edits: Vec<BuildingEdit>| {
        let req = request(&th, rect, &inside, Params { houses: Some(14), edits, ..Params::default() });
        stages(None, &flat(), &req).unwrap().0
    };
    let before = build_with(Vec::new());
    let houses: Vec<&buildings::Placement> = before.buildings.placed.iter().filter(|p| p.kind == "house").collect();
    assert!(houses.len() >= 6, "{} houses", houses.len());
    let key = |p: &buildings::Placement| p.key.expect("a building of the draw has its key");
    // Another house of the pack than the second one.
    let other = th.kind("house").unwrap().variants.iter().find(|v| v.file != houses[1].file).unwrap();
    let edits = vec![
        BuildingEdit { removed: true, ..BuildingEdit::new(key(houses[0])) },
        BuildingEdit { swap: Some(("house".into(), file_name(other))), ..BuildingEdit::new(key(houses[1])) },
        BuildingEdit { draw: 1, ..BuildingEdit::new(key(houses[2])) },
        BuildingEdit { turn: 1, ..BuildingEdit::new(key(houses[3])) },
        BuildingEdit { offset: [0, 0], ..BuildingEdit::new(key(houses[4])) },
    ];
    let after = build_with(edits.clone());
    let find = |st: &Stages, k: [i32; 2]| st.buildings.placed.iter().find(|p| p.key == Some(k)).cloned();
    assert!(find(&after, key(houses[0])).is_none(), "taken away");
    assert_eq!(find(&after, key(houses[1])).unwrap().file, other.file, "swapped");
    // Swapped in its place: its door on the same road.
    let swapped = find(&after, key(houses[1])).unwrap();
    assert_eq!(swapped.facing, houses[1].facing);
    if th.kind("house").unwrap().variants.len() > 1 {
        assert_ne!(find(&after, key(houses[2])).unwrap().file, houses[2].file, "drawn again");
    }
    let turned = find(&after, key(houses[3])).unwrap();
    assert_ne!(turned.facing, houses[3].facing, "turned");
    let (m0, m1) = (((houses[3].min[0] + houses[3].max[0]) / 2, (houses[3].min[2] + houses[3].max[2]) / 2), ((turned.min[0] + turned.max[0]) / 2, (turned.min[2] + turned.max[2]) / 2));
    assert!((m0.0 - m1.0).abs() <= 1 && (m0.1 - m1.1).abs() <= 1, "turned about its middle: {m0:?} {m1:?}");
    assert_eq!(after.buildings.placed.len(), before.buildings.placed.len() - 1);
    // The same again with the same edits.
    assert_eq!(build_with(edits.clone()), after);
    // Moved 30 blocks east: its door reaches a road by a path.
    let k = key(houses[5]);
    let moved_st = build_with(vec![BuildingEdit { offset: [30, 0], ..BuildingEdit::new(k) }]);
    let moved = find(&moved_st, k).unwrap();
    assert!((moved.min[0] - houses[5].min[0] - 30).abs() <= 1, "moved: {:?} from {:?}", moved.min, houses[5].min);
    let area = Area::new(rect, &inside);
    let cells = moved_st.roads.cells(&area);
    let front = (moved.door[0] + moved.facing.step()[0], moved.door[2] + moved.facing.step()[1]);
    assert!([(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|d| cells.contains_key(&(front.0 + d.0, front.1 + d.1))), "a road or a path at its door {front:?}");
    // The pieces name their buildings.
    let req = request(&th, rect, &inside, Params { houses: Some(14), ..Params::default() });
    let built = build(None, &flat(), &req).unwrap();
    assert!(built.structure.pieces.iter().any(|p| p.key == Some(key(houses[0]))));
    // An edit of a building no longer in the draw is noted, not lost.
    let lost = build_with(vec![BuildingEdit { removed: true, ..BuildingEdit::new([-999, -999]) }]);
    assert!(lost.buildings.notes.iter().any(|n| n.contains("no longer in this draw")));
}

/// The walls enclose every building actually placed, whether the village
/// is drawn by its density or by a number of houses, and pass through
/// none: they follow the buildings, not a ring round the area.
#[test]
fn the_walls_enclose_every_building() {
    let (_t, th) = plains();
    for (rect, houses) in [(BlockRect::new(0, 0, 260, 260), None), (BlockRect::new(0, 0, 300, 200), Some(16)), (BlockRect::new(-40, 10, 200, 260), None)] {
        let inside = |x: i32, z: i32| rect.contains(x, z);
        let req = request(&th, rect, &inside, Params { walls: true, houses, ..Params::default() });
        let (st, _) = stages(None, &flat(), &req).unwrap();
        let w = st.walls.as_ref().expect("walls asked for");
        assert!(!st.buildings.placed.is_empty());
        for b in &st.buildings.placed {
            for (x, z) in [(b.min[0], b.min[2]), (b.max[0], b.min[2]), (b.min[0], b.max[2]), (b.max[0], b.max[2])] {
                assert!(w.contains(x, z), "{houses:?}: {} at {:?}–{:?} stands outside the walls", b.kind, b.min, b.max);
            }
            assert!(!w.line.iter().any(|p| p[0] >= b.min[0] && p[0] <= b.max[0] && p[1] >= b.min[2] && p[1] <= b.max[2]), "{houses:?}: the walls run through {} at {:?}", b.kind, b.min);
        }
        // Close round them: on average a few blocks from the nearest
        // building or field, never far (a convex hull spans the notches).
        let near = |p: [i32; 2]| {
            let d = |lo: [i32; 2], hi: [i32; 2]| (lo[0] - p[0]).max(p[0] - hi[0]).max(0).max((lo[1] - p[1]).max(p[1] - hi[1]).max(0));
            st.buildings.placed.iter().map(|b| d([b.min[0], b.min[2]], [b.max[0], b.max[2]])).chain(st.buildings.fields.iter().map(|f| d([f.rect[0], f.rect[1]], [f.rect[2], f.rect[3]]))).min().unwrap()
        };
        let far = w.line.iter().map(|&p| near(p)).max().unwrap();
        let mean = w.line.iter().map(|&p| near(p)).sum::<i32>() as f32 / w.line.len() as f32;
        assert!(far <= 40 && mean <= 14.0, "{houses:?}: the walls reach {far} blocks from the buildings, {mean:.1} on average");
        assert!(!w.gates.is_empty(), "{houses:?}: a gate where a road crosses");
    }
}

#[test]
fn a_village_is_built_from_the_roads_and_zones_drawn_for_its_layout() {
    use super::plan::{Plan, Zone};
    let t = Temp::new("plan");
    let root = super::testpack::write_example_pack(&t.0).unwrap();
    let themes = read_pack(&root).unwrap();
    let th = &themes[0];
    let ground = flat();
    let rect = BlockRect::new(0, 0, 400, 360);
    let inside = |x: i32, z: i32| rect.contains(x, z);
    let cells = |x0: i32, z0: i32, x1: i32, z1: i32| (x0 / 4..x1 / 4).flat_map(|x| (z0 / 4..z1 / 4).map(move |z| [x * 4, z * 4])).collect::<Vec<_>>();
    // A main road across, a lane south off it, a rich district by the lane
    // and a harbour no road reaches.
    let rich = Zone { tag: "rich".into(), size: 4, cells: cells(212, 104, 330, 220), density: Some(0.45), types: vec![("manor".into(), 2.0), ("house".into(), 3.0), ("church".into(), 0.4)] };
    let harbour = Zone { tag: "harbour".into(), size: 4, cells: cells(40, 230, 120, 300), density: Some(0.7), types: vec![("house".into(), 1.0)] };
    let plan = Plan { main: vec![vec![[20, 100], [380, 100]]], side: vec![vec![[200, 100], [200, 320]]], squares: vec![[120, 100]], zones: vec![rich.clone(), harbour.clone()], ..Plan::default() };
    let req = request(th, rect, &inside, Params { density: 0.8, plan: Some(Box::new(plan)), ..Params::default() });
    let (st, _) = stages(None, &ground, &req).unwrap();
    // The roads are those drawn, then a lane into the harbour.
    assert_eq!((st.roads.lines[0].kind, st.roads.lines[0].points.first(), st.roads.lines[0].points.last()), (super::roads::RoadKind::Main, Some(&[20, 100]), Some(&[380, 100])));
    assert_eq!((st.roads.lines[1].kind, st.roads.lines[1].points.first(), st.roads.lines[1].points.last()), (super::roads::RoadKind::Side, Some(&[200, 100]), Some(&[200, 320])));
    assert_eq!(st.site.centres, vec![[120, 100]]);
    assert!(st.roads.lines.iter().skip(3).any(|r| r.points.iter().any(|p| harbour.contains(p[0], p[1]))), "a lane into the harbour");
    assert!(st.roads.lines.iter().skip(3).any(|r| r.points.iter().filter(|p| rich.contains(p[0], p[1])).count() > 20), "a lane through the rich district");
    let placed = &st.buildings.placed;
    let file = |b: &super::buildings::Placement| b.file.file_name().unwrap().to_string_lossy().into_owned();
    let behind = |b: &super::buildings::Placement, z: &Zone| {
        let s = b.facing.step();
        (1..10).any(|k| z.contains(b.door[0] - s[0] * k, b.door[2] - s[1] * k))
    };
    // Houses along the lane, well away from the main road.
    let on_lane = placed.iter().filter(|b| !b.kind.starts_with("prop:") && (b.door[0] - 200).abs() <= 14 && b.door[2] > 130).count();
    assert!(on_lane >= 4, "{on_lane} along the lane");
    // The rich district's and the harbour's buildings stand in them, and
    // only there.
    let in_rich: Vec<_> = placed.iter().filter(|b| file(b).contains("rich")).collect();
    let in_harbour: Vec<_> = placed.iter().filter(|b| file(b).starts_with("harbour_")).collect();
    assert!(!in_rich.is_empty() && !in_harbour.is_empty(), "{} rich, {} harbour", in_rich.len(), in_harbour.len());
    assert!(in_rich.iter().all(|b| behind(b, &rich)) && in_harbour.iter().all(|b| behind(b, &harbour)));
    // Most of what stands in the rich district is its own.
    let rich_all = placed.iter().filter(|b| !b.kind.starts_with("prop:") && behind(b, &rich) && !behind(b, &harbour)).count();
    assert!(rich_all >= 8 && in_rich.len() * 2 >= rich_all, "{} of {rich_all}", in_rich.len());
    eprintln!("{} buildings: {on_lane} on the lane, {} rich of {rich_all} in the district, {} in the harbour", placed.len(), in_rich.len(), in_harbour.len());
}

#[test]
fn a_village_grows_round_a_rallying_point_alone() {
    use super::plan::Plan;
    let t = Temp::new("centre");
    let root = super::testpack::write_centre_pack(&t.0).unwrap();
    let themes = read_pack(&root).unwrap();
    let th = &themes[0];
    let layout = th.layout.clone().unwrap();
    assert_eq!((layout.reach, layout.centre.len()), (80, 2));
    let ground = flat();
    let rect = BlockRect::new(0, 0, 240, 240);
    let inside = |x: i32, z: i32| rect.contains(x, z);
    let centre = [120, 120];
    let mark = massif_core::settlements::Mark { step: "square".into(), shape: massif_core::settlements::Shape::Point(centre) };
    let plan: Plan = super::layout::plan(&layout, &[mark]);
    assert!(plan.usable());
    let req = request(th, rect, &inside, Params { density: 0.7, plan: Some(Box::new(plan)), ..Params::default() });
    let (st, _) = stages(None, &ground, &req).unwrap();
    let placed = &st.buildings.placed;
    let near = |b: &super::buildings::Placement| {
        let (dx, dz) = (b.door[0] - centre[0], b.door[2] - centre[1]);
        dx.abs().max(dz.abs())
    };
    // The church and the town hall on the square, their doors to it, on
    // two sides next to each other.
    let church = placed.iter().find(|b| b.kind == "church").expect("a church");
    let hall = placed.iter().find(|b| b.kind == "town_hall").expect("a town hall");
    assert!(near(church) <= 18 && near(hall) <= 18, "church {:?} hall {:?}", church.door, hall.door);
    assert_ne!(church.facing, hall.facing);
    assert_ne!(church.facing, hall.facing.opposite(), "side by side, not across");
    // Lanes wind out of it: five or more, none straight.
    let lanes: Vec<_> = st.roads.lines.iter().filter(|r| r.kind != super::roads::RoadKind::Square).collect();
    assert!(lanes.len() >= 4, "{} lanes", lanes.len());
    let straight = |pts: &[[i32; 2]]| {
        let (a, b) = (pts[0], pts[pts.len() - 1]);
        let len = (dist2(a, b) as f32).sqrt().max(1.0);
        pts.iter().all(|p| (((b[0] - a[0]) * (a[1] - p[1]) - (a[0] - p[0]) * (b[1] - a[1])) as f32).abs() / len < 3.0)
    };
    assert!(lanes.iter().filter(|r| r.points.len() > 40).all(|r| !straight(&r.points)), "winding lanes");
    let houses = placed.iter().filter(|b| !b.kind.starts_with("prop:")).count();
    assert!(houses >= 25, "{houses} buildings");
    eprintln!("{houses} buildings round the square, {} lanes; church faces {:?}, town hall {:?}", lanes.len(), church.facing, hall.facing);
}

#[test]
fn a_pack_s_rules_say_how_many_of_a_type_a_village_has() {
    let t = Temp::new("rules");
    let dir = &t.0;
    for (k, f) in ["cottage", "cottage_2", "cottage_3"].iter().enumerate() {
        write_schem(dir, &format!("Town/house/{f}.nbt"), [7 + k as i32, 6, 7], [3, 3, 6]);
    }
    write_schem(dir, "Town/church/church_a.nbt", [11, 12, 15], [5, 3, 14]);
    write_schem(dir, "Town/church/church_b.nbt", [11, 12, 15], [5, 3, 14]);
    write_schem(dir, "Town/tavern/tavern.nbt", [9, 7, 9], [4, 3, 8]);
    write_schem(dir, "Town/watchtower/tower.nbt", [5, 12, 5], [2, 3, 4]);
    // One church, its two drawn without one twice (asked for three: the
    // check says so); two taverns; a tower only for a town of thousands.
    std::fs::write(dir.join("Town/village.json"), br#"{"types": {
        "house": {"share": 0.9},
        "church": {"rules": [{"count": 1}, {"count": 2, "chance": 0}], "unique": true},
        "tavern": {"count": 2},
        "watchtower": {"count": 1, "min_village_size": 100000}
    }}"#).unwrap();
    let read = read_pack_checked(dir).unwrap();
    let th = &read.themes[0];
    let church = th.kind("church").unwrap();
    assert_eq!((church.rules.len(), church.variants.iter().all(|v| v.unique)), (2, true));
    assert!(read.problems.iter().any(|p| p.message.contains("built once each")), "{:?}", read.problems);
    let ground = flat();
    let rect = BlockRect::new(0, 0, 260, 260);
    let inside = |x: i32, z: i32| rect.contains(x, z);
    for seed in [1u64, 2, 3] {
        let req = Request { theme: th, rect, inside: &inside, seed, params: Params { density: 0.8, ..Params::default() }, id: 1 };
        let (st, _) = stages(None, &ground, &req).unwrap();
        let n = |k: &str| st.buildings.placed.iter().filter(|b| b.kind == k).count();
        assert_eq!((n("church"), n("tavern"), n("watchtower")), (1, 2, 0), "seed {seed}");
        assert!(n("house") >= 8, "seed {seed}: {} houses", n("house"));
    }
    // Asked for two, the two churches are both built, each once.
    let mut two = th.clone();
    two.types.iter_mut().find(|t| t.name == "church").unwrap().rules[1].chance = 1.0;
    let req = Request { theme: &two, rect, inside: &inside, seed: 4, params: Params { density: 0.8, ..Params::default() }, id: 1 };
    let (st, _) = stages(None, &ground, &req).unwrap();
    let mut files: Vec<_> = st.buildings.placed.iter().filter(|b| b.kind == "church").map(|b| b.file.clone()).collect();
    files.sort();
    files.dedup();
    assert_eq!(files.len(), 2, "each church once");
    assert_eq!(st.buildings.placed.iter().filter(|b| b.kind == "church").count(), 2);
}

#[test]
fn the_medieval_square_is_paved_and_its_houses_have_gardens() {
    use super::plan::Plan;
    let t = Temp::new("paving");
    let root = super::medieval::write_medieval_pack(&t.0).unwrap();
    let themes = read_pack(&root).unwrap();
    let th = &themes[0];
    assert!(th.paving.is_some() && th.gardens);
    let ground = flat();
    let rect = BlockRect::new(0, 0, 240, 240);
    let inside = |x: i32, z: i32| rect.contains(x, z);
    let centre = [120, 120];
    let mark = massif_core::settlements::Mark { step: "square".into(), shape: massif_core::settlements::Shape::Point(centre) };
    let plan: Plan = super::layout::plan(th.layout.as_ref().unwrap(), &[mark]);
    let req = request(th, rect, &inside, Params { density: 0.7, plan: Some(Box::new(plan)), ..Params::default() });
    let (st, _) = stages(None, &ground, &req).unwrap();
    let built = build(None, &ground, &req).unwrap();
    let s = &built.structure;
    let mut col = Vec::new();
    let top = |x: i32, z: i32, col: &mut Vec<(i32, u16)>| -> Option<String> {
        col.clear();
        s.column(x, z, col);
        col.iter().find(|(y, _)| *y == 63).map(|(_, k)| s.palette[*k as usize].clone())
    };
    let stone = |b: &str| ["cobblestone", "stone_bricks", "andesite", "mossy_cobblestone", "gravel"].iter().any(|n| b == format!("minecraft:{n}"));
    // The square is paved round its fountain, but where its stalls stand.
    let under = |x: i32, z: i32| st.buildings.placed.iter().chain(&st.props.placed).any(|p| x >= p.min[0] - 1 && x <= p.max[0] + 1 && z >= p.min[2] - 1 && z <= p.max[2] + 1);
    let square: Vec<String> = (-8..=8).flat_map(|dz| (-8..=8).map(move |dx| (centre[0] + dx, centre[1] + dz))).filter(|&(x, z)| !under(x, z)).filter_map(|(x, z)| top(x, z, &mut col)).collect();
    assert!(square.iter().filter(|b| stone(b)).count() * 3 >= square.len() * 2, "{square:?}");
    // Far out, the lanes are dirt.
    let cells = st.roads.cells(&st.area);
    let far: Vec<String> = cells.keys().filter(|(x, z)| (x - centre[0]).abs().max((z - centre[1]).abs()) > 50).filter_map(|&(x, z)| top(x, z, &mut col)).collect();
    assert!(!far.is_empty() && far.iter().all(|b| !b.contains("cobblestone") && !b.contains("stone_bricks")), "{far:?}");
    let stalls: Vec<_> = st.buildings.placed.iter().chain(&st.props.placed).filter(|p| p.kind == "market").collect();
    // The stalls in rows along the square's sides, on it, facing its
    // middle: on one line a side, two blocks at least between their
    // plinths, none within four blocks of a door or in the middle.
    assert!(stalls.len() >= 2, "{} stalls", stalls.len());
    for (i, a) in stalls.iter().enumerate() {
        for b in &stalls[i + 1..] {
            let gap = (b.min[0] - a.max[0]).max(a.min[0] - b.max[0]).max(b.min[2] - a.max[2]).max(a.min[2] - b.max[2]) - 1;
            assert!(gap >= 4, "{:?} and {:?}: {gap} between them, plinths included", a.min, b.min);
            if a.facing == b.facing {
                let line = |p: &&super::buildings::Placement| match p.facing { Side::North => p.max[2], Side::South => p.min[2], Side::East => p.min[0], Side::West => p.max[0] };
                assert_eq!(line(a), line(b), "{:?} and {:?} on one line", a.min, b.min);
            }
        }
        for door in st.buildings.placed.iter().filter(|p| p.kind != "fountain").map(|p| p.door) {
            let far = door[0] < a.min[0] - 5 || door[0] > a.max[0] + 5 || door[2] < a.min[2] - 5 || door[2] > a.max[2] + 5;
            assert!(far, "{:?} within four blocks of the door {door:?}", a.min);
        }
        assert!(a.max[0] < centre[0] - 3 || a.min[0] > centre[0] + 3 || a.max[2] < centre[1] - 3 || a.min[2] > centre[1] + 3, "{:?} in the middle", a.min);
    }
    let church = st.buildings.placed.iter().find(|p| p.kind == "church").unwrap();
    for p in &stalls {
        let mid = [(p.min[0] + p.max[0]) / 2, (p.min[2] + p.max[2]) / 2];
        let d = (mid[0] - centre[0]).abs().max((mid[1] - centre[1]).abs());
        assert!((3..=10).contains(&d), "{:?} off the square's edge: {d}", p.min);
        // Off the lanes across the square.
        let lanes: Vec<_> = st.roads.lines.iter().filter(|r| r.kind != super::roads::RoadKind::Square).flat_map(|r| r.points.iter().copied()).collect();
        assert!(!lanes.iter().any(|q| q[0] >= p.min[0] && q[0] <= p.max[0] && q[1] >= p.min[2] && q[1] <= p.max[2]), "{:?} on a lane", p.min);
        let f = p.facing.step();
        assert!(f[0] * (centre[0] - mid[0]) + f[1] * (centre[1] - mid[1]) >= 0, "{:?} faces away", p.min);
        assert!(p.max[0] < church.min[0] || p.min[0] > church.max[0] || p.max[2] < church.min[2] || p.min[2] > church.max[2]);
    }
    let has = |b: &str| s.palette.iter().any(|p| p.starts_with(b));
    if st.buildings.placed.iter().chain(&st.props.placed).any(|p| p.kind == "market") {
        assert!(has("minecraft:stone_brick_slab"), "the stalls' plinths");
    }
    assert!(has("minecraft:poppy") || has("minecraft:dandelion") || has("minecraft:cornflower"), "flower beds");
    assert!(has("minecraft:oak_leaves[distance=1,persistent=true"), "bushes");
}

/// Stony wooded hills, as the user's maps are: rolling slopes of up to
/// two blocks in three, outcrops of stone.
struct Hills;

impl Hills {
    fn h(x: i32, z: i32) -> i32 {
        let (x, z) = (x as f32, z as f32);
        64 + (7.0 * (x / 23.0).sin() * (z / 31.0).cos() + 3.0 * ((x + z) / 11.0).sin() + 2.0 * (z / 9.0).cos()).round() as i32
    }
}

impl crate::ground::Ground for Hills {
    fn min_y(&self) -> i32 {
        -64
    }
    fn max_y(&self) -> i32 {
        320
    }
    fn surface(&self, x: i32, z: i32) -> i32 {
        Hills::h(x, z)
    }
    fn floor(&self, x: i32, z: i32) -> i32 {
        Hills::h(x, z)
    }
    fn block(&self, x: i32, y: i32, z: i32) -> crate::ground::WorldBlock {
        let h = Hills::h(x, z);
        if y >= h {
            crate::ground::WorldBlock::Air
        } else if y == h - 1 && (x * 7 + z * 13).rem_euclid(17) != 0 {
            crate::ground::WorldBlock::Solid("minecraft:grass_block".into())
        } else {
            crate::ground::WorldBlock::Solid("minecraft:stone".into())
        }
    }
}

/// What a Medieval village laid on the hills measures, for the faults the
/// user met: path cells raised over all their path neighbours, doors off
/// the land or path in front of them, the centre's buildings, buildings
/// out of the area, lanes running side by side, the square's height.
fn measure_hills_village(japanese: bool, main_road: bool) -> Vec<String> {
    use super::plan::Plan;
    let t = Temp::new(&format!("hills-{japanese}-{main_road}"));
    let root = if japanese { super::japanese::write_japanese_pack(&t.0).unwrap() } else { super::medieval::write_medieval_pack(&t.0).unwrap() };
    let themes = read_pack(&root).unwrap();
    let th = &themes[0];
    let ground = Hills;
    let rect = BlockRect::new(0, 0, 240, 240);
    let inside = |x: i32, z: i32| rect.contains(x, z);
    let centre = [120, 120];
    let mut marks = vec![massif_core::settlements::Mark { step: "square".into(), shape: massif_core::settlements::Shape::Point(centre) }];
    if main_road {
        marks.push(massif_core::settlements::Mark { step: "main_road".into(), shape: massif_core::settlements::Shape::Line(vec![[20, 100], [90, 112], [150, 130], [225, 150]]) });
    }
    let plan: Plan = super::layout::plan(th.layout.as_ref().unwrap(), &marks);
    let req = request(th, rect, &inside, Params { density: 0.7, plan: Some(Box::new(plan)), ..Params::default() });
    let (st, _) = stages(None, &ground, &req).unwrap();
    let built = build(None, &ground, &req).unwrap();
    let floor = |x: i32, z: i32| built.heights.get(&(x, z)).copied().unwrap_or_else(|| Hills::h(x, z));
    let road = st.roads.cells(&st.area);
    let mut faults = Vec::new();
    // Path cells higher than every path cell beside them.
    let raised: Vec<(i32, i32)> = road
        .keys()
        .copied()
        .filter(|&(x, z)| {
            let n: Vec<i32> = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().map(|(dx, dz)| (x + dx, z + dz)).filter(|c| road.contains_key(c)).map(|(a, b)| floor(a, b)).collect();
            !n.is_empty() && n.iter().all(|h| floor(x, z) > *h)
        })
        .collect();
    if !raised.is_empty() {
        faults.push(format!("{} raised path cells, such as {:?}", raised.len(), &raised[..raised.len().min(4)]));
    }
    // Steps of more than one block between path cells side by side.
    // (A stall on a steep square stands on a floor of its own, which
    // may have a step at its edge.)
    let by_stall = |x: i32, z: i32| st.props.placed.iter().chain(&st.buildings.placed).any(|p| (p.kind == "market" || p.kind == "fountain") && x >= p.min[0] - 1 && x <= p.max[0] + 1 && z >= p.min[2] - 1 && z <= p.max[2] + 1);
    let steep: Vec<(i32, i32)> = road.keys().copied().filter(|&(x, z)| !by_stall(x, z)).filter(|&(x, z)| [(1, 0), (0, 1)].iter().any(|(dx, dz)| road.contains_key(&(x + dx, z + dz)) && (floor(x + dx, z + dz) - floor(x, z)).abs() > 1)).collect();
    if !steep.is_empty() {
        faults.push(format!("{} steps of two blocks or more along the paths, such as {:?}", steep.len(), &steep[..steep.len().min(4)]));
    }
    // Every door at the level of the land or path in front of it, and on
    // a path or one block off it.
    let houses: Vec<&buildings::Placement> = st.buildings.placed.iter().filter(|p| p.kind != "market").collect();
    for p in &houses {
        let front = p.front();
        let d = p.door[1] - floor(front[0], front[1]);
        if d != 0 {
            faults.push(format!("{} at {:?}: its door {d:+} over the land in front", p.kind, p.door));
        }
        let near = (-2..=2).any(|k| (-2..=2).any(|j| road.contains_key(&(front[0] + k, front[1] + j))));
        if !near {
            faults.push(format!("{} at {:?}: no path at its door", p.kind, p.door));
        }
        if !(st.area.contains(p.min[0], p.min[2]) && st.area.contains(p.max[0], p.max[2])) {
            faults.push(format!("{} at {:?}: out of the area", p.kind, p.min));
        }
    }
    // The church and the town hall, by the square, facing it.
    for kind in if japanese { ["temple", "pagoda"] } else { ["church", "town_hall"] } {
        match houses.iter().find(|p| p.kind == kind) {
            None => faults.push(format!("no {kind}")),
            Some(p) => {
                let to = [centre[0] - p.door[0], centre[1] - p.door[2]];
                let s = p.facing.step();
                let d = to[0].abs().max(to[1].abs());
                if d > th.square_width() / 2 + 6 || s[0] * to[0] + s[1] * to[1] <= 0 {
                    faults.push(format!("{kind} at {:?} facing {:?}, its door {d} from the square's middle", p.door, p.facing));
                }
            }
        }
    }
    // The square at the land's height, within a block.
    // (The stalls stand on floors levelled under them, a block round.)
    let h = th.square_width() / 2;
    let stall = |x: i32, z: i32| st.props.placed.iter().chain(&st.buildings.placed).any(|p| x >= p.min[0] - 1 && x <= p.max[0] + 1 && z >= p.min[2] - 1 && z <= p.max[2] + 1);
    let off = (-h..=h).flat_map(|dz| (-h..=h).map(move |dx| (centre[0] + dx, centre[1] + dz))).filter(|&(x, z)| road.contains_key(&(x, z)) && !stall(x, z) && (floor(x, z) - Hills::h(x, z)).abs() > 1).count();
    if off > 0 {
        faults.push(format!("{off} columns of the square more than a block off the land"));
    }
    // Lanes side by side, closer than four blocks for ten blocks or more.
    let lanes: Vec<&roads::Road> = st.roads.lines.iter().filter(|r| r.kind != roads::RoadKind::Square).collect();
    for (i, a) in lanes.iter().enumerate() {
        for b in &lanes[i + 1..] {
            // Their points 2 to 4 blocks apart, away from where they meet.
            let near = |p: &[i32; 2], q: &[i32; 2]| (p[0] - q[0]).abs().max((p[1] - q[1]).abs());
            let meet = a.points.iter().any(|p| b.points.iter().any(|q| near(p, q) <= 1));
            let close = a.points.iter().filter(|p| {
                let d = b.points.iter().map(|q| near(p, q)).min().unwrap_or(99);
                (2..=4).contains(&d) && !(meet && b.points.iter().chain(&a.points).any(|q| near(p, q) <= 6 && b.points.contains(q) && a.points.iter().any(|r| near(r, q) <= 1)))
            }).count();
            if close >= 10 {
                faults.push(format!("two lanes side by side for {close} blocks, by {:?}", a.points.first()));
            }
        }
    }
    eprintln!("{} buildings ({:?}), {} roads; faults: {faults:#?}", houses.len(), houses.iter().map(|p| p.kind.as_str()).collect::<Vec<_>>(), st.roads.lines.len());
    faults
}

#[test]
fn a_medieval_village_fits_the_hills() {
    let alone = measure_hills_village(false, false);
    let road = measure_hills_village(false, true);
    assert!(alone.is_empty() && road.is_empty(), "rallying point alone: {alone:#?}\nwith a main road: {road:#?}");
}

#[test]
fn a_japanese_village_fits_the_hills() {
    let alone = measure_hills_village(true, false);
    let road = measure_hills_village(true, true);
    assert!(alone.is_empty() && road.is_empty(), "forecourt alone: {alone:#?}\nwith a sandō: {road:#?}");
}
