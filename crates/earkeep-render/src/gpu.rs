use std::{fmt, sync::OnceLock};

use earkeep_scene::{Image, Scene};

use crate::Renderer;

pub struct Gpu {
    pub(crate) instance: wgpu::Instance,
    pub(crate) adapter: wgpu::Adapter,
    pub(crate) device: wgpu::Device,
    pub(crate) queue: wgpu::Queue,
}

#[derive(Debug)]
pub struct GpuError(String);
impl fmt::Display for GpuError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "no usable GPU: {}", self.0)
    }
}
impl std::error::Error for GpuError {}

fn fail(e: impl fmt::Display) -> GpuError {
    GpuError(e.to_string())
}

impl Gpu {
    /// A GPU without a window, for screenshots.
    pub fn headless() -> Result<Self, GpuError> {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        pollster::block_on(Self::open(instance, None))
    }

    async fn open(instance: wgpu::Instance, surface: Option<&wgpu::Surface<'static>>) -> Result<Self, GpuError> {
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                // An interface is little work; the faster GPU of a laptop would only cost battery.
                power_preference: wgpu::PowerPreference::LowPower,
                compatible_surface: surface,
                ..Default::default()
            })
            .await
            .map_err(fail)?;
        let limits = wgpu::Limits::downlevel_defaults().using_resolution(adapter.limits());
        let limits = wgpu::Limits {
            max_inter_stage_shader_variables: adapter.limits().max_inter_stage_shader_variables,
            ..limits
        };
        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor {
                label: Some("earkeep"),
                required_limits: limits,
                memory_hints: wgpu::MemoryHints::MemoryUsage,
                ..Default::default()
            })
            .await
            .map_err(fail)?;
        Ok(Self { instance, adapter, device, queue })
    }
}

/// What a window shows.
pub struct WindowSurface {
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    renderer: Renderer,
}

impl WindowSurface {
    /// Makes the GPU too if there is none yet: it has to be one that can draw into this window.
    pub fn new(
        gpu: &mut Option<Gpu>,
        window: impl Into<wgpu::SurfaceTarget<'static>>,
        size: (u32, u32),
    ) -> Result<Self, GpuError> {
        let window = window.into();
        let surface = match gpu {
            Some(gpu) => gpu.instance.create_surface(window).map_err(fail)?,
            None => {
                let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
                let surface = instance.create_surface(window).map_err(fail)?;
                *gpu = Some(pollster::block_on(Gpu::open(instance, Some(&surface)))?);
                surface
            }
        };
        let gpu = gpu.as_ref().expect("made above");
        let mut config = surface
            .get_default_config(&gpu.adapter, size.0.max(1), size.1.max(1))
            .ok_or_else(|| GpuError("it cannot draw into this window".into()))?;
        // Colours are mixed as CSS mixes them, in sRGB, so the surface must not convert.
        config.format = config.format.remove_srgb_suffix();
        config.present_mode = wgpu::PresentMode::AutoVsync;
        config.desired_maximum_frame_latency = 1;
        surface.configure(&gpu.device, &config);
        let renderer = Renderer::new(gpu, config.format);
        Ok(Self { surface, config, renderer })
    }

    pub fn resize(&mut self, gpu: &Gpu, (width, height): (u32, u32)) {
        if (width, height) != (self.config.width, self.config.height) && width > 0 && height > 0 {
            (self.config.width, self.config.height) = (width, height);
            self.surface.configure(&gpu.device, &self.config);
        }
    }

    /// Returns false if the window could not take a picture now, and should be asked again.
    pub fn draw(&mut self, gpu: &Gpu, scene: &Scene) -> bool {
        use wgpu::CurrentSurfaceTexture as Current;
        let mut current = self.surface.get_current_texture();
        if matches!(current, Current::Outdated | Current::Lost) {
            self.surface.configure(&gpu.device, &self.config);
            current = self.surface.get_current_texture();
        }
        let (Current::Success(texture) | Current::Suboptimal(texture)) = current else { return false };
        let view = texture.texture.create_view(&Default::default());
        self.renderer.render(gpu, scene, &view);
        gpu.queue.present(texture);
        true
    }
}

/// Draws a scene into an image. The first call opens the GPU, and later ones share it.
pub fn screenshot(scene: &Scene) -> Result<Image, GpuError> {
    static GPU: OnceLock<Result<Gpu, String>> = OnceLock::new();
    let gpu = GPU.get_or_init(|| Gpu::headless().map_err(|e| e.0)).as_ref().map_err(fail)?;
    const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
    thread_local! {
        static RENDERER: std::cell::RefCell<Option<Renderer>> = const { std::cell::RefCell::new(None) };
    }
    let pixels = |v: f32| ((v * scene.scale).round() as u32).clamp(1, gpu.device.limits().max_texture_dimension_2d);
    let (width, height) = (pixels(scene.size.0), pixels(scene.size.1));
    let size = wgpu::Extent3d { width, height, depth_or_array_layers: 1 };
    let texture = gpu.device.create_texture(&wgpu::TextureDescriptor {
        label: Some("earkeep screenshot"),
        size,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: FORMAT,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    RENDERER.with(|renderer| {
        let mut renderer = renderer.borrow_mut();
        let renderer = renderer.get_or_insert_with(|| Renderer::new(gpu, FORMAT));
        renderer.render(gpu, scene, &texture.create_view(&Default::default()));
    });
    // Rows in a buffer start at multiples of 256 bytes.
    let row = (width * 4).next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
    let buffer = gpu.device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("earkeep screenshot"),
        size: (row * height) as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = gpu.device.create_command_encoder(&Default::default());
    encoder.copy_texture_to_buffer(
        texture.as_image_copy(),
        wgpu::TexelCopyBufferInfo {
            buffer: &buffer,
            layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: None },
        },
        size,
    );
    gpu.queue.submit([encoder.finish()]);
    let (send, receive) = std::sync::mpsc::channel();
    buffer.map_async(wgpu::MapMode::Read, .., move |result| drop(send.send(result)));
    gpu.device.poll(wgpu::PollType::wait_indefinitely()).map_err(fail)?;
    receive.recv().map_err(fail)?.map_err(fail)?;
    let mapped = buffer.get_mapped_range(..).map_err(fail)?;
    let mut rgba = Vec::with_capacity((width * height * 4) as usize);
    for line in mapped.chunks(row as usize) {
        rgba.extend_from_slice(&line[..width as usize * 4]);
    }
    Image::from_rgba(width, height, rgba).map_err(fail)
}
