// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

// Automatically @generated Rust bindings for the following C++ target:
// //rs_bindings_from_cc/test/namespace/nested_items:nested_items

#![rustfmt::skip]
#![feature(cfi_encoding, custom_inner_attributes, negative_impls)]
#![allow(stable_features)]
#![allow(improper_ctypes)]
#![allow(nonstandard_style)]
#![allow(unused)]
#![allow(deprecated)]
#![allow(unknown_lints, suspicious_runtime_symbol_definitions)]
#![deny(warnings)]
pub mod same {
    #[inline(always)]
    pub fn AFunction() -> ::ffi_11::c_int {
        unsafe { crate::detail::__rust_thunk___ZN4same9AFunctionEv() }
    }
}

// namespace same

#[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)]
#[cfi_encoding = "4Same"]
#[repr(C)]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=Same")]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
pub struct Same {
    __non_field_data: [::core::mem::MaybeUninit<u8>; 1],
}
unsafe impl ::cxx::ExternType for Same {
    type Id = ::cxx::type_id!("Same");
    type Kind = ::cxx::kind::Trivial;
}
forward_declare::unsafe_define!(forward_declare::symbol!("Same"), crate::Same);
impl Same {
    #[inline(always)]
    pub fn Method<'__this>(&'__this mut self) -> ::ffi_11::c_int {
        unsafe { self::same_items::Method(self) }
    }
}

impl Default for Same {
    #[inline(always)]
    fn default() -> Self {
        let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
        unsafe {
            crate::detail::__rust_thunk___ZN4SameC1Ev(&raw mut tmp as *mut _);
            tmp.assume_init()
        }
    }
}

pub mod same_items {
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
    #[inline(always)]
    pub fn Method<'__this>(__this: &'__this mut crate::Same) -> ::ffi_11::c_int {
        unsafe { crate::detail::__rust_thunk___ZN4Same6MethodEv(__this) }
    }
    #[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)]
    #[cfi_encoding = "N4Same10NestedItemE"]
    #[repr(C)]
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=Same :: NestedItem")]
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
    pub struct NestedItem {
        __non_field_data: [::core::mem::MaybeUninit<u8>; 1],
    }
    unsafe impl ::cxx::ExternType for NestedItem {
        type Id = ::cxx::type_id!("Same :: NestedItem");
        type Kind = ::cxx::kind::Trivial;
    }
    forward_declare::unsafe_define!(
        forward_declare::symbol!("Same :: NestedItem"),
        crate::same_items::NestedItem
    );
    impl NestedItem {
        #[inline(always)]
        pub fn NestedItemFunction<'__this>(&'__this mut self) -> ::ffi_11::c_int {
            unsafe { self::nested_item::NestedItemFunction(self) }
        }
    }

    impl Default for NestedItem {
        #[inline(always)]
        fn default() -> Self {
            let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
            unsafe {
                crate::detail::__rust_thunk___ZN4Same10NestedItemC1Ev(&raw mut tmp as *mut _);
                tmp.assume_init()
            }
        }
    }

    pub mod nested_item {
        #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
        #[inline(always)]
        pub fn NestedItemFunction<'__this>(
            __this: &'__this mut crate::same_items::NestedItem,
        ) -> ::ffi_11::c_int {
            unsafe {
                crate::detail::__rust_thunk___ZN4Same10NestedItem18NestedItemFunctionEv(__this)
            }
        }
    }

    #[repr(transparent)]
    #[derive(Debug, PartialEq, Eq, Copy, Clone, Hash, PartialOrd, Ord)]
    #[cfi_encoding = "N4Same10NestedEnumE"]
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=Same :: NestedEnum")]
    pub struct NestedEnum(::ffi_11::c_int);
    impl NestedEnum {
        pub const kOne: NestedEnum = NestedEnum(::ffi_11::new_c_int(0));
        pub const kTwo: NestedEnum = NestedEnum(::ffi_11::new_c_int(1));
        pub const fn from_raw(value: ::ffi_11::c_int) -> Self {
            Self(value)
        }
        pub const fn into_raw(self) -> ::ffi_11::c_int {
            self.0
        }
    }
    impl From<::ffi_11::c_int> for NestedEnum {
        fn from(value: ::ffi_11::c_int) -> NestedEnum {
            NestedEnum(value)
        }
    }
    impl From<NestedEnum> for ::ffi_11::c_int {
        fn from(value: NestedEnum) -> ::ffi_11::c_int {
            value.0
        }
    }
}

