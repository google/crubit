// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

//! Must NOT build: a `CMut` made from a `&mut Pin<Box<T>>` with a `!Unpin` `T` gives no way to
//! get a `&mut T`, so the pointee can't be moved out with `mem::swap` (E0277: cannot be unpinned).

use cref::{CMut, CMutArg};
use std::marker::PhantomPinned;
use std::pin::Pin;

pub struct Pinned(PhantomPinned);

fn to_cmut<'a>(x: impl CMutArg<'a, Pinned>) -> CMut<'a, Pinned> {
    CMutArg::into_cmut(x)
}

pub fn swap_pinned(a: &mut Pin<Box<Pinned>>, b: &mut Pin<Box<Pinned>>) {
    let a = to_cmut(a);
    let b = to_cmut(b);
    // SAFETY: (not reached: this must not compile.)
    unsafe { core::mem::swap(CMut::unpin_unique(a), CMut::unpin_unique(b)) }
}
