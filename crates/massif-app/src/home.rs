//! The home screen: where Massif opens, and where a new map is made.
//!
//! No map is shown before there is one. On the left, the ways in — a new
//! map, a map from a height map, a map of one's own to open, a WorldPainter
//! world to import — and the maps opened lately; in the middle, the
//! settings of a new map with its preview. Behind them, ridges drawn in
//! dots, lit by the accent colour.

use crate::backdrop;
use crate::theme::{self, Icon, Palette, RichTextExt};
use crate::widgets::{Field, Part, button_group, input_group};
use egui::{Align, Align2, Color32, CursorIcon, FontId, Rect, Response, RichText, Sense, Stroke, StrokeKind, TextureHandle, Ui, UiBuilder, pos2, vec2};
use massif_core::generate::{FromHeightmap, GenParams, Landform};
use massif_core::graph::Template;
use massif_core::materials::Palette as BlockPalette;
use massif_core::heightmap::Heightmap;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::time::SystemTime;

/// Width of the sidebar.
const SIDEBAR: f32 = 268.0;
/// Between the settings of a new map and its preview.
const GUTTER: f32 = 20.0;
/// The least room the settings take beside the preview.
const MIN_SETTINGS: f32 = 430.0;
/// The height of a row of settings: their controls (input and button groups).
const ROW_H: f32 = 30.0;

/// What the middle of the home screen shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    NewMap,
    FromHeightmap,
}

/// The settings of a new map, and its preview.
pub struct NewMap {
    pub params: GenParams,
    pub seed: String,
    pub width: i32,
    pub depth: i32,
    /// The terrains a new map starts with (for the surface and the preview).
    pub registry: massif_core::Registry,
    /// A template of the terrain generator to make the relief with, rather
    /// than the landform.
    pub template: Option<Template>,
    /// The block palettes to make it of (those of Massif, the player's).
    pub palettes: Vec<BlockPalette>,
    /// It may be wider than 65,536 blocks (Settings ▸ Experimental).
    pub large_maps: bool,
    /// Its land picked when it is made, by its seed, among the landforms
    /// and the templates ([`surprise_pool`]).
    pub surprise: bool,
    /// The sentence names the sea level: without it, the land's own (63).
    pub sea: bool,
}

impl NewMap {
    pub fn new(registry: massif_core::Registry) -> Self {
        let params = GenParams {
            name: String::new(),
            seed: random_seed(),
            ..GenParams::default()
        };
        Self {
            seed: params.seed.to_string(),
            width: params.tiles_x * 128,
            depth: params.tiles_z * 128,
            params,
            registry,
            template: None,
            palettes: vec![BlockPalette::vanilla()],
            large_maps: false,
            surprise: false,
            sea: false,
        }
    }

    /// The settings as the generator takes them.
    #[cfg(test)]
    pub fn params(&self) -> GenParams {
        self.made().0
    }

    /// The land as the sentence names it.
    fn land_label(&self) -> String {
        if self.surprise {
            return tr!("a surprise").to_owned();
        }
        crate::i18n::tr_name(self.template.map_or(self.params.landform.label(), |t| t.label())).to_owned()
    }

    /// What the map is made with: the settings as the generator takes them,
    /// and the template its relief is made from, if any; a surprise picked
    /// by the seed.
    pub fn made(&self) -> (GenParams, Option<Template>) {
        let mut p = self.params.clone();
        let mut template = self.template;
        if self.surprise {
            let pool = surprise_pool();
            let k = ((parse_seed(&self.seed) as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15) >> 32) as usize % pool.len();
            match pool[k] {
                Land::Form(l) => (p.landform, template) = (l, None),
                Land::Template(t) => template = Some(t),
                Land::Surprise => {}
            }
        }
        p.seed = parse_seed(&self.seed);
        p.tiles_x = (self.width + 127) / 128;
        p.tiles_z = (self.depth + 127) / 128;
        if p.name.trim().is_empty() {
            p.name = tr!("New World").into();
        }
        // A template makes the relief on the Terrain side: the map starts
        // flat.
        if template.is_some() {
            p.landform = Landform::Flat;
            p.level = None;
            p.flat_height = p.sea_level as f32 + 1.0;
        }
        (p, template)
    }
}

/// A land the sentence offers.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Land {
    Form(Landform),
    Template(Template),
    Surprise,
}

/// The lands Surprise me picks among: every landform but the flat one,
/// and the templates that make a relief of their own.
fn surprise_pool() -> Vec<Land> {
    let forms = Landform::ALL.into_iter().filter(|l| *l != Landform::Flat).map(Land::Form);
    forms.chain(Template::ALL.into_iter().filter(|t| !t.reads_the_map()).map(Land::Template)).collect()
}

/// A height map picked to make a map of, and how.
pub struct HeightmapPick {
    pub path: PathBuf,
    pub map: Arc<Heightmap>,
    pub how: FromHeightmap,
    pub picture: Option<TextureHandle>,
    /// How tall its settings were last laid out (see [`NewMap`]).
    rows: f32,
}

impl HeightmapPick {
    /// Read the height map at `path`.
    pub fn read(ctx: &egui::Context, path: PathBuf) -> Result<Self, String> {
        let map = massif_core::heightmap::read(&path).map_err(|e| e.to_string())?;
        let side = 256usize;
        let (w, h) = (side, (side * map.height / map.width.max(1)).clamp(16, 512));
        let pixels: Vec<u8> = (0..w * h)
            .map(|k| (map.sample((k % w) as f32 * map.width as f32 / w as f32, (k / w) as f32 * map.height as f32 / h as f32) * 255.0) as u8)
            .collect();
        let picture = ctx.load_texture("height map", egui::ColorImage::from_gray([w, h], &pixels), egui::TextureOptions::LINEAR);
        let name = path.file_stem().and_then(|s| s.to_str()).unwrap_or(tr!("Height map")).to_owned();
        let (min_y, max_y) = massif_core::generate::VANILLA_LIMITS;
        // An EXR of heights (blocks or metres): its lowest and highest at
        // their own heights, fitted into the world's.
        let (low, high) = match map.range {
            Some([lo, hi]) if hi - lo > 1.5 => (lo.clamp(min_y as f32 + 1.0, max_y as f32 - 2.0), hi.clamp(min_y as f32 + 2.0, max_y as f32 - 1.0)),
            _ => (20.0, 230.0),
        };
        Ok(Self {
            path,
            map: Arc::new(map),
            how: FromHeightmap {
                name,
                scale: 1.0,
                low,
                high,
                sea_level: 63,
                min_y,
                max_y,
            },
            picture: Some(picture),
            rows: 5.0 * (ROW_H + 14.0) - 14.0,
        })
    }
}

/// What the home screen asks the application to do.
#[derive(Debug, Clone)]
pub enum HomeAction {
    /// Make a new map; with a template, its relief made from it.
    Create(GenParams, Option<Template>),
    FromHeightmap(Arc<Heightmap>, FromHeightmap),
    PickHeightmap,
    /// A new world from the relief of a real place.
    RealPlace,
    /// Open a map of one's own (`.massif`).
    Open,
    /// Import a WorldPainter world.
    Import,
    /// Import a Minecraft world.
    ImportMinecraft,
    OpenRecent(PathBuf),
    /// Take a map off the list of recent ones.
    Forget(PathBuf),
    Reveal(PathBuf),
    /// Open a sample map: made from this template, its relief built.
    Sample(Template),
    /// Back to the map that was open.
    Back,
    Settings,
    /// A file let go over the window.
    Dropped(PathBuf),
    /// What is new in the newer version out.
    Update,
    /// The block palettes window.
    EditPalettes,
}

/// The background behind the home screen: one frame of it, dithered for
/// one size and theme, on the graphics card.
struct Waves {
    key: WavesKey,
    /// The frame shown, by its number (seconds × [`backdrop::FPS`]).
    frame: i64,
    texture: TextureHandle,
}

/// What the ridges are drawn for.
#[derive(Clone, Copy, PartialEq, Debug)]
struct WavesKey {
    cols: usize,
    rows: usize,
    /// Where the words are, in cells.
    calm: [i32; 4],
    /// Pixels a cell.
    pitch: usize,
    look: LookKey,
    ridges: backdrop::Ridges,
}

/// What the ridges' colours are worked out for.
#[derive(Clone, Copy, PartialEq, Debug)]
struct LookKey {
    dark: bool,
    high: bool,
    accent: Color32,
    palette: backdrop::RidgesPalette,
}

/// When maps were last changed, `None` for those that are not there.
type Ages = Vec<(PathBuf, Option<SystemTime>)>;

pub struct Home {
    pub page: Page,
    pub new_map: NewMap,
    pub heightmap: Option<HeightmapPick>,
    /// The name of the map open before, to go back to.
    pub back_to: Option<String>,
    waves: Option<Waves>,
    /// The pond's frames, while it is the background.
    pond: Option<crate::pond::View>,
    /// The ridges' colours and tables, for the theme they were made for.
    look: Option<(LookKey, backdrop::Look)>,
    /// The frame the background stands at while it does not move.
    still_frame: i64,
    /// What is behind it (the settings).
    pub background: backdrop::Background,
    /// The waves shown still at this time, in seconds (the tests' renders).
    pub wave_time: Option<f64>,
    /// When each recent map was last changed (`None`: it is not there),
    /// read on a thread of its own: a map on a drive that is gone, or on a
    /// network share that does not answer, would hold up the window.
    ages: HashMap<PathBuf, Option<SystemTime>>,
    ages_asked: Option<Receiver<Ages>>,
    ages_at: f64,
    /// Make the pictures (the preview, the samples') and read the recent
    /// maps in the frame itself, as tests want; the app makes them on other
    /// threads, so that its first frame waits on none of it.
    pub in_frame: bool,
    /// Whether the ridges or the picture behind move (the settings).
    pub animate: bool,
    /// A newer version out, by its number: a line above Settings says so.
    pub update: Option<String>,
    logo: Option<TextureHandle>,
    /// How tall what is written in the middle was last laid out: lifted
    /// when it would not fit under the top margin.
    content_height: f32,
    /// The samples' pictures, and those being drawn.
    sample_pictures: HashMap<Template, TextureHandle>,
    sample_drawing: Option<Receiver<(Template, egui::ColorImage)>>,
}

/// The sample maps the home screen offers: made from templates of the
/// terrain generator when one is opened, so that none is shipped.
pub const SAMPLES: [Template; 3] = [Template::Alpine, Template::Archipelago, Template::FloatingMountains];

/// The side of a sample map, in blocks.
const SAMPLE_SIDE: i32 = 768;

/// The settings a sample map is made with: always the same, a flat map
/// whose relief the template builds.
pub fn sample_params(t: Template) -> GenParams {
    let mut p = GenParams {
        name: crate::i18n::tr_name(t.label()).to_owned(),
        seed: 20_240_611 + t as i64,
        tiles_x: SAMPLE_SIDE / 128,
        tiles_z: SAMPLE_SIDE / 128,
        ..GenParams::default()
    };
    p.landform = Landform::Flat;
    p.level = None;
    p.flat_height = p.sea_level as f32 + 1.0;
    p
}

impl Home {
    pub fn new(registry: massif_core::Registry) -> Self {
        Self {
            page: Page::NewMap,
            new_map: NewMap::new(registry),
            heightmap: None,
            back_to: None,
            waves: None,
            pond: None,
            look: None,
            still_frame: 0,
            background: backdrop::Background::default(),
            wave_time: None,
            ages: HashMap::new(),
            ages_asked: None,
            ages_at: f64::NEG_INFINITY,
            in_frame: cfg!(test),
            animate: true,
            update: None,
            logo: None,
            content_height: 0.0,
            sample_pictures: HashMap::new(),
            sample_drawing: None,
        }
    }

