// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#![feature(negative_impls)]

//! Unit tests for the `ctor` crate.

use ctor::{
    copy, ctor, emplace, mov, raw_ctor, recursively_pinned, try_emplace, Assign, Ctor, CtorNew,
    Emplace, FnCtor, ManuallyDropCtor, RecursivelyPinned, RvalueReference, SelfCtor, Slot,
    UnreachableCtor,
};
use googletest::{expect_eq, expect_false, expect_true, gtest};
use std::cell::{Cell, RefCell};
use std::convert::Infallible;
use std::mem::ManuallyDrop;
use std::panic::AssertUnwindSafe;
use std::pin::Pin;
use std::rc::Rc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

#[gtest]
fn test_construct() {
    let x = ctor::construct(u32::ctor_new(()));
    assert_eq!(x, 0);
}

/// Only really need one test for the new super-let syntax, as it uses the same
/// building blocks as the old syntax.
#[gtest]
fn test_emplace_super_let() {
    let x = emplace!(u32::ctor_new(()));
    assert_eq!(*x, 0);
}

#[gtest]
fn test_copy_rust_type() {
    let x: u32 = 42;
    let mut y = Box::emplace(copy(&x));
    assert_eq!(x, 42);
    assert_eq!(*y, 42);

    // Can also mutate:
    let x = 50;
    y.as_mut().assign(&x);
    assert_eq!(x, 50);
    assert_eq!(*y, 50);

    // Can also mutate:
    let x = 100;
    y.as_mut().assign(copy(&x));
    assert_eq!(x, 100);
    assert_eq!(*y, 100);
}

#[gtest]
fn test_copy_smart_ptr() {
    let x = Box::new(42_u32);
    let y = emplace!(copy(x));
    // x is no longer in scope, as it was moved into the Copy.
    assert_eq!(*y, 42);
}

/// Tests that the assigned variables have the correct type.
#[gtest]
fn test_emplace_type() {
    let x: u32 = 42;
    let foo = emplace!(copy(&x));
    let _foo: Pin<&mut u32> = foo; // type checks OK
}

#[gtest]
fn test_emplace_macro() {
    let x: u32 = 42;
    let foo = emplace!(copy(&x));
    assert_eq!(*foo, 42);
}

/// The `Ctor` passed to `emplace!` / `try_emplace!` may borrow temporaries
/// created in the macro argument.
#[gtest]
fn test_emplace_ctor_borrows_temporary() {
    let foo = emplace!(copy(&u32::from(42u8)));
    assert_eq!(*foo, 42);
    let bar: Result<Pin<&mut u32>, String> =
        try_emplace!(copy(&u32::from(43u8)).ctor_make_fallible());
    assert_eq!(*bar.unwrap(), 43);
}

/// `emplace!` and `try_emplace!` can be used in code that forbids `unsafe_code`
/// (and `unused_unsafe`).
#[gtest]
#[forbid(unsafe_code, unused_unsafe)]
fn test_emplace_in_forbid_unsafe_code() {
    let foo = emplace!(u32::ctor_new(()));
    assert_eq!(*foo, 0);
    let bar: Result<Pin<&mut u32>, String> = try_emplace!(u32::ctor_new(()).ctor_make_fallible());
    assert_eq!(*bar.unwrap(), 0);
}

#[gtest]
#[forbid(unused_unsafe)]
fn test_emplace_inside_unsafe_block_forbid_unused_unsafe() {
    unsafe fn unsafe_ctor() -> impl Ctor<Output = u32, Error = Infallible> {
        u32::ctor_new(())
    }
    let foo = unsafe { emplace!(unsafe_ctor()) };
    assert_eq!(*foo, 0);
    let bar: Result<Pin<&mut u32>, String> =
        unsafe { try_emplace!(unsafe_ctor().ctor_make_fallible()) };
    assert_eq!(*bar.unwrap(), 0);
}

#[gtest]
fn test_try_emplace_returns_ok() {
    struct OkCtor;
    impl !SelfCtor for OkCtor {}
    // SAFETY: unconditionally initializes dest.
    unsafe impl Ctor for OkCtor {
        type Output = i32;
        type Error = String;
        unsafe fn ctor(self, dest: *mut Self::Output) -> Result<(), Self::Error> {
            unsafe { dest.write(42) };
            Ok(())
        }
    }

    let x: Result<Pin<&mut i32>, String> = try_emplace!(OkCtor);
    assert_eq!(x, Ok(Pin::new(&mut 42)));
}

#[gtest]
fn test_try_emplace_returns_err() {
    struct ErrCtor;
    impl !SelfCtor for ErrCtor {}
    // SAFETY: unconditionally returns error.
    unsafe impl Ctor for ErrCtor {
        type Output = i32;
        type Error = String;
        unsafe fn ctor(self, _: *mut Self::Output) -> Result<(), Self::Error> {
            Err("fooey".to_string())
        }
    }

    let x: Result<Pin<&mut i32>, String> = try_emplace!(ErrCtor);
    assert_eq!(x, Err("fooey".to_string()));
}

