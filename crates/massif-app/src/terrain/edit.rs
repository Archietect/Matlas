//! The panel's edits beyond a node and a wire: copies (beside, or through
//! the clipboard as JSON, between documents too), composites made, opened
//! as a copy and unfolded, nodes left out (bypass) and named, frames
//! nested in frames, and places snapped, aligned and arranged.

use super::panel::{TerrainPanel, base_kind};
use massif_terrain::format::Op;
use massif_terrain::lower::component;
use massif_terrain::model::{Component, Frame, Node, NodeUi, Source, is_component_type};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, HashMap};

/// The grid nodes snap to, in graph units.
pub const GRID: f32 = 12.0;

/// What the clipboard holds of a graph: nodes with their places and the
/// wires among them, the frames gathering only them, the document's
/// composites they are made of.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Clip {
    pub format: String,
    pub nodes: BTreeMap<String, Node>,
    #[serde(default)]
    pub ui: BTreeMap<String, NodeUi>,
    #[serde(default)]
    pub frames: BTreeMap<String, Frame>,
    #[serde(default)]
    pub components: BTreeMap<String, Component>,
}

pub const CLIP_FORMAT: &str = "massif.terrain-nodes";

impl TerrainPanel {
    /// The selected nodes, as the clipboard keeps them.
    pub fn clip(&self, ids: &[String]) -> Option<Clip> {
        let set: BTreeSet<&String> = ids.iter().filter(|id| self.graph.nodes.contains_key(*id)).collect();
        if set.is_empty() {
            return None;
        }
        let mut c = Clip { format: CLIP_FORMAT.to_owned(), ..Clip::default() };
        for id in &set {
            let mut n = self.graph.nodes[*id].clone();
            // Wires from outside the copy are not copied.
            n.inputs.retain(|_, s| set.contains(&Source::parse(s).node.to_owned()));
            c.nodes.insert((*id).clone(), n);
            if let Some(u) = self.graph.ui.get(*id) {
                c.ui.insert((*id).clone(), u.clone());
            }
        }
        for (fid, f) in &self.graph.frames {
            if !f.members.is_empty() && f.members.iter().all(|m| set.contains(m)) {
                let mut f = f.clone();
                f.parent = f.parent.filter(|p| self.graph.frames.get(p).is_some_and(|pf| pf.members.iter().all(|m| set.contains(m))));
                c.frames.insert(fid.clone(), f);
            }
        }
        // The document's composites they use, and those these use.
        let mut todo: Vec<String> = c.nodes.values().filter(|n| n.kind.starts_with("project:")).map(|n| base_kind(&n.kind).to_owned()).collect();
        while let Some(k) = todo.pop() {
            if c.components.contains_key(&k) {
                continue;
            }
            if let Some(comp) = self.graph.components.get(&k) {
                todo.extend(comp.nodes.values().filter(|n| n.kind.starts_with("project:")).map(|n| base_kind(&n.kind).to_owned()));
                c.components.insert(k, comp.clone());
            }
        }
        Some(c)
    }

    /// The selected nodes as text for the clipboard.
    pub fn copy_text(&self) -> Option<String> {
        serde_json::to_string_pretty(&self.clip(&self.selected)?).ok()
    }

    /// Puts copies of a clipboard's nodes into the graph shown, their
    /// places moved by `offset` (or around `at`, in graph units); selects
    /// them. Whether the text held nodes.
    pub fn paste(&mut self, text: &str, at: Option<[f32; 2]>) -> bool {
        let Ok(clip) = serde_json::from_str::<Clip>(text) else { return false };
        if clip.format != CLIP_FORMAT || clip.nodes.is_empty() || self.read_only() {
            return false;
        }
        self.insert_clip(clip, at, [GRID * 3.0, GRID * 3.0])
    }

    fn insert_clip(&mut self, clip: Clip, at: Option<[f32; 2]>, offset: [f32; 2]) -> bool {
        // Composites the document lacks come with the nodes (from another
        // document); one it has under the same name is kept as it is.
        let missing: Vec<(String, Component)> = clip.components.into_iter().filter(|(k, _)| !self.graph.components.contains_key(k)).collect();
        if !missing.is_empty() {
            let g = self.edit();
            g.components.extend(missing);
        }
        let lo = clip.ui.values().fold([f32::MAX; 2], |a, u| [a[0].min(u.pos[0]), a[1].min(u.pos[1])]);
        let shift = match at {
            Some(q) if lo[0] < f32::MAX => [q[0] - lo[0], q[1] - lo[1]],
            _ => offset,
        };
        // Each node added under a fresh id, then the wires among them.
        let mut ops = Vec::new();
        let mut ids: Vec<&String> = clip.nodes.keys().collect();
        ids.sort();
        let mut names: HashMap<String, String> = HashMap::new();
        let mut taken: BTreeSet<String> = self.graph.nodes.keys().cloned().collect();
        for id in &ids {
            let n = &clip.nodes[*id];
            let new = fresh(id, &taken);
            taken.insert(new.clone());
            names.insert((*id).clone(), new.clone());
            ops.push(Op::Add { id: Some(new.clone()), kind: n.kind.clone(), params: n.params.clone(), inputs: BTreeMap::new() });
            if n.name.is_some() {
                ops.push(Op::Rename { node: new.clone(), to: n.name.clone() });
            }
            if n.bypass {
                ops.push(Op::Bypass { node: new.clone(), on: true });
            }
        }
        for id in &ids {
            for (input, src) in &clip.nodes[*id].inputs {
                let s = Source::parse(src);
                let Some(from) = names.get(s.node) else { continue };
                let from = match s.output {
                    Some(o) => format!("{from}.{o}"),
                    None => from.clone(),
                };
                ops.push(Op::Link { from, to: names[*id].clone(), input: input.clone() });
            }
        }
        // Frames that gather only copied nodes come too.
        let mut fnames: HashMap<String, String> = HashMap::new();
        let mut ftaken: BTreeSet<String> = self.graph.frames.keys().cloned().collect();
        let mut frames: Vec<(&String, &Frame)> = clip.frames.iter().collect();
        // Parents first.
        frames.sort_by_key(|(_, f)| f.parent.is_some());
        for (fid, f) in &frames {
            let new = fresh(fid, &ftaken);
            ftaken.insert(new.clone());
            fnames.insert((*fid).clone(), new.clone());
            ops.push(Op::Frame { id: Some(new), title: f.title.clone(), color: f.color.clone(), description: f.description.clone(), members: f.members.iter().filter_map(|m| names.get(m).cloned()).collect(), parent: f.parent.as_ref().and_then(|p| fnames.get(p).cloned()) });
        }
        let editing = std::mem::take(&mut self.selected);
        match self.ops(ops) {
            Ok(_) => {
                for (old, new) in &names {
                    let pos = clip.ui.get(old).map_or([0.0, 0.0], |u| u.pos);
                    let collapsed = clip.ui.get(old).is_some_and(|u| u.collapsed);
                    self.graph.ui.insert(new.clone(), NodeUi { pos: [pos[0] + shift[0], pos[1] + shift[1]], collapsed });
                }
                for (old, new) in &fnames {
                    if let (Some(f), Some(src)) = (self.graph.frames.get_mut(new), clip.frames.get(old)) {
                        f.rect = [src.rect[0] + shift[0], src.rect[1] + shift[1], src.rect[2], src.rect[3]];
                        f.collapsed = src.collapsed;
                    }
                }
                self.selected = ids.iter().map(|id| names[*id].clone()).collect();
                true
            }
            Err(e) => {
                self.selected = editing;
                self.notice = Some((e, 0.0));
                false
            }
        }
    }

