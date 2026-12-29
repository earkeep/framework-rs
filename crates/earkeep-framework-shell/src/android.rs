//! Android: how an app starts there, and what `EarkeepActivity.java` does for it.
//!
//! Touches, keys and the window come through winit. The keyboard on the screen, what the system's bars cover, the
//! clipboard and the colour of the bars' icons are only to be had in Java.

use std::{
    sync::{
        Mutex, OnceLock, PoisonError,
        atomic::{AtomicI32, Ordering},
    },
    time::{Duration, Instant},
};

use jni::{
    Env, EnvUnowned, JValue, JavaVM,
    errors::LogErrorAndDefault,
    jni_sig, jni_str,
    objects::{JClass, JObject, JString},
    sys::jint,
};
use winit::platform::android::activity::{MainEvent, PollEvent};

pub use winit::platform::android::activity::AndroidApp;

/// What Java says, on a thread of its own. What is from the keyboard has the [turn](typing_turn) it was written in.
#[derive(Clone, Debug, PartialEq)]
pub enum Said {
    /// Text from the keyboard.
    Commit(i32, String),
    /// Text that the keyboard may still change.
    Compose(i32, String),
    /// So many characters before and after the caret go away.
    Erase(i32, usize, usize),
    /// The bars or the keyboard cover another part of the window.
    Cover,
    /// The system ends the app.
    End,
}

type Listener = Box<dyn Fn(Said) + Send>;

static APP: OnceLock<AndroidApp> = OnceLock::new();
static LISTENER: Mutex<Option<Listener>> = Mutex::new(None);
/// In physical pixels: top, right, bottom and left by the bars, and the keyboard.
static COVERED: Mutex<[i32; 5]> = Mutex::new([0; 5]);
static TURN: AtomicI32 = AtomicI32::new(0);
static HAS_ENDED: OnceLock<()> = OnceLock::new();

/// Runs `main` as the app. For [`android_main!`](../../earkeep_framework/macro.android_main.html).
pub fn start(app: AndroidApp, main: fn()) {
    if let Some(files) = app.internal_data_path() {
        let cache = files.parent().map_or_else(|| files.clone(), |own| own.join("cache"));
        // SAFETY: the app has not started, and what is around it does not read these.
        unsafe {
            // So that what is kept in the home folder elsewhere is kept in the app's own folder here.
            std::env::set_var("HOME", &files);
            std::env::set_var("XDG_CACHE_HOME", &cache);
            std::env::set_var("TMPDIR", &cache);
        }
        if let Err(error) = std::env::set_current_dir(&files) {
            eprintln!("{} cannot be used: {error}", files.display());
        }
    }
    APP.get_or_init(|| app.clone());
    main();
    if HAS_ENDED.get().is_none() {
        call(|env, activity| env.call_method(activity, jni_str!("finish"), jni_sig!("()V"), &[]).map(drop));
        let (since, mut is_over) = (Instant::now(), false);
        while !is_over && since.elapsed() < Duration::from_secs(2) {
            app.poll_events(Some(Duration::from_millis(100)), |event| {
                is_over |= matches!(event, PollEvent::Main(MainEvent::Destroy));
            });
        }
    }
    // Android keeps the process for the next start, and an event loop can only be made once in each. The ordinary exit
    // takes down what the system's own threads still use, and crashes.
    // SAFETY: it only ends the process, and the app has saved what it saves.
    unsafe { _exit(0) }
}
unsafe extern "C" {
    fn _exit(code: std::ffi::c_int) -> !;
}

pub fn app() -> AndroidApp {
    APP.get().expect("the app was started with `android_main!`").clone()
}

pub fn listen(listener: impl Fn(Said) + Send + 'static) {
    *LISTENER.lock().unwrap_or_else(PoisonError::into_inner) = Some(Box::new(listener));
}
fn say(said: Said) {
    if let Some(listener) = &*LISTENER.lock().unwrap_or_else(PoisonError::into_inner) {
        listener(said);
    }
}

