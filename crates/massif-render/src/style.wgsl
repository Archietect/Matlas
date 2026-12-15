// Render styles: a post-process over the image the path tracer shows (its
// samples denoised and tone mapped, sRGB). Natural leaves it as it is;
// Dramatic grades it; Hand-painted paints it.
//
// Hand-painted first works the image out at a smaller scale, about 540 rows
// whatever its size, so that a still and the view look alike: an
// anisotropic Kuwahara filter (Kyprianidis et al., with polynomial weights)
// lays flat patches along the image's own flow. Then, at the image's size,
// the light falls into a few soft bands, warm in the light and cool in the
// shade, and brush strokes cover it: one dab to a cell of a grid fixed to
// the screen, each laid along the flow, in the colour of the paint where it
// starts, with bristles and ragged ends, and kept off what is of another
// colour so that the shapes stay. Dark outlines are painted here and there,
// on a canvas's grain. Nothing depends on time: a still view never
// flickers, and the strokes stay where they are on the screen.
//
// Passes, one layout: `down_main` (the image at the working scale),
// `tensor_main` (its structure tensor), `flow_main` (the tensor smoothed:
// the flow's direction and strength), `kuwahara_main` (the patches), then
// `paint_main` at the image's size (the grade or the paint).

struct Params {
    size: vec2<u32>,
    // 1 Dramatic, 2 Hand-painted.
    style: u32,
    // The Kuwahara filter's radius, in work pixels.
    radius: u32,
    // The first row the pass draws (a large image is drawn in bands).
    y0: u32,
    // The image's pixels a work pixel covers across.
    scale: u32,
    // The size of the textures the patches are worked out in.
    work: vec2<u32>,
}

@group(0) @binding(0) var<uniform> P: Params;
@group(0) @binding(1) var src: texture_2d<f32>;
@group(0) @binding(2) var in_a: texture_2d<f32>;
@group(0) @binding(3) var in_b: texture_2d<f32>;
@group(0) @binding(4) var out16: texture_storage_2d<rgba16float, write>;
@group(0) @binding(5) var out8: texture_storage_2d<rgba8unorm, write>;

fn source(p: vec2<i32>) -> vec3<f32> {
    return textureLoad(src, clamp(p, vec2<i32>(0), vec2<i32>(P.size) - 1), 0).rgb;
}

fn in_work(p: vec2<i32>) -> vec2<i32> {
    return clamp(p, vec2<i32>(0), vec2<i32>(P.work) - 1);
}

fn a_at(p: vec2<i32>) -> vec4<f32> {
    return textureLoad(in_a, in_work(p), 0);
}

fn b_at(p: vec2<i32>) -> vec4<f32> {
    return textureLoad(in_b, in_work(p), 0);
}

fn luma(c: vec3<f32>) -> f32 {
    return dot(c, vec3<f32>(0.2126, 0.7152, 0.0722));
}

fn hash(p: vec2<f32>) -> f32 {
    let q = fract(p * vec2<f32>(0.1031, 0.1030));
    let r = q + dot(q, q.yx + 33.33);
    return fract((r.x + r.y) * r.x);
}

// Value noise, smooth, about a cell of `scale` pixels.
fn vnoise(p: vec2<f32>, scale: f32) -> f32 {
    let x = p / scale;
    let i = floor(x);
    let f = x - i;
    let u = f * f * (3.0 - 2.0 * f);
    let a = hash(i);
    let b = hash(i + vec2<f32>(1.0, 0.0));
    let c = hash(i + vec2<f32>(0.0, 1.0));
    let d = hash(i + vec2<f32>(1.0, 1.0));
    return mix(mix(a, b, u.x), mix(c, d, u.x), u.y);
}

// ---- the image at the working scale ---------------------------------------

@compute @workgroup_size(8, 8)
fn down_main(@builtin(global_invocation_id) id: vec3<u32>) {
    if (id.x >= P.work.x || id.y >= P.work.y) { return; }
    let s = i32(P.scale);
    let o = vec2<i32>(id.xy) * s;
    var sum = vec3<f32>(0.0);
    for (var y = 0; y < s; y += 1) {
        for (var x = 0; x < s; x += 1) {
            sum += source(o + vec2<i32>(x, y));
        }
    }
    textureStore(out16, vec2<i32>(id.xy), vec4<f32>(sum / f32(s * s), 1.0));
}

// ---- the structure tensor and the flow ------------------------------------

