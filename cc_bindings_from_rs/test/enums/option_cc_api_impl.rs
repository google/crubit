// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

// Automatically @generated C++ bindings for the following Rust crate:
// option_golden

#![allow(unused_unsafe, deprecated, non_snake_case, unreachable_code)]
#![allow(improper_ctypes_definitions)]
#![deny(warnings)]

extern crate alloc;
extern crate core;
#[allow(unused_imports)]
use ::crubit_support::internal as __crubit;

const _: () = assert!(::core::mem::size_of::<::option_golden::CloneNoDefault>() == 1);
const _: () = assert!(::core::mem::align_of::<::option_golden::CloneNoDefault>() == 1);
const _: () = assert!(::core::mem::offset_of!(::option_golden::CloneNoDefault, val) == 0);
const _: () = assert!(::core::mem::size_of::<::option_golden::CopyNoDefault>() == 1);
const _: () = assert!(::core::mem::align_of::<::option_golden::CopyNoDefault>() == 1);
const _: () = assert!(::core::mem::offset_of!(::option_golden::CopyNoDefault, val) == 0);
const _: () = assert!(::core::mem::size_of::<::option_golden::HasDefault>() == 24);
const _: () = assert!(::core::mem::align_of::<::option_golden::HasDefault>() == 8);
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_new(
    s: __crubit::ByPtr<&'static str>,
    __ret_ptr: __crubit::Return<::option_golden::HasDefault>,
) -> () {
    unsafe {
        let s = s.take();
        __ret_ptr.write(::option_golden::HasDefault::new(s));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_get_ustring_uinside_uoption(
    __self: &'static ::option_golden::HasDefault,
    __ret_ptr: __crubit::Return<&'static str>,
) -> () {
    unsafe {
        __ret_ptr.write(::option_golden::HasDefault::get_string_inside_option(__self));
    }
}
const _: () = assert!(::core::mem::offset_of!(::option_golden::HasDefault, foo) == 0);
const _: () = assert!(::core::mem::size_of::<::option_golden::HasHasOptions>() == 4);
const _: () = assert!(::core::mem::align_of::<::option_golden::HasHasOptions>() == 1);
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_new(
    value: u8,
    __ret_ptr: __crubit::Return<::option_golden::HasHasOptions>,
) -> () {
    unsafe {
        __ret_ptr.write(::option_golden::HasHasOptions::new(value));
    }
}
const _: () = assert!(::core::mem::offset_of!(::option_golden::HasHasOptions, me) == 0);
const _: () = assert!(::core::mem::size_of::<::option_golden::HasNoDefault>() == 32);
const _: () = assert!(::core::mem::align_of::<::option_golden::HasNoDefault>() == 8);
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_new(
    s: __crubit::ByPtr<&'static str>,
    __ret_ptr: __crubit::Return<::option_golden::HasNoDefault>,
) -> () {
    unsafe {
        let s = s.take();
        __ret_ptr.write(::option_golden::HasNoDefault::new(s));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_get_ustring_uinside_uoption(
    __self: &'static ::option_golden::HasNoDefault,
    __ret_ptr: __crubit::Return<&'static str>,
) -> () {
    unsafe {
        __ret_ptr.write(::option_golden::HasNoDefault::get_string_inside_option(__self));
    }
}
const _: () = assert!(::core::mem::offset_of!(::option_golden::HasNoDefault, foo) == 0);
const _: () = assert!(::core::mem::offset_of!(::option_golden::HasNoDefault, a) == 24);
const _: () = assert!(::core::mem::size_of::<::option_golden::HasOptions>() == 4);
const _: () = assert!(::core::mem::align_of::<::option_golden::HasOptions>() == 1);
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_new(
    value: u8,
    __ret_ptr: __crubit::Return<::option_golden::HasOptions>,
) -> () {
    unsafe {
        __ret_ptr.write(::option_golden::HasOptions::new(value));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_with_uoption(
    value: __crubit::ByPtr<::core::option::Option<u8>>,
    __ret_ptr: __crubit::Return<::option_golden::HasOptions>,
) -> () {
    unsafe {
        let value = value.take();
        __ret_ptr.write(::option_golden::HasOptions::with_option(value));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_from_uref(
    value: &'static ::core::option::Option<u8>,
    __ret_ptr: __crubit::Return<::option_golden::HasOptions>,
) -> () {
    unsafe {
        __ret_ptr.write(::option_golden::HasOptions::from_ref(value));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_with_unone(
    __ret_ptr: __crubit::Return<::option_golden::HasOptions>,
) -> () {
    unsafe {
        __ret_ptr.write(::option_golden::HasOptions::with_none());
    }
}
const _: () = assert!(::core::mem::offset_of!(::option_golden::HasOptions, direct) == 0);
const _: () = assert!(::core::mem::offset_of!(::option_golden::HasOptions, niche) == 2);
const _: () = assert!(::core::mem::offset_of!(::option_golden::HasOptions, nested) == 3);
const _: () = assert!(::core::mem::size_of::<::option_golden::LessThan20U8>() == 1);
const _: () = assert!(::core::mem::align_of::<::option_golden::LessThan20U8>() == 1);
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_new(
    value: u8,
    __ret_ptr: __crubit::Return<::core::option::Option<::option_golden::LessThan20U8>>,
) -> () {
    unsafe {
        __ret_ptr.write(::option_golden::LessThan20U8::new(value));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_value(
    __self: __crubit::ByPtr<::option_golden::LessThan20U8>,
) -> u8 {
    unsafe {
        let __self = __self.take();
        ::option_golden::LessThan20U8::value(__self)
    }
}
const _: () = assert!(::core::mem::size_of::<::option_golden::OptCloneNoDefault>() == 2);
const _: () = assert!(::core::mem::align_of::<::option_golden::OptCloneNoDefault>() == 1);
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_new(
    x: u8,
    __ret_ptr: __crubit::Return<::option_golden::OptCloneNoDefault>,
) -> () {
    unsafe {
        __ret_ptr.write(::option_golden::OptCloneNoDefault::new(x));
    }
}
const _: () = assert!(::core::mem::offset_of!(::option_golden::OptCloneNoDefault, val) == 0);
const _: () = assert!(::core::mem::size_of::<::option_golden::OptCopyNoDefault>() == 2);
const _: () = assert!(::core::mem::align_of::<::option_golden::OptCopyNoDefault>() == 1);
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_new(
    x: u8,
    __ret_ptr: __crubit::Return<::option_golden::OptCopyNoDefault>,
) -> () {
    unsafe {
        __ret_ptr.write(::option_golden::OptCopyNoDefault::new(x));
    }
}
const _: () = assert!(::core::mem::offset_of!(::option_golden::OptCopyNoDefault, val) == 0);
const _: () = assert!(::core::mem::size_of::<::option_golden::OptDefaultWithDrop>() == 24);
const _: () = assert!(::core::mem::align_of::<::option_golden::OptDefaultWithDrop>() == 8);
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_new(
    s: __crubit::ByPtr<&'static str>,
    __ret_ptr: __crubit::Return<::option_golden::OptDefaultWithDrop>,
) -> () {
    unsafe {
        let s = s.take();
        __ret_ptr.write(::option_golden::OptDefaultWithDrop::new(s));
    }
}
const _: () = assert!(::core::mem::offset_of!(::option_golden::OptDefaultWithDrop, opt) == 0);
const _: () = assert!(::core::mem::size_of::<::option_golden::OptNoDefaultWithDrop>() == 32);
const _: () = assert!(::core::mem::align_of::<::option_golden::OptNoDefaultWithDrop>() == 8);
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_new(
    s: __crubit::ByPtr<&'static str>,
    __ret_ptr: __crubit::Return<::option_golden::OptNoDefaultWithDrop>,
) -> () {
    unsafe {
        let s = s.take();
        __ret_ptr.write(::option_golden::OptNoDefaultWithDrop::new(s));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_get_ustring_uinside_uoption(
    __self: &'static ::option_golden::OptNoDefaultWithDrop,
    __ret_ptr: __crubit::Return<&'static str>,
) -> () {
    unsafe {
        __ret_ptr.write(::option_golden::OptNoDefaultWithDrop::get_string_inside_option(__self));
    }
}
const _: () = assert!(::core::mem::offset_of!(::option_golden::OptNoDefaultWithDrop, val) == 0);
const _: () = assert!(::core::mem::size_of::<::option_golden::OptZst>() == 1);
const _: () = assert!(::core::mem::align_of::<::option_golden::OptZst>() == 1);
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_Default_udefault_uoption_ugolden_x0000003a_x0000003aOptZst(
    __ret_ptr: __crubit::Return<::option_golden::OptZst>,
) -> () {
    unsafe {
        __ret_ptr.write(<::option_golden::OptZst as ::core::default::Default>::default());
    }
}
const _: () = assert!(::core::mem::offset_of!(::option_golden::OptZst, val) == 0);
const _: () = assert!(::core::mem::size_of::<::option_golden::OptionWithSizeTypes>() == 32);
const _: () = assert!(::core::mem::align_of::<::option_golden::OptionWithSizeTypes>() == 8);
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_new(
    uval: __crubit::ByPtr<::core::option::Option<usize>>,
    ival: __crubit::ByPtr<::core::option::Option<isize>>,
    __ret_ptr: __crubit::Return<::option_golden::OptionWithSizeTypes>,
) -> () {
    unsafe {
        let uval = uval.take();
        let ival = ival.take();
        __ret_ptr.write(::option_golden::OptionWithSizeTypes::new(uval, ival));
    }
}
const _: () = assert!(::core::mem::offset_of!(::option_golden::OptionWithSizeTypes, uval) == 0);
const _: () = assert!(::core::mem::offset_of!(::option_golden::OptionWithSizeTypes, ival) == 16);
const _: () = assert!(::core::mem::size_of::<::option_golden::UnitOptionField>() == 1);
const _: () = assert!(::core::mem::align_of::<::option_golden::UnitOptionField>() == 1);
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_new_uwith_usome(
    __ret_ptr: __crubit::Return<::option_golden::UnitOptionField>,
) -> () {
    unsafe {
        __ret_ptr.write(::option_golden::UnitOptionField::new_with_some());
    }
}
const _: () = assert!(::core::mem::offset_of!(::option_golden::UnitOptionField, unit) == 0);
const _: () = assert!(::core::mem::size_of::<::option_golden::ZStream>() == 8);
const _: () = assert!(::core::mem::align_of::<::option_golden::ZStream>() == 8);
const _: () = assert!(::core::mem::offset_of!(::option_golden::ZStream, zfree) == 0);
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_pass_uoption_uptr(
    x: __crubit::ByPtr<::core::option::Option<*const i32>>,
    __ret_ptr: __crubit::Return<::core::option::Option<*const i32>>,
) -> () {
    unsafe {
        let x = x.take();
        __ret_ptr.write(::option_golden::pass_option_ptr(x));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_return_uoption_uresult(
    __ret_ptr: __crubit::Return<
        ::core::option::Option<::core::result::Result<i32, ::alloc::string::String>>,
    >,
) -> () {
    unsafe {
        __ret_ptr.write(::option_golden::return_option_result());
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_return_uoption_uresult_uunmovable(
    __ret_ptr: __crubit::Return<
        ::core::option::Option<
            ::core::result::Result<::option_golden::HasNoDefault, ::alloc::string::String>,
        >,
    >,
) -> () {
    unsafe {
        __ret_ptr.write(::option_golden::return_option_result_unmovable());
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_stress_utesting_unested_utypes(
    __ret_ptr: __crubit::Return<
        ::core::option::Option<
            ::core::result::Result<
                ::core::option::Option<::core::result::Result<i32, ::alloc::string::String>>,
                ::core::result::Result<::core::option::Option<i32>, ::core::option::Option<i32>>,
            >,
        >,
    >,
) -> () {
    unsafe {
        __ret_ptr.write(::option_golden::stress_testing_nested_types());
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_stringify_ulen(
    x: &'static ::core::option::Option<::option_golden::HasDefault>,
    __ret_ptr: __crubit::Return<::core::option::Option<u32>>,
) -> () {
    unsafe {
        __ret_ptr.write(::option_golden::stringify_len(x));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_take_uoption_ubridged(
    x: __crubit::ByPtr<::core::option::Option<::option_golden::BridgedType>>,
) -> u8 {
    unsafe {
        let x = x.take();
        ::option_golden::take_option_bridged(x)
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_take_uoption_uresult_uunmovable(
    _x: __crubit::ByPtr<
        ::core::option::Option<
            ::core::result::Result<::option_golden::HasNoDefault, ::alloc::string::String>,
        >,
    >,
) -> () {
    unsafe {
        let _x = _x.take();
        ::option_golden::take_option_result_unmovable(_x)
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_Clone_uclone_ustd_x0000003a_x0000003aoption_x0000003a_x0000003aOption_x0000003coption_ugolden_x0000003a_x0000003aCloneNoDefault_x0000003e(
    __self: &'static ::core::option::Option<::option_golden::CloneNoDefault>,
    __ret_ptr: __crubit::Return<::core::option::Option<::option_golden::CloneNoDefault>>,
) -> () {
    unsafe {
        __ret_ptr.write(
            <core::option::Option<::option_golden::CloneNoDefault> as ::core::clone::Clone>::clone(
                __self,
            ),
        );
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_Clone_uclone_ufrom_ustd_x0000003a_x0000003aoption_x0000003a_x0000003aOption_x0000003coption_ugolden_x0000003a_x0000003aCloneNoDefault_x0000003e(
    __self: &'static mut ::core::option::Option<::option_golden::CloneNoDefault>,
    source: &'static ::core::option::Option<::option_golden::CloneNoDefault>,
) -> () {
    unsafe {
        <core::option::Option<::option_golden::CloneNoDefault> as ::core::clone::Clone>::clone_from(
            __self, source,
        )
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_Clone_uclone_ustd_x0000003a_x0000003aoption_x0000003a_x0000003aOption_x0000003cstd_x0000003a_x0000003aresult_x0000003a_x0000003aResult_x0000003ci32_x0000002c_x00000020std_x0000003a_x0000003astring_x0000003a_x0000003aString_x0000003e_x0000003e(
    __self: &'static ::core::option::Option<::core::result::Result<i32, ::alloc::string::String>>,
    __ret_ptr: __crubit::Return<
        ::core::option::Option<::core::result::Result<i32, ::alloc::string::String>>,
    >,
) -> () {
    unsafe {
        __ret_ptr.write(<core::option::Option<::core::result::Result<i32,::alloc::string::String>>as::core::clone::Clone>::clone(__self));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_Clone_uclone_ufrom_ustd_x0000003a_x0000003aoption_x0000003a_x0000003aOption_x0000003cstd_x0000003a_x0000003aresult_x0000003a_x0000003aResult_x0000003ci32_x0000002c_x00000020std_x0000003a_x0000003astring_x0000003a_x0000003aString_x0000003e_x0000003e(
    __self: &'static mut ::core::option::Option<
        ::core::result::Result<i32, ::alloc::string::String>,
    >,
    source: &'static ::core::option::Option<::core::result::Result<i32, ::alloc::string::String>>,
) -> () {
    unsafe {
        <core::option::Option<::core::result::Result<i32,::alloc::string::String>>as::core::clone::Clone>::clone_from(__self,source)
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_Clone_uclone_ustd_x0000003a_x0000003aoption_x0000003a_x0000003aOption_x0000003cstd_x0000003a_x0000003aresult_x0000003a_x0000003aResult_x0000003cstd_x0000003a_x0000003aoption_x0000003a_x0000003aOption_x0000003cstd_x0000003a_x0000003aresult_x0000003a_x0000003aResult_x0000003ci32_x0000002c_x00000020std_x0000003a_x0000003astring_x0000003a_x0000003aString_x0000003e_x0000003e_x0000002c_x00000020std_x0000003a_x0000003aresult_x0000003a_x0000003aResult_x0000003cstd_x0000003a_x0000003aoption_x0000003a_x0000003aOption_x0000003ci32_x0000003e_x0000002c_x00000020std_x0000003a_x0000003aoption_x0000003a_x0000003aOption_x0000003ci32_x0000003e_x0000003e_x0000003e_x0000003e(
    __self: &'static ::core::option::Option<
        ::core::result::Result<
            ::core::option::Option<::core::result::Result<i32, ::alloc::string::String>>,
            ::core::result::Result<::core::option::Option<i32>, ::core::option::Option<i32>>,
        >,
    >,
    __ret_ptr: __crubit::Return<
        ::core::option::Option<
            ::core::result::Result<
                ::core::option::Option<::core::result::Result<i32, ::alloc::string::String>>,
                ::core::result::Result<::core::option::Option<i32>, ::core::option::Option<i32>>,
            >,
        >,
    >,
) -> () {
    unsafe {
        __ret_ptr.write(<core::option::Option<
            ::core::result::Result<
                ::core::option::Option<::core::result::Result<i32, ::alloc::string::String>>,
                ::core::result::Result<::core::option::Option<i32>, ::core::option::Option<i32>>,
            >,
        > as ::core::clone::Clone>::clone(__self));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_Clone_uclone_ufrom_ustd_x0000003a_x0000003aoption_x0000003a_x0000003aOption_x0000003cstd_x0000003a_x0000003aresult_x0000003a_x0000003aResult_x0000003cstd_x0000003a_x0000003aoption_x0000003a_x0000003aOption_x0000003cstd_x0000003a_x0000003aresult_x0000003a_x0000003aResult_x0000003ci32_x0000002c_x00000020std_x0000003a_x0000003astring_x0000003a_x0000003aString_x0000003e_x0000003e_x0000002c_x00000020std_x0000003a_x0000003aresult_x0000003a_x0000003aResult_x0000003cstd_x0000003a_x0000003aoption_x0000003a_x0000003aOption_x0000003ci32_x0000003e_x0000002c_x00000020std_x0000003a_x0000003aoption_x0000003a_x0000003aOption_x0000003ci32_x0000003e_x0000003e_x0000003e_x0000003e(
    __self: &'static mut ::core::option::Option<
        ::core::result::Result<
            ::core::option::Option<::core::result::Result<i32, ::alloc::string::String>>,
            ::core::result::Result<::core::option::Option<i32>, ::core::option::Option<i32>>,
        >,
    >,
    source: &'static ::core::option::Option<
        ::core::result::Result<
            ::core::option::Option<::core::result::Result<i32, ::alloc::string::String>>,
            ::core::result::Result<::core::option::Option<i32>, ::core::option::Option<i32>>,
        >,
    >,
) -> () {
    unsafe {
        <core::option::Option<
            ::core::result::Result<
                ::core::option::Option<::core::result::Result<i32, ::alloc::string::String>>,
                ::core::result::Result<::core::option::Option<i32>, ::core::option::Option<i32>>,
            >,
        > as ::core::clone::Clone>::clone_from(__self, source)
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_Clone_uclone_ustd_x0000003a_x0000003aresult_x0000003a_x0000003aResult_x0000003ci32_x0000002c_x00000020std_x0000003a_x0000003astring_x0000003a_x0000003aString_x0000003e(
    __self: &'static ::core::result::Result<i32, ::alloc::string::String>,
    __ret_ptr: __crubit::Return<::core::result::Result<i32, ::alloc::string::String>>,
) -> () {
    unsafe {
        __ret_ptr.write(
            <core::result::Result<i32, ::alloc::string::String> as ::core::clone::Clone>::clone(
                __self,
            ),
        );
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_Clone_uclone_ufrom_ustd_x0000003a_x0000003aresult_x0000003a_x0000003aResult_x0000003ci32_x0000002c_x00000020std_x0000003a_x0000003astring_x0000003a_x0000003aString_x0000003e(
    __self: &'static mut ::core::result::Result<i32, ::alloc::string::String>,
    source: &'static ::core::result::Result<i32, ::alloc::string::String>,
) -> () {
    unsafe {
        <core::result::Result<i32, ::alloc::string::String> as ::core::clone::Clone>::clone_from(
            __self, source,
        )
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_Clone_uclone_ustd_x0000003a_x0000003aresult_x0000003a_x0000003aResult_x0000003cstd_x0000003a_x0000003aoption_x0000003a_x0000003aOption_x0000003cstd_x0000003a_x0000003aresult_x0000003a_x0000003aResult_x0000003ci32_x0000002c_x00000020std_x0000003a_x0000003astring_x0000003a_x0000003aString_x0000003e_x0000003e_x0000002c_x00000020std_x0000003a_x0000003aresult_x0000003a_x0000003aResult_x0000003cstd_x0000003a_x0000003aoption_x0000003a_x0000003aOption_x0000003ci32_x0000003e_x0000002c_x00000020std_x0000003a_x0000003aoption_x0000003a_x0000003aOption_x0000003ci32_x0000003e_x0000003e_x0000003e(
    __self: &'static ::core::result::Result<
        ::core::option::Option<::core::result::Result<i32, ::alloc::string::String>>,
        ::core::result::Result<::core::option::Option<i32>, ::core::option::Option<i32>>,
    >,
    __ret_ptr: __crubit::Return<
        ::core::result::Result<
            ::core::option::Option<::core::result::Result<i32, ::alloc::string::String>>,
            ::core::result::Result<::core::option::Option<i32>, ::core::option::Option<i32>>,
        >,
    >,
) -> () {
    unsafe {
        __ret_ptr.write(<core::result::Result<
            ::core::option::Option<::core::result::Result<i32, ::alloc::string::String>>,
            ::core::result::Result<::core::option::Option<i32>, ::core::option::Option<i32>>,
        > as ::core::clone::Clone>::clone(__self));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_Clone_uclone_ufrom_ustd_x0000003a_x0000003aresult_x0000003a_x0000003aResult_x0000003cstd_x0000003a_x0000003aoption_x0000003a_x0000003aOption_x0000003cstd_x0000003a_x0000003aresult_x0000003a_x0000003aResult_x0000003ci32_x0000002c_x00000020std_x0000003a_x0000003astring_x0000003a_x0000003aString_x0000003e_x0000003e_x0000002c_x00000020std_x0000003a_x0000003aresult_x0000003a_x0000003aResult_x0000003cstd_x0000003a_x0000003aoption_x0000003a_x0000003aOption_x0000003ci32_x0000003e_x0000002c_x00000020std_x0000003a_x0000003aoption_x0000003a_x0000003aOption_x0000003ci32_x0000003e_x0000003e_x0000003e(
    __self: &'static mut ::core::result::Result<
        ::core::option::Option<::core::result::Result<i32, ::alloc::string::String>>,
        ::core::result::Result<::core::option::Option<i32>, ::core::option::Option<i32>>,
    >,
    source: &'static ::core::result::Result<
        ::core::option::Option<::core::result::Result<i32, ::alloc::string::String>>,
        ::core::result::Result<::core::option::Option<i32>, ::core::option::Option<i32>>,
    >,
) -> () {
    unsafe {
        <core::result::Result<
            ::core::option::Option<::core::result::Result<i32, ::alloc::string::String>>,
            ::core::result::Result<::core::option::Option<i32>, ::core::option::Option<i32>>,
        > as ::core::clone::Clone>::clone_from(__self, source)
    }
}
