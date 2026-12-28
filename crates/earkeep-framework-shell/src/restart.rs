//! Exchanges a running app for its new build, with the window where it is.

use std::{cell::RefCell, path::PathBuf};

use serde_json::{Value, json};
use winit::dpi::{PhysicalPosition, PhysicalSize};

/// Where the window was, for the program that takes over.
const PLACE: &str = "EARKEEP_WINDOW";

thread_local! {
    static NEXT: RefCell<Option<PathBuf>> = const { RefCell::new(None) };
}

/// Whether this system can: Windows keeps the file of a running program, so there is no new one, and an
/// app of iOS may not start another.
pub const CAN: bool = cfg!(all(unix, not(target_os = "ios")));

/// Ends the app as if its window was closed, and runs `program` in its place, with the same arguments, in the same
/// terminal. To be called on the thread of the window.
pub fn restart(program: PathBuf) {
    NEXT.set(Some(program));
}
/// The program that was asked for, once.
pub fn asked() -> Option<PathBuf> {
    NEXT.take()
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Place {
    pub at: Option<PhysicalPosition<i32>>,
    pub size: PhysicalSize<u32>,
    pub is_maximized: bool,
    /// A window in the background stays there, and out of the way of who edits the source.
    pub has_focus: bool,
}
impl Place {
    pub fn of(window: &winit::window::Window) -> Self {
        Self {
            at: window.outer_position().ok(),
            size: window.inner_size(),
            is_maximized: window.is_maximized(),
            has_focus: window.has_focus(),
        }
    }
    /// What the program before this one left. Only this one sees it, and not what it starts.
    pub fn left() -> Option<Self> {
        let left = std::env::var(PLACE).ok()?;
        // SAFETY: this is asked before the app has started, when it has no other thread that could read them.
        unsafe { std::env::remove_var(PLACE) };
        Self::parse(&left)
    }
    fn parse(text: &str) -> Option<Self> {
        let all: Value = serde_json::from_str(text).ok()?;
        let number = |key: &str| all[key].as_i64().and_then(|n| i32::try_from(n).ok());
        let side = |key: &str| number(key).and_then(|n| u32::try_from(n).ok()).filter(|n| *n > 0);
        Some(Self {
            at: number("x").zip(number("y")).map(PhysicalPosition::from),
            size: PhysicalSize::new(side("width")?, side("height")?),
            is_maximized: all["maximized"] == true,
            has_focus: all["focus"] == true,
        })
    }
    fn text(&self) -> String {
        let Self { at, size, is_maximized, has_focus } = self;
        json!({
            "x": at.map(|at| at.x), "y": at.map(|at| at.y), "width": size.width, "height": size.height,
            "maximized": is_maximized, "focus": has_focus,
        })
        .to_string()
    }
}

/// Only comes back if it failed.
#[cfg(unix)]
pub(crate) fn exchange(program: &std::path::Path, place: Place) {
    use std::os::unix::process::CommandExt;

    let mut next = std::process::Command::new(program);
    let error = next.args(std::env::args_os().skip(1)).env(PLACE, place.text()).exec();
    eprintln!("{} cannot be started: {error}", program.display());
}
#[cfg(not(unix))]
pub(crate) fn exchange(_: &std::path::Path, place: Place) {
    drop(place.text());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_next_program_reads_what_this_one_writes() {
        let place = Place {
            at: Some(PhysicalPosition::new(-1200, 40)),
            size: PhysicalSize::new(2560, 1720),
            is_maximized: false,
            has_focus: true,
        };
        assert_eq!(Place::parse(&place.text()), Some(place));
        // Wayland does not tell where a window is.
        let place = Place { at: None, has_focus: false, ..place };
        assert_eq!(Place::parse(&place.text()), Some(place));
        for bad in ["", "{}", "[1]", r#"{"width": 0, "height": 10}"#, r#"{"width": 1e99, "height": -1}"#] {
            assert_eq!(Place::parse(bad), None, "{bad}");
        }
    }
}
