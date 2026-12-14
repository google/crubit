// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use cpp_std::{pair, shared_ptr};
use crubit_annotate::must_bind;

#[must_bind]
pub fn return_pair(a: i32, b: i32) -> pair<i32, i32> {
    pair(a, b)
}

#[must_bind]
pub fn take_pair_by_value(p: pair<i32, i32>) -> i32 {
    p.0 + p.1
}

#[must_bind]
pub fn roundtrip_pair(p: pair<i32, i32>) -> pair<i32, i32> {
    pair(p.1, p.0)
}

#[must_bind]
pub fn sum_pair_by_ref(p: &pair<i32, i32>) -> i32 {
    p.0 + p.1
}

#[must_bind]
pub fn return_pair_shared_ptr(val: &shared_ptr<i32>, n: i32) -> pair<shared_ptr<i32>, i32> {
    pair(val.clone(), n)
}

#[must_bind]
pub fn consume_pair_shared_ptr(p: pair<shared_ptr<i32>, i32>) -> i32 {
    p.1
}

pub struct NonMovable {
    _x: i32,
}

impl Drop for NonMovable {
    fn drop(&mut self) {}
}

// `NonMovable` is not C++-move-constructible, so passing or returning `pair<NonMovable, i32>` by
// value must not get C++ bindings.
pub fn takes_non_movable_pair(_p: pair<NonMovable, i32>) {}

pub fn returns_non_movable_pair() -> pair<NonMovable, i32> {
    pair(NonMovable { _x: 1 }, 2)
}
