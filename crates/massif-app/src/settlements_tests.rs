//! The Village, Building and Selection tools (1.6, a preview), as a user
//! drives them: a village drawn with its districts, buildings placed and
//! walls laid, a selection moved, turned, spread, copied, pasted and
//! deleted, each as one step to undo; the Building Designer, the Asset
//! Library's Villages tab and the 3D view's volumes. With
//! MASSIF_SNAPSHOT_DIR, each is rendered (MASSIF_SNAPSHOT_PPP=2 for a
//! Retina screen).

use super::tests::harness_with;
use super::*;
use egui::{Modifiers, PointerButton, Pos2};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use massif_core::generate::{GenParams, Landform, generate};
use massif_core::settlements::Item;

fn ppp() -> f32 {
    std::env::var("MASSIF_SNAPSHOT_PPP").ok().and_then(|v| v.parse().ok()).unwrap_or(1.0)
}

fn save(h: &mut Harness<'_, MassifApp>, name: &str) {
    if let Some(dir) = std::env::var_os("MASSIF_SNAPSHOT_DIR").map(|d| PathBuf::from(d).join("villages-ui")) {
        std::fs::create_dir_all(&dir).unwrap();
        let ppp = h.ctx.pixels_per_point();
        h.render().unwrap().save(dir.join(format!("{name}-{ppp}x.png"))).unwrap();
    }
}

/// The whole app on a map of gentle hills, `tool` in hand, the map at
/// `(200, 200)`.
fn app(tool: Tool) -> Harness<'static, MassifApp> {
    let mut h = harness_with(ThemeChoice::Dark, ppp());
    h.run_steps(3);
    {
        let app = h.state_mut();
        let world = generate(&GenParams { tiles_x: 8, tiles_z: 8, landform: Landform::Hills, ..GenParams::default() });
        app.doc = crate::doc::Document::new(world, None, 51);
        app.map_cache.invalidate_all();
        app.view3d.invalidate_all();
        app.tools = crate::tools::ToolState::default();
        app.tools.select(tool);
        // The Village and Building tools' gestures, under the hood: the
        // Tools panel no longer shows them, but they still make the
        // villages, districts and buildings these tests start from.
        if matches!(tool, Tool::VillagePlan | Tool::BuildingPlace) {
            app.tools.tool = tool;
        }
    }
    h.run_steps(5);
    zoom(&mut h, 3.0, [200.0, 200.0]);
    h
}

/// The map at `zoom`, centred on `centre`.
fn zoom(h: &mut Harness<'_, MassifApp>, zoom: f32, centre: [f64; 2]) {
    for _ in 0..2 {
        let m = h.state_mut().maps.values_mut().next().unwrap();
        m.zoom = zoom;
        m.center = centre;
        h.run_steps(2);
    }
}

fn screen_of(h: &Harness<'_, MassifApp>, x: f64, z: f64) -> Pos2 {
    h.state().maps.values().next().expect("a map").screen_of(x, z)
}

fn press(h: &mut Harness<'_, MassifApp>, p: Pos2, pressed: bool, modifiers: Modifiers) {
    h.event(egui::Event::PointerButton { pos: p, button: PointerButton::Primary, pressed, modifiers });
    h.step();
}

/// A drag on the map from `(x0, z0)` to `(x1, z1)`.
fn drag(h: &mut Harness<'_, MassifApp>, from: (f64, f64), to: (f64, f64)) {
    let a = screen_of(h, from.0, from.1);
    h.event(egui::Event::PointerMoved(a));
    h.step();
    press(h, a, true, Modifiers::NONE);
    for k in 1..=6 {
        let t = k as f64 / 6.0;
        h.event(egui::Event::PointerMoved(screen_of(h, from.0 + (to.0 - from.0) * t, from.1 + (to.1 - from.1) * t)));
        h.step();
    }
    let b = screen_of(h, to.0, to.1);
    press(h, b, false, Modifiers::NONE);
    h.run_steps(2);
}

fn click(h: &mut Harness<'_, MassifApp>, x: f64, z: f64) {
    let p = screen_of(h, x, z);
    h.event(egui::Event::PointerMoved(p));
    h.step();
    super::tests::click_on(h, p, PointerButton::Primary);
    h.run_steps(2);
}

fn key(h: &mut Harness<'_, MassifApp>, k: egui::Key) {
    h.event(egui::Event::Key { key: k, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE });
    h.step();
    h.event(egui::Event::Key { key: k, physical_key: None, pressed: false, repeat: false, modifiers: Modifiers::NONE });
    h.run_steps(2);
}

fn settlements(h: &Harness<'_, MassifApp>) -> massif_core::settlements::Settlements {
    (*h.state().doc.dimension().settlements).clone()
}

/// A village of `(150, 150)`–`(250, 250)` with a district in its north
/// west quarter, drawn with the Village tool.
fn village(h: &mut Harness<'_, MassifApp>) {
    h.state_mut().tools.tool = Tool::VillagePlan;
    h.step();
    drag(h, (150.0, 150.0), (250.0, 250.0));
    h.state_mut().tools.settle.draws = crate::settlements_ui::Draws::District;
    drag(h, (155.0, 155.0), (198.0, 198.0));
}

#[test]
fn a_village_its_district_and_its_buildings_make_a_tree() {
    let mut h = app(Tool::VillagePlan);
    let steps = h.state().doc.history.undo_count();
    village(&mut h);
    let s = settlements(&h);
    assert_eq!(s.villages.len(), 1, "one village drawn");
    assert_eq!(s.villages[0].districts.len(), 1, "one district in it");
    assert_eq!(h.state().doc.history.undo_count(), steps + 2, "a step each");
    // Buildings: one in the district, one elsewhere in the village, one
    // outside it.
    h.state_mut().tools.tool = Tool::BuildingPlace;
    h.step();
    click(&mut h, 175.0, 175.0);
    click(&mut h, 225.0, 225.0);
    click(&mut h, 300.0, 200.0);
    let s = settlements(&h);
    assert_eq!(s.buildings.len(), 3);
    let (v, d) = (s.villages[0].id, s.villages[0].districts[0].id);
    assert_eq!((s.buildings[0].village, s.buildings[0].district), (Some(v), Some(d)), "in the district");
    assert_eq!((s.buildings[1].village, s.buildings[1].district), (Some(v), None), "in the village");
    assert_eq!(s.buildings[2].village, None, "on its own");
    // Their blocks are structures the building owns.
    let owned = h.state().doc.dimension().structures.iter().filter(|st| matches!(st.owner, Some(Item::Building(_)))).count();
    assert_eq!(owned, 3);
    // Filled: more buildings, none overlapping.
    let vid = v;
    {
        let app = h.state_mut();
        crate::settlements_ui::fill_village(&mut app.doc, &mut app.tools, vid);
    }
    let s = settlements(&h);
    assert!(s.buildings.len() > 10, "filled ({})", s.buildings.len());
    for (i, a) in s.buildings.iter().enumerate() {
        for b in &s.buildings[i + 1..] {
            assert!(!a.footprint().overlaps(&b.footprint()), "{} and {} overlap", a.id, b.id);
        }
    }
    h.state_mut().tools.tool = Tool::VillagePlan;
    h.state_mut().tools.settle.selected = vec![Item::Village(vid)];
    zoom(&mut h, 5.0, [200.0, 200.0]);
    save(&mut h, "village-tool");
}

#[test]
fn the_building_tool_previews_turns_and_lays_walls() {
    let mut h = app(Tool::BuildingPlace);
    h.state_mut().tools.settle.across = 3;
    let p = screen_of(&h, 200.0, 200.0);
    h.event(egui::Event::PointerMoved(p));
    h.run_steps(3);
    save(&mut h, "building-tool-preview");
    key(&mut h, egui::Key::R);
    assert_eq!(h.state().tools.settle.turns, 1, "R turns the building in hand");
    click(&mut h, 200.0, 200.0);
    let s = settlements(&h);
    assert_eq!(s.buildings.len(), 1);
    let f = s.buildings[0].footprint();
    assert_eq!((f.max[0] - f.min[0] + 1, f.max[1] - f.min[1] + 1), (5, 13), "turned: 3 cells deep now, sharing their walls");
    // A building on another is refused.
    click(&mut h, 201.0, 201.0);
    assert_eq!(settlements(&h).buildings.len(), 1, "no overlap");
    // Random types from a list.
    {
        let st = &mut h.state_mut().tools.settle;
        st.random = true;
        st.styles = vec!["Tower".into(), "Market stall".into()];
        st.turns = 0;
    }
    for k in 0..4 {
        click(&mut h, 240.0 + 20.0 * k as f64, 160.0);
    }
    let s = settlements(&h);
    assert!(s.buildings[1..].iter().all(|b| matches!(b.source.label(), "Tower" | "Market stall")), "types of the list");
    // A wall: three points and Enter.
    h.state_mut().tools.settle.places = crate::settlements_ui::Places::Wall;
    for (x, z) in [(150.0, 240.0), (190.0, 240.0), (190.0, 270.0)] {
        click(&mut h, x, z);
    }
    key(&mut h, egui::Key::Enter);
    let s = settlements(&h);
    assert_eq!(s.walls.len(), 1, "a wall laid");
    assert!(s.walls[0].columns().len() >= 70, "along its line ({})", s.walls[0].columns().len());
    let p = screen_of(&h, 170.0, 200.0);
    h.event(egui::Event::PointerMoved(p));
    h.state_mut().tools.settle.places = crate::settlements_ui::Places::Building;
    h.run_steps(3);
    save(&mut h, "building-tool");
}