#[gtest]
fn test_emplace_trait() {
    let x: Pin<Box<u32>> = Box::emplace(u32::ctor_new(()));
    assert_eq!(*x, 0);

    let x: Pin<Rc<u32>> = Rc::emplace(u32::ctor_new(()));
    assert_eq!(*x, 0);

    let x: Pin<Arc<u32>> = Arc::emplace(u32::ctor_new(()));
    assert_eq!(*x, 0);
}

#[gtest]
fn test_try_emplace_smart_pointers_no_drop_on_err() {
    struct InitThenErrCtor<'a>(DropCounter<'a>, i32);
    impl !SelfCtor for InitThenErrCtor<'_> {}
    // SAFETY: Always returns `Err`. Leaving the written `DropCounter` un-dropped satisfies
    // `Ctor::ctor`'s drop contract because `DropCounter` is `Unpin`, so `Pin`'s drop guarantee
    // does not apply. Initializing `dest` lets this test observe whether `try_emplace` mistakenly
    // drops `*dest` without triggering UB.
    unsafe impl<'a> Ctor for InitThenErrCtor<'a> {
        type Output = DropCounter<'a>;
        type Error = i32;
        unsafe fn ctor(self, dest: *mut Self::Output) -> Result<(), i32> {
            // SAFETY: `dest`'s write validity, alignment, and uninitialized state are forwarded
            // from `InitThenErrCtor::ctor`'s `Ctor::ctor` `# Safety` preconditions, and
            // `DropCounter` is `Unpin`.
            unsafe { self.0.ctor(dest) }.unwrap();
            Err(self.1)
        }
    }

    let box_drops = Cell::new(0);
    expect_eq!(Box::try_emplace(InitThenErrCtor(DropCounter(&box_drops), 11)).err(), Some(11));
    expect_eq!(box_drops.get(), 0);

    let rc_drops = Cell::new(0);
    expect_eq!(Rc::try_emplace(InitThenErrCtor(DropCounter(&rc_drops), 22)).err(), Some(22));
    expect_eq!(rc_drops.get(), 0);

    let arc_drops = Cell::new(0);
    expect_eq!(Arc::try_emplace(InitThenErrCtor(DropCounter(&arc_drops), 33)).err(), Some(33));
    expect_eq!(arc_drops.get(), 0);
}

#[gtest]
fn test_try_emplace_smart_pointers_no_drop_on_panic() {
    let box_dropped = Mutex::new(false);
    expect_true!(std::panic::catch_unwind(|| {
        let _ = Box::try_emplace(PanicCtor(DropNotify(&box_dropped)));
    })
    .is_err());
    expect_false!(*box_dropped.lock().unwrap());

    let rc_dropped = Mutex::new(false);
    expect_true!(std::panic::catch_unwind(|| {
        let _ = Rc::try_emplace(PanicCtor(DropNotify(&rc_dropped)));
    })
    .is_err());
    expect_false!(*rc_dropped.lock().unwrap());

    let arc_dropped = Mutex::new(false);
    expect_true!(std::panic::catch_unwind(|| {
        let _ = Arc::try_emplace(PanicCtor(DropNotify(&arc_dropped)));
    })
    .is_err());
    expect_false!(*arc_dropped.lock().unwrap());
}

#[gtest]
fn test_emplace_smart_pointers_zst() {
    let b: Pin<Box<()>> = Box::emplace(());
    expect_eq!(*b, ());
    let b_try: Result<Pin<Box<()>>, i32> = Box::try_emplace(().ctor_make_fallible());
    expect_eq!(*b_try.unwrap(), ());

    let r: Pin<Rc<()>> = Rc::emplace(());
    expect_eq!(*r, ());
    let r_try: Result<Pin<Rc<()>>, i32> = Rc::try_emplace(().ctor_make_fallible());
    expect_eq!(*r_try.unwrap(), ());

    let a: Pin<Arc<()>> = Arc::emplace(());
    expect_eq!(*a, ());
    let a_try: Result<Pin<Arc<()>>, i32> = Arc::try_emplace(().ctor_make_fallible());
    expect_eq!(*a_try.unwrap(), ());
}

