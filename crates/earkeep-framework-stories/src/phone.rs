//! What a phone lays over the page of an app that has the whole screen, for the gallery and for tests.

use earkeep_framework_tree::Covered;

/// The screen that stories of a whole window have, whichever phone it is, so that nothing moves when one changes it.
pub const SCREEN: (f32, f32) = (393.0, 852.0);

const NONE: f32 = 0.0;
/// The keyboards are as high as those of an iPhone 17 and of a Pixel 7 are drawn, with their suggestions.
pub const IOS: Covered = Covered { top: 59.0, right: NONE, bottom: 34.0, left: NONE, keyboard: 328.0 };
pub const ANDROID: Covered = Covered { top: 48.0, right: NONE, bottom: 24.0, left: NONE, keyboard: 337.0 };
