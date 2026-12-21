// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

// Automatically @generated C++ bindings for the following Rust crate:
// no_std_golden

#![no_std]
#![allow(unused_unsafe, deprecated, non_snake_case, unreachable_code)]
#![allow(improper_ctypes_definitions)]
#![deny(warnings)]

extern crate alloc;
extern crate core;
#[allow(unused_imports)]
use ::crubit_support::internal as __crubit;

const _: () = assert!(::core::mem::size_of::<::no_std_golden::NoStdStruct>() == 24);
const _: () = assert!(::core::mem::align_of::<::no_std_golden::NoStdStruct>() == 8);
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_new(
    x: i32,
    y: f32,
    __ret_ptr: __crubit::Return<::no_std_golden::NoStdStruct>,
) -> () {
    unsafe {
        __ret_ptr.write(::no_std_golden::NoStdStruct::new(x, y));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_display(
    __self: &'static ::no_std_golden::NoStdStruct,
    __ret_ptr: __crubit::Return<&'static str>,
) -> () {
    unsafe {
        __ret_ptr.write(::no_std_golden::NoStdStruct::display(__self));
    }
}
const _: () = assert!(::core::mem::offset_of!(::no_std_golden::NoStdStruct, test) == 0);
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_maybe_uuninit_uptr_uidentity(
    ptr: *const ::core::mem::MaybeUninit<i32>,
) -> *const ::core::mem::MaybeUninit<i32> {
    unsafe { ::no_std_golden::maybe_uninit_ptr_identity(ptr) }
}
