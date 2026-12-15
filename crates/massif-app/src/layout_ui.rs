//! The layout of a village from a pack that declares its steps (layout
//! format v1): the checklist in the Village tool's panel, and the marks the
//! user drew for the steps, on the map.

use crate::theme::{self, Icon, Palette};
use egui::{Color32, Pos2, Ui, pos2, vec2};
use massif_core::settlements::{Shape, Village};
use massif_structures::village::layout::{Check, Kind, Layout, Need, Note, State, Step, check_on};

/// A step's colour.
pub fn color_of(step: &Step) -> Color32 {
    Color32::from_rgb(step.color[0], step.color[1], step.color[2])
}

/// The mark of where a step stands.
fn state_icon(state: State) -> Icon {
    match state {
        State::Missing => Icon::CircleAlert,
        State::Off => Icon::TriangleAlert,
        State::Done => Icon::CircleCheck,
        State::Optional => Icon::CirclePlus,
    }
}

/// The blue of an optional step (the accent may be any colour).
const OPTIONAL: Color32 = Color32::from_rgb(86, 152, 232);

/// The colour of where a step stands: red, yellow, green, blue.
fn state_color(ui: &Ui, state: State) -> Color32 {
    let pal = Palette::of(ui);
    match state {
        State::Missing => pal.danger,
        State::Off => ui.visuals().warn_fg_color,
        State::Done => pal.success,
        State::Optional => OPTIONAL,
    }
}

/// A note in the user's language.
pub fn note_text(n: &Note) -> String {
    match n {
        Note::TooFew { have, least } => tr!("{have} drawn, the pack asks for at least {least}", have = *have, least = *least),
        Note::TooMany { have, most } => tr!("{have} drawn, the pack asks for at most {most}", have = *have, most = *most),
        Note::TooClose { gap, least } => tr!("Two are {gap} blocks apart, the pack asks for at least {least}", gap = *gap, least = *least),
        Note::TooShort { have, least } => tr!("One is {have} blocks long, the pack asks for at least {least}", have = *have, least = *least),
        Note::TooLong { have, most } => tr!("One is {have} blocks long, the pack asks for at most {most}", have = *have, most = *most),
        Note::PerMain { have, lo, hi } if hi.is_finite() => tr!("{have} for each main road, the pack asks for {lo} to {hi}", have = format!("{have:.1}"), lo = format!("{lo:.0}"), hi = format!("{hi:.0}")),
        Note::PerMain { have, lo, .. } => tr!("{have} for each main road, the pack asks for at least {lo}", have = format!("{have:.1}"), lo = format!("{lo:.0}")),
        Note::Share { have, lo, hi } => tr!("{have} % of the village, the pack asks for {lo} to {hi} %", have = format!("{:.0}", have * 100.0), lo = format!("{:.0}", lo * 100.0), hi = format!("{:.0}", hi.min(1.0) * 100.0)),
        Note::Outside => tr!("Some of it is out of the village, and is not built").to_owned(),
        Note::Unclosed => tr!("A line of fewer than three points closes nothing").to_owned(),
        Note::OverWater { blocks } => tr!("Crosses {blocks} blocks of water, filled until bridges come", blocks = *blocks),
    }
}

/// What to do with the tool of a step's kind.
pub fn how(kind: Kind) -> &'static str {
    match kind {
        Kind::Road => tr!("Click the points of a road on the map; double-click or press Enter to end it."),
        Kind::Zone => tr!("Paint the zone on the map; hold Alt to rub it out."),
        Kind::Enclosure => tr!("Click round the area to close; double-click or press Enter to close it."),
        Kind::Point => tr!("Click on the map to place it."),
    }
}

