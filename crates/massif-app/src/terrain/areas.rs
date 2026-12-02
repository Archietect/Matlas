//! Graph areas in the Terrain Generator: the part of the map the graph is
//! applied to (see `massif_core::areas`), chosen, made and set in the
//! viewer's Map menu; their outlines and handles on the World map are
//! `crate::graph_areas`'s.

use super::panel::TerrainPanel;
use crate::doc::Document;
use crate::theme::Palette;
use crate::widgets;
use massif_core::BlockRect;
use massif_core::areas::{AreaKind, AreaShape, Falloff, GraphArea, next_id};
use std::sync::Arc;

/// What the panel did to the areas, for the document to take (the panel
/// holds no document while it draws).
#[derive(Debug, Clone, PartialEq)]
pub enum Op {
    /// Work on area `id`, or (`None`) the whole map.
    Select(Option<u32>),
    /// A new area of the selection's shape (a rectangle, an ellipse or a
    /// mask), or a square in the middle of the map without one.
    New(AreaKind),
    Delete(u32),
    Rename(u32, String),
    Border(u32, u32),
    Falloff(u32, Falloff),
    /// Its border eroded, or a smooth blend.
    Erode(u32, bool),
    /// Its own graph (a copy of the one shown), or the map's.
    OwnGraph(u32, bool),
    /// Forget the ground it kept: its next Apply blends into the map as it
    /// is now.
    Rebase(u32),
}

/// Does `op` to `doc`, each change one step to undo. What to say, if
/// anything.
pub fn run(doc: &mut Document, op: Op, shown: &massif_terrain::model::Graph) -> Option<String> {
    let mut areas = doc.dimension().areas.clone();
    let find = |areas: &[Arc<GraphArea>], id: u32| areas.iter().position(|a| a.id == id);
    let change = |doc: &mut Document, areas: Vec<Arc<GraphArea>>, label: &str| {
        let dim = doc.dim;
        if doc.history.set_areas(&mut doc.world, dim, label, areas) {
            doc.mark_changed();
        }
    };
    match op {
        Op::Select(id) => {
            doc.active_area = id;
            None
        }
        Op::New(kind) => {
            let id = next_id(&areas);
            let shape = match doc.dimension().selection.as_deref() {
                Some(sel) => match sel.column_bounds() {
                    Some(r) if is_rect(sel, r) => AreaShape::Rect(r),
                    Some(_) => AreaShape::Mask(Arc::new(sel.clone())),
                    None => AreaShape::Rect(middle(doc)),
                },
                None => AreaShape::Rect(middle(doc)),
            };
            let name = match kind {
                AreaKind::Graph => t!("Area {n}", n = id),
                AreaKind::Protected => t!("Protected {n}", n = id),
            };
            let area = GraphArea { kind, ..GraphArea::new(id, name, shape) };
            areas.push(Arc::new(area));
            change(doc, areas, t!("Add a graph area"));
            if kind == AreaKind::Graph {
                doc.active_area = Some(id);
            }
            None
        }
        Op::Delete(id) => {
            let k = find(&areas, id)?;
            areas.remove(k);
            change(doc, areas, t!("Delete a graph area"));
            if doc.world.meta.area_graphs.remove(&id).is_some() {
                doc.mark_changed();
            }
            if doc.active_area == Some(id) {
                doc.active_area = None;
            }
            None
        }
        Op::Rename(id, name) => {
            let k = find(&areas, id)?;
            let name = name.trim().to_owned();
            if name.is_empty() || name == areas[k].name {
                return None;
            }
            areas[k] = Arc::new(GraphArea { name, ..(*areas[k]).clone() });
            change(doc, areas, t!("Rename a graph area"));
            None
        }
        Op::Border(id, border) => {
            let k = find(&areas, id)?;
            areas[k] = Arc::new(GraphArea { border, ..(*areas[k]).clone() });
            change(doc, areas, t!("Set a graph area's border"));
            None
        }
        Op::Falloff(id, falloff) => {
            let k = find(&areas, id)?;
            areas[k] = Arc::new(GraphArea { falloff, ..(*areas[k]).clone() });
            change(doc, areas, t!("Set a graph area's falloff"));
            None
        }
        Op::Erode(id, erode) => {
            let k = find(&areas, id)?;
            areas[k] = Arc::new(GraphArea { erode, ..(*areas[k]).clone() });
            change(doc, areas, t!("Set a graph area's border"));
            None
        }
        Op::OwnGraph(id, own) => {
            if own {
                doc.world.meta.area_graphs.insert(id, serde_json::to_value(shown).ok()?);
            } else {
                doc.world.meta.area_graphs.remove(&id);
            }
            doc.mark_changed();
            None
        }
        Op::Rebase(id) => {
            let k = find(&areas, id)?;
            areas[k] = Arc::new(GraphArea { base: Arc::default(), ..(*areas[k]).clone() });
            change(doc, areas, t!("Take the map under a graph area as it is"));
            Some(t!("The area's next Apply blends into the map as it is now").to_owned())
        }
    }
}

