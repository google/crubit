// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#![feature(negative_impls)]

//! Unit tests for the `ctor` crate.

use ctor::macro_internal::RustMoveRefCtor;
use ctor::{
    copy, ctor, emplace, mov, move_ctor, raw_ctor, recursively_pinned, try_emplace, Assign, Ctor,
    CtorNew, Emplace, FnCtor, ManuallyDropCtor, RecursivelyPinned, RustMoveCtor, RvalueReference,
    SelfCtor, Slot, UnreachableCtor,
};
use googletest::matchers::contains_substring;
use googletest::{expect_death, expect_eq, expect_true, gtest};
use std::cell::{Cell, RefCell};
use std::convert::Infallible;
use std::marker::PhantomPinned;
use std::mem::ManuallyDrop;
use std::ops::Deref;
use std::panic::AssertUnwindSafe;
use std::pin::Pin;
use std::rc::Rc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

#[gtest]
fn test_construct() {
    let x = ctor::construct(u32::ctor_new(()));
    expect_eq!(x, 0);
}

/// Only really need one test for the new super-let syntax, as it uses the same
/// building blocks as the old syntax.
#[gtest]
fn test_emplace_super_let() {
    let x = emplace!(u32::ctor_new(()));
    expect_eq!(*x, 0);
}

#[gtest]
fn test_copy_rust_type() {
    let x: u32 = 42;
    let mut y = Box::emplace(copy(&x));
    expect_eq!(x, 42);
    expect_eq!(*y, 42);

    // Can also mutate:
    let x = 50;
    y.as_mut().assign(&x);
    expect_eq!(x, 50);
    expect_eq!(*y, 50);

    // Can also mutate:
    let x = 100;
    y.as_mut().assign(copy(&x));
    expect_eq!(x, 100);
    expect_eq!(*y, 100);
}

#[gtest]
fn test_copy_smart_ptr() {
    let x = Box::new(42_u32);
    let y = emplace!(copy(x));
    // x is no longer in scope, as it was moved into the Copy.
    expect_eq!(*y, 42);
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
    expect_eq!(*foo, 42);
}

/// The `Ctor` passed to `emplace!` / `try_emplace!` may borrow temporaries
/// created in the macro argument.
#[gtest]
fn test_emplace_ctor_borrows_temporary() {
    let foo = emplace!(copy(&u32::from(42u8)));
    assert_eq!(*foo, 42);
    let bar: Result<Pin<&mut u32>, String> =
        try_emplace!(copy(&u32::from(43u8)).ctor_make_fallible());
    expect_eq!(*bar.unwrap(), 43);
}

/// `emplace!` and `try_emplace!` can be used in code that forbids `unsafe_code`
/// (and `unused_unsafe`).
#[gtest]
#[forbid(unsafe_code, unused_unsafe)]
fn test_emplace_in_forbid_unsafe_code() {
    let foo = emplace!(u32::ctor_new(()));
    assert_eq!(*foo, 0);
    let bar: Result<Pin<&mut u32>, String> = try_emplace!(u32::ctor_new(()).ctor_make_fallible());
    expect_eq!(*bar.unwrap(), 0);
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
    expect_eq!(*bar.unwrap(), 0);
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
    expect_eq!(x, Ok(Pin::new(&mut 42)));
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
    expect_eq!(x, Err("fooey".to_string()));
}

#[gtest]
fn test_emplace_trait() {
    let x: Pin<Box<u32>> = Box::emplace(u32::ctor_new(()));
    expect_eq!(*x, 0);

    let x: Pin<Rc<u32>> = Rc::emplace(u32::ctor_new(()));
    expect_eq!(*x, 0);

    let x: Pin<Arc<u32>> = Arc::emplace(u32::ctor_new(()));
    expect_eq!(*x, 0);
}

/// Verifies that `P::try_emplace` does not drop an unbuilt value when the `Ctor` returns `Err`.
fn assert_try_emplace_no_drop_on_err<'a, P: Emplace<DropCounter<'a>>>(drops: &'a Cell<usize>) {
    struct InitThenErrCtor<'a>(DropCounter<'a>);
    impl !SelfCtor for InitThenErrCtor<'_> {}
    // SAFETY: Always returns `Err`. Leaving the written `DropCounter` un-dropped is sound because
    // it is `Unpin`. Writing `dest` lets the test see whether `try_emplace` wrongly drops `*dest`.
    unsafe impl<'a> Ctor for InitThenErrCtor<'a> {
        type Output = DropCounter<'a>;
        type Error = i32;
        unsafe fn ctor(self, dest: *mut Self::Output) -> Result<(), i32> {
            // SAFETY: `dest` meets `Ctor::ctor`'s `# Safety` preconditions, and `DropCounter` is
            // `Unpin`.
            let Ok(()) = unsafe { self.0.ctor(dest) };
            Err(17)
        }
    }

    expect_eq!(P::try_emplace(InitThenErrCtor(DropCounter(drops))).err(), Some(17));
    expect_eq!(drops.get(), 0);
}

