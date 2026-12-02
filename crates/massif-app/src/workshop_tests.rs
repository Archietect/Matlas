//! The Workshop window over a local index of three packages (brushes, a
//! node graph, a village pack): browse,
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
        .wgpu()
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
    let manifest = format!(r#"{{"format":1,"id":"{id}","name":"{name}","version":"1.0.0","kind":"{kind}","summary":"{summary}","authors":[{{"name":"Massif","github":"M-U-C-K-A"}}],"licence":"CC0-1.0","massif":">=1.4.0","tags":["christmas","winter"],"previews":["previews/1.png"]}}"#);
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
        "id": id, "name": name, "summary": summary, "kind": kind, "authors": [{"name": "Massif"}], "licence": "CC0-1.0", "tags": ["christmas", "winter"],
        "latest": "1.0.0", "official": true,
        "versions": [{"version": "1.0.0", "name": name, "summary": summary, "massif": ">=1.4.0", "url": file, "sha256": massif_packages::sha256_hex(&zip), "size": zip.len(),
            "previews": [format!("{id}.png")], "readme": format!("{id}.md")}]
    })
}

/// The three Christmas packages in a local index; its file.
fn site() -> PathBuf {
    let site = temp("site");
    let brush = picture(256, 256, [0, 0, 0], [40, 40, 40]);
    let mut stall = Vec::new();
    {
        // A structure file's gzip header is enough for the check.
        use std::io::Write;
        let mut g = flate2::write::GzEncoder::new(&mut stall, flate2::Compression::default());
        g.write_all(&[10, 0, 0, 0]).unwrap();
        g.finish().unwrap();
    }
    let packages = vec![
        publish(&site, "massif.christmas-brushes", "Christmas Brushes", "brush-pack", "A snowflake, a star, a fir tree and a snow drift to paint and sculpt with.", &[("brushes/snowflake.png", brush.clone()), ("brushes/star.png", brush)], ([22, 34, 58], [60, 80, 120])),
        publish(&site, "massif.winter-range", "Winter Range", "graph-template", "A snowy range with glacial troughs, to start a winter map from.", &[("graphs/winter-range.terrain.json", GRAPH.as_bytes().to_vec())], ([86, 99, 74], [217, 222, 227])),
        publish(&site, "massif.christmas-market", "Christmas Market", "village-pack", "Striped market stalls, lampposts and a decorated tree round the square of a winter village.", &[("village/Christmas Market/market/stall_red.nbt", stall)], ([150, 28, 36], [90, 20, 26])),
    ];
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
    assert!(h.query_all_by_label_contains("Christmas Brushes").next().is_some());

    // Install the brushes: a click, a download, the folder in place.
    h.get_all_by_label("Install").next().expect("an Install button").click();
    wait(&mut h, |_| !crate::workshop::installed(Kind::BrushPack).is_empty());
    assert!(root.join("massif.christmas-brushes/1.0.0/brushes/snowflake.png").is_file());
    assert_eq!(crate::workshop::brush_dirs().len(), 1);
    h.run_steps(10);
    save(&mut h, "workshop-installed-card");

    // The village pack: its theme becomes a pack the village brush reads.
    h.state_mut().workshop.page = Some(Id::parse("massif.christmas-market").unwrap());
    h.run_steps(30);
    save(&mut h, "workshop-page");
    h.get_all_by_label("Install").next().expect("the page's Install").click();
    wait(&mut h, |_| !crate::workshop::village_dirs().is_empty());
    assert!(crate::workshop::village_dirs()[0].ends_with("Christmas Market"));
    assert!(h.state().tools.village.all_packs().iter().any(|p| p.ends_with("Christmas Market")));

    // Installed.
    {
        let s = h.state_mut();
        s.workshop.page = None;
        s.workshop.section = crate::workshop::Section::Installed;
    }
    h.run_steps(20);
    save(&mut h, "workshop-installed");
    assert!(h.query_all_by_label_contains("Christmas Market").next().is_some());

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
    h.state_mut().workshop.remove_now(&Id::parse("massif.christmas-brushes").unwrap());
    h.run_steps(3);
    assert!(crate::workshop::installed(Kind::BrushPack).is_empty());
    assert!(!root.join("massif.christmas-brushes").exists());
    let _ = std::fs::remove_dir_all(root);
    let _ = std::fs::remove_dir_all(index.parent().unwrap());
}

