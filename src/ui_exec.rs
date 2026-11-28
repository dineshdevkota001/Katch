//! UI-thread task runner: pollable local futures (replaces glib::spawn_future_local).

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::future::Future;
use std::pin::Pin;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::task::{Context, Poll, RawWaker, RawWakerVTable, Waker};
use std::time::{SystemTime, UNIX_EPOCH};

static NEXT_ID: AtomicU64 = AtomicU64::new(1);

thread_local! {
    static TASKS: RefCell<Vec<Task>> = const { RefCell::new(Vec::new()) };
}

struct Task {
    id: u64,
    abort: Cell<bool>,
    fut: Pin<Box<dyn Future<Output = ()> + 'static>>,
}

#[derive(Clone, Debug)]
pub struct UiJoinHandle {
    id: u64,
}

impl UiJoinHandle {
    pub fn abort(&self) {
        TASKS.with(|tasks| {
            for task in tasks.borrow().iter() {
                if task.id == self.id {
                    task.abort.set(true);
                }
            }
        });
    }

    pub fn is_finished(&self) -> bool {
        TASKS.with(|tasks| !tasks.borrow().iter().any(|task| task.id == self.id))
    }

    /// Wait until this local task has finished. Relies on [`poll_tasks`].
    pub async fn join(&self) {
        std::future::poll_fn(|_| {
            if self.is_finished() {
                std::task::Poll::Ready(())
            } else {
                std::task::Poll::Pending
            }
        })
        .await;
    }
}

pub fn spawn_local(fut: impl Future<Output = ()> + 'static) -> UiJoinHandle {
    let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
    TASKS.with(|tasks| {
        tasks.borrow_mut().push(Task {
            id,
            abort: Cell::new(false),
            fut: Box::pin(fut),
        });
    });
    UiJoinHandle { id }
}

type IdleJob = Box<dyn FnOnce() + Send + 'static>;

fn idle_queue() -> &'static Mutex<VecDeque<IdleJob>> {
    static QUEUE: std::sync::OnceLock<Mutex<VecDeque<IdleJob>>> = std::sync::OnceLock::new();
    QUEUE.get_or_init(|| Mutex::new(VecDeque::new()))
}

/// Queue a `Send` closure to run on the UI thread. Drained by [`poll_tasks`].
pub fn idle_add(f: impl FnOnce() + Send + 'static) {
    idle_queue()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .push_back(Box::new(f));
}

fn drain_idle() {
    loop {
        let job = idle_queue()
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .pop_front();
        match job {
            Some(job) => job(),
            None => break,
        }
    }
}

/// Poll pending UI tasks. Call from the Qt timer and from tests.
/// Idle closures run on this thread before local futures are polled.
pub fn poll_tasks() {
    let _enter = crate::runtime::tokio_rt().enter();
    drain_idle();
    TASKS.with(|tasks| {
        let waker = dummy_waker();
        let mut cx = Context::from_waker(&waker);
        let mut i = 0;
        while i < tasks.borrow().len() {
            if tasks.borrow()[i].abort.get() {
                tasks.borrow_mut().remove(i);
                continue;
            }
            let ready = {
                let mut borrow = tasks.borrow_mut();
                matches!(borrow[i].fut.as_mut().poll(&mut cx), Poll::Ready(()))
            };
            if ready {
                tasks.borrow_mut().remove(i);
            } else {
                i += 1;
            }
        }
    });
}

/// Drive a future on this thread, pumping idle closures and local tasks until it is ready.
pub fn block_on<F: Future>(fut: F) -> F::Output {
    let _enter = crate::runtime::tokio_rt().enter();
    let mut fut = std::pin::pin!(fut);
    loop {
        poll_tasks();
        let waker = dummy_waker();
        let mut cx = Context::from_waker(&waker);
        if let Poll::Ready(value) = fut.as_mut().poll(&mut cx) {
            return value;
        }
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
}

/// Off-thread work for filesystem and other blocking jobs (replaces `gio::spawn_blocking`).
pub async fn spawn_blocking<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> T {
    crate::runtime::tokio_rt()
        .spawn_blocking(f)
        .await
        .expect("spawn_blocking worker")
}

/// Current Unix time in seconds (replaces `glib::DateTime::now_local().to_unix()`).
pub fn unix_now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

impl Future for UiJoinHandle {
    type Output = ();

    fn poll(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<()> {
        if self.is_finished() {
            Poll::Ready(())
        } else {
            Poll::Pending
        }
    }
}

fn dummy_waker() -> Waker {
    fn clone(ptr: *const ()) -> RawWaker {
        RawWaker::new(ptr, &VTABLE)
    }
    fn wake(_: *const ()) {}
    fn wake_by_ref(_: *const ()) {}
    fn drop(_: *const ()) {}
    static VTABLE: RawWakerVTable = RawWakerVTable::new(clone, wake, wake_by_ref, drop);
    unsafe { Waker::from_raw(RawWaker::new(std::ptr::null(), &VTABLE)) }
}
