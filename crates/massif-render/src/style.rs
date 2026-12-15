//! Render styles, a post-process over the image the path tracer shows (its
//! samples denoised and tone mapped): Natural leaves it as traced, Dramatic
//! grades it (deeper shadows, warm lights, a vignette), Hand-painted paints
//! it (flat patches along the image's flow, light in soft bands, warm light
//! and cool shade, brush strokes, outlines here and there). See
//! `style.wgsl`. The view and the stills and animations saved go through
//! the same passes on the graphics card, worked at the same scale for the
//! image's height, so that they look alike; nothing in them changes from
//! one frame to the next unless the image does.

use std::sync::Mutex;

/// The styles, in the order the setting lists them.
pub const STYLES: [&str; 3] = ["Natural", "Dramatic", "Hand-painted"];
pub const NATURAL: u32 = 0;
pub const DRAMATIC: u32 = 1;
pub const PAINTED: u32 = 2;

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Params {
    size: [u32; 2],
    style: u32,
    /// The Kuwahara filter's radius, in work pixels.
    radius: u32,
    /// The first row a pass draws (a large image is drawn a band at a
    /// time).
    y0: u32,
    /// The image's pixels a work pixel covers across.
    scale: u32,
    /// The size of the textures the patches are worked out in.
    work: [u32; 2],
}

/// The textures Hand-painted works in, for one size: the image at the
/// working scale, its structure tensor, its flow and the patches.
struct Work {
    size: [u32; 2],
    base: wgpu::Texture,
    tensor: wgpu::Texture,
    flow: wgpu::Texture,
    patches: wgpu::Texture,
}

/// The style passes on a graphics card. A clone (the device's handles, its
/// own textures to work in) styles the stills and animations written on a
/// thread of their own.
pub struct Stylizer {
    device: wgpu::Device,
    queue: wgpu::Queue,
    layout: wgpu::BindGroupLayout,
    down: wgpu::ComputePipeline,
    tensor: wgpu::ComputePipeline,
    flow: wgpu::ComputePipeline,
    kuwahara: wgpu::ComputePipeline,
    paint: wgpu::ComputePipeline,
    /// 1 × 1 stand-ins for the bindings a pass does not use: one to
    /// read, one of each format to write (a texture is never both in a
    /// pass).
    spare: wgpu::Texture,
    spare16: wgpu::Texture,
    spare8: wgpu::Texture,
    work: Mutex<Option<Work>>,
}

impl Clone for Stylizer {
    fn clone(&self) -> Self {
        Self {
            device: self.device.clone(),
            queue: self.queue.clone(),
            layout: self.layout.clone(),
            down: self.down.clone(),
            tensor: self.tensor.clone(),
            flow: self.flow.clone(),
            kuwahara: self.kuwahara.clone(),
            paint: self.paint.clone(),
            spare: self.spare.clone(),
            spare16: self.spare16.clone(),
            spare8: self.spare8.clone(),
            work: Mutex::new(None),
        }
    }
}

fn texture(device: &wgpu::Device, label: &str, size: [u32; 2], format: wgpu::TextureFormat, usage: wgpu::TextureUsages) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d { width: size[0].max(1), height: size[1].max(1), depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage,
        view_formats: &[],
    })
}

const WORK_USAGE: wgpu::TextureUsages = wgpu::TextureUsages::STORAGE_BINDING.union(wgpu::TextureUsages::TEXTURE_BINDING);

/// The Kuwahara filter's radius for an image `height` pixels high, in its
/// pixels: its patches as large on a still as in the view.
pub fn radius_for(height: u32) -> u32 {
    (height as f32 / 135.0).round().max(3.0) as u32
}

/// The working scale for a radius of [`radius_for`]: the patches are worked
/// out with a radius of about 4 in an image that many times smaller (about
/// 540 rows, whatever the image's size).
fn scale_for(radius: u32) -> u32 {
    (radius as f32 / 4.0).round().max(1.0) as u32
}

/// Pixels the Kuwahara filter reads in one job for the graphics card, at
/// most, and pixels the paint is laid on: a large still is drawn a band of
/// rows at a time (the card's watchdog stops long jobs).
const BAND_TAPS: u64 = 1_500_000_000;
const BAND_PIXELS: u64 = 4_000_000;

/// What a pass reads and writes: the textures read (besides the image),
/// the one it writes.
struct Pass<'a> {
    pipeline: &'a wgpu::ComputePipeline,
    reads: [&'a wgpu::TextureView; 2],
    out16: &'a wgpu::TextureView,
    out8: &'a wgpu::TextureView,
}