fn h_index_read(s: &MassifApp) -> bool {
    s.workshop.has_index()
}

/// The Workshop over the community's live index (or MASSIF_PACKAGE_INDEX),
/// for screenshots: the top bar, Browse, a page, Installed, the installed
/// brushes in the brushes panel. Runs with MASSIF_SNAPSHOT_DIR and
/// MASSIF_WORKSHOP_LIVE=1 (it reaches the network).
#[test]
fn workshop_live_renders() {
    let (Some(dir), Some(_)) = (std::env::var_os("MASSIF_SNAPSHOT_DIR").map(PathBuf::from), std::env::var_os("MASSIF_WORKSHOP_LIVE")) else {
        return;
    };
    let root = temp("live");
    let mut h = harness_sized(vec2(1440.0, 900.0));
    {
        let ctx = h.ctx.clone();
        let s = h.state_mut();
        s.workshop.open_at(Some(root.clone()), "");
        s.workshop.refresh(&ctx);
    }
    wait(&mut h, |s| s.workshop.has_index());
    h.run_steps(10);
    // The top bar, its right end.
    let shot = h.render().unwrap();
    let (w, ppp) = (shot.width(), h.ctx.pixels_per_point());
    image::imageops::crop_imm(&shot, w - (760.0 * ppp) as u32, 0, (760.0 * ppp) as u32, (56.0 * ppp) as u32).to_image().save(dir.join("workshop-top-bar.png")).unwrap();
    let ctx = h.ctx.clone();
    h.state_mut().command(&ctx, crate::menu::Command::Workshop);
    // The pictures come from the network: give them time.
    for _ in 0..240 {
        h.step();
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    h.render().unwrap().save(dir.join("workshop-browse.png")).unwrap();
    h.state_mut().workshop.page = Some(Id::parse("massif.christmas-brushes").unwrap());
    for _ in 0..240 {
        h.step();
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    h.render().unwrap().save(dir.join("workshop-page.png")).unwrap();
    h.get_all_by_label("Install").next().expect("Install").click();
    wait(&mut h, |_| !crate::workshop::installed(Kind::BrushPack).is_empty());
    {
        let s = h.state_mut();
        s.workshop.page = None;
        s.workshop.section = crate::workshop::Section::Installed;
    }
    for _ in 0..120 {
        h.step();
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    h.render().unwrap().save(dir.join("workshop-installed.png")).unwrap();
    // The brushes, in their panel, after the window closes.
    h.state_mut().dialog = None;
    h.state_mut().brushes = crate::brushes::BrushLibrary::new(None, crate::workshop::brush_dirs());
    h.state_mut().brushes.load_now();
    h.state_mut().show_editor(crate::layout::EditorKind::CustomBrushes);
    h.run_steps(30);
    h.render().unwrap().save(dir.join("workshop-brushes-in-use.png")).unwrap();
    let _ = std::fs::remove_dir_all(root);
}

fn harness_sized(size: egui::Vec2) -> H {
    let mut h = Harness::builder()
        .with_size(size)
        .with_pixels_per_point(std::env::var("MASSIF_SNAPSHOT_PPP").ok().and_then(|s| s.parse().ok()).unwrap_or(1.0))
        .with_step_dt(1.0 / 60.0)
        .with_accessibility_check(false)
        .wgpu()
        .build_eframe(move |cc| {
            theme::install(&cc.egui_ctx);
            let mut app = MassifApp::for_tests(massif_core::generate::generate(&massif_core::generate::GenParams { tiles_x: 4, tiles_z: 4, ..Default::default() }));
            app.settings.theme = ThemeChoice::Dark;
            app
        });
    h.run_steps(5);
    h
}
