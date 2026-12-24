//! What a `backdrop-filter` needs, made only for frames that have one.
//!
//! Such a frame is drawn into a picture of its own instead of the window. Before a backdrop is
//! drawn, the pass is interrupted: what is behind it is copied out in a smaller size and
//! blurred, across and then down, and its instance reads the result. Backdrops that see nothing
//! of each other share one interruption. At the end the picture is copied to the window.

use bytemuck::{Pod, Zeroable};
use earkeep_framework_scene::Rect;

use crate::{
    Gpu,
    instance::{Backdrop, Instance},
};

/// A blur is worked out in a picture so small that it is no wider than this there.
const SIGMA_THERE: f32 = 4.0;
/// Textures grow in steps of this, so that a moving edge does not make a new one each frame.
const STEP: u32 = 256;

/// The part of the picture behind one backdrop, on its way through the passes.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Slot {
    /// Where it is in the small pictures.
    to: [f32; 4],
    /// The part of the frame that it shows, in pixels.
    from: [f32; 4],
    /// The size of the small pictures, how much smaller they are, and the blur in their pixels.
    size: [f32; 2],
    factor: f32,
    sigma: f32,
}

/// Backdrops that are filled at the same time.
pub struct Batch {
    /// The first instance that is drawn after they are filled.
    pub start: u32,
    slots: std::ops::Range<u32>,
}

#[derive(Default)]
pub struct Plan {
    pub batches: Vec<Batch>,
    slots: Vec<Slot>,
    /// How large the small pictures have to be.
    size: (u32, u32),
}

impl Plan {
    /// Which batch fills the backdrop with this number.
    pub fn batch_of(&self, backdrop: usize) -> usize {
        self.batches.iter().position(|b| b.slots.contains(&(backdrop as u32))).expect("each is in one")
    }
}

/// Decides which backdrops are filled together and where each goes, and tells their instances.
/// `per_logical` is pixels of the frame for each logical one.
pub fn plan(list: &mut [Instance], backdrops: &[Backdrop], frame: (u32, u32), per_logical: (f32, f32)) -> Plan {
    let mut plan = Plan::default();
    // The shelf that is being filled.
    let (mut x, mut y, mut height) = (0, 0, 0);
    for backdrop in backdrops {
        let [left, top, w, h] = backdrop.region;
        let mut factor = 1;
        while backdrop.sigma / factor as f32 > SIGMA_THERE && factor < 32 {
            factor *= 2;
        }
        let (small_w, small_h) = (w.div_ceil(factor), h.div_ceil(factor));
        let region = Rect::new(
            left as f32 / per_logical.0,
            top as f32 / per_logical.1,
            w as f32 / per_logical.0,
            h as f32 / per_logical.1,
        );
        // What comes between two panes and is under neither of them lets them be filled at once.
        // A lens then does not see it past its edge, as panes of one group do not see each other.
        let own = list[backdrop.instance].bounds();
        let sees = |it: &Instance| !it.is_shadow() && !it.is_picture() && !it.bounds().intersect(own).is_empty();
        let joins =
            plan.batches.last().is_some_and(|batch| !list[batch.start as usize..backdrop.from].iter().any(sees));
        if x + small_w > frame.0 {
            (x, y, height) = (0, y + height, 0);
        }
        if !joins || y + small_h > frame.1 {
            (x, y, height) = (0, 0, 0);
            let at = plan.slots.len() as u32;
            plan.batches.push(Batch { start: backdrop.from as u32, slots: at..at });
        }
        let to = [x, y, small_w, small_h].map(|v| v as f32);
        (x, height) = (x + small_w, height.max(small_h));
        plan.size = (plan.size.0.max(x), plan.size.1.max(y + height));
        // What shrinking and growing blur by themselves is not blurred a second time.
        let shrunk = if factor > 1 { (factor * factor) as f32 / 4.0 } else { 0.0 };
        let sigma = (backdrop.sigma * backdrop.sigma - shrunk).max(0.0).sqrt() / factor as f32;
        plan.slots.push(Slot {
            to,
            from: backdrop.region.map(|v| v as f32),
            size: [0.0; 2],
            factor: factor as f32,
            sigma,
        });
        plan.batches.last_mut().expect("there is one").slots.end += 1;
        let shown = |small: u32, per: f32| (small * factor) as f32 / per;
        list[backdrop.instance]
            .reads([region.x, region.y, shown(small_w, per_logical.0), shown(small_h, per_logical.1)], to);
    }
    plan.size = (plan.size.0.next_multiple_of(STEP), plan.size.1.next_multiple_of(STEP));
    let size = [plan.size.0 as f32, plan.size.1 as f32];
    plan.slots.iter_mut().for_each(|slot| slot.size = size);
    plan
}

struct Picture {
    size: (u32, u32),
    view: wgpu::TextureView,
}