@compute @workgroup_size(8, 8)
fn tensor_main(@builtin(global_invocation_id) id: vec3<u32>) {
    if (id.x >= P.work.x || id.y >= P.work.y) { return; }
    let p = vec2<i32>(id.xy);
    let a = luma(a_at(p + vec2<i32>(-1, -1)).rgb);
    let b = luma(a_at(p + vec2<i32>(0, -1)).rgb);
    let c = luma(a_at(p + vec2<i32>(1, -1)).rgb);
    let d = luma(a_at(p + vec2<i32>(-1, 0)).rgb);
    let f = luma(a_at(p + vec2<i32>(1, 0)).rgb);
    let g = luma(a_at(p + vec2<i32>(-1, 1)).rgb);
    let h = luma(a_at(p + vec2<i32>(0, 1)).rgb);
    let i = luma(a_at(p + vec2<i32>(1, 1)).rgb);
    let gx = (c + 2.0 * f + i - a - 2.0 * d - g) * 0.25;
    let gy = (g + 2.0 * h + i - a - 2.0 * b - c) * 0.25;
    // (Its own lightness after it, for the flow to keep.)
    textureStore(out16, p, vec4<f32>(gx * gx, gx * gy, gy * gy, luma(a_at(p).rgb)));
}

// The tensor smoothed over a few pixels: its flow's direction (along the
// edges, a unit vector), how strongly the image has one, 0 to 1, and the
// working image's lightness (what the paint follows the image's edges by).
@compute @workgroup_size(8, 8)
fn flow_main(@builtin(global_invocation_id) id: vec3<u32>) {
    if (id.x >= P.work.x || id.y >= P.work.y) { return; }
    let p = vec2<i32>(id.xy);
    var e = vec3<f32>(0.0);
    var wsum = 0.0;
    for (var y = -3; y <= 3; y += 1) {
        for (var x = -3; x <= 3; x += 1) {
            let w = exp(-f32(x * x + y * y) / 8.0);
            e += a_at(p + vec2<i32>(x, y)).xyz * w;
            wsum += w;
        }
    }
    e /= wsum;
    let root = sqrt((e.x - e.z) * (e.x - e.z) + 4.0 * e.y * e.y);
    let l1 = 0.5 * (e.x + e.z + root);
    let l2 = 0.5 * (e.x + e.z - root);
    var t = vec2<f32>(l1 - e.x, -e.y);
    if (dot(t, t) < 1e-12) {
        t = vec2<f32>(0.0, 1.0);
    }
    t = normalize(t);
    let a = select(0.0, (l1 - l2) / (l1 + l2), l1 + l2 > 1e-9);
    textureStore(out16, p, vec4<f32>(t, a, a_at(p).w));
}

// ---- the patches: anisotropic Kuwahara ------------------------------------

// Four of the eight sectors at once: the mean colour of each weighted by
// how flat it is (the weighted colour, the weights' sum).
fn sectors(n: vec4<f32>, r: vec4<f32>, g: vec4<f32>, b: vec4<f32>, rr: vec4<f32>, gg: vec4<f32>, bb: vec4<f32>) -> vec4<f32> {
    let some = n > vec4<f32>(0.0);
    let inv = select(vec4<f32>(0.0), 1.0 / max(n, vec4<f32>(1e-12)), some);
    let mr = r * inv;
    let mg = g * inv;
    let mb = b * inv;
    let spread = abs(rr * inv - mr * mr) + abs(gg * inv - mg * mg) + abs(bb * inv - mb * mb);
    // 1 / (1 + (hardness · 1000 · σ²)^(sharpness / 2)), hardness and
    // sharpness 8.
    let x = 8000.0 * spread;
    let x2 = x * x;
    let w = select(vec4<f32>(0.0), 1.0 / (1.0 + x2 * x2), some);
    return vec4<f32>(dot(mr, w), dot(mg, w), dot(mb, w), dot(w, vec4<f32>(1.0)));
}

