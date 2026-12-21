// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

// Automatically @generated C++ bindings for the following Rust crate:
// uses_rust_only_golden

#![allow(unused_unsafe, deprecated, non_snake_case, unreachable_code)]
#![allow(improper_ctypes_definitions)]
#![deny(warnings)]

extern crate alloc;
extern crate core;
#[allow(unused_imports)]
use ::crubit_support::internal as __crubit;

const _: () = assert!(::core::mem::size_of::<::uses_rust_only_golden::Local>() == 4);
const _: () = assert!(::core::mem::align_of::<::uses_rust_only_golden::Local>() == 4);
const _: () = assert!(::core::mem::offset_of!(::uses_rust_only_golden::Local, value) == 0);
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_local_uvalue(
    local: __crubit::ByPtr<::uses_rust_only_golden::Local>,
) -> i32 {
    unsafe {
        let local = local.take();
        ::uses_rust_only_golden::local_value(local)
    }
}
