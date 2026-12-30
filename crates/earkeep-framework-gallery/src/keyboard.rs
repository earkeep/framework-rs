//! The keyboard on the screen of a phone, drawn after pictures of an iPhone 17 and a Pixel 7.
use earkeep_framework::{prelude::*, stories::phone};

use crate::{icons, vm::Platform};

const WIDTH: f32 = phone::SCREEN.0;
const LETTERS: [&str; 3] = ["qwertyuiop", "asdfghjkl", "zxcvbnm"];

/// What is written or drawn on a key, and how large.
#[derive(Clone)]
enum Face {
    Nothing,
    Word(String, f32),
    Sign(Svg, f32),
}
/// A key, or something between the keys.
#[derive(Clone)]
struct Part {
    style: [Style; 3],
    face: Face,
}

/// How the keys lie, from the top left of the keyboard, and what they look like.
struct Keys {
    side: f32,
    gap: f32,
    /// Of the first row, and from one to the next.
    top: f32,
    step: f32,
    height: f32,
    radius: f32,
    font: f32,
    colors: Colors,
}
/// Each of them the background and what is written on it.
struct Colors {
    back: Style,
    key: Style,
    /// Of the keys that are no letters.
    other: Style,
    /// Between the suggestions.
    line: Style,
}
const IOS: Colors = Colors {
    back: css! { background: #e2e3e8; color: #50555b; },
    key: css! { background: #ffffff; color: #000000; },
    other: css! { background: #ffffff; color: #000000; },
    line: css! { background: #cfd0d6; },
};
const IOS_DARK: Colors = Colors {
    back: css! { background: #2b2b2e; color: #b8b8bd; },
    key: css! { background: #5b5b60; color: #ffffff; },
    other: css! { background: #5b5b60; color: #ffffff; },
    line: css! { background: #4a4a4f; },
};
const ANDROID: Colors = Colors {
    back: css! { background: #eeedf4; color: #45464f; },
    key: css! { background: #ffffff; color: #1b1b21; },
    other: css! { background: #dde2f9; color: #1b1b21; },
    line: css! { background: #c6c6d0; },
};
const ANDROID_DARK: Colors = Colors {
    back: css! { background: #1e1f25; color: #c6c6d0; },
    key: css! { background: #323338; color: #e3e2e9; },
    other: css! { background: #424659; color: #e3e2e9; },
    line: css! { background: #45464f; },
};

impl Keys {
    fn of(is_ios: bool, is_dark: bool) -> Self {
        let colors = match (is_ios, is_dark) {
            (true, false) => IOS,
            (true, true) => IOS_DARK,
            (false, false) => ANDROID,
            (false, true) => ANDROID_DARK,
        };
        let [side, gap, top, step, height, radius, font] =
            if is_ios { [6.7, 6.0, 53.0, 54.0, 43.0, 8.5, 23.0] } else { [4.6, 5.3, 52.2, 58.9, 47.2, 8.0, 23.0] };
        Self { side, gap, top, step, height, radius, font, colors }
    }
    /// From the left edge of a key to that of the next one.
    fn pitch(&self) -> f32 {
        (WIDTH - 2.0 * self.side + self.gap) / 10.0
    }
    /// A key in a row, so many keys from the left and so many wide.
    fn key(&self, row: usize, at: f32, wide: f32, color: &Style, radius: f32, face: Face) -> Part {
        let (left, top) = (self.side + at * self.pitch(), self.top + row as f32 * self.step);
        let place = css! {
            left: {left}px; top: {top}px; width: {wide * self.pitch() - self.gap}px; height: {self.height}px;
            border-radius: {radius}px;
        };
        Part { style: [KEY, color.clone(), place], face }
    }
    fn letters(&self) -> Vec<Part> {
        let row = |(row, letters): (usize, &'static str)| {
            let start = [0.0, 0.5, 1.5][row];
            letters.chars().enumerate().map(move |(i, letter)| (row, start + i as f32, letter))
        };
        let key = |(row, at, letter): (usize, f32, char)| {
            self.key(row, at, 1.0, &self.colors.key, self.radius, word(&letter.to_string(), self.font))
        };
        LETTERS.into_iter().enumerate().flat_map(row).map(key).collect()
    }
}

pub fn keyboard(platform: Platform, is_dark: bool) -> Template {
    let is_ios = platform == Platform::Ios;
    let keys = Keys::of(is_ios, is_dark);
    let height = if is_ios { phone::IOS } else { phone::ANDROID }.keyboard;
    let mut all = keys.letters();
    all.extend(if is_ios { of_ios(&keys) } else { of_android(&keys) });
    let place = css! {
        height: {height}px; border-radius: {if is_ios { 27.0 } else { 0.0 }}px;
        border-bottom-left-radius: 0; border-bottom-right-radius: 0;
    };
    let back = keys.colors.back;
    template! {
        <box style={[BOARD, back.clone(), place.clone()]}>
            {all.iter().cloned().map(|Part { style, face }| template! {
                <box style={style}>{match face.clone() {
                    Face::Nothing => template! {},
                    Face::Word(text, size) => template! { <text style={[WORD, css! { font-size: {size}px; }]}>{text.clone()}</text> },
                    Face::Sign(icon, size) => template! { <icon src={icon.clone()} style={css! { width: {size}px; height: {size}px; }} /> },
                }}</box>
            }).collect::<Vec<_>>()}
        </box>
    }
}

fn of_ios(keys: &Keys) -> Vec<Part> {
    let key = |row, at, wide, face| keys.key(row, at, wide, &keys.colors.other, keys.radius, face);
    // Shift and Backspace leave more room beside the letters.
    let wide = 1.3;
    let mut all = vec![
        key(2, 0.0, wide, sign(icons::shift(), 22.0)),
        key(2, 10.0 - wide, wide, sign(icons::backspace(), 22.0)),
        key(3, 0.0, 2.5, word("123", 18.0)),
        key(3, 2.5, 5.0, Face::Nothing),
        key(3, 7.5, 2.5, sign(icons::enter(), 21.0)),
        at(42.5, 288.0, sign(icons::smile(), 27.0)),
        at(WIDTH - 42.5, 288.0, sign(icons::microphone(), 27.0)),
    ];
    all.extend(suggestions(["I", "The", "I’m"], 0.0, WIDTH, 25.0, keys));
    all
}

fn of_android(keys: &Keys) -> Vec<Part> {
    let other = |row, at, wide, radius, face| keys.key(row, at, wide, &keys.colors.other, radius, face);
    let (own, round) = (keys.radius, keys.height / 2.0);
    let circle = css! {
        left: {WIDTH - 40.0}px; top: 6px; width: 34px; height: 34px; border-radius: 17px;
    };
    let mut all = vec![
        other(2, 0.0, 1.5, own, sign(icons::shift(), 22.0)),
        other(2, 8.5, 1.5, own, sign(icons::backspace(), 22.0)),
        other(3, 0.0, 1.5, round, word("?123", 15.0)),
        other(3, 1.5, 1.0, own, word(",", 18.0)),
        keys.key(3, 2.5, 1.0, &keys.colors.key, own, sign(icons::smile(), 22.0)),
        keys.key(3, 3.5, 4.0, &keys.colors.key, own, Face::Nothing),
        other(3, 7.5, 1.0, own, word(".", 18.0)),
        other(3, 8.5, 1.5, round, sign(icons::check(), 22.0)),
        at(22.5, 23.0, sign(icons::grid(), 22.0)),
        Part { style: [KEY, keys.colors.key.clone(), circle], face: sign(icons::microphone(), 19.0) },
        at(58.0, 313.0, sign(icons::chevron(), 17.0)),
    ];
    all.extend(suggestions(["I", "The", "I'm"], 45.0, WIDTH - 90.0, 23.0, keys));
    all
}

/// Three words beside each other, with lines between them.
fn suggestions(words: [&str; 3], left: f32, width: f32, middle: f32, keys: &Keys) -> Vec<Part> {
    let third = width / 3.0;
    let word = |(i, text): (usize, &str)| at(left + (i as f32 + 0.5) * third, middle, word(text, 17.0));
    let line = |i: f32| {
        let place = css! { left: {left + i * third}px; top: {middle - 12.0}px; };
        Part { style: [LINE, keys.colors.line.clone(), place], face: Face::Nothing }
    };
    words.into_iter().enumerate().map(word).chain([line(1.0), line(2.0)]).collect()
}

fn word(text: &str, size: f32) -> Face {
    Face::Word(text.to_owned(), size)
}
fn sign(icon: Svg, size: f32) -> Face {
    Face::Sign(icon, size)
}
/// With its middle there.
fn at(x: f32, y: f32, face: Face) -> Part {
    Part { style: [KEY, SPOT, css! { left: {x - 60.0}px; top: {y - 20.0}px; }], face }
}

const BOARD: Style = css! { position: absolute; left: 0; right: 0; bottom: 0; overflow: hidden; };
const KEY: Style = css! { position: absolute; display: flex; align-items: center; justify-content: center; };
const WORD: Style = css! { line-height: 1.2; white-space: nowrap; };
const SPOT: Style = css! { width: 120px; height: 40px; };
const LINE: Style = css! { position: absolute; width: 1px; height: 24px; };
