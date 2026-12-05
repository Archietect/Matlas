//! Pictures of structures for the Asset Library: each drawn from its own
//! blocks, seen from above at three quarters (isometric, as the game's wiki
//! shows them), every block a cube with the game's textures, its top lit
//! and its sides in shade, on a transparent ground. A block the catalogue
//! has no texture for is drawn in its colour. Made on a thread of their
//! own, one at a time, kept in memory and on disk; the card keeps its icon
//! until the picture is ready.

use massif_assets::Catalogue;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

/// The blocks to draw: where each stands and its state, with a colour for
/// a state the catalogue does not know.
pub struct Voxels {
    pub blocks: Vec<([i32; 3], u16)>,
    pub palette: Vec<String>,
    pub colors: Vec<[u8; 3]>,
}

impl Voxels {
    /// A schematic's blocks (Massif's own structures, a pack's, the user's).
    pub fn of_object(def: &massif_core::objects::ObjectDef) -> Self {
        let [w, h, l] = def.size.map(|v| v as usize);
        let mut blocks = Vec::new();
        for y in 0..h {
            for z in 0..l {
                for x in 0..w {
                    let k = def.blocks.get((y * l + z) * w + x).copied().unwrap_or(0);
                    if k != 0 && !def.palette.get(k as usize).is_none_or(|s| massif_core::objects::is_nothing(s)) {
                        blocks.push(([x as i32, y as i32, z as i32], k));
                    }
                }
            }
        }
        let colors = (0..def.palette.len()).map(|k| def.color(k as u16)).collect();
        Voxels { blocks, palette: def.palette.clone(), colors }
    }

    /// One of the game's structures, assembled on flat land at height 64:
    /// one that stands on the land shows what stands over it (a temple
    /// without its buried rooms), as the land would hide the rest.
    pub fn of_game(s: &massif_core::structures::Structure, kind: &massif_structures::vanilla::Kind) -> Self {
        let mut v = Self::of_structure(s);
        if matches!(kind.height, massif_structures::vanilla::Height::Surface) {
            v.blocks.retain(|(at, _)| at[1] >= 63);
        }
        // A structure of scattered pieces (a village, an outpost and its
        // tents) shows its main piece alone, the one of the most blocks,
        // so that the picture fills its card.
        if matches!(kind.recipe, massif_structures::vanilla::Recipe::Jigsaw(_)) && s.pieces.len() > 1 {
            let inside = |at: &[i32; 3], p: &massif_core::structures::Piece| (0..3).all(|i| at[i] >= p.min[i] && at[i] <= p.max[i]);
            if let Some(main) = s.pieces.iter().max_by_key(|p| v.blocks.iter().filter(|(at, _)| inside(at, p)).count()) {
                v.blocks.retain(|(at, _)| inside(at, main));
            }
        }
        v
    }

    /// A structure the game's files assembled.
    pub fn of_structure(s: &massif_core::structures::Structure) -> Self {
        let mut blocks = Vec::new();
        for sec in &s.sections {
            for &(at, k) in &sec.blocks {
                if s.is_air(k) {
                    continue;
                }
                let (x, y, z) = ((at & 15) as i32, (at >> 8) as i32, ((at >> 4) & 15) as i32);
                blocks.push(([sec.pos[0] * 16 + x, sec.pos[1] * 16 + y, sec.pos[2] * 16 + z], k));
            }
        }
        let colors = (0..s.palette.len()).map(|k| s.color(k as u16)).collect();
        Voxels { blocks, palette: s.palette.clone(), colors }
    }
}

