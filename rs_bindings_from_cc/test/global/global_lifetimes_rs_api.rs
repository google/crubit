// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

// Automatically @generated Rust bindings for the following C++ target:
// //rs_bindings_from_cc/test/global:global_lifetimes

#![rustfmt::skip]
#![feature(cfi_encoding, custom_inner_attributes, negative_impls)]
#![allow(stable_features)]
#![allow(improper_ctypes)]
#![allow(nonstandard_style)]
#![allow(unused)]
#![allow(deprecated)]
#![allow(unknown_lints, suspicious_runtime_symbol_definitions)]
#![deny(warnings)]
unsafe extern "C" {
    pub static mut extern_span:
        ::_y__y_third_party_y_absl_y_types_x_span::absl::Span<'static, ::ffi_11::c_int>;
}

unsafe extern "C" {
    pub static mut kExternConstSpan:
        ::_y__y_third_party_y_absl_y_types_x_span::absl::Span<'static, ::ffi_11::c_int>;
}

unsafe extern "C" {
    pub static mut extern_string_view_span: ::_y__y_third_party_y_absl_y_types_x_span::absl::Span<
        'static,
        ::cc_std::std::__u::raw_string_view,
    >;
}

unsafe extern "C" {
    pub static mut extern_optional_span: ::cc_std::std::trivial_optional<
        ::_y__y_third_party_y_absl_y_types_x_span::absl::Span<'static, ::ffi_11::c_int>,
    >;
}

unsafe extern "C" {
    pub static mut extern_span_vector: ::cc_std::std::vector<
        ::_y__y_third_party_y_absl_y_types_x_span::absl::Span<'static, ::ffi_11::c_int>,
    >;
}

unsafe extern "C" {
    pub static mut extern_span_ptr: ::cc_std::std::Nullable<
        ::cc_std::std::unique_ptr<
            ::_y__y_third_party_y_absl_y_types_x_span::absl::Span<'static, ::ffi_11::c_int>,
        >,
    >;
}

