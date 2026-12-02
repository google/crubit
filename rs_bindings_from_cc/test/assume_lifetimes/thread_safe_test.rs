// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use ctor::{emplace, CtorNew};
use googletest::{expect_eq, gtest};
use thread_safe::{Holder, ThreadSafe};

#[gtest]
fn free_function_returns_native_reference() {
    let s = emplace!(ThreadSafe::ctor_new(7));
    let r: &ThreadSafe = thread_safe::identity(&s);
    expect_eq!(r.get(), 7);
    expect_eq!(r.non_const_get(), 7);

    let cr: &ThreadSafe = thread_safe::const_identity(&s);
    expect_eq!(cr.get(), 7);
    expect_eq!(cr.non_const_get(), 7);
}

#[gtest]
fn method_returns_native_reference() {
    let s = emplace!(ThreadSafe::ctor_new(11));
    let r: &ThreadSafe = s.self_ref();
    expect_eq!(r.non_const_get(), 11);
    let cr: &ThreadSafe = s.const_self_ref();
    expect_eq!(cr.get(), 11);

    let mut holder = emplace!(Holder::ctor_new(23));
    let hr: &ThreadSafe = holder.as_mut().thread_safe();
    expect_eq!(hr.non_const_get(), 23);
    let hcr: &ThreadSafe = holder.const_thread_safe();
    expect_eq!(hcr.non_const_get(), 23);
}

#[gtest]
fn static_singleton_returns_static_reference() {
    let r: &'static ThreadSafe = thread_safe::get_singleton();
    expect_eq!(r.get(), 42);
    expect_eq!(r.non_const_get(), 42);

    let cr: &'static ThreadSafe = thread_safe::get_const_singleton();
    expect_eq!(cr.get(), 99);
    expect_eq!(cr.non_const_get(), 99);
}
