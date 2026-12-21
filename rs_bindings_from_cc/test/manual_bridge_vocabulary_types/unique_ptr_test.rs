// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use common::{FinalType, NonTrivialType};
use googletest::prelude::*;

#[gtest]
fn test_trivial_type_wrapped_by_unique_ptr_as_function_arg_and_return_value() {
    let mut p: cc_std::std::unique_ptr<i32> = unique_ptr_lib::MakeUniquePtr(1);
    let r = unsafe { unique_ptr_lib::UseUniquePtrByRef(&mut p) };
    let v = unique_ptr_lib::UseUniquePtrByValue(p);
    expect_eq!(v, 1);
    expect_eq!(r, 1);
}

#[gtest]
fn test_nontrivial_type_wrapped_by_unique_ptr_as_function_arg_and_return_value() {
    let mut p: cc_std::std::unique_ptr<NonTrivialType> =
        unique_ptr_lib::MakeUniquePtrForNonTrivialType(1);
    let r = unsafe { unique_ptr_lib::UseUniquePtrByRefForNonTrivialType(&mut p) };
    let v = unique_ptr_lib::UseUniquePtrTypeByValueForNonTrivialType(p);
    expect_eq!(v, 1);
    expect_eq!(r, 1);
}

/// unique_ptr<std::string> is supported because std::string is layout-compatible with string.
#[gtest]
fn test_unique_ptr_string() {
    let mut p: cc_std::std::unique_ptr<cc_std::std::string> = unique_ptr_lib::MakeUniquePtrString();
    let s: &cc_std::std::string = cc_std::std::unique_ptr::as_ref(&mut p).unwrap();
    expect_eq!(&*s, &b"hello, world"[..]);
}

#[gtest]
fn test_unique_ptr_incomplete() {
    expect_false!(item_exists::value_exists!(unique_ptr_lib::MakeUniquePtrIncompleteType))
}

#[gtest]
fn test_unique_ptr_deleted_destructor() {
    expect_false!(item_exists::value_exists!(unique_ptr_lib::MakeUniquePtrDeletedDestructor))
}

#[gtest]
fn test_unique_ptr_final_type() {
    let _: cc_std::std::Nullable<cc_std::std::unique_ptr<FinalType>> =
        unique_ptr_lib::MakeUniquePtrFinalType();
}

#[gtest]
fn test_unique_ptr_no_bindings() {
    expect_false!(item_exists::value_exists!(unique_ptr_lib::MakeUniquePtrNoBindings))
}

#[gtest]
fn test_unique_ptr_after_std_function() {
    let _: cc_std::std::Nullable<cc_std::std::virtual_unique_ptr<unique_ptr_lib::VirtualBase>> =
        unique_ptr_lib::MakeVirtualBase();
}
