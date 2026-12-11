//! Nodes brought up to the latest version of their type. A released version
//! keeps its results, so a graph keeps the versions it was made with until
//! its author updates a node, or all of them: each then takes the latest
//! version, its settings and inputs carried over by name (those the new
//! version still has), the new ones at their defaults. Its result changes.
//! A composite Massif ships keeps what it looked like where it can: a
//! setting left at its default, which the new version gives another default
//! but means the same by (the same help), keeps the old default, so that an
//! update never narrows a range nor moves its snow line unasked.

use crate::model::{Graph, Node, is_component_type};
use crate::registry::{self, Family};

/// The type a node of `kind` becomes when brought up to date: the latest
/// version of its node type, or of the composite Massif ships, when newer
/// than its own. A composite of the document has none.
pub fn newer(kind: &str) -> Option<String> {
    let (base, version) = match kind.split_once('@') {
        Some((base, v)) => (base, v.parse::<u16>().ok()?),
        None => (kind, 1),
    };
    if base.starts_with("massif:") {
        let (latest, _) = crate::components::latest(base)?;
        return (latest > version).then(|| format!("{base}@{latest}"));
    }
    if is_component_type(base) {
        return None;
    }
    let spec = registry::latest(base).filter(|s| s.family != Family::Internal)?;
    (spec.version > version).then(|| spec.type_name())
}

/// The names of the settings and of the inputs (a drivable setting's as
/// `@name`) of the type `kind`, a node type's or a composite's.
fn names(kind: &str) -> Option<(Vec<String>, Vec<String>)> {
    match registry::spec(kind) {
        Some(spec) => Some((spec.params.iter().map(|p| p.name.to_owned()).collect(), spec.inputs.iter().map(|p| p.name.to_owned()).chain(spec.params.iter().filter(|p| p.drivable).map(|p| format!("@{}", p.name))).collect())),
        None => crate::lower::component(&Graph::default(), kind).map(|c| (c.exposed.iter().map(|e| e.name.clone()).collect(), c.inputs.iter().map(|p| p.name.clone()).chain(c.exposed.iter().map(|e| format!("@{}", e.name))).collect())),
    }
}

/// The type `node` becomes when brought up to date, if a newer version of
/// its type is out and takes all it is given: a setting set or an input
/// linked that its version has and the new one has not (renamed, or gone)
/// would be lost, so such a node keeps its version, which still works.
pub fn update_of(node: &Node) -> Option<String> {
    let kind = newer(&node.kind)?;
    let (params, inputs) = names(&kind)?;
    if let Some((had, fed)) = names(&node.kind) {
        let lost = node.params.keys().any(|k| had.contains(k) && !params.contains(k)) || node.inputs.keys().any(|k| fed.contains(k) && !inputs.contains(k));
        if lost {
            return None;
        }
    }
    Some(kind)
}

/// Brings `node` up to date, if [`update_of`] has a type for it: its
/// settings and inputs are kept (those its version did not know either
/// dropped). Whether it changed.
pub fn node(node: &mut Node) -> bool {
    let Some(kind) = update_of(node) else { return false };
    let Some((params, inputs)) = names(&kind) else { return false };
    node.params.retain(|k, _| params.contains(k));
    node.inputs.retain(|k, _| inputs.contains(k));
    for (name, old) in kept_defaults(&node.kind, &kind) {
        node.params.entry(name).or_insert(old);
    }
    node.kind = kind;
    true
}

/// The settings of Massif's composite `from` that `to` gives another
/// default though it means them the same (their help unchanged), with
/// their defaults in `from`: what a node left at them keeps.
fn kept_defaults(from: &str, to: &str) -> Vec<(String, serde_json::Value)> {
    let version = |k: &str| k.split_once('@').map_or(Some(1), |(_, v)| v.parse::<u16>().ok());
    let base = from.split('@').next().unwrap_or(from);
    let (Some(a), Some(b)) = (version(from), version(to)) else { return Vec::new() };
    let (Some(old), Some(new)) = (crate::components::builtin(base, a), crate::components::builtin(base, b)) else { return Vec::new() };
    old.exposed
        .iter()
        .filter_map(|e| {
            let n = new.exposed.iter().find(|n| n.name == e.name)?;
            if n.help != e.help || n.default == e.default {
                return None;
            }
            Some((e.name.clone(), e.default.clone()?))
        })
        .collect()
}

/// Brings every node of `graph` up to date, those inside the composites of
/// the document too. How many changed.
pub fn all(graph: &mut Graph) -> usize {
    let mut changed = 0;
    for n in graph.nodes.values_mut().chain(graph.components.values_mut().flat_map(|c| c.nodes.values_mut())) {
        changed += node(n) as usize;
    }
    changed
}

