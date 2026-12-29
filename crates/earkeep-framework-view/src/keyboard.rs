//! The keyboard on the screen of a phone.

use std::cell::OnceCell;

use earkeep_framework_reactive::Value;

thread_local! {
    static KEYBOARD: OnceCell<Value<f32>> = const { OnceCell::new() };
}
fn keyboard() -> Value<f32> {
    KEYBOARD.with(|height| height.get_or_init(|| Value::new(0.0)).clone())
}

/// How much of the window the keyboard on the screen covers, from the bottom. It is 0 when it is closed, and on a computer.
///
/// It is read as a [`Value`] is: a view that asks is drawn again as the keyboard comes and goes. To hide something
/// meanwhile, ask whether it is more than 0. In a test, `Ui::set_covered` sets it.
pub fn keyboard_height() -> f32 {
    keyboard().get()
}
/// For the shell, and for tests.
#[doc(hidden)]
pub fn set_keyboard_height(height: f32) {
    keyboard().set(height);
}
