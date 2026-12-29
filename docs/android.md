# Android

The same app runs on Android 11 and later. `todos`, `kits` and their galleries do; tried in the emulator of Android 16.

```sh
scripts/android.sh run -p todos                       # builds, installs and starts it
scripts/android.sh run -p todos --bin todos-gallery   # its gallery
scripts/android.sh run -p kits --bin kits-gallery     # its stories
scripts/android.sh build -p todos --release           # only the APK
```

`--title` is the name under the icon and `--id` what Android knows the app by. There is no Gradle.

## What it takes

- `rustup target add aarch64-linux-android`
- A JDK, in `JAVA_HOME`.
- The Android SDK in `ANDROID_HOME`, with what `sdkmanager "platform-tools" "platforms;android-36" "build-tools;37.0.0" "ndk;30.0.16248370"` installs.

## An app of your own

On Android a program is a library. Beside the program, `android/my-app.rs` starts it:

```rust,ignore
#[path = "../src/main.rs"]
mod program;

earkeep_framework::android_main!(program::main);
```

`main` has to be `pub`, and `Cargo.toml` names the library:

```toml
[[example]]
name = "my-app-android"
path = "android/my-app.rs"
crate-type = ["cdylib"]
```

## What is different there

- `HOME` and the current folder are the app's own folder. Comments left in a gallery stay on the phone.
- A window `without_titlebar()`, or with a `titlebar_height`, has the whole screen, also under the system's bars and the cutout. `env(safe-area-inset-top)`, `-right`, `-bottom` and `-left` say what they cover. In another window the page is laid out in what they leave free, and only its background goes on under them.
- The keyboard knows the text of the input, so it corrects words that are already written, and starts a sentence with a capital and nothing else. `inputmode`, `autocapitalize` and `autocorrect` choose the keyboard and what it does by itself.
- Text is as large as the person has chosen in the system's settings, also while the app runs. That goes for every font size and line height. Give what holds a text a `min-height` and not a `height`.
- The keyboard makes the page lower, and the page follows it while it slides. With `under_keyboard()` it lies over the page instead, and `env(keyboard-inset-height)` is the room to leave at the end of what scrolls.
- A finger scrolls, and goes on after a swipe. A long press is the right button. Two fingers zoom as the wheel with Ctrl does. What hears both `on:pointerdown` and `on:pointermove`, such as a slider, follows the finger instead. The focus moves when the finger lifts, so the keyboard does not come or go under it.
- Back closes the keyboard, then what lies over the page. Then the page gets the key `BrowserBack`, and what does not take it leaves the app.
- A `<webview>` only opens `https:` addresses: Android refuses `http:`, unless the manifest allows it. Every app may use the internet, as `scripts/android/AndroidManifest.xml` asks for it.
- A tray, hotkeys, the main menu and the Dock are not there; an app that has them still compiles.

## Not there yet

- Screen readers do not see the page.
- Icons of one's own, a signature for the Play Store, and an app bundle: the APK is signed with a key for debugging.
- The gallery does not build itself again when its source changes, and styles do not follow.