    /// Copies of nodes, beside them, wired among themselves as they were.
    pub fn duplicate(&mut self, ids: &[String]) {
        if let Some(clip) = self.clip(ids) {
            self.insert_clip(clip, None, [GRID * 3.0, GRID * 3.0]);
        }
    }

    /// Gives a node a name to show (`None`, empty: its type's).
    pub fn set_name(&mut self, id: &str, name: Option<String>) {
        let to = name.map(|s| s.trim().to_owned()).filter(|s| !s.is_empty());
        if self.graph.nodes.get(id).is_some_and(|n| n.name != to) {
            let _ = self.op(Op::Rename { node: id.to_owned(), to });
        }
    }

    /// Puts every setting of a node back to its default, in one step that
    /// can be undone: its inputs and wires stay (an output stays the one
    /// active or not).
    pub fn reset_params(&mut self, id: &str) {
        let Some(node) = self.graph.nodes.get(id) else { return };
        let ops: Vec<Op> = node.params.keys().filter(|k| *k != "active").map(|k| Op::Set { node: id.to_owned(), param: k.clone(), value: serde_json::Value::Null }).collect();
        if !ops.is_empty() {
            let _ = self.ops(ops);
        }
    }

    /// Leaves nodes out, or puts them back.
    pub fn set_bypass(&mut self, ids: &[String], on: bool) {
        let ops: Vec<Op> = ids.iter().filter(|id| self.graph.nodes.get(*id).is_some_and(|n| n.bypass != on && !n.kind.starts_with("output."))).map(|id| Op::Bypass { node: id.clone(), on }).collect();
        if !ops.is_empty() {
            let _ = self.ops(ops);
        }
    }

    /// Bypass on the selected nodes, or off if they all have it.
    pub fn toggle_bypass(&mut self) {
        let ids = self.selected.clone();
        let all = !ids.is_empty() && ids.iter().all(|id| self.graph.nodes.get(id).is_some_and(|n| n.bypass));
        self.set_bypass(&ids, !all);
    }

    /// Gathers the selected nodes into a new composite of the document, one
    /// node of it in their place, selected.
    pub fn group_selected(&mut self, label: &str) -> Result<String, String> {
        let ids: Vec<String> = self.selected.iter().filter(|id| self.graph.nodes.contains_key(*id)).cloned().collect();
        let at = ids.iter().map(|id| self.pos(id)).fold([f32::MAX; 2], |a, p| [a[0].min(p[0]), a[1].min(p[1])]);
        let inside: BTreeMap<String, NodeUi> = ids.iter().filter_map(|id| self.graph.ui.get(id).map(|u| (id.clone(), u.clone()))).collect();
        let id = self.op(Op::Group { nodes: ids.clone(), label: label.to_owned() })?;
        // The new node stands where they stood; inside, they keep their
        // places.
        self.graph.ui.insert(id.clone(), NodeUi { pos: at, collapsed: false });
        if let Some(kind) = self.graph.nodes.get(&id).map(|n| base_kind(&n.kind).to_owned())
            && let Some(c) = self.graph.components.get_mut(&kind)
        {
            for (k, u) in inside {
                if c.nodes.contains_key(&k) {
                    c.ui.insert(k, u);
                }
            }
        }
        self.selected = vec![id.clone()];
        Ok(id)
    }

    /// Puts a composite node's nodes back in its place, selected.
    pub fn ungroup(&mut self, id: &str) -> Result<(), String> {
        let at = self.pos(id);
        let comp = self.graph.nodes.get(id).and_then(|n| component(&self.graph, &n.kind)).map(|c| c.into_owned());
        let before: BTreeSet<String> = self.graph.nodes.keys().cloned().collect();
        self.op(Op::Ungroup { node: id.to_owned() })?;
        let added: Vec<String> = self.graph.nodes.keys().filter(|k| !before.contains(*k)).cloned().collect();
        // Their places inside, around where the composite stood.
        if let Some(c) = comp {
            let lo = c.ui.values().fold([f32::MAX; 2], |a, u| [a[0].min(u.pos[0]), a[1].min(u.pos[1])]);
            for new in &added {
                let inner = new.strip_prefix(&format!("{id}_")).unwrap_or(new);
                if let Some(u) = c.ui.get(inner) {
                    self.graph.ui.insert(new.clone(), NodeUi { pos: [at[0] + u.pos[0] - lo[0], at[1] + u.pos[1] - lo[1]], collapsed: u.collapsed });
                }
            }
        }
        self.auto_place();
        self.selected = added;
        Ok(())
    }