impl Stylizer {
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue) -> Self {
        Self::with_source(device, queue, include_str!("style.wgsl"))
    }

    /// The passes of `source`, another version of `style.wgsl` (the tests'
    /// MASSIF_STYLE_WGSL, to try one without building again).
    pub fn with_source(device: &wgpu::Device, queue: &wgpu::Queue, source: &str) -> Self {
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("massif render style"), source: wgpu::ShaderSource::Wgsl(source.into()) });
        let read = |binding: u32| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::COMPUTE,
            ty: wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Float { filterable: false }, view_dimension: wgpu::TextureViewDimension::D2, multisampled: false },
            count: None,
        };
        let write = |binding: u32, format: wgpu::TextureFormat| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::COMPUTE,
            ty: wgpu::BindingType::StorageTexture { access: wgpu::StorageTextureAccess::WriteOnly, format, view_dimension: wgpu::TextureViewDimension::D2 },
            count: None,
        };
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("massif render style"),
            entries: &[
                wgpu::BindGroupLayoutEntry { binding: 0, visibility: wgpu::ShaderStages::COMPUTE, ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None }, count: None },
                read(1),
                read(2),
                read(3),
                write(4, wgpu::TextureFormat::Rgba16Float),
                write(5, wgpu::TextureFormat::Rgba8Unorm),
            ],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some("massif render style"), bind_group_layouts: &[Some(&layout)], immediate_size: 0 });
        let pipeline = |entry: &str| device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor { label: Some("massif render style"), layout: Some(&pipeline_layout), module: &module, entry_point: Some(entry), compilation_options: Default::default(), cache: None });
        Self {
            device: device.clone(),
            queue: queue.clone(),
            down: pipeline("down_main"),
            tensor: pipeline("tensor_main"),
            flow: pipeline("flow_main"),
            kuwahara: pipeline("kuwahara_main"),
            paint: pipeline("paint_main"),
            spare: texture(device, "massif render style spare", [1, 1], wgpu::TextureFormat::Rgba16Float, WORK_USAGE),
            spare16: texture(device, "massif render style spare", [1, 1], wgpu::TextureFormat::Rgba16Float, WORK_USAGE),
            spare8: texture(device, "massif render style spare", [1, 1], wgpu::TextureFormat::Rgba8Unorm, WORK_USAGE),
            layout,
            work: Mutex::new(None),
        }
    }

    /// The textures to work in at `size` (the working scale's), made again
    /// when it changes: the image, its tensor, its flow, the patches.
    fn work(&self, size: [u32; 2]) -> [wgpu::TextureView; 4] {
        let mut work = self.work.lock().unwrap_or_else(|e| e.into_inner());
        if work.as_ref().is_none_or(|w| w.size != size) {
            let make = |label| texture(&self.device, label, size, wgpu::TextureFormat::Rgba16Float, WORK_USAGE);
            *work = Some(Work { size, base: make("massif render style base"), tensor: make("massif render style tensor"), flow: make("massif render style flow"), patches: make("massif render style patches") });
        }
        let w = work.as_ref().expect("made above");
        [&w.base, &w.tensor, &w.flow, &w.patches].map(|t| t.create_view(&Default::default()))
    }

    /// Encode `pass` over the rows `y0..y1` of `width` columns (the image's
    /// or the working scale's, as the pass draws), `params.y0` being `y0`.
    fn encode_pass(&self, encoder: &mut wgpu::CommandEncoder, src: &wgpu::TextureView, pass: &Pass, params: Params, width: u32, y1: u32) {
        let y0 = params.y0;
        let ubuf = self.device.create_buffer(&wgpu::BufferDescriptor { label: Some("massif render style params"), size: std::mem::size_of::<Params>() as u64, usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
        self.queue.write_buffer(&ubuf, 0, bytemuck::bytes_of(&params));
        let group = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("massif render style"),
            layout: &self.layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: ubuf.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(src) },
                wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::TextureView(pass.reads[0]) },
                wgpu::BindGroupEntry { binding: 3, resource: wgpu::BindingResource::TextureView(pass.reads[1]) },
                wgpu::BindGroupEntry { binding: 4, resource: wgpu::BindingResource::TextureView(pass.out16) },
                wgpu::BindGroupEntry { binding: 5, resource: wgpu::BindingResource::TextureView(pass.out8) },
            ],
        });
        let mut cpass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("massif render style"), timestamp_writes: None });
        cpass.set_pipeline(pass.pipeline);
        cpass.set_bind_group(0, &group, &[]);
        cpass.dispatch_workgroups(width.div_ceil(8), y1.saturating_sub(y0).div_ceil(8), 1);
    }

    /// The rows of each band a pass is run in, `per_pixel` the work for
    /// one of its pixels, on `size` (all of them for the view's).
    fn band(size: [u32; 2], per_pixel: u64, most: u64) -> u32 {
        let per_row = size[0] as u64 * per_pixel.max(1);
        ((most / per_row.max(1)) as u32 / 8 * 8).clamp(8, size[1].max(8))
    }

    /// The passes of `style` from `src` (sRGB bytes, sampled) into `dst`
    /// (RGBA8, written), both `size`, a Kuwahara filter of `radius` (see
    /// [`radius_for`]), each job sent through `submit` with what it
    /// encoded: one for the view's image, several for a large still.
    pub fn run(&self, src: &wgpu::TextureView, dst: &wgpu::TextureView, size: [u32; 2], style: u32, radius: u32, submit: &mut dyn FnMut(wgpu::CommandEncoder)) {
        let spare = self.spare.create_view(&Default::default());
        let spare16 = self.spare16.create_view(&Default::default());
        let spare8 = self.spare8.create_view(&Default::default());
        let scale = scale_for(radius);
        let work = [size[0].div_ceil(scale), size[1].div_ceil(scale)];
        let params = Params { size, style, radius: ((radius as f32 / scale as f32).round() as u32).max(2), y0: 0, scale, work };
        let mut e = self.encoder();
        let paint_band = Self::band(size, 1, BAND_PIXELS);
        if style == PAINTED {
            let [base, tensor, flow, patches] = self.work(work);
            // (A texture a pass reads is never the one it writes.)
            let all = work[1];
            self.bands(&mut e, src, &Pass { pipeline: &self.down, reads: [&spare, &spare], out16: &base, out8: &spare8 }, params, work, all, submit);
            self.bands(&mut e, src, &Pass { pipeline: &self.tensor, reads: [&base, &spare], out16: &tensor, out8: &spare8 }, params, work, all, submit);
            self.bands(&mut e, src, &Pass { pipeline: &self.flow, reads: [&tensor, &spare], out16: &flow, out8: &spare8 }, params, work, all, submit);
            let taps = ((4 * params.radius + 1) as u64).pow(2);
            self.bands(&mut e, src, &Pass { pipeline: &self.kuwahara, reads: [&base, &flow], out16: &patches, out8: &spare8 }, params, work, Self::band(work, taps, BAND_TAPS), submit);
            self.bands(&mut e, src, &Pass { pipeline: &self.paint, reads: [&flow, &patches], out16: &spare16, out8: dst }, params, size, paint_band, submit);
        } else {
            self.bands(&mut e, src, &Pass { pipeline: &self.paint, reads: [&spare, &spare], out16: &spare16, out8: dst }, params, size, paint_band, submit);
        }
        submit(e);
    }

    fn encoder(&self) -> wgpu::CommandEncoder {
        self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("massif render style") })
    }

    /// `pass` over an area of `width` × `rows`, in bands of `band` rows: a
    /// job sent through `submit` for each but the last, which `e` keeps.
    #[allow(clippy::too_many_arguments)]
    fn bands(&self, e: &mut wgpu::CommandEncoder, src: &wgpu::TextureView, pass: &Pass, params: Params, [width, rows]: [u32; 2], band: u32, submit: &mut dyn FnMut(wgpu::CommandEncoder)) {
        let mut y0 = 0;
        while y0 < rows {
            self.encode_pass(e, src, pass, Params { y0, ..params }, width, (y0 + band).min(rows));
            y0 += band;
            if y0 < rows {
                submit(std::mem::replace(e, self.encoder()));
            }
        }
    }

    /// `rgba` (sRGB bytes, `width` × `height`) in `style`: what a still or
    /// an animation's frame is written with. Natural gives it back as it
    /// is; waits for the graphics card.
    pub fn apply(&self, rgba: &[u8], width: u32, height: u32, style: u32) -> Vec<u8> {
        if style == NATURAL || rgba.len() != (width * height * 4) as usize {
            return rgba.to_vec();
        }
        let size = [width, height];
        let usage = wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::STORAGE_BINDING | wgpu::TextureUsages::COPY_DST | wgpu::TextureUsages::COPY_SRC;
        let src = texture(&self.device, "massif render style source", size, wgpu::TextureFormat::Rgba8Unorm, usage);
        let dst = texture(&self.device, "massif render style result", size, wgpu::TextureFormat::Rgba8Unorm, usage);
        let extent = wgpu::Extent3d { width, height, depth_or_array_layers: 1 };
        self.queue.write_texture(wgpu::TexelCopyTextureInfo { texture: &src, mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All }, rgba, wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(width * 4), rows_per_image: Some(height) }, extent);
        let (sv, dv) = (src.create_view(&Default::default()), dst.create_view(&Default::default()));
        self.run(&sv, &dv, size, style, radius_for(height), &mut |e| {
            self.queue.submit([e.finish()]);
            // One job at a time (a large still's bands).
            let _ = self.device.poll(wgpu::PollType::wait_indefinitely());
        });
        match crate::gpu::read_texture(&self.device, &self.queue, &dst) {
            Some((_, _, out)) => out,
            None => rgba.to_vec(),
        }
    }
}
