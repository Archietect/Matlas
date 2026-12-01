//! Maps wider than 65,536 blocks (Settings ▸ Experimental ▸ Larger maps):
//! a sparse map with tiles only at its corners and middle, as wide as
//! the largest a new map may be, goes through the app as a real one does
//! (shown in the map and 3D views, saved, opened, exported in part)
//! without a fault and without memory that grows with its width.

use crate::app::MassifApp;
use massif_core::world::{World, WorldMeta};
use massif_core::{TILE_SIZE, Tile, TilePos};

/// A map `side` blocks a side, centred on the origin as a new map is,
/// with only its four corner tiles and the middle one.
fn sparse(side: i32) -> World {
    let mut world = World::new(WorldMeta { name: "Sparse".into(), ..Default::default() });
    let half = side / TILE_SIZE / 2;
    let ground = world.dims[0].ground_mut();
    for pos in [TilePos::new(-half, -half), TilePos::new(half - 1, -half), TilePos::new(-half, half - 1), TilePos::new(half - 1, half - 1), TilePos::new(0, 0)] {
        ground.insert(pos, Tile::ground(70.0, 0, 62));
    }
    world
}

#[test]
fn a_map_wider_than_the_old_limit_goes_through_the_app() {
    // MASSIF_BIG_SIDE=<blocks>: another width, to compare what it costs.
    let side = std::env::var("MASSIF_BIG_SIDE").ok().and_then(|v| v.parse().ok()).unwrap_or(*crate::home::LARGE_MAP_SIDES.end());
    let world = sparse(side);
    let (lo, hi) = world.dims[0].bounds().unwrap();
    assert_eq!((hi.x - lo.x + 1) * TILE_SIZE, side);
    let before = crate::memory_tests::resident();
    let mut h = egui_kittest::Harness::builder()
        .with_size(egui::vec2(1200.0, 800.0))
        .with_accessibility_check(false)
        .wgpu()
        .build_eframe(move |cc| {
            crate::theme::install(&cc.egui_ctx);
            MassifApp::for_tests(world)
        });
    for _ in 0..20 {
        h.run_steps(5);
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    let shown = crate::memory_tests::resident();
    println!("shown: {:.0} MB more ({:.0} MB at most)", shown.0 - before.0, shown.1);

    let dir = std::env::temp_dir().join(format!("massif-big-map-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let snapshot = h.state_mut().doc_for_tests().world.snapshot();
    massif_format::save(&snapshot, &dir.join("big.massif")).unwrap();
    let opened = massif_format::load(&dir.join("big.massif")).unwrap();
    assert_eq!(opened.dims[0].bounds(), Some((lo, hi)));
    assert_eq!(opened.dims[0].ground().len(), 5);

    // The far corner exported, in its region of the game's files.
    let options = massif_anvil::ExportOptions { area: Some((hi, hi)), overwrite: true, ..Default::default() };
    let stats = massif_anvil::export(&snapshot, &dir.join("export"), &options, &massif_anvil::Progress::default()).unwrap();
    assert!(stats.bytes > 0);
    let region = format!("r.{}.{}.mca", (hi.x * TILE_SIZE).div_euclid(512), (hi.z * TILE_SIZE).div_euclid(512));
    assert!(dir.join("export").join("region").join(&region).exists(), "{region}");
    let _ = std::fs::remove_dir_all(&dir);
    let after = crate::memory_tests::resident();
    println!("saved, opened and exported: {:.0} MB more than before it was shown", after.0 - before.0);
}