    /// Show the home screen over the whole of `ui`. `recent`: the maps
    /// opened lately; `note`: a message to show, and whether it is an error.
    pub fn ui(&mut self, ui: &mut Ui, recent: &[PathBuf], note: Option<(&str, bool)>) -> Option<HomeAction> {
        let pal = Palette::of(ui);
        let full = ui.max_rect();
        let side_w = SIDEBAR.min(full.width() * 0.4);
        let sidebar = Rect::from_min_size(full.min, vec2(side_w, full.height()));
        let main = Rect::from_min_max(pos2(sidebar.max.x, full.min.y), full.max);
        let mut action = None;
        if self.logo.is_none() {
            self.logo = image::load_from_memory(include_bytes!("../assets/icon.png")).ok().map(|img| {
                let img = img.to_rgba8();
                let size = [img.width() as usize, img.height() as usize];
                ui.ctx()
                    .load_texture("massif logo", egui::ColorImage::from_rgba_unmultiplied(size, img.as_raw()), egui::TextureOptions::LINEAR)
            });
        }

        crate::startup::frame_step(ui.ctx(), "the home screen: the waves behind it");
        self.paint_backdrop(ui, main, column_rect(main, self.content_height));
        ui.painter().rect_filled(sidebar, 0, sidebar_fill(&pal));
        ui.painter().vline(sidebar.max.x - 0.5, sidebar.y_range(), Stroke::new(1.0, pal.border));

        let mut side = ui.new_child(
            UiBuilder::new()
                .id_salt("home sidebar")
                .max_rect(sidebar.shrink2(vec2(12.0, 0.0)))
                .layout(egui::Layout::top_down(Align::Min)),
        );
        crate::startup::frame_step(ui.ctx(), "the home screen: the side bar and the recent maps");
        self.sidebar(&mut side, recent, &mut action);
        crate::startup::frame_step(ui.ctx(), "the home screen: the new map's settings and preview");
        let mut centre = ui.new_child(UiBuilder::new().id_salt("home main").max_rect(main));
        self.main(&mut centre, main, &mut action);

        // What happened, at the bottom.
        if let Some((text, error)) = note {
            let painter = ui.painter_at(main);
            let galley = painter.layout_no_wrap(text.to_owned(), FontId::proportional(12.5), pal.text);
            let back = Rect::from_center_size(pos2(main.center().x, main.bottom() - 34.0), galley.size() + vec2(28.0, 14.0));
            painter.rect(back, 10, theme::mix(sidebar_fill(&pal), pal.text, 0.04), Stroke::new(1.0, if error { pal.danger } else { pal.border }), StrokeKind::Inside);
            painter.galley(back.min + vec2(14.0, 7.0), galley, pal.text);
        }

        // Files let go over the window open, or make a map.
        let (hovering, dropped) = ui.ctx().input(|i| (!i.raw.hovered_files.is_empty(), i.raw.dropped_files.first().map(|f| f.path().to_path_buf())));
        if hovering {
            let painter = ui.painter_at(full);
            let zone = main.shrink(18.0);
            painter.rect(zone, 16, pal.accent.gamma_multiply(0.10), Stroke::new(1.5, pal.accent), StrokeKind::Inside);
            painter.text(zone.center(), Align2::CENTER_CENTER, tr!("Drop it to open it"), FontId::proportional(18.0), pal.text);
        }
        if let Some(path) = dropped {
            action = Some(HomeAction::Dropped(path));
        }
        if action.is_none()
            && self.back_to.is_some()
            && !ui.ctx().egui_wants_keyboard_input()
            && ui.input(|i| i.key_pressed(egui::Key::Escape))
        {
            action = Some(HomeAction::Back);
        }
        action
    }

    // ------------------------------------------------------------ sidebar --

    fn sidebar(&mut self, ui: &mut Ui, recent: &[PathBuf], action: &mut Option<HomeAction>) {
        let pal = Palette::of(ui);
        self.read_ages(ui.ctx(), recent);
        // Room for the window's buttons, on macOS.
        ui.add_space(if cfg!(target_os = "macos") { 44.0 } else { 16.0 });
        ui.horizontal(|ui| {
            ui.add_space(8.0);
            if let Some(logo) = &self.logo {
                ui.image((logo.id(), vec2(22.0, 22.0)));
            }
            ui.label(RichText::new(tr!("Massif")).bold().size(15.0));
        });
        ui.add_space(16.0);
        if nav(ui, Icon::Plus, tr!("New map"), self.page == Page::NewMap).clicked() {
            self.page = Page::NewMap;
        }
        if nav(ui, Icon::ImageUp, tr!("From a height map"), self.page == Page::FromHeightmap).clicked() {
            self.page = Page::FromHeightmap;
        }
        if nav(ui, Icon::FolderOpen, tr!("Open a map…"), false).on_hover_text(tr!("A Massif map (.massif)")).clicked() {
            *action = Some(HomeAction::Open);
        }
        if nav(ui, Icon::Import, tr!("Import from WorldPainter…"), false).on_hover_text(tr!("A WorldPainter world (.world)")).clicked() {
            *action = Some(HomeAction::Import);
        }
        if nav(ui, Icon::Import, tr!("Import a Minecraft world…"), false).on_hover_text(tr!("A Minecraft Java world: its folder, or its region files (.mca)")).clicked() {
            *action = Some(HomeAction::ImportMinecraft);
        }
        ui.add_space(20.0);
        ui.horizontal(|ui| {
            ui.add_space(10.0);
            ui.label(RichText::new(tr!("Samples")).size(11.5).color(pal.weak));
        });
        ui.add_space(4.0);
        self.sample_rows(ui, action);
        ui.add_space(16.0);
        ui.horizontal(|ui| {
            ui.add_space(10.0);
            ui.label(RichText::new(tr!("Recent maps")).size(11.5).color(pal.weak));
        });
        ui.add_space(4.0);
        let bottom = if self.back_to.is_some() { 84.0 } else { 52.0 };
        let list = ui.available_height() - bottom;
        egui::ScrollArea::vertical()
            .id_salt("recent maps")
            .max_height(list.max(40.0))
            .auto_shrink([false, true])
            .show(ui, |ui| {
                if recent.is_empty() {
                    empty_state(ui);
                }
                for path in recent {
                    let row = recent_row(ui, path, self.ages.get(path).copied());
                    if row.clicked() {
                        *action = Some(HomeAction::OpenRecent(path.clone()));
                    }
                    row.context_menu(|ui| {
                        if ui.button(theme::with_icon(Icon::FolderSearch, crate::jobs::reveal_label())).clicked() {
                            *action = Some(HomeAction::Reveal(path.clone()));
                        }
                        if ui.button(theme::with_icon(Icon::X, tr!("Remove from the list"))).clicked() {
                            *action = Some(HomeAction::Forget(path.clone()));
                        }
                    });
                }
            });
        ui.with_layout(egui::Layout::bottom_up(Align::Min), |ui| {
            ui.add_space(12.0);
            if nav(ui, Icon::Settings, tr!("Settings"), false).on_hover_text(tr!("Appearance, accessibility, typeface, sounds… (⌘,)")).clicked() {
                *action = Some(HomeAction::Settings);
            }
            if let Some(version) = &self.update
                && update_nav(ui, version).clicked()
            {
                *action = Some(HomeAction::Update);
            }
            if let Some(name) = &self.back_to
                && nav(ui, Icon::ArrowLeft, &tr!("Back to {name}", name), false).on_hover_text(tr!("Esc")).clicked()
            {
                *action = Some(HomeAction::Back);
            }
        });
    }

    // --------------------------------------------------------------- main --

    fn main(&mut self, ui: &mut Ui, area: Rect, action: &mut Option<HomeAction>) {
        let pal = Palette::of(ui);
        let column = column_rect(area, self.content_height);
        let width = column.width();
        let mut ui = ui.new_child(UiBuilder::new().id_salt("home column").max_rect(column).layout(egui::Layout::top_down(Align::Center)));
        let ui = &mut ui;
        if let Some(logo) = &self.logo {
            ui.image((logo.id(), vec2(64.0, 64.0)));
        }
        ui.add_space(14.0);
        let (title, subtitle) = match self.page {
            Page::NewMap => (tr!("What will you build?"), None::<&str>),
            Page::FromHeightmap => (tr!("A map from a height map"), Some(tr!("A greyscale picture from Gaea, World Machine or an image editor."))),
        };
        art_label(ui, RichText::new(title).size(28.0).medium().color(pal.text));
        if let Some(subtitle) = subtitle {
            ui.add_space(2.0);
            art_label(ui, RichText::new(subtitle).size(13.0).color(art_weak(&pal)));
        }
        ui.add_space(if subtitle.is_some() { 22.0 } else { 26.0 });
        // Laid on the ridges themselves; on a background of colours, the
        // height map's settings on a solid surface of the card's colour, so
        // that they read over any (the new map's sentence has its words
        // haloed).
        let surface = (self.page == Page::FromHeightmap && self.background.style != backdrop::Style::Ridges).then(|| ui.painter().add(egui::Shape::Noop));
        let laid = ui.allocate_ui_with_layout(vec2(width - 34.0, 0.0), egui::Layout::top_down(Align::Min), |ui| {
            ui.set_width(width - 34.0);
            match self.page {
                Page::NewMap => self.new_map_card(ui, action),
                Page::FromHeightmap => self.heightmap_card(ui, action),
            }
        });
        if let Some(surface) = surface {
            let rect = laid.response.rect.expand2(vec2(17.0, 14.0));
            let edge = if pal.high { pal.control_border() } else { pal.border };
            ui.painter().set(surface, egui::epaint::RectShape::new(rect, theme::CARD_RADIUS, pal.panel, Stroke::new(1.0, edge), StrokeKind::Inside));
        }
        ui.add_space(14.0);
        let links: [(Icon, &str, &str, HomeAction); 4] = [
            (Icon::FolderOpen, tr!("Open a map"), tr!("A Massif map (.massif)"), HomeAction::Open),
            (Icon::Import, tr!("Import from WorldPainter"), tr!("A WorldPainter world (.world)"), HomeAction::Import),
            (Icon::ImageUp, tr!("From a height map"), tr!("A greyscale picture: 16-bit PNG, JPEG, EXR, .r16 or .r32"), HomeAction::PickHeightmap),
            (Icon::Earth, tr!("From a real place"), tr!("The relief of a place on the Earth, at the scale you choose"), HomeAction::RealPlace),
        ];
        if let Some(a) = link_row(ui, &links) {
            if matches!(a, HomeAction::PickHeightmap) {
                self.page = Page::FromHeightmap;
            }
            *action = Some(a);
        }
        ui.add_space(6.0);
        art_label(ui, RichText::new(tr!("or drop a .massif, a .world or a height map on the window")).size(11.5).color(art_weak(&pal)));
        self.content_height = ui.min_rect().height();
    }

