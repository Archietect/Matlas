//! The Grow trees window's tree as it grows (`massif_core::treegen::Plant`),
//! drawn by the graphics card when the app has one (`tree_view` paints it
//! otherwise, and the trees in blocks always).
//!
//! - Its wood is tubes, round and closed, each branch from its foot to its
//!   end tapering as the plant has it: the trunk flares at its foot into
//!   buttresses, a branch swells a little where it leaves its parent, and
//!   the bark is drawn where it is (furrows along the wood, in the
//!   shader), so no texture is stretched or cut at a seam.
//! - Its leaves are the plant's cards, of the atlas's sprays, cut out and
//!   smoothed over the samples (alpha to coverage), lit as a crown is:
//!   their normals turned out from the crown's middle, the sun through
//!   them seen against it, the sky by each card's share of it.
//! - Under it, a disc of soil and litter with grass in the light, fading
//!   into the backdrop; blades of grass that sway (still when the theme
//!   reduces motion).
//! - A sun and a sky: the sun's shadow map, of the wood and the leaves,
//!   falls on the tree and the ground, softened over a disc; the sky lights
//!   what it sees.

use glam::{Mat3, Mat4, Vec3, Vec4};
use massif_core::treegen::{Leaf, Plant};
use std::sync::{Arc, Mutex};
use wgpu::util::DeviceExt;

const SAMPLES: u32 = 4;
const SHADOW: u32 = 2048;
const COLOR: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;
const DEPTH: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;

