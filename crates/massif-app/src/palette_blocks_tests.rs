//! The blocks a terrain graph's colours become, seen as the Render sees
//! them: a MassifScript (MASSIF_PALETTE_SCRIPT, a .mscript) applied to a
//! map with the game's blocks, then path-traced stills from close by
//! (MASSIF_SNAPSHOT_DIR), and the share of each terrain laid, with how
//! many columns differ from their four neighbours (speckle).

use super::*;
use egui::vec2;
use egui_kittest::Harness;
use massif_core::BlockRect;
use massif_core::generate::GenParams;
use std::path::PathBuf;
use std::sync::Arc;

type H = Harness<'static, MassifApp>;

fn harness(world: World) -> H {
    let mut h = Harness::builder()
        .with_size(vec2(1440.0, 900.0))
        .with_pixels_per_point(1.0)
        .with_step_dt(1.0 / 60.0)
        .with_accessibility_check(false)
        .renderer(crate::test_gpu())
        .build_eframe(move |cc| {
            theme::install(&cc.egui_ctx);
            MassifApp::for_tests(world)
        });
    h.run_steps(3);
    h
}

/// The terrains and heights of the square `(x0, z0)`, `side` blocks wide,
/// row by row (`u16::MAX` and 64 where there is no ground).
fn grids(doc: &crate::doc::Document, x0: i32, z0: i32, side: i32) -> (Vec<u16>, Vec<f32>) {
    let ground = doc.dimension().ground();
    let n = side as usize;
    let (mut terrains, mut heights) = (vec![u16::MAX; n * n], vec![64.0f32; n * n]);
    for pos in BlockRect::new(x0, z0, x0 + side, z0 + side).tiles() {
        let Some(tile) = ground.view(pos) else { continue };
        let (ox, oz) = pos.origin();
        for lz in 0..massif_core::TILE_SIZE {
            for lx in 0..massif_core::TILE_SIZE {
                let (x, z) = (ox + lx, oz + lz);
                if x < x0 || z < z0 || x >= x0 + side || z >= z0 + side {
                    continue;
                }
                let i = massif_core::coords::local_index(x, z);
                let k = (z - z0) as usize * n + (x - x0) as usize;
                terrains[k] = tile.terrain.get(i);
                heights[k] = tile.top.get(i);
            }
        }
    }
    (terrains, heights)
}

/// Each terrain's share, and the share of columns whose terrain is none of
/// their four neighbours'.
fn census(doc: &crate::doc::Document, terrains: &[u16], n: usize) -> (Vec<(String, f32)>, f32) {
    let reg = &doc.world.registry;
    let mut counts: std::collections::HashMap<u16, usize> = Default::default();
    let (mut lone, mut total) = (0usize, 0usize);
    for z in 1..n - 1 {
        for x in 1..n - 1 {
            let t = terrains[z * n + x];
            if t == u16::MAX {
                continue;
            }
            *counts.entry(t).or_default() += 1;
            total += 1;
            if [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)].iter().all(|(dx, dz)| terrains[(z as i32 + dz) as usize * n + (x as i32 + dx) as usize] != t) {
                lone += 1;
            }
        }
    }
    let mut shares: Vec<(String, f32)> = counts.into_iter().map(|(id, c)| (reg.terrain(massif_core::TerrainId(id)).name.clone(), c as f32 / total.max(1) as f32)).collect();
    shares.sort_by(|a, b| b.1.total_cmp(&a.1));
    (shares, lone as f32 / total.max(1) as f32)
}