    /// Makes one of Massif's composites the document's own: a copy, under a
    /// name of its own, that node `id` then is; its settings kept. Gives
    /// the new type.
    pub fn edit_copy(&mut self, id: &str) -> Result<String, String> {
        let Some(node) = self.graph.nodes.get(id) else { return Err(format!("no node “{id}”")) };
        if !is_component_type(&node.kind) || self.graph.components.contains_key(base_kind(&node.kind)) {
            return Err(t!("Only Massif's composites are edited as a copy").to_owned());
        }
        let Some(comp) = component(&self.graph, &node.kind).map(|c| c.into_owned()) else { return Err(format!("there is no composite “{}”", node.kind)) };
        let label = t!("{name} (copy)", name = super::text::name_owned(&comp.label));
        let kind = self.op(Op::Fork { node: id.to_owned(), label })?;
        self.end_edit();
        Ok(kind)
    }

    /// Edits a copy of the composite open (one of Massif's): the copy
    /// replaces it in the scope around, and opens.
    pub fn edit_open_copy(&mut self) -> Result<String, String> {
        let depth = self.outer.len();
        let Some(o) = self.outer.last().cloned() else { return Err("no composite open".into()) };
        // Up to the first of Massif's composites in the way.
        let first = self.outer.iter().position(|o| !self.graph.components.contains_key(base_kind(&o.crumb.kind))).unwrap_or(depth - 1);
        let path: Vec<String> = self.outer[first..].iter().map(|o| o.crumb.node.clone()).collect();
        self.close_to(first);
        let kind = self.edit_copy(&path[0])?;
        for id in &path {
            if !self.open(id) {
                break;
            }
        }
        let _ = o;
        Ok(kind)
    }

    // ---- Frames ------------------------------------------------------

    /// The frames from the outermost in: each after the frame it sits in.
    pub fn frames_in_order(&self) -> Vec<String> {
        let depth = |id: &str| {
            let mut d = 0;
            let mut at = self.graph.frames.get(id).and_then(|f| f.parent.clone());
            while let Some(p) = at {
                d += 1;
                if d > 32 {
                    break;
                }
                at = self.graph.frames.get(&p).and_then(|f| f.parent.clone());
            }
            d
        };
        let mut ids: Vec<String> = self.graph.frames.keys().cloned().collect();
        ids.sort_by_key(|id| depth(id));
        ids
    }

    /// Frame `id` and every frame inside it, however deep.
    pub fn frame_tree(&self, id: &str) -> Vec<String> {
        let mut out = vec![id.to_owned()];
        let mut k = 0;
        while k < out.len() && out.len() < 256 {
            let parent = out[k].clone();
            out.extend(self.graph.frames.iter().filter(|(_, f)| f.parent.as_deref() == Some(&parent)).map(|(fid, _)| fid.clone()));
            k += 1;
        }
        out
    }

