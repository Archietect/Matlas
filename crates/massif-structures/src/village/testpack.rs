//! A Plains pack of plain boxes at the sizes of the user's list (small
//! houses 7–11, medium 11–16, manors 16–24, a church up to 24 × 40…), each
//! with a door on its south side over three layers of foundation: what the
//! village is tested with, and checked in the game with, before the real
//! schematics are ready. `massif-cli village-test-pack <dir>` writes it.

use crate::nbt::Compound;
use crate::testing::template_bytes;
use std::path::Path;

type Blocks = Vec<([i32; 3], String, Option<Compound>)>;

/// The look of a box: its walls, its roof, its trim.
struct Look {
    wall: &'static str,
    roof: &'static str,
    trim: &'static str,
}

const LOOKS: [Look; 4] = [
    Look { wall: "minecraft:oak_planks", roof: "minecraft:bricks", trim: "minecraft:stripped_oak_log[axis=y]" },
    Look { wall: "minecraft:spruce_planks", roof: "minecraft:deepslate_tiles", trim: "minecraft:spruce_log[axis=y]" },
    Look { wall: "minecraft:white_terracotta", roof: "minecraft:dark_oak_planks", trim: "minecraft:dark_oak_log[axis=y]" },
    Look { wall: "minecraft:birch_planks", roof: "minecraft:stone_bricks", trim: "minecraft:stripped_spruce_log[axis=y]" },
];

/// A house-like box `w` wide, `d` deep, its walls `wall_h` high over
/// `found` layers of foundation, a stepped roof, windows, a door in the
/// middle of the south wall at floor level.
fn building(w: i32, d: i32, wall_h: i32, found: i32, look: &Look) -> ([i32; 3], Blocks) {
    let roof_layers = (w.min(d) + 1) / 2;
    let h = found + wall_h + roof_layers;
    let mut b: Blocks = Vec::new();
    let mut set = |p: [i32; 3], s: &str| b.push((p, s.to_owned(), None));
    let door_x = w / 2;
    for y in 0..h {
        for z in 0..d {
            for x in 0..w {
                let edge = x == 0 || z == 0 || x == w - 1 || z == d - 1;
                let corner = (x == 0 || x == w - 1) && (z == 0 || z == d - 1);
                if y < found - 1 {
                    set([x, y, z], "minecraft:cobblestone");
                } else if y == found - 1 {
                    set([x, y, z], if edge { "minecraft:cobblestone" } else { "minecraft:spruce_planks" });
                } else if y < found + wall_h {
                    let wy = y - found;
                    if x == door_x && z == d - 1 && wy < 2 {
                        let half = if wy == 0 { "lower" } else { "upper" };
                        set([x, y, z], &format!("minecraft:oak_door[facing=south,half={half},hinge=left,open=false,powered=false]"));
                    } else if corner {
                        set([x, y, z], look.trim);
                    } else if edge {
                        let window = wy == 1 && wall_h >= 3 && ((x % 3 == 1 && (z == 0 || z == d - 1)) || (z % 3 == 1 && (x == 0 || x == w - 1)));
                        set([x, y, z], if window { "minecraft:glass_pane" } else { look.wall });
                    } else {
                        set([x, y, z], "minecraft:air");
                    }
                } else {
                    // The roof: each layer one block in from the one below.
                    let k = y - found - wall_h;
                    let inset = x.min(w - 1 - x).min(z.min(d - 1 - z));
                    if inset == k {
                        set([x, y, z], look.roof);
                    } else if inset > k {
                        set([x, y, z], "minecraft:air");
                    }
                }
            }
        }
    }
    ([w, h, d], b)
}

/// A tower of `side` blocks, `wall_h` high: a watchtower, a windmill (with
/// sails on its south face), a wall's tower.
fn tower(side: i32, wall_h: i32, found: i32, sails: bool, door: bool) -> ([i32; 3], Blocks) {
    let look = Look { wall: "minecraft:stone_bricks", roof: "minecraft:spruce_planks", trim: "minecraft:cobblestone" };
    let (size, mut b) = building(side, side, wall_h, found, &look);
    if !door {
        b.retain(|(_, s, _)| !s.contains("_door"));
        for y in found..found + 2 {
            b.push(([side / 2, y, side - 1], look.wall.to_owned(), None));
        }
    }
    if sails {
        let (cx, cy) = (side / 2, found + wall_h - 2);
        let mut extra: Blocks = Vec::new();
        for k in -4..=4i32 {
            if k != 0 {
                extra.push(([cx + k, cy, side], "minecraft:white_wool".into(), None));
                extra.push(([cx, cy + k, side], "minecraft:white_wool".into(), None));
            }
        }
        // The sails stand out of the box: it grows a block south, and the
        // door's side stays the south one, behind them.
        let size = [size[0], size[1].max(cy + 5), size[2] + 1];
        b.extend(extra.into_iter().filter(|(p, _, _)| p[0] >= 0 && p[0] < size[0] && p[1] >= 0 && p[1] < size[1]));
        return (size, b);
    }
    (size, b)
}

