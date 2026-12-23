//! The app's picture in the Dock and the taskbar.

use earkeep_framework_scene::Svg;
use winit::window::WindowAttributes;

#[cfg(target_os = "macos")]
pub fn set(icon: &Svg, attributes: WindowAttributes) -> WindowAttributes {
    use objc2::{AnyThread, MainThreadMarker};
    use objc2_app_kit::{NSApplication, NSImage};
    use objc2_foundation::NSData;

    // With the room around it that all icons in the Dock have.
    let png = earkeep_framework_render::rasterize(icon, 512, 50).map(|i| i.to_png());
    if let (Some(png), Some(main)) = (png, MainThreadMarker::new())
        && let Some(image) = NSImage::initWithData(NSImage::alloc(), &NSData::with_bytes(&png))
    {
        // SAFETY: on the main thread, with an image that is whole.
        unsafe { NSApplication::sharedApplication(main).setApplicationIconImage(Some(&image)) };
    }
    attributes
}

#[cfg(not(target_os = "macos"))]
pub fn set(icon: &Svg, attributes: WindowAttributes) -> WindowAttributes {
    let image = earkeep_framework_render::rasterize(icon, 64, 0);
    let icon = image.and_then(|i| winit::window::Icon::from_rgba(i.rgba().to_vec(), i.width(), i.height()).ok());
    attributes.with_window_icon(icon)
}