/// The checklist of `layout` for village `v`: a row for each step, the
/// one in hand picked by a click (again to put it down). Its checks.
pub fn checklist(ui: &mut Ui, step_in_hand: &mut Option<String>, v: &Village, layout: &Layout, water: &dyn Fn(i32, i32) -> bool) -> Vec<Check> {
    let pal = Palette::of(ui);
    let checks = check_on(layout, &v.marks, &v.outline, water);
    let done = checks.iter().zip(&layout.steps).filter(|(c, s)| c.state == State::Done && s.need != Need::Optional).count();
    let counted = layout.steps.iter().filter(|s| s.need != Need::Optional).count();
    crate::panels::section(ui, Icon::ListChecks, tr!("Layout"));
    crate::panels::hint(ui, &tr!("{done} of {n} steps ready", done, n = counted));
    crate::widgets::well(ui, |ui| {
        for (step, c) in layout.steps.iter().zip(&checks) {
            let on = step_in_hand.as_deref() == Some(step.id.as_str());
            let lines: Vec<(String, Color32)> = if on {
                let mut l: Vec<(String, Color32)> = c.notes.iter().map(|n| (note_text(n), ui.visuals().warn_fg_color)).collect();
                if !step.help.is_empty() {
                    l.push((step.help.clone(), pal.weak));
                }
                l.push((how(step.kind).to_owned(), pal.weak));
                l
            } else {
                c.notes.iter().take(2).map(|n| (note_text(n), ui.visuals().warn_fg_color)).collect()
            };
            // The lines under its name, wrapped to the row, laid out first
            // for the row's height.
            let wrap = (ui.available_width() - 32.0).max(40.0);
            let galleys: Vec<_> = lines.into_iter().map(|(text, color)| ui.painter().layout(text, egui::FontId::proportional(11.0), color, wrap)).collect();
            let h = 24.0 + galleys.iter().map(|g| g.size().y + 1.0).sum::<f32>() + if galleys.is_empty() { 0.0 } else { 4.0 };
            let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), h), egui::Sense::click());
            let back = r.expand2(vec2(6.0, -1.0));
            if on {
                ui.painter().rect(back, theme::MIN_RADIUS, pal.accent_soft, egui::Stroke::new(1.0, pal.accent), egui::StrokeKind::Inside);
            } else if resp.hovered() {
                ui.painter().rect_filled(back, theme::MIN_RADIUS, crate::widgets::menu_row_fill(ui, false, true));
            }
            let mid = r.top() + 12.0;
            // Its own colour, a bar down its left; where it stands, one
            // mark; its name; how many.
            let bar = egui::Rect::from_min_max(pos2(r.left(), r.top() + 5.0), pos2(r.left() + 3.0, r.bottom() - 5.0));
            ui.painter().rect_filled(bar, theme::MIN_RADIUS / 2, color_of(step));
            ui.painter().text(pos2(r.left() + 15.0, mid), egui::Align2::CENTER_CENTER, theme::glyph(state_icon(c.state)), egui::FontId::proportional(13.0), state_color(ui, c.state));
            let detail = match (c.state, step.need) {
                (State::Missing, _) => tr!("Required").to_owned(),
                (State::Optional, _) => tr!("Add").to_owned(),
                (State::Done, Need::Default) if c.marks == 0 => tr!("By Massif").to_owned(),
                _ => c.marks.to_string(),
            };
            let detail_color = match c.state {
                State::Missing => pal.danger,
                State::Optional => OPTIONAL,
                _ => pal.weak,
            };
            let dg = ui.painter().layout_no_wrap(detail, egui::FontId::proportional(11.0), detail_color);
            let dw = dg.size().x;
            ui.painter().galley(pos2(r.right() - 2.0 - dw, mid - dg.size().y / 2.0), dg, detail_color);
            let room = (r.width() - 30.0 - dw - 10.0).max(20.0);
            let name = ui.painter().layout(step.name.clone(), egui::FontId::proportional(12.5), pal.text, room);
            let name = if name.rows.len() > 1 { ui.painter().layout_no_wrap(step.name.chars().take(24).collect::<String>() + "…", egui::FontId::proportional(12.5), pal.text) } else { name };
            ui.painter().galley(pos2(r.left() + 30.0, mid - name.size().y / 2.0), name, pal.text);
            let mut y = r.top() + 22.0;
            for g in galleys {
                let gh = g.size().y + 1.0;
                ui.painter().galley(pos2(r.left() + 30.0, y), g, pal.text);
                y += gh;
            }
            if resp.clicked() {
                *step_in_hand = if on { None } else { Some(step.id.clone()) };
            }
        }
    });
    checks
}