/// A well: a ring of cobblestone round water, posts, a roof of slabs.
fn well(side: i32, found: i32) -> ([i32; 3], Blocks) {
    let h = found + 4;
    let mut b: Blocks = Vec::new();
    for z in 0..side {
        for x in 0..side {
            for y in 0..found {
                b.push(([x, y, z], "minecraft:cobblestone".into(), None));
            }
            let rim = x == 0 || z == 0 || x == side - 1 || z == side - 1;
            b.push(([x, found - 1, z], if rim { "minecraft:cobblestone".into() } else { "minecraft:water[level=0]".into() }, None));
            if rim {
                b.push(([x, found, z], "minecraft:cobblestone_wall[east=none,north=none,south=none,up=true,waterlogged=false,west=none]".into(), None));
            }
            let post = (x == 0 || x == side - 1) && (z == 0 || z == side - 1);
            if post {
                for y in found + 1..found + 3 {
                    b.push(([x, y, z], "minecraft:oak_fence[east=false,north=false,south=false,waterlogged=false,west=false]".into(), None));
                }
            }
            b.push(([x, found + 3, z], "minecraft:spruce_slab[type=bottom,waterlogged=false]".into(), None));
        }
    }
    ([side, h, side], b)
}

/// A market stall: posts, a counter of barrels, a canopy of wool.
fn stall(w: i32, d: i32, wool: &str) -> ([i32; 3], Blocks) {
    let found = 1;
    let mut b: Blocks = Vec::new();
    for z in 0..d {
        for x in 0..w {
            b.push(([x, 0, z], "minecraft:spruce_planks".into(), None));
            let post = (x == 0 || x == w - 1) && (z == 0 || z == d - 1);
            if post {
                for y in found..found + 3 {
                    b.push(([x, y, z], "minecraft:spruce_fence[east=false,north=false,south=false,waterlogged=false,west=false]".into(), None));
                }
            } else if z == d - 1 && x > 0 && x < w - 1 {
                b.push(([x, found, z], "minecraft:barrel[facing=up,open=false]".into(), None));
            }
            b.push(([x, found + 3, z], wool.to_owned(), None));
        }
    }
    ([w, found + 4, d], b)
}

/// A small prop of the user's list (1 × 1 to 5 × 5), standing on the
/// ground (no foundation).
fn prop(kind: &str) -> ([i32; 3], Blocks) {
    let mut b: Blocks = Vec::new();
    let fence = "minecraft:oak_fence[east=false,north=false,south=false,waterlogged=false,west=false]";
    let size = match kind {
        "lamppost_2" => {
            b.push(([0, 0, 0], "minecraft:stone_bricks".into(), None));
            for y in 1..4 {
                b.push(([0, y, 0], "minecraft:cobblestone_wall[east=none,north=none,south=none,up=true,waterlogged=false,west=none]".into(), None));
            }
            b.push(([0, 4, 0], "minecraft:lantern[hanging=false,waterlogged=false]".into(), None));
            [1, 5, 1]
        }
        "hay_bales_2" => {
            for (x, z) in [(0, 0), (1, 0), (2, 0)] {
                b.push(([x, 0, z], "minecraft:hay_block[axis=x]".into(), None));
            }
            b.push(([1, 1, 0], "minecraft:hay_block[axis=x]".into(), None));
            [3, 2, 1]
        }
        "lamppost" | "lamppost_1" => {
            for y in 0..3 {
                b.push(([0, y, 0], fence.into(), None));
            }
            b.push(([0, 3, 0], "minecraft:lantern[hanging=false,waterlogged=false]".into(), None));
            [1, 4, 1]
        }
        "bench" | "bench_1" => {
            for x in 0..3 {
                b.push(([x, 0, 0], "minecraft:oak_stairs[facing=north,half=bottom,shape=straight,waterlogged=false]".into(), None));
            }
            [3, 1, 1]
        }
        "hay_bales" | "hay_bales_1" => {
            for (x, z) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                b.push(([x, 0, z], "minecraft:hay_block[axis=y]".into(), None));
            }
            b.push(([0, 1, 0], "minecraft:hay_block[axis=x]".into(), None));
            [2, 2, 2]
        }
        "cart" | "cart_1" => {
            for x in 0..2 {
                for z in 0..3 {
                    b.push(([x, 0, z], "minecraft:spruce_slab[type=top,waterlogged=false]".into(), None));
                }
            }
            b.push(([0, 1, 1], "minecraft:hay_block[axis=y]".into(), None));
            b.push(([1, 1, 0], "minecraft:barrel[facing=up,open=false]".into(), None));
            [2, 2, 3]
        }
        _ => {
            // A pile of crates.
            for (x, z) in [(0, 0), (1, 0), (0, 1)] {
                b.push(([x, 0, z], "minecraft:barrel[facing=up,open=false]".into(), None));
            }
            b.push(([0, 1, 0], "minecraft:barrel[facing=up,open=false]".into(), None));
            [2, 2, 2]
        }
    };
    (size, b)
}

