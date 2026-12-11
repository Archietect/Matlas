//! The Workshop window over a local index of three packages (brushes, a
//! node graph, materials): browse,
//! install, the package's page, Installed, then the index gone (offline).
//! Renders each with MASSIF_SNAPSHOT_DIR.

use super::*;
use egui::vec2;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use massif_core::package::{Id, Kind};
use std::path::{Path, PathBuf};

type H = Harness<'static, MassifApp>;

fn harness() -> H {
    let mut h = Harness::builder()
        .with_size(vec2(1280.0, 820.0))
        .with_pixels_per_point(std::env::var("MASSIF_SNAPSHOT_PPP").ok().and_then(|s| s.parse().ok()).unwrap_or(1.0))
        .with_step_dt(1.0 / 60.0)
        .with_accessibility_check(false)
        .renderer(crate::test_gpu())
        .build_eframe(move |cc| {
            theme::install(&cc.egui_ctx);
            MassifApp::for_tests(massif_core::generate::generate(&massif_core::generate::GenParams { tiles_x: 2, tiles_z: 2, ..Default::default() }))
        });
    h.run_steps(3);
    h
}

fn temp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("massif-workshop-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// A PNG of `w × h` pixels, a gradient between two colours with a disc.
fn picture(w: u32, h: u32, a: [u8; 3], b: [u8; 3]) -> Vec<u8> {
    let img = image::RgbImage::from_fn(w, h, |x, y| {
        let t = y as f32 / h as f32;
        let (dx, dy) = (x as f32 - w as f32 / 2.0, y as f32 - h as f32 / 2.0);
        if dx * dx + dy * dy < (h as f32 / 4.0).powi(2) {
            image::Rgb([245, 246, 248])
        } else {
            image::Rgb(std::array::from_fn(|k| (a[k] as f32 + (b[k] as f32 - a[k] as f32) * t) as u8))
        }
    });
    let mut out = std::io::Cursor::new(Vec::new());
    img.write_to(&mut out, image::ImageFormat::Png).unwrap();
    out.into_inner()
}

const GRAPH: &str = r#"{"format":"massif-terrain","version":1,"nodes":{},"ui":{}}"#;

/// Publish a package into `site`: its zip, its pictures, its index entry.
fn publish(site: &Path, id: &str, name: &str, kind: &str, summary: &str, files: &[(&str, Vec<u8>)], colours: ([u8; 3], [u8; 3])) -> serde_json::Value {
    let manifest = format!(r#"{{"format":1,"id":"{id}","name":"{name}","version":"1.0.0","kind":"{kind}","summary":"{summary}","authors":[{{"name":"Massif","github":"M-U-C-K-A"}}],"licence":"CC0-1.0","massif":">=1.4.0","tags":["winter","snow"],"previews":["previews/1.png"]}}"#);
    let preview = picture(640, 360, colours.0, colours.1);
    let mut z = massif_core::zip::Writer::default();
    z.add("massif-package.json", manifest.as_bytes());
    z.add("README.md", format!("# {name}\n\n{summary}\n\n## What it holds\n\n- Made for the **winter** maps.\n- Free to use for anything.\n").as_bytes());
    z.add("previews/1.png", &preview);
    for (rel, bytes) in files {
        z.add(rel, bytes);
    }
    let zip = z.finish();
    let file = format!("{id}-1.0.0.zip");
    std::fs::write(site.join(&file), &zip).unwrap();
    std::fs::write(site.join(format!("{id}.png")), &preview).unwrap();
    std::fs::write(site.join(format!("{id}.md")), format!("# {name}\n\n{summary}\n\n## What it holds\n\n- Made for the **winter** maps.\n- Free to use for anything.\n")).unwrap();
    serde_json::json!({
        "id": id, "name": name, "summary": summary, "kind": kind, "authors": [{"name": "Massif"}], "licence": "CC0-1.0", "tags": ["winter", "snow"],
        "latest": "1.0.0", "official": true,
        "versions": [{"version": "1.0.0", "name": name, "summary": summary, "massif": ">=1.4.0", "url": file, "sha256": massif_packages::sha256_hex(&zip), "size": zip.len(),
            "previews": [format!("{id}.png")], "readme": format!("{id}.md")}]
    })
}

/// A `.massifpack` of one terrain mix: a material pack's content.
fn materials() -> Vec<u8> {
    use massif_core::pack_file::Pack;
    let mut reg = massif_core::Registry::vanilla();
    let terrain = massif_core::packs::MATERIAL_MIXES.iter().find(|m| m.name == "Grey cliff strata").unwrap().install(&mut reg).0;
    let content = Pack::gather(&reg, &[], &[terrain], &[]);
    Pack { name: "Winter Materials".into(), author: "Massif".into(), description: String::new(), made_with: "1.4.0".into(), preview: None, content }.to_bytes()
}

/// Three packages in a local index; its file.
fn site() -> PathBuf {
    let site = temp("site");
    let brush = picture(256, 256, [0, 0, 0], [40, 40, 40]);
    let packages = vec![
        publish(&site, "massif.winter-brushes", "Winter Brushes", "brush-pack", "Snow, ice, frost and conifers to paint and sculpt with.", &[("brushes/snowflake.png", brush.clone()), ("brushes/fir.png", brush)], ([22, 34, 58], [60, 80, 120])),
        publish(&site, "massif.winter-range", "Winter Range", "graph-template", "A snowy range with glacial troughs, to start a winter map from.", &[("graphs/winter-range.terrain.json", GRAPH.as_bytes().to_vec())], ([86, 99, 74], [217, 222, 227])),
        publish(&site, "massif.winter-materials", "Winter Materials", "material-pack", "Grey cliff strata for snowy faces.", &[("pack.massifpack", materials())], ([150, 160, 170], [90, 96, 104])),
    ];
    let mut packages = packages;
    // The brushes' cover: a star the index names beside the icon.
    let star = image::RgbImage::from_fn(128, 128, |x, y| {
        let (dx, dy) = (x as f32 - 64.0, y as f32 - 64.0);
        let a = dy.atan2(dx);
        if (dx * dx + dy * dy).sqrt() < 14.0 + 44.0 * (3.0 * a).cos().abs().powf(10.0) { image::Rgb([255, 255, 255]) } else { image::Rgb([0, 0, 0]) }
    });
    star.save(site.join("winter-brushes-cover.png")).unwrap();
    packages[0]["versions"][0]["cover"] = serde_json::json!({"art": "winter-brushes-cover.png"});
    // Kinds only browsed: a tree pack, a structure, a map, their facts from the index.
    for (id, name, kind, facts) in [("massif.alpine-conifers", "Alpine Conifers", "tree-pack", ["24 trees", "8 shapes", "Snowy taiga"]), ("massif.ruined-watchtower", "Ruined Watchtower", "structure", ["3 structures", ".schem", "Loot"]), ("massif.canyon-country", "Canyon Country", "map", ["4096 × 4096", "Java 1.21", "12 biomes"])] {
        packages.push(serde_json::json!({
            "id": id, "name": name, "summary": "Only browsed.", "kind": kind, "authors": [{"name": "Hugo"}], "licence": "CC-BY-4.0", "latest": "1.0.0",
            "versions": [{"version": "1.0.0", "massif": ">=1.4.0", "url": "absent.zip", "sha256": "00", "size": 1, "cover": {"facts": facts}}]
        }));
    }
    let index = serde_json::json!({"format": 1, "generated": "2026-12-02T12:00:00Z", "packages": packages});
    let path = site.join("index.json");
    std::fs::write(&path, serde_json::to_vec(&index).unwrap()).unwrap();
    path
}

fn wait(h: &mut H, mut done: impl FnMut(&MassifApp) -> bool) {
    for _ in 0..600 {
        h.step();
        if done(h.state()) {
            h.run_steps(4);
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    panic!("waited too long");
}

fn save(h: &mut H, name: &str) {
    if let Some(dir) = std::env::var_os("MASSIF_SNAPSHOT_DIR").map(PathBuf::from) {
        h.render().unwrap().save(dir.join(format!("{name}.png"))).unwrap();
    }
}

#[test]
fn extensions_browse_install_page_and_offline() {
    let index = site();
    let root = temp("root");
    let mut h = harness();
    {
        let ctx = h.ctx.clone();
        let s = h.state_mut();
        s.workshop.open_at(Some(root.clone()), &index.to_string_lossy());
        s.workshop.refresh(&ctx);
        s.command(&ctx, crate::menu::Command::Workshop);
    }
    wait(&mut h, |s| s.workshop.update_count() == 0 && h_index_read(s));
    h.run_steps(30);
    save(&mut h, "workshop-browse");
    assert!(h.query_all_by_label_contains("Winter Brushes").next().is_some());

    // Install the brushes: a click, a download, the folder in place.
    h.get_all_by_label("Install").next().expect("an Install button").click();
    wait(&mut h, |_| !crate::workshop::installed(Kind::BrushPack).is_empty());
    assert!(root.join("massif.winter-brushes/1.0.0/brushes/snowflake.png").is_file());
    assert_eq!(crate::workshop::brush_dirs().len(), 1);
    h.run_steps(10);
    save(&mut h, "workshop-installed-card");

    // The materials: their pack joins the Packs panel's.
    h.state_mut().workshop.page = Some(Id::parse("massif.winter-materials").unwrap());
    h.run_steps(30);
    save(&mut h, "workshop-page");
    h.get_all_by_label("Install").next().expect("the page's Install").click();
    wait(&mut h, |_| !crate::workshop::layer_pack_files().is_empty());
    assert!(crate::workshop::layer_pack_files()[0].ends_with("massif.winter-materials/1.0.0/pack.massifpack"));

    // Installed.
    {
        let s = h.state_mut();
        s.workshop.page = None;
        s.workshop.section = crate::workshop::Section::Installed;
    }
    h.run_steps(20);
    save(&mut h, "workshop-installed");
    assert!(h.query_all_by_label_contains("Winter Materials").next().is_some());

    // The index gone: the list read before is shown, and said to be old.
    std::fs::remove_file(&index).unwrap();
    {
        let ctx = h.ctx.clone();
        let s = h.state_mut();
        s.workshop.section = crate::workshop::Section::Browse;
        s.workshop.refresh(&ctx);
    }
    wait(&mut h, |s| s.workshop.is_offline());
    h.run_steps(10);
    save(&mut h, "workshop-offline");
    assert!(h.query_all_by_label_contains("Offline").next().is_some());

    // Remove: the brushes go, the folder with them.
    h.state_mut().workshop.remove_now(&Id::parse("massif.winter-brushes").unwrap());
    h.run_steps(3);
    assert!(crate::workshop::installed(Kind::BrushPack).is_empty());
    assert!(!root.join("massif.winter-brushes").exists());
    let _ = std::fs::remove_dir_all(root);
    let _ = std::fs::remove_dir_all(index.parent().unwrap());
}

/// A card's popover: its picture read as soon as the card shows (before it
/// is hovered), the package's summary under its name, a brush pack's
/// brushes side by side, and the popover about as wide as the card.
#[test]
fn popovers_are_ready_with_the_summary_and_brushes() {
    let index = site();
    let root = temp("popovers");
    let mut h = harness();
    {
        let ctx = h.ctx.clone();
        let s = h.state_mut();
        s.workshop.open_at(Some(root.clone()), &index.to_string_lossy());
        s.workshop.refresh(&ctx);
        s.command(&ctx, crate::menu::Command::Workshop);
    }
    wait(&mut h, |s| h_index_read(s) && s.workshop.covers.picture_size("massif.winter-range").is_some() && s.workshop.covers.picture_size("massif.winter-brushes").is_some());
    let [w, hh] = h.state().workshop.covers.picture_size("massif.winter-range").unwrap();
    assert_eq!((w, hh), (640, 360), "the preview read before any hover");
    let [w, hh] = h.state().workshop.covers.picture_size("massif.winter-brushes").unwrap();
    assert_eq!((w, hh), (2 * 256 + 12, 256), "the two brushes side by side");
    for (name, shot) in [("Winter Range", "workshop-popover-graph"), ("Winter Brushes", "workshop-popover-brushes")] {
        h.get_all_by_label(name).next().expect("the card").hover();
        h.run_steps(30);
        save(&mut h, shot);
    }
    let _ = std::fs::remove_dir_all(root);
    let _ = std::fs::remove_dir_all(index.parent().unwrap());
}

fn h_index_read(s: &MassifApp) -> bool {
    s.workshop.has_index()
}

/// The Workshop step by step over the community's live index (or
/// MASSIF_PACKAGE_INDEX), for a showcase: the button, Browse, a category, a
/// package's page, installing and installed, the brushes in their panel,
/// Winter Colours in the Node Library and in a graph, Installed and Updates,
/// Browse without the categories that come with 1.5. Numbered PNGs in MASSIF_SNAPSHOT_DIR;
/// runs with MASSIF_WORKSHOP_LIVE=1 (it reaches the network).
#[test]
fn workshop_live_renders() {
    let (Some(dir), Some(_)) = (std::env::var_os("MASSIF_SNAPSHOT_DIR").map(PathBuf::from), std::env::var_os("MASSIF_WORKSHOP_LIVE")) else {
        return;
    };
    let root = temp("live");
    let mut h = harness_sized(vec2(1440.0, 900.0));
    let settle = |h: &mut H, n: usize| {
        for _ in 0..n {
            h.step();
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
    };
    let shot = |h: &mut H, name: &str| h.render().unwrap().save(dir.join(format!("{name}.png"))).unwrap();
    {
        let ctx = h.ctx.clone();
        let s = h.state_mut();
        s.workshop.open_at(Some(root.clone()), "");
        s.workshop.refresh(&ctx);
    }
    wait(&mut h, |s| s.workshop.has_index());
    settle(&mut h, 10);
    // 1. The button, beside Versions.
    let full = h.render().unwrap();
    let ppp = h.ctx.pixels_per_point();
    image::imageops::crop_imm(&full, full.width() - (760.0 * ppp) as u32, 0, (760.0 * ppp) as u32, (56.0 * ppp) as u32).to_image().save(dir.join("01-workshop-button.png")).unwrap();
    // 2. The window: cards, search, categories.
    let ctx = h.ctx.clone();
    h.state_mut().command(&ctx, crate::menu::Command::Workshop);
    settle(&mut h, 240);
    shot(&mut h, "02-workshop-browse");
    // 2b. A card hovered: the package's own picture, its version, date and
    // rating. 2c. Sorted by the newest.
    h.get_by_label("Northern Woods").hover();
    settle(&mut h, 200);
    shot(&mut h, "02b-card-hovered");
    h.state_mut().workshop.sort = crate::workshop::Sort::Created;
    settle(&mut h, 30);
    shot(&mut h, "02c-sorted-new");
    h.state_mut().workshop.sort = crate::workshop::Sort::Featured;
    // 2d. Structures, presets and materials, the cards below the fold.
    for (kind, name) in [(Kind::Structure, "02d-structures"), (Kind::Preset, "02e-presets"), (Kind::MaterialPack, "02f-materials")] {
        h.state_mut().workshop.kind = Some(kind);
        settle(&mut h, 120);
        shot(&mut h, name);
    }
    h.state_mut().workshop.kind = None;
    // 3. A category.
    h.state_mut().workshop.kind = Some(Kind::BrushPack);
    settle(&mut h, 60);
    shot(&mut h, "03-category-brushes");
    // 4. A package's page.
    {
        let s = h.state_mut();
        s.workshop.kind = None;
        s.workshop.page = Some(Id::parse("massif.mountains-brushes").unwrap());
    }
    settle(&mut h, 240);
    // The pointer over the page, so that its scroll bar shows.
    h.get_by_label_contains("Six mountain brushes").hover();
    settle(&mut h, 30);
    shot(&mut h, "04-package-page");
    // 5. Installing, then installed.
    h.get_all_by_label("Install").next().expect("Install").click();
    h.step();
    h.step();
    shot(&mut h, "05a-installing");
    wait(&mut h, |_| !crate::workshop::installed(Kind::BrushPack).is_empty());
    settle(&mut h, 30);
    shot(&mut h, "05b-installed");
    // Winter Colours too, for the Node Library.
    h.state_mut().workshop.page = Some(Id::parse("massif.winter-colours").unwrap());
    settle(&mut h, 60);
    h.get_all_by_label("Install").next().expect("Install").click();
    wait(&mut h, |_| !crate::workshop::composites().is_empty());
    settle(&mut h, 30);
    // 8. Installed and Updates.
    {
        let s = h.state_mut();
        s.workshop.page = None;
        s.workshop.section = crate::workshop::Section::Installed;
    }
    settle(&mut h, 120);
    shot(&mut h, "08a-installed-list");
    h.state_mut().workshop.section = crate::workshop::Section::Updates;
    settle(&mut h, 30);
    shot(&mut h, "08b-updates");
    // 9. Browse again: village and architecture packs are not listed
    // before 1.5.
    {
        let s = h.state_mut();
        s.workshop.section = crate::workshop::Section::Browse;
        s.workshop.kind = None;
    }
    settle(&mut h, 30);
    shot(&mut h, "09-browse-categories");
    assert!(h.query_all_by_label_contains("Village Packs").next().is_none() && h.query_all_by_label_contains("Architecture Packs").next().is_none());
    // 6. The brushes, in their panel.
    h.state_mut().dialog = None;
    h.state_mut().brushes = crate::brushes::BrushLibrary::new(None, crate::workshop::brush_dirs());
    h.state_mut().brushes.load_now();
    h.state_mut().show_editor(crate::layout::EditorKind::Brushes);
    settle(&mut h, 30);
    shot(&mut h, "06-brushes-panel");
    // 7. Winter Colours in the Node Library, then in a graph.
    h.state_mut().layout.show_side(crate::layout::Side::Terrain);
    settle(&mut h, 30);
    if let Some(p) = h.state_mut().terrain_panel.as_mut() {
        p.library_query = "Snowfield".into();
    }
    settle(&mut h, 30);
    shot(&mut h, "07a-node-library");
    let key = crate::workshop::composites().into_iter().find(|c| c.key.ends_with("/snowfield")).expect("Snowfield installed").key;
    if let Some(p) = h.state_mut().terrain_panel.as_mut() {
        p.library_query.clear();
        // A relief, coloured by Snowfield, its colours to the output.
        let output = p.document().nodes.iter().find(|(_, n)| n.kind.starts_with("output.")).map(|(id, _)| id.clone()).expect("an output");
        let at = p.document().ui.get(&output).map_or([0.0, 0.0], |u| u.pos);
        let relief = p.add_node("mountain.alpine", [at[0] - 560.0, at[1] - 40.0]);
        let id = p.add_installed(&key, [at[0] - 280.0, at[1] + 60.0]).expect("added");
        p.op(massif_terrain::format::Op::Link { from: relief.clone(), to: id.clone(), input: "height".into() }).expect("linked");
        p.op(massif_terrain::format::Op::Link { from: relief.clone(), to: output.clone(), input: "height".into() }).expect("height to the output");
        let _ = p.op(massif_terrain::format::Op::Link { from: format!("{id}.color"), to: output.clone(), input: "albedo".into() });
        p.selected = vec![id];
    }
    settle(&mut h, 600);
    shot(&mut h, "07b-in-a-graph");
    let _ = std::fs::remove_dir_all(root);
}

fn harness_sized(size: egui::Vec2) -> H {
    let mut h = Harness::builder()
        .with_size(size)
        .with_pixels_per_point(std::env::var("MASSIF_SNAPSHOT_PPP").ok().and_then(|s| s.parse().ok()).unwrap_or(1.0))
        .with_step_dt(1.0 / 60.0)
        .with_accessibility_check(false)
        .renderer(crate::test_gpu())
        .build_eframe(move |cc| {
            theme::install(&cc.egui_ctx);
            let mut app = MassifApp::for_tests(massif_core::generate::generate(&massif_core::generate::GenParams { tiles_x: 4, tiles_z: 4, ..Default::default() }));
            app.settings.theme = ThemeChoice::Dark;
            app
        });
    h.run_steps(5);
    h
}

/// An extension installed (here by hand, as a creator tests theirs) is
/// listed in Settings › Extensions with a switch, and its export hook runs
/// unless it is switched off.
#[test]
fn settings_list_extensions_and_switch_them_off() {
    let root = temp("extensions");
    let dev = root.join("massif.water-levels").join(massif_packages::store::DEV);
    std::fs::create_dir_all(&dev).unwrap();
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("../massif-script/tests/extensions/water-levels");
    for f in ["massif-package.json", "main.luau"] {
        std::fs::copy(src.join(f), dev.join(f)).unwrap();
    }
    let mut h = harness();
    h.state_mut().workshop.open_at(Some(root.clone()), "");
    assert_eq!(crate::workshop::extensions().len(), 1);
    assert_eq!(crate::workshop::export_hooks(&[]).0.len(), 1);
    assert!(crate::workshop::export_hooks(&["massif.water-levels".into()]).is_empty());
    h.state_mut().dialog = Some(Dialog::Preferences(PrefsSection::Extensions));
    h.run_steps(30);
    assert!(h.query_by_label("Water Levels 1.0.0").is_some());
    if let Some(dir) = std::env::var_os("MASSIF_SNAPSHOT_DIR").map(PathBuf::from) {
        h.render().unwrap().save(dir.join("settings-extensions.png")).unwrap();
    }
    // The page's switch: the last one drawn, over the window's own.
    h.query_all_by_role(egui::accesskit::Role::Switch).last().expect("the extension's switch").click();
    h.run_steps(2);
    assert_eq!(h.state().settings.extensions_off, vec!["massif.water-levels".to_owned()]);
    let _ = std::fs::remove_dir_all(root);
}

/// What is installed from the Workshop shows where it is used: a brush
/// pack as a section of the Brushes panel, a structures package (Winter
/// Outpost) as a section of the Structure tool's list, whose schematics
/// place as the game's structures do. The sections' order, changed, is
/// kept with the tool settings across a restart. Renders both panels with
/// MASSIF_SNAPSHOT_DIR.
#[test]
fn installed_packages_show_in_their_panels() {
    use crate::layout::EditorKind;
    let site = temp("panels-site");
    let brush = picture(256, 256, [0, 0, 0], [40, 40, 40]);
    let outpost: Vec<(String, Vec<u8>)> = super::workshop_content::winter_outpost().into_iter().map(|(stem, _, bytes)| (format!("structures/{stem}.schem"), bytes)).collect();
    let outpost: Vec<(&str, Vec<u8>)> = outpost.iter().map(|(p, b)| (p.as_str(), b.clone())).collect();
    let mut packages = Vec::new();
    for (id, name) in [("massif.mesa-badlands-brushes", "Mesa & Badlands"), ("massif.volcanic-brushes", "Volcanic"), ("massif.winter-brushes", "Winter"), ("massif.mountains-brushes", "Mountains")] {
        packages.push(publish(&site, id, name, "brush-pack", "Brushes.", &[("brushes/one.png", brush.clone()), ("brushes/two.png", brush.clone())], ([22, 34, 58], [60, 80, 120])));
    }
    packages.push(publish(&site, "massif.winter-outpost", "Winter Outpost", "structure", "Six snowbound structures.", &outpost, ([22, 34, 58], [60, 80, 120])));
    let index_file = site.join("index.json");
    std::fs::write(&index_file, serde_json::to_vec(&serde_json::json!({"format": 1, "generated": "2026-12-04T12:00:00Z", "packages": packages})).unwrap()).unwrap();
    let index = massif_packages::Index::parse(&std::fs::read(&index_file).unwrap()).unwrap();
    let root = temp("panels-root");
    let mut store = massif_packages::Store::open(root.clone()).unwrap();
    let running = massif_core::package::parse_version("1.4.0").unwrap();
    for p in &index.packages {
        let plan = store.plan(&index, &p.id, None, &running).unwrap();
        store.install(&plan, &index_file.to_string_lossy(), &mut |_| {}).unwrap();
    }
    crate::workshop::refresh_installed(&store);
    crate::structure_tool::refresh_list();

    let mut h = harness_sized(vec2(560.0, 1200.0));
    // The panel of `kind` alone in the window, to render it.
    let only = |h: &mut H, kind: EditorKind| {
        h.state_mut().layout.current_mut().maximized = None;
        h.state_mut().show_editor(kind);
        h.run_steps(3);
        let areas: Vec<(crate::layout::AreaId, egui::Rect)> = h.ctx.data(|d| d.get_temp(egui::Id::unique("massif areas"))).unwrap_or_default();
        let id = areas.into_iter().map(|a| a.0).find(|id| h.state().layout.current().editor_of(*id) == Some(kind)).expect("the panel shown");
        h.state_mut().layout.current_mut().maximized = Some(id);
        h.run_steps(5);
    };
    let shot = |h: &mut H, name: &str| {
        if let Some(dir) = std::env::var_os("MASSIF_SNAPSHOT_DIR").map(PathBuf::from) {
            std::fs::create_dir_all(&dir).unwrap();
            h.render().unwrap().save(dir.join(format!("{name}.png"))).unwrap();
        }
    };
    // The brush packs: a section each in the one Brushes panel.
    {
        let s = h.state_mut();
        s.brushes = crate::brushes::BrushLibrary::new(None, crate::workshop::brush_dirs());
        s.brushes.load_now();
    }
    only(&mut h, EditorKind::Brushes);
    for name in ["MESA & BADLANDS", "VOLCANIC", "WINTER", "MOUNTAINS", "BASIC"] {
        assert!(h.query_all_by_label_contains(name).next().is_some(), "the section {name}");
    }
    assert_eq!(h.state().brushes.groups.len(), 4);
    shot(&mut h, "brushes-panel");

    // The packs first: the order chosen holds across a restart.
    let keys: Vec<String> = {
        let s = h.state();
        let mut keys = vec!["basic".to_owned(), "more".to_owned()];
        keys.extend(massif_core::stamps::Family::ALL.iter().map(|f| format!("stamps:{}", f.label())));
        keys.extend(s.brushes.groups.iter().map(|g| format!("dir:{}", g.dir.display())));
        keys
    };
    {
        let s = h.state_mut();
        let shown = s.tools.brush_sections.arrange(&keys);
        let last = shown.len() - 1;
        s.tools.brush_sections.move_to(&shown, last, 0);
        s.tools.brush_sections.toggle("basic");
    }
    let saved = serde_json::to_string(&h.state().tools).unwrap();
    let again: crate::tools::ToolState = serde_json::from_str(&saved).unwrap();
    assert_eq!(again.brush_sections, h.state().tools.brush_sections);
    assert_eq!(again.brush_sections.arrange(&keys)[0], *keys.last().unwrap());
    assert!(!again.brush_sections.is_open("basic"));
    h.run_steps(5);
    shot(&mut h, "brushes-panel-reordered");

    // Hidden in the Asset Library: out of the Brushes panel, still in the
    // library.
    {
        let s = h.state_mut();
        let mesa = s.brushes.groups.iter().find(|g| g.name == "Mesa & Badlands").expect("the Mesa pack").dir.clone();
        s.tools.brush_sections.toggle_hidden(&format!("dir:{}", mesa.display()));
    }
    h.run_steps(5);
    assert!(h.query_all_by_label_contains("MESA & BADLANDS").next().is_none(), "hidden from the Brushes panel");
    h.state_mut().tools.library_tab = crate::asset_library::Tab::Brushes;
    only(&mut h, EditorKind::AssetLibrary);
    assert!(h.query_all_by_label_contains("MESA & BADLANDS").next().is_some(), "listed in the library");
    assert!(h.query_all_by_label_contains("Workshop · Mesa & Badlands").next().is_some());
    shot(&mut h, "asset-library-brushes");

    // Winter Outpost: its six structures in the Structure tool's list.
    let list = crate::structure_tool::list_sections();
    let outpost = list.iter().find(|s| s.key == "pkg:massif.winter-outpost").expect("Winter Outpost's section");
    assert_eq!(outpost.title, "Winter Outpost");
    assert_eq!(outpost.files.len(), 6);
    let names: Vec<String> = outpost.files.iter().map(|f| crate::structure_tool::schematic_name(f)).collect();
    assert!(names.contains(&"Trapper's cabin".to_owned()), "{names:?}");
    let cabin = outpost.files.iter().find(|f| f.ends_with("trapper-cabin.schem")).unwrap().clone();
    {
        let s = h.state_mut();
        s.tools.tool = crate::tools::Tool::Structure;
        s.tools.structure.village = false;
        s.tools.structure.schematic = Some(cabin);
        s.tools.structure.turn = Some(1);
        // Winter Outpost first, as the user may put it.
        let keys: Vec<String> = list.iter().map(|l| l.key.clone()).collect();
        let shown = s.tools.structure_sections.arrange(&keys);
        let at = shown.iter().position(|k| k == "pkg:massif.winter-outpost").unwrap();
        s.tools.structure_sections.move_to(&shown, at, 0);
    }
    only(&mut h, EditorKind::ToolSettings);
    assert!(h.query_all_by_label_contains("WINTER OUTPOST").next().is_some());
    assert!(h.query_all_by_label_contains("Watchtower").next().is_some());
    shot(&mut h, "structure-tool-list");
    h.state_mut().tools.library_tab = crate::asset_library::Tab::Structures;
    only(&mut h, EditorKind::AssetLibrary);
    assert!(h.query_all_by_label_contains("Trapper's cabin").next().is_some());
    shot(&mut h, "asset-library-structures");
    only(&mut h, EditorKind::ToolSettings);

    // A click places it, as the game's structures are.
    {
        let s = h.state_mut();
        let feedback = crate::structure_tool::click(&mut s.doc, &mut s.tools, 40, 40, false);
        assert!(feedback.is_some());
    }
    for _ in 0..600 {
        h.step();
        if !h.state().doc.dimension().structures.is_empty() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    let placed = &h.state().doc.dimension().structures;
    assert_eq!(placed.len(), 1, "the cabin placed");
    assert_eq!(placed[0].name, "Trapper's cabin");
    assert!(matches!(crate::structure_tool::recipe_of(&placed[0]), Some(massif_structures::placed::Recipe::Schematic { .. })));
    // Turned a quarter: 7 across, 9 long.
    assert_eq!((placed[0].max[0] - placed[0].min[0] + 1, placed[0].max[2] - placed[0].min[2] + 1), (7, 9));
    let _ = std::fs::remove_dir_all(root);
    let _ = std::fs::remove_dir_all(site);
}

/// The composites installed from the Workshop have a category of their
/// own in the Node Library, Custom nodes, by pack, beside Massif's
/// Composites; the Asset Library's Nodes tab orders, hides and renames
/// those packs, and opens a composite on the Terrain side. Renders both
/// with MASSIF_SNAPSHOT_DIR.
#[test]
fn custom_nodes_have_a_category_of_their_own() {
    use crate::layout::EditorKind;
    let site = temp("nodes-site");
    let shipped = massif_terrain::components::offered();
    let composite = |label: &str, summary: &str, from: usize| {
        let mut c = shipped[from % shipped.len()].2.clone();
        c.label = label.to_owned();
        c.summary = summary.to_owned();
        serde_json::to_vec(&c).unwrap()
    };
    let winter = [("composites/snowfield.json", composite("Snowfield", "Snow where the land is flat and high.", 0)), ("composites/frost-tint.json", composite("Frost tint", "A cold tint over the slopes.", 1))];
    let caldera = [("composites/caldera.json", composite("Caldera", "A volcano's sunken crater.", 2))];
    let winter: Vec<(&str, Vec<u8>)> = winter.iter().map(|(p, b)| (*p, b.clone())).collect();
    let caldera: Vec<(&str, Vec<u8>)> = caldera.iter().map(|(p, b)| (*p, b.clone())).collect();
    let packages = vec![
        publish(&site, "massif.winter-colours", "Winter Colours", "graph-template", "Winter's colours, as nodes.", &winter, ([200, 210, 230], [90, 110, 150])),
        publish(&site, "massif.caldera", "Caldera", "graph-template", "A caldera, as a node.", &caldera, ([60, 30, 20], [180, 80, 40])),
    ];
    let index_file = site.join("index.json");
    std::fs::write(&index_file, serde_json::to_vec(&serde_json::json!({"format": 1, "generated": "2026-12-04T12:00:00Z", "packages": packages})).unwrap()).unwrap();
    let index = massif_packages::Index::parse(&std::fs::read(&index_file).unwrap()).unwrap();
    let root = temp("nodes-root");
    let mut store = massif_packages::Store::open(root.clone()).unwrap();
    let running = massif_core::package::parse_version("1.4.0").unwrap();
    for p in &index.packages {
        let plan = store.plan(&index, &p.id, None, &running).unwrap();
        store.install(&plan, &index_file.to_string_lossy(), &mut |_| {}).unwrap();
    }
    crate::workshop::refresh_installed(&store);
    assert_eq!(crate::workshop::composites().len(), 3);

    let mut h = harness_sized(vec2(560.0, 1200.0));
    let only = |h: &mut H, kind: EditorKind| {
        h.state_mut().layout.current_mut().maximized = None;
        h.state_mut().show_editor(kind);
        h.run_steps(3);
        let areas: Vec<(crate::layout::AreaId, egui::Rect)> = h.ctx.data(|d| d.get_temp(egui::Id::unique("massif areas"))).unwrap_or_default();
        let id = areas.into_iter().map(|a| a.0).find(|id| h.state().layout.current().editor_of(*id) == Some(kind)).expect("the panel shown");
        h.state_mut().layout.current_mut().maximized = Some(id);
        h.run_steps(5);
    };
    let shot = |h: &mut H, name: &str| {
        if let Some(dir) = std::env::var_os("MASSIF_SNAPSHOT_DIR").map(PathBuf::from) {
            std::fs::create_dir_all(&dir).unwrap();
            h.render().unwrap().save(dir.join(format!("{name}.png"))).unwrap();
        }
    };
    let count = |h: &H, text: &str| h.query_all_by_label_contains(text).count();

    // The Node Library: Custom nodes, a pack each; none among Composites.
    h.state_mut().layout.show_side(crate::layout::Side::Terrain);
    h.run_steps(3);
    only(&mut h, EditorKind::GenLibrary);
    // (The library is painted: what it lists is checked on its data.)
    {
        let p = h.state().terrain_panel.as_ref().expect("the Terrain panel");
        let groups = crate::terrain::library::custom_groups(&p.graph);
        let titles: Vec<&str> = groups.iter().map(|g| g.title.as_str()).collect();
        assert_eq!(titles, ["Caldera", "Winter Colours"]);
        assert_eq!(groups[1].nodes.len(), 2);
        assert!(groups[0].nodes[0].picture.is_some(), "the pack's picture");
        let all = crate::terrain::canvas::entries(&p.graph);
        let snow = all.iter().find(|e| e.label == "Snowfield").expect("Snowfield offered");
        assert!(groups.iter().any(|g| g.nodes.iter().any(|n| n.kind == snow.id)), "Snowfield among the custom nodes, so not among Composites");
    }
    shot(&mut h, "node-library");

    // Arranged in the Asset Library: Caldera hidden, Winter Colours renamed.
    {
        let t = &mut h.state_mut().tools;
        t.node_sections.toggle_hidden("pkg:massif.caldera");
        t.node_sections.names.insert("pkg:massif.winter-colours".into(), "My winter nodes".into());
    }
    h.run_steps(5);
    shot(&mut h, "node-library-arranged");
    h.state_mut().tools.library_tab = crate::asset_library::Tab::Nodes;
    only(&mut h, EditorKind::AssetLibrary);
    assert!(count(&h, "Workshop · Caldera") == 1 && count(&h, "Snowfield") == 1, "the library lists every pack");
    shot(&mut h, "asset-library-nodes");

    // Open: the composite added to the graph and opened.
    h.get_all_by_label("Open").next().expect("an Open button").click();
    h.run_steps(5);
    assert_eq!(h.state().layout.side(), crate::layout::Side::Terrain);
    let p = h.state().terrain_panel.as_ref().unwrap();
    assert_eq!(p.outer.len(), 1, "a composite open");
    let _ = std::fs::remove_dir_all(root);
    let _ = std::fs::remove_dir_all(site);
}

/// A SatMap palette of a package shows in the Node Library under its
/// package as "SatMap → name", and adding it adds a plain SatMap set to it
/// (colours, blocks, Shift) as one step to undo, not a composite. Renders
/// `node-library-palettes-before` (the palettes shipped as composites, as
/// Winter Colours 1.1.0 did) and `-after` with MASSIF_SNAPSHOT_DIR.
#[test]
fn package_palettes_are_satmap_entries() {
    use crate::layout::EditorKind;
    let site = temp("palettes-site");
    let palette = |label: &str, shift: f64| serde_json::to_vec(&serde_json::json!({
        "label": label, "help": "Snow from a third of the height up.",
        "ground": [{"at": 0.0, "color": "#56634a"}, {"at": 0.5, "color": "#8d8c87"}, {"at": 1.0, "color": "#fbfdfd"}],
        "rock": [{"at": 0.0, "color": "#b9b9b6"}, {"at": 1.0, "color": "#dededa"}],
        "sediment": "#8d8c87", "gully": "#3b3e42", "blocks": "dolomites", "shift": shift
    })).unwrap();
    // As Winter Colours 1.1.0 shipped them: a composite each.
    let shipped = massif_terrain::components::offered();
    let as_composite = |label: &str| {
        let mut c = shipped[0].2.clone();
        c.label = label.to_owned();
        serde_json::to_vec(&c).unwrap()
    };
    let shot = |h: &mut H, name: &str| {
        if let Some(dir) = std::env::var_os("MASSIF_SNAPSHOT_DIR").map(PathBuf::from) {
            std::fs::create_dir_all(&dir).unwrap();
            h.render().unwrap().save(dir.join(format!("{name}.png"))).unwrap();
        }
    };
    for (tag, files) in [
        ("before", vec![("composites/snowfield.json", as_composite("Snowfield")), ("composites/taiga-night.json", as_composite("Taiga Night"))]),
        ("after", vec![("palettes/snowfield.json", palette("Snowfield", -0.42)), ("palettes/taiga-night.json", palette("Taiga Night", -0.04))]),
    ] {
        let site = site.join(tag);
        std::fs::create_dir_all(&site).unwrap();
        let files: Vec<(&str, Vec<u8>)> = files.iter().map(|(p, b)| (*p, b.clone())).collect();
        let packages = vec![publish(&site, "massif.winter-colours", "Winter Colours", "graph-template", "Winter's colours.", &files, ([200, 210, 230], [90, 110, 150]))];
        let index_file = site.join("index.json");
        std::fs::write(&index_file, serde_json::to_vec(&serde_json::json!({"format": 1, "generated": "2026-12-04T12:00:00Z", "packages": packages})).unwrap()).unwrap();
        let index = massif_packages::Index::parse(&std::fs::read(&index_file).unwrap()).unwrap();
        let root = temp(&format!("palettes-root-{tag}"));
        let mut store = massif_packages::Store::open(root.clone()).unwrap();
        let running = massif_core::package::parse_version("1.4.0").unwrap();
        let plan = store.plan(&index, &index.packages[0].id, None, &running).unwrap();
        store.install(&plan, &index_file.to_string_lossy(), &mut |_| {}).unwrap();
        crate::workshop::refresh_installed(&store);

        let mut h = harness_sized(vec2(560.0, 900.0));
        h.state_mut().layout.show_side(crate::layout::Side::Terrain);
        h.run_steps(3);
        h.state_mut().show_editor(EditorKind::GenLibrary);
        h.run_steps(3);
        let areas: Vec<(crate::layout::AreaId, egui::Rect)> = h.ctx.data(|d| d.get_temp(egui::Id::unique("massif areas"))).unwrap_or_default();
        let id = areas.into_iter().map(|a| a.0).find(|id| h.state().layout.current().editor_of(*id) == Some(EditorKind::GenLibrary)).expect("the library shown");
        h.state_mut().layout.current_mut().maximized = Some(id);
        h.run_steps(5);
        shot(&mut h, &format!("node-library-palettes-{tag}"));
        if tag == "before" {
            continue;
        }
        let p = h.state_mut().terrain_panel.as_mut().expect("the Terrain panel");
        let groups = crate::terrain::library::custom_groups(&p.graph);
        let labels: Vec<&str> = groups.iter().filter(|g| g.title == "Winter Colours").flat_map(|g| g.nodes.iter().map(|n| n.label.as_str())).collect();
        assert_eq!(labels, ["SatMap → Snowfield", "SatMap → Taiga Night"], "the palettes under their package");
        let entry = crate::terrain::canvas::entries(&p.graph).into_iter().find(|e| e.label == "SatMap → Snowfield").expect("offered by the search too");
        // A map whose Map Output takes its Height from a noise.
        let noise = p.add_node("noise.fbm", [-300.0, 0.0]);
        let out = p.active_output().expect("a Map Output");
        p.connect(&noise, 0, &out, "height");
        let before = p.graph.nodes.len();
        let id = p.add_kind(&entry.id, [0.0, 0.0]).expect("added");
        let n = &p.graph.nodes[&id];
        assert!(n.kind.starts_with("color.satmap"), "a plain SatMap, not a composite: {}", n.kind);
        assert!(p.graph.components.is_empty(), "no composite copied in");
        assert_eq!(n.params["palette"], "custom");
        assert_eq!(n.params["blocks"], "dolomites");
        assert_eq!(n.params["shift"], -0.42);
        assert_eq!(n.inputs.get("height"), p.graph.nodes[&out].inputs.get("height"), "its Height wired as the Map Output's");
        let (_, diags) = massif_terrain::compile::compile(&p.graph, massif_terrain::space::Space::new(1024), 256);
        assert!(diags.iter().all(|d| !d.path.starts_with(&format!("nodes.{id}"))), "the SatMap evaluates: {diags:?}");
        p.undo();
        assert!(!p.graph.nodes.contains_key(&id) && p.graph.nodes.len() < before + 1, "undone");
        let _ = std::fs::remove_dir_all(root);
    }
    let _ = std::fs::remove_dir_all(site);
}

/// Installs Fjords (the Fjord composite and four palettes) and Winter
/// Colours (three palettes alone); returns the site and the store's root.
fn install_palette_packs(tag: &str) -> (PathBuf, PathBuf) {
    let site = temp(&format!("{tag}-site"));
    let palette = |label: &str, ground: [&str; 3]| serde_json::to_vec(&serde_json::json!({
        "label": label, "help": "A palette.",
        "ground": [{"at": 0.0, "color": ground[0]}, {"at": 0.5, "color": ground[1]}, {"at": 1.0, "color": ground[2]}],
        "rock": [{"at": 0.0, "color": "#b9b9b6"}, {"at": 1.0, "color": "#dededa"}],
        "sediment": "#8d8c87", "gully": "#3b3e42"
    })).unwrap();
    let mut composite = massif_terrain::components::offered()[0].2.clone();
    composite.label = "Fjord".into();
    let fjords: Vec<(&str, Vec<u8>)> = vec![
        ("composites/fjord.json", serde_json::to_vec(&composite).unwrap()),
        ("palettes/norway.json", palette("Norway", ["#3f5a3a", "#6f7d6a", "#e8eef0"])),
        ("palettes/iceland.json", palette("Iceland", ["#4a4f45", "#7a7b70", "#f4f6f6"])),
        ("palettes/patagonia.json", palette("Patagonia", ["#5d6b3c", "#9a8f6b", "#f0f2f2"])),
        ("palettes/alaska.json", palette("Alaska", ["#2f4a3a", "#6b7466", "#fbfdfd"])),
    ];
    let winter: Vec<(&str, Vec<u8>)> = vec![
        ("palettes/snowfield.json", palette("Snowfield", ["#56634a", "#8d8c87", "#fbfdfd"])),
        ("palettes/taiga-night.json", palette("Taiga Night", ["#1f2d2a", "#3d4a52", "#c9d4e0"])),
        ("palettes/frost.json", palette("Frost", ["#7a8c9a", "#b6c4cf", "#ffffff"])),
    ];
    let packages = vec![
        publish(&site, "massif.fjords", "Fjords", "graph-template", "Fjords.", &fjords, ([60, 90, 120], [30, 40, 60])),
        publish(&site, "massif.winter-colours", "Winter Colours", "graph-template", "Winter's colours.", &winter, ([200, 210, 230], [90, 110, 150])),
    ];
    let index_file = site.join("index.json");
    std::fs::write(&index_file, serde_json::to_vec(&serde_json::json!({"format": 1, "generated": "2026-12-05T12:00:00Z", "packages": packages})).unwrap()).unwrap();
    let index = massif_packages::Index::parse(&std::fs::read(&index_file).unwrap()).unwrap();
    let root = temp(&format!("{tag}-root"));
    let mut store = massif_packages::Store::open(root.clone()).unwrap();
    let running = massif_core::package::parse_version("1.4.0").unwrap();
    for i in 0..2 {
        let plan = store.plan(&index, &index.packages[i].id, None, &running).unwrap();
        store.install(&plan, &index_file.to_string_lossy(), &mut |_| {}).unwrap();
    }
    crate::workshop::refresh_installed(&store);
    (site, root)
}

/// A palette's card in Asset Library › Nodes shows the palette: a patch of
/// relief it colours, not the composites' icon. Renders
/// asset-library-palettes with MASSIF_SNAPSHOT_DIR.
#[test]
fn palette_cards_show_their_relief() {
    use crate::layout::EditorKind;
    let (site, root) = install_palette_packs("palette-cards");
    let mut h = harness_sized(vec2(900.0, 700.0));
    h.state_mut().layout.show_side(crate::layout::Side::Terrain);
    h.run_steps(3);
    h.state_mut().tools.library_tab = crate::asset_library::Tab::Nodes;
    h.state_mut().show_editor(EditorKind::AssetLibrary);
    h.run_steps(3);
    let areas: Vec<(crate::layout::AreaId, egui::Rect)> = h.ctx.data(|d| d.get_temp(egui::Id::unique("massif areas"))).unwrap_or_default();
    let id = areas.into_iter().map(|a| a.0).find(|id| h.state().layout.current().editor_of(*id) == Some(EditorKind::AssetLibrary)).expect("the library shown");
    h.state_mut().layout.current_mut().maximized = Some(id);
    h.run_steps(6);
    let pictures = crate::workshop::palettes().iter().filter(|q| h.ctx.data(|d| d.get_temp::<Option<egui::TextureHandle>>(egui::Id::unique(("palette picture", q.library_id().as_str())))).flatten().is_some()).count();
    assert_eq!(pictures, 7, "every palette's card has its picture");
    if let Some(dir) = std::env::var_os("MASSIF_SNAPSHOT_DIR").map(PathBuf::from) {
        std::fs::create_dir_all(&dir).unwrap();
        h.render().unwrap().save(dir.join("asset-library-palettes.png")).unwrap();
    }
    let _ = std::fs::remove_dir_all(root);
    let _ = std::fs::remove_dir_all(site);
}

/// Asset Library › Structures pictures each structure, the game's and the
/// schematics', from its blocks with the game's textures, made off the
/// interface's thread: the cards show their icon until then. With the game
/// installed (render asset-library-structure-pictures with
/// MASSIF_SNAPSHOT_DIR; skipped otherwise).
#[test]
fn structure_cards_show_their_picture() {
    use crate::layout::EditorKind;
    let Some(dir) = std::env::var_os("MASSIF_SNAPSHOT_DIR").map(PathBuf::from) else { return };
    let Some(jar) = massif_assets::find_jars().into_iter().next() else { return };
    let mut h = harness_sized(vec2(1000.0, 1700.0));
    h.state_mut().tools.structure.rt.set_library(std::sync::Arc::new(massif_structures::Library::open(&jar.path, &jar.version, &[]).unwrap()));
    h.state_mut().blocks.catalogue = massif_assets::load(&jar.path, &jar.version).ok().map(std::sync::Arc::new);
    h.state_mut().tools.library_tab = crate::asset_library::Tab::Structures;
    h.state_mut().show_editor(EditorKind::AssetLibrary);
    h.run_steps(3);
    let areas: Vec<(crate::layout::AreaId, egui::Rect)> = h.ctx.data(|d| d.get_temp(egui::Id::unique("massif areas"))).unwrap_or_default();
    let id = areas.into_iter().map(|a| a.0).find(|id| h.state().layout.current().editor_of(*id) == Some(EditorKind::AssetLibrary)).expect("the library shown");
    h.state_mut().layout.current_mut().maximized = Some(id);
    let t0 = std::time::Instant::now();
    h.run_steps(3);
    while !crate::structure_pictures::idle() && t0.elapsed().as_secs() < 120 {
        h.step();
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    eprintln!("pictures made in {:?}", t0.elapsed());
    h.run_steps(4);
    std::fs::create_dir_all(&dir).unwrap();
    h.render().unwrap().save(dir.join("asset-library-structure-pictures.png")).unwrap();
}

/// The Node Library shows each pack as one fold, closed until opened;
/// opened, its node and its palettes, each palette with its colours, adding
/// a SatMap; a search finds a palette and opens its pack. Renders
/// node-library-folds-closed, -open and -search with MASSIF_SNAPSHOT_DIR.
#[test]
fn package_palettes_fold_under_their_node() {
    use crate::layout::EditorKind;
    use egui_kittest::kittest::Queryable;
    let (site, root) = install_palette_packs("folds");
    let shot = |h: &mut H, name: &str| {
        if let Some(dir) = std::env::var_os("MASSIF_SNAPSHOT_DIR").map(PathBuf::from) {
            std::fs::create_dir_all(&dir).unwrap();
            h.render().unwrap().save(dir.join(format!("{name}.png"))).unwrap();
        }
    };
    let mut h = harness_sized(vec2(420.0, 700.0));
    h.state_mut().layout.show_side(crate::layout::Side::Terrain);
    h.run_steps(3);
    h.state_mut().show_editor(EditorKind::GenLibrary);
    h.run_steps(3);
    let areas: Vec<(crate::layout::AreaId, egui::Rect)> = h.ctx.data(|d| d.get_temp(egui::Id::unique("massif areas"))).unwrap_or_default();
    let id = areas.into_iter().map(|a| a.0).find(|id| h.state().layout.current().editor_of(*id) == Some(EditorKind::GenLibrary)).expect("the library shown");
    h.state_mut().layout.current_mut().maximized = Some(id);
    h.run_steps(5);
    shot(&mut h, "node-library-folds-closed");
    assert!(h.query_by_label("Fjords").is_some() && h.query_by_label("Winter Colours").is_some(), "a fold a pack");
    assert!(h.query_by_label("Fjord").is_none() && h.query_by_label("Norway").is_none() && h.query_by_label("Snowfield").is_none(), "closed at first");
    h.get_by_label("Fjords").click();
    h.run_steps(3);
    shot(&mut h, "node-library-folds-open");
    assert!(["Fjord", "Norway", "Iceland", "Patagonia", "Alaska"].iter().all(|n| h.query_by_label(n).is_some()), "opened, its node and its palettes");
    assert!(h.query_by_label("Snowfield").is_none(), "the other pack stays closed");
    // A palette inside the fold adds a SatMap with it.
    let before = h.state().terrain_panel.as_ref().unwrap().graph.nodes.len();
    h.get_by_label("Norway").click();
    h.run_steps(3);
    let g = &h.state().terrain_panel.as_ref().unwrap().graph;
    assert_eq!(g.nodes.len(), before + 1, "added from inside the fold");
    assert!(g.nodes.values().any(|n| n.kind.starts_with("color.satmap") && n.params.get("palette").is_some_and(|v| v == "custom")), "a SatMap with the palette");
    // A search finds a palette of a closed fold, and opens it.
    h.state_mut().terrain_panel.as_mut().unwrap().library_query = "Taiga".into();
    h.run_steps(3);
    shot(&mut h, "node-library-folds-search");
    assert!(h.query_by_label("SatMap → Taiga Night").is_some(), "found");
    h.state_mut().terrain_panel.as_mut().unwrap().library_query.clear();
    h.run_steps(3);
    assert!(h.query_by_label("Snowfield").is_some(), "its fold open once the search is cleared");
    let _ = std::fs::remove_dir_all(root);
    let _ = std::fs::remove_dir_all(site);
}

/// The Workshop in the light and the dark theme over the live index: the
/// cards, then Northern Woods' page with its trees' carousel and its
/// README's table. PNGs in MASSIF_SNAPSHOT_DIR; runs with
/// MASSIF_WORKSHOP_LIVE=1 (it reaches the network).
#[test]
fn workshop_themes_render() {
    let (Some(dir), Some(_)) = (std::env::var_os("MASSIF_SNAPSHOT_DIR").map(PathBuf::from), std::env::var_os("MASSIF_WORKSHOP_LIVE")) else {
        return;
    };
    for (theme, name) in [(ThemeChoice::Light, "light"), (ThemeChoice::Dark, "dark")] {
        let root = temp(&format!("themes-{name}"));
        let mut h = harness_sized(vec2(1440.0, 900.0));
        h.state_mut().settings.theme = theme;
        let settle = |h: &mut H, n: usize| {
            for _ in 0..n {
                h.step();
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
        };
        {
            let ctx = h.ctx.clone();
            let s = h.state_mut();
            s.workshop.open_at(Some(root.clone()), "");
            s.workshop.refresh(&ctx);
        }
        wait(&mut h, |s| s.workshop.has_index());
        let ctx = h.ctx.clone();
        h.state_mut().command(&ctx, crate::menu::Command::Workshop);
        settle(&mut h, 300);
        h.render().unwrap().save(dir.join(format!("workshop-cards-{name}.png"))).unwrap();
        // A tree pack's sheet in its popover; the brush, extension and
        // node-graph cards.
        h.get_by_label("Northern Woods").hover();
        settle(&mut h, 200);
        h.render().unwrap().save(dir.join(format!("workshop-hover-{name}.png"))).unwrap();
        h.event(egui::Event::PointerGone);
        for (kind, tag) in [(Kind::BrushPack, "brushes"), (Kind::Extension, "extensions"), (Kind::GraphTemplate, "graphs")] {
            h.state_mut().workshop.kind = Some(kind);
            settle(&mut h, 200);
            h.render().unwrap().save(dir.join(format!("workshop-{tag}-{name}.png"))).unwrap();
        }
        h.state_mut().workshop.kind = None;
        h.state_mut().workshop.page = Some(Id::parse("massif.northern-woods").unwrap());
        settle(&mut h, 400);
        h.render().unwrap().save(dir.join(format!("workshop-trees-{name}.png"))).unwrap();
        h.query_all_by_label_contains("What it is").next().expect("the README's table").scroll_to_me();
        settle(&mut h, 10);
        h.render().unwrap().save(dir.join(format!("workshop-table-{name}.png"))).unwrap();
        // A graph's page: its pictures fill a frame of their own ratio.
        h.state_mut().workshop.page = Some(Id::parse("massif.caldera").unwrap());
        settle(&mut h, 400);
        h.render().unwrap().save(dir.join(format!("workshop-caldera-{name}.png"))).unwrap();
        let _ = std::fs::remove_dir_all(root);
    }
}
