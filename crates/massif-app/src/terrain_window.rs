//! A terrain's settings, as WorldPainter's Custom Material dialog: its
//! name, its colour on the map, how its blocks mix at the surface (noise,
//! blobs or layers, with their settings), its blocks with their counts,
//! and a preview of the mix from above and from the side. Opened from a
//! terrain's menu in the Terrain panel ▸ Settings…; any terrain can be
//! edited, those a WorldPainter world brought too.

use crate::blocks::BlockLibrary;
use crate::theme::{self, Icon, Palette, RichTextExt as _};
use crate::widgets::{self, Field};
use egui::{Align, Color32, Layout, RichText, Sense, Ui, vec2};
use massif_core::registry::{Mix, Registry, Stratum, TerrainId};

/// How the blocks of the surface are laid out, as the dialog offers it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Mode {
    /// Each block on its own, by its count.
    Noise,
    Blobs,
    Layers,
    /// Kept as they are, the dialog offering no settings for them.
    Patches(f32),
    Beds,
}

/// The dialog's state: the terrain as it is being edited, applied when
/// Apply is clicked.
pub struct TerrainWindow {
    pub terrain: u16,
    pub name: String,
    pub color: [u8; 3],
    pub mode: Mode,
    /// Blobs: their size in blocks, how much it varies (0 to 1) and how
    /// frayed their edges are (0 to 1).
    pub size: f32,
    pub variation: f32,
    pub roughness: f32,
    /// Layers: repeating, and their angles eastwards and southwards, in
    /// degrees.
    pub repeat: bool,
    pub angles: [f32; 2],
    /// The surface's blocks and their counts (Layers: their thickness).
    pub blocks: Vec<(String, u16)>,
    pub depth: (u16, u16),
    search: String,
    typed: String,
    problem: Option<String>,
    preview: Option<(u64, egui::TextureHandle)>,
}

/// What the dialog asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Open,
    Cancel,
    Apply,
}

impl TerrainWindow {
    pub fn new(reg: &Registry, terrain: u16) -> Self {
        let def = reg.terrain(TerrainId(terrain));
        let surface = def.strata.first();
        let mix = surface.map_or(Mix::Grain, |s| s.mix);
        let (mut size, mut variation, mut roughness, mut repeat, mut angles) = (8.0, 0.0, 0.0, false, [0.0; 2]);
        let mode = match mix {
            Mix::Grain => Mode::Noise,
            Mix::Blobs { size: s, variation: v, roughness: r } => {
                (size, variation, roughness) = (s, v, r);
                Mode::Blobs
            }
            Mix::Heights { repeat: r, slope } => {
                repeat = r;
                angles = slope.map(|s| s.atan().to_degrees());
                Mode::Layers
            }
            Mix::Patches { size } => Mode::Patches(size),
            Mix::Beds => Mode::Beds,
        };
        Self {
            terrain,
            name: def.name.clone(),
            color: def.color,
            mode,
            size,
            variation,
            roughness,
            repeat,
            angles,
            blocks: surface.map(|s| s.blocks.iter().map(|&(b, w)| (reg.block(b).state.clone(), w)).collect()).unwrap_or_default(),
            depth: surface.map_or((3, 4), |s| s.depth),
            search: String::new(),
            typed: String::new(),
            problem: None,
            preview: None,
        }
    }

    /// The mix of the surface as set.
    pub fn mix(&self) -> Mix {
        match self.mode {
            Mode::Noise => Mix::Grain,
            Mode::Blobs => Mix::Blobs { size: self.size.max(1.0), variation: self.variation.clamp(0.0, 1.0), roughness: self.roughness.clamp(0.0, 1.0) },
            Mode::Layers => Mix::Heights { repeat: self.repeat, slope: if self.repeat { self.angles.map(|a| a.clamp(-80.0, 80.0).to_radians().tan()) } else { [0.0; 2] } },
            Mode::Patches(size) => Mix::Patches { size },
            Mode::Beds => Mix::Beds,
        }
    }

