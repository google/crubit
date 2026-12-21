// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

// Automatically @generated C++ bindings for the following Rust crate:
// arrays_golden

#![allow(unused_unsafe, deprecated, non_snake_case, unreachable_code)]
#![allow(improper_ctypes_definitions)]
#![deny(warnings)]

extern crate alloc;
extern crate core;
#[allow(unused_imports)]
use ::crubit_support::internal as __crubit;

const _: () = assert!(::core::mem::size_of::<::arrays_golden::ArrayStruct>() == 8);
const _: () = assert!(::core::mem::align_of::<::arrays_golden::ArrayStruct>() == 4);
const _: () = assert!(::core::mem::offset_of!(::arrays_golden::ArrayStruct, array) == 0);
const _: () = assert!(::core::mem::size_of::<::arrays_golden::EmptyArrayDropStruct>() == 8);
const _: () = assert!(::core::mem::align_of::<::arrays_golden::EmptyArrayDropStruct>() == 4);
#[unsafe(no_mangle)]
extern "C" fn __crubit_thunk_Drop_udrop_uarrays_ugolden_x0000003a_x0000003aEmptyArrayDropStruct(
    __self: *mut ::arrays_golden::EmptyArrayDropStruct,
) {
    unsafe { ::core::ptr::drop_in_place(__self) };
}
const _: () = assert!(::core::mem::offset_of!(::arrays_golden::EmptyArrayDropStruct, x) == 0);
const _: () = assert!(::core::mem::offset_of!(::arrays_golden::EmptyArrayDropStruct, y) == 4);
const _: () = assert!(::core::mem::offset_of!(::arrays_golden::EmptyArrayDropStruct, empty) == 6);
const _: () = assert!(::core::mem::size_of::<::arrays_golden::EmptyArrayStruct>() == 4);
const _: () = assert!(::core::mem::align_of::<::arrays_golden::EmptyArrayStruct>() == 4);
const _: () = assert!(::core::mem::offset_of!(::arrays_golden::EmptyArrayStruct, x) == 0);
const _: () = assert!(::core::mem::offset_of!(::arrays_golden::EmptyArrayStruct, empty) == 4);
const _: () = assert!(::core::mem::size_of::<::arrays_golden::HasDrop>() == 4);
const _: () = assert!(::core::mem::align_of::<::arrays_golden::HasDrop>() == 4);
#[unsafe(no_mangle)]
extern "C" fn __crubit_thunk_Drop_udrop_uarrays_ugolden_x0000003a_x0000003aHasDrop(
    __self: *mut ::arrays_golden::HasDrop,
) {
    unsafe { ::core::ptr::drop_in_place(__self) };
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_new(
    x: i32,
    __ret_ptr: __crubit::Return<::arrays_golden::HasDrop>,
) -> () {
    unsafe {
        __ret_ptr.write(::arrays_golden::HasDrop::new(x));
    }
}
const _: () = assert!(::core::mem::offset_of!(::arrays_golden::HasDrop, x) == 0);
const _: () = assert!(::core::mem::size_of::<::arrays_golden::HasDropAndDefault>() == 4);
const _: () = assert!(::core::mem::align_of::<::arrays_golden::HasDropAndDefault>() == 4);
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_Default_udefault_uarrays_ugolden_x0000003a_x0000003aHasDropAndDefault(
    __ret_ptr: __crubit::Return<::arrays_golden::HasDropAndDefault>,
) -> () {
    unsafe {
        __ret_ptr
            .write(<::arrays_golden::HasDropAndDefault as ::core::default::Default>::default());
    }
}
#[unsafe(no_mangle)]
extern "C" fn __crubit_thunk_Drop_udrop_uarrays_ugolden_x0000003a_x0000003aHasDropAndDefault(
    __self: *mut ::arrays_golden::HasDropAndDefault,
) {
    unsafe { ::core::ptr::drop_in_place(__self) };
}
const _: () = assert!(::core::mem::offset_of!(::arrays_golden::HasDropAndDefault, x) == 0);
const _: () = assert!(::core::mem::size_of::<::arrays_golden::HasDropArrayStruct>() == 8);
const _: () = assert!(::core::mem::align_of::<::arrays_golden::HasDropArrayStruct>() == 4);
#[unsafe(no_mangle)]
extern "C" fn __crubit_thunk_Drop_udrop_uarrays_ugolden_x0000003a_x0000003aHasDropArrayStruct(
    __self: *mut ::arrays_golden::HasDropArrayStruct,
) {
    unsafe { ::core::ptr::drop_in_place(__self) };
}
const _: () = assert!(::core::mem::offset_of!(::arrays_golden::HasDropArrayStruct, array) == 0);
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_create_uempty_uarray_udrop_ustruct(
    x: u32,
    y: u16,
    __ret_ptr: __crubit::Return<::arrays_golden::EmptyArrayDropStruct>,
) -> () {
    unsafe {
        __ret_ptr.write(::arrays_golden::create_empty_array_drop_struct(x, y));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_function_uwith_uarray_uid(
    array: __crubit::ByPtr<[i32; 2]>,
    __ret_ptr: __crubit::Return<[i32; 2]>,
) -> () {
    unsafe {
        let array = array.take();
        __ret_ptr.write(::arrays_golden::function_with_array_id(array));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_function_uwith_uarray_ustruct_uid(
    array_struct: __crubit::ByPtr<::arrays_golden::ArrayStruct>,
    __ret_ptr: __crubit::Return<::arrays_golden::ArrayStruct>,
) -> () {
    unsafe {
        let array_struct = array_struct.take();
        __ret_ptr.write(::arrays_golden::function_with_array_struct_id(array_struct));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_function_uwith_uarray_utuple_uid(
    array_tup: *const [*const core::ffi::c_void; 2usize],
    __ret_ptr: *mut core::ffi::c_void,
) -> () {
    unsafe {
        let array_tup = (
            {
                let array_tup_0: __crubit::ByPtr<[i32; 2]> =
                    ((*array_tup)[0usize] as *const __crubit::ByPtr<[i32; 2]>).read();
                let array_tup_0 = array_tup_0.take();
                array_tup_0
            },
            {
                let array_tup_1: __crubit::ByPtr<[i32; 2]> =
                    ((*array_tup)[1usize] as *const __crubit::ByPtr<[i32; 2]>).read();
                let array_tup_1 = array_tup_1.take();
                array_tup_1
            },
        );
        let (__rs_return_value_0, __rs_return_value_1) =
            ::arrays_golden::function_with_array_tuple_id(array_tup);
        let [__ret_ptr_0, __ret_ptr_1] = *(__ret_ptr as *mut [*mut core::ffi::c_void; 2usize]);
        ::core::ptr::write(__ret_ptr_0 as *mut _, __rs_return_value_0);
        ::core::ptr::write(__ret_ptr_1 as *mut _, __rs_return_value_1);
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_function_uwith_uconst_uarray_uptr_uid(
    array_ptr: *const [i32; 2],
) -> *const [i32; 2] {
    unsafe { ::arrays_golden::function_with_const_array_ptr_id(array_ptr) }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_function_uwith_uempty_uarray(
    array: __crubit::ByPtr<[i32; 0]>,
    __ret_ptr: __crubit::Return<[i32; 0]>,
) -> () {
    unsafe {
        let array = array.take();
        __ret_ptr.write(::arrays_golden::function_with_empty_array(array));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_function_uwith_uhas_udrop_uand_udefault_uarray_uid(
    array: __crubit::ByPtr<[::arrays_golden::HasDropAndDefault; 2]>,
    __ret_ptr: __crubit::Return<[::arrays_golden::HasDropAndDefault; 2]>,
) -> () {
    unsafe {
        let array = array.take();
        __ret_ptr.write(::arrays_golden::function_with_has_drop_and_default_array_id(array));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_function_uwith_uhas_udrop_uarray_uid(
    array: __crubit::ByPtr<[::arrays_golden::HasDrop; 2]>,
    __ret_ptr: __crubit::Return<[::arrays_golden::HasDrop; 2]>,
) -> () {
    unsafe {
        let array = array.take();
        __ret_ptr.write(::arrays_golden::function_with_has_drop_array_id(array));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_function_uwith_uhas_udrop_uarray_ustruct_uarray_uid(
    array: __crubit::ByPtr<[::arrays_golden::HasDropArrayStruct; 2]>,
    __ret_ptr: __crubit::Return<[::arrays_golden::HasDropArrayStruct; 2]>,
) -> () {
    unsafe {
        let array = array.take();
        __ret_ptr.write(::arrays_golden::function_with_has_drop_array_struct_array_id(array));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_function_uwith_uhas_udrop_uarray_utuple_uarray_uid(
    array: __crubit::ByPtr<[([::arrays_golden::HasDrop; 2], i32); 2]>,
    __ret_ptr: __crubit::Return<[([::arrays_golden::HasDrop; 2], i32); 2]>,
) -> () {
    unsafe {
        let array = array.take();
        __ret_ptr.write(::arrays_golden::function_with_has_drop_array_tuple_array_id(array));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_function_uwith_uhas_udrop_uarray_utuple_uid(
    tuple: *const [*const core::ffi::c_void; 2usize],
    __ret_ptr: *mut core::ffi::c_void,
) -> () {
    unsafe {
        let tuple = (
            {
                let tuple_0: __crubit::ByPtr<[::arrays_golden::HasDrop; 2]> = ((*tuple)[0usize]
                    as *const __crubit::ByPtr<[::arrays_golden::HasDrop; 2]>)
                    .read();
                let tuple_0 = tuple_0.take();
                tuple_0
            },
            {
                let tuple_1: __crubit::ByPtr<[[::arrays_golden::HasDrop; 2]; 2]> =
                    ((*tuple)[1usize]
                        as *const __crubit::ByPtr<[[::arrays_golden::HasDrop; 2]; 2]>)
                        .read();
                let tuple_1 = tuple_1.take();
                tuple_1
            },
        );
        let (__rs_return_value_0, __rs_return_value_1) =
            ::arrays_golden::function_with_has_drop_array_tuple_id(tuple);
        let [__ret_ptr_0, __ret_ptr_1] = *(__ret_ptr as *mut [*mut core::ffi::c_void; 2usize]);
        ::core::ptr::write(__ret_ptr_0 as *mut _, __rs_return_value_0);
        ::core::ptr::write(__ret_ptr_1 as *mut _, __rs_return_value_1);
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_function_uwith_uhas_udrop_unested_utuple_unested_uarray_uid(
    array: __crubit::ByPtr<[[((::arrays_golden::HasDrop, i32), ::arrays_golden::HasDrop); 2]; 2]>,
    __ret_ptr: __crubit::Return<
        [[((::arrays_golden::HasDrop, i32), ::arrays_golden::HasDrop); 2]; 2],
    >,
) -> () {
    unsafe {
        let array = array.take();
        __ret_ptr
            .write(::arrays_golden::function_with_has_drop_nested_tuple_nested_array_id(array));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_function_uwith_uhas_udrop_uret_uonly(
    __ret_ptr: __crubit::Return<[::arrays_golden::HasDrop; 2]>,
) -> () {
    unsafe {
        __ret_ptr.write(::arrays_golden::function_with_has_drop_ret_only());
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_function_uwith_uhas_udrop_utuple_uarray_uid(
    array: __crubit::ByPtr<[(::arrays_golden::HasDrop, i32); 2]>,
    __ret_ptr: __crubit::Return<[(::arrays_golden::HasDrop, i32); 2]>,
) -> () {
    unsafe {
        let array = array.take();
        __ret_ptr.write(::arrays_golden::function_with_has_drop_tuple_array_id(array));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_function_uwith_uhas_udrop_utuple_uarray_utuple_uid(
    tuple: *const [*const core::ffi::c_void; 2usize],
    __ret_ptr: *mut core::ffi::c_void,
) -> () {
    unsafe {
        let tuple = (
            {
                let tuple_0: __crubit::ByPtr<[(::arrays_golden::HasDrop, i32); 2]> = ((*tuple)
                    [0usize]
                    as *const __crubit::ByPtr<[(::arrays_golden::HasDrop, i32); 2]>)
                    .read();
                let tuple_0 = tuple_0.take();
                tuple_0
            },
            {
                let tuple_1: i32 = ((*tuple)[1usize] as *const i32).read();
                tuple_1
            },
        );
        let (__rs_return_value_0, __rs_return_value_1) =
            ::arrays_golden::function_with_has_drop_tuple_array_tuple_id(tuple);
        let [__ret_ptr_0, __ret_ptr_1] = *(__ret_ptr as *mut [*mut core::ffi::c_void; 2usize]);
        ::core::ptr::write(__ret_ptr_0 as *mut _, __rs_return_value_0);
        ::core::ptr::write(__ret_ptr_1 as *mut _, __rs_return_value_1);
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_function_uwith_umut_uarray_unamed_usize_uptr_uid(
    array_ptr: *const [i32; 3],
) -> *const [i32; 3] {
    unsafe { ::arrays_golden::function_with_mut_array_named_size_ptr_id(array_ptr) }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_function_uwith_unested_uarrays(
    array: __crubit::ByPtr<[[i32; 2]; 2]>,
    __ret_ptr: __crubit::Return<[[i32; 2]; 2]>,
) -> () {
    unsafe {
        let array = array.take();
        __ret_ptr.write(::arrays_golden::function_with_nested_arrays(array));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_function_uwith_unested_udrop_udefault_uarrays(
    array: __crubit::ByPtr<[[::arrays_golden::HasDropAndDefault; 2]; 2]>,
    __ret_ptr: __crubit::Return<[[::arrays_golden::HasDropAndDefault; 2]; 2]>,
) -> () {
    unsafe {
        let array = array.take();
        __ret_ptr.write(::arrays_golden::function_with_nested_drop_default_arrays(array));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_function_uwith_unested_udroponly_uarrays(
    array: __crubit::ByPtr<[[::arrays_golden::HasDrop; 2]; 2]>,
    __ret_ptr: __crubit::Return<[[::arrays_golden::HasDrop; 2]; 2]>,
) -> () {
    unsafe {
        let array = array.take();
        __ret_ptr.write(::arrays_golden::function_with_nested_droponly_arrays(array));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_function_uwith_unested_unested_udroponly_uarrays(
    array: __crubit::ByPtr<[[[::arrays_golden::HasDrop; 2]; 2]; 2]>,
    __ret_ptr: __crubit::Return<[[[::arrays_golden::HasDrop; 2]; 2]; 2]>,
) -> () {
    unsafe {
        let array = array.take();
        __ret_ptr.write(::arrays_golden::function_with_nested_nested_droponly_arrays(array));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_function_uwith_utuple_uarray_uid(
    tup_array: __crubit::ByPtr<[(i32, i32); 2]>,
    __ret_ptr: __crubit::Return<[(i32, i32); 2]>,
) -> () {
    unsafe {
        let tup_array = tup_array.take();
        __ret_ptr.write(::arrays_golden::function_with_tuple_array_id(tup_array));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_has_udrop_uand_udefault_unonzero_udrop_ucount() -> usize {
    unsafe { ::arrays_golden::has_drop_and_default_nonzero_drop_count() }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_has_udrop_udrop_ucount() -> usize {
    unsafe { ::arrays_golden::has_drop_drop_count() }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_make_uhas_udrop_uarray_ustruct_uarray(
    first: i32,
    __ret_ptr: __crubit::Return<[::arrays_golden::HasDropArrayStruct; 2]>,
) -> () {
    unsafe {
        __ret_ptr.write(::arrays_golden::make_has_drop_array_struct_array(first));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_make_uhas_udrop_uarray_utuple_uarray(
    first: i32,
    __ret_ptr: __crubit::Return<[([::arrays_golden::HasDrop; 2], i32); 2]>,
) -> () {
    unsafe {
        __ret_ptr.write(::arrays_golden::make_has_drop_array_tuple_array(first));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_make_uhas_udrop_unested_utuple_unested_uarray(
    first: i32,
    __ret_ptr: __crubit::Return<
        [[((::arrays_golden::HasDrop, i32), ::arrays_golden::HasDrop); 2]; 2],
    >,
) -> () {
    unsafe {
        __ret_ptr.write(::arrays_golden::make_has_drop_nested_tuple_nested_array(first));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_make_uhas_udrop_utuple_uarray(
    first: i32,
    __ret_ptr: __crubit::Return<[(::arrays_golden::HasDrop, i32); 2]>,
) -> () {
    unsafe {
        __ret_ptr.write(::arrays_golden::make_has_drop_tuple_array(first));
    }
}
const _: () = assert!(
    ::core::mem::offset_of!(((::arrays_golden::HasDrop, i32,), ::arrays_golden::HasDrop,), 0) == 0
);
const _: () = assert!(
    ::core::mem::offset_of!(((::arrays_golden::HasDrop, i32,), ::arrays_golden::HasDrop,), 1) == 8
);
const _: () = assert!(::core::mem::offset_of!(([::arrays_golden::HasDrop; 2], i32,), 0) == 0);
const _: () = assert!(::core::mem::offset_of!(([::arrays_golden::HasDrop; 2], i32,), 1) == 8);
const _: () = assert!(::core::mem::offset_of!((::arrays_golden::HasDrop, i32,), 0) == 0);
const _: () = assert!(::core::mem::offset_of!((::arrays_golden::HasDrop, i32,), 1) == 4);
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_Default_udefault_u_x00000028i32_x0000002c_x00000020i32_x00000029(
    __ret_ptr: __crubit::Return<(i32, i32)>,
) -> () {
    unsafe {
        __ret_ptr.write(<(i32, i32) as ::core::default::Default>::default());
    }
}
const _: () = assert!(::core::mem::offset_of!((i32, i32,), 0) == 0);
const _: () = assert!(::core::mem::offset_of!((i32, i32,), 1) == 4);