/// The picture of `v`, at most `max` pixels on its longer side: its width,
/// height and RGBA pixels. A block is `s` pixels wide, `s` a multiple of 4
/// (its top a diamond half as high), at most 32.
pub fn render(v: &Voxels, cat: Option<&Catalogue>, max: usize) -> Option<(usize, usize, Vec<u8>)> {
    if v.blocks.is_empty() {
        return None;
    }
    let solid: HashSet<[i32; 3]> = v.blocks.iter().map(|b| b.0).collect();
    // Seen from +x, +y, +z: a block wholly covered there shows nothing.
    let mut shown: Vec<&([i32; 3], u16)> = v.blocks.iter().filter(|([x, y, z], _)| !(solid.contains(&[x + 1, *y, *z]) && solid.contains(&[*x, y + 1, *z]) && solid.contains(&[*x, *y, z + 1]))).collect();
    // The farther first: the nearer draws over them.
    shown.sort_by_key(|([x, y, z], _)| (x + y + z, *y));
    let (mut lo_u, mut hi_u, mut lo_v, mut hi_v) = (i32::MAX, i32::MIN, i32::MAX, i32::MIN);
    for ([x, y, z], _) in &shown {
        // In quarters of a block: across, x − z (two quarters a block);
        // down, x + z (one) less the height (two).
        let (u, w) = (2 * (x - z), (x + z) - 2 * y);
        (lo_u, hi_u, lo_v, hi_v) = (lo_u.min(u), hi_u.max(u), lo_v.min(w), hi_v.max(w));
    }
    // The extent in quarters of a block: a cube spans four across, four down.
    let (qu, qv) = ((hi_u - lo_u + 4) as usize, (hi_v - lo_v + 4) as usize);
    let s = ((max * 4 / qu.max(qv)) / 4 * 4).clamp(4, 32);
    let q = s / 4;
    let (w, h) = (qu * q, qv * q);
    let mut out = vec![0u8; w * h * 4];
    let mut sprites: HashMap<u16, Vec<u8>> = HashMap::new();
    for ([x, y, z], k) in shown {
        let sprite = sprites.entry(*k).or_insert_with(|| sprite(v, *k, cat, s));
        let (u, vv) = (2 * (x - z) - lo_u, (x + z) - 2 * y - lo_v);
        let (ox, oy) = (u as usize * q, vv as usize * q);
        for j in 0..s {
            for i in 0..s {
                let a = sprite[(j * s + i) * 4 + 3];
                if a == 0 {
                    continue;
                }
                let o = ((oy + j) * w + ox + i) * 4;
                let src = &sprite[(j * s + i) * 4..(j * s + i) * 4 + 4];
                if a == 255 {
                    out[o..o + 4].copy_from_slice(src);
                } else {
                    let (fa, ba) = (a as u32, out[o + 3] as u32);
                    for c in 0..3 {
                        out[o + c] = ((src[c] as u32 * fa + out[o + c] as u32 * (255 - fa)) / 255) as u8;
                    }
                    out[o + 3] = (fa + ba * (255 - fa) / 255).min(255) as u8;
                }
            }
        }
    }
    // Larger than asked (a block four pixels at least): made smaller.
    if w > max || h > max {
        let img = image::RgbaImage::from_raw(w as u32, h as u32, out)?;
        let f = max as f32 / w.max(h) as f32;
        let (nw, nh) = (((w as f32 * f).round() as u32).max(1), ((h as f32 * f).round() as u32).max(1));
        let small = image::imageops::resize(&img, nw, nh, image::imageops::FilterType::Triangle);
        return Some((nw as usize, nh as usize, small.into_raw()));
    }
    Some((w, h, out))
}

/// Block `k` as a cube `s` pixels square: the game's textures when the
/// catalogue has them, else its colour, the top lit and the sides shaded.
fn sprite(v: &Voxels, k: u16, cat: Option<&Catalogue>, s: usize) -> Vec<u8> {
    let state = v.palette.get(k as usize).map_or("", String::as_str);
    if let Some(cat) = cat
        && let Some(block) = cat.block(state)
        && (block.top.is_some() || block.side.is_some())
    {
        return massif_assets::cube_icon(cat, block, s);
    }
    let c = v.colors.get(k as usize).copied().unwrap_or([125, 125, 125]);
    flat_cube(c, s)
}

/// A cube of one colour: the top as it is, the left side darker, the right
/// darker still.
fn flat_cube(c: [u8; 3], s: usize) -> Vec<u8> {
    let sf = s as f32;
    let mut out = vec![0u8; s * s * 4];
    let shade = |f: f32| [(c[0] as f32 * f) as u8, (c[1] as f32 * f) as u8, (c[2] as f32 * f) as u8, 255];
    for y in 0..s {
        for x in 0..s {
            let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
            // The top: a diamond from (s/2, 0) to (s/2, s/2).
            let dx = (px - sf / 2.0).abs() / (sf / 2.0);
            let top_edge = sf / 4.0 * dx;
            let bottom_of_top = sf / 2.0 - sf / 4.0 * dx;
            let bottom = sf - sf / 4.0 * dx;
            let colour = if py >= top_edge && py <= bottom_of_top {
                shade(1.0)
            } else if py > bottom_of_top && py <= bottom {
                if px < sf / 2.0 { shade(0.78) } else { shade(0.6) }
            } else {
                continue;
            };
            out[(y * s + x) * 4..(y * s + x) * 4 + 4].copy_from_slice(&colour);
        }
    }
    out
}