#[gtest]
fn test_emplace_smart_pointers_alignment_and_not_unpin() {
    use std::marker::PhantomPinned;

    #[repr(align(64))]
    struct AlignedZst64;
    const { assert!(std::mem::size_of::<AlignedZst64>() == 0) };
    const { assert!(std::mem::align_of::<AlignedZst64>() == 64) };

    #[repr(align(64))]
    struct AlignedVal64(u32);
    const { assert!(std::mem::size_of::<AlignedVal64>() == 64) };
    const { assert!(std::mem::align_of::<AlignedVal64>() == 64) };

    struct PinnedVal {
        value: u32,
        _pin: PhantomPinned,
    }

    let bz: Pin<Box<AlignedZst64>> = Box::emplace(AlignedZst64);
    expect_eq!(std::ptr::from_ref(&*bz) as usize % 64, 0);
    let rz: Pin<Rc<AlignedZst64>> = Rc::emplace(AlignedZst64);
    expect_eq!(std::ptr::from_ref(&*rz) as usize % 64, 0);
    let az: Pin<Arc<AlignedZst64>> = Arc::emplace(AlignedZst64);
    expect_eq!(std::ptr::from_ref(&*az) as usize % 64, 0);

    let bv: Pin<Box<AlignedVal64>> = Box::emplace(AlignedVal64(41));
    expect_eq!(std::ptr::from_ref(&*bv) as usize % 64, 0);
    expect_eq!(bv.0, 41);
    let rv: Pin<Rc<AlignedVal64>> = Rc::emplace(AlignedVal64(52));
    expect_eq!(std::ptr::from_ref(&*rv) as usize % 64, 0);
    expect_eq!(rv.0, 52);
    let av: Pin<Arc<AlignedVal64>> = Arc::emplace(AlignedVal64(63));
    expect_eq!(std::ptr::from_ref(&*av) as usize % 64, 0);
    expect_eq!(av.0, 63);

    fn pinned_ctor(
        value: u32,
        observed_addr: &Cell<usize>,
    ) -> impl Ctor<Output = PinnedVal, Error = Infallible> {
        let init = move |dest: *mut PinnedVal| {
            observed_addr.set(dest as usize);
            // SAFETY: `dest` is valid for writes and uninitialized per `FnCtor::new`.
            unsafe {
                dest.write(PinnedVal { value, _pin: PhantomPinned });
            }
        };
        // SAFETY: `init` unconditionally initializes `dest`.
        unsafe { FnCtor::new(init) }
    }

    let box_addr = Cell::new(0);
    let bp = Box::emplace(pinned_ctor(101, &box_addr));
    expect_eq!(bp.value, 101);
    expect_eq!(std::ptr::from_ref(&*bp) as usize, box_addr.get());

    let rc_addr = Cell::new(0);
    let rp = Rc::emplace(pinned_ctor(202, &rc_addr));
    expect_eq!(rp.value, 202);
    expect_eq!(std::ptr::from_ref(&*rp) as usize, rc_addr.get());

    let arc_addr = Cell::new(0);
    let ap = Arc::emplace(pinned_ctor(303, &arc_addr));
    expect_eq!(ap.value, 303);
    expect_eq!(std::ptr::from_ref(&*ap) as usize, arc_addr.get());
}

#[gtest]
fn test_emplace_mut() {
    let x: u32 = 42;
    let mut foo = emplace!(copy(&x));
    assert_eq!(*foo, 42);
    *foo = 0;
    assert_eq!(*foo, 0);
}

#[gtest]
fn test_emplace_multi() {
    let x: u32 = 42;
    let foo = emplace!(copy(&x));
    let bar = emplace!(copy(&*foo));
    assert_eq!(*foo, 42);
    assert_eq!(*bar, 42);
}

#[gtest]
fn test_emplace_type_syntax() {
    let x: u32 = 42;
    let mut foo: Pin<&mut u32> = emplace!(copy(&x));
    let bar: Pin<&mut u32> = emplace!(copy(&x));
    assert_eq!(*foo, 42);
    *foo = 0;
    assert_eq!(*foo, 0);
    assert_eq!(*bar, 42);
}

#[gtest]
fn test_ctor_macro() {
    struct MyStruct {
        x: u32,
        y: u32,
    }
    unsafe impl RecursivelyPinned for MyStruct {
        type CtorInitializedFields = Self;
    }
    let my_struct = emplace!(ctor!(MyStruct { x: 4, y: copy(&2) }));
    assert_eq!(my_struct.x, 4);
    assert_eq!(my_struct.y, 2);

    // test that trailing commas compile:
    #[rustfmt::skip]
    let _ = ctor!(MyStruct {
        x: 0,
        y: 0,
    });
}

#[gtest]
fn test_ctor_macro_generic_struct() {
    struct MyStruct<T> {
        x: T,
        y: T,
    }

    unsafe impl<T> RecursivelyPinned for MyStruct<T> {
        type CtorInitializedFields = Self;
    }

    let my_struct = emplace!(ctor!(MyStruct::<u32> { x: 4, y: 2 }));

    assert_eq!(my_struct.x, 4);
    assert_eq!(my_struct.y, 2);
}

#[gtest]
fn test_ctor_macro_unit_struct() {
    struct MyStruct;
    unsafe impl RecursivelyPinned for MyStruct {
        type CtorInitializedFields = Self;
    }
    let _my_struct = emplace!(ctor!(MyStruct));
    let _my_struct = emplace!(ctor!(MyStruct {}));
}

#[gtest]
fn test_ctor_macro_named_tuple_struct() {
    struct MyStruct(u32, u32);
    unsafe impl RecursivelyPinned for MyStruct {
        type CtorInitializedFields = Self;
    }
    let my_struct = emplace!(ctor!(MyStruct { 0: 4, 1: copy(&2) }));
    assert_eq!(my_struct.0, 4);
    assert_eq!(my_struct.1, 2);
}

#[gtest]
fn test_ctor_macro_tuple_struct() {
    struct MyStruct(u32, u32);
    unsafe impl RecursivelyPinned for MyStruct {
        type CtorInitializedFields = Self;
    }
    let my_struct = emplace!(ctor!(MyStruct(4, copy(&2))));
    assert_eq!(my_struct.0, 4);
    assert_eq!(my_struct.1, 2);
}

