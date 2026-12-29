//! Draws a [`Scene`] on the GPU.
//!
//! Everything is an instance of one rectangle, drawn by one pipeline in one call: boxes with
//! round corners, borders and gradients, shadows, glyphs, icons and images. Glyphs and icons
//! are drawn once on the CPU and kept in an atlas. What fades as a whole and what is behind glass
//! take passes of their own.

mod atlas;
mod fade;
mod glass;
mod gpu;
mod instance;
mod pages;
#[cfg(all(target_os = "ios", target_abi = "sim"))]
mod simulator;

pub use atlas::{rasterize, rasterize_in};
pub use gpu::{Gpu, GpuError, Offscreen, WindowSurface, screenshot};
pub use wgpu::SurfaceTarget;

use std::ops::Range;

use earkeep_framework_scene::{Group, Scene, Shape};

use atlas::Atlas;
use instance::{Collected, Instance, background, collect};

/// Holds what is kept between the frames of windows that share a [`Gpu`] and a pixel format.
pub struct Renderer {
    pipeline: wgpu::RenderPipeline,
    /// Takes away what is there.
    eraser: wgpu::RenderPipeline,
    /// Whether pages of the web are seen through the target, and not what the scene has in their place.
    pub(crate) cuts: bool,
    layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    globals: wgpu::Buffer,
    instances: wgpu::Buffer,
    atlas: Atlas,
    format: wgpu::TextureFormat,
    /// Made for the first frame with a backdrop filter.
    glass: Option<glass::Glass>,
    /// Bound where there are no backdrops to read.
    nothing: wgpu::TextureView,
    pictures: fade::Pictures,
    pages: pages::Pages,
    picture_layout: wgpu::BindGroupLayout,
    /// Bound where there is no picture to read.
    no_picture: wgpu::BindGroup,
}

