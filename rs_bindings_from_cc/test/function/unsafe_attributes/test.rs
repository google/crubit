// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#![deny(warnings)]

#[googletest::gtest]
#[deny(unsafe_code)]
fn test_safe_signature_or_annotation_is_safe() {
    unsafe_attributes::SafeSignatureWithoutAnnotation();
    unsafe_attributes::SafeSignatureButAnnotatedSafe();
    unsafe_attributes::UnsafeSignatureButAnnotatedSafe(core::ptr::null_mut());
}

#[googletest::gtest]
#[deny(unused_unsafe)]
fn test_unsafe_signature_or_annotation_is_unsafe() {
    unsafe { unsafe_attributes::SafeSignatureButAnnotatedUnsafe() };
    unsafe { unsafe_attributes::SafeSignatureButAnnotatedUnsafeBuffer() };
    unsafe { unsafe_attributes::UnsafeSignatureButAnnotatedUnsafe(core::ptr::null_mut()) };
    unsafe { unsafe_attributes::UnsafeSignatureButAnnotatedUnsafeBuffer(core::ptr::null_mut()) };
    unsafe { unsafe_attributes::UnsafeSignatureWithoutAnnotation(core::ptr::null_mut()) };
}
