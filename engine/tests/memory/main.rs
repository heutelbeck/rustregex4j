//! Heap memory of the engine through its Rust API. A program of its own, because the engine
//! compiles on a thread of its own: the heap is counted for the whole process, and only the
//! tests of this program run in it, one after the other.

// Test programs fail fast: a panic is the failure report of a test.
#![allow(clippy::panic, clippy::indexing_slicing)]

mod allocation;
mod heap;