    /// Every node a frame holds, in it or in a frame inside it.
    pub fn frame_nodes(&self, id: &str) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for f in self.frame_tree(id) {
            if let Some(fr) = self.graph.frames.get(&f) {
                for m in &fr.members {
                    if !out.contains(m) {
                        out.push(m.clone());
                    }
                }
            }
        }
        out
    }

    /// Whether frame `id` or one it sits in is folded.
    pub fn frame_hidden(&self, id: &str) -> bool {
        let mut at = self.graph.frames.get(id).and_then(|f| f.parent.clone());
        let mut guard = 0;
        while let Some(p) = at {
            let Some(f) = self.graph.frames.get(&p) else { break };
            if f.collapsed {
                return true;
            }
            guard += 1;
            if guard > 32 {
                break;
            }
            at = f.parent.clone();
        }
        false
    }

    /// The folded frame hiding node `id`, the outermost one, if any.
    pub fn hidden_in(&self, id: &str) -> Option<String> {
        let mut found = None;
        for (fid, f) in &self.graph.frames {
            if f.collapsed && !self.frame_hidden(fid) && self.frame_nodes(fid).iter().any(|m| m == id) {
                found = Some(fid.clone());
            }
        }
        found
    }

    /// The innermost frame node `id` belongs to.
    pub fn frame_of(&self, id: &str) -> Option<String> {
        let mut best: Option<(String, usize)> = None;
        for fid in self.frames_in_order() {
            if self.graph.frames[&fid].members.iter().any(|m| m == id) {
                let d = self.frame_tree(&fid).len();
                if best.as_ref().is_none_or(|b| d <= b.1) {
                    best = Some((fid, d));
                }
            }
        }
        best.map(|b| b.0)
    }

    /// A frame's rectangle as drawn: its own, grown round what it holds.
    pub fn frame_rect(&self, id: &str) -> [f32; 4] {
        self.frame_rect_in(id, 0, &[])
    }

    /// As [`Self::frame_rect`], not grown round the nodes `skip` (those
    /// being dragged in or out).
    fn frame_rect_in(&self, id: &str, depth: usize, skip: &[String]) -> [f32; 4] {
        let Some(f) = self.graph.frames.get(id) else { return [0.0; 4] };
        // With Shrink on, only what it holds: its own rectangle counts when
        // it holds nothing.
        let (mut lo, mut hi) = if f.fixed { ([f.rect[0], f.rect[1]], [f.rect[0] + f.rect[2].max(120.0), f.rect[1] + f.rect[3].max(60.0)]) } else { ([f32::MAX; 2], [f32::MIN; 2]) };
        let mut grow = |a: [f32; 2], b: [f32; 2]| {
            lo = [lo[0].min(a[0]), lo[1].min(a[1])];
            hi = [hi[0].max(b[0]), hi[1].max(b[1])];
        };
        for m in &f.members {
            if !self.graph.nodes.contains_key(m) || skip.contains(m) {
                continue;
            }
            let p = self.pos(m);
            let s = super::canvas::node_size(self, m);
            grow([p[0] - 16.0, p[1] - 40.0], [p[0] + s.x + 16.0, p[1] + s.y + 16.0]);
        }
        if depth < 16 {
            for (cid, c) in &self.graph.frames {
                if c.parent.as_deref() == Some(id) {
                    let r = self.frame_rect_in(cid, depth + 1, skip);
                    let h = if c.collapsed { 30.0 } else { r[3] };
                    grow([r[0] - 14.0, r[1] - 38.0], [r[0] + r[2] + 14.0, r[1] + h + 14.0]);
                }
            }
        }
        if lo[0] > hi[0] {
            // Shrink on and nothing in it.
            (lo, hi) = ([f.rect[0], f.rect[1]], [f.rect[0] + 120.0, f.rect[1] + 60.0]);
        }
        if f.collapsed {
            return [lo[0], lo[1], (hi[0] - lo[0]).clamp(180.0, 320.0), 30.0];
        }
        [lo[0], lo[1], (hi[0] - lo[0]).max(120.0), (hi[1] - lo[1]).max(60.0)]
    }

    /// Turns a frame's Shrink on (it fits what it holds) or off (it keeps
    /// the size it has now, to be resized by its edges).
    pub fn set_frame_shrink(&mut self, id: &str, shrink: bool) {
        let r = self.frame_rect(id);
        if let Some(f) = self.edit().frames.get_mut(id) {
            f.fixed = !shrink;
            f.rect = r;
        }
        self.end_edit();
    }

    /// Resizes a frame by its edges: `d` moves its left, top, right and
    /// bottom edges (graph units). Its Shrink turns off; it never gets
    /// smaller than what it holds.
    pub fn resize_frame(&mut self, id: &str, d: [f32; 4]) {
        let r = self.frame_rect(id);
        if let Some(f) = self.edit().frames.get_mut(id) {
            let (x0, y0, x1, y1) = (r[0] + d[0], r[1] + d[1], r[0] + r[2] + d[2], r[1] + r[3] + d[3]);
            f.fixed = true;
            f.rect = [x0.min(x1 - 120.0), y0.min(y1 - 60.0), (x1 - x0).max(120.0), (y1 - y0).max(60.0)];
        }
    }

    /// A frame round the selected nodes, in the frame they all sit in; its
    /// title then edited.
    pub fn frame_selection(&mut self) -> Option<String> {
        let members: Vec<String> = self.selected.iter().filter(|id| self.graph.nodes.contains_key(*id)).cloned().collect();
        if members.is_empty() {
            return None;
        }
        let parent = {
            let first = self.frame_of(&members[0]);
            first.filter(|f| members.iter().all(|m| self.frame_nodes(f).contains(m)))
        };
        // Nodes in the new frame leave the frame around it: they sit in it
        // through the new one.
        let mut ops = Vec::new();
        if let Some(p) = &parent
            && let Some(pf) = self.graph.frames.get(p)
        {
            let rest: Vec<String> = pf.members.iter().filter(|m| !members.contains(m)).cloned().collect();
            ops.push(Op::Frame { id: Some(p.clone()), title: pf.title.clone(), color: pf.color.clone(), description: pf.description.clone(), members: rest, parent: pf.parent.clone() });
        }
        ops.push(Op::Frame { id: None, title: t!("Frame").to_owned(), color: None, description: String::new(), members: members.clone(), parent });
        let lo = members.iter().fold([f32::MAX; 2], |a, m| {
            let p = self.pos(m);
            [a[0].min(p[0]), a[1].min(p[1])]
        });
        let done = self.ops(ops).ok()?;
        let id = done.last()?.clone();
        if let Some(f) = self.graph.frames.get_mut(&id) {
            f.rect = [lo[0] - 16.0, lo[1] - 40.0, 120.0, 60.0];
        }
        self.renaming_frame = Some(id.clone());
        self.selected_frame = Some(id.clone());
        Some(id)
    }

    /// Changes a frame's title, colour or note.
    pub fn set_frame(&mut self, id: &str, title: Option<String>, color: Option<Option<String>>, description: Option<String>) {
        let Some(f) = self.graph.frames.get(id).cloned() else { return };
        let op = Op::Frame { id: Some(id.to_owned()), title: title.unwrap_or(f.title), color: color.unwrap_or(f.color), description: description.unwrap_or(f.description), members: f.members, parent: f.parent };
        let editing = self.is_editing();
        let _ = self.op(op);
        if editing {
            self.keep_editing();
        }
    }

    /// Removes a frame, leaving what it holds (in the frame around it).
    pub fn unframe(&mut self, id: &str) {
        let Some(f) = self.graph.frames.get(id).cloned() else { return };
        let mut ops = Vec::new();
        if let Some(p) = &f.parent
            && let Some(pf) = self.graph.frames.get(p)
        {
            let mut members = pf.members.clone();
            members.extend(f.members.iter().filter(|m| !members.contains(m)).cloned().collect::<Vec<_>>());
            ops.push(Op::Frame { id: Some(p.clone()), title: pf.title.clone(), color: pf.color.clone(), description: pf.description.clone(), members, parent: pf.parent.clone() });
        }
        ops.push(Op::Unframe { id: id.to_owned() });
        let _ = self.ops(ops);
        if self.selected_frame.as_deref() == Some(id) {
            self.selected_frame = None;
        }
    }

    /// Folds a frame (its nodes hidden, wires to them on its bar) or opens
    /// it.
    pub fn toggle_frame(&mut self, id: &str) {
        if let Some(f) = self.edit().frames.get_mut(id) {
            f.collapsed = !f.collapsed;
        }
        self.end_edit();
    }

    /// Moves a frame with everything it holds.
    pub fn move_frame(&mut self, id: &str, d: [f32; 2]) {
        let nodes = self.frame_nodes(id);
        let frames = self.frame_tree(id);
        let g = self.edit();
        for n in nodes {
            if let Some(u) = g.ui.get_mut(&n) {
                u.pos[0] += d[0];
                u.pos[1] += d[1];
            }
        }
        for f in frames {
            if let Some(fr) = g.frames.get_mut(&f) {
                fr.rect[0] += d[0];
                fr.rect[1] += d[1];
            }
        }
    }

    /// Nodes let go after a drag: each goes into the innermost frame its
    /// place falls in, or out of the frames it left.
    pub fn refile(&mut self, ids: &[String]) {
        let order = self.frames_in_order();
        let mut members: BTreeMap<String, Vec<String>> = self.graph.frames.iter().map(|(k, f)| (k.clone(), f.members.clone())).collect();
        let mut changed = false;
        for id in ids {
            if !self.graph.nodes.contains_key(id) {
                continue;
            }
            let p = self.pos(id);
            let s = super::canvas::node_size(self, id);
            let c = [p[0] + s.x / 2.0, p[1] + 14.0];
            // The innermost open frame whose rectangle holds its top.
            let inside = order.iter().rev().find(|fid| {
                let f = &self.graph.frames[*fid];
                if f.collapsed || self.frame_hidden(fid) {
                    return false;
                }
                let r = self.frame_rect_in(fid, 0, ids);
                c[0] >= r[0] && c[0] <= r[0] + r[2] && c[1] >= r[1] && c[1] <= r[1] + r[3]
            });
            let now = self.frame_of(id);
            if now.as_ref() == inside {
                continue;
            }
            // A frame that fits its nodes, all of them dragged together:
            // it went with them.
            if let Some(n) = &now
                && !self.graph.frames[n].fixed
                && self.frame_nodes(n).iter().all(|m| ids.contains(m))
            {
                continue;
            }
            // Still in the frame it was in (dragged within it, in a frame
            // inside that it does not belong to): kept.
            if let (Some(n), Some(i)) = (&now, inside)
                && self.frame_tree(i).contains(n)
                && !self.frame_tree(n).contains(i)
            {
                continue;
            }
            for m in members.values_mut() {
                m.retain(|x| x != id);
            }
            if let Some(i) = inside {
                members.get_mut(i).expect("a frame").push(id.clone());
            }
            changed = true;
        }
        if !changed {
            return;
        }
        let ops: Vec<Op> = members
            .into_iter()
            .filter(|(k, m)| self.graph.frames[k].members != *m)
            .map(|(k, m)| {
                let f = &self.graph.frames[&k];
                Op::Frame { id: Some(k.clone()), title: f.title.clone(), color: f.color.clone(), description: f.description.clone(), members: m, parent: f.parent.clone() }
            })
            .collect();
        let _ = self.ops(ops);
    }

    /// A frame let go after a drag: it sits in the innermost frame that
    /// holds its title bar, or in none.
    pub fn refile_frame(&mut self, id: &str) {
        let r = self.frame_rect(id);
        let c = [r[0] + 20.0, r[1] + 12.0];
        let tree = self.frame_tree(id);
        let order = self.frames_in_order();
        let inside = order.iter().rev().find(|fid| {
            if tree.contains(fid) || self.graph.frames[*fid].collapsed {
                return false;
            }
            let o = self.frame_rect(fid);
            c[0] >= o[0] && c[0] <= o[0] + o[2] && c[1] >= o[1] && c[1] <= o[1] + o[3]
        });
        let Some(f) = self.graph.frames.get(id).cloned() else { return };
        if f.parent.as_ref() == inside {
            return;
        }
        let _ = self.op(Op::Frame { id: Some(id.to_owned()), title: f.title, color: f.color, description: f.description, members: f.members, parent: inside.cloned() });
    }

    // ---- Places ------------------------------------------------------

    /// Puts the selected nodes on the grid.
    pub fn snap(&mut self, ids: &[String]) {
        if self.layout.no_snap {
            return;
        }
        let g = &mut self.graph;
        let mut moved = false;
        for id in ids {
            if let Some(u) = g.ui.get_mut(id) {
                let s = [(u.pos[0] / GRID).round() * GRID, (u.pos[1] / GRID).round() * GRID];
                moved |= s != u.pos;
                u.pos = s;
            }
        }
        if moved {
            self.dirty_layout();
        }
    }

    /// Lines the selected nodes up: their left edges (`x`), or their tops.
    pub fn align(&mut self, x: bool) {
        let ids: Vec<String> = self.selected.iter().filter(|id| self.graph.nodes.contains_key(*id)).cloned().collect();
        if ids.len() < 2 {
            return;
        }
        let k = if x { 0 } else { 1 };
        let to = ids.iter().map(|id| self.pos(id)[k]).fold(f32::MAX, f32::min);
        let g = self.edit();
        for id in &ids {
            if let Some(u) = g.ui.get_mut(id) {
                u.pos[k] = to;
            }
        }
        self.end_edit();
    }

    /// Spaces the selected nodes evenly, along x or y, as wide apart as
    /// they are.
    pub fn distribute(&mut self, x: bool) {
        let mut ids: Vec<String> = self.selected.iter().filter(|id| self.graph.nodes.contains_key(*id)).cloned().collect();
        if ids.len() < 3 {
            return;
        }
        let k = if x { 0 } else { 1 };
        ids.sort_by(|a, b| self.pos(a)[k].total_cmp(&self.pos(b)[k]));
        let sizes: Vec<f32> = ids.iter().map(|id| super::canvas::node_size(self, id)[k]).collect();
        let first = self.pos(&ids[0])[k];
        let last = self.pos(ids.last().expect("three")).k_end(k, *sizes.last().expect("three"));
        let total: f32 = sizes.iter().sum();
        let gap = ((last - first - total) / (ids.len() - 1) as f32).max(GRID);
        let mut at = first;
        let g = self.edit();
        for (id, s) in ids.iter().zip(&sizes) {
            if let Some(u) = g.ui.get_mut(id) {
                u.pos[k] = at;
            }
            at += s + gap;
        }
        self.end_edit();
    }

    /// Lays the selected nodes (or all) out in layers from their sources
    /// on the left to the output on the right ([`super::arrange`]): each
    /// frame as a block holding its nodes, the order with the fewest
    /// crossings, nothing overlapping; where the first of them stood, in one
    /// step to undo.
    pub fn arrange(&mut self) {
        let ids: Vec<String> = if self.selected.len() > 1 { self.selected.iter().filter(|id| self.graph.nodes.contains_key(*id)).cloned().collect() } else { self.graph.nodes.keys().cloned().collect() };
        if ids.is_empty() {
            return;
        }
        let set: BTreeSet<&str> = ids.iter().map(String::as_str).collect();
        let origin = ids.iter().map(|id| self.pos(id)).fold([f32::MAX; 2], |a, p| [a[0].min(p[0]), a[1].min(p[1])]);
        // The frames holding any of them, shown (a folded frame moves as one
        // piece with the frames inside it).
        let mut frames: BTreeMap<String, super::arrange::FrameIn> = BTreeMap::new();
        for fid in self.graph.frames.keys() {
            if self.frame_hidden(fid) || !self.frame_nodes(fid).iter().any(|m| set.contains(m.as_str())) {
                continue;
            }
            let f = &self.graph.frames[fid];
            frames.insert(fid.clone(), super::arrange::FrameIn { parent: f.parent.clone(), folded: f.collapsed.then(|| self.frame_rect(fid)) });
        }
        let innermost = |id: &str| {
            let mut at = self.frame_of(id);
            for _ in 0..64 {
                match at {
                    Some(f) if frames.contains_key(&f) => return Some(f),
                    Some(f) => at = self.graph.frames.get(&f).and_then(|x| x.parent.clone()),
                    None => return None,
                }
            }
            None
        };
        let nodes: Vec<super::arrange::NodeIn> = ids
            .iter()
            .map(|id| {
                let s = super::canvas::node_size(self, id);
                super::arrange::NodeIn { id: id.clone(), size: [s.x, s.y], pos: self.pos(id), frame: innermost(id) }
            })
            .collect();
        let index: BTreeMap<&str, usize> = ids.iter().enumerate().map(|(k, id)| (id.as_str(), k)).collect();
        let (mut wires, mut keys) = (Vec::new(), Vec::new());
        for (to, n) in &self.graph.nodes {
            for (input, src) in &n.inputs {
                if let (Some(&a), Some(&b)) = (index.get(Source::parse(src).node), index.get(to.as_str())) {
                    wires.push((a, b));
                    keys.push(self.lkey(&format!("{to}.{input}")));
                }
            }
        }
        let out = super::arrange::layout(&super::arrange::Input { nodes, frames, wires });
        let snap = |v: f32| (v / GRID).round() * GRID;
        let g = self.edit();
        for (id, pos) in ids.iter().zip(&out.pos) {
            if let Some(u) = g.ui.get_mut(id) {
                u.pos = [snap(origin[0] + pos[0]), snap(origin[1] + pos[1])];
            }
        }
        // A frame keeping its own size is given the one it takes now.
        for (fid, r) in &out.frames {
            if let Some(f) = g.frames.get_mut(fid) {
                f.rect = [origin[0] + r[0], origin[1] + r[1], r[2], r[3]];
            }
        }
        // A long wire runs through the gaps between layers; the reroute
        // points a wire had are dropped with the places they were for.
        let layout = self.edit_layout();
        for (key, via) in keys.into_iter().zip(out.routes) {
            if via.is_empty() {
                layout.reroutes.remove(&key);
            } else {
                layout.reroutes.insert(key, via.iter().map(|p| [origin[0] + p[0], origin[1] + p[1]]).collect());
            }
        }
        self.end_edit();
    }
}