    /// The terrain set in `reg`: its name, colour and surface. False if
    /// nothing changed (or it has no block).
    pub fn apply(&self, reg: &mut Registry, colour_of: &dyn Fn(&str) -> [u8; 3]) -> bool {
        if self.blocks.is_empty() || self.terrain as usize >= reg.terrains.len() {
            return false;
        }
        let before = reg.clone();
        let blocks: Vec<_> = self.blocks.iter().map(|(state, w)| (reg.intern_block(state, colour_of(state)), (*w).max(1))).collect();
        let stratum = Stratum { blocks, depth: (self.depth.0.max(1), self.depth.1.max(self.depth.0).max(1)), mix: self.mix() };
        let name = self.name.trim();
        let def = &mut reg.terrains[self.terrain as usize];
        if !name.is_empty() {
            def.name = name.to_owned();
        }
        match def.strata.first_mut() {
            Some(s) => *s = stratum,
            None => def.strata.push(stratum),
        }
        if self.color != def.color {
            reg.set_terrain_color(self.terrain, Some(self.color));
        }
        *reg != before
    }

    /// The dialog's content; what it asks for.
    pub fn ui(&mut self, ui: &mut Ui, reg: &Registry, blocks: &mut BlockLibrary) -> Outcome {
        let pal = Palette::of(ui);
        let mut outcome = Outcome::Open;
        ui.set_width(560.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new(theme::glyph(Icon::SlidersHorizontal).to_string()).size(17.0).color(pal.accent));
            ui.label(RichText::new(tr!("Terrain settings")).bold().size(15.0));
        });
        ui.add_space(6.0);
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.set_width(360.0);
                widgets::well(ui, |ui| {
                    widgets::row(ui, tr!("Name"), |ui| {
                        ui.add(egui::TextEdit::singleline(&mut self.name).desired_width(200.0));
                    });
                    widgets::row(ui, tr!("Map colour"), |ui| {
                        ui.color_edit_button_srgb(&mut self.color);
                    });
                    widgets::row(ui, tr!("Mode"), |ui| {
                        let mut labels = vec![tr!("Noise"), tr!("Blobs"), tr!("Layers")];
                        let mut on = vec![self.mode == Mode::Noise, self.mode == Mode::Blobs, self.mode == Mode::Layers];
                        match self.mode {
                            Mode::Patches(_) => {
                                labels.push(tr!("Patches"));
                                on.push(true);
                            }
                            Mode::Beds => {
                                labels.push(tr!("Beds"));
                                on.push(true);
                            }
                            _ => {}
                        }
                        match widgets::button_group(ui, "terrain mode", &labels, &on) {
                            Some(0) => self.mode = Mode::Noise,
                            Some(1) => self.mode = Mode::Blobs,
                            Some(2) => self.mode = Mode::Layers,
                            _ => {}
                        }
                    });
                    match self.mode {
                        Mode::Blobs => {
                            widgets::row(ui, tr!("Blob size"), |ui| {
                                ui.add(Field::new(&mut self.size, 1.0..=256.0).suffix(tr!(" blocks")).max_decimals(1).width(120.0));
                            });
                            let mut variation = (self.variation * 100.0).round() as u8;
                            widgets::row(ui, tr!("Variation"), |ui| {
                                if ui.add(Field::new(&mut variation, 0..=100).suffix("%").width(120.0)).on_hover_text(tr!("Blobs larger here and smaller there")).changed() {
                                    self.variation = variation as f32 / 100.0;
                                }
                            });
                            let mut roughness = (self.roughness * 100.0).round() as u8;
                            widgets::row(ui, tr!("Roughness"), |ui| {
                                if ui.add(Field::new(&mut roughness, 0..=100).suffix("%").width(120.0)).on_hover_text(tr!("Frayed edges rather than round ones")).changed() {
                                    self.roughness = roughness as f32 / 100.0;
                                }
                            });
                        }
                        Mode::Layers => {
                            widgets::row(ui, tr!("Repeat"), |ui| {
                                widgets::switch(ui, &mut self.repeat);
                            });
                            if self.repeat {
                                widgets::row(ui, tr!("X angle"), |ui| {
                                    ui.add(Field::new(&mut self.angles[0], -80.0..=80.0).suffix("°").max_decimals(0).width(120.0));
                                });
                                widgets::row(ui, tr!("Z angle"), |ui| {
                                    ui.add(Field::new(&mut self.angles[1], -80.0..=80.0).suffix("°").max_decimals(0).width(120.0));
                                });
                            }
                        }
                        _ => {}
                    }
                    // Laid out from the right: the deepest last.
                    widgets::row(ui, tr!("Depth"), |ui| {
                        ui.add(Field::new(&mut self.depth.1, 1..=64).suffix(tr!(" blocks")).width(110.0));
                        ui.label(tr!("to"));
                        ui.add(Field::new(&mut self.depth.0, 1..=64).width(80.0));
                    });
                });
            });
            ui.add_space(12.0);
            ui.vertical(|ui| {
                ui.label(RichText::new(tr!("Preview")).size(11.5).color(pal.weak));
                self.preview(ui, reg, blocks);
            });
        });
        ui.add_space(8.0);
        // The blocks with their counts.
        let count_label = if self.mode == Mode::Layers { tr!("Thickness") } else { tr!("Count") };
        let total: u32 = self.blocks.iter().map(|b| b.1 as u32).sum::<u32>().max(1);
        let mut remove = None;
        widgets::well(ui, |ui| {
            if self.blocks.is_empty() {
                ui.label(RichText::new(tr!("No block yet: pick one below")).size(12.0).color(pal.weak));
            }
            for (i, (state, count)) in self.blocks.iter_mut().enumerate() {
                ui.horizontal(|ui| {
                    icon(ui, blocks, state);
                    ui.add(egui::Label::new(RichText::new(name(blocks, state)).size(12.5)).truncate()).on_hover_text(state.as_str());
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let x = ui.small_button(theme::glyph(Icon::X).to_string()).on_hover_text(tr!("Remove the block"));
                        x.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, tr!("Remove {block}", block = state.as_str())));
                        if x.clicked() {
                            remove = Some(i);
                        }
                        if self.mode != Mode::Layers {
                            ui.label(RichText::new(format!("{}%", *count as u32 * 100 / total)).size(12.0).color(pal.weak));
                        }
                        ui.add(Field::new(count, 1..=1000).text(count_label).width(120.0));
                    });
                });
            }
        });
        if let Some(i) = remove {
            self.blocks.remove(i);
        }
        if let Some(state) = self.pick(ui, blocks) {
            match self.blocks.iter_mut().find(|b| b.0 == state) {
                Some(b) => b.1 = b.1.saturating_add(1),
                None => self.blocks.push((state, 1)),
            }
        }
        ui.add_space(10.0);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if ui.add_enabled(!self.blocks.is_empty(), theme::primary_button(ui, tr!("Apply"))).clicked() {
                outcome = Outcome::Apply;
            }
            if widgets::button(ui, tr!("Cancel")).clicked() {
                outcome = Outcome::Cancel;
            }
        });
        outcome
    }

    /// The mix seen from above (left) and from the side (right), a pixel a
    /// block, drawn again when it changes.
    fn preview(&mut self, ui: &mut Ui, reg: &Registry, blocks: &BlockLibrary) {
        const N: usize = 64;
        let colours: Vec<Color32> = self.blocks.iter().map(|(state, _)| theme::rgb(colour(reg, blocks, state))).collect();
        let mix = self.mix();
        let key = {
            use std::hash::{Hash, Hasher};
            let mut h = std::collections::hash_map::DefaultHasher::new();
            self.blocks.hash(&mut h);
            format!("{mix:?}").hash(&mut h);
            colours.iter().for_each(|c| c.to_array().hash(&mut h));
            h.finish()
        };
        if self.preview.as_ref().is_none_or(|p| p.0 != key) {
            let stratum = Stratum { blocks: self.blocks.iter().enumerate().map(|(k, b)| (massif_core::BlockId(k as u16), b.1.max(1))).collect(), depth: (1, 1), mix };
            let mut image = egui::ColorImage::new([2 * N + 4, N], vec![Color32::TRANSPARENT; (2 * N + 4) * N]);
            if !colours.is_empty() {
                for row in 0..N {
                    for col in 0..N {
                        // From above at y 64, and from the side along z 0
                        // (y from 96 down).
                        let top = massif_core::compose::stratum_block(&stratum, col as i32, 64, row as i32, 0);
                        let side = massif_core::compose::stratum_block(&stratum, col as i32, 96 - row as i32, 0, 0);
                        image.pixels[row * (2 * N + 4) + col] = colours[top.0 as usize];
                        image.pixels[row * (2 * N + 4) + N + 4 + col] = colours[side.0 as usize];
                    }
                }
            }
            let texture = ui.ctx().load_texture("terrain preview", image, egui::TextureOptions::NEAREST);
            self.preview = Some((key, texture));
        }
        if let Some((_, texture)) = &self.preview {
            let (rect, _) = ui.allocate_exact_size(vec2(2.0 * N as f32 * 1.4 + 6.0, N as f32 * 1.4), Sense::hover());
            ui.painter().image(texture.id(), rect, egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), Color32::WHITE);
            ui.painter().rect_stroke(rect, theme::TILE_RADIUS, egui::Stroke::new(1.0, Palette::of(ui).border), egui::StrokeKind::Outside);
        }
        ui.horizontal(|ui| {
            let weak = Palette::of(ui).weak;
            ui.label(RichText::new(tr!("From above")).size(11.0).color(weak));
            ui.add_space(46.0);
            ui.label(RichText::new(tr!("From the side")).size(11.0).color(weak));
        });
    }

    /// A block typed by its id, or found in the game's and the mods'.
    fn pick(&mut self, ui: &mut Ui, blocks: &mut BlockLibrary) -> Option<String> {
        let pal = Palette::of(ui);
        let mut picked = None;
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            let typed = ui.add(egui::TextEdit::singleline(&mut self.typed).hint_text(tr!("A block id: mod:block[property=value]")).desired_width(300.0));
            let enter = typed.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            if widgets::button(ui, theme::with_icon(Icon::Plus, tr!("Add"))).clicked() || enter {
                match massif_assets::parse_state(&self.typed) {
                    Ok(state) => {
                        picked = Some(state);
                        self.typed.clear();
                        self.problem = None;
                    }
                    Err(_) => self.problem = Some(tr!("“{text}” is not a block id", text = self.typed.trim())),
                }
            }
        });
        if let Some(p) = &self.problem {
            ui.label(RichText::new(p).size(11.5).color(pal.danger));
        }
        let Some(cat) = blocks.catalogue.clone() else { return picked };
        widgets::search(ui, &mut self.search, &tr!("Search {n} blocks", n = cat.blocks.len()), 300.0);
        let needle = self.search.to_lowercase();
        if needle.is_empty() {
            return picked;
        }
        let found: Vec<u32> = blocks.sections(&needle).iter().flat_map(|s| s.blocks.iter().copied()).take(48).collect();
        const CELL: f32 = 34.0;
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
            let ctx = ui.ctx().clone();
            for i in found {
                let block = &cat.blocks[i as usize];
                let (rect, response) = ui.allocate_exact_size(vec2(CELL, CELL), Sense::click());
                if response.hovered() {
                    ui.painter().rect_filled(rect, theme::TILE_RADIUS, pal.header);
                }
                if let Some(texture) = blocks.icon(&ctx, block) {
                    ui.painter().image(texture, rect.shrink(4.0), egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), Color32::WHITE);
                }
                response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &block.name));
                if response.on_hover_text(format!("{}\n{}", block.name, block.id)).clicked() {
                    picked = Some(block.id.clone());
                }
            }
        });
        picked
    }
}

