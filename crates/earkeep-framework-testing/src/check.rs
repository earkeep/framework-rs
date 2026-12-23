use std::{collections::HashSet, fmt, panic::AssertUnwindSafe};

use earkeep_framework_scene::{Fill, Point, Shape};
use earkeep_framework_style::{Color, Theme};

use crate::{Ui, mount_story};

/// Something a person would stumble over.
#[derive(Clone, Debug, PartialEq)]
pub enum Problem {
    /// A control without a name says nothing to a screen reader.
    NoName { role: &'static str },
    /// Hard to hit with a finger or a shaking hand.
    TooSmall { name: String, width: f32, height: f32 },
    /// Text too close in colour to what is behind it.
    LowContrast { text: String, contrast: f32 },
}
impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Problem::NoName { role } => write!(f, "a {role} has no name"),
            Problem::TooSmall { name, width, height } => {
                write!(f, "{name:?} is only {width} x {height}, too small to hit")
            }
            Problem::LowContrast { text, contrast } => {
                write!(f, "the text {text:?} has a contrast of {contrast:.1}, and needs 3")
            }
        }
    }
}

/// Looks for problems on the page as it is.
pub fn check(ui: &Ui) -> Vec<Problem> {
    let mut problems = Vec::new();
    ui.semantics().walk(&mut |s| {
        if s.focusable && s.name.is_empty() {
            problems.push(Problem::NoName { role: s.role.name() });
        }
        if s.focusable && !s.disabled && (s.bounds.w < 16.0 || s.bounds.h < 16.0) {
            problems.push(Problem::TooSmall { name: s.name.clone(), width: s.bounds.w, height: s.bounds.h });
        }
    });
    let scene = ui.scene();
    let mut seen = HashSet::new();
    for (i, prim) in scene.prims.iter().enumerate() {
        let Shape::Glyphs(run) = &prim.shape else { continue };
        let Some(first) = run.glyphs.first() else { continue };
        // Faded text is out of use on purpose.
        if prim.opacity < 1.0 || run.text.trim().is_empty() || !seen.insert(run.text.clone()) {
            continue;
        }
        let at = prim.transform.apply(Point::new(first.x + 1.0, first.y - run.size / 3.0));
        let mut behind = scene.background;
        for below in &scene.prims[..i] {
            if let Shape::Quad { rect, fill, .. } = &below.shape
                && below.transform.bounds(*rect).contains(at)
            {
                let color = match fill {
                    Fill::Solid(color) => *color,
                    Fill::Linear { stops, .. } => stops[0].0,
                    Fill::None => continue,
                };
                behind = behind.mix(Color { a: 255, ..color }, color.a as f32 / 255.0 * below.opacity);
            }
        }
        let color = behind.mix(Color { a: 255, ..run.color }, run.color.a as f32 / 255.0);
        let contrast = color.contrast(behind);
        if contrast < 3.0 {
            problems.push(Problem::LowContrast { text: run.text.clone(), contrast });
        }
    }
    problems
}

/// Draws every story, light and dark, wide and narrow, and fails with all that is wrong. One
/// test that covers whatever has a story:
///
/// ```ignore
/// #[test]
/// fn stories() {
///     earkeep_framework::testing::check_all_stories(token::light(), token::dark());
/// }
/// ```
pub fn check_all_stories(light: Theme, dark: Theme) {
    check_stories("", light, dark);
}

/// [`check_all_stories`] for those whose title starts with `titled`, where stories in one program
/// have themes of their own.
pub fn check_stories(titled: &str, light: Theme, dark: Theme) {
    let mut failed = Vec::new();
    let mut count = 0;
    for group in earkeep_framework_stories::all().into_iter().filter(|g| g.title.starts_with(titled)) {
        for entry in group.stories {
            count += 1;
            let name = format!("{} / {} ({}:{})", group.title, entry.label, entry.file, entry.line);
            let result = std::panic::catch_unwind(AssertUnwindSafe(|| {
                let ui = mount_story((entry.make)());
                let (width, height) = ui.tree().size();
                let mut found = Vec::new();
                for (theme, width) in [(&light, width), (&dark, width), (&light, width * 0.7)] {
                    ui.set_theme(theme.clone());
                    ui.resize(width, height);
                    for problem in check(&ui) {
                        if !found.contains(&problem) {
                            found.push(problem);
                        }
                    }
                }
                ui.close();
                found
            }));
            match result {
                Ok(problems) => failed.extend(problems.into_iter().map(|p| format!("{name}: {p}"))),
                Err(_) => failed.push(format!("{name}: panicked, see above")),
            }
        }
    }
    assert!(count > 0, "there are no stories in this program");
    assert!(failed.is_empty(), "{} problems in {count} stories:\n{}", failed.len(), failed.join("\n"));
}
