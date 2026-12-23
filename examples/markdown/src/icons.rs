//! Drawn with lines in a square of 24.
use earkeep_framework::prelude::*;

macro_rules! icons {
    ($($name:ident = $path:literal;)+) => { $(
        pub fn $name() -> Svg {
            svg!(concat!(
                "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none' stroke='currentColor' ",
                "stroke-width='2' stroke-linecap='round' stroke-linejoin='round'><path d='", $path, "'/></svg>"
            ))
        }
    )+ };
}
icons! {
    undo = "M8 5L4 9l4 4M4 9h10a5 5 0 0 1 0 10h-3";
    redo = "M16 5l4 4l-4 4M20 9H10a5 5 0 0 0 0 10h3";
    bold = "M7 4h6a4 4 0 0 1 0 8H7zM7 12h7a4 4 0 0 1 0 8H7z";
    italic = "M10 4h8M6 20h8M14 4l-4 16";
    strike = "M4 12h16M17 7a4 3 0 0 0-4-3h-2a4 3 0 0 0-3 5M7 17a4 3 0 0 0 4 3h2a4 3 0 0 0 3-5";
    code = "M8 7l-5 5l5 5M16 7l5 5l-5 5";
    link = "M10 14a4 4 0 0 0 6 0l3-3a4 4 0 0 0-6-6l-1 1M14 10a4 4 0 0 0-6 0l-3 3a4 4 0 0 0 6 6l1-1";
    comment = "M4 5h16v11h-9l-4 4v-4H4zM8 9h8M8 12h5";
}
