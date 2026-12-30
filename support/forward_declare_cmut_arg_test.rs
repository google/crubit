// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

//! The exclusive arguments that `unsafe_define!` lets a forward-declared C++ `T&` parameter take
//! (`impl CMutArg<'a, Fwd>`), and, the other way, what a handle to a forward declaration can be
//! passed for.
#![feature(unsized_const_params, adt_const_params)]
#![allow(incomplete_features)]

use core::marker::PhantomPinned;
use core::pin::Pin;
use cref::{CMut, CMutArg, CRef, CRefArg, Unchecked};
use googletest::{expect_eq, gtest};
use static_assertions::{assert_impl_all, assert_not_impl_any};

pub struct Plain(i32);
forward_declare::unsafe_define!(forward_declare::symbol!("Plain"), crate::Plain);
forward_declare::forward_declare!(pub PlainFwd = forward_declare::symbol!("Plain"));

// Only used in the static assertions below; never constructed.
pub struct Pinned(PhantomPinned);
forward_declare::unsafe_define!(forward_declare::symbol!("Pinned"), crate::Pinned);
forward_declare::forward_declare!(pub PinnedFwd = forward_declare::symbol!("Pinned"));

// Complete to incomplete, for a forward-declared `T&` parameter.
assert_impl_all!(&'static mut Plain: CMutArg<'static, PlainFwd>);
assert_impl_all!(&'static mut Box<Plain>: CMutArg<'static, PlainFwd>);
assert_impl_all!(&'static mut Pin<Box<Plain>>: CMutArg<'static, PlainFwd>);
assert_impl_all!(Pin<&'static mut Plain>: CMutArg<'static, PlainFwd>);
assert_impl_all!(Unchecked<'static, Plain>: CMutArg<'static, PlainFwd>);

assert_impl_all!(Pin<&'static mut Pinned>: CMutArg<'static, PinnedFwd>);
assert_impl_all!(&'static mut Pin<Box<Pinned>>: CMutArg<'static, PinnedFwd>);
assert_not_impl_any!(&'static mut Pinned: CMutArg<'static, PinnedFwd>);
assert_not_impl_any!(&'static mut Box<Pinned>: CMutArg<'static, PinnedFwd>);

assert_not_impl_any!(&'static Plain: CMutArg<'static, PlainFwd>);
assert_not_impl_any!(CMut<'static, Plain>: CMutArg<'static, PlainFwd>);

// A type with lifetimes gets no conversions to its forward declaration: `Incomplete` forgets the
// lifetime, so C++ could store a `View<'short>` into a `View<'long>` (e.g. a `Swap(View&, View&)`).
pub struct View<'a>(core::marker::PhantomData<&'a i32>);
forward_declare::unsafe_define!(forward_declare::symbol!("View"), crate::View<'_>);
forward_declare::forward_declare!(pub ViewFwd = forward_declare::symbol!("View"));
assert_not_impl_any!(&'static mut View<'static>: CMutArg<'static, ViewFwd>);
assert_not_impl_any!(&'static mut Box<View<'static>>: CMutArg<'static, ViewFwd>);
assert_not_impl_any!(&'static mut Pin<Box<View<'static>>>: CMutArg<'static, ViewFwd>);
assert_not_impl_any!(Pin<&'static mut View<'static>>: CMutArg<'static, ViewFwd>);
assert_not_impl_any!(Unchecked<'static, View<'static>>: CMutArg<'static, ViewFwd>);
assert_not_impl_any!(Unchecked<'static, ViewFwd>: CMutArg<'static, View<'static>>);

// Incomplete to complete (`@reverse`): a handle to the forward declaration.
assert_impl_all!(Unchecked<'static, PlainFwd>: CMutArg<'static, Plain>);
assert_impl_all!(CRef<'static, PlainFwd>: CRefArg<'static, Plain>);
assert_impl_all!(CMut<'static, PlainFwd>: CRefArg<'static, Plain>);
assert_not_impl_any!(CMut<'static, PlainFwd>: CMutArg<'static, Plain>);

fn fwd_cmut<'a>(arg: impl CMutArg<'a, PlainFwd>) -> *mut PlainFwd {
    CMut::as_mut_ptr(arg.into_cmut())
}

/// Each form yields a pointer to the same object.
#[gtest]
fn test_complete_to_incomplete_same_address() {
    let mut plain = Plain(1);
    let addr = &raw mut plain as *mut PlainFwd;
    expect_eq!(fwd_cmut(&mut plain), addr);
    expect_eq!(fwd_cmut(Pin::new(&mut plain)), addr);
    let h = CMut::from_ref(&mut plain);
    // SAFETY: nothing else uses `plain` while the handle is passed.
    expect_eq!(fwd_cmut(unsafe { h.unchecked() }), addr);

    let mut boxed = Box::new(Plain(2));
    let addr = &raw mut *boxed as *mut PlainFwd;
    expect_eq!(fwd_cmut(&mut boxed), addr);

    let mut pinned = Box::pin(Plain(3));
    let addr = &raw mut *pinned as *mut PlainFwd;
    expect_eq!(fwd_cmut(&mut pinned), addr);
    expect_eq!(pinned.0, 3);
}

/// A handle to the forward declaration, vouched for with `unchecked`, reaches the complete object.
#[gtest]
fn test_incomplete_to_complete_same_address() {
    fn cmut<'a>(arg: impl CMutArg<'a, Plain>) -> *mut Plain {
        CMut::as_mut_ptr(arg.into_cmut())
    }
    let mut plain = Plain(4);
    let addr = &raw mut plain;
    // SAFETY: `PlainFwd` names the same type as `Plain`.
    let h: CMut<'_, PlainFwd> = unsafe { CMut::from_ptr(addr as *mut PlainFwd) };
    // SAFETY: nothing else uses `plain` while the handle is passed.
    let p = cmut(unsafe { h.unchecked() });
    expect_eq!(p, addr);
    // SAFETY: `p` points to `plain`, which nothing else uses meanwhile.
    unsafe { (*p).0 += 1 };
    expect_eq!(plain.0, 5);
}