#[gtest]
fn test_box_try_emplace_no_drop_on_err() {
    assert_try_emplace_no_drop_on_err::<Box<_>>(&Cell::new(0));
}

#[gtest]
fn test_rc_try_emplace_no_drop_on_err() {
    assert_try_emplace_no_drop_on_err::<Rc<_>>(&Cell::new(0));
}

#[gtest]
fn test_arc_try_emplace_no_drop_on_err() {
    assert_try_emplace_no_drop_on_err::<Arc<_>>(&Cell::new(0));
}

/// Verifies that `P::try_emplace` does not drop an unbuilt value when the `Ctor` panics.
fn assert_try_emplace_no_drop_on_panic<'a, P: Emplace<DropNotify<'a>>>(dropped: &'a Mutex<bool>) {
    struct VerifyNotDroppedOnUnwind<'a>(&'a Mutex<bool>);
    impl Drop for VerifyNotDroppedOnUnwind<'_> {
        fn drop(&mut self) {
            if std::thread::panicking() {
                // Must use `assert!`, not `expect_false!`: under `#[gtest]` + `#[should_panic]`,
                // unwinding skips `TestOutcome::close_current_test_outcome`, so a non-fatal
                // failure would let the test pass. Panicking during unwind aborts the test binary.
                assert!(
                    !*self.0.lock().expect("dropped mutex should not be poisoned"),
                    "value dropped during try_emplace unwind"
                );
            }
        }
    }

    let _guard = VerifyNotDroppedOnUnwind(dropped);
    let _ = P::try_emplace(PanicCtor(DropNotify(dropped)));
}

#[gtest]
#[should_panic]
fn test_box_try_emplace_no_drop_on_panic() {
    assert_try_emplace_no_drop_on_panic::<Box<_>>(&Mutex::new(false));
}

#[gtest]
#[should_panic]
fn test_rc_try_emplace_no_drop_on_panic() {
    assert_try_emplace_no_drop_on_panic::<Rc<_>>(&Mutex::new(false));
}

#[gtest]
#[should_panic]
fn test_arc_try_emplace_no_drop_on_panic() {
    assert_try_emplace_no_drop_on_panic::<Arc<_>>(&Mutex::new(false));
}

#[repr(align(64))]
struct AlignedZst64;

#[repr(align(64))]
struct AlignedVal64(u32);

struct PinnedVal {
    value: u32,
    _pin: PhantomPinned,
}

/// Verifies that `emplace` builds `align(64)` values (including a ZST) at an aligned address.
fn assert_emplace_aligned<PZst, PVal>()
where
    PZst: Emplace<AlignedZst64> + Deref<Target = AlignedZst64>,
    PVal: Emplace<AlignedVal64> + Deref<Target = AlignedVal64>,
{
    const { assert!(std::mem::size_of::<AlignedZst64>() == 0) };
    const { assert!(std::mem::align_of::<AlignedZst64>() == 64) };
    const { assert!(std::mem::align_of::<AlignedVal64>() == 64) };

    let zst = PZst::emplace(AlignedZst64);
    expect_eq!(std::ptr::from_ref(&*zst) as usize % 64, 0);
    let val = PVal::emplace(AlignedVal64(41));
    expect_eq!(std::ptr::from_ref(&*val) as usize % 64, 0);
    expect_eq!(val.0, 41);
}

/// Verifies that `emplace` builds a `!Unpin` value in place at its final address.
fn assert_emplace_in_place<P>()
where
    P: Emplace<PinnedVal> + Deref<Target = PinnedVal>,
{
    let addr = Cell::new(0);
    let init = |dest: *mut PinnedVal| {
        addr.set(dest as usize);
        // SAFETY: `dest` is valid for writes and uninitialized per `FnCtor::new`.
        unsafe { dest.write(PinnedVal { value: 101, _pin: PhantomPinned }) };
    };
    // SAFETY: `init` unconditionally initializes `dest`.
    let pinned = P::emplace(unsafe { FnCtor::new(init) });
    expect_eq!(pinned.value, 101);
    expect_eq!(std::ptr::from_ref(&*pinned) as usize, addr.get());
}

#[gtest]
fn test_box_emplace_in_place_and_aligned() {
    assert_emplace_aligned::<Box<_>, Box<_>>();
    assert_emplace_in_place::<Box<_>>();
}