/// Towards the sun, high in the south-west.
pub fn sun() -> Vec3 {
    Vec3::new(-0.52, 0.72, 0.46).normalize()
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct WoodV {
    pos: [f32; 3],
    normal: [f32; 3],
    /// Where on its bark: round it and along it in furrows (forty round),
    /// how rough the bark is there (0 smooth, 1 old and deep), and how
    /// many furrows a block.
    bark: [f32; 4],
    color: [f32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct LeafV {
    pos: [f32; 3],
    normal: [f32; 3],
    uv: [f32; 2],
    color: [f32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Uniforms {
    view_proj: [[f32; 4]; 4],
    sun_proj: [[f32; 4]; 4],
    inv_view_proj: [[f32; 4]; 4],
    eye: [f32; 4],
    sun: [f32; 4],
    trunk: [f32; 4],
    bark: [f32; 4],
    misc: [f32; 4],
    /// The crown's radius and half height, the view's height in pixels.
    crown: [f32; 4],
    /// The bark's kind: how much longer than wide its ridges or plates,
    /// how wide (of a ridge) their sloping sides, how many round (of
    /// forty), and how much it is a birch's (white with dark lenticels,
    /// black at its foot).
    kind: [f32; 4],
    /// Its finer relief: how rough the ridges, how much they flake in
    /// layers, how much the fissures' depth varies, how much lichen.
    rough: [f32; 4],
    /// The trunk's buttresses: their way across the ground (x, z) and size.
    roots: [[f32; 4]; ROOTS],
}

/// The most buttresses the ground knows of.
const ROOTS: usize = 8;

/// The most blades of grass, and the bytes of one worked out (`Blade`).
const MOST_BLADES: f32 = 420_000.0;
const BLADE: u64 = 24;

/// The tree's meshes, made once, in blocks: x east, y up, z south, its
/// foot at the origin.
pub struct Scene {
    wood: (Vec<WoodV>, Vec<u32>),
    leaves: (Vec<LeafV>, Vec<u32>),
    ground: (Vec<[f32; 3]>, Vec<u32>),
    bark: [f32; 3],
    snow: f32,
    /// The trunk's radius at its foot, and how far the ground goes.
    trunk: f32,
    reach: f32,
    roots: [[f32; 4]; ROOTS],
    kind: [f32; 4],
    rough: [f32; 4],
}

fn linear(c: [u8; 3]) -> [f32; 3] {
    c.map(|v| (v as f32 / 255.0).powf(2.2))
}

impl Scene {
    /// `pl`'s meshes (its leaves `green`, its bark `bark`, sRGB), and the
    /// ground `reach` blocks round its foot.
    pub fn of(pl: &Plant, bark: [u8; 3], green: [u8; 3], snow: f32, reach: f32) -> Scene {
        let foot = pl.limbs.first().and_then(|l| l.first()).map_or([0.0; 3], |j| j.at);
        let at = |p: [f32; 3]| Vec3::new(p[0] - foot[0], p[2], p[1] - foot[1]);
        let trunk = pl.limbs.first().and_then(|l| l.first()).map_or(0.3, |j| j.r).max(0.05);
        let (mut wv, mut wi) = (Vec::new(), Vec::new());
        // (Bark darker than the swatch the blocks' pictures use, the paler
        // the more so: a beech's grey and a birch's white as they are in
        // the sun, not chalk; greyer.)
        let albedo = |c: [u8; 3]| {
            let l = linear(c);
            let k = 0.95 / (1.0 + (l[0] + l[1] + l[2]) / 3.0);
            l.map(|v| v * k)
        };
        // (A beech's grey, not the swatch's near white.)
        let bark_lin = albedo(if pl.leaf == Leaf::Beech { [138, 141, 132] } else { bark });
        let bark_lin = { let g = (bark_lin[0] + bark_lin[1] + bark_lin[2]) / 3.0; bark_lin.map(|c| c * 0.8 + g * 0.2) };
        let orange = albedo([164, 112, 80]);
        let red_twig = albedo([96, 64, 52]);
        // The roots: not drawn as branches of their own, which would cross
        // the trunk's foot in creases, but as the buttresses it flares into,
        // their way and size each.
        let roots: Vec<(f32, f32)> = pl.limbs.iter().skip(1).filter(|l| l.len() >= 2 && l.last().is_some_and(|j| j.at[2] < 0.0)).enumerate().map(|(k, l)| {
            let e = at(l.last().expect("a root").at);
            (e.z.atan2(e.x), 0.75 + 0.5 * ((k as f32 * 2.399).sin() * 0.5 + 0.5))
        }).collect();
        let buttress = |angle: f32| -> f32 {
            roots.iter().map(|&(a, k)| {
                let d = (angle - a + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
                k * (-(d / 0.42).powi(2)).exp()
            }).sum::<f32>().min(1.2)
        };
        for (k, limb) in pl.limbs.iter().enumerate() {
            let is_trunk = k == 0;
            if limb.len() < 2 || (!is_trunk && limb.last().is_some_and(|j| j.at[2] < 0.0)) {
                continue;
            }
            let mut pts: Vec<(Vec3, f32, f32)> = limb.iter().map(|j| (at(j.at), j.r, j.light)).collect();
            if is_trunk {
                // Down into the ground, so that its foot never shows, and in
                // fine rings up its flare.
                let (p, r, l) = pts[0];
                pts.insert(0, (p - Vec3::Y * 0.8, r, l));
                pts = finer(&pts, 0.07, trunk * 3.0);
            }
            let r0 = pts[0].1;
            // Its bark's furrows: forty round the trunk, as many on a branch
            // round its own girth.
            const ROUND_FURROWS: f32 = 40.0;
            let furrows = ROUND_FURROWS / (std::f32::consts::TAU * r0.max(0.02));
            let sides = if is_trunk { 56 } else if r0 < 0.02 { 3 } else { ((r0 * 48.0).ceil() as usize).clamp(5, 24) };
            let mut colour = bark_lin;
            if !is_trunk && r0 < 0.1 {
                // (Twigs greyer; a birch's dark and red.)
                colour = if pl.leaf == Leaf::Birch {
                    let k = (1.0 - r0 / 0.08).clamp(0.0, 1.0);
                    [0, 1, 2].map(|i| colour[i] + (red_twig[i] - colour[i]) * k)
                } else {
                    [0, 1, 2].map(|i| colour[i] * 0.55 + 0.07 * 0.45)
                };
            }
            let n = pts.len();
            let mut normal = {
                let t = (pts[1].0 - pts[0].0).normalize_or(Vec3::Y);
                let side = if t.x.abs() < 0.9 { Vec3::X } else { Vec3::Z };
                t.cross(side).normalize()
            };
            let mut length = 0.0;
            let first = wv.len();
            for i in 0..n {
                let (p, mut r, light) = pts[i];
                if i > 0 {
                    length += (p - pts[i - 1].0).length();
                }
                let mut t = (pts[(i + 1).min(n - 1)].0 - pts[i.saturating_sub(1)].0).normalize_or(Vec3::Y);
                if is_trunk {
                    // (Level rings low on the trunk, where its flare is
                    // wide: tilted, they would fold over one another on the
                    // side it leans to.)
                    let k = ((p.y - trunk * 0.5) / (trunk * 3.0)).clamp(0.0, 1.0);
                    t = Vec3::Y.lerp(t, k * k * (3.0 - 2.0 * k)).normalize_or(Vec3::Y);
                }
                normal = (normal - t * normal.dot(t)).normalize_or(normal);
                let binormal = t.cross(normal);
                let height = p.y;
                if is_trunk {
                    // The flare at its foot.
                    r *= 1.0 + 0.22 * (-height.max(0.0) / (trunk * 1.5)).exp();
                } else {
                    // The collar where it leaves its parent.
                    r *= 1.0 + 0.45 * (-length / (r0 * 2.5)).exp();
                }
                if i == n - 1 {
                    r *= 0.35;
                }
                let ao = (0.5 + 0.5 * light) * if height < 1.2 { 0.7 + 0.25 * height.max(0.0) } else { 1.0 };
                // A pine's bark thin, flaking and orange up its trunk and
                // limbs, its twigs grey.
                let flaky = if pl.leaf == Leaf::Pine && r0 >= 0.1 { ((height / pl.height.max(1.0) - 0.35) * 3.0).clamp(0.0, 0.55) } else { 0.0 };
                let colour = [0, 1, 2].map(|c| colour[c] + (orange[c] - colour[c]) * flaky);
                // How rough: old bark deep, young smooth; a beech's smooth
                // all its life, a birch's but at its foot.
                let age = smooth(0.05, 0.3, r);
                let rough = age * match pl.leaf {
                    Leaf::Oak => 1.0,
                    Leaf::Beech => 0.12,
                    Leaf::Birch => 0.3 + 0.7 * (1.0 - smooth(0.0, 1.5, height)),
                    Leaf::Pine => 1.0 - flaky * 1.6,
                    Leaf::Spruce => 0.8,
                };
                // Buttresses, dying out a trunk's width up, spreading on
                // into the ground.
                let rise = if is_trunk { (-height.max(-0.2) / (trunk * 1.05)).exp() } else { 0.0 };
                // (The ring's first corner twice, at either end of the bark's
                // way round, so that it meets itself with no seam.)
                for s in 0..=sides {
                    let a = s as f32 / sides as f32 * std::f32::consts::TAU;
                    let out = normal * a.cos() + binormal * a.sin();
                    let rr = if rise > 0.01 { r * (1.0 + 0.5 * rise * buttress(out.z.atan2(out.x))) } else { r };
                    let bark = [s as f32 / sides as f32 * ROUND_FURROWS, length * furrows, rough, furrows];
                    wv.push(WoodV { pos: (p + out * rr).to_array(), normal: out.to_array(), bark, color: [colour[0], colour[1], colour[2], ao] });
                }
            }
            // Its normals from its surface, round and along it (the
            // buttresses and the taper turn them).
            let row = sides + 1;
            for i in 0..n {
                for j in 0..sides {
                    let v = |i: usize, j: usize| Vec3::from(wv[first + i * row + j % sides].pos);
                    let round = v(i, j + 1) - v(i, j + sides - 1);
                    let along = v((i + 1).min(n - 1), j) - v(i.saturating_sub(1), j);
                    let out = Vec3::from(wv[first + i * row + j].normal);
                    let m = round.cross(along).normalize_or(out);
                    let m = if m.dot(out) < 0.0 { -m } else { m };
                    // (At its closed end, round.)
                    wv[first + i * row + j].normal = if i == n - 1 { out.to_array() } else { m.to_array() };
                }
                wv[first + i * row + sides].normal = wv[first + i * row].normal;
            }
            let (s, row, first) = (sides as u32, row as u32, first as u32);
            for i in 0..n as u32 - 1 {
                for j in 0..s {
                    let (a, b) = (first + i * row + j, first + i * row + j + 1);
                    let (c, d) = (a + row, b + row);
                    wi.extend_from_slice(&[a, b, c, b, d, c]);
                }
            }
            // Its end closed.
            let last = first + (n as u32 - 1) * row;
            for j in 1..s - 1 {
                wi.extend_from_slice(&[last, last + j, last + j + 1]);
            }
        }
        // The leaves: each card's corners, its normal turned out from the
        // crown's middle.
        let (mut lv, mut li) = (Vec::new(), Vec::new());
        let crown = if pl.cards.is_empty() { Vec3::Y * pl.height * 0.6 } else { pl.cards.iter().map(|c| at(c.at)).sum::<Vec3>() / pl.cards.len() as f32 };
        let low = pl.cards.iter().map(|c| at(c.at).y).fold(f32::MAX, f32::min);
        let spread = pl.cards.iter().map(|c| (at(c.at) - crown).length()).fold(0.1f32, f32::max);
        let way = |d: [f32; 3]| Vec3::new(d[0], d[2], d[1]);
        let green = linear(green);
        // (Broad leaves a second card across each, for a fuller crown.)
        // (Most broad leaves a second card across, for a fuller crown with
        // the sky still showing through it here and there.)
        let crossed = !pl.leaf.needles();
        let cards = pl.cards.iter().enumerate().flat_map(|(k, c)| {
            let (a, along, face) = (at(c.at), way(c.along), way(c.face));
            let turned = (face * 0.34f32.cos() + along.cross(face) * 1.2f32.sin()).normalize();
            let second = (crossed && unit(k as u32, 3) < 0.7).then_some((a + along * c.size * 0.12, along, turned, c.size * 0.85, c.variant.wrapping_add(1)));
            std::iter::once((a, along, face, c.size, c.variant)).chain(second).map(move |q| (k, c, q))
        });
        for (k, c, (a, along, face, size, variant)) in cards {
            let half = along.cross(face) * (size * 0.5);
            let top = along * size;
            let corners = [a - half, a + half, a + half + top, a - half + top];
            let r = tree_atlas_spray(if pl.weeping { Leaf::Birch } else { pl.leaf }, variant);
            let uv = [[r[0], r[3]], [r[2], r[3]], [r[2], r[1]], [r[0], r[1]]];
            let tone = 1.0 + 0.12 * c.tone;
            // Lower in the crown, a little yellower and darker; out on it,
            // fresher.
            let out = ((a - crown).length() / spread).clamp(0.0, 1.0);
            let col = [green[0] * tone * (0.9 + 0.2 * out), green[1] * tone * (0.9 + 0.15 * out), green[2] * tone];
            // Some sprays yellower, some bluer, more so out in the sun.
            let hue = unit(k as u32, 9) * (0.5 + 0.5 * out);
            let col = [col[0] * (1.0 + 0.55 * hue), col[1] * (1.0 + 0.18 * hue), col[2] * (1.0 - 0.35 * hue + 0.25 * (1.0 - out) * unit(k as u32, 5))];
            let col = if snow > 0.0 && face.y.abs() > 0.3 { [0, 1, 2].map(|i| col[i] + (0.8 - col[i]) * (snow * 0.6)) } else { col };
            let ao = (0.15 + 0.85 * c.light) * (0.8 + 0.2 * ((a.y - low) / (pl.height - low).max(1.0)).clamp(0.0, 1.0));
            let first = lv.len() as u32;
            for (k, p) in corners.iter().enumerate() {
                let mut radial = *p - crown;
                radial.y *= 1.4;
                let radial = radial.normalize_or(Vec3::Y);
                let f = if face.dot(radial) < 0.0 { -face } else { face };
                let n = (f * 0.35 + radial * 0.65 + Vec3::Y * 0.15).normalize();
                lv.push(LeafV { pos: p.to_array(), normal: n.to_array(), uv: uv[k], color: [col[0], col[1], col[2], ao] });
            }
            li.extend_from_slice(&[first, first + 1, first + 2, first, first + 2, first + 3]);
        }
        // The ground: a disc of rings out to the haze, finer near the foot.
        let (mut gv, mut gi) = (vec![[0.0, 0.0, 0.0]], Vec::new());
        const RINGS: u32 = 48;
        const ROUND: u32 = 96;
        let far = ground_reach(reach);
        for i in 1..=RINGS {
            let r = far * (i as f32 / RINGS as f32).powi(2);
            for j in 0..ROUND {
                let a = j as f32 / ROUND as f32 * std::f32::consts::TAU;
                gv.push([r * a.cos(), 0.0, r * a.sin()]);
            }
        }
        for j in 0..ROUND {
            gi.extend_from_slice(&[0, 1 + (j + 1) % ROUND, 1 + j]);
        }
        for i in 0..RINGS - 1 {
            for j in 0..ROUND {
                let (a, b) = (1 + i * ROUND + j, 1 + i * ROUND + (j + 1) % ROUND);
                gi.extend_from_slice(&[a, b, a + ROUND, b, b + ROUND, a + ROUND]);
            }
        }
        let mut feet = [[0.0; 4]; ROOTS];
        for (f, &(a, k)) in feet.iter_mut().zip(&roots) {
            *f = [a.cos(), a.sin(), k, 0.0];
        }
        let (kind, rough) = match pl.leaf {
            Leaf::Oak => ([4.5, 0.45, 1.0, 0.0], [1.0, 0.0, 0.45, 1.0]),
            Leaf::Beech => ([4.0, 0.3, 1.0, 0.0], [0.4, 0.0, 0.3, 0.7]),
            Leaf::Birch => ([0.35, 0.1, 0.5, 1.0], [0.5, 0.0, 0.3, 0.0]),
            Leaf::Pine => ([3.0, 0.3, 0.55, 0.0], [0.8, 1.0, 0.35, 0.25]),
            Leaf::Spruce => ([1.6, 0.16, 1.2, 0.0], [0.8, 0.7, 0.3, 0.4]),
        };
        Scene { wood: (wv, wi), leaves: (lv, li), ground: (gv, gi), bark: bark_lin, snow, trunk, reach, roots: feet, kind, rough }
    }
}

/// 0 below `a`, 1 above `b`, smoothly between.
fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// `pts` in pieces at most `step` long up to `upto` blocks along it.
fn finer(pts: &[(Vec3, f32, f32)], step: f32, upto: f32) -> Vec<(Vec3, f32, f32)> {
    let mut out = vec![pts[0]];
    let mut gone = 0.0;
    for w in pts.windows(2) {
        let (a, b) = (w[0], w[1]);
        let len = (b.0 - a.0).length();
        let k = if gone < upto { (len / step).ceil().max(1.0) as usize } else { 1 };
        for i in 1..=k {
            let t = i as f32 / k as f32;
            out.push((a.0.lerp(b.0, t), a.1 + (b.1 - a.1) * t, a.2 + (b.2 - a.2) * t));
        }
        gone += len;
    }
    out
}

/// How far the ground goes for grass `reach` blocks round the foot: to
/// where the haze hides it.
fn ground_reach(reach: f32) -> f32 {
    (reach * 60.0).max(2500.0)
}

/// A number from 0 to 1 of `a` and `b`, the same each time.
fn unit(a: u32, b: u32) -> f32 {
    let mut h = a.wrapping_mul(0x9E37_79B1) ^ b.wrapping_mul(0x85EB_CA77);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    (h & 0xFFFF) as f32 / 65535.0
}

/// The spray's corners in the atlas: left, top, right, bottom.
fn tree_atlas_spray(leaf: Leaf, variant: u8) -> [f32; 4] {
    let r = crate::tree_atlas::spray(leaf, variant, false);
    [r.min.x, r.min.y, r.max.x, r.max.y]
}

/// How the tree is seen: the camera's matrices and where the eye is.
pub struct Camera {
    pub view_proj: Mat4,
    pub eye: Vec3,
    /// Pixels a block at the tree's middle.
    pub scale: f32,
}

/// What a context draws trees with: its pipelines and the atlas, made once.
struct Pipes {
    layout: wgpu::BindGroupLayout,
    back: wgpu::RenderPipeline,
    wood: wgpu::RenderPipeline,
    leaf: wgpu::RenderPipeline,
    ground: wgpu::RenderPipeline,
    grass: wgpu::RenderPipeline,
    wood_shadow: wgpu::RenderPipeline,
    leaf_shadow: wgpu::RenderPipeline,
    /// The grass's blades worked out (none where the graphics card has no
    /// compute shaders: no grass), and what it binds.
    blades: Option<wgpu::ComputePipeline>,
    blades_layout: wgpu::BindGroupLayout,
    /// Whether the picture of what stands still can be kept and copied
    /// under the swaying grass (not with OpenGL, which copies no picture
    /// of several samples: everything is drawn at each frame there).
    copies: bool,
    atlas: wgpu::TextureView,
    sampler: wgpu::Sampler,
    compare: wgpu::Sampler,
    /// A shadow map of nothing, bound while the shadow map is drawn.
    no_shadow: wgpu::TextureView,
}

impl Pipes {
    fn new(rs: &egui_wgpu::RenderState) -> Pipes {
        let (device, queue) = (&rs.device, &rs.queue);
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("tree preview"), source: wgpu::ShaderSource::Wgsl(include_str!("tree_gpu.wgsl").into()) });
        let entry = |binding, visibility, ty| wgpu::BindGroupLayoutEntry { binding, visibility, ty, count: None };
        let both = wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT;
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("tree preview"),
            entries: &[
                entry(0, both, wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None }),
                entry(1, wgpu::ShaderStages::FRAGMENT, wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Float { filterable: true }, view_dimension: wgpu::TextureViewDimension::D2, multisampled: false }),
                entry(2, wgpu::ShaderStages::FRAGMENT, wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering)),
                entry(3, wgpu::ShaderStages::FRAGMENT, wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Depth, view_dimension: wgpu::TextureViewDimension::D2, multisampled: false }),
                entry(4, wgpu::ShaderStages::FRAGMENT, wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Comparison)),
            ],
        });
        let pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some("tree preview"), bind_group_layouts: &[Some(&layout)], immediate_size: 0 });
        let wood_layout = wgpu::VertexBufferLayout { array_stride: std::mem::size_of::<WoodV>() as u64, step_mode: wgpu::VertexStepMode::Vertex, attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3, 2 => Float32x4, 3 => Float32x4] };
        let leaf_layout = wgpu::VertexBufferLayout { array_stride: std::mem::size_of::<LeafV>() as u64, step_mode: wgpu::VertexStepMode::Vertex, attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3, 2 => Float32x2, 3 => Float32x4] };
        let ground_layout = wgpu::VertexBufferLayout { array_stride: 12, step_mode: wgpu::VertexStepMode::Vertex, attributes: &wgpu::vertex_attr_array![0 => Float32x3] };
        let blade_layout = wgpu::VertexBufferLayout { array_stride: BLADE, step_mode: wgpu::VertexStepMode::Instance, attributes: &wgpu::vertex_attr_array![0 => Float32x4, 1 => Float32] };
        let pipe = |label: &str, vs: &str, fs: Option<&str>, buffers: &[Option<wgpu::VertexBufferLayout>], strip: bool, cull: Option<wgpu::Face>, shadow: bool, coverage: bool, depth_write: bool| {
            let targets = [Some(wgpu::ColorTargetState { format: COLOR, blend: None, write_mask: wgpu::ColorWrites::ALL })];
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(&pl),
                vertex: wgpu::VertexState { module: &shader, entry_point: Some(vs), buffers, compilation_options: Default::default() },
                fragment: fs.map(|fs| wgpu::FragmentState { module: &shader, entry_point: Some(fs), targets: if shadow { &[] } else { &targets }, compilation_options: Default::default() }),
                primitive: wgpu::PrimitiveState { topology: if strip { wgpu::PrimitiveTopology::TriangleStrip } else { wgpu::PrimitiveTopology::TriangleList }, cull_mode: cull, ..Default::default() },
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: DEPTH,
                    depth_write_enabled: Some(depth_write),
                    depth_compare: Some(if depth_write { wgpu::CompareFunction::Less } else { wgpu::CompareFunction::LessEqual }),
                    stencil: Default::default(),
                    bias: if shadow { wgpu::DepthBiasState { constant: 2, slope_scale: 2.0, clamp: 0.0 } } else { Default::default() },
                }),
                multisample: wgpu::MultisampleState { count: if shadow { 1 } else { SAMPLES }, mask: !0, alpha_to_coverage_enabled: coverage },
                multiview_mask: None,
                cache: None,
            })
        };
        let back = pipe("tree backdrop", "vs_back", Some("fs_back"), &[], false, None, false, false, false);
        let wood = pipe("tree wood", "vs_wood", Some("fs_wood"), &[Some(wood_layout.clone())], false, Some(wgpu::Face::Back), false, false, true);
        let leaf = pipe("tree leaves", "vs_leaf", Some("fs_leaf"), &[Some(leaf_layout.clone())], false, None, false, true, true);
        let ground = pipe("tree ground", "vs_ground", Some("fs_ground"), &[Some(ground_layout.clone())], false, None, false, false, true);
        let grass = pipe("tree grass", "vs_grass", Some("fs_grass"), &[Some(blade_layout)], true, None, false, false, true);
        let wood_shadow = pipe("tree wood shadow", "vs_wood_shadow", None, &[Some(wood_layout.clone())], false, None, true, false, true);
        let leaf_shadow = pipe("tree leaves shadow", "vs_leaf_shadow", Some("fs_leaf_shadow"), &[Some(leaf_layout.clone())], false, None, true, false, true);
        let atlas = atlas(device, queue);
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor { label: Some("tree atlas"), mag_filter: wgpu::FilterMode::Linear, min_filter: wgpu::FilterMode::Linear, mipmap_filter: wgpu::MipmapFilterMode::Linear, anisotropy_clamp: 4, ..Default::default() });
        let compare = device.create_sampler(&wgpu::SamplerDescriptor { label: Some("tree shadow"), mag_filter: wgpu::FilterMode::Linear, min_filter: wgpu::FilterMode::Linear, compare: Some(wgpu::CompareFunction::LessEqual), ..Default::default() });
        let no_shadow = device
            .create_texture(&wgpu::TextureDescriptor { label: Some("tree no shadow"), size: wgpu::Extent3d { width: 1, height: 1, depth_or_array_layers: 1 }, mip_level_count: 1, sample_count: 1, dimension: wgpu::TextureDimension::D2, format: DEPTH, usage: wgpu::TextureUsages::TEXTURE_BINDING, view_formats: &[] })
            .create_view(&Default::default());
        let compute = wgpu::ShaderStages::COMPUTE;
        let blades_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("tree grass"),
            entries: &[
                entry(0, compute, wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None }),
                entry(3, compute, wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Depth, view_dimension: wgpu::TextureViewDimension::D2, multisampled: false }),
                entry(4, compute, wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Comparison)),
                entry(5, compute, wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Storage { read_only: false }, has_dynamic_offset: false, min_binding_size: None }),
            ],
        });
        let blades = rs.adapter.get_downlevel_capabilities().flags.contains(wgpu::DownlevelFlags::COMPUTE_SHADERS).then(|| {
            device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
                label: Some("tree grass"),
                layout: Some(&device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some("tree grass"), bind_group_layouts: &[Some(&blades_layout)], immediate_size: 0 })),
                module: &shader,
                entry_point: Some("cs_blades"),
                compilation_options: Default::default(),
                cache: None,
            })
        });
        let copies = rs.adapter.get_info().backend != wgpu::Backend::Gl;
        Pipes { layout, back, wood, leaf, ground, grass, wood_shadow, leaf_shadow, blades, blades_layout, copies, atlas, sampler, compare, no_shadow }
    }
}

