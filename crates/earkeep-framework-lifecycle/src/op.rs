use std::fmt;

/// Work that a user waits for, as a view shows it.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Op<T, E = String> {
    #[default]
    Idle,
    Running,
    Done(T),
    Failed(E),
}

impl<T, E> Op<T, E> {
    pub fn is_running(&self) -> bool {
        matches!(self, Op::Running)
    }
    pub fn done(self) -> Option<T> {
        if let Op::Done(value) = self { Some(value) } else { None }
    }
}

impl<T, E: fmt::Display> From<Result<T, E>> for Op<T, String> {
    fn from(result: Result<T, E>) -> Self {
        match result {
            Ok(value) => Op::Done(value),
            Err(error) => Op::Failed(error.to_string()),
        }
    }
}
