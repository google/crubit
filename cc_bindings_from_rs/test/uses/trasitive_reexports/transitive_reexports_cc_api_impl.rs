// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

// Automatically @generated C++ bindings for the following Rust crate:
// transitive_reexports_golden

#![allow(unused_unsafe, deprecated, non_snake_case, unreachable_code)]
#![allow(improper_ctypes_definitions)]
#![deny(warnings)]

extern crate alloc;
extern crate core;
#[allow(unused_imports)]
use ::crubit_support::internal as __crubit;

#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_direct_uto_utransitive(
    direct: &'static ::direct::Direct,
    __ret_ptr: __crubit::Return<::direct::Transitive>,
) -> () {
    unsafe {
        __ret_ptr.write(::transitive_reexports_golden::direct_to_transitive(direct));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_direct_uto_utransitive_uglob_ua(
    direct: &'static ::direct::Direct,
    __ret_ptr: __crubit::Return<::direct::TransitiveGlobA>,
) -> () {
    unsafe {
        __ret_ptr.write(::transitive_reexports_golden::direct_to_transitive_glob_a(direct));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_direct_uto_utransitive_uprivate_utype_ualias(
    direct: &'static ::direct::Direct,
    __ret_ptr: __crubit::Return<::direct::Transitive>,
) -> () {
    unsafe {
        __ret_ptr
            .write(::transitive_reexports_golden::direct_to_transitive_private_type_alias(direct));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_direct_uto_utransitive_uuse_ualias(
    direct: &'static ::direct::Direct,
    __ret_ptr: __crubit::Return<::direct::Transitive>,
) -> () {
    unsafe {
        __ret_ptr.write(::transitive_reexports_golden::direct_to_transitive_use_alias(direct));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_direct_uto_utransittive_utype_ualias(
    direct: &'static ::direct::Direct,
    __ret_ptr: __crubit::Return<::direct::Transitive>,
) -> () {
    unsafe {
        __ret_ptr.write(::transitive_reexports_golden::direct_to_transittive_type_alias(direct));
    }
}
