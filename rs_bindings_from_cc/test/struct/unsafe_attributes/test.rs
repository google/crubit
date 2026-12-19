// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#![deny(warnings)]

use unsafe_attributes::{
    SafeStructAnnotatedUnsafe, SafeStructUnannotated, UnsafeStructAnnotatedSafe,
    UnsafeStructUnannotated,
};

#[googletest::gtest]
#[deny(unsafe_code)]
fn test_safe_struct() {
    unsafe_attributes::UseSafeStructUnannotated(SafeStructUnannotated::default());
    unsafe_attributes::UseUnsafeStructAnnotatedSafe(UnsafeStructAnnotatedSafe::default());
}

#[googletest::gtest]
#[deny(unused_unsafe)]
fn test_unsafe_struct() {
    unsafe {
        unsafe_attributes::UseSafeStructAnnotatedUnsafe(SafeStructAnnotatedUnsafe::default())
    };
    unsafe { unsafe_attributes::UseUnsafeStructUnannotated(UnsafeStructUnannotated::default()) };
}
