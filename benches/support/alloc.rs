//! A global allocator that keeps track of what the current thread allocates.
//!
//! Counters are per thread, so that tests running in parallel don't affect each other.

use std::{
    alloc::{GlobalAlloc, Layout, System},
    cell::Cell,
};

#[global_allocator]
static ALLOCATOR: CountingAllocator = CountingAllocator;

struct CountingAllocator;

thread_local! {
    static COUNT: Cell<usize> = const { Cell::new(0) };
    static CURRENT: Cell<isize> = const { Cell::new(0) };
    static PEAK: Cell<isize> = const { Cell::new(0) };
}

fn track(allocated: usize, freed: usize) {
    if allocated > 0 {
        COUNT.set(COUNT.get() + 1);
    }
    // while reallocating, both the old and the new block may be alive at the same time
    let during = CURRENT.get() + allocated as isize;
    PEAK.set(PEAK.get().max(during));
    CURRENT.set(during - freed as isize);
}

// SAFETY: everything is forwarded to the system allocator
unsafe impl GlobalAlloc for CountingAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        track(layout.size(), 0);
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        track(0, layout.size());
        unsafe { System.dealloc(ptr, layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        track(new_size, layout.size());
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HeapUsage {
    /// Number of allocations and reallocations
    pub allocations: usize,
    /// The most bytes that were allocated at the same time, on top of what already was
    pub peak: usize,
    /// Bytes that are still allocated at the end. Negative if more memory was freed
    pub retained: isize,
}

/// Measures what the function does to the heap, in the current thread.
pub fn heap_usage<T>(f: impl FnOnce() -> T) -> (T, HeapUsage) {
    let (count, current) = (COUNT.get(), CURRENT.get());
    PEAK.set(current);
    let result = f();
    let usage = HeapUsage {
        allocations: COUNT.get() - count,
        peak: (PEAK.get() - current) as usize,
        retained: CURRENT.get() - current,
    };
    (result, usage)
}
