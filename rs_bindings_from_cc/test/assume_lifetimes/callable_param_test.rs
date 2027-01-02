// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use callable_param::{
    BuildNonUnpinWithAnyInvocable, BuildNonUnpinWithFunctionRef, CallbackConfigured,
    MakeParamIntViewReader, MakeStringViewLengthReader, MakeUnpinReader,
    MutateUnpinWithAnyInvocable, MutateUnpinWithFunctionRef, ParamIntView,
    ReadNonUnpinWithFunctionRef, ReadUnpinWithAnyInvocable, ReadUnpinWithFunctionRef, UnpinBox,
    WithAbslStringViewAnyInvocable, WithAbslStringViewFunctionRef, WithConstViewRefFunctionRef,
    WithIncompleteRefFunctionRef, WithOptionalViewAnyInvocable, WithSpanFunctionRef,
    WithStdStringViewAnyInvocable, WithThreadSafeConstRefFunctionRef,
    WithThreadSafeMutRefFunctionRef, WithViewAnyInvocable, WithViewFunctionRef,
};
use cref::{CMut, CRef};
use googletest::{expect_eq, gtest};

#[gtest]
fn test_function_ref_references() {
    expect_eq!(
        MutateUnpinWithFunctionRef(10, &|b| {
            // SAFETY: `b` is not aliased during this callback invocation.
            unsafe { CMut::unpin_unique(b) }.value += 5;
        }),
        15
    );
    expect_eq!(
        ReadUnpinWithFunctionRef(21, &|b| {
            // SAFETY: `b` is not mutated during this callback invocation.
            unsafe { CRef::unchanging(b) }.value * 2
        }),
        42
    );
    expect_eq!(
        BuildNonUnpinWithFunctionRef(10, &|builder| {
            // SAFETY: `builder` is not aliased during this callback invocation.
            unsafe { CMut::unique(builder) }.SetValue(99);
        }),
        99
    );
    expect_eq!(
        ReadNonUnpinWithFunctionRef(7, &|builder| {
            // SAFETY: `builder` is not mutated during this callback invocation.
            unsafe { CRef::unchanging(builder) }.value() + 1
        }),
        8
    );
}

#[gtest]
fn test_any_invocable_references() {
    expect_eq!(
        MutateUnpinWithAnyInvocable(
            10,
            Box::new(|b| {
                // SAFETY: `b` is not aliased during this callback invocation.
                unsafe { CMut::unpin_unique(b) }.value += 7;
            })
        ),
        17
    );
    expect_eq!(
        ReadUnpinWithAnyInvocable(
            20,
            Box::new(|b| {
                // SAFETY: `b` is not mutated during this callback invocation.
                unsafe { CRef::unchanging(b) }.value + 3
            })
        ),
        23
    );
    expect_eq!(
        BuildNonUnpinWithAnyInvocable(
            1,
            Box::new(|builder| {
                // SAFETY: `builder` is not aliased during this callback invocation.
                unsafe { CMut::unique(builder) }.SetValue(123);
            })
        ),
        123
    );
}

#[gtest]
fn test_string_view_in_callables() {
    expect_eq!(WithAbslStringViewFunctionRef(&|sv| sv.to_str().unwrap().len() as i32), 5);
    expect_eq!(WithAbslStringViewAnyInvocable(Box::new(|sv| sv.to_str().unwrap().len() as i32)), 6);
    expect_eq!(WithStdStringViewAnyInvocable(Box::new(|sv| sv.to_str().unwrap().len() as i32)), 3);
}

#[gtest]
fn test_span_in_callables() {
    expect_eq!(WithSpanFunctionRef(&|sp| sp.len() as i32), 3);
}

#[gtest]
fn test_view_in_callables() {
    expect_eq!(WithViewFunctionRef(42, &|v| v.Get()), 42);
    expect_eq!(WithViewAnyInvocable(43, Box::new(|v| v.Get())), 43);
    expect_eq!(
        WithConstViewRefFunctionRef(44, &|v| {
            // SAFETY: `v` is not mutated during this callback invocation.
            unsafe { CRef::unchanging(v) }.Get()
        }),
        44
    );
    expect_eq!(
        WithOptionalViewAnyInvocable(
            45,
            Box::new(|opt| Option::<ParamIntView<'_>>::from(opt).unwrap().Get()),
        ),
        45
    );
}

#[gtest]
fn test_incomplete_ref_in_callable() {
    let called = std::sync::atomic::AtomicBool::new(false);
    WithIncompleteRefFunctionRef(&|_target| {
        called.store(true, std::sync::atomic::Ordering::Relaxed);
    });
    expect_eq!(called.load(std::sync::atomic::Ordering::Relaxed), true);
}

#[gtest]
fn test_thread_safe_ref_in_callable() {
    // CRUBIT_THREAD_SAFE lvalue references bind as `&ThreadSafeStore` (safe, no `CRef`/`CMut`).
    expect_eq!(WithThreadSafeMutRefFunctionRef(10, &|store| store.AddAndGet(5)), 15);
    expect_eq!(WithThreadSafeConstRefFunctionRef(42, &|store| store.GetValue()), 42);
}

#[gtest]
fn test_returned_callables() {
    let local_box = UnpinBox { value: 41 };
    let unpin_reader = MakeUnpinReader();
    expect_eq!(unpin_reader(CRef::from_ref(&local_box)), 42);

    let local_string = String::from("hello world");
    let sv_reader = MakeStringViewLengthReader();
    expect_eq!(sv_reader(local_string.as_str().into()), 11);

    let local_int = 21;
    let view_reader = MakeParamIntViewReader();
    expect_eq!(view_reader(ParamIntView::from(&local_int)), 42);
}

#[gtest]
fn test_constructor_with_function_ref_taking_reference() {
    let f = |b: CMut<'_, UnpinBox>| {
        // SAFETY: `b` is not aliased during this callback invocation.
        unsafe { CMut::unpin_unique(b) }.value += 32;
    };
    let configured = CallbackConfigured::from(&f as &_);
    expect_eq!(configured.value, 42);
}
