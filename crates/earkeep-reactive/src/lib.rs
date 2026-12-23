//! State lives in cells that know who read them.
//!
//! * [`Value`], [`List`] and [`Dict`] hold state. Reading one inside an [`effect`] or a
//!   [`computed`] getter subscribes to it, writing one tells the readers.
//! * Writes are queued. [`flush`] runs the queue, and whoever owns the thread's turn (an event
//!   handler, the executor) calls it when the turn ends, so two writes cause one update.
//! * Everything is on one thread, so there are no locks, and a cell is not `Send`.

mod cells;
mod computed;
mod runtime;
mod selector;

pub use cells::{Dict, List, Snapshot, Value};
pub use computed::{computed, live_getters, share};
pub use runtime::{Effect, effect, flush, is_alive, is_pending, on_pending, untracked};
pub use selector::Selector;
