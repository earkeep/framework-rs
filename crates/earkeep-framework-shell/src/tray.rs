//! An icon in the menu bar of macOS, the notification area of Windows and the panel of Linux.

use std::rc::Rc;

#[cfg(not(any(target_os = "android", target_os = "ios")))]
use earkeep_framework_render::rasterize_in;
use earkeep_framework_scene::Svg;
#[cfg(not(any(target_os = "android", target_os = "ios")))]
use earkeep_framework_style::Color;
#[cfg(not(any(target_os = "android", target_os = "ios")))]
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};

use crate::menus::MenuEntry;
#[cfg(not(any(target_os = "android", target_os = "ios")))]
use crate::menus::{Native, lines};

/// An icon beside the clock, for [`App::tray`](crate::App::tray).
#[derive(Clone)]
pub struct Tray {
    icon: Svg,
    mac_icon: Option<Face>,
    title: Option<String>,
    tooltip: Option<String>,
    menu: Vec<MenuEntry>,
    click: Option<Rc<dyn Fn()>>,
}
impl Tray {
    /// `currentColor` in the icon is black or white, whichever is seen on this system.
    pub fn new(icon: Svg) -> Self {
        Self { icon, mac_icon: None, title: None, tooltip: None, menu: Vec::new(), click: None }
    }
    /// Another icon for macOS, as a template: only its shape counts, and the system colours it to suit the menu bar and
    /// what is behind it. An icon with `currentColor` is one also without this.
    pub fn mac_icon(mut self, icon: Svg) -> Self {
        self.mac_icon = Some(Face { icon, is_template: true });
        self
    }
    /// Another icon for macOS, in its own colours.
    pub fn mac_icon_in_color(mut self, icon: Svg) -> Self {
        self.mac_icon = Some(Face { icon, is_template: false });
        self
    }
    /// Text beside the icon on macOS. Windows has no place for it.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }
    /// What the pointer over the icon shows.
    pub fn tooltip(mut self, tooltip: impl Into<String>) -> Self {
        self.tooltip = Some(tooltip.into());
        self
    }
    pub fn menu(mut self, entries: impl IntoIterator<Item = MenuEntry>) -> Self {
        self.menu = entries.into_iter().collect();
        self
    }
    /// For the left button; the menu is then for the right one. Without it, both open the menu. Have the same in the
    /// menu too: screen readers and some panels of Linux only reach that.
    pub fn on_click(mut self, action: impl Fn() + 'static) -> Self {
        self.click = Some(Rc::new(action));
        self
    }