/// The atlas of sprays on the graphics card, with its smaller levels
/// (premultiplied, so averaged as they are).
fn atlas(device: &wgpu::Device, queue: &wgpu::Queue) -> wgpu::TextureView {
    let image = crate::tree_atlas::image();
    let [w, h] = image.size;
    let levels = 5u32;
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("tree atlas"),
        size: wgpu::Extent3d { width: w as u32, height: h as u32, depth_or_array_layers: 1 },
        mip_level_count: levels,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: COLOR,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    let mut level: Vec<[f32; 4]> = image.pixels.iter().map(|c| [c.r(), c.g(), c.b(), c.a()].map(|v| v as f32)).collect();
    let (mut lw, mut lh) = (w, h);
    for l in 0..levels {
        let bytes: Vec<u8> = level.iter().flat_map(|p| p.map(|v| v.round().clamp(0.0, 255.0) as u8)).collect();
        queue.write_texture(
            wgpu::TexelCopyTextureInfo { texture: &texture, mip_level: l, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
            &bytes,
            wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(4 * lw as u32), rows_per_image: None },
            wgpu::Extent3d { width: lw as u32, height: lh as u32, depth_or_array_layers: 1 },
        );
        let (nw, nh) = ((lw / 2).max(1), (lh / 2).max(1));
        let mut next = vec![[0.0f32; 4]; nw * nh];
        for y in 0..nh {
            for x in 0..nw {
                let mut s = [0.0; 4];
                for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                    let p = level[(2 * y + dy).min(lh - 1) * lw + (2 * x + dx).min(lw - 1)];
                    for k in 0..4 {
                        s[k] += p[k] * 0.25;
                    }
                }
                // (The leaves keep their cover a little as they get small.)
                s[3] = (s[3] * 1.15).min(255.0);
                next[y * nw + x] = s;
            }
        }
        (level, lw, lh) = (next, nw, nh);
    }
    texture.create_view(&Default::default())
}

