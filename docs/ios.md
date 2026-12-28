# iOS

The same app runs on iOS 16 and later. `todos`, `kits` and their galleries do; tried in the simulator of iOS 27, on no iPhone.

```sh
scripts/ios.sh run -p todos                       # builds, installs and starts it in the simulator
scripts/ios.sh run -p todos --bin todos-gallery   # its gallery
scripts/ios.sh run -p kits --on "iPad Air"        # in another simulator
scripts/ios.sh build -p todos --release           # only the app
```

`--title` is the name under the icon and `--id` what iOS knows the app by. There is no Xcode project.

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
- A tray, hotkeys, the main menu and the Dock are not there; an app that has them still compiles.

## Not there yet

- Signing. An iPhone only takes a signed app: `build --target aarch64-apple-ios` makes one that is not.
- The keyboard writes letters and deletes them. It does not correct words, does not compose them as Chinese and Japanese need, and does not know a field for a password. Arrows and shortcuts of a keyboard that is connected do not arrive.
- Pasting. Only the shortcut does it, and fields have no menu for a finger.
- Icons of one's own.
- The gallery does not build itself again when its source changes, and styles do not follow.
