// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

// Automatically @generated C++ bindings for the following Rust crate:
// never_golden

#![allow(unused_unsafe, deprecated, non_snake_case, unreachable_code)]
#![allow(improper_ctypes_definitions)]
#![deny(warnings)]

extern crate alloc;
extern crate core;
#[allow(unused_imports)]
use ::crubit_support::internal as __crubit;

const _: () = assert!(::core::mem::size_of::<::never_golden::NeverStruct>() == 4);
const _: () = assert!(::core::mem::align_of::<::never_golden::NeverStruct>() == 4);
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_Default_udefault_unever_ugolden_x0000003a_x0000003aNeverStruct(
    __ret_ptr: __crubit::Return<::never_golden::NeverStruct>,
) -> () {
    unsafe {
        __ret_ptr.write(<::never_golden::NeverStruct as ::core::default::Default>::default());
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_associated_ufn_unever_ureturn() -> ! {
    unsafe { ::never_golden::NeverStruct::associated_fn_never_return() }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_method_unever_ureturn(
    __self: &'static ::never_golden::NeverStruct,
) -> ! {
    unsafe { ::never_golden::NeverStruct::method_never_return(__self) }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_never_ureturn() -> ! {
    unsafe { ::never_golden::never_return() }
}
