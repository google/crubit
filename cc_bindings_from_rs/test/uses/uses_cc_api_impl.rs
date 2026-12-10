// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

// Automatically @generated C++ bindings for the following Rust crate:
// uses_golden

#![allow(unused_unsafe, deprecated, non_snake_case, unreachable_code)]
#![allow(improper_ctypes_definitions)]
#![deny(warnings)]

extern crate alloc;
extern crate core;
#[allow(unused_imports)]
use ::crubit_support::internal as __crubit;

const _: () = assert!(::core::mem::size_of::<::uses_golden::Original>() == 4);
const _: () = assert!(::core::mem::align_of::<::uses_golden::Original>() == 4);
const _: () = assert!(::core::mem::offset_of!(::uses_golden::Original, field) == 0);
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_private_umiddle_upath() -> i32 {
    unsafe { ::uses_golden::a::c::private_middle_path() }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_private_ufn() -> i32 {
    unsafe { ::uses_golden::doc_hidden_test::visible::private_fn() }
}
const _: () = assert!(::core::mem::size_of::<::uses_golden::OtherPublicName>() == 4);
const _: () = assert!(::core::mem::align_of::<::uses_golden::OtherPublicName>() == 4);
const _: () = assert!(::core::mem::offset_of!(::uses_golden::OtherPublicName, 0) == 0);
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_other_upublic_uname() -> () {
    unsafe { ::uses_golden::other_public_name() }
}
const _: () = assert!(::core::mem::size_of::<::uses_golden::AliasOfExportedStruct>() == 4);
const _: () = assert!(::core::mem::align_of::<::uses_golden::AliasOfExportedStruct>() == 4);
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_create(
    field: i32,
    __ret_ptr: __crubit::Return<::uses_golden::AliasOfExportedStruct>,
) -> () {
    unsafe {
        __ret_ptr.write(::uses_golden::AliasOfExportedStruct::create(field));
    }
}
const _: () = assert!(::core::mem::offset_of!(::uses_golden::AliasOfExportedStruct, field) == 0);
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_private_ufn() -> i32 {
    unsafe { ::uses_golden::private_fn() }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_return_ux(
    __ret_ptr: __crubit::Return<::extern_crate::X>,
) -> () {
    unsafe {
        __ret_ptr.write(::uses_golden::return_x());
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_return_uy(
    __ret_ptr: __crubit::Return<::extern_crate::Y>,
) -> () {
    unsafe {
        __ret_ptr.write(::uses_golden::return_y());
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_f() -> i32 {
    unsafe { ::uses_golden::f() }
}
