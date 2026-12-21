// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

// Automatically @generated C++ bindings for the following Rust crate:
// async_fn_golden

#![allow(unused_unsafe, deprecated, non_snake_case, unreachable_code)]
#![allow(improper_ctypes_definitions)]
#![deny(warnings)]

extern crate alloc;
extern crate core;
#[allow(unused_imports)]
use ::crubit_support::internal as __crubit;

const _: () = assert!(::core::mem::size_of::<::async_fn_golden::NotCppMovable>() == 4);
const _: () = assert!(::core::mem::align_of::<::async_fn_golden::NotCppMovable>() == 4);
#[unsafe(no_mangle)]
extern "C" fn __crubit_thunk_Drop_udrop_uasync_ufn_ugolden_x0000003a_x0000003aNotCppMovable(
    __self: *mut ::async_fn_golden::NotCppMovable,
) {
    unsafe { ::core::ptr::drop_in_place(__self) };
}
const _: () = assert!(::core::mem::offset_of!(::async_fn_golden::NotCppMovable, 0) == 0);
const _: () = assert!(::core::mem::size_of::<::async_fn_golden::StructWithDrop>() == 4);
const _: () = assert!(::core::mem::align_of::<::async_fn_golden::StructWithDrop>() == 4);
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_Default_udefault_uasync_ufn_ugolden_x0000003a_x0000003aStructWithDrop(
    __ret_ptr: __crubit::Return<::async_fn_golden::StructWithDrop>,
) -> () {
    unsafe {
        __ret_ptr.write(<::async_fn_golden::StructWithDrop as ::core::default::Default>::default());
    }
}
#[unsafe(no_mangle)]
extern "C" fn __crubit_thunk_Drop_udrop_uasync_ufn_ugolden_x0000003a_x0000003aStructWithDrop(
    __self: *mut ::async_fn_golden::StructWithDrop,
) {
    unsafe { ::core::ptr::drop_in_place(__self) };
}
const _: () = assert!(::core::mem::offset_of!(::async_fn_golden::StructWithDrop, field) == 0);
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_add(
    x: i32,
    y: i32,
    __ret_ptr: *mut ::crubit_support::dyn_erased_future::DynErasedFuture<'_>,
) -> () {
    unsafe {
        __ret_ptr.write(::crubit_support::dyn_erased_future::DynErasedFuture::new(
            ::async_fn_golden::add(x, y),
        ));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_do_unothing(
    __ret_ptr: *mut ::crubit_support::dyn_erased_future::DynErasedFuture<'_>,
) -> () {
    unsafe {
        __ret_ptr.write(::crubit_support::dyn_erased_future::DynErasedFuture::new(
            ::async_fn_golden::do_nothing(),
        ));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_pend_u5_utimes(
    __ret_ptr: *mut ::crubit_support::dyn_erased_future::DynErasedFuture<'_>,
) -> () {
    unsafe {
        __ret_ptr.write(::crubit_support::dyn_erased_future::DynErasedFuture::new(
            ::async_fn_golden::pend_5_times(),
        ));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_return_ucpp_ulayout_uequivalent(
    x: i32,
    __ret_ptr: *mut ::crubit_support::dyn_erased_future::DynErasedFuture<'_>,
) -> () {
    unsafe {
        __ret_ptr.write(::crubit_support::dyn_erased_future::DynErasedFuture::new(
            ::async_fn_golden::return_cpp_layout_equivalent(x),
        ));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_return_uimpl_ufuture(
    x: i32,
    __ret_ptr: *mut ::crubit_support::dyn_erased_future::DynErasedFuture<'_>,
) -> () {
    unsafe {
        __ret_ptr.write(::crubit_support::dyn_erased_future::DynErasedFuture::new(
            ::async_fn_golden::return_impl_future(x),
        ));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_return_upin_ubox_udyn_ufuture(
    x: i32,
    __ret_ptr: *mut ::crubit_support::dyn_erased_future::DynErasedFuture<'_>,
) -> () {
    unsafe {
        __ret_ptr.write(::crubit_support::dyn_erased_future::DynErasedFuture::new(
            ::async_fn_golden::return_pin_box_dyn_future(x),
        ));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_return_ustruct_uwith_udrop(
    x: i32,
    __ret_ptr: *mut ::crubit_support::dyn_erased_future::DynErasedFuture<'_>,
) -> () {
    unsafe {
        __ret_ptr.write(::crubit_support::dyn_erased_future::DynErasedFuture::new(
            ::async_fn_golden::return_struct_with_drop(x),
        ));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_return_uunmovable(
    x: i32,
    __ret_ptr: *mut ::crubit_support::dyn_erased_future::DynErasedFuture<'_>,
) -> () {
    unsafe {
        __ret_ptr.write(::crubit_support::dyn_erased_future::DynErasedFuture::new(
            ::async_fn_golden::return_unmovable(x),
        ));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_sum_uslice(
    slice: __crubit::ByPtr<&'static [i32]>,
    __ret_ptr: *mut ::crubit_support::dyn_erased_future::DynErasedFuture<'_>,
) -> () {
    unsafe {
        let slice = slice.take();
        __ret_ptr.write(::crubit_support::dyn_erased_future::DynErasedFuture::new(
            ::async_fn_golden::sum_slice(slice),
        ));
    }
}