    /// The new map, said in a sentence: "A map of [1024 × 1024] blocks,
    /// [384 ▾] high from [−64], with [Hills ▾]", the words to change its
    /// fields; a sea level only when asked for, and the blocks when there
    /// are palettes to pick from. Under it, Create map and what it makes.
    fn new_map_card(&mut self, ui: &mut Ui, action: &mut Option<HomeAction>) {
        let pal = Palette::of(ui);
        let nm = &mut self.new_map;
        let sides = if nm.large_maps { LARGE_MAP_SIDES } else { MAP_SIDES };
        // The larger maps turned off again: back within the limit.
        (nm.width, nm.depth) = (nm.width.clamp(*sides.start(), *sides.end()), nm.depth.clamp(*sides.start(), *sides.end()));
        let mut chunks = sentence(tr!("A map of {size} blocks, {height} high from {bottom}, with {terrain}"));
        if nm.sea {
            chunks.extend(sentence(tr!("— a sea at {sea}")));
        }
        if nm.palettes.len() > 1 || !nm.params.palette.is_vanilla() {
            chunks.extend(sentence(tr!(", made of {blocks}")));
        }
        // A clause that starts on a comma sticks to what is before it.
        glue_leading_punctuation(&mut chunks);
        chunks.push(vec![Bit::Slot(Slot::SeaToggle)]);
        let font = FontId::proportional(SENTENCE);
        let measure = |ui: &Ui, s: &str, font: &FontId| ui.painter().layout_no_wrap(s.to_owned(), font.clone(), pal.text).size().x;
        let number_w = |ui: &Ui, id: egui::Id, v: i32| {
            let typed = crate::widgets::number_typed(ui, id).unwrap_or_default();
            [v.to_string(), typed, "0000".to_owned()].iter().map(|s| measure(ui, s, &font)).fold(0.0, f32::max) + 2.0 * FIELD_PAD
        };
        let select_w = |ui: &Ui, label: &str| measure(ui, label, &font) + 2.0 * crate::widgets::SELECT_PAD_X + 18.0;
        let ids = SentenceIds::new();
        let height = nm.params.max_y - nm.params.min_y;
        let land = nm.land_label();
        let blocks = if nm.params.palette.is_vanilla() { tr!("Vanilla").to_owned() } else { nm.params.palette.name.clone() };
        let toggle = if nm.sea { tr!("− sea level") } else { tr!("+ sea level") };
        let times = 30.0;
        let width_of = |ui: &Ui, bit: &Bit| -> f32 {
            match bit {
                Bit::Word(w) => measure(ui, w, &font),
                Bit::Slot(Slot::Size) => number_w(ui, ids.width, nm.width) + times + number_w(ui, ids.depth, nm.depth),
                Bit::Slot(Slot::Height) => select_w(ui, &thousands(height)),
                Bit::Slot(Slot::Bottom) => number_w(ui, ids.bottom, nm.params.min_y),
                Bit::Slot(Slot::Terrain) => select_w(ui, &land),
                Bit::Slot(Slot::Sea) => number_w(ui, ids.sea, nm.params.sea_level),
                Bit::Slot(Slot::Blocks) => select_w(ui, &blocks).min(260.0),
                Bit::Slot(Slot::SeaToggle) => measure(ui, toggle, &font),
            }
        };
        let space = measure(ui, "a b", &font) - measure(ui, "ab", &font);
        let widths: Vec<Vec<f32>> = chunks.iter().map(|c| c.iter().map(|b| width_of(ui, b)).collect()).collect();
        // A field stays on the line of the word before it ("from [−64]"),
        // and "+ sea level" on the line of what it follows.
        let keep: Vec<bool> = (0..chunks.len())
            .map(|k| k > 0 && match chunks[k].first() {
                Some(Bit::Slot(Slot::SeaToggle)) => true,
                Some(Bit::Slot(_)) => matches!(chunks[k - 1].as_slice(), [Bit::Word(_)]),
                _ => false,
            })
            .collect();
        let lines = break_kept(&widths.iter().map(|c| c.iter().sum::<f32>()).collect::<Vec<_>>(), &keep, space, ui.available_width());
        let words_ink = pal.text;
        for line in lines {
            let total: f32 = line.clone().map(|k| widths[k].iter().sum::<f32>()).sum::<f32>() + space * line.len().saturating_sub(1) as f32;
            let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), LINE_H), Sense::hover());
            let mut x = (row.center().x - total / 2.0).round();
            for k in line {
                for (bit, w) in chunks[k].iter().zip(&widths[k]) {
                    let field = Rect::from_min_size(pos2(x, row.center().y - FIELD_H / 2.0), vec2(*w, FIELD_H));
                    match bit {
                        Bit::Word(word) => {
                            let g = ui.painter().layout_no_wrap(word.clone(), font.clone(), words_ink);
                            paint_on_art(ui.painter(), pos2(x, row.center().y - g.size().y / 2.0), g, &pal, None);
                        }
                        Bit::Slot(Slot::Size) => {
                            field_pill(ui, field);
                            let (ww, dw) = (number_w(ui, ids.width, nm.width), number_w(ui, ids.depth, nm.depth));
                            let why = tr!("whole tiles of 128 blocks");
                            let range = *sides.start() as i64..=*sides.end() as i64;
                            // The chain between the sides: linked (as at first,
                            // remembered), typing one sets the other.
                            let key = egui::Id::unique(("home size", "linked"));
                            let mut linked = ui.data_mut(|m| *m.get_persisted_mut_or(key, true));
                            let was = (nm.width, nm.depth);
                            let mut v = nm.width as i64;
                            crate::widgets::number_in(ui, Rect::from_min_size(field.min, vec2(ww, FIELD_H)), ids.width, &mut v, range.clone(), 64.0, Some((whole_tiles, why)), Align2::CENTER_CENTER, font.clone());
                            let w = v as i32;
                            let chain = Rect::from_center_size(pos2(field.min.x + ww + times / 2.0, field.center().y), vec2(times, FIELD_H - 8.0));
                            let tip = if linked { tr!("Linked: both sides stay equal") } else { tr!("Unlinked: each side set apart") };
                            let r = ui.interact(chain, egui::Id::unique("home size link"), Sense::click()).on_hover_text(tip);
                            r.widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, true, linked, tr!("Link the sides")));
                            if r.hovered() {
                                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                            }
                            let (icon, ink) = if linked { (crate::theme::Icon::Link, pal.accent) } else { (crate::theme::Icon::Unlink, pal.weak) };
                            let ink = if r.hovered() || r.has_focus() { pal.text } else { ink };
                            ui.painter().text(chain.center(), Align2::CENTER_CENTER, crate::theme::glyph(icon).to_string(), FontId::proportional(15.0), ink);
                            if r.clicked() {
                                linked = !linked;
                            }
                            let mut v = nm.depth as i64;
                            crate::widgets::number_in(ui, Rect::from_min_size(pos2(field.min.x + ww + times, field.min.y), vec2(dw, FIELD_H)), ids.depth, &mut v, range, 64.0, Some((whole_tiles, why)), Align2::CENTER_CENTER, font.clone());
                            ui.data_mut(|m| m.insert_persisted(key, linked));
                            (nm.width, nm.depth) = crate::widgets::link_sides(linked, was, (w, v as i32), r.clicked());
                        }
                        Bit::Slot(Slot::Height) => {
                            let mut chosen = None;
                            sentence_select(ui, field, "home height", &thousands(height), |ui| {
                                for h in height_choices(nm.params.min_y) {
                                    let name = if h == 384 && nm.params.min_y == massif_core::generate::VANILLA_LIMITS.0 {
                                        tr!("{blocks} blocks, as in Minecraft", blocks = thousands(h))
                                    } else if h == massif_core::generate::MAX_LIMITS.1 - nm.params.min_y {
                                        tr!("{blocks} blocks, the most", blocks = thousands(h))
                                    } else {
                                        tr!("{blocks} blocks", blocks = thousands(h))
                                    };
                                    if ui.selectable_label(h == height, name).clicked() {
                                        chosen = Some(h);
                                    }
                                }
                            });
                            if let Some(h) = chosen {
                                let min_y = nm.params.min_y;
                                set_height(&mut nm.params, min_y, h);
                            }
                        }
                        Bit::Slot(Slot::Bottom) => {
                            field_pill(ui, field);
                            let mut v = nm.params.min_y as i64;
                            let range = massif_core::generate::MAX_LIMITS.0 as i64..=massif_core::generate::VANILLA_LIMITS.0 as i64;
                            if crate::widgets::number_in(ui, field, ids.bottom, &mut v, range, 16.0, Some((|v| (v as f64 / 16.0).round() as i32 * 16, tr!("whole sections of 16 blocks"))), Align2::CENTER_CENTER, font.clone()) {
                                set_height(&mut nm.params, v as i32, height);
                            }
                        }
                        Bit::Slot(Slot::Terrain) => {
                            let mut chosen: Option<Land> = None;
                            sentence_select(ui, field, "home landform", &land, |ui| {
                                if ui.selectable_label(nm.surprise, theme::with_icon(Icon::Dices, tr!("Surprise me"))).on_hover_text(tr!("One of the lands below, picked by the map's seed")).clicked() {
                                    chosen = Some(Land::Surprise);
                                }
                                ui.separator();
                                for l in Landform::ALL {
                                    if ui.selectable_label(!nm.surprise && nm.template.is_none() && nm.params.landform == l, crate::i18n::tr_name(l.label())).clicked() {
                                        chosen = Some(Land::Form(l));
                                    }
                                }
                                ui.separator();
                                ui.label(RichText::new(tr!("From the terrain generator")).size(11.0).color(pal.weak));
                                for t in Template::ALL.into_iter().filter(|t| !t.reads_the_map()) {
                                    if ui.selectable_label(!nm.surprise && nm.template == Some(t), crate::i18n::tr_name(t.label())).on_hover_text(crate::i18n::tr_name(t.description())).clicked() {
                                        chosen = Some(Land::Template(t));
                                    }
                                }
                            });
                            match chosen {
                                Some(Land::Form(l)) => (nm.params.landform, nm.template, nm.surprise) = (l, None, false),
                                Some(Land::Template(t)) => (nm.template, nm.surprise) = (Some(t), false),
                                Some(Land::Surprise) => nm.surprise = true,
                                None => {}
                            }
                        }
                        Bit::Slot(Slot::Sea) => {
                            field_pill(ui, field);
                            let (bottom, top) = massif_core::generate::build_limits(nm.params.min_y, nm.params.max_y);
                            let mut v = nm.params.sea_level as i64;
                            crate::widgets::number_in(ui, field, ids.sea, &mut v, (bottom + 1) as i64..=(top - 2) as i64, 1.0, None, Align2::CENTER_CENTER, font.clone());
                            nm.params.sea_level = v as i32;
                        }
                        Bit::Slot(Slot::Blocks) => {
                            let mut picked = None;
                            sentence_select(ui, field, "home palette", &blocks, |ui| {
                                for p in &nm.palettes {
                                    let name = if p.is_vanilla() { tr!("Vanilla").to_owned() } else { p.name.clone() };
                                    let on = p.name == nm.params.palette.name || (p.is_vanilla() && nm.params.palette.is_vanilla());
                                    if ui.selectable_label(on, name).clicked() && *p != nm.params.palette {
                                        picked = Some(crate::palettes::Picked::Use(p.clone()));
                                    }
                                }
                                ui.separator();
                                if ui.selectable_label(false, tr!("Edit palettes…")).clicked() {
                                    picked = Some(crate::palettes::Picked::Edit);
                                }
                            });
                            match picked {
                                Some(crate::palettes::Picked::Use(p)) => nm.params.palette = p,
                                Some(crate::palettes::Picked::Edit) => *action = Some(HomeAction::EditPalettes),
                                None => {}
                            }
                        }
                        Bit::Slot(Slot::SeaToggle) => {
                            let tip = if nm.sea { tr!("Let the land pick its sea level") } else { tr!("Choose the level of the sea") };
                            let r = ui.interact(field, egui::Id::unique("home sea toggle"), Sense::click()).on_hover_text(tip);
                            r.widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, true, nm.sea, tr!("Sea level")));
                            let g = ui.painter().layout_no_wrap(toggle.to_owned(), font.clone(), pal.text);
                            let ink = (r.hovered() || r.has_focus()).then_some(pal.accent);
                            paint_on_art(ui.painter(), pos2(x, row.center().y - g.size().y / 2.0), g, &pal, ink);
                            if r.hovered() {
                                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                            }
                            if r.clicked() {
                                nm.sea = !nm.sea;
                                if !nm.sea {
                                    nm.params.sea_level = GenParams::default().sea_level;
                                }
                            }
                        }
                    }
                    x += w;
                }
                x += space;
            }
        }
        if let Some((warning, too_much)) = size_warning(nm.width, nm.depth, crate::report::ram_bytes()) {
            ui.add_space(4.0);
            let ink = if too_much { pal.danger } else { art_weak(&pal) };
            let room = ui.available_width().min(520.0);
            let mut job = egui::text::LayoutJob::simple(warning.clone(), FontId::proportional(12.0), ink, room);
            job.halign = Align::Center;
            let g = ui.painter().layout_job(job);
            let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), g.size().y), Sense::hover());
            response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &warning));
            paint_on_art(ui.painter(), pos2(rect.center().x, rect.top()), g, &pal, too_much.then_some(pal.danger));
        }
        ui.add_space(22.0);
        let (params, template) = nm.made();
        ui.vertical_centered(|ui| {
            let create = primary(ui, tr!("Create map"), "⏎").on_hover_text(tr!("Enter"));
            let enter = !ui.ctx().egui_wants_keyboard_input() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            if create.clicked() || enter {
                *action = Some(HomeAction::Create(params.clone(), template));
            }
            ui.add_space(10.0);
            let tiles = params.tiles_x as i64 * params.tiles_z as i64;
            let minutes = (params.tiles_x.max(params.tiles_z) * 128) as f32 / 4.317 / 60.0;
            let across = if minutes < 1.0 { tr!("under a minute across").to_owned() } else { tr!("{minutes:.0} min. across on foot", minutes) };
            let (bottom, top) = massif_core::generate::build_limits(params.min_y, params.max_y);
            let pack = if (bottom, top) != massif_core::generate::VANILLA_LIMITS { tr!(" (with a data pack)") } else { "" };
            let game = crate::palettes::game_of(&params.palette);
            art_label(
                ui,
                RichText::new(tr!("{game}  ·  Y {bottom} to {top}{pack}  ·  {across}  ·  about {size}", game, size = crate::panels::human((tiles * TILE_BYTES as i64) as u64), bottom, top, pack, across))
                    .size(11.5)
                    .color(art_weak(&pal)),
            );
        });
    }

    fn heightmap_card(&mut self, ui: &mut Ui, action: &mut Option<HomeAction>) {
        let pal = Palette::of(ui);
        let Some(pick) = &mut self.heightmap else {
            // Nothing picked yet: a place to pick one, or to drop it.
            let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 190.0), Sense::click());
            response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, tr!("Choose a height map")));
            let lit = response.hovered();
            dashed_rect(ui.painter(), rect.shrink(1.0), if lit { pal.accent } else { theme::mix(pal.border, pal.text, if pal.high { 0.5 } else { 0.25 }) });
            if lit {
                ui.painter().rect_filled(rect.shrink(2.0), 12, pal.accent.gamma_multiply(0.06));
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            let c = rect.center();
            let painter = ui.painter();
            let line = |text: String, size: f32, ink: Color32, y: f32| {
                let g = painter.layout_no_wrap(text, FontId::proportional(size), ink);
                paint_on_art(painter, pos2(c.x - g.size().x / 2.0, c.y + y - g.size().y / 2.0), g, &pal, None);
            };
            line(theme::glyph(Icon::ImageUp).to_string(), 28.0, if lit { pal.accent } else { art_weak(&pal) }, -28.0);
            line(tr!("Choose a height map").to_owned(), 15.0, pal.text, 10.0);
            line(tr!("16-bit PNG, JPEG, EXR, .r16 or .r32 — or drop one here").to_owned(), 12.0, art_weak(&pal), 32.0);
            if response.clicked() {
                *action = Some(HomeAction::PickHeightmap);
            }
            return;
        };
        name_field(ui, &mut pick.how.name);
        let side = picture_side(ui.available_width(), pick.rows);
        let card = ui.available_rect_before_wrap();
        let left = if side > 0.0 { card.width() - side - GUTTER } else { card.width() };
        let mut rows: Option<Rect> = None;
        ui.vertical(|ui| {
            ui.set_width(left);
            let w = ((left - 76.0 - 8.0) / 2.0).floor();
            let mut row = |ui: &mut Ui, name: &str, add: &mut dyn FnMut(&mut Ui)| {
                let r = setting(ui, name, add);
                rows = Some(rows.map_or(r, |all| all.union(r)));
            };
            let h = &mut pick.how;
            let file = pick.path.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
            let file = shorten(&file, 34);
            row(ui, tr!("File"), &mut |ui| {
                let (_, another) = input_group(ui, "height map file", &mut [Part::Text(&file), Part::Button(Icon::FolderOpen, tr!("Choose another height map"))]);
                if another.is_some() {
                    *action = Some(HomeAction::PickHeightmap);
                }
            });
            row(ui, tr!("Height"), &mut |ui| limits(ui, &mut h.min_y, &mut h.max_y));
            let (bottom, top) = massif_core::generate::build_limits(h.min_y, h.max_y);
            row(ui, tr!("Scale"), &mut |ui| {
                ui.add(Field::new(&mut h.scale, 0.25..=16.0).logarithmic(true).text(tr!("Blocks a pixel")).max_decimals(2).width(w * 2.0 + 6.0));
            });
            row(ui, tr!("Heights"), &mut |ui| {
                ui.add(Field::new(&mut h.low, bottom as f32..=(top - 1) as f32).text(tr!("Black is Y")).max_decimals(0).width(w));
                ui.add(Field::new(&mut h.high, bottom as f32..=(top - 1) as f32).text(tr!("White is Y")).max_decimals(0).width(w));
            });
            row(ui, tr!("Water"), &mut |ui| {
                ui.add(Field::new(&mut h.sea_level, bottom..=top - 1).text(tr!("Level")).width(w));
            });
        });
        if let Some(rows) = rows {
            pick.rows = rows.height();
            let side = side.min(rows.height());
            if side > 0.0
                && let Some(t) = &pick.picture
            {
                let rect = Rect::from_min_size(pos2(card.right() - side, rows.top()), vec2(side, side));
                let size = t.size_vec2();
                let k = (side / size.x).min(side / size.y);
                picture_tile(ui, rect, t.id(), size * k, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)));
                ui.interact(rect, egui::Id::unique("home height map picture"), Sense::hover())
                    .on_hover_text(tr!("{path}\n{width} × {height} pixels", path = pick.path.display(), width = pick.map.width, height = pick.map.height));
            }
        }
        ui.add_space(4.0);
        hairline(ui);
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            let (w, d) = (pick.map.width as f32 * pick.how.scale, pick.map.height as f32 * pick.how.scale);
            let mut about = tr!("{width} × {height} pixels  →  {w:.0} × {d:.0} blocks, Y {low:.0} to {high:.0}", width = pick.map.width, height = pick.map.height, low = pick.how.low, high = pick.how.high, w, d);
            if let Some([lo, hi]) = pick.map.range {
                about += &tr!(" · the file's values {low} to {high}", low = format!("{lo:.2}"), high = format!("{hi:.2}"));
            }
            art_label(
                ui,
                RichText::new(about)
                    .size(11.5)
                    .color(art_weak(&pal)),
            );
            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                let create = primary(ui, tr!("Create map"), "⏎").on_hover_text(tr!("Enter"));
                let enter = !ui.ctx().egui_wants_keyboard_input() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                if create.clicked() || enter {
                    *action = Some(HomeAction::FromHeightmap(pick.map.clone(), pick.how.clone()));
                }
            });
        });
    }

    // ----------------------------------------------------------- backdrop --

    /// The background behind `rect`, on the page's colour, in the style of
    /// the settings (see [`backdrop`]), its light held where the settings are
    /// written (`calm`, the words' column; the pond and the smooth styles only
    /// as far down as the words go). Drawn again for each frame of [`backdrop::FPS`]
    /// while it moves: with the setting on, Reduce motion off and the window
    /// in front; still otherwise, at its first frame or where it stopped.
    fn paint_backdrop(&mut self, ui: &Ui, rect: Rect, calm: Rect) {
        let pal = Palette::of(ui);
        ui.painter().rect_filled(rect, 0, backdrop_fill(&pal));
        let (now, focused) = ui.input(|i| (i.time, i.viewport().focused.unwrap_or(true)));
        let fps = self.background.style.fps();
        let moving = self.animate && !theme::reduce_motion(ui.ctx()) && self.wave_time.is_none();
        let frame = match self.wave_time {
            Some(t) => (t * fps) as i64,
            // Where it stopped while the window was behind another.
            None if moving && !focused => self.waves.as_ref().map_or(self.still_frame, |w| w.frame),
            None if moving => (now * fps) as i64,
            None => self.still_frame,
        };
        if moving && focused {
            self.still_frame = frame;
        }
        let b = self.background;
        if b.style != backdrop::Style::Pond {
            self.pond = None;
        }
        let column = Rect::from_min_max(calm.min, pos2(calm.max.x, (calm.min.y + self.content_height + 12.0).min(calm.max.y)));
        if b.style == backdrop::Style::Pond {
            self.waves = None;
            crate::pond::paint(ui, rect, column, backdrop_fill(&pal), frame, self.pond.get_or_insert_with(Default::default));
        } else if b.style == backdrop::Style::Ridges {
            self.paint_ridges(ui, rect, calm, frame);
        } else {
            self.waves = None;
            let guard = backdrop::Guard::new(&pal, backdrop_fill(&pal), art_weak(&pal), Some(column), rect);
            let t = (frame as f64 / fps) as f32;
            if let Some(meshes) = backdrop::meshes(&b, &pal, backdrop_fill(&pal), &guard, rect, t) {
                let painter = ui.painter_at(rect);
                for mesh in meshes {
                    painter.add(egui::Shape::mesh(mesh));
                }
            }
        }
        // The next frame, only while it moves and the window is in front:
        // coming back to it asks for a frame of its own.
        if moving && focused {
            let next = (frame + 1) as f64 / fps - now;
            ui.ctx().request_repaint_after(std::time::Duration::from_secs_f64(next.clamp(0.005, 1.0 / fps)));
        }
    }

    /// The ridges behind `rect`, frame `frame`: dithered on the processor
    /// into a texture of a cell every two points (see [`backdrop::frame`]),
    /// drawn again only when the frame or what it is drawn for changes.
    fn paint_ridges(&mut self, ui: &Ui, rect: Rect, calm: Rect, frame: i64) {
        let pal = Palette::of(ui);
        let ppp = ui.ctx().pixels_per_point();
        let pitch = ((2.0 * ppp).round() as usize).max(3);
        let cell = pitch as f32 / ppp;
        let cols = ((rect.width() / cell).ceil() as usize).max(1);
        let rows = ((rect.height() / cell).ceil() as usize).max(1);
        // Anchored to the bottom left, as the land is.
        let shown = Rect::from_min_size(pos2(rect.left(), rect.bottom() - rows as f32 * cell), vec2(cols as f32, rows as f32) * cell);
        let in_cells = |p: egui::Pos2| [((p.x - shown.left()) / cell) as i32, ((p.y - shown.top()) / cell) as i32];
        let ([x0, y0], [x1, y1]) = (in_cells(calm.min), in_cells(calm.max));
        let calm = [x0, y0, x1, y1].map(|v| v.div_euclid(8) * 8);
        let ridges = self.background.ridges;
        let look_key = LookKey { dark: pal.dark, high: pal.high, accent: pal.accent, palette: ridges.palette };
        let key = WavesKey { cols, rows, calm, pitch, look: look_key, ridges };
        if self.waves.as_ref().is_none_or(|w| w.key != key || w.frame != frame) {
            if self.look.as_ref().is_none_or(|(k, _)| *k != look_key) {
                self.look = Some((look_key, backdrop::Look::new(&pal, backdrop_fill(&pal), art_weak(&pal), ridges.palette)));
            }
            let Some((_, look)) = &self.look else { return };
            let image = backdrop::frame(look, &ridges, cols, rows, Some(calm), frame as f64 / backdrop::FPS);
            match &mut self.waves {
                Some(w) => {
                    w.texture.set(image, egui::TextureOptions::NEAREST);
                    (w.key, w.frame) = (key, frame);
                }
                None => {
                    let texture = ui.ctx().load_texture("home background", image, egui::TextureOptions::NEAREST);
                    self.waves = Some(Waves { key, frame, texture });
                }
            }
        }
        if let Some(w) = &self.waves {
            ui.painter_at(rect).image(w.texture.id(), shown, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
        }
    }

    /// When the recent maps were last changed, read again every few
    /// seconds on a thread of its own.
    fn read_ages(&mut self, ctx: &egui::Context, recent: &[PathBuf]) {
        let now = ctx.input(|i| i.time);
        if let Some(rx) = &self.ages_asked {
            match rx.try_recv() {
                Ok(ages) => {
                    self.ages_asked = None;
                    self.ages = ages.into_iter().collect();
                }
                Err(TryRecvError::Disconnected) => self.ages_asked = None,
                Err(TryRecvError::Empty) => {}
            }
        }
        let unknown = recent.iter().any(|p| !self.ages.contains_key(p));
        if self.ages_asked.is_some() || recent.is_empty() || !(unknown || now - self.ages_at >= 10.0) {
            return;
        }
        self.ages_at = now;
        let paths = recent.to_vec();
        let read = move || paths.into_iter().map(|p| {
            let modified = std::fs::metadata(&p).and_then(|m| m.modified()).ok();
            (p, modified)
        });
        if self.in_frame {
            self.ages = read().collect();
            return;
        }
        let (tx, rx) = channel();
        let ctx = ctx.clone();
        let spawned = std::thread::Builder::new().name("massif recent maps".into()).spawn(move || {
            let _ = tx.send(read().collect());
            ctx.request_repaint();
        });
        if spawned.is_ok() {
            self.ages_asked = Some(rx);
        }
    }
}

