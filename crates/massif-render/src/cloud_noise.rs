//! The clouds' noise: a tileable 3D texture worked out once, which the
//! trace shader samples where it once hashed value noise at each octave of
//! each sample.
//!
//! As in cloud-lab (Lovis Odin, MIT; see THIRD_PARTY_NOTICES.md) and in the
//! Nubis clouds it follows, the shapes are Perlin noise eroded by Worley
//! cells. The texture's red is that Perlin-Worley noise, the billows'
//! shape. Its green, blue and alpha are Worley noise at three growing
//! frequencies: summed, they round the billows and wear their edges.

use std::sync::OnceLock;

/// Texels along each side of the texture.
pub const SIZE: usize = 64;

fn hash(x: i32, y: i32, z: i32, k: u32) -> u32 {
    let mut h = (x as u32).wrapping_mul(0x8da6_b343) ^ (y as u32).wrapping_mul(0xd816_3841) ^ (z as u32).wrapping_mul(0xcb1a_b31f) ^ k.wrapping_mul(0x165_667b1);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2c1b_3c6d);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297a_2d39);
    h ^ (h >> 15)
}

fn unit(h: u32) -> f32 {
    (h >> 8) as f32 / 16_777_216.0
}

/// Gradient noise of `p` (in cells), repeating every `period` cells, about
/// -1 to 1.
fn perlin(p: [f32; 3], period: i32) -> f32 {
    let i = p.map(|v| v.floor() as i32);
    let f = [p[0] - i[0] as f32, p[1] - i[1] as f32, p[2] - i[2] as f32];
    let fade = f.map(|t| t * t * t * (t * (t * 6.0 - 15.0) + 10.0));
    let grad = |dx: i32, dy: i32, dz: i32| {
        let c = [(i[0] + dx).rem_euclid(period), (i[1] + dy).rem_euclid(period), (i[2] + dz).rem_euclid(period)];
        let h = hash(c[0], c[1], c[2], 7);
        // One of the twelve edges of a cube.
        let g: [f32; 3] = match h % 12 {
            0 => [1.0, 1.0, 0.0],
            1 => [-1.0, 1.0, 0.0],
            2 => [1.0, -1.0, 0.0],
            3 => [-1.0, -1.0, 0.0],
            4 => [1.0, 0.0, 1.0],
            5 => [-1.0, 0.0, 1.0],
            6 => [1.0, 0.0, -1.0],
            7 => [-1.0, 0.0, -1.0],
            8 => [0.0, 1.0, 1.0],
            9 => [0.0, -1.0, 1.0],
            10 => [0.0, 1.0, -1.0],
            _ => [0.0, -1.0, -1.0],
        };
        g[0] * (f[0] - dx as f32) + g[1] * (f[1] - dy as f32) + g[2] * (f[2] - dz as f32)
    };
    let lerp = |a: f32, b: f32, t: f32| a + (b - a) * t;
    let x00 = lerp(grad(0, 0, 0), grad(1, 0, 0), fade[0]);
    let x10 = lerp(grad(0, 1, 0), grad(1, 1, 0), fade[0]);
    let x01 = lerp(grad(0, 0, 1), grad(1, 0, 1), fade[0]);
    let x11 = lerp(grad(0, 1, 1), grad(1, 1, 1), fade[0]);
    lerp(lerp(x00, x10, fade[1]), lerp(x01, x11, fade[1]), fade[2])
}

/// Worley noise of `p` (in cells), repeating every `period` cells: 1 at a
/// cell's point, falling to 0 a cell away.
fn worley(p: [f32; 3], period: i32, seed: u32) -> f32 {
    let i = p.map(|v| v.floor() as i32);
    let mut best = f32::MAX;
    for dz in -1..=1 {
        for dy in -1..=1 {
            for dx in -1..=1 {
                let c = [i[0] + dx, i[1] + dy, i[2] + dz];
                let w = c.map(|v| v.rem_euclid(period));
                let h = hash(w[0], w[1], w[2], seed);
                let point = [c[0] as f32 + unit(h), c[1] as f32 + unit(hash(w[0], w[1], w[2], seed + 1)), c[2] as f32 + unit(hash(w[0], w[1], w[2], seed + 2))];
                let d = (point[0] - p[0]).powi(2) + (point[1] - p[1]).powi(2) + (point[2] - p[2]).powi(2);
                best = best.min(d);
            }
        }
    }
    1.0 - best.sqrt().min(1.0)
}

