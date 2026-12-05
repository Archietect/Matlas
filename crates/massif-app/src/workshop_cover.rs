//! The Workshop's card covers, drawn by Massif from a package's metadata so
//! that every card shares one structure (see `docs/workshop-design.md`): a
//! dark card, the kind in small capitals in its colour, the title, "by" its
//! creator, two or three facts in chips, a giant ghost word along the
//! bottom, and on the right a drawing of the kind that bleeds off the edge.
//! The creator's own pictures stay on the package's page.
//!
//! A brush, a map, a tree or a structure is rendered by Massif from the
//! package itself (see `cover_render`): the brush as a topographic map, the
//! map as a diorama of its terrain, the tree and the structure in
//! three-quarter view. What a drawing needs (those, a material's texture, a
//! node graph's size, an extension's first lines) is read on a thread, from
//! the installed folder, the file the index names beside the icon, or the
//! package's archive, and kept: in memory for the window, as a PNG in the
//! packages folder's `covers/` for the next start, one per version. Without
//! it the drawing is made from the package's id, the same each time.
//!
//! Hovered, a card shows the package's own first picture in a popover beside
//! it (a brush pack's brushes, three a row), read as soon as the card shows
//! and kept in `covers/` too, so that it is there when the card is hovered.

use crate::theme::{self, Palette, WGHT};
use egui::epaint::{Mesh, PathShape, Vertex};
use egui::text::{LayoutJob, TextFormat};
use egui::{Color32, ColorImage, FontFamily, FontId, Pos2, Rect, Shape, Stroke, TextureHandle, Ui, pos2, vec2};
use massif_core::package::Kind;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, TryRecvError, channel};

/// The design's size: the cover is drawn in these units, scaled to the card.
pub const DESIGN: egui::Vec2 = vec2(1200.0, 675.0);
/// The side of the pictures Massif renders (a brush, a map, a tree, a
/// structure): they are drawn large.
const RENDER_SIDE: u32 = 512;
/// The widest a creator's picture is kept for a card.
const PHOTO_WIDTH: u32 = 720;
/// The most of a package's archive read for its cover, when it is not
/// installed.
const MAX_ARCHIVE: u64 = 64 << 20;
/// Bumped when what is kept in `covers/` changes.
const CACHE_FORMAT: u32 = 7;

// ------------------------------------------------------------------ kinds

/// The kind's colour: one per kind, the cover's only colour.
pub fn accent(kind: Kind) -> Color32 {
    match kind {
        Kind::Map => Color32::from_rgb(0x58, 0xB3, 0x9A),
        Kind::BrushPack => Color32::from_rgb(0xF0, 0x8A, 0x3C),
        Kind::TreePack => Color32::from_rgb(0x5F, 0xB8, 0x78),
        Kind::MaterialPack => Color32::from_rgb(0xB0, 0x7A, 0x55),
        Kind::GraphTemplate => Color32::from_rgb(0x8B, 0x7C, 0xF6),
        Kind::Structure => Color32::from_rgb(0x8F, 0xA3, 0xB8),
        Kind::VillagePack => Color32::from_rgb(0xD9, 0xA4, 0x41),
        Kind::ArchitecturePack => Color32::from_rgb(0xC9, 0xB4, 0x8A),
        Kind::Preset => Color32::from_rgb(0x4F, 0xB3, 0xB0),
        Kind::Shader => Color32::from_rgb(0xE0, 0x7A, 0xB8),
        Kind::Extension => Color32::from_rgb(0x5B, 0x9B, 0xE8),
    }
}

/// The kind as the cover names it, above the title.
pub fn label(kind: Kind) -> &'static str {
    match kind {
        Kind::Map => tn!("Map"),
        Kind::BrushPack => tn!("Brushes"),
        Kind::TreePack => tn!("Trees"),
        Kind::MaterialPack => tn!("Materials"),
        Kind::GraphTemplate => tn!("Node graph"),
        Kind::Structure => tn!("Structures"),
        Kind::VillagePack => tn!("Village pack"),
        Kind::ArchitecturePack => tn!("Architecture"),
        Kind::Preset => tn!("Preset"),
        Kind::Shader => tn!("Shader"),
        Kind::Extension => tn!("Extension"),
    }
}

/// The ghost word along the bottom edge: a drawing, never translated.
pub fn ghost(kind: Kind) -> &'static str {
    match kind {
        Kind::Map => "MAPS",
        Kind::BrushPack => "BRUSHES",
        Kind::TreePack => "TREES",
        Kind::MaterialPack => "BLOCKS",
        Kind::GraphTemplate => "GRAPH",
        Kind::Structure => "BUILDS",
        Kind::VillagePack => "VILLAGE",
        Kind::ArchitecturePack => "BUILD",
        Kind::Preset => "PRESET",
        Kind::Shader => "SHADER",
        Kind::Extension => "LUA",
    }
}

/// A fact every package of the kind shares, when the creator gave none.
fn kind_fact(kind: Kind) -> &'static str {
    match kind {
        Kind::Map => tn!("Ready to export"),
        Kind::BrushPack => tn!("Sculpt + paint"),
        Kind::TreePack => tn!("Object layers"),
        Kind::MaterialPack => tn!("Terrains"),
        Kind::GraphTemplate => tn!("Terrain graph"),
        Kind::Structure => tn!("Schematics"),
        Kind::VillagePack => tn!("Villages"),
        Kind::ArchitecturePack => tn!("Buildings"),
        Kind::Preset => tn!("Settings"),
        Kind::Shader => tn!("Render"),
        Kind::Extension => tn!("Luau"),
    }
}

/// A licence as a chip says it: `CC0`, `CC BY-SA`, `MIT`.
pub fn short_licence(licence: &str) -> String {
    let l = licence.trim();
    if l == "CC0-1.0" {
        return "CC0".into();
    }
    if let Some(rest) = l.strip_prefix("CC-") {
        let parts: Vec<&str> = rest.split('-').filter(|p| !p.contains('.')).collect();
        return format!("CC {}", parts.join("-"));
    }
    l.split('-').next().unwrap_or(l).to_owned()
}

/// A version range as a chip says it: `>=1.20.0` → `1.20+`.
pub fn short_range(range: &str) -> String {
    let first = range.split(' ').next().unwrap_or(range).trim_start_matches(['>', '=', '^', '~']);
    let v = first.strip_suffix(".0").unwrap_or(first);
    if range.starts_with(">=") || range.starts_with('^') { format!("{v}+") } else { v.to_owned() }
}

// --------------------------------------------------------------- the data

/// What a cover says, from the manifest or the index.
#[derive(Debug, Clone, PartialEq)]
pub struct Spec {
    /// `id@version`: what its drawing is kept under.
    pub key: String,
    pub kind: Kind,
    pub title: String,
    pub creator: String,
    /// The creator's facts (none: Massif finds its own, see [`facts`]).
    pub facts: Vec<String>,
    /// Facts Massif adds when the creator gave none: the game version, the
    /// licence.
    pub extra: Vec<String>,
    /// The tree shown, a tree pack's (or its name and tags, to tell a
    /// conifer from a broadleaf).
    pub hint: String,
    /// What the card's popover says under the package's name: its
    /// summary, then the version, when it came out, its rating.
    pub blurb: String,
    pub about: Vec<String>,
    pub art: Source,
}

/// Where the drawing's data is.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Source {
    /// The installed package's folder.
    pub dir: Option<PathBuf>,
    /// The file of the folder the creator picked (`cover.show`).
    pub show: Option<String>,
    /// The file the index names (`cover.art`), resolved.
    pub url: Option<String>,
    /// The package's icon, resolved: a brush pack's brush when nothing else.
    pub icon: Option<String>,
    /// The package's archive, resolved, and its size: read for a cover
    /// when the package is not installed.
    pub archive: Option<String>,
    pub archive_size: u64,
    /// The package's first picture, resolved, shown when its card is
    /// hovered (an installed package's own `previews/` first).
    pub picture: Option<String>,
}

impl Spec {
    /// A number from the id: the same drawing each time.
    pub fn seed(&self) -> u64 {
        let id = self.key.split('@').next().unwrap_or(&self.key);
        id.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3))
    }
}

/// The facts the chips show: the creator's, or the count found in the
/// package (or the kind's), then the game version and the licence.
pub fn facts(spec: &Spec, count: Option<&str>) -> Vec<String> {
    let creators: Vec<String> = spec.facts.iter().map(|f| f.trim().to_owned()).filter(|f| !f.is_empty()).take(3).collect();
    if !creators.is_empty() {
        return creators;
    }
    let mut out = vec![count.map_or_else(|| crate::i18n::tr_name(kind_fact(spec.kind)).to_owned(), str::to_owned)];
    out.extend(spec.extra.iter().filter(|e| !e.is_empty()).cloned());
    out.truncate(3);
    out
}

/// What the thread read for a drawing.
#[derive(Default)]
pub struct Prepared {
    /// What Massif rendered (a brush, a map, a tree, a structure) or a
    /// material's texture.
    pub image: Option<ColorImage>,
    /// An extension's first lines.
    pub lines: Vec<String>,
    /// What the package holds, counted: `6 brushes`.
    pub count: Option<String>,
    /// A node graph's palettes, when it has no node of its own: each one's
    /// colours.
    pub palettes: Vec<Vec<Color32>>,
}

enum State {
    Loading(Receiver<Prepared>),
    Ready(Ready),
}

/// A drawing's data, ready to draw.
pub struct Ready {
    pub texture: Option<TextureHandle>,
    pub lines: Vec<String>,
    pub count: Option<String>,
    pub palettes: Vec<Vec<Color32>>,
}

/// The covers' drawings, read once each.
#[derive(Default)]
pub struct Covers {
    /// Where the drawings are kept between starts (`<packages>/covers`).
    pub dir: Option<PathBuf>,
    states: HashMap<String, State>,
    pictures: HashMap<String, Picture>,
}

/// A package's first picture, read the first time its card shows.
enum Picture {
    Loading(Receiver<Option<ColorImage>>),
    Ready(Option<TextureHandle>),
}

