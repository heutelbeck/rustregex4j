//! A global allocator for this test program that keeps a balance of the heap bytes of the
//! whole process. The engine allocates on threads of its own, so a balance per thread would
//! miss them. The tests hold [`exclusive`] while they measure, so no other test allocates
//! meanwhile.

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicIsize, AtomicUsize, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};

static BALANCE: AtomicIsize = AtomicIsize::new(0);
static LARGEST_REQUEST: AtomicUsize = AtomicUsize::new(0);
static MEASUREMENT: Mutex<()> = Mutex::new(());

struct CountingAllocator;

fn record(change: isize) {
    BALANCE.fetch_add(change, Ordering::SeqCst);
}

fn record_request(size: usize) {
    LARGEST_REQUEST.fetch_max(size, Ordering::SeqCst);
}

// SAFETY: every call is delegated unchanged to the system allocator.
#[allow(unsafe_code)]
unsafe impl GlobalAlloc for CountingAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // SAFETY: same contract as the caller of this method.
        let pointer = unsafe { System.alloc(layout) };
        if !pointer.is_null() {
            record(layout.size().cast_signed());
            record_request(layout.size());
        }
        pointer
    }

    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        // SAFETY: same contract as the caller of this method.
        unsafe { System.dealloc(pointer, layout) };
        record(-layout.size().cast_signed());
    }

    unsafe fn realloc(&self, pointer: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        // SAFETY: same contract as the caller of this method.
        let moved = unsafe { System.realloc(pointer, layout, new_size) };
        if !moved.is_null() {
            record(new_size.cast_signed() - layout.size().cast_signed());
            record_request(new_size);
        }
        moved
    }
}

#[global_allocator]
static ALLOCATOR: CountingAllocator = CountingAllocator;

/// Lets one test at a time measure the heap of the process.
pub(crate) fn exclusive() -> MutexGuard<'static, ()> {
    MEASUREMENT.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Returns the heap bytes the process allocated and has not freed.
pub(crate) fn balance() -> isize {
    BALANCE.load(Ordering::SeqCst)
}

/// Runs an operation and returns its largest heap allocation or reallocation request.
pub(crate) fn largest_request<T>(operation: impl FnOnce() -> T) -> (T, usize) {
    LARGEST_REQUEST.store(0, Ordering::SeqCst);
    let result = operation();
    (result, LARGEST_REQUEST.load(Ordering::SeqCst))
}
