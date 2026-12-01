//! Nodes whose inputs grow as they are connected (1.3): Blend, Mix colours,
//! Terrain layers, Merge cave layers and Combine volumes take A, B, C… with
//! a setting of their own per input, while graphs made with their first
//! versions load and compute as before.

use massif_terrain::compile::{Compiled, compile, compile_in};
use massif_terrain::engine::{Engine, Settings, never};
use massif_terrain::format::{Op, apply};
use massif_terrain::kernel::{Env, Grid};
use massif_terrain::model::Graph;
use massif_terrain::registry;
use massif_terrain::space::{Rect, Space};
use std::sync::Arc;

fn compiled(json: &str) -> Compiled {
    let g = Graph::from_json(json).unwrap();
    let (c, diags) = compile(&g, Space::new(1024), 256);
    assert!(diags.is_empty(), "{diags:?}");
    c
}

fn grid(c: &Compiled, id: &str) -> Grid {
    Engine::new(Settings::default()).region(c, c.source(id, None).unwrap(), 2, Rect::new(0, 0, 256, 256), &never).unwrap()
}

const SOURCES: &str = r#""a": { "type": "noise.fbm", "params": { "seed": 1, "scale": 300 } },
    "b": { "type": "noise.fbm", "params": { "seed": 2, "scale": 500 } },
    "c": { "type": "noise.fbm", "params": { "seed": 3, "scale": 700 } },
    "m": { "type": "pattern.gradient" }"#;

#[test]
fn every_numbered_node_grows_in_its_latest_version() {
    for id in ["combine.blend", "color.mix", "terrain.layers", "caves.merge", "volume.combine"] {
        let latest = registry::latest(id).unwrap();
        assert!(latest.version >= 2 && latest.grows(), "{id}");
        // The first version is kept for the graphs made with it.
        let first = registry::spec(id).unwrap();
        assert_eq!(first.version, 1, "{id}");
        assert!(!first.grows(), "{id}");
    }
    // No node of the library has inputs numbered by hand any more.
    for s in registry::all().iter().filter(|s| registry::latest(s.id).is_some_and(|l| l.version == s.version)) {
        assert!(!s.inputs.iter().any(|i| i.name.ends_with(|c: char| c.is_ascii_digit())), "{} numbers its inputs", s.type_name());
    }
}

#[test]
fn blend_2_matches_blend_1_and_takes_more() {
    let json = format!(
        r#"{{ "nodes": {{ {SOURCES},
        "old": {{ "type": "combine.blend", "params": {{ "mode": "max", "strength": 0.7 }}, "inputs": {{ "a": "a", "b": "b", "mask": "m" }} }},
        "new": {{ "type": "combine.blend@2", "params": {{ "mode": "max", "strength": 0.7 }}, "inputs": {{ "in.1": "a", "in.2": "b", "mask.2": "m" }} }},
        "three": {{ "type": "combine.blend@2", "params": {{ "mode": "max", "mode.3": "subtract" }}, "inputs": {{ "in.1": "a", "in.2": "b", "in.3": "c", "mask.3": "m" }} }} }} }}"#
    );
    let c = compiled(&json);
    let (old, new, three) = (grid(&c, "old"), grid(&c, "new"), grid(&c, "three"));
    let (a, b, cc, m) = (grid(&c, "a"), grid(&c, "b"), grid(&c, "c"), grid(&c, "m"));
    for k in 0..old.data.len() {
        assert!((old.data[k] - new.data[k]).abs() < 1e-3, "at {k}: {} vs {}", old.data[k], new.data[k]);
        // B by the node's Max, then C by its own Subtract through its mask.
        let ab = a.data[k].max(b.data[k]);
        let w = m.data[k].clamp(0.0, 1.0);
        let want = ab + ((ab - cc.data[k]) - ab) * w;
        assert!((three.data[k] - want).abs() < 1e-2, "three at {k}: {} vs {want}", three.data[k]);
    }
}

