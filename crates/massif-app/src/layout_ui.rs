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
        Kind::Zone => tr!("Paint the zone on the map; hold Shift to rub it out."),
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

/// The steps of `layout` for village `v` as rows of the well they are
/// drawn in, flat: a hairline above each, a dot of where it stands, its
/// name in its colour's bar, how many or Add at the right; the step in
/// hand highlighted, its notes and what to draw one muted line under it.
/// A row clicked takes its step in hand (again, puts it down).
pub fn step_rows(ui: &mut Ui, step_in_hand: &mut Option<String>, v: &Village, layout: &Layout, water: &dyn Fn(i32, i32) -> bool) -> Vec<Check> {
    let pal = Palette::of(ui);
    let checks = check_on(layout, &v.marks, &v.outline, water);
    for (step, c) in layout.steps.iter().zip(&checks) {
        let on = step_in_hand.as_deref() == Some(step.id.as_str());
        let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 26.0), egui::Sense::click());
        ui.painter().hline(r.x_range().expand(12.0), r.top(), egui::Stroke::new(1.0, pal.border));
        let back = r.expand2(vec2(6.0, -2.0));
        if on {
            ui.painter().rect_filled(back, theme::MIN_RADIUS, pal.accent_soft);
        } else if resp.hovered() {
            ui.painter().rect_filled(back, theme::MIN_RADIUS, crate::widgets::menu_row_fill(ui, false, true));
        }
        let mid = r.center().y;
        let bar = egui::Rect::from_min_max(pos2(r.left() + 10.0, mid - 6.0), pos2(r.left() + 12.0, mid + 6.0));
        ui.painter().rect_filled(bar, 1, color_of(step));
        ui.painter().circle_filled(pos2(r.left() + 22.0, mid), 3.5, state_color(ui, c.state));
        let detail = match (c.state, step.need) {
            (State::Missing, _) => tr!("Required").to_owned(),
            (State::Optional, _) => tr!("Add").to_owned(),
            (State::Done, Need::Default) if c.marks == 0 => tr!("By Massif").to_owned(),
            _ => c.marks.to_string(),
        };
        let detail_color = match c.state {
            State::Missing => pal.danger,
            State::Optional => OPTIONAL,
            State::Off => ui.visuals().warn_fg_color,
            _ => pal.weak,
        };
        let dg = ui.painter().layout_no_wrap(detail, egui::FontId::proportional(11.0), detail_color);
        let dw = dg.size().x;
        ui.painter().galley(pos2(r.right() - 2.0 - dw, mid - dg.size().y / 2.0), dg, detail_color);
        let name = ui.painter().layout_no_wrap(step.name.clone(), egui::FontId::proportional(12.5), pal.text);
        ui.painter().galley(pos2(r.left() + 32.0, mid - name.size().y / 2.0), name, pal.text);
        if resp.clicked() {
            *step_in_hand = if on { None } else { Some(step.id.clone()) };
        }
        // The step in hand: its notes, else what to draw, one muted line.
        if on {
            let line = c.notes.first().map(note_text).unwrap_or_else(|| if step.help.is_empty() { how(step.kind).to_owned() } else { format!("{} {}", step.help, how(step.kind)) });
            let color = if c.notes.is_empty() { pal.weak } else { ui.visuals().warn_fg_color };
            ui.horizontal(|ui| {
                ui.add_space(32.0);
                ui.add(egui::Label::new(egui::RichText::new(line).small().color(color)).wrap());
            });
            ui.add_space(4.0);
        }
    }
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

// ------------------------------------------------------------ the tools --

/// The size in blocks of a zone's painted cells.
pub const CELL: i32 = 4;
/// How near, in blocks, a point clicked joins a road or wall already drawn.
const SNAP: f64 = 5.0;

/// The cells of `CELL` blocks within `r` blocks of `c`.
pub fn disc(c: [f64; 2], r: f64) -> Vec<[i32; 2]> {
    let lo = |v: f64| ((v - r) / CELL as f64).floor() as i32;
    let hi = |v: f64| ((v + r) / CELL as f64).floor() as i32;
    let mut out = Vec::new();
    for x in lo(c[0])..=hi(c[0]) {
        for z in lo(c[1])..=hi(c[1]) {
            let m = [(x * CELL) as f64 + CELL as f64 / 2.0, (z * CELL) as f64 + CELL as f64 / 2.0];
            if (m[0] - c[0]).hypot(m[1] - c[1]) <= r + CELL as f64 * 0.35 {
                out.push([x, z]);
            }
        }
    }
    out
}