pub mod foo {
    #[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)]
    #[cfi_encoding = "N3foo3FooE"]
    #[repr(C)]
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=foo :: Foo")]
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
    pub struct Foo {
        __non_field_data: [::core::mem::MaybeUninit<u8>; 1],
    }
    unsafe impl ::cxx::ExternType for Foo {
        type Id = ::cxx::type_id!("foo :: Foo");
        type Kind = ::cxx::kind::Trivial;
    }
    forward_declare::unsafe_define!(forward_declare::symbol!("foo :: Foo"), crate::foo::Foo);

    impl Default for Foo {
        #[inline(always)]
        fn default() -> Self {
            let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
            unsafe {
                crate::detail::__rust_thunk___ZN3foo3FooC1Ev(&raw mut tmp as *mut _);
                tmp.assume_init()
            }
        }
    }

    pub mod foo {
        #[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)]
        #[cfi_encoding = "N3foo3Foo3fooE"]
        #[repr(C)]
        #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=foo :: Foo :: foo")]
        #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
        pub struct foo {
            __non_field_data: [::core::mem::MaybeUninit<u8>; 1],
        }
        unsafe impl ::cxx::ExternType for foo {
            type Id = ::cxx::type_id!("foo :: Foo :: foo");
            type Kind = ::cxx::kind::Trivial;
        }
        forward_declare::unsafe_define!(
            forward_declare::symbol!("foo :: Foo :: foo"),
            crate::foo::foo::foo
        );
        impl foo {
            #[inline(always)]
            pub fn BFunction() -> ::ffi_11::c_int {
                unsafe { self::foo_items::BFunction() }
            }
        }

        impl Default for foo {
            #[inline(always)]
            fn default() -> Self {
                let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
                unsafe {
                    crate::detail::__rust_thunk___ZN3foo3Foo3fooC1Ev(&raw mut tmp as *mut _);
                    tmp.assume_init()
                }
            }
        }

        pub mod foo_items {
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
            #[inline(always)]
            pub fn BFunction() -> ::ffi_11::c_int {
                unsafe { crate::detail::__rust_thunk___ZN3foo3Foo3foo9BFunctionEv() }
            }
            #[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)]
            #[cfi_encoding = "N3foo3Foo3foo4ItemE"]
            #[repr(C)]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=foo :: Foo :: foo :: Item")]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
            pub struct Item {
                __non_field_data: [::core::mem::MaybeUninit<u8>; 1],
            }
            unsafe impl ::cxx::ExternType for Item {
                type Id = ::cxx::type_id!("foo :: Foo :: foo :: Item");
                type Kind = ::cxx::kind::Trivial;
            }
            forward_declare::unsafe_define!(
                forward_declare::symbol!("foo :: Foo :: foo :: Item"),
                crate::foo::foo::foo_items::Item
            );

            impl Default for Item {
                #[inline(always)]
                fn default() -> Self {
                    let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
                    unsafe {
                        crate::detail::__rust_thunk___ZN3foo3Foo3foo4ItemC1Ev(
                            &raw mut tmp as *mut _,
                        );
                        tmp.assume_init()
                    }
                }
            }
        }
    }
}

// namespace foo

#[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)]
#[cfi_encoding = "8OuterCpp"]
#[repr(C)]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=OuterCpp")]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
pub struct OuterRustName {
    __non_field_data: [::core::mem::MaybeUninit<u8>; 1],
}
unsafe impl ::cxx::ExternType for OuterRustName {
    type Id = ::cxx::type_id!("OuterCpp");
    type Kind = ::cxx::kind::Trivial;
}
forward_declare::unsafe_define!(forward_declare::symbol!("OuterCpp"), crate::OuterRustName);

impl Default for OuterRustName {
    #[inline(always)]
    fn default() -> Self {
        let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
        unsafe {
            crate::detail::__rust_thunk___ZN8OuterCppC1Ev(&raw mut tmp as *mut _);
            tmp.assume_init()
        }
    }
}

pub mod outer_rust_name {
    #[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)]
    #[cfi_encoding = "N8OuterCpp5InnerE"]
    #[repr(C)]
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=OuterCpp :: Inner")]
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
    pub struct Inner {
        __non_field_data: [::core::mem::MaybeUninit<u8>; 1],
    }
    unsafe impl ::cxx::ExternType for Inner {
        type Id = ::cxx::type_id!("OuterCpp :: Inner");
        type Kind = ::cxx::kind::Trivial;
    }
    forward_declare::unsafe_define!(
        forward_declare::symbol!("OuterCpp :: Inner"),
        crate::outer_rust_name::Inner
    );