impl Renderer {
    pub fn new(gpu: &Gpu, format: wgpu::TextureFormat) -> Self {
        let device = &gpu.device;
        let shader = device.create_shader_module(wgpu::include_wgsl!("shader.wgsl"));
        let texture = |binding| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Texture {
                sample_type: wgpu::TextureSampleType::Float { filterable: true },
                view_dimension: wgpu::TextureViewDimension::D2,
                multisampled: false,
            },
            count: None,
        };
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("earkeep"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                texture(1),
                texture(2),
                wgpu::BindGroupLayoutEntry {
                    binding: 3,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 4,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Storage { read_only: true },
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                texture(5),
            ],
        });
        let picture_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("earkeep fade"),
            entries: &[texture(0)],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("earkeep"),
            bind_group_layouts: &[Some(&layout), Some(&picture_layout)],
            immediate_size: 0,
        });
        let pipeline = |blend| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("earkeep"),
                layout: Some(&pipeline_layout),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some("vertex"),
                    compilation_options: Default::default(),
                    buffers: &[Some(wgpu::VertexBufferLayout {
                        array_stride: size_of::<Instance>() as u64,
                        step_mode: wgpu::VertexStepMode::Instance,
                        attributes: &Instance::ATTRIBUTES,
                    })],
                },
                fragment: Some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some("fragment"),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState {
                        format,
                        blend: Some(blend),
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                }),
                primitive: wgpu::PrimitiveState {
                    topology: wgpu::PrimitiveTopology::TriangleStrip,
                    ..Default::default()
                },
                depth_stencil: None,
                multisample: wgpu::MultisampleState::default(),
                multiview_mask: None,
                cache: None,
            })
        };
        let less = wgpu::BlendComponent {
            src_factor: wgpu::BlendFactor::Zero,
            dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
            operation: wgpu::BlendOperation::Add,
        };
        let eraser = pipeline(wgpu::BlendState { color: less, alpha: less });
        let pipeline = pipeline(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING);
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("earkeep"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let globals = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("earkeep globals"),
            size: 16,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let nothing = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("earkeep nothing"),
            size: wgpu::Extent3d { width: 1, height: 1, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let nothing = nothing.create_view(&Default::default());
        let no_picture = fade::bind(gpu, &picture_layout, &nothing);
        Self {
            pipeline,
            eraser,
            cuts: false,
            layout,
            sampler,
            globals,
            instances: instance_buffer(gpu, 1024),
            atlas: Atlas::new(gpu),
            format,
            glass: None,
            nothing,
            pictures: fade::Pictures::default(),
            pages: pages::Pages::default(),
            picture_layout,
            no_picture,
        }
    }

    /// Draws `scene` over everything in `target`.
    pub fn render(&mut self, gpu: &Gpu, scene: &Scene, target: &wgpu::TextureView) {
        let (back, hidden) = background(scene);
        let size = target.texture().size();
        let frame = (size.width, size.height);
        let mut collected = collect(scene, hidden, &mut self.atlas, frame, self.cuts);
        if self.atlas.take_overflow() {
            // The atlas is full of what earlier frames needed: start it again with this one.
            self.atlas.clear();
            collected = collect(scene, hidden, &mut self.atlas, frame, self.cuts);
            self.atlas.take_overflow();
        }
        self.atlas.upload(gpu);
        let Collected { mut list, mut backdrops, marks, pages } = collected;
        self.pages.prepare(gpu, &self.picture_layout, &pages);
        let mut fades = {
            let has_hole =
                |g: &&Group| scene.prims[g.prims.clone()].iter().any(|p| matches!(p.shape, Shape::Web { .. }));
            // A hole in the picture of a group would not be one in the window, so what is in the group fades one by one.
            let groups: Vec<Group> = scene.groups.iter().filter(|g| !(self.cuts && has_hole(g))).cloned().collect();
            fade::gather(&mut list, &mut backdrops, &groups, &marks, scene.scale)
        };
        let per = (frame.0 as f32 / scene.size.0, frame.1 as f32 / scene.size.1);
        let plan = glass::plan(&mut list, &backdrops, frame, per);
        let sheets = fade::sheets(&mut fades, &plan);
        self.pictures.prepare(gpu, &self.picture_layout, self.format, frame, sheets.len());
        if backdrops.is_empty() {
            if let Some(glass) = &mut self.glass {
                glass.rest();
            }
        } else {
            let glass = self.glass.get_or_insert_with(|| glass::Glass::new(gpu, self.format));
            glass.prepare(gpu, frame, &plan);
        }
        let glass = self.glass.as_ref().filter(|_| !backdrops.is_empty());
        let bytes: &[u8] = bytemuck::cast_slice(&list);
        if bytes.len() as u64 > self.instances.size() {
            self.instances = instance_buffer(gpu, list.len().next_power_of_two());
        }
        gpu.queue.write_buffer(&self.instances, 0, bytes);
        // Each of these is drawn by itself: a hole with the eraser, a page of the web from its own picture.
        let mut pages = pages.iter().map(|(id, _)| *id);
        let alone: Vec<(u32, Option<u64>)> = (0..)
            .zip(&list)
            .filter(|(_, it)| it.is_hole() || it.is_page())
            .map(|(i, it)| (i, if it.is_page() { pages.next() } else { None }))
            .collect();
        let paper = if alone.iter().all(|(_, page)| page.is_some()) {
            0
        } else {
            u32::from_le_bytes([back.r, back.g, back.b, 255])
        };
        let globals = [scene.size.0.to_bits(), scene.size.1.to_bits(), scene.scale.to_bits(), paper];
        gpu.queue.write_buffer(&self.globals, 0, bytemuck::cast_slice(&globals));

        let bind_group = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("earkeep"),
            layout: &self.layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: self.globals.as_entire_binding() },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&self.atlas.mask.view),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::TextureView(&self.atlas.color.view),
                },
                wgpu::BindGroupEntry { binding: 3, resource: wgpu::BindingResource::Sampler(&self.sampler) },
                wgpu::BindGroupEntry { binding: 4, resource: self.instances.as_entire_binding() },
                wgpu::BindGroupEntry {
                    binding: 5,
                    resource: wgpu::BindingResource::TextureView(glass.map_or(&self.nothing, |g| g.results())),
                },
            ],
        });
        let mut encoder = gpu.device.create_command_encoder(&Default::default());
        let part = |v: u8| v as f64 / 255.0;
        // The bind group reads the results of the backdrops, which the passes of `glass` write
        // between the passes here, never during one.
        let mut load = wgpu::LoadOp::Clear(wgpu::Color { r: part(back.r), g: part(back.g), b: part(back.b), a: 1.0 });
        let draw = |encoder: &mut wgpu::CommandEncoder, view, load, runs: Vec<(Range<u32>, Option<usize>)>| {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("earkeep"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations { load, store: wgpu::StoreOp::Store },
                })],
                ..Default::default()
            });
            if runs.is_empty() {
                return;
            }
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &bind_group, &[]);
            pass.set_vertex_buffer(0, self.instances.slice(..));
            for (run, picture) in runs {
                let picture = picture.map_or(&self.no_picture, |i| &self.pictures.all[i].1);
                pass.set_bind_group(1, picture, &[]);
                let mut from = run.start;
                for (at, page) in alone.iter().copied().filter(|(at, _)| run.contains(at)) {
                    pass.draw(0..4, from..at);
                    match page {
                        Some(page) => pass.set_bind_group(1, self.pages.get(page).unwrap_or(picture), &[]),
                        None => pass.set_pipeline(&self.eraser),
                    }
                    pass.draw(0..4, at..at + 1);
                    pass.set_pipeline(&self.pipeline);
                    pass.set_bind_group(1, picture, &[]);
                    from = at + 1;
                }
                pass.draw(0..4, from..run.end);
            }
        };
        let draw_sheets = |encoder: &mut wgpu::CommandEncoder, after: Option<usize>| {
            for i in fade::due(&sheets, after) {
                let runs = sheets[i].fades.iter().flat_map(|f| fade::runs(fades[*f].content.clone(), &fades));
                draw(encoder, &self.pictures.all[i].0, wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT), runs.collect());
            }
        };
        draw_sheets(&mut encoder, None);
        let mut from = 0;
        let ends = plan.batches.iter().enumerate().map(Some).chain([None]);
        for batch in ends {
            let to = batch.map_or(list.len(), |(_, b)| b.start as usize);
            draw(&mut encoder, glass.map_or(target, |g| g.frame()), load, fade::runs(from..to, &fades));
            if let (Some(glass), Some((i, batch))) = (glass, batch) {
                glass.fill(gpu, &mut encoder, batch);
                draw_sheets(&mut encoder, Some(i));
            }
            (load, from) = (wgpu::LoadOp::Load, to);
        }
        if let Some(glass) = glass {
            glass.copy(gpu, &mut encoder, target);
        }
        gpu.queue.submit([encoder.finish()]);
    }
}

fn instance_buffer(gpu: &Gpu, count: usize) -> wgpu::Buffer {
    gpu.device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("earkeep instances"),
        size: (count * size_of::<Instance>()) as u64,
        usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

#[cfg(test)]
mod tests {
    /// wgpu's own message leaves out what is wrong.
    #[test]
    fn the_shader_is_valid() {
        let gpu = match crate::Gpu::headless() {
            Ok(gpu) => gpu,
            Err(error) => return eprintln!("skipped: {error}"),
        };
        let scope = gpu.device.push_error_scope(wgpu::ErrorFilter::Validation);
        for source in [wgpu::include_wgsl!("shader.wgsl"), wgpu::include_wgsl!("glass.wgsl")] {
            let shader = gpu.device.create_shader_module(source);
            let info = pollster::block_on(shader.get_compilation_info());
            assert!(info.messages.is_empty(), "{:#?}", info.messages);
        }
        drop(scope);
    }
}