#[gtest]
fn test_rc_emplace_in_place_and_aligned() {
    assert_emplace_aligned::<Rc<_>, Rc<_>>();
    assert_emplace_in_place::<Rc<_>>();
}

#[gtest]
fn test_arc_emplace_in_place_and_aligned() {
    assert_emplace_aligned::<Arc<_>, Arc<_>>();
    assert_emplace_in_place::<Arc<_>>();
}

#[gtest]
fn test_emplace_mut() {
    let x: u32 = 42;
    let mut foo = emplace!(copy(&x));
    expect_eq!(*foo, 42);
    *foo = 0;
    expect_eq!(*foo, 0);
}

#[gtest]
fn test_emplace_multi() {
    let x: u32 = 42;
    let foo = emplace!(copy(&x));
    let bar = emplace!(copy(&*foo));
    expect_eq!(*foo, 42);
    expect_eq!(*bar, 42);
}

#[gtest]
fn test_emplace_type_syntax() {
    let x: u32 = 42;
    let mut foo: Pin<&mut u32> = emplace!(copy(&x));
    let bar: Pin<&mut u32> = emplace!(copy(&x));
    expect_eq!(*foo, 42);
    *foo = 0;
    expect_eq!(*foo, 0);
    expect_eq!(*bar, 42);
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
    expect_eq!(my_struct.x, 4);
    expect_eq!(my_struct.y, 2);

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

    expect_eq!(my_struct.x, 4);
    expect_eq!(my_struct.y, 2);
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
    expect_eq!(my_struct.0, 4);
    expect_eq!(my_struct.1, 2);
}

#[gtest]
fn test_ctor_macro_tuple_struct() {
    struct MyStruct(u32, u32);
    unsafe impl RecursivelyPinned for MyStruct {
        type CtorInitializedFields = Self;
    }
    let my_struct = emplace!(ctor!(MyStruct(4, copy(&2))));
    expect_eq!(my_struct.0, 4);
    expect_eq!(my_struct.1, 2);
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
    expect_eq!(&*my_struct.x, &vec![42]);
    expect_eq!(my_struct.y, 0);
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
    expect_eq!(unsafe { my_union.y }, 24);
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
    expect_eq!(my_struct.x, 4);
    expect_eq!(my_struct.y, 2);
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
    expect_eq!(my_struct.0, 4);
    expect_eq!(my_struct.1, 2);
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
    expect_true!(*is_dropped.lock().unwrap());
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
    expect_true!(!*is_dropped.lock().unwrap());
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
    expect_true!(panic_result.is_err());
    expect_eq!(drop_count.load(Ordering::SeqCst), 1);
}

/// Tests that `reconstruct` aborts when the old value's `Drop` panics, instead of
/// unwinding with the old value already dropped.
#[gtest]
fn test_reconstruct_aborts_on_drop_panic() {
    struct PanicOnDropIf(bool);
    impl Drop for PanicOnDropIf {
        fn drop(&mut self) {
            if self.0 {
                panic!("PanicOnDropIf");
            }
        }
    }

    expect_death!(
        {
            let mut x = Box::pin(PanicOnDropIf(true));
            unsafe {
                ctor::reconstruct(x.as_mut(), RustMoveCtor::new(PanicOnDropIf(false)));
            }
        },
        contains_substring("Unwinding occurred when no safe recovery is possible")
    );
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
    expect_true!(!*y_dropped.lock().unwrap());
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
    expect_eq!(x.field, 3);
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
    expect_eq!(x.0, 3);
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
    expect_eq!(*log.borrow(), vec!["copy ctor", "drop"]);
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
    expect_eq!(*log.borrow(), vec!["move ctor", "drop"]);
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
    expect_eq!(*x, 42);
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
        expect_eq!(drops.get(), 0);
    }
    expect_eq!(drops.get(), 1);
}

/// Tests that the value is dropped if `f` returns an error, as the caller treats the destination
/// as uninitialized (b/573618152).
#[gtest]
fn test_ctor_then_err_drops() {
    let drops = Cell::new(0);
    {
        let res: Result<Pin<&mut DropCounter>, i32> =
            try_emplace!(DropCounter(&drops).ctor_make_fallible().ctor_then(|_| Err(15)));
        expect_eq!(res.err(), Some(15));
        expect_eq!(drops.get(), 1);
    }
    expect_eq!(drops.get(), 1);
}