/// A block's colour: the map's, the game's, else a guess from its name.
pub fn colour(reg: &Registry, blocks: &BlockLibrary, state: &str) -> [u8; 3] {
    if let Some(b) = reg.blocks.iter().find(|b| b.state == state) {
        return b.color;
    }
    let id = state.split('[').next().unwrap_or(state);
    blocks.catalogue.as_ref().and_then(|c| c.block(id)).map_or_else(|| massif_core::objects::guess_color(id), |b| b.color)
}

fn name(blocks: &BlockLibrary, state: &str) -> String {
    let id = state.split('[').next().unwrap_or(state);
    blocks.catalogue.as_ref().and_then(|c| c.block(id)).map_or_else(|| state.to_owned(), |b| b.name.clone())
}

fn icon(ui: &mut Ui, blocks: &mut BlockLibrary, state: &str) {
    let (rect, _) = ui.allocate_exact_size(vec2(20.0, 20.0), Sense::hover());
    let id = state.split('[').next().unwrap_or(state);
    let ctx = ui.ctx().clone();
    let block = blocks.catalogue.clone().and_then(|c| c.block(id).cloned());
    if let Some(block) = block
        && let Some(texture) = blocks.icon(&ctx, &block)
    {
        ui.painter().image(texture, rect, egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), Color32::WHITE);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_kittest::kittest::Queryable;
    use massif_core::registry::TerrainDef;

    /// A WorldPainter terrain of blobs, as the import brings it.
    fn imported() -> (Registry, u16) {
        let mut reg = Registry::vanilla();
        let blocks = [("conquest:loamy_dirt", [110, 80, 60], 600), ("conquest:mossy_soil", [80, 110, 60], 300), ("minecraft:gravel", [136, 126, 118], 100)].map(|(s, c, w)| (reg.intern_block(s, c), w)).to_vec();
        reg.terrains.push(TerrainDef { name: "Mixed Upland".into(), group: "Imported".into(), color: [100, 96, 70], strata: vec![Stratum { blocks, depth: (3, 4), mix: Mix::Blobs { size: 8.2, variation: 0.3, roughness: 0.0 } }], submerged_top: None, biome_hint: None });
        let t = reg.terrains.len() as u16 - 1;
        (reg, t)
    }

    /// Jack's imported terrains can be edited: the window opens on its
    /// blobs, a block is added by its id, the mode changed to Layers with
    /// its angles, and Apply sets the terrain. Rendered with
    /// MASSIF_SNAPSHOT_DIR (blobs and layers, dark and light).
    #[test]
    fn an_imported_terrain_is_edited() {
        let (reg, t) = imported();
        let window = TerrainWindow::new(&reg, t);
        assert_eq!((window.mode, window.size, window.blocks.len()), (Mode::Blobs, 8.2, 3));
        type S = (TerrainWindow, Registry, BlockLibrary, Outcome);
        let mut h = egui_kittest::Harness::builder().with_size(vec2(620.0, 900.0)).with_accessibility_check(false).build_ui_state(
            |ui, s: &mut S| {
                crate::theme::install(ui.ctx());
                let o = s.0.ui(ui, &s.1, &mut s.2);
                if o != Outcome::Open {
                    s.3 = o;
                }
            },
            (window, reg, BlockLibrary::default(), Outcome::Open),
        );
        h.run_steps(2);
        h.get_by_label("Blob size").rect();
        h.get_by_label("Remove minecraft:gravel").click();
        h.run_steps(2);
        assert_eq!(h.state().0.blocks.len(), 2);
        h.state_mut().0.typed = "conquest:peat".into();
        h.get_by_label_contains("Add").click();
        h.run_steps(2);
        assert_eq!(h.state().0.blocks.last().map(|b| b.0.as_str()), Some("conquest:peat"), "{:?} {:?}", h.state().0.problem, h.state().0.typed);
        h.get_by_label("Layers").click();
        h.run_steps(2);
        h.state_mut().0.repeat = true;
        h.state_mut().0.angles = [45.0, 0.0];
        h.run_steps(2);
        h.get_by_label("X angle").rect();
        h.get_by_label("Apply").click();
        h.run_steps(2);
        assert_eq!(h.state().3, Outcome::Apply);
        let (window, mut reg) = (&h.state().0, h.state().1.clone());
        assert!(window.apply(&mut reg, &|_| [90, 60, 40]));
        let def = reg.terrain(TerrainId(t));
        let names: Vec<&str> = def.strata[0].blocks.iter().map(|b| reg.block(b.0).name()).collect();
        assert_eq!(names, ["conquest:loamy_dirt", "conquest:mossy_soil", "conquest:peat"]);
        match def.strata[0].mix {
            Mix::Heights { repeat: true, slope } => assert!((slope[0] - 1.0).abs() < 1e-4 && slope[1].abs() < 1e-6, "{slope:?}"),
            m => panic!("{m:?}"),
        }
        if let Some(dir) = std::env::var_os("MASSIF_SNAPSHOT_DIR").map(std::path::PathBuf::from) {
            for (mode, dark) in [(Mode::Blobs, true), (Mode::Blobs, false), (Mode::Layers, true)] {
                let (reg, t) = imported();
                let mut window = TerrainWindow::new(&reg, t);
                window.mode = mode;
                (window.repeat, window.angles) = (true, [30.0, 0.0]);
                let mut h = egui_kittest::Harness::builder().with_size(vec2(620.0, 640.0)).with_pixels_per_point(2.0).with_accessibility_check(false).wgpu().build_ui_state(
                    move |ui, s: &mut S| {
                        ui.ctx().set_theme(if dark { egui::Theme::Dark } else { egui::Theme::Light });
                        crate::theme::install(ui.ctx());
                        let pal = Palette::of(ui);
                        egui::Frame::new().fill(pal.panel).inner_margin(22).show(ui, |ui| {
                            let _ = s.0.ui(ui, &s.1, &mut s.2);
                        });
                    },
                    (window, reg, BlockLibrary::default(), Outcome::Open),
                );
                h.run_steps(3);
                h.render().unwrap().save(dir.join(format!("terrain-window-{mode:?}-{}.png", if dark { "dark" } else { "light" }).to_lowercase())).unwrap();
            }
        }
    }

    /// The settings of Jack's own blob terrains, from his map's registry
    /// (`MASSIF_JACK_REGISTRY`, written by massif-anvil's jack_import test)
    /// rendered into MASSIF_SNAPSHOT_DIR.
    #[test]
    fn jacks_terrains_render() {
        let (Some(path), Some(dir)) = (std::env::var_os("MASSIF_JACK_REGISTRY"), std::env::var_os("MASSIF_SNAPSHOT_DIR").map(std::path::PathBuf::from)) else { return };
        let reg: Registry = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
        type S = (TerrainWindow, Registry, BlockLibrary);
        for (t, def) in reg.terrains.iter().enumerate().filter(|(_, d)| matches!(d.strata.first().map(|s| s.mix), Some(Mix::Blobs { .. }))).take(3) {
            let window = TerrainWindow::new(&reg, t as u16);
            assert_eq!(window.mode, Mode::Blobs, "{}", def.name);
            let mut h = egui_kittest::Harness::builder().with_size(vec2(620.0, 700.0)).with_pixels_per_point(2.0).with_accessibility_check(false).wgpu().build_ui_state(
                |ui, s: &mut S| {
                    ui.ctx().set_theme(egui::Theme::Dark);
                    crate::theme::install(ui.ctx());
                    let pal = Palette::of(ui);
                    egui::Frame::new().fill(pal.panel).inner_margin(22).show(ui, |ui| {
                        let _ = s.0.ui(ui, &s.1, &mut s.2);
                    });
                },
                (window, reg.clone(), BlockLibrary::default()),
            );
            h.run_steps(3);
            h.render().unwrap().save(dir.join(format!("jack-terrain-{}.png", def.name.replace([' ', '/'], "-")))).unwrap();
        }
    }

    /// Blobs as WorldPainter lays them: each block about its weight's share
    /// of a large area, in blobs (a block's neighbours mostly the same
    /// block), not grains.
    #[test]
    fn blobs_keep_their_shares_and_clump() {
        let blocks = vec![(massif_core::BlockId(0), 600), (massif_core::BlockId(1), 300), (massif_core::BlockId(2), 100)];
        let s = Stratum { blocks, depth: (1, 1), mix: Mix::Blobs { size: 8.0, variation: 0.0, roughness: 0.0 } };
        let at = |x: i32, z: i32| massif_core::compose::stratum_block(&s, x, 64, z, 7).0;
        let (mut counts, mut same) = ([0usize; 3], 0usize);
        const N: i32 = 500;
        for z in 0..N {
            for x in 0..N {
                let b = at(x * 3, z * 3);
                counts[b as usize] += 1;
                same += usize::from(at(x * 3 + 1, z * 3) == b);
            }
        }
        let share = counts.map(|c| c as f64 / (N * N) as f64);
        assert!((share[0] - 0.6).abs() < 0.06 && (share[1] - 0.3).abs() < 0.06 && (share[2] - 0.1).abs() < 0.04, "{share:?}");
        assert!(same as f64 / (N * N) as f64 > 0.8, "clumped: {}", same as f64 / (N * N) as f64);
    }
}
