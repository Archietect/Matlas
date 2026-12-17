// The slow change of the ground's shade across a field, shared by the 3D
// views and the path tracer so that both draw it the same: the tops of
// grass, dirt, sand, stone, cobblestone, stone bricks and the like lighter
// or darker, greener or yellower, in patches of 8 to 32 blocks, so that a
// wide field or a paved square does not show one texture repeated.

fn ground_hash(c: vec2<i32>) -> f32 {
    var h = u32(c.x) * 0x8da6b343u ^ u32(c.y) * 0xd8163841u;
    h = (h ^ (h >> 15u)) * 0x2c1b3c6du;
    h = (h ^ (h >> 12u)) * 0x297a2d39u;
    h = h ^ (h >> 15u);
    return f32(h >> 8u) / 16777216.0;
}

// Smooth value noise, 0 to 1, a lattice a unit apart.
fn ground_noise(p: vec2<f32>) -> f32 {
    let i = vec2<i32>(floor(p));
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let a = ground_hash(i);
    let b = ground_hash(i + vec2<i32>(1, 0));
    let c = ground_hash(i + vec2<i32>(0, 1));
    let d = ground_hash(i + vec2<i32>(1, 1));
    return mix(mix(a, b, u.x), mix(c, d, u.x), u.y);
}

// What multiplies the colour of a natural top at `xz` (in blocks):
// brightness ±15 %, a hue shift of ±5 % between green and yellow.
fn ground_patch(xz: vec2<f32>) -> vec3<f32> {
    let light = 0.6 * ground_noise(xz / 32.0) + 0.4 * ground_noise(xz / 8.0 + vec2<f32>(17.3, 5.1)) - 0.5;
    let hue = ground_noise(xz / 28.0 + vec2<f32>(-41.7, 23.9)) - 0.5;
    return (1.0 + 0.3 * light) * vec3<f32>(1.0 + 0.1 * hue, 1.0, 1.0 - 0.1 * hue);
}
