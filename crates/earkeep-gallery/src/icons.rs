//! Lucide's (ISC), and the gallery's own mark.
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

/// Frames on a table.
pub fn mark() -> Svg {
    svg!(
        "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 32 32'>
            <rect width='32' height='32' rx='8' fill='#4a9eff'/>
            <g fill='#ffffff'><rect x='7' y='8' width='11' height='8' rx='2'/><rect x='20' y='8' width='5' height='8' rx='2' opacity='.7'/>
            <rect x='7' y='18' width='5' height='6' rx='2' opacity='.7'/><rect x='14' y='18' width='11' height='6' rx='2'/></g>
        </svg>"
    )
}
