// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use cc_std::std::{shared_ptr, NonNull, OptionLike, TryDeref};
use googletest::{expect_eq, expect_false, expect_true, gtest};
use std::marker::PhantomPinned;
use std::rc::Rc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

fn null_shared_ptr<T>() -> shared_ptr<T> {
    // SAFETY: A null pointer with a null control block is a valid empty `shared_ptr`.
    unsafe { shared_ptr::from_raw_parts(core::ptr::null(), core::ptr::null_mut()) }
}

#[gtest]
fn test_layout() {
    // Testing that the layout matches C++ shared_ptr<int32_t>
    expect_eq!(
        core::mem::size_of::<shared_ptr<i32>>(),
        test_helpers::shared_ptr_test::get_shared_ptr_size() as usize
    );
    expect_eq!(
        core::mem::align_of::<shared_ptr<i32>>(),
        test_helpers::shared_ptr_test::get_shared_ptr_alignment() as usize
    );
}

#[gtest]
fn test_polymorphic_destructor() {
    let mut count = 0;
    {
        let _shared_base =
            unsafe { test_helpers::shared_ptr_test::create_virtual_base(&mut count) };
        expect_eq!(core::mem::size_of_val(&_shared_base), 16);
    }
    // After dropping shared_ptr<Base> which points to Derived, count should be 1.
    expect_eq!(count, 1);
}

#[gtest]
fn test_deref() {
    let shared = test_helpers::shared_ptr_test::create_shared_ptr();
    expect_eq!(*shared.try_deref().unwrap(), 1);

    let nn_ref = NonNull::from_ref(&shared).unwrap();
    expect_eq!(**nn_ref, 1);

    let nn = NonNull::new(shared).unwrap();
    let r: &i32 = &nn;
    expect_eq!(*r, 1);
    expect_eq!(*nn, 1);
    expect_eq!(*shared_ptr::try_as_ref(NonNull::as_inner(&nn)).unwrap(), 1);
    let recovered = NonNull::into_inner(nn);
    expect_eq!(*shared_ptr::try_as_ref(&recovered).unwrap(), 1);
}

#[gtest]
fn test_bare_deref() {
    let shared = test_helpers::shared_ptr_test::create_shared_ptr();
    let r: &i32 = &shared;
    expect_eq!(*r, 1);
    expect_eq!(*shared, 1);
}

#[gtest]
#[should_panic(expected = "dereferencing a null shared_ptr")]
fn test_bare_deref_null_panics() {
    // SAFETY: a null pointer with a null control block is the state of a default-constructed
    // `std::shared_ptr`.
    let shared =
        unsafe { shared_ptr::<i32>::from_raw_parts(std::ptr::null(), std::ptr::null_mut()) };
    let _value: i32 = *shared;
}

#[gtest]
fn test_non_null_into() {
    let nn = NonNull::new(test_helpers::shared_ptr_test::create_shared_ptr()).unwrap();
    let r: &shared_ptr<i32> = (&nn).into();
    expect_eq!(*shared_ptr::try_as_ref(r).unwrap(), 1);
    let recovered: shared_ptr<i32> = nn.into();
    expect_eq!(*shared_ptr::try_as_ref(&recovered).unwrap(), 1);
}

/// `shared_ptr` intentionally has no mutable accessor, but [`NonNull::from_mut`] requires only
/// `StableNullness`, so a `&mut shared_ptr` can still be wrapped and then read through.
#[gtest]
fn test_from_mut() {
    let mut shared = test_helpers::shared_ptr_test::create_shared_ptr();
    let nn_mut = NonNull::from_mut(&mut shared).unwrap();
    expect_eq!(**nn_mut, 1);

    let mut null_shared = null_shared_ptr::<core::ffi::c_void>();
    expect_true!(NonNull::from_mut(&mut null_shared).is_none());

    let mut cpp_null_shared = test_helpers::shared_ptr_test::create_shared_ptr_void_ptr();
    expect_true!(cpp_null_shared.as_option_mut().is_none());
}