impl Covers {
    /// The drawing's data for `spec`, read on a thread the first time.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn get(&mut self, ctx: &egui::Context, spec: &Spec) -> Option<&Ready> {
        get(&mut self.states, self.dir.clone(), ctx, spec)
    }

    /// The drawing's data, and the package's first picture when `hovered`
    /// (read as soon as the card shows, so that it is ready when hovered).
    pub fn get_hovered(&mut self, ctx: &egui::Context, spec: &Spec, hovered: bool) -> (Option<&Ready>, Option<&TextureHandle>) {
        if !self.pictures.contains_key(&spec.key) {
            let (tx, rx) = channel();
            let (one, ctx2, dir) = (spec.clone(), ctx.clone(), self.dir.clone());
            std::thread::spawn(move || {
                let _ = tx.send(picture(&one, dir.as_deref()));
                ctx2.request_repaint();
            });
            self.pictures.insert(spec.key.clone(), Picture::Loading(rx));
        }
        if let Some(state) = self.pictures.get_mut(&spec.key)
            && let Picture::Loading(rx) = state
        {
            match rx.try_recv() {
                Ok(img) => *state = Picture::Ready(img.map(|i| ctx.load_texture(format!("picture {}", spec.key), i, egui::TextureOptions::LINEAR))),
                Err(TryRecvError::Disconnected) => *state = Picture::Ready(None),
                Err(TryRecvError::Empty) => {}
            }
        }
        let picture = match self.pictures.get(&spec.key) {
            Some(Picture::Ready(t)) if hovered => t.as_ref(),
            _ => None,
        };
        (get(&mut self.states, self.dir.clone(), ctx, spec), picture)
    }

    /// The popover's picture of the package `id`, once read: its size.
    #[cfg(test)]
    pub fn picture_size(&self, id: &str) -> Option<[usize; 2]> {
        self.pictures.iter().find(|(k, _)| k.split('@').next() == Some(id)).and_then(|(_, p)| match p {
            Picture::Ready(Some(t)) => Some(t.size()),
            _ => None,
        })
    }

    /// Forget the drawings of `id` (installed or removed: read again).
    pub fn forget(&mut self, id: &str) {
        self.states.retain(|k, _| k.split('@').next() != Some(id));
        self.pictures.retain(|k, _| k.split('@').next() != Some(id));
    }
}

fn get<'a>(states: &'a mut HashMap<String, State>, cache: Option<PathBuf>, ctx: &egui::Context, spec: &Spec) -> Option<&'a Ready> {
    let state = states.entry(spec.key.clone()).or_insert_with(|| {
        let (tx, rx) = channel();
        let (spec, dir, ctx) = (spec.clone(), cache, ctx.clone());
        std::thread::spawn(move || {
            let _ = tx.send(prepare(&spec, dir.as_deref()));
            ctx.request_repaint();
        });
        State::Loading(rx)
    });
    if let State::Loading(rx) = state {
        match rx.try_recv() {
            Ok(p) => *state = State::Ready(ready(ctx, spec, p)),
            Err(TryRecvError::Disconnected) => *state = State::Ready(ready(ctx, spec, Prepared::default())),
            Err(TryRecvError::Empty) => {}
        }
    }
    match state {
        State::Ready(r) => Some(r),
        State::Loading(_) => None,
    }
}

/// The widest a popover's picture is kept: twice the popover's width.
const PICTURE_WIDTH: u32 = 800;
/// The most brushes a brush pack's popover shows, and how many a row.
pub const POPOVER_BRUSHES: usize = 6;
pub const BRUSHES_A_ROW: usize = 3;

/// The popover's picture, at most [`PICTURE_WIDTH`] pixels wide: a brush
/// pack's brushes, three a row; else an installed package's own first
/// picture, else the index's. Kept in `cache` (`covers/`) when read from
/// the network, so that the next start shows it at once.
fn picture(spec: &Spec, cache: Option<&Path>) -> Option<ColorImage> {
    let kept = cache.map(|c| c.join("pictures").join(cache_file(Path::new(""), spec)));
    let own = spec.art.dir.as_ref().and_then(|d| first_file(&d.join("previews"), &["png", "jpg", "jpeg"])).and_then(|f| image::open(f).ok());
    let img = match kept.as_ref().filter(|_| spec.art.dir.is_none()).and_then(|f| image::open(f).ok()) {
        Some(img) => img,
        None => {
            let grid = (spec.kind == Kind::BrushPack).then(|| brush_grid(&popover_brushes(spec))).flatten();
            let img = grid.or(own).or_else(|| spec.art.picture.as_deref().and_then(crate::workshop::fetch_picture).and_then(|b| image::load_from_memory(&b).ok()))?;
            // A tree pack's sheet on a plain ground: the ground made clear,
            // the popover's own colour behind it in either theme.
            let img = if spec.kind == Kind::TreePack { clear_ground(img) } else { img };
            let img = if img.width() > PICTURE_WIDTH { img.resize(PICTURE_WIDTH, PICTURE_WIDTH, image::imageops::FilterType::Triangle) } else { img };
            if let Some(f) = kept.as_ref().filter(|_| spec.art.dir.is_none()) {
                let _ = std::fs::create_dir_all(f.parent().expect("a folder"));
                let _ = img.save(f);
            }
            img
        }
    };
    let rgba = img.to_rgba8();
    Some(ColorImage::from_rgba_unmultiplied([rgba.width() as usize, rgba.height() as usize], rgba.as_raw()))
}

/// A brush pack's cover: its first brushes (up to four, two a row) as
/// small shaded reliefs lit from the top left, in the pack's accent, on
/// a clear ground, so that each pack shows its own shapes.
fn brush_tiles(brushes: &[image::DynamicImage], colour: Color32) -> Option<image::DynamicImage> {
    let n = brushes.len().min(4);
    if n == 0 {
        return None;
    }
    let cols = if n == 1 { 1 } else { 2 };
    let rows = n.div_ceil(cols);
    let side = RENDER_SIDE as usize;
    let gap = side / 24;
    let tile = (side - gap * (cols - 1)) / cols;
    let top = (side - (tile * rows + gap * (rows - 1))) / 2;
    let mut out = image::RgbaImage::new(RENDER_SIDE, RENDER_SIDE);
    let [cr, cg, cb, _] = colour.to_array();
    for (k, b) in brushes.iter().take(n).enumerate() {
        let h = crate::cover_render::brush_heights(b, tile as u32);
        let at = |x: usize, y: usize| h[y.min(tile - 1) * tile + x.min(tile - 1)];
        let (x0, y0) = ((k % cols) * (tile + gap), top + (k / cols) * (tile + gap));
        let radius = tile as f32 * 0.12;
        for y in 0..tile {
            for x in 0..tile {
                // The tile's round corners.
                let (dx, dy) = ((radius - x as f32).max(x as f32 + 1.0 - (tile as f32 - radius)).max(0.0), (radius - y as f32).max(y as f32 + 1.0 - (tile as f32 - radius)).max(0.0));
                if dx * dx + dy * dy > radius * radius {
                    continue;
                }
                let v = at(x, y);
                let (gx, gy) = (at(x + 1, y) - at(x.saturating_sub(1), y), at(x, y + 1) - at(x, y.saturating_sub(1)));
                let light = (0.75 - (gx + gy) * tile as f32 * 0.35).clamp(0.0, 1.0);
                let lift = 0.25 + 0.75 * v;
                let mixc = |c: u8| ((c as f32 * lift * (0.55 + 0.45 * light)) + 255.0 * (1.0 - lift) * 0.12).min(255.0) as u8;
                let alpha = (70.0 + 185.0 * v.sqrt()).min(255.0) as u8;
                out.put_pixel((x0 + x) as u32, (y0 + y) as u32, image::Rgba([mixc(cr), mixc(cg), mixc(cb), alpha]));
            }
        }
    }
    Some(image::DynamicImage::ImageRgba8(out))
}

/// `img` with its plain ground made clear: the pixels joined to its edges
/// that are of the corners' colour (within a few levels).
fn clear_ground(img: image::DynamicImage) -> image::DynamicImage {
    let mut rgba = img.to_rgba8();
    let (w, h) = rgba.dimensions();
    if w < 2 || h < 2 {
        return image::DynamicImage::ImageRgba8(rgba);
    }
    let ground = *rgba.get_pixel(0, 0);
    if [rgba.get_pixel(w - 1, 0), rgba.get_pixel(0, h - 1), rgba.get_pixel(w - 1, h - 1)].iter().any(|p| near(p, &ground) > 24) {
        return image::DynamicImage::ImageRgba8(rgba);
    }
    let mut seen = vec![false; (w * h) as usize];
    let mut stack: Vec<(u32, u32)> = (0..w).flat_map(|x| [(x, 0), (x, h - 1)]).chain((0..h).flat_map(|y| [(0, y), (w - 1, y)])).collect();
    while let Some((x, y)) = stack.pop() {
        let i = (y * w + x) as usize;
        if seen[i] || near(rgba.get_pixel(x, y), &ground) > 24 {
            continue;
        }
        seen[i] = true;
        rgba.get_pixel_mut(x, y)[3] = 0;
        if x > 0 { stack.push((x - 1, y)); }
        if y > 0 { stack.push((x, y - 1)); }
        if x + 1 < w { stack.push((x + 1, y)); }
        if y + 1 < h { stack.push((x, y + 1)); }
    }
    image::DynamicImage::ImageRgba8(rgba)
}

fn near(a: &image::Rgba<u8>, b: &image::Rgba<u8>) -> u32 {
    (0..3).map(|k| (a[k] as i32 - b[k] as i32).unsigned_abs()).max().unwrap_or(0)
}

/// The first brushes of a brush pack, at most [`POPOVER_BRUSHES`]: its
/// installed folder's, else its archive's.
fn popover_brushes(spec: &Spec) -> Vec<image::DynamicImage> {
    let exts = ["png", "jpg", "jpeg"];
    if let Some(dir) = spec.art.dir.as_deref() {
        let mut files: Vec<PathBuf> = std::fs::read_dir(dir.join("brushes")).map(|r| r.flatten().map(|e| e.path()).filter(|p| p.extension().and_then(|x| x.to_str()).is_some_and(|x| exts.iter().any(|w| x.eq_ignore_ascii_case(w)))).collect()).unwrap_or_default();
        files.sort();
        return files.iter().take(POPOVER_BRUSHES).filter_map(|f| image::open(f).ok()).collect();
    }
    let Some(a) = archive(spec) else { return Vec::new() };
    archive_files(&a, &exts).into_iter().filter(|(n, _)| n.split('/').any(|part| part == "brushes")).take(POPOVER_BRUSHES).filter_map(|(_, b)| image::load_from_memory(&b).ok()).collect()
}