#[test]
fn a_selection_moves_turns_spreads_copies_and_deletes_as_steps() {
    let mut h = app(Tool::BuildingPlace);
    for (x, z) in [(180.0, 190.0), (210.0, 190.0), (195.0, 215.0)] {
        click(&mut h, x, z);
    }
    h.state_mut().tools.select(Tool::Selection);
    h.state_mut().tools.settle.selected.clear();
    h.step();
    // A box round all three.
    drag(&mut h, (160.0, 170.0), (235.0, 235.0));
    assert_eq!(h.state().tools.settle.selected.len(), 3, "the box picks the three");
    save(&mut h, "selection-box");
    let steps = h.state().doc.history.undo_count();
    let before = settlements(&h);
    // Dragged by one of them: all three move together, one step.
    let c = before.buildings[0].footprint().centre();
    drag(&mut h, (c[0], c[1]), (c[0] + 20.0, c[1] + 10.0));
    let after = settlements(&h);
    assert_eq!(h.state().doc.history.undo_count(), steps + 1, "one step for the move");
    for (a, b) in before.buildings.iter().zip(&after.buildings) {
        assert_eq!((b.origin[0] - a.origin[0], b.origin[2] - a.origin[2]), (20, 10), "moved together");
    }
    // R turns the group a quarter.
    key(&mut h, egui::Key::R);
    assert_eq!(h.state().doc.history.undo_count(), steps + 2);
    assert!(settlements(&h).buildings.iter().all(|b| b.turns == 1));
    // Spread from a corner of the box: further apart.
    let f = crate::settlements_ui::selection_bounds(&settlements(&h), &h.state().tools.settle.selected).unwrap();
    let mid = f.centre();
    let spread = |s: &massif_core::settlements::Settlements| s.buildings.iter().map(|b| (b.footprint().centre()[0] - mid[0]).abs()).sum::<f64>();
    let was = spread(&settlements(&h));
    // The corner as the box is drawn: 4 points out from the footprints.
    let corner = screen_of(&h, (f.max[0] + 1) as f64, (f.max[1] + 1) as f64) + egui::vec2(4.0, 4.0);
    let far = screen_of(&h, (f.max[0] + 1) as f64 + 30.0, (f.max[1] + 1) as f64 + 30.0);
    h.event(egui::Event::PointerMoved(corner));
    h.step();
    press(&mut h, corner, true, Modifiers::NONE);
    for k in 1..=5 {
        h.event(egui::Event::PointerMoved(corner + (far - corner) * (k as f32 / 5.0)));
        h.step();
    }
    save(&mut h, "selection-spread");
    press(&mut h, far, false, Modifiers::NONE);
    h.run_steps(2);
    assert!(spread(&settlements(&h)) > was * 1.3, "spread out: {} → {}", was, spread(&settlements(&h)));
    // Copy and paste: three more, selected.
    h.event(egui::Event::Copy);
    h.step();
    let p = screen_of(&h, 300.0, 300.0);
    h.event(egui::Event::PointerMoved(p));
    h.step();
    h.event(egui::Event::Paste(String::new()));
    h.run_steps(2);
    assert_eq!(settlements(&h).buildings.len(), 6, "pasted");
    // Delete takes the pasted ones; Undo brings them back.
    key(&mut h, egui::Key::Delete);
    assert_eq!(settlements(&h).buildings.len(), 3, "deleted");
    h.state_mut().doc.undo();
    assert_eq!(settlements(&h).buildings.len(), 6, "undone");
    // One selected: its settings in Tool Settings.
    let id = settlements(&h).buildings[0].id;
    h.state_mut().tools.settle.selected = vec![Item::Building(id)];
    let c = settlements(&h).buildings[0].footprint().centre();
    zoom(&mut h, 6.0, c);
    save(&mut h, "selection-one");
}

#[test]
fn the_building_designer_edits_one_building() {
    let mut h = app(Tool::BuildingPlace);
    click(&mut h, 200.0, 200.0);
    let s = settlements(&h);
    let id = s.buildings[0].id;
    h.state_mut().tools.select(Tool::Selection);
    h.state_mut().tools.settle.selected = vec![Item::Building(id)];
    h.state_mut().tools.settle.open_designer = Some(id);
    h.run_steps(4);
    assert!(matches!(h.state().dialog, Some(Dialog::BuildingDesigner(_))), "the Designer opened");
    // A floor more over the first room, then applied.
    let mut d = crate::settlements_ui::Designer::new(s.buildings[0].clone());
    d.building.cells.push(massif_core::settlements::Cell { at: [0, 1, 0], kind: massif_core::settlements::CellKind::Room });
    d.building.cells.push(massif_core::settlements::Cell { at: [1, 0, 1], kind: massif_core::settlements::CellKind::Garden });
    h.state_mut().dialog = Some(Dialog::BuildingDesigner(Box::new(d.clone())));
    h.run_steps(4);
    save(&mut h, "building-designer");
    let steps = h.state().doc.history.undo_count();
    let app = h.state_mut();
    crate::settlements_ui::apply_designer(&mut app.doc, &d);
    let s = settlements(&h);
    assert_eq!(s.buildings[0].cells.len(), 4);
    assert_eq!(h.state().doc.history.undo_count(), steps + 1);
    let st = h.state().doc.dimension().structures.iter().find(|st| st.owner == Some(Item::Building(id))).unwrap();
    assert!(st.max[1] - st.min[1] >= 10, "two floors high");
}

#[test]
fn the_asset_library_lists_village_and_architecture_packs() {
    let mut h = app(Tool::VillagePlan);
    h.state_mut().tools.open_library = Some(crate::asset_library::Tab::Villages);
    h.run_steps(5);
    assert_eq!(h.state().tools.library_tab, crate::asset_library::Tab::Villages);
    let assets = crate::settlements_ui::assets();
    assert!(assets.iter().any(|(t, _, e)| *t == "Architecture Packs" && e.iter().any(|e| e.name == "Massif Preview")));
    save(&mut h, "asset-library-villages");
}

#[test]
fn apply_keeps_the_land_of_placed_buildings() {
    let mut h = app(Tool::BuildingPlace);
    click(&mut h, 200.0, 200.0);
    let doc = &h.state().doc;
    let w = crate::terrain::apply::kept(doc, 0).expect("buildings keep their land");
    let f = doc.dimension().settlements.buildings[0].footprint();
    assert!(w.get(f.min[0], f.min[1]) > 0.99, "its footprint whole");
    assert!(w.get(f.max[0] + 3, f.min[1]) > 0.0, "a fade round it");
    assert_eq!(w.get(f.max[0] + 40, f.min[1]), 0.0, "the land away from it is Apply's");
}