#[gtest]
fn test_shared_ptr_null_returns_none() {
    let null_shared = null_shared_ptr::<core::ffi::c_void>();
    expect_true!(null_shared.try_deref().is_none());
    expect_true!(NonNull::from_ref(&null_shared).is_none());
    expect_true!(NonNull::new(null_shared).is_none());

    let cpp_null_shared = test_helpers::shared_ptr_test::create_shared_ptr_void_ptr();
    expect_true!(cpp_null_shared.as_option().is_none());
    expect_true!(cpp_null_shared.into_option().is_none());
}

#[gtest]
fn test_as_ptr_and_is_null() {
    let shared = test_helpers::shared_ptr_test::create_shared_ptr();
    expect_false!(shared_ptr::is_null(&shared));
    expect_eq!(unsafe { *shared_ptr::as_ptr(&shared) }, 1);

    let null_shared = null_shared_ptr::<core::ffi::c_void>();
    expect_true!(shared_ptr::is_null(&null_shared));
}

#[gtest]
fn test_release() {
    let mut shared = test_helpers::shared_ptr_test::create_shared_ptr();
    expect_false!(shared_ptr::is_null(&shared));
    let (ptr, cntrl) = shared_ptr::release(&mut shared);
    expect_true!(shared_ptr::is_null(&shared));
    expect_eq!(unsafe { *ptr }, 1);
    // Re-wrap and drop to clean up reference count.
    let _rewrapped = unsafe { shared_ptr::from_raw_parts(ptr, cntrl) };
}

#[gtest]
fn test_into_raw_parts() {
    let shared = test_helpers::shared_ptr_test::create_shared_ptr();
    let (ptr, cntrl) = shared_ptr::into_raw_parts(shared);
    expect_eq!(unsafe { *ptr }, 1);
    // Re-wrap and drop to clean up reference count.
    let _rewrapped = unsafe { shared_ptr::from_raw_parts(ptr, cntrl) };
}

#[gtest]
fn test_const_shared_ptr_created_in_cpp() {
    let shared = test_helpers::shared_ptr_test::create_shared_ptr_const();
    expect_eq!(*shared_ptr::try_as_ref(&shared).unwrap(), 1);
    // Rust ignores const on T, so a shared_ptr<const int> from C++ can be passed
    // to a C++ function taking shared_ptr<int>.
    test_helpers::shared_ptr_test::destroy_shared_ptr(shared);
}

#[gtest]
fn test_non_const_shared_ptr_passed_to_const_param() {
    let shared = test_helpers::shared_ptr_test::create_shared_ptr();
    expect_eq!(*shared_ptr::try_as_ref(&shared).unwrap(), 1);
    // Rust ignores const on T, so a shared_ptr<int> from C++ can be passed
    // to a C++ function taking shared_ptr<const int>.
    test_helpers::shared_ptr_test::destroy_shared_ptr_const(shared);
}

#[gtest]
fn test_const_shared_ptr_passed_to_const_param() {
    let shared = test_helpers::shared_ptr_test::create_shared_ptr_const();
    test_helpers::shared_ptr_test::destroy_shared_ptr_const(shared);
}

#[gtest]
fn test_use_count_null() {
    let null_shared = null_shared_ptr::<core::ffi::c_void>();
    expect_eq!(shared_ptr::use_count(&null_shared), 0);
}

#[gtest]
fn test_use_count() {
    let sp = test_helpers::shared_ptr_test::create_shared_ptr();
    expect_eq!(shared_ptr::use_count(&sp), 1);
    let sp_clone = sp.clone();
    expect_eq!(shared_ptr::use_count(&sp), 2);
    expect_eq!(shared_ptr::use_count(&sp_clone), 2);
    drop(sp_clone);
    expect_eq!(shared_ptr::use_count(&sp), 1);
}

