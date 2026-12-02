//! Edit ▸ Populate whole map: the dialog that decorates the map as the
//! game would — trees, plants, water plants, ores, villages —, and the work
//! it does in the background. Everything is laid with Massif's own layers
//! and structures (see `massif_core::populate`), as one step to undo, so
//! that what is not wanted can be rubbed out, painted over or moved.

use crate::theme::{self, Icon, Palette, RichTextExt};
use crate::widgets::{Field, button_group, row, switch, well};
use egui::{RichText, Ui};
use massif_core::auto::AutoRules;
use massif_core::populate::{Family, MAX_DENSITY, Preview, Settings, Site};
use massif_core::registry::Registry;
use massif_core::selection::Selection;
use massif_core::world::Dimension;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, channel};

/// The names of the tree layers Populate adds (see
/// [`massif_core::populate::TREE_SETS`]), as the language files know them.
#[allow(dead_code)]
const SETS: [&str; 5] = [tn!("Oak and birch forest"), tn!("Dark forest"), tn!("Taiga forest"), tn!("Old-growth taiga"), tn!("Snowy firs")];

/// Tiles the preview reads at most.
const PREVIEW_TILES: usize = 96;

/// What the preview found: the layers, and the villages' sites.
type Found = (Preview, Vec<Site>);

/// The dialog of Populate.
pub struct PopulateForm {
    pub settings: Settings,
    map: Arc<Dimension>,
    registry: Arc<Registry>,
    rules: Arc<AutoRules>,
    sea: i32,
    selection: Option<Arc<Selection>>,
    made_for: Option<String>,
    changed: Option<(f64, String)>,
    rx: Option<Receiver<Found>>,
    found: Option<Found>,
}

/// What the dialog wants done.
pub enum Choice {
    Keep,
    Close,
    Apply(Settings),
}

/// Whether the game's own village themes can be built: their files read,
/// still being read, or not to be had.
#[derive(Debug, Clone, PartialEq)]
pub enum Villages {
    Ready,
    Reading,
    Missing(String),
}

impl PopulateForm {
    pub fn new(map: Dimension, registry: Registry, rules: AutoRules, sea: i32, last: Option<Settings>) -> Self {
        let selection = map.selection.clone();
        let mut settings = last.unwrap_or_default();
        settings.selection_only = selection.is_some();
        Self { settings, map: Arc::new(map), registry: Arc::new(registry), rules: Arc::new(rules), sea, selection, made_for: None, changed: None, rx: None, found: None }
    }

    /// What the preview found (for tests).
    #[cfg(test)]
    pub fn found(&self) -> Option<&Found> {
        self.found.as_ref()
    }