/// Where what is written in the middle of `area` goes: `content` tall (as
/// last laid out), lifted when it would not fit under the top margin.
fn column_rect(area: Rect, content: f32) -> Rect {
    let width = (area.width() - 96.0).clamp(420.0, 780.0);
    let mut top = (area.height() * 0.12).max(44.0);
    if content > 0.0 {
        top = top.min(area.height() - 16.0 - content).max(16.0);
    }
    Rect::from_min_max(pos2(area.center().x - width / 2.0, area.top() + top), pos2(area.center().x + width / 2.0, area.bottom() - 16.0))
}

/// The ink of muted words written over the waves: stronger than muted text
/// elsewhere, as the waves show around them.
pub(crate) fn art_weak(pal: &Palette) -> Color32 {
    if pal.high { pal.weak } else { theme::mix(pal.weak, pal.text, 0.4) }
}

/// `galley` at `at`, written straight over the waves: a halo of the page's
/// colour around its letters, so that it reads over any part of them
/// — in `ink`, or in its own colours.
fn paint_on_art(painter: &egui::Painter, at: egui::Pos2, galley: Arc<egui::Galley>, pal: &Palette, ink: Option<Color32>) {
    let halo = backdrop_fill(pal);
    let rings: [(f32, f32); 2] = if pal.high { [(2.2, 0.55), (1.2, 0.95)] } else { [(2.0, 0.16), (1.1, 0.5)] };
    for (r, alpha) in rings {
        for k in 0..12 {
            let a = k as f32 * std::f32::consts::TAU / 12.0;
            painter.galley_with_override_text_color(at + vec2(a.cos(), a.sin()) * r, galley.clone(), halo.gamma_multiply(alpha));
        }
    }
    match ink {
        Some(ink) => painter.galley_with_override_text_color(at, galley, ink),
        None => painter.galley(at, galley, pal.text),
    }
}