/// Tests that the value is dropped if `f` panics, as the caller treats the destination as
/// uninitialized (b/573618152).
#[gtest]
fn test_ctor_then_panic_drops() {
    let drops = Cell::new(0);
    let panic_result = std::panic::catch_unwind(AssertUnwindSafe(|| {
        let _x = emplace!(DropCounter(&drops).ctor_then(|_| panic!("ctor_then panic")));
    }));
    expect_true!(panic_result.is_err());
    expect_eq!(drops.get(), 1);
}

#[gtest]
fn test_ctor_map_err_on_ok_not_called() {
    let r: Result<Pin<&mut i32>, ()> = try_emplace!(40.ctor_map_err(|_| panic!()));
    expect_eq!(r, Ok(Pin::new(&mut 40)));
}

#[gtest]
fn test_ctor_map_err_on_err_transforms_error() {
    let res: Result<Pin<&mut i32>, String> = try_emplace!(10
        .ctor_make_fallible()
        .ctor_then(|_| Err(15))
        .ctor_map_err(|e| format!("oops: {e}")));
    expect_eq!(res, Err("oops: 15".to_string()));
}

#[gtest]
fn test_ctor_or_else_on_ok_not_called() {
    Box::emplace(10.ctor_or_else(|_| -> i32 { panic!() }));
}

#[gtest]
fn test_ctor_or_else_on_err_can_recover_value() {
    let res: Pin<Box<i32>> =
        Box::emplace(10.ctor_make_fallible().ctor_then(|_| Err(15)).ctor_or_else(|_| 22));
    expect_eq!(res, Box::pin(22));
}

/// Test that a slot can be created in a temporary.
#[gtest]
fn test_slot_temporary() {
    expect_eq!(*emplace!(Slot::new(42)).as_opt().unwrap(), 42);
}

/// Test that a slot can be created in a local.
#[gtest]
fn test_slot_local() {
    let slot = emplace!(Slot::new(42));
    expect_eq!(*slot.as_opt().unwrap(), 42);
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
    expect_eq!(*rv, 42);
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
    expect_eq!(*slot.as_opt().unwrap(), 42);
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
    expect_eq!(*sum, 42);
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
    expect_eq!(x, 42);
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
    expect_eq!(x, 42);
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
    expect_eq!(composite.0 .0, 42);
}

#[gtest]
fn test_ctor_macro_generic_tuple_struct() {
    #[recursively_pinned]
    struct MyStruct<T>(T);
    let my_struct = emplace!(ctor!(MyStruct::<u32>(42)));
    expect_eq!(my_struct.0, 42);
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
    expect_eq!(construct_generic(42), 42);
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
    expect_eq!(*pinned.mut_ref.downcast_ref::<i32>().unwrap(), 2);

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

/// A `!Unpin` payload that borrows local data and counts its drops.
struct Payload<'a> {
    value: u32,
    label: &'a str,
    _drop: DropCounter<'a>,
    _pin: PhantomPinned,
}

/// Verifies that `P::emplace(move_ctor!(..))` moves a `!Unpin` value into `P` and drops it once.
fn assert_move_ctor_emplace_drops_once<'a, P>(value: u32, label: &'a str, drops: &'a Cell<usize>)
where
    P: Emplace<Payload<'a>> + Deref<Target = Payload<'a>>,
{
    let emplaced = P::emplace(move_ctor!(Payload {
        value,
        label,
        _drop: DropCounter(drops),
        _pin: PhantomPinned,
    }));
    expect_eq!(emplaced.value, value);
    expect_eq!(emplaced.label, label);
    expect_eq!(drops.get(), 0);
    drop(emplaced);
    expect_eq!(drops.get(), 1);
}

#[gtest]
fn test_move_ctor_box_emplace_drops_once() {
    let label = String::from("box-label");
    let drops = Cell::new(0);
    assert_move_ctor_emplace_drops_once::<Box<_>>(17, &label, &drops);
}

#[gtest]
fn test_move_ctor_rc_emplace_drops_once() {
    let label = String::from("rc-label");
    let drops = Cell::new(0);
    assert_move_ctor_emplace_drops_once::<Rc<_>>(111, &label, &drops);
}

#[gtest]
fn test_move_ctor_arc_emplace_drops_once() {
    let label = String::from("arc-label");
    let drops = Cell::new(0);
    assert_move_ctor_emplace_drops_once::<Arc<_>>(222, &label, &drops);
}

#[gtest]
fn test_move_ctor_bound_box_emplace_outlives_slot() {
    let label = String::from("bound-label");
    let drops = Cell::new(0);
    let boxed = {
        let c = move_ctor!(Payload {
            value: 23,
            label: &label,
            _drop: DropCounter(&drops),
            _pin: PhantomPinned,
        });
        let boxed = Box::emplace(c);
        expect_eq!(boxed.value, 23);
        expect_eq!(drops.get(), 0);
        boxed
    };
    // The backing `super let` slot has gone out of scope, but ownership moved to `boxed`.
    expect_eq!(drops.get(), 0);
    expect_eq!(boxed.value, 23);
    expect_eq!(boxed.label, "bound-label");
    drop(boxed);
    expect_eq!(drops.get(), 1);
}

