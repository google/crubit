// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use callable_param::{
    BuildNonUnpinWithAnyInvocable, BuildNonUnpinWithFunctionRef, CallbackConfigured,
    MakeParamIntViewReader, MakeStringViewLengthReader, MakeUnpinReader,
    MutateUnpinWithAnyInvocable, MutateUnpinWithFunctionRef, NonUnpinBuilder, ParamIntView,
    ReadNonUnpinWithFunctionRef, ReadUnpinWithAnyInvocable, ReadUnpinWithFunctionRef,
    ThreadSafeStore, UnpinBox, WithAbslStringViewAnyInvocable, WithAbslStringViewFunctionRef,
    WithConstViewRefFunctionRef, WithIncompleteRefFunctionRef, WithOptionalViewAnyInvocable,
    WithSpanFunctionRef, WithStdStringViewAnyInvocable, WithThreadSafeConstRefFunctionRef,
    WithThreadSafeMutRefFunctionRef, WithViewAnyInvocable, WithViewFunctionRef,
};
use ctor::UnsafeFrom;
use googletest::{expect_eq, gtest};
use std::pin::Pin;

#[gtest]
fn test_function_ref_references() {
    expect_eq!(
        unsafe {
            MutateUnpinWithFunctionRef(10, &|b: *mut UnpinBox| {
                (*b).value += 5;
            })
        },
        15
    );
    expect_eq!(unsafe { ReadUnpinWithFunctionRef(21, &|b: *const UnpinBox| (*b).value * 2) }, 42);
    expect_eq!(
        unsafe {
            BuildNonUnpinWithFunctionRef(10, &|builder: *mut NonUnpinBuilder| {
                Pin::new_unchecked(&mut *builder).SetValue(99);
            })
        },
        99
    );
    expect_eq!(
        unsafe {
            ReadNonUnpinWithFunctionRef(7, &|builder: *const NonUnpinBuilder| {
                (*builder).value() + 1
            })
        },
        8
    );
}

#[gtest]
fn test_any_invocable_references() {
    expect_eq!(
        unsafe {
            MutateUnpinWithAnyInvocable(
                10,
                Box::new(|b: *mut UnpinBox| {
                    (*b).value += 7;
                }),
            )
        },
        17
    );
    expect_eq!(
        unsafe { ReadUnpinWithAnyInvocable(20, Box::new(|b: *const UnpinBox| (*b).value + 3)) },
        23
    );
    expect_eq!(
        unsafe {
            BuildNonUnpinWithAnyInvocable(
                1,
                Box::new(|builder: *mut NonUnpinBuilder| {
                    Pin::new_unchecked(&mut *builder).SetValue(123);
                }),
            )
        },
        123
    );
}

#[gtest]
fn test_string_view_in_callables() {
    expect_eq!(
        WithAbslStringViewFunctionRef(&|sv| unsafe {
            sv.as_raw_bytes().as_ref().unwrap().len() as i32
        }),
        5
    );
    expect_eq!(
        WithAbslStringViewAnyInvocable(Box::new(|sv| unsafe {
            sv.as_raw_bytes().as_ref().unwrap().len() as i32
        })),
        6
    );
    expect_eq!(
        WithStdStringViewAnyInvocable(Box::new(|sv| unsafe {
            sv.as_raw_bytes().as_ref().unwrap().len() as i32
        })),
        3
    );
}

#[gtest]
fn test_span_in_callables() {
    expect_eq!(unsafe { WithSpanFunctionRef(&|sp| sp.len() as i32) }, 3);
}

#[gtest]
fn test_view_in_callables() {
    expect_eq!(unsafe { WithViewFunctionRef(42, &|v: ParamIntView<'static>| v.Get()) }, 42);
    expect_eq!(
        unsafe { WithViewAnyInvocable(43, Box::new(|v: ParamIntView<'static>| v.Get())) },
        43
    );
    expect_eq!(
        unsafe { WithConstViewRefFunctionRef(44, &|v: *const ParamIntView<'static>| (*v).Get()) },
        44
    );
    expect_eq!(
        WithOptionalViewAnyInvocable(
            45,
            Box::new(|opt| Option::<ParamIntView<'static>>::from(opt).unwrap().Get()),
        ),
        45
    );
}

#[gtest]
fn test_incomplete_ref_in_callable() {
    let called = std::sync::atomic::AtomicBool::new(false);
    unsafe {
        WithIncompleteRefFunctionRef(&|_target| {
            called.store(true, std::sync::atomic::Ordering::Relaxed);
        });
    }
    expect_eq!(called.load(std::sync::atomic::Ordering::Relaxed), true);
}

#[gtest]
fn test_thread_safe_ref_in_callable() {
    expect_eq!(
        unsafe {
            WithThreadSafeMutRefFunctionRef(10, &|store: *mut ThreadSafeStore| {
                (*store).AddAndGet(5)
            })
        },
        15
    );
    expect_eq!(
        unsafe {
            WithThreadSafeConstRefFunctionRef(42, &|store: *const ThreadSafeStore| {
                (*store).GetValue()
            })
        },
        42
    );
}

#[gtest]
fn test_returned_callables() {
    let local_box = UnpinBox { value: 41 };
    let unpin_reader = MakeUnpinReader();
    expect_eq!(unpin_reader(&local_box as *const _), 42);

    let local_string = String::from("hello world");
    let sv_reader = MakeStringViewLengthReader();
    expect_eq!(sv_reader(local_string.as_str().into()), 11);

    static STATIC_INT: i32 = 21;
    let view_reader = MakeParamIntViewReader();
    expect_eq!(view_reader(ParamIntView::from(&STATIC_INT)), 42);
}

#[gtest]
fn test_constructor_with_function_ref_taking_reference() {
    let f = |b: *mut UnpinBox| unsafe {
        (*b).value += 32;
    };
    let configured = unsafe { CallbackConfigured::unsafe_from(&f as &_) };
    expect_eq!(configured.value, 42);
}