fn worley_fbm(p: [f32; 3], period: i32, seed: u32) -> f32 {
    let at = |k: i32| worley(p.map(|v| v * k as f32), period * k, seed + k as u32 * 3);
    at(1) * 0.625 + at(2) * 0.25 + at(4) * 0.125
}

fn remap(v: f32, lo: f32, hi: f32) -> f32 {
    ((v - lo) / (hi - lo)).clamp(0.0, 1.0)
}

/// The texture's texels, RGBA, x fastest then y then z.
pub fn texels() -> &'static [u8] {
    static TEXELS: OnceLock<Vec<u8>> = OnceLock::new();
    TEXELS.get_or_init(|| {
        let n = SIZE;
        let mut out = vec![0u8; n * n * n * 4];
        let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
        std::thread::scope(|s| {
            for (z, slab) in out.chunks_mut(n * n * 4).enumerate() {
                s.spawn(move || {
                    for y in 0..n {
                        for x in 0..n {
                            let u = [x as f32 / n as f32, y as f32 / n as f32, z as f32 / n as f32];
                            let at = |k: i32| u.map(|v| v * k as f32);
                            let mut fbm = 0.0;
                            let mut amp = 1.0;
                            for k in [4, 8, 16] {
                                fbm += amp * perlin(at(k), k);
                                amp *= 0.5;
                            }
                            let shape = (fbm / 1.75 * 0.9 + 0.5).clamp(0.0, 1.0);
                            let cells = worley_fbm(at(4), 4, 11);
                            let red = remap(shape, -(1.0 - cells) * 0.9, 1.0);
                            let texel = &mut slab[(y * n + x) * 4..][..4];
                            texel[0] = byte(red);
                            texel[1] = byte(worley_fbm(at(4), 4, 23));
                            texel[2] = byte(worley_fbm(at(8), 8, 37));
                            texel[3] = byte(worley_fbm(at(16), 16, 51));
                        }
                    }
                });
            }
        });
        out
    })
}

/// The texture on the graphics card, and a sampler that repeats it.
pub fn upload(device: &wgpu::Device, queue: &wgpu::Queue) -> (wgpu::TextureView, wgpu::Sampler) {
    let n = SIZE as u32;
    let size = wgpu::Extent3d { width: n, height: n, depth_or_array_layers: n };
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("massif render cloud noise"),
        size,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D3,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    queue.write_texture(
        wgpu::TexelCopyTextureInfo { texture: &texture, mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
        texels(),
        wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(n * 4), rows_per_image: Some(n) },
        size,
    );
    let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
        label: Some("massif render cloud noise"),
        address_mode_u: wgpu::AddressMode::Repeat,
        address_mode_v: wgpu::AddressMode::Repeat,
        address_mode_w: wgpu::AddressMode::Repeat,
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        ..Default::default()
    });
    (texture.create_view(&Default::default()), sampler)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The noise wraps: a texel's neighbours across an edge are as close in
    /// value as those inside, so the clouds show no seams.
    #[test]
    fn the_cloud_noise_tiles_without_seams() {
        let t = texels();
        let n = SIZE;
        let at = |x: usize, y: usize, z: usize, c: usize| t[((z * n + y) * n + x) * 4 + c] as i32;
        for c in 0..4 {
            let mut inside = 0;
            let mut across = 0;
            for z in 0..n {
                for y in 0..n {
                    inside += (at(n / 2, y, z, c) - at(n / 2 - 1, y, z, c)).abs();
                    across += (at(0, y, z, c) - at(n - 1, y, z, c)).abs();
                }
            }
            assert!((across as f64) < inside as f64 * 1.5 + 1.0, "channel {c}: {across} across the edge, {inside} inside");
        }
        // Not flat: the shapes span most of the range.
        let reds: Vec<u8> = t.chunks(4).map(|p| p[0]).collect();
        let (lo, hi) = (reds.iter().min().unwrap(), reds.iter().max().unwrap());
        assert!(*hi as i32 - *lo as i32 > 150, "the billows' noise spans {lo}..{hi}");
    }
}