/// The pipelines of the context's graphics card.
fn pipes(ctx: &egui::Context, rs: &egui_wgpu::RenderState) -> Arc<Pipes> {
    let id = egui::Id::unique("massif tree pipes");
    if let Some(p) = ctx.data(|d| d.get_temp::<Arc<Pipes>>(id)) {
        return p;
    }
    let p = Arc::new(Pipes::new(rs));
    ctx.data_mut(|d| d.insert_temp(id, p.clone()));
    p
}

/// Keeps the app's graphics card where the trees' previews find it.
pub fn keep(ctx: &egui::Context, frame: &eframe::Frame) {
    let id = egui::Id::unique("massif tree gpu");
    if ctx.data(|d| d.get_temp::<egui_wgpu::RenderState>(id)).is_none()
        && let Some(rs) = frame.wgpu_render_state()
    {
        ctx.data_mut(|d| d.insert_temp(id, rs.clone()));
    }
}

fn render_state(ctx: &egui::Context) -> Option<egui_wgpu::RenderState> {
    ctx.data(|d| d.get_temp::<egui_wgpu::RenderState>(egui::Id::unique("massif tree gpu")))
}

/// A scene on the graphics card, and the picture it was last drawn in.
pub struct Gpu {
    rs: egui_wgpu::RenderState,
    pipes: Arc<Pipes>,
    wood: (wgpu::Buffer, wgpu::Buffer, u32),
    leaves: (wgpu::Buffer, wgpu::Buffer, u32),
    ground: (wgpu::Buffer, wgpu::Buffer, u32),
    uniforms: wgpu::Buffer,
    bind: wgpu::BindGroup,
    bind_shadow: wgpu::BindGroup,
    shadow: wgpu::TextureView,
    /// The shadow map's texels across.
    shadow_size: u32,
    shadow_drawn: bool,
    /// The grass's blades, and how many there are room for.
    blades: Option<(wgpu::Buffer, u32)>,
    target: Option<Target>,
    last: Option<([u32; 2], [f32; 8])>,
}