/// The same holds for a record with lifetime parameters.
///
/// # Safety
///
/// To call a function that accepts this type, you must uphold these requirements:
/// * Document why the following public unsafe fields of this type cannot be misused by callee:
///   * `p`: raw pointer
#[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)]
#[cfi_encoding = "6IntRef"]
#[repr(C)]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=IntRef")]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
pub struct IntRef<'a> {
    pub p: *const ::ffi_11::c_int,
    __marker_a: ::core::marker::PhantomData<fn(&'a ()) -> &'a ()>,
}
unsafe impl<'a> ::cxx::ExternType for IntRef<'a> {
    type Id = ::cxx::type_id!("IntRef");
    type Kind = ::cxx::kind::Trivial;
}
forward_declare::unsafe_define!(forward_declare::symbol!("IntRef"), crate::IntRef<'_>);

impl<'a> Default for IntRef<'a> {
    #[inline(always)]
    fn default() -> Self {
        let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
        unsafe {
            crate::detail::__rust_thunk___ZN6IntRefC1Ev(&raw mut tmp as *mut _);
            tmp.assume_init()
        }
    }
}

unsafe extern "C" {
    pub static mut kExternConstIntRef: crate::IntRef<'static>;
}

unsafe extern "C" {
    pub static mut kExternConstIntRefVector: ::cc_std::std::vector<crate::IntRef<'static>>;
}

unsafe extern "C" {
    pub static mut kExternConstIntRefPtr:
        ::cc_std::std::Nullable<::cc_std::std::unique_ptr<crate::IntRef<'static>>>;
}

unsafe extern "C" {
    pub static mut kExternConstIntRefSpan:
        ::_y__y_third_party_y_absl_y_types_x_span::absl::Span<'static, crate::IntRef<'static>>;
}

// And for a type mapped to an existing Rust type with a lifetime parameter.

unsafe extern "C" {
    pub static mut kExternConstByteRef: ::crubit_support::Unsafe<&'static u8>;
}

#[inline(always)]
pub fn GetExternSpanFront() -> ::ffi_11::c_int {
    unsafe { crate::detail::__rust_thunk___Z18GetExternSpanFrontv() }
}

/// Class template instantiations that aren't named by a C++ type alias.
pub mod zz_template_instantiations {
    #[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)]
    #[cfi_encoding = "__CcTemplateInstSt16initializer_listI6IntRefE"]
    #[repr(C, align(8))]
    #[cfg_attr(
        not(doc),
        doc = "CRUBIT_ANNOTATE: cpp_type=std :: initializer_list < struct IntRef >"
    )]
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
    pub struct __CcTemplateInstSt16initializer_listI6IntRefE {
        __non_field_data: [::core::mem::MaybeUninit<u8>; 0],
        /// Reason for representing this field as a blob of bytes:
        /// Types of non-public C++ fields can be elided away
        pub(crate) __begin_: [::core::mem::MaybeUninit<u8>; 8],
        /// Reason for representing this field as a blob of bytes:
        /// Types of non-public C++ fields can be elided away
        pub(crate) __size_: [::core::mem::MaybeUninit<u8>; 8],
    }
    /// Cannot infer `Send` because:
    /// * fields `__begin_`, `__size_` are represented as opaque bytes
    impl !Send for __CcTemplateInstSt16initializer_listI6IntRefE {}
    /// Cannot infer `Sync` because:
    /// * fields `__begin_`, `__size_` are represented as opaque bytes
    impl !Sync for __CcTemplateInstSt16initializer_listI6IntRefE {}
    forward_declare::unsafe_define!(
        forward_declare::symbol!("std :: initializer_list < struct IntRef >"),
        crate::zz_template_instantiations::__CcTemplateInstSt16initializer_listI6IntRefE
    );
    impl __CcTemplateInstSt16initializer_listI6IntRefE {
        #[must_use]
        #[inline(always)]
        pub fn data<'__this>(&'__this self) -> *const crate::IntRef<'static> {
            unsafe {
                crate::detail::__rust_thunk__672657b4__ZNKSt16initializer_listI6IntRefE4dataEv(self)
            }
        }
        #[must_use]
        #[inline(always)]
        pub fn size<'__this>(&'__this self) -> usize {
            unsafe {
                crate::detail::__rust_thunk__570e9137__ZNKSt16initializer_listI6IntRefE4sizeEv(self)
            }
        }
        #[must_use]
        #[inline(always)]
        pub fn empty<'__this>(&'__this self) -> bool {
            unsafe {
                crate::detail::__rust_thunk__dc370ba8__ZNKSt16initializer_listI6IntRefE5emptyEv(
                    self,
                )
            }
        }
        #[must_use]
        #[inline(always)]
        pub fn begin<'__this>(&'__this self) -> *const crate::IntRef<'static> {
            unsafe {
                crate::detail::__rust_thunk__b816fe76__ZNKSt16initializer_listI6IntRefE5beginEv(
                    self,
                )
            }
        }
        #[must_use]
        #[inline(always)]
        pub fn end<'__this>(&'__this self) -> *const crate::IntRef<'static> {
            unsafe {
                crate::detail::__rust_thunk__73d4e7ea__ZNKSt16initializer_listI6IntRefE3endEv(self)
            }
        }
    }

    impl Default for __CcTemplateInstSt16initializer_listI6IntRefE {
        #[inline(always)]
        fn default() -> Self {
            let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
            unsafe {
                crate::detail::__rust_thunk__aff38f45__ZNSt16initializer_listI6IntRefEC1Ev(
                    &raw mut tmp as *mut _,
                );
                tmp.assume_init()
            }
        }
    }

    #[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)]
    #[cfi_encoding = "__CcTemplateInstSt16initializer_listIN4absl4SpanIKiEEE"]
    #[repr(C, align(8))]
    #[cfg_attr(
        not(doc),
        doc = "CRUBIT_ANNOTATE: cpp_type=std :: initializer_list < class absl :: Span < const int >>"
    )]
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
    pub struct __CcTemplateInstSt16initializer_listIN4absl4SpanIKiEEE {
        __non_field_data: [::core::mem::MaybeUninit<u8>; 0],
        /// Reason for representing this field as a blob of bytes:
        /// Types of non-public C++ fields can be elided away
        pub(crate) __begin_: [::core::mem::MaybeUninit<u8>; 8],
        /// Reason for representing this field as a blob of bytes:
        /// Types of non-public C++ fields can be elided away
        pub(crate) __size_: [::core::mem::MaybeUninit<u8>; 8],
    }
    /// Cannot infer `Send` because:
    /// * fields `__begin_`, `__size_` are represented as opaque bytes
    impl !Send for __CcTemplateInstSt16initializer_listIN4absl4SpanIKiEEE {}
    /// Cannot infer `Sync` because:
    /// * fields `__begin_`, `__size_` are represented as opaque bytes
    impl !Sync for __CcTemplateInstSt16initializer_listIN4absl4SpanIKiEEE {}
    forward_declare::unsafe_define!(
        forward_declare::symbol!("std :: initializer_list < class absl :: Span < const int >>"),
        crate::zz_template_instantiations::__CcTemplateInstSt16initializer_listIN4absl4SpanIKiEEE
    );
    impl __CcTemplateInstSt16initializer_listIN4absl4SpanIKiEEE {
        #[must_use]
        #[inline(always)]
        pub fn data<'__this>(
            &'__this self,
        ) -> *const ::_y__y_third_party_y_absl_y_types_x_span::absl::RawSpan<::ffi_11::c_int>
        {
            unsafe {
                crate::detail::__rust_thunk__672657b4__ZNKSt16initializer_listIN4absl4SpanIKiEEE4dataEv(self)
            }
        }
        #[must_use]
        #[inline(always)]
        pub fn size<'__this>(&'__this self) -> usize {
            unsafe {
                crate::detail::__rust_thunk__570e9137__ZNKSt16initializer_listIN4absl4SpanIKiEEE4sizeEv(self)
            }
        }
        #[must_use]
        #[inline(always)]
        pub fn empty<'__this>(&'__this self) -> bool {
            unsafe {
                crate::detail::__rust_thunk__dc370ba8__ZNKSt16initializer_listIN4absl4SpanIKiEEE5emptyEv(self)
            }
        }
        #[must_use]
        #[inline(always)]
        pub fn begin<'__this>(
            &'__this self,
        ) -> *const ::_y__y_third_party_y_absl_y_types_x_span::absl::RawSpan<::ffi_11::c_int>
        {
            unsafe {
                crate::detail::__rust_thunk__b816fe76__ZNKSt16initializer_listIN4absl4SpanIKiEEE5beginEv(self)
            }
        }
        #[must_use]
        #[inline(always)]
        pub fn end<'__this>(
            &'__this self,
        ) -> *const ::_y__y_third_party_y_absl_y_types_x_span::absl::RawSpan<::ffi_11::c_int>
        {
            unsafe {
                crate::detail::__rust_thunk__73d4e7ea__ZNKSt16initializer_listIN4absl4SpanIKiEEE3endEv(self)
            }
        }
    }

    impl Default for __CcTemplateInstSt16initializer_listIN4absl4SpanIKiEEE {
        #[inline(always)]
        fn default() -> Self {
            let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
            unsafe {
                crate::detail::__rust_thunk__aff38f45__ZNSt16initializer_listIN4absl4SpanIKiEEEC1Ev(
                    &raw mut tmp as *mut _,
                );
                tmp.assume_init()
            }
        }
    }

    #[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)]
    #[cfi_encoding = "__CcTemplateInstNSt3__u16reverse_iteratorINS_11__wrap_iterIP6IntRefEEEE"]
    #[repr(C, align(8))]
    #[cfg_attr(
        not(doc),
        doc = "CRUBIT_ANNOTATE: cpp_type=std :: reverse_iterator < class std :: __wrap_iter < struct IntRef *>>"
    )]
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
    pub struct __CcTemplateInstNSt3__u16reverse_iteratorINS_11__wrap_iterIP6IntRefEEEE {
        __non_field_data: [::core::mem::MaybeUninit<u8>; 0],
        /// Reason for representing this field as a blob of bytes:
        /// Types of non-public C++ fields can be elided away
        pub(crate) current: [::core::mem::MaybeUninit<u8>; 8],
    }
    /// Cannot infer `Send` because:
    /// * base class subobjects are not represented as Rust fields
    /// * field `current` is represented as opaque bytes
    impl !Send for __CcTemplateInstNSt3__u16reverse_iteratorINS_11__wrap_iterIP6IntRefEEEE {}
    /// Cannot infer `Sync` because:
    /// * base class subobjects are not represented as Rust fields
    /// * field `current` is represented as opaque bytes
    impl !Sync for __CcTemplateInstNSt3__u16reverse_iteratorINS_11__wrap_iterIP6IntRefEEEE {}
    forward_declare::unsafe_define!(forward_declare::symbol!("std :: reverse_iterator < class std :: __wrap_iter < struct IntRef *>>"),crate::zz_template_instantiations::__CcTemplateInstNSt3__u16reverse_iteratorINS_11__wrap_iterIP6IntRefEEEE);
    impl __CcTemplateInstNSt3__u16reverse_iteratorINS_11__wrap_iterIP6IntRefEEEE {
        #[must_use]
        #[inline(always)]
        pub fn base<'__this>(
            &'__this self,
        ) -> crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIP6IntRefEE
        {
            unsafe {
                let mut __crubit_return=::core::mem::MaybeUninit::<crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIP6IntRefEE>::uninit();
                crate::detail::__rust_thunk__b71242d9__ZNKSt3__u16reverse_iteratorINS_11__wrap_iterIP6IntRefEEE4baseEv(&raw mut __crubit_return as*mut::core::ffi::c_void,self);
                __crubit_return.assume_init()
            }
        }
    }

    impl Default for __CcTemplateInstNSt3__u16reverse_iteratorINS_11__wrap_iterIP6IntRefEEEE {
        #[inline(always)]
        fn default() -> Self {
            let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
            unsafe {
                crate::detail::__rust_thunk__5ecfaf3d__ZNSt3__u16reverse_iteratorINS_11__wrap_iterIP6IntRefEEEC1Ev(&raw mut tmp as*mut _);
                tmp.assume_init()
            }
        }
    }

    impl From<crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIP6IntRefEE>
        for __CcTemplateInstNSt3__u16reverse_iteratorINS_11__wrap_iterIP6IntRefEEEE
    {
        #[inline(always)]
        fn from(
            args: crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIP6IntRefEE,
        ) -> Self {
            let mut __x = args;
            let mut __x = ::core::mem::MaybeUninit::new(__x);
            let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
            unsafe {
                crate::detail::__rust_thunk__41521ab8__ZNSt3__u16reverse_iteratorINS_11__wrap_iterIP6IntRefEEEC1ES4_(&raw mut tmp as*mut _,__x.as_mut_ptr());
                tmp.assume_init()
            }
        }
    }
    impl
        ::ctor::CtorNew<
            crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIP6IntRefEE,
        > for __CcTemplateInstNSt3__u16reverse_iteratorINS_11__wrap_iterIP6IntRefEEEE
    {
        type CtorType = Self;
        type Error = ::ctor::Infallible;
        #[inline(always)]
        fn ctor_new(
            args: crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIP6IntRefEE,
        ) -> Self::CtorType {
            <Self as From<
                crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIP6IntRefEE,
            >>::from(args)
        }
    }

    #[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)]
    #[cfi_encoding = "__CcTemplateInstNSt3__u16reverse_iteratorINS_11__wrap_iterIPK6IntRefEEEE"]
    #[repr(C, align(8))]
    #[cfg_attr(
        not(doc),
        doc = "CRUBIT_ANNOTATE: cpp_type=std :: reverse_iterator < class std :: __wrap_iter < const struct IntRef *>>"
    )]
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
    pub struct __CcTemplateInstNSt3__u16reverse_iteratorINS_11__wrap_iterIPK6IntRefEEEE {
        __non_field_data: [::core::mem::MaybeUninit<u8>; 0],
        /// Reason for representing this field as a blob of bytes:
        /// Types of non-public C++ fields can be elided away
        pub(crate) current: [::core::mem::MaybeUninit<u8>; 8],
    }
    /// Cannot infer `Send` because:
    /// * base class subobjects are not represented as Rust fields
    /// * field `current` is represented as opaque bytes
    impl !Send for __CcTemplateInstNSt3__u16reverse_iteratorINS_11__wrap_iterIPK6IntRefEEEE {}
    /// Cannot infer `Sync` because:
    /// * base class subobjects are not represented as Rust fields
    /// * field `current` is represented as opaque bytes
    impl !Sync for __CcTemplateInstNSt3__u16reverse_iteratorINS_11__wrap_iterIPK6IntRefEEEE {}
    forward_declare::unsafe_define!(forward_declare::symbol!("std :: reverse_iterator < class std :: __wrap_iter < const struct IntRef *>>"),crate::zz_template_instantiations::__CcTemplateInstNSt3__u16reverse_iteratorINS_11__wrap_iterIPK6IntRefEEEE);
    impl __CcTemplateInstNSt3__u16reverse_iteratorINS_11__wrap_iterIPK6IntRefEEEE {
        #[must_use]
        #[inline(always)]
        pub fn base<'__this>(
            &'__this self,
        ) -> crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIPK6IntRefEE
        {
            unsafe {
                let mut __crubit_return=::core::mem::MaybeUninit::<crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIPK6IntRefEE>::uninit();
                crate::detail::__rust_thunk__b71242d9__ZNKSt3__u16reverse_iteratorINS_11__wrap_iterIPK6IntRefEEE4baseEv(&raw mut __crubit_return as*mut::core::ffi::c_void,self);
                __crubit_return.assume_init()
            }
        }
    }

    impl Default for __CcTemplateInstNSt3__u16reverse_iteratorINS_11__wrap_iterIPK6IntRefEEEE {
        #[inline(always)]
        fn default() -> Self {
            let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
            unsafe {
                crate::detail::__rust_thunk__5ecfaf3d__ZNSt3__u16reverse_iteratorINS_11__wrap_iterIPK6IntRefEEEC1Ev(&raw mut tmp as*mut _);
                tmp.assume_init()
            }
        }
    }

    impl From<crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIPK6IntRefEE>
        for __CcTemplateInstNSt3__u16reverse_iteratorINS_11__wrap_iterIPK6IntRefEEEE
    {
        #[inline(always)]
        fn from(
            args: crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIPK6IntRefEE,
        ) -> Self {
            let mut __x = args;
            let mut __x = ::core::mem::MaybeUninit::new(__x);
            let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
            unsafe {
                crate::detail::__rust_thunk__41521ab8__ZNSt3__u16reverse_iteratorINS_11__wrap_iterIPK6IntRefEEEC1ES5_(&raw mut tmp as*mut _,__x.as_mut_ptr());
                tmp.assume_init()
            }
        }
    }
    impl
        ::ctor::CtorNew<
            crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIPK6IntRefEE,
        > for __CcTemplateInstNSt3__u16reverse_iteratorINS_11__wrap_iterIPK6IntRefEEEE
    {
        type CtorType = Self;
        type Error = ::ctor::Infallible;
        #[inline(always)]
        fn ctor_new(
            args: crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIPK6IntRefEE,
        ) -> Self::CtorType {
            <Self as From<
                crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIPK6IntRefEE,
            >>::from(args)
        }
    }

    #[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)]
    #[cfi_encoding = "__CcTemplateInstNSt3__u16reverse_iteratorINS_11__wrap_iterIPKN4absl4SpanIKiEEEEEE"]
    #[repr(C, align(8))]
    #[cfg_attr(
        not(doc),
        doc = "CRUBIT_ANNOTATE: cpp_type=std :: reverse_iterator < class std :: __wrap_iter < const class absl :: Span < const int > *>>"
    )]
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
    pub struct __CcTemplateInstNSt3__u16reverse_iteratorINS_11__wrap_iterIPKN4absl4SpanIKiEEEEEE {
        __non_field_data: [::core::mem::MaybeUninit<u8>; 0],
        /// Reason for representing this field as a blob of bytes:
        /// Types of non-public C++ fields can be elided away
        pub(crate) current: [::core::mem::MaybeUninit<u8>; 8],
    }
    /// Cannot infer `Send` because:
    /// * base class subobjects are not represented as Rust fields
    /// * field `current` is represented as opaque bytes
    impl !Send for __CcTemplateInstNSt3__u16reverse_iteratorINS_11__wrap_iterIPKN4absl4SpanIKiEEEEEE {}
    /// Cannot infer `Sync` because:
    /// * base class subobjects are not represented as Rust fields
    /// * field `current` is represented as opaque bytes
    impl !Sync for __CcTemplateInstNSt3__u16reverse_iteratorINS_11__wrap_iterIPKN4absl4SpanIKiEEEEEE {}
    forward_declare::unsafe_define!(forward_declare::symbol!("std :: reverse_iterator < class std :: __wrap_iter < const class absl :: Span < const int > *>>"),crate::zz_template_instantiations::__CcTemplateInstNSt3__u16reverse_iteratorINS_11__wrap_iterIPKN4absl4SpanIKiEEEEEE);
    impl __CcTemplateInstNSt3__u16reverse_iteratorINS_11__wrap_iterIPKN4absl4SpanIKiEEEEEE {
        #[must_use]
        #[inline(always)]
        pub fn base<'__this>(&'__this self) -> crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIPKN4absl4SpanIKiEEEE {
            unsafe {
                let mut __crubit_return = ::core::mem::MaybeUninit::<crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIPKN4absl4SpanIKiEEEE>::uninit();
                crate::detail::__rust_thunk__b71242d9__ZNKSt3__u16reverse_iteratorINS_11__wrap_iterIPKN4absl4SpanIKiEEEEE4baseEv(&raw mut __crubit_return as *mut ::core::ffi::c_void, self);
                __crubit_return.assume_init()
            }
        }
    }

    impl Default for __CcTemplateInstNSt3__u16reverse_iteratorINS_11__wrap_iterIPKN4absl4SpanIKiEEEEEE {
        #[inline(always)]
        fn default() -> Self {
            let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
            unsafe {
                crate::detail::__rust_thunk__5ecfaf3d__ZNSt3__u16reverse_iteratorINS_11__wrap_iterIPKN4absl4SpanIKiEEEEEC1Ev(&raw mut tmp as*mut _);
                tmp.assume_init()
            }
        }
    }

    impl From<crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIPKN4absl4SpanIKiEEEE> for __CcTemplateInstNSt3__u16reverse_iteratorINS_11__wrap_iterIPKN4absl4SpanIKiEEEEEE {
        #[inline(always)]
        fn from(args: crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIPKN4absl4SpanIKiEEEE) -> Self {
            let mut __x = args;
            let mut __x = ::core::mem::MaybeUninit::new(__x);
            let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
            unsafe {
                crate::detail::__rust_thunk__41521ab8__ZNSt3__u16reverse_iteratorINS_11__wrap_iterIPKN4absl4SpanIKiEEEEEC1ES8_(&raw mut tmp as *mut _, __x.as_mut_ptr());
                tmp.assume_init()
            }
        }
    }
    impl ::ctor::CtorNew<crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIPKN4absl4SpanIKiEEEE> for __CcTemplateInstNSt3__u16reverse_iteratorINS_11__wrap_iterIPKN4absl4SpanIKiEEEEEE {
        type CtorType = Self;
        type Error = ::ctor::Infallible;
        #[inline(always)]
        fn ctor_new(args: crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIPKN4absl4SpanIKiEEEE) -> Self::CtorType {
            <Self as From<crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIPKN4absl4SpanIKiEEEE>>::from(args)
        }
    }

    #[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)]
    #[cfi_encoding = "__CcTemplateInstNSt3__u16reverse_iteratorINS_11__wrap_iterIPN4absl4SpanIKiEEEEEE"]
    #[repr(C, align(8))]
    #[cfg_attr(
        not(doc),
        doc = "CRUBIT_ANNOTATE: cpp_type=std :: reverse_iterator < class std :: __wrap_iter < class absl :: Span < const int > *>>"
    )]
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
    pub struct __CcTemplateInstNSt3__u16reverse_iteratorINS_11__wrap_iterIPN4absl4SpanIKiEEEEEE {
        __non_field_data: [::core::mem::MaybeUninit<u8>; 0],
        /// Reason for representing this field as a blob of bytes:
        /// Types of non-public C++ fields can be elided away
        pub(crate) current: [::core::mem::MaybeUninit<u8>; 8],
    }
    /// Cannot infer `Send` because:
    /// * base class subobjects are not represented as Rust fields
    /// * field `current` is represented as opaque bytes
    impl !Send for __CcTemplateInstNSt3__u16reverse_iteratorINS_11__wrap_iterIPN4absl4SpanIKiEEEEEE {}
    /// Cannot infer `Sync` because:
    /// * base class subobjects are not represented as Rust fields
    /// * field `current` is represented as opaque bytes
    impl !Sync for __CcTemplateInstNSt3__u16reverse_iteratorINS_11__wrap_iterIPN4absl4SpanIKiEEEEEE {}
    forward_declare::unsafe_define!(forward_declare::symbol!("std :: reverse_iterator < class std :: __wrap_iter < class absl :: Span < const int > *>>"),crate::zz_template_instantiations::__CcTemplateInstNSt3__u16reverse_iteratorINS_11__wrap_iterIPN4absl4SpanIKiEEEEEE);
    impl __CcTemplateInstNSt3__u16reverse_iteratorINS_11__wrap_iterIPN4absl4SpanIKiEEEEEE {
        #[must_use]
        #[inline(always)]
        pub fn base<'__this>(&'__this self) -> crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIPN4absl4SpanIKiEEEE {
            unsafe {
                let mut __crubit_return = ::core::mem::MaybeUninit::<crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIPN4absl4SpanIKiEEEE>::uninit();
                crate::detail::__rust_thunk__b71242d9__ZNKSt3__u16reverse_iteratorINS_11__wrap_iterIPN4absl4SpanIKiEEEEE4baseEv(&raw mut __crubit_return as *mut ::core::ffi::c_void, self);
                __crubit_return.assume_init()
            }
        }
    }

    impl Default for __CcTemplateInstNSt3__u16reverse_iteratorINS_11__wrap_iterIPN4absl4SpanIKiEEEEEE {
        #[inline(always)]
        fn default() -> Self {
            let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
            unsafe {
                crate::detail::__rust_thunk__5ecfaf3d__ZNSt3__u16reverse_iteratorINS_11__wrap_iterIPN4absl4SpanIKiEEEEEC1Ev(&raw mut tmp as*mut _);
                tmp.assume_init()
            }
        }
    }

    impl From<crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIPN4absl4SpanIKiEEEE> for __CcTemplateInstNSt3__u16reverse_iteratorINS_11__wrap_iterIPN4absl4SpanIKiEEEEEE {
        #[inline(always)]
        fn from(args: crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIPN4absl4SpanIKiEEEE) -> Self {
            let mut __x = args;
            let mut __x = ::core::mem::MaybeUninit::new(__x);
            let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
            unsafe {
                crate::detail::__rust_thunk__41521ab8__ZNSt3__u16reverse_iteratorINS_11__wrap_iterIPN4absl4SpanIKiEEEEEC1ES7_(&raw mut tmp as *mut _, __x.as_mut_ptr());
                tmp.assume_init()
            }
        }
    }
    impl ::ctor::CtorNew<crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIPN4absl4SpanIKiEEEE> for __CcTemplateInstNSt3__u16reverse_iteratorINS_11__wrap_iterIPN4absl4SpanIKiEEEEEE {
        type CtorType = Self;
        type Error = ::ctor::Infallible;
        #[inline(always)]
        fn ctor_new(args: crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIPN4absl4SpanIKiEEEE) -> Self::CtorType {
            <Self as From<crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIPN4absl4SpanIKiEEEE>>::from(args)
        }
    }

    #[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)]
    #[cfi_encoding = "__CcTemplateInstNSt3__u16reverse_iteratorIPKcEE"]
    #[repr(C, align(8))]
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=std :: reverse_iterator < const char *>")]
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
    pub struct __CcTemplateInstNSt3__u16reverse_iteratorIPKcEE {
        __non_field_data: [::core::mem::MaybeUninit<u8>; 0],
        /// Reason for representing this field as a blob of bytes:
        /// Types of non-public C++ fields can be elided away
        pub(crate) current: [::core::mem::MaybeUninit<u8>; 8],
    }
    /// Cannot infer `Send` because:
    /// * base class subobjects are not represented as Rust fields
    /// * field `current` is represented as opaque bytes
    impl !Send for __CcTemplateInstNSt3__u16reverse_iteratorIPKcEE {}
    /// Cannot infer `Sync` because:
    /// * base class subobjects are not represented as Rust fields
    /// * field `current` is represented as opaque bytes
    impl !Sync for __CcTemplateInstNSt3__u16reverse_iteratorIPKcEE {}
    forward_declare::unsafe_define!(
        forward_declare::symbol!("std :: reverse_iterator < const char *>"),
        crate::zz_template_instantiations::__CcTemplateInstNSt3__u16reverse_iteratorIPKcEE
    );
    impl __CcTemplateInstNSt3__u16reverse_iteratorIPKcEE {
        #[must_use]
        #[inline(always)]
        pub fn base<'__this>(&'__this self) -> *const ::ffi_11::c_char {
            unsafe {
                crate::detail::__rust_thunk__b71242d9__ZNKSt3__u16reverse_iteratorIPKcE4baseEv(self)
            }
        }
    }

    impl Default for __CcTemplateInstNSt3__u16reverse_iteratorIPKcEE {
        #[inline(always)]
        fn default() -> Self {
            let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
            unsafe {
                crate::detail::__rust_thunk__5ecfaf3d__ZNSt3__u16reverse_iteratorIPKcEC1Ev(
                    &raw mut tmp as *mut _,
                );
                tmp.assume_init()
            }
        }
    }

    /// # Safety
    ///
    /// The caller must ensure that the following unsafe arguments are not misused by the function:
    /// * `__x`: raw pointer
    impl ::ctor::UnsafeFrom<*const ::ffi_11::c_char>
        for __CcTemplateInstNSt3__u16reverse_iteratorIPKcEE
    {
        #[inline(always)]
        unsafe fn unsafe_from(args: *const ::ffi_11::c_char) -> Self {
            let mut __x = args;
            let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
            unsafe {
                crate::detail::__rust_thunk__41521ab8__ZNSt3__u16reverse_iteratorIPKcEC1ES2_(
                    &raw mut tmp as *mut _,
                    __x,
                );
                tmp.assume_init()
            }
        }
    }
    impl ::ctor::UnsafeCtorNew<*const ::ffi_11::c_char>
        for __CcTemplateInstNSt3__u16reverse_iteratorIPKcEE
    {
        type CtorType = Self;
        type Error = ::ctor::Infallible;
        #[inline(always)]
        unsafe fn ctor_new(args: *const ::ffi_11::c_char) -> Self::CtorType {
            unsafe { <Self as ::ctor::UnsafeFrom<*const ::ffi_11::c_char>>::unsafe_from(args) }
        }
    }

    #[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)]
    #[cfi_encoding = "__CcTemplateInstNSt3__u16reverse_iteratorIPKwEE"]
    #[repr(C, align(8))]
    #[cfg_attr(
        not(doc),
        doc = "CRUBIT_ANNOTATE: cpp_type=std :: reverse_iterator < const wchar_t *>"
    )]
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
    pub struct __CcTemplateInstNSt3__u16reverse_iteratorIPKwEE {
        __non_field_data: [::core::mem::MaybeUninit<u8>; 0],
        /// Reason for representing this field as a blob of bytes:
        /// Types of non-public C++ fields can be elided away
        pub(crate) current: [::core::mem::MaybeUninit<u8>; 8],
    }
    /// Cannot infer `Send` because:
    /// * base class subobjects are not represented as Rust fields
    /// * field `current` is represented as opaque bytes
    impl !Send for __CcTemplateInstNSt3__u16reverse_iteratorIPKwEE {}
    /// Cannot infer `Sync` because:
    /// * base class subobjects are not represented as Rust fields
    /// * field `current` is represented as opaque bytes
    impl !Sync for __CcTemplateInstNSt3__u16reverse_iteratorIPKwEE {}
    forward_declare::unsafe_define!(
        forward_declare::symbol!("std :: reverse_iterator < const wchar_t *>"),
        crate::zz_template_instantiations::__CcTemplateInstNSt3__u16reverse_iteratorIPKwEE
    );

    impl Default for __CcTemplateInstNSt3__u16reverse_iteratorIPKwEE {
        #[inline(always)]
        fn default() -> Self {
            let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
            unsafe {
                crate::detail::__rust_thunk__5ecfaf3d__ZNSt3__u16reverse_iteratorIPKwEC1Ev(
                    &raw mut tmp as *mut _,
                );
                tmp.assume_init()
            }
        }
    }

    #[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)]
    #[cfi_encoding = "__CcTemplateInstNSt3__u9allocatorI6IntRefEE"]
    #[repr(C)]
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=std :: allocator < struct IntRef >")]
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
    pub struct __CcTemplateInstNSt3__u9allocatorI6IntRefEE {
        __non_field_data: [::core::mem::MaybeUninit<u8>; 1],
    }
    forward_declare::unsafe_define!(
        forward_declare::symbol!("std :: allocator < struct IntRef >"),
        crate::zz_template_instantiations::__CcTemplateInstNSt3__u9allocatorI6IntRefEE
    );
    impl __CcTemplateInstNSt3__u9allocatorI6IntRefEE {
        #[must_use]
        #[inline(always)]
        pub fn allocate<'__this>(&'__this mut self, __n: usize) -> *mut crate::IntRef<'static> {
            unsafe {
                crate::detail::__rust_thunk__7558e3ce__ZNSt3__u9allocatorI6IntRefE8allocateEm(
                    self, __n,
                )
            }
        }
    }

    impl Default for __CcTemplateInstNSt3__u9allocatorI6IntRefEE {
        #[inline(always)]
        fn default() -> Self {
            let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
            unsafe {
                crate::detail::__rust_thunk__1bab353b__ZNSt3__u9allocatorI6IntRefEC1Ev(
                    &raw mut tmp as *mut _,
                );
                tmp.assume_init()
            }
        }
    }

    #[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)]
    #[cfi_encoding = "__CcTemplateInstNSt3__u9allocatorIN4absl4SpanIKiEEEE"]
    #[repr(C)]
    #[cfg_attr(
        not(doc),
        doc = "CRUBIT_ANNOTATE: cpp_type=std :: allocator < class absl :: Span < const int >>"
    )]
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
    pub struct __CcTemplateInstNSt3__u9allocatorIN4absl4SpanIKiEEEE {
        __non_field_data: [::core::mem::MaybeUninit<u8>; 1],
    }
    forward_declare::unsafe_define!(
        forward_declare::symbol!("std :: allocator < class absl :: Span < const int >>"),
        crate::zz_template_instantiations::__CcTemplateInstNSt3__u9allocatorIN4absl4SpanIKiEEEE
    );
    impl __CcTemplateInstNSt3__u9allocatorIN4absl4SpanIKiEEEE {
        #[must_use]
        #[inline(always)]
        pub fn allocate<'__this>(
            &'__this mut self,
            __n: usize,
        ) -> *mut ::_y__y_third_party_y_absl_y_types_x_span::absl::RawSpan<::ffi_11::c_int>
        {
            unsafe {
                crate::detail::__rust_thunk__7558e3ce__ZNSt3__u9allocatorIN4absl4SpanIKiEEE8allocateEm(self,__n)
            }
        }
    }

    impl Default for __CcTemplateInstNSt3__u9allocatorIN4absl4SpanIKiEEEE {
        #[inline(always)]
        fn default() -> Self {
            let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
            unsafe {
                crate::detail::__rust_thunk__1bab353b__ZNSt3__u9allocatorIN4absl4SpanIKiEEEC1Ev(
                    &raw mut tmp as *mut _,
                );
                tmp.assume_init()
            }
        }
    }

    #[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)]
    #[cfi_encoding = "__CcTemplateInstNSt3__u11__wrap_iterIP6IntRefEE"]
    #[repr(C, align(8))]
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=std :: __wrap_iter < struct IntRef *>")]
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
    pub struct __CcTemplateInstNSt3__u11__wrap_iterIP6IntRefEE {
        __non_field_data: [::core::mem::MaybeUninit<u8>; 0],
        /// Reason for representing this field as a blob of bytes:
        /// Types of non-public C++ fields can be elided away
        pub(crate) __i_: [::core::mem::MaybeUninit<u8>; 8],
    }
    /// Cannot infer `Send` because:
    /// * field `__i_` is represented as opaque bytes
    impl !Send for __CcTemplateInstNSt3__u11__wrap_iterIP6IntRefEE {}
    /// Cannot infer `Sync` because:
    /// * field `__i_` is represented as opaque bytes
    impl !Sync for __CcTemplateInstNSt3__u11__wrap_iterIP6IntRefEE {}
    forward_declare::unsafe_define!(
        forward_declare::symbol!("std :: __wrap_iter < struct IntRef *>"),
        crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIP6IntRefEE
    );

    impl Default for __CcTemplateInstNSt3__u11__wrap_iterIP6IntRefEE {
        #[inline(always)]
        fn default() -> Self {
            let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
            unsafe {
                crate::detail::__rust_thunk__169210b5__ZNSt3__u11__wrap_iterIP6IntRefEC1Ev(
                    &raw mut tmp as *mut _,
                );
                tmp.assume_init()
            }
        }
    }

    impl<'__this> ::core::ops::Add<isize> for &'__this crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIP6IntRefEE {
        type Output = crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIP6IntRefEE;
        #[inline(always)]
        fn add(self, __n: isize) -> Self::Output {
            unsafe {
                let mut __crubit_return = ::core::mem::MaybeUninit::<crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIP6IntRefEE>::uninit();
                crate::detail::__rust_thunk__feb19302__ZNKSt3__u11__wrap_iterIP6IntRefEplEl(
                    &raw mut __crubit_return as *mut ::core::ffi::c_void,
                    self,
                    __n,
                );
                __crubit_return.assume_init()
            }
        }
    }

    impl ::core::ops::AddAssign<isize> for __CcTemplateInstNSt3__u11__wrap_iterIP6IntRefEE {
        #[inline(always)]
        fn add_assign<'__this>(&'__this mut self, __n: isize) {
            unsafe {
                crate::detail::__rust_thunk__db52d2a4__ZNSt3__u11__wrap_iterIP6IntRefEpLEl(
                    self, __n,
                );
            }
        }
    }

    impl<'__this> ::core::ops::Sub<isize> for &'__this crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIP6IntRefEE {
        type Output = crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIP6IntRefEE;
        #[inline(always)]
        fn sub(self, __n: isize) -> Self::Output {
            unsafe {
                let mut __crubit_return = ::core::mem::MaybeUninit::<crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIP6IntRefEE>::uninit();
                crate::detail::__rust_thunk__f47f58b6__ZNKSt3__u11__wrap_iterIP6IntRefEmiEl(
                    &raw mut __crubit_return as *mut ::core::ffi::c_void,
                    self,
                    __n,
                );
                __crubit_return.assume_init()
            }
        }
    }

    impl ::core::ops::SubAssign<isize> for __CcTemplateInstNSt3__u11__wrap_iterIP6IntRefEE {
        #[inline(always)]
        fn sub_assign<'__this>(&'__this mut self, __n: isize) {
            unsafe {
                crate::detail::__rust_thunk__c8353da9__ZNSt3__u11__wrap_iterIP6IntRefEmIEl(
                    self, __n,
                );
            }
        }
    }

    #[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)]
    #[cfi_encoding = "__CcTemplateInstNSt3__u11__wrap_iterIPK6IntRefEE"]
    #[repr(C, align(8))]
    #[cfg_attr(
        not(doc),
        doc = "CRUBIT_ANNOTATE: cpp_type=std :: __wrap_iter < const struct IntRef *>"
    )]
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
    pub struct __CcTemplateInstNSt3__u11__wrap_iterIPK6IntRefEE {
        __non_field_data: [::core::mem::MaybeUninit<u8>; 0],
        /// Reason for representing this field as a blob of bytes:
        /// Types of non-public C++ fields can be elided away
        pub(crate) __i_: [::core::mem::MaybeUninit<u8>; 8],
    }
    /// Cannot infer `Send` because:
    /// * field `__i_` is represented as opaque bytes
    impl !Send for __CcTemplateInstNSt3__u11__wrap_iterIPK6IntRefEE {}
    /// Cannot infer `Sync` because:
    /// * field `__i_` is represented as opaque bytes
    impl !Sync for __CcTemplateInstNSt3__u11__wrap_iterIPK6IntRefEE {}
    forward_declare::unsafe_define!(
        forward_declare::symbol!("std :: __wrap_iter < const struct IntRef *>"),
        crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIPK6IntRefEE
    );

    impl Default for __CcTemplateInstNSt3__u11__wrap_iterIPK6IntRefEE {
        #[inline(always)]
        fn default() -> Self {
            let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
            unsafe {
                crate::detail::__rust_thunk__169210b5__ZNSt3__u11__wrap_iterIPK6IntRefEC1Ev(
                    &raw mut tmp as *mut _,
                );
                tmp.assume_init()
            }
        }
    }

    impl<'__this> ::core::ops::Add<isize> for &'__this crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIPK6IntRefEE {
        type Output = crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIPK6IntRefEE;
        #[inline(always)]
        fn add(self, __n: isize) -> Self::Output {
            unsafe {
                let mut __crubit_return = ::core::mem::MaybeUninit::<crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIPK6IntRefEE>::uninit();
                crate::detail::__rust_thunk__feb19302__ZNKSt3__u11__wrap_iterIPK6IntRefEplEl(
                    &raw mut __crubit_return as *mut ::core::ffi::c_void,
                    self,
                    __n,
                );
                __crubit_return.assume_init()
            }
        }
    }

    impl ::core::ops::AddAssign<isize> for __CcTemplateInstNSt3__u11__wrap_iterIPK6IntRefEE {
        #[inline(always)]
        fn add_assign<'__this>(&'__this mut self, __n: isize) {
            unsafe {
                crate::detail::__rust_thunk__db52d2a4__ZNSt3__u11__wrap_iterIPK6IntRefEpLEl(
                    self, __n,
                );
            }
        }
    }

    impl<'__this> ::core::ops::Sub<isize> for &'__this crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIPK6IntRefEE {
        type Output = crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIPK6IntRefEE;
        #[inline(always)]
        fn sub(self, __n: isize) -> Self::Output {
            unsafe {
                let mut __crubit_return = ::core::mem::MaybeUninit::<crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIPK6IntRefEE>::uninit();
                crate::detail::__rust_thunk__f47f58b6__ZNKSt3__u11__wrap_iterIPK6IntRefEmiEl(
                    &raw mut __crubit_return as *mut ::core::ffi::c_void,
                    self,
                    __n,
                );
                __crubit_return.assume_init()
            }
        }
    }

    impl ::core::ops::SubAssign<isize> for __CcTemplateInstNSt3__u11__wrap_iterIPK6IntRefEE {
        #[inline(always)]
        fn sub_assign<'__this>(&'__this mut self, __n: isize) {
            unsafe {
                crate::detail::__rust_thunk__c8353da9__ZNSt3__u11__wrap_iterIPK6IntRefEmIEl(
                    self, __n,
                );
            }
        }
    }

    #[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)]
    #[cfi_encoding = "__CcTemplateInstNSt3__u11__wrap_iterIPKN4absl4SpanIKiEEEE"]
    #[repr(C, align(8))]
    #[cfg_attr(
        not(doc),
        doc = "CRUBIT_ANNOTATE: cpp_type=std :: __wrap_iter < const class absl :: Span < const int > *>"
    )]
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
    pub struct __CcTemplateInstNSt3__u11__wrap_iterIPKN4absl4SpanIKiEEEE {
        __non_field_data: [::core::mem::MaybeUninit<u8>; 0],
        /// Reason for representing this field as a blob of bytes:
        /// Types of non-public C++ fields can be elided away
        pub(crate) __i_: [::core::mem::MaybeUninit<u8>; 8],
    }
    /// Cannot infer `Send` because:
    /// * field `__i_` is represented as opaque bytes
    impl !Send for __CcTemplateInstNSt3__u11__wrap_iterIPKN4absl4SpanIKiEEEE {}
    /// Cannot infer `Sync` because:
    /// * field `__i_` is represented as opaque bytes
    impl !Sync for __CcTemplateInstNSt3__u11__wrap_iterIPKN4absl4SpanIKiEEEE {}
    forward_declare::unsafe_define!(forward_declare::symbol!("std :: __wrap_iter < const class absl :: Span < const int > *>"),crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIPKN4absl4SpanIKiEEEE);

    impl Default for __CcTemplateInstNSt3__u11__wrap_iterIPKN4absl4SpanIKiEEEE {
        #[inline(always)]
        fn default() -> Self {
            let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
            unsafe {
                crate::detail::__rust_thunk__169210b5__ZNSt3__u11__wrap_iterIPKN4absl4SpanIKiEEEC1Ev(&raw mut tmp as*mut _);
                tmp.assume_init()
            }
        }
    }

    impl<'__this> ::core::ops::Add<isize> for &'__this crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIPKN4absl4SpanIKiEEEE {
        type Output = crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIPKN4absl4SpanIKiEEEE;
        #[inline(always)]
        fn add(self, __n: isize) -> Self::Output {
            unsafe {
                let mut __crubit_return = ::core::mem::MaybeUninit::<crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIPKN4absl4SpanIKiEEEE>::uninit();
                crate::detail::__rust_thunk__feb19302__ZNKSt3__u11__wrap_iterIPKN4absl4SpanIKiEEEplEl(
                    &raw mut __crubit_return as *mut ::core::ffi::c_void,
                    self,
                    __n,
                );
                __crubit_return.assume_init()
            }
        }
    }

    impl ::core::ops::AddAssign<isize> for __CcTemplateInstNSt3__u11__wrap_iterIPKN4absl4SpanIKiEEEE {
        #[inline(always)]
        fn add_assign<'__this>(&'__this mut self, __n: isize) {
            unsafe {
                crate::detail::__rust_thunk__db52d2a4__ZNSt3__u11__wrap_iterIPKN4absl4SpanIKiEEEpLEl(self,__n);
            }
        }
    }

    impl<'__this> ::core::ops::Sub<isize> for &'__this crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIPKN4absl4SpanIKiEEEE {
        type Output = crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIPKN4absl4SpanIKiEEEE;
        #[inline(always)]
        fn sub(self, __n: isize) -> Self::Output {
            unsafe {
                let mut __crubit_return = ::core::mem::MaybeUninit::<crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIPKN4absl4SpanIKiEEEE>::uninit();
                crate::detail::__rust_thunk__f47f58b6__ZNKSt3__u11__wrap_iterIPKN4absl4SpanIKiEEEmiEl(
                    &raw mut __crubit_return as *mut ::core::ffi::c_void,
                    self,
                    __n,
                );
                __crubit_return.assume_init()
            }
        }
    }

    impl ::core::ops::SubAssign<isize> for __CcTemplateInstNSt3__u11__wrap_iterIPKN4absl4SpanIKiEEEE {
        #[inline(always)]
        fn sub_assign<'__this>(&'__this mut self, __n: isize) {
            unsafe {
                crate::detail::__rust_thunk__c8353da9__ZNSt3__u11__wrap_iterIPKN4absl4SpanIKiEEEmIEl(self,__n);
            }
        }
    }

    #[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)]
    #[cfi_encoding = "__CcTemplateInstNSt3__u11__wrap_iterIPN4absl4SpanIKiEEEE"]
    #[repr(C, align(8))]
    #[cfg_attr(
        not(doc),
        doc = "CRUBIT_ANNOTATE: cpp_type=std :: __wrap_iter < class absl :: Span < const int > *>"
    )]
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
    pub struct __CcTemplateInstNSt3__u11__wrap_iterIPN4absl4SpanIKiEEEE {
        __non_field_data: [::core::mem::MaybeUninit<u8>; 0],
        /// Reason for representing this field as a blob of bytes:
        /// Types of non-public C++ fields can be elided away
        pub(crate) __i_: [::core::mem::MaybeUninit<u8>; 8],
    }
    /// Cannot infer `Send` because:
    /// * field `__i_` is represented as opaque bytes
    impl !Send for __CcTemplateInstNSt3__u11__wrap_iterIPN4absl4SpanIKiEEEE {}
    /// Cannot infer `Sync` because:
    /// * field `__i_` is represented as opaque bytes
    impl !Sync for __CcTemplateInstNSt3__u11__wrap_iterIPN4absl4SpanIKiEEEE {}
    forward_declare::unsafe_define!(
        forward_declare::symbol!("std :: __wrap_iter < class absl :: Span < const int > *>"),
        crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIPN4absl4SpanIKiEEEE
    );

    impl Default for __CcTemplateInstNSt3__u11__wrap_iterIPN4absl4SpanIKiEEEE {
        #[inline(always)]
        fn default() -> Self {
            let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
            unsafe {
                crate::detail::__rust_thunk__169210b5__ZNSt3__u11__wrap_iterIPN4absl4SpanIKiEEEC1Ev(
                    &raw mut tmp as *mut _,
                );
                tmp.assume_init()
            }
        }
    }

    impl<'__this> ::core::ops::Add<isize> for &'__this crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIPN4absl4SpanIKiEEEE {
        type Output = crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIPN4absl4SpanIKiEEEE;
        #[inline(always)]
        fn add(self, __n: isize) -> Self::Output {
            unsafe {
                let mut __crubit_return = ::core::mem::MaybeUninit::<crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIPN4absl4SpanIKiEEEE>::uninit();
                crate::detail::__rust_thunk__feb19302__ZNKSt3__u11__wrap_iterIPN4absl4SpanIKiEEEplEl(
                    &raw mut __crubit_return as *mut ::core::ffi::c_void,
                    self,
                    __n,
                );
                __crubit_return.assume_init()
            }
        }
    }

    impl ::core::ops::AddAssign<isize> for __CcTemplateInstNSt3__u11__wrap_iterIPN4absl4SpanIKiEEEE {
        #[inline(always)]
        fn add_assign<'__this>(&'__this mut self, __n: isize) {
            unsafe {
                crate::detail::__rust_thunk__db52d2a4__ZNSt3__u11__wrap_iterIPN4absl4SpanIKiEEEpLEl(
                    self, __n,
                );
            }
        }
    }

    impl<'__this> ::core::ops::Sub<isize> for &'__this crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIPN4absl4SpanIKiEEEE {
        type Output = crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIPN4absl4SpanIKiEEEE;
        #[inline(always)]
        fn sub(self, __n: isize) -> Self::Output {
            unsafe {
                let mut __crubit_return = ::core::mem::MaybeUninit::<crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIPN4absl4SpanIKiEEEE>::uninit();
                crate::detail::__rust_thunk__f47f58b6__ZNKSt3__u11__wrap_iterIPN4absl4SpanIKiEEEmiEl(
                    &raw mut __crubit_return as *mut ::core::ffi::c_void,
                    self,
                    __n,
                );
                __crubit_return.assume_init()
            }
        }
    }

    impl ::core::ops::SubAssign<isize> for __CcTemplateInstNSt3__u11__wrap_iterIPN4absl4SpanIKiEEEE {
        #[inline(always)]
        fn sub_assign<'__this>(&'__this mut self, __n: isize) {
            unsafe {
                crate::detail::__rust_thunk__c8353da9__ZNSt3__u11__wrap_iterIPN4absl4SpanIKiEEEmIEl(
                    self, __n,
                );
            }
        }
    }
}
mod detail {
    #[allow(unused_imports)]
    use super::*;
    unsafe extern "C" {
        pub(crate) unsafe fn __rust_thunk___ZN6IntRefC1Ev(__this: *mut ::core::ffi::c_void);
        #[link_name = "_Z18GetExternSpanFrontv"]
        pub(crate) unsafe fn __rust_thunk___Z18GetExternSpanFrontv() -> ::ffi_11::c_int;
        pub(crate) unsafe fn __rust_thunk__aff38f45__ZNSt16initializer_listI6IntRefEC1Ev(
            __this: *mut ::core::ffi::c_void,
        );
        pub(crate) unsafe fn __rust_thunk__672657b4__ZNKSt16initializer_listI6IntRefE4dataEv<
            '__this,
        >(
            __this: &'__this crate::zz_template_instantiations::__CcTemplateInstSt16initializer_listI6IntRefE,
        ) -> *const crate::IntRef<'static>;
        pub(crate) unsafe fn __rust_thunk__570e9137__ZNKSt16initializer_listI6IntRefE4sizeEv<
            '__this,
        >(
            __this: &'__this crate::zz_template_instantiations::__CcTemplateInstSt16initializer_listI6IntRefE,
        ) -> usize;
        pub(crate) unsafe fn __rust_thunk__dc370ba8__ZNKSt16initializer_listI6IntRefE5emptyEv<
            '__this,
        >(
            __this: &'__this crate::zz_template_instantiations::__CcTemplateInstSt16initializer_listI6IntRefE,
        ) -> bool;
        pub(crate) unsafe fn __rust_thunk__b816fe76__ZNKSt16initializer_listI6IntRefE5beginEv<
            '__this,
        >(
            __this: &'__this crate::zz_template_instantiations::__CcTemplateInstSt16initializer_listI6IntRefE,
        ) -> *const crate::IntRef<'static>;
        pub(crate) unsafe fn __rust_thunk__73d4e7ea__ZNKSt16initializer_listI6IntRefE3endEv<
            '__this,
        >(
            __this: &'__this crate::zz_template_instantiations::__CcTemplateInstSt16initializer_listI6IntRefE,
        ) -> *const crate::IntRef<'static>;
        pub(crate) unsafe fn __rust_thunk__aff38f45__ZNSt16initializer_listIN4absl4SpanIKiEEEC1Ev(
            __this: *mut ::core::ffi::c_void,
        );
        pub(crate) unsafe fn __rust_thunk__672657b4__ZNKSt16initializer_listIN4absl4SpanIKiEEE4dataEv<
            '__this,
        >(
            __this: &'__this crate::zz_template_instantiations::__CcTemplateInstSt16initializer_listIN4absl4SpanIKiEEE,
        ) -> *const ::_y__y_third_party_y_absl_y_types_x_span::absl::RawSpan<::ffi_11::c_int>;
        pub(crate) unsafe fn __rust_thunk__570e9137__ZNKSt16initializer_listIN4absl4SpanIKiEEE4sizeEv<
            '__this,
        >(
            __this: &'__this crate::zz_template_instantiations::__CcTemplateInstSt16initializer_listIN4absl4SpanIKiEEE,
        ) -> usize;
        pub(crate) unsafe fn __rust_thunk__dc370ba8__ZNKSt16initializer_listIN4absl4SpanIKiEEE5emptyEv<
            '__this,
        >(
            __this: &'__this crate::zz_template_instantiations::__CcTemplateInstSt16initializer_listIN4absl4SpanIKiEEE,
        ) -> bool;
        pub(crate) unsafe fn __rust_thunk__b816fe76__ZNKSt16initializer_listIN4absl4SpanIKiEEE5beginEv<
            '__this,
        >(
            __this: &'__this crate::zz_template_instantiations::__CcTemplateInstSt16initializer_listIN4absl4SpanIKiEEE,
        ) -> *const ::_y__y_third_party_y_absl_y_types_x_span::absl::RawSpan<::ffi_11::c_int>;
        pub(crate) unsafe fn __rust_thunk__73d4e7ea__ZNKSt16initializer_listIN4absl4SpanIKiEEE3endEv<
            '__this,
        >(
            __this: &'__this crate::zz_template_instantiations::__CcTemplateInstSt16initializer_listIN4absl4SpanIKiEEE,
        ) -> *const ::_y__y_third_party_y_absl_y_types_x_span::absl::RawSpan<::ffi_11::c_int>;
        pub(crate) unsafe fn __rust_thunk__5ecfaf3d__ZNSt3__u16reverse_iteratorINS_11__wrap_iterIP6IntRefEEEC1Ev(
            __this: *mut ::core::ffi::c_void,
        );
        pub(crate) unsafe fn __rust_thunk__41521ab8__ZNSt3__u16reverse_iteratorINS_11__wrap_iterIP6IntRefEEEC1ES4_(
            __this: *mut ::core::ffi::c_void,
            __x: *mut crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIP6IntRefEE,
        );
        pub(crate) unsafe fn __rust_thunk__b71242d9__ZNKSt3__u16reverse_iteratorINS_11__wrap_iterIP6IntRefEEE4baseEv<
            '__this,
        >(
            __return: *mut ::core::ffi::c_void,
            __this: &'__this crate::zz_template_instantiations::__CcTemplateInstNSt3__u16reverse_iteratorINS_11__wrap_iterIP6IntRefEEEE,
        );
        pub(crate) unsafe fn __rust_thunk__5ecfaf3d__ZNSt3__u16reverse_iteratorINS_11__wrap_iterIPK6IntRefEEEC1Ev(
            __this: *mut ::core::ffi::c_void,
        );
        pub(crate) unsafe fn __rust_thunk__41521ab8__ZNSt3__u16reverse_iteratorINS_11__wrap_iterIPK6IntRefEEEC1ES5_(
            __this: *mut ::core::ffi::c_void,
            __x: *mut crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIPK6IntRefEE,
        );
        pub(crate) unsafe fn __rust_thunk__b71242d9__ZNKSt3__u16reverse_iteratorINS_11__wrap_iterIPK6IntRefEEE4baseEv<
            '__this,
        >(
            __return: *mut ::core::ffi::c_void,
            __this: &'__this crate::zz_template_instantiations::__CcTemplateInstNSt3__u16reverse_iteratorINS_11__wrap_iterIPK6IntRefEEEE,
        );
        pub(crate) unsafe fn __rust_thunk__5ecfaf3d__ZNSt3__u16reverse_iteratorINS_11__wrap_iterIPKN4absl4SpanIKiEEEEEC1Ev(
            __this: *mut ::core::ffi::c_void,
        );
        pub(crate) unsafe fn __rust_thunk__41521ab8__ZNSt3__u16reverse_iteratorINS_11__wrap_iterIPKN4absl4SpanIKiEEEEEC1ES8_(
            __this: *mut ::core::ffi::c_void,
            __x: *mut crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIPKN4absl4SpanIKiEEEE,
        );
        pub(crate) unsafe fn __rust_thunk__b71242d9__ZNKSt3__u16reverse_iteratorINS_11__wrap_iterIPKN4absl4SpanIKiEEEEE4baseEv<
            '__this,
        >(
            __return: *mut ::core::ffi::c_void,
            __this: &'__this crate::zz_template_instantiations::__CcTemplateInstNSt3__u16reverse_iteratorINS_11__wrap_iterIPKN4absl4SpanIKiEEEEEE,
        );
        pub(crate) unsafe fn __rust_thunk__5ecfaf3d__ZNSt3__u16reverse_iteratorINS_11__wrap_iterIPN4absl4SpanIKiEEEEEC1Ev(
            __this: *mut ::core::ffi::c_void,
        );
        pub(crate) unsafe fn __rust_thunk__41521ab8__ZNSt3__u16reverse_iteratorINS_11__wrap_iterIPN4absl4SpanIKiEEEEEC1ES7_(
            __this: *mut ::core::ffi::c_void,
            __x: *mut crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIPN4absl4SpanIKiEEEE,
        );
        pub(crate) unsafe fn __rust_thunk__b71242d9__ZNKSt3__u16reverse_iteratorINS_11__wrap_iterIPN4absl4SpanIKiEEEEE4baseEv<
            '__this,
        >(
            __return: *mut ::core::ffi::c_void,
            __this: &'__this crate::zz_template_instantiations::__CcTemplateInstNSt3__u16reverse_iteratorINS_11__wrap_iterIPN4absl4SpanIKiEEEEEE,
        );
        pub(crate) unsafe fn __rust_thunk__5ecfaf3d__ZNSt3__u16reverse_iteratorIPKcEC1Ev(
            __this: *mut ::core::ffi::c_void,
        );
        pub(crate) unsafe fn __rust_thunk__41521ab8__ZNSt3__u16reverse_iteratorIPKcEC1ES2_(
            __this: *mut ::core::ffi::c_void,
            __x: *const ::ffi_11::c_char,
        );
        pub(crate) unsafe fn __rust_thunk__b71242d9__ZNKSt3__u16reverse_iteratorIPKcE4baseEv<
            '__this,
        >(
            __this: &'__this crate::zz_template_instantiations::__CcTemplateInstNSt3__u16reverse_iteratorIPKcEE,
        ) -> *const ::ffi_11::c_char;
        pub(crate) unsafe fn __rust_thunk__5ecfaf3d__ZNSt3__u16reverse_iteratorIPKwEC1Ev(
            __this: *mut ::core::ffi::c_void,
        );
        pub(crate) unsafe fn __rust_thunk__1bab353b__ZNSt3__u9allocatorI6IntRefEC1Ev(
            __this: *mut ::core::ffi::c_void,
        );
        pub(crate) unsafe fn __rust_thunk__7558e3ce__ZNSt3__u9allocatorI6IntRefE8allocateEm<
            '__this,
        >(
            __this: &'__this mut crate::zz_template_instantiations::__CcTemplateInstNSt3__u9allocatorI6IntRefEE,
            __n: usize,
        ) -> *mut crate::IntRef<'static>;
        pub(crate) unsafe fn __rust_thunk__1bab353b__ZNSt3__u9allocatorIN4absl4SpanIKiEEEC1Ev(
            __this: *mut ::core::ffi::c_void,
        );
        pub(crate) unsafe fn __rust_thunk__7558e3ce__ZNSt3__u9allocatorIN4absl4SpanIKiEEE8allocateEm<
            '__this,
        >(
            __this: &'__this mut crate::zz_template_instantiations::__CcTemplateInstNSt3__u9allocatorIN4absl4SpanIKiEEEE,
            __n: usize,
        ) -> *mut ::_y__y_third_party_y_absl_y_types_x_span::absl::RawSpan<::ffi_11::c_int>;
        pub(crate) unsafe fn __rust_thunk__169210b5__ZNSt3__u11__wrap_iterIP6IntRefEC1Ev(
            __this: *mut ::core::ffi::c_void,
        );
        pub(crate) unsafe fn __rust_thunk__feb19302__ZNKSt3__u11__wrap_iterIP6IntRefEplEl<'__this>(
            __return: *mut ::core::ffi::c_void,
            __this: &'__this crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIP6IntRefEE,
            __n: isize,
        );
        pub(crate)unsafe fn __rust_thunk__db52d2a4__ZNSt3__u11__wrap_iterIP6IntRefEpLEl<'__this>(__this: &'__this mut crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIP6IntRefEE,__n: isize)->&'__this mut crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIP6IntRefEE;
        pub(crate) unsafe fn __rust_thunk__f47f58b6__ZNKSt3__u11__wrap_iterIP6IntRefEmiEl<'__this>(
            __return: *mut ::core::ffi::c_void,
            __this: &'__this crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIP6IntRefEE,
            __n: isize,
        );
        pub(crate)unsafe fn __rust_thunk__c8353da9__ZNSt3__u11__wrap_iterIP6IntRefEmIEl<'__this>(__this: &'__this mut crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIP6IntRefEE,__n: isize)->&'__this mut crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIP6IntRefEE;
        pub(crate) unsafe fn __rust_thunk__169210b5__ZNSt3__u11__wrap_iterIPK6IntRefEC1Ev(
            __this: *mut ::core::ffi::c_void,
        );
        pub(crate) unsafe fn __rust_thunk__feb19302__ZNKSt3__u11__wrap_iterIPK6IntRefEplEl<
            '__this,
        >(
            __return: *mut ::core::ffi::c_void,
            __this: &'__this crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIPK6IntRefEE,
            __n: isize,
        );
        pub(crate)unsafe fn __rust_thunk__db52d2a4__ZNSt3__u11__wrap_iterIPK6IntRefEpLEl<'__this>(__this: &'__this mut crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIPK6IntRefEE,__n: isize)->&'__this mut crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIPK6IntRefEE;
        pub(crate) unsafe fn __rust_thunk__f47f58b6__ZNKSt3__u11__wrap_iterIPK6IntRefEmiEl<
            '__this,
        >(
            __return: *mut ::core::ffi::c_void,
            __this: &'__this crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIPK6IntRefEE,
            __n: isize,
        );
        pub(crate)unsafe fn __rust_thunk__c8353da9__ZNSt3__u11__wrap_iterIPK6IntRefEmIEl<'__this>(__this: &'__this mut crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIPK6IntRefEE,__n: isize)->&'__this mut crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIPK6IntRefEE;
        pub(crate) unsafe fn __rust_thunk__169210b5__ZNSt3__u11__wrap_iterIPKN4absl4SpanIKiEEEC1Ev(
            __this: *mut ::core::ffi::c_void,
        );
        pub(crate) unsafe fn __rust_thunk__feb19302__ZNKSt3__u11__wrap_iterIPKN4absl4SpanIKiEEEplEl<
            '__this,
        >(
            __return: *mut ::core::ffi::c_void,
            __this: &'__this crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIPKN4absl4SpanIKiEEEE,
            __n: isize,
        );
        pub(crate)unsafe fn __rust_thunk__db52d2a4__ZNSt3__u11__wrap_iterIPKN4absl4SpanIKiEEEpLEl<'__this>(__this: &'__this mut crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIPKN4absl4SpanIKiEEEE,__n: isize)->&'__this mut crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIPKN4absl4SpanIKiEEEE;
        pub(crate) unsafe fn __rust_thunk__f47f58b6__ZNKSt3__u11__wrap_iterIPKN4absl4SpanIKiEEEmiEl<
            '__this,
        >(
            __return: *mut ::core::ffi::c_void,
            __this: &'__this crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIPKN4absl4SpanIKiEEEE,
            __n: isize,
        );
        pub(crate)unsafe fn __rust_thunk__c8353da9__ZNSt3__u11__wrap_iterIPKN4absl4SpanIKiEEEmIEl<'__this>(__this: &'__this mut crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIPKN4absl4SpanIKiEEEE,__n: isize)->&'__this mut crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIPKN4absl4SpanIKiEEEE;
        pub(crate) unsafe fn __rust_thunk__169210b5__ZNSt3__u11__wrap_iterIPN4absl4SpanIKiEEEC1Ev(
            __this: *mut ::core::ffi::c_void,
        );
        pub(crate) unsafe fn __rust_thunk__feb19302__ZNKSt3__u11__wrap_iterIPN4absl4SpanIKiEEEplEl<
            '__this,
        >(
            __return: *mut ::core::ffi::c_void,
            __this: &'__this crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIPN4absl4SpanIKiEEEE,
            __n: isize,
        );
        pub(crate)unsafe fn __rust_thunk__db52d2a4__ZNSt3__u11__wrap_iterIPN4absl4SpanIKiEEEpLEl<'__this>(__this: &'__this mut crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIPN4absl4SpanIKiEEEE,__n: isize)->&'__this mut crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIPN4absl4SpanIKiEEEE;
        pub(crate) unsafe fn __rust_thunk__f47f58b6__ZNKSt3__u11__wrap_iterIPN4absl4SpanIKiEEEmiEl<
            '__this,
        >(
            __return: *mut ::core::ffi::c_void,
            __this: &'__this crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIPN4absl4SpanIKiEEEE,
            __n: isize,
        );
        pub(crate)unsafe fn __rust_thunk__c8353da9__ZNSt3__u11__wrap_iterIPN4absl4SpanIKiEEEmIEl<'__this>(__this: &'__this mut crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIPN4absl4SpanIKiEEEE,__n: isize)->&'__this mut crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIPN4absl4SpanIKiEEEE;
    }
}