/// What to picture: a schematic, or one of the game's structures to
/// assemble from its files.
#[derive(Clone)]
pub enum Subject {
    File(PathBuf),
    Game { kind: &'static massif_structures::vanilla::Kind, library: Arc<massif_structures::Library> },
}

enum State {
    Waiting,
    Done(Option<egui::ColorImage>),
}

struct Queue {
    jobs: Vec<(String, Subject)>,
    state: HashMap<String, State>,
    running: bool,
    catalogue: Option<Arc<Catalogue>>,
}

static QUEUE: Mutex<Option<Queue>> = Mutex::new(None);

/// The longer side of a picture, in pixels.
const SIZE: usize = 256;

/// The picture of `subject` (named `key`, which says when it changes): at
/// once if made, else asked of the thread, `None` until it is ready (and
/// for good when there is nothing to draw).
pub fn picture(ctx: &egui::Context, key: &str, subject: impl FnOnce() -> Option<Subject>, catalogue: Option<Arc<Catalogue>>) -> Option<egui::TextureId> {
    let id = egui::Id::unique(("structure picture", key));
    if let Some(t) = ctx.data(|d| d.get_temp::<egui::TextureHandle>(id)) {
        return Some(t.id());
    }
    let mut q = QUEUE.lock().unwrap_or_else(|e| e.into_inner());
    let q = q.get_or_insert_with(|| Queue { jobs: Vec::new(), state: HashMap::new(), running: false, catalogue: None });
    if q.catalogue.is_none() {
        q.catalogue = catalogue;
    }
    match q.state.get_mut(key) {
        Some(State::Done(img)) => {
            // Given to another context already (a window of its own): made
            // again for this one.
            if let Some(img) = img.take() {
                let t = ctx.load_texture(format!("structure {key}"), img, egui::TextureOptions::LINEAR);
                let tid = t.id();
                ctx.data_mut(|d| d.insert_temp(id, t));
                return Some(tid);
            }
            q.state.remove(key);
        }
        Some(State::Waiting) => return None,
        None => {}
    }
    // On disk from an earlier start.
    if let Some(img) = disk(key).and_then(|f| std::fs::read(f).ok()).and_then(|b| image::load_from_memory(&b).ok()) {
        let img = img.to_rgba8();
        let t = ctx.load_texture(format!("structure {key}"), egui::ColorImage::from_rgba_unmultiplied([img.width() as usize, img.height() as usize], img.as_raw()), egui::TextureOptions::LINEAR);
        let tid = t.id();
        ctx.data_mut(|d| d.insert_temp(id, t));
        return Some(tid);
    }
    let subject = subject()?;
    q.state.insert(key.to_owned(), State::Waiting);
    q.jobs.push((key.to_owned(), subject));
    if !q.running {
        q.running = true;
        let ctx = ctx.clone();
        std::thread::spawn(move || work(ctx));
    }
    None
}

/// The pictures of the game's structures shipped with the app (made by
/// `make_the_bundled_pictures` from the newest game): shown when the game
/// chosen in Blocks cannot draw one, as a structure it does not have.
const BUNDLED: &[(&str, &[u8])] = &[
    ("ancient_city", include_bytes!("../assets/structures/ancient_city.png")),
    ("bastion_remnant", include_bytes!("../assets/structures/bastion_remnant.png")),
    ("buried_treasure", include_bytes!("../assets/structures/buried_treasure.png")),
    ("desert_pyramid", include_bytes!("../assets/structures/desert_pyramid.png")),
    ("igloo", include_bytes!("../assets/structures/igloo.png")),
    ("jungle_pyramid", include_bytes!("../assets/structures/jungle_pyramid.png")),
    ("nether_fossil", include_bytes!("../assets/structures/nether_fossil.png")),
    ("ocean_ruin_cold", include_bytes!("../assets/structures/ocean_ruin_cold.png")),
    ("ocean_ruin_warm", include_bytes!("../assets/structures/ocean_ruin_warm.png")),
    ("pillager_outpost", include_bytes!("../assets/structures/pillager_outpost.png")),
    ("ruined_portal", include_bytes!("../assets/structures/ruined_portal.png")),
    ("ruined_portal_nether", include_bytes!("../assets/structures/ruined_portal_nether.png")),
    ("shipwreck", include_bytes!("../assets/structures/shipwreck.png")),
    ("stronghold", include_bytes!("../assets/structures/stronghold.png")),
    ("swamp_hut", include_bytes!("../assets/structures/swamp_hut.png")),
    ("trail_ruins", include_bytes!("../assets/structures/trail_ruins.png")),
    ("trial_chambers", include_bytes!("../assets/structures/trial_chambers.png")),
    ("village_desert", include_bytes!("../assets/structures/village_desert.png")),
    ("village_plains", include_bytes!("../assets/structures/village_plains.png")),
    ("village_savanna", include_bytes!("../assets/structures/village_savanna.png")),
    ("village_snowy", include_bytes!("../assets/structures/village_snowy.png")),
    ("village_taiga", include_bytes!("../assets/structures/village_taiga.png")),
];

/// The picture shipped with the app of the game's structure `id`.
pub fn bundled(ctx: &egui::Context, id: &str) -> Option<egui::TextureId> {
    let key = egui::Id::unique(("bundled structure picture", id));
    if let Some(t) = ctx.data(|d| d.get_temp::<egui::TextureHandle>(key)) {
        return Some(t.id());
    }
    let bytes = BUNDLED.iter().find(|(k, _)| *k == id)?.1;
    let img = image::load_from_memory(bytes).ok()?.to_rgba8();
    let t = ctx.load_texture(format!("bundled structure {id}"), egui::ColorImage::from_rgba_unmultiplied([img.width() as usize, img.height() as usize], img.as_raw()), egui::TextureOptions::LINEAR);
    let tid = t.id();
    ctx.data_mut(|d| d.insert_temp(key, t));
    Some(tid)
}

/// Whether every picture asked for is made (for the tests).
#[cfg(test)]
pub fn idle() -> bool {
    QUEUE.lock().unwrap_or_else(|e| e.into_inner()).as_ref().is_none_or(|q| !q.running && q.jobs.is_empty())
}

fn work(ctx: egui::Context) {
    loop {
        let (job, cat) = {
            let mut q = QUEUE.lock().unwrap_or_else(|e| e.into_inner());
            let Some(q) = q.as_mut() else { return };
            match q.jobs.pop() {
                Some(j) => (j, q.catalogue.clone()),
                None => {
                    q.running = false;
                    return;
                }
            }
        };
        let (key, subject) = job;
        let voxels = match &subject {
            Subject::File(f) => crate::structure_tool::schematic_def(f).ok().map(|d| Voxels::of_object(&d)),
            Subject::Game { kind, library } => {
                let ground = massif_structures::ground::Flat { height: 64, water: None };
                let req = massif_structures::vanilla::Request { kind, at: [0, 64, 0], turn: Some(0), seed: 7, flatten: false, id: 1 };
                massif_structures::vanilla::build(library, &ground, &req).ok().map(|b| Voxels::of_game(&b.structure, kind))
            }
        };
        let made = voxels.and_then(|v| render(&v, cat.as_deref(), SIZE));
        let img = made.map(|(w, h, rgba)| {
            if let Some(f) = disk(&key) {
                let _ = f.parent().map(std::fs::create_dir_all);
                if let Some(img) = image::RgbaImage::from_raw(w as u32, h as u32, rgba.clone()) {
                    let _ = img.save(&f);
                }
            }
            egui::ColorImage::from_rgba_unmultiplied([w, h], &rgba)
        });
        if let Some(q) = QUEUE.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
            q.state.insert(key, State::Done(img));
        }
        ctx.request_repaint();
    }
}

