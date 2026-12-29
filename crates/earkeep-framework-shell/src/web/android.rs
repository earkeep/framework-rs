//! The `WebView` of Android. `EarkeepPages.java` has the views, which only the thread of the system may touch, so
//! everything here is a message to it.

use earkeep_framework_scene::{Image, Point};
use earkeep_framework_tree::{Content, Heard, Modifiers, Order, Tree, WebPage};
use jni::{
    Env, EnvUnowned, JValue,
    errors::LogErrorAndDefault,
    jni_sig, jni_str,
    objects::{JClass, JObject, JString},
    sys::{jboolean, jlong},
};
use winit::{
    event::TouchPhase,
    keyboard::{KeyCode, PhysicalKey},
    window::Window,
};

use super::{Input, Place, Said, say};
use crate::android::call;

pub struct Web {
    id: i64,
}

/// Asks the views for something.
fn ask(ask: impl FnOnce(&mut Env, &JObject) -> jni::errors::Result<()>) {
    call(|env, activity| {
        let pages =
            env.get_field(activity, jni_str!("pages"), jni_sig!("Lcom/earkeep/framework/EarkeepPages;"))?.l()?;
        ask(env, &pages)
    });
}

impl Web {
    pub fn new(page: &WebPage, _: &Window) -> Option<Self> {
        let id = page.id() as i64;
        let arguments = [JValue::Long(id), JValue::Bool(page.is_choosy()), JValue::Bool(page.takes_messages())];
        ask(|env, pages| env.call_method(pages, jni_str!("make"), jni_sig!("(JZZ)V"), &arguments).map(drop));
        Some(Self { id })
    }
    pub fn follow(&self, _: &Tree, _: Point) {}

    pub fn put(&self, _: &Window, Place { rect, scale, .. }: Place) {
        // Both edges are rounded, so that there is no gap at the end.
        let pixel = |v: f32| (v * scale).round() as i32;
        let (x, y) = (pixel(rect.x), pixel(rect.y));
        let place = [x, y, pixel(rect.right()) - x, pixel(rect.bottom()) - y].map(JValue::Int);
        let arguments = [JValue::Long(self.id), place[0], place[1], place[2], place[3]];
        ask(|env, pages| env.call_method(pages, jni_str!("put"), jni_sig!("(JIIII)V"), &arguments).map(drop));
    }
    pub fn hide(&self) {
        let arguments = [JValue::Long(self.id)];
        ask(|env, pages| env.call_method(pages, jni_str!("hide"), jni_sig!("(J)V"), &arguments).map(drop));
    }

    /// Calls a method with a text.
    fn tell(&self, method: &'static jni::strings::JNIStr, text: &str) {
        ask(|env, pages| {
            let text = env.new_string(text)?;
            let arguments = [JValue::Long(self.id), JValue::Object(&text)];
            env.call_method(pages, method, jni_sig!("(JLjava/lang/String;)V"), &arguments).map(drop)
        });
    }
    pub fn obey(&self, order: Order) {
        match order {
            Order::Load(Content::Url(url)) => self.tell(jni_str!("go"), &url),
            Order::Load(Content::Html(html)) => self.tell(jni_str!("write"), &html),
            Order::Run(script) => self.tell(jni_str!("run"), &script),
            Order::Back => self.tell(jni_str!("turn"), "back"),
            Order::Forward => self.tell(jni_str!("turn"), "forward"),
            Order::Reload => self.tell(jni_str!("turn"), "reload"),
            Order::Stop => self.tell(jni_str!("turn"), "stop"),
        }
    }
    /// The page did not go there when it was asked, and does now.
    pub fn answer(&self, url: &str, _: u64, may: bool) {
        if may {
            self.tell(jni_str!("go"), url);
        }
    }

    pub fn input(&self, input: Input, place: Place) {
        match input {
            Input::Touch { id, phase, at } => {
                let phase = match phase {
                    TouchPhase::Started => 0,
                    TouchPhase::Moved => 1,
                    TouchPhase::Ended => 2,
                    TouchPhase::Cancelled => 3,
                };
                let arguments = [
                    JValue::Long(self.id),
                    JValue::Int(id as i32),
                    JValue::Int(phase),
                    JValue::Float(at.x * place.scale),
                    JValue::Float(at.y * place.scale),
                ];
                ask(|env, pages| env.call_method(pages, jni_str!("touch"), jni_sig!("(JIIFF)V"), &arguments).map(drop));
            }
            Input::Key { press, key: PhysicalKey::Code(code), is_down } => {
                let Some(code) = key_code(code) else { return };
                let arguments = [
                    JValue::Long(self.id),
                    JValue::Int(code),
                    JValue::Bool(is_down),
                    JValue::Int(held(press.modifiers)),
                ];
                ask(|env, pages| env.call_method(pages, jni_str!("key"), jni_sig!("(JIZI)V"), &arguments).map(drop));
            }
            // winit has no mouse there.
            _ => {}
        }
    }
    pub fn window_changed(&self, _: &Window, _: bool) {}
    pub fn picture(&self) -> Option<Image> {
        None
    }
}

