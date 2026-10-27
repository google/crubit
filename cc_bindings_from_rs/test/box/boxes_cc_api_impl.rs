// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

// Automatically @generated C++ bindings for the following Rust crate:
// boxes_golden

#![allow(unused_unsafe, deprecated, non_snake_case, unreachable_code)]
#![allow(improper_ctypes_definitions)]
#![deny(warnings)]

extern crate alloc;
extern crate core;
const _: () = assert!(::core::mem::size_of::<::boxes_golden::Holder>() == 8);
const _: () = assert!(::core::mem::align_of::<::boxes_golden::Holder>() == 8);
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_Default_udefault_uboxes_ugolden_x0000003a_x0000003aHolder(
    __ret_ptr: *mut ::boxes_golden::Holder,
) -> () {
    unsafe {
        __ret_ptr.write(<::boxes_golden::Holder as ::core::default::Default>::default());
    }
}
#[unsafe(no_mangle)]
extern "C" fn __crubit_thunk_Drop_udrop_uboxes_ugolden_x0000003a_x0000003aHolder(
    __self: *mut ::boxes_golden::Holder,
) {
    unsafe { ::core::ptr::drop_in_place(__self) };
}
const _: () = assert!(::core::mem::offset_of!(::boxes_golden::Holder, b) == 0);
const _: () = assert!(::core::mem::size_of::<::boxes_golden::NotUnpin>() == 4);
const _: () = assert!(::core::mem::align_of::<::boxes_golden::NotUnpin>() == 4);
const _: () = assert!(::core::mem::offset_of!(::boxes_golden::NotUnpin, val) == 0);
const _: () = assert!(::core::mem::size_of::<::boxes_golden::OptHolder>() == 8);
const _: () = assert!(::core::mem::align_of::<::boxes_golden::OptHolder>() == 8);
#[unsafe(no_mangle)]
extern "C" fn __crubit_thunk_Drop_udrop_uboxes_ugolden_x0000003a_x0000003aOptHolder(
    __self: *mut ::boxes_golden::OptHolder,
) {
    unsafe { ::core::ptr::drop_in_place(__self) };
}
const _: () = assert!(::core::mem::offset_of!(::boxes_golden::OptHolder, o) == 0);
const _: () = assert!(::core::mem::size_of::<::boxes_golden::Point>() == 8);
const _: () = assert!(::core::mem::align_of::<::boxes_golden::Point>() == 4);
const _: () = assert!(::core::mem::offset_of!(::boxes_golden::Point, x) == 0);
const _: () = assert!(::core::mem::offset_of!(::boxes_golden::Point, y) == 4);
const _: () = assert!(::core::mem::size_of::<::boxes_golden::Tracked>() == 8);
const _: () = assert!(::core::mem::align_of::<::boxes_golden::Tracked>() == 8);
#[unsafe(no_mangle)]
extern "C" fn __crubit_thunk_Drop_udrop_uboxes_ugolden_x0000003a_x0000003aTracked(
    __self: *mut ::boxes_golden::Tracked,
) {
    unsafe { ::core::ptr::drop_in_place(__self) };
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_Clone_uclone_uboxes_ugolden_x0000003a_x0000003aTracked(
    __self: &'static ::boxes_golden::Tracked,
    __ret_ptr: *mut ::boxes_golden::Tracked,
) -> () {
    unsafe {
        __ret_ptr.write(<::boxes_golden::Tracked as ::core::clone::Clone>::clone(__self));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_Clone_uclone_ufrom_uboxes_ugolden_x0000003a_x0000003aTracked(
    __self: &'static mut ::boxes_golden::Tracked,
    source: &'static ::boxes_golden::Tracked,
) -> () {
    unsafe { <::boxes_golden::Tracked as ::core::clone::Clone>::clone_from(__self, source) }
}
const _: () = assert!(::core::mem::size_of::<::boxes_golden::UnmovableHolder>() == 8);
const _: () = assert!(::core::mem::align_of::<::boxes_golden::UnmovableHolder>() == 8);
#[unsafe(no_mangle)]
extern "C" fn __crubit_thunk_Drop_udrop_uboxes_ugolden_x0000003a_x0000003aUnmovableHolder(
    __self: *mut ::boxes_golden::UnmovableHolder,
) {
    unsafe { ::core::ptr::drop_in_place(__self) };
}
const _: () = assert!(::core::mem::offset_of!(::boxes_golden::UnmovableHolder, b) == 0);
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_clone_uhandle(
    t: &'static ::boxes_golden::Tracked,
    __ret_ptr: *mut ::boxes_golden::Tracked,
) -> () {
    unsafe {
        __ret_ptr.write(::boxes_golden::clone_handle(t));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_holder_uvalue(h: &'static ::boxes_golden::Holder) -> i32 {
    unsafe { ::boxes_golden::holder_value(h) }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_make_uholder(__ret_ptr: *mut ::boxes_golden::Holder) -> () {
    unsafe {
        __ret_ptr.write(::boxes_golden::make_holder());
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_make_uunmovable_uholder(
    __ret_ptr: *mut ::boxes_golden::UnmovableHolder,
) -> () {
    unsafe {
        __ret_ptr.write(::boxes_golden::make_unmovable_holder());
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_tracked_ustrong_ucount(
    t: &'static ::boxes_golden::Tracked,
) -> usize {
    unsafe { ::boxes_golden::tracked_strong_count(t) }
}
