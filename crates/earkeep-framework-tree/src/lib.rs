//! The elements on screen, and everything that happens to them without a view knowing.
//!
//! A view layer creates elements and sets their attributes. The tree works out what to redo:
//! [`Tree::frame`] restyles the elements marked for it, lays out under those whose size may have
//! changed and paints. A host feeds it input, and draws the [`Scene`](earkeep_framework_scene::Scene).

mod animate;
mod event;
mod focus;
mod frame;
mod grips;
mod input;
mod layout;
mod motion;
mod node;
mod paint;
mod pose;
mod restyle;
mod semantics;
mod tree;
mod web;

pub use event::{Button, Event, EventKind, Handler, KeyPress, Modifiers, On};
pub use frame::{Frame, Next};
pub use grips::{Grip, GripLook, Gripped};
pub use input::{AroundCaret, Written};
pub use motion::Playing;
pub use node::{Attr, AttrKind, Draw, NodeId, Origin, Tag};
pub use node::{Capitals, InputMode, Sort, Typing};
pub use paint::Painter;
pub use semantics::{Range, Role, Semantics};
pub use tree::{Covered, ElementRef, Host, PlaceWatch, Spot, TitlebarArea, Tree, ViewInside};
pub use web::WebPage;
#[doc(hidden)]
pub use web::{Content, Heard, Order};
