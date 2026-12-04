//! The sections (categories) of a list of assets: built-in ones, one per
//! package installed from the Workshop, one per folder of the user's. The
//! Asset Library arranges them (the order, hidden ones, the user's own
//! renamed), by dragging a section's title or from its ⋯ menu; the
//! Brushes panel and the Structure tool's list show them as arranged,
//! each section folding there. All of it is kept with the tool settings.
//!
//! A section is known by a key that does not change with its title
//! (`basic`, `stamps:Mountains`, `dir:/path/to/folder`), so that the order
//! saved holds when the language or a package's name changes.

use crate::theme::{self, Icon, Palette};
use egui::{RichText, Sense, Stroke, Ui};
use serde::{Deserialize, Serialize};

/// How the user arranged the sections of one list.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SectionPrefs {
    /// The keys in the order chosen; a section not listed keeps its place
    /// among its neighbours.
    pub order: Vec<String>,
    /// The keys of the sections folded.
    pub folded: Vec<String>,
    /// The keys of the sections hidden from the tools (the Asset Library
    /// still lists them).
    pub hidden: Vec<String>,
    /// The names given to sections that are not folders (a package's
    /// composites), by key.
    pub names: std::collections::BTreeMap<String, String>,
}

impl SectionPrefs {
    /// `keys` (in their own order) in the order chosen: those saved first
    /// as saved, then each other one after the one it follows in `keys`.
    pub fn arrange(&self, keys: &[String]) -> Vec<String> {
        let mut out: Vec<String> = self.order.iter().filter(|k| keys.contains(k)).cloned().collect();
        for (i, k) in keys.iter().enumerate() {
            if out.contains(k) {
                continue;
            }
            // After the nearest one before it in its own order.
            let at = keys[..i].iter().rev().find_map(|p| out.iter().position(|o| o == p)).map_or(0, |p| p + 1);
            out.insert(at, k.clone());
        }
        out
    }

    /// Move the section at `from` of `shown` (the order shown) to `to`,
    /// and keep that order.
    pub fn move_to(&mut self, shown: &[String], from: usize, to: usize) {
        let mut order = shown.to_vec();
        if from >= order.len() {
            return;
        }
        let k = order.remove(from);
        order.insert(to.min(order.len()), k);
        // Sections not shown now (a package removed) keep their place.
        let gone: Vec<String> = self.order.iter().filter(|o| !order.contains(o)).cloned().collect();
        order.extend(gone);
        self.order = order;
    }

    /// The title section `key` shows: the name given it, else `own`.
    pub fn title_of(&self, key: &str, own: &str) -> String {
        self.names.get(key).cloned().unwrap_or_else(|| own.to_owned())
    }

    pub fn is_hidden(&self, key: &str) -> bool {
        self.hidden.iter().any(|k| k == key)
    }

    pub fn toggle_hidden(&mut self, key: &str) {
        match self.hidden.iter().position(|k| k == key) {
            Some(i) => {
                self.hidden.remove(i);
            }
            None => self.hidden.push(key.to_owned()),
        }
    }

    pub fn is_open(&self, key: &str) -> bool {
        !self.folded.iter().any(|k| k == key)
    }

    pub fn toggle(&mut self, key: &str) {
        match self.folded.iter().position(|k| k == key) {
            Some(i) => {
                self.folded.remove(i);
            }
            None => self.folded.push(key.to_owned()),
        }
    }

    /// A section renamed (a folder whose key is its path): its place and
    /// whether it is folded follow it.
    pub fn rekey(&mut self, old: &str, new: &str) {
        for k in self.order.iter_mut().chain(self.folded.iter_mut()).chain(self.hidden.iter_mut()) {
            if k == old {
                *k = new.to_owned();
            }
        }
    }
}

/// What a section's title shows.
pub struct Header<'a> {
    pub key: &'a str,
    pub icon: Icon,
    pub title: &'a str,
    pub count: usize,
    /// A folder of the user's: it can be renamed (and deleted).
    pub renamable: bool,
    pub deletable: bool,
    /// Arranged here (the Asset Library): dragged, with its ⋯ menu; else
    /// only folds.
    pub arrange: bool,
}

/// What the user did with a section's title.
#[derive(Debug, Clone, PartialEq)]
pub enum Action {
    None,
    /// The section at `from` of the order shown moved to `to` (dragged
    /// onto this one, or from its menu).
    Move { from: usize, to: usize },
    Renamed(String),
    Delete,
}