#[gtest]
fn test_ctor_macro_manuallydrop_struct() {
    struct MyStruct {
        /// Invariant: must be initialized before drop.
        x: ManuallyDrop<Vec<u32>>,
        y: u64,
    }
    impl Drop for MyStruct {
        fn drop(&mut self) {
            // Don't leak memory, it breaks tests. :)
            // SAFETY: x is initialized before drop, below.
            unsafe { ManuallyDrop::drop(&mut self.x) }
        }
    }

    unsafe impl RecursivelyPinned for MyStruct {
        type CtorInitializedFields = Self;
    }
    let my_struct = emplace!(ctor!(MyStruct { x: ManuallyDropCtor::new(vec![42]), y: 0 }));
    assert_eq!(&*my_struct.x, &vec![42]);
    assert_eq!(my_struct.y, 0);
}

#[gtest]
fn test_ctor_macro_union() {
    union MyUnion {
        x: ManuallyDrop<Vec<u32>>,
        y: u64,
    }
    unsafe impl RecursivelyPinned for MyUnion {
        type CtorInitializedFields = Self;
    }
    let mut my_union = emplace!(ctor!(MyUnion { x: ManuallyDropCtor::new(vec![42]) }));
    assert_eq!(unsafe { &*my_union.x }, &vec![42]);

    // And now write to the union.

    // First, should drop myunion.x.
    unsafe { ManuallyDrop::drop(&mut Pin::into_inner_unchecked(my_union.as_mut()).x) }
    // Second, we can overwrite.
    unsafe {
        ctor::reconstruct(my_union.as_mut(), ctor!(MyUnion { y: 24 }));
    }
    assert_eq!(unsafe { my_union.y }, 24);
}

#[gtest]
fn test_ctor_macro_nested_struct() {
    mod nested {
        pub struct MyStruct {
            pub x: u32,
            pub y: u32,
        }
        unsafe impl crate::RecursivelyPinned for MyStruct {
            type CtorInitializedFields = Self;
        }
    }
    let my_struct = emplace!(ctor!(nested::MyStruct { x: 4, y: copy(&2) }));
    assert_eq!(my_struct.x, 4);
    assert_eq!(my_struct.y, 2);
}

#[gtest]
fn test_ctor_macro_nested_tuple_struct() {
    mod nested {
        pub struct MyStruct(pub u32, pub u32);
        unsafe impl crate::RecursivelyPinned for MyStruct {
            type CtorInitializedFields = Self;
        }
    }
    let my_struct = emplace!(ctor!(nested::MyStruct(4, copy(&2))));
    assert_eq!(my_struct.0, 4);
    assert_eq!(my_struct.1, 2);
}

/// Test that the ctor macro safety check doesn't rely on the struct not
/// implementing Drop.
#[gtest]
fn test_ctor_macro_drop_struct() {
    struct MyStruct {
        x: String,
    }
    unsafe impl RecursivelyPinned for MyStruct {
        type CtorInitializedFields = Self;
    }
    impl Drop for MyStruct {
        fn drop(&mut self) {}
    }

    let _my_struct = emplace!(ctor!(MyStruct { x: "".to_string() }));
}

/// Struct which sets a bool to true when dropped.
///
/// We use Mutex so as to allow for mutating state in a way Rust believes is
/// unwind-safe.
struct DropNotify<'a>(&'a Mutex<bool>);

impl Drop for DropNotify<'_> {
    fn drop(&mut self) {
        *self.0.lock().unwrap() = true;
    }
}

/// Ctor which constructs a DropNotify but panics before completing
/// construction.
///
/// This can be used to test both that a drop occurs (for e.g. previously
/// constructed DropNotify objects), as well as that one does not:
/// because it in fact does fully initialize the thing it is meant to
/// construct, it is not UB to then call drop on it -- even though it would
/// be UB for almost any other Ctor.
#[must_use]
struct PanicCtor<'a>(DropNotify<'a>);

// SAFETY: unconditionally initializes dest.
unsafe impl<'a> Ctor for PanicCtor<'a> {
    type Output = DropNotify<'a>;
    type Error = Infallible;
    unsafe fn ctor(self, dest: *mut Self::Output) -> Result<(), Infallible> {
        unsafe { self.0.ctor(dest) }?;
        panic!();
    }
}

impl !SelfCtor for PanicCtor<'_> {}

/// Tests that drop() is called when the Ctor doesn't panic.
#[gtest]
fn test_emplace_drop() {
    let is_dropped = Mutex::new(false);
    {
        let _my_drop_notify = emplace!(DropNotify(&is_dropped));
    }
    assert!(*is_dropped.lock().unwrap());
}

/// Tests that when a panic occurs during emplace!{}, the uninitialized
/// value is not dropped.
#[gtest]
fn test_emplace_no_drop_on_panic() {
    let is_dropped = Mutex::new(false);
    let panic_result = std::panic::catch_unwind(|| {
        let _my_drop_notify = emplace!(PanicCtor(DropNotify(&is_dropped)));
    });
    assert!(panic_result.is_err());
    assert!(!*is_dropped.lock().unwrap());
}

