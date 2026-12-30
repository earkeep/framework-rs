# Changelog

The format follows [Keep a Changelog](https://keepachangelog.com). Until 1.0, a minor version may break things; the changelog says what and how to adapt.

## 0.1.0, unreleased

The first version.

- Views, ViewModels, a container that the compiler checks, values that update only what read them.
- CSS on elements without the cascade: flexbox, grid, gradients, shadows, transforms, transitions, media queries. Styles follow while the app runs.
- `backdrop-filter` with `blur()`, `saturate()` and `brightness()`, `glass` for a bent and lit edge, `inset` shadows, and `prefers-reduced-transparency`.
- `&:focus-within`.
- Motion: `@keyframes` and `animation` with all of their parts, transitions of sizes, distances and fonts, also to and from `auto`, `@starting` and `@leaving` for what appears and goes away, `transform-origin`, `steps()` and `linear()`. `Animated` values with springs, `ElementRef::play`, and both can be awaited. The system's setting for less motion is followed on macOS and Android.
- What opens in the kits also closes with the motion of its system, disclosures unfold, and progress glides. Messages of a `Toaster` are at the bottom of the window, where they were meant to be.
- A mixed state for checkboxes (`indeterminate`, `&:indeterminate`), masked inputs (`masked`), and roles for menu bars, spin buttons, trees and grids, with `expanded`, `chosen`, `level` and `sort`.
- Tokens and themes; tokens can be derived from others and extended.
- Drawing with wgpu; text with parley and swash; SVG.
- Stories, a gallery with comments and a switch between UI kits, tests without a window, checks for contrast, size and names. The gallery builds itself again when its source changes.
- UI kits: `earkeep-framework-apple`, `earkeep-framework-material`, `earkeep-framework-fluent`, `earkeep-framework-shadcn`, and `earkeep-framework-kit` to make others.
- `earkeep-framework-native`: the components of the kits under one name, with the look of the platform, and `floating()` for a sidebar or toolbar of glass on macOS. The example apps use it.
- Windows without a title bar: `env(titlebar-…)`, `app-region: drag`, buttons drawn on Windows and Linux.
- `App::tray`, `hotkeys`, `main_menu` and `dock`: an icon in the tray with a menu, keys that work in other apps, the menus at the top of the screen on macOS, and whether the app is in its Dock. All follow the values they read. The icon can be another one on macOS. A window can hide when closed and start hidden.
- `App::run_windows` and `Windows`: an app with several windows, opened and closed from anywhere in it. Agents choose one with `window`.
- `earkeep-framework-mcp`, an MCP server with which an agent uses the debug builds that run, however they were started, records videos of what it does in them, and gets comments in the gallery as events.
- Android: `android_main!` starts the same app there, and `scripts/android.sh` makes the APK without Gradle. Touch scrolls, flings, pinches and long-presses; the keyboard on the screen, Back, dark mode and rotation work, and the galleries have a layout for phones.
- A page `without_titlebar()` goes under the bars of Android too: `env(safe-area-inset-top)`, `-right`, `-bottom` and `-left` leave them room. With `Window::under_keyboard()` the keyboard lies over the page, and `env(keyboard-inset-height)` is what it covers.
- iOS: `ios_main!` starts the same app there, and `scripts/ios.sh` makes the app without an Xcode project and starts it in the simulator. Touch, the keyboard on the screen, safe areas, dark mode, rotation, the clipboard and screen readers work. iOS corrects and composes words in the inputs, and has its menu there with Cut, Copy and Paste. An `icon.svg` beside the `Cargo.toml` is the app's icon.
- A finger moves the focus when it lifts, as in browsers. It did when it came down, so the keyboard went away, the page moved, and a tap on a button was lost.
- A word that is still being composed is in the value of its input, and `on:input` tells of it, as in browsers. A button that waits for a text stayed disabled until the word was finished, and a tap elsewhere lost the word. Where the focus moves, the word stays in the input it was written in, and nothing that the keyboard says late goes to the next one.
- On iOS, a word that the keyboard corrects when a finger comes down in another field is corrected where it was typed. The end of the text in the other field was replaced.
- `inputmode`, `autocapitalize` and `autocorrect` on inputs, and on the `TextField` of the kits, choose the keyboard on the screen and what it does by itself. Number fields and search fields ask for theirs. A focusable `<box>` with `on:commit` takes the last two, also while it has the focus.
- The size of text that is set in Android and iOS goes for every font size and line height, also while the app runs. Fields, selects and buttons of the kits grow where it would not fit.
- The keyboard of Android knows the text of the input, and what is around the caret of a page that writes by itself. It corrects words that are already written, and no longer starts with a capital in the middle of a line.
- The page follows the keyboard of Android and iOS while it slides. It was at its new place at once.
- An address that cannot be opened is no longer written to the log, since what it has in it may be private.
- `<webview>` and `WebPage`: a page of the web, or one written in the app, in the page of the app, drawn by WebKit on macOS and iOS, WebView2 on Windows, WebKitGTK on Linux and the `WebView` of Android. Menus and dialogs lie over it, and it can exchange texts with the app.
- `Event::open` shows a page of the web in the person's browser.
- The gallery shows stories of whole windows with the buttons of macOS or of Windows: `Story::without_titlebar()` and `Story::titlebar_height()` say which stories those are. On a phone they have the bars of iOS or Android, and `None` shows only the app. `Themes::targets` says whether an app is made for the desktop, for phones or for both.
- `Story::with_keyboard()` shows a whole window with the keyboard of iOS or Android open, below the page or over it as `Story::under_keyboard()` says, `Story::text_scale()` with larger text, for which the gallery also has a switch, and `Story::after()` taps and types in a story once it is shown.
- Lists of the Apple and Material kits that are longer than their place can be scrolled. They were cut off.
- Examples: todos, a timer in the tray, a markdown editor with a window for each folder, a disk map, a small web browser, and a browser of the kits: each component on a page with what it is for, its states, its variants and their code, and links to the documentation of its original.
