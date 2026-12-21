// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

// Automatically @generated C++ bindings for the following Rust crate:
// layout_compat_tuple_arrays_golden

#![allow(unused_unsafe, deprecated, non_snake_case, unreachable_code)]
#![allow(improper_ctypes_definitions)]
#![deny(warnings)]

extern crate alloc;
extern crate core;
#[allow(unused_imports)]
use ::crubit_support::internal as __crubit;

const _: () = assert!(::core::mem::size_of::<::layout_compat_tuple_arrays_golden::HasDrop>() == 4);
const _: () = assert!(::core::mem::align_of::<::layout_compat_tuple_arrays_golden::HasDrop>() == 4);
#[unsafe(no_mangle)]
extern "C" fn __crubit_thunk_Drop_udrop_ulayout_ucompat_utuple_uarrays_ugolden_x0000003a_x0000003aHasDrop(
    __self: *mut ::layout_compat_tuple_arrays_golden::HasDrop,
) {
    unsafe { ::core::ptr::drop_in_place(__self) };
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_new(
    x: i32,
    __ret_ptr: __crubit::Return<::layout_compat_tuple_arrays_golden::HasDrop>,
) -> () {
    unsafe {
        __ret_ptr.write(::layout_compat_tuple_arrays_golden::HasDrop::new(x));
    }
}
const _: () =
    assert!(::core::mem::offset_of!(::layout_compat_tuple_arrays_golden::HasDrop, x) == 0);
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_array_uof_utuples_uid(
    array: __crubit::ByPtr<[(::layout_compat_tuple_arrays_golden::HasDrop, i32); 2]>,
    __ret_ptr: __crubit::Return<[(::layout_compat_tuple_arrays_golden::HasDrop, i32); 2]>,
) -> () {
    unsafe {
        let array = array.take();
        __ret_ptr.write(::layout_compat_tuple_arrays_golden::array_of_tuples_id(array));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_has_udrop_udrop_ucount() -> usize {
    unsafe { ::layout_compat_tuple_arrays_golden::has_drop_drop_count() }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_make_uarray_uof_utuples(
    first: i32,
    __ret_ptr: __crubit::Return<[(::layout_compat_tuple_arrays_golden::HasDrop, i32); 2]>,
) -> () {
    unsafe {
        __ret_ptr.write(::layout_compat_tuple_arrays_golden::make_array_of_tuples(first));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_make_unested_utuple(
    first: i32,
    __ret_ptr: __crubit::Return<(
        (
            ::layout_compat_tuple_arrays_golden::HasDrop,
            [::layout_compat_tuple_arrays_golden::HasDrop; 2],
        ),
        i32,
    )>,
) -> () {
    unsafe {
        __ret_ptr.write(::layout_compat_tuple_arrays_golden::make_nested_tuple(first));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_make_utuple(
    x: i32,
    __ret_ptr: __crubit::Return<(::layout_compat_tuple_arrays_golden::HasDrop, i32)>,
) -> () {
    unsafe {
        __ret_ptr.write(::layout_compat_tuple_arrays_golden::make_tuple(x));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_make_utuple_uof_uarrays(
    first: i32,
    __ret_ptr: __crubit::Return<(
        [::layout_compat_tuple_arrays_golden::HasDrop; 2],
        [[::layout_compat_tuple_arrays_golden::HasDrop; 2]; 2],
    )>,
) -> () {
    unsafe {
        __ret_ptr.write(::layout_compat_tuple_arrays_golden::make_tuple_of_arrays(first));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_nested_utuple_uid(
    tuple: __crubit::ByPtr<(
        (
            ::layout_compat_tuple_arrays_golden::HasDrop,
            [::layout_compat_tuple_arrays_golden::HasDrop; 2],
        ),
        i32,
    )>,
    __ret_ptr: __crubit::Return<(
        (
            ::layout_compat_tuple_arrays_golden::HasDrop,
            [::layout_compat_tuple_arrays_golden::HasDrop; 2],
        ),
        i32,
    )>,
) -> () {
    unsafe {
        let tuple = tuple.take();
        __ret_ptr.write(::layout_compat_tuple_arrays_golden::nested_tuple_id(tuple));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_tuple_uid(
    tuple: __crubit::ByPtr<(::layout_compat_tuple_arrays_golden::HasDrop, i32)>,
    __ret_ptr: __crubit::Return<(::layout_compat_tuple_arrays_golden::HasDrop, i32)>,
) -> () {
    unsafe {
        let tuple = tuple.take();
        __ret_ptr.write(::layout_compat_tuple_arrays_golden::tuple_id(tuple));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_tuple_uof_uarrays_uid(
    tuple: __crubit::ByPtr<(
        [::layout_compat_tuple_arrays_golden::HasDrop; 2],
        [[::layout_compat_tuple_arrays_golden::HasDrop; 2]; 2],
    )>,
    __ret_ptr: __crubit::Return<(
        [::layout_compat_tuple_arrays_golden::HasDrop; 2],
        [[::layout_compat_tuple_arrays_golden::HasDrop; 2]; 2],
    )>,
) -> () {
    unsafe {
        let tuple = tuple.take();
        __ret_ptr.write(::layout_compat_tuple_arrays_golden::tuple_of_arrays_id(tuple));
    }
}
const _: () = assert!(
    ::core::mem::offset_of!(
        (
            (
                ::layout_compat_tuple_arrays_golden::HasDrop,
                [::layout_compat_tuple_arrays_golden::HasDrop; 2],
            ),
            i32,
        ),
        0
    ) == 0
);
const _: () = assert!(
    ::core::mem::offset_of!(
        (
            (
                ::layout_compat_tuple_arrays_golden::HasDrop,
                [::layout_compat_tuple_arrays_golden::HasDrop; 2],
            ),
            i32,
        ),
        1
    ) == 12
);
const _: () = assert!(
    ::core::mem::offset_of!(
        (
            [::layout_compat_tuple_arrays_golden::HasDrop; 2],
            [[::layout_compat_tuple_arrays_golden::HasDrop; 2]; 2],
        ),
        0
    ) == 0
);
const _: () = assert!(
    ::core::mem::offset_of!(
        (
            [::layout_compat_tuple_arrays_golden::HasDrop; 2],
            [[::layout_compat_tuple_arrays_golden::HasDrop; 2]; 2],
        ),
        1
    ) == 8
);
const _: () = assert!(
    ::core::mem::offset_of!(
        (
            ::layout_compat_tuple_arrays_golden::HasDrop,
            [::layout_compat_tuple_arrays_golden::HasDrop; 2],
        ),
        0
    ) == 0
);
const _: () = assert!(
    ::core::mem::offset_of!(
        (
            ::layout_compat_tuple_arrays_golden::HasDrop,
            [::layout_compat_tuple_arrays_golden::HasDrop; 2],
        ),
        1
    ) == 4
);
const _: () =
    assert!(::core::mem::offset_of!((::layout_compat_tuple_arrays_golden::HasDrop, i32,), 0) == 0);
const _: () =
    assert!(::core::mem::offset_of!((::layout_compat_tuple_arrays_golden::HasDrop, i32,), 1) == 4);
