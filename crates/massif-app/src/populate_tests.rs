//! Edit ▸ Populate whole map as a user runs it: the dialog, its preview,
//! the work in the background, the villages placed as structures, and one
//! step to undo that puts the map back as it was.

use super::tests::harness_with;
use super::*;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;

/// Step until no job is running (at most `secs`).
fn settle(h: &mut Harness<'_, MassifApp>, secs: u64) {
    let started = std::time::Instant::now();
    loop {
        h.step();
        if h.state().jobs.is_empty() || started.elapsed().as_secs() > secs {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    h.run_steps(3);
}

/// What the map holds that Populate may change: every ground tile's
/// heights and layer planes, its structures, its ores and its registry.
fn state(app: &MassifApp) -> (Vec<(massif_core::TilePos, u64)>, Vec<u32>, massif_core::ores::OreSettings, massif_core::registry::Registry) {
    use std::hash::{Hash, Hasher};
    let dim = app.doc.dimension();
    let mut tiles: Vec<(massif_core::TilePos, u64)> = dim
        .ground()
        .positions()
        .map(|p| {
            let t = dim.ground().view(p).unwrap();
            let mut h = std::collections::hash_map::DefaultHasher::new();
            for i in 0..massif_core::coords::TILE_AREA {
                (t.top.get(i).to_bits(), t.terrain.get(i), t.cover.get(i), t.objects.get(i), t.understory.get(i)).hash(&mut h);
            }
            (p, h.finish())
        })
        .collect();
    tiles.sort_by_key(|t| (t.0.z, t.0.x));
    (tiles, dim.structures.iter().map(|s| s.id).collect(), app.doc.world.meta.ores.clone(), app.doc.world.registry.clone())
}

#[test]
fn populate_as_a_user_runs_it() {
    let ppp = std::env::var("MASSIF_SNAPSHOT_PPP").ok().and_then(|v| v.parse().ok()).unwrap_or(1.0);
    let dir = std::env::var_os("MASSIF_SNAPSHOT_DIR").map(std::path::PathBuf::from);
    let save = |h: &mut Harness<'_, MassifApp>, name: &str| {
        if let Some(dir) = &dir {
            h.render().unwrap().save(dir.join(format!("populate-{name}-{ppp}x.png"))).unwrap();
        }
    };
    let mut h = harness_with(ThemeChoice::Dark, ppp);
    h.run_steps(5);
    // The game's villages, from a tiny library made by hand (the tests
    // have no game).
    h.state_mut().tools.structure.rt.set_library(std::sync::Arc::new(massif_structures::testing::village()));
    // Ores off, to see Populate lay them again.
    h.state_mut().doc.world.meta.ores.on = false;
    let before = state(h.state());
    save(&mut h, "map-before");
    let ctx = h.ctx.clone();
    h.state_mut().command(&ctx, Command::Populate);
    h.run_steps(3);
    let Some(Dialog::Populate(form)) = &mut h.state_mut().dialog else { panic!("the dialog opens") };
    form.settings.villages.on = true;
    form.settings.villages.density = MAX_VILLAGES;
    h.run_steps(10);
    let Some(Dialog::Populate(form)) = &h.state().dialog else { panic!("the dialog stays") };
    let (preview, sites) = form.found().expect("a preview").clone();
    assert!(preview.columns > 1000 && preview.trees > 0.0 && preview.plants > 0.0, "{preview:?}");
    save(&mut h, "dialog");
    h.get_by_label("Populate").click();
    h.run_steps(2);
    assert!(h.state().dialog.is_none(), "the dialog closes");
    settle(&mut h, 300);
    let after = state(h.state());
    let changed = after.0.iter().zip(&before.0).filter(|(a, b)| a.1 != b.1).count();
    assert!(changed > 0, "tiles changed");
    assert!(after.2.on, "the ores laid");
    assert!(after.3.object_layers.len() > before.3.object_layers.len() || after.3.covers.len() > before.3.covers.len() || changed > 10, "layers painted");
    assert_eq!(after.1.len() - before.1.len(), sites.len(), "a village on each site of the preview");
    eprintln!("populate test: {changed} of {} tiles changed, {} villages, {} layers", after.0.len(), sites.len(), after.3.object_layers.len());
    let label = h.state().doc.history.undo_label().map(str::to_owned);
    assert_eq!(label.as_deref(), Some("Populate"), "one step to undo");
    h.run_steps(5);
    save(&mut h, "map-after");
    h.state_mut().command(&ctx, Command::Undo);
    h.run_steps(3);
    let undone = state(h.state());
    assert!(undone == before, "undo puts the map back exactly");
    h.state_mut().command(&ctx, Command::Redo);
    h.run_steps(3);
    assert!(state(h.state()) == after, "redo lays it again");
}

/// Villages as close as the dialog lets them, for the test map to hold some.
const MAX_VILLAGES: f32 = massif_core::populate::MAX_DENSITY;

/// The resident memory of this process, in MB.
fn rss_mb() -> f64 {
    let out = std::process::Command::new("ps").args(["-o", "rss=", "-p", &std::process::id().to_string()]).output().ok();
    out.and_then(|o| String::from_utf8_lossy(&o.stdout).trim().parse::<f64>().ok()).unwrap_or(0.0) / 1024.0
}

/// Populate on a large map, timed (MASSIF_POPULATE_WORLD, a .massif; or
/// MASSIF_POPULATE_TILES, a generated map that many tiles a side): the
/// whole map seen before and after, and a part of it up close
/// (MASSIF_SNAPSHOT_DIR). With the game installed, its own villages.
#[test]
fn populate_a_large_map() {
    let path = std::env::var_os("MASSIF_POPULATE_WORLD").map(std::path::PathBuf::from);
    let tiles: Option<i32> = std::env::var("MASSIF_POPULATE_TILES").ok().and_then(|v| v.parse().ok());
    if path.is_none() && tiles.is_none() {
        return;
    }
    let dir = std::env::var_os("MASSIF_SNAPSHOT_DIR").map(std::path::PathBuf::from);
    let save = |h: &mut Harness<'_, MassifApp>, name: &str| {
        if let Some(dir) = &dir {
            h.render().unwrap().save(dir.join(format!("populate-large-{name}.png"))).unwrap();
        }
    };
    let mut h = harness_with(ThemeChoice::Dark, 1.0);
    h.run_steps(3);
    let ctx = h.ctx.clone();
    match path {
        Some(path) => {
            h.state_mut().jobs.push(Job::open(&ctx, path));
            settle(&mut h, 600);
            h.state_mut().dialog = None;
        }
        None => {
            use massif_core::generate::{GenParams, Landform, generate};
            let n = tiles.unwrap_or(32);
            let world = generate(&GenParams { tiles_x: n, tiles_z: n, landform: Landform::Islands, ..GenParams::default() });
            let generation = h.state().doc.generation + 1;
            h.state_mut().doc = crate::doc::Document::new(world, None, generation);
            h.state_mut().map_cache.invalidate_all();
        }
    }
    if let Some(j) = massif_assets::find_jars().into_iter().next()
        && let Ok(lib) = massif_structures::Library::open(&j.path, &j.version, &[])
    {
        h.state_mut().tools.structure.rt.set_library(std::sync::Arc::new(lib));
    }
    if let Some(Ok(cat)) = massif_assets::load_newest() {
        h.state_mut().blocks.catalogue = Some(std::sync::Arc::new(cat));
    }
    h.state_mut().command(&ctx, Command::FitMap);
    for _ in 0..40 {
        h.step();
        std::thread::sleep(std::time::Duration::from_millis(25));
    }
    save(&mut h, "before");
    let n_tiles = h.state().doc.dimension().ground().len();
    let rss0 = rss_mb();
    h.state_mut().command(&ctx, Command::Populate);
    h.run_steps(3);
    let has_lib = h.state().tools.structure.rt.library().is_some();
    if let Some(Dialog::Populate(form)) = &mut h.state_mut().dialog {
        form.settings.villages.on = has_lib;
    }
    h.run_steps(3);
    let started = std::time::Instant::now();
    h.get_by_label("Populate").click();
    let mut peak = rss0;
    while h.state().dialog.is_some() || !h.state().jobs.is_empty() {
        h.step();
        peak = peak.max(rss_mb());
        std::thread::sleep(std::time::Duration::from_millis(50));
        assert!(started.elapsed().as_secs() < 1800, "it ends");
    }
    let secs = started.elapsed().as_secs_f64();
    let structures = h.state().doc.dimension().structures.len();
    eprintln!("populate on {n_tiles} tiles: {secs:.1} s, memory {rss0:.0} MB before, {peak:.0} MB at most, {structures} structures; {:?}", h.state().status.as_ref().map(|s| s.text.clone()));
    for _ in 0..60 {
        h.step();
        std::thread::sleep(std::time::Duration::from_millis(25));
    }
    save(&mut h, "after");
    // A part up close.
    {
        let m = h.state_mut().maps.values_mut().next().unwrap();
        m.zoom = 1.0;
    }
    for _ in 0..60 {
        h.step();
        std::thread::sleep(std::time::Duration::from_millis(25));
    }
    save(&mut h, "after-close");
    h.state_mut().command(&ctx, Command::Undo);
    for _ in 0..60 {
        h.step();
        std::thread::sleep(std::time::Duration::from_millis(25));
    }
    save(&mut h, "after-close-undone");
}