trait End {
    fn k_end(self, k: usize, size: f32) -> f32;
}

impl End for [f32; 2] {
    fn k_end(self, k: usize, size: f32) -> f32 {
        self[k] + size
    }
}

/// An id made from `stem` that `taken` does not hold.
fn fresh(stem: &str, taken: &BTreeSet<String>) -> String {
    if !taken.contains(stem) {
        return stem.to_owned();
    }
    let base = stem.trim_end_matches(|c: char| c.is_ascii_digit()).trim_end_matches('_');
    let base = if base.is_empty() { "node" } else { base };
    let mut k = 2;
    loop {
        let id = format!("{base}_{k}");
        if !taken.contains(&id) {
            return id;
        }
        k += 1;
    }
}

impl TerrainPanel {
    /// Removes nodes and wires what they fed from what fed them, as
    /// Blender's Delete with Reconnect does: each wire leaving them is
    /// taken back through them, by the first input of theirs that has a
    /// wire, to a node that stays, when what it carries fits.
    pub fn remove_reconnecting(&mut self, ids: &[String]) {
        let gone: BTreeSet<&str> = ids.iter().map(String::as_str).filter(|id| self.graph.nodes.contains_key(*id)).collect();
        // The node and output a removed node passes on: its first input
        // wired, through other removed nodes.
        let through = |start: &str| -> Option<(String, u8)> {
            let mut at = start.to_owned();
            for _ in 0..=gone.len() {
                let shape = self.shape(&at)?;
                let (node, port) = shape.inputs.iter().find_map(|i| self.source_of(&at, &i.name))?;
                if !gone.contains(node.as_str()) {
                    return Some((node, port));
                }
                at = node;
            }
            None
        };
        let mut links = Vec::new();
        for (to, n) in &self.graph.nodes {
            if gone.contains(to.as_str()) {
                continue;
            }
            for (input, src) in &n.inputs {
                let s = Source::parse(src);
                if !gone.contains(s.node) {
                    continue;
                }
                let Some((node, port)) = through(s.node) else { continue };
                let fits = match (self.out_kind(&node, port), self.shape(to).and_then(|sh| sh.input_kind(input))) {
                    (Some(a), Some(b)) => a.conversion(b).is_some(),
                    _ => false,
                };
                if fits {
                    links.push((node, port, to.clone(), input.clone()));
                }
            }
        }
        let ids: Vec<String> = gone.iter().map(|s| (*s).to_owned()).collect();
        self.remove_nodes(&ids);
        for (node, port, to, input) in links {
            self.connect(&node, port, &to, &input);
        }
    }