/// Words written straight over the waves (see [`paint_on_art`]).
fn art_label(ui: &mut Ui, text: RichText) -> Response {
    let pal = Palette::of(ui);
    let words = text.text().to_owned();
    let galley = egui::WidgetText::from(text).into_galley(ui, Some(egui::TextWrapMode::Extend), f32::INFINITY, egui::TextStyle::Body);
    let (rect, response) = ui.allocate_exact_size(galley.size(), Sense::hover());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &words));
    paint_on_art(ui.painter(), rect.min, galley, &pal, None);
    response
}

/// The name of the new map: large, frameless, a hairline under it across
/// the card.
fn name_field(ui: &mut Ui, name: &mut String) {
    let pal = Palette::of(ui);
    ui.add(
        egui::TextEdit::singleline(name)
            .hint_text(RichText::new(tr!("Name your map")).color(art_weak(&pal)))
            .font(FontId::proportional(17.0))
            .frame(egui::Frame::NONE)
            .desired_width(f32::INFINITY),
    );
    ui.add_space(8.0);
    hairline(ui);
    ui.add_space(14.0);
}

/// A hairline across `ui`, where its cursor is.
fn hairline(ui: &mut Ui) {
    let pal = Palette::of(ui);
    let r = ui.available_rect_before_wrap();
    let ink = if pal.high { pal.border } else { theme::mix(pal.border, pal.text, 0.12) };
    ui.painter().hline(r.x_range(), r.top(), Stroke::new(1.0, ink));
}

/// The side of the picture beside the settings, in a card `width` wide: as
/// tall as the settings, less when they would not fit beside it, none on a
/// narrow window.
fn picture_side(width: f32, rows: f32) -> f32 {
    let side = rows.min(width - GUTTER - MIN_SETTINGS).floor();
    if side < 120.0 { 0.0 } else { side }
}

/// A picture beside the settings: a tile of the well's colour with a line
/// inside its edge, the picture in its middle at `shown` size (its
/// proportions kept), `uv` of its texture.
fn picture_tile(ui: &Ui, rect: Rect, texture: egui::TextureId, shown: egui::Vec2, uv: Rect) {
    let pal = Palette::of(ui);
    let r = theme::CARD_RADIUS;
    let painter = ui.painter();
    painter.rect_filled(rect, r, pal.well());
    let image = Rect::from_center_size(rect.center(), shown);
    painter.add(egui::epaint::RectShape::filled(image, r, Color32::WHITE).with_texture(texture, uv));
    let edge = if pal.high { pal.control_border() } else if pal.dark { Color32::from_white_alpha(26) } else { Color32::from_black_alpha(34) };
    painter.rect_stroke(rect, r, Stroke::new(1.0, edge), StrokeKind::Inside);
}

/// `s`, cut to `n` characters with an ellipsis in its middle.
fn shorten(s: &str, n: usize) -> String {
    let count = s.chars().count();
    if count <= n {
        return s.to_owned();
    }
    let head: String = s.chars().take(n / 2).collect();
    let tail: String = s.chars().skip(count - (n - n / 2 - 1)).collect();
    format!("{head}…{tail}")
}

// ---------------------------------------------------------------- parts --

fn sidebar_fill(pal: &Palette) -> Color32 {
    if pal.dark { Color32::from_rgb(14, 15, 17) } else { Color32::from_rgb(241, 241, 243) }
}

pub(crate) fn backdrop_fill(pal: &Palette) -> Color32 {
    if pal.dark { Color32::from_rgb(8, 8, 9) } else { Color32::from_rgb(248, 248, 249) }
}

/// An entry of the sidebar.
fn nav(ui: &mut Ui, icon: Icon, label: &str, selected: bool) -> Response {
    let pal = Palette::of(ui);
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::click());
    response.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, selected, label));
    if selected || response.hovered() {
        let fill = if selected { theme::mix(sidebar_fill(&pal), pal.text, 0.08) } else { theme::mix(sidebar_fill(&pal), pal.text, 0.05) };
        ui.painter().rect_filled(rect, 8, fill);
    }
    let ink = if selected { pal.text } else { theme::mix(pal.text, pal.weak, 0.35) };
    ui.painter().text(
        rect.left_center() + vec2(12.0, 0.0),
        Align2::LEFT_CENTER,
        theme::glyph(icon).to_string(),
        FontId::proportional(14.0),
        if selected { pal.accent } else { pal.weak },
    );
    ui.painter().text(rect.left_center() + vec2(36.0, 0.0), Align2::LEFT_CENTER, label, FontId::proportional(13.0), ink);
    if response.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    response
}

/// The sidebar's word that a newer version is out: an entry as the others,
/// its icon and words in the accent.
fn update_nav(ui: &mut Ui, version: &str) -> Response {
    let pal = Palette::of(ui);
    let label = tr!("Massif {version} is out", version);
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &label));
    let fill = if response.hovered() { theme::mix(sidebar_fill(&pal), pal.accent, 0.16) } else { theme::mix(sidebar_fill(&pal), pal.accent, 0.10) };
    ui.painter().rect_filled(rect, 8, fill);
    ui.painter().text(rect.left_center() + vec2(12.0, 0.0), Align2::LEFT_CENTER, theme::glyph(Icon::CircleArrowUp).to_string(), FontId::proportional(14.0), pal.accent);
    ui.painter().text(rect.left_center() + vec2(36.0, 0.0), Align2::LEFT_CENTER, label, FontId::proportional(13.0), pal.text);
    if response.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    response
}

/// A map of the list of recent ones: its name, and how long ago it changed.
/// A recent map, `modified` when it was last changed as read so far
/// (`Some(None)`: it is not there).
fn recent_row(ui: &mut Ui, path: &Path, modified: Option<Option<SystemTime>>) -> Response {
    let pal = Palette::of(ui);
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::click());
    let stem = path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &stem));
    if response.hovered() {
        ui.painter().rect_filled(rect, 8, theme::mix(sidebar_fill(&pal), pal.text, 0.05));
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let (age, ink) = match modified {
        Some(Some(t)) => (ago(t), theme::mix(pal.text, pal.weak, 0.2)),
        Some(None) => ("missing".to_owned(), pal.weak),
        None => (String::new(), theme::mix(pal.text, pal.weak, 0.2)),
    };
    let world = path.extension().is_some_and(|e| e.eq_ignore_ascii_case("world"));
    ui.painter().text(
        rect.left_center() + vec2(12.0, 0.0),
        Align2::LEFT_CENTER,
        theme::glyph(if world { Icon::Import } else { Icon::Map }).to_string(),
        FontId::proportional(12.5),
        pal.weak,
    );
    let font = FontId::proportional(13.0);
    let room = rect.width() - 36.0 - 44.0;
    let name = fit_with_ellipsis(&stem, room, |s| ui.painter().layout_no_wrap(s.to_owned(), font.clone(), ink).size().x);
    ui.painter().text(rect.left_center() + vec2(34.0, 0.0), Align2::LEFT_CENTER, name, font, ink);
    ui.painter().text(rect.right_center() - vec2(10.0, 0.0), Align2::RIGHT_CENTER, age, FontId::proportional(11.5), pal.weak);
    response.on_hover_text(path.display().to_string())
}

/// `text` cut to fit in `room` as `width` measures it, with an ellipsis:
/// as many of its letters as fit, never fewer than three. A few
/// measures, whatever the text and the room: the loop it replaces took
/// the ellipsis it had just added off again, and never ended on a name too
/// long for the side bar (Massif 0.3.1 to 0.6.0, a window that did not
/// answer at its first frame).
fn fit_with_ellipsis(text: &str, room: f32, width: impl Fn(&str) -> f32) -> String {
    if width(text) <= room {
        return text.to_owned();
    }
    let chars: Vec<char> = text.chars().collect();
    let cut = |k: usize| format!("{}…", chars[..k].iter().collect::<String>().trim_end());
    // The longest cut that fits, by halves: `lo` fits (or is the least
    // allowed), `hi` does not.
    let (mut lo, mut hi) = (3.min(chars.len()), chars.len());
    while lo + 1 < hi {
        let mid = (lo + hi) / 2;
        if width(&cut(mid)) <= room {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    cut(lo)
}

impl Home {
    /// The sample maps, one row each: a picture of the land, its name, its
    /// size. Their pictures are drawn once, on a thread of their own (in
    /// the frame for tests).
    fn sample_rows(&mut self, ui: &mut Ui, action: &mut Option<HomeAction>) {
        if let Some(rx) = &self.sample_drawing {
            loop {
                match rx.try_recv() {
                    Ok((t, image)) => {
                        let texture = ui.ctx().load_texture(format!("sample {t:?}"), image, egui::TextureOptions::LINEAR);
                        self.sample_pictures.insert(t, texture);
                    }
                    Err(TryRecvError::Empty) => break,
                    Err(TryRecvError::Disconnected) => {
                        self.sample_drawing = None;
                        break;
                    }
                }
            }
        }
        if self.sample_pictures.len() < SAMPLES.len() && self.sample_drawing.is_none() {
            let (tx, rx) = channel();
            let reg = self.new_map.registry.clone();
            let sea = self.new_map.params.sea_level as f32;
            let ctx = ui.ctx().clone();
            let draw = move || {
                for t in SAMPLES {
                    let side = SAMPLE_SIDE as f64;
                    let extent = massif_core::graph::Extent { x0: -side / 2.0, z0: -side / 2.0, size: side, n: 64 };
                    let image = crate::graph_kit::template_picture(t, &reg, sea, &extent, None).unwrap_or_else(|| egui::ColorImage::filled([1, 1], Color32::GRAY));
                    if tx.send((t, image)).is_err() {
                        return;
                    }
                    ctx.request_repaint();
                }
            };
            if self.in_frame {
                draw();
                self.sample_drawing = Some(rx);
                return self.sample_rows(ui, action);
            }
            if std::thread::Builder::new().name("massif home samples".into()).spawn(|| crate::jobs::in_loading_pool(draw)).is_ok() {
                self.sample_drawing = Some(rx);
            }
        }
        for t in SAMPLES {
            if sample_row(ui, t, self.sample_pictures.get(&t)).clicked() {
                *action = Some(HomeAction::Sample(t));
            }
        }
    }
}

/// A sample map to open: its picture in a small rounded tile, its name and
/// its size.
fn sample_row(ui: &mut Ui, t: Template, picture: Option<&TextureHandle>) -> Response {
    let pal = Palette::of(ui);
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 34.0), Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, crate::i18n::tr_name(t.label())));
    if response.hovered() {
        ui.painter().rect_filled(rect, theme::TILE_RADIUS, theme::mix(sidebar_fill(&pal), pal.text, 0.05));
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let tile = Rect::from_center_size(rect.left_center() + vec2(19.0, 0.0), vec2(22.0, 22.0));
    match picture {
        Some(p) => {
            egui::Image::new((p.id(), tile.size())).corner_radius(theme::TILE_RADIUS / 2).paint_at(ui, tile);
            ui.painter().rect_stroke(tile, theme::TILE_RADIUS / 2, Stroke::new(1.0, pal.border), StrokeKind::Inside);
        }
        None => {
            ui.painter().rect_filled(tile, theme::TILE_RADIUS / 2, theme::mix(sidebar_fill(&pal), pal.text, 0.06));
        }
    }
    let ink = theme::mix(pal.text, pal.weak, 0.2);
    ui.painter().text(rect.left_center() + vec2(40.0, 0.0), Align2::LEFT_CENTER, crate::i18n::tr_name(t.label()), FontId::proportional(13.0), ink);
    ui.painter().text(rect.right_center() - vec2(10.0, 0.0), Align2::RIGHT_CENTER, format!("{SAMPLE_SIDE}²"), FontId::proportional(11.5), pal.weak);
    response.on_hover_text(crate::i18n::tr_name(t.description()))
}

