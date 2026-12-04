//! A collapsed caldera's lake: one level, inside its rim, whatever Depth.

use massif_terrain::compile::compile;
use massif_terrain::engine::{Engine, never};
use massif_terrain::model::Graph;
use massif_terrain::space::Space;

/// The levels of the water standing over the ground, rounded to a block,
/// and the floor's highest and lowest under it.
fn lake(depth: f32, lake: f32) -> (Vec<i32>, f32, f32) {
    let json = format!(
        r#"{{ "nodes": {{ "v": {{ "type": "mountain.volcano", "params": {{ "kind": "collapsed", "volcanoes": [{{ "x": 0.5, "z": 0.5, "height": 360, "radius": 3000 }}], "size": 0.3, "base": 64, "crater": 0.36, "crater_depth": {depth}, "gullies": 0.8, "gully_count": 40, "erosion": 0.5, "lake": {lake}, "roughness": 0.7 }} }} }} }}"#
    );
    let g = Graph::from_json(&json).unwrap();
    let (c, _) = compile(&g, Space::new(2048), 256);
    let e = Engine::new(Default::default());
    let h = e.whole(&c, c.source("v", Some("height")).unwrap(), 0, &never).unwrap();
    let w = e.whole(&c, c.source("v", Some("water")).unwrap(), 0, &never).unwrap();
    let mut levels: Vec<i32> = Vec::new();
    let (mut lo, mut hi) = (f32::MAX, f32::MIN);
    for (wv, hv) in w.data.iter().zip(&h.data) {
        if wv > hv {
            levels.push(wv.round() as i32);
            lo = lo.min(*hv);
            hi = hi.max(*hv);
        }
    }
    levels.sort_unstable();
    levels.dedup();
    (levels, lo, hi)
}

#[test]
fn a_collapsed_calderas_lake_is_one_level_whatever_its_depth() {
    for depth in [80.0, 220.0, 320.0] {
        let (levels, lo, hi) = lake(depth, 24.0);
        eprintln!("depth {depth}: levels {levels:?}, floor {lo:.1}–{hi:.1}");
        assert_eq!(levels.len(), 1, "depth {depth}: one level, not {levels:?}");
        assert!(hi - lo < 30.0, "depth {depth}: the floor lies flat under the lake ({lo}–{hi})");
    }
    assert!(lake(220.0, 0.0).0.is_empty(), "no lake at 0");
}
