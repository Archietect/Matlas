//! The pictures of the Workshop's covers that Massif renders itself, on the
//! covers' thread: a brush as a topographic map, its contour lines more
//! opaque the higher they are; a map as a diorama of its terrain; a tree or a
//! structure in three-quarter view, as a studio shot of its blocks. Each is
//! an image with a clear background, drawn on the card's right and kept in
//! the packages folder's `covers/` (see `workshop_cover`).

use egui::Color32;
use image::{Rgba, RgbaImage};
use massif_core::objects::ObjectDef;

/// How much larger than the result the renders are drawn: their edges
/// come out smooth when it is scaled down.
const SUPER: u32 = 2;

// ------------------------------------------------------------- brushes

/// A brush as a topographic map, `side` pixels: its heights (`h`, `n × n`,
/// any range) cut in ten levels, each level's area filled in `colour` a
/// little more opaque than the one below and drawn round with a line that
/// is too, the highest white.
pub fn topographic(h: &[f32], n: usize, side: u32, colour: Color32) -> RgbaImage {
    let max = h.iter().copied().fold(0.0f32, f32::max).max(1e-6);
    let levels = 10.0f32;
    // The brush a little inside the square, sampled smoothly.
    let inner = side as f32 * 0.9;
    let off = (side as f32 - inner) / 2.0;
    let at = |x: f32, y: f32| -> f32 {
        let (u, v) = ((x - off) / inner * n as f32 - 0.5, (y - off) / inner * n as f32 - 0.5);
        if u < -0.5 || v < -0.5 || u > n as f32 - 0.5 || v > n as f32 - 0.5 {
            return 0.0;
        }
        let (x0, y0) = (u.floor().max(0.0) as usize, v.floor().max(0.0) as usize);
        let (x1, y1) = ((x0 + 1).min(n - 1), (y0 + 1).min(n - 1));
        let (fx, fy) = ((u - x0 as f32).clamp(0.0, 1.0), (v - y0 as f32).clamp(0.0, 1.0));
        let g = |x: usize, y: usize| h[y * n + x] / max;
        let top = g(x0, y0) * (1.0 - fx) + g(x1, y0) * fx;
        let bottom = g(x0, y1) * (1.0 - fx) + g(x1, y1) * fx;
        top * (1.0 - fy) + bottom * fy
    };
    let c = [colour.r() as f32, colour.g() as f32, colour.b() as f32];
    let width = (side as f32 / 300.0).max(1.0);
    RgbaImage::from_fn(side, side, |x, y| {
        let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
        let v = at(fx, fy);
        // How far the pixel is from the nearest contour, in pixels.
        let (gx, gy) = ((at(fx + 1.0, fy) - at(fx - 1.0, fy)) * 0.5, (at(fx, fy + 1.0) - at(fx, fy - 1.0)) * 0.5);
        let grad = (gx * gx + gy * gy).sqrt() * levels;
        // The foot of the brush is its first contour.
        let l = v * levels + 0.92;
        let band = l.floor();
        let frac = l - band;
        let dist = frac.min(1.0 - frac) / grad.max(1e-5);
        let line = (1.0 - (dist - width * 0.5).max(0.0)).clamp(0.0, 1.0);
        if v <= 0.0 && line <= 0.0 {
            return Rgba([0, 0, 0, 0]);
        }
        let t = ((band - 0.0) / levels).clamp(0.0, 1.0);
        // The fill: clear at the foot, more and more opaque up the brush.
        let fill = if v > 0.0 { 0.06 + 0.5 * t * t } else { 0.0 };
        // The lines: the colour at the foot, white near the top.
        let line_a = line * (0.45 + 0.55 * t);
        let line_c: Vec<f32> = c.iter().map(|&k| k + (255.0 - k) * (t * t)).collect();
        let a = line_a + fill * (1.0 - line_a);
        if a <= 0.0 {
            return Rgba([0, 0, 0, 0]);
        }
        let px: Vec<u8> = (0..3).map(|k| ((line_c[k] * line_a + c[k] * fill * (1.0 - line_a)) / a).clamp(0.0, 255.0) as u8).collect();
        Rgba([px[0], px[1], px[2], (a * 255.0) as u8])
    })
}

