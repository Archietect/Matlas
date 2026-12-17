//! Massif's Medieval village pack: a village grown round a rallying point,
//! a main road if one wants; its church (one of two) facing the square,
//! its town hall beside it, a chapel in larger villages, stalls round the
//! square. The church, chapel, town hall and stalls are the user's builds
//! (`tools/medieval_pack.py` makes them from their generator scripts into
//! `assets/medieval`); its houses are laid by the house grammar of
//! [`massif_core::house`], of several shapes, both wealths and seeds.

use std::path::{Path, PathBuf};

/// The pack's schematics: those `tools/medieval_pack.py` writes (the
/// church, chapel, town hall and Massif's stalls), and the user's tavern,
/// forge, bakery, mill, manor, watchtower, barn, fountain, three houses and
/// four stalls, as they made them.
const FILES: &[(&str, &[u8])] = &[
    ("bakery/boulangerie.schem", include_bytes!("../../assets/medieval/bakery/boulangerie.schem")),
    ("forge/forge.schem", include_bytes!("../../assets/medieval/forge/forge.schem")),
    ("fountain/fontaine.schem", include_bytes!("../../assets/medieval/fountain/fontaine.schem")),
    ("house/maison_bois.schem", include_bytes!("../../assets/medieval/house/maison_bois.schem")),
    ("house/maison_chaux.schem", include_bytes!("../../assets/medieval/house/maison_chaux.schem")),
    ("house/maison_colombages.schem", include_bytes!("../../assets/medieval/house/maison_colombages.schem")),
    ("manor/manoir.schem", include_bytes!("../../assets/medieval/manor/manoir.schem")),
    ("mill/moulin.schem", include_bytes!("../../assets/medieval/mill/moulin.schem")),
    ("stable/grange_ecurie.schem", include_bytes!("../../assets/medieval/stable/grange_ecurie.schem")),
    ("tavern/auberge.schem", include_bytes!("../../assets/medieval/tavern/auberge.schem")),
    ("watchtower/tour_de_guet.schem", include_bytes!("../../assets/medieval/watchtower/tour_de_guet.schem")),
    ("market/etal_fleurs.schem", include_bytes!("../../assets/medieval/market/etal_fleurs.schem")),
    ("market/etal_fruits.schem", include_bytes!("../../assets/medieval/market/etal_fruits.schem")),
    ("market/etal_outils.schem", include_bytes!("../../assets/medieval/market/etal_outils.schem")),
    ("market/etal_primeur.schem", include_bytes!("../../assets/medieval/market/etal_primeur.schem")),
    ("chapel/chapelle.schem", include_bytes!("../../assets/medieval/chapel/chapelle.schem")),
    ("church/eglise_2_clochers.schem", include_bytes!("../../assets/medieval/church/eglise_2_clochers.schem")),
    ("church/eglise_base.schem", include_bytes!("../../assets/medieval/church/eglise_base.schem")),
    ("market/stall_a_blue.schem", include_bytes!("../../assets/medieval/market/stall_a_blue.schem")),
    ("market/stall_a_cyan.schem", include_bytes!("../../assets/medieval/market/stall_a_cyan.schem")),
    ("market/stall_a_lime.schem", include_bytes!("../../assets/medieval/market/stall_a_lime.schem")),
    ("market/stall_a_orange.schem", include_bytes!("../../assets/medieval/market/stall_a_orange.schem")),
    ("market/stall_a_purple.schem", include_bytes!("../../assets/medieval/market/stall_a_purple.schem")),
    ("market/stall_a_red.schem", include_bytes!("../../assets/medieval/market/stall_a_red.schem")),
    ("market/stall_a_yellow.schem", include_bytes!("../../assets/medieval/market/stall_a_yellow.schem")),
    ("market/stall_b_blue.schem", include_bytes!("../../assets/medieval/market/stall_b_blue.schem")),
    ("market/stall_b_cyan.schem", include_bytes!("../../assets/medieval/market/stall_b_cyan.schem")),
    ("market/stall_b_lime.schem", include_bytes!("../../assets/medieval/market/stall_b_lime.schem")),
    ("market/stall_b_orange.schem", include_bytes!("../../assets/medieval/market/stall_b_orange.schem")),
    ("market/stall_b_purple.schem", include_bytes!("../../assets/medieval/market/stall_b_purple.schem")),
    ("market/stall_b_red.schem", include_bytes!("../../assets/medieval/market/stall_b_red.schem")),
    ("market/stall_b_yellow.schem", include_bytes!("../../assets/medieval/market/stall_b_yellow.schem")),
    ("market/stall_c_blue.schem", include_bytes!("../../assets/medieval/market/stall_c_blue.schem")),
    ("market/stall_c_cyan.schem", include_bytes!("../../assets/medieval/market/stall_c_cyan.schem")),
    ("market/stall_c_lime.schem", include_bytes!("../../assets/medieval/market/stall_c_lime.schem")),
    ("market/stall_c_orange.schem", include_bytes!("../../assets/medieval/market/stall_c_orange.schem")),
    ("market/stall_c_purple.schem", include_bytes!("../../assets/medieval/market/stall_c_purple.schem")),
    ("market/stall_c_red.schem", include_bytes!("../../assets/medieval/market/stall_c_red.schem")),
    ("market/stall_c_yellow.schem", include_bytes!("../../assets/medieval/market/stall_c_yellow.schem")),
    ("market/stall_d_smithy.schem", include_bytes!("../../assets/medieval/market/stall_d_smithy.schem")),
    ("town_hall/mairie.schem", include_bytes!("../../assets/medieval/town_hall/mairie.schem")),
];

