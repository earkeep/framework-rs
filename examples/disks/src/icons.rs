//! From Lucide (ISC).
use earkeep_framework::prelude::*;

pub const FOLDER: &str = "M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2Z";
pub const FILE: &str = "M15 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V7ZM14 2v4a2 2 0 0 0 2 2h4";
pub const REST: &str = "M5 12h.01M12 12h.01M19 12h.01";
pub const WARNING: &str = "m21.73 18-8-14a2 2 0 0 0-3.48 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3M12 9v4M12 17h.01";

/// Those that the buttons of a kit take, as pictures.
macro_rules! pictures {
    ($($name:ident = $path:literal;)+) => { $(
        pub fn $name() -> Svg {
            svg!(concat!(
                "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none' stroke='currentColor' ",
                "stroke-width='2' stroke-linecap='round' stroke-linejoin='round'><path d='", $path, "'/></svg>"
            ))
        }
    )+ };
}
pictures! {
    show = "M15 3h6v6M10 14 21 3M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6";
    open = "m6 9 6 6 6-6";
    shut = "m9 18 6-6-6-6";
    cross = "M18 6 6 18M6 6l12 12";
    up = "m9 14-5-5 5-5M4 9h10.5a5.5 5.5 0 0 1 0 11H11";
}
