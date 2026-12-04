// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use call::{Callable, NonUnpinCallable, PointerArgsCallable};
use ctor::CtorNew as _;
use googletest::prelude::*;

#[gtest]
fn test_callable_const_mut_and_renamed_overload() {
    let mut c = Callable { value: 10 };
    expect_eq!(c.call(5), 15);
    expect_eq!(c.call_mut(5), 15);
    expect_eq!(c.value, 15);
    expect_eq!(c.call_pair(1, 2), 18);
}

#[gtest]
fn test_non_unpin_callable() {
    let mut c = ctor::emplace!(NonUnpinCallable::ctor_new(()));
    expect_eq!(c.as_ref().call(5), 5);
    expect_eq!(c.as_mut().call_mut(5), 5);
    expect_eq!(c.as_ref().call(3), 8);
}

#[gtest]
fn test_variadic_callable_with_pointer_args() {
    let c = PointerArgsCallable::default();
    let mut x = 0;
    let mut b = false;
    expect_eq!(unsafe { c.call(1, &mut x, &mut b) }, 3);
}