struct Target {
    size: [u32; 2],
    color: wgpu::Texture,
    depth: wgpu::Texture,
    resolve: wgpu::TextureView,
    id: egui::TextureId,
    /// While the grass sways, what stands still (the sky, the tree, the
    /// ground), drawn once for the camera of `Key`, its colour and depth
    /// copied under the grass at each frame.
    still: Option<(wgpu::Texture, wgpu::Texture, Key)>,
}

/// Where the camera is (a few of its numbers).
type Key = [f32; 7];

impl Drop for Gpu {
    fn drop(&mut self) {
        if let Some(t) = &self.target {
            self.rs.renderer.write().free_texture(&t.id);
        }
    }
}

impl Gpu {
    fn new(ctx: &egui::Context, scene: &Scene, shadow_size: u32) -> Option<Gpu> {
        let rs = render_state(ctx)?;
        let pipes = pipes(ctx, &rs);
        let device = &rs.device;
        let buffers = |label: &str, v: &[u8], i: &[u32]| {
            let vb = device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some(label), contents: if v.is_empty() { &[0; 64] } else { v }, usage: wgpu::BufferUsages::VERTEX });
            let ib = device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some(label), contents: if i.is_empty() { &[0; 16] } else { bytemuck::cast_slice(i) }, usage: wgpu::BufferUsages::INDEX });
            (vb, ib, i.len() as u32)
        };
        let wood = buffers("tree wood", bytemuck::cast_slice(&scene.wood.0), &scene.wood.1);
        let leaves = buffers("tree leaves", bytemuck::cast_slice(&scene.leaves.0), &scene.leaves.1);
        let ground = buffers("tree ground", bytemuck::cast_slice(&scene.ground.0), &scene.ground.1);
        let uniforms = device.create_buffer(&wgpu::BufferDescriptor { label: Some("tree preview"), size: std::mem::size_of::<Uniforms>() as u64, usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
        let shadow = device
            .create_texture(&wgpu::TextureDescriptor {
                label: Some("tree shadow"),
                size: wgpu::Extent3d { width: shadow_size, height: shadow_size, depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: DEPTH,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            })
            .create_view(&Default::default());
        let bind_with = |map: &wgpu::TextureView| {
            device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("tree preview"),
                layout: &pipes.layout,
                entries: &[
                    wgpu::BindGroupEntry { binding: 0, resource: uniforms.as_entire_binding() },
                    wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&pipes.atlas) },
                    wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::Sampler(&pipes.sampler) },
                    wgpu::BindGroupEntry { binding: 3, resource: wgpu::BindingResource::TextureView(map) },
                    wgpu::BindGroupEntry { binding: 4, resource: wgpu::BindingResource::Sampler(&pipes.compare) },
                ],
            })
        };
        let (bind, bind_shadow) = (bind_with(&shadow), bind_with(&pipes.no_shadow));
        Some(Gpu { rs, pipes, wood, leaves, ground, uniforms, bind, bind_shadow, shadow, shadow_size, shadow_drawn: false, blades: None, target: None, last: None })
    }

    fn target(&mut self, size: [u32; 2]) -> &mut Target {
        if self.target.as_ref().is_none_or(|t| t.size != size) {
            let device = &self.rs.device;
            let make = |label, format, samples, usage| texture(device, size, label, format, samples, usage);
            let copied = if self.pipes.copies { wgpu::TextureUsages::COPY_DST } else { wgpu::TextureUsages::empty() };
            let color = make("tree preview colour", COLOR, SAMPLES, wgpu::TextureUsages::RENDER_ATTACHMENT | copied);
            let depth = make("tree preview depth", DEPTH, SAMPLES, wgpu::TextureUsages::RENDER_ATTACHMENT | copied);
            let resolve = make("tree preview", COLOR, 1, wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING).create_view(&Default::default());
            crate::view_image::clear_new(device, &self.rs.queue, &[&resolve]);
            let mut renderer = self.rs.renderer.write();
            let id = match self.target.take() {
                Some(t) => {
                    renderer.update_egui_texture_from_wgpu_texture(device, &resolve, wgpu::FilterMode::Linear, t.id);
                    t.id
                }
                None => renderer.register_native_texture(device, &resolve, wgpu::FilterMode::Linear),
            };
            self.target = Some(Target { size, color, depth, resolve, id, still: None });
        }
        self.target.as_mut().expect("made")
    }
}

