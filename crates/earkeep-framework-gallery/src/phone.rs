//! What a phone lays over the page of an app that has the whole screen, drawn.
use earkeep_framework::{prelude::*, tree::Covered};

use crate::vm::Platform;

/// The screen that stories of a whole window have, whichever phone it is, so that nothing moves when one changes it.
pub const SCREEN: (f32, f32) = (393.0, 852.0);

const IOS: Covered = Covered { top: 59.0, right: 0.0, bottom: 34.0, left: 0.0, keyboard: 0.0 };
const ANDROID: Covered = Covered { top: 48.0, right: 0.0, bottom: 24.0, left: 0.0, keyboard: 0.0 };

/// What the bars take of the page.
pub fn covered(platform: Platform) -> Covered {
    match platform {
        Platform::Ios => IOS,
        Platform::Android => ANDROID,
        Platform::MacOs | Platform::Windows => Covered::default(),
    }
}

/// The bars themselves, which do nothing. They go beside the page, with [`covered`] in its tree.
pub fn bars(platform: Platform) -> Template {
    let is_ios = platform == Platform::Ios;
    let Covered { top, bottom, .. } = covered(platform);
    template! {
        <layer style={[TOP, css! { height: {top}px; }, if is_ios { IOS_TOP } else { ANDROID_TOP }]}>
            <text style={if is_ios { IOS_TIME } else { ANDROID_TIME }}>"9:41"</text>
            <box style={if is_ios { ISLAND } else { CAMERA }} />
            <box style={SIGNS}>
                <icon src={signal()} style={SIGN} />
                <icon src={wifi()} style={SIGN} />
                <icon src={battery()} style={BATTERY} />
            </box>
        </layer>
        <layer style={[BOTTOM, css! { height: {bottom}px; }]}>
            <box style={if is_ios { IOS_HOME } else { ANDROID_HOME }} />
        </layer>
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

// Above open dialogs, as the buttons of a window are. The ink is that of the story.
const TOP: Style = css! {
    position: absolute; inset: 0 0 auto 0; z-index: 1000; display: flex; align-items: center;
    justify-content: space-between; pointer-events: none;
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
    position: absolute; inset: auto 0 0 0; z-index: 1000; display: flex; justify-content: center; align-items: flex-end;
    pointer-events: none;
};
const IOS_HOME: Style = css! { width: 140px; height: 5px; margin-bottom: 8px; border-radius: 3px; background: $ink; };
const ANDROID_HOME: Style =
    css! { width: 108px; height: 4px; margin-bottom: 10px; border-radius: 2px; background: $ink; };
