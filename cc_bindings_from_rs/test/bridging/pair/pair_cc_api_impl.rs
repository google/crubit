// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

// Automatically @generated C++ bindings for the following Rust crate:
// pair_golden

#![allow(unused_unsafe, deprecated, non_snake_case, unreachable_code)]
#![allow(improper_ctypes_definitions)]
#![deny(warnings)]

extern crate alloc;
extern crate core;
const _: () = assert!(::core::mem::size_of::<::pair_golden::NonMovable>() == 4);
const _: () = assert!(::core::mem::align_of::<::pair_golden::NonMovable>() == 4);
#[unsafe(no_mangle)]
extern "C" fn __crubit_thunk_Drop_udrop_upair_ugolden_x0000003a_x0000003aNonMovable(
    __self: *mut ::pair_golden::NonMovable,
) {
    unsafe { ::core::ptr::drop_in_place(__self) };
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_consume_upair_ushared_uptr(
    p: *mut ::cpp_std::pair<::cpp_std::shared_ptr<i32>, i32>,
) -> i32 {
    unsafe {
        let p = p.read();
        ::pair_golden::consume_pair_shared_ptr(p)
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_return_upair(
    a: i32,
    b: i32,
    __ret_ptr: *mut ::cpp_std::pair<i32, i32>,
) -> () {
    unsafe {
        __ret_ptr.write(::pair_golden::return_pair(a, b));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_return_upair_ushared_uptr(
    val: &'static ::cpp_std::shared_ptr<i32>,
    n: i32,
    __ret_ptr: *mut ::cpp_std::pair<::cpp_std::shared_ptr<i32>, i32>,
) -> () {
    unsafe {
        __ret_ptr.write(::pair_golden::return_pair_shared_ptr(val, n));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_roundtrip_upair(
    p: *mut ::cpp_std::pair<i32, i32>,
    __ret_ptr: *mut ::cpp_std::pair<i32, i32>,
) -> () {
    unsafe {
        let p = p.read();
        __ret_ptr.write(::pair_golden::roundtrip_pair(p));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_sum_upair_uby_uref(
    p: &'static ::cpp_std::pair<i32, i32>,
) -> i32 {
    unsafe { ::pair_golden::sum_pair_by_ref(p) }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_take_upair_uby_uvalue(
    p: *mut ::cpp_std::pair<i32, i32>,
) -> i32 {
    unsafe {
        let p = p.read();
        ::pair_golden::take_pair_by_value(p)
    }
}
