//! From Lucide (ISC), drawn with lines in a square of 24.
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
    pencil = "M4 20h4L19 9l-4-4L4 16v4zM13.5 6.5l4 4";
    trash = "M4 7h16M10 11v6M14 11v6M6 7l1 13h10l1-13M9 7V4h6v3";
    settings = "M4 7h9M17 7h3M4 17h3M11 17h9M15 5a2 2 0 1 0 0 4a2 2 0 0 0 0-4zM9 15a2 2 0 1 0 0 4a2 2 0 0 0 0-4z";
    list = "M8 6h13M8 12h13M8 18h13M3 6h.01M3 12h.01M3 18h.01";
    circle = "M12 3a9 9 0 1 0 0 18a9 9 0 0 0 0-18z";
    circle_check = "M12 3a9 9 0 1 0 0 18a9 9 0 0 0 0-18zM8.5 12l2.5 2.5l4.5-5";
}
