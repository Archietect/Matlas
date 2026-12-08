//! Placing a Shape on the viewer: its centre where the pointer clicks (on
//! the 2D picture, or on the 3D relief, the click cast onto the ground),
//! its radius by a handle on its outline, the outline drawn while the node
//! is selected; and its circle fitted to the basin around its centre.

use super::panel::TerrainPanel;
use crate::theme;
use egui::{Align2, Color32, CursorIcon, FontId, Pos2, Rect, Sense, Stroke, Ui, pos2, vec2};
use massif_terrain::params::{Point, Value};

/// The Shape node's type.
pub const SHAPE: &str = "pattern.shape";

/// The selected node, when it is a Shape.
pub fn selected_shape(p: &TerrainPanel) -> Option<String> {
    let id = p.selected.last()?;
    (p.spec(id)?.id == SHAPE).then(|| id.clone())
}

/// A Shape's settings: centre (shares of the terrain's side), radius in
/// blocks, the shape, its sides and its turn (radians).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Placed {
    pub center: [f64; 2],
    pub radius: f64,
    pub shape: &'static str,
    pub sides: f64,
    pub turn: f64,
}

pub fn placed(p: &TerrainPanel, id: &str) -> Option<Placed> {
    let params = super::props::decoded(p, id)?;
    let center = params.points("center").first().map_or([0.5, 0.5], |c| [c.x, c.z]);
    Some(Placed { center, radius: params.num("radius"), shape: params.choice("shape"), sides: params.int("sides") as f64, turn: params.num("angle").to_radians() })
}

/// How far the edge of a shape of radius 1 lies from its centre at angle
/// `theta` (world, from +x toward +z), as the Shape node draws it.
pub fn reach(shape: &str, sides: f64, turn: f64, theta: f64) -> f64 {
    let phi = theta - turn;
    let sector = std::f64::consts::TAU / sides.max(3.0);
    let a = phi.rem_euclid(sector) - sector * 0.5;
    match shape {
        "square" => 1.0 / phi.cos().abs().max(phi.sin().abs()).max(1e-6),
        "polygon" => (sector * 0.5).cos() / a.cos().max(1e-6),
        "star" => 0.5 + 0.5 * (1.0 - (a.abs() / (sector * 0.5)).min(1.0).powf(1.5)),
        _ => 1.0,
    }
}

/// The outline, as shares of the terrain's side (`size` blocks).
pub fn outline(s: &Placed, size: f64, steps: usize) -> Vec<[f64; 2]> {
    (0..=steps)
        .map(|k| {
            let theta = k as f64 / steps as f64 * std::f64::consts::TAU;
            let r = s.radius * reach(s.shape, s.sides, s.turn, theta) / size;
            [s.center[0] + r * theta.cos(), s.center[1] + r * theta.sin()]
        })
        .collect()
}

/// The radius handle: on the outline, along the shape's turn.
fn handle(s: &Placed, size: f64) -> [f64; 2] {
    let r = s.radius * reach(s.shape, s.sides, s.turn, s.turn) / size;
    [s.center[0] + r * s.turn.cos(), s.center[1] + r * s.turn.sin()]
}

/// The radius that puts the handle at `at` (shares).
fn radius_to(s: &Placed, size: f64, at: [f64; 2]) -> f64 {
    let d = (at[0] - s.center[0]).hypot(at[1] - s.center[1]) * size;
    (d / reach(s.shape, s.sides, s.turn, s.turn)).clamp(1.0, 65536.0)
}

pub fn set_center(p: &mut TerrainPanel, id: &str, at: [f64; 2]) {
    let Some(spec) = p.spec(id) else { return };
    let Some(q) = spec.params.iter().find(|q| q.name == "center") else { return };
    let pt = Point { x: at[0].clamp(0.0, 1.0), z: at[1].clamp(0.0, 1.0), values: Vec::new() };
    let j = super::props::encode(q, &Value::Points(vec![pt]));
    p.edit().set(id, "center", j);
}