/// Brushes side by side, [`BRUSHES_A_ROW`] a row: each as white on a dark
/// square, as the brushes panel shows them. None for fewer than two.
pub fn brush_grid(brushes: &[image::DynamicImage]) -> Option<image::DynamicImage> {
    if brushes.len() < 2 {
        return None;
    }
    let (tile, gap) = (256u32, 12u32);
    let cols = brushes.len().min(BRUSHES_A_ROW) as u32;
    let rows = brushes.len().div_ceil(BRUSHES_A_ROW) as u32;
    let mut out = image::RgbaImage::new(cols * tile + (cols - 1) * gap, rows * tile + (rows - 1) * gap);
    for (k, b) in brushes.iter().enumerate() {
        let (x0, y0) = ((k % BRUSHES_A_ROW) as u32 * (tile + gap), (k / BRUSHES_A_ROW) as u32 * (tile + gap));
        let b = b.resize_exact(tile - 24, tile - 24, image::imageops::FilterType::Triangle).to_luma_alpha8();
        for y in 0..tile {
            for x in 0..tile {
                let v = if (12..tile - 12).contains(&x) && (12..tile - 12).contains(&y) {
                    let p = b.get_pixel(x - 12, y - 12);
                    p[0] as f32 / 255.0 * p[1] as f32 / 255.0
                } else {
                    0.0
                };
                let g = (30.0 + v * 205.0) as u8;
                out.put_pixel(x0 + x, y0 + y, image::Rgba([g, g, g, 255]));
            }
        }
    }
    Some(image::DynamicImage::ImageRgba8(out))
}

fn ready(ctx: &egui::Context, spec: &Spec, p: Prepared) -> Ready {
    let nearest = spec.kind == Kind::MaterialPack;
    let texture = p.image.map(|img| ctx.load_texture(format!("cover {}", spec.key), img, if nearest { egui::TextureOptions::NEAREST } else { egui::TextureOptions::LINEAR }));
    Ready { texture, lines: p.lines, count: p.count, palettes: p.palettes }
}

// ------------------------------------------------------ reading, on a thread

fn cache_file(dir: &Path, spec: &Spec) -> PathBuf {
    let safe: String = spec.key.chars().map(|c| if c.is_ascii_alphanumeric() || c == '.' || c == '-' { c } else { '_' }).collect();
    dir.join(format!("{safe}.v{CACHE_FORMAT}.png"))
}

/// Read what the drawing of `spec` needs (`cache`: where drawings are kept).
pub fn prepare(spec: &Spec, cache: Option<&Path>) -> Prepared {
    let mut p = Prepared::default();
    let dir = spec.art.dir.as_deref();
    if let Some(dir) = dir {
        p.count = count(spec.kind, dir);
        match spec.kind {
            Kind::Extension | Kind::ArchitecturePack => p.lines = first_lines(dir, spec.art.show.as_deref()),
            _ => {}
        }
    }
    if spec.kind == Kind::GraphTemplate && spec.art.show.is_none() && spec.art.url.is_none() {
        p.palettes = palettes(spec);
    }
    if !matches!(spec.kind, Kind::BrushPack | Kind::MaterialPack | Kind::Map | Kind::TreePack | Kind::Structure | Kind::GraphTemplate) {
        return p;
    }
    // Kept from before?
    let kept = cache.map(|c| cache_file(c, spec));
    if let Some(img) = kept.as_ref().and_then(|f| image::open(f).ok()) {
        place(&mut p, img);
        return p;
    }
    let made = match spec.kind {
        Kind::BrushPack => {
            let mut brushes = popover_brushes(spec);
            if brushes.is_empty() {
                brushes.extend(brush_source(spec));
            }
            brush_tiles(&brushes, accent(spec.kind))
        }
        Kind::MaterialPack => {
            let read = |rel: &str| dir.and_then(|d| image::open(d.join(rel)).ok());
            spec.art.show.as_deref().and_then(read).or_else(|| dir.and_then(|d| first_file(&d.join("textures"), &["png"])).and_then(|f| image::open(f).ok())).or_else(|| spec.art.url.as_deref().and_then(fetched)).map(|img| image::DynamicImage::ImageRgba8(img.resize_exact(16, 16, image::imageops::FilterType::Triangle).to_rgba8()))
        }
        Kind::GraphTemplate => {
            // The creator's picture, when there is one: the nodes are drawn
            // otherwise.
            let read = |rel: &str| dir.and_then(|d| image::open(d.join(rel)).ok());
            spec.art.show.as_deref().and_then(read).or_else(|| spec.art.url.as_deref().and_then(fetched)).map(|img| img.resize(PHOTO_WIDTH, PHOTO_WIDTH, image::imageops::FilterType::Triangle))
        }
        Kind::Map => map_world(spec).and_then(|w| crate::cover_render::columns(&w, 112)).map(|c| image::DynamicImage::ImageRgba8(crate::cover_render::diorama(&c, RENDER_SIDE))),
        Kind::TreePack => tree(spec).map(|o| image::DynamicImage::ImageRgba8(crate::cover_render::object(&o, RENDER_SIDE))),
        _ => structure(spec).map(|o| image::DynamicImage::ImageRgba8(crate::cover_render::object(&o, RENDER_SIDE))),
    };
    if let Some(img) = made {
        if let Some(f) = &kept {
            let _ = std::fs::create_dir_all(f.parent().expect("a folder"));
            let _ = img.save(f);
        }
        place(&mut p, img);
    }
    p
}

/// The palettes of a node graph that has no node of its own (its folder or
/// archive holds no composite), each one's colours in the order its file
/// names them, once each (sixteen at most); four palettes at most.
fn palettes(spec: &Spec) -> Vec<Vec<Color32>> {
    let files: Vec<Vec<u8>> = match spec.art.dir.as_deref() {
        Some(d) => {
            if files_in(&d.join("composites"), &["json"]) > 0 {
                return Vec::new();
            }
            let mut names: Vec<PathBuf> = std::fs::read_dir(d.join("palettes")).map(|r| r.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "json")).collect()).unwrap_or_default();
            names.sort();
            names.iter().filter_map(|f| std::fs::read(f).ok()).collect()
        }
        None => {
            let Some(a) = archive(spec) else { return Vec::new() };
            let files = archive_files(&a, &["json"]);
            if files.iter().any(|(n, _)| n.contains("composites/")) {
                return Vec::new();
            }
            files.into_iter().filter(|(n, _)| n.contains("palettes/")).map(|(_, b)| b).collect()
        }
    };
    fn colours(v: &serde_json::Value, out: &mut Vec<Color32>) {
        match v {
            serde_json::Value::Object(m) => {
                for (k, v) in m {
                    if k == "color"
                        && let Some(c) = v.as_str().and_then(|s| Color32::from_hex(s).ok())
                    {
                        if !out.contains(&c) {
                            out.push(c);
                        }
                    } else {
                        colours(v, out);
                    }
                }
            }
            serde_json::Value::Array(a) => a.iter().for_each(|v| colours(v, out)),
            _ => {}
        }
    }
    files.iter().filter_map(|b| serde_json::from_slice::<serde_json::Value>(b).ok()).map(|v| {
        let mut out = Vec::new();
        colours(&v, &mut out);
        out.truncate(16);
        out
    }).filter(|c| !c.is_empty()).take(4).collect()
}

fn fetched(url: &str) -> Option<image::DynamicImage> {
    crate::workshop::fetch_picture(url).and_then(|b| image::load_from_memory(&b).ok())
}

/// The package's archive, when it is not installed and not too large.
fn archive(spec: &Spec) -> Option<massif_assets::zip::Archive> {
    let url = spec.art.archive.as_deref().filter(|_| spec.art.archive_size <= MAX_ARCHIVE)?;
    let bytes = massif_packages::fetch::fetch(url, MAX_ARCHIVE, &mut |_| {}).ok()?;
    massif_assets::zip::Archive::from_bytes(bytes).ok()
}

/// The files of the archive under `folder` (`""`: anywhere) with one of
/// `exts`, sorted, read.
fn archive_files(a: &massif_assets::zip::Archive, exts: &[&str]) -> Vec<(String, Vec<u8>)> {
    let mut names: Vec<String> = a.names().filter(|n| n.rsplit('.').next().is_some_and(|e| exts.iter().any(|x| e.eq_ignore_ascii_case(x)))).map(str::to_owned).collect();
    names.sort();
    names.into_iter().filter_map(|n| a.read(&n).and_then(Result::ok).map(|b| (n, b))).collect()
}

/// The brush a brush pack's cover shows: the one picked, its first, the
/// index's, its icon.
fn brush_source(spec: &Spec) -> Option<image::DynamicImage> {
    let dir = spec.art.dir.as_deref();
    let read = |rel: &str| dir.and_then(|d| image::open(d.join(rel)).ok());
    spec.art.show.as_deref().and_then(read)
        .or_else(|| dir.and_then(|d| first_file(&d.join("brushes"), &["png", "jpg", "jpeg"])).and_then(|f| image::open(f).ok()))
        .or_else(|| spec.art.url.as_deref().and_then(fetched))
        .or_else(|| spec.art.icon.as_deref().and_then(fetched))
}

/// A map package's map: installed, or read from its archive.
fn map_world(spec: &Spec) -> Option<massif_core::World> {
    if let Some(f) = spec.art.dir.as_deref().and_then(|d| first_file(d, &["massif"])) {
        return massif_format::load(&f).ok();
    }
    let a = archive(spec)?;
    let (_, bytes) = archive_files(&a, &["massif"]).into_iter().next()?;
    massif_format::read(&bytes).ok()
}

/// The tree a tree pack's cover shows: the one its creator named, else
/// its largest.
fn tree(spec: &Spec) -> Option<massif_core::objects::ObjectDef> {
    let pack = tree_pack(spec)?;
    let hint = spec.hint.trim().to_lowercase();
    let objects = &pack.content.objects;
    let size = |o: &&massif_core::pack_file::PackObject| o.blocks.iter().filter(|&&b| b != 0).count();
    let named = objects.iter().filter(|o| !hint.is_empty() && { let n = o.name.to_lowercase(); n.contains(&hint) || hint.contains(&n) }).max_by_key(size);
    let o = named.or_else(|| objects.iter().max_by_key(size))?;
    let mut def = massif_core::objects::ObjectDef::new(&o.name, o.size, o.palette.clone(), o.blocks.clone());
    def.colors = o.colors.clone();
    Some(def)
}

/// A tree pack's `.massifpack`: the installed one, else the archive's.
fn tree_pack(spec: &Spec) -> Option<massif_core::pack_file::Pack> {
    let bytes = match spec.art.dir.as_deref() {
        Some(d) => std::fs::read(first_file(d, &["massifpack"])?).ok()?,
        None => archive_files(&archive(spec)?, &["massifpack"]).into_iter().next()?.1,
    };
    massif_core::pack_file::Pack::from_bytes(&bytes).ok()
}

