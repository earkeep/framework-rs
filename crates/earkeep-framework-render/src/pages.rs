//! Pictures of pages of the web, where the system does not draw them itself. They are too large for the atlas, and
//! there is another one with each change.

use std::collections::HashMap;

use earkeep_framework_scene::Image;

use crate::{Gpu, fade};

#[derive(Default)]
pub struct Pages(HashMap<u64, Page>);

struct Page {
    /// The picture that is in the texture.
    picture: u64,
    texture: wgpu::Texture,
    group: wgpu::BindGroup,
}

impl Pages {
    /// Uploads what is new, and lets go of the pages that are not there any more.
    pub fn prepare(&mut self, gpu: &Gpu, layout: &wgpu::BindGroupLayout, pages: &[(u64, Image)]) {
        self.0.retain(|id, _| pages.iter().any(|(page, _)| page == id));
        let most = gpu.device.limits().max_texture_dimension_2d;
        for (id, image) in pages {
            let size = wgpu::Extent3d { width: image.width(), height: image.height(), depth_or_array_layers: 1 };
            if self.0.get(id).is_some_and(|page| page.picture == image.id()) || size.width.max(size.height) > most {
                continue;
            }
            let page = self.0.remove(id).filter(|page| page.texture.size() == size).unwrap_or_else(|| {
                let texture = gpu.device.create_texture(&wgpu::TextureDescriptor {
                    label: Some("earkeep page"),
                    size,
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format: wgpu::TextureFormat::Rgba8Unorm,
                    usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                    view_formats: &[],
                    texture_binding_view_dimension: None,
                });
                let group = fade::bind(gpu, layout, &texture.create_view(&Default::default()));
                Page { picture: 0, texture, group }
            });
            gpu.queue.write_texture(
                page.texture.as_image_copy(),
                image.rgba(),
                wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(size.width * 4), rows_per_image: None },
                size,
            );
            self.0.insert(*id, Page { picture: image.id(), ..page });
        }
    }
    pub fn get(&self, id: u64) -> Option<&wgpu::BindGroup> {
        self.0.get(&id).map(|page| &page.group)
    }
}