/// The stalls' footprints across (x) and deep (z): their doors are on the
/// front (south) at the ground, the stalls having no foundation.
const STALLS: &[(&str, [i32; 2])] = &[("stall_a", [3, 4]), ("stall_b", [5, 4]), ("stall_c", [5, 7]), ("stall_d", [5, 5])];

/// Cells of a house plan, x and z.
type Cells = &'static [[i32; 2]];

/// The houses: their cells on the ground and on a storey above, each in
/// two wealths and two seeds. Their front, with the door, faces north.
const HOUSES: &[(Cells, Cells)] = &[
    (&[[0, 0], [0, 1]], &[]),
    (&[[0, 0], [1, 0]], &[]),
    (&[[0, 0], [1, 0], [0, 1], [1, 1]], &[]),
    (&[[0, 0], [1, 0], [0, 1], [1, 1]], &[[0, 0], [1, 0]]),
    (&[[0, 0], [1, 0], [0, 1]], &[]),
    (&[[0, 0], [1, 0], [0, 1]], &[[0, 0], [1, 0]]),
    (&[[0, 0], [1, 0], [2, 0]], &[[0, 0], [1, 0], [2, 0]]),
    (&[[0, 0], [1, 0], [2, 0], [1, 1]], &[]),
    (&[[0, 0], [1, 0], [0, 1], [1, 1], [0, 2], [1, 2]], &[]),
];

/// The houses written as schematics into `root/house/`, from the house
/// grammar: each set on two more layers of cobblestone under its plinth
/// (the pack's three of foundation), its eaves and barge boards inside.
fn write_houses(root: &Path) -> std::io::Result<()> {
    use massif_core::settlements::{Building, BuildingSource, Cell, CellKind};
    for (k, (ground, upper)) in HOUSES.iter().enumerate() {
        // Poor, middle and rich, two of each. A rich house's stone ground
        // floor carries one timber storey: an upper one only over the
        // largest plans.
        for (wealth, seed) in [(1.5, 1u64), (1.5, 6), (2.0, 2), (2.0, 5), (3.0, 3), (3.0, 4)] {
            let mut b = Building::new(1, [0, 0, 0], BuildingSource::Architecture { pack: String::new(), style: "House".into() });
            let upper: &[[i32; 2]] = if wealth >= 2.5 && ground.len() < 4 { &[] } else { upper };
            b.cells = ground.iter().map(|c| Cell { at: [c[0], 0, c[1]], kind: CellKind::Room }).chain(upper.iter().map(|c| Cell { at: [c[0], 1, c[1]], kind: CellKind::Room })).collect();
            b.params.insert("wealth".into(), wealth);
            b.seed = seed + k as u64 * 8;
            let mut blocks = b.blocks();
            // Two layers of foundation under the plinth's columns.
            let plinth: Vec<[i32; 3]> = blocks.iter().filter(|(p, _)| p[1] == 0).map(|(p, _)| *p).collect();
            for p in plinth {
                for y in [-2, -1] {
                    blocks.push(([p[0], y, p[2]], "minecraft:cobblestone".to_owned()));
                }
            }
            let lo = [0, 1, 2].map(|a| blocks.iter().map(|(p, _)| p[a]).min().unwrap_or(0));
            let hi = [0, 1, 2].map(|a| blocks.iter().map(|(p, _)| p[a]).max().unwrap_or(0));
            let size = [hi[0] - lo[0] + 1, hi[1] - lo[1] + 1, hi[2] - lo[2] + 1];
            let placed: super::testpack::Blocks = blocks.into_iter().map(|(p, s)| ([p[0] - lo[0], p[1] - lo[1], p[2] - lo[2]], s, None)).collect();
            let w = if wealth >= 2.5 { 3 } else if wealth >= 1.75 { 2 } else { 1 };
            super::testpack::write(root, &format!("house/house_{}_w{w}_{seed}.nbt", k + 1), (size, placed))?;
        }
    }
    Ok(())
}