/// Every tree of a tree pack, in its order: its name, the layer it is in
/// (empty when none), its picture.
pub fn trees(spec: &Spec) -> Vec<(String, String, egui::ColorImage)> {
    let Some(pack) = tree_pack(spec) else { return Vec::new() };
    let layers = &pack.content.object_layers;
    pack.content.objects.iter().enumerate().map(|(i, o)| {
        let layer = layers.iter().find(|l| l.objects.iter().any(|c| c.object as usize == i)).map(|l| l.name.clone()).unwrap_or_default();
        let mut def = massif_core::objects::ObjectDef::new(&o.name, o.size, o.palette.clone(), o.blocks.clone());
        def.colors = o.colors.clone();
        (o.name.clone(), layer, crate::panels::object_picture(&def))
    }).collect()
}

/// The structure a structures package's cover shows: the one picked, the
/// index's, else its largest.
fn structure(spec: &Spec) -> Option<massif_core::objects::ObjectDef> {
    let schematics = massif_objects::EXTENSIONS;
    let largest = |files: Vec<(String, Vec<u8>)>| files.iter().filter_map(|(n, b)| massif_objects::read_bytes(n, b).ok()).map(|i| i.object).max_by_key(|o| o.count());
    if let Some(d) = spec.art.dir.as_deref() {
        if let Some(o) = spec.art.show.as_deref().and_then(|s| massif_objects::read(&d.join(s)).ok()) {
            return Some(o.object);
        }
        let mut files: Vec<(String, Vec<u8>)> = Vec::new();
        for folder in [d.join("structures"), d.to_path_buf()] {
            for e in std::fs::read_dir(folder).into_iter().flatten().flatten() {
                let path = e.path();
                if path.extension().and_then(|x| x.to_str()).is_some_and(|x| schematics.iter().any(|w| x.eq_ignore_ascii_case(w))) && let Ok(b) = std::fs::read(&path) {
                    files.push((path.file_name().unwrap_or_default().to_string_lossy().into_owned(), b));
                }
            }
        }
        if let Some(o) = largest(files) {
            return Some(o);
        }
    }
    if let Some(url) = spec.art.url.as_deref()
        && let Some(b) = massif_packages::fetch::fetch(url, 8 << 20, &mut |_| {}).ok()
        && let Ok(i) = massif_objects::read_bytes(url.rsplit('/').next().unwrap_or(url), &b)
    {
        return Some(i.object);
    }
    largest(archive_files(&archive(spec)?, &schematics))
}

fn place(p: &mut Prepared, img: image::DynamicImage) {
    let rgba = img.to_rgba8();
    p.image = Some(ColorImage::from_rgba_unmultiplied([rgba.width() as usize, rgba.height() as usize], rgba.as_raw()));
}

fn first_file(dir: &Path, exts: &[&str]) -> Option<PathBuf> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(dir).ok()?.flatten().map(|e| e.path()).filter(|p| p.extension().and_then(|e| e.to_str()).is_some_and(|e| exts.contains(&e.to_ascii_lowercase().as_str()))).collect();
    files.sort();
    files.into_iter().next()
}

fn files_in(dir: &Path, exts: &[&str]) -> usize {
    std::fs::read_dir(dir).map_or(0, |r| r.flatten().filter(|e| e.path().extension().and_then(|x| x.to_str()).is_some_and(|x| exts.iter().any(|w| x.eq_ignore_ascii_case(w)))).count())
}

/// What an installed package holds, counted for a chip.
fn count(kind: Kind, dir: &Path) -> Option<String> {
    let schematics = ["schem", "schematic", "nbt", "litematic"];
    let (n, text) = match kind {
        Kind::BrushPack => {
            let n = files_in(&dir.join("brushes"), &["png", "jpg", "jpeg"]);
            (n, trn!("{n} brush", "{n} brushes", n = n))
        }
        Kind::GraphTemplate => match files_in(&dir.join("composites"), &["json"]) {
            0 => {
                let n = files_in(&dir.join("graphs"), &["json"]);
                (n, trn!("{n} graph", "{n} graphs", n = n))
            }
            n => (n, trn!("{n} composite", "{n} composites", n = n)),
        },
        Kind::Structure => {
            let n = files_in(&dir.join("structures"), &schematics).max(files_in(dir, &schematics));
            (n, trn!("{n} structure", "{n} structures", n = n))
        }
        _ => return None,
    };
    (n > 0).then_some(text)
}

/// The first lines of the script shown (or the package's entry).
fn first_lines(dir: &Path, show: Option<&str>) -> Vec<String> {
    let manifest = std::fs::read(dir.join(massif_core::package::MANIFEST)).ok().and_then(|b| massif_core::package::Manifest::parse(&b).ok());
    let file = show.map(str::to_owned).or_else(|| manifest.and_then(|m| m.entry));
    let Some(text) = file.and_then(|f| std::fs::read_to_string(dir.join(f)).ok()) else { return Vec::new() };
    text.lines().map(str::trim_end).filter(|l| !l.trim().is_empty() && !l.trim_start().starts_with("--")).take(7).map(|l| l.chars().take(40).collect()).collect()
}

/// Heights the drawing makes up from the seed: a summit and its spurs.
pub fn made_up_heights(seed: u64, side: usize) -> Vec<f32> {
    let mut rng = Rng(seed | 1);
    let (cx, cy) = (0.45 + rng.f() * 0.15, 0.45 + rng.f() * 0.15);
    let lobes: Vec<(f32, f32, f32)> = (0..5).map(|_| (rng.f() * std::f32::consts::TAU, 0.08 + rng.f() * 0.16, 2.0 + (rng.f() * 3.0).floor())).collect();
    let phase = rng.f() * 10.0;
    let mut out = vec![0.0; side * side];
    for y in 0..side {
        for x in 0..side {
            let (u, v) = (x as f32 / side as f32 - cx, y as f32 / side as f32 - cy);
            let (r, a) = ((u * u + v * v).sqrt(), v.atan2(u));
            let mut wobble = 0.0;
            for &(p, amp, k) in &lobes {
                wobble += amp * (a * k + p).cos() / k;
            }
            let noise = 0.025 * ((x as f32 * 0.23 + phase).sin() + (y as f32 * 0.19 - phase).cos());
            out[y * side + x] = (1.0 - r / (0.55 + wobble)).clamp(0.0, 1.0) + noise;
        }
    }
    out
}

/// The stepped contour lines of `heights` (`side²`), in the unit square:
/// a list of segments per level, the inner levels last; and the summit.
pub fn contours(heights: &[f32], side: usize) -> (Vec<Vec<[Pos2; 2]>>, Option<Pos2>) {
    // A coarser grid: steps a card can show.
    let n = 48usize;
    let at = |x: usize, y: usize| {
        let (sx, sy) = (x * side / n, y * side / n);
        heights[sy.min(side - 1) * side + sx.min(side - 1)]
    };
    let grid: Vec<f32> = (0..n * n).map(|i| at(i % n, i / n)).collect();
    let (lo, hi) = grid.iter().fold((f32::MAX, f32::MIN), |(a, b), &v| (a.min(v), b.max(v)));
    if hi - lo < 1e-3 {
        return (Vec::new(), None);
    }
    let levels = 6;
    let cell = 1.0 / n as f32;
    let mut out = Vec::new();
    for k in 1..=levels {
        let level = lo + (hi - lo) * k as f32 / (levels as f32 + 1.0);
        let up = |x: usize, y: usize| grid[y * n + x] >= level;
        let mut segs = Vec::new();
        for y in 0..n {
            for x in 0..n {
                if !up(x, y) {
                    continue;
                }
                let (x0, y0) = (x as f32 * cell, y as f32 * cell);
                if x == 0 || !up(x - 1, y) {
                    segs.push([pos2(x0, y0), pos2(x0, y0 + cell)]);
                }
                if x + 1 == n || !up(x + 1, y) {
                    segs.push([pos2(x0 + cell, y0), pos2(x0 + cell, y0 + cell)]);
                }
                if y == 0 || !up(x, y - 1) {
                    segs.push([pos2(x0, y0), pos2(x0 + cell, y0)]);
                }
                if y + 1 == n || !up(x, y + 1) {
                    segs.push([pos2(x0, y0 + cell), pos2(x0 + cell, y0 + cell)]);
                }
            }
        }
        out.push(segs);
    }
    let top = (0..n * n).max_by(|&a, &b| grid[a].total_cmp(&grid[b])).map(|i| pos2(((i % n) as f32 + 0.5) * cell, ((i / n) as f32 + 0.5) * cell));
    (out, top)
}

/// A small, steady random sequence.
struct Rng(u64);

impl Rng {
    fn f(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 40) as f32 / (1u64 << 24) as f32
    }
}

// ----------------------------------------------------------------- layout

/// Where the cover's text goes in a card of `size`: the design's sizes,
/// scaled, never smaller than a card can still be read at.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Layout {
    pub scale: f32,
    pub pad: f32,
    pub top: f32,
    pub kind_size: f32,
    pub title_size: f32,
    pub title_width: f32,
    pub credit_size: f32,
    pub chip_size: f32,
    pub chip_height: f32,
    pub gap: f32,
    pub ghost_size: f32,
}

impl Layout {
    pub fn of(size: egui::Vec2) -> Layout {
        let s = size.x / DESIGN.x;
        let pad = (96.0 * s).max(14.0);
        Layout {
            scale: s,
            pad,
            top: (112.0 * s).max(14.0),
            kind_size: (22.0 * s).max(8.5),
            title_size: (68.0 * s).max(15.0),
            title_width: (600.0 * s).max(size.x * 0.56),
            credit_size: (30.0 * s).max(10.5),
            chip_size: (22.0 * s).max(9.5),
            chip_height: (53.0 * s).max(19.0),
            gap: (22.0 * s).max(3.0),
            ghost_size: size.y * 0.42,
        }
    }

    /// The height of the text, its title on two lines.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn block_height(&self) -> f32 {
        self.kind_size * 1.3 + self.gap + self.title_size * 1.2 * 2.0 + self.gap + self.credit_size * 1.3 + self.gap * 1.4 + self.chip_height
    }
}

// ---------------------------------------------------------------- drawing

/// The cover's colours: the design's dark card in the dark theme, a light
/// one in the light theme (the same drawing and accent, its lines dark),
/// plainer still with high contrast.
struct Ink {
    bg: Color32,
    title: Color32,
    credit: Color32,
    chip: Color32,
    chip_line: Color32,
    ghost: Color32,
    line: Color32,
    accent: Color32,
    /// The dark card (the code panel's colours follow it).
    dark: bool,
}