fn write(dir: &Path, rel: &str, (size, blocks): ([i32; 3], Blocks)) -> std::io::Result<()> {
    let refs: Vec<([i32; 3], &str, Option<Compound>)> = blocks.iter().map(|(p, s, c)| (*p, s.as_str(), c.clone())).collect();
    let path = dir.join(rel);
    if let Some(p) = path.parent() {
        std::fs::create_dir_all(p)?;
    }
    std::fs::write(path, template_bytes(size, &refs, &[]))
}

/// The manifest of the test pack: the plan's (§7.2), as a builder would
/// write it.
pub const MANIFEST: &str = r#"{
  "name": "Plains (test boxes)",
  "author": "Massif",
  "description": "Boxes at the sizes of the Plains list, to try villages before the real builds are ready.",
  "sizes": { "small": [7, 11], "medium": [11, 16], "large": [16, 24] },
  "types": {
    "house":      { "share": 0.55 },
    "manor":      { "share": 0.05, "max": 2, "prefer": "high_ground" },
    "church":     { "share": 0.04, "max": 1, "centre": true },
    "forge":      { "share": 0.05, "max": 2, "near": "market" },
    "tavern":     { "share": 0.04, "max": 1, "near": "market" },
    "watchtower": { "share": 0.03, "max": 2, "edge": true },
    "farm":       { "share": 0.12, "edge": true, "field": { "size": [12, 24], "crops": ["wheat", "carrots", "potatoes"] } },
    "mill":       { "max": 1, "edge": true, "files": { "watermill.nbt": { "water": true } } },
    "well":       { "max": 2, "centre": true },
    "market":     { "max": 4, "centre": true }
  },
  "props": { "along_roads": ["lamppost", "bench"], "near": { "farm": ["hay_bales", "cart"], "market": ["cart", "crates"] } },
  "roads": {
    "main": { "width": 3, "blocks": { "minecraft:dirt_path": 4, "minecraft:coarse_dirt": 1 } },
    "side": { "width": 2, "blocks": { "minecraft:dirt_path": 3, "minecraft:grass_block": 1 } }
  },
  "foundation": 3,
  "villagers": 1,
  "walls": { "height": 6, "block": "minecraft:stone_bricks", "towers": 40 }
}
"#;

/// Write the test pack into `dir` (`dir/Plains/…`): its folder.
pub fn write_pack(dir: &Path) -> std::io::Result<std::path::PathBuf> {
    let root = dir.join("Plains");
    std::fs::create_dir_all(&root)?;
    std::fs::write(root.join("village.json"), MANIFEST)?;
    write_boxes(&root)?;
    Ok(root)
}

