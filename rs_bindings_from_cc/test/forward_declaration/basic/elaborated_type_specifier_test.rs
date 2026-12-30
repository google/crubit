// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use googletest::{expect_eq, gtest};

#[gtest]
fn test_elaborated_type_specifiers_resolve_in_enclosing_scope() {
    let fwd_ptr: elaborated_type_specifier::elaborated::holder::FwdPtr = core::ptr::null();
    let _: *const elaborated_type_specifier::elaborated::Fwd = fwd_ptr;

    let sibling_ptr: elaborated_type_specifier::elaborated::holder::nested::SiblingPtr =
        core::ptr::null();
    let _: *const elaborated_type_specifier::elaborated::NestedSiblingFwd = sibling_ptr;

    let defined = elaborated_type_specifier::elaborated::LaterDefined { x: 7 };
    let defined_ptr: elaborated_type_specifier::elaborated::holder::DefinedPtr = &defined;
    expect_eq!(unsafe { (*defined_ptr).x }, 7);

    let global_ptr: elaborated_type_specifier::global_holder::FwdPtr = core::ptr::null();
    let _: *const elaborated_type_specifier::GlobalFwd = global_ptr;

    let param_ptr: *mut elaborated_type_specifier::elaborated::ParamFwd = core::ptr::null_mut();
    unsafe {
        elaborated_type_specifier::elaborated::TakeParamFwd(param_ptr);
    }
}
