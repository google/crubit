// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

// Automatically @generated C++ bindings for the following Rust crate:
// modules_golden

#![allow(unused_unsafe, deprecated, non_snake_case, unreachable_code)]
#![allow(improper_ctypes_definitions)]
#![deny(warnings)]

extern crate alloc;
extern crate core;
#[allow(unused_imports)]
use ::crubit_support::internal as __crubit;

#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_add_ui32(x: i32, y: i32) -> i32 {
    unsafe { ::modules_golden::basic_module::add_i32(x, y) }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_foo() -> i32 {
    unsafe {
        ::modules_golden::conflicting_names_in_different_rust_namespaces::naming_conflict::foo()
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_naming_uconflict() -> i32 {
    unsafe { ::modules_golden::conflicting_names_in_different_rust_namespaces::naming_conflict() }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_add_ui32(x: i32, y: i32) -> i32 {
    unsafe { ::modules_golden::deprecated_module::add_i32(x, y) }
}
const _: () =
    assert!(::core::mem::size_of::<::modules_golden::impl_in_separate_private_module::Foo>() == 4);
const _: () =
    assert!(::core::mem::align_of::<::modules_golden::impl_in_separate_private_module::Foo>() == 4);
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_create(
    i: i32,
    __ret_ptr: __crubit::Return<::modules_golden::impl_in_separate_private_module::Foo>,
) -> () {
    unsafe {
        __ret_ptr.write(::modules_golden::impl_in_separate_private_module::Foo::create(i));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_into_ui32(
    s: __crubit::ByPtr<::modules_golden::impl_in_separate_private_module::Foo>,
) -> i32 {
    unsafe {
        let s = s.take();
        ::modules_golden::impl_in_separate_private_module::Foo::into_i32(s)
    }
}
const _: () = assert!(
    ::core::mem::offset_of!(::modules_golden::impl_in_separate_private_module::Foo, 0) == 0
);
