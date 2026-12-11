//! Real biomes and vegetation, by hand: real places made as File › New
//! World from a Real Place makes them, without and with the land cover,
//! then populated, drawn on the 2D map and in the 3D view to
//! MASSIF_SNAPSHOT_DIR. Goes online: run with MASSIF_REAL_BIOMES=1.

use super::*;
use egui_kittest::Harness;

fn ppp() -> f32 {
    std::env::var("MASSIF_SNAPSHOT_PPP").ok().and_then(|v| v.parse().ok()).unwrap_or(1.0)
}

fn wait_jobs(h: &mut Harness<'_, MassifApp>) {
    let started = std::time::Instant::now();
    loop {
        h.step();
        if h.state().jobs.is_empty() {
            break;
        }
        assert!(started.elapsed().as_secs() < 600, "a job never ended");
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    h.run_steps(5);
}

fn settle_3d(h: &mut Harness<'_, MassifApp>) {
    let mut frames = 0;
    while frames < 5 || h.state().view3d.pending() > 0 {
        h.step();
        frames += 1;
        assert!(frames < 6000, "the 3D view never finished");
    }
    h.run_steps(20);
}

fn activate(h: &mut Harness<'_, MassifApp>, name: &str) {
    let index = h.state().layout.workspaces.iter().position(|w| w.name == name).unwrap_or_else(|| panic!("workspace {name}"));
    h.state_mut().layout.activate(index);
    h.run_steps(8);
}

#[test]
fn real_biomes_drawn() {
    let (Some(_), Some(dir)) = (std::env::var_os("MASSIF_REAL_BIOMES"), std::env::var_os("MASSIF_SNAPSHOT_DIR").map(PathBuf::from)) else { return };
    let _ = std::fs::create_dir_all(&dir);
    let store = std::sync::Arc::new(crate::tiles::TileStore::new(crate::tiles::cache_dir(), true));
    let places = [
        ("hawaii", "Hilo and Mauna Kea", massif_core::real::Area { lat: 19.80, lon: -155.32, blocks_per_metre: 0.0625, width: 3072, depth: 3072 }),
        ("desert", "Liwa oasis", massif_core::real::Area { lat: 23.13, lon: 53.77, blocks_per_metre: 0.125, width: 2048, depth: 2048 }),
    ];
    let only = std::env::var("MASSIF_REAL_ONLY").ok();
    for (key, name, area) in places.into_iter().filter(|p| only.as_deref().is_none_or(|o| o == p.0)) {
        for stage in ["plain", "biomes", "populated"] {
            let mut h = Harness::builder().with_size(egui::vec2(1500.0, 950.0)).with_pixels_per_point(ppp()).with_accessibility_check(false).renderer(crate::test_gpu()).build_eframe(|cc| {
                theme::install(&cc.egui_ctx);
                let mut app = MassifApp::for_tests(massif_core::World::new(Default::default()));
                app.settings.theme = ThemeChoice::Dark;
                app.settings.reduce_motion = Follow::On;
                app
            });
            h.run_steps(5);
            let job = crate::real_terrain::RealJob {
                name: name.to_owned(),
                area,
                vertical: massif_core::real::Vertical { datum: 0.0, sea_level: 62, exaggeration: 1.0, low: -64, high: 320, fit: true },
                source: crate::real_terrain::Source::Online,
                target: crate::real_terrain::Target::NewWorld,
                resize: None,
                repaint: true,
                palette: Default::default(),
                coast: massif_core::real::SMOOTH_COAST,
                biomes: stage != "plain",
            };
            let ctx = h.ctx.clone();
            let rules = h.state().tools.auto.clone();
            let started = std::time::Instant::now();
            h.state_mut().jobs.push(jobs::Job::real(&ctx, store.clone(), job, None, 0, rules, 0));
            wait_jobs(&mut h);
            eprintln!("{key} {stage}: made in {:.1} s", started.elapsed().as_secs_f32());
            if stage == "populated" {
                let ctx = h.ctx.clone();
                let app = h.state_mut();
                let snapshot = app.doc.world.snapshot();
                let settings = massif_core::populate::Settings { ores: massif_core::populate::Family::new(false), ..Default::default() };
                let started = std::time::Instant::now();
                let job = jobs::Job::populate(&ctx, snapshot, app.doc.dim, settings, app.tools.auto.clone(), None, Vec::new(), None, app.doc.revision).on(app.doc.generation);
                app.jobs.push(job);
                wait_jobs(&mut h);
                eprintln!("{key} populated in {:.1} s; layers {:?}", started.elapsed().as_secs_f32(), h.state().doc.world.registry.object_layers.iter().map(|l| l.name.clone()).collect::<Vec<_>>());
            }
            let reg = &h.state().doc.world.registry;
            let dim = h.state().doc.dimension();
            let mut biomes: std::collections::HashMap<String, usize> = Default::default();
            for p in dim.ground().positions() {
                let t = dim.ground().view(p).unwrap();
                for i in (0..massif_core::coords::TILE_AREA).step_by(16) {
                    *biomes.entry(reg.biomes.get(t.biome.get(i) as usize).map_or("?".into(), |b| b.id.clone())).or_default() += 1;
                }
            }
            let mut biomes: Vec<_> = biomes.into_iter().collect();
            biomes.sort_by_key(|b| std::cmp::Reverse(b.1));
            eprintln!("{key} {stage}: biomes {:?}", &biomes[..biomes.len().min(10)]);
            h.run_steps(10);
            h.render().unwrap().save(dir.join(format!("real-{key}-{stage}-map.png"))).unwrap();
            if stage != "populated" {
                for m in h.state_mut().maps.values_mut() {
                    m.mode = crate::map_render::MapMode::Biome;
                }
                h.run_steps(10);
                h.render().unwrap().save(dir.join(format!("real-{key}-{stage}-biomes.png"))).unwrap();
            }
            activate(&mut h, "3D");
            settle_3d(&mut h);
            h.render().unwrap().save(dir.join(format!("real-{key}-{stage}-3d.png"))).unwrap();
        }
    }
}
