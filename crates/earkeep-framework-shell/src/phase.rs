//! What becomes of an app while it runs.

/// See [`App::on_phase`](crate::App::on_phase).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    /// The person has gone to another app, or has locked the phone. The system may end the app from now on, and does not
    /// say so again: what is not saved yet has to be saved here.
    Hidden,
    /// It is seen again.
    Shown,
    /// The app ends, and its views and services are still there.
    Ending,
}