impl Drop for Web {
    fn drop(&mut self) {
        let arguments = [JValue::Long(self.id)];
        ask(|env, pages| env.call_method(pages, jni_str!("close"), jni_sig!("(J)V"), &arguments).map(drop));
    }
}

pub fn focus(_: &Window, before: Option<&Web>, now: Option<&Web>) {
    for (web, is_on) in before.map(|web| (web, false)).into_iter().chain(now.map(|web| (web, true))) {
        let arguments = [JValue::Long(web.id), JValue::Bool(is_on)];
        ask(|env, pages| env.call_method(pages, jni_str!("focus"), jni_sig!("(JZ)V"), &arguments).map(drop));
    }
}
pub fn shown(_: &Window) {}
pub fn end() {}

/// `META_SHIFT_ON` and the like, with the ones of the left side.
fn held(by: Modifiers) -> i32 {
    [(by.shift, 0x41), (by.alt, 0x12), (by.ctrl, 0x3000), (by.meta, 0x30000)]
        .into_iter()
        .filter(|(is_held, _)| *is_held)
        .fold(0, |all, (_, bits)| all | bits)
}

/// The `KEYCODE_…` of a key.
fn key_code(code: KeyCode) -> Option<i32> {
    let name = format!("{code:?}");
    if let Some(letter) = name.strip_prefix("Key").and_then(|n| n.bytes().next()) {
        return Some(29 + i32::from(letter - b'A'));
    }
    if let Some(digit) = name.strip_prefix("Digit").and_then(|n| n.parse::<i32>().ok()) {
        return Some(7 + digit);
    }
    Some(match code {
        KeyCode::ArrowUp => 19,
        KeyCode::ArrowDown => 20,
        KeyCode::ArrowLeft => 21,
        KeyCode::ArrowRight => 22,
        KeyCode::Comma => 55,
        KeyCode::Period => 56,
        KeyCode::AltLeft | KeyCode::AltRight => 57,
        KeyCode::ShiftLeft | KeyCode::ShiftRight => 59,
        KeyCode::Tab => 61,
        KeyCode::Space => 62,
        KeyCode::Enter | KeyCode::NumpadEnter => 66,
        KeyCode::Backspace => 67,
        KeyCode::Backquote => 68,
        KeyCode::Minus => 69,
        KeyCode::Equal => 70,
        KeyCode::BracketLeft => 71,
        KeyCode::BracketRight => 72,
        KeyCode::Backslash => 73,
        KeyCode::Semicolon => 74,
        KeyCode::Quote => 75,
        KeyCode::Slash => 76,
        KeyCode::PageUp => 92,
        KeyCode::PageDown => 93,
        KeyCode::Escape => 111,
        KeyCode::Delete => 112,
        KeyCode::ControlLeft | KeyCode::ControlRight => 113,
        KeyCode::Home => 122,
        KeyCode::End => 123,
        _ => return None,
    })
}

fn hear(mut env: EnvUnowned, text: JString, said: impl FnOnce(String) -> Said) {
    env.with_env(|env| -> jni::errors::Result<()> {
        say(said(text.try_to_string(env)?));
        Ok(())
    })
    .resolve::<LogErrorAndDefault>();
}

#[unsafe(no_mangle)]
extern "system" fn Java_com_earkeep_framework_EarkeepPages_is(
    mut env: EnvUnowned,
    _: JClass,
    page: jlong,
    address: JString,
    title: JString,
    is_loading: jboolean,
    can_go_back: jboolean,
    can_go_forward: jboolean,
) {
    env.with_env(|env| -> jni::errors::Result<()> {
        let (address, title) = (address.try_to_string(env)?, title.try_to_string(env)?);
        say(Said::Heard(page as u64, Heard::Is { address, title, is_loading, can_go_back, can_go_forward }));
        Ok(())
    })
    .resolve::<LogErrorAndDefault>();
}
#[unsafe(no_mangle)]
extern "system" fn Java_com_earkeep_framework_EarkeepPages_failed(
    env: EnvUnowned,
    _: JClass,
    page: jlong,
    why: JString,
) {
    hear(env, why, |why| Said::Heard(page as u64, Heard::Failed(why)));
}
#[unsafe(no_mangle)]
extern "system" fn Java_com_earkeep_framework_EarkeepPages_sent(
    env: EnvUnowned,
    _: JClass,
    page: jlong,
    text: JString,
) {
    hear(env, text, |text| Said::Heard(page as u64, Heard::Message(text)));
}
#[unsafe(no_mangle)]
extern "system" fn Java_com_earkeep_framework_EarkeepPages_may(env: EnvUnowned, _: JClass, page: jlong, url: JString) {
    hear(env, url, |url| Said::May(page as u64, url, 0));
}
#[unsafe(no_mangle)]
extern "system" fn Java_com_earkeep_framework_EarkeepPages_elsewhere(env: EnvUnowned, _: JClass, url: JString) {
    hear(env, url, Said::Open);
}
