// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

// Automatically @generated C++ bindings for the following Rust crate:
// tuple_structs_golden

#![allow(unused_unsafe, deprecated, non_snake_case, unreachable_code)]
#![allow(improper_ctypes_definitions)]
#![deny(warnings)]

extern crate alloc;
extern crate core;
#[allow(unused_imports)]
use ::crubit_support::internal as __crubit;

const _: () = assert!(::core::mem::size_of::<::tuple_structs_golden::CloneNoDefault>() == 8);
const _: () = assert!(::core::mem::align_of::<::tuple_structs_golden::CloneNoDefault>() == 8);
#[unsafe(no_mangle)]
extern "C" fn __crubit_thunk_Drop_udrop_utuple_ustructs_ugolden_x0000003a_x0000003aCloneNoDefault(
    __self: *mut ::tuple_structs_golden::CloneNoDefault,
) {
    unsafe { ::core::ptr::drop_in_place(__self) };
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_Clone_uclone_utuple_ustructs_ugolden_x0000003a_x0000003aCloneNoDefault(
    __self: &'static ::tuple_structs_golden::CloneNoDefault,
    __ret_ptr: __crubit::Return<::tuple_structs_golden::CloneNoDefault>,
) -> () {
    unsafe {
        __ret_ptr
            .write(<::tuple_structs_golden::CloneNoDefault as ::core::clone::Clone>::clone(__self));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_Clone_uclone_ufrom_utuple_ustructs_ugolden_x0000003a_x0000003aCloneNoDefault(
    __self: &'static mut ::tuple_structs_golden::CloneNoDefault,
    source: &'static ::tuple_structs_golden::CloneNoDefault,
) -> () {
    unsafe {
        <::tuple_structs_golden::CloneNoDefault as ::core::clone::Clone>::clone_from(__self, source)
    }
}
const _: () = assert!(::core::mem::offset_of!(::tuple_structs_golden::CloneNoDefault, value) == 0);
const _: () = assert!(::core::mem::size_of::<::tuple_structs_golden::CopyNoDefault>() == 4);
const _: () = assert!(::core::mem::align_of::<::tuple_structs_golden::CopyNoDefault>() == 4);
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_create(
    value: i32,
    __ret_ptr: __crubit::Return<::tuple_structs_golden::CopyNoDefault>,
) -> () {
    unsafe {
        __ret_ptr.write(::tuple_structs_golden::CopyNoDefault::create(value));
    }
}
const _: () = assert!(::core::mem::offset_of!(::tuple_structs_golden::CopyNoDefault, value) == 0);
const _: () =
    assert!(::core::mem::size_of::<::tuple_structs_golden::DefaultAndCloneNoUnpin>() == 4);
const _: () =
    assert!(::core::mem::align_of::<::tuple_structs_golden::DefaultAndCloneNoUnpin>() == 4);
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_Default_udefault_utuple_ustructs_ugolden_x0000003a_x0000003aDefaultAndCloneNoUnpin(
    __ret_ptr: __crubit::Return<::tuple_structs_golden::DefaultAndCloneNoUnpin>,
) -> () {
    unsafe {
        __ret_ptr.write(
            <::tuple_structs_golden::DefaultAndCloneNoUnpin as ::core::default::Default>::default(),
        );
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_Clone_uclone_utuple_ustructs_ugolden_x0000003a_x0000003aDefaultAndCloneNoUnpin(
    __self: &'static ::tuple_structs_golden::DefaultAndCloneNoUnpin,
    __ret_ptr: __crubit::Return<::tuple_structs_golden::DefaultAndCloneNoUnpin>,
) -> () {
    unsafe {
        __ret_ptr.write(
            <::tuple_structs_golden::DefaultAndCloneNoUnpin as ::core::clone::Clone>::clone(__self),
        );
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_Clone_uclone_ufrom_utuple_ustructs_ugolden_x0000003a_x0000003aDefaultAndCloneNoUnpin(
    __self: &'static mut ::tuple_structs_golden::DefaultAndCloneNoUnpin,
    source: &'static ::tuple_structs_golden::DefaultAndCloneNoUnpin,
) -> () {
    unsafe {
        <::tuple_structs_golden::DefaultAndCloneNoUnpin as ::core::clone::Clone>::clone_from(
            __self, source,
        )
    }
}
const _: () =
    assert!(::core::mem::offset_of!(::tuple_structs_golden::DefaultAndCloneNoUnpin, value) == 0);
const _: () =
    assert!(::core::mem::offset_of!(::tuple_structs_golden::DefaultAndCloneNoUnpin, _marker) == 4);
const _: () = assert!(::core::mem::size_of::<::tuple_structs_golden::DefaultNoCopyNoClone>() == 4);
const _: () = assert!(::core::mem::align_of::<::tuple_structs_golden::DefaultNoCopyNoClone>() == 4);
const _: () =
    assert!(::core::mem::offset_of!(::tuple_structs_golden::DefaultNoCopyNoClone, value) == 0);
const _: () = assert!(::core::mem::size_of::<::tuple_structs_golden::DontMoveMe>() == 8);
const _: () = assert!(::core::mem::align_of::<::tuple_structs_golden::DontMoveMe>() == 8);
#[unsafe(no_mangle)]
extern "C" fn __crubit_thunk_Drop_udrop_utuple_ustructs_ugolden_x0000003a_x0000003aDontMoveMe(
    __self: *mut ::tuple_structs_golden::DontMoveMe,
) {
    unsafe { ::core::ptr::drop_in_place(__self) };
}
const _: () = assert!(::core::mem::offset_of!(::tuple_structs_golden::DontMoveMe, value) == 0);
const _: () = assert!(
    ::core::mem::size_of::<::tuple_structs_golden::InnerNestedTupleStructWithManualDefault>() == 2
);
const _: () = assert!(
    ::core::mem::align_of::<::tuple_structs_golden::InnerNestedTupleStructWithManualDefault>() == 2
);
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_Default_udefault_utuple_ustructs_ugolden_x0000003a_x0000003aInnerNestedTupleStructWithManualDefault(
    __ret_ptr: __crubit::Return<::tuple_structs_golden::InnerNestedTupleStructWithManualDefault>,
) -> () {
    unsafe {
        __ret_ptr.write(<::tuple_structs_golden::InnerNestedTupleStructWithManualDefault as::core::default::Default>::default());
    }
}
const _: () = assert!(
    ::core::mem::offset_of!(::tuple_structs_golden::InnerNestedTupleStructWithManualDefault, 0)
        == 0
);
const _: () = assert!(
    ::core::mem::size_of::<::tuple_structs_golden::NestedTupleStructWithManualDefault>() == 16
);
const _: () = assert!(
    ::core::mem::align_of::<::tuple_structs_golden::NestedTupleStructWithManualDefault>() == 4
);
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_Default_udefault_utuple_ustructs_ugolden_x0000003a_x0000003aNestedTupleStructWithManualDefault(
    __ret_ptr: __crubit::Return<::tuple_structs_golden::NestedTupleStructWithManualDefault>,
) -> () {
    unsafe {
        __ret_ptr.write(<::tuple_structs_golden::NestedTupleStructWithManualDefault as::core::default::Default>::default());
    }
}
const _: () = assert!(
    ::core::mem::offset_of!(::tuple_structs_golden::NestedTupleStructWithManualDefault, 0) == 0
);
const _: () = assert!(
    ::core::mem::offset_of!(::tuple_structs_golden::NestedTupleStructWithManualDefault, 1) == 12
);
const _: () = assert!(
    ::core::mem::size_of::<::tuple_structs_golden::PaddedTupleStructWithManualDefault>() == 8
);
const _: () = assert!(
    ::core::mem::align_of::<::tuple_structs_golden::PaddedTupleStructWithManualDefault>() == 4
);
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_Default_udefault_utuple_ustructs_ugolden_x0000003a_x0000003aPaddedTupleStructWithManualDefault(
    __ret_ptr: __crubit::Return<::tuple_structs_golden::PaddedTupleStructWithManualDefault>,
) -> () {
    unsafe {
        __ret_ptr.write(<::tuple_structs_golden::PaddedTupleStructWithManualDefault as::core::default::Default>::default());
    }
}
const _: () = assert!(
    ::core::mem::offset_of!(::tuple_structs_golden::PaddedTupleStructWithManualDefault, 1) == 0
);
const _: () = assert!(
    ::core::mem::offset_of!(::tuple_structs_golden::PaddedTupleStructWithManualDefault, 0) == 4
);
const _: () = assert!(
    ::core::mem::size_of::<::tuple_structs_golden::ReprCPaddedTupleStructWithManualDefault>() == 8
);
const _: () = assert!(
    ::core::mem::align_of::<::tuple_structs_golden::ReprCPaddedTupleStructWithManualDefault>() == 4
);
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_Default_udefault_utuple_ustructs_ugolden_x0000003a_x0000003aReprCPaddedTupleStructWithManualDefault(
    __ret_ptr: __crubit::Return<::tuple_structs_golden::ReprCPaddedTupleStructWithManualDefault>,
) -> () {
    unsafe {
        __ret_ptr.write(<::tuple_structs_golden::ReprCPaddedTupleStructWithManualDefault as::core::default::Default>::default());
    }
}
const _: () = assert!(
    ::core::mem::offset_of!(::tuple_structs_golden::ReprCPaddedTupleStructWithManualDefault, 0)
        == 0
);
const _: () = assert!(
    ::core::mem::offset_of!(::tuple_structs_golden::ReprCPaddedTupleStructWithManualDefault, 1)
        == 4
);
const _: () =
    assert!(::core::mem::size_of::<::tuple_structs_golden::TupleStructOnePrivateArg>() == 4);
const _: () =
    assert!(::core::mem::align_of::<::tuple_structs_golden::TupleStructOnePrivateArg>() == 4);
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_create(
    arg: i32,
    __ret_ptr: __crubit::Return<::tuple_structs_golden::TupleStructOnePrivateArg>,
) -> () {
    unsafe {
        __ret_ptr.write(::tuple_structs_golden::TupleStructOnePrivateArg::create(arg));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_get_uarg(
    __self: __crubit::ByPtr<::tuple_structs_golden::TupleStructOnePrivateArg>,
) -> i32 {
    unsafe {
        let __self = __self.take();
        ::tuple_structs_golden::TupleStructOnePrivateArg::get_arg(__self)
    }
}
const _: () =
    assert!(::core::mem::size_of::<::tuple_structs_golden::TupleStructOnePublicArg>() == 4);
const _: () =
    assert!(::core::mem::align_of::<::tuple_structs_golden::TupleStructOnePublicArg>() == 4);
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_create(
    arg: i32,
    __ret_ptr: __crubit::Return<::tuple_structs_golden::TupleStructOnePublicArg>,
) -> () {
    unsafe {
        __ret_ptr.write(::tuple_structs_golden::TupleStructOnePublicArg::create(arg));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_get_uarg(
    __self: __crubit::ByPtr<::tuple_structs_golden::TupleStructOnePublicArg>,
) -> i32 {
    unsafe {
        let __self = __self.take();
        ::tuple_structs_golden::TupleStructOnePublicArg::get_arg(__self)
    }
}
const _: () =
    assert!(::core::mem::offset_of!(::tuple_structs_golden::TupleStructOnePublicArg, 0) == 0);
const _: () = assert!(
    ::core::mem::size_of::<::tuple_structs_golden::TupleStructOnePublicArgOnePrivateArg>() == 8
);
const _: () = assert!(
    ::core::mem::align_of::<::tuple_structs_golden::TupleStructOnePublicArgOnePrivateArg>() == 4
);
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_create(
    first_arg: i32,
    second_arg: i32,
    __ret_ptr: __crubit::Return<::tuple_structs_golden::TupleStructOnePublicArgOnePrivateArg>,
) -> () {
    unsafe {
        __ret_ptr.write(::tuple_structs_golden::TupleStructOnePublicArgOnePrivateArg::create(
            first_arg, second_arg,
        ));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_get_usecond_uarg(
    __self: __crubit::ByPtr<::tuple_structs_golden::TupleStructOnePublicArgOnePrivateArg>,
) -> i32 {
    unsafe {
        let __self = __self.take();
        ::tuple_structs_golden::TupleStructOnePublicArgOnePrivateArg::get_second_arg(__self)
    }
}
const _: () = assert!(
    ::core::mem::offset_of!(::tuple_structs_golden::TupleStructOnePublicArgOnePrivateArg, 0) == 0
);
const _: () =
    assert!(::core::mem::size_of::<::tuple_structs_golden::TupleStructTwoPrivateArgs>() == 8);
const _: () =
    assert!(::core::mem::align_of::<::tuple_structs_golden::TupleStructTwoPrivateArgs>() == 4);
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_create(
    first_arg: i32,
    second_arg: i32,
    __ret_ptr: __crubit::Return<::tuple_structs_golden::TupleStructTwoPrivateArgs>,
) -> () {
    unsafe {
        __ret_ptr.write(::tuple_structs_golden::TupleStructTwoPrivateArgs::create(
            first_arg, second_arg,
        ));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_get_ufirst_uarg(
    __self: __crubit::ByPtr<::tuple_structs_golden::TupleStructTwoPrivateArgs>,
) -> i32 {
    unsafe {
        let __self = __self.take();
        ::tuple_structs_golden::TupleStructTwoPrivateArgs::get_first_arg(__self)
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_get_usecond_uarg(
    __self: __crubit::ByPtr<::tuple_structs_golden::TupleStructTwoPrivateArgs>,
) -> i32 {
    unsafe {
        let __self = __self.take();
        ::tuple_structs_golden::TupleStructTwoPrivateArgs::get_second_arg(__self)
    }
}
const _: () =
    assert!(::core::mem::size_of::<::tuple_structs_golden::TupleStructTwoPublicArgs>() == 8);
const _: () =
    assert!(::core::mem::align_of::<::tuple_structs_golden::TupleStructTwoPublicArgs>() == 4);
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_create(
    first_arg: i32,
    second_arg: i32,
    __ret_ptr: __crubit::Return<::tuple_structs_golden::TupleStructTwoPublicArgs>,
) -> () {
    unsafe {
        __ret_ptr
            .write(::tuple_structs_golden::TupleStructTwoPublicArgs::create(first_arg, second_arg));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_get_ufirst_uarg(
    __self: __crubit::ByPtr<::tuple_structs_golden::TupleStructTwoPublicArgs>,
) -> i32 {
    unsafe {
        let __self = __self.take();
        ::tuple_structs_golden::TupleStructTwoPublicArgs::get_first_arg(__self)
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_get_usecond_uarg(
    __self: __crubit::ByPtr<::tuple_structs_golden::TupleStructTwoPublicArgs>,
) -> i32 {
    unsafe {
        let __self = __self.take();
        ::tuple_structs_golden::TupleStructTwoPublicArgs::get_second_arg(__self)
    }
}
const _: () =
    assert!(::core::mem::offset_of!(::tuple_structs_golden::TupleStructTwoPublicArgs, 0) == 0);
const _: () =
    assert!(::core::mem::offset_of!(::tuple_structs_golden::TupleStructTwoPublicArgs, 1) == 4);
const _: () =
    assert!(::core::mem::size_of::<::tuple_structs_golden::TupleStructWithCloneNoDefault>() == 8);
const _: () =
    assert!(::core::mem::align_of::<::tuple_structs_golden::TupleStructWithCloneNoDefault>() == 8);
#[unsafe(no_mangle)]
extern "C" fn __crubit_thunk_Drop_udrop_utuple_ustructs_ugolden_x0000003a_x0000003aTupleStructWithCloneNoDefault(
    __self: *mut ::tuple_structs_golden::TupleStructWithCloneNoDefault,
) {
    unsafe { ::core::ptr::drop_in_place(__self) };
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_create(
    value: i32,
    __ret_ptr: __crubit::Return<::tuple_structs_golden::TupleStructWithCloneNoDefault>,
) -> () {
    unsafe {
        __ret_ptr.write(::tuple_structs_golden::TupleStructWithCloneNoDefault::create(value));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_get_uvalue(
    __self: &'static ::tuple_structs_golden::TupleStructWithCloneNoDefault,
) -> &'static i32 {
    unsafe { ::tuple_structs_golden::TupleStructWithCloneNoDefault::get_value(__self) }
}
const _: () =
    assert!(::core::mem::offset_of!(::tuple_structs_golden::TupleStructWithCloneNoDefault, 0) == 0);
const _: () = assert!(
    ::core::mem::size_of::<::tuple_structs_golden::TupleStructWithCppImmovableType>() == 16
);
const _: () = assert!(
    ::core::mem::align_of::<::tuple_structs_golden::TupleStructWithCppImmovableType>() == 8
);
#[unsafe(no_mangle)]
extern "C" fn __crubit_thunk_Drop_udrop_utuple_ustructs_ugolden_x0000003a_x0000003aTupleStructWithCppImmovableType(
    __self: *mut ::tuple_structs_golden::TupleStructWithCppImmovableType,
) {
    unsafe { ::core::ptr::drop_in_place(__self) };
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_create(
    first_arg: i32,
    second_arg: i32,
    __ret_ptr: __crubit::Return<::tuple_structs_golden::TupleStructWithCppImmovableType>,
) -> () {
    unsafe {
        __ret_ptr.write(::tuple_structs_golden::TupleStructWithCppImmovableType::create(
            first_arg, second_arg,
        ));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_get_ufirst_uarg(
    __self: &'static ::tuple_structs_golden::TupleStructWithCppImmovableType,
) -> i32 {
    unsafe { ::tuple_structs_golden::TupleStructWithCppImmovableType::get_first_arg(__self) }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_get_usecond_uarg(
    __self: &'static ::tuple_structs_golden::TupleStructWithCppImmovableType,
) -> &'static i32 {
    unsafe { ::tuple_structs_golden::TupleStructWithCppImmovableType::get_second_arg(__self) }
}
const _: () = assert!(
    ::core::mem::offset_of!(::tuple_structs_golden::TupleStructWithCppImmovableType, 1) == 0
);
const _: () = assert!(
    ::core::mem::offset_of!(::tuple_structs_golden::TupleStructWithCppImmovableType, 0) == 8
);
const _: () = assert!(
    ::core::mem::size_of::<::tuple_structs_golden::TupleStructWithDefaultAndCloneNoUnpin>() == 4
);
const _: () = assert!(
    ::core::mem::align_of::<::tuple_structs_golden::TupleStructWithDefaultAndCloneNoUnpin>() == 4
);
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_create(
    __ret_ptr: __crubit::Return<::tuple_structs_golden::TupleStructWithDefaultAndCloneNoUnpin>,
) -> () {
    unsafe {
        __ret_ptr.write(::tuple_structs_golden::TupleStructWithDefaultAndCloneNoUnpin::create());
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_get_uarg(
    __self: &'static ::tuple_structs_golden::TupleStructWithDefaultAndCloneNoUnpin,
) -> i32 {
    unsafe { ::tuple_structs_golden::TupleStructWithDefaultAndCloneNoUnpin::get_arg(__self) }
}
const _: () = assert!(
    ::core::mem::offset_of!(::tuple_structs_golden::TupleStructWithDefaultAndCloneNoUnpin, 0) == 0
);
const _: () = assert!(
    ::core::mem::size_of::<::tuple_structs_golden::TupleStructWithDefaultNoCopyNoClone>() == 4
);
const _: () = assert!(
    ::core::mem::align_of::<::tuple_structs_golden::TupleStructWithDefaultNoCopyNoClone>() == 4
);
const _: () = assert!(
    ::core::mem::offset_of!(::tuple_structs_golden::TupleStructWithDefaultNoCopyNoClone, 0) == 0
);
const _: () = assert!(::core::mem::size_of::<::tuple_structs_golden::TupleStructWithDrop>() == 4);
const _: () = assert!(::core::mem::align_of::<::tuple_structs_golden::TupleStructWithDrop>() == 4);
#[unsafe(no_mangle)]
extern "C" fn __crubit_thunk_Drop_udrop_utuple_ustructs_ugolden_x0000003a_x0000003aTupleStructWithDrop(
    __self: *mut ::tuple_structs_golden::TupleStructWithDrop,
) {
    unsafe { ::core::ptr::drop_in_place(__self) };
}
const _: () = assert!(::core::mem::offset_of!(::tuple_structs_golden::TupleStructWithDrop, 0) == 0);
const _: () =
    assert!(::core::mem::size_of::<::tuple_structs_golden::TupleStructWithManualDefault>() == 12);
const _: () =
    assert!(::core::mem::align_of::<::tuple_structs_golden::TupleStructWithManualDefault>() == 4);
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_Default_udefault_utuple_ustructs_ugolden_x0000003a_x0000003aTupleStructWithManualDefault(
    __ret_ptr: __crubit::Return<::tuple_structs_golden::TupleStructWithManualDefault>,
) -> () {
    unsafe {
        __ret_ptr.write(<::tuple_structs_golden::TupleStructWithManualDefault as::core::default::Default>::default());
    }
}
const _: () =
    assert!(::core::mem::offset_of!(::tuple_structs_golden::TupleStructWithManualDefault, 0) == 0);
const _: () =
    assert!(::core::mem::offset_of!(::tuple_structs_golden::TupleStructWithManualDefault, 1) == 4);
const _: () =
    assert!(::core::mem::offset_of!(::tuple_structs_golden::TupleStructWithManualDefault, 2) == 8);
const _: () =
    assert!(::core::mem::size_of::<::tuple_structs_golden::TupleStructWithNoDefault>() == 4);
const _: () =
    assert!(::core::mem::align_of::<::tuple_structs_golden::TupleStructWithNoDefault>() == 4);
const _: () =
    assert!(::core::mem::offset_of!(::tuple_structs_golden::TupleStructWithNoDefault, 0) == 0);
const _: () = assert!(
    ::core::mem::size_of::<::tuple_structs_golden::TupleStructWithNonExhaustiveCtor>() == 8
);
const _: () = assert!(
    ::core::mem::align_of::<::tuple_structs_golden::TupleStructWithNonExhaustiveCtor>() == 4
);
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_Default_udefault_utuple_ustructs_ugolden_x0000003a_x0000003aTupleStructWithNonExhaustiveCtor(
    __ret_ptr: __crubit::Return<::tuple_structs_golden::TupleStructWithNonExhaustiveCtor>,
) -> () {
    unsafe {
        __ret_ptr.write(<::tuple_structs_golden::TupleStructWithNonExhaustiveCtor as::core::default::Default>::default());
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_create(
    first_arg: i32,
    second_arg: i32,
    __ret_ptr: __crubit::Return<::tuple_structs_golden::TupleStructWithNonExhaustiveCtor>,
) -> () {
    unsafe {
        __ret_ptr.write(::tuple_structs_golden::TupleStructWithNonExhaustiveCtor::create(
            first_arg, second_arg,
        ));
    }
}
const _: () = assert!(
    ::core::mem::offset_of!(::tuple_structs_golden::TupleStructWithNonExhaustiveCtor, 0) == 0
);
const _: () = assert!(
    ::core::mem::offset_of!(::tuple_structs_golden::TupleStructWithNonExhaustiveCtor, 1) == 4
);
const _: () =
    assert!(::core::mem::size_of::<::tuple_structs_golden::TupleStructWithTupleFieldType>() == 8);
const _: () =
    assert!(::core::mem::align_of::<::tuple_structs_golden::TupleStructWithTupleFieldType>() == 4);
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_create(
    __param_0: *const [*const core::ffi::c_void; 2usize],
    __ret_ptr: __crubit::Return<::tuple_structs_golden::TupleStructWithTupleFieldType>,
) -> () {
    unsafe {
        let __param_0 = (
            {
                let __param_0_0: i32 = ((*__param_0)[0usize] as *const i32).read();
                __param_0_0
            },
            {
                let __param_0_1: i32 = ((*__param_0)[1usize] as *const i32).read();
                __param_0_1
            },
        );
        __ret_ptr.write(::tuple_structs_golden::TupleStructWithTupleFieldType::create(__param_0));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_get_uarg(
    __self: __crubit::ByPtr<::tuple_structs_golden::TupleStructWithTupleFieldType>,
    __ret_ptr: *mut core::ffi::c_void,
) -> () {
    unsafe {
        let __self = __self.take();
        let (__rs_return_value_0, __rs_return_value_1) =
            ::tuple_structs_golden::TupleStructWithTupleFieldType::get_arg(__self);
        let [__ret_ptr_0, __ret_ptr_1] = *(__ret_ptr as *mut [*mut core::ffi::c_void; 2usize]);
        ::core::ptr::write(__ret_ptr_0 as *mut _, __rs_return_value_0);
        ::core::ptr::write(__ret_ptr_1 as *mut _, __rs_return_value_1);
    }
}
const _: () =
    assert!(::core::mem::offset_of!(::tuple_structs_golden::TupleStructWithTupleFieldType, 0) == 0);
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