pub fn set_radius(p: &mut TerrainPanel, id: &str, r: f64) {
    p.edit().set(id, "radius", serde_json::json!(r.round()));
}

/// Where the pointer is, in blocks: what the Centre's fields say.
fn readout(painter: &egui::Painter, pic: Rect, at: [f64; 2], size: f64) {
    let text = format!("x {} · z {}", crate::home::thousands((at[0] * size).round() as i32), crate::home::thousands((at[1] * size).round() as i32));
    let g = painter.layout_no_wrap(text, FontId::proportional(11.0), Color32::WHITE);
    let r = Align2::RIGHT_BOTTOM.anchor_size(pic.right_bottom() + vec2(-10.0, -50.0), g.size() + vec2(14.0, 6.0));
    painter.rect_filled(r, theme::PILL, Color32::from_black_alpha(150));
    painter.galley(r.min + vec2(7.0, 3.0), g, Color32::WHITE);
}

fn hint(painter: &egui::Painter, pic: Rect) {
    let text = t!("Shape: click the terrain to place its centre, drag the handle on its outline for its radius");
    let g = painter.layout_no_wrap(text.to_owned(), FontId::proportional(11.0), Color32::WHITE);
    // Under the quick bar, clear of the legend at the foot.
    let r = Align2::CENTER_TOP.anchor_size(pic.center_top() + vec2(0.0, 46.0), g.size() + vec2(14.0, 6.0));
    painter.rect_filled(r, theme::PILL, Color32::from_black_alpha(150));
    painter.galley(r.min + vec2(7.0, 3.0), g, Color32::WHITE);
}

/// The outline's colour: the accent of the points the viewer edits.
const LINE: Color32 = Color32::from_rgb(255, 160, 40);

fn draw_line(painter: &egui::Painter, pts: &[Pos2]) {
    if pts.len() < 2 {
        return;
    }
    painter.add(egui::Shape::line(pts.to_vec(), Stroke::new(4.0, Color32::from_black_alpha(140))));
    painter.add(egui::Shape::line(pts.to_vec(), Stroke::new(2.0, LINE)));
}

fn knob(ui: &Ui, painter: &egui::Painter, at: Pos2, id: egui::Id, big: bool) -> egui::Response {
    let r = ui.interact(Rect::from_center_size(at, vec2(20.0, 20.0)), id, Sense::drag());
    let hot = r.hovered() || r.dragged();
    painter.circle(at, if hot { 7.5 } else { 6.0 } * if big { 1.0 } else { 0.85 }, LINE, Stroke::new(1.5, Color32::WHITE));
    if hot {
        ui.ctx().set_cursor_icon(if r.dragged() { CursorIcon::Grabbing } else { CursorIcon::Grab });
    }
    r
}

/// The selected Shape over the 2D picture: its outline, its centre and
/// radius handles, a click on the picture placing its centre.
/// `to_screen` and `to_terrain` map shares of the terrain to the picture.
pub fn overlay_2d(p: &mut TerrainPanel, ui: &mut Ui, pic: Rect, to_screen: &dyn Fn(f64, f64) -> Pos2, to_terrain: &dyn Fn(Pos2) -> (f64, f64)) {
    let Some(id) = selected_shape(p) else { return };
    let Some(s) = placed(p, &id) else { return };
    let size = p.space.size as f64;
    let painter = ui.painter_at(pic);
    let line: Vec<Pos2> = outline(&s, size, 160).iter().map(|q| to_screen(q[0], q[1])).collect();
    draw_line(&painter, &line);
    let c = knob(ui, &painter, to_screen(s.center[0], s.center[1]), ui.scope_id().with("shape centre"), true);
    let h = handle(&s, size);
    let r = knob(ui, &painter, to_screen(h[0], h[1]), ui.scope_id().with("shape radius"), false);
    let pointer = |r: &egui::Response| r.interact_pointer_pos().map(to_terrain).map(|(x, z)| [x, z]);
    if c.dragged()
        && let Some(at) = pointer(&c)
    {
        set_center(p, &id, at);
    }
    if r.dragged()
        && let Some(at) = pointer(&r)
    {
        set_radius(p, &id, radius_to(&s, size, at));
    }
    let bg = ui.interact(pic, ui.scope_id().with("terrain viewer"), Sense::click_and_drag());
    if bg.clicked()
        && let Some(at) = pointer(&bg)
    {
        set_center(p, &id, at);
    }
    if let Some(q) = ui.input(|i| i.pointer.hover_pos()).filter(|q| pic.contains(*q)) {
        let (x, z) = to_terrain(q);
        readout(&painter, pic, [x, z], size);
    }
    hint(&painter, pic);
}