/// A section being dragged by its title: its list and its place.
#[derive(Debug, Clone)]
struct Dragged(&'static str, usize);

/// The title of section `at` of `len` in list `list`: a click folds or
/// opens it (in `prefs`), a drag carries it to another place, its ⋯ menu
/// moves, renames or deletes it.
pub fn header(ui: &mut Ui, list: &'static str, h: &Header, at: usize, len: usize, prefs: &mut SectionPrefs) -> Action {
    let pal = Palette::of(ui);
    let mut action = Action::None;
    let open = prefs.is_open(h.key);
    let renaming = egui::Id::unique(("section rename", list, h.key));
    let mut text: Option<String> = ui.ctx().data(|d| d.get_temp(renaming));
    ui.add_space(2.0);
    let row = ui.horizontal(|ui| {
        if let Some(t) = &mut text {
            ui.label(RichText::new(theme::glyph(h.icon).to_string()).size(11.0));
            let r = ui.add(egui::TextEdit::singleline(t).desired_width(160.0));
            if r.lost_focus() {
                if ui.input(|i| !i.key_pressed(egui::Key::Escape)) && !t.trim().is_empty() && t.trim() != h.title {
                    action = Action::Renamed(t.trim().to_owned());
                }
                ui.ctx().data_mut(|d| d.remove::<String>(renaming));
            } else {
                r.request_focus();
                ui.ctx().data_mut(|d| d.insert_temp(renaming, t.clone()));
            }
            return;
        }
        let caret = if open { Icon::ChevronDown } else { Icon::ChevronRight };
        // The title fills the row up to the menu: all of it a handle.
        let width = (ui.available_width() - 28.0).max(40.0);
        let label = format!("{}  {}  {}  ·  {}", theme::glyph(caret), theme::glyph(h.icon), h.title.to_uppercase(), h.count);
        let hidden = prefs.is_hidden(h.key);
        let ink = if hidden { pal.weak.gamma_multiply(0.55) } else { pal.weak };
        if !h.arrange {
            if ui.add(egui::Label::new(RichText::new(label).size(10.5).strong().color(ink)).selectable(false).sense(Sense::click()).truncate()).clicked() {
                prefs.toggle(h.key);
            }
            return;
        }
        let title = ui
            .allocate_ui_with_layout(egui::vec2(width, 18.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                ui.set_min_width(width);
                let r = ui.add(egui::Label::new(RichText::new(label).size(10.5).strong().color(ink)).selectable(false).truncate());
                let rest = egui::Rect::from_min_max(r.rect.min, egui::pos2(ui.max_rect().right(), r.rect.max.y));
                ui.interact(rest, egui::Id::unique(("section title", list, h.key)), Sense::click_and_drag())
            })
            .inner
            .on_hover_cursor(egui::CursorIcon::Grab);
        if title.clicked() {
            prefs.toggle(h.key);
        }
        if title.drag_started() {
            egui::DragAndDrop::set_payload(ui.ctx(), Dragged(list, at));
        }
        let dots = ui.add(egui::Button::new(RichText::new(theme::glyph(Icon::Ellipsis).to_string()).color(pal.weak)).frame(false).min_size(egui::vec2(20.0, 18.0)));
        egui::Popup::menu(&dots).close_behavior(egui::PopupCloseBehavior::CloseOnClick).show(|ui| {
            let item = |ui: &mut Ui, icon: Icon, text: &str, enabled: bool| ui.add_enabled(enabled, egui::Button::new(theme::with_icon(icon, text)).frame_when_inactive(false)).clicked();
            if item(ui, Icon::ArrowUpToLine, tr!("Move to the top"), at > 0) {
                action = Action::Move { from: at, to: 0 };
            }
            if item(ui, Icon::ArrowUp, tr!("Move up"), at > 0) {
                action = Action::Move { from: at, to: at - 1 };
            }
            if item(ui, Icon::ArrowDown, tr!("Move down"), at + 1 < len) {
                action = Action::Move { from: at, to: at + 1 };
            }
            if item(ui, Icon::ArrowDownToLine, tr!("Move to the bottom"), at + 1 < len) {
                action = Action::Move { from: at, to: len - 1 };
            }
            ui.separator();
            if item(ui, if hidden { Icon::Eye } else { Icon::EyeOff }, if hidden { tr!("Show in the tools") } else { tr!("Hide from the tools") }, true) {
                prefs.toggle_hidden(h.key);
            }
            if h.renamable && item(ui, Icon::Pencil, tr!("Rename"), true) {
                ui.ctx().data_mut(|d| d.insert_temp(renaming, h.title.to_owned()));
            }
            if h.deletable && ui.add(egui::Button::new(RichText::new(theme::with_icon(Icon::Trash2, tr!("Delete the folder"))).color(Palette::of(ui).danger)).frame_when_inactive(false)).clicked() {
                action = Action::Delete;
            }
        });
    });
    // A section dragged over this one goes to its place: a line shows
    // where.
    let r = row.response;
    if let Some(d) = r.dnd_hover_payload::<Dragged>()
        && d.0 == list
        && d.1 != at
    {
        let y = if d.1 > at { r.rect.top() - 1.0 } else { r.rect.bottom() + 1.0 };
        ui.painter().hline(r.rect.x_range(), y, Stroke::new(2.0, pal.accent));
    }
    if let Some(d) = r.dnd_release_payload::<Dragged>()
        && d.0 == list
        && d.1 != at
    {
        return Action::Move { from: d.1, to: at };
    }
    action
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn new_sections_keep_their_place_among_the_order_chosen() {
        let mut p = SectionPrefs::default();
        let shown = p.arrange(&keys(&["basic", "more", "pkg:a", "dir:mine"]));
        assert_eq!(shown, keys(&["basic", "more", "pkg:a", "dir:mine"]));
        // The user's folder first.
        p.move_to(&shown, 3, 0);
        assert_eq!(p.arrange(&keys(&["basic", "more", "pkg:a", "dir:mine"])), keys(&["dir:mine", "basic", "more", "pkg:a"]));
        // A package installed since comes after the one it follows.
        assert_eq!(p.arrange(&keys(&["basic", "more", "pkg:a", "pkg:b", "dir:mine"])), keys(&["dir:mine", "basic", "more", "pkg:a", "pkg:b"]));
        // One removed is left out, and keeps its place should it return.
        let shown = p.arrange(&keys(&["basic", "more", "dir:mine"]));
        assert_eq!(shown, keys(&["dir:mine", "basic", "more"]));
        p.move_to(&shown, 2, 1);
        assert_eq!(p.arrange(&keys(&["basic", "more", "pkg:a", "dir:mine"])), keys(&["dir:mine", "more", "basic", "pkg:a"]));
    }
}