/// What the list of recent maps shows while it is empty.
fn empty_state(ui: &mut Ui) {
    let pal = Palette::of(ui);
    ui.add_space(14.0);
    ui.vertical_centered(|ui| {
        let (rect, _) = ui.allocate_exact_size(vec2(44.0, 44.0), Sense::hover());
        ui.painter().circle(rect.center(), 21.0, theme::mix(sidebar_fill(&pal), pal.text, 0.05), Stroke::new(1.0, pal.border));
        ui.painter().text(rect.center(), Align2::CENTER_CENTER, theme::glyph(Icon::Map).to_string(), FontId::proportional(17.0), pal.weak);
        ui.add_space(8.0);
        ui.label(RichText::new(tr!("No maps yet")).medium().size(13.0));
        ui.add_space(2.0);
        ui.label(RichText::new(tr!("The maps you make or open show up here.")).size(11.5).color(pal.weak));
    });
}

/// How long ago `t` was, shortly: 5m, 3h, 2d, 1w, 4mo, 1y.
fn ago(t: std::time::SystemTime) -> String {
    let s = std::time::SystemTime::now().duration_since(t).map_or(0, |d| d.as_secs());
    match s {
        0..60 => tr!("now").into(),
        60..3_600 => tr!("{n}m", n = s / 60),
        3_600..86_400 => tr!("{n}h", n = s / 3_600),
        86_400..604_800 => tr!("{n}d", n = s / 86_400),
        604_800..2_592_000 => tr!("{n}w", n = s / 604_800),
        2_592_000..31_536_000 => tr!("{n}mo", n = s / 2_592_000),
        _ => tr!("{n}y", n = s / 31_536_000),
    }
}

/// The sides a new map may have, in blocks.
const MAP_SIDES: std::ops::RangeInclusive<i32> = 128..=65536;
/// The sides it may have with Settings ▸ Experimental ▸ Larger maps on.
pub(crate) const LARGE_MAP_SIDES: std::ops::RangeInclusive<i32> = 128..=262_144;

/// A side of a map made whole tiles: the nearest multiple of 128 blocks
/// (the field keeps it within the sides allowed).
fn whole_tiles(v: i32) -> i32 {
    ((v as f64 / 128.0).round() as i32 * 128).clamp(*LARGE_MAP_SIDES.start(), *LARGE_MAP_SIDES.end())
}

/// What a tile of a new map takes in memory, compressed (measured on
/// generated maps: a 44,544 × 33,536 one saved is 1 GB for 91,176 tiles).
const TILE_BYTES: u64 = 12_000;

/// A number with its thousands apart: 131,072.
pub(crate) fn thousands(n: i32) -> String {
    let digits = n.unsigned_abs().to_string();
    let mut out = String::new();
    for (k, c) in digits.chars().enumerate() {
        if k > 0 && (digits.len() - k).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    if n < 0 { format!("-{out}") } else { out }
}

/// What to say under the size of a new map wider than 65,536 blocks a
/// side: that it is experimental, and the memory it takes against the
/// computer's (`ram`); true when it is more than the computer can spare.
fn size_warning(width: i32, depth: i32, ram: Option<u64>) -> Option<(String, bool)> {
    if width.max(depth) <= *MAP_SIDES.end() {
        return None;
    }
    let tiles = (width / 128) as u64 * (depth / 128) as u64;
    let needs = tiles * TILE_BYTES;
    let size = crate::panels::human(needs);
    Some(match ram {
        Some(ram) if needs > ram / 2 => (tr!("Experimental: a map this large takes about {size} of memory, more than this computer's {ram} can spare. Massif may slow to a crawl or close.", size, ram = crate::panels::human(ram)), true),
        _ => (tr!("Experimental: a map this large takes about {size} of memory, minutes to make, and the editor is slower over it.", size), false),
    })
}

/// A setting of the new map: its name on the left (written on the
/// picture), its controls after. Where the row is.
fn setting(ui: &mut Ui, name: &str, add: &mut dyn FnMut(&mut Ui)) -> Rect {
    let pal = Palette::of(ui);
    let rect = ui
        .horizontal(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 0.0);
            let (rect, response) = ui.allocate_exact_size(vec2(70.0, ROW_H), Sense::hover());
            response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, name));
            let g = ui.painter().layout_no_wrap(name.to_owned(), FontId::proportional(12.5), theme::mix(art_weak(&pal), pal.text, 0.3));
            paint_on_art(ui.painter(), pos2(rect.left(), rect.center().y - g.size().y / 2.0), g, &pal, None);
            add(ui);
        })
        .response
        .rect;
    ui.add_space(8.0);
    rect
}

/// The build limits of a new map: the top among Minecraft's own and taller
/// ones, the bottom as deep as it may go.
fn limits(ui: &mut Ui, min_y: &mut i32, max_y: &mut i32) {
    const TOPS: [i32; 4] = [320, 512, 1024, 2032];
    let on = TOPS.map(|t| *max_y == t);
    if let Some(k) = button_group(ui, "build limits", &["320", "512", "1024", "2032"], &on) {
        *max_y = TOPS[k];
    }
    let mut bottom = *min_y;
    input_group(ui, "build bottom", &mut [Part::Text(tr!("from Y")), Part::Snapped(&mut bottom, -2032..=-64, 16.0, |v| (v as f64 / 16.0).round() as i32 * 16, tr!("whole sections of 16 blocks"))]);
    let (b, t) = massif_core::generate::build_limits(bottom, *max_y);
    *min_y = b;
    *max_y = t;
}

/// The main button: filled with the accent colour, its key after it.
fn primary(ui: &mut Ui, text: &str, key: &str) -> Response {
    let accent = theme::accent();
    // Dark ink on light accents, white on dark ones.
    let light = 0.2126 * accent.r() as f32 + 0.7152 * accent.g() as f32 + 0.0722 * accent.b() as f32 > 150.0;
    let ink = if light { Color32::from_rgb(18, 14, 10) } else { Color32::WHITE };
    let label = ui.painter().layout_no_wrap(text.to_owned(), FontId::proportional(13.5), ink);
    let hint = ui.painter().layout_no_wrap(key.to_owned(), FontId::proportional(12.0), ink.gamma_multiply(0.6));
    let (rect, response) = ui.allocate_exact_size(vec2(label.size().x + hint.size().x + 42.0, 34.0), Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, text));
    let fill = if response.hovered() { theme::mix(accent, Color32::WHITE, 0.12) } else { accent };
    ui.painter().rect_filled(rect, theme::PILL, fill);
    let y = rect.center().y;
    ui.painter().galley(pos2(rect.min.x + 18.0, y - label.size().y / 2.0), label, ink);
    ui.painter().galley(pos2(rect.max.x - 16.0 - hint.size().x, y - hint.size().y / 2.0), hint, ink);
    if response.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    response
}

/// Links in a row, centred: an icon and a name each, written on the
/// picture; hovered, the name underlined and what it opens said.
fn link_row(ui: &mut Ui, links: &[(Icon, &str, &str, HomeAction)]) -> Option<HomeAction> {
    let pal = Palette::of(ui);
    let font = FontId::proportional(12.5);
    let (gap, icon_gap) = (22.0, 6.0);
    let parts: Vec<_> = links
        .iter()
        .map(|(icon, name, _, _)| {
            (
                ui.painter().layout_no_wrap(theme::glyph(*icon).to_string(), font.clone(), pal.weak),
                ui.painter().layout_no_wrap((*name).to_owned(), font.clone(), pal.text),
            )
        })
        .collect();
    let widths: Vec<f32> = parts.iter().map(|(i, n)| i.size().x + icon_gap + n.size().x).collect();
    // As many links a line as the room takes, each line centred: in a narrow
    // window, in a long language or a wide typeface, the last ones go to a
    // line of their own rather than past the window's edge.
    let room = ui.available_width();
    let mut lines: Vec<std::ops::Range<usize>> = Vec::new();
    let (mut start, mut taken) = (0, 0.0);
    for (k, w) in widths.iter().enumerate() {
        if k > start && taken + gap + w > room {
            lines.push(start..k);
            (start, taken) = (k, *w);
        } else {
            taken += if k > start { gap + w } else { *w };
        }
    }
    lines.push(start..widths.len());
    let mut chosen = None;
    for line in lines {
        let total = widths[line.clone()].iter().sum::<f32>() + gap * (line.len().saturating_sub(1)) as f32;
        let (row, _) = ui.allocate_exact_size(vec2(room, 22.0), Sense::hover());
        let mut x = row.center().x - total / 2.0;
        for k in line {
            let ((_, name, tip, act), (icon, label), w) = (&links[k], &parts[k], widths[k]);
            let h = icon.size().y.max(label.size().y);
            let rect = Rect::from_min_size(pos2(x, row.center().y - h / 2.0), vec2(w, h));
            let response = ui.interact(rect.expand(4.0), egui::Id::unique(("home link", k)), Sense::click()).on_hover_text(*tip);
            response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Link, true, *name));
            let hovered = response.hovered();
            let painter = ui.painter();
            let icon_at = pos2(x, row.center().y - icon.size().y / 2.0);
            let at = pos2(x + icon.size().x + icon_gap, row.center().y - label.size().y / 2.0);
            let label_size = label.size();
            paint_on_art(painter, icon_at, icon.clone(), &pal, Some(if hovered { pal.accent } else { art_weak(&pal) }));
            paint_on_art(painter, at, label.clone(), &pal, Some(pal.text));
            if hovered || pal.high {
                let y = (at.y + label_size.y - 1.5).round() + 0.5;
                painter.hline(at.x..=at.x + label_size.x, y, Stroke::new(3.0, backdrop_fill(&pal).gamma_multiply(0.6)));
                painter.hline(at.x..=at.x + label_size.x, y, Stroke::new(1.0, pal.text));
            }
            if hovered {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            if response.clicked() {
                chosen = Some(act.clone());
            }
            x += w + gap;
        }
    }
    chosen
}

/// A rectangle with rounded corners drawn in dashes.
fn dashed_rect(painter: &egui::Painter, rect: Rect, color: Color32) {
    let r = 12.0;
    let mut points = Vec::new();
    let corners = [
        (pos2(rect.max.x - r, rect.min.y + r), -90.0f32),
        (pos2(rect.max.x - r, rect.max.y - r), 0.0),
        (pos2(rect.min.x + r, rect.max.y - r), 90.0),
        (pos2(rect.min.x + r, rect.min.y + r), 180.0),
    ];
    for (c, start) in corners {
        for k in 0..=8 {
            let a = (start + k as f32 * 90.0 / 8.0).to_radians();
            points.push(c + vec2(a.cos(), a.sin()) * r);
        }
    }
    points.push(points[0]);
    painter.add(egui::Shape::dashed_line(&points, Stroke::new(1.3, color), 6.0, 5.0));
}

// ----------------------------------------------------------- sentence --

/// The size of the new map's sentence, its words and its fields.
const SENTENCE: f32 = 19.0;
/// The height of a field of the sentence, and of a line of it.
const FIELD_H: f32 = 34.0;
const LINE_H: f32 = 46.0;
/// Between a number of the sentence and its pill's ends.
const FIELD_PAD: f32 = 12.0;

/// A field of the sentence.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Slot {
    Size,
    Height,
    Bottom,
    Terrain,
    Sea,
    Blocks,
    /// The quiet "+ sea level" at its end.
    SeaToggle,
}

/// A word of the sentence, or one of its fields.
#[derive(Debug, Clone, PartialEq)]
enum Bit {
    Word(String),
    Slot(Slot),
}

/// The fields' ids, kept in memory while a number is typed.
struct SentenceIds {
    width: egui::Id,
    depth: egui::Id,
    bottom: egui::Id,
    sea: egui::Id,
}

impl SentenceIds {
    fn new() -> Self {
        Self {
            width: egui::Id::unique("home size width"),
            depth: egui::Id::unique("home size depth"),
            bottom: egui::Id::unique("home bottom"),
            sea: egui::Id::unique("home sea level"),
        }
    }
}

