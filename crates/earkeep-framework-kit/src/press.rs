//! What a kit draws in a line while it is pressed, such as Material's ripple. The line of a menu,
//! a row and a day of a calendar are built here, so their looks name what makes it.

use std::rc::Rc;

use earkeep_framework::prelude::*;

/// The element hands it its presses and has the layer in it.
pub struct Touch {
    pub press: Rc<dyn Fn(&Event)>,
    pub release: Rc<dyn Fn()>,
    pub layer: Children,
}

/// Makes one for each element.
pub type Press = fn() -> Touch;

/// The one of `make`, or one that does nothing.
pub(crate) fn touch(make: Option<Press>) -> Touch {
    make.map_or_else(
        || Touch { press: Rc::new(|_| {}), release: Rc::new(|| {}), layer: Children::default() },
        |make| make(),
    )
}