@compute @workgroup_size(8, 8)
fn kuwahara_main(@builtin(global_invocation_id) id: vec3<u32>) {
    let row = id.y + P.y0;
    if (id.x >= P.work.x || row >= P.work.y) { return; }
    let p = vec2<i32>(i32(id.x), i32(row));
    let fl = b_at(p).xyz;
    let radius = f32(P.radius);
    let a = radius * clamp(1.0 + fl.z, 0.1, 2.0);
    let b = radius * clamp(1.0 / (1.0 + fl.z), 0.1, 2.0);
    let phi = -atan2(fl.y, fl.x);
    let cp = cos(phi);
    let sp = sin(phi);
    let max_x = i32(sqrt(a * a * cp * cp + b * b * sp * sp));
    let max_y = i32(sqrt(a * a * sp * sp + b * b * cp * cp));
    let zeta = 2.0 / radius;
    let sz = sin(0.58);
    let eta = (zeta + cos(0.58)) / (sz * sz);
    // Sums over the eight sectors, four to a vector: 0, 2, 4, 6 in the
    // first of each pair, 1, 3, 5, 7 in the second.
    var n0 = vec4<f32>(0.0);
    var n1 = vec4<f32>(0.0);
    var r0 = vec4<f32>(0.0);
    var r1 = vec4<f32>(0.0);
    var g0 = vec4<f32>(0.0);
    var g1 = vec4<f32>(0.0);
    var b0 = vec4<f32>(0.0);
    var b1 = vec4<f32>(0.0);
    var rr0 = vec4<f32>(0.0);
    var rr1 = vec4<f32>(0.0);
    var gg0 = vec4<f32>(0.0);
    var gg1 = vec4<f32>(0.0);
    var bb0 = vec4<f32>(0.0);
    var bb1 = vec4<f32>(0.0);
    for (var y = -max_y; y <= max_y; y += 1) {
        for (var x = -max_x; x <= max_x; x += 1) {
            let o = vec2<f32>(f32(x), f32(y));
            // Into the ellipse's frame, scaled to a disc of radius 0.5.
            let v = vec2<f32>((cp * o.x - sp * o.y) * 0.5 / a, (sp * o.x + cp * o.y) * 0.5 / b);
            let vv = dot(v, v);
            if (vv > 0.25) { continue; }
            let c = a_at(p + vec2<i32>(x, y)).rgb;
            let vxx = zeta - eta * v.x * v.x;
            let vyy = zeta - eta * v.y * v.y;
            let z0 = max(vec4<f32>(0.0), vec4<f32>(v.y + vxx, -v.x + vyy, -v.y + vxx, v.x + vyy));
            let u = 0.70710678 * vec2<f32>(v.x - v.y, v.x + v.y);
            let uxx = zeta - eta * u.x * u.x;
            let uyy = zeta - eta * u.y * u.y;
            let z1 = max(vec4<f32>(0.0), vec4<f32>(u.y + uxx, -u.x + uyy, -u.y + uxx, u.x + uyy));
            var w0 = z0 * z0;
            var w1 = z1 * z1;
            let k = exp(-3.125 * vv) / max(dot(w0 + w1, vec4<f32>(1.0)), 1e-6);
            w0 *= k;
            w1 *= k;
            n0 += w0;
            n1 += w1;
            r0 += w0 * c.r;
            r1 += w1 * c.r;
            g0 += w0 * c.g;
            g1 += w1 * c.g;
            b0 += w0 * c.b;
            b1 += w1 * c.b;
            rr0 += w0 * (c.r * c.r);
            rr1 += w1 * (c.r * c.r);
            gg0 += w0 * (c.g * c.g);
            gg1 += w1 * (c.g * c.g);
            bb0 += w0 * (c.b * c.b);
            bb1 += w1 * (c.b * c.b);
        }
    }
    let out = sectors(n0, r0, g0, b0, rr0, gg0, bb0) + sectors(n1, r1, g1, b1, rr1, gg1, bb1);
    let col = select(a_at(p).rgb, out.rgb / out.w, out.w > 0.0);
    textureStore(out16, p, vec4<f32>(col, 1.0));
}

// ---- the grade and the paint ----------------------------------------------

fn saturate_by(c: vec3<f32>, k: f32) -> vec3<f32> {
    let l = luma(c);
    return max(mix(vec3<f32>(l), c, k), vec3<f32>(0.0));
}

// How far from the middle of the picture, 0 to about 1 in its corners.
fn vignette(p: vec2<i32>) -> f32 {
    let uv = (vec2<f32>(p) + 0.5) / vec2<f32>(P.size) - 0.5;
    let aspect = f32(P.size.x) / f32(P.size.y);
    return length(vec2<f32>(uv.x * aspect / max(aspect, 1.0), uv.y)) * 1.414;
}

fn dramatic(p: vec2<i32>) -> vec3<f32> {
    var c = source(p);
    // A steeper S curve about the middle: deeper shadows, brighter lights.
    let l = luma(c);
    let curved = l + 0.55 * (smoothstep(0.0, 1.0, l) - l) - 0.04 * (1.0 - l) * (1.0 - l);
    c = c * (max(curved, 0.0) / max(l, 1e-4));
    // Warm lights, cool deep shadows; a little more colour.
    let lit = smoothstep(0.35, 0.95, l);
    let shade = 1.0 - smoothstep(0.0, 0.35, l);
    c = c * mix(vec3<f32>(1.0), vec3<f32>(1.08, 1.0, 0.86), lit);
    c = c * mix(vec3<f32>(1.0), vec3<f32>(0.9, 0.97, 1.08), shade * 0.8);
    c = saturate_by(c, 1.14);
    // A light vignette.
    let v = vignette(p);
    c = c * (1.0 - 0.32 * smoothstep(0.45, 1.25, v));
    return c;
}