/// The selected Shape over the 3D relief: its outline laid on the ground,
/// its handles; a click on the relief places its centre there.
pub fn overlay_3d(p: &mut TerrainPanel, ui: &mut Ui, pic: Rect) {
    let clicked = p.view3d.clicked.take();
    let Some(id) = selected_shape(p) else { return };
    let Some(s) = placed(p, &id) else { return };
    if !p.view3d.has_data() {
        return;
    }
    let size = p.space.size as f64;
    let painter = ui.painter_at(pic);
    // The outline, broken where it goes behind the eye.
    let mut run: Vec<Pos2> = Vec::new();
    for q in outline(&s, size, 192) {
        match p.view3d.project(q[0] as f32, q[1] as f32) {
            Some(at) => run.push(at),
            None => draw_line(&painter, &std::mem::take(&mut run)),
        }
    }
    draw_line(&painter, &run);
    let v = &p.view3d;
    let pick = |q: Pos2| v.pick(q).map(|a| [a[0] as f64, a[1] as f64]);
    let (mut center, mut radius) = (None, None);
    if let Some(at) = v.project(s.center[0] as f32, s.center[1] as f32) {
        let c = knob(ui, &painter, at, ui.scope_id().with("shape centre"), true);
        if c.dragged() {
            center = c.interact_pointer_pos().and_then(pick);
        }
    }
    let h = handle(&s, size);
    if let Some(at) = v.project(h[0] as f32, h[1] as f32) {
        let r = knob(ui, &painter, at, ui.scope_id().with("shape radius"), false);
        if r.dragged() {
            radius = r.interact_pointer_pos().and_then(pick).map(|q| radius_to(&s, size, q));
        }
    }
    if let Some(q) = ui.input(|i| i.pointer.hover_pos()).filter(|q| pic.contains(*q))
        && let Some(at) = pick(q)
    {
        readout(&painter, pic, at, size);
    }
    let center = center.or_else(|| clicked.and_then(pick));
    if let Some(at) = center {
        set_center(p, &id, at);
    }
    if let Some(r) = radius {
        set_radius(p, &id, r);
    }
    hint(&painter, pic);
    let _ = pos2;
}

/// The circle that fills the basin around the Shape's centre: rays cast
/// out from the centre over the Map Output's heights each find the rim
/// (the highest ground before it falls away); the centre moves to the
/// middle of the rim and the radius reaches its nearest part. Its centre
/// (shares) and radius (blocks), or why it found none.
pub fn fit_to_basin(p: &TerrainPanel, id: &str) -> Result<([f64; 2], f64), String> {
    let s = placed(p, id).ok_or_else(|| t!("No such Shape").to_owned())?;
    let engine = p.engine().ok_or_else(|| t!("The terrain is not computed here").to_owned())?;
    let doc = if p.outer.is_empty() { p.graph.clone() } else { p.document() };
    let (c, _) = massif_terrain::compile::compile_in(&doc, p.space, p.sim_res.clamp(256, 1024), p.env.clone());
    let out = c.output("height").ok_or_else(|| t!("Connect the Map Output's Height first").to_owned())?;
    let lod = c.space.lod_for(512);
    let n = c.space.samples(lod) as usize;
    let rect = massif_terrain::space::Rect { x: 0, z: 0, w: n as u32, h: n as u32 };
    let grid = engine.region(&c, out, lod, rect, &|| false).map_err(|e| e.to_string())?;
    let heights = &grid.data[..n * n];
    Ok(fit_in(heights, n, p.space.size as f64, s.center))
}