/// The pack's wells, into `root/well/`: a rim of stone five blocks square
/// a block above the ground (stone bricks or cobblestone, mossy here and
/// there), water in its shaft, a spruce post at each corner under beams,
/// and over it a little roof by the pack's rules, a lantern hanging on a
/// chain from its ridge.
fn write_wells(root: &Path) -> std::io::Result<()> {
    let found = 3;
    for (k, bricks) in [true, false].into_iter().enumerate() {
        let mut b: std::collections::HashMap<[i32; 3], String> = std::collections::HashMap::new();
        let mix = |x: i32, y: i32, z: i32| {
            let h = (x * 7 + y * 13 + z * 5 + k as i32 * 3).rem_euclid(5);
            match (bricks, h) {
                (true, 0) => "minecraft:mossy_stone_bricks",
                (true, 1) => "minecraft:cracked_stone_bricks",
                (true, _) => "minecraft:stone_bricks",
                (false, 0 | 1) => "minecraft:mossy_cobblestone",
                (false, _) => "minecraft:cobblestone",
            }
        };
        for z in 0..5 {
            for x in 0..5 {
                let rim = x == 0 || z == 0 || x == 4 || z == 4;
                b.insert([x, 0, z], "minecraft:cobblestone".into());
                for y in 1..found {
                    b.insert([x, y, z], if rim { mix(x, y, z).into() } else { "minecraft:water[level=0]".into() });
                }
                if rim {
                    b.insert([x, found, z], mix(x, found, z).into());
                }
                let corner = (x == 0 || x == 4) && (z == 0 || z == 4);
                if corner {
                    for y in found + 1..found + 3 {
                        b.insert([x, y, z], "minecraft:spruce_log[axis=y]".into());
                    }
                }
            }
        }
        // Beams round the top of the posts.
        let ytop = found + 3;
        for i in 0..5 {
            for (p, axis) in [([i, ytop, 0], "x"), ([i, ytop, 4], "x"), ([0, ytop, i], "z"), ([4, ytop, i], "z")] {
                b.entry(p).or_insert(format!("minecraft:spruce_log[axis={axis}]"));
            }
        }
        // The roof along x, its gables of spruce planks round a post; a
        // ridge beam under its apex, the chain and the lantern under it.
        for (p, s) in massif_core::house::roof_blocks((0, 4, 0, 4), ytop, false, "minecraft:spruce_log", "minecraft:spruce_planks", k == 0) {
            b.entry(p).or_insert(s);
        }
        for x in 1..4 {
            b.insert([x, ytop + 2, 2], "minecraft:spruce_log[axis=x]".into());
        }
        b.insert([2, ytop + 1, 2], "minecraft:chain[axis=y,waterlogged=false]".into());
        b.insert([2, ytop, 2], "minecraft:lantern[hanging=true,waterlogged=false]".into());
        massif_core::connect::connect(&mut b);
        let lo = [0, 1, 2].map(|a| b.keys().map(|p| p[a]).min().unwrap_or(0));
        let hi = [0, 1, 2].map(|a| b.keys().map(|p| p[a]).max().unwrap_or(0));
        let size = [hi[0] - lo[0] + 1, hi[1] - lo[1] + 1, hi[2] - lo[2] + 1];
        let mut placed: super::testpack::Blocks = b.into_iter().map(|(p, s)| ([p[0] - lo[0], p[1] - lo[1], p[2] - lo[2]], s, None)).collect();
        placed.sort_by_key(|b| b.0);
        super::testpack::write(root, &format!("well/well_{}.nbt", k + 1), (size, placed))?;
    }
    Ok(())
}

