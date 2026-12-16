//! Massif's Medieval village pack: a village grown round a rallying point,
//! a main road if one wants; its church (one of two) facing the square,
//! its town hall beside it, a chapel in larger villages, stalls round the
//! square. The church, chapel, town hall and stalls are the user's builds
//! (`tools/medieval_pack.py` makes them from their generator scripts into
//! `assets/medieval`); its houses are plain boxes until the procedural
//! ones are in.

use std::path::{Path, PathBuf};

/// The pack's schematics, as `tools/medieval_pack.py` writes them.
const FILES: &[(&str, &[u8])] = &[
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
    super::testpack::write_houses_and_props(&root)?;
    let mut files = serde_json::Map::new();
    for (path, _) in FILES.iter().filter(|(p, _)| p.starts_with("market/")) {
        let name = path.trim_start_matches("market/");
        if let Some((_, [w, d])) = STALLS.iter().find(|(k, _)| name.starts_with(k)) {
            files.insert(name.to_owned(), serde_json::json!({ "door": [w / 2, 0, d - 1] }));
        }
    }
    let manifest = serde_json::json!({
        "name": "Medieval",
        "author": "Massif",
        "description": "A medieval village grown round its square: a church facing it, the town hall beside it, a chapel in larger villages, stalls round the square, houses along winding lanes.",
        "foundation": 3,
        "sizes": { "small": [7, 11], "medium": [11, 16], "large": [16, 24] },
        "types": {
            "house": { "share": 0.9 },
            "well": { "max": 1, "centre": true },
            "church": { "share": 0, "count": 1, "unique": true },
            "town_hall": { "share": 0, "count": 1 },
            "chapel": { "share": 0, "rules": [{ "count": 1, "chance": 0.5, "min_village_size": 40 }] },
            "market": { "share": 0, "max": 4, "files": files }
        },
        "props": { "along_roads": ["lamppost", "bench"], "near": { "market": ["cart", "crates"] } },
        "roads": {
            "main": { "width": 3, "blocks": { "minecraft:dirt_path": 4, "minecraft:coarse_dirt": 1 } },
            "side": { "width": 2, "blocks": { "minecraft:dirt_path": 4, "minecraft:gravel": 1 } }
        },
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
        assert_eq!(th.kind("chapel").unwrap().rules[0].min_village_size, 40);
        let market = th.kind("market").unwrap();
        assert_eq!(market.variants.len(), 22);
        // The stalls stand on the ground, their doors at its level.
        assert!(market.variants.iter().all(|v| v.door[1] == 0), "{:?}", market.variants.iter().map(|v| v.door).collect::<Vec<_>>());
        let layout = th.layout.as_ref().unwrap();
        assert_eq!((layout.reach, layout.centre.len()), (80, 2));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