/// Tests that when the value's `Drop` panics during `Slot::clear`, the value is
/// not dropped a second time when the `Slot` itself is dropped during unwinding.
#[gtest]
fn test_slot_clear_no_double_drop_on_panic() {
    /// Counts drops, and panics on the first one.
    struct PanicOnFirstDrop<'a>(&'a AtomicUsize);
    impl Drop for PanicOnFirstDrop<'_> {
        fn drop(&mut self) {
            if self.0.fetch_add(1, Ordering::SeqCst) == 0 {
                panic!("PanicOnFirstDrop");
            }
        }
    }

    let drop_count = AtomicUsize::new(0);
    let panic_result = std::panic::catch_unwind(|| {
        let mut slot = emplace!(Slot::new(PanicOnFirstDrop(&drop_count)));
        slot.as_mut().clear();
    });
    assert!(panic_result.is_err());
    assert_eq!(drop_count.load(Ordering::SeqCst), 1);
}

/// Tests that when a panic occurs during initialization of a struct with
/// ctor!, the initialized fields are dropped, and the uninitialized
/// fields are not.
#[gtest]
fn test_ctor_macro_drop() {
    struct MyStruct<'a> {
        x: DropNotify<'a>,
        y: DropNotify<'a>,
    }
    unsafe impl RecursivelyPinned for MyStruct<'_> {
        type CtorInitializedFields = Self;
    }

    let x_dropped = Mutex::new(false);
    let y_dropped = Mutex::new(false);
    let panic_result = std::panic::catch_unwind(|| {
        let _my_struct = emplace!(ctor!(MyStruct {
            x: DropNotify(&x_dropped),
            y: PanicCtor(DropNotify(&y_dropped))
        }));
    });
    assert!(panic_result.is_err());
    assert!(*x_dropped.lock().unwrap());
    assert!(!*y_dropped.lock().unwrap());
}

#[gtest]
fn test_ctor_initialized_fields_struct() {
    pub struct CtorOnly {
        pub field: i32,
        _must_construct_using_ctor: [(); 0],
    }

    pub struct CtorOnlyPubFields {
        #[allow(unused)]
        pub field: i32,
    }

    unsafe impl RecursivelyPinned for CtorOnly {
        type CtorInitializedFields = CtorOnlyPubFields;
    }

    // Fails to compile: did not specify _must_construct_using_ctor, and cannot
    // (outside this crate) because it is private
    // let x = CtorOnly {field: 3};

    let x = emplace!(ctor!(CtorOnly { field: 3 }));
    assert_eq!(x.field, 3);
}

#[gtest]
fn ctor_initialized_fields_tuple_struct() {
    pub struct CtorOnly(pub i32, [(); 0]);
    pub struct CtorOnlyPubFields(#[allow(unused)] i32);

    unsafe impl RecursivelyPinned for CtorOnly {
        type CtorInitializedFields = CtorOnlyPubFields;
    }

    // Fails to compile: did not specify field 1, and cannot (outside this crate)
    // because it is private
    // let x = CtorOnly(3);

    let x = emplace!(ctor!(CtorOnly(3)));
    assert_eq!(x.0, 3);
}

/// logs calls to the constructors, drop.
struct DropCtorLogger<'a> {
    log: &'a RefCell<Vec<&'static str>>,
}

impl Drop for DropCtorLogger<'_> {
    fn drop(&mut self) {
        self.log.borrow_mut().push("drop");
    }
}

struct LoggingCtor<'a> {
    log: &'a RefCell<Vec<&'static str>>,
    ctor_message: &'static str,
}

// SAFETY: unconditionally initializes dest.
unsafe impl<'a> Ctor for LoggingCtor<'a> {
    type Output = DropCtorLogger<'a>;
    type Error = Infallible;
    unsafe fn ctor(self, dest: *mut Self::Output) -> Result<(), Infallible> {
        self.log.borrow_mut().push(self.ctor_message);
        unsafe { dest.write(DropCtorLogger { log: self.log }) };
        Ok(())
    }
}
impl !SelfCtor for LoggingCtor<'_> {}

impl<'a> CtorNew<&DropCtorLogger<'a>> for DropCtorLogger<'a> {
    type CtorType = LoggingCtor<'a>;
    type Error = Infallible;
    fn ctor_new(src: &DropCtorLogger<'a>) -> Self::CtorType {
        LoggingCtor { log: &src.log, ctor_message: "copy ctor" }
    }
}

impl<'a> CtorNew<RvalueReference<'_, DropCtorLogger<'a>>> for DropCtorLogger<'a> {
    type CtorType = LoggingCtor<'a>;
    type Error = Infallible;
    fn ctor_new(src: RvalueReference<'_, DropCtorLogger<'a>>) -> Self::CtorType {
        LoggingCtor { log: &src.0.log, ctor_message: "move ctor" }
    }
}

/// Tests the ctor/drop order for copy-constructible Unpin types: ctor comes
/// before drop.
#[gtest]
fn test_copy_ctor_drop_order() {
    let log = RefCell::new(vec![]);
    let log = &log;

    let notify_tester = emplace!(DropCtorLogger { log });
    let new_value = emplace!(DropCtorLogger { log });
    notify_tester.assign(&*new_value);
    assert_eq!(*log.borrow(), vec!["copy ctor", "drop"]);
}

