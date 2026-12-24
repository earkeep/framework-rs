//! Windows whose page goes up to the top edge.
//!
//! macOS keeps its own buttons, moved to the middle of the strip. On Windows and Linux the window
//! has no frame, so the buttons are drawn here, and the edges are looked after here too.

use std::{rc::Rc, sync::Arc};

use earkeep_framework_reactive::Value;
use earkeep_framework_scene::Point;
use earkeep_framework_style::Style;
use earkeep_framework_tree::{EventKind, On, Role, Tag, TitlebarArea};
use earkeep_framework_view::{Template, dynamic, el, handler, styles};
use winit::window::{ResizeDirection, Window, WindowAttributes};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Titlebar {
    /// The system's, above the page.
    #[default]
    System,
    /// None: the page has the whole window. The height is that of the strip with the buttons.
    Page(Option<f32>),
}

/// How the window is now, for what is drawn in it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Shown {
    pub height: f32,
    pub maximized: bool,
    pub fullscreen: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Control {
    Minimize,
    Maximize,
    Close,
}

/// As wide as those of Windows.
const CONTROL: f32 = 46.0;
const HEIGHT: f32 = 32.0;

/// The buttons at the top right of a window without a frame. They stay above open dialogs, as one
/// can always close a window.
pub fn controls(shown: Value<Shown>, act: Rc<dyn Fn(Control)>) -> Template {
    let css = |css: &str| Style::parse(css).expect("valid");
    let layer = css("position: absolute; inset: 0 0 auto auto; z-index: 1000; display: flex; app-region: no-drag");
    let button = css("width: 46px; height: 100%; display: flex; align-items: center; justify-content: center;
        border-radius: 0; background: transparent; cursor: default; transition: background 100ms;
        &:hover { background: color-mix(in srgb, $ink 10%, transparent); }
        &:active { background: color-mix(in srgb, $ink 6%, transparent); }");
    let close = css("&:hover { background: #c42b1c; } &:active { background: #c42b1ce6; }");
    let icon = css("width: 10px; height: 10px; color: $ink");
    dynamic(move || {
        let now = shown.get();
        if now.fullscreen || now.height <= 0.0 {
            return Template::Empty;
        }
        let one = |control: Control| {
            let (name, path) = match control {
                Control::Minimize => ("Minimize", "M0 5h10"),
                Control::Maximize if now.maximized => ("Restore", "M2.5 2.5v-2h7v7h-2M.5 2.5h7v7h-7z"),
                Control::Maximize => ("Maximize", "M.5.5h9v9h-9z"),
                Control::Close => ("Close", "M.5.5l9 9M9.5.5l-9 9"),
            };
            let act = act.clone();
            // They take no focus, neither by Tab nor from the field that one is typing in.
            let press = On { prevent: true, ..On::new(EventKind::PointerDown) };
            let style =
                if control == Control::Close { vec![button.clone(), close.clone()] } else { vec![button.clone()] };
            el(Tag::Button)
                .label(name)
                .focusable(false)
                .style(styles(style))
                .on(press, handler(|_| ()))
                .on(On::new(EventKind::Click), handler(move |_| act(control)))
                .child(el(Tag::Icon).path(path).viewbox(10.0_f32).stroke(1.0_f32).style(styles(icon.clone())))
        };
        let height = Style::parse(&format!("height: {}px", now.height)).expect("valid");
        let row = el(Tag::Layer).role(Role::Toolbar).label("Window").style(styles(vec![layer.clone(), height]));
        let row =
            [Control::Minimize, Control::Maximize, Control::Close].into_iter().fold(row, |row, c| row.child(one(c)));
        earkeep_framework_view::IntoTemplate::into_template(row)
    })
}

/// The edge or corner to resize a window without a frame by.
pub fn edge(p: Point, (width, height): (f32, f32)) -> Option<ResizeDirection> {
    use ResizeDirection::*;
    const EDGE: f32 = 5.0;
    const CORNER: f32 = 12.0;
    let near = |reach: f32| (p.y < reach, p.x >= width - reach, p.y >= height - reach, p.x < reach);
    let ((top, right, bottom, left), corner) = (near(EDGE), near(CORNER));
    if !(top || right || bottom || left) {
        return None;
    }
    Some(match corner {
        (true, _, _, true) => NorthWest,
        (true, true, _, _) => NorthEast,
        (_, _, true, true) => SouthWest,
        (_, true, true, _) => SouthEast,
        _ if top => North,
        _ if bottom => South,
        _ if left => West,
        _ => East,
    })
}

/// Whether the buttons and the edges are the shell's to look after. Android has neither.
pub const DRAWN: bool = !cfg!(any(target_os = "macos", target_os = "android"));

impl Titlebar {
    pub fn prepare(self, attributes: WindowAttributes) -> WindowAttributes {
        if self == Titlebar::System {
            return attributes;
        }
        #[cfg(target_os = "macos")]
        {
            use winit::platform::macos::WindowAttributesExtMacOS;
            attributes.with_titlebar_transparent(true).with_title_hidden(true).with_fullsize_content_view(true)
        }
        #[cfg(target_os = "windows")]
        {
            use winit::platform::windows::WindowAttributesExtWindows;
            attributes.with_decorations(false).with_undecorated_shadow(true)
        }
        #[cfg(not(any(target_os = "macos", target_os = "windows")))]
        attributes.with_decorations(false)
    }

    /// Puts the system's buttons in their place, and says what is taken.
    pub fn arrange(self, window: &Arc<Window>) -> (TitlebarArea, Shown) {
        let Titlebar::Page(height) = self else { return Default::default() };
        let fullscreen = window.fullscreen().is_some();
        #[cfg(target_os = "macos")]
        let area = mac::arrange(window, height, fullscreen);
        // What the app asked for is room for its own bar. There are no buttons in it.
        #[cfg(target_os = "android")]
        let area = TitlebarArea { height: height.unwrap_or(0.0), left: 0.0, right: 0.0 };
        #[cfg(not(any(target_os = "macos", target_os = "android")))]
        let area = {
            let right = if fullscreen { 0.0 } else { 3.0 * CONTROL };
            TitlebarArea { height: height.unwrap_or(HEIGHT), left: 0.0, right }
        };
        (area, Shown { height: area.height, maximized: DRAWN && window.is_maximized(), fullscreen })
    }
}

/// What the buttons of Windows take, for pictures and tests made elsewhere.
pub fn drawn_area(height: Option<f32>) -> TitlebarArea {
    TitlebarArea { height: height.unwrap_or(HEIGHT), left: 0.0, right: 3.0 * CONTROL }
}

#[cfg(target_os = "macos")]
mod mac {
    use objc2_app_kit::{NSView, NSWindowButton};
    use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};

    use super::{HEIGHT, TitlebarArea, Window};

    pub fn arrange(window: &Window, height: Option<f32>, fullscreen: bool) -> TitlebarArea {
        let plain = TitlebarArea { height: height.unwrap_or(HEIGHT), left: 0.0, right: 0.0 };
        let Ok(handle) = window.window_handle() else { return plain };
        let RawWindowHandle::AppKit(handle) = handle.as_raw() else { return plain };
        // SAFETY: winit gives the window's own view, which lives as long as `window`, and only
        // lends it on the main thread, which the event loop runs on.
        let view: &NSView = unsafe { handle.ns_view.cast().as_ref() };
        let Some(window) = view.window() else { return plain };
        // A press on the strip would move the window whatever is there. `app-region` says where.
        window.setMovable(false);
        let system = (window.frame().size.height - window.contentLayoutRect().size.height) as f32;
        let height = height.unwrap_or(if system > 0.0 { system } else { HEIGHT });
        // In full screen the buttons come down with the menu bar, over the page.
        if fullscreen {
            return TitlebarArea { height, ..plain };
        }
        let all = [NSWindowButton::CloseButton, NSWindowButton::MiniaturizeButton, NSWindowButton::ZoomButton];
        let buttons: Vec<_> = all.into_iter().filter_map(|b| window.standardWindowButton(b)).collect();
        let (Some(first), Some(last)) = (buttons.first(), buttons.last()) else {
            return TitlebarArea { height, ..plain };
        };
        // SAFETY: the buttons are in the window, and so are the views around them.
        let around = unsafe { first.superview().and_then(|bar| bar.superview()) };
        let Some(around) = around else { return TitlebarArea { height, ..plain } };

        let mut strip = around.frame();
        strip.size.height = height as f64;
        strip.origin.y = window.frame().size.height - strip.size.height;
        if around.frame() != strip {
            around.setFrame(strip);
        }
        let (size, start) = (first.frame().size, first.frame().origin.x);
        // As far from the left as from the top, as in Apple's own windows with a high bar.
        let margin = ((height as f64 - size.height) / 2.0).clamp(7.0, 20.0);
        for button in &buttons {
            let mut origin = button.frame().origin;
            origin.x += margin - start;
            origin.y = ((height as f64 - size.height) / 2.0).round();
            if button.frame().origin != origin {
                button.setFrameOrigin(origin);
            }
        }
        let end = last.frame().origin.x + last.frame().size.width;
        TitlebarArea { height, left: (end + margin.max(12.0)) as f32, right: 0.0 }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_window_is_resized_by_its_edges_and_corners() {
        let at = |x, y| edge(Point::new(x, y), (800.0, 600.0));
        assert_eq!(at(400.0, 300.0), None);
        assert_eq!(at(400.0, 2.0), Some(ResizeDirection::North));
        assert_eq!(at(2.0, 300.0), Some(ResizeDirection::West));
        assert_eq!(at(798.0, 9.0), Some(ResizeDirection::NorthEast));
        assert_eq!(at(9.0, 598.0), Some(ResizeDirection::SouthWest));
        assert_eq!(at(9.0, 9.0), None, "inside, though near a corner");
    }
}
