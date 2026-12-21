// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

// Automatically @generated C++ bindings for the following Rust crate:
// shared_ptr_golden

#![allow(unused_unsafe, deprecated, non_snake_case, unreachable_code)]
#![allow(improper_ctypes_definitions)]
#![deny(warnings)]

extern crate alloc;
extern crate core;
#[allow(unused_imports)]
use ::crubit_support::internal as __crubit;

#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_clone_ushared_uptr(
    val: &'static ::cc_std::std::shared_ptr<i32>,
    __ret_ptr: __crubit::Return<::cc_std::std::shared_ptr<i32>>,
) -> () {
    unsafe {
        __ret_ptr.write(::shared_ptr_golden::clone_shared_ptr(val));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_consume_ushared_uptr(
    _val: __crubit::ByPtr<::cc_std::std::shared_ptr<i32>>,
) -> () {
    unsafe {
        let _val = _val.take();
        ::shared_ptr_golden::consume_shared_ptr(_val)
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_roundtrip_ushared_uptr(
    val: __crubit::ByPtr<::cc_std::std::shared_ptr<i32>>,
    __ret_ptr: __crubit::Return<::cc_std::std::shared_ptr<i32>>,
) -> () {
    unsafe {
        let val = val.take();
        __ret_ptr.write(::shared_ptr_golden::roundtrip_shared_ptr(val));
    }
}
