//! What is started with a [`Life`] ends with it.
//!
//! Also home to what lives on the UI thread's time: the executor, the timers and the clock.
//! In tests the clock is virtual, so a 30 second refresh is tested at once.

pub mod clock;
mod done;
pub mod executor;
mod life;
mod op;

pub use done::Done;
pub use executor::{Task, background, sleep, turn};
pub use life::Life;
pub use op::Op;