/// The layout of the example pack: every kind of step of format v1.
pub const EXAMPLE_LAYOUT: &str = r##"{
  "version": 1,
  "steps": [
    { "id": "main_roads", "kind": "road", "role": "main", "name": "Main roads", "need": "required",
      "help": "Draw the roads the town grows along.", "color": "#c8a46e",
      "ideal": { "count": [1, 4], "min_spacing": 40, "length": [40, 600] } },
    { "id": "secondary_roads", "kind": "road", "role": "secondary", "name": "Secondary roads", "need": "default",
      "help": "Lanes off the main roads; Massif routes them if none are drawn.", "color": "#e2d3b0",
      "ideal": { "per_main": [1, 6] } },
    { "id": "walls", "kind": "enclosure", "role": "walls", "name": "Walls", "need": "optional",
      "help": "Close the town with ramparts.", "color": "#8a8f98", "ideal": { "share": [0.5, 1.0] } },
    { "id": "inner_walls", "kind": "enclosure", "role": "secondary_walls", "name": "Inner walls", "need": "optional",
      "help": "A wall round the old town or the castle.", "color": "#b0b4bb" },
    { "id": "rich", "kind": "zone", "name": "Rich district", "need": "optional", "color": "#d4a73a",
      "help": "Manors, a cathedral, gardens.",
      "zone": { "tag": "rich", "density": 0.45, "types": { "manor": 2, "house": 3, "church": 0.4 } },
      "ideal": { "share": [0.05, 0.3] } },
    { "id": "poor", "kind": "zone", "name": "Poor district", "need": "optional", "color": "#8c6e5a",
      "help": "Small houses packed close.", "zone": { "tag": "poor", "density": 0.85, "types": { "house": 1 } } },
    { "id": "harbour", "kind": "zone", "name": "Harbour", "need": "optional", "color": "#4f8fd6",
      "help": "Paint it along the water.", "zone": { "tag": "harbour", "density": 0.7, "types": { "house": 1 } } },
    { "id": "farming", "kind": "zone", "name": "Farmland", "need": "default", "color": "#6aa84f",
      "help": "Farms and mills; Massif keeps them on the edge if none is painted.",
      "zone": { "tag": "farming", "density": 0.3, "types": { "farm": 3, "mill": 0.3 } } },
    { "id": "square", "kind": "point", "role": "square", "name": "Square", "need": "default",
      "help": "Where the market and the well stand.", "color": "#e07b39", "ideal": { "count": [1, 2] } },
    { "id": "gates", "kind": "point", "role": "gate", "name": "Gates", "need": "optional",
      "help": "Where roads go through the walls.", "color": "#5a5f68" }
  ]
}"##;

/// Write the example pack into `dir` (`dir/Hautbourg/…`): the test pack's
/// boxes, a cathedral and manors for the rich district, houses for the
/// harbour, and a layout with every kind of step. Its folder.
pub fn write_example_pack(dir: &Path) -> std::io::Result<std::path::PathBuf> {
    let root = dir.join("Hautbourg");
    std::fs::create_dir_all(&root)?;
    write_boxes(&root)?;
    let f = 3;
    let rich = Look { wall: "minecraft:polished_diorite", roof: "minecraft:blue_terracotta", trim: "minecraft:quartz_pillar[axis=y]" };
    let church = Look { wall: "minecraft:smooth_stone", roof: "minecraft:deepslate_tiles", trim: "minecraft:chiseled_stone_bricks" };
    write(&root, "church/cathedral_rich_1.nbt", building(24, 40, 12, f, &church))?;
    write(&root, "church/cathedral_rich_2.nbt", building(20, 34, 11, f, &church))?;
    write(&root, "house/rich_1.nbt", building(14, 14, 6, f, &rich))?;
    write(&root, "house/rich_2.nbt", building(16, 13, 6, f, &rich))?;
    write(&root, "manor/rich_manor_1.nbt", building(22, 22, 8, f, &rich))?;
    let harbour = Look { wall: "minecraft:spruce_planks", roof: "minecraft:dark_prismarine", trim: "minecraft:stripped_spruce_log[axis=y]" };
    for (k, (w, d)) in [(7, 9), (8, 10), (9, 9), (9, 11)].iter().enumerate() {
        write(&root, &format!("house/harbour_{}.nbt", k + 1), building(*w, *d, 4, f, &harbour))?;
    }
    let mut m: serde_json::Value = serde_json::from_str(MANIFEST).map_err(std::io::Error::other)?;
    m["name"] = "Hautbourg (example)".into();
    m["description"] = "The example pack of layout format v1: main and secondary roads, walls, districts, a harbour, farmland, a square and gates.".into();
    m["layout"] = serde_json::from_str(EXAMPLE_LAYOUT).map_err(std::io::Error::other)?;
    let zones = |z: &str| serde_json::json!({ "zones": [z] });
    m["types"]["church"]["files"] = serde_json::json!({ "cathedral_rich_1.nbt": zones("rich"), "cathedral_rich_2.nbt": zones("rich") });
    m["types"]["church"]["max"] = 2.into();
    m["types"]["manor"]["files"] = serde_json::json!({ "rich_manor_1.nbt": zones("rich") });
    let mut houses = serde_json::json!({ "rich_1.nbt": zones("rich"), "rich_2.nbt": zones("rich") });
    for k in 1..=4 {
        houses[format!("harbour_{k}.nbt")] = zones("harbour");
    }
    m["types"]["house"]["files"] = houses;
    std::fs::write(root.join("village.json"), serde_json::to_string_pretty(&m).map_err(std::io::Error::other)?)?;
    Ok(root)
}