#[gtest]
fn test_new() {
    let sp = shared_ptr::new(42);
    expect_eq!(*shared_ptr::try_as_ref(&sp).unwrap(), 42);
    expect_eq!(shared_ptr::use_count(&sp), 1);

    let sp_clone = sp.clone();
    expect_eq!(shared_ptr::use_count(&sp), 2);
    expect_eq!(shared_ptr::use_count(&sp_clone), 2);
    expect_eq!(*shared_ptr::try_as_ref(&sp_clone).unwrap(), 42);

    drop(sp);
    expect_eq!(shared_ptr::use_count(&sp_clone), 1);
    expect_eq!(*shared_ptr::try_as_ref(&sp_clone).unwrap(), 42);
}

#[gtest]
fn test_new_destroyed_in_cpp() {
    let sp = shared_ptr::new(42);
    let sp_clone = sp.clone();
    expect_eq!(shared_ptr::use_count(&sp_clone), 2);

    test_helpers::shared_ptr_test::destroy_shared_ptr(sp);

    expect_eq!(shared_ptr::use_count(&sp_clone), 1);
    expect_eq!(*shared_ptr::try_as_ref(&sp_clone).unwrap(), 42);
}

struct DropDetector(Arc<AtomicUsize>);

impl Drop for DropDetector {
    fn drop(&mut self) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
}

#[gtest]
fn test_new_custom_drop() {
    let counter = Arc::new(AtomicUsize::new(0));
    {
        let _sp = shared_ptr::new(DropDetector(Arc::clone(&counter)));
        expect_eq!(counter.load(Ordering::SeqCst), 0);
    }
    expect_eq!(counter.load(Ordering::SeqCst), 1);
}

#[gtest]
fn test_new_sole_owner_destroyed_in_cpp() {
    let sp = shared_ptr::new(42);
    test_helpers::shared_ptr_test::destroy_shared_ptr(sp);
}

#[gtest]
fn test_from_box() {
    let b = Box::new(42);
    let sp = shared_ptr::from_box(b);
    expect_eq!(*shared_ptr::try_as_ref(&sp).unwrap(), 42);
    expect_eq!(shared_ptr::use_count(&sp), 1);

    let sp_clone = sp.clone();
    expect_eq!(shared_ptr::use_count(&sp), 2);
    expect_eq!(shared_ptr::use_count(&sp_clone), 2);
    expect_eq!(*shared_ptr::try_as_ref(&sp_clone).unwrap(), 42);

    drop(sp);
    expect_eq!(shared_ptr::use_count(&sp_clone), 1);
    expect_eq!(*shared_ptr::try_as_ref(&sp_clone).unwrap(), 42);
}

#[gtest]
fn test_from_box_destroyed_in_cpp() {
    let b = Box::new(42);
    let sp = shared_ptr::from_box(b);
    let sp_clone = sp.clone();
    expect_eq!(shared_ptr::use_count(&sp_clone), 2);

    test_helpers::shared_ptr_test::destroy_shared_ptr(sp);

    expect_eq!(shared_ptr::use_count(&sp_clone), 1);
    expect_eq!(*shared_ptr::try_as_ref(&sp_clone).unwrap(), 42);
}

#[gtest]
fn test_from_box_custom_drop() {
    let counter = Arc::new(AtomicUsize::new(0));
    {
        let b = Box::new(DropDetector(Arc::clone(&counter)));
        let _sp = shared_ptr::from_box(b);
        expect_eq!(counter.load(Ordering::SeqCst), 0);
    }
    expect_eq!(counter.load(Ordering::SeqCst), 1);
}

#[gtest]
fn test_from_box_sole_owner_destroyed_in_cpp() {
    let b = Box::new(42);
    let sp = shared_ptr::from_box(b);
    test_helpers::shared_ptr_test::destroy_shared_ptr(sp);
}

#[allow(dead_code)]
struct Point {
    x: i32,
    y: i32,
}

#[gtest]
fn test_project() {
    let sp = shared_ptr::new(Point { x: 10, y: 20 });
    let sp_x: shared_ptr<i32> = shared_ptr::project(sp, |p| &p.x);
    expect_eq!(*shared_ptr::try_as_ref(&sp_x).unwrap(), 10);
    expect_eq!(shared_ptr::use_count(&sp_x), 1);
}

