// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

//! Must NOT build: a `&mut Rc<T>` isn't a `CMutArg<T>` (an `Rc` doesn't give exclusive access).
//! Checks that the error says what a non-const `T&` parameter accepts and why (see `CMutArg`'s
//! `#[diagnostic::on_unimplemented]`).

use cref::{CMut, CMutArg};
use std::rc::Rc;

pub struct Foo(pub u32);

fn take<'a>(x: impl CMutArg<'a, Foo>) -> CMut<'a, Foo> {
    CMutArg::into_cmut(x)
}

pub fn pass_rc(x: &mut Rc<Foo>) {
    let _ = take(x);
}
