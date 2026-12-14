// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

//! This crate is used as a test input for `cc_bindings_from_rs` with the
//! `layout_compat_tuple` feature, and the generated C++ bindings are then tested via
//! `layout_compat_tuple_arrays_test.cc`.

use core::sync::atomic::{AtomicUsize, Ordering};
use crubit_annotate::must_bind;

static HAS_DROP_DROP_COUNT: AtomicUsize = AtomicUsize::new(0);

/// Returns the number of times `HasDrop::drop` has run.
#[must_bind]
pub fn has_drop_drop_count() -> usize {
    HAS_DROP_DROP_COUNT.load(Ordering::SeqCst)
}

/// A type that implements `Drop` but not `Default`, so it is not C++-movable.
pub struct HasDrop {
    pub x: i32,
}

impl HasDrop {
    pub fn new(x: i32) -> HasDrop {
        HasDrop { x }
    }
}

impl Drop for HasDrop {
    fn drop(&mut self) {
        HAS_DROP_DROP_COUNT.fetch_add(1, Ordering::SeqCst);
    }
}

#[must_bind]
pub fn tuple_id(tuple: (HasDrop, i32)) -> (HasDrop, i32) {
    tuple
}

#[must_bind]
pub fn tuple_of_arrays_id(
    tuple: ([HasDrop; 2], [[HasDrop; 2]; 2]),
) -> ([HasDrop; 2], [[HasDrop; 2]; 2]) {
    tuple
}

#[must_bind]
pub fn array_of_tuples_id(array: [(HasDrop, i32); 2]) -> [(HasDrop, i32); 2] {
    array
}

#[must_bind]
pub fn nested_tuple_id(tuple: ((HasDrop, [HasDrop; 2]), i32)) -> ((HasDrop, [HasDrop; 2]), i32) {
    tuple
}

// Constructors for the values above, which can't be built in C++ because `HasDrop` isn't
// C++-movable.

#[must_bind]
pub fn make_tuple(x: i32) -> (HasDrop, i32) {
    (HasDrop::new(x), x)
}

#[must_bind]
pub fn make_tuple_of_arrays(first: i32) -> ([HasDrop; 2], [[HasDrop; 2]; 2]) {
    (
        [HasDrop::new(first), HasDrop::new(first + 1)],
        [
            [HasDrop::new(first + 2), HasDrop::new(first + 3)],
            [HasDrop::new(first + 4), HasDrop::new(first + 5)],
        ],
    )
}

#[must_bind]
pub fn make_array_of_tuples(first: i32) -> [(HasDrop, i32); 2] {
    [make_tuple(first), make_tuple(first + 1)]
}

#[must_bind]
pub fn make_nested_tuple(first: i32) -> ((HasDrop, [HasDrop; 2]), i32) {
    ((HasDrop::new(first), [HasDrop::new(first + 1), HasDrop::new(first + 2)]), first)
}
