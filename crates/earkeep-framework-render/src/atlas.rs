use std::{collections::HashMap, sync::Arc};

use earkeep_framework_scene::{GlyphRun, Image, Svg};
use earkeep_framework_style::Color;
use earkeep_framework_text::{Bitmap, Rasterizer};

use crate::Gpu;

/// Where a bitmap is in its atlas, and where it goes from the pen.
#[derive(Clone, Copy)]
pub struct Place {
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
    pub left: i32,
    pub top: i32,
    pub color: bool,
}

#[derive(PartialEq, Eq, Hash)]
struct GlyphKey {
    font: (u64, u32),
    id: u32,
    size: u32,
    coords: Vec<i16>,
    part: u8,
    embolden: bool,
    skew: Option<u32>,
}

const SIZE: u32 = 2048;
/// Larger images are made smaller before they go in.
const LARGEST: u32 = 1024;

pub struct Atlas {
    pub mask: Page,
    pub color: Page,
    glyphs: HashMap<GlyphKey, Option<Place>>,
    icons: HashMap<(Arc<str>, u32, Option<u32>), Option<Place>>,
    images: HashMap<u64, Option<Place>>,
    /// By the drawing, its size in pixels and its colour.
    svgs: HashMap<(u64, (u32, u32), Option<[u8; 4]>), Option<Place>>,
    rasterizer: Rasterizer,
    overflow: bool,
}

/// One texture, filled row by row.
pub struct Page {
    texture: wgpu::Texture,
    pub view: wgpu::TextureView,
    bytes: u32,
    /// Top, height and used width of each row.
    rows: Vec<(u32, u32, u32)>,
    waiting: Vec<(Place, Vec<u8>)>,
}

impl Page {
    fn new(gpu: &Gpu, format: wgpu::TextureFormat, bytes: u32) -> Self {
        let texture = gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("earkeep atlas"),
            size: wgpu::Extent3d { width: SIZE, height: SIZE, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let view = texture.create_view(&Default::default());
        Self { texture, view, bytes, rows: vec![], waiting: vec![] }
    }

    /// Room for a bitmap, with a pixel to the next one.
    fn room(&mut self, w: u32, h: u32) -> Option<(u32, u32)> {
        let (w, h) = (w + 1, h + 1);
        let fits = |row: &&mut (u32, u32, u32)| row.1 >= h && row.1 <= h + h / 2 + 4 && row.2 + w <= SIZE;
        if let Some(row) = self.rows.iter_mut().find(fits) {
            row.2 += w;
            return Some((row.2 - w, row.0));
        }
        let top = self.rows.last().map_or(0, |(top, height, _)| top + height);
        if top + h > SIZE || w > SIZE {
            return None;
        }
        self.rows.push((top, h, w));
        Some((0, top))
    }

    fn upload(&mut self, gpu: &Gpu) {
        for (place, data) in self.waiting.drain(..) {
            gpu.queue.write_texture(
                wgpu::TexelCopyTextureInfo {
                    texture: &self.texture,
                    mip_level: 0,
                    origin: wgpu::Origin3d { x: place.x, y: place.y, z: 0 },
                    aspect: wgpu::TextureAspect::All,
                },
                &data,
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(place.w * self.bytes),
                    rows_per_image: None,
                },
                wgpu::Extent3d { width: place.w, height: place.h, depth_or_array_layers: 1 },
            );
        }
    }
}

impl Atlas {
    pub fn new(gpu: &Gpu) -> Self {
        Self {
            mask: Page::new(gpu, wgpu::TextureFormat::R8Unorm, 1),
            color: Page::new(gpu, wgpu::TextureFormat::Rgba8Unorm, 4),
            glyphs: HashMap::new(),
            icons: HashMap::new(),
            images: HashMap::new(),
            svgs: HashMap::new(),
            rasterizer: Rasterizer::default(),
            overflow: false,
        }
    }

    pub fn clear(&mut self) {
        self.glyphs.clear();
        self.icons.clear();
        self.images.clear();
        self.svgs.clear();
        for page in [&mut self.mask, &mut self.color] {
            page.rows.clear();
            page.waiting.clear();
        }
    }

    /// Whether something did not fit since the last call.
    pub fn take_overflow(&mut self) -> bool {
        std::mem::take(&mut self.overflow)
    }

    pub fn upload(&mut self, gpu: &Gpu) {
        self.mask.upload(gpu);
        self.color.upload(gpu);
    }

    fn add(&mut self, bitmap: Option<Bitmap>) -> Option<Place> {
        let bitmap = bitmap.filter(|b| b.width > 0 && b.height > 0)?;
        let page = if bitmap.color { &mut self.color } else { &mut self.mask };
        let Some((x, y)) = page.room(bitmap.width, bitmap.height) else {
            self.overflow = true;
            return None;
        };
        let place =
            Place { x, y, w: bitmap.width, h: bitmap.height, left: bitmap.left, top: bitmap.top, color: bitmap.color };
        page.waiting.push((place, bitmap.data));
        Some(place)
    }