    impl Default for Inner {
        #[inline(always)]
        fn default() -> Self {
            let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
            unsafe {
                crate::detail::__rust_thunk___ZN8OuterCpp5InnerC1Ev(&raw mut tmp as *mut _);
                tmp.assume_init()
            }
        }
    }
}

mod detail {
    #[allow(unused_imports)]
    use super::*;
    unsafe extern "C" {
        pub(crate) unsafe fn __rust_thunk___ZN4same9AFunctionEv() -> ::ffi_11::c_int;
        pub(crate) unsafe fn __rust_thunk___ZN4SameC1Ev(__this: *mut ::core::ffi::c_void);
        pub(crate) unsafe fn __rust_thunk___ZN4Same10NestedItemC1Ev(
            __this: *mut ::core::ffi::c_void,
        );
        pub(crate) unsafe fn __rust_thunk___ZN4Same10NestedItem18NestedItemFunctionEv<'__this>(
            __this: &'__this mut crate::same_items::NestedItem,
        ) -> ::ffi_11::c_int;
        pub(crate) unsafe fn __rust_thunk___ZN4Same6MethodEv<'__this>(
            __this: &'__this mut crate::Same,
        ) -> ::ffi_11::c_int;
        pub(crate) unsafe fn __rust_thunk___ZN3foo3FooC1Ev(__this: *mut ::core::ffi::c_void);
        pub(crate) unsafe fn __rust_thunk___ZN3foo3Foo3fooC1Ev(__this: *mut ::core::ffi::c_void);
        pub(crate) unsafe fn __rust_thunk___ZN3foo3Foo3foo4ItemC1Ev(
            __this: *mut ::core::ffi::c_void,
        );
        pub(crate) unsafe fn __rust_thunk___ZN3foo3Foo3foo9BFunctionEv() -> ::ffi_11::c_int;
        pub(crate) unsafe fn __rust_thunk___ZN8OuterCppC1Ev(__this: *mut ::core::ffi::c_void);
        pub(crate) unsafe fn __rust_thunk___ZN8OuterCpp5InnerC1Ev(__this: *mut ::core::ffi::c_void);
    }
}

const _: () = {
    assert!(::core::mem::size_of::<crate::same_items::NestedItem>() == 1);
    assert!(::core::mem::align_of::<crate::same_items::NestedItem>() == 1);
    static_assertions::assert_impl_all!(crate::same_items::NestedItem: Copy,Clone);
    static_assertions::assert_not_impl_any!(crate::same_items::NestedItem: Drop);

    assert!(::core::mem::size_of::<crate::Same>() == 1);
    assert!(::core::mem::align_of::<crate::Same>() == 1);
    static_assertions::assert_impl_all!(crate::Same: Copy,Clone);
    static_assertions::assert_not_impl_any!(crate::Same: Drop);

    assert!(::core::mem::size_of::<crate::foo::foo::foo_items::Item>() == 1);
    assert!(::core::mem::align_of::<crate::foo::foo::foo_items::Item>() == 1);
    static_assertions::assert_impl_all!(crate::foo::foo::foo_items::Item: Copy,Clone);
    static_assertions::assert_not_impl_any!(crate::foo::foo::foo_items::Item: Drop);

    assert!(::core::mem::size_of::<crate::foo::foo::foo>() == 1);
    assert!(::core::mem::align_of::<crate::foo::foo::foo>() == 1);
    static_assertions::assert_impl_all!(crate::foo::foo::foo: Copy,Clone);
    static_assertions::assert_not_impl_any!(crate::foo::foo::foo: Drop);

    assert!(::core::mem::size_of::<crate::foo::Foo>() == 1);
    assert!(::core::mem::align_of::<crate::foo::Foo>() == 1);
    static_assertions::assert_impl_all!(crate::foo::Foo: Copy,Clone);
    static_assertions::assert_not_impl_any!(crate::foo::Foo: Drop);

    assert!(::core::mem::size_of::<crate::outer_rust_name::Inner>() == 1);
    assert!(::core::mem::align_of::<crate::outer_rust_name::Inner>() == 1);
    static_assertions::assert_impl_all!(crate::outer_rust_name::Inner: Copy,Clone);
    static_assertions::assert_not_impl_any!(crate::outer_rust_name::Inner: Drop);

    assert!(::core::mem::size_of::<crate::OuterRustName>() == 1);
    assert!(::core::mem::align_of::<crate::OuterRustName>() == 1);
    static_assertions::assert_impl_all!(crate::OuterRustName: Copy,Clone);
    static_assertions::assert_not_impl_any!(crate::OuterRustName: Drop);
};