fn texture(device: &wgpu::Device, size: [u32; 2], label: &str, format: wgpu::TextureFormat, samples: u32, usage: wgpu::TextureUsages) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor { label: Some(label), size: wgpu::Extent3d { width: size[0], height: size[1], depth_or_array_layers: 1 }, mip_level_count: 1, sample_count: samples, dimension: wgpu::TextureDimension::D2, format, usage, view_formats: &[] })
}

/// A pass drawing into `color` and `depth`: cleared, or on what they hold;
/// kept, or resolved into `resolve`.
fn begin<'a>(encoder: &'a mut wgpu::CommandEncoder, color: &wgpu::TextureView, depth: &wgpu::TextureView, resolve: Option<&wgpu::TextureView>, load: bool) -> wgpu::RenderPass<'a> {
    let store = if resolve.is_some() { wgpu::StoreOp::Discard } else { wgpu::StoreOp::Store };
    let (c, d) = if load { (wgpu::LoadOp::Load, wgpu::LoadOp::Load) } else { (wgpu::LoadOp::Clear(wgpu::Color::BLACK), wgpu::LoadOp::Clear(1.0)) };
    encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some("tree preview"),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment { view: color, depth_slice: None, resolve_target: resolve, ops: wgpu::Operations { load: c, store } })],
        depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment { view: depth, depth_ops: Some(wgpu::Operations { load: d, store }), stencil_ops: None }),
        ..Default::default()
    })
}

/// The scene's frame: its middle, how far it reaches across and up.
#[derive(Clone, Copy)]
pub struct Frame {
    pub centre: Vec3,
    pub radius: f32,
    pub half_height: f32,
}

/// Draws `scene` into `rect` of `painter`, seen through `camera` (made for
/// `rect`'s size), the grass `time` seconds into its sway; rounded by
/// `corner`. False when there is no graphics card to draw with.
#[allow(clippy::too_many_arguments)]
pub fn paint(gpu: &Mutex<Option<Gpu>>, scene: &Scene, frame: Frame, ctx: &egui::Context, painter: &egui::Painter, rect: egui::Rect, camera: &Camera, time: f32, corner: f32) -> bool {
    let mut gpu = gpu.lock().unwrap_or_else(|e| e.into_inner());
    let ppp = ctx.pixels_per_point();
    let size = [(rect.width() * ppp).round().max(1.0) as u32, (rect.height() * ppp).round().max(1.0) as u32];
    if gpu.is_none() {
        // (A seed's thumbnail needs no finer shade than a quarter of it.)
        *gpu = Gpu::new(ctx, scene, if size[0].max(size[1]) < 512 { SHADOW / 2 } else { SHADOW });
    }
    let Some(g) = gpu.as_mut() else { return false };
    let m = camera.view_proj.to_cols_array();
    let key = [m[0], m[5], m[10], m[12], m[13], m[14], camera.eye.x + camera.eye.z, time];
    if g.last != Some((size, key)) || g.target.is_none() {
        draw(g, scene, frame, camera, size, time, [m[0], m[5], m[10], m[12], m[13], m[14], camera.eye.x + camera.eye.z]);
        g.last = Some((size, key));
    }
    let id = g.target.as_ref().expect("drawn").id;
    painter.add(egui::epaint::RectShape::filled(rect, corner, egui::Color32::WHITE).with_texture(id, egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0))));
    true
}

