//! What becomes of an app while it runs, and the keyboard on the screen.

use std::cell::OnceCell;

use earkeep_framework_reactive::Value;

/// See [`App::on_phase`](crate::App::on_phase).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    /// The person has gone to another app, or has locked the phone. The system may end the app from now on, and does not
    /// say so again: what is not saved yet has to be saved here.
    Hidden,
    /// It is seen again.
    Shown,
    /// The app ends, and its views and services are still there.
    Ending,
}

thread_local! {
    static KEYBOARD: OnceCell<Value<f32>> = const { OnceCell::new() };
}
fn keyboard() -> Value<f32> {
    KEYBOARD.with(|height| height.get_or_init(|| Value::new(0.0)).clone())
}

/// How much of the window the keyboard on the screen covers, from the bottom. It is 0 when it is closed, and on a computer.
///
/// It is read as a [`Value`] is: a view that asks is drawn again as the keyboard comes and goes. To hide something
/// meanwhile, ask whether it is more than 0.
pub fn keyboard_height() -> f32 {
    keyboard().get()
}
#[cfg_attr(not(any(target_os = "android", target_os = "ios")), allow(dead_code))]
pub(crate) fn set_keyboard_height(height: f32) {
    keyboard().set(height);
}