/// A brush image's heights, `n × n`, read at their full 16 bits: a
/// picture with a clear ground reads its opacity, one with a light ground
/// is a dark brush.
pub fn brush_heights(img: &image::DynamicImage, n: u32) -> Vec<f32> {
    let small = img.resize_exact(n, n, image::imageops::FilterType::Triangle);
    if small.color().has_alpha() && small.to_rgba8().pixels().any(|p| p[3] < 250) {
        return small.to_rgba16().pixels().map(|p| p[3] as f32 / 65535.0 * (0.2126 * p[0] as f32 + 0.7152 * p[1] as f32 + 0.0722 * p[2] as f32) / 65535.0).collect();
    }
    let g = small.to_luma16();
    let v: Vec<f32> = g.pixels().map(|p| p[0] as f32 / 65535.0).collect();
    let corners = [0, n as usize - 1, (n as usize - 1) * n as usize, n as usize * n as usize - 1].iter().map(|&i| v[i]).sum::<f32>() / 4.0;
    if corners > 0.5 { v.iter().map(|&x| (corners - x).max(0.0)).collect() } else { v.iter().map(|&x| (x - corners).max(0.0)).collect() }
}

// ------------------------------------------------------------- the canvas

/// A picture being drawn, larger than the result, its pixels' colour and
/// opacity.
struct Canvas {
    w: usize,
    h: usize,
    px: Vec<[f32; 4]>,
}

impl Canvas {
    fn new(w: usize, h: usize) -> Self {
        Canvas { w, h, px: vec![[0.0; 4]; w * h] }
    }

    /// Fill the convex polygon `q` in `c`, over what is there.
    fn poly(&mut self, q: &[[f32; 2]], c: [f32; 3]) {
        let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
        for p in q {
            x0 = x0.min(p[0]);
            y0 = y0.min(p[1]);
            x1 = x1.max(p[0]);
            y1 = y1.max(p[1]);
        }
        let (xa, ya) = (x0.floor().max(0.0) as usize, y0.floor().max(0.0) as usize);
        let (xb, yb) = ((x1.ceil() as usize).min(self.w), (y1.ceil() as usize).min(self.h));
        let n = q.len();
        // The polygon's winding, for the inside test.
        let area: f32 = (0..n).map(|i| q[i][0] * q[(i + 1) % n][1] - q[(i + 1) % n][0] * q[i][1]).sum();
        let sign = if area < 0.0 { -1.0 } else { 1.0 };
        for y in ya..yb {
            for x in xa..xb {
                let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                let inside = (0..n).all(|i| {
                    let (a, b) = (q[i], q[(i + 1) % n]);
                    sign * ((b[0] - a[0]) * (py - a[1]) - (b[1] - a[1]) * (px - a[0])) >= 0.0
                });
                if inside {
                    self.px[y * self.w + x] = [c[0], c[1], c[2], 1.0];
                }
            }
        }
    }

    /// A soft shadow on the ground under the object: an ellipse fading out.
    fn shadow(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, strength: f32) {
        let (xa, xb) = (((cx - rx).max(0.0)) as usize, ((cx + rx) as usize).min(self.w));
        let (ya, yb) = (((cy - ry).max(0.0)) as usize, ((cy + ry) as usize).min(self.h));
        for y in ya..yb {
            for x in xa..xb {
                let (u, v) = ((x as f32 + 0.5 - cx) / rx, (y as f32 + 0.5 - cy) / ry);
                let d = (u * u + v * v).sqrt();
                if d < 1.0 {
                    let a = strength * (1.0 - d).powf(1.6);
                    let p = &mut self.px[y * self.w + x];
                    p[3] = a + p[3] * (1.0 - a);
                }
            }
        }
    }