    /// Whether `from` feeds `to`, through any number of nodes.
    fn feeds(&self, from: &str, to: &str) -> bool {
        let mut todo = vec![to.to_owned()];
        let mut seen = BTreeSet::new();
        while let Some(at) = todo.pop() {
            let Some(n) = self.graph.nodes.get(&at) else { continue };
            for src in n.inputs.values() {
                let s = Source::parse(src).node.to_owned();
                if s == from {
                    return true;
                }
                if seen.insert(s.clone()) {
                    todo.push(s);
                }
            }
        }
        false
    }

    /// The wires [`Self::connect_matching`] would lay from `up` to `down`:
    /// each output of `up` to the input of `down` of the same name (or
    /// label) and type that has no wire yet, as (port, input).
    fn matching_wires(&self, up: &str, down: &str) -> Vec<(u8, String)> {
        let (Some(a), Some(b)) = (self.shape(up), self.shape(down)) else { return Vec::new() };
        let mut out = Vec::new();
        for (port, o) in a.outputs.iter().enumerate() {
            let same = |i: &&super::shape::Port| i.kind == o.kind && (i.name == o.name || i.label.eq_ignore_ascii_case(&o.label));
            let Some(i) = b.inputs.iter().filter(|i| !i.name.starts_with('@')).find(|i| same(i) && i.name == o.name).or_else(|| b.inputs.iter().filter(|i| !i.name.starts_with('@')).find(same)) else { continue };
            if self.source_of(down, &i.name).is_none() && !out.iter().any(|(_, n)| n == &i.name) {
                out.push((port as u8, i.name.clone()));
            }
        }
        out
    }