#[gtest]
fn test_from_arc() {
    let a = Arc::new(42);
    let sp = shared_ptr::from_arc(a);
    expect_eq!(*shared_ptr::try_as_ref(&sp).unwrap(), 42);
    expect_eq!(shared_ptr::use_count(&sp), 1);

    let sp_clone = sp.clone();
    expect_eq!(shared_ptr::use_count(&sp), 2);
    expect_eq!(shared_ptr::use_count(&sp_clone), 2);
    expect_eq!(*shared_ptr::try_as_ref(&sp_clone).unwrap(), 42);

    drop(sp);
    expect_eq!(shared_ptr::use_count(&sp_clone), 1);
    expect_eq!(*shared_ptr::try_as_ref(&sp_clone).unwrap(), 42);
}

#[gtest]
fn test_from_pinned_box() {
    let b = Box::pin(42);
    let sp = shared_ptr::from_pinned_box(b);
    expect_eq!(*shared_ptr::try_as_ref(&sp).unwrap(), 42);
    expect_eq!(shared_ptr::use_count(&sp), 1);

    let sp_clone = sp.clone();
    expect_eq!(shared_ptr::use_count(&sp), 2);
    expect_eq!(shared_ptr::use_count(&sp_clone), 2);
    expect_eq!(*shared_ptr::try_as_ref(&sp_clone).unwrap(), 42);

    drop(sp);
    expect_eq!(shared_ptr::use_count(&sp_clone), 1);
    expect_eq!(*shared_ptr::try_as_ref(&sp_clone).unwrap(), 42);
}

#[gtest]
fn test_from_pinned_box_destroyed_in_cpp() {
    let b = Box::pin(42);
    let sp = shared_ptr::from_pinned_box(b);
    let sp_clone = sp.clone();
    expect_eq!(shared_ptr::use_count(&sp_clone), 2);

    test_helpers::shared_ptr_test::destroy_shared_ptr(sp);

    expect_eq!(shared_ptr::use_count(&sp_clone), 1);
    expect_eq!(*shared_ptr::try_as_ref(&sp_clone).unwrap(), 42);
}

#[gtest]
fn test_from_pinned_box_custom_drop() {
    let counter = Arc::new(AtomicUsize::new(0));
    {
        let b = Box::pin(DropDetector(Arc::clone(&counter)));
        let _sp = shared_ptr::from_pinned_box(b);
        expect_eq!(counter.load(Ordering::SeqCst), 0);
    }
    expect_eq!(counter.load(Ordering::SeqCst), 1);
}

#[gtest]
fn test_from_pinned_box_sole_owner_destroyed_in_cpp() {
    let b = Box::pin(42);
    let sp = shared_ptr::from_pinned_box(b);
    test_helpers::shared_ptr_test::destroy_shared_ptr(sp);
}

struct NonUnpinType {
    val: i32,
    _pin: core::marker::PhantomPinned,
}

#[gtest]
fn test_from_pinned_box_non_unpin() {
    let b = Box::pin(NonUnpinType { val: 123, _pin: core::marker::PhantomPinned });
    let sp = shared_ptr::from_pinned_box(b);
    expect_eq!(shared_ptr::try_as_ref(&sp).unwrap().val, 123);
    expect_eq!(shared_ptr::use_count(&sp), 1);
}

#[gtest]
fn test_ptr_eq() {
    let sp1 = shared_ptr::new(Point { x: 10, y: 20 });
    let sp1_clone = sp1.clone();
    let sp2 = shared_ptr::new(Point { x: 10, y: 20 });
    let sp1_x: shared_ptr<i32> = shared_ptr::project(sp1.clone(), |p| &p.x);

    // Same control block
    expect_true!(shared_ptr::owner_equal(&sp1, &sp1_clone));
    // Different types sharing the same control block via projection
    expect_true!(shared_ptr::owner_equal(&sp1, &sp1_x));
    expect_true!(shared_ptr::owner_equal(&sp1_clone, &sp1_x));

    // Different allocations
    expect_false!(shared_ptr::owner_equal(&sp1, &sp2));
    expect_false!(shared_ptr::owner_equal(&sp1_x, &sp2));
}