#[gtest]
fn test_rust_move_ref_ctor_layout() {
    const {
        assert!(
            std::mem::size_of::<RustMoveRefCtor<'_, [u8; 65536]>>()
                == std::mem::size_of::<&mut ()>()
        )
    };
    const {
        assert!(
            std::mem::align_of::<RustMoveRefCtor<'_, [u8; 65536]>>()
                == std::mem::align_of::<&mut ()>()
        )
    };
    const {
        assert!(
            std::mem::size_of::<Option<RustMoveRefCtor<'_, u32>>>()
                == std::mem::size_of::<&mut ()>()
        )
    };
}

#[gtest]
fn test_move_ctor_unused_drops_once() {
    let drops = Cell::new(0);
    {
        let ctor = move_ctor!(DropCounter(&drops));
        expect_eq!(drops.get(), 0);
        drop(ctor);
        // Dropping an unused `RustMoveRefCtor` drops `T` immediately, before the block ends.
        expect_eq!(drops.get(), 1);
    }
    expect_eq!(drops.get(), 1);
}

#[gtest]
fn test_move_ctor_mem_forget() {
    let drops = Cell::new(0);
    {
        let ctor = move_ctor!(DropCounter(&drops));
        core::mem::forget(ctor);
        expect_eq!(drops.get(), 0);
    }
    expect_eq!(drops.get(), 0);
}

/// Runs the wrapped check only when dropped during unwinding, so `#[should_panic]` tests can verify
/// state after the expected panic.
///
/// The check must use `assert!`, not `expect_*!`: under `#[gtest]` + `#[should_panic]`, unwinding
/// skips `TestOutcome::close_current_test_outcome`, so a non-fatal failure would let the test pass.
/// Panicking during unwind aborts the test binary.
struct AssertOnUnwind<F: Fn()>(F);
impl<F: Fn()> Drop for AssertOnUnwind<F> {
    fn drop(&mut self) {
        if std::thread::panicking() {
            (self.0)();
        }
    }
}

#[gtest]
#[should_panic(expected = "PanicOnFirstDrop")]
fn test_move_ctor_drop_panic_drops_once() {
    struct PanicOnFirstDrop<'a>(&'a AtomicUsize);
    impl Drop for PanicOnFirstDrop<'_> {
        fn drop(&mut self) {
            if self.0.fetch_add(1, Ordering::Relaxed) == 0 {
                panic!("PanicOnFirstDrop");
            }
        }
    }

    let drop_count = AtomicUsize::new(0);
    let _guard = AssertOnUnwind(|| assert_eq!(drop_count.load(Ordering::Relaxed), 1));
    drop(move_ctor!(PanicOnFirstDrop(&drop_count)));
}

#[gtest]
fn test_move_ctor_ctor_then_err_drops_once() {
    let inline_err_drops = Cell::new(0);
    {
        let res: Result<Pin<Box<DropCounter<'_>>>, i32> = Box::try_emplace(
            move_ctor!(DropCounter(&inline_err_drops)).ctor_make_fallible().ctor_then(|_| Err(77)),
        );
        expect_eq!(res.err(), Some(77));
        expect_eq!(inline_err_drops.get(), 1);
    }
    expect_eq!(inline_err_drops.get(), 1);

    let bound_err_drops = Cell::new(0);
    {
        let c = move_ctor!(DropCounter(&bound_err_drops));
        let res: Result<Pin<Box<DropCounter<'_>>>, i32> =
            Box::try_emplace(c.ctor_make_fallible().ctor_then(|_| Err(88)));
        expect_eq!(res.err(), Some(88));
        expect_eq!(bound_err_drops.get(), 1);
    }
    expect_eq!(bound_err_drops.get(), 1);
}

#[gtest]
#[should_panic(expected = "ctor_then")]
fn test_move_ctor_ctor_then_panic_drops_once() {
    let panic_drops = Cell::new(0);
    let _guard = AssertOnUnwind(|| assert_eq!(panic_drops.get(), 1));
    let _ = Box::emplace(move_ctor!(DropCounter(&panic_drops)).ctor_then(|_| panic!("ctor_then")));
}

/// A ZST cannot hold a local reference counter, so it panics in `Drop` to let tests verify drop
/// behavior without global statics.
struct PanicOnDropZst;
impl Drop for PanicOnDropZst {
    fn drop(&mut self) {
        panic!("PanicOnDropZst dropped");
    }
}