// The patches at a point of the image (in its pixels), bilinear.
fn patch_at(pf: vec2<f32>) -> vec3<f32> {
    let u = pf / f32(P.scale) - 0.5;
    let fl = floor(u);
    let f = u - fl;
    let i = vec2<i32>(fl);
    let a = b_at(i).rgb;
    let b = b_at(i + vec2<i32>(1, 0)).rgb;
    let c = b_at(i + vec2<i32>(0, 1)).rgb;
    let d = b_at(i + vec2<i32>(1, 1)).rgb;
    return mix(mix(a, b, f.x), mix(c, d, f.x), f.y);
}

// The patches at a pixel of the image, of the work pixels around it those
// whose lightness is near `guide`, the image's own there: the patches' edges
// where the image has them, sharp at its size (a joint bilateral upsampling).
fn patch_guided(pf: vec2<f32>, guide: f32) -> vec3<f32> {
    let u = pf / f32(P.scale) - 0.5;
    let fl = floor(u);
    let f = u - fl;
    let i = vec2<i32>(fl);
    let w = vec4<f32>((1.0 - f.x) * (1.0 - f.y), f.x * (1.0 - f.y), (1.0 - f.x) * f.y, f.x * f.y) + 1e-3;
    let d = vec4<f32>(a_at(i).w, a_at(i + vec2<i32>(1, 0)).w, a_at(i + vec2<i32>(0, 1)).w, a_at(i + vec2<i32>(1, 1)).w) - guide;
    let k = w * exp(-d * d * 100.0);
    let sum = b_at(i).rgb * k.x + b_at(i + vec2<i32>(1, 0)).rgb * k.y + b_at(i + vec2<i32>(0, 1)).rgb * k.z + b_at(i + vec2<i32>(1, 1)).rgb * k.w;
    return sum / max(dot(k, vec4<f32>(1.0)), 1e-12);
}

// The work pixel under a point of the image.
fn work_px(pf: vec2<f32>) -> vec2<i32> {
    return vec2<i32>(floor(pf / f32(P.scale)));
}

// Plateaus at (i + 1/2) / n, soft steps between them at i / n.
fn bands(v: f32, n: f32, soft: f32) -> f32 {
    let x = v * n - 0.5;
    let i = floor(x);
    return (i + 0.5 + smoothstep(0.5 - soft, 0.5 + soft, x - i)) / n;
}

// The paint's colour for a colour of the patches: its light in a few soft
// bands, warm in the light and cool in the shade, the darks coloured, a
// little more colour.
fn tone(c: vec3<f32>) -> vec3<f32> {
    let v = luma(c);
    let level = 0.05 + 0.95 * mix(v, bands(v, 4.0, 0.2), 0.7);
    let gain = level / max(v, 0.02);
    // A deep shade lifted much shows its colour less (the blue of the sky
    // that lights it, say).
    var o = mix(vec3<f32>(level), c * gain, clamp(1.5 / gain, 0.4, 1.0));
    let lit = smoothstep(0.3, 0.7, level);
    o = o * mix(vec3<f32>(0.95, 0.99, 1.05), vec3<f32>(1.06, 1.0, 0.9), lit);
    return saturate_by(o, 1.12);
}

fn pcg(v: u32) -> u32 {
    let state = v * 747796405u + 2891336453u;
    let word = ((state >> ((state >> 28u) + 4u)) ^ state) * 277803737u;
    return (word >> 22u) ^ word;
}

// The next of a cell's random numbers, 0 to 1.
fn next(h: ptr<function, u32>) -> f32 {
    *h = pcg(*h);
    return f32(*h >> 8u) / 16777216.0;
}

fn hash1(x: f32) -> f32 {
    return fract(sin(x * 127.1) * 43758.5453);
}

fn noise1(x: f32) -> f32 {
    let i = floor(x);
    let f = x - i;
    return mix(hash1(i), hash1(i + 1.0), f * f * (3.0 - 2.0 * f));
}

