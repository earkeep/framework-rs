# iOS

The same app runs on iOS 16 and later. `todos`, `kits` and their galleries do; tried in the simulator of iOS 27, on no iPhone.

```sh
scripts/ios.sh run -p todos                       # builds, installs and starts it in the simulator
scripts/ios.sh run -p todos --bin todos-gallery   # its gallery
scripts/ios.sh run -p kits --on "iPad Air"        # in another simulator
scripts/ios.sh build -p todos --release           # only the app
```

`--title` is the name under the icon and `--id` what iOS knows the app by. The icon is `icon.svg` or `icon.png` beside the `Cargo.toml` of the app, or what `--icon` names: a square that is filled up to its corners, which iOS makes round. There is no Xcode project.

## What it takes

- `rustup target add aarch64-apple-ios-sim`, and `aarch64-apple-ios` for an iPhone.
- Xcode, from the App Store. Its licence is accepted with `sudo xcodebuild -license accept`.
- A simulator: `xcodebuild -downloadPlatform iOS`.

## An app of your own

Beside the program, `ios/my-app.rs` starts it:

```rust,ignore
#[path = "../src/main.rs"]
mod program;

earkeep_framework::ios_main!(program::main);
```

`main` has to be `pub`, and `Cargo.toml` names it:

```toml
[[example]]
name = "my-app-ios"
path = "ios/my-app.rs"
```

## What is different there

- `HOME` and the current folder are `Library/Application Support` of the app, since iOS lets nobody write above it.
- The window has the whole screen, whatever size was asked for. The bars, the keyboard and touches are as [on Android](android.md#what-is-different-there), without its Back.
- iOS itself writes in the inputs: it corrects words, starts sentences with a capital, composes Chinese and Japanese and takes dictation. A finger that rests on an input, or taps a word twice, gets iOS's menu with Cut, Copy and Paste, unless the page has an `on:contextmenu` there. `inputmode`, `autocapitalize` and `autocorrect` choose the keyboard and what it does by itself.
- Text is as large as the person has chosen in the system's settings, also while the app runs.
- `App::on_phase` hears when the app is hidden, shown again and ended, as [on Android](android.md#going-on-without-a-window). iOS lets no app go on without a window.
- A `<webview>` only opens `https:` addresses: iOS refuses `http:`, unless the `Info.plist` allows it.
- A tray, hotkeys, the main menu and the Dock are not there; an app that has them still compiles.

## Not there yet

- Signing. An iPhone only takes a signed app: `build --target aarch64-apple-ios` makes one that is not.
- Of a keyboard that is connected, only what iOS does in any text arrives, and no other keys and shortcuts.
- Handles at the ends of a selection, to drag them. A double tap selects a word, and the menu has Select All.
- The gallery does not build itself again when its source changes, and styles do not follow.
