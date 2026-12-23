# Styling and tokens

`css!` takes the declarations of CSS and checks them when the crate compiles. There are no selectors and no cascade. What there is: flexbox, grid, absolute positions, borders, gradients, shadows, transforms, transitions, `&:hover`, `&:active`, `&:focus-visible`, `&:disabled` and `@media` on the window's size.

```
use earkeep_framework::prelude::*;

const CARD: Style = css! {
    display: grid; grid-template-columns: auto minmax(0, 1fr); gap: 8px 12px;
    padding: 16px; border: 1px solid $border; border-radius: $radius; background: $paper;
    transition: border-color 120ms ease;
    &:hover { border-color: $accent; }
    @media (max-width: 480px) { grid-template-columns: minmax(0, 1fr); }
};
```

An element takes several: `style={[CARD, SELECTED]}`; later ones win.

Rust reads the text before the macro does and refuses numbers followed by `e`. Quote those: `font-size: "1.5em"`, `color: "#0ea5e9"`.

## Tokens

A token is a name for a colour, a length or a font. `tokens!` makes a set from another one:

```
use earkeep_framework::prelude::*;

tokens! {
    pub token {
        accent: color = light_dark("#0b6e4f", "#5fd3a5"),
        on-accent: color = light_dark("#ffffff", "#08241a"),
        // Made from others: these follow when a theme changes them.
        accent-soft: color = mix(accent, paper 85%),
        accent-faint: color = fade(accent, 20%),
        row: length = 44px,
    }
}
# fn main() {}
```

It has the framework's tokens too. A module next to it that says `use …::token;` can write `$accent-soft` and `height: $row`. The app says which set it uses:

```ignore
App::new(()).themes(token::light, token::dark).tokens(token::find).run::<Page>();
```

## UI kits

`earkeep-apple`, `earkeep-material` and `earkeep-fluent` are sets of components: buttons, fields, switches, sliders, menus, dialogs and others. Each is styled by tokens alone, so an app makes a kit its own without touching a component:

```ignore
tokens! {
    pub brand: earkeep_material::token {
        accent: color = light_dark("#0f766e", "#5eead4"),
        on-accent: color = light_dark("#ffffff", "#042f2e"),
        radius: length = 6px,
        highlight: color = mix(accent, paper 80%),   // a new one, for your own views
    }
}
```

The path starts with the name of a crate or with `crate::`.

Colours for hovering, pressing and containers are derived from these and follow. `accent`, `on-accent`, `paper`, `ink`, `danger` and `radius` exist in all three, with the same meaning. Each kit's `token` module lists the rest. To change one place only, every component takes a `style`.

Components have the same names and props in each kit, so changing kits is changing one `use`.
