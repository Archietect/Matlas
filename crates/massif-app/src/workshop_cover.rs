//! The Workshop's card covers, drawn by Massif from a package's metadata so
//! that every card shares one structure (see `docs/workshop-design.md`): a
//! dark card, the kind in small capitals in its colour, the title, "by" its
//! creator, two or three facts in chips, a giant ghost word along the
//! bottom, and on the right a drawing of the kind that bleeds off the edge.
//! The creator's own pictures stay on the package's page.
//!
//! What a drawing needs from the package (a brush's image, a map's heights,
//! a material's texture, a node graph's size, an extension's first lines)
//! is read on a thread, from the installed folder or from the file the index
//! names beside the icon, and kept: in memory for the window, as a PNG in
//! the packages folder's `covers/` for the next start. Without it the
//! drawing is made from the package's id, the same each time.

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
/// The side of the images a cover keeps (a brush, a texture, heights).
const ART_SIDE: u32 = 256;
/// The side of a brush's stamp, larger: it is drawn large.
const STAMP_SIDE: u32 = 448;
/// Bumped when what is kept in `covers/` changes.
const CACHE_FORMAT: u32 = 3;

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
    /// The package's icon, resolved: a brush pack's stamp when nothing else.
    pub icon: Option<String>,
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
    /// A brush's stamp (white, its rim in the colour) or a material's
    /// texture.
    pub image: Option<ColorImage>,
    /// A map's heights, 0 to 1, `side × side`.
    pub heights: Option<Vec<f32>>,
    /// An extension's first lines.
    pub lines: Vec<String>,
    /// The nodes of a node graph's first graph.
    pub nodes: usize,
    /// What the package holds, counted: `6 brushes`.
    pub count: Option<String>,
}

enum State {
    Loading(Receiver<Prepared>),
    Ready(Ready),
}

/// A drawing's data, ready to draw.
pub struct Ready {
    pub texture: Option<TextureHandle>,
    pub contours: Vec<Vec<[Pos2; 2]>>,
    pub peak: Option<Pos2>,
    pub lines: Vec<String>,
    pub nodes: usize,
    pub count: Option<String>,
}

/// The covers' drawings, read once each.
#[derive(Default)]
pub struct Covers {
    /// Where the drawings are kept between starts (`<packages>/covers`).
    pub dir: Option<PathBuf>,
    states: HashMap<String, State>,
}