    pub fn ui(&mut self, ui: &mut Ui, villages: &Villages) -> Choice {
        let pal = Palette::of(ui);
        let mut choice = Choice::Keep;
        ui.set_width(700.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new(theme::glyph(Icon::TreeDeciduous).to_string()).size(17.0).color(pal.accent));
            ui.label(RichText::new(tr!("Populate whole map")).size(16.0).bold());
        });
        ui.add(
            egui::Label::new(
                RichText::new(tr!("Trees, plants, water plants, ores and villages laid as the game lays them, biome by biome, following each column's height, slope and water. All of it is Massif's own layers and structures: repaint, erase or move what you do not want afterwards."))
                    .size(12.0)
                    .color(pal.weak),
            )
            .wrap(),
        );
        ui.add_space(12.0);
        let room = (ui.ctx().content_rect().height() - 290.0).max(160.0);
        egui::ScrollArea::vertical().id_salt("populate settings").max_height(room).show(ui, |ui| {
            ui.horizontal_top(|ui| {
                ui.vertical(|ui| {
                    ui.set_width(360.0);
                    self.controls(ui, villages);
                });
                ui.add_space(12.0);
                ui.vertical(|ui| self.preview(ui, villages));
            });
        });
        ui.add_space(10.0);
        ui.label(RichText::new(tr!("Painted layers stay as they are unless Replace is on; locked layers always do. One step to undo.")).size(11.5).color(pal.weak));
        ui.add_space(10.0);
        let s = &self.settings;
        let any = s.trees.on || s.plants.on || s.water.on || s.ores.on || (s.villages.on && *villages == Villages::Ready);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.add_enabled(any, theme::primary_button(ui, tr!("Populate"))).clicked() {
                let mut s = self.settings.clone();
                s.villages.on &= *villages == Villages::Ready;
                choice = Choice::Apply(s);
            }
            if ui.button(tr!("Cancel")).clicked() {
                choice = Choice::Close;
            }
        });
        choice
    }

    fn controls(&mut self, ui: &mut Ui, villages: &Villages) {
        let pal = Palette::of(ui);
        let head = |ui: &mut Ui, name: &str| {
            ui.add_space(4.0);
            ui.label(RichText::new(name).size(11.5).color(pal.weak).medium());
            ui.add_space(2.0);
        };
        let s = &mut self.settings;
        head(ui, tr!("What to lay"));
        well(ui, |ui| {
            family(ui, tr!("Trees"), &mut s.trees, Some(tr!("Forests, woods and lone trees of the tree pack, the species of each biome, bushes under some")));
            family(ui, tr!("Ground plants"), &mut s.plants, Some(tr!("Grass, flowers in patches, ferns, mushrooms; dead bushes and cacti on sand; snow in snowy biomes")));
            family(ui, tr!("Water plants"), &mut s.water, Some(tr!("Seagrass and kelp, coral in warm seas, sugar cane on the banks")));
            family(ui, tr!("Ores"), &mut s.ores, Some(tr!("The game's ores for the map's depth, as rich as set: the settings of Edit ▸ Ores, for the whole map")));
            family(ui, tr!("Villages"), &mut s.villages, Some(tr!("The game's villages on flat land of the biomes they grow in, as structures to move, draw again or delete")));
        });
        if s.villages.on {
            let note = match villages {
                Villages::Ready => None,
                Villages::Reading => Some((tr!("Reading the game's files for its villages…").to_owned(), pal.weak)),
                Villages::Missing(why) => Some((tr!("No villages: {why}", why), pal.danger)),
            };
            if let Some((note, color)) = note {
                ui.add(egui::Label::new(RichText::new(note).size(11.5).color(color)).wrap());
            }
        }
        head(ui, tr!("Where"));
        well(ui, |ui| {
            row(ui, tr!("Over"), |ui| {
                let has = self.selection.is_some();
                ui.add_enabled_ui(has, |ui| {
                    if let Some(k) = button_group(ui, "populate area", &[tr!("Whole map"), tr!("Selection")], &[!s.selection_only, s.selection_only]) {
                        s.selection_only = k == 1;
                    }
                });
            });
            row(ui, tr!("Replace painted layers"), |ui| {
                switch(ui, &mut s.replace).on_hover_text(tr!("The families ticked laid again from scratch, over the layers painted there (locked ones stay)"));
            });
            row(ui, tr!("Seed"), |ui| {
                if ui.small_button(theme::glyph(Icon::Dices).to_string()).on_hover_text(tr!("Another seed")).clicked() {
                    s.seed = s.seed.wrapping_mul(1_103_515_245).wrapping_add(12_345) % 1_000_000;
                }
                ui.add(Field::new(&mut s.seed, 0..=999_999));
            });
        });
        head(ui, tr!("Keep away"));
        let map = &self.map;
        well(ui, |ui| {
            row(ui, tr!("Keep away from blocks"), |ui| {
                let mut on = s.keep_away.is_some();
                if switch(ui, &mut on).on_hover_text(tr!("Lay no trees or plants near a village's fences and paths, near water, a terrain or a layer")).changed() {
                    s.keep_away = on.then(|| massif_core::keep_away::KeepAway { near: vec![massif_core::keep_away::Near::Structures], ..Default::default() });
                }
            });
            if s.keep_away.is_some() {
                ui.add_space(4.0);
                crate::keep_away_ui::keep_away_editor(ui, &mut s.keep_away, &self.registry, &|| crate::keep_away_ui::structure_blocks(&map.structures), "populate keep away", false);
                ui.add_space(4.0);
            }
        });
    }

    /// What each family would lay, from a sample of the map, made again
    /// once the settings rest.
    fn preview(&mut self, ui: &mut Ui, villages: &Villages) {
        let pal = Palette::of(ui);
        let ctx = ui.ctx().clone();
        let now = ctx.input(|i| i.time);
        let key = format!("{:?}", self.settings);
        if self.made_for.as_deref() != Some(&key) {
            match &self.changed {
                Some((_, k)) if *k == key => {}
                _ => self.changed = Some((now, key.clone())),
            }
            let since = self.changed.as_ref().map_or(0.0, |(t, _)| now - t);
            if since > 0.25 || self.made_for.is_none() {
                self.made_for = Some(key);
                let (tx, rx) = channel();
                self.rx = Some(rx);
                let (map, reg, rules, sea, settings, ctx) = (self.map.clone(), self.registry.clone(), self.rules.clone(), self.sea, self.settings.clone(), ctx.clone());
                let area = self.selection.clone().filter(|_| settings.selection_only);
                let work = move || {
                    let preview = massif_core::populate::preview(&map, &reg, &rules, sea, &settings, area.as_ref(), PREVIEW_TILES);
                    let sites = massif_core::populate::village_sites(&map, &reg, &rules, sea, &settings, area.as_ref());
                    let _ = tx.send((preview, sites));
                    ctx.request_repaint();
                };
                if cfg!(test) {
                    work();
                } else {
                    std::thread::Builder::new().name("massif populate preview".into()).spawn(work).expect("a thread for the preview");
                }
            } else {
                ctx.request_repaint_after(std::time::Duration::from_millis(120));
            }
        }
        if let Some(rx) = &self.rx
            && let Ok(found) = rx.try_recv()
        {
            self.rx = None;
            self.found = Some(found);
        }
        ui.label(RichText::new(tr!("Preview")).size(11.5).color(pal.weak).medium());
        ui.add_space(2.0);
        let Some((p, sites)) = &self.found else {
            ui.label(RichText::new(tr!("Reading the map…")).size(12.0).color(pal.weak));
            return;
        };
        let s = &self.settings;
        let pct = |v: f32| format!("{:.0} %", v * 100.0);
        well(ui, |ui| {
            if s.trees.on {
                row(ui, tr!("Trees"), |ui| {
                    ui.label(tr!("{share} of the map", share = pct(p.trees)));
                });
            }
            if s.plants.on {
                row(ui, tr!("Ground plants"), |ui| {
                    ui.label(tr!("{share} of the map", share = pct(p.plants)));
                });
            }
            if s.water.on {
                row(ui, tr!("Water plants"), |ui| {
                    ui.label(tr!("{share} of the map", share = pct(p.water)));
                });
            }
            if s.villages.on && *villages == Villages::Ready {
                row(ui, tr!("Villages"), |ui| {
                    let n = sites.len();
                    ui.label(trn!("{n} site", "{n} sites", n = n));
                });
            }
        });
        if !p.layers.is_empty() && (s.trees.on || s.plants.on || s.water.on) {
            ui.add_space(6.0);
            ui.label(RichText::new(tr!("Layers it paints")).size(11.5).color(pal.weak).medium());
            let names: Vec<String> = p.layers.iter().take(10).map(|l| crate::i18n::tr_name(l).to_owned()).collect();
            ui.add(egui::Label::new(RichText::new(names.join(", ")).size(12.0)).wrap());
        }
        if self.rx.is_some() {
            ui.add_space(4.0);
            ui.label(RichText::new(tr!("Updating…")).size(11.0).color(pal.weak));
        }
    }
}