    /// The picture, `SUPER` times smaller.
    fn finish(self) -> RgbaImage {
        let (w, h) = ((self.w as u32 / SUPER).max(1), (self.h as u32 / SUPER).max(1));
        RgbaImage::from_fn(w, h, |x, y| {
            let mut sum = [0.0f32; 4];
            for dy in 0..SUPER {
                for dx in 0..SUPER {
                    let p = self.px[(y * SUPER + dy) as usize * self.w + (x * SUPER + dx) as usize];
                    for k in 0..3 {
                        sum[k] += p[k] * p[3];
                    }
                    sum[3] += p[3];
                }
            }
            let n = (SUPER * SUPER) as f32;
            if sum[3] <= 0.0 {
                return Rgba([0, 0, 0, 0]);
            }
            Rgba([(sum[0] / sum[3]) as u8, (sum[1] / sum[3]) as u8, (sum[2] / sum[3]) as u8, (sum[3] / n * 255.0).round() as u8])
        })
    }
}

/// A box of the scene: its corner, its far corner, its colour, which of
/// its three seen faces (top, east, south) to draw, and when to draw it.
struct Prism {
    min: [f32; 3],
    max: [f32; 3],
    colour: [f32; 3],
    /// The top's light, 0 to 1 (a map's slopes); the sides take theirs
    /// from their side.
    light: f32,
    faces: [bool; 3],
    order: f32,
}

/// The three-quarter view: east and south faces seen, the top lit.
fn iso(p: [f32; 3]) -> [f32; 2] {
    [(p[0] - p[2]) * 0.866, (p[0] + p[2]) * 0.5 - p[1]]
}

/// Render the prisms on a canvas of `side × side` (in the result's pixels),
/// fitted with a margin, a soft shadow under them when `shadow`.
fn render(mut prisms: Vec<Prism>, side: u32, shadow: bool) -> RgbaImage {
    let s = (side * SUPER) as usize;
    let mut canvas = Canvas::new(s, s);
    if prisms.is_empty() {
        return canvas.finish();
    }
    prisms.sort_by(|a, b| a.order.total_cmp(&b.order));
    let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
    let (mut lo, mut hi) = ([f32::MAX; 3], [f32::MIN; 3]);
    for p in &prisms {
        for k in 0..3 {
            lo[k] = lo[k].min(p.min[k]);
            hi[k] = hi[k].max(p.max[k]);
        }
    }
    for &x in &[lo[0], hi[0]] {
        for &y in &[lo[1], hi[1]] {
            for &z in &[lo[2], hi[2]] {
                let q = iso([x, y, z]);
                x0 = x0.min(q[0]);
                y0 = y0.min(q[1]);
                x1 = x1.max(q[0]);
                y1 = y1.max(q[1]);
            }
        }
    }
    let margin = s as f32 * 0.06;
    let scale = ((s as f32 - 2.0 * margin) / (x1 - x0)).min((s as f32 - 2.0 * margin) / (y1 - y0));
    let (ox, oy) = ((s as f32 - (x1 - x0) * scale) / 2.0 - x0 * scale, (s as f32 - (y1 - y0) * scale) / 2.0 - y0 * scale);
    let at = |p: [f32; 3]| {
        let q = iso(p);
        [q[0] * scale + ox, q[1] * scale + oy]
    };
    if shadow {
        let foot = at([(lo[0] + hi[0]) / 2.0, lo[1], (lo[2] + hi[2]) / 2.0]);
        let r = ((hi[0] - lo[0]).max(hi[2] - lo[2]) * 0.866 * scale * 0.85).max(s as f32 * 0.12);
        canvas.shadow(foot[0], foot[1], r, r * 0.45, 0.55);
    }
    for p in &prisms {
        let ([ax, ay, az], [bx, by, bz]) = (p.min, p.max);
        let shade = |k: f32| [p.colour[0] * k, p.colour[1] * k, p.colour[2] * k];
        if p.faces[1] {
            canvas.poly(&[at([bx, ay, az]), at([bx, by, az]), at([bx, by, bz]), at([bx, ay, bz])], shade(0.62));
        }
        if p.faces[2] {
            canvas.poly(&[at([ax, ay, bz]), at([bx, ay, bz]), at([bx, by, bz]), at([ax, by, bz])], shade(0.8));
        }
        if p.faces[0] {
            canvas.poly(&[at([ax, by, az]), at([bx, by, az]), at([bx, by, bz]), at([ax, by, bz])], shade(p.light));
        }
    }
    canvas.finish()
}

