//! Lucide's (ISC), and the framework's own.
use earkeep_framework::prelude::*;

macro_rules! icons {
    ($($name:ident = $inside:literal;)+) => { $(
        pub fn $name() -> Svg {
            svg!(concat!(
                "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none' stroke='currentColor' ",
                "stroke-width='2' stroke-linecap='round' stroke-linejoin='round'>", $inside, "</svg>"
            ))
        }
    )+ };
}
icons! {
    pointer = "<path d='M4.037 4.688a.495.495 0 0 1 .651-.651l16 6.5a.5.5 0 0 1-.063.947l-6.124 1.58a2 2 0 0 0-1.438 1.435l-1.579 6.126a.5.5 0 0 1-.947.063z'/>";
    comment = "<path d='M7.9 20A9 9 0 1 0 4 16.1L2 22Z'/>";
    chevron = "<path d='m6 9 6 6 6-6'/>";
    system = "<path d='M12 8a2.83 2.83 0 0 0 4 4 4 4 0 1 1-4-4'/><path d='M12 2v2'/><path d='M12 20v2'/><path d='m4.93 4.93 1.41 1.41'/><path d='m17.66 17.66 1.41 1.41'/><path d='M2 12h2'/><path d='M20 12h2'/><path d='m6.34 17.66-1.41 1.41'/><path d='m19.07 4.93-1.41 1.41'/>";
    sun = "<circle cx='12' cy='12' r='4'/><path d='M12 2v2'/><path d='M12 20v2'/><path d='m4.93 4.93 1.41 1.41'/><path d='m17.66 17.66 1.41 1.41'/><path d='M2 12h2'/><path d='M20 12h2'/><path d='m6.34 17.66-1.41 1.41'/><path d='m19.07 4.93-1.41 1.41'/>";
    moon = "<path d='M12 3a6 6 0 0 0 9 9 9 9 0 1 1-9-9Z'/>";
}

/// The framework's.
pub fn mark() -> Svg {
    svg!(include_str!("framework.svg"))
}