/// A sentence of the language shown, `{name}` where a field goes, in
/// chunks that a line does not break inside: its words, a field with the
/// punctuation written against it ("{bottom},").
fn sentence(text: &str) -> Vec<Vec<Bit>> {
    text.split_whitespace()
        .map(|word| {
            let mut bits = Vec::new();
            let mut rest = word;
            while let Some(open) = rest.find('{') {
                let Some(close) = rest[open..].find('}').map(|c| open + c) else { break };
                if open > 0 {
                    bits.push(Bit::Word(rest[..open].to_owned()));
                }
                let slot = match &rest[open + 1..close] {
                    "size" => Some(Slot::Size),
                    "height" => Some(Slot::Height),
                    "bottom" => Some(Slot::Bottom),
                    "terrain" => Some(Slot::Terrain),
                    "sea" => Some(Slot::Sea),
                    "blocks" => Some(Slot::Blocks),
                    _ => None,
                };
                match slot {
                    Some(s) => bits.push(Bit::Slot(s)),
                    None => bits.push(Bit::Word(rest[open..=close].to_owned())),
                }
                rest = &rest[close + 1..];
            }
            if !rest.is_empty() {
                bits.push(Bit::Word(rest.to_owned()));
            }
            bits
        })
        .collect()
}

/// A chunk that starts on a comma, a full stop, a colon or a semicolon
/// written against the chunk before it, as a clause added after a field.
fn glue_leading_punctuation(chunks: &mut Vec<Vec<Bit>>) {
    let mut k = 1;
    while k < chunks.len() {
        if let Some(Bit::Word(w)) = chunks[k].first()
            && w.starts_with([',', '.', ';', ':'])
        {
            let chunk = chunks.remove(k);
            chunks[k - 1].extend(chunk);
        } else {
            k += 1;
        }
    }
}

/// Chunks `widths` wide into lines of at most `room`, `gap` between them:
/// as many a line as fit, never none.
fn break_lines(widths: &[f32], gap: f32, room: f32) -> Vec<std::ops::Range<usize>> {
    let mut lines = Vec::new();
    let (mut start, mut taken) = (0, 0.0);
    for (k, w) in widths.iter().enumerate() {
        if k > start && taken + gap + w > room {
            lines.push(start..k);
            (start, taken) = (k, *w);
        } else {
            taken += if k > start { gap + w } else { *w };
        }
    }
    if start < widths.len() {
        lines.push(start..widths.len());
    }
    lines
}

/// [`break_lines`], chunk `k` on the line of chunk `k − 1` where `keep[k]`.
fn break_kept(widths: &[f32], keep: &[bool], gap: f32, room: f32) -> Vec<std::ops::Range<usize>> {
    let mut groups: Vec<std::ops::Range<usize>> = Vec::new();
    for (k, kept) in keep.iter().enumerate().take(widths.len()) {
        match groups.last_mut() {
            Some(g) if *kept => g.end = k + 1,
            _ => groups.push(k..k + 1),
        }
    }
    let group_w: Vec<f32> = groups.iter().map(|g| widths[g.clone()].iter().sum::<f32>() + gap * (g.len() - 1) as f32).collect();
    break_lines(&group_w, gap, room).into_iter().map(|l| groups[l.start].start..groups[l.end - 1].end).collect()
}

/// The heights a world may have from `min_y`: the least (its top at
/// Minecraft's own, 320), 384, 512, 1,024 and 2,048 blocks where they fit,
/// and the most (its top at 2,032).
fn height_choices(min_y: i32) -> Vec<i32> {
    let (least, most) = (massif_core::generate::VANILLA_LIMITS.1 - min_y, massif_core::generate::MAX_LIMITS.1 - min_y);
    let mut all: Vec<i32> = std::iter::once(least).chain([384, 512, 1024, 2048].into_iter().filter(|h| *h > least && *h < most)).chain(std::iter::once(most)).collect();
    all.dedup();
    all
}

/// The build limits of `p` from `min_y`, `height` tall where they may be.
fn set_height(p: &mut GenParams, min_y: i32, height: i32) {
    let top = (min_y + height).clamp(massif_core::generate::VANILLA_LIMITS.1, massif_core::generate::MAX_LIMITS.1);
    (p.min_y, p.max_y) = massif_core::generate::build_limits(min_y, top);
}

/// The pill a number of the sentence is typed in: the controls' fill and
/// hairline, legible over the art.
fn field_pill(ui: &Ui, rect: Rect) {
    let pal = Palette::of(ui);
    let v = &ui.visuals().widgets.inactive;
    ui.painter().rect(rect, theme::PILL, v.weak_bg_fill, Stroke::new(1.0, if pal.high { pal.control_border() } else { v.bg_stroke.color }), StrokeKind::Inside);
}

/// A select of the sentence in `rect`: the app's select, its words as
/// large as the sentence's.
fn sentence_select(ui: &mut Ui, rect: Rect, id: &str, label: &str, menu: impl FnOnce(&mut Ui)) {
    let mut child = ui.new_child(UiBuilder::new().max_rect(rect).layout(egui::Layout::left_to_right(Align::Center)));
    child.spacing_mut().interact_size.y = FIELD_H;
    crate::widgets::combo(id).selected_text(RichText::new(label).size(SENTENCE)).width(rect.width()).height(380.0).show_ui(&mut child, |ui| {
        ui.set_min_width(rect.width().max(180.0));
        menu(ui)
    });
}

/// A seed from the clock.
pub fn random_seed() -> i64 {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0) as u64;
    let mut x = nanos ^ 0x9e37_79b9_7f4a_7c15;
    x ^= x >> 33;
    x = x.wrapping_mul(0xff51_afd7_ed55_8ccd);
    x ^= x >> 33;
    (x >> 16) as i64
}

/// A seed typed in: a number, or any text (as Minecraft takes it).
pub fn parse_seed(text: &str) -> i64 {
    let t = text.trim();
    if let Ok(n) = t.parse::<i64>() {
        return n;
    }
    // Java's String.hashCode.
    t.encode_utf16().fold(0i32, |h, c| h.wrapping_mul(31).wrapping_add(c as i32)) as i64
}

#[cfg(test)]
mod backdrop_tests {
    use super::*;

    /// Every thread of rayon's global pool held until the guard is dropped
    /// (or, at the latest, after `most`), as a slow load in it would.
    pub(crate) struct BusyPool(Arc<std::sync::atomic::AtomicBool>);

    impl BusyPool {
        pub(crate) fn hold(most: std::time::Duration) -> Self {
            use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
            let free = Arc::new(AtomicBool::new(false));
            let held = Arc::new(AtomicUsize::new(0));
            let threads = rayon::current_num_threads();
            for _ in 0..threads {
                let (free, held) = (free.clone(), held.clone());
                rayon::spawn(move || {
                    held.fetch_add(1, Ordering::SeqCst);
                    let until = std::time::Instant::now() + most;
                    while !free.load(Ordering::SeqCst) && std::time::Instant::now() < until {
                        std::thread::sleep(std::time::Duration::from_millis(5));
                    }
                });
            }
            let until = std::time::Instant::now() + std::time::Duration::from_secs(10);
            while held.load(Ordering::SeqCst) < threads && std::time::Instant::now() < until {
                std::thread::sleep(std::time::Duration::from_millis(1));
            }
            Self(free)
        }
    }

    impl Drop for BusyPool {
        fn drop(&mut self) {
            self.0.store(true, std::sync::atomic::Ordering::SeqCst);
        }
    }

    /// The home screen's first frame waits on no work of rayon's global
    /// pool, which slow loads may hold (0.5.1 waited there for minutes on a
    /// slow computer with many WorldPainter brushes): its picture and the
    /// new map's preview come later, from threads of their own, as do the
    /// A name cut to fit takes letters off, and ends whatever the room: the
    /// loop before took off the ellipsis it had just added, and never ended.
    #[test]
    fn a_long_name_is_cut_and_the_cut_ends() {
        let width = |s: &str| s.chars().count() as f32 * 7.0;
        assert_eq!(fit_with_ellipsis("Alps", 100.0, width), "Alps");
        let cut = fit_with_ellipsis("Mein riesiges Königreich mit Bergen und Flüssen", 140.0, width);
        assert!(cut.ends_with('…') && width(&cut) <= 140.0 && cut.chars().count() == 20, "{cut}");
        assert!(cut.starts_with("Mein riesiges"), "{cut}");
        // No room at all: the least, at once.
        assert_eq!(fit_with_ellipsis("Northern Isles", 0.0, width), "Nor…");
        assert_eq!(fit_with_ellipsis("ab", -5.0, width), "ab…");
        let long: String = "x".repeat(100_000);
        assert!(fit_with_ellipsis(&long, 300.0, width).chars().count() <= 43);
    }

    /// The home screen's side bar draws its recent maps whatever they are:
    /// names too long for it (Zumonym's start stayed for ever at "the side
    /// bar and the recent maps" in 0.6.0), Windows paths with drive letters,
    /// backslashes and shares, letters beyond ASCII, a folder, a file not
    /// there, no list at all; in a window from the smallest to a large one,
    /// at the scales Windows offers, in German. A frame that does not end is
    /// a failure here, not a test that hangs.
    #[test]
    fn the_side_bar_draws_any_recent_maps() {
        let dir = std::env::temp_dir().join(format!("massif-recent-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("a folder.massif")).unwrap();
        let lists: Vec<Vec<PathBuf>> = vec![
            Vec::new(),
            vec![
                dir.join("Mein riesiges Königreich mit Bergen, Flüssen und einer Küste im Norden.massif"),
                PathBuf::from(r"C:\Users\Jürgen Müller\Documents\Minecraft Karten\Überlebensinsel Version 2 (final).massif"),
                PathBuf::from(r"\\NAS\maps\server spawn.world"),
                dir.join("a folder.massif"),
                dir.join("not there.massif"),
                PathBuf::from("x.massif"),
                PathBuf::from(format!("{}.massif", "Ä".repeat(300))),
            ],
        ];
        let (done, finished) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            crate::i18n::set_language(crate::i18n::Language::German);
            for recent in lists {
                for (size, ppp) in [(vec2(960.0, 640.0), 1.5), (vec2(1280.0, 720.0), 1.25), (vec2(1366.0, 768.0), 1.0), (vec2(1920.0, 1080.0), 1.0)] {
                    let mut home = Home::new(massif_core::Registry::vanilla());
                    home.in_frame = false;
                    let recent = recent.clone();
                    let mut h = egui_kittest::Harness::builder()
                        .with_size(size)
                        .with_pixels_per_point(ppp)
                        .with_accessibility_check(false)
                        .build_ui_state(move |ui, home: &mut Home| {
                            crate::theme::install(ui.ctx());
                            home.ui(ui, &recent, None);
                        }, home);
                    h.run_steps(3);
                }
            }
            let _ = done.send(());
        });
        let drawn = finished.recv_timeout(std::time::Duration::from_secs(60));
        let _ = std::fs::remove_dir_all(&dir);
        assert!(drawn.is_ok(), "a frame of the home screen did not end");
    }

