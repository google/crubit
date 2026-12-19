// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

//! Must NOT build: a `&MutexGuard<T>` isn't a `CRefArg<T>`. Checks that the error says what is
//! accepted and suggests `&*x` (see `CRefArg`'s `#[diagnostic::on_unimplemented]`).

use cref::CRefArg;
use std::sync::Mutex;

pub struct Foo(pub u32);

fn take<'a>(x: impl CRefArg<'a, Foo>) -> *const Foo {
    CRefArg::into_ptr(x)
}

pub fn pass_guard(m: &Mutex<Foo>) -> *const Foo {
    let guard = m.lock().unwrap();
    take(&guard)
}