/// Write the Medieval pack into `dir` (`dir/Medieval/…`): its folder.
pub fn write_medieval_pack(dir: &Path) -> std::io::Result<PathBuf> {
    let root = dir.join("Medieval");
    std::fs::create_dir_all(&root)?;
    for (path, bytes) in FILES {
        let p = root.join(path);
        if let Some(d) = p.parent() {
            std::fs::create_dir_all(d)?;
        }
        std::fs::write(p, bytes)?;
    }
    write_houses(&root)?;
    super::testpack::write_wells_and_props(&root)?;
    write_wells(&root)?;
    let mut files = serde_json::Map::new();
    for (path, _) in FILES.iter().filter(|(p, _)| p.starts_with("market/")) {
        let name = path.trim_start_matches("market/");
        if let Some((_, [w, d])) = STALLS.iter().find(|(k, _)| name.starts_with(k)) {
            files.insert(name.to_owned(), serde_json::json!({ "door": [w / 2, 0, d - 1] }));
        }
    }
    for (name, door) in [("etal_primeur.schem", [1, 3, 3]), ("etal_fruits.schem", [2, 3, 3]), ("etal_fleurs.schem", [2, 3, 4]), ("etal_outils.schem", [2, 3, 4])] {
        files.insert(name.to_owned(), serde_json::json!({ "door": door }));
    }
    // The user's three houses among the grammar's, three in ten.
    let grammar = HOUSES.len() as f64 * 6.0;
    let theirs = grammar * 0.3 / 0.7 / 3.0;
    let houses = serde_json::json!({
        "maison_bois.schem": { "door": [3, 3, 8], "entrance": "south", "weight": theirs },
        "maison_chaux.schem": { "door": [4, 3, 10], "entrance": "south", "weight": theirs },
        "maison_colombages.schem": { "door": [5, 3, 12], "entrance": "south", "weight": theirs }
    });
    let one = |file: &str, door: [i32; 3]| serde_json::json!({ file: { "door": door, "entrance": "south" } });
    let manifest = serde_json::json!({
        "name": "Medieval",
        "author": "Massif",
        "description": "A medieval village grown round its square: a church facing it, the town hall beside it, a tavern, a forge and a bakery, stalls in rows on the square, houses along winding lanes; a manor, a mill, watchtowers and a barn on its outskirts, a fountain in larger villages.",
        "foundation": 3,
        "sizes": { "small": [7, 11], "medium": [11, 16], "large": [16, 24] },
        "types": {
            "house": { "share": 0.9, "entrance": "north", "files": houses },
            "well": { "max": 1, "centre": true, "rules": [{ "count": 1, "max_village_size": 29 }] },
            "fountain": { "share": 0, "max": 1, "place": "middle", "rules": [{ "count": 1, "min_village_size": 30 }], "files": one("fontaine.schem", [3, 3, 6]) },
            "tavern": { "share": 0, "max": 1, "near": "town_hall", "rules": [{ "count": 1, "min_village_size": 20 }], "files": one("auberge.schem", [6, 3, 16]) },
            "forge": { "share": 0, "max": 1, "count": 1, "files": one("forge.schem", [4, 3, 10]) },
            "bakery": { "share": 0, "max": 1, "count": 1, "files": one("boulangerie.schem", [4, 3, 8]) },
            "manor": { "share": 0, "max": 1, "edge": true, "rules": [{ "count": 1, "min_village_size": 30 }], "files": one("manoir.schem", [8, 4, 20]) },
            "mill": { "share": 0, "max": 1, "edge": true, "prefer": "high_ground", "count": 1, "files": one("moulin.schem", [4, 3, 8]) },
            "watchtower": { "share": 0, "max": 2, "edge": true, "rules": [{ "count": [1, 2], "min_village_size": 25 }], "files": one("tour_de_guet.schem", [2, 3, 4]) },
            "stable": { "share": 0, "max": 1, "edge": true, "count": 1, "files": one("grange_ecurie.schem", [5, 3, 14]) },
            "church": { "share": 0, "count": 1, "unique": true },
            "town_hall": { "share": 0, "count": 1 },
            "chapel": { "share": 0, "rules": [{ "count": 1, "chance": 0.5, "min_village_size": 40 }] },
            "market": { "share": 0, "max": 4, "files": files }
        },
        "props": { "along_roads": ["lamppost", "bench"], "near": { "market": ["cart", "crates"] } },
        "roads": {
            "main": { "width": 4, "blocks": { "minecraft:dirt_path": 5, "minecraft:coarse_dirt": 2, "minecraft:gravel": 1 }, "edges": { "minecraft:coarse_dirt": 3, "minecraft:dirt_path": 2, "minecraft:gravel": 1 } },
            "side": { "width": 2, "blocks": { "minecraft:dirt_path": 4, "minecraft:coarse_dirt": 2, "minecraft:gravel": 1 } },
            "square": {
                "width": 21,
                "blocks": { "minecraft:cobblestone": 5, "minecraft:stone_bricks": 3, "minecraft:andesite": 3, "minecraft:mossy_cobblestone": 1, "minecraft:gravel": 1 },
                "edges": { "minecraft:stone_bricks": 6, "minecraft:mossy_stone_bricks": 1 },
                "reach": 9,
                "fade": 12
            }
        },
        "gardens": true,
        "layout": {
            "version": 1,
            "reach": 80,
            "steps": [
                { "id": "square", "kind": "point", "role": "square", "name": "Rallying point", "need": "required", "help": "Where the market square stands: the village grows round it.", "color": "#e07b39", "ideal": { "count": [1, 1] } },
                { "id": "main_road", "kind": "road", "role": "main", "name": "Main road", "need": "optional", "help": "The road through, which the lanes join.", "color": "#c8a46e" }
            ],
            "centre": [
                { "type": "church", "faces": "square" },
                { "type": "town_hall", "beside": "church" }
            ]
        }
    });
    std::fs::write(root.join("village.json"), serde_json::to_string_pretty(&manifest).map_err(std::io::Error::other)?)?;
    Ok(root)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_medieval_pack_reads_with_its_rules_and_the_user_s_builds() {
        let dir = std::env::temp_dir().join(format!("massif-medieval-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let root = write_medieval_pack(&dir).unwrap();
        let read = crate::village::pack::read_pack_checked(&root).unwrap();
        assert!(!read.problems.iter().any(|p| p.serious), "{:?}", read.problems);
        let th = &read.themes[0];
        assert_eq!(th.pack, "Medieval");
        let church = th.kind("church").unwrap();
        assert_eq!((church.variants.len(), church.rules.len(), church.variants.iter().all(|v| v.unique)), (2, 1, true));
        assert_eq!(th.kind("town_hall").unwrap().variants.len(), 1);
        // The houses of the grammar, their doors found on their fronts.
        let house = th.kind("house").unwrap();
        assert_eq!(house.variants.len(), HOUSES.len() * 6 + 3);
        for t in ["tavern", "forge", "bakery", "mill", "manor", "watchtower", "stable", "fountain"] {
            assert_eq!(th.kind(t).map(|k| k.variants.len()), Some(1), "{t}");
        }
        assert_eq!(th.kind("market").unwrap().variants.len(), 26);
        let grammar = |v: &&crate::village::pack::Variant| v.file.file_name().is_some_and(|n| n.to_string_lossy().starts_with("house_"));
        assert!(house.variants.iter().filter(grammar).all(|v| v.door_found && v.entrance == crate::village::Side::North), "{:?}", house.variants.iter().filter(|v| !v.door_found).map(|v| &v.file).collect::<Vec<_>>());
        // The user's three, three houses in ten.
        let (theirs, all): (f32, f32) = (house.variants.iter().filter(|v| !grammar(v)).map(|v| v.weight).sum(), house.variants.iter().map(|v| v.weight).sum());
        assert!((theirs / all - 0.3).abs() < 0.01, "{}", theirs / all);
        assert_eq!(th.kind("chapel").unwrap().rules[0].min_village_size, 40);
        let market = th.kind("market").unwrap();
        // Massif's stalls stand on the ground, their doors at its level.
        let ours: Vec<_> = market.variants.iter().filter(|v| v.file.file_name().is_some_and(|n| n.to_string_lossy().starts_with("stall_"))).collect();
        assert_eq!(ours.len(), 22);
        assert!(ours.iter().all(|v| v.door[1] == 0), "{:?}", ours.iter().map(|v| v.door).collect::<Vec<_>>());
        let layout = th.layout.as_ref().unwrap();
        assert_eq!((layout.reach, layout.centre.len()), (80, 2));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