/// `p` joined to the roads and walls already drawn: to a point of theirs
/// within [`SNAP`] blocks, else onto one of their lines (a lane meeting a
/// main road), else as it is.
pub fn snap(v: &Village, layout: &Layout, p: [f64; 2]) -> [i32; 2] {
    let lines: Vec<&Vec<[i32; 2]>> = v.marks.iter().filter(|m| layout.step(&m.step).is_some_and(|s| matches!(s.kind, Kind::Road | Kind::Enclosure))).filter_map(|m| if let Shape::Line(l) = &m.shape { Some(l) } else { None }).collect();
    let f = |q: [i32; 2]| [q[0] as f64 + 0.5, q[1] as f64 + 0.5];
    let mut best: Option<(f64, [f64; 2])> = None;
    for q in lines.iter().flat_map(|l| l.iter()) {
        let d = (f(*q)[0] - p[0]).hypot(f(*q)[1] - p[1]);
        if d <= SNAP && best.is_none_or(|b| d < b.0) {
            best = Some((d, f(*q)));
        }
    }
    if best.is_none() {
        for l in &lines {
            for w in l.windows(2) {
                let (a, b) = (f(w[0]), f(w[1]));
                let d = [b[0] - a[0], b[1] - a[1]];
                let len2 = d[0] * d[0] + d[1] * d[1];
                if len2 <= 0.0 {
                    continue;
                }
                let t = (((p[0] - a[0]) * d[0] + (p[1] - a[1]) * d[1]) / len2).clamp(0.0, 1.0);
                let q = [a[0] + d[0] * t, a[1] + d[1] * t];
                let dist = (q[0] - p[0]).hypot(q[1] - p[1]);
                if dist <= SNAP * 0.8 && best.is_none_or(|b| dist < b.0) {
                    best = Some((dist, q));
                }
            }
        }
    }
    let q = best.map_or(p, |b| b.1);
    [q[0].floor() as i32, q[1].floor() as i32]
}

/// Points of a line kept where it turns: those within `tol` blocks of the
/// straight line between their neighbours dropped (Douglas–Peucker), so
/// that a wall clicked round an area runs in clean straight lengths.
pub fn simplify(pts: &[[i32; 2]], tol: f64) -> Vec<[i32; 2]> {
    if pts.len() < 3 {
        return pts.to_vec();
    }
    let f = |q: [i32; 2]| [q[0] as f64, q[1] as f64];
    let (a, b) = (f(pts[0]), f(pts[pts.len() - 1]));
    let mut far = (0.0, 0);
    for (k, q) in pts.iter().enumerate().take(pts.len() - 1).skip(1) {
        let q = f(*q);
        let d = [b[0] - a[0], b[1] - a[1]];
        let len = d[0].hypot(d[1]);
        let dist = if len > 0.0 { ((q[0] - a[0]) * d[1] - (q[1] - a[1]) * d[0]).abs() / len } else { (q[0] - a[0]).hypot(q[1] - a[1]) };
        if dist > far.0 {
            far = (dist, k);
        }
    }
    if far.0 <= tol {
        return vec![pts[0], pts[pts.len() - 1]];
    }
    let mut left = simplify(&pts[..=far.1], tol);
    left.pop();
    left.extend(simplify(&pts[far.1..], tol));
    left
}

/// How far in blocks `p` is from a road, wall or point drawn (a zone's
/// cells are never near).
pub fn distance(shape: &Shape, p: [f64; 2]) -> f64 {
    let f = |q: [i32; 2]| [q[0] as f64 + 0.5, q[1] as f64 + 0.5];
    let d_seg = |a: [f64; 2], b: [f64; 2]| {
        let d = [b[0] - a[0], b[1] - a[1]];
        let len2 = d[0] * d[0] + d[1] * d[1];
        let t = if len2 > 0.0 { (((p[0] - a[0]) * d[0] + (p[1] - a[1]) * d[1]) / len2).clamp(0.0, 1.0) } else { 0.0 };
        (p[0] - a[0] - t * d[0]).hypot(p[1] - a[1] - t * d[1])
    };
    match shape {
        Shape::Line(l) if l.len() >= 2 => l.windows(2).map(|w| d_seg(f(w[0]), f(w[1]))).fold(f64::INFINITY, f64::min),
        Shape::Line(l) => l.first().map_or(f64::INFINITY, |q| d_seg(f(*q), f(*q))),
        Shape::Point(q) => d_seg(f(*q), f(*q)),
        Shape::Cells { .. } => f64::INFINITY,
    }
}

