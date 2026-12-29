//! An activity that stays while those of Android come and go.
//!
//! android-activity and winit belong to one activity, and end with it. So they get one that is never destroyed, and the
//! one that Android has now is behind it. With that, an app goes on when it is swiped away or when Android takes its
//! activity back, and has a window again when the person returns.
//!
//! It also does not tell them of a pause: winit then hears of nothing that is done in the background.

use std::{
    ffi::{CStr, CString, c_char, c_int, c_void},
    ptr::null_mut,
    sync::{
        Mutex, PoisonError,
        atomic::{AtomicBool, Ordering},
    },
};

use winit::platform::android::activity::ndk_sys::{
    AInputQueue, ANativeActivity, ANativeActivityCallbacks, ANativeWindow, ARect,
};

unsafe extern "C" {
    /// android-activity's.
    fn ANativeActivity_onCreate(activity: *mut ANativeActivity, state: *mut c_void, size: usize);
}

struct Held {
    /// The one that stays.
    own: *mut ANativeActivity,
    /// The one of Android, or null while there is none.
    now: *mut ANativeActivity,
    window: *mut ANativeWindow,
    queue: *mut AInputQueue,
}
// SAFETY: Android calls everything here on one thread, the main one. The lock is only there for the compiler.
unsafe impl Send for Held {}

static HELD: Mutex<Option<Held>> = Mutex::new(None);
static IS_USED: AtomicBool = AtomicBool::new(false);

/// Whether the manifest names [`Earkeep_onCreate`]. Otherwise the app ends with its activity.
pub fn is_used() -> bool {
    IS_USED.load(Ordering::Relaxed)
}

/// `f` gets the activity that stays, if `activity` is the one behind it. The lock is not held meanwhile: what is called
/// waits for the thread of the app.
fn with(activity: *mut ANativeActivity, note: impl FnOnce(&mut Held)) -> Option<(*mut ANativeActivity, Callbacks)> {
    let mut held = HELD.lock().unwrap_or_else(PoisonError::into_inner);
    let held = held.as_mut().filter(|held| held.now == activity)?;
    note(held);
    // SAFETY: it was made below and is never freed, and so are its callbacks.
    Some((held.own, unsafe { *(*held.own).callbacks }))
}
type Callbacks = ANativeActivityCallbacks;

macro_rules! passed_on {
    ($($name:ident($($arg:ident: $kind:ty),*) $(notes $note:expr)?;)+) => {$(
        #[allow(non_snake_case)]
        unsafe extern "C" fn $name(activity: *mut ANativeActivity $(, $arg: $kind)*) {
            #[allow(unused_mut, unused_assignments)]
            let mut note: fn(&mut Held $(, $kind)*) = |_ $(, passed_on!(@any $arg))*| {};
            $(note = $note;)?
            if let Some((own, callbacks)) = with(activity, |held| note(held $(, $arg)*))
                && let Some(call) = callbacks.$name
            {
                // SAFETY: the arguments are Android's, and android-activity knows `own` as its activity.
                unsafe { call(own $(, $arg)*) }
            }
        }
    )+};
    (@any $arg:ident) => { _ };
}
passed_on! {
    onStart();
    onResume();
    onStop();
    onWindowFocusChanged(has_focus: c_int);
    onNativeWindowCreated(window: *mut ANativeWindow) notes |held, window| held.window = window;
    onNativeWindowResized(window: *mut ANativeWindow);
    onNativeWindowRedrawNeeded(window: *mut ANativeWindow);
    onNativeWindowDestroyed(window: *mut ANativeWindow) notes |held, _| held.window = null_mut();
    onInputQueueCreated(queue: *mut AInputQueue) notes |held, queue| held.queue = queue;
    onInputQueueDestroyed(queue: *mut AInputQueue) notes |held, _| held.queue = null_mut();
    onContentRectChanged(rect: *const ARect);
    onConfigurationChanged();
    onLowMemory();
}

unsafe extern "C" fn on_destroy(activity: *mut ANativeActivity) {
    leave(activity);
    if let Some(held) = HELD.lock().unwrap_or_else(PoisonError::into_inner).as_mut()
        && held.now == activity
    {
        held.now = null_mut();
    }
}

/// Takes away what an activity had, if it still has it.
fn leave(activity: *mut ANativeActivity) {
    let (mut window, mut queue) = (null_mut(), null_mut());
    let had = with(activity, |held| (window, queue) = (held.window, held.queue));
    if had.is_none() {
        return;
    }
    // SAFETY: the activity still has them, and these know what to do with one that is not the activity behind the other.
    unsafe {
        if !queue.is_null() {
            onInputQueueDestroyed(activity, queue);
        }
        if !window.is_null() {
            onNativeWindowDestroyed(activity, window);
        }
    }
}

/// What the manifest names as `android.app.func_name`. NativeActivity calls it on the main thread for each activity.
///
/// # Safety
///
/// It is for Android to call.
#[unsafe(no_mangle)]
#[allow(non_snake_case)]
pub unsafe extern "C" fn Earkeep_onCreate(activity: *mut ANativeActivity, state: *mut c_void, size: usize) {
    IS_USED.store(true, Ordering::Relaxed);
    // SAFETY: Android gives an activity that is valid until its `onDestroy` has returned, with callbacks to be set.
    unsafe {
        *(*activity).callbacks = ANativeActivityCallbacks {
            onStart: Some(onStart),
            onResume: Some(onResume),
            onSaveInstanceState: None,
            onPause: None,
            onStop: Some(onStop),
            onDestroy: Some(on_destroy),
            onWindowFocusChanged: Some(onWindowFocusChanged),
            onNativeWindowCreated: Some(onNativeWindowCreated),
            onNativeWindowResized: Some(onNativeWindowResized),
            onNativeWindowRedrawNeeded: Some(onNativeWindowRedrawNeeded),
            onNativeWindowDestroyed: Some(onNativeWindowDestroyed),
            onInputQueueCreated: Some(onInputQueueCreated),
            onInputQueueDestroyed: Some(onInputQueueDestroyed),
            onContentRectChanged: Some(onContentRectChanged),
            onConfigurationChanged: Some(onConfigurationChanged),
            onLowMemory: Some(onLowMemory),
        };
    }
    let before = HELD.lock().unwrap_or_else(PoisonError::into_inner).as_ref().map(|held| (held.own, held.now));
    if let Some((own, before)) = before {
        // Android may make the next one before it destroys the last.
        leave(before);
        // SAFETY: as above. `own` is never freed.
        unsafe { (*own).assetManager = (*activity).assetManager };
        if let Some(held) = HELD.lock().unwrap_or_else(PoisonError::into_inner).as_mut() {
            held.now = activity;
        }
        return;
    }
    // SAFETY: as above. What the copy points to is copied as well, or as old as the process.
    unsafe {
        let mut own = std::ptr::read(activity);
        own.instance = null_mut();
        for path in [&mut own.internalDataPath, &mut own.externalDataPath, &mut own.obbPath] {
            *path = kept(*path);
        }
        own.callbacks = Box::into_raw(Box::new(std::mem::zeroed()));
        let own = Box::into_raw(Box::new(own));
        *HELD.lock().unwrap_or_else(PoisonError::into_inner) =
            Some(Held { own, now: activity, window: null_mut(), queue: null_mut() });
        ANativeActivity_onCreate(own, state, size);
    }
}

/// # Safety
///
/// It is null or a string.
unsafe fn kept(path: *const c_char) -> *const c_char {
    if path.is_null() {
        return path;
    }
    // SAFETY: the caller says so.
    CString::from(unsafe { CStr::from_ptr(path) }).into_raw()
}
