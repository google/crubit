// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

// Automatically @generated Rust bindings for the following C++ target:
// //rs_bindings_from_cc/test/golden:boxes_cc

#![rustfmt::skip]
#![feature(cfi_encoding, custom_inner_attributes, impl_trait_in_assoc_type, negative_impls)]
#![allow(stable_features)]
#![allow(improper_ctypes)]
#![allow(nonstandard_style)]
#![allow(unused)]
#![allow(deprecated)]
#![allow(unknown_lints, suspicious_runtime_symbol_definitions)]
#![deny(warnings)]
extern crate alloc;

pub mod test {
    #[inline(always)]
    pub fn MakeBox(v: ::ffi_11::c_int) -> ::alloc::boxed::Box<::ffi_11::c_int> {
        unsafe {
            let mut __crubit_return =
                ::core::mem::MaybeUninit::<::alloc::boxed::Box<::ffi_11::c_int>>::uninit();
            crate::detail::__rust_thunk___ZN4test7MakeBoxEi(
                &raw mut __crubit_return as *mut ::core::ffi::c_void,
                v,
            );
            __crubit_return.assume_init()
        }
    }

    #[inline(always)]
    pub fn ReadBox<'b>(b: &'b ::alloc::boxed::Box<::ffi_11::c_int>) -> ::ffi_11::c_int {
        unsafe { crate::detail::__rust_thunk___ZN4test7ReadBoxERKN2rs3BoxIiEE(b) }
    }

    #[inline(always)]
    pub fn MutateBox<'b>(b: &'b mut ::alloc::boxed::Box<::ffi_11::c_int>) {
        unsafe { crate::detail::__rust_thunk___ZN4test9MutateBoxERN2rs3BoxIiEE(b) }
    }

    #[inline(always)]
    pub fn ConsumeBox(b: ::alloc::boxed::Box<::ffi_11::c_int>) -> ::ffi_11::c_int {
        let mut b = ::core::mem::MaybeUninit::new(b);
        unsafe { crate::detail::__rust_thunk___ZN4test10ConsumeBoxEN2rs3BoxIiEE(b.as_mut_ptr()) }
    }

    #[inline(always)]
    pub fn RoundtripBox(
        b: ::alloc::boxed::Box<::ffi_11::c_int>,
    ) -> ::alloc::boxed::Box<::ffi_11::c_int> {
        let mut b = ::core::mem::MaybeUninit::new(b);
        unsafe {
            let mut __crubit_return =
                ::core::mem::MaybeUninit::<::alloc::boxed::Box<::ffi_11::c_int>>::uninit();
            crate::detail::__rust_thunk___ZN4test12RoundtripBoxEN2rs3BoxIiEE(
                &raw mut __crubit_return as *mut ::core::ffi::c_void,
                b.as_mut_ptr(),
            );
            __crubit_return.assume_init()
        }
    }

    /// # Safety
    ///
    /// The caller must ensure that the following unsafe arguments are not misused by the function:
    /// * `b`: raw pointer
    #[inline(always)]
    pub unsafe fn ReadBoxPtr(b: *const ::alloc::boxed::Box<::ffi_11::c_int>) -> ::ffi_11::c_int {
        unsafe { crate::detail::__rust_thunk___ZN4test10ReadBoxPtrEPKN2rs3BoxIiEE(b) }
    }

    #[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)]
    #[cfi_encoding = "N4test5PointE"]
    #[repr(C)]
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=test :: Point")]
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
    pub struct Point {
        pub x: ::ffi_11::c_int,
        pub y: ::ffi_11::c_int,
    }
    unsafe impl ::cxx::ExternType for Point {
        type Id = ::cxx::type_id!("test :: Point");
        type Kind = ::cxx::kind::Trivial;
    }
    forward_declare::unsafe_define!(forward_declare::symbol!("test :: Point"), crate::test::Point);

    impl Default for Point {
        #[inline(always)]
        fn default() -> Self {
            let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
            unsafe {
                crate::detail::__rust_thunk___ZN4test5PointC1Ev(&raw mut tmp as *mut _);
                tmp.assume_init()
            }
        }
    }

    #[inline(always)]
    pub fn MakeBoxedPoint() -> ::alloc::boxed::Box<crate::test::Point> {
        unsafe {
            let mut __crubit_return =
                ::core::mem::MaybeUninit::<::alloc::boxed::Box<crate::test::Point>>::uninit();
            crate::detail::__rust_thunk___ZN4test14MakeBoxedPointEv(
                &raw mut __crubit_return as *mut ::core::ffi::c_void,
            );
            __crubit_return.assume_init()
        }
    }

    #[inline(always)]
    pub fn PointX(b: ::alloc::boxed::Box<crate::test::Point>) -> ::ffi_11::c_int {
        let mut b = ::core::mem::MaybeUninit::new(b);
        unsafe {
            crate::detail::__rust_thunk___ZN4test6PointXEN2rs3BoxINS_5PointEEE(b.as_mut_ptr())
        }
    }

    #[cfi_encoding = "N4test6HolderE"]
    #[repr(C, align(8))]
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=test :: Holder")]
    pub struct Holder {
        /// Reason for representing this field as a blob of bytes:
        /// nontrivial fields would be destroyed in the wrong order
        pub(crate) b: [::core::cell::Cell<::core::mem::MaybeUninit<u8>>; 8],
    }
    /// Cannot infer `Send` because:
    /// * field `b` is represented as opaque bytes
    impl !Send for Holder {}
    /// Cannot infer `Sync` because:
    /// * field `b` is represented as opaque bytes
    impl !Sync for Holder {}
    unsafe impl ::cxx::ExternType for Holder {
        type Id = ::cxx::type_id!("test :: Holder");
        type Kind = ::cxx::kind::Trivial;
    }
    forward_declare::unsafe_define!(
        forward_declare::symbol!("test :: Holder"),
        crate::test::Holder
    );

    impl Drop for Holder {
        #[inline(always)]
        fn drop<'__this>(&'__this mut self) {
            unsafe { crate::detail::__rust_thunk___ZN4test6HolderD1Ev(self) }
        }
    }

    #[inline(always)]
    pub fn MakeHolder(v: ::ffi_11::c_int) -> crate::test::Holder {
        unsafe {
            let mut __crubit_return = ::core::mem::MaybeUninit::<crate::test::Holder>::uninit();
            crate::detail::__rust_thunk___ZN4test10MakeHolderEi(
                &raw mut __crubit_return as *mut ::core::ffi::c_void,
                v,
            );
            __crubit_return.assume_init()
        }
    }

    #[inline(always)]
    pub fn HolderValue<'h>(h: &'h crate::test::Holder) -> ::ffi_11::c_int {
        unsafe { crate::detail::__rust_thunk___ZN4test11HolderValueERKNS_6HolderE(h) }
    }

    #[inline(always)]
    pub fn SetHolderValue<'h>(h: &'h mut crate::test::Holder, v: ::ffi_11::c_int) {
        unsafe { crate::detail::__rust_thunk___ZN4test14SetHolderValueERNS_6HolderEi(h, v) }
    }

    #[cfi_encoding = "N4test5OuterE"]
    #[repr(C)]
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=test :: Outer")]
    pub struct Outer {
        pub h: crate::test::Holder,
        pub tag: ::ffi_11::c_int,
    }
    unsafe impl ::cxx::ExternType for Outer {
        type Id = ::cxx::type_id!("test :: Outer");
        type Kind = ::cxx::kind::Trivial;
    }
    forward_declare::unsafe_define!(forward_declare::symbol!("test :: Outer"), crate::test::Outer);

    #[inline(always)]
    pub fn MakeOuter(v: ::ffi_11::c_int) -> crate::test::Outer {
        unsafe {
            let mut __crubit_return = ::core::mem::MaybeUninit::<crate::test::Outer>::uninit();
            crate::detail::__rust_thunk___ZN4test9MakeOuterEi(
                &raw mut __crubit_return as *mut ::core::ffi::c_void,
                v,
            );
            __crubit_return.assume_init()
        }
    }

    /// # Safety
    ///
    /// To call a function that accepts this type, you must uphold these requirements:
    /// * Document why the following public unsafe fields of this type cannot be misused by callee:
    ///   * `boxes`: Rust type is unknown; safety requirements cannot be automatically generated: Unsupported type 'rs::Box<int>[2]': C-style arrays of non-primitive, non-enum types are not yet supported (b/575922365)
    #[cfi_encoding = "N4test11ArrayHolderE"]
    #[repr(C, align(8))]
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=test :: ArrayHolder")]
    pub struct ArrayHolder {
        /// Reason for representing this field as a blob of bytes:
        /// Unsupported type 'rs::Box<int>[2]': C-style arrays of non-primitive, non-enum types are not yet supported (b/575922365)
        pub(crate) boxes: [::core::cell::Cell<::core::mem::MaybeUninit<u8>>; 16],
    }
    /// Cannot infer `Send` because:
    /// * field `boxes` is represented as opaque bytes
    impl !Send for ArrayHolder {}
    /// Cannot infer `Sync` because:
    /// * field `boxes` is represented as opaque bytes
    impl !Sync for ArrayHolder {}
    unsafe impl ::cxx::ExternType for ArrayHolder {
        type Id = ::cxx::type_id!("test :: ArrayHolder");
        type Kind = ::cxx::kind::Trivial;
    }
    forward_declare::unsafe_define!(
        forward_declare::symbol!("test :: ArrayHolder"),
        crate::test::ArrayHolder
    );

    impl Drop for ArrayHolder {
        #[inline(always)]
        fn drop<'__this>(&'__this mut self) {
            unsafe { crate::detail::__rust_thunk___ZN4test11ArrayHolderD1Ev(self) }
        }
    }

    /// A type that is not Rust-movable (`!Unpin` in Rust) because it has a
    /// user-defined move constructor and destructor.
    ///
    /// Not Rust-movable: the move constructor is user-provided; annotate the type with CRUBIT_UNSAFE_BITWISE_RELOCATABLE if a memcpy move is sound
    #[::ctor::recursively_pinned(PinnedDrop)]
    #[cfi_encoding = "N4test10NonTrivialE"]
    #[repr(C)]
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=test :: NonTrivial")]
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
    pub struct NonTrivial {
        __non_field_data: [::core::cell::Cell<::core::mem::MaybeUninit<u8>>; 0],
        pub val: ::ffi_11::c_int,
    }
    /// Cannot infer `Sync` because:
    /// * the type isn't trivially copyable, so C++ data that isn't represented as a Rust field is stored in `Cell`s, in case it holds `mutable` state
    impl !Sync for NonTrivial {}
    unsafe impl ::cxx::ExternType for NonTrivial {
        type Id = ::cxx::type_id!("test :: NonTrivial");
        type Kind = ::cxx::kind::Opaque;
    }
    forward_declare::unsafe_define!(
        forward_declare::symbol!("test :: NonTrivial"),
        crate::test::NonTrivial
    );

    impl ::ctor::CtorNew<::ffi_11::c_int> for NonTrivial {
        type CtorType = ::ctor::Ctor![Self];
        type Error = ::ctor::Infallible;
        #[inline(always)]
        fn ctor_new(args: ::ffi_11::c_int) -> Self::CtorType {
            unsafe {
                ::ctor::FnCtor::new(move |__crubit_dest: *mut Self| {
                    let mut v = args;
                    crate::detail::__rust_thunk___ZN4test10NonTrivialC1Ei(
                        __crubit_dest as *mut ::core::ffi::c_void,
                        v,
                    );
                })
            }
        }
    }
    impl ::ctor::CtorNew<(::ffi_11::c_int,)> for NonTrivial {
        type CtorType = ::ctor::Ctor![Self];
        type Error = ::ctor::Infallible;
        #[inline(always)]
        fn ctor_new(args: (::ffi_11::c_int,)) -> Self::CtorType {
            let (arg,) = args;
            <Self as ::ctor::CtorNew<::ffi_11::c_int>>::ctor_new(arg)
        }
    }

    impl<'__unelided> ::ctor::CtorNew<::ctor::RvalueReference<'__unelided, Self>> for NonTrivial {
        type CtorType = ::ctor::Ctor![Self];
        type Error = ::ctor::Infallible;
        #[inline(always)]
        fn ctor_new(args: ::ctor::RvalueReference<'__unelided, Self>) -> Self::CtorType {
            unsafe {
                ::ctor::FnCtor::new(move |__crubit_dest: *mut Self| {
                    let mut other = args;
                    crate::detail::__rust_thunk___ZN4test10NonTrivialC1EOS0_(
                        __crubit_dest as *mut ::core::ffi::c_void,
                        other,
                    );
                })
            }
        }
    }
    impl<'__unelided> ::ctor::CtorNew<(::ctor::RvalueReference<'__unelided, Self>,)> for NonTrivial {
        type CtorType = ::ctor::Ctor![Self];
        type Error = ::ctor::Infallible;
        #[inline(always)]
        fn ctor_new(args: (::ctor::RvalueReference<'__unelided, Self>,)) -> Self::CtorType {
            let (arg,) = args;
            <Self as ::ctor::CtorNew<::ctor::RvalueReference<'__unelided, Self>>>::ctor_new(arg)
        }
    }

    impl ::ctor::Assign<::ctor::RvalueReference<'_, Self>> for NonTrivial {
        #[inline(always)]
        fn assign<'__this>(
            self: ::core::pin::Pin<&'__this mut Self>,
            other: ::ctor::RvalueReference<'_, Self>,
        ) {
            unsafe {
                crate::detail::__rust_thunk___ZN4test10NonTrivialaSEOS0_(self, other);
            }
        }
    }

    impl ::ctor::PinnedDrop for NonTrivial {
        #[inline(always)]
        unsafe fn pinned_drop<'__this>(self: ::core::pin::Pin<&'__this mut Self>) {
            unsafe { crate::detail::__rust_thunk___ZN4test10NonTrivialD1Ev(self) }
        }
    }

    #[cfi_encoding = "N4test9PinHolderE"]
    #[repr(C, align(8))]
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=test :: PinHolder")]
    pub struct PinHolder {
        /// Reason for representing this field as a blob of bytes:
        /// nontrivial fields would be destroyed in the wrong order
        pub(crate) p: [::core::cell::Cell<::core::mem::MaybeUninit<u8>>; 8],
    }
    /// Cannot infer `Send` because:
    /// * field `p` is represented as opaque bytes
    impl !Send for PinHolder {}
    /// Cannot infer `Sync` because:
    /// * field `p` is represented as opaque bytes
    impl !Sync for PinHolder {}
    unsafe impl ::cxx::ExternType for PinHolder {
        type Id = ::cxx::type_id!("test :: PinHolder");
        type Kind = ::cxx::kind::Trivial;
    }
    forward_declare::unsafe_define!(
        forward_declare::symbol!("test :: PinHolder"),
        crate::test::PinHolder
    );

    impl Drop for PinHolder {
        #[inline(always)]
        fn drop<'__this>(&'__this mut self) {
            unsafe { crate::detail::__rust_thunk___ZN4test9PinHolderD1Ev(self) }
        }
    }

    #[diagnostic::on_unimplemented(
        message = "binding generation for function failed\n`Holder` cannot be passed by value: it is Rust-movable but has no C++ copy or move constructor (for example because it contains an `rs::Box`), so the C++ thunk cannot relocate it. Pass it by reference or pointer instead. See crubit.rs/types/box#fields"
    )]
    pub trait BindingFailedFor_ZN4test18TakesHolderByValueENS_6HolderE {}
    #[inline(always)]
    pub fn TakesHolderByValue(h: crate::test::Holder)
    where
        for<'error> &'error (): BindingFailedFor_ZN4test18TakesHolderByValueENS_6HolderE,
    {
        #![allow(unused_variables)]
        unreachable!(
            "This impl can never be instantiated. \
                    If this message appears at runtime, please report a crubit.rs-bug."
        )
    }

    #[inline(always)]
    pub fn MakePinBoxNonTrivial(
        val: ::ffi_11::c_int,
    ) -> ::core::pin::Pin<::alloc::boxed::Box<crate::test::NonTrivial>> {
        unsafe {
            let mut __crubit_return = ::core::mem::MaybeUninit::<
                ::core::pin::Pin<::alloc::boxed::Box<crate::test::NonTrivial>>,
            >::uninit();
            crate::detail::__rust_thunk___ZN4test20MakePinBoxNonTrivialEi(
                &raw mut __crubit_return as *mut ::core::ffi::c_void,
                val,
            );
            __crubit_return.assume_init()
        }
    }

    #[inline(always)]
    pub fn SharePinBoxNonTrivial<'b>(
        b: &'b ::core::pin::Pin<::alloc::boxed::Box<crate::test::NonTrivial>>,
    ) -> ::core::pin::Pin<::alloc::boxed::Box<crate::test::NonTrivial>> {
        unsafe {
            let mut __crubit_return = ::core::mem::MaybeUninit::<
                ::core::pin::Pin<::alloc::boxed::Box<crate::test::NonTrivial>>,
            >::uninit();
            crate::detail::__rust_thunk___ZN4test21SharePinBoxNonTrivialERKN2rs6PinBoxINS_10NonTrivialEEE(&raw mut __crubit_return as*mut::core::ffi::c_void,b);
            __crubit_return.assume_init()
        }
    }

    #[inline(always)]
    pub fn NonTrivialUseCount<'b>(
        b: &'b ::core::pin::Pin<::alloc::boxed::Box<crate::test::NonTrivial>>,
    ) -> ::ffi_11::c_long {
        unsafe {
            crate::detail::__rust_thunk___ZN4test18NonTrivialUseCountERKN2rs6PinBoxINS_10NonTrivialEEE(b)
        }
    }

    #[inline(always)]
    pub fn ConsumePinBox(b: ::core::pin::Pin<::alloc::boxed::Box<crate::test::NonTrivial>>) {
        let mut b = ::core::mem::MaybeUninit::new(b);
        unsafe {
            crate::detail::__rust_thunk___ZN4test13ConsumePinBoxEN2rs6PinBoxINS_10NonTrivialEEE(
                b.as_mut_ptr(),
            )
        }
    }

    #[inline(always)]
    pub fn ReadPinBoxNonTrivial<'b>(
        b: &'b ::core::pin::Pin<::alloc::boxed::Box<crate::test::NonTrivial>>,
    ) -> ::ffi_11::c_int {
        unsafe {
            crate::detail::__rust_thunk___ZN4test20ReadPinBoxNonTrivialERKN2rs6PinBoxINS_10NonTrivialEEE(b)
        }
    }

    #[inline(always)]
    pub fn MakePinBoxUnpin() -> ::core::pin::Pin<::alloc::boxed::Box<::ffi_11::c_int>> {
        unsafe {
            let mut __crubit_return = ::core::mem::MaybeUninit::<
                ::core::pin::Pin<::alloc::boxed::Box<::ffi_11::c_int>>,
            >::uninit();
            crate::detail::__rust_thunk___ZN4test15MakePinBoxUnpinEv(
                &raw mut __crubit_return as *mut ::core::ffi::c_void,
            );
            __crubit_return.assume_init()
        }
    }

    #[inline(always)]
    pub fn MakeSliceBox(n: ::ffi_11::c_ulong) -> ::alloc::boxed::Box<[::ffi_11::c_int]> {
        unsafe {
            let mut __crubit_return =
                ::core::mem::MaybeUninit::<::alloc::boxed::Box<[::ffi_11::c_int]>>::uninit();
            crate::detail::__rust_thunk___ZN4test12MakeSliceBoxEm(
                &raw mut __crubit_return as *mut ::core::ffi::c_void,
                n,
            );
            __crubit_return.assume_init()
        }
    }

    #[inline(always)]
    pub fn SumSliceBox<'b>(b: &'b ::alloc::boxed::Box<[::ffi_11::c_int]>) -> ::ffi_11::c_int {
        unsafe { crate::detail::__rust_thunk___ZN4test11SumSliceBoxERKN2rs8SliceBoxIiEE(b) }
    }

    #[inline(always)]
    pub fn ConsumeSliceBox(b: ::alloc::boxed::Box<[::ffi_11::c_int]>) -> ::ffi_11::c_ulong {
        let mut b = ::core::mem::MaybeUninit::new(b);
        unsafe {
            crate::detail::__rust_thunk___ZN4test15ConsumeSliceBoxEN2rs8SliceBoxIiEE(b.as_mut_ptr())
        }
    }

    #[inline(always)]
    pub fn MakeStrBox() -> ::alloc::boxed::Box<str> {
        unsafe {
            let mut __crubit_return =
                ::core::mem::MaybeUninit::<::alloc::boxed::Box<str>>::uninit();
            crate::detail::__rust_thunk___ZN4test10MakeStrBoxEv(
                &raw mut __crubit_return as *mut ::core::ffi::c_void,
            );
            __crubit_return.assume_init()
        }
    }

    #[inline(always)]
    pub fn StrBoxLen<'b>(b: &'b ::alloc::boxed::Box<str>) -> ::ffi_11::c_ulong {
        unsafe { crate::detail::__rust_thunk___ZN4test9StrBoxLenERKN2rs6StrBoxE(b) }
    }

    #[inline(always)]
    pub fn ConsumeStrBox(b: ::alloc::boxed::Box<str>) -> ::ffi_11::c_ulong {
        let mut b = ::core::mem::MaybeUninit::new(b);
        unsafe { crate::detail::__rust_thunk___ZN4test13ConsumeStrBoxEN2rs6StrBoxE(b.as_mut_ptr()) }
    }

    // error: function `test::Rejected` could not be bound
    //   Cannot use an error type `rs::Box<test::NonTrivial>` by value:
    //     `rs::Box<T>` cannot be used with `T` = `crate::test::NonTrivial` because `T` is not Rust-movable (`!Unpin`): Rust could move the pointee out of the box, which would relocate a C++ object whose move constructor is non-trivial or deleted. Use `rs::PinBox<T>` (`Pin<Box<T>>`) instead. See crubit.rs/types/box#pinbox.

    // error: function `test::TakesRejected` could not be bound
    //   Unsupported parameter type `rs::Box<test::NonTrivial> b`:
    //     `rs::Box<T>` cannot be used with `T` = `crate::test::NonTrivial` because `T` is not Rust-movable (`!Unpin`): Rust could move the pointee out of the box, which would relocate a C++ object whose move constructor is non-trivial or deleted. Use `rs::PinBox<T>` (`Pin<Box<T>>`) instead. See crubit.rs/types/box#pinbox.

    // error: function `test::RejectedSlice` could not be bound
    //   Cannot use an error type `rs::SliceBox<test::NonTrivial>` by value:
    //     `rs::SliceBox<T>` cannot be used with `T` = `crate::test::NonTrivial` because `T` is not Rust-movable (`!Unpin`): Rust could move the pointee out of the box, which would relocate a C++ object whose move constructor is non-trivial or deleted. See crubit.rs/types/box#pinbox.
}

