//! Guards that keep the exercise tests from freezing the machine when a solution is wrong.
//!
//! A solution with an endless loop never finishes, and when the loop also collects results
//! it uses memory without limit until the whole system slows down. This crate offers two guards:
//!
//! - [`cap_memory!`] puts a ceiling on the memory of a test process. Past it, the allocation
//!   fails and the process stops with a message instead of exhausting the machine.
//! - [`bounded`] runs one call with a time limit and turns an endless loop into a test failure.
//!
//! - [`test`] is `#[test]` with the time limit of [`bounded`] around the whole test body.
//!
//! Only the test builds of the modules depend on this crate.

extern crate self as test_guard;

pub use test_guard_macros::test;

use std::alloc::{GlobalAlloc, Layout, System};
use std::io::Write;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::Duration;

/// The most memory, in bytes, that a test process may hold at once.
pub const MEMORY_CAP: usize = 1 << 30;

/// The longest time that [`bounded`] waits for a call.
pub const TIME_LIMIT: Duration = Duration::from_secs(3);

/// A global allocator that refuses to hand out more than a fixed number of bytes.
///
/// It is installed with [`cap_memory!`]. A refused allocation makes the standard library abort
/// the process, after the allocator has written an explanation to standard error.
pub struct CappedAlloc {
    live: AtomicUsize,
    cap: usize,
}

impl CappedAlloc {
    /// Creates an allocator that allows at most `cap` bytes to be live at once.
    pub const fn new(cap: usize) -> Self {
        CappedAlloc {
            live: AtomicUsize::new(0),
            cap,
        }
    }
}

fn report_cap_exceeded(cap: usize) {
    static REPORTED: AtomicBool = AtomicBool::new(false);
    if !REPORTED.swap(true, Ordering::Relaxed) {
        // Writing to standard error does not allocate, which matters inside an allocator.
        let _ = writeln!(
            std::io::stderr(),
            "test_guard: the test process asked for more than {} MiB of memory; a loop of a solution probably never ends",
            cap >> 20
        );
    }
}

// SAFETY: every method forwards to the system allocator, which upholds the contract of
// `GlobalAlloc`. The only addition is a byte counter and a refusal (a null pointer) past the cap.
unsafe impl GlobalAlloc for CappedAlloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let size = layout.size();
        if self.live.fetch_add(size, Ordering::Relaxed) + size > self.cap {
            self.live.fetch_sub(size, Ordering::Relaxed);
            report_cap_exceeded(self.cap);
            return std::ptr::null_mut();
        }
        // SAFETY: `layout` comes from the caller of `alloc`, which upholds its contract.
        let ptr = unsafe { System.alloc(layout) };
        if ptr.is_null() {
            self.live.fetch_sub(size, Ordering::Relaxed);
        }
        ptr
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: `ptr` and `layout` come from a matching call to `alloc` above.
        unsafe { System.dealloc(ptr, layout) };
        self.live.fetch_sub(layout.size(), Ordering::Relaxed);
    }
}

/// Installs a [`CappedAlloc`] of [`MEMORY_CAP`] bytes as the global allocator.
///
/// Call it once at the top level of a crate, guarded by `#[cfg(test)]`:
/// `#[cfg(test)] test_guard::cap_memory!();`
#[macro_export]
macro_rules! cap_memory {
    () => {
        #[global_allocator]
        static TEST_GUARD_ALLOCATOR: $crate::CappedAlloc =
            $crate::CappedAlloc::new($crate::MEMORY_CAP);
    };
}

/// Runs `f` on its own thread and returns its result, or fails the test after [`TIME_LIMIT`].
///
/// A panic inside `f` is passed on unchanged, so `#[should_panic(expected = "...")]` keeps working.
/// A call that never ends leaves its thread running until the test process exits, which is why
/// [`cap_memory!`] is needed as well. The closure and its result must own their data (`'static`).
pub fn bounded<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> T {
    let (sender, receiver) = mpsc::channel();
    let worker = thread::spawn(move || {
        let _ = sender.send(f());
    });
    match receiver.recv_timeout(TIME_LIMIT) {
        Ok(value) => value,
        Err(RecvTimeoutError::Timeout) => {
            panic!("the call did not finish within {TIME_LIMIT:?}: probably an endless loop")
        }
        Err(RecvTimeoutError::Disconnected) => match worker.join() {
            Err(payload) => std::panic::resume_unwind(payload),
            Ok(()) => unreachable!("the worker ended without sending a result"),
        },
    }
}

#[cfg(test)]
#[global_allocator]
static TEST_ALLOCATOR: CappedAlloc = CappedAlloc::new(64 << 20);

#[cfg(test)]
mod tests {
    use super::bounded;

    #[test]
    fn bounded_returns_the_result() {
        assert_eq!(bounded(|| 6 * 7), 42);
    }

    #[test]
    #[should_panic(expected = "original message")]
    fn bounded_passes_a_panic_on_unchanged() {
        bounded(|| panic!("original message"));
    }

    #[test]
    #[should_panic(expected = "did not finish")]
    fn bounded_fails_on_an_endless_loop() {
        bounded(|| {
            loop {
                std::hint::spin_loop();
            }
        });
    }

    #[test]
    fn allocations_within_the_cap_succeed() {
        let mut buffer: Vec<u8> = Vec::new();
        assert!(buffer.try_reserve_exact(1 << 20).is_ok());
    }

    #[test]
    fn allocations_past_the_cap_are_refused() {
        let mut buffer: Vec<u8> = Vec::new();
        assert!(buffer.try_reserve_exact(128 << 20).is_err());
    }
}
