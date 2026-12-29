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

## Going on without a window

The app hears of what the system does with it:

```rust,ignore
App::new(outside)
    .on_phase(|phase| match phase {
        Phase::Hidden => save(),
        Phase::Shown => connect_again(),
        Phase::Ending => {}
    })
    .goes_on(|| is_recording())
```

- `Phase::Hidden` is the last that Android says for sure: from then on it may end the app without a word. It waits up to two seconds for what is done there.
- When the person swipes the app away, or Android takes its activity back, `goes_on` is asked. With `true` the page and everything else stay, and are seen again when the person returns. Android ends the process soon anyway, unless the app has a foreground service, which is for the app itself to write in Java.
- The manifest has to have `<meta-data android:name="android.app.func_name" android:value="Earkeep_onCreate" />` in the activity, as that of `scripts/android` does. Without it the app ends with its activity, and while it is hidden, what is done in the background waits for the next timer.
- The activity is then not always the same one. Code that asks it for something does so with `earkeep_framework::shell::android::call`, each time.
- Pages in a `<webview>` start again where the app has them start.

## What is different there

- `HOME` and the current folder are the app's own folder. Comments left in a gallery stay on the phone.
- A window `without_titlebar()`, or with a `titlebar_height`, has the whole screen, also under the system's bars and the cutout. `env(safe-area-inset-top)`, `-right`, `-bottom` and `-left` say what they cover. In another window the page is laid out in what they leave free, and only its background goes on under them.
- The keyboard knows the text of the input, so it corrects words that are already written, and starts a sentence with a capital and nothing else. `inputmode`, `autocapitalize` and `autocorrect` choose the keyboard and what it does by itself.
- Text is as large as the person has chosen in the system's settings, also while the app runs. That goes for every font size and line height. Give what holds a text a `min-height` and not a `height`.
- The keyboard makes the page lower, and the page follows it while it slides. With `under_keyboard()` it lies over the page instead, and `env(keyboard-inset-height)` is the room to leave at the end of what scrolls. `shell::keyboard_height()` is for code, such as what hides a bar with tabs while someone types.
- A finger scrolls, and goes on after a swipe. A long press is the right button. Two fingers zoom as the wheel with Ctrl does. What hears both `on:pointerdown` and `on:pointermove`, such as a slider, follows the finger instead. The focus moves when the finger lifts, so the keyboard does not come or go under it.
- A finger that rests on a text selects the word there, and more words when it moves on. The ends of the selection can then be dragged, with a lens above the finger, and the system's menu has Cut, Copy, Paste and Select All. A drop at the caret moves it. Inputs do this by themselves. A text whose selection the app keeps has it too if it has `cursor: text`, hears `on:pointerdown` and `on:pointermove`, and shows its selection with `selected` and `caret`: it hears a pointer that is pressed at one end, with `clicks` at 0, and moved to the other. The menu sends it the keys for copying, cutting, pasting and selecting all. There a finger that moves at once scrolls. An `on:contextmenu` of the page takes the place of all this.
- Back closes the keyboard, then what lies over the page. Then the page gets the key `BrowserBack`, and what does not take it leaves the app.
- A `<webview>` only opens `https:` addresses: Android refuses `http:`, unless the manifest allows it. Every app may use the internet, as `scripts/android/AndroidManifest.xml` asks for it.
- A tray, hotkeys, the main menu and the Dock are not there; an app that has them still compiles.

## Not there yet

- Screen readers do not see the page.
- Icons of one's own, a signature for the Play Store, and an app bundle: the APK is signed with a key for debugging.
- The gallery does not build itself again when its source changes, and styles do not follow.