/// What the bars cover at the top, right, bottom and left, and the keyboard from the bottom, in physical pixels.
pub fn covered() -> [i32; 5] {
    *COVERED.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn is_dark() -> bool {
    use winit::platform::android::activity::ndk::configuration::UiModeNight;
    app().config().ui_mode_night() == UiModeNight::Yes
}

/// Shows the keyboard, or hides it. Another turn starts.
pub fn type_text(is_on: bool, is_secret: bool, is_multiline: bool) {
    let turn = TURN.fetch_add(1, Ordering::Relaxed) + 1;
    let [is_on, is_secret, is_multiline] = [is_on, is_secret, is_multiline].map(JValue::Bool);
    let arguments = [JValue::Int(turn), is_on, is_secret, is_multiline];
    call(|env, activity| env.call_method(activity, jni_str!("type"), jni_sig!("(IZZZ)V"), &arguments).map(drop));
}
/// Counts the inputs that the keyboard has written in. What it says late, in an older turn, was for another one.
pub fn typing_turn() -> i32 {
    TURN.load(Ordering::Relaxed)
}
/// Dark icons in the system's bars, for a light page.
pub fn set_light(is_light: bool) {
    let arguments = [JValue::Bool(is_light)];
    call(|env, activity| env.call_method(activity, jni_str!("light"), jni_sig!("(Z)V"), &arguments).map(drop));
}
/// Whether the person has turned animations off.
pub fn is_still() -> bool {
    call(|env, activity| env.call_method(activity, jni_str!("isStill"), jni_sig!("()Z"), &[])?.z()).unwrap_or(false)
}
pub fn copy(text: &str) {
    call(|env, activity| {
        let text = env.new_string(text)?;
        let arguments = [JValue::Object(&text)];
        env.call_method(activity, jni_str!("copy"), jni_sig!("(Ljava/lang/String;)V"), &arguments).map(drop)
    });
}
/// Shows a page of the web in the browser.
pub fn open(url: &str) {
    call(|env, activity| {
        let url = env.new_string(url)?;
        let arguments = [JValue::Object(&url)];
        env.call_method(activity, jni_str!("open"), jni_sig!("(Ljava/lang/String;)V"), &arguments).map(drop)
    });
}
pub fn paste() -> Option<String> {
    call(|env, activity| {
        let text = env.call_method(activity, jni_str!("paste"), jni_sig!("()Ljava/lang/String;"), &[])?.l()?;
        if text.is_null() {
            return Ok(None);
        }
        env.cast_local::<JString>(text)?.try_to_string(env).map(Some)
    })
    .flatten()
}

/// Asks the activity for something. What goes wrong there is written to the log, and the app goes on.
pub(crate) fn call<R>(ask: impl FnOnce(&mut Env, &JObject) -> jni::errors::Result<R>) -> Option<R> {
    let app = app();
    // SAFETY: android-activity gives the machine that this process runs in.
    let machine = unsafe { JavaVM::from_raw(app.vm_as_ptr().cast()) };
    let raw = app.activity_as_ptr().cast();
    let done = machine.attach_current_thread(|env| {
        env.with_local_frame(8, |env| {
            // SAFETY: a global reference to the activity, which `app` keeps. It is only borrowed, and not deleted.
            let activity = unsafe { env.as_cast_raw::<JObject>(&raw)? };
            ask(env, &activity)
        })
    });
    done.inspect_err(|error| eprintln!("Android refused: {error}")).ok()
}

fn hear(mut env: EnvUnowned, turn: jint, text: JString, said: fn(i32, String) -> Said) {
    env.with_env(|env| -> jni::errors::Result<()> {
        say(said(turn, text.try_to_string(env)?));
        Ok(())
    })
    .resolve::<LogErrorAndDefault>();
}

#[unsafe(no_mangle)]
extern "system" fn Java_com_earkeep_framework_EarkeepActivity_commit(
    env: EnvUnowned,
    _: JClass,
    turn: jint,
    text: JString,
) {
    hear(env, turn, text, Said::Commit);
}
#[unsafe(no_mangle)]
extern "system" fn Java_com_earkeep_framework_EarkeepActivity_compose(
    env: EnvUnowned,
    _: JClass,
    turn: jint,
    text: JString,
) {
    hear(env, turn, text, Said::Compose);
}
#[unsafe(no_mangle)]
extern "system" fn Java_com_earkeep_framework_EarkeepActivity_erase(
    _: EnvUnowned,
    _: JClass,
    turn: jint,
    before: jint,
    after: jint,
) {
    // More than a field holds is all of it.
    let count = |n: jint| n.clamp(0, 10_000) as usize;
    say(Said::Erase(turn, count(before), count(after)));
}
#[unsafe(no_mangle)]
extern "system" fn Java_com_earkeep_framework_EarkeepActivity_cover(
    _: EnvUnowned,
    _: JClass,
    top: jint,
    right: jint,
    bottom: jint,
    left: jint,
    keyboard: jint,
) {
    *COVERED.lock().unwrap_or_else(PoisonError::into_inner) = [top, right, bottom, left, keyboard];
    say(Said::Cover);
}
#[unsafe(no_mangle)]
extern "system" fn Java_com_earkeep_framework_EarkeepActivity_end(_: EnvUnowned, _: JClass) {
    HAS_ENDED.get_or_init(|| ());
    say(Said::End);
}
