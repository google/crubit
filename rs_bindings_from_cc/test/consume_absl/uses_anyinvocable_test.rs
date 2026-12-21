// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use googletest::matchers::eq;
use googletest::{expect_eq, expect_that, gtest};
use std::sync::{Arc, Mutex};
use uses_anyinvocable::{Incomplete, IntMapper, MyEnum, MyStruct};

#[gtest]
fn test_call_void_void() {
    let called = Arc::new(Mutex::new(false));
    let called_clone = Arc::clone(&called);
    // Capture a `!Sync` `Cell` to verify that `FnOnce` callbacks do not require `Sync`.
    let non_sync_cell = std::cell::Cell::new(1);
    uses_anyinvocable::CallVoidVoid(Box::new(move || -> () {
        assert_eq!(non_sync_cell.get(), 1);
        non_sync_cell.set(2);
        assert_eq!(Arc::strong_count(&called_clone), 2);
        *called_clone.lock().unwrap() = true;
    }));
    assert_eq!(Arc::strong_count(&called), 1);
    expect_that!(*called.lock().unwrap(), eq(true));
}

#[gtest]
fn test_call_with_any_invocable_param() {
    let res =
        uses_anyinvocable::CallWithAnyInvocableParam(Box::new(|g: Box<dyn FnOnce() + Send>| {
            g();
        }));
    expect_that!(res, eq(true));
}

#[gtest]
fn test_return_int_void() {
    let f: Box<dyn Fn(i32) -> i32 + Send + Sync> = uses_anyinvocable::ReturnIntMapper();
    expect_that!(f(41), eq(42));
}

#[gtest]
fn test_call_int_int() {
    expect_that!(uses_anyinvocable::CallIntInt(Box::new(|x: i32| -> i32 { x + 1 }), 41), eq(42));
}

#[gtest]
fn test_return_optional_int_mapper() {
    let f = uses_anyinvocable::ReturnOptionalIntMapper();
    expect_eq!(Option::<i32>::from(f(Some(41).into())), Some(42));
    expect_eq!(Option::<i32>::from(f(None.into())), None);
}

#[gtest]
fn test_call_optional_int_mapper() {
    fn add_one(x: Option<i32>) -> Option<i32> {
        x.map(|x| x + 1)
    }
    expect_eq!(
        Option::<i32>::from(uses_anyinvocable::CallOptionalIntMapper(
            Box::new(|x| add_one(x.into()).into()),
            Some(41).into()
        )),
        Some(42)
    );
    expect_eq!(
        Option::<i32>::from(uses_anyinvocable::CallOptionalIntMapper(
            Box::new(|x| add_one(x.into()).into()),
            None.into()
        )),
        None
    );
}

#[gtest]
fn test_return_pointer_mapper() {
    let mut val = 42;
    let ptr = &mut val as *mut i32;
    let f: Box<dyn Fn(*mut i32) -> *mut i32 + Send + Sync> =
        uses_anyinvocable::ReturnPointerMapper();
    let res = f(ptr);
    expect_eq!(res, ptr);
}

#[gtest]
fn test_call_pointer_mapper() {
    let mut val = 42;
    let ptr = &mut val as *mut i32;
    unsafe {
        let res =
            uses_anyinvocable::CallPointerMapper(Box::new(|x: *mut i32| -> *mut i32 { x }), ptr);
        expect_eq!(*res, *ptr);
    }
}

#[gtest]
fn test_return_reference_mapper() {
    let mut val = 42;
    let f: Box<dyn Fn(*mut i32) -> *mut i32 + Send + Sync> =
        uses_anyinvocable::ReturnReferenceMapper();
    let res = f(&mut val);
    expect_eq!(unsafe { *res }, 42);
}

#[gtest]
fn test_call_reference_mapper() {
    let mut val = 42;
    unsafe {
        let res: *mut i32 = uses_anyinvocable::CallReferenceMapper(
            Box::new(|x: *mut i32| -> *mut i32 { x }),
            &mut val,
        );
        expect_eq!(*res, 42);
    }
}

extern "C" fn add_one(x: i32) -> i32 {
    x + 1
}

#[gtest]
fn test_return_func_ptr_mapper() {
    let f: Box<
        dyn Fn(Option<extern "C" fn(i32) -> i32>) -> Option<extern "C" fn(i32) -> i32>
            + Send
            + Sync,
    > = uses_anyinvocable::ReturnFuncPtrMapper();
    let mapped_func = f(Some(add_one));
    expect_eq!(mapped_func.unwrap()(41), 42);
}

#[gtest]
fn test_call_func_ptr_mapper() {
    let mapped_func: Option<extern "C" fn(i32) -> i32> = uses_anyinvocable::CallFuncPtrMapper(
        Box::new(|x: Option<extern "C" fn(i32) -> i32>| -> Option<extern "C" fn(i32) -> i32> { x }),
        Some(add_one),
    );
    expect_eq!(mapped_func.unwrap()(41), 42);
}