impl Picture {
    fn new(gpu: &Gpu, format: wgpu::TextureFormat, size: (u32, u32)) -> Self {
        let texture = gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("earkeep glass"),
            size: wgpu::Extent3d { width: size.0, height: size.1, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        Self { size, view: texture.create_view(&Default::default()) }
    }
}

struct Pictures {
    /// The frame as far as it is drawn.
    frame: Picture,
    /// The first holds the results, the second what is between the two directions of the blur.
    small: [Picture; 2],
}

pub struct Glass {
    format: wgpu::TextureFormat,
    layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    /// Shrinking, blurring across, blurring down, and copying to the window.
    pipelines: [wgpu::RenderPipeline; 4],
    slots: wgpu::Buffer,
    pictures: Option<Pictures>,
}

impl Glass {
    pub fn new(gpu: &Gpu, format: wgpu::TextureFormat) -> Self {
        let device = &gpu.device;
        let shader = device.create_shader_module(wgpu::include_wgsl!("glass.wgsl"));
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("earkeep glass"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("earkeep glass"),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let attributes = wgpu::vertex_attr_array![0 => Float32x4, 1 => Float32x4, 2 => Float32x4];
        let pipeline = |vertex: &str, fragment: &str, slots: bool| {
            let buffers = [slots.then_some(wgpu::VertexBufferLayout {
                array_stride: size_of::<Slot>() as u64,
                step_mode: wgpu::VertexStepMode::Instance,
                attributes: &attributes,
            })];
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("earkeep glass"),
                layout: Some(&pipeline_layout),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some(vertex),
                    compilation_options: Default::default(),
                    buffers: if slots { &buffers } else { &[] },
                },
                fragment: Some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some(fragment),
                    compilation_options: Default::default(),
                    targets: &[Some(format.into())],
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
        let pipelines = [
            pipeline("slot", "shrink", true),
            pipeline("slot", "across", true),
            pipeline("slot", "down", true),
            pipeline("whole", "copy", false),
        ];
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("earkeep glass"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        Self { format, layout, sampler, pipelines, slots: slot_buffer(gpu, 16), pictures: None }
    }

    /// Makes the pictures as large as this frame needs, and uploads where the backdrops go.
    pub fn prepare(&mut self, gpu: &Gpu, frame: (u32, u32), plan: &Plan) {
        let old = self.pictures.take();
        let (kept_frame, kept_small) = old.map_or((None, None), |p| (Some(p.frame), Some(p.small)));
        let frame = kept_frame.filter(|p| p.size == frame).unwrap_or_else(|| Picture::new(gpu, self.format, frame));
        let small = kept_small.filter(|p| p[0].size.0 >= plan.size.0 && p[0].size.1 >= plan.size.1);
        let small = small.unwrap_or_else(|| [(); 2].map(|_| Picture::new(gpu, self.format, plan.size)));
        // A kept picture may be larger than asked for.
        let size = [small[0].size.0 as f32, small[0].size.1 as f32];
        let slots: Vec<Slot> = plan.slots.iter().map(|s| Slot { size, ..*s }).collect();
        self.pictures = Some(Pictures { frame, small });
        let bytes: &[u8] = bytemuck::cast_slice(&slots);
        if bytes.len() as u64 > self.slots.size() {
            self.slots = slot_buffer(gpu, slots.len().next_power_of_two());
        }
        gpu.queue.write_buffer(&self.slots, 0, bytes);
    }

    /// Gives the pictures back to the GPU.
    pub fn rest(&mut self) {
        self.pictures = None;
    }

    fn pictures(&self) -> &Pictures {
        self.pictures.as_ref().expect("prepared")
    }

    /// Where the frame is drawn.
    pub fn frame(&self) -> &wgpu::TextureView {
        &self.pictures().frame.view
    }

    /// What the instances of backdrops read.
    pub fn results(&self) -> &wgpu::TextureView {
        &self.pictures().small[0].view
    }

    fn pass(
        &self,
        gpu: &Gpu,
        encoder: &mut wgpu::CommandEncoder,
        pipeline: usize,
        input: &wgpu::TextureView,
        output: &wgpu::TextureView,
        slots: std::ops::Range<u32>,
    ) {
        let bind_group = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("earkeep glass"),
            layout: &self.layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(input) },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(&self.sampler) },
            ],
        });
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("earkeep glass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: output,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::BLACK), store: wgpu::StoreOp::Store },
            })],
            ..Default::default()
        });
        pass.set_pipeline(&self.pipelines[pipeline]);
        pass.set_bind_group(0, &bind_group, &[]);
        if pipeline < 3 {
            pass.set_vertex_buffer(0, self.slots.slice(..));
            pass.draw(0..4, slots);
        } else {
            pass.draw(0..4, 0..1);
        }
    }

    /// Fills the backdrops of one batch from the frame as it is now.
    pub fn fill(&self, gpu: &Gpu, encoder: &mut wgpu::CommandEncoder, batch: &Batch) {
        let Pictures { frame, small: [first, second] } = self.pictures();
        self.pass(gpu, encoder, 0, &frame.view, &first.view, batch.slots.clone());
        self.pass(gpu, encoder, 1, &first.view, &second.view, batch.slots.clone());
        self.pass(gpu, encoder, 2, &second.view, &first.view, batch.slots.clone());
    }

    pub fn copy(&self, gpu: &Gpu, encoder: &mut wgpu::CommandEncoder, target: &wgpu::TextureView) {
        self.pass(gpu, encoder, 3, &self.pictures().frame.view, target, 0..0);
    }
}

fn slot_buffer(gpu: &Gpu, count: usize) -> wgpu::Buffer {
    gpu.device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("earkeep glass slots"),
        size: (count * size_of::<Slot>()) as u64,
        usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}