#[gtest]
fn test_move_ctor_zst_and_overaligned() {
    #[repr(align(64))]
    struct AlignedZst64;

    #[repr(align(64))]
    struct AlignedVal64 {
        first: u32,
        second: u64,
    }

    const { assert!(std::mem::size_of::<()>() == 0) };
    const { assert!(std::mem::size_of::<AlignedZst64>() == 0) };
    const { assert!(std::mem::align_of::<AlignedZst64>() == 64) };
    const { assert!(std::mem::size_of::<AlignedVal64>() == 64) };
    const { assert!(std::mem::align_of::<AlignedVal64>() == 64) };
    const { assert!(std::mem::size_of::<PanicOnDropZst>() == 0) };

    let boxed_unit = Box::emplace(move_ctor!(()));
    expect_eq!(*boxed_unit, ());

    let boxed_zst = Box::emplace(move_ctor!(AlignedZst64));
    expect_eq!(std::ptr::from_ref(&*boxed_zst) as usize % 64, 0);

    let boxed_val = Box::emplace(move_ctor!(AlignedVal64 { first: 41, second: 97 }));
    expect_eq!(std::ptr::from_ref(&*boxed_val) as usize % 64, 0);
    expect_eq!(boxed_val.first, 41);
    expect_eq!(boxed_val.second, 97);

    core::mem::forget(move_ctor!(PanicOnDropZst));
}

#[gtest]
#[should_panic(expected = "PanicOnDropZst dropped")]
fn test_move_ctor_unused_zst_drop_panics() {
    drop(move_ctor!(PanicOnDropZst));
}

#[gtest]
#[should_panic(expected = "PanicOnDropZst dropped")]
fn test_move_ctor_emplaced_zst_drop_panics() {
    let emplaced = Cell::new(false);
    let _guard = AssertOnUnwind(|| assert!(emplaced.get(), "`Box::emplace` dropped the ZST"));
    let emplaced_zst = Box::emplace(move_ctor!(PanicOnDropZst));
    emplaced.set(true);
    drop(emplaced_zst);
}

#[gtest]
fn test_move_ctor_padded_and_owning_types() {
    #[repr(C)]
    struct Padded {
        tag: u8,
        val: u64,
    }

    let boxed_padded = Box::emplace(move_ctor!(Padded { tag: 0x5a, val: 0x1234_5678_9abc_def0 }));
    expect_eq!(boxed_padded.tag, 0x5a);
    expect_eq!(boxed_padded.val, 0x1234_5678_9abc_def0);

    let emplaced_box = Box::emplace(move_ctor!(Box::new(707_u64)));
    expect_eq!(**emplaced_box, 707);

    let mut target = 808_u64;
    let mut emplaced_ref = Box::emplace(move_ctor!(&mut target));
    expect_eq!(**emplaced_ref, 808);
    **emplaced_ref = 909;
    drop(emplaced_ref);
    expect_eq!(target, 909);

    let emplaced_cell = Box::emplace(move_ctor!(Cell::new(616_u32)));
    expect_eq!(emplaced_cell.get(), 616);
    Cell::set(&emplaced_cell, 626);
    expect_eq!(emplaced_cell.get(), 626);

    struct NotSelfCtorVal(u32);
    impl !SelfCtor for NotSelfCtorVal {}
    let emplaced_non_self_ctor = Box::emplace(move_ctor!(NotSelfCtorVal(404)));
    expect_eq!(emplaced_non_self_ctor.0, 404);
}