#[allow(clippy::too_many_arguments)]
fn draw(g: &mut Gpu, scene: &Scene, frame: Frame, camera: &Camera, size: [u32; 2], time: f32, key: Key) {
    let sun = sun();
    // The sun's view: square on the tree and its ground.
    let reach = scene.reach.max(frame.radius).hypot(frame.half_height * 1.2) * 1.05;
    let up = if sun.y.abs() > 0.95 { Vec3::Z } else { Vec3::Y };
    let sun_view = look_at(frame.centre + sun * reach * 2.0, frame.centre, up);
    let sun_proj = orthographic(-reach, reach, -reach, reach, 0.0, reach * 4.0) * sun_view;
    let texel = 2.0 * reach / g.shadow_size as f32;
    // Grass a fair size whatever the tree's, fewer blades when seen small.
    let area = std::f32::consts::PI * scene.reach * scene.reach;
    let blades = (area * 300.0 * (camera.scale / 30.0).clamp(0.2, 1.0)).min(MOST_BLADES) as u32;
    let u = Uniforms {
        view_proj: camera.view_proj.to_cols_array_2d(),
        sun_proj: sun_proj.to_cols_array_2d(),
        inv_view_proj: camera.view_proj.inverse().to_cols_array_2d(),
        eye: [camera.eye.x, camera.eye.y, camera.eye.z, time],
        sun: [sun.x, sun.y, sun.z, scene.reach],
        trunk: [0.0, 0.0, scene.trunk, texel / (reach * 4.0) * 1.5],
        bark: [scene.bark[0], scene.bark[1], scene.bark[2], scene.snow],
        misc: [texel, g.shadow_size as f32, 0.45, ground_reach(scene.reach)],
        crown: [frame.radius, frame.half_height, size[1] as f32, 0.0],
        kind: scene.kind,
        rough: scene.rough,
        roots: scene.roots,
    };
    let queue = g.rs.queue.clone();
    let device = g.rs.device.clone();
    queue.write_buffer(&g.uniforms, 0, bytemuck::bytes_of(&u));
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("tree preview") });
    if !g.shadow_drawn {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("tree shadow"),
            color_attachments: &[],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment { view: &g.shadow, depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(1.0), store: wgpu::StoreOp::Store }), stencil_ops: None }),
            ..Default::default()
        });
        pass.set_bind_group(0, &g.bind_shadow, &[]);
        for (pipe, (vb, ib, n)) in [(&g.pipes.wood_shadow, &g.wood), (&g.pipes.leaf_shadow, &g.leaves)] {
            if *n > 0 {
                pass.set_pipeline(pipe);
                pass.set_vertex_buffer(0, vb.slice(..));
                pass.set_index_buffer(ib.slice(..), wgpu::IndexFormat::Uint32);
                pass.draw_indexed(0..*n, 0, 0..1);
            }
        }
        drop(pass);
        g.shadow_drawn = true;
    }
    let pipes = g.pipes.clone();
    // The grass's blades, worked out once its shadow is drawn (again when
    // more are wanted than there is room for: a thumbnail's as many as it
    // shows, the main view's as many as it can show).
    if blades > 0
        && let Some(cs) = &pipes.blades
        && g.blades.as_ref().is_none_or(|(_, n)| *n < blades)
    {
        let n = if g.shadow_size < SHADOW { blades } else { (area * 300.0).min(MOST_BLADES) as u32 }.max(blades);
        let buffer = device.create_buffer(&wgpu::BufferDescriptor { label: Some("tree grass"), size: n as u64 * BLADE, usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::VERTEX, mapped_at_creation: false });
        let bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("tree grass"),
            layout: &pipes.blades_layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: g.uniforms.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 3, resource: wgpu::BindingResource::TextureView(&g.shadow) },
                wgpu::BindGroupEntry { binding: 4, resource: wgpu::BindingResource::Sampler(&pipes.compare) },
                wgpu::BindGroupEntry { binding: 5, resource: buffer.as_entire_binding() },
            ],
        });
        let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("tree grass"), timestamp_writes: None });
        pass.set_pipeline(cs);
        pass.set_bind_group(0, &bind, &[]);
        pass.dispatch_workgroups(n.div_ceil(64), 1, 1);
        drop(pass);
        g.blades = Some((buffer, n));
    }
    let grass = g.blades.clone();
    let bind = g.bind.clone();
    let (wood, leaves, ground) = ((g.wood.0.clone(), g.wood.1.clone(), g.wood.2), (g.leaves.0.clone(), g.leaves.1.clone(), g.leaves.2), (g.ground.0.clone(), g.ground.1.clone(), g.ground.2));
    // (The ground hides the tree from under it: not drawn.)
    let above = camera.eye.y > 0.05;
    let still = |pass: &mut wgpu::RenderPass| {
        pass.set_bind_group(0, &bind, &[]);
        pass.set_pipeline(&pipes.back);
        pass.draw(0..3, 0..1);
        let mut mesh = |pipe: &wgpu::RenderPipeline, (vb, ib, n): &(wgpu::Buffer, wgpu::Buffer, u32)| {
            if *n > 0 {
                pass.set_pipeline(pipe);
                pass.set_vertex_buffer(0, vb.slice(..));
                pass.set_index_buffer(ib.slice(..), wgpu::IndexFormat::Uint32);
                pass.draw_indexed(0..*n, 0, 0..1);
            }
        };
        mesh(&pipes.wood, &wood);
        if above {
            mesh(&pipes.ground, &ground);
        }
        mesh(&pipes.leaf, &leaves);
    };
    let sway = |pass: &mut wgpu::RenderPass| {
        if above && let Some((buffer, n)) = &grass
        {
            pass.set_bind_group(0, &bind, &[]);
            pass.set_pipeline(&pipes.grass);
            pass.set_vertex_buffer(0, buffer.slice(..));
            pass.draw(0..9, 0..blades.min(*n));
        }
    };
    let t = g.target(size);
    let view = |t: &wgpu::Texture| t.create_view(&Default::default());
    if time == 0.0 || !pipes.copies {
        t.still = None;
        let mut pass = begin(&mut encoder, &view(&t.color), &view(&t.depth), Some(&t.resolve), false);
        still(&mut pass);
        sway(&mut pass);
    } else {
        // Swaying: what stands still drawn again only when the camera moves.
        if t.still.as_ref().is_none_or(|s| s.2 != key) {
            let (color, depth) = match t.still.take() {
                Some((color, depth, _)) => (color, depth),
                None => (texture(&device, size, "tree preview still", COLOR, SAMPLES, wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC), texture(&device, size, "tree preview still depth", DEPTH, SAMPLES, wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC)),
            };
            let mut pass = begin(&mut encoder, &view(&color), &view(&depth), None, false);
            still(&mut pass);
            drop(pass);
            t.still = Some((color, depth, key));
        }
        let (color, depth, _) = t.still.as_ref().expect("drawn");
        let whole = wgpu::Extent3d { width: size[0], height: size[1], depth_or_array_layers: 1 };
        encoder.copy_texture_to_texture(color.as_image_copy(), t.color.as_image_copy(), whole);
        encoder.copy_texture_to_texture(depth.as_image_copy(), t.depth.as_image_copy(), whole);
        let mut pass = begin(&mut encoder, &view(&t.color), &view(&t.depth), Some(&t.resolve), true);
        sway(&mut pass);
    }
    queue.submit([encoder.finish()]);
}