    /// Connects two nodes in one go: every output of the one upstream to
    /// the input of the other of the same name and type, as one undo step.
    /// Upstream is the one that already feeds the other, else the one whose
    /// outputs match more of the other's inputs, else the one on the left.
    /// Inputs already wired keep their wire. Returns the wires laid, or why
    /// none was.
    pub fn connect_matching(&mut self, a: &str, b: &str) -> Result<usize, String> {
        if a == b || !self.graph.nodes.contains_key(a) || !self.graph.nodes.contains_key(b) {
            return Err(t!("Select two nodes to connect.").to_owned());
        }
        let (ab, ba) = (self.matching_wires(a, b), self.matching_wires(b, a));
        let a_first = if self.feeds(a, b) {
            true
        } else if self.feeds(b, a) {
            false
        } else if ab.len() != ba.len() {
            ab.len() > ba.len()
        } else {
            self.pos(a)[0] <= self.pos(b)[0]
        };
        let (up, down, wires) = if a_first { (a, b, ab) } else { (b, a, ba) };
        if wires.is_empty() {
            return Err(t!("Nothing to connect: no output matches a free input of the other node.").to_owned());
        }
        self.end_edit();
        let n = wires.len();
        for (port, input) in wires {
            self.connect(up, port, down, &input);
        }
        self.end_edit();
        Ok(n)
    }

    /// Whether `id` has no wire in or out: a node free to be dropped onto a
    /// wire.
    pub fn is_unwired(&self, id: &str) -> bool {
        let Some(n) = self.graph.nodes.get(id) else { return false };
        n.inputs.is_empty() && !self.graph.nodes.values().any(|m| m.inputs.values().any(|s| Source::parse(s).node == id))
    }

    /// The input and output of `id` a wire from `node`'s `port` to `to`'s
    /// `input` would go through: the first of each of the same type, else
    /// the first that converts.
    pub fn insertion_ports(&self, id: &str, node: &str, port: u8, to: &str, input: &str) -> Option<(String, u8)> {
        if id == node || id == to || self.is_column(id) {
            return None;
        }
        let shape = self.shape(id)?;
        let from = self.out_kind(node, port)?;
        let target = self.shape(to).and_then(|s| s.input_kind(input)).unwrap_or(from);
        let inputs = || shape.inputs.iter().filter(|i| !i.name.starts_with('@'));
        let i = inputs().find(|i| i.kind == from).or_else(|| inputs().find(|i| from.conversion(i.kind).is_some()))?;
        let o = shape.outputs.iter().position(|o| o.kind == target).or_else(|| shape.outputs.iter().position(|o| o.kind.conversion(target).is_some()))?;
        Some((i.name.clone(), o as u8))
    }

    /// Puts `id` on the wire feeding `to`'s `input`, as Blender does when a
    /// node is dropped onto one: what fed the input feeds the node, and the
    /// node feeds the input. False when nothing fits, the graph unchanged.
    pub fn insert_on_wire(&mut self, id: &str, to: &str, input: &str) -> bool {
        let Some((node, port)) = self.source_of(to, input) else { return false };
        let Some((into, out)) = self.insertion_ports(id, &node, port, to, input) else { return false };
        self.connect(&node, port, id, &into);
        self.connect(id, out, to, input);
        true
    }

    /// Takes `id` out of the chain it is in, keeping it: its wires go, and
    /// what it fed is fed from what fed it, as a removal with reconnect
    /// would do. Blender's Alt-drag.
    pub fn pull_out(&mut self, id: &str) {
        let Some(shape) = self.shape(id) else { return };
        let Some((node, port)) = shape.inputs.iter().find_map(|i| self.source_of(id, &i.name)) else {
            // Nothing feeds it: only its wires out go.
            let fed: Vec<(String, String)> = self.fed_by(id);
            for (to, input) in fed {
                self.disconnect(&to, &input);
            }
            return;
        };
        let from = self.out_kind(&node, port);
        let fed = self.fed_by(id);
        let inputs: Vec<String> = self.graph.nodes.get(id).map(|n| n.inputs.keys().cloned().collect()).unwrap_or_default();
        for input in inputs {
            self.disconnect(id, &input);
        }
        for (to, input) in fed {
            let fits = match (from, self.shape(&to).and_then(|sh| sh.input_kind(&input))) {
                (Some(a), Some(b)) => a.conversion(b).is_some(),
                _ => false,
            };
            if fits {
                self.connect(&node, port, &to, &input);
            } else {
                self.disconnect(&to, &input);
            }
        }
    }