// namespace test

// error: item `rs::Box<test::NonTrivial>` could not be bound
//   `rs::Box<T>` cannot be used with `T` = `crate::test::NonTrivial` because `T` is not Rust-movable (`!Unpin`): Rust could move the pointee out of the box, which would relocate a C++ object whose move constructor is non-trivial or deleted. Use `rs::PinBox<T>` (`Pin<Box<T>>`) instead. See crubit.rs/types/box#pinbox.

// error: item `rs::SliceBox<test::NonTrivial>` could not be bound
//   `rs::SliceBox<T>` cannot be used with `T` = `crate::test::NonTrivial` because `T` is not Rust-movable (`!Unpin`): Rust could move the pointee out of the box, which would relocate a C++ object whose move constructor is non-trivial or deleted. See crubit.rs/types/box#pinbox.

mod detail {
    #[allow(unused_imports)]
    use super::*;
    unsafe extern "C" {
        pub(crate) unsafe fn __rust_thunk___ZN4test7MakeBoxEi(
            __return: *mut ::core::ffi::c_void,
            v: ::ffi_11::c_int,
        );
        #[link_name = "_ZN4test7ReadBoxERKN2rs3BoxIiEE"]
        pub(crate) unsafe fn __rust_thunk___ZN4test7ReadBoxERKN2rs3BoxIiEE<'b>(
            b: &'b ::alloc::boxed::Box<::ffi_11::c_int>,
        ) -> ::ffi_11::c_int;
        #[link_name = "_ZN4test9MutateBoxERN2rs3BoxIiEE"]
        pub(crate) unsafe fn __rust_thunk___ZN4test9MutateBoxERN2rs3BoxIiEE<'b>(
            b: &'b mut ::alloc::boxed::Box<::ffi_11::c_int>,
        );
        pub(crate) unsafe fn __rust_thunk___ZN4test10ConsumeBoxEN2rs3BoxIiEE(
            b: *mut ::alloc::boxed::Box<::ffi_11::c_int>,
        ) -> ::ffi_11::c_int;
        pub(crate) unsafe fn __rust_thunk___ZN4test12RoundtripBoxEN2rs3BoxIiEE(
            __return: *mut ::core::ffi::c_void,
            b: *mut ::alloc::boxed::Box<::ffi_11::c_int>,
        );
        #[link_name = "_ZN4test10ReadBoxPtrEPKN2rs3BoxIiEE"]
        pub(crate) unsafe fn __rust_thunk___ZN4test10ReadBoxPtrEPKN2rs3BoxIiEE(
            b: *const ::alloc::boxed::Box<::ffi_11::c_int>,
        ) -> ::ffi_11::c_int;
        pub(crate) unsafe fn __rust_thunk___ZN4test5PointC1Ev(__this: *mut ::core::ffi::c_void);
        pub(crate) unsafe fn __rust_thunk___ZN4test14MakeBoxedPointEv(
            __return: *mut ::core::ffi::c_void,
        );
        pub(crate) unsafe fn __rust_thunk___ZN4test6PointXEN2rs3BoxINS_5PointEEE(
            b: *mut ::alloc::boxed::Box<crate::test::Point>,
        ) -> ::ffi_11::c_int;
        pub(crate) unsafe fn __rust_thunk___ZN4test6HolderD1Ev<'__this>(
            __this: &'__this mut crate::test::Holder,
        );
        pub(crate) unsafe fn __rust_thunk___ZN4test10MakeHolderEi(
            __return: *mut ::core::ffi::c_void,
            v: ::ffi_11::c_int,
        );
        #[link_name = "_ZN4test11HolderValueERKNS_6HolderE"]
        pub(crate) unsafe fn __rust_thunk___ZN4test11HolderValueERKNS_6HolderE<'h>(
            h: &'h crate::test::Holder,
        ) -> ::ffi_11::c_int;
        #[link_name = "_ZN4test14SetHolderValueERNS_6HolderEi"]
        pub(crate) unsafe fn __rust_thunk___ZN4test14SetHolderValueERNS_6HolderEi<'h>(
            h: &'h mut crate::test::Holder,
            v: ::ffi_11::c_int,
        );
        pub(crate) unsafe fn __rust_thunk___ZN4test9MakeOuterEi(
            __return: *mut ::core::ffi::c_void,
            v: ::ffi_11::c_int,
        );
        pub(crate) unsafe fn __rust_thunk___ZN4test11ArrayHolderD1Ev<'__this>(
            __this: &'__this mut crate::test::ArrayHolder,
        );
        pub(crate) unsafe fn __rust_thunk___ZN4test10NonTrivialC1Ei(
            __this: *mut ::core::ffi::c_void,
            v: ::ffi_11::c_int,
        );
        pub(crate) unsafe fn __rust_thunk___ZN4test10NonTrivialC1EOS0_<'__unelided>(
            __this: *mut ::core::ffi::c_void,
            other: ::ctor::RvalueReference<'__unelided, crate::test::NonTrivial>,
        );
        pub(crate) unsafe fn __rust_thunk___ZN4test10NonTrivialaSEOS0_<'__this>(
            __this: ::core::pin::Pin<&'__this mut crate::test::NonTrivial>,
            other: ::ctor::RvalueReference<'_, crate::test::NonTrivial>,
        ) -> ::core::pin::Pin<&'__this mut crate::test::NonTrivial>;
        pub(crate) unsafe fn __rust_thunk___ZN4test10NonTrivialD1Ev<'__this>(
            __this: ::core::pin::Pin<&'__this mut crate::test::NonTrivial>,
        );
        pub(crate) unsafe fn __rust_thunk___ZN4test9PinHolderD1Ev<'__this>(
            __this: &'__this mut crate::test::PinHolder,
        );
        pub(crate) unsafe fn __rust_thunk___ZN4test20MakePinBoxNonTrivialEi(
            __return: *mut ::core::ffi::c_void,
            val: ::ffi_11::c_int,
        );
        pub(crate) unsafe fn __rust_thunk___ZN4test21SharePinBoxNonTrivialERKN2rs6PinBoxINS_10NonTrivialEEE<
            'b,
        >(
            __return: *mut ::core::ffi::c_void,
            b: &'b ::core::pin::Pin<::alloc::boxed::Box<crate::test::NonTrivial>>,
        );
        #[link_name = "_ZN4test18NonTrivialUseCountERKN2rs6PinBoxINS_10NonTrivialEEE"]
        pub(crate) unsafe fn __rust_thunk___ZN4test18NonTrivialUseCountERKN2rs6PinBoxINS_10NonTrivialEEE<
            'b,
        >(
            b: &'b ::core::pin::Pin<::alloc::boxed::Box<crate::test::NonTrivial>>,
        ) -> ::ffi_11::c_long;
        pub(crate) unsafe fn __rust_thunk___ZN4test13ConsumePinBoxEN2rs6PinBoxINS_10NonTrivialEEE(
            b: *mut ::core::pin::Pin<::alloc::boxed::Box<crate::test::NonTrivial>>,
        );
        #[link_name = "_ZN4test20ReadPinBoxNonTrivialERKN2rs6PinBoxINS_10NonTrivialEEE"]
        pub(crate) unsafe fn __rust_thunk___ZN4test20ReadPinBoxNonTrivialERKN2rs6PinBoxINS_10NonTrivialEEE<
            'b,
        >(
            b: &'b ::core::pin::Pin<::alloc::boxed::Box<crate::test::NonTrivial>>,
        ) -> ::ffi_11::c_int;
        pub(crate) unsafe fn __rust_thunk___ZN4test15MakePinBoxUnpinEv(
            __return: *mut ::core::ffi::c_void,
        );
        pub(crate) unsafe fn __rust_thunk___ZN4test12MakeSliceBoxEm(
            __return: *mut ::core::ffi::c_void,
            n: ::ffi_11::c_ulong,
        );
        #[link_name = "_ZN4test11SumSliceBoxERKN2rs8SliceBoxIiEE"]
        pub(crate) unsafe fn __rust_thunk___ZN4test11SumSliceBoxERKN2rs8SliceBoxIiEE<'b>(
            b: &'b ::alloc::boxed::Box<[::ffi_11::c_int]>,
        ) -> ::ffi_11::c_int;
        pub(crate) unsafe fn __rust_thunk___ZN4test15ConsumeSliceBoxEN2rs8SliceBoxIiEE(
            b: *mut ::alloc::boxed::Box<[::ffi_11::c_int]>,
        ) -> ::ffi_11::c_ulong;
        pub(crate) unsafe fn __rust_thunk___ZN4test10MakeStrBoxEv(
            __return: *mut ::core::ffi::c_void,
        );
        #[link_name = "_ZN4test9StrBoxLenERKN2rs6StrBoxE"]
        pub(crate) unsafe fn __rust_thunk___ZN4test9StrBoxLenERKN2rs6StrBoxE<'b>(
            b: &'b ::alloc::boxed::Box<str>,
        ) -> ::ffi_11::c_ulong;
        pub(crate) unsafe fn __rust_thunk___ZN4test13ConsumeStrBoxEN2rs6StrBoxE(
            b: *mut ::alloc::boxed::Box<str>,
        ) -> ::ffi_11::c_ulong;
    }
}