fn ink(pal: &Palette, kind: Kind) -> Ink {
    if !pal.dark {
        if pal.high {
            return Ink { bg: Color32::WHITE, title: Color32::BLACK, credit: Color32::BLACK, chip: Color32::BLACK, chip_line: Color32::BLACK, ghost: Color32::from_gray(228), line: Color32::BLACK, accent: accent(kind), dark: false };
        }
        return Ink {
            bg: pal.panel,
            title: Color32::from_rgb(24, 24, 27),
            credit: Color32::from_gray(112),
            chip: Color32::from_gray(64),
            chip_line: Color32::from_gray(214),
            ghost: Color32::from_gray(238),
            line: Color32::from_gray(44),
            accent: accent(kind),
            dark: false,
        };
    }
    if pal.high {
        return Ink { bg: Color32::BLACK, title: Color32::WHITE, credit: Color32::WHITE, chip: Color32::WHITE, chip_line: Color32::WHITE, ghost: Color32::from_gray(34), line: Color32::WHITE, accent: accent(kind), dark: true };
    }
    Ink {
        bg: Color32::from_rgb(18, 18, 19),
        title: Color32::from_rgb(246, 246, 247),
        credit: Color32::from_gray(150),
        chip: Color32::from_gray(214),
        chip_line: Color32::from_gray(62),
        ghost: Color32::from_gray(27),
        line: Color32::from_gray(236),
        accent: accent(kind),
        dark: true,
    }
}

fn text(ui: &Ui, s: &str, size: f32, weight: f32, colour: Color32, spacing: f32, wrap: Option<(f32, usize)>) -> std::sync::Arc<egui::Galley> {
    let mut format = TextFormat { font_id: FontId::new(size, FontFamily::Proportional), color: colour, extra_letter_spacing: spacing, ..Default::default() };
    format.coords.push(WGHT, weight);
    let mut job = LayoutJob::single_section(s.to_owned(), format);
    if let Some((width, rows)) = wrap {
        job.wrap.max_width = width;
        job.wrap.max_rows = rows;
        job.wrap.break_anywhere = false;
    }
    ui.painter().layout_job(job)
}

/// Draw the cover of `spec` in `card`, `outside` the colour around it (its
/// round corners are cut in it), `data` its drawing's data once read. The
/// cover's text and drawing take the card but its bottom `footer` points,
/// left for the card's row of marks and action.
pub fn paint(ui: &Ui, card: Rect, footer: f32, spec: &Spec, data: Option<&Ready>, outside: Color32, hovered: bool) {
    let pal = Palette::of(ui);
    let ink = ink(&pal, spec.kind);
    let rect = Rect::from_min_size(card.min, vec2(card.width(), card.height() - footer));
    let l = Layout::of(rect.size());
    let p = ui.painter().with_clip_rect(card.intersect(ui.clip_rect()));
    p.rect_filled(card, 0.0, ink.bg);
    // A node graph's picture, the whole card's backdrop; the ghost word,
    // cut by the bottom edge, on the others but a pack of palettes.
    if spec.kind == Kind::GraphTemplate
        && let Some(t) = data.and_then(|d| d.texture.as_ref())
    {
        backdrop(&p, card, t, &ink, pal.high);
    } else if !data.is_some_and(|d| !d.palettes.is_empty()) {
        let ghost = text(ui, ghost(spec.kind), l.ghost_size, 860.0, ink.ghost, -l.ghost_size * 0.02, None);
        p.galley(pos2(rect.left() + l.pad - l.ghost_size * 0.06, card.bottom() - l.ghost_size * 0.82), ghost, ink.ghost);
    }
    // The drawing, bleeding off the right edge.
    art(&p, rect, spec, data, &ink);
    // The text.
    let left = rect.left() + l.pad;
    let mut y = rect.top() + l.top;
    let kind = crate::i18n::tr_name(label(spec.kind)).to_uppercase();
    let g = text(ui, &kind, l.kind_size, 620.0, ink.accent, l.kind_size * 0.14, None);
    let h = g.size().y;
    p.galley(pos2(left, y), g, ink.accent);
    y += h + l.gap;
    let g = text(ui, &spec.title, l.title_size, 720.0, ink.title, -l.title_size * 0.01, Some((l.title_width, 2)));
    let h = g.size().y;
    // Behind the title, the card's colour: it stays legible over a drawing.
    p.galley(pos2(left, y), g, ink.title);
    y += h + l.gap * 0.8;
    let by = tr!("by {name}", name = spec.creator);
    let g = text(ui, &by, l.credit_size, 420.0, ink.credit, 0.0, Some((rect.width() - 2.0 * l.pad, 1)));
    let h = g.size().y;
    p.galley(pos2(left, y), g, ink.credit);
    y += h + l.gap * 1.2;
    // The chips, on a second row when the first is full (never past the
    // card's edge).
    let mut x = left;
    let mut row = 0;
    for f in facts(spec, data.and_then(|d| d.count.as_deref())) {
        let g = text(ui, &f, l.chip_size, 500.0, ink.chip, 0.0, None);
        let w = g.size().x + l.chip_size * 1.1;
        if x + w > rect.right() - l.pad * 0.5 {
            if row == 1 || x == left {
                break;
            }
            row += 1;
            x = left;
            y += l.chip_height + l.chip_size * 0.4;
        }
        let chip = Rect::from_min_size(pos2(x, y), vec2(w, l.chip_height));
        p.rect(chip, theme::PILL, ink.bg, Stroke::new(1.0, ink.chip_line), egui::StrokeKind::Inside);
        p.galley(pos2(chip.left() + l.chip_size * 0.55, chip.center().y - g.size().y / 2.0), g, ink.chip);
        x += w + l.chip_size * 0.5;
    }
    // The round corners, then the frame.
    corners(&p, card, theme::CARD_RADIUS as f32, outside);
    let frame = if hovered {
        ink.accent.gamma_multiply(0.8)
    } else if pal.high {
        ink.line
    } else if pal.dark {
        Color32::from_gray(44)
    } else {
        pal.border
    };
    p.rect_stroke(card, theme::CARD_RADIUS, Stroke::new(1.0, frame), egui::StrokeKind::Inside);
}

/// Fill the outside of `rect`'s round corners with `colour`.
fn corners(p: &egui::Painter, rect: Rect, r: f32, colour: Color32) {
    for (corner, centre, start) in [
        (rect.left_top(), rect.left_top() + vec2(r, r), 180.0f32),
        (rect.right_top(), rect.right_top() + vec2(-r, r), 270.0),
        (rect.right_bottom(), rect.right_bottom() + vec2(-r, -r), 0.0),
        (rect.left_bottom(), rect.left_bottom() + vec2(r, -r), 90.0),
    ] {
        let mut mesh = Mesh::default();
        mesh.colored_vertex(corner, colour);
        for k in 0..=8 {
            let a = (start + 90.0 * k as f32 / 8.0).to_radians();
            mesh.colored_vertex(centre + vec2(a.cos(), a.sin()) * r, colour);
        }
        for k in 1..=8u32 {
            mesh.add_triangle(0, k, k + 1);
        }
        p.add(Shape::mesh(mesh));
    }
}

/// A creator's picture filling the whole card (cropped to cover it), under a
/// gradient from the card's colour, opaque behind the text on the left, to
/// clear on the right, where the picture shows whole. In high contrast the
/// text keeps a solid ground further across.
fn backdrop(p: &egui::Painter, card: Rect, t: &egui::TextureHandle, ink: &Ink, high: bool) {
    let size = t.size_vec2();
    let (fit, have) = (card.width() / card.height(), size.x / size.y.max(1.0));
    let uv = if have > fit {
        let u = fit / have;
        Rect::from_min_max(pos2(0.5 - u / 2.0, 0.0), pos2(0.5 + u / 2.0, 1.0))
    } else {
        let v = have / fit;
        Rect::from_min_max(pos2(0.0, 0.5 - v / 2.0), pos2(1.0, 0.5 + v / 2.0))
    };
    p.image(t.id(), card, uv, Color32::WHITE);
    let (solid, clear) = if high { (0.58, 0.9) } else { (0.4, 0.86) };
    let mut stops = vec![(0.0, 1.0), (solid, 1.0)];
    for k in 1..8 {
        let f = k as f32 / 8.0;
        stops.push((solid + (clear - solid) * f, 1.0 - f * f * (3.0 - 2.0 * f)));
    }
    stops.extend([(clear, 0.0), (1.0, 0.0)]);
    let mut mesh = egui::Mesh::default();
    for &(x, a) in &stops {
        let colour = ink.bg.gamma_multiply(a);
        let x = card.left() + card.width() * x;
        mesh.colored_vertex(pos2(x, card.top()), colour);
        mesh.colored_vertex(pos2(x, card.bottom()), colour);
    }
    for k in 0..stops.len() as u32 - 1 {
        let i = 2 * k;
        mesh.add_triangle(i, i + 1, i + 2);
        mesh.add_triangle(i + 1, i + 3, i + 2);
    }
    p.add(Shape::mesh(mesh));
}