/// Tests the ctor/drop order for move-constructible Unpin types: ctor comes
/// before drop.
#[gtest]
fn test_move_ctor_drop_order() {
    let log = RefCell::new(vec![]);
    let log = &log;

    let notify_tester = emplace!(DropCtorLogger { log });
    let mut new_value = emplace!(DropCtorLogger { log });
    notify_tester.assign(mov!(new_value));
    assert_eq!(*log.borrow(), vec!["move ctor", "drop"]);
}

fn takes_rvalue_reference<T>(_: RvalueReference<T>) {}
/// Non-obvious fact: you can mov() an owned reference type! Moving anything
/// also performs a rust move, but the resulting rvalue reference is
/// still valid for a temporary's lifetime.
#[gtest]
fn test_mov_box() {
    struct S;
    let mut x: Pin<Box<S>> = Box::pin(S);
    takes_rvalue_reference(mov!(x));
    // let _x = x; // fails to compile: x is moved!
}

#[gtest]
fn test_mov_mut_ref_to_unpin() {
    takes_rvalue_reference(mov!(&mut 1));
}

#[gtest]
fn test_mov_pinned_mut_ref() {
    let x = &mut 2;
    let mut pinned_mut_ref = Pin::new(x);
    takes_rvalue_reference(mov!(pinned_mut_ref));
}

#[gtest]
fn test_ctor_then() {
    let x = emplace!(40.ctor_then(|mut y| {
        *y += 2;
        Ok(())
    }));
    assert_eq!(*x, 42);
}

/// Counts how many times it has been dropped.
struct DropCounter<'a>(&'a Cell<usize>);

impl Drop for DropCounter<'_> {
    fn drop(&mut self) {
        self.0.set(self.0.get() + 1);
    }
}

/// Tests that the value is dropped exactly once, at the end of its scope, if `f` succeeds.
#[gtest]
fn test_ctor_then_ok_drops_once() {
    let drops = Cell::new(0);
    {
        let _x = emplace!(DropCounter(&drops).ctor_then(|_| Ok(())));
        assert_eq!(drops.get(), 0);
    }
    assert_eq!(drops.get(), 1);
}

/// Tests that the value is dropped if `f` returns an error, as the caller treats the destination
/// as uninitialized (b/573618152).
#[gtest]
fn test_ctor_then_err_drops() {
    let drops = Cell::new(0);
    {
        let res: Result<Pin<&mut DropCounter>, i32> =
            try_emplace!(DropCounter(&drops).ctor_make_fallible().ctor_then(|_| Err(15)));
        assert_eq!(res.err(), Some(15));
        assert_eq!(drops.get(), 1);
    }
    assert_eq!(drops.get(), 1);
}

/// Tests that the value is dropped if `f` panics, as the caller treats the destination as
/// uninitialized (b/573618152).
#[gtest]
fn test_ctor_then_panic_drops() {
    let drops = Cell::new(0);
    let panic_result = std::panic::catch_unwind(AssertUnwindSafe(|| {
        let _x = emplace!(DropCounter(&drops).ctor_then(|_| panic!("ctor_then panic")));
    }));
    assert!(panic_result.is_err());
    assert_eq!(drops.get(), 1);
}

#[gtest]
fn test_ctor_map_err_on_ok_not_called() {
    let r: Result<Pin<&mut i32>, ()> = try_emplace!(40.ctor_map_err(|_| panic!()));
    assert_eq!(r, Ok(Pin::new(&mut 40)));
}

#[gtest]
fn test_ctor_map_err_on_err_transforms_error() {
    let res: Result<Pin<&mut i32>, String> = try_emplace!(10
        .ctor_make_fallible()
        .ctor_then(|_| Err(15))
        .ctor_map_err(|e| format!("oops: {e}")));
    assert_eq!(res, Err("oops: 15".to_string()));
}

#[gtest]
fn test_ctor_or_else_on_ok_not_called() {
    Box::emplace(10.ctor_or_else(|_| -> i32 { panic!() }));
}

#[gtest]
fn test_ctor_or_else_on_err_can_recover_value() {
    let res: Pin<Box<i32>> =
        Box::emplace(10.ctor_make_fallible().ctor_then(|_| Err(15)).ctor_or_else(|_| 22));
    assert_eq!(res, Box::pin(22));
}

/// Test that a slot can be created in a temporary.
#[gtest]
fn test_slot_temporary() {
    assert_eq!(*emplace!(Slot::new(42)).as_opt().unwrap(), 42);
}

/// Test that a slot can be created in a local.
#[gtest]
fn test_slot_local() {
    let slot = emplace!(Slot::new(42));
    assert_eq!(*slot.as_opt().unwrap(), 42);
}

/// Shows the use of Slot to implement a "slotted return value", similar to
/// moveit.
#[gtest]
fn test_slotted_return_value() {
    // TODO(jeanpierreda): delete this, use doctests when doctests work.
    fn foo(slot: Pin<&mut Slot<u32>>) -> Pin<&mut u32> {
        slot.replace(42)
    }

    let slot = emplace!(Slot::uninit());
    let rv = foo(slot);
    assert_eq!(*rv, 42);
}

