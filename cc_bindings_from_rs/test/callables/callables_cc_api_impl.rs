// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

// Automatically @generated C++ bindings for the following Rust crate:
// callables_golden

#![allow(unused_unsafe, deprecated, non_snake_case, unreachable_code)]
#![allow(improper_ctypes_definitions)]
#![deny(warnings)]

extern crate alloc;
extern crate core;
#[allow(unused_imports)]
use ::crubit_support::internal as __crubit;

const _: () = assert!(::core::mem::size_of::<::callables_golden::CallableSource>() == 8);
const _: () = assert!(::core::mem::align_of::<::callables_golden::CallableSource>() == 8);
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_Default_udefault_ucallables_ugolden_x0000003a_x0000003aCallableSource(
    __ret_ptr: __crubit::Return<::callables_golden::CallableSource>,
) -> () {
    unsafe {
        __ret_ptr
            .write(<::callables_golden::CallableSource as ::core::default::Default>::default());
    }
}
#[unsafe(no_mangle)]
extern "C" fn __crubit_thunk_Drop_udrop_ucallables_ugolden_x0000003a_x0000003aCallableSource(
    __self: *mut ::callables_golden::CallableSource,
) {
    unsafe { ::core::ptr::drop_in_place(__self) };
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_new(
    __ret_ptr: __crubit::Return<::callables_golden::CallableSource>,
) -> () {
    unsafe {
        __ret_ptr.write(::callables_golden::CallableSource::new());
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_live_ucallables(
    __self: &'static ::callables_golden::CallableSource,
) -> usize {
    unsafe { ::callables_golden::CallableSource::live_callables(__self) }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_make_ufn(
    __self: &'static ::callables_golden::CallableSource,
) -> *mut ::core::ffi::c_void {
    unsafe {
        {
            fn __crubit_into_raw<F: ::core::ops::Fn() -> ()>(
                __crubit_callable: F,
            ) -> *mut ::core::ffi::c_void {
                unsafe extern "C" fn __crubit_invoker<F: ::core::ops::Fn() -> ()>(
                    __crubit_data: *mut ::core::ffi::c_void,
                ) {
                    unsafe {
                        let __crubit_callable =
                            ::crubit_support::bridge::RustCallable::<F>::callable(__crubit_data);
                        (&*__crubit_callable)();
                    }
                }
                ::crubit_support::bridge::RustCallable::into_raw(
                    __crubit_callable,
                    __crubit_invoker::<F> as *const ::core::ffi::c_void,
                )
            }
            __crubit_into_raw(::callables_golden::CallableSource::make_fn(__self))
        }
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_make_ufn_uonce(
    __self: &'static ::callables_golden::CallableSource,
) -> *mut ::core::ffi::c_void {
    unsafe {
        {
            fn __crubit_into_raw<F: ::core::ops::FnOnce() -> ()>(
                __crubit_callable: F,
            ) -> *mut ::core::ffi::c_void {
                unsafe extern "C" fn __crubit_invoker<F: ::core::ops::FnOnce() -> ()>(
                    __crubit_data: *mut ::core::ffi::c_void,
                ) {
                    unsafe {
                        let __crubit_callable = ::crubit_support::bridge::RustCallable::<
                            ::core::option::Option<F>,
                        >::callable(__crubit_data);
                        (*__crubit_callable)
                            .take()
                            .expect("a `FnOnce` callable was called more than once")(
                        );
                    }
                }
                ::crubit_support::bridge::RustCallable::into_raw(
                    ::core::option::Option::Some(__crubit_callable),
                    __crubit_invoker::<F> as *const ::core::ffi::c_void,
                )
            }
            __crubit_into_raw(::callables_golden::CallableSource::make_fn_once(__self))
        }
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_make_uimpl_ufn_uonce(
    __self: &'static ::callables_golden::CallableSource,
) -> *mut ::core::ffi::c_void {
    unsafe {
        {
            fn __crubit_into_raw<F: ::core::ops::FnOnce() -> ()>(
                __crubit_callable: F,
            ) -> *mut ::core::ffi::c_void {
                unsafe extern "C" fn __crubit_invoker<F: ::core::ops::FnOnce() -> ()>(
                    __crubit_data: *mut ::core::ffi::c_void,
                ) {
                    unsafe {
                        let __crubit_callable = ::crubit_support::bridge::RustCallable::<
                            ::core::option::Option<F>,
                        >::callable(__crubit_data);
                        (*__crubit_callable)
                            .take()
                            .expect("a `FnOnce` callable was called more than once")(
                        );
                    }
                }
                ::crubit_support::bridge::RustCallable::into_raw(
                    ::core::option::Option::Some(__crubit_callable),
                    __crubit_invoker::<F> as *const ::core::ffi::c_void,
                )
            }
            __crubit_into_raw(::callables_golden::CallableSource::make_impl_fn_once(__self))
        }
    }
}
const _: () = assert!(::core::mem::size_of::<::callables_golden::CallbackHolder>() == 16);
const _: () = assert!(::core::mem::align_of::<::callables_golden::CallbackHolder>() == 8);
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_Default_udefault_ucallables_ugolden_x0000003a_x0000003aCallbackHolder(
    __ret_ptr: __crubit::Return<::callables_golden::CallbackHolder>,
) -> () {
    unsafe {
        __ret_ptr
            .write(<::callables_golden::CallbackHolder as ::core::default::Default>::default());
    }
}
#[unsafe(no_mangle)]
extern "C" fn __crubit_thunk_Drop_udrop_ucallables_ugolden_x0000003a_x0000003aCallbackHolder(
    __self: *mut ::callables_golden::CallbackHolder,
) {
    unsafe { ::core::ptr::drop_in_place(__self) };
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_new(
    __ret_ptr: __crubit::Return<::callables_golden::CallbackHolder>,
) -> () {
    unsafe {
        __ret_ptr.write(::callables_golden::CallbackHolder::new());
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_set_ucallback(
    __self: &'static mut ::callables_golden::CallbackHolder,
    f: ::crubit_support::bridge::FnPayload,
) -> () {
    unsafe {
        ::callables_golden::CallbackHolder::set_callback(
            __self,
            ::alloc::boxed::Box::new(move || {
                let __invoker: unsafe extern "C" fn(*mut core::ffi::c_void) -> () =
                    unsafe { ::core::mem::transmute(f.invoker()) };
                unsafe {
                    __invoker(f.data());
                }
            }),
        )
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_call(
    __self: &'static ::callables_golden::CallbackHolder,
) -> () {
    unsafe { ::callables_golden::CallbackHolder::call(__self) }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_drop_ucallback(
    __self: &'static mut ::callables_golden::CallbackHolder,
) -> () {
    unsafe { ::callables_golden::CallbackHolder::drop_callback(__self) }
}
const _: () = assert!(::core::mem::size_of::<::callables_golden::CppMovableDrop>() == 4);
const _: () = assert!(::core::mem::align_of::<::callables_golden::CppMovableDrop>() == 4);
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_Default_udefault_ucallables_ugolden_x0000003a_x0000003aCppMovableDrop(
    __ret_ptr: __crubit::Return<::callables_golden::CppMovableDrop>,
) -> () {
    unsafe {
        __ret_ptr
            .write(<::callables_golden::CppMovableDrop as ::core::default::Default>::default());
    }
}
#[unsafe(no_mangle)]
extern "C" fn __crubit_thunk_Drop_udrop_ucallables_ugolden_x0000003a_x0000003aCppMovableDrop(
    __self: *mut ::callables_golden::CppMovableDrop,
) {
    unsafe { ::core::ptr::drop_in_place(__self) };
}
const _: () = assert!(::core::mem::offset_of!(::callables_golden::CppMovableDrop, 0) == 0);
const _: () = assert!(::core::mem::size_of::<::callables_golden::NonCppMovable>() == 4);
const _: () = assert!(::core::mem::align_of::<::callables_golden::NonCppMovable>() == 4);
#[unsafe(no_mangle)]
extern "C" fn __crubit_thunk_Drop_udrop_ucallables_ugolden_x0000003a_x0000003aNonCppMovable(
    __self: *mut ::callables_golden::NonCppMovable,
) {
    unsafe { ::core::ptr::drop_in_place(__self) };
}
const _: () = assert!(::core::mem::offset_of!(::callables_golden::NonCppMovable, 0) == 0);
const _: () = assert!(::core::mem::size_of::<::callables_golden::Point>() == 8);
const _: () = assert!(::core::mem::align_of::<::callables_golden::Point>() == 4);
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_PartialEq_ueq_ucallables_ugolden_x0000003a_x0000003aPoint_ucallables_ugolden_x0000003a_x0000003aPoint(
    __self: &'static ::callables_golden::Point,
    other: &'static ::callables_golden::Point,
) -> bool {
    unsafe {
        <::callables_golden::Point as ::core::cmp::PartialEq<::callables_golden::Point>>::eq(
            __self, other,
        )
    }
}
const _: () = assert!(::core::mem::offset_of!(::callables_golden::Point, x) == 0);
const _: () = assert!(::core::mem::offset_of!(::callables_golden::Point, y) == 4);
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_call_uand_ureturn_unon_umovable_u_x00000026dyn_x00000020std_x0000003a_x0000003aops_x0000003a_x0000003aFn_x00000028_x00000029_x00000020_x0000002d_x0000003e_x00000020callables_ugolden_x0000003a_x0000003aNonCppMovable(
    f: ::crubit_support::bridge::FnRefPayload,
    __ret_ptr: __crubit::Return<::callables_golden::NonCppMovable>,
) -> () {
    unsafe {
        __ret_ptr.write(::callables_golden::call_and_return_non_movable(move || {
            let __invoker: unsafe extern "C" fn(
                *mut core::ffi::c_void,
                *mut core::ffi::c_void,
            ) -> () = unsafe { ::core::mem::transmute(f.invoker()) };
            let mut __ret_storage =
                ::core::mem::MaybeUninit::<::callables_golden::NonCppMovable>::uninit();
            unsafe {
                __invoker(f.data(), __ret_storage.as_mut_ptr() as *mut _);
                __ret_storage.assume_init()
            }
        }));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_call_uand_ureturn_unon_umovable_ubox_ufn(
    f: ::crubit_support::bridge::FnPayload,
    __ret_ptr: __crubit::Return<::callables_golden::NonCppMovable>,
) -> () {
    unsafe {
        __ret_ptr.write(::callables_golden::call_and_return_non_movable_box_fn(
            ::alloc::boxed::Box::new(move || {
                let __invoker: unsafe extern "C" fn(
                    *mut core::ffi::c_void,
                    *mut core::ffi::c_void,
                ) -> () = unsafe { ::core::mem::transmute(f.invoker()) };
                let mut __ret_storage =
                    ::core::mem::MaybeUninit::<::callables_golden::NonCppMovable>::uninit();
                unsafe {
                    __invoker(f.data(), __ret_storage.as_mut_ptr() as *mut _);
                    __ret_storage.assume_init()
                }
            }),
        ));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_call_uand_ureturn_unon_umovable_uboxed(
    f: ::crubit_support::bridge::FnPayload,
    __ret_ptr: __crubit::Return<::callables_golden::NonCppMovable>,
) -> () {
    unsafe {
        __ret_ptr.write(::callables_golden::call_and_return_non_movable_boxed(
            ::alloc::boxed::Box::new(move || {
                let __invoker: unsafe extern "C" fn(
                    *mut core::ffi::c_void,
                    *mut core::ffi::c_void,
                ) -> () = unsafe { ::core::mem::transmute(f.invoker()) };
                let mut __ret_storage =
                    ::core::mem::MaybeUninit::<::callables_golden::NonCppMovable>::uninit();
                unsafe {
                    __invoker(f.data(), __ret_storage.as_mut_ptr() as *mut _);
                    __ret_storage.assume_init()
                }
            }),
        ));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_call_ubox_udyn_ufn(
    f: ::crubit_support::bridge::FnPayload,
    x: i32,
) -> i32 {
    unsafe {
        ::callables_golden::call_box_dyn_fn(
            ::alloc::boxed::Box::new(move |__arg_0: i32| {
                let __invoker: unsafe extern "C" fn(*mut core::ffi::c_void, i32) -> i32 =
                    unsafe { ::core::mem::transmute(f.invoker()) };
                unsafe { __invoker(f.data(), __arg_0) }
            }),
            x,
        )
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_call_ubox_udyn_ufn_umut(
    f: ::crubit_support::bridge::FnPayload,
    x: i32,
) -> i32 {
    unsafe {
        ::callables_golden::call_box_dyn_fn_mut(
            ::alloc::boxed::Box::new(move |__arg_0: i32| {
                let __invoker: unsafe extern "C" fn(*mut core::ffi::c_void, i32) -> i32 =
                    unsafe { ::core::mem::transmute(f.invoker()) };
                unsafe { __invoker(f.data(), __arg_0) }
            }),
            x,
        )
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_call_ubox_udyn_ufn_uonce(
    f: ::crubit_support::bridge::FnPayload,
    x: i32,
) -> i32 {
    unsafe {
        ::callables_golden::call_box_dyn_fn_once(
            ::alloc::boxed::Box::new(move |__arg_0: i32| {
                let __invoker: unsafe extern "C" fn(*mut core::ffi::c_void, i32) -> i32 =
                    unsafe { ::core::mem::transmute(f.invoker()) };
                unsafe { __invoker(f.data(), __arg_0) }
            }),
            x,
        )
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_call_ubox_ufn_umut_uwith_uview_uand_unon_unull(
    f: ::crubit_support::bridge::FnPayload,
    view: ::callables_golden::IntView<'static>,
    p: ::core::ptr::NonNull<i32>,
) -> ::core::ptr::NonNull<i32> {
    unsafe {
        ::callables_golden::call_box_fn_mut_with_view_and_non_null(
            ::alloc::boxed::Box::new(
                move |__arg_0: ::callables_golden::IntView<'_>,
                      __arg_1: ::core::ptr::NonNull<i32>| {
                    let __invoker: unsafe extern "C" fn(
                        *mut core::ffi::c_void,
                        *const ::core::ffi::c_void,
                        *mut i32,
                    ) -> *mut i32 = unsafe { ::core::mem::transmute(f.invoker()) };
                    unsafe {
                        ::core::ptr::NonNull::new_unchecked(__invoker(
                            f.data(),
                            ::core::mem::transmute::<
                                ::callables_golden::IntView<'_>,
                                *const ::core::ffi::c_void,
                            >(__arg_0),
                            __arg_1.as_ptr(),
                        ))
                    }
                },
            ),
            view,
            p,
        )
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_call_udyn_ufn(
    f: ::crubit_support::bridge::FnRefPayload,
    x: i32,
) -> i32 {
    unsafe {
        ::callables_golden::call_dyn_fn(
            &move |__arg_0: i32| {
                let __invoker: unsafe extern "C" fn(*mut core::ffi::c_void, i32) -> i32 =
                    unsafe { ::core::mem::transmute(f.invoker()) };
                unsafe { __invoker(f.data(), __arg_0) }
            },
            x,
        )
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_call_udyn_ufn_umut(
    f: ::crubit_support::bridge::FnRefPayload,
    x: i32,
) -> i32 {
    unsafe {
        ::callables_golden::call_dyn_fn_mut(
            &mut move |__arg_0: i32| {
                let __invoker: unsafe extern "C" fn(*mut core::ffi::c_void, i32) -> i32 =
                    unsafe { ::core::mem::transmute(f.invoker()) };
                unsafe { __invoker(f.data(), __arg_0) }
            },
            x,
        )
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_call_uimpl_ufn_u_x00000026dyn_x00000020std_x0000003a_x0000003aops_x0000003a_x0000003aFn_x00000028i32_x00000029_x00000020_x0000002d_x0000003e_x00000020i32(
    f: ::crubit_support::bridge::FnRefPayload,
    x: i32,
) -> i32 {
    unsafe {
        ::callables_golden::call_impl_fn(
            move |__arg_0: i32| {
                let __invoker: unsafe extern "C" fn(*mut core::ffi::c_void, i32) -> i32 =
                    unsafe { ::core::mem::transmute(f.invoker()) };
                unsafe { __invoker(f.data(), __arg_0) }
            },
            x,
        )
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_call_uimpl_ufn_umut_u_x00000026mut_x00000020dyn_x00000020std_x0000003a_x0000003aops_x0000003a_x0000003aFnMut_x00000028i32_x00000029_x00000020_x0000002d_x0000003e_x00000020i32(
    f: ::crubit_support::bridge::FnRefPayload,
    x: i32,
) -> i32 {
    unsafe {
        ::callables_golden::call_impl_fn_mut(
            move |__arg_0: i32| {
                let __invoker: unsafe extern "C" fn(*mut core::ffi::c_void, i32) -> i32 =
                    unsafe { ::core::mem::transmute(f.invoker()) };
                unsafe { __invoker(f.data(), __arg_0) }
            },
            x,
        )
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_call_uimpl_ufn_uonce_u_x00000026mut_x00000020dyn_x00000020std_x0000003a_x0000003aops_x0000003a_x0000003aFnMut_x00000028i32_x00000029_x00000020_x0000002d_x0000003e_x00000020i32(
    f: ::crubit_support::bridge::FnRefPayload,
    x: i32,
) -> i32 {
    unsafe {
        ::callables_golden::call_impl_fn_once(
            move |__arg_0: i32| {
                let __invoker: unsafe extern "C" fn(*mut core::ffi::c_void, i32) -> i32 =
                    unsafe { ::core::mem::transmute(f.invoker()) };
                unsafe { __invoker(f.data(), __arg_0) }
            },
            x,
        )
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_call_uimpl_ufn_uonce_ustatic_ustd_x0000003a_x0000003aboxed_x0000003a_x0000003aBox_x0000003c_x00000028dyn_x00000020std_x0000003a_x0000003aops_x0000003a_x0000003aFnOnce_x00000028i32_x00000029_x00000020_x0000002d_x0000003e_x00000020i32_x00000020_x0000002b_x00000020_x00000027static_x00000029_x0000003e(
    f: ::crubit_support::bridge::FnPayload,
    x: i32,
) -> i32 {
    unsafe {
        ::callables_golden::call_impl_fn_once_static(
            move |__arg_0: i32| {
                let __invoker: unsafe extern "C" fn(*mut core::ffi::c_void, i32) -> i32 =
                    unsafe { ::core::mem::transmute(f.invoker()) };
                unsafe { __invoker(f.data(), __arg_0) }
            },
            x,
        )
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_call_uimpl_uwith_utuple_uoption_ustd_x0000003a_x0000003aboxed_x0000003a_x0000003aBox_x0000003c_x00000028dyn_x00000020std_x0000003a_x0000003aops_x0000003a_x0000003aFnOnce_x00000028_x00000028i32_x0000002c_x00000020std_x0000003a_x0000003aoption_x0000003a_x0000003aOption_x0000003ci32_x0000003e_x00000029_x00000029_x00000020_x0000002d_x0000003e_x00000020_x00000028i32_x0000002c_x00000020std_x0000003a_x0000003aoption_x0000003a_x0000003aOption_x0000003ci32_x0000003e_x00000029_x00000020_x0000002b_x00000020_x00000027static_x00000029_x0000003e(
    f: ::crubit_support::bridge::FnPayload,
) -> i32 {
    unsafe {
        ::callables_golden::call_impl_with_tuple_option(
            move |__arg_0: (i32, ::core::option::Option<i32>)| {
                let mut __arg_0 = ::core::mem::ManuallyDrop::new(__arg_0);
                let __invoker: unsafe extern "C" fn(
                    *mut core::ffi::c_void,
                    *mut (i32, ::core::option::Option<i32>),
                    *mut core::ffi::c_void,
                ) -> () = unsafe { ::core::mem::transmute(f.invoker()) };
                let mut __ret_storage =
                    ::core::mem::MaybeUninit::<(i32, ::core::option::Option<i32>)>::uninit();
                unsafe {
                    __invoker(
                        f.data(),
                        &mut *__arg_0 as *mut _,
                        __ret_storage.as_mut_ptr() as *mut _,
                    );
                    __ret_storage.assume_init()
                }
            },
        )
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_call_uint_uto_upoint_u_x00000026dyn_x00000020std_x0000003a_x0000003aops_x0000003a_x0000003aFn_x00000028i32_x00000029_x00000020_x0000002d_x0000003e_x00000020callables_ugolden_x0000003a_x0000003aPoint(
    f: ::crubit_support::bridge::FnRefPayload,
    x: i32,
    __ret_ptr: __crubit::Return<::callables_golden::Point>,
) -> () {
    unsafe {
        __ret_ptr.write(::callables_golden::call_int_to_point(
            move |__arg_0: i32| {
                let __invoker: unsafe extern "C" fn(
                    *mut core::ffi::c_void,
                    i32,
                    *mut core::ffi::c_void,
                ) -> () = unsafe { ::core::mem::transmute(f.invoker()) };
                let mut __ret_storage =
                    ::core::mem::MaybeUninit::<::callables_golden::Point>::uninit();
                unsafe {
                    __invoker(f.data(), __arg_0, __ret_storage.as_mut_ptr() as *mut _);
                    __ret_storage.assume_init()
                }
            },
            x,
        ));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_call_upoint_umut_u_x00000026mut_x00000020dyn_x00000020std_x0000003a_x0000003aops_x0000003a_x0000003aFnMut_x00000028callables_ugolden_x0000003a_x0000003aPoint_x00000029_x00000020_x0000002d_x0000003e_x00000020callables_ugolden_x0000003a_x0000003aPoint(
    f: ::crubit_support::bridge::FnRefPayload,
    pt: __crubit::ByPtr<::callables_golden::Point>,
    __ret_ptr: __crubit::Return<::callables_golden::Point>,
) -> () {
    unsafe {
        let pt = pt.take();
        __ret_ptr.write(::callables_golden::call_point_mut(
            move |__arg_0: ::callables_golden::Point| {
                let mut __arg_0 = ::core::mem::ManuallyDrop::new(__arg_0);
                let __invoker: unsafe extern "C" fn(
                    *mut core::ffi::c_void,
                    *mut ::callables_golden::Point,
                    *mut core::ffi::c_void,
                ) -> () = unsafe { ::core::mem::transmute(f.invoker()) };
                let mut __ret_storage =
                    ::core::mem::MaybeUninit::<::callables_golden::Point>::uninit();
                unsafe {
                    __invoker(
                        f.data(),
                        &mut *__arg_0 as *mut _,
                        __ret_storage.as_mut_ptr() as *mut _,
                    );
                    __ret_storage.assume_init()
                }
            },
            pt,
        ));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_call_upoint_uonce_ustatic_ustd_x0000003a_x0000003aboxed_x0000003a_x0000003aBox_x0000003c_x00000028dyn_x00000020std_x0000003a_x0000003aops_x0000003a_x0000003aFnOnce_x00000028callables_ugolden_x0000003a_x0000003aPoint_x00000029_x00000020_x0000002d_x0000003e_x00000020callables_ugolden_x0000003a_x0000003aPoint_x00000020_x0000002b_x00000020_x00000027static_x00000029_x0000003e(
    f: ::crubit_support::bridge::FnPayload,
    pt: __crubit::ByPtr<::callables_golden::Point>,
    __ret_ptr: __crubit::Return<::callables_golden::Point>,
) -> () {
    unsafe {
        let pt = pt.take();
        __ret_ptr.write(::callables_golden::call_point_once_static(
            move |__arg_0: ::callables_golden::Point| {
                let mut __arg_0 = ::core::mem::ManuallyDrop::new(__arg_0);
                let __invoker: unsafe extern "C" fn(
                    *mut core::ffi::c_void,
                    *mut ::callables_golden::Point,
                    *mut core::ffi::c_void,
                ) -> () = unsafe { ::core::mem::transmute(f.invoker()) };
                let mut __ret_storage =
                    ::core::mem::MaybeUninit::<::callables_golden::Point>::uninit();
                unsafe {
                    __invoker(
                        f.data(),
                        &mut *__arg_0 as *mut _,
                        __ret_storage.as_mut_ptr() as *mut _,
                    );
                    __ret_storage.assume_init()
                }
            },
            pt,
        ));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_call_upoint_uto_uint_u_x00000026dyn_x00000020std_x0000003a_x0000003aops_x0000003a_x0000003aFn_x00000028callables_ugolden_x0000003a_x0000003aPoint_x00000029_x00000020_x0000002d_x0000003e_x00000020i32(
    f: ::crubit_support::bridge::FnRefPayload,
    pt: __crubit::ByPtr<::callables_golden::Point>,
) -> i32 {
    unsafe {
        let pt = pt.take();
        ::callables_golden::call_point_to_int(
            move |__arg_0: ::callables_golden::Point| {
                let mut __arg_0 = ::core::mem::ManuallyDrop::new(__arg_0);
                let __invoker: unsafe extern "C" fn(
                    *mut core::ffi::c_void,
                    *mut ::callables_golden::Point,
                ) -> i32 = unsafe { ::core::mem::transmute(f.invoker()) };
                unsafe { __invoker(f.data(), &mut *__arg_0 as *mut _) }
            },
            pt,
        )
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_call_upoint_uvoid_u_x00000026dyn_x00000020std_x0000003a_x0000003aops_x0000003a_x0000003aFn_x00000028callables_ugolden_x0000003a_x0000003aPoint_x00000029(
    f: ::crubit_support::bridge::FnRefPayload,
    pt: __crubit::ByPtr<::callables_golden::Point>,
) -> () {
    unsafe {
        let pt = pt.take();
        ::callables_golden::call_point_void(
            move |__arg_0: ::callables_golden::Point| {
                let mut __arg_0 = ::core::mem::ManuallyDrop::new(__arg_0);
                let __invoker: unsafe extern "C" fn(
                    *mut core::ffi::c_void,
                    *mut ::callables_golden::Point,
                ) -> () = unsafe { ::core::mem::transmute(f.invoker()) };
                unsafe {
                    __invoker(f.data(), &mut *__arg_0 as *mut _);
                }
            },
            pt,
        )
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_call_ureturning_uref_uto_uref_u_x00000026dyn_x00000020std_x0000003a_x0000003aops_x0000003a_x0000003aFn_x00000028_x00000029_x00000020_x0000002d_x0000003e_x00000020_x00000026_x00000027static_x00000020_x00000026_x00000027static_x00000020i32(
    f: ::crubit_support::bridge::FnRefPayload,
) -> i32 {
    unsafe {
        ::callables_golden::call_returning_ref_to_ref(move || {
            let __invoker: unsafe extern "C" fn(*mut core::ffi::c_void) -> *const &'static i32 =
                unsafe { ::core::mem::transmute(f.invoker()) };
            unsafe { &*__invoker(f.data()) }
        })
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_call_ureturning_uref_uto_uview_u_x00000027a_u_x00000027b_u_x00000026dyn_x00000020std_x0000003a_x0000003aops_x0000003a_x0000003aFn_x00000028_x00000026_x00000027a_x00000020i32_x0000002c_x00000020_x00000026_x00000027b_x00000020i32_x00000029_x00000020_x0000002d_x0000003e_x00000020_x00000026_x00000027a_x00000020callables_ugolden_x0000003a_x0000003aIntView_x0000003c_x00000027b_x0000003e(
    f: ::crubit_support::bridge::FnRefPayload,
    x: &'static i32,
    y: &'static i32,
) -> *const ::core::ffi::c_void {
    unsafe {
        ::callables_golden::call_returning_ref_to_view(
            move |__arg_0: &i32, __arg_1: &i32| {
                let __invoker: unsafe extern "C" fn(
                    *mut core::ffi::c_void,
                    *const i32,
                    *const i32,
                )
                    -> *const ::callables_golden::IntView<'static> =
                    unsafe { ::core::mem::transmute(f.invoker()) };
                unsafe { &*__invoker(f.data(), __arg_0 as *const _, __arg_1 as *const _) }
            },
            x,
            y,
        )
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_call_utwo_uargs_u_x00000026dyn_x00000020std_x0000003a_x0000003aops_x0000003a_x0000003aFn_x00000028i32_x0000002c_x00000020i32_x00000029_x00000020_x0000002d_x0000003e_x00000020i32(
    f: ::crubit_support::bridge::FnRefPayload,
    a: i32,
    b: i32,
) -> i32 {
    unsafe {
        ::callables_golden::call_two_args(
            move |__arg_0: i32, __arg_1: i32| {
                let __invoker: unsafe extern "C" fn(*mut core::ffi::c_void, i32, i32) -> i32 =
                    unsafe { ::core::mem::transmute(f.invoker()) };
                unsafe { __invoker(f.data(), __arg_0, __arg_1) }
            },
            a,
            b,
        )
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_call_utwo_upoints_u_x00000026dyn_x00000020std_x0000003a_x0000003aops_x0000003a_x0000003aFn_x00000028callables_ugolden_x0000003a_x0000003aPoint_x0000002c_x00000020callables_ugolden_x0000003a_x0000003aPoint_x00000029_x00000020_x0000002d_x0000003e_x00000020callables_ugolden_x0000003a_x0000003aPoint(
    f: ::crubit_support::bridge::FnRefPayload,
    a: __crubit::ByPtr<::callables_golden::Point>,
    b: __crubit::ByPtr<::callables_golden::Point>,
    __ret_ptr: __crubit::Return<::callables_golden::Point>,
) -> () {
    unsafe {
        let a = a.take();
        let b = b.take();
        __ret_ptr.write(::callables_golden::call_two_points(
            move |__arg_0: ::callables_golden::Point, __arg_1: ::callables_golden::Point| {
                let mut __arg_0 = ::core::mem::ManuallyDrop::new(__arg_0);
                let mut __arg_1 = ::core::mem::ManuallyDrop::new(__arg_1);
                let __invoker: unsafe extern "C" fn(
                    *mut core::ffi::c_void,
                    *mut ::callables_golden::Point,
                    *mut ::callables_golden::Point,
                    *mut core::ffi::c_void,
                ) -> () = unsafe { ::core::mem::transmute(f.invoker()) };
                let mut __ret_storage =
                    ::core::mem::MaybeUninit::<::callables_golden::Point>::uninit();
                unsafe {
                    __invoker(
                        f.data(),
                        &mut *__arg_0 as *mut _,
                        &mut *__arg_1 as *mut _,
                        __ret_storage.as_mut_ptr() as *mut _,
                    );
                    __ret_storage.assume_init()
                }
            },
            a,
            b,
        ));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_call_uvoid_u_x00000026dyn_x00000020std_x0000003a_x0000003aops_x0000003a_x0000003aFn_x00000028i32_x00000029(
    f: ::crubit_support::bridge::FnRefPayload,
    x: i32,
) -> () {
    unsafe {
        ::callables_golden::call_void(
            move |__arg_0: i32| {
                let __invoker: unsafe extern "C" fn(*mut core::ffi::c_void, i32) -> () =
                    unsafe { ::core::mem::transmute(f.invoker()) };
                unsafe {
                    __invoker(f.data(), __arg_0);
                }
            },
            x,
        )
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_call_uvoid_umut_u_x00000026mut_x00000020dyn_x00000020std_x0000003a_x0000003aops_x0000003a_x0000003aFnMut_x00000028i32_x00000029(
    f: ::crubit_support::bridge::FnRefPayload,
    x: i32,
) -> () {
    unsafe {
        ::callables_golden::call_void_mut(
            move |__arg_0: i32| {
                let __invoker: unsafe extern "C" fn(*mut core::ffi::c_void, i32) -> () =
                    unsafe { ::core::mem::transmute(f.invoker()) };
                unsafe {
                    __invoker(f.data(), __arg_0);
                }
            },
            x,
        )
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_call_uvoid_uonce_u_x00000026mut_x00000020dyn_x00000020std_x0000003a_x0000003aops_x0000003a_x0000003aFnMut_x00000028i32_x00000029(
    f: ::crubit_support::bridge::FnRefPayload,
    x: i32,
) -> () {
    unsafe {
        ::callables_golden::call_void_once(
            move |__arg_0: i32| {
                let __invoker: unsafe extern "C" fn(*mut core::ffi::c_void, i32) -> () =
                    unsafe { ::core::mem::transmute(f.invoker()) };
                unsafe {
                    __invoker(f.data(), __arg_0);
                }
            },
            x,
        )
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_call_uwith_uhrtb_ustr_u_x00000026dyn_x00000020for_x0000003c_x00000027a_x0000003e_x00000020std_x0000003a_x0000003aops_x0000003a_x0000003aFn_x00000028_x00000026_x00000027a_x00000020str_x00000029_x00000020_x0000002d_x0000003e_x00000020i32(
    f: ::crubit_support::bridge::FnRefPayload,
    s: __crubit::ByPtr<&'static str>,
) -> i32 {
    unsafe {
        let s = s.take();
        ::callables_golden::call_with_hrtb_str(
            move |__arg_0: &str| {
                let mut __arg_0 = ::core::mem::ManuallyDrop::new(__arg_0);
                let __invoker: unsafe extern "C" fn(*mut core::ffi::c_void, *mut &str) -> i32 =
                    unsafe { ::core::mem::transmute(f.invoker()) };
                unsafe { __invoker(f.data(), &mut *__arg_0 as *mut _) }
            },
            s,
        )
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_call_uwith_uhrtb_ustr_uto_ustr_u_x00000026dyn_x00000020for_x0000003c_x00000027a_x0000003e_x00000020std_x0000003a_x0000003aops_x0000003a_x0000003aFn_x00000028_x00000026_x00000027a_x00000020str_x00000029_x00000020_x0000002d_x0000003e_x00000020_x00000026str(
    f: ::crubit_support::bridge::FnRefPayload,
    s: __crubit::ByPtr<&'static str>,
) -> usize {
    unsafe {
        let s = s.take();
        ::callables_golden::call_with_hrtb_str_to_str(
            move |__arg_0: &str| {
                let mut __arg_0 = ::core::mem::ManuallyDrop::new(__arg_0);
                let __invoker: unsafe extern "C" fn(
                    *mut core::ffi::c_void,
                    *mut &str,
                    *mut core::ffi::c_void,
                ) -> () = unsafe { ::core::mem::transmute(f.invoker()) };
                let mut __ret_storage = ::core::mem::MaybeUninit::<&'static str>::uninit();
                unsafe {
                    __invoker(
                        f.data(),
                        &mut *__arg_0 as *mut _,
                        __ret_storage.as_mut_ptr() as *mut _,
                    );
                    __ret_storage.assume_init()
                }
            },
            s,
        )
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_call_uwith_umovable_udrop_u_x00000026dyn_x00000020std_x0000003a_x0000003aops_x0000003a_x0000003aFn_x00000028callables_ugolden_x0000003a_x0000003aCppMovableDrop_x00000029(
    f: ::crubit_support::bridge::FnRefPayload,
    x: i32,
) -> () {
    unsafe {
        ::callables_golden::call_with_movable_drop(
            move |__arg_0: ::callables_golden::CppMovableDrop| {
                let mut __arg_0 = ::core::mem::ManuallyDrop::new(__arg_0);
                let __invoker: unsafe extern "C" fn(
                    *mut core::ffi::c_void,
                    *mut ::callables_golden::CppMovableDrop,
                ) -> () = unsafe { ::core::mem::transmute(f.invoker()) };
                unsafe {
                    __invoker(f.data(), &mut *__arg_0 as *mut _);
                }
            },
            x,
        )
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_call_uwith_umut_uref_uto_umut_uref_u_x00000026dyn_x00000020for_x0000003c_x00000027a_x0000003e_x00000020std_x0000003a_x0000003aops_x0000003a_x0000003aFn_x00000028_x00000026_x00000027a_x00000020mut_x00000020callables_ugolden_x0000003a_x0000003aNonCppMovable_x00000029_x00000020_x0000002d_x0000003e_x00000020_x00000026mut_x00000020callables_ugolden_x0000003a_x0000003aNonCppMovable(
    f: ::crubit_support::bridge::FnRefPayload,
    x: &'static mut ::callables_golden::NonCppMovable,
) -> i32 {
    unsafe {
        ::callables_golden::call_with_mut_ref_to_mut_ref(
            move |__arg_0: &mut ::callables_golden::NonCppMovable| {
                let __invoker: unsafe extern "C" fn(
                    *mut core::ffi::c_void,
                    *mut ::callables_golden::NonCppMovable,
                )
                    -> *mut ::callables_golden::NonCppMovable =
                    unsafe { ::core::mem::transmute(f.invoker()) };
                unsafe { &mut *__invoker(f.data(), __arg_0 as *mut _) }
            },
            x,
        )
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_call_uwith_unon_umovable_uref_u_x00000026dyn_x00000020for_x0000003c_x00000027a_x0000003e_x00000020std_x0000003a_x0000003aops_x0000003a_x0000003aFn_x00000028_x00000026_x00000027a_x00000020callables_ugolden_x0000003a_x0000003aNonCppMovable_x00000029(
    f: ::crubit_support::bridge::FnRefPayload,
    x: &'static ::callables_golden::NonCppMovable,
) -> i32 {
    unsafe {
        ::callables_golden::call_with_non_movable_ref(
            move |__arg_0: &::callables_golden::NonCppMovable| {
                let __invoker: unsafe extern "C" fn(
                    *mut core::ffi::c_void,
                    *const ::callables_golden::NonCppMovable,
                ) -> () = unsafe { ::core::mem::transmute(f.invoker()) };
                unsafe {
                    __invoker(f.data(), __arg_0 as *const _);
                }
            },
            x,
        )
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_call_uwith_upoint_u_x00000026dyn_x00000020std_x0000003a_x0000003aops_x0000003a_x0000003aFn_x00000028callables_ugolden_x0000003a_x0000003aPoint_x00000029_x00000020_x0000002d_x0000003e_x00000020callables_ugolden_x0000003a_x0000003aPoint(
    f: ::crubit_support::bridge::FnRefPayload,
    pt: __crubit::ByPtr<::callables_golden::Point>,
    __ret_ptr: __crubit::Return<::callables_golden::Point>,
) -> () {
    unsafe {
        let pt = pt.take();
        __ret_ptr.write(::callables_golden::call_with_point(
            move |__arg_0: ::callables_golden::Point| {
                let mut __arg_0 = ::core::mem::ManuallyDrop::new(__arg_0);
                let __invoker: unsafe extern "C" fn(
                    *mut core::ffi::c_void,
                    *mut ::callables_golden::Point,
                    *mut core::ffi::c_void,
                ) -> () = unsafe { ::core::mem::transmute(f.invoker()) };
                let mut __ret_storage =
                    ::core::mem::MaybeUninit::<::callables_golden::Point>::uninit();
                unsafe {
                    __invoker(
                        f.data(),
                        &mut *__arg_0 as *mut _,
                        __ret_storage.as_mut_ptr() as *mut _,
                    );
                    __ret_storage.assume_init()
                }
            },
            pt,
        ));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_call_uwith_uref_uto_uref_u_x00000026dyn_x00000020for_x0000003c_x00000027a_x0000003e_x00000020std_x0000003a_x0000003aops_x0000003a_x0000003aFn_x00000028_x00000026_x00000027a_x00000020callables_ugolden_x0000003a_x0000003aNonCppMovable_x00000029_x00000020_x0000002d_x0000003e_x00000020_x00000026callables_ugolden_x0000003a_x0000003aNonCppMovable(
    f: ::crubit_support::bridge::FnRefPayload,
    x: &'static ::callables_golden::NonCppMovable,
) -> i32 {
    unsafe {
        ::callables_golden::call_with_ref_to_ref(
            move |__arg_0: &::callables_golden::NonCppMovable| {
                let __invoker: unsafe extern "C" fn(
                    *mut core::ffi::c_void,
                    *const ::callables_golden::NonCppMovable,
                )
                    -> *const ::callables_golden::NonCppMovable =
                    unsafe { ::core::mem::transmute(f.invoker()) };
                unsafe { &*__invoker(f.data(), __arg_0 as *const _) }
            },
            x,
        )
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_call_uwith_ustr_u_x00000027a_u_x00000026dyn_x00000020std_x0000003a_x0000003aops_x0000003a_x0000003aFn_x00000028_x00000026_x00000027a_x00000020str_x00000029_x00000020_x0000002d_x0000003e_x00000020i32(
    f: ::crubit_support::bridge::FnRefPayload,
    s: __crubit::ByPtr<&'static str>,
) -> i32 {
    unsafe {
        let s = s.take();
        ::callables_golden::call_with_str(
            move |__arg_0: &str| {
                let mut __arg_0 = ::core::mem::ManuallyDrop::new(__arg_0);
                let __invoker: unsafe extern "C" fn(*mut core::ffi::c_void, *mut &str) -> i32 =
                    unsafe { ::core::mem::transmute(f.invoker()) };
                unsafe { __invoker(f.data(), &mut *__arg_0 as *mut _) }
            },
            s,
        )
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_call_uwith_ustr_uto_ustr_u_x00000027a_u_x00000026dyn_x00000020std_x0000003a_x0000003aops_x0000003a_x0000003aFn_x00000028_x00000026_x00000027a_x00000020str_x00000029_x00000020_x0000002d_x0000003e_x00000020_x00000026_x00000027a_x00000020str(
    f: ::crubit_support::bridge::FnRefPayload,
    s: __crubit::ByPtr<&'static str>,
    __ret_ptr: __crubit::Return<&'static str>,
) -> () {
    unsafe {
        let s = s.take();
        __ret_ptr.write(::callables_golden::call_with_str_to_str(
            move |__arg_0: &str| {
                let mut __arg_0 = ::core::mem::ManuallyDrop::new(__arg_0);
                let __invoker: unsafe extern "C" fn(
                    *mut core::ffi::c_void,
                    *mut &str,
                    *mut core::ffi::c_void,
                ) -> () = unsafe { ::core::mem::transmute(f.invoker()) };
                let mut __ret_storage = ::core::mem::MaybeUninit::<&'static str>::uninit();
                unsafe {
                    __invoker(
                        f.data(),
                        &mut *__arg_0 as *mut _,
                        __ret_storage.as_mut_ptr() as *mut _,
                    );
                    __ret_storage.assume_init()
                }
            },
            s,
        ));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_call_uwith_utuple_uoption(
    f: ::crubit_support::bridge::FnPayload,
) -> i32 {
    unsafe {
        ::callables_golden::call_with_tuple_option(::alloc::boxed::Box::new(
            move |__arg_0: (i32, ::core::option::Option<i32>)| {
                let mut __arg_0 = ::core::mem::ManuallyDrop::new(__arg_0);
                let __invoker: unsafe extern "C" fn(
                    *mut core::ffi::c_void,
                    *mut (i32, ::core::option::Option<i32>),
                    *mut core::ffi::c_void,
                ) -> () = unsafe { ::core::mem::transmute(f.invoker()) };
                let mut __ret_storage =
                    ::core::mem::MaybeUninit::<(i32, ::core::option::Option<i32>)>::uninit();
                unsafe {
                    __invoker(
                        f.data(),
                        &mut *__arg_0 as *mut _,
                        __ret_storage.as_mut_ptr() as *mut _,
                    );
                    __ret_storage.assume_init()
                }
            },
        ))
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_call_uwith_uview_uand_umut_u_x00000027a_u_x00000026dyn_x00000020std_x0000003a_x0000003aops_x0000003a_x0000003aFn_x00000028callables_ugolden_x0000003a_x0000003aIntView_x0000003c_x00000027a_x0000003e_x0000002c_x00000020callables_ugolden_x0000003a_x0000003aIntMut_x0000003c_x00000027a_x0000003e_x00000029_x00000020_x0000002d_x0000003e_x00000020callables_ugolden_x0000003a_x0000003aIntView_x0000003c_x00000027a_x0000003e(
    f: ::crubit_support::bridge::FnRefPayload,
    view: ::callables_golden::IntView<'static>,
    m: ::callables_golden::IntMut<'static>,
) -> ::callables_golden::IntView<'static> {
    unsafe {
        ::callables_golden::call_with_view_and_mut(
            move |__arg_0: ::callables_golden::IntView<'_>,
                  __arg_1: ::callables_golden::IntMut<'_>| {
                let __invoker: unsafe extern "C" fn(
                    *mut core::ffi::c_void,
                    *const ::core::ffi::c_void,
                    *mut ::core::ffi::c_void,
                ) -> *const ::core::ffi::c_void = unsafe { ::core::mem::transmute(f.invoker()) };
                unsafe {
                    let __ret = __invoker(
                        f.data(),
                        ::core::mem::transmute::<
                            ::callables_golden::IntView<'_>,
                            *const ::core::ffi::c_void,
                        >(__arg_0),
                        ::core::mem::transmute::<
                            ::callables_golden::IntMut<'_>,
                            *mut ::core::ffi::c_void,
                        >(__arg_1),
                    );
                    ::core::assert!(!__ret.is_null());
                    ::core::mem::transmute::<
                        *const ::core::ffi::c_void,
                        ::callables_golden::IntView<'static>,
                    >(__ret)
                }
            },
            view,
            m,
        )
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_return_ubox_udyn_ufn(x: i32) -> *mut ::core::ffi::c_void {
    unsafe {
        {
            fn __crubit_into_raw<F: ::core::ops::Fn(i32) -> i32>(
                __crubit_callable: F,
            ) -> *mut ::core::ffi::c_void {
                unsafe extern "C" fn __crubit_invoker<F: ::core::ops::Fn(i32) -> i32>(
                    __crubit_data: *mut ::core::ffi::c_void,
                    __arg_0: i32,
                ) -> i32 {
                    unsafe {
                        let __crubit_callable =
                            ::crubit_support::bridge::RustCallable::<F>::callable(__crubit_data);
                        (&*__crubit_callable)(__arg_0)
                    }
                }
                ::crubit_support::bridge::RustCallable::into_raw(
                    __crubit_callable,
                    __crubit_invoker::<F> as *const ::core::ffi::c_void,
                )
            }
            __crubit_into_raw(::callables_golden::return_box_dyn_fn(x))
        }
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_return_ubox_udyn_ufn_umut() -> *mut ::core::ffi::c_void {
    unsafe {
        {
            fn __crubit_into_raw<F: ::core::ops::FnMut(i32) -> i32>(
                __crubit_callable: F,
            ) -> *mut ::core::ffi::c_void {
                unsafe extern "C" fn __crubit_invoker<F: ::core::ops::FnMut(i32) -> i32>(
                    __crubit_data: *mut ::core::ffi::c_void,
                    __arg_0: i32,
                ) -> i32 {
                    unsafe {
                        let __crubit_callable =
                            ::crubit_support::bridge::RustCallable::<F>::callable(__crubit_data);
                        (&mut *__crubit_callable)(__arg_0)
                    }
                }
                ::crubit_support::bridge::RustCallable::into_raw(
                    __crubit_callable,
                    __crubit_invoker::<F> as *const ::core::ffi::c_void,
                )
            }
            __crubit_into_raw(::callables_golden::return_box_dyn_fn_mut())
        }
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_return_ubox_udyn_ufn_uonce(x: i32) -> *mut ::core::ffi::c_void {
    unsafe {
        {
            fn __crubit_into_raw<F: ::core::ops::FnOnce(i32) -> i32>(
                __crubit_callable: F,
            ) -> *mut ::core::ffi::c_void {
                unsafe extern "C" fn __crubit_invoker<F: ::core::ops::FnOnce(i32) -> i32>(
                    __crubit_data: *mut ::core::ffi::c_void,
                    __arg_0: i32,
                ) -> i32 {
                    unsafe {
                        let __crubit_callable = ::crubit_support::bridge::RustCallable::<
                            ::core::option::Option<F>,
                        >::callable(__crubit_data);
                        (*__crubit_callable)
                            .take()
                            .expect("a `FnOnce` callable was called more than once")(
                            __arg_0
                        )
                    }
                }
                ::crubit_support::bridge::RustCallable::into_raw(
                    ::core::option::Option::Some(__crubit_callable),
                    __crubit_invoker::<F> as *const ::core::ffi::c_void,
                )
            }
            __crubit_into_raw(::callables_golden::return_box_dyn_fn_once(x))
        }
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_return_ubox_uimpl_ufn(x: i32) -> *mut ::core::ffi::c_void {
    unsafe {
        {
            fn __crubit_into_raw<F: ::core::ops::Fn(i32) -> i32>(
                __crubit_callable: F,
            ) -> *mut ::core::ffi::c_void {
                unsafe extern "C" fn __crubit_invoker<F: ::core::ops::Fn(i32) -> i32>(
                    __crubit_data: *mut ::core::ffi::c_void,
                    __arg_0: i32,
                ) -> i32 {
                    unsafe {
                        let __crubit_callable =
                            ::crubit_support::bridge::RustCallable::<F>::callable(__crubit_data);
                        (&*__crubit_callable)(__arg_0)
                    }
                }
                ::crubit_support::bridge::RustCallable::into_raw(
                    __crubit_callable,
                    __crubit_invoker::<F> as *const ::core::ffi::c_void,
                )
            }
            __crubit_into_raw(::callables_golden::return_box_impl_fn(x))
        }
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_return_ubox_uimpl_ufn_umut() -> *mut ::core::ffi::c_void {
    unsafe {
        {
            fn __crubit_into_raw<F: ::core::ops::FnMut(i32) -> i32>(
                __crubit_callable: F,
            ) -> *mut ::core::ffi::c_void {
                unsafe extern "C" fn __crubit_invoker<F: ::core::ops::FnMut(i32) -> i32>(
                    __crubit_data: *mut ::core::ffi::c_void,
                    __arg_0: i32,
                ) -> i32 {
                    unsafe {
                        let __crubit_callable =
                            ::crubit_support::bridge::RustCallable::<F>::callable(__crubit_data);
                        (&mut *__crubit_callable)(__arg_0)
                    }
                }
                ::crubit_support::bridge::RustCallable::into_raw(
                    __crubit_callable,
                    __crubit_invoker::<F> as *const ::core::ffi::c_void,
                )
            }
            __crubit_into_raw(::callables_golden::return_box_impl_fn_mut())
        }
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_return_ubox_uimpl_ufn_uonce(
    x: i32,
) -> *mut ::core::ffi::c_void {
    unsafe {
        {
            fn __crubit_into_raw<F: ::core::ops::FnOnce(i32) -> i32>(
                __crubit_callable: F,
            ) -> *mut ::core::ffi::c_void {
                unsafe extern "C" fn __crubit_invoker<F: ::core::ops::FnOnce(i32) -> i32>(
                    __crubit_data: *mut ::core::ffi::c_void,
                    __arg_0: i32,
                ) -> i32 {
                    unsafe {
                        let __crubit_callable = ::crubit_support::bridge::RustCallable::<
                            ::core::option::Option<F>,
                        >::callable(__crubit_data);
                        (*__crubit_callable)
                            .take()
                            .expect("a `FnOnce` callable was called more than once")(
                            __arg_0
                        )
                    }
                }
                ::crubit_support::bridge::RustCallable::into_raw(
                    ::core::option::Option::Some(__crubit_callable),
                    __crubit_invoker::<F> as *const ::core::ffi::c_void,
                )
            }
            __crubit_into_raw(::callables_golden::return_box_impl_fn_once(x))
        }
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_return_ufn_ureturning_unon_umovable() -> *mut ::core::ffi::c_void
{
    unsafe {
        {
            fn __crubit_into_raw<
                F: ::core::ops::FnOnce(i32) -> ::callables_golden::NonCppMovable,
            >(
                __crubit_callable: F,
            ) -> *mut ::core::ffi::c_void {
                unsafe extern "C" fn __crubit_invoker<
                    F: ::core::ops::FnOnce(i32) -> ::callables_golden::NonCppMovable,
                >(
                    __crubit_data: *mut ::core::ffi::c_void,
                    __arg_0: i32,
                    __crubit_ret: *mut ::callables_golden::NonCppMovable,
                ) {
                    unsafe {
                        let __crubit_callable = ::crubit_support::bridge::RustCallable::<
                            ::core::option::Option<F>,
                        >::callable(__crubit_data);
                        __crubit_ret.write((*__crubit_callable)
                            .take()
                            .expect("a `FnOnce` callable was called more than once")(
                            __arg_0
                        ));
                    }
                }
                ::crubit_support::bridge::RustCallable::into_raw(
                    ::core::option::Option::Some(__crubit_callable),
                    __crubit_invoker::<F> as *const ::core::ffi::c_void,
                )
            }
            __crubit_into_raw(::callables_golden::return_fn_returning_non_movable())
        }
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_return_ufn_utaking_umovable_udrop() -> *mut ::core::ffi::c_void
{
    unsafe {
        {
            fn __crubit_into_raw<
                F: ::core::ops::FnMut(::callables_golden::CppMovableDrop) -> i32,
            >(
                __crubit_callable: F,
            ) -> *mut ::core::ffi::c_void {
                unsafe extern "C" fn __crubit_invoker<
                    F: ::core::ops::FnMut(::callables_golden::CppMovableDrop) -> i32,
                >(
                    __crubit_data: *mut ::core::ffi::c_void,
                    __arg_0: *mut ::callables_golden::CppMovableDrop,
                ) -> i32 {
                    unsafe {
                        let __crubit_callable =
                            ::crubit_support::bridge::RustCallable::<F>::callable(__crubit_data);
                        (&mut *__crubit_callable)(__arg_0.read())
                    }
                }
                ::crubit_support::bridge::RustCallable::into_raw(
                    __crubit_callable,
                    __crubit_invoker::<F> as *const ::core::ffi::c_void,
                )
            }
            __crubit_into_raw(::callables_golden::return_fn_taking_movable_drop())
        }
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_return_ufn_uwith_uref_uparam() -> *mut ::core::ffi::c_void {
    unsafe {
        {
            fn __crubit_into_raw<
                F: ::core::ops::Fn(&'static ::callables_golden::NonCppMovable) -> i32,
            >(
                __crubit_callable: F,
            ) -> *mut ::core::ffi::c_void {
                unsafe extern "C" fn __crubit_invoker<
                    F: ::core::ops::Fn(&'static ::callables_golden::NonCppMovable) -> i32,
                >(
                    __crubit_data: *mut ::core::ffi::c_void,
                    __arg_0: &'static ::callables_golden::NonCppMovable,
                ) -> i32 {
                    unsafe {
                        let __crubit_callable =
                            ::crubit_support::bridge::RustCallable::<F>::callable(__crubit_data);
                        (&*__crubit_callable)(__arg_0)
                    }
                }
                ::crubit_support::bridge::RustCallable::into_raw(
                    __crubit_callable,
                    __crubit_invoker::<F> as *const ::core::ffi::c_void,
                )
            }
            __crubit_into_raw(::callables_golden::return_fn_with_ref_param())
        }
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_return_ufn_uwith_ustr_utypes() -> *mut ::core::ffi::c_void {
    unsafe {
        {
            fn __crubit_into_raw<F: ::core::ops::Fn(&'static str) -> &'static str>(
                __crubit_callable: F,
            ) -> *mut ::core::ffi::c_void {
                unsafe extern "C" fn __crubit_invoker<
                    F: ::core::ops::Fn(&'static str) -> &'static str,
                >(
                    __crubit_data: *mut ::core::ffi::c_void,
                    __arg_0: *mut &'static str,
                    __crubit_ret: *mut &'static str,
                ) {
                    unsafe {
                        let __crubit_callable =
                            ::crubit_support::bridge::RustCallable::<F>::callable(__crubit_data);
                        __crubit_ret.write((&*__crubit_callable)(__arg_0.read()));
                    }
                }
                ::crubit_support::bridge::RustCallable::into_raw(
                    __crubit_callable,
                    __crubit_invoker::<F> as *const ::core::ffi::c_void,
                )
            }
            __crubit_into_raw(::callables_golden::return_fn_with_str_types())
        }
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_return_ufn_uwith_ustruct_utypes() -> *mut ::core::ffi::c_void {
    unsafe {
        {
            fn __crubit_into_raw<
                F: ::core::ops::Fn(::callables_golden::Point, i32) -> ::callables_golden::Point,
            >(
                __crubit_callable: F,
            ) -> *mut ::core::ffi::c_void {
                unsafe extern "C" fn __crubit_invoker<
                    F: ::core::ops::Fn(::callables_golden::Point, i32) -> ::callables_golden::Point,
                >(
                    __crubit_data: *mut ::core::ffi::c_void,
                    __arg_0: *mut ::callables_golden::Point,
                    __arg_1: i32,
                    __crubit_ret: *mut ::callables_golden::Point,
                ) {
                    unsafe {
                        let __crubit_callable =
                            ::crubit_support::bridge::RustCallable::<F>::callable(__crubit_data);
                        __crubit_ret.write((&*__crubit_callable)(__arg_0.read(), __arg_1));
                    }
                }
                ::crubit_support::bridge::RustCallable::into_raw(
                    __crubit_callable,
                    __crubit_invoker::<F> as *const ::core::ffi::c_void,
                )
            }
            __crubit_into_raw(::callables_golden::return_fn_with_struct_types())
        }
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_return_ufn_uwith_utuple_uoption() -> *mut ::core::ffi::c_void {
    unsafe {
        {
            fn __crubit_into_raw<
                F: ::core::ops::Fn(
                    (i32, ::core::option::Option<i32>),
                ) -> (i32, ::core::option::Option<i32>),
            >(
                __crubit_callable: F,
            ) -> *mut ::core::ffi::c_void {
                unsafe extern "C" fn __crubit_invoker<
                    F: ::core::ops::Fn(
                        (i32, ::core::option::Option<i32>),
                    ) -> (i32, ::core::option::Option<i32>),
                >(
                    __crubit_data: *mut ::core::ffi::c_void,
                    __arg_0: *mut (i32, ::core::option::Option<i32>),
                    __crubit_ret: *mut (i32, ::core::option::Option<i32>),
                ) {
                    unsafe {
                        let __crubit_callable =
                            ::crubit_support::bridge::RustCallable::<F>::callable(__crubit_data);
                        __crubit_ret.write((&*__crubit_callable)(__arg_0.read()));
                    }
                }
                ::crubit_support::bridge::RustCallable::into_raw(
                    __crubit_callable,
                    __crubit_invoker::<F> as *const ::core::ffi::c_void,
                )
            }
            __crubit_into_raw(::callables_golden::return_fn_with_tuple_option())
        }
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_return_uimpl_ufn(x: i32) -> *mut ::core::ffi::c_void {
    unsafe {
        {
            fn __crubit_into_raw<F: ::core::ops::Fn(i32) -> i32>(
                __crubit_callable: F,
            ) -> *mut ::core::ffi::c_void {
                unsafe extern "C" fn __crubit_invoker<F: ::core::ops::Fn(i32) -> i32>(
                    __crubit_data: *mut ::core::ffi::c_void,
                    __arg_0: i32,
                ) -> i32 {
                    unsafe {
                        let __crubit_callable =
                            ::crubit_support::bridge::RustCallable::<F>::callable(__crubit_data);
                        (&*__crubit_callable)(__arg_0)
                    }
                }
                ::crubit_support::bridge::RustCallable::into_raw(
                    __crubit_callable,
                    __crubit_invoker::<F> as *const ::core::ffi::c_void,
                )
            }
            __crubit_into_raw(::callables_golden::return_impl_fn(x))
        }
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_return_uimpl_ufn_umut() -> *mut ::core::ffi::c_void {
    unsafe {
        {
            fn __crubit_into_raw<F: ::core::ops::FnMut(i32) -> i32>(
                __crubit_callable: F,
            ) -> *mut ::core::ffi::c_void {
                unsafe extern "C" fn __crubit_invoker<F: ::core::ops::FnMut(i32) -> i32>(
                    __crubit_data: *mut ::core::ffi::c_void,
                    __arg_0: i32,
                ) -> i32 {
                    unsafe {
                        let __crubit_callable =
                            ::crubit_support::bridge::RustCallable::<F>::callable(__crubit_data);
                        (&mut *__crubit_callable)(__arg_0)
                    }
                }
                ::crubit_support::bridge::RustCallable::into_raw(
                    __crubit_callable,
                    __crubit_invoker::<F> as *const ::core::ffi::c_void,
                )
            }
            __crubit_into_raw(::callables_golden::return_impl_fn_mut())
        }
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_return_uimpl_ufn_uonce(x: i32) -> *mut ::core::ffi::c_void {
    unsafe {
        {
            fn __crubit_into_raw<F: ::core::ops::FnOnce(i32) -> i32>(
                __crubit_callable: F,
            ) -> *mut ::core::ffi::c_void {
                unsafe extern "C" fn __crubit_invoker<F: ::core::ops::FnOnce(i32) -> i32>(
                    __crubit_data: *mut ::core::ffi::c_void,
                    __arg_0: i32,
                ) -> i32 {
                    unsafe {
                        let __crubit_callable = ::crubit_support::bridge::RustCallable::<
                            ::core::option::Option<F>,
                        >::callable(__crubit_data);
                        (*__crubit_callable)
                            .take()
                            .expect("a `FnOnce` callable was called more than once")(
                            __arg_0
                        )
                    }
                }
                ::crubit_support::bridge::RustCallable::into_raw(
                    ::core::option::Option::Some(__crubit_callable),
                    __crubit_invoker::<F> as *const ::core::ffi::c_void,
                )
            }
            __crubit_into_raw(::callables_golden::return_impl_fn_once(x))
        }
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_Default_udefault_u_x00000028i32_x0000002c_x00000020std_x0000003a_x0000003aoption_x0000003a_x0000003aOption_x0000003ci32_x0000003e_x00000029(
    __ret_ptr: __crubit::Return<(i32, ::core::option::Option<i32>)>,
) -> () {
    unsafe {
        __ret_ptr
            .write(<(i32, ::core::option::Option<i32>) as ::core::default::Default>::default());
    }
}
const _: () = assert!(::core::mem::offset_of!((i32, ::core::option::Option<i32>,), 0) == 0);
const _: () = assert!(::core::mem::offset_of!((i32, ::core::option::Option<i32>,), 1) == 4);
