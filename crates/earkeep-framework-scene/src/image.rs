use std::{
    fmt,
    io::Cursor,
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
};

/// A bitmap. Cheap to clone.
#[derive(Clone)]
pub struct Image(Arc<Bitmap>);

struct Bitmap {
    id: u64,
    width: u32,
    height: u32,
    rgba: Vec<u8>,
}

#[derive(Debug)]
pub struct ImageError(String);
impl ImageError {
    pub(crate) fn new(text: String) -> Self {
        Self(text)
    }
}
impl fmt::Display for ImageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for ImageError {}

impl Image {
    /// `rgba` holds four bytes per pixel, row by row, alpha not premultiplied.
    pub fn from_rgba(width: u32, height: u32, rgba: Vec<u8>) -> Result<Self, ImageError> {
        static NEXT: AtomicU64 = AtomicU64::new(1);
        if rgba.len() != width as usize * height as usize * 4 {
            return Err(ImageError(format!("{width}x{height} pixels do not take {} bytes", rgba.len())));
        }
        Ok(Self(Arc::new(Bitmap { id: NEXT.fetch_add(1, Ordering::Relaxed), width, height, rgba })))
    }

    pub fn from_png(bytes: &[u8]) -> Result<Self, ImageError> {
        let fail = |e: png::DecodingError| ImageError(e.to_string());
        let mut decoder = png::Decoder::new(Cursor::new(bytes));
        decoder.set_transformations(png::Transformations::normalize_to_color8() | png::Transformations::ALPHA);
        let mut reader = decoder.read_info().map_err(fail)?;
        let mut data = vec![0; reader.output_buffer_size().ok_or_else(|| ImageError("the image is too large".into()))?];
        let info = reader.next_frame(&mut data).map_err(fail)?;
        data.truncate(info.buffer_size());
        if info.color_type == png::ColorType::GrayscaleAlpha {
            data = data.as_chunks::<2>().0.iter().flat_map(|p| [p[0], p[0], p[0], p[1]]).collect();
        }
        Self::from_rgba(info.width, info.height, data)
    }

    pub fn to_png(&self) -> Vec<u8> {
        let mut out = Vec::new();
        let mut encoder = png::Encoder::new(&mut out, self.width(), self.height());
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().expect("the header is valid");
        writer.write_image_data(self.rgba()).expect("the data has the image's size");
        writer.finish().expect("writing to memory works");
        out
    }

    pub fn id(&self) -> u64 {
        self.0.id
    }
    pub fn width(&self) -> u32 {
        self.0.width
    }
    pub fn height(&self) -> u32 {
        self.0.height
    }
    pub fn rgba(&self) -> &[u8] {
        &self.0.rgba
    }
    pub fn pixel(&self, x: u32, y: u32) -> [u8; 4] {
        let at = (y as usize * self.0.width as usize + x as usize) * 4;
        self.0.rgba[at..at + 4].try_into().expect("four bytes")
    }
}
impl PartialEq for Image {
    fn eq(&self, other: &Self) -> bool {
        self.0.id == other.0.id
    }
}
impl fmt::Debug for Image {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Image({}x{})", self.0.width, self.0.height)
    }
}
