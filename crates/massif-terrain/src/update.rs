//! Nodes brought up to the latest version of their type. A released version
//! keeps its results, so a graph keeps the versions it was made with until
//! its author updates a node, or all of them: each then takes the latest
//! version, its settings and inputs carried over by name (those the new
//! version still has), the new ones at their defaults. Its result changes.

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

/// Brings `node` up to date, if a newer version of its type is out: its
/// settings and inputs the new version has are kept, the others dropped.
/// Whether it changed.
pub fn node(node: &mut Node) -> bool {
    let Some(kind) = newer(&node.kind) else { return false };
    let (params, inputs): (Vec<String>, Vec<String>) = match registry::spec(&kind) {
        Some(spec) => (spec.params.iter().map(|p| p.name.to_owned()).collect(), spec.inputs.iter().map(|p| p.name.to_owned()).chain(spec.params.iter().filter(|p| p.drivable).map(|p| format!("@{}", p.name))).collect()),
        None => match crate::lower::component(&Graph::default(), &kind) {
            Some(c) => (c.exposed.iter().map(|e| e.name.clone()).collect(), c.inputs.iter().map(|p| p.name.clone()).chain(c.exposed.iter().map(|e| format!("@{}", e.name))).collect()),
            None => return false,
        },
    };
    node.params.retain(|k, _| params.contains(k));
    node.inputs.retain(|k, _| inputs.contains(k));
    node.kind = kind;
    true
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

/// How many nodes of `graph` (inside its composites included) have a newer
/// version.
pub fn outdated(graph: &Graph) -> usize {
    graph.nodes.values().chain(graph.components.values().flat_map(|c| c.nodes.values())).filter(|n| newer(&n.kind).is_some()).count()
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
}
