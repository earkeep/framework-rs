//! What a phone lays over the page of an app that has the whole screen, drawn.
use earkeep_framework::{
    prelude::*,
    stories::{WholeWindow, phone},
    tree::Covered,
};

use crate::{keyboard::keyboard, theme::token, vm::Platform};

/// The bars, and the keyboard when it is open.
fn all(platform: Platform) -> Covered {
    match platform {
        Platform::Ios => phone::IOS,
        Platform::Android => phone::ANDROID,
        Platform::MacOs | Platform::Windows => Covered::default(),
    }
}
/// How much lower the page is for the keyboard, and what the phone lays over it.
pub fn covered(platform: Platform, window: WholeWindow) -> (f32, Covered) {
    window.on(all(platform))
}

/// The bars themselves and the keyboard, which do nothing. They are a page of their own that lies over that of the
/// story, which has [`covered`]: its text does not grow with that of the app, and nothing finds it in the app.
pub fn screen(platform: Platform, window: WholeWindow, is_dark: bool) -> Template {
    let is_ios = platform == Platform::Ios;
    let Covered { top, bottom, .. } = all(platform);
    let (lower, _) = covered(platform, window);
    template! {
        <box style={[BELOW, css! { height: {lower}px; }]} />
        <box style={[TOP, css! { height: {top}px; }, if is_ios { IOS_TOP } else { ANDROID_TOP }]}>
            <text style={if is_ios { IOS_TIME } else { ANDROID_TIME }}>"9:41"</text>
            <box style={if is_ios { ISLAND } else { CAMERA }} />
            <box style={SIGNS}>
                <icon src={signal()} style={SIGN} />
                <icon src={wifi()} style={SIGN} />
                <icon src={battery()} style={BATTERY} />
            </box>
        </box>
        {window.has_keyboard.then(|| keyboard(platform, is_dark))}
        <box style={[BOTTOM, css! { height: {bottom}px; }]}>
            <box style={if is_ios { IOS_HOME } else { ANDROID_HOME }} />
        </box>
    }
}

fn signal() -> Svg {
    svg!(
        "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 16 16' fill='currentColor'><rect x='0' y='10' width='3' height='4' rx='1'/><rect x='4.3' y='7.5' width='3' height='6.5' rx='1'/><rect x='8.6' y='5' width='3' height='9' rx='1'/><rect x='12.9' y='2' width='3' height='12' rx='1'/></svg>"
    )
}
fn wifi() -> Svg {
    svg!(
        "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 16 16' fill='none' stroke='currentColor' stroke-width='2' stroke-linecap='round'><path d='M1.5 6.2a9.2 9.2 0 0 1 13 0'/><path d='M4.3 9.2a5.2 5.2 0 0 1 7.4 0'/><path d='M8 12.4v.1'/></svg>"
    )
}
fn battery() -> Svg {
    svg!(
        "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 26 14' fill='currentColor'><rect x='.5' y='1' width='22' height='12' rx='3.5' fill='none' stroke='currentColor'/><rect x='2.2' y='2.7' width='18.6' height='8.6' rx='2'/><path d='M24 5v4a2.2 2.2 0 0 0 0-4z'/></svg>"
    )
}

/// What is seen behind the keyboard where the page ends above it, as its corners are round.
const BELOW: Style = css! { position: absolute; inset: auto 0 0 0; background: $behind; };
// The ink is that of the story.
const TOP: Style = css! {
    position: absolute; inset: 0 0 auto 0; display: flex; align-items: center;
    justify-content: space-between;
};
const IOS_TOP: Style = css! { padding: 0 32px; };
const ANDROID_TOP: Style = css! { padding: 0 24px; };
const IOS_TIME: Style = css! { width: 54px; font-size: 17px; font-weight: 600; text-align: center; color: $ink; };
const ANDROID_TIME: Style = css! { font-size: 14px; font-weight: 500; color: $ink; };
const ISLAND: Style = css! {
    position: absolute; top: 11px; left: 50%; width: 126px; height: 37px; margin-left: -63px; border-radius: 19px;
    background: #000000;
};
const CAMERA: Style = css! {
    position: absolute; top: 12px; left: 50%; width: 24px; height: 24px; margin-left: -12px; border-radius: 12px;
    background: #000000;
};
const SIGNS: Style = css! { display: flex; align-items: center; gap: 5px; };
const SIGN: Style = css! { width: 16px; height: 16px; color: $ink; };
const BATTERY: Style = css! { width: 26px; height: 14px; color: $ink; };
const BOTTOM: Style = css! {
    position: absolute; inset: auto 0 0 0; display: flex; justify-content: center; align-items: flex-end;
};
const IOS_HOME: Style = css! { width: 140px; height: 5px; margin-bottom: 8px; border-radius: 3px; background: $ink; };
const ANDROID_HOME: Style =
    css! { width: 108px; height: 4px; margin-bottom: 10px; border-radius: 2px; background: $ink; };