const _: () = {
    assert!(::core::mem::size_of::<crate::IntRef>() == 8);
    assert!(::core::mem::align_of::<crate::IntRef>() == 8);
    static_assertions::assert_impl_all!(crate::IntRef<'static>: Copy,Clone);
    static_assertions::assert_not_impl_any!(crate::IntRef<'static>: Drop);
    assert!(::core::mem::offset_of!(crate::IntRef, p) == 0);
    assert!(::core::mem::size_of::<::crubit_support::Unsafe<&'static u8>>() == 8);
    assert!(::core::mem::align_of::<::crubit_support::Unsafe<&'static u8>>() == 8);
    assert!(
        ::core::mem::size_of::<
            crate::zz_template_instantiations::__CcTemplateInstSt16initializer_listI6IntRefE,
        >() == 16
    );
    assert!(
        ::core::mem::align_of::<
            crate::zz_template_instantiations::__CcTemplateInstSt16initializer_listI6IntRefE,
        >() == 8
    );
    static_assertions::assert_impl_all!(crate::zz_template_instantiations::__CcTemplateInstSt16initializer_listI6IntRefE: Copy,Clone);
    static_assertions::assert_not_impl_any!(crate::zz_template_instantiations::__CcTemplateInstSt16initializer_listI6IntRefE: Drop);
    assert!(
        ::core::mem::offset_of!(
            crate::zz_template_instantiations::__CcTemplateInstSt16initializer_listI6IntRefE,
            __begin_
        ) == 0
    );
    assert!(
        ::core::mem::offset_of!(
            crate::zz_template_instantiations::__CcTemplateInstSt16initializer_listI6IntRefE,
            __size_
        ) == 8
    );
    assert!(::core::mem::size_of::<crate::zz_template_instantiations::__CcTemplateInstSt16initializer_listIN4absl4SpanIKiEEE>()==16);
    assert!(::core::mem::align_of::<crate::zz_template_instantiations::__CcTemplateInstSt16initializer_listIN4absl4SpanIKiEEE>()==8);
    static_assertions::assert_impl_all!(crate::zz_template_instantiations::__CcTemplateInstSt16initializer_listIN4absl4SpanIKiEEE: Copy,Clone);
    static_assertions::assert_not_impl_any!(crate::zz_template_instantiations::__CcTemplateInstSt16initializer_listIN4absl4SpanIKiEEE: Drop);
    assert!(::core::mem::offset_of!(crate::zz_template_instantiations::__CcTemplateInstSt16initializer_listIN4absl4SpanIKiEEE,__begin_)==0);
    assert!(::core::mem::offset_of!(crate::zz_template_instantiations::__CcTemplateInstSt16initializer_listIN4absl4SpanIKiEEE,__size_)==8);
    assert!(::core::mem::size_of::<crate::zz_template_instantiations::__CcTemplateInstNSt3__u16reverse_iteratorINS_11__wrap_iterIP6IntRefEEEE>()==8);
    assert!(::core::mem::align_of::<crate::zz_template_instantiations::__CcTemplateInstNSt3__u16reverse_iteratorINS_11__wrap_iterIP6IntRefEEEE>()==8);
    static_assertions::assert_impl_all!(crate::zz_template_instantiations::__CcTemplateInstNSt3__u16reverse_iteratorINS_11__wrap_iterIP6IntRefEEEE: Copy,Clone);
    static_assertions::assert_not_impl_any!(crate::zz_template_instantiations::__CcTemplateInstNSt3__u16reverse_iteratorINS_11__wrap_iterIP6IntRefEEEE: Drop);
    assert!(::core::mem::offset_of!(crate::zz_template_instantiations::__CcTemplateInstNSt3__u16reverse_iteratorINS_11__wrap_iterIP6IntRefEEEE,current)==0);
    assert!(::core::mem::size_of::<crate::zz_template_instantiations::__CcTemplateInstNSt3__u16reverse_iteratorINS_11__wrap_iterIPK6IntRefEEEE>()==8);
    assert!(::core::mem::align_of::<crate::zz_template_instantiations::__CcTemplateInstNSt3__u16reverse_iteratorINS_11__wrap_iterIPK6IntRefEEEE>()==8);
    static_assertions::assert_impl_all!(crate::zz_template_instantiations::__CcTemplateInstNSt3__u16reverse_iteratorINS_11__wrap_iterIPK6IntRefEEEE: Copy,Clone);
    static_assertions::assert_not_impl_any!(crate::zz_template_instantiations::__CcTemplateInstNSt3__u16reverse_iteratorINS_11__wrap_iterIPK6IntRefEEEE: Drop);
    assert!(::core::mem::offset_of!(crate::zz_template_instantiations::__CcTemplateInstNSt3__u16reverse_iteratorINS_11__wrap_iterIPK6IntRefEEEE,current)==0);
    assert!(::core::mem::size_of::<crate::zz_template_instantiations::__CcTemplateInstNSt3__u16reverse_iteratorINS_11__wrap_iterIPKN4absl4SpanIKiEEEEEE>()==8);
    assert!(::core::mem::align_of::<crate::zz_template_instantiations::__CcTemplateInstNSt3__u16reverse_iteratorINS_11__wrap_iterIPKN4absl4SpanIKiEEEEEE>()==8);
    static_assertions::assert_impl_all!(crate::zz_template_instantiations::__CcTemplateInstNSt3__u16reverse_iteratorINS_11__wrap_iterIPKN4absl4SpanIKiEEEEEE: Copy,Clone);
    static_assertions::assert_not_impl_any!(crate::zz_template_instantiations::__CcTemplateInstNSt3__u16reverse_iteratorINS_11__wrap_iterIPKN4absl4SpanIKiEEEEEE: Drop);
    assert!(::core::mem::offset_of!(crate::zz_template_instantiations::__CcTemplateInstNSt3__u16reverse_iteratorINS_11__wrap_iterIPKN4absl4SpanIKiEEEEEE,current)==0);
    assert!(::core::mem::size_of::<crate::zz_template_instantiations::__CcTemplateInstNSt3__u16reverse_iteratorINS_11__wrap_iterIPN4absl4SpanIKiEEEEEE>()==8);
    assert!(::core::mem::align_of::<crate::zz_template_instantiations::__CcTemplateInstNSt3__u16reverse_iteratorINS_11__wrap_iterIPN4absl4SpanIKiEEEEEE>()==8);
    static_assertions::assert_impl_all!(crate::zz_template_instantiations::__CcTemplateInstNSt3__u16reverse_iteratorINS_11__wrap_iterIPN4absl4SpanIKiEEEEEE: Copy,Clone);
    static_assertions::assert_not_impl_any!(crate::zz_template_instantiations::__CcTemplateInstNSt3__u16reverse_iteratorINS_11__wrap_iterIPN4absl4SpanIKiEEEEEE: Drop);
    assert!(::core::mem::offset_of!(crate::zz_template_instantiations::__CcTemplateInstNSt3__u16reverse_iteratorINS_11__wrap_iterIPN4absl4SpanIKiEEEEEE,current)==0);
    assert!(
        ::core::mem::size_of::<
            crate::zz_template_instantiations::__CcTemplateInstNSt3__u16reverse_iteratorIPKcEE,
        >() == 8
    );
    assert!(
        ::core::mem::align_of::<
            crate::zz_template_instantiations::__CcTemplateInstNSt3__u16reverse_iteratorIPKcEE,
        >() == 8
    );
    static_assertions::assert_impl_all!(crate::zz_template_instantiations::__CcTemplateInstNSt3__u16reverse_iteratorIPKcEE: Copy,Clone);
    static_assertions::assert_not_impl_any!(crate::zz_template_instantiations::__CcTemplateInstNSt3__u16reverse_iteratorIPKcEE: Drop);
    assert!(
        ::core::mem::offset_of!(
            crate::zz_template_instantiations::__CcTemplateInstNSt3__u16reverse_iteratorIPKcEE,
            current
        ) == 0
    );
    assert!(
        ::core::mem::size_of::<
            crate::zz_template_instantiations::__CcTemplateInstNSt3__u16reverse_iteratorIPKwEE,
        >() == 8
    );
    assert!(
        ::core::mem::align_of::<
            crate::zz_template_instantiations::__CcTemplateInstNSt3__u16reverse_iteratorIPKwEE,
        >() == 8
    );
    static_assertions::assert_impl_all!(crate::zz_template_instantiations::__CcTemplateInstNSt3__u16reverse_iteratorIPKwEE: Copy,Clone);
    static_assertions::assert_not_impl_any!(crate::zz_template_instantiations::__CcTemplateInstNSt3__u16reverse_iteratorIPKwEE: Drop);
    assert!(
        ::core::mem::offset_of!(
            crate::zz_template_instantiations::__CcTemplateInstNSt3__u16reverse_iteratorIPKwEE,
            current
        ) == 0
    );
    assert!(
        ::core::mem::size_of::<
            crate::zz_template_instantiations::__CcTemplateInstNSt3__u9allocatorI6IntRefEE,
        >() == 1
    );
    assert!(
        ::core::mem::align_of::<
            crate::zz_template_instantiations::__CcTemplateInstNSt3__u9allocatorI6IntRefEE,
        >() == 1
    );
    static_assertions::assert_impl_all!(crate::zz_template_instantiations::__CcTemplateInstNSt3__u9allocatorI6IntRefEE: Copy,Clone);
    static_assertions::assert_not_impl_any!(crate::zz_template_instantiations::__CcTemplateInstNSt3__u9allocatorI6IntRefEE: Drop);

    assert!(
        ::core::mem::size_of::<
            crate::zz_template_instantiations::__CcTemplateInstNSt3__u9allocatorIN4absl4SpanIKiEEEE,
        >() == 1
    );
    assert!(
        ::core::mem::align_of::<
            crate::zz_template_instantiations::__CcTemplateInstNSt3__u9allocatorIN4absl4SpanIKiEEEE,
        >() == 1
    );
    static_assertions::assert_impl_all!(crate::zz_template_instantiations::__CcTemplateInstNSt3__u9allocatorIN4absl4SpanIKiEEEE: Copy,Clone);
    static_assertions::assert_not_impl_any!(crate::zz_template_instantiations::__CcTemplateInstNSt3__u9allocatorIN4absl4SpanIKiEEEE: Drop);

    assert!(
        ::core::mem::size_of::<
            crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIP6IntRefEE,
        >() == 8
    );
    assert!(
        ::core::mem::align_of::<
            crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIP6IntRefEE,
        >() == 8
    );
    static_assertions::assert_impl_all!(crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIP6IntRefEE: Copy,Clone);
    static_assertions::assert_not_impl_any!(crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIP6IntRefEE: Drop);
    assert!(
        ::core::mem::offset_of!(
            crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIP6IntRefEE,
            __i_
        ) == 0
    );
    assert!(
        ::core::mem::size_of::<
            crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIPK6IntRefEE,
        >() == 8
    );
    assert!(
        ::core::mem::align_of::<
            crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIPK6IntRefEE,
        >() == 8
    );
    static_assertions::assert_impl_all!(crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIPK6IntRefEE: Copy,Clone);
    static_assertions::assert_not_impl_any!(crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIPK6IntRefEE: Drop);
    assert!(
        ::core::mem::offset_of!(
            crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIPK6IntRefEE,
            __i_
        ) == 0
    );
    assert!(::core::mem::size_of::<crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIPKN4absl4SpanIKiEEEE>()==8);
    assert!(::core::mem::align_of::<crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIPKN4absl4SpanIKiEEEE>()==8);
    static_assertions::assert_impl_all!(crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIPKN4absl4SpanIKiEEEE: Copy,Clone);
    static_assertions::assert_not_impl_any!(crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIPKN4absl4SpanIKiEEEE: Drop);
    assert!(::core::mem::offset_of!(crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIPKN4absl4SpanIKiEEEE,__i_)==0);
    assert!(::core::mem::size_of::<crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIPN4absl4SpanIKiEEEE>()==8);
    assert!(::core::mem::align_of::<crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIPN4absl4SpanIKiEEEE>()==8);
    static_assertions::assert_impl_all!(crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIPN4absl4SpanIKiEEEE: Copy,Clone);
    static_assertions::assert_not_impl_any!(crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIPN4absl4SpanIKiEEEE: Drop);
    assert!(::core::mem::offset_of!(crate::zz_template_instantiations::__CcTemplateInstNSt3__u11__wrap_iterIPN4absl4SpanIKiEEEE,__i_)==0);
};