#[test]
fn a_blend_1_graph_loads_unchanged() {
    // As a map of 1.2 holds it: written back the same, its hash the same
    // whatever the new versions next to it.
    let json = format!(r#"{{ "nodes": {{ {SOURCES}, "old": {{ "type": "combine.blend", "params": {{ "mode": "add" }}, "inputs": {{ "a": "a", "b": "b" }} }} }} }}"#);
    let g = Graph::from_json(&json).unwrap();
    let again = Graph::from_json(&g.to_json()).unwrap();
    assert_eq!(g, again);
    assert_eq!(g.nodes["old"].kind, "combine.blend");
    let (c, diags) = compile(&g, Space::new(1024), 256);
    assert!(diags.is_empty(), "{diags:?}");
    let (a, b, old) = (grid(&c, "a"), grid(&c, "b"), grid(&c, "old"));
    assert!(old.data.iter().zip(a.data.iter().zip(&b.data)).all(|(o, (a, b))| (o - (a + b)).abs() < 1e-3));
}

#[test]
fn settings_per_input_are_checked_written_and_hashed() {
    let json = format!(r#"{{ "nodes": {{ {SOURCES}, "n": {{ "type": "combine.blend@2", "inputs": {{ "in.1": "a", "in.2": "b" }} }} }} }}"#);
    let mut g = Graph::from_json(&json).unwrap();
    let before = compile(&g, Space::new(1024), 256).0;
    let h0 = before.nodes[before.node("n").unwrap()].hash;
    // Set through the editing steps, as the panel does.
    apply(&mut g, &Op::Set { node: "n".into(), param: "mode.2".into(), value: "min".into() }).unwrap();
    assert!(apply(&mut g, &Op::Set { node: "n".into(), param: "nope.2".into(), value: "min".into() }).is_err());
    let (c, diags) = compile(&g, Space::new(1024), 256);
    assert!(diags.is_empty(), "{diags:?}");
    let n = &c.nodes[c.node("n").unwrap()];
    assert_ne!(n.hash, h0, "the input's mode changes the result");
    assert_eq!(n.params.grown_choice(1, "mode"), "min");
    assert_eq!(n.params.grown_choice(0, "mode"), "node");
    assert_eq!(n.params.to_json()["mode.2"], "min");
    // A wrong value is said, and the default kept.
    let bad = format!(r#"{{ "nodes": {{ {SOURCES}, "n": {{ "type": "combine.blend@2", "params": {{ "mode.2": "sideways" }}, "inputs": {{ "in.1": "a", "in.2": "b" }} }} }} }}"#);
    let (_, diags) = compile(&Graph::from_json(&bad).unwrap(), Space::new(1024), 256);
    assert!(diags.iter().any(|d| d.to_string().contains("sideways")), "{diags:?}");
    // Its result: the lower of A and B.
    let (a, b, out) = (grid(&c, "a"), grid(&c, "b"), grid(&c, "n"));
    assert!(out.data.iter().zip(a.data.iter().zip(&b.data)).all(|(o, (a, b))| (o - a.min(*b)).abs() < 1e-3));
}

#[test]
fn an_older_node_keeps_its_hash() {
    // Nodes without settings per input hash their settings as they always
    // did, whatever inputs they grew.
    use std::hash::Hasher;
    let json = format!(r#"{{ "nodes": {{ {SOURCES}, "n": {{ "type": "combine.layers", "inputs": {{ "in.1": "a", "in.2": "b" }} }} }} }}"#);
    let c = compiled(&json);
    let p = &c.nodes[c.node("n").unwrap()].params;
    let (mut grown, mut plain) = (std::collections::hash_map::DefaultHasher::new(), std::collections::hash_map::DefaultHasher::new());
    p.hash_into(&mut grown);
    massif_terrain::params::Params::defaults(p.spec(), "n").hash_into(&mut plain);
    assert_eq!(grown.finish(), plain.finish());
}

/// A world with a few terrains: their place in the list, plus one.
struct Terrains;

impl Env for Terrains {
    fn terrain_id(&self, name: &str) -> Option<u16> {
        ["grass", "rock", "sand", "snow", "gravel"].iter().position(|n| n.eq_ignore_ascii_case(name)).map(|i| i as u16 + 1)
    }
}

#[test]
fn terrain_layers_2_lays_as_many_as_connected() {
    let json = r#"{ "nodes": {
        "left": { "type": "pattern.gradient", "params": { "ends": [[0, 0.5], [1, 0.5]], "profile": [[0, 1], [0.5, 1], [0.5001, 0], [1, 0]] } },
        "all": { "type": "pattern.constant", "params": { "value": 1 } },
        "none": { "type": "pattern.constant", "params": { "value": 0 } },
        "old": { "type": "terrain.layers", "inputs": { "mask_1": "left", "mask_2": "all" }, "params": { "terrain_1": "Rock", "terrain_2": "Sand", "dither": 0 } },
        "new": { "type": "terrain.layers@2", "inputs": { "layer.1": "left", "layer.2": "all" }, "params": { "terrain.1": "Rock", "terrain.2": "Sand", "dither": 0 } },
        "eight": { "type": "terrain.layers@2", "inputs": { "layer.1": "all", "layer.2": "none", "layer.3": "none", "layer.4": "none", "layer.5": "none", "layer.6": "none", "layer.7": "left", "layer.8": "none" }, "params": { "terrain.7": "Gravel", "dither": 0 } }
    } }"#;
    let (c, diags) = compile_in(&Graph::from_json(json).unwrap(), Space::new(1024), 256, Arc::new(Terrains));
    assert!(diags.is_empty(), "{diags:?}");
    let (old, new, eight) = (grid(&c, "old"), grid(&c, "new"), grid(&c, "eight"));
    assert_eq!(old.data, new.data);
    // A seventh layer: gravel on the left, the first layer's default (rock)
    // on the right.
    assert_eq!(eight.at(10, 10), 5.0);
    assert_eq!(eight.at(240, 10), 2.0);
}

#[test]
fn a_sample_graph_of_each_grows() {
    // The catalogue's example of each node compiles, with two inputs grown.
    for id in ["combine.blend", "color.mix", "terrain.layers", "caves.merge", "volume.combine"] {
        let spec = registry::latest(id).unwrap();
        let g = massif_terrain::format::example(spec);
        let (_, diags) = compile(&g, Space::new(1024), 256);
        assert!(diags.iter().all(|d| d.severity != massif_terrain::compile::Severity::Error), "{id}: {diags:?}");
    }
}

#[test]
fn blend_in_massifscript() {
    use massif_terrain::mscript;
    // Its inputs in order, a setting of one by its number; `mask:` and the
    // letters as Blend's first version took them.
    let src = "a = FractalNoise(seed: 1);\nb = FractalNoise(seed: 2);\nc = FractalNoise(seed: 3);\nm = Gradient();\nall = Max(a, b, c, `mask.3`: m, `mode.3`: \"subtract\");\nold = Add(a: a, b: b, mask: m);\noutput height = all;\n";
    let out = mscript::compile(src, &mut mscript::NoImports);
    assert!(out.ok(), "{:?}", out.errors);
    let g = out.graph.unwrap();
    let n = &g.nodes["all"];
    assert_eq!(n.kind, "combine.blend@2");
    assert_eq!((n.inputs["in.1"].as_str(), n.inputs["in.3"].as_str(), n.inputs["mask.3"].as_str()), ("a", "c", "m"));
    assert_eq!(n.params["mode.3"], "subtract");
    let old = &g.nodes["old"];
    assert_eq!((old.inputs["in.1"].as_str(), old.inputs["in.2"].as_str(), old.inputs["mask.2"].as_str()), ("a", "b", "m"));
    // Written back and read again, the same.
    let text = mscript::decompile(&g, None);
    let again = mscript::compile(&text, &mut mscript::NoImports);
    assert!(again.ok(), "{text}\n{:?}", again.errors);
    let again = again.graph.unwrap();
    assert_eq!((&again.nodes["all"].inputs, &again.nodes["all"].params), (&n.inputs, &n.params));
}
