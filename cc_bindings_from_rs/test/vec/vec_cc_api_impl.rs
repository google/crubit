// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

// Automatically @generated C++ bindings for the following Rust crate:
// vec_golden

#![allow(unused_unsafe, deprecated, non_snake_case, unreachable_code)]
#![allow(improper_ctypes_definitions)]
#![deny(warnings)]

extern crate alloc;
extern crate core;
#[allow(unused_imports)]
use ::crubit_support::internal as __crubit;

const _: () = assert!(::core::mem::size_of::<::vec_golden::MoveOnly>() == 8);
const _: () = assert!(::core::mem::align_of::<::vec_golden::MoveOnly>() == 8);
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_Default_udefault_uvec_ugolden_x0000003a_x0000003aMoveOnly(
    __ret_ptr: __crubit::Return<::vec_golden::MoveOnly>,
) -> () {
    unsafe {
        __ret_ptr.write(<::vec_golden::MoveOnly as ::core::default::Default>::default());
    }
}
#[unsafe(no_mangle)]
extern "C" fn __crubit_thunk_Drop_udrop_uvec_ugolden_x0000003a_x0000003aMoveOnly(
    __self: *mut ::vec_golden::MoveOnly,
) {
    unsafe { ::core::ptr::drop_in_place(__self) };
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_new(__ret_ptr: __crubit::Return<::vec_golden::MoveOnly>) -> () {
    unsafe {
        __ret_ptr.write(::vec_golden::MoveOnly::new());
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_strong_ucount(
    __self: &'static ::vec_golden::MoveOnly,
) -> usize {
    unsafe { ::vec_golden::MoveOnly::strong_count(__self) }
}
const _: () = assert!(::core::mem::size_of::<::vec_golden::NonDefault>() == 4);
const _: () = assert!(::core::mem::align_of::<::vec_golden::NonDefault>() == 4);
#[unsafe(no_mangle)]
extern "C" fn __crubit_thunk_Drop_udrop_uvec_ugolden_x0000003a_x0000003aNonDefault(
    __self: *mut ::vec_golden::NonDefault,
) {
    unsafe { ::core::ptr::drop_in_place(__self) };
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_Clone_uclone_uvec_ugolden_x0000003a_x0000003aNonDefault(
    __self: &'static ::vec_golden::NonDefault,
    __ret_ptr: __crubit::Return<::vec_golden::NonDefault>,
) -> () {
    unsafe {
        __ret_ptr.write(<::vec_golden::NonDefault as ::core::clone::Clone>::clone(__self));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_Clone_uclone_ufrom_uvec_ugolden_x0000003a_x0000003aNonDefault(
    __self: &'static mut ::vec_golden::NonDefault,
    source: &'static ::vec_golden::NonDefault,
) -> () {
    unsafe { <::vec_golden::NonDefault as ::core::clone::Clone>::clone_from(__self, source) }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_new(
    value: i32,
    __ret_ptr: __crubit::Return<::vec_golden::NonDefault>,
) -> () {
    unsafe {
        __ret_ptr.write(::vec_golden::NonDefault::new(value));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_value(__self: &'static ::vec_golden::NonDefault) -> i32 {
    unsafe { ::vec_golden::NonDefault::value(__self) }
}
const _: () = assert!(::core::mem::size_of::<::vec_golden::RustVecOwner>() == 24);
const _: () = assert!(::core::mem::align_of::<::vec_golden::RustVecOwner>() == 8);
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_Default_udefault_uvec_ugolden_x0000003a_x0000003aRustVecOwner(
    __ret_ptr: __crubit::Return<::vec_golden::RustVecOwner>,
) -> () {
    unsafe {
        __ret_ptr.write(<::vec_golden::RustVecOwner as ::core::default::Default>::default());
    }
}
#[unsafe(no_mangle)]
extern "C" fn __crubit_thunk_Drop_udrop_uvec_ugolden_x0000003a_x0000003aRustVecOwner(
    __self: *mut ::vec_golden::RustVecOwner,
) {
    unsafe { ::core::ptr::drop_in_place(__self) };
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_new(
    __ret_ptr: __crubit::Return<::vec_golden::RustVecOwner>,
) -> () {
    unsafe {
        __ret_ptr.write(::vec_golden::RustVecOwner::new());
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_vec_umut(
    __self: &'static mut ::vec_golden::RustVecOwner,
) -> &'static mut ::alloc::vec::Vec<i32> {
    unsafe { ::vec_golden::RustVecOwner::vec_mut(__self) }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_len(__self: &'static ::vec_golden::RustVecOwner) -> usize {
    unsafe { ::vec_golden::RustVecOwner::len(__self) }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_is_uempty(__self: &'static ::vec_golden::RustVecOwner) -> bool {
    unsafe { ::vec_golden::RustVecOwner::is_empty(__self) }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_element(
    __self: &'static ::vec_golden::RustVecOwner,
    index: usize,
) -> i32 {
    unsafe { ::vec_golden::RustVecOwner::element(__self, index) }
}
const _: () = assert!(::core::mem::size_of::<::vec_golden::StructWithVec>() == 24);
const _: () = assert!(::core::mem::align_of::<::vec_golden::StructWithVec>() == 8);
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_new(
    val: i32,
    __ret_ptr: __crubit::Return<::vec_golden::StructWithVec>,
) -> () {
    unsafe {
        __ret_ptr.write(::vec_golden::StructWithVec::new(val));
    }
}
const _: () = assert!(::core::mem::offset_of!(::vec_golden::StructWithVec, v) == 0);
const _: () = assert!(::core::mem::size_of::<::vec_golden::Tracked>() == 8);
const _: () = assert!(::core::mem::align_of::<::vec_golden::Tracked>() == 8);
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_Default_udefault_uvec_ugolden_x0000003a_x0000003aTracked(
    __ret_ptr: __crubit::Return<::vec_golden::Tracked>,
) -> () {
    unsafe {
        __ret_ptr.write(<::vec_golden::Tracked as ::core::default::Default>::default());
    }
}
#[unsafe(no_mangle)]
extern "C" fn __crubit_thunk_Drop_udrop_uvec_ugolden_x0000003a_x0000003aTracked(
    __self: *mut ::vec_golden::Tracked,
) {
    unsafe { ::core::ptr::drop_in_place(__self) };
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_Clone_uclone_uvec_ugolden_x0000003a_x0000003aTracked(
    __self: &'static ::vec_golden::Tracked,
    __ret_ptr: __crubit::Return<::vec_golden::Tracked>,
) -> () {
    unsafe {
        __ret_ptr.write(<::vec_golden::Tracked as ::core::clone::Clone>::clone(__self));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_Clone_uclone_ufrom_uvec_ugolden_x0000003a_x0000003aTracked(
    __self: &'static mut ::vec_golden::Tracked,
    source: &'static ::vec_golden::Tracked,
) -> () {
    unsafe { <::vec_golden::Tracked as ::core::clone::Clone>::clone_from(__self, source) }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_new(__ret_ptr: __crubit::Return<::vec_golden::Tracked>) -> () {
    unsafe {
        __ret_ptr.write(::vec_golden::Tracked::new());
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_strong_ucount(__self: &'static ::vec_golden::Tracked) -> usize {
    unsafe { ::vec_golden::Tracked::strong_count(__self) }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_drop_uvec(_v: __crubit::ByPtr<::alloc::vec::Vec<i32>>) -> () {
    unsafe {
        let _v = _v.take();
        ::vec_golden::drop_vec(_v)
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_return_ugrown_uvec(
    __ret_ptr: __crubit::Return<::alloc::vec::Vec<i32>>,
) -> () {
    unsafe {
        __ret_ptr.write(::vec_golden::return_grown_vec());
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_return_uu8_uvec(
    __ret_ptr: __crubit::Return<::alloc::vec::Vec<u8>>,
) -> () {
    unsafe {
        __ret_ptr.write(::vec_golden::return_u8_vec());
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_return_uvec(
    __ret_ptr: __crubit::Return<::alloc::vec::Vec<i32>>,
) -> () {
    unsafe {
        __ret_ptr.write(::vec_golden::return_vec());
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_rust_uadd_uelements(
    v: &'static mut ::alloc::vec::Vec<i32>,
) -> () {
    unsafe { ::vec_golden::rust_add_elements(v) }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_take_umove_uonly_uvec(
    v: __crubit::ByPtr<::alloc::vec::Vec<::vec_golden::MoveOnly>>,
) -> usize {
    unsafe {
        let v = v.take();
        ::vec_golden::take_move_only_vec(v)
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_take_unon_udefault_uvec(
    v: __crubit::ByPtr<::alloc::vec::Vec<::vec_golden::NonDefault>>,
) -> usize {
    unsafe {
        let v = v.take();
        ::vec_golden::take_non_default_vec(v)
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_take_utracked_uvec(
    v: __crubit::ByPtr<::alloc::vec::Vec<::vec_golden::Tracked>>,
) -> usize {
    unsafe {
        let v = v.take();
        ::vec_golden::take_tracked_vec(v)
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_take_uvec(v: __crubit::ByPtr<::alloc::vec::Vec<i32>>) -> i32 {
    unsafe {
        let v = v.take();
        ::vec_golden::take_vec(v)
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_Clone_uclone_ustd_x0000003a_x0000003avec_x0000003a_x0000003aVec_x0000003ci32_x0000003e(
    __self: &'static ::alloc::vec::Vec<i32>,
    __ret_ptr: __crubit::Return<::alloc::vec::Vec<i32>>,
) -> () {
    unsafe {
        __ret_ptr.write(<::alloc::vec::Vec<i32> as ::core::clone::Clone>::clone(__self));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_Clone_uclone_ufrom_ustd_x0000003a_x0000003avec_x0000003a_x0000003aVec_x0000003ci32_x0000003e(
    __self: &'static mut ::alloc::vec::Vec<i32>,
    source: &'static ::alloc::vec::Vec<i32>,
) -> () {
    unsafe { <::alloc::vec::Vec<i32> as ::core::clone::Clone>::clone_from(__self, source) }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_Clone_uclone_ustd_x0000003a_x0000003avec_x0000003a_x0000003aVec_x0000003cu8_x0000003e(
    __self: &'static ::alloc::vec::Vec<u8>,
    __ret_ptr: __crubit::Return<::alloc::vec::Vec<u8>>,
) -> () {
    unsafe {
        __ret_ptr.write(<::alloc::vec::Vec<u8> as ::core::clone::Clone>::clone(__self));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_Clone_uclone_ufrom_ustd_x0000003a_x0000003avec_x0000003a_x0000003aVec_x0000003cu8_x0000003e(
    __self: &'static mut ::alloc::vec::Vec<u8>,
    source: &'static ::alloc::vec::Vec<u8>,
) -> () {
    unsafe { <::alloc::vec::Vec<u8> as ::core::clone::Clone>::clone_from(__self, source) }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_Clone_uclone_ustd_x0000003a_x0000003avec_x0000003a_x0000003aVec_x0000003cvec_ugolden_x0000003a_x0000003aNonDefault_x0000003e(
    __self: &'static ::alloc::vec::Vec<::vec_golden::NonDefault>,
    __ret_ptr: __crubit::Return<::alloc::vec::Vec<::vec_golden::NonDefault>>,
) -> () {
    unsafe {
        __ret_ptr.write(
            <::alloc::vec::Vec<::vec_golden::NonDefault> as ::core::clone::Clone>::clone(__self),
        );
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_Clone_uclone_ufrom_ustd_x0000003a_x0000003avec_x0000003a_x0000003aVec_x0000003cvec_ugolden_x0000003a_x0000003aNonDefault_x0000003e(
    __self: &'static mut ::alloc::vec::Vec<::vec_golden::NonDefault>,
    source: &'static ::alloc::vec::Vec<::vec_golden::NonDefault>,
) -> () {
    unsafe {
        <::alloc::vec::Vec<::vec_golden::NonDefault> as ::core::clone::Clone>::clone_from(
            __self, source,
        )
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_Clone_uclone_ustd_x0000003a_x0000003avec_x0000003a_x0000003aVec_x0000003cvec_ugolden_x0000003a_x0000003aTracked_x0000003e(
    __self: &'static ::alloc::vec::Vec<::vec_golden::Tracked>,
    __ret_ptr: __crubit::Return<::alloc::vec::Vec<::vec_golden::Tracked>>,
) -> () {
    unsafe {
        __ret_ptr.write(<::alloc::vec::Vec<::vec_golden::Tracked> as ::core::clone::Clone>::clone(
            __self,
        ));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_Clone_uclone_ufrom_ustd_x0000003a_x0000003avec_x0000003a_x0000003aVec_x0000003cvec_ugolden_x0000003a_x0000003aTracked_x0000003e(
    __self: &'static mut ::alloc::vec::Vec<::vec_golden::Tracked>,
    source: &'static ::alloc::vec::Vec<::vec_golden::Tracked>,
) -> () {
    unsafe {
        <::alloc::vec::Vec<::vec_golden::Tracked> as ::core::clone::Clone>::clone_from(
            __self, source,
        )
    }
}
