use std::{
    fmt,
    sync::{
        Arc, LazyLock,
        atomic::{AtomicU64, Ordering},
    },
};

use earkeep_framework_style::Color;

use crate::{Image, ImageError};

/// A drawing in SVG. It is drawn at the size it is shown at, so it is sharp at any. Cheap to clone.
///
/// Nothing outside of it is loaded: pictures in it have to be `data:` URLs.
#[derive(Clone)]
pub struct Svg(Arc<Parsed>);

struct Parsed {
    id: u64,
    source: String,
    tree: usvg::Tree,
    /// Says `currentColor` somewhere, so what it looks like depends on where it is.
    tinted: bool,
}

fn read(source: &str, color: Option<Color>) -> Result<usvg::Tree, ImageError> {
    // Looking for the system's fonts takes a while: it is done once, for the first text.
    static FONTS: LazyLock<usvg::FontdbResolver> = LazyLock::new(usvg::FontdbResolver::system);
    let options = usvg::Options {
        style_sheet: color.map(|c| format!("svg {{ color: rgba({}, {}, {}, {}) }}", c.r, c.g, c.b, c.a as f32 / 255.0)),
        ..usvg::Options::default()
    };
    let resolvers = usvg::Resolvers {
        image_href: usvg::ImageHrefResolver {
            resolve_string: Box::new(|_, _, _| None),
            ..usvg::ImageHrefResolver::default()
        },
        font: &*FONTS,
    };
    usvg::Tree::from_str(source, &options, &resolvers).map_err(|e| ImageError::new(e.to_string()))
}

impl Svg {
    pub fn parse(source: impl Into<String>) -> Result<Self, ImageError> {
        static NEXT: AtomicU64 = AtomicU64::new(1);
        let source = source.into();
        let tree = read(&source, None)?;
        let tinted = source.to_ascii_lowercase().contains("currentcolor");
        Ok(Self(Arc::new(Parsed { id: NEXT.fetch_add(1, Ordering::Relaxed), source, tree, tinted })))
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, ImageError> {
        Self::parse(std::str::from_utf8(bytes).map_err(|e| ImageError::new(e.to_string()))?)
    }

    pub fn id(&self) -> u64 {
        self.0.id
    }
    /// The size it asks for, in logical pixels.
    pub fn size(&self) -> (f32, f32) {
        (self.0.tree.size().width(), self.0.tree.size().height())
    }
    /// Whether it takes a colour from around it, by saying `currentColor`.
    pub fn is_tinted(&self) -> bool {
        self.0.tinted
    }

    /// What to draw, with `currentColor` being `color`. For renderers.
    pub fn with_tree<R>(&self, color: Color, draw: impl FnOnce(&usvg::Tree) -> R) -> R {
        match self.0.tinted.then(|| read(&self.0.source, Some(color))) {
            Some(Ok(tree)) => draw(&tree),
            _ => draw(&self.0.tree),
        }
    }
}
impl PartialEq for Svg {
    fn eq(&self, other: &Self) -> bool {
        self.0.id == other.0.id
    }
}
impl fmt::Debug for Svg {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Svg({}x{})", self.size().0, self.size().1)
    }
}

/// What an `image` or an `icon` shows: pixels or a drawing.
#[derive(Clone, Debug, PartialEq)]
pub enum Picture {
    Bitmap(Image),
    Svg(Svg),
}
impl Picture {
    /// A PNG or an SVG, whichever the bytes are.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, ImageError> {
        if bytes.starts_with(b"\x89PNG") {
            Image::from_png(bytes).map(Self::Bitmap)
        } else {
            Svg::from_bytes(bytes).map(Self::Svg)
        }
    }
    pub fn size(&self) -> (f32, f32) {
        match self {
            Self::Bitmap(image) => (image.width() as f32, image.height() as f32),
            Self::Svg(svg) => svg.size(),
        }
    }
}
impl From<Image> for Picture {
    fn from(image: Image) -> Self {
        Self::Bitmap(image)
    }
}
impl From<Svg> for Picture {
    fn from(svg: Svg) -> Self {
        Self::Svg(svg)
    }
}
impl From<Image> for Option<Picture> {
    fn from(image: Image) -> Self {
        Some(image.into())
    }
}
impl From<Svg> for Option<Picture> {
    fn from(svg: Svg) -> Self {
        Some(svg.into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn has_the_size_it_asks_for_or_that_of_its_view_box() {
        let size = |attrs: &str| {
            Svg::parse(format!("<svg xmlns=\"http://www.w3.org/2000/svg\" {attrs}/>")).map(|s| s.size()).ok()
        };
        assert_eq!(size("width='30' height='20'"), Some((30.0, 20.0)));
        assert_eq!(size("viewBox='0 0 24 12'"), Some((24.0, 12.0)));
        assert!(Svg::parse("<svg").is_err() && Svg::parse("hello").is_err());
    }

    #[test]
    fn knows_png_from_svg() {
        let png = Image::from_rgba(2, 1, vec![9; 8]).unwrap().to_png();
        assert_eq!(Picture::from_bytes(&png).unwrap().size(), (2.0, 1.0));
        let svg = b"<svg xmlns='http://www.w3.org/2000/svg' width='3' height='4'/>";
        assert_eq!(Picture::from_bytes(svg).unwrap().size(), (3.0, 4.0));
    }
}