/// Shows the use of Slot to implement output parameters.
#[gtest]
fn test_slotted_output_parameter() {
    // TODO(jeanpierreda): delete this, use doctests when doctests work.
    fn foo(slot: Pin<&mut Slot<u32>>) {
        slot.replace(42);
    }

    let mut slot = emplace!(Slot::uninit());
    foo(slot.as_mut());
    assert_eq!(*slot.as_opt().unwrap(), 42);
}

#[gtest]
fn test_ctor_trait_captures() {
    fn adder<'a, 'b>(
        x: &'a i32,
        y: &'b i32,
    ) -> impl Ctor<Output = i32, Error = Infallible> + use<'a, 'b> {
        let init = |dest: *mut i32| {
            // SAFETY: dest is valid and uninitialized.
            unsafe {
                dest.write(*x + *y);
            }
        };
        // SAFETY: unconditionally initializes dest.
        unsafe { FnCtor::new(init) }
    }

    let sum = emplace!(adder(&40, &2));
    assert_eq!(*sum, 42);
}

/// You should be able to at least _spell_ a `Ctor` for a !Sized type.
#[gtest]
fn test_ctor_dst() {
    pub fn _foo() -> impl Ctor<Output = [i32], Error = Infallible> {
        panic!("can't actually implement this for slices");
        #[allow(unreachable_code)]
        UnreachableCtor::new()
    }
}

/// raw_ctor allows use for arbitrary struct types, just be careful! It pins!
#[gtest]
fn test_raw_ctor() {
    struct MyStruct {
        x: i32,
    }
    let x = emplace!(unsafe { raw_ctor!(MyStruct { x: 42 }) }).x;
    assert_eq!(x, 42);
}

#[gtest]
fn test_raw_ctor_partial_init() {
    struct MyStruct {
        x: i32,
        _y: (),
    }
    #[allow(dead_code)]
    struct MyStructCtorFields {
        x: i32,
    }
    let x = emplace!(unsafe {
        raw_ctor!(
            #[fields = MyStructCtorFields]
            MyStruct { x: 42 }
        )
    })
    .x;
    assert_eq!(x, 42);
}

#[gtest]
fn test_move_params() {
    // If MyRustStruct is Copy, then a closure using it by value will only borrow it
    // by reference, unless it is a `move` closure. This test checks that it does
    // in fact capture it by value.
    #[derive(Copy, Clone)]
    struct MyRustStruct(i32);

    #[recursively_pinned]
    struct Composite(MyRustStruct);

    // fn returns_ctor(rust: MyRustStruct) -> Ctor![Composite] {
    fn returns_ctor(rust: MyRustStruct) -> impl Ctor<Output = Composite, Error = Infallible> {
        ctor!(Composite(rust))
    }

    let composite = emplace!(returns_ctor(MyRustStruct(42)));
    assert_eq!(composite.0 .0, 42);
}

#[gtest]
fn test_ctor_macro_generic_tuple_struct() {
    #[recursively_pinned]
    struct MyStruct<T>(T);
    let my_struct = emplace!(ctor!(MyStruct::<u32>(42)));
    assert_eq!(my_struct.0, 42);
}

// Test workaround for types that do not implement `SelfCtor` (e.g. unconstrained generics).
#[gtest]
fn test_self_ctor_workaround() {
    fn construct_generic<T>(x: T) -> T
    where
        T: Unpin,
    {
        ctor::construct(ctor::RustMoveCtor::new(x))
    }
    assert_eq!(construct_generic(42), 42);
}