#[gtest]
fn test_rust_move_ref_ctor_auto_traits() {
    use std::mem::MaybeUninit;
    use std::sync::MutexGuard;

    static_assertions::assert_impl_all!(RustMoveRefCtor<'static, u32>: Send, Sync, Unpin);
    static_assertions::assert_impl_all!(RustMoveRefCtor<'static, Cell<u32>>: Send);
    static_assertions::assert_not_impl_any!(RustMoveRefCtor<'static, Cell<u32>>: Sync);
    static_assertions::assert_not_impl_any!(RustMoveRefCtor<'static, Rc<u32>>: Send, Sync);
    static_assertions::assert_impl_all!(RustMoveRefCtor<'static, MutexGuard<'static, u32>>: Sync);
    static_assertions::assert_not_impl_any!(RustMoveRefCtor<'static, MutexGuard<'static, u32>>: Send);
    static_assertions::assert_impl_all!(RustMoveRefCtor<'static, PhantomPinned>: Unpin);
    static_assertions::assert_not_impl_any!(MaybeUninit<PhantomPinned>: Unpin);
    static_assertions::assert_impl_all!(u32: SelfCtor);
    static_assertions::assert_not_impl_any!(RustMoveRefCtor<'static, u32>: SelfCtor);
    static_assertions::assert_not_impl_any!(RustMoveRefCtor<'static, PhantomPinned>: SelfCtor);

    fn shorten_lifetime<'long: 'short, 'short>(
        c: RustMoveRefCtor<'long, u32>,
    ) -> RustMoveRefCtor<'short, u32> {
        c
    }
    let c = move_ctor!(123_u32);
    expect_eq!(*Box::emplace(shorten_lifetime(c)), 123);
}

#[gtest]
fn test_move_ctor_stack_emplace() {
    let label = String::from("stack-label");

    let stack_drops = Cell::new(0);
    {
        let pinned = emplace!(move_ctor!(Payload {
            value: 333,
            label: &label,
            _drop: DropCounter(&stack_drops),
            _pin: PhantomPinned,
        }));
        expect_eq!(pinned.value, 333);
        expect_eq!(stack_drops.get(), 0);
    }
    expect_eq!(stack_drops.get(), 1);

    let try_stack_drops = Cell::new(0);
    {
        let pinned: Result<Pin<&mut Payload<'_>>, i32> = try_emplace!(move_ctor!(Payload {
            value: 444,
            label: &label,
            _drop: DropCounter(&try_stack_drops),
            _pin: PhantomPinned,
        })
        .ctor_make_fallible());
        expect_eq!(pinned.expect("infallible ctor should succeed").value, 444);
        expect_eq!(try_stack_drops.get(), 0);
    }
    expect_eq!(try_stack_drops.get(), 1);
}

#[gtest]
#[should_panic]
fn test_move_ctor_macro_partial_init_unwind() {
    #[recursively_pinned]
    struct Triple<'a> {
        first: DropCounter<'a>,
        second: DropNotify<'a>,
        third: DropCounter<'a>,
    }

    let first_drops = Cell::new(0);
    let second_dropped = Mutex::new(false);
    let third_drops = Cell::new(0);

    let _guard = AssertOnUnwind(|| {
        // `first` was moved into `dest` before the panic, so `ctor!`'s unwind guard drops it once.
        assert_eq!(first_drops.get(), 1);
        assert!(!*second_dropped.lock().expect("second_dropped mutex should not be poisoned"));
        // `third` was never moved into `dest`, so `RustMoveRefCtor::drop` drops it once.
        assert_eq!(third_drops.get(), 1);
    });
    let first = move_ctor!(DropCounter(&first_drops));
    let third = move_ctor!(DropCounter(&third_drops));
    let _triple = Box::emplace(ctor!(Triple {
        first: first,
        second: PanicCtor(DropNotify(&second_dropped)),
        third: third,
    }));
}

#[gtest]
fn test_move_ctor_in_ctor_macro() {
    #[recursively_pinned]
    struct Wrapper<'a> {
        header: u32,
        payload: Payload<'a>,
    }

    let wrapper_label = String::from("wrapper-label");
    let wrapper_drops = Cell::new(0);
    {
        let payload = move_ctor!(Payload {
            value: 303,
            label: wrapper_label.as_str(),
            _drop: DropCounter(&wrapper_drops),
            _pin: PhantomPinned,
        });
        let wrapper = Box::emplace(ctor!(Wrapper { header: 101, payload: payload }));
        expect_eq!(wrapper.header, 101);
        expect_eq!(wrapper.payload.value, 303);
        expect_eq!(wrapper.payload.label, "wrapper-label");
        expect_eq!(wrapper_drops.get(), 0);
    }
    expect_eq!(wrapper_drops.get(), 1);
}

#[gtest]
fn test_move_ctor_make_fallible_inference() {
    let boxed = Box::emplace(move_ctor!(314_u32));
    expect_eq!(*boxed, 314);

    let ok_infallible = Box::try_emplace(move_ctor!(159_u32));
    expect_eq!(*ok_infallible.unwrap(), 159);

    let ok_fallible: Result<Pin<Box<u32>>, &str> =
        Box::try_emplace(move_ctor!(271_u32).ctor_make_fallible());
    expect_eq!(*ok_fallible.unwrap(), 271);

    let c = move_ctor!(828_u32);
    let c = c.ctor_make_fallible();
    let ok_split: Result<Pin<Box<u32>>, &str> = Box::try_emplace(c);
    expect_eq!(*ok_split.unwrap(), 828);
}

