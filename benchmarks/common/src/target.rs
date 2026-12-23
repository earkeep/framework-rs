// A texture to draw into, for everyone on `wgpu`. Contestants use different versions of it, so
// each includes this file and brings its own `wgpu`, and the `FORMAT` and `USAGE` that
// it draws into.

pub struct Target {
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    pub texture: wgpu::Texture,
}

impl Target {
    /// The size is in points.
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue, size: (u32, u32)) -> Self {
        Self { device: device.clone(), queue: queue.clone(), texture: Self::texture(device, size) }
    }
    fn texture(device: &wgpu::Device, (width, height): (u32, u32)) -> wgpu::Texture {
        device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d {
                width: width * common::SCALE as u32,
                height: height * common::SCALE as u32,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: FORMAT,
            usage: USAGE | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        })
    }
    pub fn resize(&mut self, size: (u32, u32)) {
        self.texture = Self::texture(&self.device, size);
    }
    #[allow(dead_code, reason = "Slint makes its own")]
    pub fn view(&self) -> wgpu::TextureView {
        self.texture.create_view(&Default::default())
    }
    pub fn wait(&self) {
        self.device.poll(wgpu::PollType::wait_indefinitely()).expect("the GPU answers");
    }
    pub fn pixels(&self) -> (u32, u32, Vec<u8>) {
        let (width, height) = (self.texture.width(), self.texture.height());
        let row = (width * 4).next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
        let buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: (row * height) as u64,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut encoder = self.device.create_command_encoder(&Default::default());
        encoder.copy_texture_to_buffer(
            self.texture.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &buffer,
                layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: None },
            },
            self.texture.size(),
        );
        self.queue.submit([encoder.finish()]);
        buffer.map_async(wgpu::MapMode::Read, .., |result| result.expect("the picture can be read"));
        self.wait();
        let mapped = mapped(&buffer);
        let rgba = mapped.chunks(row as usize).flat_map(|line| &line[..width as usize * 4]).copied().collect();
        (width, height, rgba)
    }
}
