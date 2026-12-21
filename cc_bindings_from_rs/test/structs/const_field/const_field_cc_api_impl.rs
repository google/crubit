// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

// Automatically @generated C++ bindings for the following Rust crate:
// const_field_golden

#![allow(unused_unsafe, deprecated, non_snake_case, unreachable_code)]
#![allow(improper_ctypes_definitions)]
#![deny(warnings)]

extern crate alloc;
extern crate core;
#[allow(unused_imports)]
use ::crubit_support::internal as __crubit;

#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_return_ustruct_uwith_uconst_ufield_uby_uvalue_uin_uoption(
    __ret_ptr: __crubit::Return<::core::option::Option<::cc_struct::struct_with_const_field>>,
) -> () {
    unsafe {
        __ret_ptr.write(::const_field_golden::return_struct_with_const_field_by_value_in_option());
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_return_ustruct_uwith_uconst_ufield_uby_uvalue_uin_uresult(
    __ret_ptr: __crubit::Return<::core::result::Result<::cc_struct::struct_with_const_field, u8>>,
) -> () {
    unsafe {
        __ret_ptr.write(::const_field_golden::return_struct_with_const_field_by_value_in_result());
    }
}