/// [`fit_to_basin`] over `heights`, `n` samples a side of a terrain `size`
/// blocks a side, from `center` (shares).
pub fn fit_in(heights: &[f32], n: usize, size: f64, center: [f64; 2]) -> ([f64; 2], f64) {
    let at = |u: f64, v: f64| {
        let (i, j) = (((u * n as f64) as isize).clamp(0, n as isize - 1) as usize, ((v * n as f64) as isize).clamp(0, n as isize - 1) as usize);
        heights[j * n + i] as f64
    };
    const RAYS: usize = 96;
    let step = 1.0 / n as f64;
    let rims = |c: [f64; 2]| -> Vec<[f64; 2]> {
        let h0 = at(c[0], c[1]);
        (0..RAYS)
            .map(|k| {
                let a = k as f64 / RAYS as f64 * std::f64::consts::TAU;
                let (dx, dz) = (a.cos(), a.sin());
                let (mut best, mut best_d) = (h0, 0.0);
                let mut d = step;
                while d < 0.5 {
                    let (u, v) = (c[0] + dx * d, c[1] + dz * d);
                    if !(0.0..1.0).contains(&u) || !(0.0..1.0).contains(&v) {
                        break;
                    }
                    let h = at(u, v);
                    if h > best {
                        (best, best_d) = (h, d);
                    } else if best > h0 + 4.0 && h < best - (0.4 * (best - h0)).max(6.0) {
                        break;
                    }
                    d += step;
                }
                [c[0] + dx * best_d, c[1] + dz * best_d]
            })
            .collect()
    };
    let mut c = center;
    for _ in 0..3 {
        let rim = rims(c);
        c = [rim.iter().map(|q| q[0]).sum::<f64>() / RAYS as f64, rim.iter().map(|q| q[1]).sum::<f64>() / RAYS as f64];
    }
    let rim = rims(c);
    let mut d: Vec<f64> = rim.iter().map(|q| (q[0] - c[0]).hypot(q[1] - c[1]) * size).collect();
    d.sort_by(|a, b| a.total_cmp(b));
    // The nearest of the rim, but for a few rays through a notch.
    (c, d[RAYS / 10].max(1.0).round())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A bowl off the middle: the fit moves to its middle and reaches its
    /// rim, whatever side of the floor it starts from.
    #[test]
    fn the_circle_fits_a_bowl() {
        let n = 256;
        let (cx, cz, rim) = (0.4, 0.55, 0.2);
        let heights: Vec<f32> = (0..n * n)
            .map(|k| {
                let (u, v) = ((k % n) as f64 / n as f64, (k / n) as f64 / n as f64);
                let d = (u - cx).hypot(v - cz);
                (if d < rim { 40.0 + 100.0 * (d / rim).powi(4) } else { 140.0 - (d - rim) * 400.0 }) as f32
            })
            .collect();
        for start in [[0.4, 0.55], [0.45, 0.5], [0.33, 0.6]] {
            let (c, r) = fit_in(&heights, n, 2048.0, start);
            assert!((c[0] - cx).abs() < 0.01 && (c[1] - cz).abs() < 0.01, "{c:?} from {start:?}");
            assert!((r - rim * 2048.0).abs() < 2048.0 * 0.015, "{r}");
        }
    }

    /// The outline is the shape's edge: a square's corner is √2 out.
    #[test]
    fn outlines_follow_the_node() {
        assert!((reach("square", 4.0, 0.0, std::f64::consts::FRAC_PI_4) - 2f64.sqrt()).abs() < 1e-9);
        assert!((reach("circle", 4.0, 0.3, 1.0) - 1.0).abs() < 1e-12);
        assert!((reach("polygon", 6.0, 0.0, 0.0) - 1.0).abs() < 1e-9 || reach("polygon", 6.0, 0.0, 0.0) < 1.0);
    }
}
