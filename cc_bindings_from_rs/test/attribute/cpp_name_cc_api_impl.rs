// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

// Automatically @generated C++ bindings for the following Rust crate:
// cpp_name_golden

#![allow(unused_unsafe, deprecated, non_snake_case, unreachable_code)]
#![allow(improper_ctypes_definitions)]
#![deny(warnings)]

extern crate alloc;
extern crate core;
#[allow(unused_imports)]
use ::crubit_support::internal as __crubit;

const _: () = assert!(::core::mem::size_of::<::cpp_name_golden::Original>() == 4);
const _: () = assert!(::core::mem::align_of::<::cpp_name_golden::Original>() == 4);
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_new(
    __ret_ptr: __crubit::Return<::cpp_name_golden::Original>,
) -> () {
    unsafe {
        __ret_ptr.write(::cpp_name_golden::Original::new());
    }
}
const _: () = assert!(::core::mem::offset_of!(::cpp_name_golden::Original, x) == 0);