/// Whether mark `k` of village `v` is within `reach` blocks of `p`.
pub fn nearest_mark(v: &Village, k: usize, p: [f64; 2], reach: f64) -> bool {
    v.marks.get(k).is_some_and(|m| distance(&m.shape, p) <= reach)
}

/// The mark of step `step` nearest `p` within `reach` blocks, by index.
pub fn nearest(v: &Village, step: &str, p: [f64; 2], reach: f64) -> Option<usize> {
    v.marks.iter().enumerate().filter(|(_, m)| m.step == step).map(|(k, m)| (k, distance(&m.shape, p))).filter(|(_, d)| *d <= reach).min_by(|a, b| a.1.total_cmp(&b.1)).map(|(k, _)| k)
}

/// Paint (or, `erase`, rub out) `cells` into zone step `step` of village
/// `v`: one mark of cells for the step, cells painted taken from the
/// village's other zones (the last painted wins), marks left empty gone.
pub fn paint(v: &mut Village, layout: &Layout, step: &str, cells: &std::collections::BTreeSet<[i32; 2]>, erase: bool) {
    use massif_core::settlements::Mark;
    let zones: Vec<String> = layout.steps.iter().filter(|s| s.kind == Kind::Zone).map(|s| s.id.clone()).collect();
    for m in v.marks.iter_mut().filter(|m| zones.contains(&m.step)) {
        if let Shape::Cells { size, cells: have } = &mut m.shape
            && *size == CELL
            && erase == (m.step == step)
        {
            have.retain(|c| !cells.contains(c));
        }
    }
    if !erase {
        match v.marks.iter_mut().find(|m| m.step == step && matches!(m.shape, Shape::Cells { size, .. } if size == CELL)) {
            Some(Mark { shape: Shape::Cells { cells: have, .. }, .. }) => {
                let mut all: std::collections::BTreeSet<[i32; 2]> = have.iter().copied().collect();
                all.extend(cells.iter().copied());
                *have = all.into_iter().collect();
            }
            _ => v.marks.push(Mark { step: step.to_owned(), shape: Shape::Cells { size: CELL, cells: cells.iter().copied().collect() } }),
        }
    }
    v.marks.retain(|m| !matches!(&m.shape, Shape::Cells { cells, .. } if cells.is_empty()));
}

/// A line of step `step` ended with `points`: kept as a mark of village
/// `v` if it is one (an enclosure of three points or more, closed and
/// simplified; a road of two or more). Whether it was.
pub fn end_line(v: &mut Village, step: &Step, points: &[[i32; 2]]) -> bool {
    let mut pts: Vec<[i32; 2]> = points.to_vec();
    pts.dedup();
    let pts = match step.kind {
        Kind::Enclosure => {
            if pts.len() >= 3 && pts.first() == pts.last() {
                pts.pop();
            }
            let mut closed = pts.clone();
            if let Some(f) = pts.first() {
                closed.push(*f);
            }
            let mut s = simplify(&closed, 1.5);
            s.pop();
            if s.len() < 3 {
                return false;
            }
            s
        }
        _ => {
            if pts.len() < 2 {
                return false;
            }
            pts
        }
    };
    v.marks.push(massif_core::settlements::Mark { step: step.id.clone(), shape: Shape::Line(pts) });
    true
}

