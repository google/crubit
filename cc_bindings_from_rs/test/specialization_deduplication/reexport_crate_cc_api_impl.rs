// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

// Automatically @generated C++ bindings for the following Rust crate:
// reexport_crate_golden

#![allow(unused_unsafe, deprecated, non_snake_case, unreachable_code)]
#![allow(improper_ctypes_definitions)]
#![deny(warnings)]

extern crate alloc;
extern crate core;
#[allow(unused_imports)]
use ::crubit_support::internal as __crubit;

#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_use_us(
    __ret_ptr: __crubit::Return<::core::result::Result<::dep_crate::ExpectedName, i32>>,
) -> () {
    unsafe {
        __ret_ptr.write(::reexport_crate_golden::use_s());
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_use_us_ualias(
    __ret_ptr: __crubit::Return<::core::result::Result<::dep_crate::ExpectedName, i32>>,
) -> () {
    unsafe {
        __ret_ptr.write(::reexport_crate_golden::use_s_alias());
    }
}
