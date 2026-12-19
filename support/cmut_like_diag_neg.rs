// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

//! Must NOT build: a `CMut` isn't a `CMutArg` (C++ may hold other references to its referent, so
//! it doesn't give the exclusive access that a C++ `T&` parameter needs). Checks that the error
//! names the `unsafe` routes (see `CMutArg`'s `#[diagnostic::on_unimplemented]`).

use cref::{CMut, CMutArg};

pub struct Foo(pub u32);

fn take<'a>(x: impl CMutArg<'a, Foo>) -> CMut<'a, Foo> {
    CMutArg::into_cmut(x)
}

pub fn pass_handle(x: CMut<'_, Foo>) {
    let _ = take(x);
}