#[gtest]
fn test_from_unique_ptr() {
    let u = test_helpers::shared_ptr_test::create_unique_ptr();
    let sp = shared_ptr::from_unique_ptr(u);
    expect_false!(shared_ptr::is_null(&sp));
    expect_eq!(*shared_ptr::try_as_ref(&sp).unwrap(), 42);
    expect_eq!(shared_ptr::use_count(&sp), 1);

    let sp_clone = sp.clone();
    expect_eq!(shared_ptr::use_count(&sp), 2);
    expect_eq!(shared_ptr::use_count(&sp_clone), 2);
    expect_eq!(*shared_ptr::try_as_ref(&sp_clone).unwrap(), 42);

    drop(sp);
    expect_eq!(shared_ptr::use_count(&sp_clone), 1);
    expect_eq!(*shared_ptr::try_as_ref(&sp_clone).unwrap(), 42);
}

#[gtest]
fn test_from_unique_ptr_null() {
    expect_true!(test_helpers::shared_ptr_test::create_null_unique_ptr().into_option().is_none());
    // SAFETY: `from_raw` accepts a null pointer.
    let u = unsafe { cc_std::std::unique_ptr::<i32>::from_raw(core::ptr::null_mut()) };
    let sp = shared_ptr::from_unique_ptr(u);
    expect_true!(shared_ptr::is_null(&sp));
    expect_eq!(shared_ptr::use_count(&sp), 0);
}

#[gtest]
fn test_from_unique_ptr_destroyed_in_cpp() {
    let u = test_helpers::shared_ptr_test::create_unique_ptr();
    let sp = shared_ptr::from_unique_ptr(u);
    let sp_clone = sp.clone();
    expect_eq!(shared_ptr::use_count(&sp_clone), 2);

    test_helpers::shared_ptr_test::destroy_shared_ptr(sp);

    expect_eq!(shared_ptr::use_count(&sp_clone), 1);
    expect_eq!(*shared_ptr::try_as_ref(&sp_clone).unwrap(), 42);
}

#[gtest]
fn test_from_ptr_and_deleter() {
    let deleted = Arc::new(AtomicUsize::new(0));
    let raw = Box::into_raw(Box::new(42));
    let sp = {
        let deleted = Arc::clone(&deleted);
        // SAFETY: `raw` is a valid pointer from `Box::into_raw`, and the deleter frees it with
        // `Box::from_raw` exactly once.
        unsafe {
            shared_ptr::from_ptr_and_deleter(raw, move |p| {
                drop(Box::from_raw(p));
                deleted.fetch_add(1, Ordering::SeqCst);
            })
        }
    };
    expect_false!(shared_ptr::is_null(&sp));
    expect_eq!(shared_ptr::as_ptr(&sp), raw as *const i32);
    expect_eq!(*shared_ptr::try_as_ref(&sp).unwrap(), 42);
    expect_eq!(shared_ptr::use_count(&sp), 1);

    let sp_clone = sp.clone();
    expect_eq!(shared_ptr::use_count(&sp_clone), 2);
    drop(sp);
    expect_eq!(deleted.load(Ordering::SeqCst), 0);
    drop(sp_clone);
    expect_eq!(deleted.load(Ordering::SeqCst), 1);
}

#[gtest]
fn test_from_ptr_and_deleter_null() {
    // Like C++ `std::shared_ptr<T>(nullptr, deleter)`, this allocates a control block and calls
    // the deleter with a null pointer once the last strong owner is dropped.
    let deleted_null = Arc::new(AtomicUsize::new(0));
    let sp = {
        let deleted_null = Arc::clone(&deleted_null);
        // SAFETY: `ptr` may be null, and the deleter does not dereference it.
        unsafe {
            shared_ptr::from_ptr_and_deleter(core::ptr::null_mut::<i32>(), move |p| {
                if p.is_null() {
                    deleted_null.fetch_add(1, Ordering::SeqCst);
                }
            })
        }
    };
    expect_true!(shared_ptr::is_null(&sp));
    expect_true!(shared_ptr::try_as_ref(&sp).is_none());
    expect_eq!(shared_ptr::use_count(&sp), 1);

    let sp_clone = sp.clone();
    expect_eq!(shared_ptr::use_count(&sp_clone), 2);
    drop(sp);
    expect_eq!(deleted_null.load(Ordering::SeqCst), 0);
    drop(sp_clone);
    expect_eq!(deleted_null.load(Ordering::SeqCst), 1);
}

