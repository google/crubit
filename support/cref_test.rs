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
// The extra `&` is the point: these pass a reference to a reference.
#[allow(clippy::needless_borrows_for_generic_args)]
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

/// `&mut T` is accepted only if `T: Unpin`: a C++ object of a `!Unpin` type is always pinned, so a
/// `&mut` to one isn't something safe Rust has. `&T`, `Pin<&mut T>` and a `&mut` to a pointer to
/// it still are.
mod cref_arg_mut_requires_unpin {
    use core::pin::Pin;
    use cref::CRefArg;
    use static_assertions::{assert_impl_all, assert_not_impl_any};
    struct NotUnpin(core::marker::PhantomPinned);
    assert_not_impl_any!(&'static mut NotUnpin: CRefArg<'static, NotUnpin>);
    assert_impl_all!(&'static NotUnpin: CRefArg<'static, NotUnpin>);
    assert_impl_all!(Pin<&'static mut NotUnpin>: CRefArg<'static, NotUnpin>);
    assert_impl_all!(&'static mut Pin<&'static mut NotUnpin>: CRefArg<'static, NotUnpin>);
    assert_impl_all!(&'static mut Box<NotUnpin>: CRefArg<'static, NotUnpin>);
    assert_impl_all!(&'static mut i32: CRefArg<'static, i32>);
}

/// A `Pin<&mut T>` can be passed for a `const T&` parameter several times, by value (through
/// `as_mut()`) or by reference, and then mutated through.
#[gtest]
fn test_cref_arg_from_pin_mut_repeatedly() {
    use core::pin::Pin;
    use cref::CRefArg;
    fn ptr<'a>(arg: impl CRefArg<'a, i32>) -> *const i32 {
        arg.into_ptr()
    }
    let mut x = 1;
    let mut p = Pin::new(&mut x);
    // Each pointer is used before the next `as_mut()`, which ends the previous reborrow.
    let a = ptr(p.as_mut());
    // SAFETY: `a` is valid, and nothing mutates `x` while it is read.
    expect_eq!(unsafe { *a }, 1);
    let b = ptr(p.as_mut());
    expect_eq!(a, b);
    // SAFETY: as for `a`.
    expect_eq!(unsafe { *b }, 1);
    *p += 1;
    expect_eq!(unsafe { *ptr(&p) }, 2);
    expect_eq!(unsafe { *ptr(&mut p) }, 2);
    expect_eq!(x, 2);
}

/// A `&` borrow of a Rust-defined `!Unpin` value that was never pinned is accepted for a C++
/// `const T&` parameter. A `CRef` made from it (or returned with its lifetime) doesn't promise that
/// the value stays in place after the borrow ends, which is why `CRef::unchanging`,
/// `CMut::unchanging` and `CMut::unique` ask the caller to know the target is pinned for a type
/// that isn't a C++ class or struct from Crubit bindings. (Generated union bindings aren't
/// available here; a Rust-defined type stands in for them.)
mod cref_arg_accepts_unpinned_rust_value {
    use cref::CRefArg;
    use static_assertions::assert_impl_all;
    struct RustNotUnpin(core::marker::PhantomPinned);
    assert_impl_all!(&'static RustNotUnpin: CRefArg<'static, RustNotUnpin>);
}

/// What a C++ `T&` parameter (`impl CMutArg<'a, T>`) accepts: only arguments that give the call
/// exclusive access, and, for a `!Unpin` `T`, only pinned ones.
mod cmut_arg_accepts {
    use core::pin::Pin;
    use cref::{CMut, CMutArg, CRef, Unchecked};
    use static_assertions::{assert_impl_all, assert_not_impl_any};
    use std::rc::Rc;
    use std::sync::Arc;
    struct NotUnpin(core::marker::PhantomPinned);

