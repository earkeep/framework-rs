//! Lucide's (ISC).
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
    menu = "<path d='M4 6h16M4 12h16M4 18h16'/>";
    outside = "<path d='M8 7h9v9M17 7L7 17'/>";
    search = "<circle cx='11' cy='11' r='7'/><path d='M16.2 16.2L21 21'/>";
    sliders = "<path d='M4 21v-7M4 10V3M12 21v-9M12 8V3M20 21v-5M20 12V3M2 14h4M10 8h4M18 16h4'/>";
    form = "<path d='M12 3H5a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h14a2 2 0 0 0 2-2v-7'/><path d='M18.4 2.6a2.1 2.1 0 0 1 3 3L12.4 14.6l-4 1 1-4Z'/>";
    message = "<path d='M7.9 20A9 9 0 1 0 4 16.1L2 22Z'/>";
    rows = "<path d='M3 6h18M3 12h18M3 18h18'/>";
    plus = "<path d='M5 12h14M12 5v14'/>";
    star = "<path d='M12 2l3.1 6.3 6.9 1-5 4.9 1.2 6.8-6.2-3.2L5.8 21 7 14.2 2 9.3l6.9-1Z'/>";
    bell = "<path d='M6 8a6 6 0 0 1 12 0c0 7 3 9 3 9H3s3-2 3-9M10.3 21a1.9 1.9 0 0 0 3.4 0'/>";
    wifi = "<path d='M5 13a10 10 0 0 1 14 0M8.5 16.4a5 5 0 0 1 7 0M2 8.8a15 15 0 0 1 20 0M12 20h.01'/>";
    trash = "<path d='M3 6h18M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6M8 6V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2'/>";
}