/// Populate as a user runs it with the game's blocks read (and a texture
/// pack, MASSIF_TEXTURE_PACK): the trees it grows have their leaves, in
/// the map's objects, in the 3D view and in the Render (MASSIF_SNAPSHOT_DIR,
/// as populate-trees-*).
#[test]
fn populated_trees_have_their_leaves() {
    if massif_assets::find_jars().is_empty() {
        eprintln!("needs Minecraft: skipping");
        return;
    }
    let dir = std::env::var_os("MASSIF_SNAPSHOT_DIR").map(|d| std::path::PathBuf::from(d).join("populate-trees"));
    let mut h = harness_with(ThemeChoice::Dark, 1.0);
    h.set_size(egui::vec2(1600.0, 900.0));
    h.run_steps(5);
    {
        let app = h.state_mut();
        // MASSIF_POPULATE_WORLD: a map of one's own (a .massif) in place of the plains.
        let world = match std::env::var_os("MASSIF_POPULATE_WORLD") {
            Some(path) => massif_format::load(std::path::Path::new(&path)).expect("the map opens"),
            None => massif_core::generate::generate(&massif_core::generate::GenParams { tiles_x: 4, tiles_z: 4, landform: massif_core::generate::Landform::Plains, ..Default::default() }),
        };
        app.doc = crate::doc::Document::new(world, None, 51);
        app.map_cache.invalidate_all();
        app.view3d.invalidate_all();
    }
    super::view3d_structure_shots::load_blocks(&mut h, crate::textures::test_pack());
    let ctx = h.ctx.clone();
    h.state_mut().command(&ctx, Command::Populate);
    h.run_steps(3);
    let Some(Dialog::Populate(form)) = &mut h.state_mut().dialog else { panic!("the dialog opens") };
    form.settings.villages.on = false;
    // MASSIF_PLANTS: the ground plants' amount (2 at most).
    if let Some(d) = std::env::var("MASSIF_PLANTS").ok().and_then(|v| v.parse().ok()) {
        form.settings.plants.density = d;
    }
    h.run_steps(10);
    h.get_by_label("Populate").click();
    h.run_steps(2);
    settle(&mut h, 300);
    // The trees' blocks: logs and leaves, in each species' objects.
    let reg = &h.state().doc.world.registry;
    let (mut logs, mut leaves) = (0usize, 0usize);
    for o in &reg.objects {
        for &b in &o.blocks {
            let s = o.palette.get(b as usize).map_or("", String::as_str);
            logs += s.contains("_log") as usize;
            leaves += s.contains("leaves") as usize;
        }
    }
    eprintln!("populated trees: {} objects, {logs} log blocks, {leaves} leaf blocks; palettes {:?}", reg.objects.len(), reg.objects.iter().take(3).map(|o| o.palette.clone()).collect::<Vec<_>>());
    let bare: Vec<&str> = reg.objects.iter().filter(|o| o.blocks.iter().any(|&b| o.palette.get(b as usize).is_some_and(|s| s.contains("_log"))) && !o.blocks.iter().any(|&b| o.palette.get(b as usize).is_some_and(|s| s.contains("leaves") || s.contains("wart_block") || s.contains("shroomlight")))).map(|o| o.name.as_str()).collect();
    for o in reg.objects.iter().filter(|o| o.name.starts_with("Bush 2") || o.name.starts_with("Bush 4")) {
        let inside = reg.object_layers.iter().filter(|l| l.objects.iter().any(|&(k, _)| reg.objects.get(k as usize).is_some_and(|x| std::ptr::eq(x, o)))).map(|l| l.name.as_str()).collect::<Vec<_>>();
        eprintln!("{}: palette {:?}, size {:?}, source {:?}, in {inside:?}", o.name, o.palette, o.size, o.source);
    }
    eprintln!("objects with logs and no leaves: {bare:?}; layers: {:?}", reg.object_layers.iter().map(|l| l.name.as_str()).collect::<Vec<_>>());
    assert!(logs > 0, "trees grew");
    assert!(leaves > logs, "the trees have their leaves: {leaves} leaves for {logs} logs");
    let Some(dir) = dir else { return };
    std::fs::create_dir_all(&dir).unwrap();
    // Where a tree stands: a column whose objects plane holds one.
    let at = {
        let dim = h.state().doc.dimension();
        dim.ground().positions().find_map(|p| {
            let t = dim.ground().view(p)?;
            (0..massif_core::coords::TILE_AREA).find(|&i| t.objects.get(i) != 0).map(|i| (p.x * 128 + (i % 128) as i32, p.z * 128 + (i / 128) as i32))
        }).expect("a tree")
    };
    if let Some(&id) = h.state().maps.keys().next() {
        h.state_mut().layout.current_mut().root.set_editor(id, crate::layout::EditorKind::View3d);
    }
    h.run_steps(5);
    {
        let app = h.state_mut();
        let areas: Vec<_> = app.slots3d.keys().copied().collect();
        for id in areas {
            app.slot3d(id).mode = crate::map_render::MapMode::TrueColour;
            app.layout.view3d.insert(id, crate::layout::View3dLook { mode: crate::map_render::MapMode::TrueColour, water: true });
        }
        app.view3d.mode = crate::map_render::MapMode::TrueColour;
    }
    h.run_steps(5);
    super::view3d_structure_shots::shot_over(&mut h, &dir, "populate-trees-3d", (at.0 as f64, at.1 as f64), 6.0, 0.7, 0.4, 40.0);
    super::view3d_structure_shots::shot_over(&mut h, &dir, "populate-trees-3d-far", (at.0 as f64, at.1 as f64), 6.0, 0.7, 0.45, 110.0);
    let ground = h.state().doc.dimension().ground().view(massif_core::TilePos::containing(at.0, at.1)).map_or(64.0, |v| v.top.get(massif_core::coords::local_index(at.0, at.1))) as f64;
    h.state_mut().layout.show_side(crate::layout::Side::Render);
    h.state_mut().doc.world.meta.render_traced = true;
    h.run_steps(3);
    for _ in 0..2 {
        h.state_mut().render_side.set_view([at.0 as f64 + 30.0, ground + 22.0, at.1 as f64 + 36.0], [at.0 as f64, ground + 4.0, at.1 as f64]);
        h.run_steps(3);
        let started = std::time::Instant::now();
        while h.state().render_side.building() && started.elapsed().as_secs() < 300 {
            h.step();
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
    }
    let out = dir.join("populate-trees-render.png");
    h.state_mut().render_side.save_still(out.clone(), [1600, 900], 32);
    let started = std::time::Instant::now();
    while h.state().render_side.saving() && started.elapsed().as_secs() < 600 {
        h.step();
    }
    eprintln!("{}: {:?}", out.display(), h.state().render_side.saved());
}