/// Whether the selection is the whole rectangle `r`.
fn is_rect(sel: &massif_core::selection::Selection, r: BlockRect) -> bool {
    (sel.area() - r.width() as f64 * r.depth() as f64).abs() < 0.5
}

/// A square of 512 blocks in the middle of the map.
fn middle(doc: &Document) -> BlockRect {
    let m = massif_terrain::world::map_rect(doc.dimension());
    let (cx, cz) = ((m.x0 + m.x1) / 2, (m.z0 + m.z1) / 2);
    BlockRect::new(cx - 256, cz - 256, cx + 256, cz + 256)
}

/// The areas' part of the viewer's Map menu: which part of the map the
/// graph works on, and that area's settings.
pub fn section(p: &mut TerrainPanel, ui: &mut egui::Ui) {
    let pal = Palette::of(ui);
    let graphs: Vec<Arc<GraphArea>> = p.areas.iter().filter(|a| a.kind == AreaKind::Graph).cloned().collect();
    let protected = p.areas.iter().filter(|a| a.kind == AreaKind::Protected).count();
    widgets::well(ui, |ui| {
        widgets::row(ui, t!("Where"), |ui| {
            let current = p.graph_area.and_then(|id| graphs.iter().find(|a| a.id == id)).map_or_else(|| t!("Whole map").to_owned(), |a| a.name.clone());
            egui::ComboBox::from_id_salt("graph area").selected_text(current).width(170.0).show_ui(ui, |ui| {
                if ui.selectable_label(p.graph_area.is_none(), t!("Whole map")).clicked() {
                    p.area_ops.push(Op::Select(None));
                }
                for a in &graphs {
                    if ui.selectable_label(p.graph_area == Some(a.id), &a.name).clicked() {
                        p.area_ops.push(Op::Select(Some(a.id)));
                    }
                }
            });
        });
        let what = if p.graph_area.is_some() {
            t!("The graph works on this area: its square is the graph's, Live and the viewer show it, Apply writes inside its outline only and blends into the map across its border.")
        } else if protected > 0 {
            t!("The graph covers the whole map; Apply leaves the protected areas as they are.")
        } else {
            t!("The graph covers the whole map.")
        };
        ui.add(egui::Label::new(egui::RichText::new(what).size(11.0).color(pal.weak)).wrap());
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            let from = if p.has_selection.is_some() { t!("New area from the selection") } else { t!("New area") };
            if widgets::button(ui, from).on_hover_text(t!("An area of the selection's shape, or a square in the middle of the map; move and resize it with its handles on the map")).clicked() {
                p.area_ops.push(Op::New(AreaKind::Graph));
            }
            if widgets::button(ui, t!("Protect")).on_hover_text(t!("An area every Apply leaves as it is: the selection's shape, or a square in the middle of the map")).clicked() {
                p.area_ops.push(Op::New(AreaKind::Protected));
            }
        });
        ui.add_space(4.0);
    });
    let Some(area) = p.graph_area.and_then(|id| graphs.iter().find(|a| a.id == id)).cloned() else {
        protected_list(p, ui);
        return;
    };
    ui.add_space(8.0);
    widgets::well(ui, |ui| {
        widgets::row(ui, t!("Name"), |ui| {
            let mut name = area.name.clone();
            let r = ui.add(egui::TextEdit::singleline(&mut name).desired_width(170.0));
            if r.changed() {
                p.area_ops.push(Op::Rename(area.id, name));
            }
        });
        widgets::row(ui, t!("Border"), |ui| {
            let mut border = p.border_draft.filter(|d| d.0 == area.id).map_or(area.border, |d| d.1);
            let r = ui.add(widgets::Field::new(&mut border, 0..=massif_core::areas::MAX_BORDER).suffix(" ").text(t!("blocks")).width(170.0));
            if r.changed() {
                p.border_draft = Some((area.id, border));
            }
            if (r.drag_stopped() || (r.changed() && !r.dragged())) && border != area.border {
                p.area_ops.push(Op::Border(area.id, border));
                p.border_draft = None;
            }
        });
        widgets::row(ui, t!("Falloff"), |ui| {
            let labels: Vec<&str> = Falloff::ALL
                .iter()
                .map(|f| match f {
                    Falloff::Smooth => t!("Smooth"),
                    Falloff::Linear => t!("Linear"),
                    Falloff::Wide => t!("Wide"),
                    Falloff::Narrow => t!("Narrow"),
                })
                .collect();
            let on: Vec<bool> = Falloff::ALL.iter().map(|f| *f == area.falloff).collect();
            if let Some(k) = widgets::button_group(ui, "area falloff", &labels, &on) {
                p.area_ops.push(Op::Falloff(area.id, Falloff::ALL[k]));
            }
        });
        widgets::row(ui, t!("Erode the border"), |ui| {
            let mut erode = area.erode;
            if widgets::switch(ui, &mut erode).on_hover_text(t!("On: across the border, the graph's relief and the map around it are carved together by running water, so that valleys and rivers go on from the area into the map. Off: the border is a smooth blend.")).changed() {
                p.area_ops.push(Op::Erode(area.id, erode));
            }
        });
        widgets::row(ui, t!("Own graph"), |ui| {
            let mut own = p.loaded_own(area.id);
            if widgets::switch(ui, &mut own).on_hover_text(t!("On: the area keeps a graph of its own, starting as a copy of the one shown. Off: it takes the map's graph.")).changed() {
                p.area_ops.push(Op::OwnGraph(area.id, own));
            }
        });
        ui.add_space(4.0);
        let kept = !area.base.is_empty();
        let said = if kept {
            t!("The area keeps the map as it was under it before its first Apply: applying again blends into that, and the Map node reads it.")
        } else {
            t!("Its first Apply keeps the map under it as it is, to blend into again.")
        };
        ui.add(egui::Label::new(egui::RichText::new(said).size(11.0).color(pal.weak)).wrap());
        ui.horizontal(|ui| {
            if ui.add_enabled(kept, egui::Button::new(t!("Take the map as it is now"))).on_hover_text(t!("After painting by hand under the area: its next Apply blends into the map as it is now")).clicked() {
                p.area_ops.push(Op::Rebase(area.id));
            }
            if widgets::button(ui, t!("Delete the area")).clicked() {
                p.area_ops.push(Op::Delete(area.id));
                ui.close();
            }
        });
        ui.add_space(4.0);
    });
}

/// The protected areas, to delete.
fn protected_list(p: &mut TerrainPanel, ui: &mut egui::Ui) {
    let list: Vec<Arc<GraphArea>> = p.areas.iter().filter(|a| a.kind == AreaKind::Protected).cloned().collect();
    if list.is_empty() {
        return;
    }
    ui.add_space(8.0);
    widgets::well(ui, |ui| {
        for a in list {
            widgets::row(ui, &a.name, |ui| {
                if widgets::button(ui, t!("Delete")).clicked() {
                    p.area_ops.push(Op::Delete(a.id));
                }
            });
        }
    });
}

impl TerrainPanel {
    /// Whether area `id` has a graph of its own, as the panel last saw.
    pub fn loaded_own(&self, id: u32) -> bool {
        self.own_graphs.contains(&id)
    }
}
