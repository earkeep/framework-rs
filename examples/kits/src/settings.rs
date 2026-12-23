use earkeep_framework::{
    prelude::*,
    style::{Color, Theme},
};

/// A brand's colour for the light and the dark, with what is written on it.
pub struct Brand {
    pub name: &'static str,
    pub light: (Color, Color),
    pub dark: (Color, Color),
}
pub const BRANDS: [Brand; 4] = [
    Brand { name: "The kit's own", light: (Color::WHITE, Color::WHITE), dark: (Color::WHITE, Color::WHITE) },
    Brand {
        name: "Teal",
        light: (Color::hex(0x0f766eff), Color::WHITE),
        dark: (Color::hex(0x5eead4ff), Color::hex(0x042f2eff)),
    },
    Brand {
        name: "Orange",
        light: (Color::hex(0xc2410cff), Color::WHITE),
        dark: (Color::hex(0xfdba74ff), Color::hex(0x431407ff)),
    },
    Brand {
        name: "Pink",
        light: (Color::hex(0xbe185dff), Color::WHITE),
        dark: (Color::hex(0xf9a8d4ff), Color::hex(0x500724ff)),
    },
];
pub const KITS: [&str; 4] = ["Apple", "Material", "Windows", "shadcn"];

/// What the window looks like.
#[derive(Clone)]
pub struct Settings {
    pub kit: Value<usize>,
    pub brand: Value<usize>,
    /// How many times rounder than the kit has it.
    pub roundness: Value<f32>,
    pub is_dark: Value<bool>,
}
impl Default for Settings {
    fn default() -> Self {
        Self { kit: Value::default(), brand: Value::default(), roundness: Value::new(1.0), is_dark: Value::default() }
    }
}
impl PartialEq for Settings {
    fn eq(&self, other: &Self) -> bool {
        self.theme() == other.theme()
    }
}
#[service]
impl Settings {
    pub fn new() -> Self {
        Self::default()
    }
    /// The kit's theme with a few tokens changed. No component knows.
    pub fn theme(&self) -> Theme {
        let is_dark = self.is_dark.get();
        let mut theme = match (self.kit.get(), is_dark) {
            (0, false) => earkeep_framework_apple::token::light(),
            (0, true) => earkeep_framework_apple::token::dark(),
            (1, false) => earkeep_framework_material::token::light(),
            (1, true) => earkeep_framework_material::token::dark(),
            (2, false) => earkeep_framework_fluent::token::light(),
            (2, true) => earkeep_framework_fluent::token::dark(),
            (_, false) => earkeep_framework_shadcn::token::light(),
            (_, true) => earkeep_framework_shadcn::token::dark(),
        };
        if let Some(brand) = BRANDS.get(self.brand.get()).filter(|_| self.brand.get() > 0) {
            use earkeep_framework::style::token;
            let (accent, on_accent) = if is_dark { brand.dark } else { brand.light };
            theme = theme.with_color(token::accent, accent).with_color(token::on_accent, on_accent);
        }
        for (name, length) in &mut theme.lengths {
            if name.starts_with("radius") {
                *length *= self.roundness.get();
            }
        }
        theme
    }
}
