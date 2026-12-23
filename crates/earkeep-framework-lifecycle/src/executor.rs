//! A small executor for the UI thread, and a thread pool beside it.

use std::{
    cell::{Cell, RefCell},
    collections::{HashMap, VecDeque},
    future::Future,
    pin::Pin,
    rc::Rc,
    sync::{
        Arc, Mutex, OnceLock, PoisonError,
        atomic::{AtomicUsize, Ordering},
        mpsc,
    },
    task::{Context, Poll, Wake, Waker},
    time::Duration,
};

use crate::clock;

/// A boxed future, for methods of traits used as `dyn`.
pub type Task<T> = Pin<Box<dyn Future<Output = T>>>;

type HostWaker = Arc<dyn Fn() + Send + Sync>;

#[derive(Default)]
struct Shared {
    ready: Mutex<VecDeque<u64>>,
    host: Mutex<Option<HostWaker>>,
    in_background: AtomicUsize,
}

impl Shared {
    fn wake_host(&self) {
        let host = lock(&self.host).clone();
        if let Some(host) = host {
            host();
        }
    }
}

fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

struct TaskWaker {
    id: u64,
    shared: Arc<Shared>,
}
impl Wake for TaskWaker {
    fn wake(self: Arc<Self>) {
        lock(&self.shared.ready).push_back(self.id);
        self.shared.wake_host();
    }
}

type Running = Rc<RefCell<Option<Task<()>>>>;

thread_local! {
    static SHARED: Arc<Shared> = Arc::default();
    static TASKS: RefCell<HashMap<u64, Running>> = RefCell::default();
    static NEXT: Cell<u64> = const { Cell::new(1) };
}

fn shared() -> Arc<Shared> {
    SHARED.with(Arc::clone)
}

/// Called from any thread when the UI thread has something to do.
pub fn set_host_waker(wake: impl Fn() + Send + Sync + 'static) {
    *lock(&shared().host) = Some(Arc::new(wake));
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TaskId(u64);

/// Starts a future on this thread. It first runs in the next turn.
pub fn spawn(future: impl Future<Output = ()> + 'static) -> TaskId {
    let id = NEXT.with(|n| n.replace(n.get() + 1));
    TASKS.with(|t| t.borrow_mut().insert(id, Rc::new(RefCell::new(Some(Box::pin(future))))));
    let shared = shared();
    lock(&shared.ready).push_back(id);
    shared.wake_host();
    TaskId(id)
}

/// Drops the future, wherever it waits.
pub fn cancel(id: TaskId) {
    let task = TASKS.with(|t| t.borrow_mut().remove(&id.0));
    // A task that cancels itself is running now; `poll` drops it afterwards.
    if let Some(task) = task
        && let Ok(mut future) = task.try_borrow_mut()
    {
        drop(future.take());
    }
}

pub fn is_running(id: TaskId) -> bool {
    TASKS.with(|t| t.borrow().contains_key(&id.0))
}

/// Tasks waiting for something, including timers.
pub fn running_tasks() -> usize {
    TASKS.with(|t| t.borrow().len())
}

/// Closures from this thread still at work on others.
pub fn in_background() -> usize {
    shared().in_background.load(Ordering::SeqCst)
}

fn poll(id: u64) {
    let Some(task) = TASKS.with(|t| t.borrow().get(&id).cloned()) else { return };
    let waker = Waker::from(Arc::new(TaskWaker { id, shared: shared() }));
    let done = {
        let mut slot = task.borrow_mut();
        let Some(future) = slot.as_mut() else { return };
        let done = future.as_mut().poll(&mut Context::from_waker(&waker)).is_ready();
        let cancelled = TASKS.with(|t| !t.borrow().contains_key(&id));
        if done || cancelled {
            drop(slot.take());
        }
        done
    };
    if done {
        TASKS.with(|t| t.borrow_mut().remove(&id));
    }
}

/// Runs everything that can run now: timers that are due, tasks that were woken, and the queue
/// of reactive updates after each of them. Returns whether there was anything.
pub fn turn() -> bool {
    let mut worked = earkeep_framework_reactive::is_pending();
    earkeep_framework_reactive::flush();
    loop {
        let fired = clock::fire_due();
        earkeep_framework_reactive::flush();
        let next = lock(&shared().ready).pop_front();
        if let Some(id) = next {
            poll(id);
            earkeep_framework_reactive::flush();
        }
        if !fired && next.is_none() {
            return worked;
        }
        worked = true;
    }
}

/// Ready after `delay` on this thread's clock.
pub fn sleep(delay: Duration) -> impl Future<Output = ()> {
    struct Sleep {
        delay: Duration,
        done: Rc<Cell<bool>>,
        timer: Option<clock::TimerId>,
    }
    impl Future for Sleep {
        type Output = ();
        fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
            if self.done.get() {
                return Poll::Ready(());
            }
            if self.timer.is_none() {
                let (done, waker) = (self.done.clone(), cx.waker().clone());
                self.timer = Some(clock::after(self.delay, move || {
                    done.set(true);
                    waker.wake_by_ref();
                }));
            }
            Poll::Pending
        }
    }
    impl Drop for Sleep {
        fn drop(&mut self) {
            if let Some(timer) = self.timer {
                clock::cancel(timer);
            }
        }
    }
    Sleep { delay, done: Rc::default(), timer: None }
}

type Job = Box<dyn FnOnce() + Send>;

fn pool() -> &'static Mutex<mpsc::Sender<Job>> {
    static POOL: OnceLock<Mutex<mpsc::Sender<Job>>> = OnceLock::new();
    POOL.get_or_init(|| {
        let (send, receive) = mpsc::channel::<Job>();
        let receive = Arc::new(Mutex::new(receive));
        let threads = std::thread::available_parallelism().map_or(2, |n| n.get().clamp(2, 8));
        for n in 0..threads {
            let receive = receive.clone();
            std::thread::Builder::new()
                .name(format!("earkeep background {n}"))
                .spawn(move || {
                    while let Ok(job) = { lock(&receive).recv() } {
                        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(job));
                    }
                })
                .expect("the system can start a thread");
        }
        Mutex::new(send)
    })
}

struct Answer<T> {
    value: Option<std::thread::Result<T>>,
    waker: Option<Waker>,
}

/// Runs `f` on another thread. The result comes back by `await`; a panic comes back with it.
pub fn background<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> impl Future<Output = T> {
    let answer = Arc::new(Mutex::new(Answer { value: None, waker: None }));
    let shared = shared();
    shared.in_background.fetch_add(1, Ordering::SeqCst);
    let job: Job = {
        let answer = answer.clone();
        Box::new(move || {
            let value = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f));
            let waker = {
                let mut answer = lock(&answer);
                answer.value = Some(value);
                answer.waker.take()
            };
            if let Some(waker) = waker {
                waker.wake();
            }
            shared.in_background.fetch_sub(1, Ordering::SeqCst);
            shared.wake_host();
        })
    };
    lock(pool()).send(job).expect("the pool never ends");
    std::future::poll_fn(move |cx| {
        let mut answer = lock(&answer);
        match answer.value.take() {
            Some(Ok(value)) => Poll::Ready(value),
            Some(Err(panic)) => std::panic::resume_unwind(panic),
            None => {
                answer.waker = Some(cx.waker().clone());
                Poll::Pending
            }
        }
    })
}