#[test]
fn a_script_applied_and_rendered_close() {
    let Some(script) = std::env::var_os("MASSIF_PALETTE_SCRIPT").map(PathBuf::from) else {
        return;
    };
    let dir = std::env::var_os("MASSIF_SNAPSHOT_DIR").map(PathBuf::from).expect("MASSIF_SNAPSHOT_DIR");
    std::fs::create_dir_all(&dir).unwrap();
    let name = script.file_stem().unwrap().to_string_lossy().into_owned();
    let text = std::fs::read_to_string(&script).unwrap();
    let mut loader = massif_terrain::mscript::FileLoader { dir: script.parent().map(|p| p.to_path_buf()) };
    let made = massif_terrain::mscript::compile_named(&name, &text, &mut loader);
    for e in &made.errors {
        eprintln!("{}:{}: {}{}", e.span.line, e.span.col, if e.warning { "warning: " } else { "error: " }, e.message);
    }
    let graph = made.graph.expect("the script builds");
    let mut h = harness(massif_core::generate::generate(&GenParams { tiles_x: 2, tiles_z: 2, ..GenParams::default() }));
    match massif_assets::load_newest() {
        Some(Ok(cat)) => h.state_mut().blocks.catalogue = Some(Arc::new(cat)),
        _ => eprintln!("Minecraft is not installed here: Massif's terrains"),
    }
    let engine = Arc::new(massif_terrain::engine::Engine::new(Default::default()));
    let env: Arc<dyn massif_terrain::kernel::Env> = Arc::new(massif_terrain::world::MapEnv::new(&h.state().doc.world, 0, 1, "."));
    let started = std::time::Instant::now();
    let mut blocks = crate::blocks::BlockLibrary::default();
    blocks.catalogue = h.state().blocks.catalogue.clone();
    let mut a = crate::terrain::apply::Applying::start(engine.clone(), &graph, &mut h.state_mut().doc, env, 1, false, None).unwrap();
    loop {
        let out = a.step(&mut h.state_mut().doc, &blocks, None);
        if let Some(r) = out {
            r.unwrap();
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
        assert!(started.elapsed().as_secs() < 600, "Apply never finished");
    }
    eprintln!("applied in {:.1} s", started.elapsed().as_secs_f64());
    let space = massif_terrain::world::space_of(&h.state().doc.world, 0, &graph);
    let n = space.size as usize;
    let (terrains, heights) = grids(&h.state().doc, space.x0, space.z0, space.size as i32);
    let (shares, lone) = census(&h.state().doc, &terrains, n);
    eprintln!("lone columns (none of 4 neighbours alike): {:.1} %", lone * 100.0);
    for (t, s) in shares.iter().take(14) {
        eprintln!("  {:5.1} %  {t}", s * 100.0);
    }
    // The Render side, path-traced.
    let (cx, cz) = (space.x0 as f64 + space.size as f64 / 2.0, space.z0 as f64 + space.size as f64 / 2.0);
    let top = |_: &H, x: f64, z: f64| heights[((z - space.z0 as f64).clamp(0.0, n as f64 - 1.0) as usize) * n + (x - space.x0 as f64).clamp(0.0, n as f64 - 1.0) as usize] as f64;
    h.state_mut().layout.show_side(crate::layout::Side::Render);
    h.run_steps(3);
    let views: Vec<(&str, [f64; 3], [f64; 3])> = {
        let mut v = Vec::new();
        // From the plain, toward the cliffs of one flank, then another.
        for (k, (ang, dist, height)) in [(0.3f64, 900.0, 40.0), (2.2, 820.0, 70.0), (4.0, 760.0, 25.0)].into_iter().enumerate() {
            let (ex, ez) = (cx + ang.cos() * dist, cz + ang.sin() * dist);
            let (tx, tz) = (cx + ang.cos() * 420.0, cz + ang.sin() * 420.0);
            let eye = [ex, top(&h, ex, ez) + height, ez];
            let target = [tx, top(&h, tx, tz) + 10.0, tz];
            v.push((["a", "b", "c"][k], eye, target));
        }
        v
    };
    for (tag, eye, target) in views {
        h.state_mut().render_side.set_view(eye, target);
        let started = std::time::Instant::now();
        while h.state().render_side.building() && started.elapsed().as_secs() < 300 {
            h.step();
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        let out = dir.join(format!("{name}-{tag}.png"));
        let _ = std::fs::remove_file(&out);
        h.state_mut().render_side.save_still(out.clone(), [1600, 900], 48);
        let started = std::time::Instant::now();
        while h.state().render_side.saving() && started.elapsed().as_secs() < 300 {
            h.step();
        }
        eprintln!("{}: {:?}", out.display(), h.state().render_side.saved());
    }
}

/// A Workshop package's whole graph (MASSIF_PACKAGE_GRAPH, a
/// `.terrain.json`) on a map of 4096 blocks: applied, its heights told
/// along a line through the middle, the Generator Viewer's 3D image and a
/// path-traced still from above at a low sun, with haze (MASSIF_SNAPSHOT_DIR),
/// as the package's pictures.
#[test]
fn a_package_graph_viewed_and_rendered() {
    let Some(file) = std::env::var_os("MASSIF_PACKAGE_GRAPH").map(PathBuf::from) else {
        return;
    };
    let dir = std::env::var_os("MASSIF_SNAPSHOT_DIR").map(PathBuf::from).expect("MASSIF_SNAPSHOT_DIR");
    std::fs::create_dir_all(&dir).unwrap();
    let name = file.file_name().unwrap().to_string_lossy().trim_end_matches(".terrain.json").to_owned();
    let value: serde_json::Value = serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
    let graph: massif_terrain::model::Graph = serde_json::from_value(value.clone()).expect("a graph");
    let mut world = massif_core::generate::generate(&GenParams { tiles_x: 32, tiles_z: 32, ..GenParams::default() });
    world.meta.terrain_graph = Some(value);
    let mut h = harness(world);
    match massif_assets::load_newest() {
        Some(Ok(cat)) => h.state_mut().blocks.catalogue = Some(Arc::new(cat)),
        _ => eprintln!("Minecraft is not installed here: Massif's terrains"),
    }
    let engine = Arc::new(massif_terrain::engine::Engine::new(Default::default()));
    let env: Arc<dyn massif_terrain::kernel::Env> = Arc::new(massif_terrain::world::MapEnv::new(&h.state().doc.world, 0, 1, "."));
    let started = std::time::Instant::now();
    let mut blocks = crate::blocks::BlockLibrary::default();
    blocks.catalogue = h.state().blocks.catalogue.clone();
    let mut a = crate::terrain::apply::Applying::start(engine, &graph, &mut h.state_mut().doc, env, 1, false, None).unwrap();
    loop {
        if let Some(r) = a.step(&mut h.state_mut().doc, &blocks, None) {
            r.unwrap();
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
        assert!(started.elapsed().as_secs() < 900, "Apply never finished");
    }
    eprintln!("applied in {:.1} s", started.elapsed().as_secs_f64());
    let space = massif_terrain::world::space_of(&h.state().doc.world, 0, &graph);
    let n = space.size as usize;
    let (terrains, heights) = grids(&h.state().doc, space.x0, space.z0, space.size as i32);
    let row = n / 2;
    eprintln!("heights west to east through the middle: {}", (0..32).map(|k| format!("{:.0}", heights[row * n + k * n / 32])).collect::<Vec<_>>().join(" "));
    let (shares, _) = census(&h.state().doc, &terrains, n);
    for (t, s) in shares.iter().take(10) {
        eprintln!("  {:5.1} %  {t}", s * 100.0);
    }
    // The Generator Viewer, in 3D.
    h.state_mut().layout.show_generator();
    h.run_steps(3);
    {
        let p = h.state_mut().terrain_panel.as_mut().expect("the Terrain panel");
        p.look.resolution = 2048;
        p.viewed = None;
    }
    let started = std::time::Instant::now();
    loop {
        h.step();
        std::thread::sleep(std::time::Duration::from_millis(10));
        let p = h.state().terrain_panel.as_ref().unwrap();
        if p.viewer3d.as_ref().is_some_and(|v| v.sharp) && p.previews_idle() && started.elapsed().as_secs_f32() > 1.0 {
            break;
        }
        assert!(started.elapsed().as_secs() < 600, "the viewer's relief did not come");
    }
    h.run_steps(10);
    for (tag, yaw, pitch, distance) in [("viewer", 0.6f32, 0.62f32, 1.15f32), ("viewer-top", 0.3, 1.2, 1.05), ("viewer-side", 1.571, 0.04, 1.0)] {
        let p = h.state_mut().terrain_panel.as_mut().unwrap();
        p.view3d.camera = crate::terrain_view::OrbitCamera { yaw, pitch, distance, target: [0.0, 0.0, 0.0] };
        let (w, hgt, rgba) = p.view3d.render_image([1600, 1000]).expect("an image");
        image::save_buffer(dir.join(format!("{name}-{tag}.png")), &rgba, w, hgt, image::ColorType::Rgba8).unwrap();
    }
    // The Render side: from high above the rim, the sun low in the
    // west-north-west, haze in the valleys.
    let (cx, cz) = (space.x0 as f64 + space.size as f64 / 2.0, space.z0 as f64 + space.size as f64 / 2.0);
    let top = |x: f64, z: f64| heights[((z - space.z0 as f64).clamp(0.0, n as f64 - 1.0) as usize) * n + (x - space.x0 as f64).clamp(0.0, n as f64 - 1.0) as usize] as f64;
    let valley = heights.iter().copied().fold(f32::MAX, f32::min);
    h.state_mut().layout.show_side(crate::layout::Side::Render);
    h.run_steps(3);
    // MASSIF_PACKAGE_LOOK=day: a clear day, the sun high in the south-west,
    // for packages pictured in daylight.
    let day = std::env::var("MASSIF_PACKAGE_LOOK").is_ok_and(|v| v == "day");
    h.state_mut().render_side.set_look(
        |l| {
            if day {
                l.sun_azimuth = 220f32.to_radians();
                l.sun_elevation = 38f32.to_radians();
                l.haze = 0.25;
                l.fog = 3.912 / 40000.0;
                l.fog_height = valley + 200.0;
                l.fog_falloff = 80.0;
                l.real_water = true;
                l.water_clarity = 0.5;
                l.exposure = 1.0;
                return;
            }
            l.sun_azimuth = 292f32.to_radians();
            l.sun_elevation = 9f32.to_radians();
            l.haze = 3.0;
            l.fog = 3.912 / 2400.0;
            l.fog_height = valley + 90.0;
            l.fog_falloff = 30.0;
            l.fog_g = 0.7;
            l.shafts = true;
            l.real_water = true;
            l.water_clarity = 0.6;
            l.exposure = 2.2;
        },
        if day { 13.0 } else { 19.0 },
        40.0,
    );
    for (tag, eye, target) in [
        ("render", [cx - 1700.0, top(cx, cz) + 1900.0, cz + 2300.0], [cx, top(cx, cz), cz - 150.0]),
        ("render-low", [cx + 1500.0, top(cx, cz) + 700.0, cz + 1300.0], [cx - 100.0, top(cx, cz) + 20.0, cz]),
    ] {
        h.state_mut().render_side.set_view(eye, target);
        let started = std::time::Instant::now();
        while h.state().render_side.building() && started.elapsed().as_secs() < 600 {
            h.step();
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        let out = dir.join(format!("{name}-{tag}.png"));
        let _ = std::fs::remove_file(&out);
        h.state_mut().render_side.save_still(out.clone(), [1600, 1000], 64);
        let started = std::time::Instant::now();
        while h.state().render_side.saving() && started.elapsed().as_secs() < 900 {
            h.step();
        }
        eprintln!("{}: {:?}", out.display(), h.state().render_side.saved());
    }
}