/// Where picture `key` is kept between starts; none in the tests.
fn disk(key: &str) -> Option<PathBuf> {
    if cfg!(test) {
        return None;
    }
    let mut h = std::collections::hash_map::DefaultHasher::new();
    std::hash::Hash::hash(&key, &mut h);
    let name = format!("{:016x}.png", std::hash::Hasher::finish(&h));
    crate::tiles::cache_dir()?.parent().map(|p| p.join("structures").join(name))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every structure of the game has a picture shipped with the app.
    #[test]
    fn every_game_structure_has_a_bundled_picture() {
        for k in massif_structures::vanilla::KINDS {
            let bytes = BUNDLED.iter().find(|(id, _)| *id == k.id).unwrap_or_else(|| panic!("{} has no picture", k.id)).1;
            assert!(image::load_from_memory(bytes).is_ok(), "{}", k.id);
        }
    }

    /// Makes the pictures shipped with the app, one for each of the
    /// game's structures (`assets/structures/<id>.png`), from the jar
    /// MASSIF_JAR names (the newest game, which has them all), with the
    /// newest catalogue's colours.
    /// The longer side of a picture shipped with the app.
    const BUNDLED_SIZE: usize = 160;

    #[test]
    #[ignore]
    fn make_the_bundled_pictures() {
        let jar = PathBuf::from(std::env::var_os("MASSIF_JAR").expect("MASSIF_JAR"));
        let version = jar.file_stem().unwrap().to_string_lossy().into_owned();
        let library = massif_structures::Library::open(&jar, &version, &[]).expect("the jar");
        let cat = massif_assets::load_newest().and_then(Result::ok);
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets/structures");
        std::fs::create_dir_all(&dir).unwrap();
        for kind in massif_structures::vanilla::KINDS {
            let ground = massif_structures::ground::Flat { height: 64, water: None };
            let req = massif_structures::vanilla::Request { kind, at: [0, 64, 0], turn: Some(0), seed: 7, flatten: false, id: 1 };
            let built = massif_structures::vanilla::build(&library, &ground, &req).unwrap_or_else(|e| panic!("{}: {e}", kind.id));
            let (w, h, rgba) = render(&Voxels::of_game(&built.structure, kind), cat.as_ref(), BUNDLED_SIZE).expect("a picture");
            image::RgbaImage::from_raw(w as u32, h as u32, rgba).unwrap().save(dir.join(format!("{}.png", kind.id))).unwrap();
            println!("{}", kind.id);
        }
    }

    /// A small house of two colours, with no catalogue: drawn in its
    /// colours, the corners clear, the top lighter than the sides.
    #[test]
    fn a_structure_is_drawn_from_above() {
        let mut blocks = Vec::new();
        for x in 0..5 {
            for z in 0..4 {
                for y in 0..3 {
                    blocks.push(([x, y, z], if y == 2 { 2 } else { 1 }));
                }
            }
        }
        let v = Voxels { blocks, palette: vec!["minecraft:air".into(), "minecraft:stone".into(), "minecraft:oak_planks".into()], colors: vec![[0, 0, 0], [120, 120, 120], [180, 140, 90]] };
        let (w, h, rgba) = render(&v, None, 128).expect("a picture");
        assert!(w <= 128 && h <= 128 && w > 32 && h > 32, "{w} × {h}");
        assert_eq!(rgba[3], 0, "transparent around it");
        let at = |x: usize, y: usize| &rgba[(y * w + x) * 4..(y * w + x) * 4 + 4];
        let top = at(w / 2, h / 6);
        assert_eq!(top[3], 255, "the roof at the top middle");
        assert!(top[0] > 150 && top[2] < 120, "the roof in its colour, lit: {top:?}");
    }

    /// Pictures of the game's structures and of Winter Outpost's, with the
    /// game installed on this machine and its textures (renders
    /// structure-<name>.png with MASSIF_SNAPSHOT_DIR; skipped otherwise).
    #[test]
    fn structures_are_pictured_with_the_games_textures() {
        let Some(dir) = std::env::var_os("MASSIF_SNAPSHOT_DIR").map(PathBuf::from) else { return };
        let Some(jar) = massif_assets::find_jars().into_iter().next() else { return };
        let lib = massif_structures::Library::open(&jar.path, &jar.version, &[]).expect("the game's structures");
        let cat = massif_assets::load(&jar.path, &jar.version).ok();
        std::fs::create_dir_all(&dir).unwrap();
        let save = |name: &str, v: &Voxels| {
            let t = std::time::Instant::now();
            let (w, h, rgba) = render(v, cat.as_ref(), SIZE).expect("a picture");
            eprintln!("{name}: {} blocks, {w} × {h}, {:?}", v.blocks.len(), t.elapsed());
            image::RgbaImage::from_raw(w as u32, h as u32, rgba).unwrap().save(dir.join(format!("structure-{name}.png"))).unwrap();
        };
        for id in ["igloo", "swamp_hut", "desert_pyramid", "jungle_pyramid", "pillager_outpost", "village_snowy", "village_plains", "village_desert", "village_savanna", "village_taiga", "ruined_portal", "ruined_portal_nether", "nether_fossil", "buried_treasure"] {
            let kind = massif_structures::vanilla::kind(id).unwrap();
            let ground = massif_structures::ground::Flat { height: 64, water: None };
            let req = massif_structures::vanilla::Request { kind, at: [0, 64, 0], turn: Some(0), seed: 7, flatten: false, id: 1 };
            let built = massif_structures::vanilla::build(&lib, &ground, &req).expect(id);
            save(id, &Voxels::of_game(&built.structure, kind));
        }
        let outpost = std::env::home_dir().unwrap().join("Documents/Massif-extensions/packages/massif/winter-outpost/structures");
        for name in ["watchtower", "trapper-cabin", "ice-fishing-hut", "wayside-shrine"] {
            if let Ok(def) = crate::structure_tool::schematic_def(&outpost.join(format!("{name}.schem"))) {
                save(name, &Voxels::of_object(&def));
            }
        }
    }
}