/// The layout of the rallying-point example: a square to place and a main
/// road if one wants, the village grown round the square, its church
/// facing it and its town hall beside the church.
pub const CENTRE_LAYOUT: &str = r##"{
  "version": 1,
  "reach": 80,
  "steps": [
    { "id": "square", "kind": "point", "role": "square", "name": "Rallying point", "need": "required",
      "help": "Where the market square stands: the village grows round it.", "color": "#e07b39", "ideal": { "count": [1, 1] } },
    { "id": "main_road", "kind": "road", "role": "main", "name": "Main road", "need": "optional",
      "help": "The road through, which the lanes join.", "color": "#c8a46e" }
  ],
  "centre": [
    { "type": "church", "faces": "square" },
    { "type": "town_hall", "beside": "church" }
  ]
}"##;

/// Write the rallying-point example pack into `dir` (`dir/Bourg/…`): the
/// test pack's boxes, a town hall, and the layout above. Its folder.
pub fn write_centre_pack(dir: &Path) -> std::io::Result<std::path::PathBuf> {
    let root = dir.join("Bourg");
    std::fs::create_dir_all(&root)?;
    write_boxes(&root)?;
    // Placeholders at the brief's sizes until the community's builds: a
    // church of 15 × 25 to 20 × 30, a town hall of 12 × 12 to 18 × 18.
    for f in ["church/chapel.nbt", "church/church.nbt"] {
        let _ = std::fs::remove_file(root.join(f));
    }
    let church = Look { wall: "minecraft:smooth_stone", roof: "minecraft:deepslate_tiles", trim: "minecraft:chiseled_stone_bricks" };
    write(&root, "church/church_1.nbt", building(18, 26, 10, 3, &church))?;
    let hall = Look { wall: "minecraft:stone_bricks", roof: "minecraft:deepslate_tiles", trim: "minecraft:polished_andesite" };
    write(&root, "town_hall/town_hall_1.nbt", building(16, 14, 10, 3, &hall))?;
    let mut m: serde_json::Value = serde_json::from_str(MANIFEST).map_err(std::io::Error::other)?;
    m["name"] = "Bourg (example)".into();
    m["description"] = "The example pack of a village grown round one rallying point: a church facing the square, a town hall beside it, winding lanes.".into();
    m["layout"] = serde_json::from_str(CENTRE_LAYOUT).map_err(std::io::Error::other)?;
    m["types"]["town_hall"] = serde_json::json!({ "max": 1 });
    std::fs::write(root.join("village.json"), serde_json::to_string_pretty(&m).map_err(std::io::Error::other)?)?;
    Ok(root)
}

/// The test pack's buildings, props and walls into `root`.
/// The test pack's houses, wells and props into `root`: the boxes a pack
/// whose own buildings are elsewhere is filled with.
pub(crate) fn write_houses_and_props(root: &Path) -> std::io::Result<()> {
    write_houses(root)?;
    write(root, "well/well_1.nbt", well(3, 3))?;
    write(root, "well/well_2.nbt", well(5, 3))?;
    for name in ["lamppost_1", "lamppost_2", "bench_1", "hay_bales_1", "hay_bales_2", "cart_1", "crates_1"] {
        write(root, &format!("props/{name}.nbt"), prop(name))?;
    }
    Ok(())
}