// Regression test for b/491021357: references, raw pointers, `NonNull`, `Box`, `Rc`, and `Arc`
// implement `SelfCtor` unconditionally (while `PhantomData` remains transparent to `SelfCtor`).
#[gtest]
fn test_self_ctor_pointers_and_dyn_trait() {
    use std::alloc::{AllocError, Allocator, Layout};
    use std::any::Any;
    use std::collections::HashMap;
    use std::marker::PhantomData;
    use std::mem::MaybeUninit;
    use std::ops::Deref;
    use std::ptr::NonNull;
    use std::sync::atomic::AtomicPtr;

    struct DummyAlloc;
    // SAFETY: delegates to `std::alloc::System`, upholding all `Allocator` invariants.
    unsafe impl Allocator for DummyAlloc {
        fn allocate(&self, layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
            std::alloc::System.allocate(layout)
        }
        unsafe fn deallocate(&self, ptr: NonNull<u8>, layout: Layout) {
            // SAFETY: forwarded from caller with matching allocator (`System`).
            unsafe { std::alloc::System.deallocate(ptr, layout) }
        }
    }

    // Mirrors `DynTask` -> `JoinableHandle<RawTask<..., dyn Trait>>` -> `Pin<Irc<...>>` ->
    // `NonNull<...>` from b/491021357.
    struct CustomSmartPtr<T: ?Sized>(NonNull<T>);
    impl<T: ?Sized> Deref for CustomSmartPtr<T> {
        type Target = T;
        fn deref(&self) -> &Self::Target {
            // SAFETY: only used with valid stack references in this test.
            unsafe { self.0.as_ref() }
        }
    }

    #[recursively_pinned]
    struct PinnedWithDyn<'a> {
        boxed: Box<dyn Any>,
        boxed_custom_alloc: Box<dyn Any, DummyAlloc>,
        rc: Rc<dyn Any>,
        rc_weak: std::rc::Weak<dyn Any>,
        arc: Arc<dyn Any + Send + Sync>,
        arc_weak: std::sync::Weak<dyn Any + Send + Sync>,
        shared_ref: &'a dyn Any,
        mut_ref: &'a mut dyn Any,
        const_ptr: *const dyn Any,
        mut_ptr: *mut dyn Any,
        non_null: NonNull<dyn Any>,
        maybe_uninit_custom_handle: MaybeUninit<Pin<CustomSmartPtr<dyn Any + Send>>>,
        map: HashMap<String, Pin<Box<dyn Any>>>,
    }

    let val: i32 = 1;
    let mut val_mut: i32 = 2;
    let mut raw_val: i32 = 3;
    let mut nn_val: i32 = 4;
    let rc: Rc<dyn Any> = Rc::new(10i32);
    let rc_weak = Rc::downgrade(&rc);
    let arc: Arc<dyn Any + Send + Sync> = Arc::new(20i32);
    let arc_weak = Arc::downgrade(&arc);
    let non_null: NonNull<dyn Any> = NonNull::from(&mut nn_val);
    let mut send_val: i32 = 5;
    let send_handle: CustomSmartPtr<dyn Any + Send> = CustomSmartPtr(NonNull::from(&mut send_val));

    let pinned = emplace!(ctor!(PinnedWithDyn {
        boxed: Box::new(42i32) as Box<dyn Any>,
        boxed_custom_alloc: Box::new_in(99i32, DummyAlloc) as Box<dyn Any, DummyAlloc>,
        rc: rc,
        rc_weak: rc_weak,
        arc: arc,
        arc_weak: arc_weak,
        shared_ref: &val as &dyn Any,
        mut_ref: &mut val_mut as &mut dyn Any,
        const_ptr: &raw_val as *const dyn Any,
        mut_ptr: &mut raw_val as *mut dyn Any,
        non_null: non_null,
        maybe_uninit_custom_handle: MaybeUninit::new(
            // SAFETY: `send_val` is pinned for the lifetime of this test.
            unsafe { Pin::new_unchecked(send_handle) },
        ),
        map: HashMap::new(),
    }));
    assert_eq!(*pinned.boxed.downcast_ref::<i32>().unwrap(), 42);
    assert_eq!(*pinned.boxed_custom_alloc.downcast_ref::<i32>().unwrap(), 99);
    assert_eq!(*pinned.rc.downcast_ref::<i32>().unwrap(), 10);
    assert_eq!(*pinned.arc.downcast_ref::<i32>().unwrap(), 20);
    assert_eq!(*pinned.shared_ref.downcast_ref::<i32>().unwrap(), 1);
    assert_eq!(*pinned.mut_ref.downcast_ref::<i32>().unwrap(), 2);

    fn assert_self_ctor<X: SelfCtor>() {}

    struct NotSelfCtor;
    impl !SelfCtor for NotSelfCtor {}

    fn check_generic_indirections<T: ?Sized, U>() {
        assert_self_ctor::<&T>();
        assert_self_ctor::<&mut T>();
        assert_self_ctor::<*const T>();
        assert_self_ctor::<*mut T>();
        assert_self_ctor::<NonNull<T>>();
        assert_self_ctor::<Box<T>>();
        assert_self_ctor::<Box<T, DummyAlloc>>();
        assert_self_ctor::<Rc<T>>();
        assert_self_ctor::<std::rc::Weak<T>>();
        assert_self_ctor::<Arc<T>>();
        assert_self_ctor::<std::sync::Weak<T>>();
        assert_self_ctor::<Pin<&mut T>>();
        assert_self_ctor::<Pin<Box<T>>>();
        assert_self_ctor::<AtomicPtr<U>>();
        assert_self_ctor::<Vec<Box<T>>>();
    }

    check_generic_indirections::<dyn Any, i32>();
    check_generic_indirections::<NotSelfCtor, NotSelfCtor>();

    // `PhantomData<T>` stays transparent to `SelfCtor`: it implements `SelfCtor` iff `T` does.
    trait IsSelfCtorFallback {
        const VALUE: bool = false;
    }
    impl<T: ?Sized> IsSelfCtorFallback for T {}
    struct IsSelfCtor<T: ?Sized>(PhantomData<T>);
    impl<T: ?Sized + SelfCtor> IsSelfCtor<T> {
        const VALUE: bool = true;
    }
    const { assert!(IsSelfCtor::<PhantomData<i32>>::VALUE) };
    const { assert!(!IsSelfCtor::<PhantomData<NotSelfCtor>>::VALUE) };
    const { assert!(!IsSelfCtor::<PhantomData<dyn Any>>::VALUE) };
}