#[gtest]
fn test_return_enum_mapper() {
    let f: Box<dyn Fn(MyEnum) -> MyEnum + Send + Sync> = uses_anyinvocable::ReturnEnumMapper();
    expect_eq!(f(MyEnum::kZero), MyEnum::kOne);
    expect_eq!(f(MyEnum::kOne), MyEnum::kZero);
}

#[gtest]
fn test_call_enum_mapper() {
    let f = |x| match x {
        MyEnum::kZero => MyEnum::kOne,
        MyEnum::kOne => MyEnum::kZero,
        _ => panic!("Unexpected enum value"),
    };
    expect_eq!(uses_anyinvocable::CallEnumMapper(Box::new(f), MyEnum::kZero), MyEnum::kOne);
    expect_eq!(uses_anyinvocable::CallEnumMapper(Box::new(f), MyEnum::kOne), MyEnum::kZero);
}

#[gtest]
fn test_return_type_alias_mapper() {
    let f = uses_anyinvocable::ReturnTypeAliasMapper();
    expect_eq!(f(41), 42);
}

#[gtest]
fn test_call_type_alias_mapper() {
    let res = uses_anyinvocable::CallTypeAliasMapper(Box::new(|x: i32| -> i32 { x + 1 }), 41);
    expect_eq!(res, 42);
}

#[gtest]
fn test_alias_to_any_invocable() {
    // `IntMapper` is a C++ alias to `absl::AnyInvocable<int(int) const>`, and
    // is bound as a Rust alias to the bridged type.
    let f: IntMapper = uses_anyinvocable::ReturnIntMapperAlias();
    expect_eq!(f(41), 42);
    expect_eq!(uses_anyinvocable::CallIntMapperAlias(Box::new(|x: i32| -> i32 { x + 1 }), 41), 42);
}

#[gtest]
fn test_return_record_mapper() {
    let f: Box<dyn Fn(MyStruct) -> MyStruct + Send + Sync> =
        uses_anyinvocable::ReturnRecordMapper();
    let s = MyStruct { value: 41 };
    expect_eq!(f(s).value, 42);
}

#[gtest]
fn test_call_record_mapper() {
    let s = MyStruct { value: 41 };
    let res: MyStruct = uses_anyinvocable::CallRecordMapper(
        Box::new(|x: MyStruct| -> MyStruct { MyStruct { value: x.value + 1 } }),
        s,
    );
    expect_eq!(res.value, 42);
}

#[gtest]
fn test_return_rvalue_ref_consumer() {
    let f: Box<dyn Fn(*mut i32) -> i32 + Send + Sync> =
        uses_anyinvocable::ReturnRvalueRefConsumer();
    let mut val = 41;
    expect_eq!(f(&mut val), 42);
}

#[gtest]
fn test_call_rvalue_ref_consumer() {
    let mut val = 41;
    let res: i32 = unsafe {
        uses_anyinvocable::CallRvalueRefConsumer(
            Box::new(|x: *mut i32| -> i32 {
                *x += 1;
                *x
            }),
            &mut val,
        )
    };
    expect_eq!(res, 42);
}

#[gtest]
fn test_return_incomplete_pointer_mapper() {
    let f: Box<dyn Fn(*mut Incomplete) -> *mut Incomplete + Send + Sync> =
        uses_anyinvocable::ReturnIncompletePointerMapper();
    let ptr = std::ptr::null_mut::<Incomplete>();
    expect_eq!(f(ptr), ptr);
}

#[gtest]
fn test_call_incomplete_pointer_mapper() {
    let ptr = std::ptr::null_mut::<Incomplete>();
    let res: *mut Incomplete = unsafe {
        uses_anyinvocable::CallIncompletePointerMapper(
            Box::new(|x: *mut Incomplete| -> *mut Incomplete { x }),
            ptr,
        )
    };
    expect_eq!(res, ptr);
}

#[gtest]
fn test_return_record_rvalue_ref_consumer() {
    let f: Box<dyn Fn(*mut MyStruct) -> i32 + Send + Sync> =
        uses_anyinvocable::ReturnRecordRvalueRefConsumer();
    let mut s = MyStruct { value: 41 };
    expect_eq!(f(&mut s), 42);
}

#[gtest]
fn test_call_record_rvalue_ref_consumer() {
    let mut s = MyStruct { value: 41 };
    let res: i32 = unsafe {
        uses_anyinvocable::CallRecordRvalueRefConsumer(
            // TODO(b/489098131): Currently, AnyInvocable maps rvalue references to raw pointers.
            // But we should be using ctor::RvalueReference.
            Box::new(|x: *mut MyStruct| -> i32 {
                (*x).value += 1;
                (*x).value
            }),
            &mut s,
        )
    };
    expect_eq!(res, 42);
}