#[test]
fn the_3d_view_shows_the_buildings_volumes() {
    let mut h = app(Tool::BuildingPlace);
    h.state_mut().tools.settle.floors = 2;
    for (x, z) in [(190.0, 190.0), (215.0, 195.0), (200.0, 215.0)] {
        click(&mut h, x, z);
    }
    {
        let app = h.state_mut();
        let id = *app.maps.keys().next().expect("a map area");
        app.layout.current_mut().root.set_editor(id, crate::layout::EditorKind::View3d);
        let doc = &app.doc;
        app.view3d.go_to(doc, 202.0, 202.0, false);
        app.view3d.camera.distance = 70.0;
        app.view3d.camera.pitch = 0.6;
    }
    for _ in 0..120 {
        h.step();
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    save(&mut h, "view3d-buildings");
}

/// Step until no job is running and no village is being built (at most
/// `secs`).
fn settle_jobs(h: &mut Harness<'_, MassifApp>, secs: u64) {
    let started = std::time::Instant::now();
    loop {
        h.step();
        let busy = !h.state().jobs.is_empty() || h.state().tools.village.rt.is_busy();
        if !busy || started.elapsed().as_secs() > secs {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    h.run_steps(3);
}

/// The structure village `vid` built, if any.
fn built_of(h: &Harness<'_, MassifApp>, vid: u32) -> Vec<std::sync::Arc<massif_core::structures::Structure>> {
    h.state().doc.dimension().structures.iter().filter(|st| st.owner == Some(Item::Village(vid))).cloned().collect()
}

/// The share of a structure's columns inside `outline`.
fn share_inside(st: &massif_core::structures::Structure, outline: &[[i32; 2]]) -> f64 {
    let (mut n, mut inside) = (0usize, 0usize);
    for (x, z) in st.tops().into_keys() {
        n += 1;
        if massif_core::settlements::inside(outline, x as f64 + 0.5, z as f64 + 0.5) {
            inside += 1;
        }
    }
    inside as f64 / n.max(1) as f64
}

/// The Village tool builds a village from its pack inside its outline (a
/// rectangle, then an L drawn freehand): roads, buildings and props as a
/// structure the village owns, the land levelled; built again it replaces
/// it, undone it goes, deleted with the village it gives the land back.
/// With the game installed, the game's Plains village is built too and
/// rendered on the map and in the 3D view (MASSIF_SNAPSHOT_DIR).
#[test]
fn a_village_is_built_from_its_pack_inside_its_outline() {
    let dir = std::env::temp_dir().join(format!("massif-village-build-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    massif_structures::village::testpack::write_pack(&dir).unwrap();
    let mut h = app(Tool::VillagePlan);
    h.state_mut().tools.settle.village_pack = format!("folder:{}", dir.display());
    drag(&mut h, (120.0, 120.0), (280.0, 280.0));
    let s = settlements(&h);
    assert_eq!(s.villages.len(), 1);
    let vid = s.villages[0].id;
    let outline = s.villages[0].outline.clone();
    let heights = |h: &Harness<'_, MassifApp>| -> Vec<i32> { (120..280).step_by(7).flat_map(|z| (120..280).step_by(7).map(move |x| (x, z))).map(|(x, z)| massif_core::ops::height_at(h.state().doc.dimension(), 0, x, z, massif_core::ops::Surface::Top).map_or(-999, |y| (y * 16.0).round() as i32)).collect() };
    let land = heights(&h);
    let steps = h.state().doc.history.undo_count();
    // Built from the Village tool's panel.
    h.get_by_label(&crate::theme::with_icon(crate::theme::Icon::House, "Build the village")).click();
    h.run_steps(2);
    settle_jobs(&mut h, 120);
    let built = built_of(&h, vid);
    assert_eq!(built.len(), 1, "one structure the village owns: {:?}", h.state().tools.village.rt.notes());
    let first = built[0].clone();
    assert!(first.pieces.len() >= 5, "buildings ({})", first.pieces.len());
    let share = share_inside(&first, &outline);
    assert!(share > 0.995, "inside the outline ({share:.4})");
    assert!(settlements(&h).villages[0].built, "marked built");
    // Its buildings are the map's, one by one: out of the village's
    // structure, each a structure of its own, selected with a click.
    let s = settlements(&h);
    let houses: Vec<massif_core::settlements::Building> = s.buildings.iter().filter(|b| b.village == Some(vid) && b.model.is_some()).cloned().collect();
    assert!(houses.len() >= 5, "buildings of the village ({})", houses.len());
    assert!(first.pieces.iter().all(|p| p.template.starts_with("prop:") || p.template.is_empty()), "no building left in the village's structure");
    for b in &houses {
        assert!(h.state().doc.dimension().structures.iter().any(|st| st.owner == Some(Item::Building(b.id)) && st.block_count() > 20), "{} built", b.name);
    }
    let one = houses[0].clone();
    let c = one.footprint().centre();
    assert_eq!(s.hit(c[0] + 0.5, c[1] + 0.5), Some(Item::Building(one.id)), "a click selects it");
    {
        let app = h.state_mut();
        let mut s = (*app.doc.dimension().settlements).clone();
        s.translate(&[Item::Building(one.id)], 3, 0);
        s.rotate(&[one.id], 1);
        crate::settlements_ui::commit(&mut app.doc, "move", s);
    }
    h.run_steps(2);
    let moved = h.state().doc.dimension().structures.iter().find(|st| st.owner == Some(Item::Building(one.id))).cloned().unwrap();
    let was = one.model_structure(0, "").unwrap();
    assert_eq!(moved.block_count(), was.block_count(), "the same blocks, moved and turned");
    assert_eq!((moved.max[0] - moved.min[0], moved.max[2] - moved.min[2]), (was.max[2] - was.min[2], was.max[0] - was.min[0]), "turned a quarter");
    h.state_mut().doc.undo();
    h.run_steps(2);
    assert!(h.state().doc.dimension().settlements.protects(200, 200, 0), "Apply keeps a built village");
    assert_eq!(h.state().doc.history.undo_count(), steps + 1, "one step");
    // Built again (another draw): one structure still, in place of the first.
    {
        let app = h.state_mut();
        let mut s = (*app.doc.dimension().settlements).clone();
        s.village_mut(vid).unwrap().seed = 77;
        crate::settlements_ui::commit(&mut app.doc, "seed", s);
        let said = crate::settlements_ui::build_village(&app.doc, &mut app.tools, vid);
        assert!(said.is_some_and(|m| m.contains("Building")));
    }
    settle_jobs(&mut h, 120);
    let again = built_of(&h, vid);
    assert_eq!(again.len(), 1, "replaced, not added");
    assert_ne!(again[0].block_count(), 0);
    assert_ne!(again[0].id, first.id);
    // Undone: the first again.
    h.state_mut().doc.undo();
    h.run_steps(2);
    assert_eq!(built_of(&h, vid)[0].id, first.id, "undone");
    // Deleted with its village: no structure left, the land as it was.
    {
        let app = h.state_mut();
        app.tools.settle.selected = vec![Item::Village(vid)];
        crate::settlements_ui::delete(&mut app.doc, &mut app.tools);
    }
    h.run_steps(2);
    assert!(built_of(&h, vid).is_empty(), "gone with its village");
    assert!(settlements(&h).buildings.iter().all(|b| b.model.is_none()), "its buildings with it");
    assert_eq!(heights(&h), land, "the land given back");
    // An L drawn freehand: nothing built outside it.
    let l = vec![[400, 120], [600, 120], [600, 220], [500, 220], [500, 320], [400, 320]];
    let vid = {
        let app = h.state_mut();
        let mut s = (*app.doc.dimension().settlements).clone();
        let id = s.take_id();
        s.villages.push(massif_core::settlements::Village { id, name: "Ell".into(), outline: l.clone(), districts: Vec::new(), pack: Some(format!("folder:{}", dir.display())), seed: 5, locked: false, built: false, streets: Vec::new(), walls: None, marks: Vec::new() });
        crate::settlements_ui::commit(&mut app.doc, "L", s);
        crate::settlements_ui::build_village(&app.doc, &mut app.tools, id);
        id
    };
    settle_jobs(&mut h, 120);
    let ell = built_of(&h, vid);
    assert_eq!(ell.len(), 1, "the L built: {:?}", h.state().tools.village.rt.notes());
    let share = share_inside(&ell[0], &l);
    assert!(share > 0.995, "inside the L ({share:.4})");
    let _ = std::fs::remove_dir_all(&dir);
    // The game's Plains village, rendered on the map and in 3D.
    if std::env::var_os("MASSIF_SNAPSHOT_DIR").is_none() || massif_assets::find_jars().is_empty() {
        return;
    }
    let mut h = app(Tool::VillagePlan);
    h.state_mut().tools.settle.village_pack = "Plains".into();
    drag(&mut h, (120.0, 120.0), (280.0, 280.0));
    let vid = settlements(&h).villages[0].id;
    h.get_by_label(&crate::theme::with_icon(crate::theme::Icon::House, "Build the village")).click();
    h.run_steps(2);
    settle_jobs(&mut h, 300);
    let plains = built_of(&h, vid);
    assert_eq!(plains.len(), 1, "the game's Plains village: {:?}", h.state().tools.village.rt.notes());
    let share = share_inside(&plains[0], &settlements(&h).villages[0].outline);
    let houses = settlements(&h).buildings.iter().filter(|b| b.model.is_some()).count();
    let streets = settlements(&h).villages[0].streets.len();
    eprintln!("Plains: {houses} buildings, {} other pieces, {} blocks left to the village, {:.4} inside, {streets} street cells", plains[0].pieces.len(), plains[0].block_count(), share);
    assert!(streets > 50, "the streets' middle lines kept for the map");
    let mut tops: std::collections::BTreeMap<String, usize> = Default::default();
    for (_, (_, k)) in plains[0].tops() {
        *tops.entry(plains[0].palette[k as usize].split('[').next().unwrap().to_owned()).or_default() += 1;
    }
    let mut tops: Vec<(String, usize)> = tops.into_iter().collect();
    tops.sort_by_key(|t| std::cmp::Reverse(t.1));
    eprintln!("the village's tops: {:?}", &tops[..tops.len().min(10)]);
    zoom(&mut h, 4.0, [200.0, 200.0]);
    h.state_mut().tools.settle.selected = vec![Item::Village(vid)];
    h.run_steps(4);
    save(&mut h, "village-built-panel");
    h.state_mut().tools.settle.selected.clear();
    h.run_steps(4);
    save(&mut h, "village-built-map");
    {
        let app = h.state_mut();
        let id = *app.maps.keys().next().expect("a map area");
        app.layout.current_mut().root.set_editor(id, crate::layout::EditorKind::View3d);
    }
    h.run_steps(5);
    {
        // Every 3D view framed on the village (the map's area is a view of
        // its own).
        let app = h.state_mut();
        let doc = &app.doc;
        for v in std::iter::once(&mut app.view3d).chain(app.extra3d.iter_mut()) {
            v.go_to(doc, 200.0, 200.0, false);
            v.camera.distance = 90.0;
            v.camera.pitch = 0.5;
        }
    }
    for _ in 0..200 {
        h.step();
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    save(&mut h, "village-built-3d");
}

/// A district of a pack of its own is built with its village, in the same
/// step, as a structure of its own, and taken away when it no longer has
/// one; walls run round what the village built; a building moved by hand
/// stays where it is when its village is built again, and nothing is
/// built on it. With the game installed, a Plains village with a Desert
/// district in a wooden fence is rendered (MASSIF_SNAPSHOT_DIR).
#[test]
fn a_village_builds_its_districts_and_walls_and_keeps_what_was_moved() {
    let dir = std::env::temp_dir().join(format!("massif-village-districts-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    massif_structures::village::testpack::write_pack(&dir).unwrap();
    let pack = format!("folder:{}", dir.display());
    let mut h = app(Tool::VillagePlan);
    h.state_mut().tools.settle.village_pack = pack.clone();
    drag(&mut h, (120.0, 120.0), (280.0, 280.0));
    let vid = settlements(&h).villages[0].id;
    let west = vec![[120, 120], [200, 120], [200, 280], [120, 280]];
    let east = vec![[200, 120], [280, 120], [280, 280], [200, 280]];
    let district = |h: &mut Harness<'_, MassifApp>, pack: Option<String>, walls: Option<&str>| {
        let app = h.state_mut();
        let mut s = (*app.doc.dimension().settlements).clone();
        let v = s.village_mut(vid).unwrap();
        v.walls = walls.map(str::to_owned);
        if let Some(d) = v.districts.first_mut() {
            d.pack = pack;
        } else {
            let mut d = massif_core::settlements::District::new(9000, "East".into(), east.clone());
            (d.pack, d.density) = (pack, Some(0.9));
            v.districts.push(d);
        }
        crate::settlements_ui::commit(&mut app.doc, "district", s);
    };
    district(&mut h, Some(pack.clone()), Some("wooden-fence"));
    let did = settlements(&h).villages[0].districts[0].id;
    let owned = |h: &Harness<'_, MassifApp>, item: Item| -> Vec<massif_core::structures::Structure> { h.state().doc.dimension().structures.iter().filter(|st| st.owner == Some(item)).map(|st| (**st).clone()).collect() };
    let steps = h.state().doc.history.undo_count();
    {
        let app = h.state_mut();
        crate::settlements_ui::build_village(&app.doc, &mut app.tools, vid);
    }
    settle_jobs(&mut h, 120);
    assert_eq!(h.state().doc.history.undo_count(), steps + 1, "one step: {:?}", h.state().tools.village.rt.notes());
    let main = owned(&h, Item::Village(vid));
    let part = owned(&h, Item::District(did));
    assert_eq!((main.len(), part.len()), (1, 1), "the village and its district, apart");
    let (in_west, in_east) = (share_inside(&main[0], &west), share_inside(&part[0], &east));
    eprintln!("village {in_west:.4} in the west, district {in_east:.4} in the east");
    assert!(in_west > 0.97 && in_east > 0.995, "each in its own part");
    let fences = |st: &massif_core::structures::Structure| -> usize { st.sections.iter().map(|sec| sec.blocks.iter().filter(|b| st.palette[b.1 as usize].starts_with("minecraft:oak_fence")).count()).sum() };
    let walled = fences(&main[0]);
    let s = settlements(&h);
    assert!(s.buildings.iter().any(|b| b.district == Some(did) && b.model.is_some()), "the district's buildings are its own");
    assert!(!s.villages[0].districts[0].streets.is_empty() || part[0].pieces.is_empty(), "its streets kept for the map");
    // A building moved by hand is kept where it is, built again.
    let one = s.buildings.iter().find(|b| b.village == Some(vid) && b.model.is_some() && b.district != Some(did)).cloned().unwrap();
    {
        let app = h.state_mut();
        let mut s = (*app.doc.dimension().settlements).clone();
        s.translate(&[Item::Building(one.id)], 2, 0);
        crate::settlements_ui::commit(&mut app.doc, "move", s);
    }
    let moved = settlements(&h).building(one.id).cloned().unwrap();
    assert!(moved.moved, "marked moved");
    {
        let app = h.state_mut();
        let mut s = (*app.doc.dimension().settlements).clone();
        s.village_mut(vid).unwrap().seed = 41;
        crate::settlements_ui::commit(&mut app.doc, "seed", s);
        crate::settlements_ui::build_village(&app.doc, &mut app.tools, vid);
    }
    settle_jobs(&mut h, 120);
    let s = settlements(&h);
    let kept = s.building(one.id).expect("kept");
    assert_eq!(kept.origin, moved.origin, "where it was moved");
    let f = kept.footprint();
    assert!(s.buildings.iter().filter(|b| b.id != one.id && b.village == Some(vid)).all(|b| !b.footprint().overlaps(&f)), "nothing built on it");
    // The district without a pack of its own: what it built goes.
    district(&mut h, None, None);
    {
        let app = h.state_mut();
        crate::settlements_ui::build_village(&app.doc, &mut app.tools, vid);
    }
    settle_jobs(&mut h, 120);
    assert!(owned(&h, Item::District(did)).is_empty(), "the district's own part taken away");
    let bare = fences(&owned(&h, Item::Village(vid))[0]);
    eprintln!("fence blocks: {walled} with walls, {bare} without");
    assert!(walled > bare + 60, "a wooden fence ran round the village, none now");
    let _ = std::fs::remove_dir_all(&dir);
    // The game's Plains village with a Desert district, in a wooden fence.
    if std::env::var_os("MASSIF_SNAPSHOT_DIR").is_none() || massif_assets::find_jars().is_empty() {
        return;
    }
    let mut h = app(Tool::VillagePlan);
    h.state_mut().tools.settle.village_pack = "Plains".into();
    drag(&mut h, (120.0, 120.0), (280.0, 280.0));
    let vid = settlements(&h).villages[0].id;
    {
        let app = h.state_mut();
        let mut s = (*app.doc.dimension().settlements).clone();
        let id = s.take_id();
        let v = s.village_mut(vid).unwrap();
        v.walls = Some("wooden-fence".into());
        let mut d = massif_core::settlements::District::new(id, "Desert quarter".into(), vec![[205, 125], [278, 125], [278, 210], [205, 210]]);
        d.pack = Some("Desert".into());
        v.districts.push(d);
        crate::settlements_ui::commit(&mut app.doc, "district", s);
        crate::settlements_ui::build_village(&app.doc, &mut app.tools, vid);
    }
    settle_jobs(&mut h, 300);
    let s = settlements(&h);
    let did = s.villages[0].districts[0].id;
    eprintln!("Plains with a Desert quarter: {} buildings, {} in the quarter; {:?}", s.buildings.iter().filter(|b| b.model.is_some()).count(), s.buildings.iter().filter(|b| b.district == Some(did)).count(), h.state().tools.village.rt.notes());
    assert_eq!(owned(&h, Item::District(did)).len(), 1, "the quarter built");
    zoom(&mut h, 4.0, [200.0, 200.0]);
    h.state_mut().tools.settle.selected = vec![Item::District(did)];
    h.run_steps(4);
    save(&mut h, "village-district-panel");
    h.state_mut().tools.settle.selected.clear();
    h.run_steps(4);
    save(&mut h, "village-district-map");
    {
        let app = h.state_mut();
        let id = *app.maps.keys().next().expect("a map area");
        app.layout.current_mut().root.set_editor(id, crate::layout::EditorKind::View3d);
    }
    h.run_steps(5);
    {
        let app = h.state_mut();
        let doc = &app.doc;
        for v in std::iter::once(&mut app.view3d).chain(app.extra3d.iter_mut()) {
            v.go_to(doc, 210.0, 190.0, false);
            v.camera.distance = 110.0;
            v.camera.pitch = 0.55;
        }
    }
    for _ in 0..200 {
        h.step();
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    save(&mut h, "village-district-3d");
}

/// A village of the example pack, which declares the steps of its layout:
/// the Village tool's panel lists them as a checklist (red while the main
/// roads, required, are not drawn; Build waits), the marks drawn for them
/// show on the map in the steps' colours, and the Structure tool lists the
/// pack on top. Rendered with MASSIF_SNAPSHOT_DIR.
#[test]
fn a_pack_with_layout_steps_lists_them_as_a_checklist() {
    use massif_core::settlements::{Mark, Shape};
    use massif_structures::village::layout::{Note, State, buildable, check, check_on};
    let dir = std::env::temp_dir().join(format!("massif-village-steps-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let root = massif_structures::village::testpack::write_example_pack(&dir).unwrap();
    let pack = format!("folder:{}", root.display());
    let mut h = app(Tool::Structure);
    // Tall enough for the whole checklist in Tool Settings.
    h.set_size(egui::vec2(1920.0, 1080.0));
    h.run_steps(2);
    // The pack picked in the Structures tool's list: nothing drawn yet.
    h.state_mut().tools.village.packs = vec![root.clone()];
    h.state_mut().tools.settle.village_pack = pack.clone();
    h.state_mut().tools.settle.laying = true;
    zoom(&mut h, 2.6, [220.0, 205.0]);
    h.run_steps(3);
    let layout = crate::settlements_ui::layout_in(&h.state().tools, &pack).expect("the pack's layout read");
    let checks = check(&layout, &[], &[]);
    assert_eq!(checks[0].state, State::Missing, "main roads required");
    assert!(settlements(&h).villages.is_empty(), "no village before a step is drawn");
    assert!(!buildable(&checks));
    save(&mut h, "village-steps-empty");
    // Main roads (two of them too close), lanes, a rich district, a
    // harbour, walls and a square.
    let line = |step: &str, ps: &[[i32; 2]]| Mark { step: step.into(), shape: Shape::Line(ps.to_vec()) };
    // A zone painted with a brush 22 blocks across along a stroke, in cells
    // of four blocks.
    let cells = |stroke: &[[f64; 2]]| -> Vec<[i32; 2]> {
        let mut out = std::collections::BTreeSet::new();
        for w in stroke.windows(2) {
            for k in 0..=20 {
                let t = k as f64 / 20.0;
                let c = [w[0][0] + (w[1][0] - w[0][0]) * t, w[0][1] + (w[1][1] - w[0][1]) * t];
                for x in ((c[0] - 11.0) / 4.0).floor() as i32..=((c[0] + 11.0) / 4.0) as i32 {
                    for z in ((c[1] - 11.0) / 4.0).floor() as i32..=((c[1] + 11.0) / 4.0) as i32 {
                        if ((x as f64 * 4.0 + 2.0 - c[0]).powi(2) + (z as f64 * 4.0 + 2.0 - c[1]).powi(2)).sqrt() <= 11.0 {
                            out.insert([x, z]);
                        }
                    }
                }
            }
        }
        out.into_iter().collect()
    };
    let marks = vec![
        line("main_roads", &[[118, 200], [170, 196], [220, 205], [322, 198]]),
        line("main_roads", &[[220, 118], [214, 160], [220, 205], [230, 292]]),
        line("main_roads", &[[150, 222], [205, 226]]),
        line("secondary_roads", &[[170, 196], [168, 140], [200, 128]]),
        line("secondary_roads", &[[270, 201], [276, 250], [300, 270]]),
        line("secondary_roads", &[[230, 250], [180, 262]]),
        Mark { step: "rich".into(), shape: Shape::Cells { size: 4, cells: cells(&[[238.0, 140.0], [262.0, 146.0], [258.0, 168.0], [236.0, 172.0], [246.0, 156.0]]) } },
        Mark { step: "harbour".into(), shape: Shape::Cells { size: 4, cells: cells(&[[124.0, 286.0], [150.0, 262.0], [176.0, 276.0], [200.0, 286.0]]) } },
        line("walls", &[[116, 116], [326, 116], [326, 296], [116, 296]]),
        Mark { step: "square".into(), shape: Shape::Point([220, 205]) },
    ];
    {
        let app = h.state_mut();
        let mut s = (*app.doc.dimension().settlements).clone();
        let id = s.take_id();
        s.villages.push(massif_core::settlements::Village { id, name: "Village 1".into(), outline: vec![[110, 110], [331, 110], [331, 301], [110, 301]], districts: Vec::new(), pack: Some(pack.clone()), seed: 1, locked: false, built: false, streets: Vec::new(), walls: None, marks });
        crate::settlements_ui::commit(&mut app.doc, "layout", s);
        app.tools.settle.selected = vec![Item::Village(id)];
        app.tools.settle.step = Some("rich".into());
    }
    h.run_steps(3);
    let v = settlements(&h).villages[0].clone();
    let dim = h.state().doc.dimension();
    let checks = check_on(&layout, &v.marks, &v.outline, &|x, z| massif_core::ops::water_at(dim, x, z).is_some());
    let states: Vec<(&str, State)> = layout.steps.iter().zip(&checks).map(|(s, c)| (s.id.as_str(), c.state)).collect();
    eprintln!("{states:?}");
    assert!(buildable(&checks));
    assert_eq!(checks[0].state, State::Off, "two main roads too close: {:?}", checks[0].notes);
    assert!(checks[0].notes.iter().any(|n| matches!(n, Note::OverWater { .. })), "the road across the lake said: {:?}", checks[0].notes);
    for k in [1, 2, 4, 6, 8] {
        assert!(matches!(checks[k].state, State::Done | State::Off), "{} drawn: {:?}", layout.steps[k].id, checks[k]);
    }
    assert_eq!((checks[3].state, checks[9].state), (State::Optional, State::Optional), "inner walls and gates not added");
    save(&mut h, "village-steps-drawn");
    // The Structure tool picked anew: the pack on top, the game's
    // structures below.
    h.state_mut().tools.select(Tool::Structure);
    assert!(!h.state().tools.settle.laying);
    h.run_steps(4);
    save(&mut h, "structures-village-packs");
    let _ = std::fs::remove_dir_all(&dir);
}

/// The steps of a pack's layout drawn with the Structures tool, the pack
/// picked and no outline drawn first: a main road clicked point by point
/// and ended with Enter (it starts the village), a lane that joins it, a
/// district painted and rubbed out, walls clicked round and closed on
/// their first point, a square placed, each a step to undo; the village
/// spreads over what is drawn.
#[test]
fn the_steps_of_a_layout_are_drawn_on_the_map() {
    use massif_core::settlements::Shape;
    let dir = std::env::temp_dir().join(format!("massif-village-tools-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let root = massif_structures::village::testpack::write_example_pack(&dir).unwrap();
    let pack = format!("folder:{}", root.display());
    let mut h = app(Tool::Structure);
    h.set_size(egui::vec2(1920.0, 1080.0));
    h.run_steps(2);
    h.state_mut().tools.village.packs = vec![root.clone()];
    // The pack picked in the Structures tool's list.
    h.run_steps(3);
    new_village_of(&mut h, "Hautbourg (example)");
    h.run_steps(3);
    assert!(crate::settlements_ui::laying(&h.state().tools), "the pack picked lays a village out");
    zoom(&mut h, 2.6, [220.0, 205.0]);
    h.run_steps(3);
    let marks = |h: &Harness<'_, MassifApp>, step: &str| settlements(h).villages.first().map(|v| v.marks.iter().filter(|m| m.step == step).cloned().collect::<Vec<_>>()).unwrap_or_default();
    // A main road: three points, Enter.
    h.state_mut().tools.settle.step = Some("main_roads".into());
    for p in [(120.0, 200.0), (220.0, 206.0), (322.0, 198.0)] {
        click(&mut h, p.0, p.1);
    }
    assert_eq!(h.state().tools.settle.line.len(), 3);
    key(&mut h, egui::Key::Enter);
    let roads = marks(&h, "main_roads");
    assert_eq!(roads.len(), 1, "a main road drawn");
    assert_eq!(settlements(&h).villages.len(), 1, "the first step drawn starts the village");
    let v = settlements(&h).villages[0].clone();
    assert_eq!(v.pack.as_deref(), Some(pack.as_str()));
    let b = massif_core::settlements::bounds(&v.outline).expect("an outline fitted round the road");
    assert!(b.min[0] <= 120 - 16 && b.max[0] >= 322 + 16, "{b:?}");
    let Shape::Line(road) = &roads[0].shape else { panic!("a line") };
    assert_eq!(road.len(), 3);
    // A lane started three blocks off the road's middle point joins it;
    // a click on its last point ends it.
    h.state_mut().tools.settle.step = Some("secondary_roads".into());
    click(&mut h, 222.0, 209.0);
    click(&mut h, 230.0, 280.0);
    click(&mut h, 230.0, 280.0);
    let lanes = marks(&h, "secondary_roads");
    assert_eq!(lanes.len(), 1, "a lane drawn");
    let Shape::Line(lane) = &lanes[0].shape else { panic!("a line") };
    assert_eq!(lane[0], road[1], "the lane joins the main road");
    // A rich district painted with two strokes, a part rubbed out with
    // Shift.
    h.state_mut().tools.settle.step = Some("rich".into());
    h.state_mut().tools.settle.zone_radius = 10.0;
    drag(&mut h, (240.0, 140.0), (262.0, 150.0));
    drag(&mut h, (250.0, 160.0), (240.0, 170.0));
    let cells = |h: &Harness<'_, MassifApp>| match marks(h, "rich").first().map(|m| m.shape.clone()) {
        Some(Shape::Cells { cells, .. }) => cells.len(),
        _ => 0,
    };
    let painted = cells(&h);
    assert!(painted > 40, "the district painted: {painted} cells");
    assert_eq!(marks(&h, "rich").len(), 1, "one mark for the district");
    // A harbour being painted: the stroke under way shows before it is let
    // go.
    h.state_mut().tools.settle.step = Some("harbour".into());
    h.run_steps(2);
    let from = screen_of(&h, 130.0, 280.0);
    h.event(egui::Event::PointerMoved(from));
    h.step();
    press(&mut h, from, true, Modifiers::NONE);
    for k in 1..=5 {
        h.event(egui::Event::PointerMoved(screen_of(&h, 130.0 + k as f64 * 12.0, 280.0 - k as f64 * 4.0)));
        h.step();
    }
    h.run_steps(2);
    save(&mut h, "structures-laying");
    let to = screen_of(&h, 190.0, 260.0);
    press(&mut h, to, false, Modifiers::NONE);
    h.run_steps(2);
    assert!(!marks(&h, "harbour").is_empty(), "the harbour painted");
    h.state_mut().tools.settle.step = Some("rich".into());
    let a = screen_of(&h, 262.0, 150.0);
    h.event(egui::Event::PointerMoved(a));
    h.event(egui::Event::ModifiersChanged(Modifiers::SHIFT));
    h.step();
    press(&mut h, a, true, Modifiers::SHIFT);
    press(&mut h, a, false, Modifiers::SHIFT);
    h.event(egui::Event::ModifiersChanged(Modifiers::NONE));
    h.run_steps(2);
    assert!(cells(&h) < painted, "rubbed out: {} of {painted}", cells(&h));
    // Walls: four corners, then a click on the first closes them.
    h.state_mut().tools.settle.step = Some("walls".into());
    for p in [(116.0, 116.0), (326.0, 116.0), (326.0, 296.0), (116.0, 296.0), (116.0, 116.0)] {
        click(&mut h, p.0, p.1);
    }
    let walls = marks(&h, "walls");
    assert_eq!(walls.len(), 1, "walls drawn");
    let Shape::Line(wall) = &walls[0].shape else { panic!("a line") };
    assert_eq!(wall.len(), 4, "closed on its first point: {wall:?}");
    // A square on the main road's middle.
    h.state_mut().tools.settle.step = Some("square".into());
    click(&mut h, 221.0, 207.0);
    assert_eq!(marks(&h, "square").first().map(|m| m.shape.clone()), Some(Shape::Point(road[1])));
    h.state_mut().tools.settle.step = Some("secondary_roads".into());
    let p = screen_of(&h, 230.0, 250.0);
    h.event(egui::Event::PointerMoved(p));
    h.run_steps(3);
    save(&mut h, "village-tools-drawn");
    // Each a step of its own: undone, the square goes first.
    h.state_mut().doc.undo();
    h.run_steps(2);
    assert!(marks(&h, "square").is_empty());
    assert_eq!(marks(&h, "walls").len(), 1);
    // Built, then the Selection tool: a click takes one house, a
    // double-click the whole village.
    let vid = settlements(&h).villages[0].id;
    h.get_by_label_contains("Build the village").scroll_to_me();
    h.run_steps(3);
    h.get_by_label_contains("Build the village").click();
    h.run_steps(2);
    settle_jobs(&mut h, 120);
    let houses: Vec<_> = settlements(&h).buildings.iter().filter(|b| b.village == Some(vid)).cloned().collect();
    assert!(!houses.is_empty(), "the village built: {:?}, {} structures, {:?}", h.state().tools.village.rt.notes(), h.state().doc.dimension().structures.len(), settlements(&h).villages[0].built);
    // Built from what was drawn: houses along the lane as well as the main
    // road, the harbour's own houses (their roofs of dark prismarine) in
    // the harbour.
    let line_of = |m: &[massif_core::settlements::Mark]| match m.first().map(|m| &m.shape) {
        Some(Shape::Line(ps)) => massif_structures::village::plan::blocks(ps),
        _ => Vec::new(),
    };
    let (main_line, lane_line) = (line_of(&marks(&h, "main_roads")), line_of(&marks(&h, "secondary_roads")));
    let gap = |c: [f64; 2], l: &[[i32; 2]]| l.iter().map(|p| (p[0] as f64 - c[0]).abs().max((p[1] as f64 - c[1]).abs())).fold(f64::MAX, f64::min);
    let on_lane = houses.iter().filter(|b| {
        let c = b.footprint().centre();
        gap(c, &lane_line) <= 16.0 && gap(c, &main_line) > 16.0
    }).count();
    let in_cells = |c: [f64; 2], step: &str| marks(&h, step).iter().any(|m| matches!(&m.shape, Shape::Cells { size, cells } if cells.iter().any(|q| (c[0] - (q[0] * size + size / 2) as f64).abs() <= 12.0 && (c[1] - (q[1] * size + size / 2) as f64).abs() <= 12.0)));
    let harbour: Vec<_> = houses.iter().filter(|b| b.model.as_ref().is_some_and(|m| m.palette.iter().any(|p| p.contains("dark_prismarine")))).collect();
    eprintln!("{} houses: {on_lane} along the lane, {} of the harbour", houses.len(), harbour.len());
    assert!(on_lane >= 2, "{on_lane} houses along the lane");
    assert!(!harbour.is_empty() && harbour.iter().all(|b| in_cells(b.footprint().centre(), "harbour")), "the harbour's houses in the harbour");
    h.state_mut().tools.select(Tool::Selection);
    h.state_mut().tools.settle.selected.clear();
    h.run_steps(3);
    let c = houses[0].footprint().centre();
    let at = screen_of(&h, c[0], c[1]);
    h.event(egui::Event::PointerMoved(at));
    h.step();
    super::tests::click_on(&mut h, at, PointerButton::Primary);
    h.run_steps(3);
    assert_eq!(h.state().tools.settle.selected, vec![Item::Building(houses[0].id)], "one house");
    save(&mut h, "selection-house");
    h.run_steps(4);
    super::tests::double_click_on(&mut h, at);
    h.run_steps(3);
    assert_eq!(h.state().tools.settle.selected, vec![Item::Village(vid)], "the whole village");
    save(&mut h, "selection-village");
    // The village built from its steps, on the map and in 3D.
    if std::env::var_os("MASSIF_SNAPSHOT_DIR").is_some() {
        h.state_mut().tools.settle.selected.clear();
        h.run_steps(4);
        save(&mut h, "village-built-map");
        let b = massif_core::settlements::bounds(&settlements(&h).villages[0].outline).unwrap();
        let (cx, cz) = (((b.min[0] + b.max[0]) / 2) as f64, ((b.min[1] + b.max[1]) / 2) as f64);
        {
            let app = h.state_mut();
            let id = *app.maps.keys().next().expect("a map area");
            app.layout.current_mut().root.set_editor(id, crate::layout::EditorKind::View3d);
        }
        h.run_steps(5);
        {
            let app = h.state_mut();
            let doc = &app.doc;
            for v in std::iter::once(&mut app.view3d).chain(app.extra3d.iter_mut()) {
                v.go_to(doc, cx, cz, false);
                v.camera.distance = 170.0;
                v.camera.pitch = 0.6;
            }
        }
        for _ in 0..200 {
            h.step();
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        save(&mut h, "village-built-3d");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// A pack that asks for a rallying point alone: one click on the map lays
/// the village out, as far round it as the pack says, and Build grows it
/// round the square, its church and town hall on it, lanes winding out.
/// Rendered on the map and in 3D with MASSIF_SNAPSHOT_DIR.
#[test]
fn a_village_grows_round_the_rallying_point_placed() {
    builtin_packs_dir();
    let mut h = app(Tool::Structure);
    h.set_size(egui::vec2(1920.0, 1080.0));
    h.run_steps(5);
    new_village_of(&mut h, "Bourg (example)");
    h.run_steps(3);
    assert!(crate::settlements_ui::laying(&h.state().tools));
    zoom(&mut h, 1.6, [230.0, 250.0]);
    h.run_steps(3);
    h.state_mut().tools.settle.step = Some("square".into());
    click(&mut h, 230.0, 250.0);
    h.run_steps(2);
    let v = settlements(&h).villages[0].clone();
    let b = massif_core::settlements::bounds(&v.outline).unwrap();
    assert!(b.max[0] - b.min[0] >= 150, "the village reaches 80 blocks round its point: {b:?}");
    h.get_by_label_contains("Build the village").scroll_to_me();
    h.run_steps(3);
    h.get_by_label_contains("Build the village").click();
    h.run_steps(2);
    settle_jobs(&mut h, 120);
    let s = settlements(&h);
    let houses: Vec<_> = s.buildings.iter().filter(|b| b.village == Some(v.id)).collect();
    eprintln!("{} buildings round the rallying point: {:?}", houses.len(), houses.iter().map(|b| b.name.clone()).collect::<Vec<_>>());
    assert!(houses.len() >= 15, "{} buildings", houses.len());
    assert!(houses.iter().any(|b| b.name.to_lowercase().contains("church")) && houses.iter().any(|b| b.name.to_lowercase().contains("town")), "church and town hall");
    if std::env::var_os("MASSIF_SNAPSHOT_DIR").is_some() {
        h.state_mut().tools.select(Tool::Selection);
        h.state_mut().tools.settle.selected.clear();
        h.run_steps(4);
        save(&mut h, "village-centre-map");
        {
            let app = h.state_mut();
            let id = *app.maps.keys().next().expect("a map area");
            app.layout.current_mut().root.set_editor(id, crate::layout::EditorKind::View3d);
        }
        h.run_steps(5);
        {
            let app = h.state_mut();
            let doc = &app.doc;
            for v in std::iter::once(&mut app.view3d).chain(app.extra3d.iter_mut()) {
                v.go_to(doc, 230.0, 250.0, false);
                v.camera.distance = 190.0;
                v.camera.pitch = 0.7;
            }
        }
        for _ in 0..200 {
            h.step();
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        save(&mut h, "village-centre-3d");
        // Close, from above: the lanes out of the square.
        {
            let app = h.state_mut();
            let doc = &app.doc;
            for v in std::iter::once(&mut app.view3d).chain(app.extra3d.iter_mut()) {
                v.go_to(doc, 230.0, 250.0, false);
                v.camera.distance = 80.0;
                v.camera.pitch = 1.1;
            }
        }
        for _ in 0..200 {
            h.step();
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        save(&mut h, "village-centre-3d-close");
    }
}

/// Massif's own example pack, as a user who has installed nothing finds
/// it: listed first under Village Packs in the Structures tool; one click
/// picks it, one on the map places its rallying point, Build grows the
/// village. Rendered with MASSIF_SNAPSHOT_DIR.
#[test]
fn the_example_pack_comes_with_massif() {
    builtin_packs_dir();
    let mut h = app(Tool::Structure);
    h.set_size(egui::vec2(1920.0, 1080.0));
    h.run_steps(4);
    let packs = crate::settlements_ui::village_packs(&h.state().tools);
    assert_eq!(packs.iter().take(3).map(|p| p.0.as_str()).collect::<Vec<_>>(), [crate::settlements_ui::MEDIEVAL_PACK, crate::settlements_ui::JAPANESE_PACK, crate::settlements_ui::EXAMPLE_PACK]);
    save(&mut h, "structures-example-pack");
    new_village_of(&mut h, "Bourg (example)");
    h.run_steps(3);
    assert!(crate::settlements_ui::laying(&h.state().tools));
    zoom(&mut h, 1.6, [230.0, 250.0]);
    h.run_steps(3);
    h.state_mut().tools.settle.step = Some("square".into());
    click(&mut h, 230.0, 250.0);
    h.run_steps(3);
    assert_eq!(settlements(&h).villages.len(), 1, "one click places the rallying point");
    save(&mut h, "structures-example-pack-placed");
    h.get_by_label_contains("Build the village").scroll_to_me();
    h.run_steps(3);
    h.get_by_label_contains("Build the village").click();
    h.run_steps(2);
    settle_jobs(&mut h, 120);
    let vid = settlements(&h).villages[0].id;
    let n = settlements(&h).buildings.iter().filter(|b| b.village == Some(vid)).count();
    assert!(n >= 15, "{n} buildings");
    // Listed once, though its folder is now read.
    let packs = crate::settlements_ui::village_packs(&h.state().tools);
    assert_eq!(packs.iter().filter(|p| p.1.contains("Bourg")).count(), 1, "{packs:?}");
    h.run_steps(3);
    save(&mut h, "structures-example-pack-built");
}

/// Massif's own packs written into a folder of the tests' rather than the
/// user's: the same for every test of the run.
fn builtin_packs_dir() {
    let dir = std::env::temp_dir().join(format!("massif-builtin-packs-{}", std::process::id()));
    // SAFETY: every test that sets it sets it to this same value.
    unsafe { std::env::set_var("MASSIF_BUILTIN_PACKS_DIR", &dir) };
}

/// Houses of cells as the house grammar lays them: two cells along, an L,
/// one of two storeys, a rich one under a stone roof, side by side;
/// rendered close in 3D and in the Building Designer with
/// MASSIF_SNAPSHOT_DIR.
#[test]
fn houses_of_cells_have_framed_walls_and_pitched_roofs() {
    use massif_core::settlements::{Cell, CellKind};
    let mut h = app(Tool::BuildingPlace);
    h.set_size(egui::vec2(1920.0, 1080.0));
    let shapes: [&[[i32; 3]]; 4] = [
        &[[0, 0, 0], [1, 0, 0]],
        &[[0, 0, 0], [1, 0, 0], [0, 0, 1]],
        &[[0, 0, 0], [1, 0, 0], [1, 0, 1], [0, 1, 0], [1, 1, 0]],
        &[[0, 0, 0], [1, 0, 0], [2, 0, 0], [1, 0, 1]],
    ];
    for (k, _) in shapes.iter().enumerate() {
        click(&mut h, 170.0 + k as f64 * 22.0, 200.0);
    }
    let ids: Vec<_> = settlements(&h).buildings.iter().map(|b| b.id).collect();
    assert_eq!(ids.len(), 4);
    for (k, id) in ids.iter().enumerate() {
        let b = settlements(&h).building(*id).unwrap().clone();
        let mut d = crate::settlements_ui::Designer::new(b);
        d.building.cells = shapes[k].iter().map(|&at| Cell { at, kind: CellKind::Room }).collect();
        d.building.params.insert("wealth".into(), if k == 3 { 4.0 } else { 2.0 });
        d.building.seed = k as u64 * 5 + 1;
        crate::settlements_ui::apply_designer(&mut h.state_mut().doc, &d);
    }
    h.run_steps(4);
    let st = h.state().doc.dimension().structures.iter().filter(|s| matches!(s.owner, Some(Item::Building(_)))).count();
    assert_eq!(st, 4, "each house laid");
    if std::env::var_os("MASSIF_SNAPSHOT_DIR").is_some() {
        let f = settlements(&h).building(ids[1]).unwrap().footprint();
        let (cx, cz) = (((f.min[0] + f.max[0]) / 2) as f64 + 20.0, ((f.min[1] + f.max[1]) / 2) as f64);
        {
            let app = h.state_mut();
            let id = *app.maps.keys().next().expect("a map area");
            app.layout.current_mut().root.set_editor(id, crate::layout::EditorKind::View3d);
        }
        h.run_steps(5);
        {
            let app = h.state_mut();
            let doc = &app.doc;
            for v in std::iter::once(&mut app.view3d).chain(app.extra3d.iter_mut()) {
                v.mode = crate::map_render::MapMode::TrueColour;
                v.invalidate_all();
                v.go_to(doc, cx, cz, false);
                v.camera.distance = 55.0;
                v.camera.pitch = 0.5;
            }
        }
        for _ in 0..200 {
            h.step();
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        save(&mut h, "houses-of-cells-3d");
        h.state_mut().tools.settle.open_designer = Some(ids[2]);
        h.state_mut().tools.select(Tool::Selection);
        h.state_mut().tools.settle.selected = vec![Item::Building(ids[2])];
        h.run_steps(4);
        save(&mut h, "houses-of-cells-designer");
    }
}

/// The Villages panel: it opens by itself when a Village Pack is first
/// picked; a village built and another laid out after New village, each
/// with its own steps (a point drawn for the second never counts for the
/// first); a click on a row makes it active. Rendered, with the short
/// Structures settings, with MASSIF_SNAPSHOT_DIR.
#[test]
fn the_villages_panel_keeps_each_village_s_steps_apart() {
    builtin_packs_dir();
    let mut h = app(Tool::Structure);
    h.set_size(egui::vec2(1920.0, 1080.0));
    h.run_steps(4);
    new_village_of(&mut h, "Bourg (example)");
    h.run_steps(4);
    assert!(h.state().layout.current().root.shows(crate::layout::EditorKind::Villages), "the panel opened");
    zoom(&mut h, 1.2, [260.0, 250.0]);
    h.run_steps(3);
    h.state_mut().tools.settle.step = Some("square".into());
    click(&mut h, 200.0, 250.0);
    h.run_steps(3);
    let a = settlements(&h).villages[0].id;
    {
        let app = h.state_mut();
        crate::settlements_ui::build_village(&app.doc, &mut app.tools, a);
    }
    h.run_steps(2);
    settle_jobs(&mut h, 120);
    // A second village: with none active, the first step drawn starts it.
    h.state_mut().tools.settle.active = None;
    h.state_mut().tools.settle.selected.clear();
    h.state_mut().tools.select(Tool::Structure);
    h.state_mut().tools.settle.laying = true;
    h.state_mut().tools.settle.step = Some("square".into());
    h.run_steps(2);
    click(&mut h, 330.0, 250.0);
    h.run_steps(3);
    let b = settlements(&h).villages.iter().map(|v| v.id).find(|v| *v != a).expect("a new village");
    assert_eq!(h.state().tools.settle.active, Some(b));
    let marks = |h: &Harness<'_, MassifApp>, v| settlements(h).village(v).map(|v| v.marks.len()).unwrap_or(0);
    assert_eq!((marks(&h, a), marks(&h, b)), (1, 1), "each its own rallying point");
    save(&mut h, "villages-panel");
    // A click on the first's row makes it active.
    let name = settlements(&h).village(a).unwrap().name.clone();
    let n = h.get_all_by_label_contains(&name).count();
    for k in 0..n {
        h.get_all_by_label_contains(&name).nth(k).expect("a row").click();
        h.run_steps(3);
        if h.state().tools.settle.active == Some(a) {
            break;
        }
    }
    assert_eq!(h.state().tools.settle.active, Some(a));
    save(&mut h, "villages-panel-first");
}

/// A new village of Village Pack `pack` (its label), as a user makes one:
/// the Villages panel opened from the Structures tool, New village, the
/// pack picked.
fn new_village_of(h: &mut Harness<'_, MassifApp>, pack: &str) {
    h.state_mut().tools.settle.open_panel = true;
    h.run_steps(3);
    h.get_by_label_contains("New village").scroll_to_me();
    h.run_steps(30);
    h.get_by_label_contains("New village").click();
    h.run_steps(2);
    h.get_by_label_contains(pack).scroll_to_me();
    h.run_steps(30);
    h.get_by_label_contains(pack).click();
    h.run_steps(3);
}

/// New village twice in a row, as a user does: the menu opens each time,
/// and each pack picked starts a village of its own.
#[test]
fn new_village_opens_its_menu_each_time() {
    builtin_packs_dir();
    let mut h = app(Tool::Structure);
    h.set_size(egui::vec2(1920.0, 1080.0));
    h.run_steps(4);
    new_village_of(&mut h, "Bourg (example)");
    assert_eq!(settlements(&h).villages.len(), 1);
    // Scrolled to, the scroll's glide over before the click.
    h.get_by_label_contains("New village").scroll_to_me();
    h.run_steps(30);
    h.get_by_label_contains("New village").click();
    h.run_steps(3);
    save(&mut h, "new-village-second-menu");
    assert_eq!(h.query_all_by_label_contains("Bourg (example)").count(), 1, "the packs listed again");
    h.get_by_label_contains("Bourg (example)").scroll_to_me();
    h.run_steps(30);
    h.get_by_label_contains("Bourg (example)").click();
    h.run_steps(3);
    assert_eq!(settlements(&h).villages.len(), 2, "a second village");
}

/// Massif's Medieval pack, built from one rallying point: its church (one
/// of two) facing the square, the town hall beside it, stalls round the
/// square. Rendered close in True Colour, on the map and in 3D, with
/// MASSIF_SNAPSHOT_DIR.
#[test]
fn an_old_project_s_village_rebuilds_with_the_current_medieval_pack() {
    // The settings of an earlier Massif list its own copy of Medieval, of
    // the same names (its houses boxes): the current one is built.
    builtin_packs_dir();
    let dir = std::path::PathBuf::from(std::env::var_os("MASSIF_BUILTIN_PACKS_DIR").unwrap());
    let old = massif_structures::village::medieval::write_medieval_pack(&dir.join("medieval-1")).unwrap();
    assert!(crate::settlements_ui::is_stale_builtin(&old));
    let mut h = app(Tool::Structure);
    h.set_size(egui::vec2(1920.0, 1080.0));
    h.state_mut().tools.village.packs = vec![old.clone()];
    h.run_steps(4);
    new_village_of(&mut h, "Medieval");
    // Its rallying point is in hand at once; placed, the main road next.
    assert_eq!(h.state().tools.settle.step.as_deref(), Some("square"));
    zoom(&mut h, 1.6, [230.0, 250.0]);
    h.run_steps(3);
    click(&mut h, 230.0, 250.0);
    h.run_steps(3);
    assert_eq!(h.state().tools.settle.step.as_deref(), Some("main_road"));
    let vid = settlements(&h).villages[0].id;
    // Picked again and clicked elsewhere, the rallying point moves there.
    let point = |h: &Harness<'_, MassifApp>| -> Vec<[i32; 2]> { settlements(h).villages[0].marks.iter().filter(|m| m.step == "square").filter_map(|m| if let massif_core::settlements::Shape::Point(q) = m.shape { Some(q) } else { None }).collect() };
    let before = point(&h);
    h.state_mut().tools.settle.step = Some("square".into());
    click(&mut h, 240.0, 255.0);
    h.run_steps(3);
    let after = point(&h);
    assert_eq!(after.len(), 1, "still one rallying point: {after:?}");
    assert_ne!(after, before, "moved");
    // Selected with the Selection tool and dragged: moved again.
    h.state_mut().tools.select(Tool::Selection);
    h.run_steps(2);
    drag(&mut h, (after[0][0] as f64 + 0.5, after[0][1] as f64 + 0.5), (after[0][0] as f64 + 8.5, after[0][1] as f64 + 0.5));
    h.run_steps(3);
    let dragged = point(&h);
    assert_eq!(dragged, vec![[after[0][0] + 8, after[0][1]]], "dragged");
    if std::env::var_os("MASSIF_SNAPSHOT_DIR").is_some() {
        save(&mut h, "rallying-point-dragged");
    }
    h.state_mut().tools.select(Tool::Structure);
    h.run_steps(2);
    {
        let app = h.state_mut();
        crate::settlements_ui::build_village(&app.doc, &mut app.tools, vid);
    }
    h.run_steps(2);
    settle_jobs(&mut h, 120);
    let tools = &h.state().tools;
    assert!(!tools.village.packs.contains(&old), "{:?}", tools.village.packs);
    let theme = tools.village.theme_named("Medieval", "Medieval").expect("the Medieval theme");
    assert!(!theme.dir.starts_with(dir.join("medieval-1")), "{:?}", theme.dir);
    assert!(settlements(&h).buildings.iter().filter(|b| b.village == Some(vid) && b.name == "House").count() >= 5);
}

/// A Medieval village on steep hills, as the user's maps are: its square
/// graded at the land's height and paved, its stalls on the edges, off
/// the lanes, every door on a path; from its rallying point alone, or with
/// a main road drawn through it (`road`). Seen from above, then low round
/// the square and the church (with MASSIF_SNAPSHOT_DIR).
fn medieval_village_on_steep_hills(road: bool) {
    village_on_wooded_hills("Medieval", road);
}

/// A village of pack `pack` (its name in the list) on steep wooded hills:
/// Populate's trees laid first, as on the user's maps.
fn village_on_wooded_hills(pack: &str, road: bool) {
    builtin_packs_dir();
    let mut h = app(Tool::Structure);
    h.set_size(egui::vec2(1920.0, 1080.0));
    {
        let app = h.state_mut();
        let world = generate(&GenParams { tiles_x: 8, tiles_z: 8, landform: Landform::Hills, relief: 250.0, feature_size: 70.0, seed: 7, ..GenParams::default() });
        app.doc = crate::doc::Document::new(world, None, 51);
        // A forest over the hills: Edit ▸ Populate whole map as it comes.
        let doc = &mut app.doc;
        let reg = doc.world.registry.clone();
        let sea = doc.world.meta.sea_level;
        doc.history.begin("Populate", doc.dim);
        let laid = massif_core::populate::lay(&mut doc.history.edit(&mut doc.world, 0), &reg, &massif_core::auto::AutoRules::default(), sea, &massif_core::populate::Settings::default(), None, &Default::default());
        doc.commit();
        if let Some(r) = laid.registry {
            doc.world.registry = r;
        }
        app.map_cache.invalidate_all();
        app.view3d.invalidate_all();
    }
    h.run_steps(4);
    new_village_of(&mut h, pack);
    zoom(&mut h, 1.6, [230.0, 250.0]);
    h.run_steps(3);
    click(&mut h, 230.0, 250.0);
    h.run_steps(3);
    let vid = settlements(&h).villages[0].id;
    if road {
        let app = h.state_mut();
        let mut s = (*app.doc.dimension().settlements).clone();
        let v = s.villages.iter_mut().find(|v| v.id == vid).expect("the village");
        v.marks.push(massif_core::settlements::Mark { step: "main_road".into(), shape: massif_core::settlements::Shape::Line(vec![[168, 230], [205, 240], [262, 262], [292, 270]]) });
        crate::settlements_ui::commit(&mut app.doc, "Draw the main road", s);
    }
    {
        let app = h.state_mut();
        crate::settlements_ui::build_village(&app.doc, &mut app.tools, vid);
    }
    h.run_steps(2);
    settle_jobs(&mut h, 120);
    let all = settlements(&h);
    let names: Vec<String> = all.buildings.iter().filter(|b| b.village == Some(vid)).map(|b| b.name.clone()).collect();
    eprintln!("{} buildings on the hills: {names:?}", names.len());
    let japanese = pack == "Japanese";
    if !japanese {
        assert!(names.iter().filter(|n| n.as_str() == "Market").count() >= 2, "{names:?}");
    }
    let temple = if japanese { "Temple" } else { "Church" };
    assert!(names.iter().any(|n| n == temple), "{names:?}");
    if std::env::var_os("MASSIF_SNAPSHOT_DIR").is_some() {
        let tag = format!("{}-hills{}", pack.to_lowercase(), if road { "-road" } else { "" });
        h.state_mut().tools.select(Tool::Selection);
        for m in h.state_mut().maps.values_mut() {
            m.mode = crate::map_render::MapMode::TrueColour;
        }
        zoom(&mut h, 3.0, [230.0, 250.0]);
        h.run_steps(6);
        save(&mut h, &format!("{tag}-map"));
        // The church: the building of that name nearest the square.
        let church = all.buildings.iter().filter(|b| b.village == Some(vid) && b.name == temple).map(|b| [b.origin[0], b.origin[2]]).next();
        {
            let app = h.state_mut();
            let id = *app.maps.keys().next().expect("a map area");
            app.layout.current_mut().root.set_editor(id, crate::layout::EditorKind::View3d);
        }
        h.run_steps(5);
        let mut shots: Vec<(String, [f64; 2], f32, f32, f32)> = vec![(format!("{tag}-top"), [230.0, 250.0], 150.0, 1.35, 0.0)];
        for k in 0..4 {
            shots.push((format!("{tag}-square-{k}"), [230.0, 250.0], 80.0, 0.5, k as f32 * std::f32::consts::FRAC_PI_2));
        }
        if let Some(c) = church {
            for k in 0..2 {
                shots.push((format!("{tag}-church-{k}"), [(c[0] as f64 + 230.0) / 2.0, (c[1] as f64 + 250.0) / 2.0], 75.0, 0.45, k as f32 * std::f32::consts::PI));
            }
        }
        for (name, at, distance, pitch, yaw) in shots {
            {
                let app = h.state_mut();
                let doc = &app.doc;
                for v in std::iter::once(&mut app.view3d).chain(app.extra3d.iter_mut()) {
                    v.mode = crate::map_render::MapMode::TrueColour;
                    v.invalidate_all();
                    v.go_to(doc, at[0], at[1], false);
                    v.camera.distance = distance;
                    v.camera.pitch = pitch;
                    v.camera.yaw += yaw;
                }
            }
            for _ in 0..200 {
                h.step();
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            save(&mut h, &name);
            let app = h.state_mut();
            for v in std::iter::once(&mut app.view3d).chain(app.extra3d.iter_mut()) {
                v.camera.yaw -= yaw;
            }
        }
    }
}

#[test]
fn a_medieval_village_on_steep_hills() {
    medieval_village_on_steep_hills(false);
}

#[test]
fn a_medieval_village_on_steep_hills_with_a_main_road() {
    medieval_village_on_steep_hills(true);
}

#[test]
fn a_japanese_village_on_steep_wooded_hills() {
    village_on_wooded_hills("Japanese", false);
}

#[test]
fn a_japanese_village_on_steep_wooded_hills_with_a_sando() {
    village_on_wooded_hills("Japanese", true);
}

#[test]
fn a_medieval_village_grows_round_its_square() {
    builtin_packs_dir();
    let mut h = app(Tool::Structure);
    h.set_size(egui::vec2(1920.0, 1080.0));
    h.run_steps(4);
    new_village_of(&mut h, "Medieval");
    zoom(&mut h, 1.6, [230.0, 250.0]);
    h.run_steps(3);
    h.state_mut().tools.settle.step = Some("square".into());
    click(&mut h, 230.0, 250.0);
    h.run_steps(3);
    let vid = settlements(&h).villages[0].id;
    {
        let app = h.state_mut();
        crate::settlements_ui::build_village(&app.doc, &mut app.tools, vid);
    }
    h.run_steps(2);
    settle_jobs(&mut h, 120);
    let s = settlements(&h);
    let names: Vec<String> = s.buildings.iter().filter(|b| b.village == Some(vid)).map(|b| b.name.clone()).collect();
    eprintln!("{} buildings: {names:?}", names.len());
    let count = |k: &str| names.iter().filter(|n| n.to_lowercase().contains(k)).count();
    assert_eq!(count("church"), 1, "one church");
    assert_eq!(count("town"), 1, "one town hall");
    assert!(count("market") >= 1, "stalls round the square");
    if std::env::var_os("MASSIF_SNAPSHOT_DIR").is_some() {
        h.state_mut().tools.select(Tool::Selection);
        h.state_mut().tools.settle.selected.clear();
        for m in h.state_mut().maps.values_mut() {
            m.mode = crate::map_render::MapMode::TrueColour;
        }
        zoom(&mut h, 3.0, [230.0, 250.0]);
        h.run_steps(6);
        save(&mut h, "medieval-village-map");
        {
            let app = h.state_mut();
            let id = *app.maps.keys().next().expect("a map area");
            app.layout.current_mut().root.set_editor(id, crate::layout::EditorKind::View3d);
        }
        h.run_steps(5);
        // The largest house near the square: an L or a T, often with a porch.
        let house = settlements(&h)
            .buildings
            .iter()
            .filter(|b| b.village == Some(vid) && b.name == "House" && ((b.origin[0] - 230) as f64).hypot((b.origin[2] - 250) as f64) < 45.0)
            .max_by_key(|b| {
                let s = b.size();
                s[0] * s[2]
            })
            .map(|b| {
                let s = b.size();
                [b.origin[0] as f64 + s[0] as f64 / 2.0, b.origin[2] as f64 + s[2] as f64 / 2.0]
            })
            .unwrap_or([230.0, 250.0]);
        let well = settlements(&h).buildings.iter().find(|b| b.village == Some(vid) && b.name == "Well").map_or([230.0, 250.0], |b| [b.origin[0] as f64 + 3.5, b.origin[2] as f64 + 3.5]);
        // A house of each wealth, close: its roof's edges and windows.
        // Told by their palettes: deepslate tiles (rich), oak tiles over
        // stone bricks (the middle), oak over cobblestone (poor).
        let wealth = |b: &massif_core::settlements::Building| -> &str {
            let p = b.model.as_ref().map(|m| m.palette.clone()).unwrap_or_default();
            if p.iter().any(|s| s.starts_with("minecraft:deepslate_tile_stairs")) {
                "_w3"
            } else if p.iter().any(|s| s == "minecraft:stone_bricks") {
                "_w2"
            } else {
                "_w1"
            }
        };
        let tier = |w: &str| {
            settlements(&h)
                .buildings
                .iter()
                .filter(|b| b.village == Some(vid) && b.name == "House" && wealth(b) == w)
                .min_by_key(|b| (b.origin[0] - 230).abs() + (b.origin[2] - 250).abs())
                .map(|b| {
                    let s = b.model.as_ref().map_or(b.size(), |m| m.size);
                    [b.origin[0] as f64 + s[0] as f64 / 2.0, b.origin[2] as f64 + s[2] as f64 / 2.0]
                })
        };
        let mut shots: Vec<(String, [f64; 2], f32, f32)> = [("medieval-village-well", well, 16.0, 0.35), ("medieval-village-3d", [230.0, 250.0], 110.0, 0.6), ("medieval-village-3d-close", [230.0, 250.0], 55.0, 0.45), ("medieval-village-house", house, 26.0, 0.32), ("medieval-village-square", [230.0, 250.0], 42.0, 1.05), ("medieval-village-square-top", [230.0, 250.0], 48.0, 1.5), ("medieval-village-square-low", [230.0, 250.0], 40.0, 0.38)].into_iter().map(|(n, a, d, p)| (n.to_owned(), a, d, p)).collect();
        for (w, name) in [("_w3", "rich"), ("_w2", "middle"), ("_w1", "poor")] {
            if let Some(at) = tier(w) {
                shots.push((format!("medieval-house-{name}"), at, 24.0, 0.45));
            }
        }
        for (name, at, distance, pitch) in shots {
            {
                let app = h.state_mut();
                let doc = &app.doc;
                for v in std::iter::once(&mut app.view3d).chain(app.extra3d.iter_mut()) {
                    v.mode = crate::map_render::MapMode::TrueColour;
                    v.invalidate_all();
                    v.go_to(doc, at[0], at[1], false);
                    v.camera.distance = distance;
                    v.camera.pitch = pitch;
                    // The low shot looks across the square from the side
                    // away from the church.
                    if name.ends_with("-low") {
                        v.camera.yaw += std::f32::consts::FRAC_PI_2;
                    }
                }
            }
            for _ in 0..200 {
                h.step();
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            save(&mut h, &name);
        }
    }
}
