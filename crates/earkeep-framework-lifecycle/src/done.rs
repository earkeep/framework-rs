use std::{
    cell::{Cell, RefCell},
    future::Future,
    pin::Pin,
    rc::Rc,
    task::{Context, Poll, Waker},
};

/// Something that ends once. Any number of tasks can wait for it: `done.clone().await` is true if
/// it came to its end, and false if it was stopped before.
#[derive(Clone, Default)]
pub struct Done(Rc<State>);

#[derive(Default)]
struct State {
    ended: Cell<Option<bool>>,
    waiting: RefCell<Vec<Waker>>,
}

impl Done {
    pub fn new() -> Self {
        Self::default()
    }
    /// The first call counts.
    pub fn end(&self, arrived: bool) {
        if self.0.ended.get().is_none() {
            self.0.ended.set(Some(arrived));
            self.0.waiting.take().into_iter().for_each(Waker::wake);
        }
    }
    pub fn has_ended(&self) -> bool {
        self.0.ended.get().is_some()
    }
}

impl Future for Done {
    type Output = bool;
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<bool> {
        if let Some(arrived) = self.0.ended.get() {
            return Poll::Ready(arrived);
        }
        let mut waiting = self.0.waiting.borrow_mut();
        if !waiting.iter().any(|w| w.will_wake(cx.waker())) {
            waiting.push(cx.waker().clone());
        }
        Poll::Pending
    }
}