/// The drawing of the kind, on the card's right.
fn art(p: &egui::Painter, rect: Rect, spec: &Spec, data: Option<&Ready>, ink: &Ink) {
    let (w, h) = (rect.width(), rect.height());
    // Design units to the card.
    let at = |x: f32, y: f32| rect.min + vec2(x / DESIGN.x * w, y / DESIGN.y * h);
    let s = w / DESIGN.x;
    let line = |width: f32| (width * s).max(1.0);
    let mut rng = Rng(spec.seed() | 1);
    let c = ink.accent;
    match spec.kind {
        Kind::Map | Kind::TreePack | Kind::Structure | Kind::BrushPack if data.and_then(|d| d.texture.as_ref()).is_some() => {
            // What Massif rendered, bleeding off the right edge.
            let t = data.and_then(|d| d.texture.as_ref()).expect("a render");
            let (centre, side) = match spec.kind {
                Kind::Map => (at(1010.0, 330.0), h * 1.5),
                Kind::BrushPack => (at(950.0, 330.0), h * 0.6),
                Kind::TreePack => (at(1010.0, 320.0), h * 1.32),
                _ => (at(1000.0, 360.0), h * 1.08),
            };
            p.image(t.id(), Rect::from_center_size(centre, vec2(side, side)), Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
        }
        Kind::GraphTemplate if data.and_then(|d| d.texture.as_ref()).is_some() => {
            // The picture is the card's backdrop (see `backdrop`).
        }
        Kind::GraphTemplate if data.is_some_and(|d| !d.palettes.is_empty()) => {
            // A pack of palettes: a column for each, side by side, all as
            // tall, shared evenly between the palette's colours.
            let rows = &data.expect("palettes").palettes;
            let margin = (96.0 * s).max(14.0);
            let n = rows.len() as f32;
            let gap = margin * 0.6;
            let (top, bottom) = (rect.top() + margin, rect.bottom() - margin * 0.5);
            let right = rect.right() - margin;
            let wide = (rect.width() * 0.3).min((bottom - top) * 0.42 * n + gap * (n - 1.0));
            let col = (wide - gap * (n - 1.0)) / n;
            // Each its own tile, well apart from the next.
            let radius = (theme::TILE_RADIUS as f32).min(col / 3.0);
            for (k, colours) in rows.iter().enumerate() {
                let x = right - wide + k as f32 * (col + gap);
                let column = Rect::from_min_max(pos2(x, top), pos2(x + col, bottom));
                let step = column.height() / colours.len() as f32;
                let last = colours.len() - 1;
                for (i, c) in colours.iter().enumerate() {
                    let band = Rect::from_min_max(pos2(column.left(), top + i as f32 * step), pos2(column.right(), if i == last { bottom } else { top + (i + 1) as f32 * step + 0.5 }));
                    let r = radius as u8;
                    let corners = egui::CornerRadius { nw: if i == 0 { r } else { 0 }, ne: if i == 0 { r } else { 0 }, sw: if i == last { r } else { 0 }, se: if i == last { r } else { 0 } };
                    p.rect_filled(band, corners, *c);
                }
                p.rect_stroke(column, radius, Stroke::new(1.0, ink.chip_line), egui::StrokeKind::Inside);
            }
        }
        Kind::Map => {
            let area = Rect::from_min_max(at(500.0, -60.0), at(1260.0, 700.0));
            let made = contours(&made_up_heights(spec.seed(), 96), 96);
            let (levels, peak) = (&made.0, made.1);
            let n = levels.len().max(1) as f32;
            for (k, segs) in levels.iter().enumerate() {
                let stroke = Stroke::new(line(2.4), c.gamma_multiply(0.45 + 0.55 * (k as f32 + 1.0) / n));
                let mut shapes = Vec::with_capacity(segs.len());
                for [a, b] in segs {
                    let map = |q: &Pos2| area.min + vec2(q.x * area.width(), q.y * area.height());
                    shapes.push(Shape::line_segment([map(a), map(b)], stroke));
                }
                p.extend(shapes);
            }
            // Its highest point, where the map peaks.
            if let Some(q) = peak {
                p.circle_filled(area.min + vec2(q.x * area.width(), q.y * area.height()), line(9.0), ink.line);
            }
        }
        Kind::BrushPack => {
            // A round brush's contours, more opaque up to its top.
            let centre = at(1000.0, 330.0);
            let side = h * 0.7;
            for k in 0..8 {
                let t = k as f32 / 7.0;
                p.circle_stroke(centre, side * 0.4 * (1.0 - t * 0.9), Stroke::new(line(2.5), mix(c, ink.line, t * t).gamma_multiply(0.4 + 0.6 * t)));
            }
        }
        Kind::TreePack => {
            let hint = spec.hint.to_lowercase();
            let conifer = ["conifer", "pine", "fir", "spruce", "taiga", "alpine", "larch", "cedar", "snow", "winter"].iter().any(|k| hint.contains(k)) || !["oak", "birch", "maple", "beech", "willow", "palm", "jungle", "broadleaf", "cherry"].iter().any(|k| hint.contains(k));
            let (fill, edge) = (mix(ink.bg, c, 0.32), mix(c, ink.line, 0.55));
            let trunk = at(1000.0, 560.0);
            p.add(Shape::line_segment([trunk, at(1000.0, 700.0)], Stroke::new(line(3.0), edge)));
            p.add(Shape::line_segment([at(985.0, 560.0), at(985.0, 700.0)], Stroke::new(line(3.0), edge)));
            if conifer {
                let tiers = 5 + (rng.f() * 2.0) as usize;
                for k in 0..tiers {
                    let t = k as f32 / (tiers - 1) as f32;
                    let top = 20.0 + t * 330.0;
                    let half = 70.0 + t * 220.0;
                    let base = top + 120.0 + t * 90.0;
                    let pts = vec![at(993.0, top), at(993.0 + half, base), at(993.0 - half, base)];
                    p.add(Shape::Path(PathShape::convex_polygon(pts, mix(fill, ink.bg, t * 0.35), Stroke::new(line(2.5), edge))));
                }
            } else {
                for k in 0..7 {
                    let a = k as f32 / 7.0 * std::f32::consts::TAU + rng.f() * 0.5;
                    let (dx, dy) = (a.cos() * 150.0, a.sin() * 110.0);
                    p.circle(at(993.0 + dx, 300.0 + dy), (120.0 + rng.f() * 50.0) * s, fill, Stroke::new(line(2.5), edge));
                }
                p.circle(at(993.0, 300.0), 150.0 * s, fill, Stroke::new(line(2.5), edge));
            }
        }
        Kind::MaterialPack => {
            let (cx, top, e) = (1090.0, 180.0, 205.0);
            let top_face = [at(cx, top), at(cx + e, top + e * 0.58), at(cx, top + e * 1.16), at(cx - e, top + e * 0.58)];
            let left_face = [at(cx - e, top + e * 0.58), at(cx, top + e * 1.16), at(cx, top + e * 2.36), at(cx - e, top + e * 1.78)];
            let right_face = [at(cx, top + e * 1.16), at(cx + e, top + e * 0.58), at(cx + e, top + e * 1.78), at(cx, top + e * 2.36)];
            let texture = data.and_then(|d| d.texture.as_ref()).map(|t| t.id());
            for (face, shade) in [(top_face, 1.0), (left_face, 0.78), (right_face, 0.58)] {
                let tint = Color32::from_gray((255.0 * shade) as u8);
                match texture {
                    Some(id) => {
                        let mut m = Mesh::with_texture(id);
                        for (q, uv) in face.iter().zip([pos2(0.0, 0.0), pos2(1.0, 0.0), pos2(1.0, 1.0), pos2(0.0, 1.0)]) {
                            m.vertices.push(Vertex { pos: *q, uv, color: tint });
                        }
                        m.add_triangle(0, 1, 2);
                        m.add_triangle(0, 2, 3);
                        p.add(Shape::mesh(m));
                    }
                    None => pixel_face(p, face, c, shade, &mut Rng(spec.seed() ^ (shade * 100.0) as u64)),
                }
                p.add(Shape::closed_line(face.to_vec(), Stroke::new(line(2.5), ink.line)));
            }
        }
        Kind::GraphTemplate => {
            // Three nodes in a row, two straight wires between them.
            let size = vec2(140.0 * s, 96.0 * s);
            let rects: Vec<Rect> = [735.0, 905.0, 1075.0].iter().map(|&x| Rect::from_center_size(at(x, 330.0), size)).collect();
            let wire = Stroke::new(line(3.0), mix(c, ink.bg, 0.15));
            for pair in rects.windows(2) {
                p.add(Shape::line_segment([pair[0].right_center(), pair[1].left_center()], wire));
            }
            for r in &rects {
                p.rect(*r, 10.0 * s, ink.bg, Stroke::new(line(2.5), ink.line), egui::StrokeKind::Inside);
                p.rect_filled(Rect::from_min_size(r.min, vec2(r.width(), 9.0 * s)), egui::CornerRadius { nw: (10.0 * s) as u8, ne: (10.0 * s) as u8, sw: 0, se: 0 }, c);
                p.rect_filled(Rect::from_min_size(r.min + vec2(20.0 * s, 32.0 * s), vec2(r.width() * 0.5, 7.0 * s)), 4.0 * s, mix(ink.bg, ink.line, 0.4));
                p.rect_filled(Rect::from_min_size(r.min + vec2(20.0 * s, 56.0 * s), vec2(r.width() * 0.35, 7.0 * s)), 4.0 * s, mix(ink.bg, ink.line, 0.25));
                for q in [r.left_center(), r.right_center()] {
                    p.circle(q, 8.0 * s, ink.bg, Stroke::new(line(2.5), c));
                }
            }
        }
        Kind::Structure | Kind::ArchitecturePack | Kind::VillagePack => building(p, rect, spec, ink, &mut rng),
        Kind::Preset => {
            for k in 0..5 {
                let y = 210.0 + k as f32 * 62.0;
                let (x0, x1) = (845.0 + if k == 4 { 20.0 } else { 0.0 }, 1220.0);
                let v = 0.2 + rng.f() * 0.8;
                let knob = x0 + (x1 - x0) * v;
                p.add(Shape::line_segment([at(x0, y), at(x1, y)], Stroke::new(line(5.0), Color32::from_gray(64))));
                p.add(Shape::line_segment([at(x0, y), at(knob, y)], Stroke::new(line(5.0), c)));
                p.circle_filled(at(knob, y), 19.0 * s, ink.line);
            }
        }
        Kind::Shader => sphere(p, at(1060.0, 330.0), 300.0 * s, c, ink.bg),
        Kind::Extension => {
            let panel = Rect::from_min_max(at(870.0, 125.0), at(1260.0, 640.0));
            // A code panel in the card's theme: dark ink on a light panel
            // in the light theme.
            let (fill, edge, plain) = if ink.dark { (mix(ink.bg, Color32::BLACK, 0.3), Color32::from_gray(52), Color32::from_gray(190)) } else { (mix(ink.bg, Color32::BLACK, 0.035), ink.chip_line, Color32::from_gray(58)) };
            p.rect(panel, 18.0 * s, fill, Stroke::new(line(2.0), edge), egui::StrokeKind::Inside);
            let default = ["function on_brush(pos)", "  local b = map:block(pos)", "  if b.slab then", "    map:layer(pos, \"cliff\")", "  end", "end"];
            let lines: Vec<String> = match data.filter(|d| !d.lines.is_empty()) {
                Some(d) => d.lines.clone(),
                None => default.iter().map(|s| (*s).to_owned()).collect(),
            };
            let size = (24.0 * s).max(7.0);
            let pp = p.with_clip_rect(panel.shrink(1.0).intersect(p.clip_rect()));
            for (k, l) in lines.iter().enumerate() {
                let keyword = ["function", "end", "local", "if", "return", "for"].iter().any(|w| l.trim_start().starts_with(w));
                let colour = if keyword { c } else { plain };
                pp.text(at(905.0, 165.0 + k as f32 * 68.0), egui::Align2::LEFT_TOP, l, FontId::monospace(size), colour);
            }
        }
    }
}

/// A face of a block, a 16 × 16 of pixels in shades of the colour.
fn pixel_face(p: &egui::Painter, face: [Pos2; 4], c: Color32, shade: f32, rng: &mut Rng) {
    let n = 8;
    let lerp = |a: Pos2, b: Pos2, t: f32| a + (b - a) * t;
    let mut m = Mesh::default();
    for j in 0..n {
        for i in 0..n {
            let (u0, u1, v0, v1) = (i as f32 / n as f32, (i + 1) as f32 / n as f32, j as f32 / n as f32, (j + 1) as f32 / n as f32);
            let q = |u: f32, v: f32| lerp(lerp(face[0], face[1], u), lerp(face[3], face[2], u), v);
            let k = 0.45 + rng.f() * 0.4;
            let base = Color32::from_rgb((c.r() as f32 * k * shade) as u8, (c.g() as f32 * k * shade) as u8, (c.b() as f32 * k * shade) as u8);
            let at = m.vertices.len() as u32;
            for pt in [q(u0, v0), q(u1, v0), q(u1, v1), q(u0, v1)] {
                m.colored_vertex(pt, base);
            }
            m.add_triangle(at, at + 1, at + 2);
            m.add_triangle(at, at + 2, at + 3);
        }
    }
    p.add(Shape::mesh(m));
}

/// A lit sphere in the colour.
fn sphere(p: &egui::Painter, centre: Pos2, r: f32, c: Color32, bg: Color32) {
    let light = egui::Vec2::new(-0.45, -0.55);
    let lz = (1.0 - light.length_sq()).max(0.0).sqrt();
    let shade = |q: egui::Vec2| {
        let z = (1.0 - q.length_sq()).max(0.0).sqrt();
        let lambert = (q.x * light.x + q.y * light.y + z * lz).max(0.0);
        let spec = lambert.powf(24.0);
        let base = mix(mix(bg, c, 0.35), c, lambert);
        mix(base, Color32::WHITE, spec * 0.85)
    };
    let (rings, segs) = (24, 72);
    let mut m = Mesh::default();
    m.colored_vertex(centre, shade(egui::Vec2::ZERO));
    for i in 1..=rings {
        let t = i as f32 / rings as f32;
        for j in 0..segs {
            let a = j as f32 / segs as f32 * std::f32::consts::TAU;
            let q = vec2(a.cos(), a.sin()) * t;
            m.colored_vertex(centre + q * r, shade(q));
        }
    }
    for j in 0..segs {
        m.add_triangle(0, 1 + j, 1 + (j + 1) % segs);
    }
    for i in 0..rings - 1 {
        let (a, b) = (1 + i * segs, 1 + (i + 1) * segs);
        for j in 0..segs {
            let k = (j + 1) % segs;
            m.add_triangle(a + j, b + j, b + k);
            m.add_triangle(a + j, b + k, a + k);
        }
    }
    p.add(Shape::mesh(m));
}

/// A building in elevation: a structure's tower, an architecture pack's
/// timber frame, a village's road and houses.
fn building(p: &egui::Painter, rect: Rect, spec: &Spec, ink: &Ink, rng: &mut Rng) {
    let (w, h) = (rect.width(), rect.height());
    let at = |x: f32, y: f32| rect.min + vec2(x / DESIGN.x * w, y / DESIGN.y * h);
    let s = w / DESIGN.x;
    let stroke = Stroke::new((2.5 * s).max(1.0), ink.line);
    let c = ink.accent;
    match spec.kind {
        Kind::VillagePack => {
            let road = Stroke::new((22.0 * s).max(2.0), c.gamma_multiply(0.8));
            p.add(egui::epaint::CubicBezierShape::from_points_stroke([at(1060.0, -10.0), at(1040.0, 260.0), at(1010.0, 420.0), at(960.0, 700.0)], false, Color32::TRANSPARENT, road));
            p.add(egui::epaint::CubicBezierShape::from_points_stroke([at(820.0, 700.0), at(940.0, 560.0), at(1120.0, 430.0), at(1260.0, 380.0)], false, Color32::TRANSPARENT, road));
            p.circle_stroke(at(1010.0, 430.0), 60.0 * s, Stroke::new((14.0 * s).max(1.5), c.gamma_multiply(0.8)));
            for _ in 0..9 {
                let (x, y) = (880.0 + rng.f() * 330.0, 80.0 + rng.f() * 560.0);
                let r = Rect::from_center_size(at(x, y), vec2(82.0 * s, 52.0 * s));
                let a = rng.f() - 0.5;
                let corners = [r.left_top(), r.right_top(), r.right_bottom(), r.left_bottom()].map(|q| r.center() + egui::emath::Rot2::from_angle(a) * (q - r.center()));
                p.add(Shape::convex_polygon(corners.to_vec(), ink.bg, stroke));
            }
        }
        Kind::ArchitecturePack => {
            let (l, r, eave, ridge, ground) = (850.0, 1260.0, 360.0, 110.0, 720.0);
            let mid = 1055.0;
            p.add(Shape::convex_polygon(vec![at(l, eave), at(mid, ridge), at(r, eave), at(r, ground), at(l, ground)], mix(ink.bg, c, 0.12), stroke));
            let beam = Stroke::new((4.0 * s).max(1.0), c);
            for (a, b) in [((l, eave), (r, eave)), ((mid, ridge), (mid, eave)), ((l, eave), (mid, 540.0)), ((r, eave), (mid, 540.0)), ((l, 540.0), (r, 540.0)), ((l + 60.0, eave + 40.0), (mid, ridge + 40.0))] {
                p.add(Shape::line_segment([at(a.0, a.1), at(b.0, b.1)], beam));
            }
            p.circle_stroke(at(mid, 250.0), 38.0 * s, stroke);
            p.rect_stroke(Rect::from_min_max(at(890.0, 580.0), at(960.0, 650.0)), 0.0, stroke, egui::StrokeKind::Middle);
            p.rect_stroke(Rect::from_min_max(at(1020.0, 600.0), at(1090.0, 720.0)), egui::CornerRadius { nw: (30.0 * s) as u8, ne: (30.0 * s) as u8, sw: 0, se: 0 }, stroke, egui::StrokeKind::Middle);
        }
        _ => {
            // A watchtower in elevation: walls, battlements, a door, slits.
            let half = 105.0 + rng.f() * 30.0;
            let (cx, top) = (1010.0, 150.0 + rng.f() * 40.0);
            let (l, r) = (cx - half, cx + half);
            let fill = mix(ink.bg, c, 0.18);
            p.add(Shape::convex_polygon(vec![at(l, top), at(r, top), at(r, 700.0), at(l, 700.0)], fill, stroke));
            let merlon = half * 2.0 / 5.0;
            for k in [0, 2, 4] {
                let x = l + k as f32 * merlon;
                let tall = if k == 2 { 70.0 } else { 45.0 };
                p.add(Shape::convex_polygon(vec![at(x, top - tall), at(x + merlon, top - tall), at(x + merlon, top), at(x, top)], fill, stroke));
            }
            let course = Stroke::new((1.5 * s).max(0.75), c.gamma_multiply(0.55));
            let mut y = top + 70.0;
            while y < 690.0 {
                p.add(Shape::line_segment([at(l, y), at(r, y)], course));
                y += 45.0 + rng.f() * 10.0;
            }
            p.rect(Rect::from_min_max(at(cx - 20.0, top + 60.0), at(cx + 20.0, top + 130.0)), (20.0 * s) as u8, fill, stroke, egui::StrokeKind::Middle);
            p.rect(Rect::from_min_max(at(cx - 32.0, 600.0), at(cx + 32.0, 700.0)), egui::CornerRadius { nw: (32.0 * s) as u8, ne: (32.0 * s) as u8, sw: 0, se: 0 }, fill, stroke, egui::StrokeKind::Middle);
            // Fallen stones at its foot.
            for (x, y, a) in [(cx + half + 70.0, 650.0, 0.5f32), (cx - half - 60.0, 680.0, -0.3)] {
                let r = Rect::from_center_size(at(x, y), vec2(34.0 * s, 26.0 * s));
                let corners = [r.left_top(), r.right_top(), r.right_bottom(), r.left_bottom()].map(|q| r.center() + egui::emath::Rot2::from_angle(a) * (q - r.center()));
                p.add(Shape::convex_polygon(corners.to_vec(), ink.bg, stroke));
            }
        }
    }
}

fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let m = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgba_unmultiplied(m(a.r(), b.r()), m(a.g(), b.g()), m(a.b(), b.b()), m(a.a(), b.a()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spec(kind: Kind) -> Spec {
        Spec { key: "massif.test@1.0.0".into(), kind, title: "Winter Brushes".into(), creator: "Massif".into(), facts: Vec::new(), extra: vec!["Massif 1.4+".into(), "CC0".into()], hint: String::new(), blurb: String::new(), about: Vec::new(), art: Source::default() }
    }

    #[test]
    fn the_text_fits_every_card_from_the_smallest() {
        for width in [230.0, 260.0, 320.0, 480.0, 720.0, 1200.0] {
            let size = vec2(width, width * 9.0 / 16.0);
            let l = Layout::of(size);
            assert!(l.top + l.block_height() <= size.y - 6.0, "{width}: {} of {}", l.top + l.block_height(), size.y);
            assert!(l.kind_size >= 8.5 && l.title_size >= 15.0 && l.chip_size >= 9.5, "{width}: readable");
            assert!(l.title_width <= width - l.pad, "{width}: the title stays in the card");
        }
        // At the design's size, the design's numbers.
        let l = Layout::of(DESIGN);
        assert_eq!((l.pad, l.top, l.title_size, l.chip_height), (96.0, 112.0, 68.0, 53.0));
    }

    #[test]
    fn facts_are_the_creators_or_found() {
        let mut s = spec(Kind::BrushPack);
        assert_eq!(facts(&s, None), ["Sculpt + paint", "Massif 1.4+", "CC0"]);
        assert_eq!(facts(&s, Some("6 brushes")), ["6 brushes", "Massif 1.4+", "CC0"]);
        s.facts = vec!["One".into(), " ".into(), "Two".into(), "Three".into(), "Four".into()];
        assert_eq!(facts(&s, Some("6 brushes")), ["One", "Two", "Three"]);
        assert_eq!(short_licence("CC0-1.0"), "CC0");
        assert_eq!(short_licence("CC-BY-SA-4.0"), "CC BY-SA");
        assert_eq!(short_licence("MIT"), "MIT");
        assert_eq!(short_range(">=1.20.0"), "1.20+");
        assert_eq!(short_range("1.21.4"), "1.21.4");
    }

    #[test]
    fn every_kind_has_its_colour_and_words() {
        let mut colours: Vec<Color32> = Kind::ALL.iter().map(|&k| accent(k)).collect();
        colours.sort_by_key(|c| c.to_array());
        colours.dedup();
        assert_eq!(colours.len(), Kind::ALL.len());
        assert!(Kind::ALL.iter().all(|&k| !label(k).is_empty() && !ghost(k).is_empty() && ghost(k) == ghost(k).to_uppercase()));
        assert_eq!(accent(Kind::Map), Color32::from_rgb(0x58, 0xB3, 0x9A));
    }

    #[test]
    fn brushes_are_three_a_row() {
        let brush = image::DynamicImage::ImageLuma8(image::GrayImage::from_fn(64, 64, |x, y| image::Luma([if (x as i32 - 32).pow(2) + (y as i32 - 32).pow(2) < 400 { 255 } else { 0 }])));
        assert!(brush_grid(std::slice::from_ref(&brush)).is_none(), "one brush: the picture instead");
        let two = brush_grid(&vec![brush.clone(); 2]).unwrap();
        assert_eq!((two.width(), two.height()), (2 * 256 + 12, 256));
        let six = brush_grid(&vec![brush; 6]).unwrap();
        assert_eq!((six.width(), six.height()), (3 * 256 + 2 * 12, 2 * 256 + 12), "three a row, two rows");
        let px = six.to_rgba8();
        assert!(px.get_pixel(128, 128)[0] > 200 && px.get_pixel(20, 20)[0] < 40, "white on dark");
    }

    #[test]
    fn contours_step_inwards_to_the_summit() {
        let side = 64;
        let heights = made_up_heights(7, side);
        let (levels, peak) = contours(&heights, side);
        assert_eq!(levels.len(), 6);
        assert!(levels.iter().all(|l| !l.is_empty()));
        // Each level encloses less than the one below: fewer segments, and
        // every segment is a step (horizontal or vertical).
        assert!(levels.first().unwrap().len() > levels.last().unwrap().len());
        assert!(levels.iter().flatten().all(|[a, b]| a.x == b.x || a.y == b.y));
        let p = peak.unwrap();
        assert!((0.3..0.75).contains(&p.x) && (0.3..0.75).contains(&p.y), "{p:?}");
        // The same id, the same map; a flat map, none.
        assert_eq!(made_up_heights(7, side), heights);
        assert!(contours(&vec![0.5; side * side], side).0.is_empty());
    }

    #[test]
    fn a_package_folder_gives_its_count_and_drawing() {
        let d = std::env::temp_dir().join(format!("massif-cover-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("brushes")).unwrap();
        let disc = image::RgbImage::from_fn(32, 32, |x, y| if (x as i32 - 16).pow(2) + (y as i32 - 16).pow(2) < 64 { image::Rgb([255, 255, 255]) } else { image::Rgb([0, 0, 0]) });
        for name in ["a.png", "b.png", "c.png"] {
            disc.save(d.join("brushes").join(name)).unwrap();
        }
        let mut s = spec(Kind::BrushPack);
        s.art.dir = Some(d.clone());
        let cache = d.join("covers");
        let p = prepare(&s, Some(&cache));
        assert_eq!(p.count.as_deref(), Some("3 brushes"));
        assert_eq!(p.image.as_ref().map(|i| i.size), Some([RENDER_SIDE as usize; 2]));
        // Kept for the next start, read from there.
        assert!(cache_file(&cache, &s).is_file());
        std::fs::remove_dir_all(d.join("brushes")).unwrap();
        assert!(prepare(&s, Some(&cache)).image.is_some());
        std::fs::remove_dir_all(d).unwrap();
    }

    /// The design's eleven covers, as the Figma file has them: each alone at
    /// the design's size (`cover-<kind>.png`, 600 × 337.5 points, 1200 × 675
    /// pixels at 2×) and all at a card's size (`covers-cards.png`). Renders
    /// with MASSIF_SNAPSHOT_DIR.
    #[test]
    fn the_covers_render() {
        let Some(dir) = std::env::var_os("MASSIF_SNAPSHOT_DIR").map(PathBuf::from) else {
            return;
        };
        let brushes = std::env::temp_dir().join(format!("massif-cover-render-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&brushes);
        std::fs::create_dir_all(brushes.join("brushes")).unwrap();
        // The real snowflake when the extensions' repository is beside, else a star.
        let real = PathBuf::from(std::env::var("HOME").unwrap_or_default()).join("Documents/Massif-extensions/packages/massif/mountains-brushes/brushes/massif.png");
        if std::fs::copy(&real, brushes.join("brushes/snowflake.png")).is_err() {
            image::RgbImage::from_fn(128, 128, |x, y| {
                let (dx, dy) = (x as f32 - 64.0, y as f32 - 64.0);
                let a = dy.atan2(dx);
                if (dx * dx + dy * dy).sqrt() < 20.0 + 38.0 * (3.0 * a).cos().abs().powf(8.0) { image::Rgb([255, 255, 255]) } else { image::Rgb([0, 0, 0]) }
            })
            .save(brushes.join("brushes/snowflake.png"))
            .unwrap();
        }
        let specs: Vec<Spec> = [
            (Kind::Map, "Canyon Country", "Massif", ["4096 × 4096", "Java 1.21", "12 biomes"]),
            (Kind::BrushPack, "Winter Brushes", "Massif", ["6 brushes", "Sculpt + paint", "CC0"]),
            (Kind::TreePack, "Alpine Conifers", "Hugo", ["24 trees", "8 shapes", "Snowy taiga"]),
            (Kind::Extension, "Conquest Reforged Tools", "Hugo", ["Lua", "3 tools", "CR 1.21"]),
            (Kind::MaterialPack, "Weathered Stone", "Massif", ["8 materials", "Vanilla", "Cliffs"]),
            (Kind::GraphTemplate, "Winter Colours", "Massif", ["3 composites", "SatMap", "1.4+"]),
            (Kind::Structure, "Ruined Watchtower", "Hugo", ["3 structures", ".schem", "Loot"]),
            (Kind::Shader, "Golden Hour Water", "Hugo", ["Render", "WGSL", "Water"]),
            (Kind::VillagePack, "Medieval Plains Village", "Hugo", ["14 buildings", "Plains", "Massif 1.5"]),
            (Kind::ArchitecturePack, "Timber Frame Houses", "Hugo", ["Luau", "Conquest", "Massif 1.5"]),
            (Kind::Preset, "Lush Forest Floor", "Hugo", ["Ground cover", "5 settings", "Forest"]),
        ]
        .into_iter()
        .map(|(kind, title, creator, facts)| Spec {
            key: format!("example.{}@1.0.0", ghost(kind).to_lowercase()),
            kind,
            title: title.into(),
            creator: creator.into(),
            facts: facts.map(str::to_owned).to_vec(),
            extra: Vec::new(),
            hint: title.into(),
            blurb: String::new(),
            about: Vec::new(),
            art: Source { dir: (kind == Kind::BrushPack).then(|| brushes.clone()), ..Default::default() },
        })
        .collect();
        let shoot = |size: egui::Vec2, cols: usize, specs: Vec<Spec>, name: &str| {
            let gap = 16.0;
            let rows = specs.len().div_ceil(cols);
            let total = vec2(cols as f32 * (size.x + gap) + gap, rows as f32 * (size.y + gap) + gap);
            let mut h = egui_kittest::Harness::builder().with_size(total).with_pixels_per_point(2.0).with_accessibility_check(false).wgpu().build_ui_state(
                move |ui, covers: &mut Covers| {
                    crate::theme::install(ui.ctx());
                    ui.ctx().set_visuals(egui::Visuals::dark());
                    let bg = Color32::from_rgb(10, 10, 11);
                    ui.painter().rect_filled(ui.max_rect().expand(20.0), 0, bg);
                    for (k, spec) in specs.iter().enumerate() {
                        let at = pos2(gap + (k % cols) as f32 * (size.x + gap), gap + (k / cols) as f32 * (size.y + gap));
                        let ctx = ui.ctx().clone();
                        let data = covers.get(&ctx, spec);
                        paint(ui, Rect::from_min_size(at, size), 0.0, spec, data, bg, false);
                    }
                },
                Covers::default(),
            );
            for _ in 0..40 {
                h.run_steps(2);
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
            h.render().unwrap().save(dir.join(name)).unwrap();
        };
        for spec in &specs {
            shoot(vec2(600.0, 337.5), 1, vec![spec.clone()], &format!("cover-{}.png", ghost(spec.kind).to_lowercase()));
        }
        shoot(vec2(256.0, 144.0), 4, specs, "covers-cards.png");
        let _ = std::fs::remove_dir_all(brushes);
    }

    /// A tree sheet's plain ground is made clear, the trees kept.
    #[test]
    fn a_sheet_ground_is_made_clear() {
        let mut img = image::RgbaImage::from_pixel(32, 32, image::Rgba([20, 20, 22, 255]));
        for y in 10..20 {
            for x in 12..18 {
                img.put_pixel(x, y, image::Rgba([40, 120, 50, 255]));
            }
        }
        let out = clear_ground(image::DynamicImage::ImageRgba8(img)).to_rgba8();
        assert_eq!(out.get_pixel(0, 0)[3], 0);
        assert_eq!(out.get_pixel(15, 15)[3], 255);
    }

    /// A brush pack's cover shows its brushes, two a row, on a clear
    /// ground.
    #[test]
    fn brush_tiles_show_each_brush() {
        let dome = image::DynamicImage::ImageLuma8(image::GrayImage::from_fn(64, 64, |x, y| {
            let d = ((x as f32 - 32.0).powi(2) + (y as f32 - 32.0).powi(2)).sqrt();
            image::Luma([(255.0 * (1.0 - d / 30.0).max(0.0)) as u8])
        }));
        let img = brush_tiles(&[dome.clone(), dome.clone(), dome.clone(), dome], Color32::from_rgb(240, 138, 60)).expect("tiles").to_rgba8();
        let side = RENDER_SIDE;
        assert_eq!(img.get_pixel(side / 2, side / 2)[3], 0, "the gap between the tiles");
        assert!(img.get_pixel(side / 4, side / 4)[3] > 200, "a brush's top");
    }
}