impl Covers {
    /// The drawing's data for `spec`, read on a thread the first time.
    pub fn get(&mut self, ctx: &egui::Context, spec: &Spec) -> Option<&Ready> {
        let state = self.states.entry(spec.key.clone()).or_insert_with(|| {
            let (tx, rx) = channel();
            let (spec, dir, ctx) = (spec.clone(), self.dir.clone(), ctx.clone());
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

    /// Forget the drawings of `id` (installed or removed: read again).
    pub fn forget(&mut self, id: &str) {
        self.states.retain(|k, _| k.split('@').next() != Some(id));
    }
}

fn ready(ctx: &egui::Context, spec: &Spec, p: Prepared) -> Ready {
    let nearest = spec.kind == Kind::MaterialPack;
    let texture = p.image.map(|img| ctx.load_texture(format!("cover {}", spec.key), img, if nearest { egui::TextureOptions::NEAREST } else { egui::TextureOptions::LINEAR }));
    let (contours, peak) = match &p.heights {
        Some(h) => contours(h, ART_SIDE as usize),
        None => (Vec::new(), None),
    };
    Ready { texture, contours, peak, lines: p.lines, nodes: p.nodes, count: p.count }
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
            Kind::GraphTemplate => p.nodes = graph_nodes(dir, spec.art.show.as_deref()),
            Kind::Extension | Kind::ArchitecturePack => p.lines = first_lines(dir, spec.art.show.as_deref()),
            _ => {}
        }
    }
    if !matches!(spec.kind, Kind::BrushPack | Kind::MaterialPack | Kind::Map) {
        return p;
    }
    // Kept from before?
    let kept = cache.map(|c| cache_file(c, spec));
    if let Some(img) = kept.as_ref().and_then(|f| image::open(f).ok()) {
        place(&mut p, spec.kind, img);
        return p;
    }
    let read = |rel: &str| dir.and_then(|d| image::open(d.join(rel)).ok());
    let fetched = |url: &str| crate::workshop::fetch_picture(url).and_then(|b| image::load_from_memory(&b).ok());
    let mut source = spec.art.show.as_deref().and_then(read);
    if source.is_none()
        && let Some(d) = dir
    {
        source = match spec.kind {
            Kind::BrushPack => first_file(&d.join("brushes"), &["png", "jpg", "jpeg"]).and_then(|f| image::open(f).ok()),
            Kind::Map => first_file(d, &["massif"]).and_then(|f| massif_format::read_thumbnail(&f).ok().flatten()).and_then(|b| image::load_from_memory(&b).ok()),
            _ => first_file(&d.join("textures"), &["png"]).and_then(|f| image::open(f).ok()),
        };
    }
    if source.is_none() {
        source = spec.art.url.as_deref().and_then(fetched);
    }
    if source.is_none() && spec.kind == Kind::BrushPack {
        source = spec.art.icon.as_deref().and_then(fetched);
    }
    let made = match (spec.kind, source) {
        (Kind::BrushPack, Some(img)) => Some(if is_relief(&img) { relief(&img, accent(spec.kind)) } else { stamp(&img, accent(spec.kind)) }),
        (Kind::MaterialPack, Some(img)) => Some(image::DynamicImage::ImageRgba8(img.resize_exact(16, 16, image::imageops::FilterType::Triangle).to_rgba8())),
        (Kind::Map, Some(img)) => Some(image::DynamicImage::ImageLuma8(img.resize_exact(ART_SIDE, ART_SIDE, image::imageops::FilterType::Triangle).blur(1.5).to_luma8())),
        _ => None,
    };
    if let Some(img) = made {
        if let Some(f) = &kept {
            let _ = std::fs::create_dir_all(f.parent().expect("a folder"));
            let _ = img.save(f);
        }
        place(&mut p, spec.kind, img);
    }
    p
}

fn place(p: &mut Prepared, kind: Kind, img: image::DynamicImage) {
    if kind == Kind::Map {
        let g = img.resize_exact(ART_SIDE, ART_SIDE, image::imageops::FilterType::Triangle).to_luma8();
        p.heights = Some(g.as_raw().iter().map(|&v| v as f32 / 255.0).collect());
    } else {
        let rgba = img.to_rgba8();
        p.image = Some(ColorImage::from_rgba_unmultiplied([rgba.width() as usize, rgba.height() as usize], rgba.as_raw()));
    }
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

/// The nodes of the graph shown (or the package's first graph).
fn graph_nodes(dir: &Path, show: Option<&str>) -> usize {
    let file = show.map(|s| dir.join(s)).filter(|p| p.is_file()).or_else(|| first_file(&dir.join("composites"), &["json"])).or_else(|| first_file(&dir.join("graphs"), &["json"]));
    let Some(v) = file.and_then(|f| std::fs::read(f).ok()).and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok()) else { return 0 };
    let nodes = |v: &serde_json::Value| v.get("nodes").map_or(0, |n| n.as_object().map_or_else(|| n.as_array().map_or(0, Vec::len), serde_json::Map::len));
    nodes(&v).max(v.get("graph").map_or(0, nodes))
}

/// The first lines of the script shown (or the package's entry).
fn first_lines(dir: &Path, show: Option<&str>) -> Vec<String> {
    let manifest = std::fs::read(dir.join(massif_core::package::MANIFEST)).ok().and_then(|b| massif_core::package::Manifest::parse(&b).ok());
    let file = show.map(str::to_owned).or_else(|| manifest.and_then(|m| m.entry));
    let Some(text) = file.and_then(|f| std::fs::read_to_string(dir.join(f)).ok()) else { return Vec::new() };
    text.lines().map(str::trim_end).filter(|l| !l.trim().is_empty() && !l.trim_start().starts_with("--")).take(7).map(|l| l.chars().take(40).collect()).collect()
}

/// Whether a brush is a landform rather than a shape: a greyscale image
/// with a dark ground whose painted part is mostly in between black and
/// white (a 16-bit heightfield, say). Its stamp would be a blur.
pub fn is_relief(img: &image::DynamicImage) -> bool {
    if img.color().has_alpha() || img.color().has_color() {
        return false;
    }
    let g = img.resize_exact(64, 64, image::imageops::FilterType::Triangle).to_luma16();
    let v: Vec<f32> = g.pixels().map(|p| p[0] as f32 / 65535.0).collect();
    let dark = [0, 63, 64 * 63, 64 * 64 - 1].iter().all(|&i| v[i] < 0.1);
    let painted = v.iter().filter(|&&x| x > 0.05).count();
    let between = v.iter().filter(|&&x| x > 0.05 && x < 0.85).count();
    dark && painted > 0 && between * 2 > painted
}

/// A landform brush as its relief, lit from the north-west as the packs'
/// own sheets show it: its heights read at their full 16 bits, the lit
/// slopes white, the shaded ones and the foot in `colour`, clear where it
/// does not paint.
pub fn relief(img: &image::DynamicImage, colour: Color32) -> image::DynamicImage {
    let side = STAMP_SIDE as usize;
    let inner = STAMP_SIDE * 7 / 8;
    let off = ((STAMP_SIDE - inner) / 2) as usize;
    let g = img.resize_exact(inner, inner, image::imageops::FilterType::CatmullRom).to_luma16();
    let n = inner as usize;
    let h = |x: usize, y: usize| g.get_pixel(x.min(n - 1) as u32, y.min(n - 1) as u32)[0] as f32 / 65535.0;
    let light = { let (x, y, z) = (-1.0f32, -1.0, 1.3); let l = (x * x + y * y + z * z).sqrt(); (x / l, y / l, z / l) };
    let relief = n as f32 * 0.3;
    let mut out = image::RgbaImage::new(STAMP_SIDE, STAMP_SIDE);
    let accent = [colour.r() as f32, colour.g() as f32, colour.b() as f32];
    for y in 0..n {
        for x in 0..n {
            let v = h(x, y);
            let a = ((v - 0.004) / 0.03).clamp(0.0, 1.0);
            if a <= 0.0 {
                continue;
            }
            let dx = (h(x + 1, y) - h(x.saturating_sub(1), y)) * 0.5 * relief;
            let dy = (h(x, y + 1) - h(x, y.saturating_sub(1))) * 0.5 * relief;
            let l = (dx * dx + dy * dy + 1.0).sqrt();
            let lit = ((-dx * light.0 - dy * light.1 + light.2) / l).clamp(0.0, 1.0);
            let bright = 0.18 + 0.82 * lit;
            // Colour at the foot and in the shade, white on the heights in the light.
            let t = (v * 1.6).min(1.0) * lit;
            let px: Vec<u8> = (0..3).map(|k| ((accent[k] * (1.0 - t) + 255.0 * t) * bright).clamp(0.0, 255.0) as u8).collect();
            out.put_pixel((x + off) as u32, (y + off) as u32, image::Rgba([px[0], px[1], px[2], (a * 255.0) as u8]));
        }
    }
    let _ = side;
    image::DynamicImage::ImageRgba8(out)
}

/// A brush as its stamp: white where it paints, its rim in `colour`, clear
/// elsewhere. Pictures with a background of their own (an icon) are read
/// against it; a light background is a dark brush.
pub fn stamp(img: &image::DynamicImage, colour: Color32) -> image::DynamicImage {
    let side = STAMP_SIDE as usize;
    // The brush a little inside the square: room for its rim.
    let inner = STAMP_SIDE * 7 / 8;
    let small = img.resize_exact(inner, inner, image::imageops::FilterType::CatmullRom).to_rgba8();
    let corner = *small.get_pixel(0, 0);
    let mut rgba = image::RgbaImage::from_pixel(STAMP_SIDE, STAMP_SIDE, corner);
    image::imageops::replace(&mut rgba, &small, ((STAMP_SIDE - inner) / 2) as i64, ((STAMP_SIDE - inner) / 2) as i64);
    let lum = |p: &image::Rgba<u8>| (0.2126 * p[0] as f32 + 0.7152 * p[1] as f32 + 0.0722 * p[2] as f32) / 255.0 * (p[3] as f32 / 255.0);
    let corners = [small.get_pixel(0, 0), small.get_pixel(inner - 1, 0), small.get_pixel(0, inner - 1), small.get_pixel(inner - 1, inner - 1)];
    let bg = corners.iter().map(|p| lum(p)).sum::<f32>() / 4.0;
    let transparent = corners.iter().all(|p| p[3] < 16);
    let mask: Vec<f32> = rgba
        .pixels()
        .map(|p| {
            if transparent {
                p[3] as f32 / 255.0 * if lum(p) * 255.0 / p[3].max(1) as f32 > 0.25 { 1.0 } else { 0.0 }
            } else if bg > 0.5 {
                ((bg - lum(p)) / bg.max(0.05)).clamp(0.0, 1.0)
            } else {
                ((lum(p) - bg) / (1.0 - bg).max(0.05)).clamp(0.0, 1.0)
            }
        })
        .collect();
    // The rim: how far each pixel is from the brush (two passes).
    let mut dist: Vec<f32> = mask.iter().map(|&m| if m > 0.5 { 0.5 - m } else { f32::MAX / 2.0 }).collect();
    let (a, d) = (1.0f32, std::f32::consts::SQRT_2);
    for y in 0..side {
        for x in 0..side {
            let i = y * side + x;
            let mut v = dist[i];
            if x > 0 {
                v = v.min(dist[i - 1] + a);
            }
            if y > 0 {
                v = v.min(dist[i - side] + a);
                if x > 0 {
                    v = v.min(dist[i - side - 1] + d);
                }
                if x + 1 < side {
                    v = v.min(dist[i - side + 1] + d);
                }
            }
            dist[i] = v;
        }
    }
    for y in (0..side).rev() {
        for x in (0..side).rev() {
            let i = y * side + x;
            let mut v = dist[i];
            if x + 1 < side {
                v = v.min(dist[i + 1] + a);
            }
            if y + 1 < side {
                v = v.min(dist[i + side] + a);
                if x + 1 < side {
                    v = v.min(dist[i + side + 1] + d);
                }
                if x > 0 {
                    v = v.min(dist[i + side - 1] + d);
                }
            }
            dist[i] = v;
        }
    }
    let rim = side as f32 * 0.022;
    let out = image::RgbaImage::from_fn(STAMP_SIDE, STAMP_SIDE, |x, y| {
        let i = y as usize * side + x as usize;
        let m = mask[i];
        let r = (rim + 0.5 - dist[i]).clamp(0.0, 1.0).max(m);
        let mix = |c: u8| (c as f32 + (255.0 - c as f32) * m) as u8;
        image::Rgba([mix(colour.r()), mix(colour.g()), mix(colour.b()), (r * 255.0) as u8])
    });
    image::DynamicImage::ImageRgba8(out)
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

/// The cover's colours: the design's dark card (light in neither theme, as
/// a poster), plainer still with high contrast.
struct Ink {
    bg: Color32,
    title: Color32,
    credit: Color32,
    chip: Color32,
    chip_line: Color32,
    ghost: Color32,
    line: Color32,
    accent: Color32,
}

fn ink(pal: &Palette, kind: Kind) -> Ink {
    if pal.high {
        return Ink { bg: Color32::BLACK, title: Color32::WHITE, credit: Color32::WHITE, chip: Color32::WHITE, chip_line: Color32::WHITE, ghost: Color32::from_gray(34), line: Color32::WHITE, accent: accent(kind) };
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

/// Draw the cover of `spec` in `rect`, `outside` the colour around it (its
/// round corners are cut in it), `data` its drawing's data once read.
pub fn paint(ui: &Ui, rect: Rect, spec: &Spec, data: Option<&Ready>, outside: Color32, hovered: bool) {
    let pal = Palette::of(ui);
    let ink = ink(&pal, spec.kind);
    let l = Layout::of(rect.size());
    let p = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
    p.rect_filled(rect, 0.0, ink.bg);
    // The ghost word, cut by the bottom edge.
    let ghost = text(ui, ghost(spec.kind), l.ghost_size, 860.0, ink.ghost, -l.ghost_size * 0.02, None);
    p.galley(pos2(rect.left() + l.pad - l.ghost_size * 0.06, rect.bottom() - l.ghost_size * 0.82), ghost, ink.ghost);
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
    let mut x = left;
    for f in facts(spec, data.and_then(|d| d.count.as_deref())) {
        let g = text(ui, &f, l.chip_size, 500.0, ink.chip, 0.0, None);
        let w = g.size().x + l.chip_size * 1.1;
        if x + w > rect.right() - l.pad * 0.5 {
            break;
        }
        let chip = Rect::from_min_size(pos2(x, y), vec2(w, l.chip_height));
        p.rect(chip, theme::PILL, ink.bg, Stroke::new(1.0, ink.chip_line), egui::StrokeKind::Inside);
        p.galley(pos2(chip.left() + l.chip_size * 0.55, chip.center().y - g.size().y / 2.0), g, ink.chip);
        x += w + l.chip_size * 0.5;
    }
    // The round corners, then the frame.
    corners(&p, rect, theme::CARD_RADIUS as f32, outside);
    let frame = if hovered { ink.accent.gamma_multiply(0.8) } else if pal.high { Color32::WHITE } else { Color32::from_gray(44) };
    p.rect_stroke(rect, theme::CARD_RADIUS, Stroke::new(1.0, frame), egui::StrokeKind::Inside);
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
        Kind::Map => {
            let area = Rect::from_min_max(at(500.0, -60.0), at(1260.0, 700.0));
            let made;
            let (levels, peak) = match data.filter(|d| !d.contours.is_empty()) {
                Some(d) => (&d.contours, d.peak),
                None => {
                    made = contours(&made_up_heights(spec.seed(), 96), 96);
                    (&made.0, made.1)
                }
            };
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
            let centre = at(1020.0, 390.0);
            let side = h * 1.12;
            let r = Rect::from_center_size(centre, vec2(side, side));
            match data.and_then(|d| d.texture.as_ref()) {
                Some(t) => {
                    p.image(t.id(), r, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
                }
                None => {
                    // A soft round brush, its rim in the colour.
                    p.circle_filled(centre, side * 0.36, c);
                    p.circle_filled(centre, side * 0.33, ink.line);
                }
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
            let n = data.map_or(0, |d| d.nodes).clamp(3, 6);
            let slots = [(830.0, 130.0), (1015.0, 70.0), (1015.0, 300.0), (860.0, 460.0), (1030.0, 520.0), (1180.0, 230.0)];
            let size = vec2(200.0 * s, 130.0 * s);
            let rects: Vec<Rect> = slots[..n].iter().map(|&(x, y)| Rect::from_min_size(at(x, y), size)).collect();
            let wire = Stroke::new(line(3.0), mix(c, ink.bg, 0.15));
            for (a, b) in [(0usize, 1usize), (0, 2), (3, 4), (2, 5), (1, 5), (3, 2)] {
                if a < n && b < n {
                    let (from, to) = (rects[a].right_center(), rects[b].left_center());
                    let mid = (to.x - from.x).abs().max(20.0 * s) * 0.5;
                    let pts = [from, from + vec2(mid, 0.0), to - vec2(mid, 0.0), to];
                    p.add(egui::epaint::CubicBezierShape::from_points_stroke(pts, false, Color32::TRANSPARENT, wire));
                }
            }
            for r in &rects {
                p.rect(*r, 10.0 * s, ink.bg, Stroke::new(line(2.5), ink.line), egui::StrokeKind::Inside);
                p.rect_filled(Rect::from_min_size(r.min, vec2(r.width(), 9.0 * s)), egui::CornerRadius { nw: (10.0 * s) as u8, ne: (10.0 * s) as u8, sw: 0, se: 0 }, c);
                p.rect_filled(Rect::from_min_size(r.min + vec2(24.0 * s, 34.0 * s), vec2(r.width() * 0.5, 7.0 * s)), 4.0 * s, Color32::from_gray(120));
                for q in [r.left_center(), r.right_center()] {
                    p.circle(q, 9.0 * s, ink.bg, Stroke::new(line(2.5), ink.line));
                }
            }
        }
        Kind::Structure | Kind::ArchitecturePack | Kind::VillagePack => building(p, rect, spec, ink, &mut rng),
        Kind::Preset => {
            for k in 0..5 {
                let y = 150.0 + k as f32 * 96.0;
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
            p.rect(panel, 18.0 * s, mix(ink.bg, Color32::BLACK, 0.3), Stroke::new(line(2.0), Color32::from_gray(52)), egui::StrokeKind::Inside);
            let default = ["function on_brush(pos)", "  local b = map:block(pos)", "  if b.slab then", "    map:layer(pos, \"cliff\")", "  end", "end"];
            let lines: Vec<String> = match data.filter(|d| !d.lines.is_empty()) {
                Some(d) => d.lines.clone(),
                None => default.iter().map(|s| (*s).to_owned()).collect(),
            };
            let size = (24.0 * s).max(7.0);
            let pp = p.with_clip_rect(panel.shrink(1.0).intersect(p.clip_rect()));
            for (k, l) in lines.iter().enumerate() {
                let keyword = ["function", "end", "local", "if", "return", "for"].iter().any(|w| l.trim_start().starts_with(w));
                let colour = if keyword { c } else { Color32::from_gray(190) };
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
        Spec { key: "massif.test@1.0.0".into(), kind, title: "Winter Brushes".into(), creator: "Massif".into(), facts: Vec::new(), extra: vec!["Massif 1.4+".into(), "CC0".into()], hint: String::new(), art: Source::default() }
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
    fn a_landform_brush_is_drawn_in_relief() {
        // A 16-bit dome: a landform, drawn lit, not a blur.
        let n = 128u32;
        let dome = image::DynamicImage::ImageLuma16(image::ImageBuffer::from_fn(n, n, |x, y| {
            let d = ((x as f32 - 64.0).powi(2) + (y as f32 - 64.0).powi(2)).sqrt() / 50.0;
            image::Luma([((1.0 - d).max(0.0).powi(2) * 65535.0) as u16])
        }));
        assert!(is_relief(&dome));
        let r = relief(&dome, accent(Kind::BrushPack)).to_rgba8();
        let c = STAMP_SIDE / 2;
        let (nw, se) = (r.get_pixel(c - 60, c - 60), r.get_pixel(c + 60, c + 60));
        assert!(nw[3] == 255 && se[3] == 255);
        assert!(nw[0] as u32 + nw[1] as u32 + nw[2] as u32 > 2 * (se[0] as u32 + se[1] as u32 + se[2] as u32), "lit from the north-west: {nw:?} {se:?}");
        assert_eq!(r.get_pixel(2, 2)[3], 0, "clear where it does not paint");
        // A hard-edged shape stays a stamp.
        let disc = image::DynamicImage::ImageLuma8(image::ImageBuffer::from_fn(n, n, |x, y| image::Luma([if (x as i32 - 64).pow(2) + (y as i32 - 64).pow(2) < 40 * 40 { 255 } else { 0 }])));
        assert!(!is_relief(&disc));
    }

    #[test]
    fn a_brush_becomes_its_stamp_whatever_its_background() {
        // A white disc on black, then the same on an icon's blue.
        let disc = |bg: [u8; 3]| {
            image::DynamicImage::ImageRgb8(image::RgbImage::from_fn(64, 64, |x, y| {
                let (dx, dy) = (x as f32 - 32.0, y as f32 - 32.0);
                if dx * dx + dy * dy < 200.0 { image::Rgb([255, 255, 255]) } else { image::Rgb(bg) }
            }))
        };
        for bg in [[0, 0, 0], [30, 60, 110]] {
            let s = stamp(&disc(bg), accent(Kind::BrushPack)).to_rgba8();
            let mid = s.get_pixel(STAMP_SIDE / 2, STAMP_SIDE / 2);
            assert!(mid[3] == 255 && mid[0] > 240 && mid[2] > 240, "{bg:?}: white inside, {mid:?}");
            assert_eq!(s.get_pixel(2, 2)[3], 0, "{bg:?}: clear outside");
            // Just past the disc's edge, the rim in the colour.
            let r = (200f32.sqrt() / 64.0 * (STAMP_SIDE * 7 / 8) as f32) as u32 + 7;
            let rim = s.get_pixel(STAMP_SIDE / 2 + r, STAMP_SIDE / 2);
            assert!(rim[3] > 200 && rim[0] as i32 > rim[2] as i32 + 60, "{bg:?}: an orange rim, {rim:?}");
        }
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
        assert_eq!(p.image.as_ref().map(|i| i.size), Some([STAMP_SIDE as usize; 2]));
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
                        paint(ui, Rect::from_min_size(at, size), spec, data, bg, false);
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
}