    /// The home screen's first frame waits on no work of rayon's global
    /// pool, which slow loads may hold: see the notes above `BusyPool`; the
    /// ages of the recent maps come later too.
    #[test]
    fn the_first_frame_waits_on_nothing() {
        let mut home = Home::new(massif_core::Registry::vanilla());
        home.in_frame = false;
        let recent = vec![std::env::temp_dir().join("massif-no-such-map.massif")];
        let mut h = egui_kittest::Harness::builder()
            .with_size(vec2(1280.0, 800.0))
            .with_accessibility_check(false)
            .build_ui_state(move |ui, (shown, home): &mut (bool, Home)| {
                // The app's fonts first, as the app has them when it starts.
                if !*shown {
                    crate::theme::install(ui.ctx());
                    crate::theme::set_typeface(ui.ctx(), Default::default());
                    return;
                }
                home.ui(ui, &recent, None);
            }, (false, home));
        h.step();
        h.state_mut().0 = true;
        let busy = BusyPool::hold(std::time::Duration::from_secs(20));
        let start = std::time::Instant::now();
        h.step();
        let first = start.elapsed();
        drop(busy);
        assert!(first < std::time::Duration::from_secs(3), "the first frame took {first:?} while the pool was busy");
        // What was left to the threads comes.
        let until = std::time::Instant::now() + std::time::Duration::from_secs(30);
        loop {
            h.step();
            let home = &h.state().1;
            let done = (home.waves.is_some() || home.pond.is_some()) && home.ages.len() == 1;
            if done {
                assert_eq!(home.ages.values().next(), Some(&None), "the map is missing");
                break;
            }
            assert!(std::time::Instant::now() < until, "the picture and the ages never came");
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
    }

    /// What loads in the pool kept for loads leaves rayon's global pool to
    /// the interface.
    #[test]
    fn loads_leave_the_global_pool_free() {
        use rayon::prelude::*;
        let free = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let held = free.clone();
        let load = std::thread::spawn(move || {
            crate::jobs::in_loading_pool(|| {
                (0..64).into_par_iter().for_each(|_| {
                    let until = std::time::Instant::now() + std::time::Duration::from_secs(20);
                    while !held.load(std::sync::atomic::Ordering::SeqCst) && std::time::Instant::now() < until {
                        std::thread::sleep(std::time::Duration::from_millis(5));
                    }
                })
            })
        });
        std::thread::sleep(std::time::Duration::from_millis(50));
        let start = std::time::Instant::now();
        let sum: u64 = (0..10_000u64).into_par_iter().sum();
        assert_eq!(sum, 49_995_000);
        assert!(start.elapsed() < std::time::Duration::from_secs(3), "the global pool waited {:?}", start.elapsed());
        free.store(true, std::sync::atomic::Ordering::SeqCst);
        load.join().unwrap();
    }

    /// The size of a new map typed a key at a time: what shows is what was
    /// typed, and the map keeps its size, until it is done (Enter); then it
    /// is whole tiles, the nearest. Enter only ends the typing: the map is
    /// not made. Renders the field and its note with MASSIF_SNAPSHOT_DIR.
    #[test]
    fn typing_a_size_waits_for_enter() {
        use egui_kittest::kittest::Queryable;
        use egui::accesskit::Role;
        let mut home = Home::new(massif_core::Registry::vanilla());
        home.in_frame = false;
        // The preview of the new map is drawn on a thread that asks for a
        // frame when done: on a busy machine that comes a few frames late.
        let mut h = egui_kittest::Harness::builder()
            .with_size(vec2(1280.0, 800.0))
            .with_pixels_per_point(std::env::var("MASSIF_SNAPSHOT_PPP").ok().and_then(|s| s.parse().ok()).unwrap_or(1.0))
            .with_accessibility_check(false)
            .with_max_steps(32)
            .wgpu()
            .build_ui_state(move |ui, (made, shown, home): &mut (bool, bool, Home)| {
                // The app's fonts first, as the app has them when it starts.
                if !*shown {
                    crate::theme::install(ui.ctx());
                    crate::theme::set_typeface(ui.ctx(), Default::default());
                    *shown = true;
                    return;
                }
                *made |= home.ui(ui, &[], None).is_some();
            }, (false, false, home));
        h.run();
        let snapshots = std::env::var_os("MASSIF_SNAPSHOT_DIR").map(std::path::PathBuf::from);
        for (typed, expected) in [("1024", 1024), ("1000", 1024), ("5000", 4992)] {
            let width = h.get_all_by_role(Role::SpinButton).next().expect("the width").rect();
            h.get_all_by_role(Role::SpinButton).next().unwrap().click();
            h.run();
            let before = h.state().2.new_map.width;
            let field = |h: &egui_kittest::Harness<'_, (bool, bool, Home)>| h.get_all_by_role(Role::TextInput).find(|n| n.rect().intersects(width)).map(|n| n.value().unwrap_or_default()).expect("the width typed in");
            h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
            h.run();
            for k in 1..=typed.len() {
                h.get_all_by_role(Role::TextInput).find(|n| n.rect().intersects(width)).unwrap().type_text(&typed[k - 1..k]);
                h.run();
                assert_eq!(field(&h), typed[..k], "the field shows what was typed");
                assert_eq!(h.state().2.new_map.width, before, "the size waits while {} is typed", &typed[..k]);
            }
            h.key_press(egui::Key::Enter);
            h.run();
            assert_eq!(h.state().2.new_map.width, expected, "{typed} became whole tiles");
            assert!(!h.state().0, "Enter ended the typing, and did not make the map");
            assert!(h.query_all_by_role(Role::TextInput).all(|n| !n.rect().intersects(width)), "no longer typed in");
            if let Some(dir) = &snapshots
                && typed == "5000"
            {
                std::fs::create_dir_all(dir).unwrap();
                h.render().unwrap().save(dir.join("new-map-size-snapped.png")).unwrap();
            }
        }
    }
}

#[cfg(test)]
mod size_tests {
    use super::*;

    /// No word under a map within the old limit; past it, the memory it
    /// takes (12 KB a tile), plainly too much for a computer that cannot
    /// spare it.
    #[test]
    fn a_larger_map_says_what_it_takes() {
        assert_eq!(size_warning(65_536, 65_536, Some(8 << 30)), None);
        let (text, too_much) = size_warning(131_072, 131_072, Some(64 << 30)).unwrap();
        assert!(!too_much && text.contains("11.7 GiB"), "{text}");
        let (text, too_much) = size_warning(131_072, 65_536, Some(8 << 30)).unwrap();
        assert!(too_much && text.contains("5.9 GiB") && text.contains("8.0 GiB"), "{text}");
        assert!(size_warning(262_144, 262_144, None).is_some_and(|(_, too_much)| !too_much), "unknown memory: no alarm");
        assert_eq!(whole_tiles(300_000), *LARGE_MAP_SIDES.end());
        assert_eq!(thousands(262_144), "262,144");
        assert_eq!(thousands(-1_000), "-1,000");
        assert_eq!(thousands(512), "512");
    }
}

#[cfg(test)]
mod prompt_tests {
    use super::*;
    use egui::accesskit::Role;
    use egui_kittest::kittest::Queryable;

    type State = (Option<HomeAction>, bool, egui::Theme, Home);

    /// The home screen in a window `size` wide and tall, its fonts as the
    /// app has them, what it asked for kept.
    fn harness(size: egui::Vec2, theme: egui::Theme, ppp: f32) -> egui_kittest::Harness<'static, State> {
        let mut home = Home::new(massif_core::Registry::vanilla());
        home.in_frame = false;
        home.wave_time = Some(0.0);
        let mut h = egui_kittest::Harness::builder()
            .with_size(size)
            .with_pixels_per_point(ppp)
            .with_accessibility_check(false)
            .with_max_steps(32)
            .wgpu()
            .build_ui_state(move |ui, (asked, shown, theme, home): &mut State| {
                if !*shown {
                    crate::theme::install(ui.ctx());
                    crate::theme::set_typeface(ui.ctx(), Default::default());
                    *shown = true;
                }
                ui.ctx().set_theme(*theme);
                if let Some(a) = home.ui(ui, &[], None) {
                    *asked = Some(a);
                }
            }, (None, false, theme, home));
        h.run();
        h
    }

    /// The settings a new map was made with before the sentence (Massif
    /// 1.5.0's New map, untouched): its defaults as GenParams has them, the
    /// map's name, size and seed.
    fn made_before(nm: &NewMap) -> GenParams {
        GenParams { name: "New World".into(), seed: parse_seed(&nm.seed), tiles_x: 8, tiles_z: 8, ..GenParams::default() }
    }

    /// Enter on the sentence as it first shows makes the map New map made
    /// before for the same values: no template, the same settings.
    #[test]
    fn the_defaults_make_the_map_as_before() {
        let mut h = harness(vec2(1280.0, 800.0), egui::Theme::Dark, 1.0);
        h.key_press(egui::Key::Enter);
        h.run();
        let expected = made_before(&h.state().3.new_map);
        match h.state().0.clone() {
            Some(HomeAction::Create(p, template)) => {
                assert_eq!(p, expected);
                assert_eq!(template, None);
            }
            other => panic!("Enter made {other:?}"),
        }
    }

    /// The words change the map: a height, a land, a sea; Surprise me picks
    /// the same land for the same seed.
    #[test]
    fn the_sentence_sets_the_map() {
        let mut h = harness(vec2(1280.0, 800.0), egui::Theme::Light, 1.0);
        h.get(egui_kittest::kittest::by().role(Role::ComboBox).value("Hills")).click();
        h.run();
        h.get_by_label("Mountains").click();
        h.run();
        h.get(egui_kittest::kittest::by().role(Role::ComboBox).value("384")).click();
        h.run();
        h.get_by_label("2,048 blocks").click();
        h.run();
        h.get_by_label("Sea level").click();
        h.run();
        let nm = &h.state().3.new_map;
        assert!(nm.sea);
        let p = nm.params();
        assert_eq!((p.landform, p.min_y, p.max_y, p.sea_level), (Landform::Mountains, -64, 1984, 63));
        // The sea's field types a level in.
        let sea = h.get_all_by_role(Role::SpinButton).last().expect("the sea level").rect();
        h.get_all_by_role(Role::SpinButton).last().unwrap().click();
        h.run();
        h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
        h.get_all_by_role(Role::TextInput).find(|n| n.rect().intersects(sea)).unwrap().type_text("40");
        h.key_press(egui::Key::Enter);
        h.run();
        assert_eq!(h.state().3.new_map.params().sea_level, 40);
        assert!(h.state().0.is_none(), "Enter ended the typing only");
        // Taken off again: the land's own level.
        h.get_by_label("Sea level").click();
        h.run();
        assert_eq!(h.state().3.new_map.params().sea_level, 63);

        let mut nm = NewMap::new(massif_core::Registry::vanilla());
        nm.surprise = true;
        let mut lands = std::collections::HashSet::new();
        for seed in 0..40 {
            nm.seed = seed.to_string();
            let (a, b) = (nm.made(), nm.made());
            assert_eq!(a, b, "the same seed, the same land");
            lands.insert(format!("{:?} {:?}", a.0.landform, a.1));
        }
        assert!(lands.len() > 4, "the seeds pick lands of all sorts: {lands:?}");
    }

    /// A sentence breaks between its words, never inside a field and its
    /// comma; a clause after a field sticks to it.
    #[test]
    fn a_sentence_breaks_between_words() {
        let chunks = sentence("A map of {size} blocks, {height} high from {bottom}, with {terrain}");
        assert_eq!(chunks[3], vec![Bit::Slot(Slot::Size)]);
        assert_eq!(chunks[8], vec![Bit::Slot(Slot::Bottom), Bit::Word(",".into())]);
        let mut more = chunks.clone();
        more.extend(sentence(", made of {blocks}"));
        glue_leading_punctuation(&mut more);
        assert_eq!(more.len(), chunks.len() + 3);
        assert_eq!(more[chunks.len() - 1], vec![Bit::Slot(Slot::Terrain), Bit::Word(",".into())]);
        assert_eq!(break_lines(&[50.0, 50.0, 50.0], 10.0, 120.0), vec![0..2, 2..3]);
        assert_eq!(break_lines(&[500.0, 50.0], 10.0, 120.0), vec![0..1, 1..2], "a chunk wider than the room has a line");
        assert_eq!(break_kept(&[50.0, 50.0, 50.0], &[false, false, true], 10.0, 120.0), vec![0..1, 1..3], "a field kept with the word before it");
        assert_eq!(height_choices(-64), vec![384, 512, 1024, 2048, 2096]);
        assert_eq!(height_choices(-2032), vec![2352, 4064]);
    }

    /// Renders of the home screen with MASSIF_SNAPSHOT_DIR: light and dark,
    /// a select open, a sea level, a narrow window where the sentence wraps
    /// (MASSIF_SNAPSHOT_PPP=2 as on a Retina screen).
    #[test]
    fn the_sentence_renders() {
        let Some(dir) = std::env::var_os("MASSIF_SNAPSHOT_DIR").map(PathBuf::from) else { return };
        std::fs::create_dir_all(&dir).unwrap();
        let ppp: f32 = std::env::var("MASSIF_SNAPSHOT_PPP").ok().and_then(|s| s.parse().ok()).unwrap_or(1.0);
        let suffix = if ppp > 1.0 { "@2x" } else { "" };
        for (theme, name) in [(egui::Theme::Light, "light"), (egui::Theme::Dark, "dark")] {
            let mut h = harness(vec2(1280.0, 800.0), theme, ppp);
            h.render().unwrap().save(dir.join(format!("home-prompt-{name}{suffix}.png"))).unwrap();
            h.get(egui_kittest::kittest::by().role(Role::ComboBox).value("Hills")).click();
            h.run();
            h.render().unwrap().save(dir.join(format!("home-prompt-{name}-land-open{suffix}.png"))).unwrap();
            h.key_press(egui::Key::Escape);
            h.run();
            h.get_by_label("Sea level").click();
            h.run();
            h.render().unwrap().save(dir.join(format!("home-prompt-{name}-sea{suffix}.png"))).unwrap();
            let mut h = harness(vec2(900.0, 700.0), theme, ppp);
            h.get_by_label("Sea level").click();
            h.run();
            h.render().unwrap().save(dir.join(format!("home-prompt-{name}-narrow{suffix}.png"))).unwrap();
        }
    }
}