#[gtest]
fn test_from_virtual_unique_ptr() {
    let mut count = 0;
    {
        let u = unsafe { test_helpers::shared_ptr_test::create_virtual_unique_base(&mut count) };
        let sp = shared_ptr::from_virtual_unique_ptr(u);
        expect_false!(shared_ptr::is_null(&sp));
        expect_eq!(shared_ptr::use_count(&sp), 1);

        let sp_clone = sp.clone();
        expect_eq!(shared_ptr::use_count(&sp), 2);
        expect_eq!(shared_ptr::use_count(&sp_clone), 2);
        drop(sp);
        expect_eq!(shared_ptr::use_count(&sp_clone), 1);
        expect_eq!(count, 0);
    }
    expect_eq!(count, 1);
}

#[gtest]
fn test_from_virtual_unique_ptr_null() {
    expect_true!(test_helpers::shared_ptr_test::create_null_virtual_unique_base()
        .into_option()
        .is_none());
    // SAFETY: `from_raw` accepts a null pointer.
    let u = unsafe {
        cc_std::std::virtual_unique_ptr::<test_helpers::shared_ptr_test::Base>::from_raw(
            core::ptr::null_mut(),
        )
    };
    let sp = shared_ptr::from_virtual_unique_ptr(u);
    expect_true!(shared_ptr::is_null(&sp));
    expect_eq!(shared_ptr::use_count(&sp), 0);
}

#[gtest]
fn test_debug() {
    let sp = shared_ptr::new(42);
    expect_eq!(format!("{sp:?}"), "42");

    #[derive(Debug)]
    #[allow(dead_code)]
    struct Foo {
        a: i32,
    }
    let sp_foo = shared_ptr::new(Foo { a: 123 });
    expect_eq!(format!("{sp_foo:?}"), "Foo { a: 123 }");

    let null_sp = null_shared_ptr::<i32>();
    expect_eq!(format!("{null_sp:?}"), "null");
    expect_eq!(format!("{null_sp:>8?}"), "    null");
    expect_eq!(format!("{null_sp:<8?}"), "null    ");
    expect_eq!(format!("{null_sp:^8?}"), "  null  ");
    expect_eq!(format!("{null_sp:_>8?}"), "____null");
}

#[gtest]
fn test_emplace() {
    let counter = Arc::new(AtomicUsize::new(0));
    let sp: shared_ptr<DropDetector> = shared_ptr::emplace(DropDetector(Arc::clone(&counter)));
    expect_eq!(shared_ptr::use_count(&sp), 1);
    let sp_clone = sp.clone();
    expect_eq!(shared_ptr::use_count(&sp_clone), 2);
    drop(sp);
    expect_eq!(counter.load(Ordering::SeqCst), 0);
    drop(sp_clone);
    expect_eq!(counter.load(Ordering::SeqCst), 1);
}

#[gtest]
fn test_emplace_destroyed_in_cpp() {
    let sp: shared_ptr<i32> = shared_ptr::emplace(42);
    let sp_clone = sp.clone();
    test_helpers::shared_ptr_test::destroy_shared_ptr(sp);
    expect_eq!(shared_ptr::use_count(&sp_clone), 1);
    expect_eq!(*shared_ptr::try_as_ref(&sp_clone).unwrap(), 42);
    test_helpers::shared_ptr_test::destroy_shared_ptr(sp_clone);
}

#[gtest]
fn test_emplace_not_unpin() {
    let sp: shared_ptr<NotUnpin> = shared_ptr::emplace(NotUnpin(42, PhantomPinned));
    expect_eq!(sp.0, 42);
}

#[gtest]
fn test_try_emplace_error() {
    let result = shared_ptr::<i32>::try_emplace(ctor::ctor_error::<i32, _>("error"));
    expect_true!(matches!(result, Err("error")));
}

