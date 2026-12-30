# Styling and tokens

`css!` takes the declarations of CSS and checks them when the crate compiles. There are no selectors and no cascade. What there is: flexbox, grid, absolute positions, borders, gradients, shadows (also `inset`), backdrop filters, transforms, transitions, `@keyframes`, `&:hover`, `&:active`, `&:focus-visible`, `&:focus-within`, `&:disabled`, `&:checked`, `&:indeterminate` and `@media` on the window's size.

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

How things move has [a chapter of its own](crate::guide::motion).

Rust reads the text before the macro does and refuses numbers followed by `e`. Quote those: `font-size: "1.5em"`, `color: "#0ea5e9"`.

## What is behind an element

`backdrop-filter` changes how what is behind an element looks through it, as in CSS. `blur()`, `saturate()` and `brightness()` are there. It is clipped to the border radius, and follows `opacity` and transforms. Give the element a background that is partly transparent, or nothing of it shows.

```
use earkeep_framework::prelude::*;

const BAR: Style = css! {
    backdrop-filter: blur(20px) saturate(180%);
    background: rgba(255, 255, 255, 0.6);
    @media (prefers-reduced-transparency: reduce) { backdrop-filter: none; background: $card; }
};
```

As in browsers, the blur sees only what is behind the element's own box, mirrored at its edges, so neighbours do not bleed into each other. All blurs of a list become one, and so do all the saturations and brightnesses. It shows what this window drew before the element, never the desktop or other windows.

`glass` is not CSS. It adds what a pane of glass does at its edge, such as Apple's Liquid Glass. It is off unless you set it.

- `refraction(16px)`: an edge this wide bends what is behind it like a lens. What is up to this far outside the box is drawn into the rim.
- `rim(0.6)`: a highlight on the edge, brightest towards the top left and the bottom right. From 0 to 1.

```
use earkeep_framework::prelude::*;

// The regular kind: frosted, so that text on it can be read over anything.
const REGULAR: Style = css! {
    backdrop-filter: blur(20px) saturate(180%);
    glass: refraction(14px) rim(0.6);
    background: rgba(255, 255, 255, 0.45);
    border-radius: 22px;
};
// The clear kind, for over pictures. Over bright ones, dim with `background: rgba(0, 0, 0, 0.35)`.
const CLEAR: Style = css! {
    backdrop-filter: blur(2px);
    glass: refraction(18px) rim(0.8);
    background: rgba(255, 255, 255, 0.08);
    border-radius: 22px;
};
```

Glass does not look at what is behind it to choose its colours: a tint from tokens, `blur()` and `brightness()` keep text readable in the light and the dark theme.

When the system asks for reduced transparency (read on macOS), when a theme does (`Theme::with_reduced_transparency`) or when a test does (`ui.tree().set_reduced_transparency(true)`), an element with `glass` becomes opaque: its background over `$paper`, with no filter, lens or highlight. An element with only a `backdrop-filter` stays as it is, since it may be the dimming behind a dialog. Say what it becomes in `@media (prefers-reduced-transparency: reduce)`, which also overrides the automatic surface of glass.

Both `backdrop-filter` and `glass` can be animated: `transition: backdrop-filter 200ms`.

A page without them is drawn as before. With them, each frame is drawn into a picture first, and is interrupted to blur what is behind. Panes that do not overlap share an interruption, so ten buttons side by side cost about as much as one bar. Panes over each other cost one each, about a quarter of a millisecond on a laptop. Panes that are filled together do not see each other past their edges, only when they overlap. Do not put glass on every row of a long list.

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

`earkeep-framework-apple`, `earkeep-framework-material`, `earkeep-framework-fluent` and `earkeep-framework-shadcn` are sets of components: buttons, fields, switches, sliders, menus, dialogs and others. Each is styled by tokens alone, so an app makes a kit its own without touching a component:

```ignore
tokens! {
    pub brand: earkeep_framework_material::token {
        accent: color = light_dark("#0f766e", "#5eead4"),
        on-accent: color = light_dark("#ffffff", "#042f2e"),
        radius: length = 6px,
        highlight: color = mix(accent, paper 80%),   // a new one, for your own views
    }
}
```

The path starts with the name of a crate or with `crate::`.

Colours for hovering, pressing and containers are derived from these and follow. `accent`, `on-accent`, `paper`, `ink`, `danger` and `radius` exist in all of them, with the same meaning. Each kit's `token` module lists the rest. To change one place only, every component takes a `style`.

Components have the same names and props in each kit, so changing kits is changing one `use`.

### The look of the platform

`earkeep-framework-native` has the same components and picks the kit while the app runs: Apple on macOS and iOS, Windows on Windows, Material elsewhere. The shadcn kit follows no platform and is not one of them. An app lays its own tokens and accent on the kit's, whichever it is:

```ignore
use earkeep_framework_native::{Button, Kind};

tokens! {
    pub token: earkeep_framework_native::token {
        accent: color = light_dark("#0f766e", "#5eead4"),
        on-accent: color = light_dark("#ffffff", "#042f2e"),
        row: length = 44px,
    }
}
App::new(()).themes(token::light, token::dark).tokens(token::find).run::<Page>();
```

A token that the app does not set comes from the kit in force, so it differs between platforms. The platform only gives the default: `set_kit(Kit::Material)` changes it while the app runs, and `EARKEEP_KIT=apple`, `material` or `windows` does for a person who wants to try one. Every kit is compiled in, so all of them can be tested and seen on any computer.

On macOS, sidebars and toolbars float as panes of glass. `floating()` gives a bar of your own that look on the Apple kit and adds nothing on the others.

Kits put the buttons of a dialog in different orders. `dialog_actions([cancel, save])` takes them with the most wanted last and orders them for the kit.

A gallery offers the three with the app's tokens:

```ignore
use earkeep_framework_gallery::{Kit, run_kits_with};

static KITS: [Kit; 3] = earkeep_framework_native::kits!(token);
run_kits_with(&KITS, earkeep_framework_native::kit().name(), earkeep_framework_native::set_kit_named);
```

## Windows without a title bar

`Window::titled("Notes").without_titlebar()` gives the page the whole window. macOS keeps its round buttons; on Windows and Linux the framework draws the buttons. With `.titlebar_height(52.0)` they sit in the middle of a strip as high as your toolbar.

Leave them room, and say where the window can be moved by:

```
# use earkeep_framework::prelude::*;
const TOOLBAR: Style = css! {
    display: flex; align-items: center; min-height: env(titlebar-height); app-region: drag;
    padding-left: max(16px, env(titlebar-inset-left));
    padding-right: max(16px, env(titlebar-inset-right));
};
```

All three are 0 in a window with a title bar, in full screen the insets are, and in tests until `ui.set_titlebar(52.0, 84.0, 0.0)`. Buttons, fields and whatever listens to the pointer work as usual inside `app-region: drag`; `no-drag` takes out anything else. `max()` takes pixels and one `env()`, nothing more. A story of the whole window says `.without_titlebar()` or `.titlebar_height(52.0)` too, and the gallery shows it with the buttons of macOS or Windows, or with the bars of a phone.

On Android such a page also goes under the bars of the system. Leave them room too: `padding-top: env(safe-area-inset-top)`, and so on with `-right`, `-bottom` and `-left`. With `Window::under_keyboard()` the keyboard on the screen lies over the page, and `env(keyboard-inset-height)` is how much it covers. Give what scrolls that much `padding-bottom`: the field one types in is then scrolled to above the keyboard. All of these are 0 on a desktop, and in tests until `ui.set_covered(…)`.