    fn face(&self, is_mac: bool) -> Face {
        match &self.mac_icon {
            Some(face) if is_mac => face.clone(),
            _ => Face { icon: self.icon.clone(), is_template: is_mac && self.icon.is_tinted() },
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
struct Face {
    icon: Svg,
    is_template: bool,
}
#[cfg(not(any(target_os = "android", target_os = "ios")))]
impl Face {
    fn draw(&self, is_dark: bool) -> Option<Icon> {
        // In points it is 18 on macOS, as the system's own, for displays with two pixels each.
        let (size, scale) = if cfg!(target_os = "macos") { (36, 2.0) } else { (32, 1.0) };
        let color = if is_dark && !self.is_template { Color::WHITE } else { Color::BLACK };
        let image = rasterize_in(&self.icon, size, 0, color)?;
        Icon::from_rgba_with_scale(image.rgba().to_vec(), size, size, scale).ok()
    }
}

/// The icon that is there, and what it shows.
#[cfg(not(any(target_os = "android", target_os = "ios")))]
pub struct Shown {
    native: TrayIcon,
    menu: Native,
    face: (Face, bool),
    title: Option<String>,
    tooltip: Option<String>,
    click: Option<Rc<dyn Fn()>>,
}
#[cfg(not(any(target_os = "android", target_os = "ios")))]
impl Shown {
    pub fn new(tray: Tray, is_dark: bool) -> Result<Self, tray_icon::Error> {
        let face = tray.face(cfg!(target_os = "macos"));
        let mut builder = TrayIconBuilder::new().with_menu_on_left_click(tray.click.is_none());
        if let Some(icon) = face.draw(is_dark) {
            builder = with_icon(builder, icon, face.is_template);
        }
        let native = builder.build()?;
        let menu = Native::new("tray");
        let mut shown =
            Self { native, menu, face: (face, is_dark), title: None, tooltip: None, click: tray.click.clone() };
        shown.follow(tray, is_dark)?;
        Ok(shown)
    }

    pub fn follow(&mut self, tray: Tray, is_dark: bool) -> Result<(), tray_icon::Error> {
        self.recolor(tray.face(cfg!(target_os = "macos")), is_dark)?;
        if self.title != tray.title {
            self.native.set_title(tray.title.as_deref());
            self.title = tray.title;
        }
        if self.tooltip != tray.tooltip {
            self.native.set_tooltip(tray.tooltip.as_deref())?;
            self.tooltip = tray.tooltip;
        }
        if self.menu.show(lines(tray.menu)) {
            let menu = (!self.menu.is_empty()).then(|| Box::new(self.menu.menu().clone()) as _);
            self.native.set_menu(menu);
        }
        self.native.set_show_menu_on_left_click(tray.click.is_none());
        self.click = tray.click;
        Ok(())
    }
    /// For a system that became dark or light.
    pub fn set_dark(&mut self, is_dark: bool) -> Result<(), tray_icon::Error> {
        self.recolor(self.face.0.clone(), is_dark)
    }
    fn recolor(&mut self, face: Face, is_dark: bool) -> Result<(), tray_icon::Error> {
        // macOS colours a template itself, and others have colours of their own.
        let depends = face.icon.is_tinted() && !face.is_template;
        if self.face.0 != face || (depends && self.face.1 != is_dark) {
            set_icon(&self.native, face.draw(is_dark), face.is_template)?;
        }
        self.face = (face, is_dark);
        Ok(())
    }

    pub fn menu(&self) -> &Native {
        &self.menu
    }
    pub fn click(&self) -> Option<Rc<dyn Fn()>> {
        self.click.clone()
    }
}

#[cfg(target_os = "macos")]
fn with_icon(builder: TrayIconBuilder, icon: Icon, is_template: bool) -> TrayIconBuilder {
    if is_template { builder.with_icon_templated(icon) } else { builder.with_icon(icon) }
}
#[cfg(not(any(target_os = "macos", target_os = "android", target_os = "ios")))]
fn with_icon(builder: TrayIconBuilder, icon: Icon, _: bool) -> TrayIconBuilder {
    builder.with_icon(icon)
}

#[cfg(target_os = "macos")]
fn set_icon(tray: &TrayIcon, icon: Option<Icon>, is_template: bool) -> Result<(), tray_icon::Error> {
    if is_template { tray.set_icon_templated(icon) } else { tray.set_icon(icon) }
}
#[cfg(not(any(target_os = "macos", target_os = "android", target_os = "ios")))]
fn set_icon(tray: &TrayIcon, icon: Option<Icon>, _: bool) -> Result<(), tray_icon::Error> {
    tray.set_icon(icon)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn svg(color: &str) -> Svg {
        let path = format!(r#"<path fill="{color}" d="M0 0h8v8H0z"/>"#);
        Svg::parse(format!(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 8 8">{path}</svg>"#)).expect("valid")
    }

    #[test]
    fn macos_can_have_an_icon_of_its_own() {
        let (red, shape) = (svg("red"), svg("currentColor"));
        let plain = Tray::new(red.clone());
        assert_eq!(plain.face(true), Face { icon: red.clone(), is_template: false });
        let both = plain.clone().mac_icon(shape.clone());
        assert_eq!(both.face(true), Face { icon: shape.clone(), is_template: true });
        assert_eq!(both.face(false), Face { icon: red.clone(), is_template: false });
        assert!(!plain.mac_icon_in_color(shape.clone()).face(true).is_template);
        assert!(Tray::new(shape.clone()).face(true).is_template, "it takes a colour, so the system gives one");
        assert!(!Tray::new(shape).face(false).is_template);
    }
}