/// Houses: eight small, six medium.
fn write_houses(root: &Path) -> std::io::Result<()> {
    let f = 3;
    for (k, (w, d)) in [(7, 7), (8, 7), (9, 8), (9, 9), (10, 8), (10, 10), (11, 9), (11, 11)].iter().enumerate() {
        write(root, &format!("house/small_{}.nbt", k + 1), building(*w, *d, 4, f, &LOOKS[k % 4]))?;
    }
    for (k, (w, d)) in [(12, 12), (13, 11), (14, 12), (14, 14), (16, 13), (16, 16)].iter().enumerate() {
        write(root, &format!("house/medium_{}.nbt", k + 1), building(*w, *d, 5, f, &LOOKS[(k + 1) % 4]))?;
    }
    Ok(())
}

fn write_boxes(root: &Path) -> std::io::Result<()> {
    let root = root.to_owned();
    let f = 3;
    write_houses(&root)?;
    write(&root, "manor/farmhouse_1.nbt", building(18, 16, 5, f, &LOOKS[2]))?;
    write(&root, "manor/manor_1.nbt", building(22, 20, 7, f, &LOOKS[3]))?;
    write(&root, "manor/manor_2.nbt", building(24, 24, 7, f, &LOOKS[1]))?;
    let church = Look { wall: "minecraft:stone_bricks", roof: "minecraft:deepslate_tiles", trim: "minecraft:chiseled_stone_bricks" };
    write(&root, "church/chapel.nbt", building(13, 19, 8, f, &church))?;
    write(&root, "church/church.nbt", building(22, 36, 10, f, &church))?;
    let forge = Look { wall: "minecraft:cobblestone", roof: "minecraft:blackstone", trim: "minecraft:polished_blackstone" };
    write(&root, "forge/blacksmith_1.nbt", building(9, 11, 4, f, &forge))?;
    write(&root, "forge/blacksmith_2.nbt", building(13, 13, 5, f, &forge))?;
    write(&root, "tavern/inn_1.nbt", building(12, 14, 6, f, &LOOKS[0]))?;
    write(&root, "tavern/inn_2.nbt", building(16, 18, 7, f, &LOOKS[2]))?;
    write(&root, "watchtower/tower_1.nbt", tower(5, 12, f, false, true))?;
    write(&root, "watchtower/tower_2.nbt", tower(8, 14, f, false, true))?;
    let barn = Look { wall: "minecraft:red_terracotta", roof: "minecraft:dark_oak_planks", trim: "minecraft:dark_oak_log[axis=y]" };
    for (k, (w, d)) in [(12, 12), (16, 14), (20, 16), (24, 20)].iter().enumerate() {
        write(&root, &format!("farm/barn_{}.nbt", k + 1), building(*w, *d, 5, f, &barn))?;
    }
    write(&root, "mill/windmill.nbt", tower(9, 14, f, true, true))?;
    write(&root, "mill/watermill.nbt", building(11, 9, 5, f, &LOOKS[1]))?;
    write(&root, "well/well_1.nbt", well(3, f))?;
    write(&root, "well/well_2.nbt", well(5, f))?;
    for (k, (w, d, wool)) in [(3, 3, "red"), (4, 3, "yellow"), (5, 4, "blue"), (5, 5, "white")].iter().enumerate() {
        write(&root, &format!("market/stall_{}.nbt", k + 1), stall(*w, *d, &format!("minecraft:{wool}_wool")))?;
    }
    for name in ["lamppost_1", "lamppost_2", "bench_1", "hay_bales_1", "hay_bales_2", "cart_1", "crates_1"] {
        write(&root, &format!("props/{name}.nbt"), prop(name))?;
    }
    write(&root, "walls/tower.nbt", tower(7, 9, 1, false, false))?;
    let gate = Look { wall: "minecraft:stone_bricks", roof: "minecraft:stone_brick_slab[type=bottom,waterlogged=false]", trim: "minecraft:chiseled_stone_bricks" };
    let (size, mut blocks) = building(7, 5, 6, 1, &gate);
    // An opening three wide through it, north to south.
    blocks.retain(|(p, _, _)| !(p[0] >= 2 && p[0] <= 4 && p[1] >= 1 && p[1] <= 4));
    blocks.extend((1..5).flat_map(|y| (2..5).flat_map(move |x| (0..5).map(move |z| ([x, y, z], "minecraft:air".to_owned(), None)))));
    write(&root, "walls/gate.nbt", (size, blocks))?;
    Ok(())
}