const _: () = {
    assert!(::core::mem::size_of::<crate::test::Point>() == 8);
    assert!(::core::mem::align_of::<crate::test::Point>() == 4);
    static_assertions::assert_impl_all!(crate::test::Point: Copy,Clone);
    static_assertions::assert_not_impl_any!(crate::test::Point: Drop);
    assert!(::core::mem::offset_of!(crate::test::Point, x) == 0);
    assert!(::core::mem::offset_of!(crate::test::Point, y) == 4);
    assert!(::core::mem::size_of::<crate::test::Holder>() == 8);
    assert!(::core::mem::align_of::<crate::test::Holder>() == 8);
    static_assertions::assert_impl_all!(crate::test::Holder: Drop);
    static_assertions::assert_not_impl_any!(crate::test::Holder: Copy);
    assert!(::core::mem::offset_of!(crate::test::Holder, b) == 0);
    assert!(::core::mem::size_of::<crate::test::Outer>() == 16);
    assert!(::core::mem::align_of::<crate::test::Outer>() == 8);
    static_assertions::assert_not_impl_any!(crate::test::Outer: Copy,Drop);
    assert!(::core::mem::offset_of!(crate::test::Outer, h) == 0);
    assert!(::core::mem::offset_of!(crate::test::Outer, tag) == 8);
    assert!(::core::mem::size_of::<crate::test::ArrayHolder>() == 16);
    assert!(::core::mem::align_of::<crate::test::ArrayHolder>() == 8);
    static_assertions::assert_impl_all!(crate::test::ArrayHolder: Drop);
    static_assertions::assert_not_impl_any!(crate::test::ArrayHolder: Copy);
    assert!(::core::mem::offset_of!(crate::test::ArrayHolder, boxes) == 0);
    assert!(::core::mem::size_of::<crate::test::NonTrivial>() == 4);
    assert!(::core::mem::align_of::<crate::test::NonTrivial>() == 4);
    static_assertions::assert_impl_all!(crate::test::NonTrivial: Drop);
    static_assertions::assert_not_impl_any!(crate::test::NonTrivial: Copy);
    assert!(::core::mem::offset_of!(crate::test::NonTrivial, val) == 0);
    static_assertions::assert_impl_all!(::ffi_11::c_int: Copy);
    assert!(::core::mem::size_of::<crate::test::PinHolder>() == 8);
    assert!(::core::mem::align_of::<crate::test::PinHolder>() == 8);
    static_assertions::assert_impl_all!(crate::test::PinHolder: Drop);
    static_assertions::assert_not_impl_any!(crate::test::PinHolder: Copy);
    assert!(::core::mem::offset_of!(crate::test::PinHolder, p) == 0);
    assert!(::core::mem::size_of::<::alloc::boxed::Box<crate::test::Point>>() == 8);
    assert!(::core::mem::align_of::<::alloc::boxed::Box<crate::test::Point>>() == 8);
    assert!(::core::mem::size_of::<::alloc::boxed::Box<::ffi_11::c_int>>() == 8);
    assert!(::core::mem::align_of::<::alloc::boxed::Box<::ffi_11::c_int>>() == 8);
    assert!(
        ::core::mem::size_of::<::core::pin::Pin<::alloc::boxed::Box<crate::test::NonTrivial>>>()
            == 8
    );
    assert!(
        ::core::mem::align_of::<::core::pin::Pin<::alloc::boxed::Box<crate::test::NonTrivial>>>()
            == 8
    );
    assert!(::core::mem::size_of::<::core::pin::Pin<::alloc::boxed::Box<::ffi_11::c_int>>>() == 8);
    assert!(::core::mem::align_of::<::core::pin::Pin<::alloc::boxed::Box<::ffi_11::c_int>>>() == 8);
    assert!(::core::mem::size_of::<::alloc::boxed::Box<[::ffi_11::c_int]>>() == 16);
    assert!(::core::mem::align_of::<::alloc::boxed::Box<[::ffi_11::c_int]>>() == 8);
};