/// A family's row: whether it is laid, and how much.
fn family(ui: &mut Ui, name: &str, f: &mut Family, about: Option<&str>) {
    row(ui, name, |ui| {
        let r = switch(ui, &mut f.on);
        if let Some(about) = about {
            r.on_hover_text(about);
        }
        ui.add_enabled(f.on, Field::new(&mut f.density, 0.0..=MAX_DENSITY).custom_formatter(|v, _| format!("{:.0}%", v * 100.0)).custom_parser(crate::widgets::parse_percent));
    });
}

// --------------------------------------------------------------- the work --

/// What Populate laid on a copy of the map, to put in the map as one step.
pub struct Populated {
    /// The tiles changed, encoded.
    pub tiles: Vec<(massif_core::TilePos, massif_core::level::Blob)>,
    /// The structures of the dimension, the villages added with them.
    pub structures: Option<Vec<Arc<massif_core::structures::Structure>>>,
    pub registry: Option<Registry>,
    pub meta: Option<massif_core::world::WorldMeta>,
    /// What it did, for the message.
    pub laid: massif_core::populate::Laid,
    pub villages: usize,
}

/// Populate dimension `dim` of `world` (a copy of the map) as `settings`
/// asks: villages first, with the game's themes `themes` built from `lib`,
/// then the layers around them, then the ores. `None` when cancelled.
#[allow(clippy::too_many_arguments)]
pub fn populate(world: &mut massif_core::world::World, dim: usize, settings: &Settings, rules: &AutoRules, lib: Option<&massif_structures::Library>, themes: &[massif_structures::village::Theme], catalogue: Option<&massif_assets::Catalogue>, steps: &massif_core::auto::Steps) -> Option<Populated> {
    use std::sync::atomic::Ordering;
    let sea = world.meta.sea_level;
    let area = world.dims[dim].selection.clone().filter(|_| settings.selection_only);
    let reg = world.registry.clone();
    let mut history = massif_core::history::History::new(1);
    history.begin(tr!("Populate"), dim);
    // Villages: where the game would put them, built as the village brush
    // builds them.
    let mut villages = 0;
    let mut village_tiles: Vec<massif_core::TilePos> = Vec::new();
    let sites = massif_core::populate::village_sites(&world.dims[dim], &reg, rules, sea, settings, area.as_ref());
    for site in &sites {
        if steps.cancel.load(Ordering::Relaxed) {
            return None;
        }
        let Some(theme) = themes.iter().find(|t| t.vanilla.is_some() && t.name == site.theme) else { continue };
        let half = site.side / 2;
        let rect = massif_core::BlockRect::new(site.centre.0 - half, site.centre.1 - half, site.centre.0 + half, site.centre.1 + half);
        let brush = crate::structure_tool::VillageSettings { theme: (theme.pack.clone(), theme.name.clone()), seed: site.seed, ..Default::default() };
        let recipe = brush.recipe(rect);
        let massif_structures::placed::Recipe::Village { params, seed, .. } = recipe.clone() else { continue };
        let sel = area.clone();
        let inside = move |x: i32, z: i32| sel.as_ref().is_none_or(|s| massif_core::selection::lets(s.get(x, z), x, z));
        let built = {
            let map = massif_structures::ground::MapGround::new(world, dim);
            let id = massif_core::structures::next_id(&world.dims[dim].structures);
            let req = massif_structures::village::Request { theme, rect, inside: &inside, seed, params, id };
            massif_structures::village::build(lib, &map, &req)
        };
        let Ok(mut built) = built else { continue };
        crate::structure_tool::colors_of(&mut built.structure, catalogue);
        built.structure.id = massif_core::structures::next_id(&world.dims[dim].structures);
        built.structure.recipe = Some(recipe.to_json());
        crate::structure_tool::apply_placed(&mut history.edit(world, 0), &mut built, None);
        let c = crate::structure_tool::footprint(&built.structure);
        let t = massif_core::TILE_SIZE;
        for z in (c.z0 - 8).div_euclid(t)..=(c.z1 + 8).div_euclid(t) {
            for x in (c.x0 - 8).div_euclid(t)..=(c.x1 + 8).div_euclid(t) {
                village_tiles.push(massif_core::TilePos::new(x, z));
            }
        }
        villages += 1;
    }
    let laid = massif_core::populate::lay(&mut history.edit(world, 0), &reg, rules, sea, settings, area.as_ref(), steps);
    if laid.cancelled {
        return None;
    }
    let min_y = world.dims[dim].min_y;
    let meta = massif_core::populate::ores(&world.meta.ores, settings, min_y).map(|ores| massif_core::world::WorldMeta { ores, ..world.meta.clone() });
    drop(history);
    let mut changed = laid.tiles.clone();
    changed.extend(village_tiles);
    changed.sort_unstable_by_key(|p| (p.z, p.x));
    changed.dedup();
    let level = &mut world.dims[dim].levels[0];
    changed.retain(|&p| level.blob(p).is_some() || level.view(p).is_some());
    level.encode_blobs(&changed);
    let tiles = changed.iter().filter_map(|&pos| level.blob(pos).map(|b| (pos, b))).collect();
    let structures = (villages > 0).then(|| world.dims[dim].structures.clone());
    Some(Populated { tiles, structures, registry: laid.registry.clone(), meta, laid, villages })
}