// A stroke's direction: along the flow where the image has one, else a
// common slant, a little different from one stroke to the next. (In
// doubled angles, so that a direction and its opposite agree.)
fn stroke_dir(fl: vec3<f32>, slant: f32, jitter: f32) -> vec2<f32> {
    let t = fl.xy;
    let along = vec2<f32>(t.x * t.x - t.y * t.y, 2.0 * t.x * t.y);
    let usual = vec2<f32>(cos(2.0 * slant), sin(2.0 * slant));
    let m = mix(usual, along, smoothstep(0.05, 0.4, fl.z));
    let angle = 0.5 * atan2(m.y, m.x) + jitter;
    return vec2<f32>(cos(angle), sin(angle));
}

fn painted(p: vec2<i32>) -> vec3<f32> {
    let pf = vec2<f32>(p) + 0.5;
    let h = f32(P.size.y);
    let own_raw = patch_guided(pf, luma(source(p)));
    let own = tone(own_raw);
    // The strokes: a dab to a cell, laid over the others in a random order;
    // each covers what is near its own colour (a soft depth test: the
    // dab on top weighs the most).
    let cell = max(3.0, h / 150.0);
    let pc = vec2<i32>(floor(pf / cell));
    var acc = vec4<f32>(own * 0.002, 0.002);
    for (var dy = -3; dy <= 3; dy += 1) {
        for (var dx = -3; dx <= 3; dx += 1) {
            let c = pc + vec2<i32>(dx, dy);
            var seed = pcg(pcg(bitcast<u32>(c.x)) ^ bitcast<u32>(c.y));
            let centre = (vec2<f32>(c) + vec2<f32>(next(&seed), next(&seed))) * cell;
            let d = pf - centre;
            if (dot(d, d) > 4.0 * cell * cell) { continue; }
            let fl = textureLoad(in_a, in_work(work_px(centre)), 0).xyz;
            let t = stroke_dir(fl, 0.35 + 0.5 * (next(&seed) - 0.5), 0.2 * (next(&seed) - 0.5));
            // Longer strokes where the image is flat.
            let half_len = cell * (1.2 + 0.8 * (1.0 - fl.z)) * (0.85 + 0.15 * next(&seed));
            let half_wide = cell * (0.45 + 0.25 * next(&seed));
            let u = dot(d, t) / half_len;
            let v = (t.x * d.y - t.y * d.x) / half_wide;
            // Bristles: streaks along the stroke, of different lengths at
            // its ends.
            let bristle = noise1(v * 4.0 + 37.0 * next(&seed));
            let shape = u * u * (0.75 + 0.5 * bristle) + v * v;
            if (shape >= 1.0) { continue; }
            let paint = tone(textureLoad(in_b, in_work(work_px(centre)), 0).rgb);
            let near = 1.0 - smoothstep(0.1, 0.2, length(paint - own));
            let alpha = (1.0 - smoothstep(0.6, 1.0, shape)) * near;
            let shade = (0.95 + 0.1 * bristle) * (0.96 + 0.08 * next(&seed));
            let w = alpha * exp(10.0 * next(&seed));
            acc += vec4<f32>(paint * shade * w, w);
        }
    }
    var col = acc.rgb / acc.w;
    // Outlines here and there: where the patches change much, in a darker
    // paint of the darker side, faded in and out along the image.
    let s = f32(P.scale);
    let l = patch_at(pf - vec2<f32>(s, 0.0));
    let r = patch_at(pf + vec2<f32>(s, 0.0));
    let up = patch_at(pf - vec2<f32>(0.0, s));
    let dn = patch_at(pf + vec2<f32>(0.0, s));
    let g = length(r - l) + length(dn - up);
    let places = smoothstep(0.3, 0.6, vnoise(pf, h / 12.0)) * (0.6 + 0.4 * vnoise(pf, h / 50.0));
    let ink = tone(min(min(l, r), min(up, dn))) * 0.45 + vec3<f32>(0.03, 0.02, 0.02);
    col = mix(col, ink, smoothstep(0.35, 0.6, g) * places * 0.85);
    // The canvas's grain.
    let k = 6.2831853 / max(2.0, h / 300.0);
    let weave = sin(pf.x * k) * sin(pf.y * k);
    let grain = vnoise(pf, max(1.0, h / 700.0)) - 0.5;
    return col * (1.0 + 0.02 * weave + 0.05 * grain);
}

@compute @workgroup_size(8, 8)
fn paint_main(@builtin(global_invocation_id) id: vec3<u32>) {
    let row = id.y + P.y0;
    if (id.x >= P.size.x || row >= P.size.y) { return; }
    let p = vec2<i32>(i32(id.x), i32(row));
    var c: vec3<f32>;
    if (P.style == 2u) {
        c = painted(p);
    } else if (P.style == 1u) {
        c = dramatic(p);
    } else {
        c = source(p);
    }
    textureStore(out8, p, vec4<f32>(clamp(c, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0));
}