#[gtest]
#[should_panic(expected = "projection panicked")]
fn test_project_panic_does_not_leak() {
    struct AssertDroppedOnUnwind(Arc<AtomicUsize>);
    impl Drop for AssertDroppedOnUnwind {
        fn drop(&mut self) {
            if self.0.load(Ordering::SeqCst) != 1 {
                panic!("expected projected shared_ptr to drop on unwind");
            }
        }
    }
    let counter = Arc::new(AtomicUsize::new(0));
    let _assert_dropped = AssertDroppedOnUnwind(Arc::clone(&counter));
    let sp = shared_ptr::new(DropDetector(Arc::clone(&counter)));
    let _: shared_ptr<i32> = shared_ptr::project(sp, |_| panic!("projection panicked"));
}

#[gtest]
fn test_project_cross_thread() {
    struct OwnedWithValue {
        value: i32,
        _drop: DropDetector,
    }
    let counter = Arc::new(AtomicUsize::new(0));
    let sp =
        shared_ptr::new(OwnedWithValue { value: 77, _drop: DropDetector(Arc::clone(&counter)) });
    let sp_val: shared_ptr<i32> = shared_ptr::project(sp, |o| &o.value);
    let observed = std::thread::spawn(move || {
        let v = *sp_val;
        drop(sp_val);
        v
    })
    .join()
    .unwrap();
    expect_eq!(observed, 77);
    expect_eq!(counter.load(Ordering::SeqCst), 1);
}

#[gtest]
fn test_from_box_mutated_in_cpp() {
    let sp = shared_ptr::from_box(Box::new(42));
    test_helpers::shared_ptr_test::set_shared_ptr_value(sp.clone(), 99);
    expect_eq!(*sp, 99);
}

#[gtest]
fn test_from_pinned_box_mutated_in_cpp() {
    let sp = shared_ptr::from_pinned_box(Box::pin(42));
    test_helpers::shared_ptr_test::set_shared_ptr_value(sp.clone(), 99);
    expect_eq!(*sp, 99);
}

#[gtest]
fn test_from_box_non_send_and_borrowed() {
    let rc = Rc::new(123);
    let sp_rc = shared_ptr::from_box(Box::new(Rc::clone(&rc)));
    expect_eq!(**sp_rc, 123);
    expect_eq!(Rc::strong_count(&rc), 2);
    drop(sp_rc);
    expect_eq!(Rc::strong_count(&rc), 1);

    let local = 55;
    let sp_ref = shared_ptr::from_pinned_box(Box::pin(&local));
    expect_eq!(**sp_ref, 55);
}

struct SelfReferential {
    value: i32,
    self_ptr: *const i32,
    _pin: PhantomPinned,
}

#[gtest]
fn test_try_emplace_self_referential_not_unpin() {
    // SAFETY: The closure initializes every field of `SelfReferential` in place at `dest`.
    let ctor = unsafe {
        ctor::FnCtor::new(|dest: *mut SelfReferential| {
            let value_ptr = &raw mut (*dest).value;
            value_ptr.write(42);
            (&raw mut (*dest).self_ptr).write(value_ptr.cast_const());
            (&raw mut (*dest)._pin).write(PhantomPinned);
        })
    };
    let sp = shared_ptr::emplace(ctor);
    expect_true!(core::ptr::eq(sp.self_ptr, &raw const sp.value));
    // SAFETY: `self_ptr` points to `sp.value`, which remains pinned in place.
    expect_eq!(unsafe { *sp.self_ptr }, 42);
}

#[gtest]
#[should_panic(expected = "ctor panicked")]
fn test_try_emplace_panic_does_not_drop_uninit() {
    // SAFETY: The closure always panics before initializing `dest`, leaving it uninitialized.
    let ctor = unsafe {
        ctor::FnCtor::new(|_dest: *mut DropDetector| {
            panic!("ctor panicked");
        })
    };
    let _ = shared_ptr::emplace(ctor);
}

struct NotUnpin(i32, PhantomPinned);