/// How many nodes of `graph` (inside its composites included) can be
/// brought up to date.
pub fn outdated(graph: &Graph) -> usize {
    graph.nodes.values().chain(graph.components.values().flat_map(|c| c.nodes.values())).filter(|n| update_of(n).is_some()).count()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn latest(id: &str) -> String {
        registry::latest(id).unwrap().type_name()
    }

    #[test]
    fn an_old_node_takes_the_latest_version_and_keeps_its_settings() {
        let mut g = Graph::from_json(r#"{ "nodes": { "m": { "type": "mountain.single" }, "sat": { "type": "color.satmap", "inputs": { "height": "m", "gone": "m" }, "params": { "palette": "olive", "follow": 0.4, "unknown": 3 } } } }"#).unwrap();
        assert_eq!(newer("color.satmap"), Some(latest("color.satmap")));
        assert_eq!(newer(&latest("color.satmap")), None);
        assert!(node(g.nodes.get_mut("sat").unwrap()));
        let sat = &g.nodes["sat"];
        assert_eq!(sat.kind, latest("color.satmap"));
        assert_eq!(sat.params.get("palette").and_then(|v| v.as_str()), Some("olive"));
        assert_eq!(sat.params.get("follow").and_then(|v| v.as_f64()), Some(0.4));
        assert!(!sat.params.contains_key("unknown") && !sat.inputs.contains_key("gone"));
        assert_eq!(sat.inputs.get("height").map(String::as_str), Some("m"));
        assert!(!node(g.nodes.get_mut("sat").unwrap()), "already the latest");
    }

    /// Alpine Range 4 is narrower by default than 3 (Width 900 blocks
    /// against 2,600): a range updated keeps the width it had, and its snow
    /// line, but takes 4's Mountain height, which means another thing.
    #[test]
    fn an_updated_composite_keeps_its_footprint() {
        let mut n = Node::new("massif:alpine-range@3");
        assert!(node(&mut n));
        assert_eq!(n.params.get("width").and_then(|v| v.as_f64()), Some(2600.0), "{:?}", n.params);
        assert_eq!(n.params.get("snowline").and_then(|v| v.as_f64()), Some(210.0));
        assert!(!n.params.contains_key("height"), "the height's meaning changed: 4's default");
        let mut set = Node::new("massif:alpine-range@3");
        set.params.insert("width".into(), serde_json::json!(1500));
        assert!(node(&mut set));
        assert_eq!(set.params.get("width").and_then(|v| v.as_f64()), Some(1500.0), "a width set stays");
    }

    #[test]
    fn all_goes_into_the_document_s_composites_and_massif_s() {
        let mut g = Graph::from_json(r#"{ "nodes": { "r": { "type": "massif:alpine-range" }, "c": { "type": "project:mine" } },
            "components": { "project:mine": { "label": "Mine", "outputs": [{ "name": "height", "from": "e" }], "nodes": { "e": { "type": "erosion.stream" } } } } }"#)
        .unwrap();
        let before = outdated(&g);
        assert!(before >= 2, "{before}");
        assert_eq!(all(&mut g), before);
        assert_eq!(outdated(&g), 0);
        assert_eq!(g.nodes["r"].kind, format!("massif:alpine-range@{}", crate::components::latest("massif:alpine-range").unwrap().0));
        assert_eq!(g.nodes["c"].kind, "project:mine", "the document's own composite has no versions");
        assert_eq!(g.components["project:mine"].nodes["e"].kind, latest("erosion.stream"));
    }

    /// A node whose new version renamed what it is given keeps its version:
    /// Terrain layers 2 has no Terrain 1 to 6, so a graph of before, the
    /// Alpine template's, would lose its terrains (and Combine its inputs).
    #[test]
    fn a_node_that_would_lose_a_setting_keeps_its_version() {
        let mut layers = Node::new("terrain.layers");
        layers.params.insert("terrain_1".into(), serde_json::json!("Grass"));
        if newer("terrain.layers").is_some_and(|k| names(&k).is_some_and(|(p, _)| !p.iter().any(|p| p == "terrain_1"))) {
            assert_eq!(update_of(&layers), None);
            assert!(!node(&mut layers));
            assert_eq!(layers.kind, "terrain.layers");
        }
        // Unset, nothing is lost: it takes the latest.
        assert!(update_of(&Node::new("terrain.layers")).is_some() == newer("terrain.layers").is_some());
    }

    /// The Alpine template converted (as a sample is made) then brought up
    /// to date keeps its relief.
    #[test]
    fn the_alpine_template_keeps_its_relief() {
        let reg = massif_core::registry::Registry::vanilla();
        let old = massif_core::graph::Template::Alpine.graph(&reg, 62.0, 2048.0);
        let name = |_: u16| "Grass".to_owned();
        let (mut g, _) = crate::migrate::from_v1(&old, &crate::migrate::World { side: 2048, sea_level: 62.0, terrain_name: &name });
        all(&mut g);
        let (c, _) = crate::compile::compile(&g, crate::space::Space::new(2048), 256);
        let e = crate::engine::Engine::new(Default::default());
        let (_, out) = crate::world::outputs_in(&e, &c, 4, crate::space::Rect::new(0, 0, 128, 128), &|| false).unwrap();
        let h = out.heights.unwrap();
        let (lo, hi) = h.data.iter().fold((f32::MAX, f32::MIN), |(a, b), &v| (a.min(v), b.max(v)));
        assert!(hi - lo > 50.0, "relief {lo}..{hi}");
    }
}
