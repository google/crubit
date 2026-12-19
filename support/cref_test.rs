// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#![deny(improper_ctypes_definitions)]

use core::mem::{align_of, size_of, transmute};
use cref::{CMut, CMutTo, CRef, CRefTo};
use googletest::{expect_eq, expect_true, gtest};

#[gtest]
fn test_basic_usage() {
    fn accept_some_args<T>(_: CRef<'_, T>, _: CMut<'_, T>) {}
    let mut x = 0;
    let cmut = CMut::from_ref(&mut x);
    accept_some_args(CMut::into_const(cmut), cmut);
}

#[gtest]
fn test_macro_arguments() {
    fn accept_some_args<'a, 'b>(a: CRefTo!('a, i32), b: CMutTo!('b, i32)) {
        let _: CRef<'_, i32> = cref::CRefLike::into_cref(a);
        let _: CMut<'_, i32> = cref::CMutLike::into_cmut(b);
    }
    let x = 0;
    let mut y = 0;
    accept_some_args(&x, &mut y);
}

#[gtest]
fn test_pinned_and_cref_into_cref_cmut() {
    struct PinnedValue {
        value: i32,
        _pin: core::marker::PhantomPinned,
    }

    fn accept_pinned<'a, 'b>(
        a: CRefTo!('a, PinnedValue),
        b: CMutTo!('b, PinnedValue),
    ) -> (*const PinnedValue, *mut PinnedValue) {
        let cref_val: CRef<'a, PinnedValue> = cref::CRefLike::into_cref(a);
        let cmut_val: CMut<'b, PinnedValue> = cref::CMutLike::into_cmut(b);
        (CRef::as_ptr(cref_val), CMut::as_mut_ptr(cmut_val))
    }

    let x = core::pin::pin!(PinnedValue { value: 10, _pin: core::marker::PhantomPinned });
    let mut y = core::pin::pin!(PinnedValue { value: 20, _pin: core::marker::PhantomPinned });
    expect_eq!(x.value, 10);
    expect_eq!(y.value, 20);
    let expected_x: *const PinnedValue = &*x;
    let expected_y: *const PinnedValue = &*y;

    let (px, py) = accept_pinned(x.as_ref(), y.as_mut());
    expect_eq!(px, expected_x);
    expect_eq!(py.cast_const(), expected_y);

    let cref_x = CRef::from_pin(x.as_ref());
    let cmut_y = CMut::from_pin(y.as_mut());
    let (px2, py2) = accept_pinned(cref_x, cmut_y);
    expect_eq!(px2, expected_x);
    expect_eq!(py2.cast_const(), expected_y);
}

// `CRef` and `CMut` have the layout of a thin pointer, and so does `Option` of each.
const _: () = {
    assert!(size_of::<CRef<'static, i32>>() == size_of::<*const i32>());
    assert!(align_of::<CRef<'static, i32>>() == align_of::<*const i32>());
    assert!(size_of::<Option<CRef<'static, i32>>>() == size_of::<*const i32>());
    assert!(size_of::<CMut<'static, i32>>() == size_of::<*mut i32>());
    assert!(align_of::<CMut<'static, i32>>() == align_of::<*mut i32>());
    assert!(size_of::<Option<CMut<'static, i32>>>() == size_of::<*mut i32>());
};

/// Fails to compile under `improper_ctypes_definitions` if `CRef` or `CMut` stops
/// being FFI-safe as a nullable pointer.
extern "C" fn ffi_signature(p: Option<CMut<'_, i32>>) -> Option<CRef<'_, i32>> {
    p.map(CMut::into_const)
}

#[gtest]
fn test_option_none_is_all_zero_bytes() {
    const N: usize = size_of::<Option<CRef<'static, i32>>>();
    // SAFETY: The `std::option` docs guarantee that transmuting between
    // `[0u8; size_of::<T>()]` and `Option::<T>::None` is sound, in both directions,
    // for a `#[repr(transparent)]` struct around `NonNull<U>` with `U: Sized`.
    // `CRef<'static, i32>` is such a struct over `NonNull<i32>`, and `N` is its size.
    let none: Option<CRef<'static, i32>> = unsafe { transmute([0u8; N]) };
    assert!(none.is_none());
    // SAFETY: The same guarantee, for `CMut<'static, i32>`, reverse direction.
    let bytes: [u8; N] = unsafe { transmute(None::<CMut<'static, i32>>) };
    expect_eq!(bytes, [0u8; N]);
}

#[gtest]
fn test_ffi_signature_round_trip() {
    let mut x = 7;
    let px: *const i32 = &raw const x;
    let r = ffi_signature(Some(CMut::from_ref(&mut x)));
    expect_eq!(CRef::as_ptr(r.unwrap()), px);
    expect_true!(ffi_signature(None).is_none());
}

#[gtest]
fn test_cref_arg_from_smart_pointers() {
    use cref::CRefArg;
    use std::rc::Rc;
    use std::sync::Arc;
    fn ptr<'a>(arg: impl CRefArg<'a, i32>) -> *const i32 {
        arg.into_ptr()
    }
    let b = Box::new(1);
    let rc = Rc::new(2);
    let arc = Arc::new(3);
    expect_eq!(ptr(&b), &raw const *b);
    expect_eq!(ptr(&rc), &raw const *rc);
    expect_eq!(ptr(&arc), &raw const *arc);
}

#[gtest]
fn test_cref_arg_from_reference_to_reference() {
    use cref::CRefArg;
    fn ptr<'a>(arg: impl CRefArg<'a, i32>) -> *const i32 {
        arg.into_ptr()
    }
    let x = 1;
    let r = &x;
    expect_eq!(ptr(&r), &raw const x);
    let mut y = 2;
    let m = &mut y;
    expect_eq!(ptr(&m), &raw const *m);
    expect_eq!(ptr(&mut &x), &raw const x);
}

/// A plain `&T` is accepted for a `!Unpin` `T` (a C++ class that can't be moved by `memcpy`), as
/// it is for a plain `&T` parameter at head. Requiring `T: Unpin` there would make callers pin
/// first.
#[gtest]
fn test_cref_arg_accepts_reference_to_non_unpin() {
    use cref::CRefArg;
    use std::marker::PhantomPinned;
    struct NotUnpin {
        value: i32,
        _pin: PhantomPinned,
    }
    fn read<'a>(arg: impl CRefArg<'a, NotUnpin>) -> i32 {
        // SAFETY: the pointer is valid for `'a`, and nothing mutates the target meanwhile.
        unsafe { (*arg.into_ptr()).value }
    }
    let x = NotUnpin { value: 5, _pin: PhantomPinned };
    expect_eq!(read(&x), 5);
    let b = Box::new(NotUnpin { value: 6, _pin: PhantomPinned });
    expect_eq!(read(&b), 6);
    let pinned = Box::pin(NotUnpin { value: 7, _pin: PhantomPinned });
    expect_eq!(read(pinned.as_ref()), 7);
}