/// The marks of village `v` on the map, each in its step's colour: roads
/// as lines (main ones wider), enclosures closed, zones as tinted cells,
/// points as rings. `hot` is the step in hand, drawn over the others.
pub fn draw_marks(painter: &egui::Painter, screen: &dyn Fn(f64, f64) -> Pos2, v: &Village, layout: &Layout, hot: Option<&str>) {
    let order = |id: &str| (Some(id) == hot) as u8;
    let mut marks: Vec<_> = v.marks.iter().filter_map(|m| Some((m, layout.step(&m.step)?))).collect();
    marks.sort_by_key(|(m, s)| (s.kind != Kind::Zone, order(&m.step)));
    for (m, step) in marks {
        let c = color_of(step);
        let dim = hot.is_some() && hot != Some(step.id.as_str());
        let c = if dim { c.gamma_multiply(0.55) } else { c };
        match &m.shape {
            Shape::Line(ps) => {
                let pts: Vec<Pos2> = ps.iter().map(|p| screen(p[0] as f64 + 0.5, p[1] as f64 + 0.5)).collect();
                let closed = step.kind == Kind::Enclosure && pts.len() >= 3;
                let width = match (step.kind, step.role.as_str()) {
                    (Kind::Road, "main") => 4.0,
                    (Kind::Road, _) => 2.5,
                    _ => 3.0,
                };
                let shadow = Color32::from_black_alpha(110);
                let mut all = pts.clone();
                if closed {
                    all.push(pts[0]);
                }
                painter.add(egui::Shape::line(all.clone(), egui::Stroke::new(width + 2.0, shadow)));
                if step.kind == Kind::Enclosure {
                    painter.add(egui::Shape::dashed_line(&all, egui::Stroke::new(width, c), 9.0, 5.0));
                } else {
                    painter.add(egui::Shape::line(all, egui::Stroke::new(width, c)));
                }
                for p in &pts {
                    painter.circle(*p, 3.0, c, egui::Stroke::new(1.0, shadow));
                }
            }
            Shape::Cells { size, cells } => {
                let fill = c.gamma_multiply(0.35);
                for cell in cells {
                    let a = screen((cell[0] * size) as f64, (cell[1] * size) as f64);
                    let b = screen(((cell[0] + 1) * size) as f64, ((cell[1] + 1) * size) as f64);
                    painter.rect_filled(egui::Rect::from_two_pos(a, b), 0.0, fill);
                }
                // Its edge: the sides of its cells with no cell beside them.
                let set: std::collections::HashSet<[i32; 2]> = cells.iter().copied().collect();
                let stroke = egui::Stroke::new(1.5, c);
                for cell in cells {
                    let [x, z] = *cell;
                    let corner = |dx: i32, dz: i32| screen(((x + dx) * size) as f64, ((z + dz) * size) as f64);
                    for (n, a, b) in [([x, z - 1], (0, 0), (1, 0)), ([x, z + 1], (0, 1), (1, 1)), ([x - 1, z], (0, 0), (0, 1)), ([x + 1, z], (1, 0), (1, 1))] {
                        if !set.contains(&n) {
                            painter.line_segment([corner(a.0, a.1), corner(b.0, b.1)], stroke);
                        }
                    }
                }
            }
            Shape::Point(p) => {
                let at = screen(p[0] as f64 + 0.5, p[1] as f64 + 0.5);
                painter.circle(at, 7.0, c.gamma_multiply(0.5), egui::Stroke::new(2.5, c));
                painter.circle_stroke(at, 8.5, egui::Stroke::new(1.0, Color32::from_black_alpha(110)));
            }
        }
    }
}