/// A small change of brightness from a block's place: its texture.
fn grain(x: usize, y: usize, z: usize) -> f32 {
    let h = (x as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (y as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F) ^ (z as u64).wrapping_mul(0x1656_67B1_9E37_79F9);
    let h = (h ^ (h >> 29)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    0.93 + ((h >> 40) & 0xFF) as f32 / 255.0 * 0.12
}

// ------------------------------------------------------------- objects

/// A tree or a structure in three-quarter view, every block a lit cube,
/// standing on a soft shadow: `side` pixels square.
pub fn object(o: &ObjectDef, side: u32) -> RgbaImage {
    let [w, h, l] = o.size.map(|s| s as usize);
    let filled = |x: isize, y: isize, z: isize| x >= 0 && y >= 0 && z >= 0 && (x as usize) < w && (y as usize) < h && (z as usize) < l && o.at(x as usize, y as usize, z as usize) != 0;
    let mut prisms = Vec::new();
    for y in 0..h {
        for z in 0..l {
            for x in 0..w {
                let k = o.at(x, y, z);
                if k == 0 {
                    continue;
                }
                let (xi, yi, zi) = (x as isize, y as isize, z as isize);
                let faces = [!filled(xi, yi + 1, zi), !filled(xi + 1, yi, zi), !filled(xi, yi, zi + 1)];
                if !faces.iter().any(|&f| f) {
                    continue;
                }
                let g = grain(x, y, z);
                let c = o.color(k).map(|v| (v as f32 * g).min(255.0));
                prisms.push(Prism { min: [x as f32, y as f32, z as f32], max: [x as f32 + 1.0, y as f32 + 1.0, z as f32 + 1.0], colour: c, light: 1.0, faces, order: (x + y + z) as f32 });
            }
        }
    }
    render(prisms, side, true)
}

// ------------------------------------------------------------- maps

/// What a map's diorama is made of: `n × n` columns, their ground's
/// height and colour, and the water's height over it (`None`: dry).
pub struct Columns {
    pub n: usize,
    pub top: Vec<f32>,
    pub colour: Vec<[u8; 3]>,
    pub water: Vec<Option<f32>>,
}

/// The map's ground read as `n × n` columns, over the tiles it has.
pub fn columns(world: &massif_core::World, n: usize) -> Option<Columns> {
    use massif_core::coords::{TILE_SIZE, TilePos, local_index};
    let dim = world.dims.first()?;
    let ground = dim.ground();
    let (lo, hi) = ground.bounds()?;
    let (bx0, bz0) = lo.origin();
    let (bx1, bz1) = (hi.origin().0 + TILE_SIZE, hi.origin().1 + TILE_SIZE);
    let span = (bx1 - bx0).max(bz1 - bz0) as f32;
    let step = span / n as f32;
    let mut out = Columns { n, top: vec![f32::NAN; n * n], colour: vec![[0; 3]; n * n], water: vec![None; n * n] };
    let mut tiles: std::collections::HashMap<TilePos, Option<massif_core::level::TileRef<'_>>> = std::collections::HashMap::new();
    for j in 0..n {
        for i in 0..n {
            let (bx, bz) = (bx0 + ((i as f32 + 0.5) * step) as i32, bz0 + ((j as f32 + 0.5) * step) as i32);
            if bx >= bx1 || bz >= bz1 {
                continue;
            }
            let pos = TilePos::containing(bx, bz);
            let tile = tiles.entry(pos).or_insert_with(|| ground.view(pos));
            let Some(t) = tile else { continue };
            let cell = local_index(bx, bz);
            let top = t.top.get(cell);
            let k = j * n + i;
            out.top[k] = top;
            out.colour[k] = world.registry.terrain(massif_core::TerrainId(t.terrain.get(cell))).color;
            let f = t.fluid.get(cell);
            if f != massif_core::tile::NO_FLUID && f as f32 > top {
                out.water[k] = Some(f as f32);
            }
        }
    }
    out.top.iter().any(|v| !v.is_nan()).then_some(out)
}

/// A map as a diorama: its ground in columns lit from the north-west, its
/// water a flat sheet, standing on a slab; `side` pixels square.
pub fn diorama(c: &Columns, side: u32) -> RgbaImage {
    let n = c.n;
    let present: Vec<f32> = c.top.iter().copied().filter(|v| !v.is_nan()).collect();
    let low = present.iter().copied().fold(f32::MAX, f32::min);
    let high = present.iter().copied().fold(f32::MIN, f32::max).max(low + 1.0);
    // A map is wider than it is high: its relief raised to read at a glance,
    // never more than a third of its width.
    let lift = (n as f32 * 0.16 / (high - low)).min(1.0);
    let y = |h: f32| 2.0 + (h - low) * lift;
    let at = |i: isize, j: isize, own: f32| -> f32 {
        if i < 0 || j < 0 || i >= n as isize || j >= n as isize {
            return own;
        }
        let v = c.top[j as usize * n + i as usize];
        if v.is_nan() { own } else { y(v) }
    };
    let light = { let (x, y, z) = (-0.6f32, 1.0, -0.35); let l = (x * x + y * y + z * z).sqrt(); [x / l, y / l, z / l] };
    let mut prisms = Vec::with_capacity(n * n * 2);
    for j in 0..n {
        for i in 0..n {
            let k = j * n + i;
            let t = c.top[k];
            if t.is_nan() {
                continue;
            }
            let h = y(t);
            let (ii, jj) = (i as isize, j as isize);
            let (dx, dz) = ((at(ii + 1, jj, h) - at(ii - 1, jj, h)) * 0.5, (at(ii, jj + 1, h) - at(ii, jj - 1, h)) * 0.5);
            let len = (dx * dx + 1.0 + dz * dz).sqrt();
            let lit = ((-dx * light[0] + light[1] - dz * light[2]) / len).clamp(0.0, 1.0);
            let g = grain(i, 0, j);
            let ground = c.colour[k].map(|v| (v as f32 * g).min(255.0));
            let (x, z) = (i as f32, j as f32);
            let order = (i + j) as f32;
            match c.water[k] {
                Some(w) => {
                    let wy = y(w);
                    prisms.push(Prism { min: [x, 0.0, z], max: [x + 1.0, h, z + 1.0], colour: ground, light: 1.0, faces: [false, true, true], order });
                    let water = [54.0, 104.0, 186.0];
                    let depth = ((wy - h) / 6.0).clamp(0.0, 1.0);
                    let mixed: Vec<f32> = (0..3).map(|q| water[q] * (0.75 + 0.25 * (1.0 - depth)) + ground[q] * 0.15 * (1.0 - depth)).collect();
                    prisms.push(Prism { min: [x, h, z], max: [x + 1.0, wy, z + 1.0], colour: [mixed[0], mixed[1], mixed[2]], light: 1.0, faces: [true, true, true], order: order + 0.5 });
                }
                None => prisms.push(Prism { min: [x, 0.0, z], max: [x + 1.0, h, z + 1.0], colour: ground, light: 0.42 + 0.66 * lit, faces: [true, true, true], order }),
            }
        }
    }
    render(prisms, side, false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn topographic_brush_is_clear_outside_and_opaque_on_top() {
        let n = 64;
        let h: Vec<f32> = (0..n * n).map(|i| { let (x, y) = ((i % n) as f32 - 32.0, (i / n) as f32 - 32.0); (1.0 - (x * x + y * y).sqrt() / 24.0).max(0.0) }).collect();
        let img = topographic(&h, n, 128, Color32::from_rgb(240, 138, 60));
        assert_eq!(img.get_pixel(2, 2)[3], 0);
        let summit = img.get_pixel(64, 64)[3];
        let foot = img.pixels().filter(|p| p[3] > 0).map(|p| p[3]).min().unwrap();
        assert!(summit > foot, "the top is more opaque than the foot: {summit} vs {foot}");
    }

    #[test]
    fn an_object_fills_its_middle_and_leaves_its_corners_clear() {
        let o = ObjectDef::new("cube", [4, 4, 4], vec!["minecraft:air".into(), "minecraft:stone".into()], vec![1; 64]);
        let img = object(&o, 96);
        assert_eq!(img.dimensions(), (96, 96));
        assert_eq!(img.get_pixel(1, 1)[3], 0);
        assert_eq!(img.get_pixel(48, 48)[3], 255);
    }
}