    assert_impl_all!(&'static mut i32: CMutArg<'static, i32>);
    assert_impl_all!(Pin<&'static mut i32>: CMutArg<'static, i32>);
    assert_impl_all!(&'static mut Box<i32>: CMutArg<'static, i32>, CMutArg<'static, Box<i32>>);
    assert_impl_all!(&'static mut Pin<Box<i32>>: CMutArg<'static, i32>);
    assert_impl_all!(Unchecked<'static, i32>: CMutArg<'static, i32>);

    assert_impl_all!(Pin<&'static mut NotUnpin>: CMutArg<'static, NotUnpin>);
    assert_impl_all!(&'static mut Pin<Box<NotUnpin>>: CMutArg<'static, NotUnpin>);
    assert_impl_all!(Unchecked<'static, NotUnpin>: CMutArg<'static, NotUnpin>);
    // A `&mut` to a `!Unpin` value would let safe code move it, e.g. with `mem::swap`.
    assert_not_impl_any!(&'static mut NotUnpin: CMutArg<'static, NotUnpin>);
    assert_not_impl_any!(&'static mut Box<NotUnpin>: CMutArg<'static, NotUnpin>);

    // None of these gives exclusive access. A `CMut` needs `unsafe { h.unchecked() }`.
    assert_not_impl_any!(&'static i32: CMutArg<'static, i32>);
    assert_not_impl_any!(CRef<'static, i32>: CMutArg<'static, i32>);
    assert_not_impl_any!(CMut<'static, i32>: CMutArg<'static, i32>);
    assert_not_impl_any!(&'static mut Rc<i32>: CMutArg<'static, i32>);
    assert_not_impl_any!(&'static mut Arc<i32>: CMutArg<'static, i32>);
    assert_not_impl_any!(&'static mut CMut<'static, i32>: CMutArg<'static, i32>);
    assert_not_impl_any!(&'static mut Unchecked<'static, i32>: CMutArg<'static, i32>);

    // Each call needs its own `unsafe { h.unchecked() }`, and a `const T&` parameter takes the
    // handle itself.
    assert_not_impl_any!(Unchecked<'static, i32>: Copy, Clone, cref::CRefArg<'static, i32>);
}

/// Each accepted `CMutArg` form yields a `CMut` to the object itself, which can be written through.
#[gtest]
fn test_cmut_arg_accepted_forms() {
    use core::marker::PhantomPinned;
    use cref::CMutArg;
    fn cmut<'a, T: ?Sized>(arg: impl CMutArg<'a, T>) -> CMut<'a, T> {
        arg.into_cmut()
    }

    let mut x = 1;
    let p = CMut::as_mut_ptr(cmut(&mut x));
    expect_eq!(p, &raw mut x);
    // SAFETY: `p` points to `x`, which nothing else uses meanwhile.
    unsafe { *p += 1 };
    expect_eq!(x, 2);

    let mut b = Box::new(3);
    let p = CMut::as_mut_ptr(cmut::<i32>(&mut b));
    expect_eq!(p, &raw mut *b);
    // SAFETY: as above, for `*b`.
    unsafe { *p += 1 };
    expect_eq!(*b, 4);

    struct NotUnpin {
        value: i32,
        _pin: PhantomPinned,
    }
    let mut pb = Box::pin(NotUnpin { value: 5, _pin: PhantomPinned });
    let addr: *const NotUnpin = &*pb;
    expect_eq!(CMut::as_ptr(cmut(pb.as_mut())), addr);
    expect_eq!(CMut::as_ptr(cmut::<NotUnpin>(&mut pb)), addr);
    expect_eq!(pb.value, 5);

    let mut y = 6;
    let h = CMut::from_ref(&mut y);
    // SAFETY: nothing else uses `y` while the handle is passed.
    let p = CMut::as_mut_ptr(cmut(unsafe { h.unchecked() }));
    expect_eq!(p, CMut::as_mut_ptr(h));
}

/// A C++ callee may write through a `const T&` it was given when the argument gives exclusive
/// access to the `T` (see `CRefArg`'s Safety section), as C++ may after a `const_cast` of a
/// non-const object. Each such argument must hand over a pointer that keeps the `&mut`'s write
/// permission, so that the write is allowed and the caller can use its value afterwards.
///
/// This pins the intent. Whether the write is allowed is checked under Miri (Stacked Borrows and
/// Tree Borrows), where taking the address through a `&T` on the way makes this test fail; an
/// ordinary run only checks the values.
#[gtest]
fn test_cref_arg_exclusive_forms_can_be_written_through() {
    use core::pin::Pin;
    use cref::CRefArg;
    /// Stands in for a C++ function taking `const int&` that writes through `const_cast`.
    fn write_through<'a>(arg: impl CRefArg<'a, i32>, value: i32) {
        let p = arg.into_ptr() as *mut i32;
        // SAFETY: the argument gives exclusive access to the `i32` for the call.
        unsafe { *p = value };
    }

    let mut x = 0;
    write_through(&mut x, 1);
    expect_eq!(x, 1);
    let r = &mut x;
    write_through(&mut *r, 2);
    *r += 1;
    expect_eq!(x, 3);

    let mut b = Box::new(0);
    write_through(&mut b, 1);
    *b += 1;
    expect_eq!(*b, 2);

    let mut pb = Box::pin(0);
    write_through(&mut pb, 1);
    *pb += 1;
    expect_eq!(*pb, 2);

    let mut y = 0;
    let mut r = &mut y;
    write_through(&mut r, 1);
    *r += 1;
    expect_eq!(y, 2);

    let mut z = 0;
    let mut p = Pin::new(&mut z);
    write_through(p.as_mut(), 1);
    *p += 1;
    write_through(&mut p, 5);
    *p += 1;
    expect_eq!(z, 6);
}
