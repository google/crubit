// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

// Automatically @generated C++ bindings for the following Rust crate:
// uses_reexported_golden

#![allow(unused_unsafe, deprecated, non_snake_case, unreachable_code)]
#![allow(improper_ctypes_definitions)]
#![deny(warnings)]

extern crate alloc;
extern crate core;
#[allow(unused_imports)]
use ::crubit_support::internal as __crubit;

const _: () = assert!(::core::mem::size_of::<::uses_reexported_golden::Reexported>() == 4);
const _: () = assert!(::core::mem::align_of::<::uses_reexported_golden::Reexported>() == 4);
const _: () = assert!(::core::mem::offset_of!(::uses_reexported_golden::Reexported, value) == 0);
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_reexported_uvalue(
    reexported: __crubit::ByPtr<::uses_reexported_golden::Reexported>,
) -> i32 {
    unsafe {
        let reexported = reexported.take();
        ::uses_reexported_golden::reexported_value(reexported)
    }
}