    pub fn glyph(&mut self, run: &GlyphRun, id: u32, scale: f32, part: u8) -> Option<Place> {
        let size = run.size * scale;
        let key = GlyphKey {
            font: (run.font.id, run.font.index),
            id,
            size: size.to_bits(),
            coords: run.coords.clone(),
            part,
            embolden: run.embolden,
            skew: run.skew.map(f32::to_bits),
        };
        if let Some(place) = self.glyphs.get(&key) {
            return *place;
        }
        let offset = part as f32 / 4.0;
        let bitmap = self.rasterizer.glyph(&run.font, size, &run.coords, id, offset, run.embolden, run.skew);
        // Emoji come with their colours multiplied by the coverage already.
        let place = self.add(bitmap);
        self.glyphs.insert(key, place);
        place
    }

    pub fn icon(&mut self, path: &Arc<str>, scale: f32, stroke: Option<f32>) -> Option<Place> {
        let key = (path.clone(), scale.to_bits(), stroke.map(f32::to_bits));
        if let Some(place) = self.icons.get(&key) {
            return *place;
        }
        let bitmap = self.rasterizer.path(path, scale, stroke);
        let place = self.add(Some(bitmap));
        self.icons.insert(key, place);
        place
    }

    pub fn svg(&mut self, svg: &Svg, size: (u32, u32), color: Color) -> Option<Place> {
        let key = (svg.id(), size, svg.is_tinted().then_some([color.r, color.g, color.b, color.a]));
        if let Some(place) = self.svgs.get(&key) {
            return *place;
        }
        let place = self.add(svg.with_tree(color, |tree| draw(tree, size)));
        self.svgs.insert(key, place);
        place
    }

    pub fn image(&mut self, image: &Image) -> Option<Place> {
        if let Some(place) = self.images.get(&image.id()) {
            return *place;
        }
        let place = self.add(Some(prepare(image)));
        self.images.insert(image.id(), place);
        place
    }
}

fn draw(tree: &resvg::usvg::Tree, (width, height): (u32, u32)) -> Option<Bitmap> {
    let mut pixels = resvg::tiny_skia::Pixmap::new(width, height)?;
    let (w, h) = (tree.size().width(), tree.size().height());
    let fill = resvg::tiny_skia::Transform::from_scale(width as f32 / w, height as f32 / h);
    resvg::render(tree, fill, &mut pixels.as_mut());
    // Its alpha is multiplied in already.
    Some(Bitmap { width, height, left: 0, top: 0, color: true, data: pixels.take() })
}

/// An SVG as a square picture, with `margin` pixels around it.
pub fn rasterize(svg: &Svg, size: u32, margin: u32) -> Option<Image> {
    rasterize_in(svg, size, margin, Color::BLACK)
}

/// [`rasterize`], with `currentColor` being `color`.
pub fn rasterize_in(svg: &Svg, size: u32, margin: u32, color: Color) -> Option<Image> {
    let inside = size.checked_sub(2 * margin).filter(|s| *s > 0)? as f32;
    let mut pixels = resvg::tiny_skia::Pixmap::new(size, size)?;
    svg.with_tree(color, |tree| {
        let (width, height) = (tree.size().width(), tree.size().height());
        let by = inside / width.max(height);
        let (x, y) = ((size as f32 - width * by) / 2.0, (size as f32 - height * by) / 2.0);
        resvg::render(tree, resvg::tiny_skia::Transform::from_row(by, 0.0, 0.0, by, x, y), &mut pixels.as_mut());
    });
    let straight = pixels.pixels().iter().flat_map(|p| {
        let p = p.demultiply();
        [p.red(), p.green(), p.blue(), p.alpha()]
    });
    Image::from_rgba(size, size, straight.collect()).ok()
}

/// With its alpha multiplied in, and small enough.
fn prepare(image: &Image) -> Bitmap {
    let by = image.width().max(image.height()).div_ceil(LARGEST).max(1);
    let (width, height) = (image.width().div_ceil(by), image.height().div_ceil(by));
    let mut data = Vec::with_capacity((width * height * 4) as usize);
    for y in 0..height {
        for x in 0..width {
            let (mut sum, mut count) = ([0_u32; 4], 0);
            for sy in y * by..((y + 1) * by).min(image.height()) {
                for sx in x * by..((x + 1) * by).min(image.width()) {
                    let [r, g, b, a] = image.pixel(sx, sy).map(u32::from);
                    let parts = [r * a / 255, g * a / 255, b * a / 255, a];
                    (0..4).for_each(|i| sum[i] += parts[i]);
                    count += 1;
                }
            }
            data.extend(sum.map(|v| (v / count.max(1)) as u8));
        }
    }
    Bitmap { width, height, left: 0, top: 0, color: true, data }
}