/// The camera that shows `frame` in a view `size` points wide and tall as
/// `view` turns it (as `tree_view::Model::paint` does).
pub fn camera(frame: Frame, size: egui::Vec2, view: crate::tree_view::View, fov: f32) -> Camera {
    let (sy, cy) = view.yaw.sin_cos();
    let (sp, cp) = view.pitch.sin_cos();
    let tan = (fov * 0.5).tan();
    let aspect = size.x / size.y.max(1.0);
    let tall = frame.half_height * cp.abs() + frame.radius * sp.abs();
    let back = (tall / (0.85 * tan)).max(frame.radius / (0.92 * tan * aspect)) + frame.radius;
    let distance = back / view.zoom;
    let pan = Vec3::new(view.pan[0] * distance * tan, view.pan[1] * distance * tan, distance);
    let turn = Mat3::from_cols(Vec3::new(cy, 0.0, sy), Vec3::new(sy * sp, cp, -cy * sp), Vec3::new(-sy * cp, sp, cy * cp)).transpose();
    let view_m = Mat4::from_translation(-pan) * Mat4::from_mat3(turn) * Mat4::from_translation(-frame.centre);
    let near = (distance * 0.02).max(0.05);
    let far = distance + ground_reach(frame.radius * 1.5) * 1.6 + 1000.0;
    let proj = perspective(fov, aspect, near, far);
    let eye = frame.centre + turn.transpose() * pan;
    Camera { view_proj: proj * view_m, eye, scale: size.y * 0.5 / tan / distance }
}

/// A right-handed perspective, depth 0 to 1 from `near` to `far`.
fn perspective(fov: f32, aspect: f32, near: f32, far: f32) -> Mat4 {
    let f = 1.0 / (fov * 0.5).tan();
    let r = far / (near - far);
    Mat4::from_cols(Vec4::new(f / aspect, 0.0, 0.0, 0.0), Vec4::new(0.0, f, 0.0, 0.0), Vec4::new(0.0, 0.0, r, -1.0), Vec4::new(0.0, 0.0, r * near, 0.0))
}

/// A right-handed orthographic box, depth 0 to 1 from `near` to `far`.
fn orthographic(left: f32, right: f32, bottom: f32, top: f32, near: f32, far: f32) -> Mat4 {
    let (w, h, d) = (1.0 / (right - left), 1.0 / (top - bottom), 1.0 / (near - far));
    Mat4::from_cols(Vec4::new(2.0 * w, 0.0, 0.0, 0.0), Vec4::new(0.0, 2.0 * h, 0.0, 0.0), Vec4::new(0.0, 0.0, d, 0.0), Vec4::new(-(left + right) * w, -(top + bottom) * h, d * near, 1.0))
}

/// A right-handed view from `eye` towards `at`.
fn look_at(eye: Vec3, at: Vec3, up: Vec3) -> Mat4 {
    let f = (at - eye).normalize();
    let s = f.cross(up).normalize();
    let u = s.cross(f);
    Mat4::from_cols(Vec4::new(s.x, u.x, -f.x, 0.0), Vec4::new(s.y, u.y, -f.y, 0.0), Vec4::new(s.z, u.z, -f.z, 0.0), Vec4::new(-s.dot(eye), -u.dot(eye), f.dot(eye), 1.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn its_shader_is_valid() {
        let module = wgpu::naga::front::wgsl::parse_str(include_str!("tree_gpu.wgsl")).unwrap_or_else(|e| panic!("{}", e.emit_to_string(include_str!("tree_gpu.wgsl"))));
        wgpu::naga::valid::Validator::new(wgpu::naga::valid::ValidationFlags::all(), wgpu::naga::valid::Capabilities::empty()).validate(&module).expect("valid");
    }

    #[test]
    fn a_tree_is_closed_tubes_and_cards_over_its_ground() {
        let pl = massif_core::treegen::plant(&massif_core::treegen::TreePreset::Oak.params());
        let s = Scene::of(&pl, [122, 110, 96], [92, 122, 48], 0.0, 12.0);
        let (wv, wi) = &s.wood;
        assert!(wi.len() % 3 == 0 && wi.iter().all(|&i| (i as usize) < wv.len()));
        // Broad leaves two cards each, most of them.
        let n = s.leaves.1.len() / 6;
        assert!(n > pl.cards.len() * 3 / 2 && n < pl.cards.len() * 2, "{n} cards of {}", pl.cards.len());
        // The trunk flares at its foot and tapers up.
        let width = |y: f32| wv.iter().filter(|v| (v.pos[1] - y).abs() < 0.04).map(|v| v.pos[0].hypot(v.pos[2])).fold(0.0f32, f32::max);
        let r = pl.limbs[0][0].r;
        assert!(width(0.0) > r * 1.5 && width(0.0) > width(1.5) && width(1.5) > width(pl.height * 0.3), "{} {} {}", width(0.0), width(1.5), width(pl.height * 0.3));
        // Every face of the wood turned out from its branch.
        let outward = wi.chunks(3).filter(|t| {
            let [a, b, c] = [0, 1, 2].map(|k| Vec3::from(wv[t[k] as usize].pos));
            let n = (b - a).cross(c - a);
            // (A closed end's faces square to its normals: not inward either.)
            let sum = Vec3::from(wv[t[0] as usize].normal) + Vec3::from(wv[t[1] as usize].normal) + Vec3::from(wv[t[2] as usize].normal);
            n.length() < 1e-9 || n.normalize().dot(sum) > -0.01
        });
        let (good, all) = (outward.count(), wi.len() / 3);
        assert!(good as f32 > all as f32 * 0.98, "{good} of {all} faces turned out");
        // (Not all: the inside of a tight bend folds.)
    }
}
