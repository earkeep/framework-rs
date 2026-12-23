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
    sun = "M12 8a4 4 0 1 0 0 8a4 4 0 0 0 0-8zM12 2v2M12 20v2M4.9 4.9l1.4 1.4M17.7 17.7l1.4 1.4M2 12h2M20 12h2M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4";
    moon = "M20 14.5A8.5 8.5 0 0 1 9.5 4a8.5 8.5 0 1 0 10.5 10.5z";
    list = "M8 6h13M8 12h13M8 18h13M3 6h.01M3 12h.01M3 18h.01";
    circle = "M12 3a9 9 0 1 0 0 18a9 9 0 0 0 0-18z";
    circle_check = "M12 3a9 9 0 1 0 0 18a9 9 0 0 0 0-18zM8.5 12l2.5 2.5l4.5-5";
}
