//! Android: how an app starts there, and what `EarkeepActivity.java` does for it.
//!
//! Touches, keys and the window come through winit. The keyboard on the screen, what the system's bars cover, the
//! clipboard and the colour of the bars' icons are only to be had in Java.

use std::{
    sync::{
        Arc, Condvar, Mutex, OnceLock, PoisonError,
        atomic::{AtomicBool, AtomicI32, Ordering},
    },
    time::{Duration, Instant},
};

use jni::{
    Env, EnvUnowned, JValue, JavaVM,
    errors::LogErrorAndDefault,
    jni_sig, jni_str,
    objects::{JClass, JObject, JString},
    refs::Global,
    sys::{jboolean, jfloat, jint},
};
use winit::platform::android::activity::{MainEvent, PollEvent};

use earkeep_framework_tree::{Capitals, InputMode, Typing, Written};

use crate::typed::{Stretch, Typed, utf16_at};

pub use winit::platform::android::activity::AndroidApp;

/// What the keyboard counts text in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Unit {
    Utf16,
    Char,
}

/// What Java says, on a thread of its own. What is from the keyboard has the [turn](typing_turn) it was written in.
#[derive(Clone, Debug, PartialEq)]
pub enum Said {
    /// Text from the keyboard.
    Commit(i32, String),
    /// Text that the keyboard may still change.
    Compose(i32, String),
    /// What became of the text of an input, and how much was told with it.
    Typed(i32, i32, Typed),
    /// A key of the keyboard that the page decides about.
    Key(i32, String),
    /// What was chosen in the menu for a text, as the key that does it with Ctrl.
    Menu(&'static str),
    /// The person wants text in another size.
    Scale,
    /// So much before and after the caret goes away.
    Erase(i32, usize, usize, Unit),
    /// The bars or the keyboard cover another part of the window.
    Cover,
    /// The app is not seen any more, and waits for an [`answer`].
    Hidden,
    Shown,
    /// There is an activity, the first or another.
    Begin,
    /// The activity ends, and waits for an [`answer`] if the app does not end with it.
    End,
}

type Listener = Box<dyn Fn(Said) + Send>;

static APP: OnceLock<AndroidApp> = OnceLock::new();
static LISTENER: Mutex<Option<Listener>> = Mutex::new(None);
/// In physical pixels: top, right, bottom and left by the bars, and the keyboard.
static COVERED: Mutex<[i32; 5]> = Mutex::new([0; 5]);
static SCALE: Mutex<f32> = Mutex::new(1.0);
static TURN: AtomicI32 = AtomicI32::new(0);
static IS_DARK: Mutex<Option<bool>> = Mutex::new(None);
/// The activity that Android has now. Before the first has said so, it is the one that the app was started with.
static ACTIVITY: Mutex<Option<Arc<Global<JObject<'static>>>>> = Mutex::new(None);
static HAS_BEGUN: AtomicBool = AtomicBool::new(false);
static IS_GONE: AtomicBool = AtomicBool::new(false);
static IS_OVER: AtomicBool = AtomicBool::new(false);
/// Whether the main thread waits for the app.
static WAITS: (Mutex<bool>, Condvar) = (Mutex::new(false), Condvar::new());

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
    // android-activity would end the activity that it has, which is not Android's. The panic has been written to the log.
    let _ = std::panic::catch_unwind(main);
    IS_OVER.store(true, Ordering::Relaxed);
    if !IS_GONE.load(Ordering::Relaxed) {
        call(|env, activity| env.call_method(activity, jni_str!("finish"), jni_sig!("()V"), &[]).map(drop));
        let (since, mut is_over) = (Instant::now(), false);
        while !is_over && !IS_GONE.load(Ordering::Relaxed) && since.elapsed() < Duration::from_secs(2) {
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

/// Says something, and waits until the app has done what it does about it. Android lets the app go when this returns.
fn say_and_wait(said: Said, at_most: Duration) {
    // Otherwise winit hears nothing before what Android says next.
    if !crate::activity::is_used() || IS_OVER.load(Ordering::Relaxed) {
        return say(said);
    }
    if LISTENER.lock().unwrap_or_else(PoisonError::into_inner).is_none() {
        return;
    }
    *WAITS.0.lock().unwrap_or_else(PoisonError::into_inner) = true;
    say(said);
    let waits = WAITS.0.lock().unwrap_or_else(PoisonError::into_inner);
    drop(WAITS.1.wait_timeout_while(waits, at_most, |waits| *waits));
}
/// Lets the main thread go on.
pub fn answer() {
    *WAITS.0.lock().unwrap_or_else(PoisonError::into_inner) = false;
    WAITS.1.notify_all();
}

/// What the bars cover at the top, right, bottom and left, and the keyboard from the bottom, in physical pixels.
pub fn covered() -> [i32; 5] {
    *COVERED.lock().unwrap_or_else(PoisonError::into_inner)
}

/// How many times larger than usual the person wants text.
pub fn text_scale() -> f32 {
    *SCALE.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn is_dark() -> bool {
    use winit::platform::android::activity::ndk::configuration::UiModeNight;
    if let Some(is_dark) = *IS_DARK.lock().unwrap_or_else(PoisonError::into_inner) {
        return is_dark;
    }
    app().config().ui_mode_night() == UiModeNight::Yes
}

/// `InputType` of Android, for what an input takes.
fn input_type(typing: Typing, is_masked: bool, is_multiline: bool) -> i32 {
    const TEXT: i32 = 1;
    const NUMBER: i32 = 2;
    const PHONE: i32 = 3;
    const SIGNED: i32 = 0x1000;
    const DECIMAL: i32 = 0x2000;
    const CHARACTERS: i32 = 0x1000;
    const WORDS: i32 = 0x2000;
    const SENTENCES: i32 = 0x4000;
    const CORRECTS: i32 = 0x8000;
    const MULTILINE: i32 = 0x2_0000;
    const CORRECTS_NOTHING: i32 = 0x8_0000;
    const URI: i32 = 0x10;
    const EMAIL: i32 = 0x20;
    const PASSWORD: i32 = 0x80;
    const NUMBER_PASSWORD: i32 = 0x10;
    let variation = match typing.mode {
        InputMode::Decimal | InputMode::Signed | InputMode::Numeric if is_masked => return NUMBER | NUMBER_PASSWORD,
        InputMode::Decimal => return NUMBER | DECIMAL,
        InputMode::Signed => return NUMBER | DECIMAL | SIGNED,
        InputMode::Numeric => return NUMBER,
        _ if is_masked => return TEXT | PASSWORD,
        InputMode::Tel => return PHONE,
        InputMode::Email => EMAIL,
        InputMode::Url => URI,
        InputMode::Text | InputMode::Search => 0,
    };
    let capitals = match typing.capitals() {
        Capitals::None => 0,
        Capitals::Sentences => SENTENCES,
        Capitals::Words => WORDS,
        Capitals::Characters => CHARACTERS,
    };
    let corrects = if typing.corrects() { CORRECTS } else { CORRECTS_NOTHING };
    TEXT | variation | capitals | corrects | if is_multiline { MULTILINE } else { 0 }
}

/// Where a selection is in UTF-16.
fn stretch(text: &str, (a, b): (usize, usize)) -> [i32; 2] {
    [a.min(b), a.max(b)].map(|at| i32::try_from(utf16_at(text, at)).unwrap_or(i32::MAX))
}

/// Shows the keyboard, or hides it. `written` is the input it writes in, if it is one. Another turn starts.
pub fn type_text(is_on: bool, written: Option<&Written>) {
    // `IME_ACTION_NONE`, `_SEARCH` and `_DONE`.
    const NONE: i32 = 1;
    const SEARCH: i32 = 3;
    const DONE: i32 = 6;
    let turn = TURN.fetch_add(1, Ordering::Relaxed) + 1;
    let (typing, is_masked, is_multiline) =
        written.map_or_else(Default::default, |w| (w.typing, w.is_masked, w.is_multiline));
    let action = match typing.mode {
        _ if is_multiline => NONE,
        InputMode::Search => SEARCH,
        _ => DONE,
    };
    let [start, end] = written.map_or([0; 2], |w| stretch(&w.text, w.caret));
    call(|env, activity| {
        let text = match written {
            Some(written) => env.new_string(&written.text)?.into(),
            None => JObject::null(),
        };
        let kind = input_type(typing, is_masked, is_multiline);
        let [turn, kind, action, start, end] = [turn, kind, action, start, end].map(JValue::Int);
        let arguments = [turn, JValue::Bool(is_on), kind, action, JValue::Object(&text), start, end];
        env.call_method(activity, jni_str!("type"), jni_sig!("(IZIILjava/lang/String;II)V"), &arguments).map(drop)
    });
}
/// The menu for what is selected, beside a part of the window in physical pixels: left, top, right and bottom.
pub fn show_menu(area: [i32; 4], copies: bool, writes: bool) {
    call(|env, activity| {
        let [left, top, right, bottom] = area.map(JValue::Int);
        let arguments = [left, top, right, bottom, JValue::Bool(copies), JValue::Bool(writes)];
        env.call_method(activity, jni_str!("showMenu"), jni_sig!("(IIIIZZ)V"), &arguments).map(drop)
    });
}
pub fn hide_menu() {
    call(|env, activity| env.call_method(activity, jni_str!("hideMenu"), jni_sig!("()V"), &[]).map(drop));
}
/// Tells the keyboard what the page has, which had heard `told` of what the keyboard told.
pub fn hold(told: i32, text: &str, caret: (usize, usize)) {
    let [start, end] = stretch(text, caret);
    call(|env, activity| {
        let text = env.new_string(text)?;
        let [turn, told, start, end] = [typing_turn(), told, start, end].map(JValue::Int);
        let arguments = [turn, told, JValue::Object(&text), start, end];
        env.call_method(activity, jni_str!("hold"), jni_sig!("(IILjava/lang/String;II)V"), &arguments).map(drop)
    });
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

/// Asks the activity for something, if there is one now. What goes wrong there is written to the log, and the app goes on.
///
/// An app that [goes on](crate::App::goes_on) without its activity gets another one later, so it is not to keep this one.
pub fn call<R>(ask: impl FnOnce(&mut Env, &JObject) -> jni::errors::Result<R>) -> Option<R> {
    let app = app();
    // SAFETY: android-activity gives the machine that this process runs in.
    let machine = unsafe { JavaVM::from_raw(app.vm_as_ptr().cast()) };
    let now = ACTIVITY.lock().unwrap_or_else(PoisonError::into_inner).clone();
    if now.is_none() && HAS_BEGUN.load(Ordering::Relaxed) {
        return None;
    }
    let raw = now.as_ref().map_or_else(|| app.activity_as_ptr().cast(), |now| now.as_raw());
    let done = machine.attach_current_thread(|env| {
        env.with_local_frame(8, |env| {
            // SAFETY: a global reference to the activity, which `now` or `app` keeps. It is only borrowed, and not deleted.
            let activity = unsafe { env.as_cast_raw::<JObject>(&raw)? };
            ask(env, &activity)
        })
    });
    done.inspect_err(|error| eprintln!("Android refused: {error}")).ok()
}

#[unsafe(no_mangle)]
extern "system" fn Java_com_earkeep_framework_EarkeepActivity_begin(mut env: EnvUnowned, _: JClass, activity: JObject) {
    env.with_env(|env| -> jni::errors::Result<()> {
        let now = Arc::new(env.new_global_ref(activity)?);
        *ACTIVITY.lock().unwrap_or_else(PoisonError::into_inner) = Some(now);
        HAS_BEGUN.store(true, Ordering::Relaxed);
        IS_GONE.store(false, Ordering::Relaxed);
        say(Said::Begin);
        Ok(())
    })
    .resolve::<LogErrorAndDefault>();
}
#[unsafe(no_mangle)]
extern "system" fn Java_com_earkeep_framework_EarkeepActivity_menu(_: EnvUnowned, _: JClass, item: jint) {
    if let Some(key) = usize::try_from(item).ok().and_then(|item| ["x", "c", "v", "a"].get(item)) {
        say(Said::Menu(key));
    }
}
#[unsafe(no_mangle)]
extern "system" fn Java_com_earkeep_framework_EarkeepActivity_show(_: EnvUnowned, _: JClass) {
    say(Said::Shown);
}
#[unsafe(no_mangle)]
extern "system" fn Java_com_earkeep_framework_EarkeepActivity_hide(_: EnvUnowned, _: JClass) {
    say_and_wait(Said::Hidden, Duration::from_secs(2));
}
#[unsafe(no_mangle)]
extern "system" fn Java_com_earkeep_framework_EarkeepActivity_dark(_: EnvUnowned, _: JClass, is_dark: jboolean) {
    *IS_DARK.lock().unwrap_or_else(PoisonError::into_inner) = Some(is_dark);
    // Looked at whenever something comes.
    say(Said::Scale);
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
/// Stretches are in UTF-16 there, and `from` is negative when nothing is being composed.
#[unsafe(no_mangle)]
extern "system" fn Java_com_earkeep_framework_EarkeepActivity_typed(
    mut env: EnvUnowned,
    _: JClass,
    turn: jint,
    told: jint,
    text: JString,
    start: jint,
    end: jint,
    from: jint,
    to: jint,
) {
    let stretch = |start: jint, end: jint| {
        let [start, end] = [start, end].map(|at| at.max(0) as usize);
        Stretch { start, length: end.saturating_sub(start) }
    };
    let composed = (from >= 0).then(|| stretch(from, to));
    env.with_env(|env| -> jni::errors::Result<()> {
        let text = text.try_to_string(env)?;
        say(Said::Typed(turn, told, Typed::new(&text, stretch(start, end), composed)));
        Ok(())
    })
    .resolve::<LogErrorAndDefault>();
}
#[unsafe(no_mangle)]
extern "system" fn Java_com_earkeep_framework_EarkeepActivity_key(
    env: EnvUnowned,
    _: JClass,
    turn: jint,
    key: JString,
) {
    hear(env, turn, key, Said::Key);
}
#[unsafe(no_mangle)]
extern "system" fn Java_com_earkeep_framework_EarkeepActivity_scale(_: EnvUnowned, _: JClass, text: jfloat) {
    *SCALE.lock().unwrap_or_else(PoisonError::into_inner) = text;
    say(Said::Scale);
}
#[unsafe(no_mangle)]
extern "system" fn Java_com_earkeep_framework_EarkeepActivity_erase(
    _: EnvUnowned,
    _: JClass,
    turn: jint,
    before: jint,
    after: jint,
    in_utf16: jboolean,
) {
    // More than a field holds is all of it.
    let count = |n: jint| n.clamp(0, 10_000) as usize;
    let unit = if in_utf16 { Unit::Utf16 } else { Unit::Char };
    say(Said::Erase(turn, count(before), count(after), unit));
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
    IS_GONE.store(true, Ordering::Relaxed);
    let last = ACTIVITY.lock().unwrap_or_else(PoisonError::into_inner).take();
    // An app that ends does so before this returns, and saves what it saves.
    say_and_wait(Said::End, Duration::from_secs(10));
    drop(last);
}
