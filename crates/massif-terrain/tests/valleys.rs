//! Glacial valleys, version 2: Depth scours below the lowest ground there
//! was, as fjords are, where version 1 stopped at it.

use massif_terrain::compile::compile;
use massif_terrain::engine::{Engine, never};
use massif_terrain::model::Graph;
use massif_terrain::space::Space;

fn lowest(version: &str, depth: f32) -> f32 {
    let json = format!(
        r#"{{ "terrain": {{ "size": 1024, "seed": 3 }},
  "nodes": {{
    "m": {{ "type": "mountain.alpine", "params": {{ "height": 300, "base": 20, "peak_spacing": 400, "seed": 7 }} }},
    "e": {{ "type": "erosion.stream@3", "inputs": {{ "height": "m.height" }}, "params": {{ "duration": 1.5, "scale": 32, "seed": 5 }} }},
    "ice": {{ "type": "ice.valleys{version}", "inputs": {{ "height": "e.height" }}, "params": {{ "depth": {depth}, "width": 120, "smallest": 200, "seed": 2 }} }},
    "out": {{ "type": "output.map", "inputs": {{ "height": "ice.height" }} }}
  }} }}"#
    );
    let (c, _) = compile(&Graph::from_json(&json).expect("the graph reads"), Space::new(1024), 256);
    let g = Engine::new(Default::default()).whole(&c, c.output("height").unwrap(), 2, &never).unwrap();
    g.data.iter().copied().fold(f32::MAX, f32::min)
}

#[test]
fn depth_scours_below_the_lowest_ground() {
    let (v1_shallow, v1_deep) = (lowest("", 60.0), lowest("", 240.0));
    let (v2_shallow, v2_deep) = (lowest("@2", 60.0), lowest("@2", 240.0));
    eprintln!("lowest ground: version 1 {v1_shallow:.0} / {v1_deep:.0}, version 2 {v2_shallow:.0} / {v2_deep:.0}");
    assert!((v1_shallow - v1_deep).abs() < 1.0, "version 1 stops at the lowest ground, as before");
    assert!(v2_deep < v2_shallow - 60.0, "a deeper Depth scours deeper troughs");
}