    /// The inputs `id` feeds, as (node, input).
    fn fed_by(&self, id: &str) -> Vec<(String, String)> {
        let mut v = Vec::new();
        for (to, n) in &self.graph.nodes {
            for (input, src) in &n.inputs {
                if Source::parse(src).node == id {
                    v.push((to.clone(), input.clone()));
                }
            }
        }
        v
    }

    /// Adds to the selection the nodes feeding it (`upstream`), or those it
    /// feeds, one wire away: Blender's L and Shift+L.
    pub fn select_linked(&mut self, upstream: bool) {
        let chosen: BTreeSet<String> = self.selected.iter().cloned().collect();
        let mut more = Vec::new();
        for (to, n) in &self.graph.nodes {
            for src in n.inputs.values() {
                let from = Source::parse(src).node.to_owned();
                let (have, add) = if upstream { (to, &from) } else { (&from, to) };
                if chosen.contains(have) && !chosen.contains(add) && self.graph.nodes.contains_key(add) && !more.contains(add) {
                    more.push(add.clone());
                }
            }
        }
        self.selected.extend(more);
    }

    /// Selects the nodes not selected, and leaves those that were.
    pub fn invert_selection(&mut self) {
        let was: BTreeSet<String> = self.selected.drain(..).collect();
        self.selected = self.graph.nodes.keys().filter(|id| !was.contains(*id)).cloned().collect();
        self.selected_frame = None;
    }
}

/// A node's result being baked in the background: the node, its output,
/// and where the result comes back.
pub struct Baking {
    node: String,
    port: String,
    rx: std::sync::mpsc::Receiver<Result<String, String>>,
}

impl TerrainPanel {
    /// Bakes node `id`'s first output: makes it over the whole terrain, at
    /// most 4096 samples a side, in the background and keeps it in a file
    /// beside the map (`Massif baked/`); then a Baked node reading that file
    /// takes its place in everything it fed, as one step to undo.
    pub fn start_bake(&mut self, id: &str, now: f64) {
        if self.baking.is_some() {
            self.say(t!("A node is being baked already."), now);
            return;
        }
        if self.read_only() || !self.crumbs().is_empty() {
            self.say(t!("Bake the nodes of the graph itself, outside composites."), now);
            return;
        }
        let Some(folder) = self.folder().map(std::path::Path::to_path_buf) else {
            self.say(t!("Save the map first: the baked result is kept beside it."), now);
            return;
        };
        let (c, _) = massif_terrain::compile::compile_in(&self.graph, self.space, self.sim_res, self.env.clone());
        let Some(src) = c.source(id, None) else { return };
        let kind = c.kind(src);
        if kind.planes() != 1 || !kind.is_raster() {
            self.say(t!("Only a relief or a mask can be baked."), now);
            return;
        }
        let spec = c.nodes[src.0].spec;
        let port = spec.outputs.get(src.1 as usize).map_or("height", |o| o.name).to_owned();
        let rel = format!("Massif baked/{id}-{:08x}.{}", c.nodes[src.0].hash as u32, massif_terrain::files::BAKE_EXT);
        let path = folder.join(&rel);
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let engine = massif_terrain::engine::Engine::new(massif_terrain::engine::Settings::default());
            let _ = tx.send(engine.bake(&c, src, 4096, &path, &massif_terrain::engine::never).map(|_| rel));
        });
        self.baking = Some(Baking { node: id.to_owned(), port, rx });
        self.say(crate::i18n::fill(t!("Baking {node}…"), &[("node", &id as &dyn std::fmt::Display)]), now);
    }

    /// Takes a bake that has finished.
    pub(super) fn poll_bake(&mut self, now: f64) {
        let Some(b) = &self.baking else { return };
        let got = match b.rx.try_recv() {
            Ok(r) => r,
            Err(std::sync::mpsc::TryRecvError::Empty) => return,
            Err(_) => Err("the bake stopped".to_owned()),
        };
        let b = self.baking.take().expect("baking");
        match got {
            Ok(rel) => {
                if let Err(e) = self.use_baked(&b.node, &b.port, &rel) {
                    self.say(e, now);
                } else {
                    self.say(crate::i18n::fill(t!("Baked {node}."), &[("node", &b.node as &dyn std::fmt::Display)]), now);
                }
            }
            Err(e) => self.say(e, now),
        }
    }

    /// A Baked node reading `file` in place of node `id`'s output `port`
    /// wherever it fed, beside it; the node itself stays, to bake again.
    pub fn use_baked(&mut self, id: &str, port: &str, file: &str) -> Result<String, String> {
        if !self.graph.nodes.contains_key(id) {
            return Err(t!("The node baked is gone.").to_owned());
        }
        let mut new = format!("{id}_baked");
        let mut k = 2;
        while self.graph.nodes.contains_key(&new) {
            new = format!("{id}_baked_{k}");
            k += 1;
        }
        let mut ops = vec![Op::Add { id: Some(new.clone()), kind: "input.baked".to_owned(), params: BTreeMap::from([("file".to_owned(), serde_json::Value::from(file))]), inputs: BTreeMap::new() }];
        let first = self.graph.nodes.get(id).and_then(|n| massif_terrain::registry::spec(&n.kind)).and_then(|s| s.outputs.first().map(|o| o.name));
        for (to, node) in &self.graph.nodes {
            for (input, from) in &node.inputs {
                let (f, p) = from.split_once('.').unwrap_or((from.as_str(), ""));
                if f == id && (p == port || (p.is_empty() && first == Some(port))) {
                    ops.push(Op::Link { from: new.clone(), to: to.clone(), input: input.clone() });
                }
            }
        }
        self.ops(ops)?;
        let at = self.pos(id);
        self.graph.ui.insert(new.clone(), NodeUi { pos: [at[0] + 40.0, at[1] + 140.0], collapsed: false });
        self.end_edit();
        Ok(new)
    }
}
