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
        .wgpu()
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