#[gtest]
fn test_move_ctor_direct_fn_arg_and_control_flow() {
    fn emplace_arg<T>(c: impl Ctor<Output = T, Error = Infallible>) -> Pin<Box<T>> {
        Box::emplace(c)
    }
    fn spawn_like<T>(value: T) -> Pin<Box<T>> {
        emplace_arg(move_ctor!(value))
    }

    expect_eq!(*spawn_like(501_u32), 501);
    expect_eq!(*emplace_arg(move_ctor!(512_u32,)), 512);
    expect_eq!(emplace_arg(move_ctor!(&String::from("temp-ref"))).as_str(), "temp-ref");

    let choose = |cond| {
        let c = if cond { move_ctor!(10_u32) } else { move_ctor!(20_u32) };
        *Box::emplace(c)
    };
    expect_eq!(choose(true), 10);
    expect_eq!(choose(false), 20);

    let pick = |cond| {
        let c = match cond {
            true => move_ctor!(30_u32),
            false => move_ctor!(40_u32),
        };
        *Box::emplace(c)
    };
    expect_eq!(pick(true), 30);
    expect_eq!(pick(false), 40);

    let slot = 789_u32;
    expect_eq!(*Box::emplace(move_ctor!(slot)), 789);

    let x = 321_u32;
    let c = move_ctor!(&x);
    expect_eq!(**Box::emplace(c), 321);

    let y = 654_u32;
    let _unused = move_ctor!(&y);
}

#[gtest]
#[forbid(unsafe_code, unused_unsafe)]
fn test_move_ctor_in_forbid_unsafe_code() {
    let boxed = Box::emplace(move_ctor!(42_u32));
    expect_eq!(*boxed, 42);
}

#[gtest]
#[forbid(unused_unsafe)]
fn test_move_ctor_inside_unsafe_block_forbid_unused_unsafe() {
    /// # Safety
    ///
    /// Test helper with no safety preconditions.
    unsafe fn unsafe_value() -> u32 {
        99
    }
    /// # Safety
    ///
    /// Test helper with no safety preconditions.
    unsafe fn unsafe_emplace<T>(c: impl Ctor<Output = T, Error = Infallible>) -> Pin<Box<T>> {
        Box::emplace(c)
    }

    // SAFETY: test helper has no safety preconditions.
    let direct = unsafe { Box::emplace(move_ctor!(unsafe_value())) };
    expect_eq!(*direct, 99);

    let local = 77_u32;
    // SAFETY: test helper has no safety preconditions.
    let pinned = std::pin::pin!(unsafe { unsafe_emplace(move_ctor!(&local)) });
    expect_eq!(***pinned, 77);
}

#[gtest]
fn test_move_ctor_never_type() {
    const {
        assert!(
            std::mem::size_of::<RustMoveRefCtor<'_, Infallible>>()
                == std::mem::size_of::<&mut ()>()
        )
    };

    fn accept_generic<T>(_: RustMoveRefCtor<'_, T>) {}
    fn diverging_arg() -> u32 {
        #[allow(unreachable_code, clippy::diverging_sub_expression)]
        {
            accept_generic(move_ctor!(return 42));
            0
        }
    }
    expect_eq!(diverging_arg(), 42);
}

#[gtest]
#[should_panic(expected = "eval panic")]
fn test_move_ctor_eval_panic_no_drop() {
    let drops = Cell::new(0);
    let _guard = AssertOnUnwind(|| assert_eq!(drops.get(), 0));
    let eval_panic = |never_true| -> DropCounter<'_> {
        if never_true {
            return DropCounter(&drops);
        }
        panic!("eval panic");
    };
    let _ = Box::emplace(move_ctor!(eval_panic(false)));
}

#[gtest]
fn test_rust_move_ref_ctor_unsafe_new_manual_slot() {
    use std::mem::MaybeUninit;

    let drops = Cell::new(0);
    let mut slot = MaybeUninit::new(DropCounter(&drops));
    // SAFETY: `slot` is initialized, unpinned, and not accessed as initialized after `'a`.
    let boxed = Box::emplace(unsafe { RustMoveRefCtor::new(&mut slot) });
    expect_eq!(drops.get(), 0);
    drop(boxed);
    expect_eq!(drops.get(), 1);

    slot.write(DropCounter(&drops));
    // SAFETY: `slot` was just reinitialized, is unpinned, and is not accessed afterward.
    let unused = unsafe { RustMoveRefCtor::new(&mut slot) };
    expect_eq!(drops.get(), 1);
    drop(unused);
    expect_eq!(drops.get(), 2);
}

#[gtest]
fn test_ctor_macro_generic_tuple_struct() {
    #[recursively_pinned]
    struct MyStruct<T>(T);
    let my_struct = emplace!(ctor!(MyStruct::<u32>(42)));
    assert_eq!(my_struct.0, 42);
}