/// A road, wall or point selected, outlined in the accent, its points
/// marked.
pub fn draw_selected(painter: &egui::Painter, screen: &dyn Fn(f64, f64) -> Pos2, shape: &Shape, accent: Color32) {
    let at = |q: [i32; 2]| screen(q[0] as f64 + 0.5, q[1] as f64 + 0.5);
    let shadow = Color32::from_black_alpha(140);
    match shape {
        Shape::Line(l) => {
            let pts: Vec<Pos2> = l.iter().map(|q| at(*q)).collect();
            painter.add(egui::Shape::line(pts.clone(), egui::Stroke::new(7.0, shadow)));
            painter.add(egui::Shape::line(pts.clone(), egui::Stroke::new(3.0, accent)));
            for p in pts {
                painter.circle(p, 4.0, Color32::WHITE, egui::Stroke::new(1.5, accent));
            }
        }
        Shape::Point(q) => {
            painter.circle_stroke(at(*q), 9.0, egui::Stroke::new(4.0, shadow));
            painter.circle_stroke(at(*q), 9.0, egui::Stroke::new(2.0, accent));
        }
        Shape::Cells { .. } => {}
    }
}

/// What the step in hand draws as it is drawn: the road or wall clicked so
/// far (`line`) and on to the pointer, snapped as a click would be; a
/// zone's brush round the pointer, and the cells of the stroke under way
/// (`paint`: whether it rubs out, and the cells).
#[allow(clippy::too_many_arguments)]
pub fn draw_in_hand(painter: &egui::Painter, screen: &dyn Fn(f64, f64) -> Pos2, v: &Village, layout: &Layout, step: &Step, line: &[[i32; 2]], hover: Option<(f64, f64)>, radius: f64, paint: Option<(bool, &std::collections::BTreeSet<[i32; 2]>)>) {
    let c = color_of(step);
    let shadow = Color32::from_black_alpha(110);
    match step.kind {
        Kind::Road | Kind::Enclosure => {
            let mut pts: Vec<Pos2> = line.iter().map(|p| screen(p[0] as f64 + 0.5, p[1] as f64 + 0.5)).collect();
            let next = hover.map(|(x, z)| snap(v, layout, [x, z]));
            if let Some(q) = next {
                let at = screen(q[0] as f64 + 0.5, q[1] as f64 + 0.5);
                painter.circle(at, 4.0, c, egui::Stroke::new(1.0, shadow));
                if !pts.is_empty() {
                    pts.push(at);
                }
            }
            if pts.len() >= 2 {
                painter.add(egui::Shape::line(pts.clone(), egui::Stroke::new(5.0, shadow)));
                painter.add(egui::Shape::dashed_line(&pts, egui::Stroke::new(3.0, c), 8.0, 4.0));
            }
            for p in pts.iter().take(line.len()) {
                painter.circle(*p, 3.5, c, egui::Stroke::new(1.0, shadow));
            }
        }
        Kind::Zone => {
            if let Some((erase, cells)) = paint {
                let fill = if erase { Color32::from_black_alpha(90) } else { c.gamma_multiply(0.45) };
                for cell in cells {
                    let a = screen((cell[0] * CELL) as f64, (cell[1] * CELL) as f64);
                    let b = screen(((cell[0] + 1) * CELL) as f64, ((cell[1] + 1) * CELL) as f64);
                    painter.rect_filled(egui::Rect::from_two_pos(a, b), 0.0, fill);
                }
            }
            if let Some((x, z)) = hover {
                let centre = screen(x, z);
                let r = (screen(x + radius, z).x - centre.x).abs();
                painter.circle_stroke(centre, r, egui::Stroke::new(2.5, shadow));
                painter.circle_stroke(centre, r, egui::Stroke::new(1.5, c));
            }
        }
        Kind::Point => {
            if let Some((x, z)) = hover {
                let q = snap(v, layout, [x, z]);
                let at = screen(q[0] as f64 + 0.5, q[1] as f64 + 0.5);
                painter.circle_stroke(at, 7.0, egui::Stroke::new(2.0, c));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wall_clicked_round_keeps_its_corners() {
        let pts = [[0, 0], [10, 1], [20, 0], [20, 10], [21, 20], [0, 20], [0, 0]];
        assert_eq!(simplify(&pts, 1.5), vec![[0, 0], [20, 0], [21, 20], [0, 20], [0, 0]]);
    }

    #[test]
    fn a_brush_disc_covers_its_radius_in_cells() {
        let cells = disc([50.0, 50.0], 10.0);
        // About π·10² blocks, in cells of 16.
        assert!((18..=30).contains(&cells.len()), "{}", cells.len());
        assert!(cells.contains(&[12, 12]));
        assert!(!cells.contains(&[9, 9]));
    }
}
