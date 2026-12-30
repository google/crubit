// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use arc_anyhow::{anyhow, Result};
use code_gen_utils::make_rs_ident;
use database::code_snippet::BindingsTokens;
use database::rs_snippet::{format_generic_params, Lifetime};
use generate_function_thunk::{generate_function_thunk_impl, thunk_ident};
use googletest::prelude::{
    contains_substring, eq, expect_that, gtest, matches_regex, not, OrFail as _,
};
use googletest::{expect_eq, expect_true};

use ir::{Func, Item, UnqualifiedIdentifier};
use ir_testing::{make_test_ir, make_test_ir_dependency, retrieve_func, with_lifetime_macros};
use multiplatform_ir_testing::ir_proto_from_cc;
use multiplatform_testing::test_platform;
use proc_macro2::TokenStream;
use quote::quote;
use test_generators::{
    generate_bindings_tokens_for_test, generate_bindings_tokens_from_assumed_lifetimes_cc,
    generate_bindings_tokens_from_cc, generate_bindings_tokens_from_cc_annotated,
    generate_bindings_tokens_from_cc_dependency, generate_bindings_tokens_from_cc_with_inline_cpp,
    TestDbFactory,
};
use token_stream_matchers::{
    assert_cc_matches, assert_cc_not_matches, assert_rs_matches, assert_rs_not_matches,
};

const PROTOBUF_NAMESPACE: &str = "google::protobuf";

#[gtest]
fn test_simple_function() -> Result<()> {
    let BindingsTokens { rs_api, rs_api_impl } =
        generate_bindings_tokens_from_cc("int Add(int a, int b);")?;
    assert_rs_matches!(
        rs_api,
        quote! {
            #[inline(always)]
            pub fn Add(a: ::ffi_11::c_int, b: ::ffi_11::c_int) -> ::ffi_11::c_int {
                unsafe { crate::detail::...(a, b) }
            }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            mod detail {
                #[allow(unused_imports)]
                use super::*;
                unsafe extern "C" {
                    #[link_name = ...]
                    pub(crate) unsafe fn ...(a: ::ffi_11::c_int, b: ::ffi_11::c_int) -> ::ffi_11::c_int;
                }
            }
        }
    );

    // Verify that no C++ thunk got generated.  Matching on the call that a
    // thunk would contain avoids depending on the target-specific mangling.
    assert_cc_not_matches!(rs_api_impl, quote! {return Add(a, b);});

    Ok(())
}

#[gtest]
fn test_always_inline_function() -> Result<()> {
    let BindingsTokens { rs_api, rs_api_impl } = generate_bindings_tokens_from_cc(
        "inline __attribute__((always_inline)) int Add(int a, int b) { return a + b; }",
    )?;
    assert_rs_matches!(
        rs_api,
        quote! {
            #[inline(always)]
            pub fn Add(a: ::ffi_11::c_int, b: ::ffi_11::c_int) -> ::ffi_11::c_int {
                unsafe { crate::detail::...(a, b) }
            }
        }
    );
    assert_cc_matches!(
        rs_api_impl,
        quote! {
            extern "C" __attribute__((always_inline)) int ...(int a, int b) {
                return Add(a, b);
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_inline_function() -> Result<()> {
    let BindingsTokens { rs_api, rs_api_impl } =
        generate_bindings_tokens_from_cc("inline int Add(int a, int b) { return a + b; }")?;
    assert_rs_matches!(
        rs_api,
        quote! {
            #[inline(always)]
            pub fn Add(a: ::ffi_11::c_int, b: ::ffi_11::c_int) -> ::ffi_11::c_int {
                unsafe { crate::detail::...(a, b) }
            }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            mod detail {
                #[allow(unused_imports)]
                use super::*;
                unsafe extern "C" {
                    pub(crate) unsafe fn ...(a: ::ffi_11::c_int, b: ::ffi_11::c_int) -> ::ffi_11::c_int;
                }
            }
        }
    );

    assert_cc_matches!(
        rs_api_impl,
        quote! {
            extern "C" int ...(int a, int b) {
                return Add(a, b);
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_inline_function_with_inline_cpp() -> Result<()> {
    let BindingsTokens { rs_api, rs_api_impl } = generate_bindings_tokens_from_cc_with_inline_cpp(
        "inline int Add(int a, int b) { return a + b; }",
    )?;
    assert_rs_matches!(
        rs_api,
        quote! {
            unsafe {
                (::inline_cpp_macro::inline_cpp! {
                    (int a, int b) -> int {
                      return a + b;
                    }
                })(a, b)
            }
        }
    );
    assert_rs_not_matches!(
        rs_api,
        quote! {
            mod detail {
                #[allow(unused_imports)]
                use super::*;
                unsafe extern "C" {
                    pub(crate) unsafe fn ...(a: ::ffi_11::c_int, b: ::ffi_11::c_int) -> ::ffi_11::c_int;
                }
            }
        }
    );
    // Verify that no C++ thunk got generated.  Matching on the call that a
    // thunk would contain avoids depending on the target-specific mangling.
    assert_cc_not_matches!(rs_api_impl, quote! {return Add(a, b);});
    Ok(())
}

#[gtest]
fn test_non_inline_function_with_inline_cpp() -> Result<()> {
    let BindingsTokens { rs_api, rs_api_impl } = generate_bindings_tokens_from_cc_with_inline_cpp(
        "int Add(int a, int b) { return a + b; }",
    )?;
    assert_rs_matches!(
        rs_api,
        quote! {
            unsafe {
                (::inline_cpp_macro::inline_cpp! {
                    (int a, int b) -> int {
                      return a + b;
                    }
                })(a, b)
            }
        }
    );
    // Verify that no C++ thunk got generated.  Matching on the call that a
    // thunk would contain avoids depending on the target-specific mangling.
    assert_cc_not_matches!(rs_api_impl, quote! {return Add(a, b);});
    Ok(())
}

#[gtest]
fn test_member_function_with_inline_cpp() -> Result<()> {
    let BindingsTokens { rs_api, rs_api_impl } = generate_bindings_tokens_from_cc_with_inline_cpp(
        "struct SomeStruct { inline int some_func(int arg) const { return 42 + arg; } };",
    )?;
    assert_rs_matches!(
        rs_api,
        quote! {
            unsafe {
                (::inline_cpp_macro::inline_cpp! {
                    (
                        struct SomeStruct const* __this, int arg) -> int {
                      return 42 + arg;
                    }
                })((__this as *const _), arg)
            }
        }
    );
    // Verify that no C++ thunk got generated.  Matching on the call that a
    // thunk would contain avoids depending on the target-specific mangling.
    assert_cc_not_matches!(rs_api_impl, quote! {__this->some_func(arg)});
    Ok(())
}

#[gtest]
fn test_non_pod_param_with_inline_cpp() -> Result<()> {
    let BindingsTokens { rs_api, rs_api_impl } = generate_bindings_tokens_from_cc_with_inline_cpp(
        "struct NonPod { ~NonPod(); NonPod(NonPod&&) = default; }; \
         inline void TakeNonPod(NonPod s) {}",
    )?;
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn TakeNonPod(s: ::ctor::Ctor![crate::NonPod]) {
                unsafe {
                    (::inline_cpp_macro::inline_cpp! {
                        (struct NonPod* __s)
                            -> void {
                          auto&& s = std::move(*__s);
                          {
                          }
                        }
                    })((::core::pin::Pin::into_inner_unchecked(::ctor::emplace!(s)) as *const _))
                }
            }
        }
    );
    assert_cc_not_matches!(rs_api_impl, quote! {TakeNonPod});
    Ok(())
}

#[gtest]
fn test_non_pod_return_with_inline_cpp() -> Result<()> {
    let BindingsTokens { rs_api, rs_api_impl } = generate_bindings_tokens_from_cc_with_inline_cpp(
        "struct NonPod { ~NonPod(); }; \
         inline NonPod ReturnNonPod() { return NonPod(); }",
    )?;
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn ReturnNonPod() -> ::ctor::Ctor![crate::NonPod] {
                unsafe {
                    (::inline_cpp_macro::inline_cpp! {
                        (
                            struct NonPod* __return) -> void {
                          new (__return) struct NonPod(
                              ([&]() { return NonPod(); })());
                        }
                    })()
                }
            }
        }
    );
    assert_cc_not_matches!(rs_api_impl, quote! {ReturnNonPod});
    Ok(())
}

#[gtest]
fn test_non_pod_param_and_return_with_inline_cpp() -> Result<()> {
    let BindingsTokens { rs_api, rs_api_impl } = generate_bindings_tokens_from_cc_with_inline_cpp(
        "struct NonPod { ~NonPod(); NonPod(NonPod&&) = default; }; \
         inline NonPod Transform(NonPod s) { return s; }",
    )?;
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn Transform(s: ::ctor::Ctor![crate::NonPod]) -> ::ctor::Ctor![crate::NonPod] {
                unsafe {
                    (::inline_cpp_macro::inline_cpp! {
                        (
                            struct NonPod* __return, struct NonPod* __s)
                            -> void {
                          auto&& s = std::move(*__s);
                          new (__return) struct NonPod(([&]() { return s; })());
                        }
                    })((::core::pin::Pin::into_inner_unchecked(::ctor::emplace!(s)) as *const _))
                }
            }
        }
    );
    assert_cc_not_matches!(rs_api_impl, quote! {Transform});
    Ok(())
}

#[gtest]
fn test_user_defined_ctor_and_dtor_with_inline_cpp_still_generate_thunks() -> Result<()> {
    let BindingsTokens { rs_api, rs_api_impl } = generate_bindings_tokens_from_cc_with_inline_cpp(
        "struct Custom { \
             int x; \
             inline Custom() { x = 1; } \
             inline ~Custom() { x = 0; } \
         };",
    )?;
    assert_rs_matches!(
        rs_api,
        quote! {
            mod detail {
                #[allow(unused_imports)]
                use super::*;
                unsafe extern "C" {
                    ...
                    pub(crate) unsafe fn ...(__this: *mut ::core::ffi::c_void);
                    pub(crate) unsafe fn ...<'a>(
                        __this: ::core::pin::Pin<&'a mut crate::Custom>
                    );
                }
            }
        }
    );
    assert_rs_not_matches!(rs_api, quote! { ::inline_cpp_macro::inline_cpp! });
    assert_cc_matches!(rs_api_impl, quote! { crubit::construct_at(__this); });
    assert_cc_matches!(rs_api_impl, quote! { std::destroy_at(__this); });
    Ok(())
}

#[gtest]
fn test_thunkless_accessor_with_inline_cpp_stays_thunkless() -> Result<()> {
    let proto = multiplatform_ir_testing::ir_proto_from_cc_with_inline_cpp(
        r#"
        #pragma clang lifetime_elision
        class S {
         public:
          int x() const { return x_; }
         private:
          int x_;
        };
        "#,
    )?;
    let ir = make_test_ir_dependency(&proto, Some("thunkless_accessors"))?;
    let BindingsTokens { rs_api, .. } = generate_bindings_tokens_for_test(ir)?;
    assert_rs_matches!(
        rs_api,
        quote! {
            (&raw const *__this).cast::<::ffi_11::c_int>().read()
        }
    );
    assert_rs_not_matches!(rs_api, quote! { ::inline_cpp_macro::inline_cpp! });
    Ok(())
}

/// `PartialEq::eq` is implemented by negating the result of `operator!=`, including when
/// `operator!=` is called through `inline_cpp!`.
#[gtest]
fn test_operator_ne_with_inline_cpp() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc_with_inline_cpp(
        "struct SomeStruct final { \
             inline bool operator!=(const SomeStruct& other) const { return i != other.i; } \
             int i; \
         };",
    )?
    .rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            impl PartialEq for SomeStruct {
                #[inline(always)]
                fn eq ... -> bool {
                    !unsafe {
                        (::inline_cpp_macro::inline_cpp! { ... })(...)
                    }
                }
            }
        }
    );
    Ok(())
}

/// The result of a compound assignment operator is dropped, including when the operator is called
/// through `inline_cpp!`.
#[gtest]
fn test_compound_assignment_with_inline_cpp() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc_with_inline_cpp(
        "struct SomeStruct final { \
             inline SomeStruct& operator+=(const SomeStruct& other) { i += other.i; return *this; } \
             int i; \
         };",
    )?
    .rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            fn add_assign ... {
                unsafe {
                    (::inline_cpp_macro::inline_cpp! { ... })(...)
                };
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_simple_function_with_types_from_other_target() -> Result<()> {
    let BindingsTokens { rs_api, rs_api_impl } = generate_bindings_tokens_from_cc_dependency(
        "inline ReturnStruct DoSomething(ParamStruct param) { return ReturnStruct {}; }",
        "struct ReturnStruct final {}; struct ParamStruct final {};",
    )?;
    assert_rs_matches!(
        rs_api,
        quote! {
            #[inline(always)]
            pub fn DoSomething(param: ::dependency::ParamStruct) -> ::dependency::ReturnStruct {
                let mut param = ::core::mem::MaybeUninit::new(param);
                unsafe {
                    let mut __crubit_return = ::core::mem::MaybeUninit::<::dependency::ReturnStruct>::uninit();
                    crate::detail::...(
                       &raw mut __crubit_return as *mut ::core::ffi::c_void,
                       param.as_mut_ptr()
                    );
                    __crubit_return.assume_init()
                }
            }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
        mod detail {
            #[allow(unused_imports)]
            use super::*;
            unsafe extern "C" {
                pub(crate) unsafe fn ...(
                    __return: *mut ::core::ffi::c_void,
                    param: *mut ::dependency::ParamStruct
                );
            }
        }}
    );

    assert_cc_matches!(
        rs_api_impl,
        quote! {
            extern "C" void ...(struct ReturnStruct* __return, struct ParamStruct* param) {
                new (__return) auto(DoSomething(crubit::UnsafeTakeValue(param)));
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_ref_to_struct_in_thunk_impls() -> Result<()> {
    let rs_api_impl =
        generate_bindings_tokens_from_cc("struct S{}; inline void foo(S& s) {} ")?.rs_api_impl;
    assert_cc_matches!(
        rs_api_impl,
        quote! {
            extern "C" void ...(struct S* s) {
                foo(*s);
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_const_ref_to_struct_in_thunk_impls() -> Result<()> {
    let rs_api_impl =
        generate_bindings_tokens_from_cc("struct S{}; inline void foo(const S& s) {} ")?
            .rs_api_impl;
    assert_cc_matches!(
        rs_api_impl,
        quote! {
            extern "C" void ...(struct S const * s) {
                foo(*s);
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_unsigned_int_in_thunk_impls() -> Result<()> {
    let rs_api_impl =
        generate_bindings_tokens_from_cc("inline void foo(unsigned int i) {} ")?.rs_api_impl;
    assert_cc_matches!(
        rs_api_impl,
        quote! {
            extern "C" void ...(unsigned int i) {
                foo(i);
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_record_static_methods_qualify_call_in_thunk() -> Result<()> {
    assert_cc_matches!(
        generate_bindings_tokens_from_cc(
            r#"
        struct SomeStruct {
            static inline int some_func() { return 42; }
        }; "#,
        )?
        .rs_api_impl,
        quote! {
            extern "C" int ...() {
                return SomeStruct::some_func();
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_record_instance_methods_deref_this_in_thunk() -> Result<()> {
    assert_cc_matches!(
        generate_bindings_tokens_from_cc(
            r#"
        struct SomeStruct {
            inline int some_func(int arg) const { return 42 + arg; }
        }; "#,
        )?
        .rs_api_impl,
        quote! {
            extern "C" int ...(struct SomeStruct const * __this, int arg) {
                return __this->some_func(arg);
            }
        }
    );
    Ok(())
}

/// Constructors and destructors of classes with virtual bases need a C++
/// thunk, even when they are not inline (see `can_skip_cc_thunk`).
#[gtest]
fn test_ctor_and_dtor_of_class_with_virtual_base_use_thunks() -> Result<()> {
    let proto = ir_proto_from_cc(
        r#"
        struct Base {};
        struct Derived : virtual Base {
            explicit Derived(int value);
            [[clang::annotate("crubit_rust_name", "renamed_constructor")]]
            Derived(int x, int y);
            ~Derived();
        }; "#,
    )?;

    let ir = make_test_ir(&proto)?;

    let rs_api_impl = generate_bindings_tokens_for_test(ir)?.rs_api_impl;
    assert_cc_matches!(
        rs_api_impl,
        quote! {
            extern "C" void ...(struct Derived * __this, int value) {
                crubit::construct_at(__this, value);
            }
        }
    );
    assert_cc_matches!(
        rs_api_impl,
        quote! {
            extern "C" void ...(struct Derived * __this, int x, int y) {
                crubit::construct_at(__this, x, y);
            }
        }
    );
    assert_cc_matches!(
        rs_api_impl,
        quote! {
            extern "C" void ...(struct Derived * __this) {
                std::destroy_at(__this);
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_ptr_func() -> Result<()> {
    let BindingsTokens { rs_api, rs_api_impl } =
        generate_bindings_tokens_from_cc(r#" inline int* Deref(int*const* p) { return *p; } "#)?;
    assert_rs_matches!(
        rs_api,
        quote! {
            #[inline(always)]
            pub unsafe fn Deref(p: *const *mut ::ffi_11::c_int) -> *mut ::ffi_11::c_int {
                unsafe { crate::detail::...(p) }
            }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            mod detail {
                #[allow(unused_imports)]
                use super::*;
                unsafe extern "C" {
                    pub(crate) unsafe fn ...(p: *const *mut ::ffi_11::c_int) -> *mut ::ffi_11::c_int;
                }
            }
        }
    );

    assert_cc_matches!(
        rs_api_impl,
        quote! {
            extern "C" int* ...(int* const * p) {
                return Deref(p);
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_const_char_ptr_func() -> Result<()> {
    // This is a regression test: We used to include the "const" in the name
    // of the CcType, which caused a panic in the code generator
    // ('"const char" is not a valid Ident').
    // It's therefore important that f() is inline so that we need to
    // generate a thunk for it (where we then process the CcType).
    let BindingsTokens { rs_api, rs_api_impl } =
        generate_bindings_tokens_from_cc(r#" inline void f(const signed char *str) {} "#)?;
    assert_rs_matches!(
        rs_api,
        quote! {
            #[inline(always)]
            pub unsafe fn f(str: *const ::ffi_11::c_schar) {
                unsafe { crate::detail::...(str) }
            }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            extern "C" {
                pub(crate) unsafe fn ...(str: *const ::ffi_11::c_schar);
            }
        }
    );

    assert_cc_matches!(
        rs_api_impl,
        quote! {
            extern "C" void ...(signed char const * str){ f(str); }
        }
    );
    Ok(())
}

#[gtest]
fn test_func_ptr_thunk() -> Result<()> {
    // Using an `inline` keyword forces generation of a C++ thunk in
    // `rs_api_impl` (i.e. exercises `format_cpp_type` and similar code).
    let rs_api_impl = generate_bindings_tokens_from_cc(
        r#"
        int multiply(int x, int y);
        inline int (*inline_get_pointer_to_function())(int, int) {
            return multiply;
        }
    "#,
    )?
    .rs_api_impl;
    assert_cc_matches!(
        rs_api_impl,
        quote! {
            extern "C" crubit::type_identity_t<int(int , int)>* ...() {
                return inline_get_pointer_to_function();
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_doc_comment_func() -> Result<()> {
    assert_rs_matches!(
        generate_bindings_tokens_from_cc(
            "
    // Doc Comment
    // with two lines
    int func();",
        )?
        .rs_api,
        // leading space is intentional so there is a space between /// and the text of the
        // comment
        quote! {
            #[doc = " Doc Comment\n with two lines\n \n Generated from: ir_from_cc_virtual_header.h;l=6"]
            #[inline(always)]
            pub fn func
        }
    );

    Ok(())
}

#[gtest]
fn test_doc_comment_func_with_annotations() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc_annotated(
        "
    // Doc Comment
    // with two lines
    int func();",
    )?
    .rs_api;
    assert_rs_matches!(
        rs_api,
        // leading space is intentional so there is a space between /// and the text of the
        // comment
        quote! {
            __CAPTURE_TAG__ "ir_from_cc_virtual_header.h" "87" "91"
            #[doc = " Doc Comment\n with two lines\n \n Generated from: ir_from_cc_virtual_header.h;l=6[87,91]"]
            #[inline(always)]
            pub fn __CAPTURE_BEGIN__ func __CAPTURE_END__
        }
    );

    Ok(())
}

/// Trivial types (at least those that are mapped to Copy rust types) do not
/// get a Drop impl.
#[gtest]
fn test_impl_drop_trivial() -> Result<()> {
    let BindingsTokens { rs_api, rs_api_impl } = generate_bindings_tokens_from_cc(
        r#"struct Trivial final {
            ~Trivial() = default;
            int x;
        };"#,
    )?;
    assert_rs_not_matches!(rs_api, quote! {impl Drop});
    assert_rs_not_matches!(rs_api, quote! {impl ::ctor::PinnedDrop});
    assert_rs_matches!(rs_api, quote! {pub x: ::ffi_11::c_int});
    assert_cc_not_matches!(rs_api_impl, quote! { std::destroy_at });
    Ok(())
}

#[gtest]
fn test_impl_default_explicitly_defaulted_constructor() -> Result<()> {
    let BindingsTokens { rs_api, rs_api_impl } = generate_bindings_tokens_from_cc(
        r#"
        struct DefaultedConstructor final {
            DefaultedConstructor() = default;
        };"#,
    )?;
    assert_rs_matches!(
        rs_api,
        quote! {
            impl Default for DefaultedConstructor {
                #[inline(always)]
                fn default() -> Self {
                    let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
                    unsafe {
                        crate::detail::...(&raw mut tmp as *mut _);
                        tmp.assume_init()
                    }
                }
            }
        }
    );
    assert_cc_matches!(
        rs_api_impl,
        quote! {
            extern "C" void ...(struct DefaultedConstructor* __this) {
                crubit::construct_at(__this);
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_impl_clone_that_propagates_lifetime() -> Result<()> {
    // This test covers the case where a single lifetime applies to 1)
    // the `__this` parameter and 2) other constructor parameters. For
    // example, maybe the newly constructed object needs to have the
    // same lifetime as the constructor's parameter. (This might require
    // annotating the whole C++ struct with a lifetime, so maybe the
    // example below is not fully realistic/accurate...).
    let proto = ir_proto_from_cc(&with_lifetime_macros(
        r#"
        struct Foo final {
            Foo(const int& $a i) $a;
        };"#,
    ))?;

    let ir = make_test_ir(&proto)?;
    let ctor: &Func = ir
        .items()
        .filter_map(|item| match item {
            Item::Func(func) => Some(&**func),
            _ => None,
        })
        .find(|f| {
            matches!(f.rs_name(), UnqualifiedIdentifier::Constructor)
                && f.params().get(1).map(|p| p.identifier().as_str() == "i").unwrap_or_default()
        })
        .unwrap();
    {
        // Double-check that the test scenario set up above uses the same lifetime
        // for both of the constructor's parameters: `__this` and `i`.
        assert_eq!(ctor.params().len(), 2);
        let this_lifetime =
            ctor.params()[0].type_().variant().as_pointer().unwrap().lifetime().unwrap();
        let i_lifetime =
            ctor.params()[1].type_().variant().as_pointer().unwrap().lifetime().unwrap();
        expect_eq!(i_lifetime, this_lifetime);
    }

    // Before cl/423346348 the generated Rust code would incorrectly look
    // like this (note the mismatched 'a and 'b lifetimes):
    //     fn from<'b>(i: &'a i32) -> Self
    // After this CL, this scenario will result in an explicit error.
    let rs_api = generate_bindings_tokens_for_test(ir)?.rs_api;
    assert_rs_not_matches!(rs_api, quote! {impl From});
    Ok(())
}

#[gtest]
fn test_impl_default_non_trivial_struct() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"
        struct NonTrivialStructWithConstructors final {
            NonTrivialStructWithConstructors();
            ~NonTrivialStructWithConstructors();  // Non-trivial
        };"#,
    )?
    .rs_api;
    assert_rs_not_matches!(rs_api, quote! {impl Default});
    Ok(())
}
#[gtest]
fn test_impl_cc_index_for_member_function() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_assumed_lifetimes_cc(
        r#"
        struct SomeStruct final {
            inline const int& operator[](unsigned int index) const {
                return items[index];
            }
            int items[10];
        };"#,
    )?
    .rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            impl ::operator::CcIndex<::ffi_11::c_uint> for SomeStruct {
                type Output<'ctnr> = &'ctnr ::ffi_11::c_int;
                #[inline(always)]
                fn cc_index<'ctnr>(&'ctnr self, index: ::ffi_11::c_uint) -> Self::Output<'ctnr> {
                    unsafe { crate::detail::...(self, index) }
                }
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_impl_cc_index_mut_for_member_function() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_assumed_lifetimes_cc(
        r#"
        struct SomeStruct final {
            inline int& operator[](unsigned int index) {
                return items[index];
            }
            int items[10];
        };"#,
    )?
    .rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            impl ::operator::CcIndexMut<::ffi_11::c_uint> for SomeStruct {
                type Output<'ctnr> = &'ctnr mut ::ffi_11::c_int;
                #[inline(always)]
                fn cc_index_mut<'ctnr>(self: ::core::pin::Pin<&'ctnr mut Self>, index: ::ffi_11::c_uint) -> Self::Output<'ctnr> {
                    unsafe { crate::detail::...(self.get_unchecked_mut(), index) }
                }
            }
        }
    );
    assert_rs_not_matches!(
        rs_api,
        quote! {
            impl ::core::ops::IndexMut<::ffi_11::c_uint> for SomeStruct
        }
    );
    Ok(())
}

/// Verifies that when a type provides both `const` and non-`const` `operator[]` overloads
/// with matching index parameter types (e.g. `unsigned int`), both standard Rust indexing
/// traits (`core::ops::Index` and `core::ops::IndexMut`) are generated.
#[gtest]
fn test_impl_index_and_index_mut_for_member_function() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_assumed_lifetimes_cc(
        r#"
        struct SomeStruct final {
            inline const int& operator[](unsigned int index) const {
                return items[index];
            }
            inline int& operator[](unsigned int index) {
                return items[index];
            }
            int items[10];
        };"#,
    )?
    .rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            impl ::core::ops::Index<::ffi_11::c_uint> for SomeStruct {
                type Output = ::ffi_11::c_int;
                #[inline(always)]
                fn index(&self, index: ::ffi_11::c_uint) -> &Self::Output {
                    ::operator::CcIndex::cc_index(self, index)
                }
            }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            impl ::core::ops::IndexMut<::ffi_11::c_uint> for SomeStruct {
                #[inline(always)]
                fn index_mut(&mut self, index: ::ffi_11::c_uint) -> &mut Self::Output {
                    ::operator::CcIndexMut::cc_index_mut(::core::pin::Pin::new(self), index)
                }
            }
        }
    );
    Ok(())
}

/// Verifies `has_matching_cc_index`: because Rust's `core::ops::IndexMut<Idx>` trait requires
/// `core::ops::Index<Idx>` (`pub trait IndexMut<Idx: ?Sized>: Index<Idx>`), if a type has an
/// `index_mut` overload without a matching `const` overload (`CcIndex`) for that index type
/// (ignoring lifetimes), `core::ops::IndexMut` must not be generated while `::operator::CcIndexMut`
/// is still generated.
#[gtest]
fn test_impl_index_mut_requires_matching_cc_index() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_assumed_lifetimes_cc(
        r#"
        struct SomeStruct final {
            inline const int& operator[](unsigned int index) const {
                return items[index];
            }
            inline int& operator[](int index) {
                return items[index];
            }
            int items[10];
        };"#,
    )?
    .rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            impl ::core::ops::Index<::ffi_11::c_uint> for SomeStruct {
                type Output = ::ffi_11::c_int;
                #[inline(always)]
                fn index(&self, index: ::ffi_11::c_uint) -> &Self::Output {
                    ::operator::CcIndex::cc_index(self, index)
                }
            }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            impl ::operator::CcIndexMut<::ffi_11::c_int> for SomeStruct
        }
    );
    assert_rs_not_matches!(
        rs_api,
        quote! {
            impl ::core::ops::IndexMut<::ffi_11::c_int> for SomeStruct
        }
    );
    Ok(())
}

/// Verifies that when the indexing parameter contains lifetime parameters (such as `&IndexKey`),
/// generic lifetime parameters are properly added to the `impl` blocks (`impl<'key>
/// core::ops::Index...`) when implementing `Index` and `IndexMut` for unpinned (`Unpin`) types.
#[gtest]
fn test_impl_index_and_index_mut_with_lifetimes_unpin() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_assumed_lifetimes_cc(
        r#"
        struct IndexKey final { int i; };
        struct SomeStruct final {
            inline const int& operator[](const IndexKey& key) const {
                return items[key.i];
            }
            inline int& operator[](const IndexKey& key) {
                return items[key.i];
            }
            int items[10];
        };"#,
    )?
    .rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            impl<'key> ::core::ops::Index<&'key crate::IndexKey> for SomeStruct {
                type Output = ::ffi_11::c_int;
                #[inline(always)]
                fn index(&self, index: &'key crate::IndexKey) -> &Self::Output {
                    ::operator::CcIndex::cc_index(self, index)
                }
            }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            impl<'key> ::core::ops::IndexMut<&'key crate::IndexKey> for SomeStruct {
                #[inline(always)]
                fn index_mut(&mut self, index: &'key crate::IndexKey) -> &mut Self::Output {
                    ::operator::CcIndexMut::cc_index_mut(::core::pin::Pin::new(self), index)
                }
            }
        }
    );
    Ok(())
}

/// Verifies that generic lifetime parameters from the index parameter type as well as the container
/// lifetime `'ctnr` are properly generated (`impl<'key, 'ctnr> core::ops::Index... for Pin<&'ctnr
/// mut SomeStruct>`) when implementing `Index` and `IndexMut` for pinned (`!Unpin`) types.
#[gtest]
fn test_impl_index_and_index_mut_with_lifetimes_pin() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_assumed_lifetimes_cc(
        r#"
        struct IndexKey final { int i; };
        struct SomeStruct final {
            ~SomeStruct(); // non-trivial destructor makes it !Unpin
            inline const int& operator[](const IndexKey& key) const {
                return items[key.i];
            }
            inline int& operator[](const IndexKey& key) {
                return items[key.i];
            }
            int items[10];
        };"#,
    )?
    .rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            impl<'key, 'ctnr> ::core::ops::Index<&'key crate::IndexKey> for ::core::pin::Pin<&'ctnr mut SomeStruct> {
                type Output = ::ffi_11::c_int;
                #[inline(always)]
                fn index(&self, index: &'key crate::IndexKey) -> &Self::Output {
                    ::operator::CcIndex::cc_index(self.as_ref().get_ref(), index)
                }
            }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            impl<'key, 'ctnr> ::core::ops::IndexMut<&'key crate::IndexKey> for ::core::pin::Pin<&'ctnr mut SomeStruct> {
                #[inline(always)]
                fn index_mut(&mut self, index: &'key crate::IndexKey) -> &mut Self::Output {
                    ::operator::CcIndexMut::cc_index_mut(self.as_mut(), index)
                }
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_impl_eq_for_member_function() -> Result<()> {
    let BindingsTokens { rs_api, rs_api_impl } =
        generate_bindings_tokens_from_assumed_lifetimes_cc(
            r#"
        struct SomeStruct final {
            inline bool operator==(const SomeStruct& other) const {
                return i == other.i;
            }
            int i;
        };"#,
        )?;
    assert_rs_matches!(
        rs_api,
        quote! {
            impl PartialEq for SomeStruct {
                #[inline(always)]
                fn eq<'__this, 'other>(&'__this self, other: &'other Self) -> bool {
                    unsafe { crate::detail::...(self, other) }
                }
            }
        }
    );
    assert_cc_matches!(
        rs_api_impl,
        quote! {
            extern "C" bool ...(struct SomeStruct const * __this, struct SomeStruct const * other) {
                return __this->operator==(*other);
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_impl_eq_for_free_function() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_assumed_lifetimes_cc(
        r#"
        namespace ns {
            struct SomeStruct final { int i; };
        }
        bool operator==(const ns::SomeStruct& lhs, const ns::SomeStruct& rhs) {
            return lhs.i == rhs.i;
        }
        "#,
    )?
    .rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            impl PartialEq for crate::ns::SomeStruct {
                #[inline(always)]
                fn eq<'lhs, 'rhs>(&'lhs self, rhs: &'rhs Self) -> bool {
                    unsafe { crate::detail::...(self, rhs) }
                }
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_impl_eq_for_free_function_with_lifetime_params() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_assumed_lifetimes_cc(
        r#"
        namespace ns {
            struct LIFETIME_PARAMS("a") SomeView final { const char* data; };
        }
        bool operator==(ns::SomeView lhs, ns::SomeView rhs) {
            return lhs.data == rhs.data;
        }
        "#,
    )?
    .rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            impl<'a, 'rhs> PartialEq<crate::ns::SomeView<'rhs>> for crate::ns::SomeView<'a> {
                #[inline(always)]
                fn eq<'lhs>(&self, rhs: &crate::ns::SomeView<'rhs>) -> bool {
                    let __crubit_cloned_arg_0 = ::core::clone::Clone::clone(self);
                    let __crubit_cloned_arg_1 = ::core::clone::Clone::clone(rhs);
                    unsafe {
                        crate::detail::...(
                            ::core::mem::MaybeUninit::new(__crubit_cloned_arg_0).as_mut_ptr(),
                            ::core::mem::MaybeUninit::new(__crubit_cloned_arg_1).as_mut_ptr()
                        )
                    }
                }
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_impl_eq_ne_for_member_function() -> Result<()> {
    let BindingsTokens { rs_api, rs_api_impl } =
        generate_bindings_tokens_from_assumed_lifetimes_cc(
            r#"
        struct SomeStruct final {
            inline bool operator==(const SomeStruct& other) const {
                return i == other.i;
            }
            inline bool operator!=(const SomeStruct& other) const {
                return i != other.i;
            }
            int i;
        };"#,
        )?;
    assert_rs_matches!(
        rs_api,
        quote! {
            impl PartialEq for SomeStruct {
                #[inline(always)]
                fn eq<'__this, 'other>(&'__this self, other: &'other Self) -> bool {
                    unsafe { crate::detail::...(self, other) }
                }
            }
        }
    );
    assert_cc_matches!(
        rs_api_impl,
        quote! {
            extern "C" bool ...(struct SomeStruct const * __this, struct SomeStruct const * other) {
                return __this->operator==(*other);
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_impl_eq_ne_for_free_function() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_assumed_lifetimes_cc(
        r#"
        namespace ns {
            struct SomeStruct final { int i; };
        }
        bool operator==(const ns::SomeStruct& lhs, const ns::SomeStruct& rhs) {
            return lhs.i == rhs.i;
        }
        bool operator!=(const ns::SomeStruct& lhs, const ns::SomeStruct& rhs) {
            return lhs.i != rhs.i;
        }
        "#,
    )?
    .rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            impl PartialEq for crate::ns::SomeStruct {
                #[inline(always)]
                fn eq<'lhs, 'rhs>(&'lhs self, rhs: &'rhs Self) -> bool {
                    unsafe { crate::detail::...(self, rhs) }
                }

            }
        }
    );
    Ok(())
}

/// `operator!=` should see `operator==`, even when the names of their parameters (and therefore
/// the names of their lifetimes) differ. Otherwise both would implement `PartialEq::eq`, and
/// neither would be bound.
#[gtest]
fn test_impl_eq_ne_with_differently_named_params() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_assumed_lifetimes_cc(
        r#"
        struct SomeStruct final {
            bool operator==(const SomeStruct& other) const;
            int i;
        };
        bool operator!=(const SomeStruct& lhs, const SomeStruct& rhs);
        "#,
    )?
    .rs_api;
    assert_rs_matches!(rs_api, quote! { impl PartialEq for SomeStruct });
    assert_rs_not_matches!(rs_api, quote! { !crate::detail::... });
    Ok(())
}

#[gtest]
fn test_impl_ne_for_member_function() -> Result<()> {
    let BindingsTokens { rs_api, rs_api_impl } =
        generate_bindings_tokens_from_assumed_lifetimes_cc(
            r#"
        struct SomeStruct final {
            inline bool operator!=(const SomeStruct& other) const {
                return i != other.i;
            }
            int i;
        };"#,
        )?;
    assert_rs_matches!(
        rs_api,
        quote! {
            impl PartialEq for SomeStruct {
                #[inline(always)]
                fn eq<'__this, 'other>(&'__this self, other: &'other Self) -> bool {
                    unsafe { !crate::detail::...(self, other) }
                }
            }
        }
    );
    assert_cc_matches!(
        rs_api_impl,
        quote! {
            extern "C" bool ...(struct SomeStruct const * __this, struct SomeStruct const * other) {
                return __this->operator!=(*other);
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_impl_ne_for_free_function() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_assumed_lifetimes_cc(
        r#"
        namespace ns {
            struct SomeStruct final { int i; };
        }
        bool operator!=(const ns::SomeStruct& lhs, const ns::SomeStruct& rhs) {
            return lhs.i != rhs.i;
        }
        "#,
    )?
    .rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            impl PartialEq for crate::ns::SomeStruct {
                #[inline(always)]
                fn eq<'lhs, 'rhs>(&'lhs self, rhs: &'rhs Self) -> bool {
                    unsafe { !crate::detail::...(self, rhs) }
                }
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_impl_eq_for_free_function_different_types() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_assumed_lifetimes_cc(
        r#"
        struct SomeStruct final { int i; };
        struct SomeOtherStruct final { int i; };
        bool operator==(const SomeStruct& lhs, const SomeOtherStruct& rhs) {
            return lhs.i == rhs.i;
        }"#,
    )?
    .rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            impl PartialEq<crate::SomeOtherStruct> for crate::SomeStruct {
                #[inline(always)]
                fn eq<'lhs, 'rhs>(&'lhs self, rhs: &'rhs crate::SomeOtherStruct) -> bool {
                    unsafe { crate::detail::...(self, rhs) }
                }
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_impl_eq_for_free_function_by_value() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"
        struct SomeStruct final { int i; };
        bool operator==(SomeStruct lhs, SomeStruct rhs) {
            return lhs.i == rhs.i;
        }"#,
    )?
    .rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            impl PartialEq for crate::SomeStruct {
                #[inline(always)]
                fn eq(&self, rhs: &Self) -> bool {
                    let __crubit_cloned_arg_0 = ::core::clone::Clone::clone(self);
                    let __crubit_cloned_arg_1 = ::core::clone::Clone::clone(rhs);
                    unsafe {
                        crate::detail::...(
                            ::core::mem::MaybeUninit::new(__crubit_cloned_arg_0).as_mut_ptr(),
                            ::core::mem::MaybeUninit::new(__crubit_cloned_arg_1).as_mut_ptr()
                        )
                    }
                }
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_impl_ne_for_free_function_different_types() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_assumed_lifetimes_cc(
        r#"
        struct SomeStruct final { int i; };
        struct SomeOtherStruct final { int i; };
        bool operator!=(const SomeStruct& lhs, const SomeOtherStruct& rhs) {
            return lhs.i != rhs.i;
        }"#,
    )?
    .rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            impl PartialEq<crate::SomeOtherStruct> for crate::SomeStruct {
                #[inline(always)]
                fn eq<'lhs, 'rhs>(&'lhs self, rhs: &'rhs crate::SomeOtherStruct) -> bool {
                    unsafe { !crate::detail::...(self, rhs) }
                }
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_impl_ne_for_free_function_by_value() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"
        struct SomeStruct final { int i; };
        bool operator!=(SomeStruct lhs, SomeStruct rhs) {
            return lhs.i != rhs.i;
        }"#,
    )?
    .rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            impl PartialEq for crate::SomeStruct {
                #[inline(always)]
                fn eq(&self, rhs: &Self) -> bool {
                    let __crubit_cloned_arg_0 = ::core::clone::Clone::clone(self);
                    let __crubit_cloned_arg_1 = ::core::clone::Clone::clone(rhs);
                    unsafe {
                        !crate::detail::...(
                            ::core::mem::MaybeUninit::new(__crubit_cloned_arg_0).as_mut_ptr(),
                            ::core::mem::MaybeUninit::new(__crubit_cloned_arg_1).as_mut_ptr()
                        )
                    }
                }
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_impl_eq_ne_for_free_function_different_types() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"#pragma clang lifetime_elision
        struct SomeStruct final { int i; };
        struct SomeOtherStruct final { int i; };
        bool operator==(const SomeStruct& lhs, const SomeOtherStruct& rhs) {
            return lhs.i == rhs.i;
        }
        bool operator!=(const SomeStruct& lhs, const SomeOtherStruct& rhs) {
            return lhs.i != rhs.i;
        }"#,
    )?
    .rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            impl PartialEq<crate::SomeOtherStruct> for crate::SomeStruct {
                #[inline(always)]
                fn eq<'a, 'b>(&'a self, rhs: &'b crate::SomeOtherStruct) -> bool {
                    unsafe { crate::detail::...(self, rhs) }
                }
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_impl_eq_ne_for_free_function_by_value() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"
        struct SomeStruct final { int i; };
        bool operator==(SomeStruct lhs, SomeStruct rhs) {
            return lhs.i == rhs.i;
        }
        bool operator!=(SomeStruct lhs, SomeStruct rhs) {
            return lhs.i != rhs.i;
        }"#,
    )?
    .rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            impl PartialEq for crate::SomeStruct {
                #[inline(always)]
                fn eq(&self, rhs: &Self) -> bool {
                    let __crubit_cloned_arg_0 = ::core::clone::Clone::clone(self);
                    let __crubit_cloned_arg_1 = ::core::clone::Clone::clone(rhs);
                    unsafe {
                        crate::detail::...(
                            ::core::mem::MaybeUninit::new(__crubit_cloned_arg_0).as_mut_ptr(),
                            ::core::mem::MaybeUninit::new(__crubit_cloned_arg_1).as_mut_ptr()
                        )
                    }
                }
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_impl_lt_for_member_function() -> Result<()> {
    let BindingsTokens { rs_api, rs_api_impl } = generate_bindings_tokens_from_cc(
        r#"#pragma clang lifetime_elision
        struct SomeStruct final {
            inline bool operator==(const SomeStruct& other) const {
                return i == other.i;
            }
            inline bool operator<(const SomeStruct& other) const {
                return i < other.i;
            }
            int i;
        };"#,
    )?;
    assert_rs_matches!(
        rs_api,
        quote! {
            impl PartialOrd for SomeStruct {
                #[inline(always)]
                fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
                    if self == other {
                        return Some(core::cmp::Ordering::Equal);
                    }
                    if self < other {
                        return Some(core::cmp::Ordering::Less);
                    }
                    if other < self {
                        return Some(core::cmp::Ordering::Greater);
                    }
                    None
                }
                #[inline(always)]
                fn lt<'a, 'b>(&'a self, other: &'b Self) -> bool {
                    unsafe { crate::detail::...(self, other) }
                }
            }
        }
    );
    assert_cc_matches!(
        rs_api_impl,
        quote! {
            extern "C" bool ...(struct SomeStruct const * __this, struct SomeStruct const * other) {
                return __this->operator<(*other);
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_impl_lt_for_free_function() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"#pragma clang lifetime_elision
        struct SomeStruct final {
            inline bool operator==(const SomeStruct& other) const {
                return i == other.i;
            }
            int i;
        };
        bool operator<(const SomeStruct& lhs, const SomeStruct& rhs) {
            return lhs.i < rhs.i;
        }"#,
    )?
    .rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            impl PartialOrd for crate::SomeStruct {
                #[inline(always)]
                fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
                    if self == other {
                        return Some(core::cmp::Ordering::Equal);
                    }
                    if self < other {
                        return Some(core::cmp::Ordering::Less);
                    }
                    if other < self {
                        return Some(core::cmp::Ordering::Greater);
                    }
                    None
                }
                #[inline(always)]
                fn lt<'a, 'b>(&'a self, rhs: &'b Self) -> bool {
                    unsafe { crate::detail::...(self, rhs) }
                }
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_impl_lt_for_free_function_by_value() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"
        struct SomeStruct final { int i; };
        bool operator==(SomeStruct lhs, SomeStruct rhs) {
            return lhs.i == rhs.i;
        }
        bool operator<(SomeStruct lhs, SomeStruct rhs) {
            return lhs.i < rhs.i;
        }"#,
    )?
    .rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            impl PartialOrd for crate::SomeStruct {
                #[inline(always)]
                fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
                    if self == other {
                        return Some(core::cmp::Ordering::Equal);
                    }
                    if self < other {
                        return Some(core::cmp::Ordering::Less);
                    }
                    if other < self {
                        return Some(core::cmp::Ordering::Greater);
                    }
                    None
                }
                #[inline(always)]
                fn lt(& self, rhs: &Self) -> bool {
                    let __crubit_cloned_arg_0 = ::core::clone::Clone::clone(self);
                    let __crubit_cloned_arg_1 = ::core::clone::Clone::clone(rhs);
                    unsafe {
                        crate::detail::...(
                            ::core::mem::MaybeUninit::new(__crubit_cloned_arg_0).as_mut_ptr(),
                            ::core::mem::MaybeUninit::new(__crubit_cloned_arg_1).as_mut_ptr()
                        )
                    }
                }
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_assign() -> Result<()> {
    let BindingsTokens { rs_api, .. } = generate_bindings_tokens_from_cc(
        r#"
        #pragma clang lifetime_elision
        struct SomeStruct {
            ~SomeStruct();
            SomeStruct& operator=(const SomeStruct& other);
        };"#,
    )?;
    assert_rs_matches!(
        rs_api,
        quote! {
            impl<'b> ::ctor::Assign<&'b Self> for SomeStruct {
                #[inline(always)]
                fn assign<'a>(self: ::core::pin::Pin<&'a mut Self>, other: &'b Self) {
                    unsafe {
                        crate::detail::...(self, other);
                    }
                }
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_assign_nonreference_other() -> Result<()> {
    let BindingsTokens { rs_api, .. } = generate_bindings_tokens_from_cc(
        r#"
        #pragma clang lifetime_elision
        struct SomeStruct {
            ~SomeStruct();
            SomeStruct& operator=(int other);
        };"#,
    )?;
    assert_rs_matches!(
        rs_api,
        quote! {
            impl<'b> ::ctor::Assign<&'b Self> for SomeStruct {
                #[inline(always)]
                fn assign<'a>(self: ::core::pin::Pin<&'a mut Self>, __param_0: &'b Self) {
                    unsafe {
                        crate::detail::...(self, __param_0);
                    }
                }
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_assign_nonreference_return() -> Result<()> {
    let BindingsTokens { rs_api, .. } = generate_bindings_tokens_from_cc(
        r#"
        #pragma clang lifetime_elision
        struct SomeStruct {
            ~SomeStruct();
            int operator=(const SomeStruct& other);
        };"#,
    )?;
    assert_rs_matches!(
        rs_api,
        quote! {
            impl<'b> ::ctor::Assign<&'b Self> for SomeStruct {
                #[inline(always)]
                fn assign<'a>(self: ::core::pin::Pin<&'a mut Self>, other: &'b Self) {
                    unsafe {
                        crate::detail::...(self, other);
                    }
                }
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_impl_eq_non_const_member_function() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"
        struct SomeStruct final {
            bool operator==(const SomeStruct& other) /* no `const` here */;
        };"#,
    )?
    .rs_api;
    expect_that!(
        rs_api.to_string(),
        contains_substring("Expected first operator== param reference to be immutable"),
    );
    Ok(())
}

#[gtest]
fn test_impl_lt_different_operands() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"
        struct SomeStruct1 final {
            int i;
        };
        struct SomeStruct2 final {
            inline bool operator==(const SomeStruct1& other) const {
                return i == other.i;
            }
            inline bool operator<(const SomeStruct1& other) const {
                return i < other.i;
            };
            int i;
        };"#,
    )?
    .rs_api;
    assert_rs_not_matches!(rs_api, quote! {impl PartialOrd});
    Ok(())
}

#[gtest]
fn test_impl_lt_non_const_member_function() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"
        struct SomeStruct final {
            inline bool operator==(const SomeStruct& other) const {
                return i == other.i;
            }
            int i;
            bool operator<(const SomeStruct& other) /* no `const` here */;
        };"#,
    )?
    .rs_api;
    expect_that!(
        rs_api.to_string(),
        contains_substring("Expected first operator< param reference to be immutable")
    );
    Ok(())
}

#[gtest]
fn test_impl_lt_rhs_by_value() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"
        struct SomeStruct final {
            inline bool operator==(SomeStruct other) const {
                return i == other.i;
            }
            int i;
            bool operator<(SomeStruct other) const;
        };"#,
    )?
    .rs_api;
    expect_that!(rs_api.to_string(), not(contains_substring("error")));
    Ok(())
}

#[gtest]
fn test_impl_lt_missing_eq_impl() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"
        struct SomeStruct final {
            inline bool operator<(const SomeStruct& other) const {
                return i < other.i;
            }
            int i;
        };"#,
    )?
    .rs_api;
    expect_that!(rs_api.to_string(), contains_substring("operator< where operator== is missing"),);
    Ok(())
}

/// When `operator==` fails to bind (for example, because its return type is `int` rather than
/// `bool`, producing an uncallable `PartialEq` impl with an unsatisfied `BindingFailedFor_...`
/// bound), `PartialOrd` must not be implemented for `operator<`.
#[gtest]
fn test_impl_lt_when_eq_has_invalid_return_type() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"
        struct SomeStruct final {
            inline int operator==(const SomeStruct& other) const {
                return i == other.i;
            }
            inline int operator!=(const SomeStruct& other) const {
                return i != other.i;
            }
            inline bool operator<(const SomeStruct& other) const {
                return i < other.i;
            }
            int i;
        };"#,
    )?
    .rs_api;
    assert_rs_not_matches!(rs_api, quote! { impl PartialOrd });
    let rs_api_str = rs_api.to_string();
    expect_that!(
        rs_api_str,
        contains_substring(
            "comparison operator return type must be `bool`, found: ::ffi_11::c_int"
        )
    );
    expect_that!(rs_api_str, contains_substring("operator< where operator== is missing"));
    expect_that!(
        rs_api_str,
        not(contains_substring("Cannot generate bindings for overloaded function"))
    );
    Ok(())
}

#[gtest]
fn test_impl_gt_for_member_function() -> Result<()> {
    let BindingsTokens { rs_api, rs_api_impl } = generate_bindings_tokens_from_cc(
        r#"#pragma clang lifetime_elision
        struct SomeStruct final {
            inline bool operator==(const SomeStruct& other) const {
                return i == other.i;
            }
            inline bool operator>(const SomeStruct& other) const {
                return i > other.i;
            }
            int i;
        };"#,
    )?;
    assert_rs_matches!(
        rs_api,
        quote! {
            impl PartialOrd for SomeStruct {
                #[inline(always)]
                fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
                    if self == other {
                        return Some(core::cmp::Ordering::Equal);
                    }
                    if self > other {
                        return Some(core::cmp::Ordering::Greater);
                    }
                    if other > self {
                        return Some(core::cmp::Ordering::Less);
                    }
                    None
                }
                #[inline(always)]
                fn gt<'a, 'b>(&'a self, other: &'b Self) -> bool {
                    unsafe { crate::detail::...(self, other) }
                }
            }
        }
    );
    assert_cc_matches!(
        rs_api_impl,
        quote! {
            extern "C" bool ...(struct SomeStruct const * __this, struct SomeStruct const * other) {
                return __this->operator>(*other);
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_impl_le_for_free_function() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"#pragma clang lifetime_elision
        struct SomeStruct final {
            inline bool operator==(const SomeStruct& other) const {
                return i == other.i;
            }
            int i;
        };
        bool operator<=(const SomeStruct& lhs, const SomeStruct& rhs) {
            return lhs.i <= rhs.i;
        }"#,
    )?
    .rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            impl PartialOrd for crate::SomeStruct {
                #[inline(always)]
                fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
                    if self == other {
                        return Some(core::cmp::Ordering::Equal);
                    }
                    if self <= other {
                        return Some(core::cmp::Ordering::Less);
                    }
                    if other <= self {
                        return Some(core::cmp::Ordering::Greater);
                    }
                    None
                }
                #[inline(always)]
                fn le<'a, 'b>(&'a self, rhs: &'b Self) -> bool {
                    unsafe { crate::detail::...(self, rhs) }
                }
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_impl_ge_for_member_function() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"#pragma clang lifetime_elision
        struct SomeStruct final {
            inline bool operator==(const SomeStruct& other) const {
                return i == other.i;
            }
            inline bool operator>=(const SomeStruct& other) const {
                return i >= other.i;
            }
            int i;
        };"#,
    )?
    .rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            impl PartialOrd for SomeStruct {
                #[inline(always)]
                fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
                    if self == other {
                        return Some(core::cmp::Ordering::Equal);
                    }
                    if self >= other {
                        return Some(core::cmp::Ordering::Greater);
                    }
                    if other >= self {
                        return Some(core::cmp::Ordering::Less);
                    }
                    None
                }
                #[inline(always)]
                fn ge<'a, 'b>(&'a self, other: &'b Self) -> bool {
                    unsafe { crate::detail::...(self, other) }
                }
            }
        }
    );
    Ok(())
}

/// When a type overloads all relational operators, only `operator<` is bound; the others are
/// served by the default `PartialOrd` methods rather than producing conflicting impls or
/// "unsupported operator" errors.
#[gtest]
fn test_impl_all_relational_operators_only_binds_lt() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"#pragma clang lifetime_elision
        struct SomeStruct final {
            inline bool operator==(const SomeStruct& other) const {
                return i == other.i;
            }
            inline bool operator<(const SomeStruct& other) const {
                return i < other.i;
            }
            inline bool operator>(const SomeStruct& other) const {
                return i > other.i;
            }
            inline bool operator<=(const SomeStruct& other) const {
                return i <= other.i;
            }
            inline bool operator>=(const SomeStruct& other) const {
                return i >= other.i;
            }
            int i;
        };"#,
    )?
    .rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            impl PartialOrd for SomeStruct {
                #[inline(always)]
                fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
                    ...
                }
                #[inline(always)]
                fn lt<'a, 'b>(&'a self, other: &'b Self) -> bool {
                    unsafe { crate::detail::...(self, other) }
                }
            }
        }
    );
    assert_rs_not_matches!(rs_api, quote! { fn gt });
    assert_rs_not_matches!(rs_api, quote! { fn le });
    assert_rs_not_matches!(rs_api, quote! { fn ge });
    let rs_api_str = rs_api.to_string();
    expect_that!(rs_api_str, not(contains_substring("not supported")));
    expect_that!(
        rs_api_str,
        contains_substring(
            "Bindings for operator> were omitted because PartialOrd is already implemented via operator<"
        )
    );
    expect_that!(
        rs_api_str,
        contains_substring(
            "Bindings for operator<= were omitted because PartialOrd is already implemented via operator<"
        )
    );
    expect_that!(
        rs_api_str,
        contains_substring(
            "Bindings for operator>= were omitted because PartialOrd is already implemented via operator<"
        )
    );
    Ok(())
}

/// A minimal stand-in for `<compare>`, which is not available in these tests.
const FAKE_COMPARE_HEADER: &str = r#"
    namespace std {
    struct strong_ordering { signed char value; };
    struct weak_ordering { signed char value; };
    }  // namespace std
"#;

/// Generates bindings for a struct whose `operator<=>` returns `ordering_type` (e.g.
/// `std::strong_ordering`, or `StrongOrderingAlias`).
fn generate_spaceship_operator_bindings(ordering_type: &str) -> Result<BindingsTokens> {
    let proto = ir_proto_from_cc(&format!(
        r#"#pragma clang lifetime_elision
        {FAKE_COMPARE_HEADER}
        using StrongOrderingAlias = std::strong_ordering;
        using WeakOrderingAlias = std::weak_ordering;
        struct SomeStruct final {{
            bool operator==(const SomeStruct& other) const;
            {ordering_type} operator<=>(const SomeStruct& other) const;
            int i;
        }};"#
    ))?;
    let ir = make_test_ir(&proto)?;
    generate_bindings_tokens_for_test(ir)
}

/// `operator<=>` returning `std::strong_ordering` also implements `Eq` and `Ord`.
#[gtest]
fn test_impl_spaceship_operator_strong_ordering_implements_eq_and_ord() -> Result<()> {
    let rs_api = generate_spaceship_operator_bindings("std::strong_ordering")?.rs_api;
    assert_rs_matches!(rs_api, quote! { impl PartialOrd for SomeStruct });
    assert_rs_matches!(rs_api, quote! { impl Eq for SomeStruct {} });
    assert_rs_matches!(
        rs_api,
        quote! {
            impl Ord for SomeStruct {
                #[inline(always)]
                fn cmp(&self, other: &Self) -> core::cmp::Ordering {
                    match self.partial_cmp(other) {
                        Some(ordering) => ordering,
                        None => unreachable!(...),
                    }
                }
            }
        }
    );
    Ok(())
}

/// An alias of `std::strong_ordering` also implements `Eq` and `Ord`.
#[gtest]
fn test_impl_spaceship_operator_strong_ordering_alias_implements_eq_and_ord() -> Result<()> {
    let rs_api = generate_spaceship_operator_bindings("StrongOrderingAlias")?.rs_api;
    assert_rs_matches!(rs_api, quote! { impl PartialOrd for SomeStruct });
    assert_rs_matches!(rs_api, quote! { impl Eq for SomeStruct {} });
    assert_rs_matches!(rs_api, quote! { impl Ord for SomeStruct });
    Ok(())
}

/// `operator<=>` returning `std::weak_ordering` also implements `Eq` and `Ord`.
#[gtest]
fn test_impl_spaceship_operator_weak_ordering_implements_eq_and_ord() -> Result<()> {
    let rs_api = generate_spaceship_operator_bindings("std::weak_ordering")?.rs_api;
    assert_rs_matches!(rs_api, quote! { impl PartialOrd for SomeStruct });
    assert_rs_matches!(rs_api, quote! { impl Eq for SomeStruct {} });
    assert_rs_matches!(
        rs_api,
        quote! {
            impl Ord for SomeStruct {
                #[inline(always)]
                fn cmp(&self, other: &Self) -> core::cmp::Ordering {
                    match self.partial_cmp(other) {
                        Some(ordering) => ordering,
                        None => unreachable!(...),
                    }
                }
            }
        }
    );
    Ok(())
}

/// An alias of `std::weak_ordering` also implements `Eq` and `Ord`.
#[gtest]
fn test_impl_spaceship_operator_weak_ordering_alias_implements_eq_and_ord() -> Result<()> {
    let rs_api = generate_spaceship_operator_bindings("WeakOrderingAlias")?.rs_api;
    assert_rs_matches!(rs_api, quote! { impl PartialOrd for SomeStruct });
    assert_rs_matches!(rs_api, quote! { impl Eq for SomeStruct {} });
    assert_rs_matches!(rs_api, quote! { impl Ord for SomeStruct });
    Ok(())
}

#[gtest]
fn test_impl_spaceship_operator() -> Result<()> {
    let proto = ir_proto_from_cc(&format!(
        r#"#pragma clang lifetime_elision
        {FAKE_COMPARE_HEADER}
        struct SomeStruct final {{
            bool operator==(const SomeStruct& other) const;
            std::strong_ordering operator<=>(const SomeStruct& other) const;
            int i;
        }};"#
    ))?;

    let ir = make_test_ir(&proto)?;
    let BindingsTokens { rs_api, rs_api_impl } = generate_bindings_tokens_for_test(ir)?;
    assert_rs_matches!(
        rs_api,
        quote! {
            impl PartialOrd for SomeStruct {
                #[inline(always)]
                fn partial_cmp<'a, 'b>(&'a self, other: &'b Self) -> Option<core::cmp::Ordering> {
                    unsafe {
                        match crate::detail::...(self, other) {
                            -1 => Some(core::cmp::Ordering::Less),
                            0 => Some(core::cmp::Ordering::Equal),
                            1 => Some(core::cmp::Ordering::Greater),
                            _ => None,
                        }
                    }
                }
            }
        }
    );
    assert_rs_not_matches!(rs_api, quote! { fn lt });
    assert_cc_matches!(
        rs_api_impl,
        quote! {
            extern "C" signed char ...(struct SomeStruct const * __this, struct SomeStruct const * other) {
                return [](auto __crubit_ordering) -> signed char {
                    if (__crubit_ordering < 0) return -1;
                    if (__crubit_ordering == 0) return 0;
                    if (__crubit_ordering > 0) return 1;
                    return 2;
                }(__this->operator<=>(*other));
            }
        }
    );
    Ok(())
}

/// If the C++ importer captures the source text of `operator<=>` (e.g. for `carcinize`), then the
/// body of `operator<=>` is copied into `inline_cpp!`, instead of calling a thunk in `rs_api_impl`.
/// This code path generates both the C++ call and the Rust function body separately from the
/// thunk path (e.g. it doesn't use `generate_func_body`), so it needs separate coverage for the
/// encoding (in C++) and decoding (in Rust) of the comparison result.
#[gtest]
fn test_impl_spaceship_operator_with_inline_cpp() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc_with_inline_cpp(&format!(
        r#"{FAKE_COMPARE_HEADER}
        struct SomeStruct final {{
            bool operator==(const SomeStruct& other) const {{ return i == other.i; }}
            std::strong_ordering operator<=>(const SomeStruct& other) const {{
                return std::strong_ordering{{0}};
            }}
            int i;
        }};"#
    ))?
    .rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            match unsafe {
                (::inline_cpp_macro::inline_cpp! {
                    (struct SomeStruct const* __this, struct SomeStruct const* __other)
                        -> signed char {
                      auto&& other = *__other;
                      {
                        return [](auto __crubit_ordering) -> signed char {
                          if (__crubit_ordering < 0) return -1;
                          if (__crubit_ordering == 0) return 0;
                          if (__crubit_ordering > 0) return 1;
                          return 2;
                        }(([&]() { return std::strong_ordering{0}; })());
                      }
                    }
                })(...)
            } {
                -1 => Some(core::cmp::Ordering::Less),
                0 => Some(core::cmp::Ordering::Equal),
                1 => Some(core::cmp::Ordering::Greater),
                _ => None,
            }
        }
    );
    Ok(())
}

/// A renamed `operator<=>` is bound like any other function: it doesn't implement `PartialOrd`,
/// and its thunk doesn't encode the result.
#[gtest]
fn test_renamed_spaceship_operator() -> Result<()> {
    let proto = ir_proto_from_cc(&format!(
        r#"#pragma clang lifetime_elision
        {FAKE_COMPARE_HEADER}
        struct SomeStruct final {{
            bool operator==(const SomeStruct& other) const;
            [[clang::annotate("crubit_rust_name", "compare")]]
            std::strong_ordering operator<=>(const SomeStruct& other) const;
            int i;
        }};"#
    ))?;

    let ir = make_test_ir(&proto)?;
    let BindingsTokens { rs_api, rs_api_impl } = generate_bindings_tokens_for_test(ir)?;
    assert_rs_not_matches!(rs_api, quote! { impl PartialOrd });
    assert_rs_matches!(rs_api, quote! { pub fn compare });
    assert_cc_matches!(rs_api_impl, quote! { __this->operator<=>(*other) });
    assert_cc_not_matches!(rs_api_impl, quote! { __crubit_ordering });
    Ok(())
}

/// `operator<=>` is preferred over the relational operators.
#[gtest]
fn test_impl_spaceship_operator_preferred_over_lt() -> Result<()> {
    let proto = ir_proto_from_cc(&format!(
        r#"#pragma clang lifetime_elision
        {FAKE_COMPARE_HEADER}
        struct SomeStruct final {{
            bool operator==(const SomeStruct& other) const;
            std::strong_ordering operator<=>(const SomeStruct& other) const;
            bool operator<(const SomeStruct& other) const;
            int i;
        }};"#
    ))?;

    let ir = make_test_ir(&proto)?;
    let rs_api = generate_bindings_tokens_for_test(ir)?.rs_api;
    assert_rs_matches!(rs_api, quote! { impl PartialOrd for SomeStruct });
    assert_rs_not_matches!(rs_api, quote! { fn lt });
    expect_that!(
        rs_api.to_string(),
        contains_substring(
            "Bindings for operator< were omitted because PartialOrd is already implemented via operator<=>"
        )
    );
    Ok(())
}

/// A member `operator==` and a hidden friend `operator<=>`. With `assume_lifetimes`, their
/// lifetimes have different names: `'__this` and `'other` VS `'lhs` and `'rhs`.
const MEMBER_EQ_AND_FRIEND_SPACESHIP: &str = r#"
    struct SomeStruct final {
        bool operator==(const SomeStruct& other) const;
        friend std::strong_ordering operator<=>(const SomeStruct& lhs, const SomeStruct& rhs);
        int i;
    };"#;

/// On `supported` targets, `operator<=>` finds `operator==`, even when the names of their
/// parameters (and therefore the names of their lifetimes) differ (even without the now inert
/// `param_name_insensitive_operator_lookup` feature).
#[gtest]
fn test_impl_spaceship_operator_with_differently_named_params() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_assumed_lifetimes_cc(&format!(
        "{FAKE_COMPARE_HEADER}{MEMBER_EQ_AND_FRIEND_SPACESHIP}"
    ))?
    .rs_api;
    assert_rs_matches!(rs_api, quote! { impl PartialEq for SomeStruct });
    assert_rs_matches!(rs_api, quote! { impl PartialOrd for crate::SomeStruct });
    Ok(())
}

/// Without `supported`, `operator<=>` doesn't find `operator==` when the names of their parameters
/// differ.
#[gtest]
fn test_impl_spaceship_operator_with_differently_named_params_without_supported() -> Result<()> {
    let proto = multiplatform_ir_testing::ir_proto_from_assumed_lifetimes_cc(&format!(
        "{FAKE_COMPARE_HEADER}{MEMBER_EQ_AND_FRIEND_SPACESHIP}"
    ))?;
    let mut ir = make_test_ir_dependency(&proto, Some("assume_lifetimes"))?;
    let target = ir.current_target().clone();
    *ir.target_crubit_features_mut(&target) -= crubit_feature::CrubitFeature::Supported;
    let rs_api = generate_bindings_tokens_for_test(ir)?.rs_api;
    assert_rs_matches!(rs_api, quote! { impl PartialEq for SomeStruct });
    assert_rs_not_matches!(rs_api, quote! { impl PartialOrd });
    expect_that!(
        rs_api.to_string(),
        contains_substring("operator<=> where operator== is missing.")
    );
    Ok(())
}

/// `operator<` should see the `PartialOrd` impl from `operator<=>`, even when the names of their
/// parameters (and therefore the names of their lifetimes) differ.
#[gtest]
fn test_impl_spaceship_operator_preferred_over_lt_with_differently_named_params() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_assumed_lifetimes_cc(&format!(
        r#"{FAKE_COMPARE_HEADER}
            struct SomeStruct final {{
                bool operator==(const SomeStruct& other) const;
                std::strong_ordering operator<=>(const SomeStruct& other) const;
                friend bool operator<(const SomeStruct& lhs, const SomeStruct& rhs);
                int i;
            }};"#
    ))?
    .rs_api;
    assert_rs_matches!(rs_api, quote! { impl PartialOrd for SomeStruct });
    assert_rs_not_matches!(rs_api, quote! { fn lt });
    expect_that!(
        rs_api.to_string(),
        contains_substring(
            "Bindings for operator< were omitted because PartialOrd is already implemented via operator<=>"
        )
    );
    Ok(())
}

/// `operator<=>` is only bound if it returns a comparison category type.
#[gtest]
fn test_impl_spaceship_operator_returning_int() -> Result<()> {
    let proto = ir_proto_from_cc(
        r#"#pragma clang lifetime_elision
        struct SomeStruct final {
            bool operator==(const SomeStruct& other) const;
            int operator<=>(const SomeStruct& other) const;
            int i;
        };"#,
    )?;

    let ir = make_test_ir(&proto)?;
    let rs_api = generate_bindings_tokens_for_test(ir)?.rs_api;
    assert_rs_not_matches!(rs_api, quote! { impl PartialOrd });
    expect_that!(
        rs_api.to_string(),
        contains_substring(
            "operator<=> is only supported if it returns std::strong_ordering, std::weak_ordering, or std::partial_ordering"
        )
    );
    Ok(())
}

/// Unlike the relational operators, `operator<=>` may compare different types:
/// `operator<=>(const SomeStruct&, const Other&)` implements `PartialOrd<Other>` for `SomeStruct`,
/// alongside the `PartialEq<Other>` from the matching `operator==`.
#[gtest]
fn test_impl_spaceship_operator_with_rhs_of_different_type() -> Result<()> {
    let proto = ir_proto_from_cc(&format!(
        r#"#pragma clang lifetime_elision
        {FAKE_COMPARE_HEADER}
        struct Other final {{ int i; }};
        struct SomeStruct final {{
            bool operator==(const Other& other) const;
            std::strong_ordering operator<=>(const Other& other) const;
            int i;
        }};"#
    ))?;

    let ir = make_test_ir(&proto)?;
    let BindingsTokens { rs_api, rs_api_impl } = generate_bindings_tokens_for_test(ir)?;
    assert_rs_matches!(rs_api, quote! { impl PartialEq<crate::Other> for SomeStruct });
    assert_rs_matches!(
        rs_api,
        quote! {
            impl PartialOrd<crate::Other> for SomeStruct {
                #[inline(always)]
                fn partial_cmp<'a, 'b>(&'a self, other: &'b crate::Other) -> Option<core::cmp::Ordering> {
                    unsafe {
                        match crate::detail::...(self, other) {
                            -1 => Some(core::cmp::Ordering::Less),
                            0 => Some(core::cmp::Ordering::Equal),
                            1 => Some(core::cmp::Ordering::Greater),
                            _ => None,
                        }
                    }
                }
            }
        }
    );
    assert_cc_matches!(
        rs_api_impl,
        quote! {
            extern "C" signed char ...(struct SomeStruct const * __this, struct Other const * other) {
                return [](auto __crubit_ordering) -> signed char {
                    ...
                }(__this->operator<=>(*other));
            }
        }
    );
    // Nothing is implemented for the reversed operands.
    assert_rs_not_matches!(rs_api, quote! { impl PartialOrd<crate::SomeStruct> for Other });
    assert_rs_not_matches!(rs_api, quote! { impl PartialOrd<SomeStruct> for crate::Other });
    Ok(())
}

/// A free `operator<=>` comparing different records, taking them by value (they are cloned into
/// the call, as for `operator==`).
#[gtest]
fn test_impl_spaceship_operator_free_function_with_records_of_different_types_by_value(
) -> Result<()> {
    let proto = ir_proto_from_cc(&format!(
        r#"#pragma clang lifetime_elision
        {FAKE_COMPARE_HEADER}
        struct Other final {{ int i; }};
        struct SomeStruct final {{ int i; }};
        bool operator==(SomeStruct lhs, Other rhs);
        std::strong_ordering operator<=>(SomeStruct lhs, Other rhs);"#
    ))?;

    let ir = make_test_ir(&proto)?;
    let rs_api = generate_bindings_tokens_for_test(ir)?.rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            impl PartialOrd<crate::Other> for crate::SomeStruct {
                #[inline(always)]
                fn partial_cmp(&self, rhs: &crate::Other) -> Option<core::cmp::Ordering> {
                    let __crubit_cloned_arg_0 = ::core::clone::Clone::clone(self);
                    let __crubit_cloned_arg_1 = ::core::clone::Clone::clone(rhs);
                    unsafe {
                        match crate::detail::...(
                            ::core::mem::MaybeUninit::new(__crubit_cloned_arg_0).as_mut_ptr(),
                            ::core::mem::MaybeUninit::new(__crubit_cloned_arg_1).as_mut_ptr()
                        ) {
                            -1 => Some(core::cmp::Ordering::Less),
                            0 => Some(core::cmp::Ordering::Equal),
                            1 => Some(core::cmp::Ordering::Greater),
                            _ => None,
                        }
                    }
                }
            }
        }
    );
    Ok(())
}

/// Generates bindings for `SomeStruct`, which declares `operator<=>(const Other&)`, together with
/// the given declarations (e.g. some `operator==`), and checks that `operator<=>` doesn't
/// implement `PartialOrd<Other>` for lack of `PartialEq<Other>`.
fn expect_spaceship_operator_with_rhs_of_different_type_missing_eq(
    declarations: &str,
) -> Result<BindingsTokens> {
    let proto = ir_proto_from_cc(&format!(
        r#"#pragma clang lifetime_elision
        {FAKE_COMPARE_HEADER}
        struct Other final {{ int i; }};
        struct SomeStruct final {{
            std::strong_ordering operator<=>(const Other& other) const;
            int i;
        }};
        {declarations}"#
    ))?;

    let ir = make_test_ir(&proto)?;
    let tokens = generate_bindings_tokens_for_test(ir)?;
    assert_rs_not_matches!(tokens.rs_api, quote! { impl PartialOrd });
    expect_that!(
        tokens.rs_api.to_string(),
        contains_substring("operator<=> where operator== is missing")
    );
    Ok(tokens)
}

/// `PartialOrd<Other>` requires `PartialEq<Other>`, so `operator<=>` alone doesn't implement it.
#[gtest]
fn test_impl_spaceship_operator_with_rhs_of_different_type_without_eq() -> Result<()> {
    let rs_api = expect_spaceship_operator_with_rhs_of_different_type_missing_eq("")?.rs_api;
    assert_rs_not_matches!(rs_api, quote! { impl PartialEq });
    Ok(())
}

/// An `operator==` comparing `SomeStruct` with itself doesn't provide `PartialEq<Other>`.
#[gtest]
fn test_impl_spaceship_operator_with_rhs_of_different_type_with_eq_for_self_only() -> Result<()> {
    let rs_api = expect_spaceship_operator_with_rhs_of_different_type_missing_eq(
        "bool operator==(const SomeStruct& lhs, const SomeStruct& rhs);",
    )?
    .rs_api;
    assert_rs_matches!(rs_api, quote! { impl PartialEq for crate::SomeStruct });
    Ok(())
}

/// An `operator==` comparing `SomeStruct` with yet another type doesn't provide
/// `PartialEq<Other>` either.
#[gtest]
fn test_impl_spaceship_operator_with_rhs_of_different_type_with_eq_for_another_type() -> Result<()>
{
    let rs_api = expect_spaceship_operator_with_rhs_of_different_type_missing_eq(
        r#"struct Third final { int i; };
        bool operator==(const SomeStruct& lhs, const Third& rhs);"#,
    )?
    .rs_api;
    assert_rs_matches!(rs_api, quote! { impl PartialEq<crate::Third> for crate::SomeStruct });
    Ok(())
}

/// An `operator==` with the operands reversed provides `PartialEq<SomeStruct>` for `Other`, not
/// `PartialEq<Other>` for `SomeStruct`.
#[gtest]
fn test_impl_spaceship_operator_with_rhs_of_different_type_with_reversed_eq_only() -> Result<()> {
    let rs_api = expect_spaceship_operator_with_rhs_of_different_type_missing_eq(
        "bool operator==(const Other& lhs, const SomeStruct& rhs);",
    )?
    .rs_api;
    assert_rs_matches!(rs_api, quote! { impl PartialEq<crate::SomeStruct> for crate::Other });
    Ok(())
}

/// The `operator==` that provides `PartialEq<Other>` must take the operands like `operator<=>`
/// does: here it takes them by value, while `operator<=>` takes them by const reference.
#[gtest]
fn test_impl_spaceship_operator_with_rhs_of_different_type_with_eq_by_value() -> Result<()> {
    let rs_api = expect_spaceship_operator_with_rhs_of_different_type_missing_eq(
        "bool operator==(SomeStruct lhs, Other rhs);",
    )?
    .rs_api;
    assert_rs_matches!(rs_api, quote! { impl PartialEq<crate::Other> for crate::SomeStruct });
    Ok(())
}

/// A `PartialEq<Other>` impl that comes from `operator!=` doesn't count: as for operands of the
/// same type, `PartialOrd` requires `operator==`.
#[gtest]
fn test_impl_spaceship_operator_with_rhs_of_different_type_with_ne_only() -> Result<()> {
    let rs_api = expect_spaceship_operator_with_rhs_of_different_type_missing_eq(
        "bool operator!=(const SomeStruct& lhs, const Other& rhs);",
    )?
    .rs_api;
    assert_rs_matches!(rs_api, quote! { impl PartialEq<crate::Other> for crate::SomeStruct });
    Ok(())
}

/// `Eq` and `Ord` only describe comparisons with `Self`, so an `operator<=>` comparing with a
/// different type doesn't implement them, even if it returns `std::strong_ordering`.
#[gtest]
fn test_impl_spaceship_operator_with_rhs_of_different_type_does_not_implement_eq_nor_ord(
) -> Result<()> {
    let rs_api = generate_comparison_bindings(
        r#"struct Other final { int i; };
        struct SomeStruct final {
            bool operator==(const Other& other) const;
            std::strong_ordering operator<=>(const Other& other) const;
            int i;
        };"#,
    )?
    .rs_api;
    assert_rs_matches!(rs_api, quote! { impl PartialOrd<crate::Other> for SomeStruct });
    assert_rs_not_matches!(rs_api, quote! { impl Eq });
    assert_rs_not_matches!(rs_api, quote! { impl Ord });
    Ok(())
}

/// Generates bindings for `declarations`, with lifetime elision and `FAKE_COMPARE_HEADER`.
fn generate_comparison_bindings(declarations: &str) -> Result<BindingsTokens> {
    let proto = ir_proto_from_cc(&format!(
        r#"#pragma clang lifetime_elision
        {FAKE_COMPARE_HEADER}
        {declarations}"#
    ))?;
    generate_bindings_tokens_for_test(make_test_ir(&proto)?)
}

/// `operator==` with a primitive right-hand side, taken by value, implements `PartialEq` for that
/// primitive. `PartialEq::eq` takes the right-hand side by reference, so it is dereferenced to call
/// the operator.
#[gtest]
fn test_impl_eq_with_primitive_rhs_by_value() -> Result<()> {
    let rs_api = generate_comparison_bindings(
        r#"struct SomeStruct final {
            bool operator==(int other) const;
            int i;
        };"#,
    )?
    .rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            impl PartialEq<::ffi_11::c_int> for SomeStruct {
                #[inline(always)]
                fn eq ... -> bool {
                    unsafe { crate::detail::...(self, *other) }
                }
            }
        }
    );
    assert_rs_matches!(rs_api, quote! { other: &::ffi_11::c_int });
    // Comparing with a primitive doesn't make `SomeStruct` comparable with itself.
    assert_rs_not_matches!(rs_api, quote! { impl PartialEq for SomeStruct });
    Ok(())
}

/// `operator==` with a primitive right-hand side taken by const reference passes the reference
/// through.
#[gtest]
fn test_impl_eq_with_primitive_rhs_by_const_ref() -> Result<()> {
    let rs_api = generate_comparison_bindings(
        r#"struct SomeStruct final { int i; };
        bool operator==(const SomeStruct& lhs, const int& rhs);"#,
    )?
    .rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            impl PartialEq<::ffi_11::c_int> for crate::SomeStruct {
                #[inline(always)]
                fn eq<'a, 'b>(&'a self, rhs: &'b ::ffi_11::c_int) -> bool {
                    unsafe { crate::detail::...(self, rhs) }
                }
            }
        }
    );
    Ok(())
}

/// As for records, `operator!=` alone implements `PartialEq::eq` by negating the result.
#[gtest]
fn test_impl_ne_with_primitive_rhs() -> Result<()> {
    let rs_api = generate_comparison_bindings(
        r#"struct SomeStruct final {
            bool operator!=(int other) const;
            int i;
        };"#,
    )?
    .rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            impl PartialEq<::ffi_11::c_int> for SomeStruct {
                #[inline(always)]
                fn eq ... -> bool {
                    unsafe { !crate::detail::...(self, *other) }
                }
            }
        }
    );
    Ok(())
}

/// As for records, if both `operator==` and `operator!=` are declared, only `operator==` is bound.
#[gtest]
fn test_impl_eq_and_ne_with_primitive_rhs() -> Result<()> {
    let rs_api = generate_comparison_bindings(
        r#"struct SomeStruct final {
            bool operator==(int other) const;
            bool operator!=(int other) const;
            int i;
        };"#,
    )?
    .rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            impl PartialEq<::ffi_11::c_int> for SomeStruct {
                #[inline(always)]
                fn eq ... -> bool {
                    unsafe { crate::detail::...(self, *other) }
                }
            }
        }
    );
    assert_rs_not_matches!(rs_api, quote! { !crate::detail:: });
    Ok(())
}

/// Each primitive right-hand side gets its own `PartialEq` impl, alongside the one for `Self`.
#[gtest]
fn test_impl_eq_with_several_primitive_rhs() -> Result<()> {
    let rs_api = generate_comparison_bindings(
        r#"struct SomeStruct final {
            bool operator==(const SomeStruct& other) const;
            bool operator==(float other) const;
            bool operator==(double other) const;
            bool operator==(bool other) const;
            bool operator==(char other) const;
            int i;
        };"#,
    )?
    .rs_api;
    assert_rs_matches!(rs_api, quote! { impl PartialEq for SomeStruct });
    assert_rs_matches!(rs_api, quote! { impl PartialEq<f32> for SomeStruct });
    assert_rs_matches!(rs_api, quote! { impl PartialEq<f64> for SomeStruct });
    assert_rs_matches!(rs_api, quote! { impl PartialEq<bool> for SomeStruct });
    assert_rs_matches!(rs_api, quote! { impl PartialEq<::ffi_11::c_char> for SomeStruct });
    Ok(())
}

/// A type alias of a primitive is named by its alias.
#[gtest]
fn test_impl_eq_with_primitive_alias_rhs() -> Result<()> {
    let rs_api = generate_comparison_bindings(
        r#"using Id = int;
        struct SomeStruct final {
            bool operator==(Id other) const;
            int i;
        };"#,
    )?
    .rs_api;
    assert_rs_matches!(rs_api, quote! { impl PartialEq<crate::Id> for SomeStruct });
    Ok(())
}

/// `operator==` with a primitive left-hand side implements `PartialEq<SomeStruct>` for the
/// primitive (which the orphan rules allow, since `SomeStruct` is local).
#[gtest]
fn test_impl_eq_with_primitive_lhs() -> Result<()> {
    let rs_api = generate_comparison_bindings(
        r#"struct SomeStruct final { int i; };
        bool operator==(int lhs, const SomeStruct& rhs);"#,
    )?
    .rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            impl PartialEq<crate::SomeStruct> for ::ffi_11::c_int {
                #[inline(always)]
                fn eq ... -> bool {
                    unsafe { crate::detail::...(*self, rhs) }
                }
            }
        }
    );
    Ok(())
}

/// As for records, a primitive right-hand side taken by mutable reference is an error.
#[gtest]
fn test_impl_eq_with_primitive_rhs_by_mutable_ref() -> Result<()> {
    let rs_api = generate_comparison_bindings(
        r#"struct SomeStruct final {
            bool operator==(int& other) const;
            int i;
        };"#,
    )?
    .rs_api;
    expect_that!(
        rs_api.to_string(),
        contains_substring("Expected second operator== param reference to be immutable")
    );
    Ok(())
}

/// Pointers aren't primitives: comparing with one isn't supported.
#[gtest]
fn test_impl_eq_with_pointer_rhs_is_not_bound() -> Result<()> {
    let rs_api = generate_comparison_bindings(
        r#"struct SomeStruct final {
            bool operator==(const int* other) const;
            int i;
        };"#,
    )?
    .rs_api;
    assert_rs_not_matches!(rs_api, quote! { impl PartialEq });
    Ok(())
}

/// `operator==` with a primitive right-hand side, called through `inline_cpp!`.
#[gtest]
fn test_impl_eq_with_primitive_rhs_with_inline_cpp() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc_with_inline_cpp(
        "struct SomeStruct final { \
             inline bool operator==(int other) const { return i == other; } \
             int i; \
         };",
    )?
    .rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            impl PartialEq<::ffi_11::c_int> for SomeStruct {
                #[inline(always)]
                fn eq ... -> bool {
                    unsafe {
                        (::inline_cpp_macro::inline_cpp! { ... })(...)
                    }
                }
            }
        }
    );
    assert_rs_matches!(rs_api, quote! { other: &::ffi_11::c_int });
    Ok(())
}

/// `operator<=>` with a primitive right-hand side implements `PartialOrd` for that primitive,
/// alongside the `PartialEq` from the matching `operator==`.
#[gtest]
fn test_impl_spaceship_operator_with_primitive_rhs() -> Result<()> {
    let BindingsTokens { rs_api, rs_api_impl } = generate_comparison_bindings(
        r#"struct SomeStruct final {
            bool operator==(int other) const;
            std::strong_ordering operator<=>(int other) const;
            int i;
        };"#,
    )?;
    assert_rs_matches!(rs_api, quote! { impl PartialEq<::ffi_11::c_int> for SomeStruct });
    assert_rs_matches!(
        rs_api,
        quote! {
            impl PartialOrd<::ffi_11::c_int> for SomeStruct {
                #[inline(always)]
                fn partial_cmp ... -> Option<core::cmp::Ordering> {
                    unsafe {
                        match crate::detail::...(self, *other) {
                            -1 => Some(core::cmp::Ordering::Less),
                            0 => Some(core::cmp::Ordering::Equal),
                            1 => Some(core::cmp::Ordering::Greater),
                            _ => None,
                        }
                    }
                }
            }
        }
    );
    assert_cc_matches!(
        rs_api_impl,
        quote! {
            extern "C" signed char ...(struct SomeStruct const * __this, int other) {
                return [](auto __crubit_ordering) -> signed char {
                    ...
                }(__this->operator<=>(other));
            }
        }
    );
    Ok(())
}

/// `PartialOrd<c_int>` requires `PartialEq<c_int>`, so `operator<=>` alone doesn't implement it.
#[gtest]
fn test_impl_spaceship_operator_with_primitive_rhs_without_eq() -> Result<()> {
    let rs_api = generate_comparison_bindings(
        r#"struct SomeStruct final {
            std::strong_ordering operator<=>(int other) const;
            int i;
        };"#,
    )?
    .rs_api;
    assert_rs_not_matches!(rs_api, quote! { impl PartialOrd });
    expect_that!(rs_api.to_string(), contains_substring("operator<=> where operator== is missing"));
    Ok(())
}

/// As for records, the `operator==` that provides `PartialEq<c_int>` must take the operands like
/// `operator<=>` does: here it takes the `int` by const reference, while `operator<=>` takes it by
/// value.
#[gtest]
fn test_impl_spaceship_operator_with_primitive_rhs_with_eq_by_const_ref() -> Result<()> {
    let rs_api = generate_comparison_bindings(
        r#"struct SomeStruct final {
            bool operator==(const int& other) const;
            std::strong_ordering operator<=>(int other) const;
            int i;
        };"#,
    )?
    .rs_api;
    assert_rs_matches!(rs_api, quote! { impl PartialEq<::ffi_11::c_int> for SomeStruct });
    assert_rs_not_matches!(rs_api, quote! { impl PartialOrd });
    expect_that!(rs_api.to_string(), contains_substring("operator<=> where operator== is missing"));
    Ok(())
}

/// `Eq` and `Ord` only describe comparisons with `Self`, so they aren't implemented for an
/// `operator<=>` comparing with a primitive, even if it returns `std::strong_ordering`.
#[gtest]
fn test_impl_spaceship_operator_with_primitive_rhs_does_not_implement_eq_nor_ord() -> Result<()> {
    let rs_api = generate_comparison_bindings(
        r#"struct SomeStruct final {
            bool operator==(int other) const;
            std::strong_ordering operator<=>(int other) const;
            int i;
        };"#,
    )?
    .rs_api;
    assert_rs_matches!(rs_api, quote! { impl PartialOrd<::ffi_11::c_int> for SomeStruct });
    assert_rs_not_matches!(rs_api, quote! { impl Eq });
    assert_rs_not_matches!(rs_api, quote! { impl Ord });
    Ok(())
}

/// `operator<=>` with a primitive left-hand side implements `PartialOrd<SomeStruct>` for the
/// primitive.
#[gtest]
fn test_impl_spaceship_operator_with_primitive_lhs() -> Result<()> {
    let rs_api = generate_comparison_bindings(
        r#"struct SomeStruct final { int i; };
        bool operator==(int lhs, const SomeStruct& rhs);
        std::strong_ordering operator<=>(int lhs, const SomeStruct& rhs);"#,
    )?
    .rs_api;
    assert_rs_matches!(rs_api, quote! { impl PartialEq<crate::SomeStruct> for ::ffi_11::c_int });
    assert_rs_matches!(
        rs_api,
        quote! {
            impl PartialOrd<crate::SomeStruct> for ::ffi_11::c_int {
                #[inline(always)]
                fn partial_cmp ... -> Option<core::cmp::Ordering> {
                    unsafe {
                        match crate::detail::...(*self, rhs) {
                            ...
                        }
                    }
                }
            }
        }
    );
    Ok(())
}

/// The relational operators don't support operands of different types yet, including primitives
/// (see `api_func_shape_for_operator_partial_ord`). `operator==` is still bound.
#[gtest]
fn test_impl_lt_with_primitive_rhs_is_not_bound() -> Result<()> {
    let rs_api = generate_comparison_bindings(
        r#"struct SomeStruct final {
            bool operator==(int other) const;
            bool operator<(int other) const;
            int i;
        };"#,
    )?
    .rs_api;
    assert_rs_matches!(rs_api, quote! { impl PartialEq<::ffi_11::c_int> for SomeStruct });
    assert_rs_not_matches!(rs_api, quote! { impl PartialOrd });
    expect_that!(
        rs_api.to_string(),
        contains_substring("operator< where lhs and rhs are not the same type")
    );
    Ok(())
}

/// Distinct C++ types can map to the same Rust type: `char16_t` is `u16`, and so is
/// `unsigned short` (as `::ffi_11::c_ushort`, `pub type c_ushort = u16;`); likewise `char32_t` and
/// `unsigned int` are both `u32`. Comparisons with them would implement the same trait twice, so,
/// as for conversion operators, they are ambiguous and omitted, while the comparison with `int` is
/// still bound.
#[gtest]
fn test_impl_eq_with_primitive_rhs_of_colliding_rust_types() -> Result<()> {
    let rs_api = generate_comparison_bindings(
        r#"struct SomeStruct final {
            bool operator==(char16_t other) const;
            bool operator==(unsigned short other) const;
            bool operator==(char32_t other) const;
            bool operator==(unsigned int other) const;
            bool operator==(int other) const;
            int i;
        };"#,
    )?
    .rs_api;
    assert_rs_matches!(rs_api, quote! { impl PartialEq<::ffi_11::c_int> for SomeStruct });
    assert_rs_not_matches!(rs_api, quote! { impl PartialEq<u16> });
    assert_rs_not_matches!(rs_api, quote! { impl PartialEq<::ffi_11::c_ushort> });
    assert_rs_not_matches!(rs_api, quote! { impl PartialEq<u32> });
    assert_rs_not_matches!(rs_api, quote! { impl PartialEq<::ffi_11::c_uint> });
    Ok(())
}

/// A member `operator==` and a hidden friend `operator<=>` with an `int` right-hand side. With
/// `assume_lifetimes`, the lifetimes of their `SomeStruct` parameters have different names:
/// `'__this` VS `'lhs`.
const MEMBER_EQ_AND_FRIEND_SPACESHIP_WITH_PRIMITIVE_RHS: &str = r#"
    struct SomeStruct final {
        bool operator==(int other) const;
        friend std::strong_ordering operator<=>(const SomeStruct& lhs, int rhs);
        int i;
    };"#;

/// As for records, on `supported` targets, `operator<=>` finds `operator==` even when the names
/// of their parameters differ (even without the now inert
/// `param_name_insensitive_operator_lookup` feature).
#[gtest]
fn test_impl_spaceship_operator_with_primitive_rhs_with_differently_named_params() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_assumed_lifetimes_cc(&format!(
        "{FAKE_COMPARE_HEADER}{MEMBER_EQ_AND_FRIEND_SPACESHIP_WITH_PRIMITIVE_RHS}"
    ))?
    .rs_api;
    assert_rs_matches!(rs_api, quote! { impl PartialEq<::ffi_11::c_int> for SomeStruct });
    assert_rs_matches!(rs_api, quote! { impl PartialOrd<::ffi_11::c_int> for crate::SomeStruct });
    Ok(())
}

/// As for records, without `supported`, `operator<=>` doesn't find `operator==` when the names of
/// their parameters differ.
#[gtest]
fn test_impl_spaceship_operator_with_primitive_rhs_with_differently_named_params_without_supported(
) -> Result<()> {
    let proto = multiplatform_ir_testing::ir_proto_from_assumed_lifetimes_cc(&format!(
        "{FAKE_COMPARE_HEADER}{MEMBER_EQ_AND_FRIEND_SPACESHIP_WITH_PRIMITIVE_RHS}"
    ))?;
    let mut ir = make_test_ir_dependency(&proto, Some("assume_lifetimes"))?;
    let target = ir.current_target().clone();
    *ir.target_crubit_features_mut(&target) -= crubit_feature::CrubitFeature::Supported;
    let rs_api = generate_bindings_tokens_for_test(ir)?.rs_api;
    assert_rs_matches!(rs_api, quote! { impl PartialEq<::ffi_11::c_int> for SomeStruct });
    assert_rs_not_matches!(rs_api, quote! { impl PartialOrd });
    expect_that!(
        rs_api.to_string(),
        contains_substring("operator<=> where operator== is missing.")
    );
    Ok(())
}

/// A record and a primitive both taken by value: the record is cloned into the call, and the
/// primitive is dereferenced.
#[gtest]
fn test_impl_eq_with_record_and_primitive_by_value() -> Result<()> {
    let rs_api = generate_comparison_bindings(
        r#"struct SomeStruct final { int i; };
        bool operator==(SomeStruct lhs, int rhs);"#,
    )?
    .rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            impl PartialEq<::ffi_11::c_int> for crate::SomeStruct {
                #[inline(always)]
                fn eq ... -> bool {
                    let __crubit_cloned_arg_0 = ::core::clone::Clone::clone(self);
                    unsafe {
                        crate::detail::...(
                            ::core::mem::MaybeUninit::new(__crubit_cloned_arg_0).as_mut_ptr(),
                            *rhs
                        )
                    }
                }
            }
        }
    );
    Ok(())
}

/// A primitive left-hand side and a record right-hand side, both taken by value.
#[gtest]
fn test_impl_eq_with_primitive_and_record_by_value() -> Result<()> {
    let rs_api = generate_comparison_bindings(
        r#"struct SomeStruct final { int i; };
        bool operator==(int lhs, SomeStruct rhs);"#,
    )?
    .rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            impl PartialEq<crate::SomeStruct> for ::ffi_11::c_int {
                #[inline(always)]
                fn eq ... -> bool {
                    let __crubit_cloned_arg_1 = ::core::clone::Clone::clone(rhs);
                    unsafe {
                        crate::detail::...(
                            *self,
                            ::core::mem::MaybeUninit::new(__crubit_cloned_arg_1).as_mut_ptr()
                        )
                    }
                }
            }
        }
    );
    Ok(())
}

/// `operator==` with a primitive left-hand side, called through `inline_cpp!`.
#[gtest]
fn test_impl_eq_with_primitive_lhs_with_inline_cpp() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc_with_inline_cpp(
        "struct SomeStruct final { int i; }; \
         inline bool operator==(int lhs, const SomeStruct& rhs) { return lhs == rhs.i; }",
    )?
    .rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            impl PartialEq<crate::SomeStruct> for ::ffi_11::c_int {
                #[inline(always)]
                fn eq ... -> bool {
                    unsafe {
                        (::inline_cpp_macro::inline_cpp! { ... })(...)
                    }
                }
            }
        }
    );
    Ok(())
}

/// As for records, a primitive left-hand side taken by mutable reference is an error.
#[gtest]
fn test_impl_eq_with_primitive_lhs_by_mutable_ref() -> Result<()> {
    let rs_api = generate_comparison_bindings(
        r#"struct SomeStruct final { int i; };
        bool operator==(int& lhs, const SomeStruct& rhs);"#,
    )?
    .rs_api;
    expect_that!(
        rs_api.to_string(),
        contains_substring("Expected first operator== param reference to be immutable")
    );
    Ok(())
}

/// Enums aren't primitives: comparing a record with one isn't supported, nor is comparing an enum
/// with a primitive (which has no record operand at all).
#[gtest]
fn test_impl_eq_with_enum_operands_is_not_bound() -> Result<()> {
    let rs_api = generate_comparison_bindings(
        r#"enum class Color { kRed, kGreen };
        struct SomeStruct final {
            bool operator==(Color other) const;
            int i;
        };
        bool operator==(Color lhs, const SomeStruct& rhs);
        bool operator==(Color lhs, int rhs);"#,
    )?
    .rs_api;
    assert_rs_not_matches!(rs_api, quote! { impl PartialEq<crate::Color> });
    assert_rs_not_matches!(rs_api, quote! { impl PartialEq<crate::SomeStruct> });
    assert_rs_not_matches!(rs_api, quote! { impl PartialEq<::ffi_11::c_int> });
    Ok(())
}

/// A hidden friend with a primitive left-hand side is bound if it can be found by ADL, i.e. if it
/// is declared in a record that it takes as a parameter, and not otherwise.
#[gtest]
fn test_impl_eq_with_primitive_lhs_hidden_friend() -> Result<()> {
    let rs_api = generate_comparison_bindings(
        r#"struct SomeStruct final {
            friend bool operator==(int lhs, const SomeStruct& rhs);
            int i;
        };
        struct Other final {
            friend bool operator==(long lhs, const SomeStruct& rhs);
            int i;
        };"#,
    )?
    .rs_api;
    assert_rs_matches!(rs_api, quote! { impl PartialEq<crate::SomeStruct> for ::ffi_11::c_int });
    assert_rs_not_matches!(
        rs_api,
        quote! { impl PartialEq<crate::SomeStruct> for ::ffi_11::c_long }
    );
    Ok(())
}

/// As for records, a non-const member operator (whose `this` is mutable) is an error.
#[gtest]
fn test_impl_eq_with_primitive_rhs_non_const_member() -> Result<()> {
    let rs_api = generate_comparison_bindings(
        r#"struct SomeStruct final {
            bool operator==(int other);
            int i;
        };"#,
    )?
    .rs_api;
    expect_that!(
        rs_api.to_string(),
        contains_substring("Expected first operator== param reference to be immutable")
    );
    Ok(())
}

/// A primitive taken by rvalue reference isn't supported.
#[gtest]
fn test_impl_eq_with_primitive_rhs_by_rvalue_ref_is_not_bound() -> Result<()> {
    let rs_api = generate_comparison_bindings(
        r#"struct SomeStruct final {
            bool operator==(int&& other) const;
            int i;
        };"#,
    )?
    .rs_api;
    assert_rs_not_matches!(rs_api, quote! { impl PartialEq });
    Ok(())
}

/// When `operator<` is absent, `operator>` is the next most preferred relational operator and
/// is bound in its place, while `<=` and `>=` defer to it.
#[gtest]
fn test_impl_gt_le_ge_without_lt_binds_gt() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"#pragma clang lifetime_elision
        struct SomeStruct final {
            inline bool operator==(const SomeStruct& other) const {
                return i == other.i;
            }
            inline bool operator>(const SomeStruct& other) const {
                return i > other.i;
            }
            inline bool operator<=(const SomeStruct& other) const {
                return i <= other.i;
            }
            inline bool operator>=(const SomeStruct& other) const {
                return i >= other.i;
            }
            int i;
        };"#,
    )?
    .rs_api;
    assert_rs_matches!(rs_api, quote! { fn gt<'a, 'b>(&'a self, other: &'b Self) -> bool });
    assert_rs_not_matches!(rs_api, quote! { fn lt });
    assert_rs_not_matches!(rs_api, quote! { fn le });
    assert_rs_not_matches!(rs_api, quote! { fn ge });
    let rs_api_str = rs_api.to_string();
    expect_that!(
        rs_api_str,
        contains_substring(
            "Bindings for operator<= were omitted because PartialOrd is already implemented via operator>"
        )
    );
    expect_that!(
        rs_api_str,
        contains_substring(
            "Bindings for operator>= were omitted because PartialOrd is already implemented via operator>"
        )
    );
    Ok(())
}

#[gtest]
fn test_impl_gt_missing_eq_impl() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"
        struct SomeStruct final {
            inline bool operator>(const SomeStruct& other) const {
                return i > other.i;
            }
            int i;
        };"#,
    )?
    .rs_api;
    expect_that!(rs_api.to_string(), contains_substring("operator> where operator== is missing"),);
    Ok(())
}

#[gtest]
fn test_impl_le_different_operands() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"
        struct SomeStruct1 final {
            int i;
        };
        struct SomeStruct2 final {
            inline bool operator==(const SomeStruct1& other) const {
                return i == other.i;
            }
            inline bool operator<=(const SomeStruct1& other) const {
                return i <= other.i;
            };
            int i;
        };"#,
    )?
    .rs_api;
    assert_rs_not_matches!(rs_api, quote! {impl PartialOrd});
    expect_that!(
        rs_api.to_string(),
        contains_substring("operator<= where lhs and rhs are not the same type")
    );
    Ok(())
}

#[gtest]
fn test_thunk_ident_function() -> Result<()> {
    let proto = ir_proto_from_cc("inline int foo() { return 42; }")?;
    let factory = TestDbFactory::new(make_test_ir(&proto)?);
    let db = factory.make_db();
    let func = retrieve_func(factory.ir(), "foo");
    // `thunk_ident` escapes the target's mangled name, so the expected value
    // depends on the mangling scheme of the target's C++ ABI.
    let expected = if test_platform().uses_msvc_cxx_abi() {
        "__rust_thunk___u63_foo_u64__u64_YAHXZ" // `?foo@@YAHXZ`
    } else {
        "__rust_thunk___Z3foov"
    };
    expect_eq!(thunk_ident(&db, func), make_rs_ident(expected));
    Ok(())
}

#[gtest]
fn test_thunk_ident_special_names() -> Result<()> {
    let proto = ir_proto_from_cc("struct Class {};")?;
    let factory = TestDbFactory::new(make_test_ir(&proto)?);
    let db = factory.make_db();
    let ir = factory.ir();

    // `thunk_ident` escapes the target's mangled name, so the expected values
    // depend on the mangling scheme of the target's C++ ABI.
    let platform = test_platform();
    let destructor = ir.get_functions_by_name(&UnqualifiedIdentifier::Destructor).next().unwrap();
    let expected = if platform.uses_msvc_cxx_abi() {
        // `??1Class@@QEAA@XZ` on x86_64.
        format!(
            "__rust_thunk___u63__u63_1Class_u64__u64_{}_u64_XZ",
            platform.msvc_method_qualifiers()
        )
    } else {
        "__rust_thunk___ZN5ClassD1Ev".to_string()
    };
    assert_eq!(thunk_ident(&db, destructor), make_rs_ident(&expected));

    let default_constructor = ir
        .get_functions_by_name(&UnqualifiedIdentifier::Constructor)
        .find(|f| f.params().len() == 1)
        .unwrap();
    let expected = if platform.uses_msvc_cxx_abi() {
        // `??0Class@@QEAA@XZ` on x86_64.
        format!(
            "__rust_thunk___u63__u63_0Class_u64__u64_{}_u64_XZ",
            platform.msvc_method_qualifiers()
        )
    } else {
        "__rust_thunk___ZN5ClassC1Ev".to_string()
    };
    expect_eq!(thunk_ident(&db, default_constructor), make_rs_ident(&expected));
    Ok(())
}

#[gtest]
fn test_thunk_ident_does_not_depend_on_macro_definition() -> Result<()> {
    // The declaration of `f` begins with a macro that has two alternative definitions, like
    // libc++'s `_LIBCPP_HIDE_FROM_ABI`. Which one the preprocessor picks shouldn't change the
    // thunk name.
    let thunk_name = |use_first_definition: bool| -> Result<String> {
        let condition = u8::from(use_first_definition);
        let proto = ir_proto_from_cc(&format!(
            r#"
            #pragma clang lifetime_elision
            #if {condition}
            #define MY_INLINE inline
            #else
            #define MY_INLINE inline
            #endif
            template <typename T>
            struct [[clang::annotate("crubit_always_instantiate")]] S {{
              MY_INLINE void f() const {{}}
            }};
            using SInt = S<int>;
            "#
        ))?;
        let factory = TestDbFactory::new(make_test_ir(&proto)?);
        let db = factory.make_db();
        Ok(thunk_ident(&db, retrieve_func(factory.ir(), "f")).to_string())
    };
    let thunk_name_with_first_definition = thunk_name(true)?;
    // Thunks of class template members are disambiguated with a hash.
    expect_that!(thunk_name_with_first_definition, matches_regex("__rust_thunk__[0-9a-f]{8}_.*"));
    expect_that!(thunk_name(false)?, eq(thunk_name_with_first_definition.as_str()));
    Ok(())
}

#[gtest]
fn test_elided_lifetimes() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"#pragma clang lifetime_elision
      struct S final {
        int& f(int& i);
      };"#,
    )?
    .rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn f<'a, 'b>(&'a mut self, i: &'b mut ::ffi_11::c_int) -> &'a mut ::ffi_11::c_int { ... }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            pub(crate) unsafe fn ...<'a, 'b>(__this: &'a mut crate::S, i: &'b mut ::ffi_11::c_int)
                -> &'a mut ::ffi_11::c_int;
        }
    );
    Ok(())
}

#[gtest]
fn test_annotated_lifetimes() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(&with_lifetime_macros(
        r#"
      int& $a f(int& $a i1, int& $a i2);
      "#,
    ))?
    .rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn f<'a>(i1: &'a mut ::ffi_11::c_int, i2: &'a mut ::ffi_11::c_int) -> &'a mut ::ffi_11::c_int { ... }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            pub(crate) unsafe fn ...<'a>(i1: &'a mut ::ffi_11::c_int, i2: &'a mut ::ffi_11::c_int)
                -> &'a mut ::ffi_11::c_int;
        }
    );
    Ok(())
}

/// A `lifetimebound` method with a written result lifetime borrows `self` for that lifetime.
#[gtest]
fn test_this_lifetimebound_with_written_result_borrows_self() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_assumed_lifetimes_cc(
        r#"
        struct LIFETIME_PARAMS("a") H final {
          int& $a f() const [[clang::lifetimebound]];
         private:
          int* $a p;
        };"#,
    )?
    .rs_api;
    assert_rs_matches!(rs_api, quote! { pub fn f(&'a self) -> ::cref::CMut<'a, ::ffi_11::c_int> });
    assert_rs_not_matches!(rs_api, quote! { pub unsafe fn f });
    Ok(())
}

/// `self` can be tied to only one lifetime, so a `lifetimebound` method whose written result has
/// two different lifetimes is not bound. The rest of the record still is.
#[gtest]
fn test_this_lifetimebound_with_two_written_result_lifetimes_is_not_bound() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_assumed_lifetimes_cc(
        r#"
        struct LIFETIME_PARAMS("a", "b") R final { int* $a p; int* $b q; };
        struct LIFETIME_PARAMS("a", "b") H final {
          R $a $b Both() const [[clang::lifetimebound]];
          int Size() const;
         private:
          int* $a p;
          int* $b q;
        };"#,
    )?
    .rs_api;
    assert_rs_matches!(rs_api, quote! { pub struct H });
    assert_rs_matches!(rs_api, quote! { pub fn Size });
    assert_rs_not_matches!(rs_api, quote! { fn Both });
    // In its place is an error comment.
    let rs_api = rs_api.to_string();
    expect_that!(rs_api, contains_substring("function `H::Both` could not be bound"));
    expect_that!(rs_api, contains_substring("has more than one lifetime"));
    Ok(())
}

#[gtest]
fn test_format_generic_params() -> Result<()> {
    expect_true!(format_generic_params(/* lifetimes= */ &[], /* types= */ &[]).is_empty());

    let idents = ["T1", "T2"].map(|s| {
        let ident = make_rs_ident(s);
        quote! { #ident }
    });
    assert_rs_matches!(format_generic_params(/* lifetimes= */ &[], &idents), quote! { < T1, T2 > });

    let lifetimes = ["a", "b", "_"].map(Lifetime::new);
    assert_rs_matches!(format_generic_params(&lifetimes, &[]), quote! { < 'a, 'b > });

    Ok(())
}

#[gtest]
fn test_overloaded_functions() -> Result<()> {
    // TODO(b/213280424): We don't support creating bindings for overloaded
    // functions yet, except in the case of overloaded constructors with a
    // single parameter.
    let BindingsTokens { rs_api, rs_api_impl } = generate_bindings_tokens_from_cc(
        r#" #pragma clang lifetime_elision
            void f() {}
            void f(int i) {}
            struct S1 final {
              void f() {}
              void f(int i) {}
            };
            struct S2 final {
              void f();
            };
            struct S3 final {
              S3(int i);
              S3(double d);
            };

            namespace foo { void not_overloaded(); }
            namespace bar { void not_overloaded(); }
        "#,
    )?;

    // Cannot overload free functions.
    assert_rs_not_matches!(rs_api, quote! {pub fn f()});
    assert_rs_not_matches!(rs_api, quote! {pub fn f(i: ::ffi_11::c_int)});
    assert_rs_not_matches!(rs_api, quote! {pub fn f(... S1 ...)});

    // And thunks aren't generated for either (or for the overloaded methods of
    // `S1`).  The patterns below don't match the thunk of the non-overloaded
    // `S2::f`, which is generated on some platforms (e.g. on 32-bit x86
    // Windows, because of `__thiscall`).
    assert_cc_not_matches!(rs_api_impl, quote! { { f ( ... ) ; } });
    assert_cc_not_matches!(
        rs_api_impl,
        quote! { (struct S1 * __this ...) { __this -> f ( ... ) ; } }
    );

    // But we can import member functions that have the same name as a free
    // function.
    assert_rs_matches!(rs_api, quote! {pub fn f<'a>(&'a mut self)});

    // We can also import overloaded single-parameter constructors.
    assert_rs_matches!(rs_api, quote! {impl From<::ffi_11::c_int> for S3});
    assert_rs_matches!(rs_api, quote! {impl From<f64> for S3});

    // And we can import functions that have the same name + signature, but that are
    // in 2 different namespaces.
    assert_rs_matches!(rs_api, quote! { pub fn not_overloaded() });
    Ok(())
}

/// !Unpin references should not be pinned.
#[gtest]
fn test_nonunpin_ref_param() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"
        #pragma clang lifetime_elision
        struct S {~S();};
        void Function(const S& s);
    "#,
    )?
    .rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            fn Function<'a>(s: &'a crate::S) { ... }
        }
    );
    Ok(())
}

/// !Unpin mut references must be pinned.
#[gtest]
fn test_nonunpin_mut_param() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"
        #pragma clang lifetime_elision
        struct S {~S();};
        void Function(S& s);
    "#,
    )?
    .rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            fn Function<'a>(s: ::core::pin::Pin<&'a mut crate::S>) { ... }
        }
    );
    Ok(())
}

/// !Unpin &self should not be pinned.
#[gtest]
fn test_nonunpin_ref_self() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"
        #pragma clang lifetime_elision
        struct S {
          ~S();
          void Function() const;
        };
    "#,
    )?
    .rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            fn Function<'a>(&'a self) { ... }
        }
    );
    Ok(())
}

/// !Unpin &mut self must be pinned.
#[gtest]
fn test_nonunpin_mut_self() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"
        #pragma clang lifetime_elision
        struct S {
          ~S();
          void Function();
        };
    "#,
    )?
    .rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            fn Function<'a>(self: ::core::pin::Pin<&'a mut Self>) { ... }
        }
    );
    Ok(())
}

/// Drop::drop must not use self : Pin<...>.
#[gtest]
fn test_nonunpin_drop() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"
        struct S {~S();};
    "#,
    )?
    .rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            unsafe fn pinned_drop<'a>(self: ::core::pin::Pin<&'a mut Self>) { ... }
        }
    );
    Ok(())
}

#[gtest]
fn test_nonunpin_0_arg_constructor() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"
        // This type must be `!Unpin`.
        struct HasConstructor {
            explicit HasConstructor() {}
            ~HasConstructor();
        };"#,
    )?
    .rs_api;
    assert_rs_matches!(rs_api, quote! {#[::ctor::recursively_pinned(PinnedDrop)]});
    assert_rs_matches!(
        rs_api,
        quote! {
            impl ::ctor::CtorNew<()> for HasConstructor {
                type CtorType = ::ctor::Ctor![Self];
                type Error = ::ctor::Infallible;

                #[inline(always)]
                fn ctor_new(args: ()) -> Self::CtorType {
                    unsafe {
                        ::ctor::FnCtor::new(move |__crubit_dest: *mut Self| {
                            let () = args;
                            crate::detail::...(__crubit_dest as *mut ::core::ffi::c_void);
                        })
                    }
                }
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_nonunpin_1_arg_constructor() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"
        // This type must be `!Unpin`.
        struct HasConstructor {
            explicit HasConstructor(unsigned char input) {}
            ~HasConstructor();
        };"#,
    )?
    .rs_api;
    assert_rs_matches!(rs_api, quote! {#[::ctor::recursively_pinned(PinnedDrop)]});
    assert_rs_matches!(
        rs_api,
        quote! {
            impl ::ctor::CtorNew<::ffi_11::c_uchar> for HasConstructor {
                type CtorType = ::ctor::Ctor![Self];
                type Error = ::ctor::Infallible;

                #[inline (always)]
                fn ctor_new(args: ::ffi_11::c_uchar) -> Self::CtorType {
                    unsafe {
                        ::ctor::FnCtor::new(move |__crubit_dest: *mut Self| {
                            let mut input = args;
                            crate::detail::...(__crubit_dest as *mut ::core::ffi::c_void, input);
                        })
                    }
                }
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_nonunpin_2_arg_constructor() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"
        // This type must be `!Unpin`.
        struct HasConstructor {
            explicit HasConstructor(unsigned char input1, signed char input2) {}
            ~HasConstructor();
        };"#,
    )?
    .rs_api;
    assert_rs_matches!(rs_api, quote! {#[::ctor::recursively_pinned(PinnedDrop)]});
    assert_rs_matches!(
        rs_api,
        quote! {
            impl ::ctor::CtorNew<(::ffi_11::c_uchar, ::ffi_11::c_schar)> for HasConstructor {
                type CtorType = ::ctor::Ctor![Self];
                type Error = ::ctor::Infallible;

                #[inline (always)]
                fn ctor_new(args: (::ffi_11::c_uchar, ::ffi_11::c_schar)) -> Self::CtorType {
                    unsafe {
                        ::ctor::FnCtor::new(move |__crubit_dest: *mut Self| {
                            let (mut input1, mut input2) = args;
                            crate::detail::...(__crubit_dest as *mut ::core::ffi::c_void, input1, input2);
                        })
                    }
                }
            }
        }
    );
    Ok(())
}

/// Traits which monomorphize the `Ctor` parameter into the caller must
/// synthesize an RvalueReference parameter, with an appropriate
/// lifetime parameter.
#[gtest]
fn test_nonunpin_by_value_params() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"#pragma clang lifetime_elision
// This type must be `!Unpin`.
        struct HasConstructor {
// int& x is here to create a 'b lifetime, which collides with a synthesized
// lifetime name. But that's OK! We handle collisions!
// (`a` would also work, but that's just because the left hand doesn't know what
// the right is doing: the `a` lifetime is present in some places, but eventually
// removed from the public interface.)
            explicit HasConstructor(const int& x, HasConstructor y, HasConstructor b) {}
            ~HasConstructor();
        };"#,
    )?
    .rs_api;
    assert_rs_matches!(rs_api, quote! {#[::ctor::recursively_pinned(PinnedDrop)]});
    assert_rs_matches!(
        rs_api,
        quote! {
            impl <'b, 'b_2, 'y> ::ctor::CtorNew<(
                &'b ::ffi_11::c_int,
                ::ctor::RvalueReference<'y, Self>,
                ::ctor::RvalueReference<'b_2, Self>)
            > for HasConstructor {
                // The captures are why we need explicit lifetimes for the two rvalue reference
                // parameters.
                type CtorType = ::ctor::Ctor![Self];
                type Error = ::ctor::Infallible;

                #[inline (always)]
                fn ctor_new(args: (
                    &'b ::ffi_11::c_int,
                    ::ctor::RvalueReference<'y, Self>,
                    ::ctor::RvalueReference<'b_2, Self>)
                ) -> Self::CtorType {
                    unsafe {
                        ::ctor::FnCtor::new(move |__crubit_dest: *mut Self| {
                            let (mut x, mut y, mut b) = args;
                            crate::detail::...(__crubit_dest as *mut ::core::ffi::c_void, x, y, b);
                        })
                    }
                }
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_nonunpin_return() -> Result<()> {
    let BindingsTokens { rs_api, rs_api_impl } = generate_bindings_tokens_from_cc(
        r#"#pragma clang lifetime_elision
// This type must be `!Unpin`.
        struct Nontrivial {~Nontrivial();};

        Nontrivial ReturnsByValue(const int& x, const int& y);
        "#,
    )?;
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn ReturnsByValue<'a, 'b>(x: &'a ::ffi_11::c_int, y: &'b ::ffi_11::c_int)
            -> ::ctor::Ctor![crate::Nontrivial] {
                unsafe {
                    ::ctor::FnCtor::new(move |__crubit_dest: *mut crate::Nontrivial| {
                        crate::detail::...(__crubit_dest as *mut ::core::ffi::c_void, x, y);
                    })
                }

            }
        }
    );

    assert_cc_matches!(
        rs_api_impl,
        quote! {
            extern "C" void ...(struct Nontrivial* __return, int const* x, int const* y) {
                new(__return) auto(ReturnsByValue(*x, *y));
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_nonunpin_const_return() -> Result<()> {
    let BindingsTokens { rs_api, rs_api_impl } = generate_bindings_tokens_from_cc(
        r#"#pragma clang lifetime_elision
// This type must be `!Unpin`.
        struct Nontrivial {~Nontrivial();};

        const Nontrivial ReturnsByValue(const int& x, const int& y);
        "#,
    )?;
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn ReturnsByValue<'a, 'b>(x: &'a ::ffi_11::c_int, y: &'b ::ffi_11::c_int)
            -> ::ctor::Ctor![crate::Nontrivial] {
                unsafe {
                    ::ctor::FnCtor::new(move |__crubit_dest: *mut crate::Nontrivial| {
                        crate::detail::...(__crubit_dest as *mut ::core::ffi::c_void, x, y);
                    })
                }

            }
        }
    );

    assert_cc_matches!(
        rs_api_impl,
        quote! {
            extern "C" void ...(struct Nontrivial* __return, int const* x, int const* y) {
                new(__return) auto(ReturnsByValue(*x, *y));
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_nonunpin_return_with_lifetime_and_ctor_param() -> Result<()> {
    let BindingsTokens { rs_api, .. } = generate_bindings_tokens_from_cc(
        r#"#pragma clang lifetime_elision
        struct Nontrivial {
            Nontrivial(Nontrivial&&);
            ~Nontrivial();
        };

        Nontrivial ReturnsByValue(const int& x, Nontrivial y);
        "#,
    )?;
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn ReturnsByValue<'a>(
                x: &'a ::ffi_11::c_int,
                y: ::ctor::Ctor![crate::Nontrivial]
            ) -> ::ctor::Ctor![crate::Nontrivial] {
                unsafe {
                    ::ctor::FnCtor::new(move |__crubit_dest: *mut crate::Nontrivial| {
                        crate::detail::...(
                            __crubit_dest as *mut ::core::ffi::c_void,
                            x,
                            ::core::pin::Pin::into_inner_unchecked(::ctor::emplace!(y))
                        );
                    })
                }
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_unpin_by_value_param() -> Result<()> {
    let BindingsTokens { rs_api, rs_api_impl } = generate_bindings_tokens_from_cc(
        r#"
        struct Trivial final {
          int trivial_field;
        };

        void foo(Trivial param);
        "#,
    )?;
    assert_rs_matches!(
        rs_api,
        quote! {
            #[inline(always)]
            pub fn foo(param: crate::Trivial) {
                let mut param = ::core::mem::MaybeUninit::new(param);
                unsafe { crate::detail::...(param.as_mut_ptr()) }
            }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            pub(crate) unsafe fn ...(param: *mut crate::Trivial);
        }
    );
    assert_cc_matches!(
        rs_api_impl,
        quote! {
            extern "C" void ...(struct Trivial* param) {
                foo(crubit::UnsafeTakeValue(param));
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_unpin_by_value_return() -> Result<()> {
    let BindingsTokens { rs_api, rs_api_impl } = generate_bindings_tokens_from_cc(
        r#"
        struct Trivial final {
          int trivial_field;
        };

        Trivial foo();
        "#,
    )?;
    assert_rs_matches!(
        rs_api,
        quote! {
            #[inline(always)]
            pub fn foo() -> crate::Trivial {
                unsafe {
                    let mut __crubit_return = ::core::mem::MaybeUninit::<crate::Trivial>::uninit();
                    crate::detail::...(&raw mut __crubit_return as *mut ::core::ffi::c_void);
                    __crubit_return.assume_init()
                }
            }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            pub(crate) unsafe fn ...(__return: *mut ::core::ffi::c_void);
        }
    );
    assert_cc_matches!(
        rs_api_impl,
        quote! {
            extern "C" void ...(struct Trivial* __return) {
                new (__return) auto(foo());
            }
        }
    );
    Ok(())
}

/// Asserts that `rs_api` contains `decl` (the declaration of the
/// `extern "C"` function that Rust calls for a non-inline instance method).
/// `decl` has a `#[link_name = ...]` attribute if and only if Rust calls the
/// C++ method directly (rather than through a C++ thunk, e.g. because the
/// method uses `__thiscall`).
fn assert_rs_matches_method_decl(rs_api: &TokenStream, decl: TokenStream) {
    let decl_with_link_name = quote! { #[link_name = ...] #decl };
    if test_platform().instance_methods_use_c_calling_convention() {
        assert_rs_matches!(rs_api, decl_with_link_name);
    } else {
        assert_rs_matches!(rs_api, decl);
        assert_rs_not_matches!(rs_api, decl_with_link_name);
    }
}

#[gtest]
fn test_unpin_rvalue_ref_qualified_method() -> Result<()> {
    let BindingsTokens { rs_api, .. } = generate_bindings_tokens_from_cc(
        r#"#pragma clang lifetime_elision
        struct TrivialWithRvalueRefQualifiedMethod final {
          void rvalue_ref_qualified_method() &&;
        };
        "#,
    )?;
    assert_rs_matches!(
        rs_api,
        quote! {
            #[inline(always)]
            pub fn rvalue_ref_qualified_method<'a>(self: ::ctor::RvalueReference<'a, Self>) {
                unsafe { self::trivial_with_rvalue_ref_qualified_method::rvalue_ref_qualified_method(self) }
            }
        }
    );
    assert_rs_matches_method_decl(
        &rs_api,
        quote! {
            pub(crate) unsafe fn ... < 'a > (__this :
                :: ctor :: RvalueReference < 'a , crate :: TrivialWithRvalueRefQualifiedMethod >) ;
        },
    );
    Ok(())
}

#[gtest]
fn test_unpin_rvalue_ref_const_qualified_method() -> Result<()> {
    let BindingsTokens { rs_api, .. } = generate_bindings_tokens_from_cc(
        r#"#pragma clang lifetime_elision
        struct TrivialWithRvalueRefConstQualifiedMethod final {
          void rvalue_ref_const_qualified_method() const &&;
        };
        "#,
    )?;
    assert_rs_matches!(
        rs_api,
        quote! {
            #[inline(always)]
            pub fn rvalue_ref_const_qualified_method<'a>(self: ::ctor::ConstRvalueReference<'a, Self>) {
                unsafe { self::trivial_with_rvalue_ref_const_qualified_method::rvalue_ref_const_qualified_method(self) }
            }
        }
    );
    assert_rs_matches_method_decl(
        &rs_api,
        quote! {
            pub(crate) unsafe fn ... < 'a > (__this :
                :: ctor :: ConstRvalueReference < 'a , crate :: TrivialWithRvalueRefConstQualifiedMethod >) ;
        },
    );
    Ok(())
}

/// Assignment is special in that it discards the return type.
/// So if the return type is !Unpin, it needs to emplace!() it.
#[gtest]
fn test_nonunpin_return_assign() -> Result<()> {
    let BindingsTokens { rs_api, rs_api_impl } = generate_bindings_tokens_from_cc(
        r#"#pragma clang lifetime_elision
// This type must be `!Unpin`.
        struct Nontrivial {
            ~Nontrivial();
            Nontrivial operator=(const Nontrivial& other);
        };
        "#,
    )?;
    assert_rs_matches!(
        rs_api,
        quote! {
            impl<'b> ::ctor::Assign<&'b Self> for Nontrivial {
                #[inline(always)]
                fn assign<'a>(self: ::core::pin::Pin<&'a mut Self>, other: &'b Self) {
                    unsafe {
                        let _ = ::ctor::emplace!(::ctor::FnCtor::new(
                            move |__crubit_dest: *mut Self| {
                                crate::detail::...(
                                    __crubit_dest as *mut ::core::ffi::c_void,
                                    self,
                                    other
                                );
                            }
                        ));
                    }
                }
            }
        }
    );

    assert_cc_matches!(
        rs_api_impl,
        quote! {
            extern "C" void ...(
                struct Nontrivial* __return, struct Nontrivial* __this,
                struct Nontrivial const * other
            ) {
                new(__return) auto(__this->operator=(*other));
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_nonunpin_param() -> Result<()> {
    let BindingsTokens { rs_api, rs_api_impl } = generate_bindings_tokens_from_cc(
        r#"
        // This type must be `!Unpin`.
        struct Nontrivial {
            Nontrivial(Nontrivial&&);
            ~Nontrivial();
        };

        void TakesByValue(Nontrivial x);
        "#,
    )?;
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn TakesByValue(x: ::ctor::Ctor![crate::Nontrivial]) {
                unsafe {
                    crate::detail::...(::core::pin::Pin::into_inner_unchecked(::ctor::emplace!(x)))
                }
            }
        }
    );

    assert_cc_matches!(
        rs_api_impl,
        quote! {
            extern "C" void ...(struct Nontrivial*x) {
                TakesByValue(std::move(*x));
            }
        }
    );
    Ok(())
}

/// The `BindingFailedFor...` trait name embeds the mangled name of the C++
/// function.  A mangled name is not a valid Rust identifier on every target -
/// the Microsoft mangling scheme uses `?`, `@` and `$` - so it has to be
/// escaped the same way thunk names are.  Without the escaping,
/// `rs_bindings_from_cc` panics with "... is not a valid Ident" when
/// targeting an MSVC-ABI platform.  See b/561578105.
#[gtest]
fn test_binding_failure_trait_name_is_escaped_on_every_platform() -> Result<()> {
    const HEADER: &str = r#"
        struct Nonmovable {
            Nonmovable(Nonmovable&&) = delete;
        };

        void TakesByValue(Nonmovable) {}
        "#;
    for platform in
        [multiplatform_testing::Platform::X86Linux, multiplatform_testing::Platform::X86Windows]
    {
        let proto = ir_testing::ir_proto_from_cc(platform, HEADER)?;
        let ir = make_test_ir(&proto)?;
        let rs_api = generate_bindings_tokens_for_test(ir)?.rs_api;
        expect_that!(rs_api.to_string(), contains_substring("BindingFailedFor"), "{platform:?}");
    }
    Ok(())
}

#[gtest]
fn test_nonmovable_param() -> Result<()> {
    let BindingsTokens { rs_api_impl, .. } = generate_bindings_tokens_from_cc(
        r#"
        // This type must be `!Unpin` and non-move constructible.
        struct Nonmovable {
            Nonmovable(Nonmovable&&) = delete;
        };

        void TakesByValue(Nonmovable) {}
        "#,
    )?;
    assert_cc_not_matches!(rs_api_impl, quote! {void TakesByValue});
    Ok(())
}

#[gtest]
fn test_invalid_unsafe_annotation_causes_fatal_error() -> googletest::Result<()> {
    let proto = ir_proto_from_cc(
        r#"
        struct Trivial final {
            [[clang::annotate("crubit_override_unsafe", true)]]
            ~Trivial();
        };
        "#,
    )
    .or_fail()?;

    let ir = make_test_ir(&proto).or_fail()?;
    let error_message = generate_bindings_tokens_for_test(ir).err().or_fail()?.to_string();
    expect_that!(
        error_message,
        contains_substring("Unsafe annotations on destructors are not supported")
    );
    Ok(())
}

#[gtest]
fn test_function_returning_rvalue_reference() -> Result<()> {
    let BindingsTokens { rs_api, rs_api_impl } = generate_bindings_tokens_from_cc(
        r#"#pragma clang lifetime_elision
        struct SomeStruct final {
// Inline to force generation (and test coverage) of C++ thunks.
            inline SomeStruct&& GetRValueReference() {
              return static_cast<SomeStruct&&>(*this);
            }
            int field;
        };
        "#,
    )?;
    assert_rs_matches!(
        rs_api,
        quote! {
            impl SomeStruct {
                ...
                #[inline(always)]
                pub fn GetRValueReference<'a>(&'a mut self)
                        -> ::ctor::RvalueReference<'a, crate::SomeStruct> {
                    unsafe { self::some_struct::GetRValueReference(self) }
                }
            }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            extern "C" {
                ...
                pub(crate) unsafe fn ...<'a>(__this: &'a mut crate::SomeStruct)
                    -> ::ctor::RvalueReference<'a, crate::SomeStruct>;
                ...
            }
        }
    );

    // Note that you can't just convert directly from xvalue to lvalue:
    //
    //     return &static_cast<SomeStruct&>(__this->GetRValueReference());
    //
    // For the above, Clang will emit an error that "non-const lvalue reference to
    // type 'struct SomeStruct' cannot bind to a temporary of type
    // 'SomeStruct'" (This is somewhat misleading, because there are no
    // temporaries here).  We must first bind the return value to a name
    // (`lvalue` below), so that it becomes an lvalue. Only then can it be
    // converted to a pointer.
    assert_cc_matches!(
        rs_api_impl,
        quote! {
            extern "C" struct SomeStruct* ...(struct SomeStruct* __this) {
                struct SomeStruct&& lvalue = __this->GetRValueReference();
                return &lvalue;
            }
        }
    );

    Ok(())
}

#[gtest]
fn test_c_abi_compatible_type_by_value_with_move() -> Result<()> {
    let BindingsTokens { rs_api_impl, .. } = generate_bindings_tokens_from_cc(
        r#"
            typedef int MyTypedefDecl;

            inline void f(MyTypedefDecl a, void* b, int c) {}
        "#,
    )?;
    assert_cc_matches!(
        rs_api_impl,
        quote! {
            extern "C" void ...(MyTypedefDecl a, void* b, int c) {
                f(a, b, c);
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_simple_explicit_lifetime() -> Result<()> {
    let BindingsTokens { rs_api, rs_api_impl } =
        generate_bindings_tokens_from_assumed_lifetimes_cc("int& $a Add(int& $a x);")?;
    assert_rs_matches!(
        rs_api,
        quote! {
            #[inline(always)]
            pub fn Add<'a>(x: &'a mut ::ffi_11::c_int) -> ::cref::CMut<'a, ::ffi_11::c_int> {
                unsafe { crate::detail::...(x) }
            }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            mod detail {
                #[allow(unused_imports)]
                use super::*;
                unsafe extern "C" {
                    #[link_name = ...]
                    pub(crate) unsafe fn ...<'a>(x: &'a mut ::ffi_11::c_int) -> ::cref::CMut<'a, ::ffi_11::c_int>;
                }
            }
        }
    );

    // Verify that no C++ thunk got generated.  Matching on the call that a
    // thunk would contain avoids depending on the target-specific mangling.
    assert_cc_not_matches!(rs_api_impl, quote! {return Add(x);});
    Ok(())
}

#[gtest]
fn test_deterministic_lifetime_order() -> Result<()> {
    let cc_src = with_lifetime_macros(
        r#"
        struct LIFETIME_PARAMS("a", "b", "c", "d") S {
            int& $a x;
            int& $b y;
            int& $c z;
            int& $d w;
            S();
            ~S();
        };
    "#,
    );

    let BindingsTokens { rs_api, .. } =
        generate_bindings_tokens_from_assumed_lifetimes_cc(&cc_src)?;

    // Verify that lifetimes are sorted alphabetically.
    assert_rs_matches!(
        rs_api,
        quote! {
            ...
            impl<'a, 'b, 'c, 'd> ::ctor::CtorNew<()> for S<'a, 'b, 'c, 'd>
            ...
        }
    );

    Ok(())
}

#[gtest]
fn test_unsafe_constructor_unpin() -> Result<()> {
    let BindingsTokens { rs_api, .. } = generate_bindings_tokens_from_cc(
        r#"
        struct StructWithUnsafeConstructor final {
            explicit StructWithUnsafeConstructor(int* p) : ptr_field(p) {}
            int* ptr_field;
        };"#,
    )?;
    let expected_doc = concat!(
        " # Safety\n \n",
        " The caller must ensure that the following unsafe arguments are not misused by the function:\n",
        " * `p`: raw pointer\n \n",
        " Generated from: ir_from_cc_virtual_header.h;l=5"
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            #[doc = #expected_doc]
            impl ::ctor::UnsafeFrom<*mut ::ffi_11::c_int> for StructWithUnsafeConstructor {
                #[inline(always)]
                unsafe fn unsafe_from(args: *mut ::ffi_11::c_int) -> Self {
                    let mut p = args;
                    let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
                    unsafe {
                        crate::detail::...(&raw mut tmp as *mut _, p);
                        tmp.assume_init()
                    }
                }
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_unsafe_constructor_nonunpin() -> Result<()> {
    let BindingsTokens { rs_api, .. } = generate_bindings_tokens_from_cc(
        r#"
        struct NonUnpinStructWithUnsafeConstructor final {
            explicit NonUnpinStructWithUnsafeConstructor(int* p) : ptr_field(p) {}
            ~NonUnpinStructWithUnsafeConstructor(); // makes it non-Unpin
            int* ptr_field;
        };"#,
    )?;
    let expected_doc = concat!(
        " # Safety\n \n",
        " The caller must ensure that the following unsafe arguments are not misused by the function:\n",
        " * `p`: raw pointer\n \n",
        " Generated from: ir_from_cc_virtual_header.h;l=5"
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            #[doc = #expected_doc]
            impl ::ctor::UnsafeCtorNew<*mut ::ffi_11::c_int> for NonUnpinStructWithUnsafeConstructor {
                type CtorType = ::ctor::Ctor![Self];
                type Error = ::ctor::Infallible;
                #[inline(always)]
                unsafe fn ctor_new(args: *mut ::ffi_11::c_int) -> Self::CtorType {
                    unsafe {
                        ::ctor::FnCtor::new(move |__crubit_dest: *mut Self| {
                            let mut p = args;
                            crate::detail::...(__crubit_dest as *mut ::core::ffi::c_void, p);
                        })
                    }
                }
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_unsafe_record_by_value_safety_doc() -> Result<()> {
    let BindingsTokens { rs_api, .. } = generate_bindings_tokens_from_cc(
        r#"
        struct UnsafeStruct final {
            int* ptr_field;
        };
        class [[clang::annotate("crubit_override_unsafe", true)]] UnsafeClass final {
            int field_;
        };
        union UnsafeUnion final {
            int i;
            float f;
        };
        void TakesStruct(UnsafeStruct s);
        void TakesClass(UnsafeClass c);
        void TakesUnion(UnsafeUnion u);
        "#,
    )?;
    let expected_struct_doc = concat!(
        " # Safety\n \n",
        " The caller must ensure that the following unsafe arguments are not misused by the function:\n",
        " * `s`: unsafe struct (see `# Safety` notes on `UnsafeStruct`)\n \n",
        " Generated from: ir_from_cc_virtual_header.h;l=14"
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            #[doc = #expected_struct_doc]
            #[inline(always)]
            pub unsafe fn TakesStruct(s: crate::UnsafeStruct) { ... }
        }
    );
    let expected_class_doc = concat!(
        " # Safety\n \n",
        " The caller must ensure that the following unsafe arguments are not misused by the function:\n",
        " * `c`: unsafe struct (see `# Safety` notes on `UnsafeClass`)\n \n",
        " Generated from: ir_from_cc_virtual_header.h;l=15"
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            #[doc = #expected_class_doc]
            #[inline(always)]
            pub unsafe fn TakesClass(c: crate::UnsafeClass) { ... }
        }
    );
    let expected_union_doc = concat!(
        " # Safety\n \n",
        " The caller must ensure that the following unsafe arguments are not misused by the function:\n",
        " * `u`: unsafe union (see `# Safety` notes on `UnsafeUnion`)\n \n",
        " Generated from: ir_from_cc_virtual_header.h;l=16"
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            #[doc = #expected_union_doc]
            #[inline(always)]
            pub unsafe fn TakesUnion(u: crate::UnsafeUnion) { ... }
        }
    );
    Ok(())
}

#[gtest]
fn test_thunkless_accessors_enabled() -> Result<()> {
    let proto = ir_proto_from_cc(
        r#"
        #pragma clang lifetime_elision
        struct Inner { int v; };
        class S {
         public:
          int x() const { return x_; }
          Inner inner() const { return inner_; }
          friend int free_get_x(const S& s) { return s.x_; }
          void set_x(int x) { x_ = x; }
         private:
          int x_;
          Inner inner_;
        };
        "#,
    )?;
    let ir = make_test_ir_dependency(&proto, Some("thunkless_accessors"))?;
    let BindingsTokens { rs_api, rs_api_impl } = generate_bindings_tokens_for_test(ir)?;
    assert_rs_matches!(
        rs_api,
        quote! {
            (&raw const *__this).cast::<::ffi_11::c_int>().read()
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            (&raw const *__this).byte_add(4).cast::<crate::Inner>().read()
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            (&raw const *s).cast::<::ffi_11::c_int>().read()
        }
    );
    // Match on the thunk bodies rather than on the thunk names, because the
    // latter are derived from the target-specific mangled names.
    assert_cc_not_matches!(
        rs_api_impl,
        quote! { extern "C" int ...(class S const* __this) { return __this->x(); } }
    );
    assert_cc_not_matches!(
        rs_api_impl,
        quote! { extern "C" void ...(class S* __this, int x) { __this->set_x(x); } }
    );
    Ok(())
}

#[gtest]
fn test_thunkless_accessors_owned_pointer() -> Result<()> {
    let proto = ir_proto_from_cc(
        r#"
        #pragma clang lifetime_elision
        struct [[clang::annotate("crubit_owned_pointee", "OwnedTarget")]] Target {
            int v;
        };
        using OwnedTargetPtr = Target* [[clang::annotate_type("crubit_owned_pointer")]];
        class S {
         public:
          OwnedTargetPtr p() const { return p_; }
         private:
          OwnedTargetPtr p_;
        };
        "#,
    )?;
    let ir = make_test_ir_dependency(&proto, Some("thunkless_accessors"))?;
    let BindingsTokens { rs_api, rs_api_impl } = generate_bindings_tokens_for_test(ir)?;
    assert_rs_not_matches!(rs_api, quote! { (&raw const *__this) });
    assert_cc_matches!(
        rs_api_impl,
        quote! { extern "C" struct Target* ...(class S const* __this) { return __this->p(); } }
    );
    Ok(())
}

#[gtest]
fn test_thunkless_accessors_non_const_getter() -> Result<()> {
    let proto = ir_proto_from_cc(
        r#"
        class S {
         public:
          int x() { return x_; }
         private:
          int x_;
        };
        "#,
    )?;
    let ir = make_test_ir_dependency(&proto, Some("thunkless_accessors"))?;
    let BindingsTokens { rs_api, rs_api_impl } = generate_bindings_tokens_for_test(ir)?;
    assert_rs_matches!(
        rs_api,
        quote! {
            (&raw const *__this).cast::<::ffi_11::c_int>().read()
        }
    );
    // Match on the thunk body rather than on the thunk name, because the
    // latter is derived from the target-specific mangled name.
    assert_cc_not_matches!(
        rs_api_impl,
        quote! { extern "C" int ...(class S* __this) { return __this->x(); } }
    );
    Ok(())
}

#[gtest]
fn test_thunkless_accessors_disabled() -> Result<()> {
    let BindingsTokens { rs_api, rs_api_impl } = generate_bindings_tokens_from_cc(
        r#"
        class S {
         public:
          int x() const { return x_; }
          void set_x(int x) { x_ = x; }
         private:
          int x_;
        };
        "#,
    )?;
    assert_rs_not_matches!(
        rs_api,
        quote! {
            (&raw const *__this).cast::<::ffi_11::c_int>().read()
        }
    );
    // Match on the thunk bodies rather than on the thunk names, because the
    // latter are derived from the target-specific mangled names.
    assert_cc_matches!(
        rs_api_impl,
        quote! { extern "C" int ...(class S const* __this) { return __this->x(); } }
    );
    assert_cc_matches!(
        rs_api_impl,
        quote! { extern "C" void ...(class S* __this, int x) { __this->set_x(x); } }
    );
    Ok(())
}

#[gtest]
fn test_thunkless_accessors_pointer_types() -> Result<()> {
    let proto = ir_proto_from_cc(
        r#"
        class S {
         public:
          int* p() const { return p_; }
          void set_p(int* p) { p_ = p; }
         private:
          int* p_;
        };
        class T {
         public:
          const S* s() const { return s_; }
          void set_s(const S* s) { s_ = s; }
         private:
          const S* s_;
        };
        "#,
    )?;
    let ir = make_test_ir_dependency(&proto, Some("thunkless_accessors"))?;
    let BindingsTokens { rs_api, rs_api_impl } = generate_bindings_tokens_for_test(ir)?;
    // Note the absence of an `as` cast: the field type is required to be exactly the type used in
    // the API, so the pointer is copied verbatim.
    assert_rs_matches!(
        rs_api,
        quote! {
            (&raw const *__this).cast::<*mut ::ffi_11::c_int>().read()
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            unsafe {
                (&raw mut *__this).cast::<*mut ::ffi_11::c_int>().write(p)
            }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            (&raw const *__this).cast::<*const crate::S>().read()
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            unsafe {
                (&raw mut *__this).cast::<*const crate::S>().write(s)
            }
        }
    );
    // Match on the calls that the thunks would contain rather than on the thunk names, because
    // the latter are derived from the target-specific mangled names.
    assert_cc_not_matches!(rs_api_impl, quote! { __this->p() });
    assert_cc_not_matches!(rs_api_impl, quote! { __this->set_p(p) });
    assert_cc_not_matches!(rs_api_impl, quote! { __this->s() });
    assert_cc_not_matches!(rs_api_impl, quote! { __this->set_s(s) });
    Ok(())
}

#[gtest]
fn test_thunkless_accessors_non_unpin_type() -> Result<()> {
    let proto = ir_proto_from_cc(
        r#"
        #pragma clang lifetime_elision
        class NonTrivial {
         public:
          ~NonTrivial() {}
          NonTrivial* p() const { return p_; }
          NonTrivial* mut_p() { return p_; }
          void set_p(NonTrivial* p) { p_ = p; }
         private:
          NonTrivial* p_;
        };
        "#,
    )?;
    let ir = make_test_ir_dependency(&proto, Some("thunkless_accessors"))?;
    let BindingsTokens { rs_api, rs_api_impl } = generate_bindings_tokens_for_test(ir)?;
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn p<'a>(__this: &'a crate::NonTrivial) -> *mut crate::NonTrivial {
                unsafe {
                    (&raw const *__this).cast::<*mut crate::NonTrivial>().read()
                }
            }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn mut_p<'a>(
                __this: ::core::pin::Pin<&'a mut crate::NonTrivial>
            ) -> *mut crate::NonTrivial {
                unsafe {
                    (&raw const *__this).cast::<*mut crate::NonTrivial>().read()
                }
            }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            pub unsafe fn set_p<'a>(
                __this: ::core::pin::Pin<&'a mut crate::NonTrivial>,
                p: *mut crate::NonTrivial
            ) {
                unsafe {
                    (&raw mut *::core::pin::Pin::into_inner_unchecked(__this))
                        .cast::<*mut crate::NonTrivial>()
                        .write(p)
                }
            }
        }
    );
    assert_cc_not_matches!(rs_api_impl, quote! { __this->p() });
    assert_cc_not_matches!(rs_api_impl, quote! { __this->mut_p() });
    assert_cc_not_matches!(rs_api_impl, quote! { __this->set_p(p) });
    Ok(())
}

#[gtest]
fn test_thunkless_accessors_in_trait_impl() -> Result<()> {
    let proto = ir_proto_from_cc(
        r#"
        class S {
         public:
          void operator=(int* p) { p_ = p; }
         private:
          int* p_;
        };
        "#,
    )?;
    let ir = make_test_ir_dependency(&proto, Some("thunkless_accessors"))?;
    let BindingsTokens { rs_api, rs_api_impl } = generate_bindings_tokens_for_test(ir)?;
    // A setter can be spelled `operator=`, which is generated into a trait impl rather than an
    // inherent impl. That path reaches `generate_func_body` with a different `impl_kind` and a
    // different `self` argument, so check that the field write is still relative to `self`.
    assert_rs_matches!(
        rs_api,
        quote! {
            impl ::ctor::UnpinAssign<*mut ::ffi_11::c_int> for S {
                #[inline(always)]
                fn unpin_assign(&mut self, p: *mut ::ffi_11::c_int) {
                    unsafe {
                        (&raw mut *self).cast::<*mut ::ffi_11::c_int>().write(p)
                    }
                }
            }
        }
    );
    assert_cc_not_matches!(rs_api_impl, quote! { __this->operator=(p) });
    Ok(())
}

#[gtest]
fn test_thunkless_accessors_void_pointer() -> Result<()> {
    let proto = ir_proto_from_cc(
        r#"
        class S {
         public:
          void* p() const { return p_; }
          void set_p(void* p) { p_ = p; }
         private:
          void* p_;
        };
        "#,
    )?;
    let ir = make_test_ir_dependency(&proto, Some("thunkless_accessors"))?;
    let BindingsTokens { rs_api, rs_api_impl } = generate_bindings_tokens_for_test(ir)?;
    assert_rs_matches!(
        rs_api,
        quote! {
            (&raw const *__this).cast::<*mut ::ffi_11::c_void>().read()
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            unsafe {
                (&raw mut *__this).cast::<*mut ::ffi_11::c_void>().write(p)
            }
        }
    );
    assert_cc_not_matches!(rs_api_impl, quote! { __this->p() });
    assert_cc_not_matches!(rs_api_impl, quote! { __this->set_p(p) });
    Ok(())
}

#[gtest]
fn test_thunkless_accessors_incomplete_pointee() -> Result<()> {
    let proto = ir_proto_from_cc(
        r#"
        class Incomplete;
        class S {
         public:
          Incomplete* p() const { return p_; }
          void set_p(Incomplete* p) { p_ = p; }
         private:
          Incomplete* p_;
        };
        "#,
    )?;
    let ir = make_test_ir_dependency(&proto, Some("thunkless_accessors"))?;
    let BindingsTokens { rs_api, rs_api_impl } = generate_bindings_tokens_for_test(ir)?;
    // The pointee is an incomplete type, which is still a thin pointer, so it can be copied out
    // of the field like any other pointer.
    assert_rs_matches!(
        rs_api,
        quote! {
            (&raw const *__this).cast::<*mut crate::Incomplete>().read()
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            unsafe {
                (&raw mut *__this).cast::<*mut crate::Incomplete>().write(p)
            }
        }
    );
    assert_cc_not_matches!(rs_api_impl, quote! { __this->p() });
    assert_cc_not_matches!(rs_api_impl, quote! { __this->set_p(p) });
    Ok(())
}

#[gtest]
fn test_thunkless_accessors_function_pointer() -> Result<()> {
    let proto = ir_proto_from_cc(
        r#"
        class S {
         public:
          void (*fp() const)() { return fp_; }
          void set_fp(void (*fp)()) { fp_ = fp; }
         private:
          void (*fp_)();
        };
        "#,
    )?;
    let ir = make_test_ir_dependency(&proto, Some("thunkless_accessors"))?;
    let BindingsTokens { rs_api, rs_api_impl } = generate_bindings_tokens_for_test(ir)?;
    // A function pointer is `Copy`, so the getter reads the field directly.
    assert_rs_matches!(
        rs_api,
        quote! {
            (&raw const *__this).cast::<Option<extern "C" fn()>>().read()
        }
    );
    assert_cc_not_matches!(rs_api_impl, quote! { __this->fp() });
    // Only primitives and plain pointers get a thunkless setter.
    assert_rs_not_matches!(rs_api, quote! { (&raw mut *__this) });
    assert_cc_matches!(rs_api_impl, quote! { __this->set_fp(fp) });
    Ok(())
}

#[gtest]
fn test_thunkless_accessors_reference_field() -> Result<()> {
    let proto = ir_proto_from_cc(
        r#"
        class S {
         public:
          int& r() const { return r_; }
          void set_r(int& r) { r_ = r; }
         private:
          int& r_;
        };
        "#,
    )?;
    let ir = make_test_ir_dependency(&proto, Some("thunkless_accessors"))?;
    let BindingsTokens { rs_api, rs_api_impl } = generate_bindings_tokens_for_test(ir)?;
    // Without lifetimes, a C++ reference is mapped to a raw pointer. The storage of a reference
    // member holds the address of its referent, which is what the getter returns, so the getter
    // reads the field directly.
    assert_rs_matches!(
        rs_api,
        quote! {
            (&raw const *__this).cast::<*mut ::ffi_11::c_int>().read()
        }
    );
    assert_cc_not_matches!(rs_api_impl, quote! { __this->r() });
    // But assigning to a reference member assigns through the reference, whereas writing the
    // field would rebind it, so the setter keeps using a thunk.
    assert_rs_not_matches!(rs_api, quote! { (&raw mut *__this) });
    assert_cc_matches!(rs_api_impl, quote! { __this->set_r(*r) });
    Ok(())
}

#[gtest]
fn test_thunkless_accessors_inherited_field() -> Result<()> {
    let proto = ir_proto_from_cc(
        r#"
        class A { public: long pad_; };
        class B { public: int* p_; };
        class D : public A, public B {
         public:
          int* p() const { return p_; }
          void set_p(int* p) { p_ = p; }
        };
        "#,
    )?;
    let ir = make_test_ir_dependency(&proto, Some("thunkless_accessors"))?;
    let BindingsTokens { rs_api, rs_api_impl } = generate_bindings_tokens_for_test(ir)?;
    // The offset of `p_` is relative to the `B` subobject, which is at offset 8 within `D`, so
    // it cannot be applied to a `D`. These accessors must keep using a thunk. (Note that the
    // `assert_cc_matches!`es below also guard against the accessors not being bound at all,
    // which would make this test vacuous.)
    assert_rs_not_matches!(rs_api, quote! { (&raw const *__this) });
    assert_rs_not_matches!(rs_api, quote! { (&raw mut *__this) });
    assert_cc_matches!(rs_api_impl, quote! { __this->p() });
    assert_cc_matches!(rs_api_impl, quote! { __this->set_p(p) });
    Ok(())
}

#[gtest]
fn test_thunkless_accessors_virtual() -> Result<()> {
    let proto = ir_proto_from_cc(
        r#"
        class B {
         public:
          virtual ~B() {}
          virtual int* p() const { return p_; }
          virtual void set_p(int* p) { p_ = p; }
         private:
          int* p_;
        };
        "#,
    )?;
    let ir = make_test_ir_dependency(&proto, Some("thunkless_accessors"))?;
    let BindingsTokens { rs_api, rs_api_impl } = generate_bindings_tokens_for_test(ir)?;
    // Reading the field directly would call `B::p` even when the final overrider is
    // `Derived::p`, so virtual accessors must keep using a thunk and go through the vtable.
    assert_rs_not_matches!(rs_api, quote! { (&raw const *__this) });
    assert_rs_not_matches!(rs_api, quote! { (&raw mut *__this) });
    assert_cc_matches!(rs_api_impl, quote! { __this->p() });
    assert_cc_matches!(rs_api_impl, quote! { __this->set_p(p) });
    Ok(())
}

#[gtest]
fn test_thunkless_accessors_constructor() -> Result<()> {
    let proto = ir_proto_from_cc(
        r#"
        class S {
         public:
          explicit S(int x) { x_ = x; }
         private:
          int x_;
        };
        class N {
         public:
          explicit N(int x) { x_ = x; }
          ~N() {}
         private:
          int x_;
        };
        "#,
    )?;
    let ir = make_test_ir_dependency(&proto, Some("thunkless_accessors"))?;
    let BindingsTokens { rs_api, rs_api_impl } = generate_bindings_tokens_for_test(ir)?;
    // The bodies of these constructors have the same shape as a setter's, but a constructor
    // initializes a new object rather than updating an existing one, so both keep their thunk.
    assert_rs_matches!(rs_api, quote! { crate::detail::...(&raw mut tmp as *mut _, x); });
    assert_rs_matches!(
        rs_api,
        quote! { crate::detail::...(__crubit_dest as *mut ::core::ffi::c_void, x); }
    );
    assert_cc_matches!(
        rs_api_impl,
        quote! { extern "C" void ...(class S* __this, int x) { crubit::construct_at(__this, x); } }
    );
    assert_cc_matches!(
        rs_api_impl,
        quote! { extern "C" void ...(class N* __this, int x) { crubit::construct_at(__this, x); } }
    );
    Ok(())
}

#[gtest]
fn test_thunkless_accessors_underaligned_field() -> Result<()> {
    let proto = ir_proto_from_cc(
        r#"
        #pragma pack(push, 1)
        class P {
         public:
          int* p() const { return p_; }
          void set_p(int* p) { p_ = p; }
          char c() const { return c_; }
         private:
          char c_;
          int* p_;
        };
        #pragma pack(pop)
        class __attribute__((packed)) Q {
         public:
          int* q() const { return q_; }
          void set_q(int* q) { q_ = q; }
         private:
          int* q_;
        };
        "#,
    )?;
    let ir = make_test_ir_dependency(&proto, Some("thunkless_accessors"))?;
    let BindingsTokens { rs_api, rs_api_impl } = generate_bindings_tokens_for_test(ir)?;
    // Under `#pragma pack(1)`, `p_` is at byte offset 1, so a typed read or write of a
    // `*mut c_int` there would be misaligned, which is UB in Rust even where the hardware
    // tolerates it. These accessors must keep using a thunk.
    assert_cc_matches!(rs_api_impl, quote! { __this->p() });
    assert_cc_matches!(rs_api_impl, quote! { __this->set_p(p) });
    // `q_` is at offset 0, but a packed `Q` is only 1-byte aligned, so `q_` is misaligned whenever
    // `Q` is. These accessors must keep using a thunk too.
    assert_cc_matches!(rs_api_impl, quote! { __this->q() });
    assert_cc_matches!(rs_api_impl, quote! { __this->set_q(q) });
    // `char` is always aligned, so it still gets a direct read: this also confirms that packed
    // records are supported and that the assertions above are not vacuous.
    assert_rs_matches!(
        rs_api,
        quote! {
            (&raw const *__this).cast::<::ffi_11::c_char>().read()
        }
    );
    assert_cc_not_matches!(rs_api_impl, quote! { __this->c() });
    assert_rs_not_matches!(rs_api, quote! { (&raw mut *__this) });
    Ok(())
}

#[gtest]
fn test_thunkless_accessors_free_getter_receiver() -> Result<()> {
    let proto = ir_proto_from_cc(
        r#"
        #pragma clang lifetime_elision
        class A { public: long pad_; };
        class B { public: int x_; };
        class D : public A, public B {};
        struct R { int x_; };
        inline int by_ref_x(const R& r) { return r.x_; }
        inline int by_value_x(R r) { return r.x_; }
        inline int inherited_x(const D& d) { return d.x_; }
        "#,
    )?;
    let ir = make_test_ir_dependency(&proto, Some("thunkless_accessors"))?;
    let BindingsTokens { rs_api, rs_api_impl } = generate_bindings_tokens_for_test(ir)?;
    assert_rs_matches!(
        rs_api,
        quote! {
            (&raw const *r).cast::<::ffi_11::c_int>().read()
        }
    );
    assert_cc_not_matches!(rs_api_impl, quote! { by_ref_x });
    // A by-value receiver is the caller's own copy of the argument, which is not a C++ object at
    // all for a bridged type, and whose destructor must run for a non-trivially-destructible one.
    assert_cc_matches!(rs_api_impl, quote! { by_value_x });
    // `x_` is at offset 8 within `D`, but at offset 0 within `B`.
    assert_cc_matches!(rs_api_impl, quote! { inherited_x });
    Ok(())
}

#[gtest]
fn test_thunkless_constructor_trivial() -> Result<()> {
    let proto = ir_proto_from_cc(
        r#"
        struct Implicit { int x; const int* p; };
        struct Defaulted { Defaulted() = default; int x; };
        struct NotUnpin { ~NotUnpin() {} int x; };
        template <typename T> struct Template { T x; };
        using TemplateInt = Template<int>;
        "#,
    )?;
    let ir = make_test_ir_dependency(&proto, Some("thunkless_accessors"))?;
    let BindingsTokens { rs_api, rs_api_impl } = generate_bindings_tokens_for_test(ir)?;
    assert_rs_matches!(
        rs_api,
        quote! {
            impl Default for Implicit {
                #[inline(always)]
                fn default() -> Self {
                    unsafe { ::core::mem::MaybeUninit::<Self>::zeroed().assume_init() }
                }
            }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            impl Default for Defaulted {
                #[inline(always)]
                fn default() -> Self {
                    unsafe { ::core::mem::MaybeUninit::<Self>::zeroed().assume_init() }
                }
            }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            unsafe {
                ::ctor::FnCtor::new(move |__crubit_dest: *mut Self| {
                    __crubit_dest.write_bytes(0, 1);
                })
            }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            impl Default for TemplateInt {
                #[inline(always)]
                fn default() -> Self {
                    unsafe { ::core::mem::MaybeUninit::<Self>::zeroed().assume_init() }
                }
            }
        }
    );
    // None of the default constructors needs a thunk.
    assert_cc_not_matches!(rs_api_impl, quote! { crubit::construct_at(__this) });
    Ok(())
}

#[gtest]
fn test_thunkless_constructor_nontrivial() -> Result<()> {
    let proto = ir_proto_from_cc(
        r#"
        struct WithInitializer { int x = 1; };
        struct UserProvided { UserProvided() {} int x; };
        struct Polymorphic { virtual ~Polymorphic(); int x; };
        "#,
    )?;
    let ir = make_test_ir_dependency(&proto, Some("thunkless_accessors"))?;
    let BindingsTokens { rs_api, rs_api_impl } = generate_bindings_tokens_for_test(ir)?;
    assert_rs_not_matches!(rs_api, quote! { zeroed().assume_init() });
    assert_rs_not_matches!(rs_api, quote! { write_bytes });
    assert_cc_matches!(
        rs_api_impl,
        quote! {
            extern "C" void ...(struct WithInitializer* __this) { crubit::construct_at(__this); }
        }
    );
    assert_cc_matches!(
        rs_api_impl,
        quote! {
            extern "C" void ...(struct UserProvided* __this) { crubit::construct_at(__this); }
        }
    );
    assert_cc_matches!(
        rs_api_impl,
        quote! {
            extern "C" void ...(struct Polymorphic* __this) { crubit::construct_at(__this); }
        }
    );
    Ok(())
}

#[gtest]
fn test_thunkless_constructor_disabled() -> Result<()> {
    let BindingsTokens { rs_api, rs_api_impl } =
        generate_bindings_tokens_from_cc("struct S { int x; };")?;
    assert_rs_not_matches!(rs_api, quote! { zeroed().assume_init() });
    assert_cc_matches!(
        rs_api_impl,
        quote! { extern "C" void ...(struct S* __this) { crubit::construct_at(__this); } }
    );
    Ok(())
}

#[gtest]
fn test_variadic_requiring_cc_thunk_skipped() -> Result<()> {
    let BindingsTokens { rs_api, rs_api_impl } =
        generate_bindings_tokens_from_cc("inline void variadic_fn(const char* s, ...) {}")?;
    assert_rs_not_matches!(rs_api, quote! { variadic_fn });
    assert_cc_not_matches!(rs_api_impl, quote! { variadic_fn });
    Ok(())
}

#[gtest]
fn test_enable_if_skipped() -> Result<()> {
    let BindingsTokens { rs_api, rs_api_impl } = generate_bindings_tokens_from_cc(
        r#"
        void enable_if_func() __attribute__((enable_if(true, "")));
        "#,
    )?;
    assert_rs_not_matches!(rs_api, quote! { enable_if_func });
    assert_cc_not_matches!(rs_api_impl, quote! { enable_if_func });
    Ok(())
}

#[gtest]
fn test_diagnose_if_skipped() -> Result<()> {
    let BindingsTokens { rs_api, rs_api_impl } = generate_bindings_tokens_from_cc(
        r#"
        void diagnose_if_func() __attribute__((diagnose_if(true, "", "warning")));
        "#,
    )?;
    assert_rs_not_matches!(rs_api, quote! { diagnose_if_func });
    assert_cc_not_matches!(rs_api_impl, quote! { diagnose_if_func });
    Ok(())
}

#[gtest]
fn test_return_type_only_lifetime_captured() -> Result<()> {
    // In assume_lifetimes mode, a struct with a reference member gets an inferred lifetime.
    // A function returning it should capture this lifetime.
    let BindingsTokens { rs_api, .. } = generate_bindings_tokens_from_assumed_lifetimes_cc(
        r#"
        struct LIFETIME_PARAMS("a") View final {
            const int& ptr;
        };
        View MakeView();
        "#,
    )?;

    // Verify that MakeView has a lifetime parameter in its signature.
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn MakeView < ... > () -> crate :: View < ... >
        }
    );

    Ok(())
}

#[gtest]
fn test_pub_crate_function() -> Result<()> {
    let BindingsTokens { rs_api, .. } = generate_bindings_tokens_from_cc(
        r#"[[clang::annotate("crubit_pub_crate")]] int Add(int a, int b);"#,
    )?;
    assert_rs_matches!(
        rs_api,
        quote! {
            #[inline(always)]
            pub(crate) fn Add(a: ::ffi_11::c_int, b: ::ffi_11::c_int) -> ::ffi_11::c_int {
                unsafe { crate::detail::...(a, b) }
            }
        }
    );
    assert_rs_not_matches!(rs_api, quote! { pub fn Add });
    Ok(())
}

#[gtest]
fn test_pub_crate_method() -> Result<()> {
    let BindingsTokens { rs_api, .. } = generate_bindings_tokens_from_cc(
        r#"
        struct MyStruct {
            [[clang::annotate("crubit_pub_crate")]] void Method();
        };
        "#,
    )?;
    assert_rs_matches!(
        rs_api,
        quote! {
            impl MyStruct {
                ...
                #[inline(always)]
                pub(crate) unsafe fn Method(__this: *mut Self) {
                    unsafe { self::my_struct::Method(__this) }
                }
            }
        }
    );
    assert_rs_not_matches!(rs_api, quote! { pub unsafe fn Method });
    Ok(())
}

#[gtest]
fn test_method_free_function_is_do_not_bind() -> Result<()> {
    let BindingsTokens { rs_api, .. } = generate_bindings_tokens_from_cc(
        r#"
        struct MyStruct {
            void Method();
        };
        "#,
    )?;
    assert_rs_matches!(
        rs_api,
        quote! {
            pub mod my_struct {
                ...
                #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
                #[inline(always)]
                pub unsafe fn Method(__this: *mut crate::MyStruct) { ... }
            }
        }
    );
    Ok(())
}

/// `View<int& $a>` and `View<int& $b>` share the specialization `View<int&>`, so it takes a
/// lifetime parameter on behalf of its template argument, and each use binds it to the lifetime
/// written on the argument. The bindings match those of a non-template record with
/// `LIFETIME_PARAMS("a")`.
#[gtest]
fn test_template_argument_lifetime_is_bound() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_assumed_lifetimes_cc(
        r#"
        template <class T> struct View { View(); T value; };
        // Contract: the returned `View` borrows from `x`, NOT from `y`.
        View<int& $a> make(int& $a x, int& $b y);
        void take(View<int& $a> v);
        View<int&> make_elided(int& x);
        "#,
    )?
    .rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            pub struct __CcTemplateInst4ViewIRiE<'T> {
                ...
                __marker_T: ::core::marker::PhantomData<fn(&'T ()) -> &'T ()>,
            }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn make<'a, 'b>(
                x: &'a mut ::ffi_11::c_int,
                y: &'b mut ::ffi_11::c_int
            ) -> crate::zz_template_instantiations::__CcTemplateInst4ViewIRiE<'a> { ... }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            pub unsafe fn take<'a>(v: crate::zz_template_instantiations::__CcTemplateInst4ViewIRiE<'a>) { ... }
        }
    );
    // An unannotated use gets the default lifetime rules, as `int&` itself would.
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn make_elided<'x>(x: &'x mut ::ffi_11::c_int)
                -> crate::zz_template_instantiations::__CcTemplateInst4ViewIRiE<'x> { ... }
        }
    );
    Ok(())
}

/// The template argument can be any type with one lifetime, including a record with
/// `LIFETIME_PARAMS` or another such specialization. Then the lifetime also reaches the field,
/// which is spelled as the template parameter.
#[gtest]
fn test_template_argument_lifetime_reaches_record_field() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_assumed_lifetimes_cc(
        r#"
        struct LIFETIME_PARAMS("a") Obj { Obj(); int* $a p; };
        template <class T> struct View { View(); T value; };
        View<Obj $a> make_obj(Obj $a x, Obj $b y);
        View<View<int& $a>> make_nested(int& $a x, int& $b y);
        "#,
    )?
    .rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            pub struct __CcTemplateInst4ViewI3ObjE<'T> {
                ...
                pub value: crate::Obj<'T>,
                ...
            }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            pub struct __CcTemplateInst4ViewIS_IRiEE<'T> {
                ...
                pub value: crate::zz_template_instantiations::__CcTemplateInst4ViewIRiE<'T>,
                ...
            }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            pub unsafe fn make_obj<'a, 'b>(x: crate::Obj<'a>, y: crate::Obj<'b>)
                -> crate::zz_template_instantiations::__CcTemplateInst4ViewI3ObjE<'a> { ... }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn make_nested<'a, 'b>(
                x: &'a mut ::ffi_11::c_int,
                y: &'b mut ::ffi_11::c_int
            ) -> crate::zz_template_instantiations::__CcTemplateInst4ViewIS_IRiEE<'a> { ... }
        }
    );
    Ok(())
}

/// Constructors of a specialization with a lifetime parameter for its template argument must
/// constrain it, and member and friend functions keep it when they take or return the
/// specialization. Otherwise safe Rust could build a `Box<'static>` from a short-lived reference,
/// or exchange the contents of a `Box<'a>` and a `Box<'b>`.
#[gtest]
fn test_template_argument_lifetime_is_constrained() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_assumed_lifetimes_cc(
        r#"
        template <class T>
        class [[clang::annotate("crubit_always_instantiate")]] Unconstrained {
         public:
          explicit Unconstrained(int& other) : value_(other) {}
          T get() const { return value_; }
         private:
          T value_;
        };
        Unconstrained<int&> make_unconstrained(int& x);
        template <class T>
        class [[clang::annotate("crubit_always_instantiate")]] Box {
         public:
          explicit Box(const T& t) : value_(t) {}
          void swap(Box& other) {}
          friend void swap(Box& a, Box& b) {}
          T get() const { return value_; }
         private:
          T value_;
        };
        Box<int&> make(int& x);
        "#,
    )?
    .rs_api;
    // `Unconstrained(int& other)` doesn't say how `other` relates to `'T`.
    assert_rs_matches!(rs_api, quote! { pub struct __CcTemplateInst13UnconstrainedIRiE<'T> });
    assert_rs_not_matches!(
        rs_api,
        quote! { From<&'other mut ::ffi_11::c_int> for __CcTemplateInst13UnconstrainedIRiE }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            impl<'T> From<&'T mut ::ffi_11::c_int> for __CcTemplateInst3BoxIRiE<'T> { ... }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn swap<'__this, 'other>(&'__this mut self, other: &'other mut Self) { ... }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn swap<'T, 'a, 'b>(
                a: &'a mut crate::zz_template_instantiations::__CcTemplateInst3BoxIRiE<'T>,
                b: &'b mut crate::zz_template_instantiations::__CcTemplateInst3BoxIRiE<'T>
            ) { ... }
        }
    );
    Ok(())
}
#[gtest]
fn test_function_with_unsafe_template_param_std_vector() -> Result<()> {
    let proto = ir_proto_from_cc(
        r#"
        namespace std {
        template <typename T>
        class allocator {};
        template <typename T, typename Alloc = allocator<T>>
        class vector final {};
        }
        void AcceptVectorOfPointers(std::vector<int*> vec);
        "#,
    )?;
    let ir = make_test_ir_dependency(&proto, Some("unsafe_template_params"))?;
    let BindingsTokens { rs_api, .. } = generate_bindings_tokens_for_test(ir)?;
    assert_rs_matches!(
        rs_api,
        quote! {
            #[inline(always)]
            pub unsafe fn AcceptVectorOfPointers(vec: ::cc_std::std::vector::<*mut ::ffi_11::c_int>) {
                ...
            }
        }
    );
    let doc = rs_api.to_string();
    expect_true!(doc.contains(
        "The caller must ensure that the following unsafe arguments are not misused by the function"
    ));
    expect_true!(doc.contains("`vec`: template parameter is unsafe: raw pointer"));
    Ok(())
}

#[gtest]
fn test_function_with_unsafe_template_param_disabled_by_default() -> Result<()> {
    let proto = ir_proto_from_cc(
        r#"
        namespace std {
        template <typename T>
        class allocator {};
        template <typename T, typename Alloc = allocator<T>>
        class vector final {};
        }
        void AcceptVectorOfPointers(std::vector<int*> vec);
        "#,
    )?;
    let ir = make_test_ir(&proto)?;
    let BindingsTokens { rs_api, .. } = generate_bindings_tokens_for_test(ir)?;
    assert_rs_matches!(
        rs_api,
        quote! {
            #[inline(always)]
            pub fn AcceptVectorOfPointers(vec: ::cc_std::std::vector::<*mut ::ffi_11::c_int>) {
                ...
            }
        }
    );
    assert_rs_not_matches!(rs_api, quote! { pub unsafe fn AcceptVectorOfPointers });
    Ok(())
}

#[gtest]
fn test_function_with_safe_template_param_std_vector() -> Result<()> {
    let proto = ir_proto_from_cc(
        r#"
        namespace std {
        template <typename T>
        class allocator {};
        template <typename T, typename Alloc = allocator<T>>
        class vector final {};
        }
        void AcceptVectorOfInts(std::vector<int> vec);
        "#,
    )?;
    let ir = make_test_ir_dependency(&proto, Some("unsafe_template_params"))?;
    let BindingsTokens { rs_api, .. } = generate_bindings_tokens_for_test(ir)?;
    assert_rs_matches!(
        rs_api,
        quote! {
            #[inline(always)]
            pub fn AcceptVectorOfInts(vec: ::cc_std::std::vector::<::ffi_11::c_int>) {
                ...
            }
        }
    );
    assert_rs_not_matches!(rs_api, quote! { pub unsafe fn AcceptVectorOfInts });
    Ok(())
}

#[gtest]
fn test_function_with_unsafe_template_param_std_optional() -> Result<()> {
    let proto = ir_proto_from_cc(
        r#"
        namespace std {
        template <typename T>
        class optional final {};
        }
        void AcceptOptionalOfPointers(std::optional<const int*> opt);
        "#,
    )?;
    let ir = make_test_ir_dependency(&proto, Some("unsafe_template_params"))?;
    let BindingsTokens { rs_api, .. } = generate_bindings_tokens_for_test(ir)?;
    assert_rs_matches!(
        rs_api,
        quote! {
            #[inline(always)]
            pub unsafe fn AcceptOptionalOfPointers(
                opt: ::cc_std::std::trivial_optional::<*const ::ffi_11::c_int>
            ) {
                ...
            }
        }
    );
    let doc = rs_api.to_string();
    assert!(doc.contains(
        "The caller must ensure that the following unsafe arguments are not misused by the function"
    ));
    assert!(doc.contains("`opt`: template parameter is unsafe: raw pointer"));
    Ok(())
}

#[gtest]
fn test_function_with_unsafe_template_param_existing_rust_type() -> Result<()> {
    let proto = ir_proto_from_cc(
        r#"
        namespace crubit::rust_type {
        template <typename...>
        struct Args {};
        }
        template <typename T>
        struct [[clang::annotate("crubit_internal_rust_type", "RustContainer<{}>", crubit::rust_type::Args<T>())]] Container final {};
        void AcceptContainerOfPointers(Container<int*> c);
        "#,
    )?;
    let ir = make_test_ir_dependency(&proto, Some("unsafe_template_params"))?;
    let BindingsTokens { rs_api, .. } = generate_bindings_tokens_for_test(ir)?;
    assert_rs_matches!(
        rs_api,
        quote! {
            #[inline(always)]
            pub unsafe fn AcceptContainerOfPointers(c: crate::RustContainer<*mut ::ffi_11::c_int>) {
                ...
            }
        }
    );
    let doc = rs_api.to_string();
    expect_true!(doc.contains(
        "The caller must ensure that the following unsafe arguments are not misused by the function"
    ));
    expect_true!(doc.contains("`c`: template parameter is unsafe: raw pointer"));
    Ok(())
}

#[gtest]
fn test_existing_rust_type_with_lifetime_and_type_args() -> Result<()> {
    let BindingsTokens { rs_api, .. } = generate_bindings_tokens_from_assumed_lifetimes_cc(
        r#"
        namespace crubit::rust_type {
        template <typename...>
        struct Args {};
        }
        template <typename T>
        struct [[clang::annotate("crubit_internal_rust_type", "MyType<{'a}, {}>", crubit::rust_type::Args<T>())]]
               LIFETIME_PARAMS("a")
               MyType final {};

        MyType<int> $static ReturnStatic();
        MyType<int> $a BorrowFrom(const int& $a x);
        "#,
    )?;
    assert_rs_matches!(
        rs_api,
        quote! {
            #[inline(always)]
            pub fn ReturnStatic() -> crate::MyType<'static, ::ffi_11::c_int> {
                ...
            }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            #[inline(always)]
            pub fn BorrowFrom<'a>(x: &'a ::ffi_11::c_int) -> crate::MyType<'a, ::ffi_11::c_int> {
                ...
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_existing_rust_type_lifetimes_assumed_lifetimes() -> Result<()> {
    let BindingsTokens { rs_api, .. } = generate_bindings_tokens_from_assumed_lifetimes_cc(
        r#"
        struct [[clang::annotate("crubit_internal_rust_type", "::dyn_future::DynFuture<{'a}>")]]
               LIFETIME_PARAMS("a")
               DynFuture final {};
        using StaticDynFuture [[clang::annotate("crubit_internal_rust_type", "::dyn_future::StaticDynFuture")]] = DynFuture;
        using DynFutureAlias [[clang::annotate("crubit_internal_rust_type", "::dyn_future::DynFuture<{'a}>")]]
                             LIFETIME_PARAMS("a") = DynFuture;
        using PlainAssumeAlias = DynFuture;

        struct [[clang::annotate("crubit_internal_rust_type", "::my_crate::Pair<{'a}, {'b}>")]]
               LIFETIME_PARAMS("a", "b")
               Pair final {};

        struct [[clang::annotate("crubit_internal_rust_type", "::my_crate::View")]]
               LIFETIME_PARAMS("a")
               View final {};

        DynFuture $static ReturnStatic();
        DynFuture ReturnUnannotated();
        DynFuture ReturnAmbiguous(const int& x, const int& y);
        PlainAssumeAlias ReturnAmbiguousPlainAlias(const int& x, const int& y);
        PlainAssumeAlias $a ReturnAliasedPlainAlias(const int& $a x);
        DynFuture ReturnElided(const int& x);
        DynFutureAlias $a ReturnAlias(const int& $a x);
        StaticDynFuture ReturnStaticAlias();
        void TakeElided(DynFuture f);
        void TakeUnknown(DynFuture [[clang::annotate_type("lifetime", "unknown")]] f);
        Pair $a $b MakePair(const int& $a x, const int& $b y);
        View $a MakeView(const int& $a x);
        "#,
    )?;
    assert_rs_matches!(
        rs_api,
        quote! {
            pub type PlainAssumeAlias<'__alias0> = ::dyn_future::DynFuture<'__alias0>;
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn ReturnStatic() -> ::dyn_future::DynFuture<'static>
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn ReturnUnannotated<'lt>() -> ::dyn_future::DynFuture<'lt>
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            pub unsafe fn ReturnAmbiguous<'x, 'y>(
                x: &'x ::ffi_11::c_int,
                y: &'y ::ffi_11::c_int
            ) -> ::crubit_support::Unsafe<::dyn_future::DynFuture<'static>>
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            pub unsafe fn ReturnAmbiguousPlainAlias<'x, 'y>(
                x: &'x ::ffi_11::c_int,
                y: &'y ::ffi_11::c_int
            ) -> ::crubit_support::Unsafe<crate::PlainAssumeAlias<'static>>
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn ReturnAliasedPlainAlias<'a>(x: &'a ::ffi_11::c_int) -> crate::PlainAssumeAlias<'a>
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn ReturnElided<'x>(x: &'x ::ffi_11::c_int) -> ::dyn_future::DynFuture<'x>
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn ReturnAlias<'a>(x: &'a ::ffi_11::c_int) -> ::dyn_future::DynFuture<'a>
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn ReturnStaticAlias() -> ::dyn_future::StaticDynFuture
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn TakeElided<'f>(f: ::dyn_future::DynFuture<'f>)
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            pub unsafe fn TakeUnknown(f: ::crubit_support::Unsafe<::dyn_future::DynFuture<'static>>)
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn MakePair<'a, 'b>(x: &'a ::ffi_11::c_int, y: &'b ::ffi_11::c_int) -> ::my_crate::Pair<'a, 'b>
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn MakeView<'a>(x: &'a ::ffi_11::c_int) -> ::my_crate::View<'a>
        }
    );
    Ok(())
}

#[gtest]
fn test_existing_rust_type_lifetimes_no_assumed_lifetimes() -> Result<()> {
    let BindingsTokens { rs_api, .. } = generate_bindings_tokens_from_cc(
        r#"
        namespace crubit::rust_type {
        template <typename...>
        struct Args {};
        }
        struct [[clang::annotate("crubit_internal_rust_type", "::dyn_future::DynFuture<{'a}>")]]
               [[clang::annotate("lifetime_params", "a")]]
               DynFuture final {};
        template <typename T>
        struct [[clang::annotate("crubit_internal_rust_type", "::status::absl::NewStatusOr<{}>",
                                 crubit::rust_type::Args<T>())]]
               StatusOr final {
          T value;
        };
        using PlainAlias = DynFuture;

        struct Holder {
          DynFuture f;
        };

        DynFuture ReturnFuture();
        void TakeFuture(DynFuture f);
        PlainAlias ReturnPlainAlias();
        void TakePlainAlias(PlainAlias f);
        void TakeFuturePtr(DynFuture* f);
        StatusOr<DynFuture> ReturnStatusOr();
        void TakeStatusOr(StatusOr<DynFuture> s);
        "#,
    )?;
    assert_rs_matches!(
        rs_api,
        quote! {
            pub type PlainAlias = ::crubit_support::Unsafe<::dyn_future::DynFuture<'static>>;
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            pub struct Holder {
                pub f: ::crubit_support::Unsafe<::dyn_future::DynFuture<'static>>,
            }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            pub unsafe fn ReturnFuture() -> ::crubit_support::Unsafe<::dyn_future::DynFuture<'static>>
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            pub unsafe fn TakeFuture(f: ::dyn_future::DynFuture<'_>)
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            pub unsafe fn ReturnPlainAlias() -> crate::PlainAlias
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            pub unsafe fn TakePlainAlias(f: crate::PlainAlias)
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            pub unsafe fn TakeFuturePtr(f: *mut ::crubit_support::Unsafe<::dyn_future::DynFuture<'static>>)
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            pub unsafe fn ReturnStatusOr() -> ::status::absl::NewStatusOr<::crubit_support::Unsafe<::dyn_future::DynFuture<'static>>>
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            pub unsafe fn TakeStatusOr(s: ::status::absl::NewStatusOr<::crubit_support::Unsafe<::dyn_future::DynFuture<'static>>>)
        }
    );
    // A function is `unsafe` only because of its result: the safety doc says what the caller
    // must ensure about the result.
    let doc = rs_api.to_string();
    expect_true!(doc.contains(
        "The return value borrows data whose lifetime Crubit does not know. The caller must ensure \
         that the borrowed data outlives the return value: unwrap it \
         (`::crubit_support::Unsafe::into_inner`) or drop it while that data is still alive."
    ));
    Ok(())
}

#[gtest]
fn test_std_pair_preserves_explicit_lifetime_on_element() -> Result<()> {
    let BindingsTokens { rs_api, .. } = generate_bindings_tokens_from_assumed_lifetimes_cc(
        r#"
        namespace std {
            template <typename T1, typename T2>
            struct pair {
                T1 first;
                T2 second;
            };
        }

        struct LIFETIME_PARAMS("a") View final {
            int value;
        };

        std::pair<int* _Nonnull, View $a> P1(int& $a x);
        void P2(std::pair<int* _Nonnull, View $a> p);
        void P3(std::pair<int*, View $a> p);
        "#,
    )?;

    assert_rs_matches!(
        rs_api,
        quote! {
            fn P1<'a>(x: &'a mut ::ffi_11::c_int) -> (*mut ::ffi_11::c_int, crate::View<'a>)
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            fn P2<'a>(p: (*mut ::ffi_11::c_int, crate::View<'a>))
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            fn P3<'a>(p: (*mut ::ffi_11::c_int, crate::View<'a>))
        }
    );
    Ok(())
}

#[gtest]
fn test_c_array_function_decay_and_omission() -> Result<()> {
    let proto = ir_proto_from_cc(
        r#"
        using Arr = int[4];
        void take_decayed(int x[4]);
        void take_decayed_const(const int x[4]);
        void take_decayed_alias(Arr x);

        void take_array_ref(int (&x)[4]);
        void take_const_array_ref(const int (&x)[4]);
        void take_array_ptr(int (*x)[4]);
        void take_multidim_param(int x[2][4]);
        void take_alias_ref(Arr& x);
        void take_alias_ptr(Arr* x);
        Arr* return_array_ptr();
        void take_fn_ptr_with_array(void (*cb)(int (&)[4]));
        "#,
    )?;
    let ir = make_test_ir(&proto)?;
    let BindingsTokens { rs_api, .. } = generate_bindings_tokens_for_test(ir)?;

    // 1D C++ array value parameters decay to raw pointers and remain supported.
    assert_rs_matches!(
        rs_api,
        quote! {
            #[inline(always)]
            pub unsafe fn take_decayed(x: *mut ::ffi_11::c_int) { ... }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            #[inline(always)]
            pub unsafe fn take_decayed_const(x: *const ::ffi_11::c_int) { ... }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            #[inline(always)]
            pub unsafe fn take_decayed_alias(x: *mut ::ffi_11::c_int) { ... }
        }
    );

    // Non-decayed array references, pointers to arrays, multidimensional array parameters,
    // and function pointers containing array types are not supported and are omitted.
    assert_rs_not_matches!(rs_api, quote! { fn take_array_ref });
    assert_rs_not_matches!(rs_api, quote! { fn take_const_array_ref });
    assert_rs_not_matches!(rs_api, quote! { fn take_array_ptr });
    assert_rs_not_matches!(rs_api, quote! { fn take_multidim_param });
    assert_rs_not_matches!(rs_api, quote! { fn take_alias_ref });
    assert_rs_not_matches!(rs_api, quote! { fn take_alias_ptr });
    assert_rs_not_matches!(rs_api, quote! { fn return_array_ptr });
    assert_rs_not_matches!(rs_api, quote! { fn take_fn_ptr_with_array });
    Ok(())
}

#[gtest]
fn test_conversion_operator_enabled_by_assume_lifetimes() -> Result<()> {
    let header = "struct Src { int value; explicit operator int() const; };";

    let BindingsTokens { rs_api, .. } = generate_bindings_tokens_from_assumed_lifetimes_cc(header)?;
    assert_rs_matches!(
        rs_api,
        quote! {
            impl<'__this> From<&'__this crate::Src> for ::ffi_11::c_int {
                #[inline(always)]
                fn from(args: &'__this crate::Src) -> Self { ... }
            }
        }
    );

    let BindingsTokens { rs_api: rs_api_without_assume_lifetimes, .. } =
        generate_bindings_tokens_from_cc(header)?;
    assert_rs_not_matches!(
        rs_api_without_assume_lifetimes,
        quote! {
            impl ... From<...> for ::ffi_11::c_int
        }
    );
    Ok(())
}

#[gtest]
fn test_conversion_operator_conflicting_ffi_11_type_alias_primitives() -> Result<()> {
    // `char16_t` maps to `u16` and `unsigned short` maps to `::ffi_11::c_ushort` (`pub type
    // c_ushort = u16;`), and similarly `char32_t` (`u32`) collides with `unsigned int`
    // (`::ffi_11::c_uint`, `pub type c_uint = u32;`), as in `absl::uint128` / `absl::int128`.
    // The colliding Rust `From` impls must be detected as ambiguous and omitted while
    // non-colliding conversion operators still receive bindings.
    let BindingsTokens { rs_api, .. } = generate_bindings_tokens_from_assumed_lifetimes_cc(
        r#"
        struct Src {
            int value;
            explicit operator char16_t() const;
            explicit operator unsigned short() const;
            explicit operator char32_t() const;
            explicit operator unsigned int() const;
            explicit operator int() const;
        };
        "#,
    )?;
    assert_rs_matches!(
        rs_api,
        quote! {
            impl<'__this> From<&'__this crate::Src> for ::ffi_11::c_int { ... }
        }
    );
    assert_rs_not_matches!(rs_api, quote! { impl ... From<...> for u16 });
    assert_rs_not_matches!(rs_api, quote! { impl ... From<...> for ::ffi_11::c_ushort });
    assert_rs_not_matches!(rs_api, quote! { impl ... From<...> for u32 });
    assert_rs_not_matches!(rs_api, quote! { impl ... From<...> for ::ffi_11::c_uint });
    Ok(())
}

#[gtest]
fn test_conversion_operator_conflicting_with_converting_constructor() -> Result<()> {
    // When `Dst` has `Dst(const Src&)` and `Src` has `operator Dst() const` in the same target,
    // both would emit `impl<'...> From<&'... crate::Src> for crate::Dst` with different lifetime
    // parameter names (`'b` vs `'__this`). Both must be detected as ambiguous so the generated
    // Rust crate does not fail with E0119.
    let BindingsTokens { rs_api, .. } = generate_bindings_tokens_from_assumed_lifetimes_cc(
        r#"
        struct Src;
        struct Dst {
            int value;
            explicit Dst(const Src& src);
        };
        struct Src {
            int value;
            explicit operator Dst() const;
            explicit operator int() const;
        };
        "#,
    )?;
    assert_rs_not_matches!(rs_api, quote! { impl ... From<...> for crate::Dst });
    assert_rs_not_matches!(rs_api, quote! { impl ... From<...> for Dst });
    assert_rs_matches!(
        rs_api,
        quote! {
            impl<'__this> From<&'__this crate::Src> for ::ffi_11::c_int { ... }
        }
    );
    Ok(())
}

#[gtest]
fn test_conversion_operators_to_multiple_non_path_types() -> Result<()> {
    // Non-path Rust target types such as raw pointers must not collapse to `self_type: None` in
    // `FunctionId` and falsely mark distinct conversion operators as ambiguous.
    let BindingsTokens { rs_api, .. } = generate_bindings_tokens_from_assumed_lifetimes_cc(
        r#"
        struct Src {
            int value;
            explicit operator int*() const;
            explicit operator double*() const;
        };
        "#,
    )?;
    assert_rs_matches!(
        rs_api,
        quote! {
            impl<'__this> From<&'__this crate::Src> for *mut ::ffi_11::c_int { ... }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            impl<'__this> From<&'__this crate::Src> for *mut f64 { ... }
        }
    );
    Ok(())
}

#[gtest]
fn test_conversion_operator_rvalue_to_self_omitted() -> Result<()> {
    let BindingsTokens { rs_api, .. } = generate_bindings_tokens_from_assumed_lifetimes_cc(
        r#"
        struct Src {
            int value;
            explicit operator Src() &&;
        };
        "#,
    )?;
    assert_rs_not_matches!(rs_api, quote! { impl ... From<crate::Src> for crate::Src });
    Ok(())
}

#[gtest]
fn test_conversion_operator_on_record_with_implicit_lifetime() -> Result<()> {
    let BindingsTokens { rs_api, .. } = generate_bindings_tokens_from_assumed_lifetimes_cc(
        r#"
        struct Dst {
            int value;
        };

        struct NonMovableDst {
            int value;
            NonMovableDst(const NonMovableDst&) = delete;
            NonMovableDst(NonMovableDst&&) = delete;
        };

        class DstView {
          public:
            explicit DstView(const int& inner [[clang::lifetimebound]]) : inner_(inner) {}
          private:
            const int& inner_;
        };

        class SrcView {
          public:
            explicit SrcView(const int& inner [[clang::lifetimebound]]) : inner_(inner) {}
            explicit operator Dst() const;
            explicit operator NonMovableDst() const;
            explicit operator DstView() const [[clang::lifetimebound]];
            explicit operator const int&() const [[clang::lifetimebound]];
          private:
            const int& inner_;
        };

        class SrcRvalueView {
          public:
            explicit SrcRvalueView(const int& inner [[clang::lifetimebound]]) : inner_(inner) {}
            explicit operator Dst() &&;
          private:
            const int& inner_;
        };
        "#,
    )?;
    assert_rs_matches!(
        rs_api,
        quote! {
            impl<'__implicit, '__this> From<&'__this crate::SrcView<'__implicit>> for crate::Dst {
                #[inline(always)]
                fn from(args: &'__this crate::SrcView<'__implicit>) -> Self { ... }
            }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            impl<'__implicit, '__this> ::ctor::CtorNew<&'__this crate::SrcView<'__implicit>>
                for crate::NonMovableDst
            {
                type CtorType = ::ctor::Ctor![Self];
                type Error = ::ctor::Infallible;
                #[inline(always)]
                fn ctor_new(args: &'__this crate::SrcView<'__implicit>) -> Self::CtorType { ... }
            }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            impl<'__implicit, '__this> From<&'__this crate::SrcView<'__implicit>>
                for crate::DstView<'__implicit>
            {
                #[inline(always)]
                fn from(args: &'__this crate::SrcView<'__implicit>) -> Self { ... }
            }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            impl<'__implicit, '__this> From<&'__this crate::SrcView<'__implicit>>
                for ::cref::CRef<'__implicit, ::ffi_11::c_int>
            {
                #[inline(always)]
                fn from(args: &'__this crate::SrcView<'__implicit>) -> Self { ... }
            }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            impl<'__implicit> From<crate::SrcRvalueView<'__implicit>> for crate::Dst {
                #[inline(always)]
                fn from(args: crate::SrcRvalueView<'__implicit>) -> Self { ... }
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_conversion_operator_on_record_with_explicit_lifetime_param() -> Result<()> {
    let BindingsTokens { rs_api, .. } = generate_bindings_tokens_from_assumed_lifetimes_cc(
        r#"
        struct LIFETIME_PARAMS("a") View {
            const int* $a ptr;
            explicit operator int() const;
            explicit operator const int& $static() const;
        };
        "#,
    )?;
    assert_rs_matches!(
        rs_api,
        quote! {
            impl<'__this, 'a> From<&'__this crate::View<'a>> for ::ffi_11::c_int {
                #[inline(always)]
                fn from(args: &'__this crate::View<'a>) -> Self { ... }
            }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            impl<'__this, 'a> From<&'__this crate::View<'a>>
                for ::cref::CRef<'static, ::ffi_11::c_int>
            {
                #[inline(always)]
                fn from(args: &'__this crate::View<'a>) -> Self { ... }
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_distinct_pair_instantiations_with_same_bridged_tuple_keep_pinned_drop() -> Result<()> {
    // `std::pair<const std::string, NonTrivial>` and `std::pair<std::string, NonTrivial>` both
    // bridge by value to `(::cc_std::std::string, crate::NonTrivial)`, while behind pointers both
    // also emit distinct unbridged `__CcTemplateInst...` structs with
    // `#[::ctor::recursively_pinned(PinnedDrop)]`. `FunctionId` for `ImplFor::T` must identify the
    // unbridged struct rather than the bridged tuple so the two `PinnedDrop` impls do not collide.
    let BindingsTokens { rs_api, .. } = generate_bindings_tokens_from_assumed_lifetimes_cc(
        r#"
        namespace std {
        inline namespace __u {
        template <typename CharT>
        class basic_string {
            CharT c;
          public:
            ~basic_string();
        };
        using string = basic_string<char>;
        template <typename T1, typename T2>
        struct pair {
            T1 first;
            T2 second;
        };
        }  // namespace __u
        }  // namespace std

        struct NonTrivial {
            int x;
            ~NonTrivial();
        };

        void takes_const_first(const std::pair<const std::string, NonTrivial>* p);
        void takes_mut_first(const std::pair<std::string, NonTrivial>* p);
        "#,
    )?;
    assert_rs_matches!(
        rs_api,
        quote! {
            impl ::ctor::PinnedDrop for __CcTemplateInstNSt3__u4pairIKNS_12basic_stringIcEE10NonTrivialEE { ... }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            impl ::ctor::PinnedDrop for __CcTemplateInstNSt3__u4pairINS_12basic_stringIcEE10NonTrivialEE { ... }
        }
    );
    Ok(())
}

#[gtest]
fn test_unnameable_template_instantiation_methods_omit_mod() -> Result<()> {
    let BindingsTokens { rs_api, .. } = generate_bindings_tokens_from_cc(
        r#"
        #pragma clang lifetime_elision
        template <typename T>
        struct [[clang::annotate("crubit_always_instantiate")]] MyTemplate {
            void Method() const {}
            void MutMethod() {}
            static void StaticMethod() {}
        };
        void Foo(MyTemplate<int> t);
        "#,
    )?;
    assert_rs_not_matches!(rs_api, quote! { mod cc_template_inst10_my_template_ii_e });
    assert_rs_matches!(
        rs_api,
        quote! {
            pub mod zz_template_instantiations {
                ...
                impl __CcTemplateInst10MyTemplateIiE {
                    ...
                    #[inline(always)]
                    pub fn Method<'a>(&'a self) {
                        unsafe { crate::detail::...(self) }
                    }
                    ...
                    #[inline(always)]
                    pub fn MutMethod<'a>(&'a mut self) {
                        unsafe { crate::detail::...(self) }
                    }
                    ...
                    #[inline(always)]
                    pub fn StaticMethod() {
                        unsafe { crate::detail::...() }
                    }
                }
                ...
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_unnameable_template_instantiation_inherited_virtual_base_methods() -> Result<()> {
    let BindingsTokens { rs_api, .. } = generate_bindings_tokens_from_cc(
        r#"
        #pragma clang lifetime_elision
        class Base {
          public:
            ~Base() {}
            void MutBaseMethod() {}
        };
        template <typename T>
        struct MyTemplate : public virtual Base {};
        void Foo(MyTemplate<int>& t);
        "#,
    )?;
    assert_rs_not_matches!(rs_api, quote! { mod cc_template_inst10_my_template_ii_e });
    assert_rs_matches!(
        rs_api,
        quote! {
            pub mod zz_template_instantiations {
                ...
                impl __CcTemplateInst10MyTemplateIiE {
                    ...
                    #[inline(always)]
                    pub fn MutBaseMethod<'a>(self: ::core::pin::Pin<&'a mut Self>) {
                        unsafe {
                            crate::detail::...(unsafe {
                                ::core::pin::Pin::new_unchecked(
                                    &mut *oops::VirtualUpcast::<_>::virtual_upcast(
                                        self.get_unchecked_mut() as *mut _
                                    )
                                )
                            })
                        }
                    }
                }
                ...
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_named_template_instantiation_preserves_mod() -> Result<()> {
    let BindingsTokens { rs_api, .. } = generate_bindings_tokens_from_cc(
        r#"
        #pragma clang lifetime_elision
        template <typename T>
        struct [[clang::annotate("crubit_always_instantiate")]] MyTemplate {
            void Method() const {}
        };
        using MyAlias = MyTemplate<int>;
        "#,
    )?;
    assert_rs_matches!(
        rs_api,
        quote! {
            impl MyAlias {
                ...
                #[inline(always)]
                pub fn Method<'a>(&'a self) {
                    unsafe { self::my_alias::Method(self) }
                }
            }
            ...
            pub mod my_alias {
                ...
                pub fn Method<'a>(__this: &'a crate::MyAlias) {
                    unsafe { crate::detail::...(__this) }
                }
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_derived_class_from_unnameable_template_preserves_mod() -> Result<()> {
    let BindingsTokens { rs_api, .. } = generate_bindings_tokens_from_cc(
        r#"
        #pragma clang lifetime_elision
        template <typename T>
        struct [[clang::annotate("crubit_always_instantiate")]] MyTemplate {
            void Method() const {}
        };
        void Foo(MyTemplate<int> t);
        struct Derived : public MyTemplate<int> {};
        "#,
    )?;
    assert_rs_not_matches!(rs_api, quote! { mod cc_template_inst10_my_template_ii_e });
    assert_rs_matches!(
        rs_api,
        quote! {
            impl Derived {
                ...
                #[inline(always)]
                pub fn Method<'a>(&'a self) {
                    unsafe { self::derived::Method(oops::Upcast::<_>::upcast(self)) }
                }
            }
            ...
            pub mod derived {
                ...
                pub fn Method<'a>(
                    __this: &'a crate::zz_template_instantiations::__CcTemplateInst10MyTemplateIiE
                ) {
                    unsafe { crate::detail::...(__this) }
                }
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_inherited_method_with_raw_pointer_this() -> Result<()> {
    let BindingsTokens { rs_api, .. } = generate_bindings_tokens_from_cc(
        r#"
        struct Base {
            void Method() {}
        };
        struct Derived : public Base {};
        struct VirtualDerived : public virtual Base {};
        "#,
    )?;
    assert_rs_matches!(
        rs_api,
        quote! {
            impl Derived {
                ...
                #[inline(always)]
                pub unsafe fn Method(__this: *mut Self) {
                    unsafe {
                        self::derived::Method(unsafe { oops::RawUpcast::<_>::raw_upcast(__this) })
                    }
                }
            }
            ...
            impl VirtualDerived {
                ...
                #[inline(always)]
                pub unsafe fn Method(__this: *mut Self) {
                    unsafe {
                        self::virtual_derived::Method(unsafe {
                            oops::VirtualUpcast::<_>::virtual_upcast(__this)
                        })
                    }
                }
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_renamed_non_unpin_constructor_not_inherited() -> Result<()> {
    let BindingsTokens { rs_api, .. } = generate_bindings_tokens_from_cc(
        r#"
        struct Base {
            [[clang::annotate("crubit_rust_name", "renamed_ctor")]]
            Base();
            Base(const Base&);
        };
        struct Derived : public Base {};
        struct VirtualDerived : public virtual Base {};
        "#,
    )?;
    assert_rs_matches!(
        rs_api,
        quote! {
            impl Base {
                ...
                #[inline(always)]
                pub fn renamed_ctor(__this: *mut Self) {
                    unsafe { self::base::renamed_ctor(__this) }
                }
            }
        }
    );
    assert_rs_not_matches!(rs_api, quote! { impl Derived { ... pub fn renamed_ctor ... } });
    assert_rs_not_matches!(rs_api, quote! { impl VirtualDerived { ... pub fn renamed_ctor ... } });
    assert_rs_not_matches!(rs_api, quote! { raw_upcast });
    assert_rs_not_matches!(rs_api, quote! { virtual_upcast });
    Ok(())
}

#[gtest]
fn test_unnameable_template_instantiation_inherited_method_with_inline_cpp() -> Result<()> {
    let mut proto = multiplatform_ir_testing::ir_proto_from_cc_with_inline_cpp(
        r#"
        #pragma clang lifetime_elision
        class Base {
          public:
            ~Base() {}
            void MutBaseMethod() {}
        };
        template <typename T>
        struct MyTemplate : public virtual Base {};
        inline void Foo(MyTemplate<int>& t) {}
        "#,
    )?;
    let target = proto.current_target.clone();
    let mut items = proto.top_level_items.get(&target).unwrap().to_vec();
    for item in &mut items {
        if let ir::Item::UnsupportedItem(ref mut u) = *item {
            u.make_mut().must_bind = false;
        }
    }
    proto.top_level_items.insert(target, items.into());
    let BindingsTokens { rs_api, .. } = generate_bindings_tokens_for_test(make_test_ir(&proto)?)?;
    assert_rs_not_matches!(rs_api, quote! { mod cc_template_inst10_my_template_ii_e });
    assert_rs_matches!(
        rs_api,
        quote! {
            pub mod zz_template_instantiations {
                ...
                impl __CcTemplateInst10MyTemplateIiE {
                    ...
                    #[inline(always)]
                    pub fn MutBaseMethod<'a>(self: ::core::pin::Pin<&'a mut Self>) {
                        unsafe {
                            (::inline_cpp_macro::inline_cpp! { ... })(
                                (::core::pin::Pin::into_inner_unchecked(unsafe {
                                    ::core::pin::Pin::new_unchecked(
                                        &mut *oops::VirtualUpcast::<_>::virtual_upcast(
                                            self.get_unchecked_mut() as *mut _
                                        )
                                    )
                                }) as *const _)
                            )
                        }
                    }
                }
                ...
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_thread_safe_references_in_functions_and_methods() -> Result<()> {
    let BindingsTokens { rs_api, rs_api_impl } = generate_bindings_tokens_from_cc(
        r#"
        #pragma clang lifetime_elision
        struct [[clang::annotate("crubit_thread_safe")]] ThreadSafe final {
            ~ThreadSafe();
            int Method(ThreadSafe& other);
        };
        struct Regular final {
            int Method(ThreadSafe& s);
        };
        inline int FreeFunc(ThreadSafe& s) { return 0; }
        inline ThreadSafe& Identity(ThreadSafe& s) { return s; }
        "#,
    )?;
    assert_rs_matches!(
        rs_api,
        quote! {
            impl ThreadSafe {
                ...
                #[inline(always)]
                pub fn Method<'a, 'b>(&'a self, other: &'b Self) -> ::ffi_11::c_int {
                    unsafe { self::thread_safe::Method(self, other) }
                }
            }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            impl Regular {
                ...
                #[inline(always)]
                pub fn Method<'a, 'b>(&'a mut self, s: &'b crate::ThreadSafe) -> ::ffi_11::c_int {
                    unsafe { self::regular::Method(self, s) }
                }
            }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            #[inline(always)]
            pub fn FreeFunc<'a>(s: &'a crate::ThreadSafe) -> ::ffi_11::c_int {
                unsafe { crate::detail::...(s) }
            }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            #[inline(always)]
            pub fn Identity<'a>(s: &'a crate::ThreadSafe) -> &'a crate::ThreadSafe {
                unsafe { crate::detail::...(s) }
            }
        }
    );
    assert_cc_matches!(
        rs_api_impl,
        quote! {
            extern "C" int ...(struct ThreadSafe* s) { return FreeFunc(*s); }
        }
    );
    assert_cc_matches!(
        rs_api_impl,
        quote! {
            extern "C" struct ThreadSafe* ...(struct ThreadSafe* s) { return std::addressof(Identity(*s)); }
        }
    );

    let BindingsTokens { rs_api: assumed_rs_api, .. } =
        generate_bindings_tokens_from_assumed_lifetimes_cc(
            r#"
        struct [[clang::annotate("crubit_thread_safe")]] ThreadSafe final {
            ~ThreadSafe();
            int Method(ThreadSafe& other);
        };
        int FreeFunc(ThreadSafe& s);
        ThreadSafe& Identity(ThreadSafe& s);
        "#,
        )?;
    assert_rs_matches!(
        assumed_rs_api,
        quote! {
            #[inline(always)]
            pub fn FreeFunc<'s>(s: &'s crate::ThreadSafe) -> ::ffi_11::c_int {
                unsafe { crate::detail::...(s) }
            }
        }
    );
    assert_rs_matches!(
        assumed_rs_api,
        quote! {
            #[inline(always)]
            pub fn Identity<'s>(s: &'s crate::ThreadSafe) -> ::cref::CRef<'s, crate::ThreadSafe> {
                unsafe { crate::detail::...(s) }
            }
        }
    );
    Ok(())
}

/// Returns the Rust bindings of `annotated` with the warnings about reserved names removed, after
/// checking that every name in `reserved` is warned about and that none becomes a lifetime.
fn rs_api_without_reserved_warnings(annotated: &str, reserved: &[&str]) -> Result<String> {
    let rs_api = generate_bindings_tokens_from_assumed_lifetimes_cc(annotated)?.rs_api.to_string();
    let mut stripped = rs_api.clone();
    for name in reserved {
        let warning = format!("warning: '${name}' is reserved (no effect yet); ignored");
        expect_that!(rs_api, contains_substring(warning.as_str()));
        stripped = stripped.replace(&format!("__COMMENT__ \"{warning}\""), "");
        expect_that!(stripped, not(contains_substring(format!("'{name}").as_str())));
    }
    expect_that!(stripped, not(contains_substring("is reserved")));
    Ok(stripped.split_whitespace().collect::<Vec<_>>().join(" "))
}

/// The bindings of `twin` (the same code without the reserved names), normalized like
/// `rs_api_without_reserved_warnings`.
fn rs_api_normalized(twin: &str) -> Result<String> {
    let rs_api = generate_bindings_tokens_from_assumed_lifetimes_cc(twin)?.rs_api.to_string();
    Ok(rs_api.split_whitespace().collect::<Vec<_>>().join(" "))
}

/// A reserved name (`$solo`) is ignored as if absent, with a warning: each annotated program
/// binds exactly like its unannotated twin.
#[gtest]
fn test_reserved_lifetime_name_is_ignored_as_if_absent() -> Result<()> {
    let cases = [
        // A pointer level with only the reserved name: elided, so a raw pointer as before.
        ("void f(int* $solo p);", "void f(int* p);"),
        // A reference level with only the reserved name: elided, so the result is tied to `r`.
        ("int& $solo f(int& $solo r);", "int& f(int& r);"),
        // Another name on the level is kept.
        (
            r#"LIFETIME_PARAMS("a") int& $a f(int& $a $solo r, int& s);"#,
            r#"LIFETIME_PARAMS("a") int& $a f(int& $a r, int& s);"#,
        ),
        // A declared lifetime parameter, in the public spelling and the test-local one.
        (
            r#"struct $lifetime_param("solo") S final { int x; }; void f(S& s);"#,
            r#"struct S final { int x; }; void f(S& s);"#,
        ),
        (
            r#"struct LIFETIME_PARAMS("solo") S final { int x; }; void f(S& s);"#,
            r#"struct S final { int x; }; void f(S& s);"#,
        ),
        // A reserved entry next to a real one: the record has one lifetime, not two.
        (
            r#"struct $lifetime_param("p", "solo") V final { int* $p p; };
               V MakeV(int& $p x [[clang::lifetimebound]]);"#,
            r#"struct $lifetime_param("p") V final { int* $p p; };
               V MakeV(int& $p x [[clang::lifetimebound]]);"#,
        ),
        // A record parameter written with the reserved name binds like the plain one (whose
        // soundness is row K3's; see the probe in cl/1027824779).
        (
            r#"struct $lifetime_param("p") V final { int* $p p; }; void g(V $solo& v);"#,
            r#"struct $lifetime_param("p") V final { int* $p p; }; void g(V& v);"#,
        ),
        // A field.
        (
            r#"struct $lifetime_param("p") W final { int* $p $solo p; };"#,
            r#"struct $lifetime_param("p") W final { int* $p p; };"#,
        ),
    ];
    for (annotated, twin) in cases {
        let actual = rs_api_without_reserved_warnings(annotated, &["solo"])?;
        let expected = rs_api_normalized(twin)?;
        expect_that!(actual, eq(expected.as_str()), "annotated: {annotated}");
    }
    Ok(())
}

/// The warning is a comment directly above the function, and the item is still bound.
#[gtest]
fn test_reserved_lifetime_name_warning_on_function() -> Result<()> {
    let BindingsTokens { rs_api, .. } =
        generate_bindings_tokens_from_assumed_lifetimes_cc("int& $solo f(int& $solo r);")?;
    let warning = "warning: '$solo' is reserved (no effect yet); ignored";
    assert_rs_matches!(
        rs_api,
        quote! {
            __COMMENT__ #warning
            #[doc = ...]
            #[inline(always)]
            pub fn f<'r>(r: &'r mut ::ffi_11::c_int) -> ::cref::CMut<'r, ::ffi_11::c_int> { ... }
        }
    );
    Ok(())
}

/// A record whose lifetime parameters name a reserved name gets the warning above the struct.
#[gtest]
fn test_reserved_lifetime_name_warning_on_record() -> Result<()> {
    let BindingsTokens { rs_api, .. } = generate_bindings_tokens_from_assumed_lifetimes_cc(
        r#"struct $lifetime_param("solo") S final { int x; };"#,
    )?;
    let warning = "warning: '$solo' is reserved (no effect yet); ignored";
    assert_rs_matches!(
        rs_api,
        quote! {
            __COMMENT__ #warning
            #[doc = ...]
            #[derive(Clone, Copy, ...)]
            ...
            pub struct S { ... }
        }
    );
    Ok(())
}

/// The invalidation annotations (`$invalidates`, `$invalidates_in(l)`) are reserved, but they are
/// not lifetime names: they use the annotate_type string "lifetime_invalidates", which Crubit
/// ignores. Each annotated program binds exactly like its unannotated twin (both the Rust and the
/// C++ side), with no warning. The third string must appear in the binding, so that two programs
/// that both fail to bind do not pass.
#[gtest]
fn test_invalidation_annotations_are_inert() -> Result<()> {
    let cases = [
        // On a member function: the position is `this`.
        (
            "struct V final { void push_back(int) $invalidates; };",
            "struct V final { void push_back(int); };",
            "fn push_back",
        ),
        // After the `&` or `*` of a parameter: the position is that parameter.
        (
            "struct Buf final { int x; }; void Grow(Buf& $invalidates b);",
            "struct Buf final { int x; }; void Grow(Buf& b);",
            "fn Grow",
        ),
        (
            "struct Buf final { int x; }; void Reset(Buf* $invalidates b);",
            "struct Buf final { int x; }; void Reset(Buf* b);",
            "fn Reset",
        ),
        // Next to a lifetime name, which is kept.
        (
            r#"LIFETIME_PARAMS("a") int& $a f(int& $a $invalidates r, int& s);"#,
            r#"LIFETIME_PARAMS("a") int& $a f(int& $a r, int& s);"#,
            "'a",
        ),
        // The by-name form, on a member of a record with a declared lifetime.
        (
            r#"struct $lifetime_param("a") S final { int* $a p; void Clear() $invalidates_in(a); };"#,
            r#"struct $lifetime_param("a") S final { int* $a p; void Clear(); };"#,
            "fn Clear",
        ),
        // In a function-pointer type.
        (
            "struct Buf final { int x; }; using Hook = void(*)(Buf& $invalidates);",
            "struct Buf final { int x; }; using Hook = void(*)(Buf&);",
            "Hook",
        ),
    ];
    let normalize =
        |t: &TokenStream| t.to_string().split_whitespace().collect::<Vec<_>>().join(" ");
    for (annotated, twin, bound) in cases {
        let actual = generate_bindings_tokens_from_assumed_lifetimes_cc(annotated)?;
        let expected = generate_bindings_tokens_from_assumed_lifetimes_cc(twin)?;
        let actual_rs = normalize(&actual.rs_api);
        expect_that!(actual_rs, eq(normalize(&expected.rs_api).as_str()), "annotated: {annotated}");
        expect_that!(
            normalize(&actual.rs_api_impl),
            eq(normalize(&expected.rs_api_impl).as_str()),
            "annotated: {annotated}"
        );
        expect_that!(actual_rs, contains_substring(bound), "annotated: {annotated}");
        expect_that!(actual_rs, not(contains_substring("invalidates")), "annotated: {annotated}");
        expect_that!(actual_rs, not(contains_substring("is reserved")), "annotated: {annotated}");
    }
    Ok(())
}

#[gtest]
fn test_non_trivially_copyable_existing_rust_type_param_includes_slot_header() -> Result<()> {
    let proto = ir_proto_from_cc(
        r#"
        namespace crubit::rust_type {
        template <typename...>
        struct Args {};
        }
        struct NonUnpin { ~NonUnpin(); };
        template <typename T>
        struct [[clang::annotate("crubit_internal_rust_type", "RustContainer<{}>", crubit::rust_type::Args<T>())]] Container final {
          ~Container();
        };
        void TakeContainer(Container<NonUnpin> c);
        "#,
    )?;
    let factory = TestDbFactory::new(make_test_ir(&proto)?);
    let db = factory.make_db();
    let func = retrieve_func(factory.ir(), "TakeContainer");
    let thunk = generate_function_thunk_impl(&db, &func)?
        .expect("TakeContainer should generate a C++ thunk");
    expect_true!(thunk.needs_slot_header());

    let BindingsTokens { rs_api_impl, .. } =
        generate_bindings_tokens_for_test(make_test_ir(&proto)?)?;
    assert_cc_matches!(
        rs_api_impl,
        quote! {
            ::crubit::Slot<Container<NonUnpin>>*
        }
    );
    assert_cc_matches!(rs_api_impl, quote! { AssumeInitAndTakeValue() });
    Ok(())
}

/// Regression test for b/591505596: explicit `$a` on a private field without `$lifetime_params`
/// on the class produces an unconditional fatal build failure.
#[gtest]
fn test_missing_record_lifetime_params_private_field_and_ctor() -> Result<()> {
    let err = generate_bindings_tokens_from_assumed_lifetimes_cc(
        r#"
        class MissingRecordLifetimeParams {
          const int* $a p_;
         public:
          explicit MissingRecordLifetimeParams(const int& $a x) : p_(&x) {}
          int read() const { return *p_; }
        };
        "#,
    )
    .map(|_| ())
    .expect_err("Expected fatal error for undeclared field lifetime")
    .to_string();
    expect_that!(err, contains_substring("Fatal errors:"));
    expect_that!(err, contains_substring("MissingRecordLifetimeParams` could not be bound"));
    expect_that!(
        err,
        contains_substring(
            "field of `MissingRecordLifetimeParams` uses undeclared lifetime(s) ('a)"
        )
    );
    Ok(())
}

/// Regression test for b/591505596: when only a private field writes an undeclared `$a`, the
/// record fails with an unconditional fatal build error.
#[gtest]
fn test_missing_record_lifetime_params_field_only_with_dtor_and_factory() -> Result<()> {
    let err = generate_bindings_tokens_from_assumed_lifetimes_cc(
        r#"
        class FieldOnlyUndeclared {
          const int* $a p_;
         public:
          explicit FieldOnlyUndeclared(const int& x) : p_(&x) {}
          ~FieldOnlyUndeclared();
          int read() const { return *p_; }
          static FieldOnlyUndeclared Make(const int& x);
        };
        "#,
    )
    .map(|_| ())
    .expect_err("Expected fatal error for undeclared field lifetime")
    .to_string();
    expect_that!(err, contains_substring("Fatal errors:"));
    expect_that!(err, contains_substring("FieldOnlyUndeclared` could not be bound"));
    expect_that!(
        err,
        contains_substring("field of `FieldOnlyUndeclared` uses undeclared lifetime(s) ('a)")
    );
    Ok(())
}

/// Regression test for b/591505596: an explicit `$a` written only on a constructor parameter of an
/// arity-0 class produces an unconditional fatal build failure.
#[gtest]
fn test_missing_record_lifetime_params_ctor_only() -> Result<()> {
    let err = generate_bindings_tokens_from_assumed_lifetimes_cc(
        r#"
        class CtorOnlyLifetime {
          const int* p_;
         public:
          explicit CtorOnlyLifetime(const int& $a x) : p_(&x) {}
        };
        "#,
    )
    .map(|_| ())
    .expect_err("Expected fatal error for undeclared constructor parameter lifetime")
    .to_string();
    expect_that!(err, contains_substring("Fatal errors:"));
    expect_that!(
        err,
        contains_substring(
            "lifetime `'a'` on constructor parameter `x` of `CtorOnlyLifetime` does not match any \
             lifetime parameter of `CtorOnlyLifetime`, so it does not say whether \
             `CtorOnlyLifetime` keeps the borrow; if `CtorOnlyLifetime` keeps the borrow, add \
             `$lifetime_params(\"a\")` to `CtorOnlyLifetime`; otherwise declare `\"a\"` on the \
             constructor"
        )
    );
    Ok(())
}

/// An explicit `$a` shared by several constructor parameters of an arity-0 class is fatal like the
/// one-parameter case unless some parameter is a writable destination for it (a non-const pointee
/// or a template argument of a by-value record that mentions `$a`): sharing `$a` between inputs
/// does not tie them to the record, which could keep either borrow. A generated record carrying
/// `$a` by value or by const reference is deliberately not a writable destination.
#[gtest]
fn test_missing_record_lifetime_params_ctor_shared_inputs() -> Result<()> {
    let err = generate_bindings_tokens_from_assumed_lifetimes_cc(
        r#"
        struct LIFETIME_PARAMS("p") View { const int* $p p; };
        class SharedConstRefs {
          const int* p_;
         public:
          SharedConstRefs(const int& $a x, const int& $a y) : p_(&x) {}
        };
        class SharedRefAndView {
          const int* p_;
         public:
          SharedRefAndView(const int& $a x, View $a v) : p_(&x) {}
        };
        class SharedMutRef {
          int x_;
         public:
          SharedMutRef(int& $a out, const int& $a in) : x_(in) { out = in; }
        };
        class SharedConstViewRef {
          int x_;
         public:
          SharedConstViewRef(const View $a& v, const int& $a in) : x_(in) {}
        };
        "#,
    )
    .map(|_| ())
    .expect_err("Expected fatal error for shared undeclared constructor parameter lifetimes")
    .to_string();
    expect_that!(
        err,
        contains_substring(
            "lifetime `'a'` is shared by constructor parameters of `SharedConstViewRef`, but no \
             parameter is a writable destination for it"
        )
    );
    expect_that!(err, contains_substring("Fatal errors:"));
    expect_that!(
        err,
        contains_substring(
            "lifetime `'a'` is shared by constructor parameters of `SharedConstRefs`, but no \
             parameter is a writable destination for it (a non-const pointee or a template \
             argument of a by-value record), so it does not say whether `SharedConstRefs` keeps \
             the borrow; if `SharedConstRefs` keeps the borrow, add `$lifetime_params(\"a\")` to \
             `SharedConstRefs`; otherwise declare `\"a\"` on the constructor"
        )
    );
    expect_that!(
        err,
        contains_substring(
            "lifetime `'a'` is shared by constructor parameters of `SharedRefAndView`, but no \
             parameter is a writable destination for it"
        )
    );
    expect_that!(
        err,
        contains_substring(
            "lifetime `'a'` is shared by constructor parameters of `SharedMutRef`, but no \
             parameter is a writable destination for it"
        )
    );
    expect_that!(err, not(contains_substring("does not match any lifetime parameter")));
    Ok(())
}

/// An undeclared-on-the-record lifetime on constructor parameters of an arity-0 class is accepted
/// when it is declared on the constructor itself (the record keeps no borrow, like Rust's
/// `fn new<'a>`).
#[gtest]
fn test_missing_record_lifetime_params_ctor_opt_out() -> Result<()> {
    let BindingsTokens { rs_api, .. } = generate_bindings_tokens_from_assumed_lifetimes_cc(
        r#"
        class CtorDeclaredShared {
          int x_;
         public:
          LIFETIME_PARAMS("a") CtorDeclaredShared(const int& $a x, const int& $a y) : x_(x + y) {}
        };
        class CtorDeclaredSingle {
          int x_;
         public:
          LIFETIME_PARAMS("a") explicit CtorDeclaredSingle(const int& $a x) : x_(x) {}
        };
        "#,
    )?;
    let rs_api_str = rs_api.to_string();
    expect_that!(rs_api_str, not(contains_substring("is a writable destination")));
    expect_that!(rs_api_str, not(contains_substring("does not match any lifetime parameter")));
    assert_rs_matches!(
        rs_api,
        quote! {
            impl<'a> From<(&'a ::ffi_11::c_int, &'a ::ffi_11::c_int)> for CtorDeclaredShared { ... }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            impl<'a> ::ctor::CtorNew<(&'a ::ffi_11::c_int, &'a ::ffi_11::c_int)> for CtorDeclaredShared { ... }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            impl<'a> From<&'a ::ffi_11::c_int> for CtorDeclaredSingle { ... }
        }
    );
    Ok(())
}

/// Regression test for b/591505596: public pointer fields with undeclared `$a` and partially
/// declared `$lifetime_params("a")` with an undeclared second field lifetime `$b` both produce
/// fatal build failures.
#[gtest]
fn test_missing_record_lifetime_params_public_and_partial() -> Result<()> {
    let err = generate_bindings_tokens_from_assumed_lifetimes_cc(
        r#"
        struct PublicPointerField {
          const int* $a p;
          explicit PublicPointerField(const int& $a x) : p(&x) {}
        };
        class LIFETIME_PARAMS("a") PartialLifetimes {
          const int* $a p_;
          const int* $b q_;
         public:
          PartialLifetimes(const int& $a x, const int& $b y) : p_(&x), q_(&y) {}
          int read() const { return *p_ + *q_; }
        };
        "#,
    )
    .map(|_| ())
    .expect_err("Expected fatal error for undeclared field lifetimes")
    .to_string();
    expect_that!(err, contains_substring("Fatal errors:"));
    expect_that!(
        err,
        contains_substring("field of `PublicPointerField` uses undeclared lifetime(s) ('a)")
    );
    expect_that!(
        err,
        contains_substring("field of `PartialLifetimes` uses undeclared lifetime(s) ('b)")
    );
    expect_that!(err, not(contains_substring("uses undeclared lifetime(s) ('a, 'b)")));
    Ok(())
}

/// Positive controls for b/591505596: declared `$lifetime_params`, built-in `$static`, reserved
/// `$solo`, and lifetimes shared by an out-parameter and another parameter of arity-0
/// constructors must not trigger undeclared-lifetime warnings or false unsafety.
#[gtest]
fn test_record_lifetime_params_valid_and_controls() -> Result<()> {
    let BindingsTokens { rs_api, .. } = generate_bindings_tokens_from_assumed_lifetimes_cc(
        r#"
        class LIFETIME_PARAMS("p") View {
          const int* $p p_ = nullptr;
         public:
          void set(const int* $p p) { p_ = p; }
        };
        class LIFETIME_PARAMS("a") ProperlyAnnotated {
          const int* $a p_;
         public:
          explicit ProperlyAnnotated(const int& $a x) : p_(&x) {}
          int read() const { return *p_; }
        };
        class StaticFieldAndCtor {
          const int* $static p_;
         public:
          explicit StaticFieldAndCtor(const int& $static x) : p_(&x) {}
          int read() const { return *p_; }
        };
        class ReservedPrivateField {
          const int* $solo p_;
         public:
          explicit ReservedPrivateField(const int& $solo x) : p_(&x) {}
          int read() const { return *p_; }
        };
        class SharedParamCtor {
          int x_;
         public:
          SharedParamCtor(View $a& out, const int& $a in) : x_(in) { out.set(&in); }
        };
        "#,
    )?;
    let rs_api_str = rs_api.to_string();
    expect_that!(rs_api_str, not(contains_substring("uses undeclared lifetime")));
    expect_that!(rs_api_str, not(contains_substring("does not match any lifetime parameter")));
    expect_that!(
        rs_api_str,
        contains_substring("warning: '$solo' is reserved (no effect yet); ignored")
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            impl<'a> From<&'a ::ffi_11::c_int> for ProperlyAnnotated<'a> { ... }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            impl<'a> ProperlyAnnotated<'a> {
                ...
                pub fn read<'__this>(&'__this self) -> ::ffi_11::c_int { ... }
            }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            From<&'static ::ffi_11::c_int> for StaticFieldAndCtor { ... }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            impl StaticFieldAndCtor {
                ...
                pub fn read<'__this>(&'__this self) -> ::ffi_11::c_int { ... }
            }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            impl<'a, 'out> ::ctor::CtorNew<(&'out mut crate::View<'a>, &'a ::ffi_11::c_int)> for SharedParamCtor { ... }
        }
    );
    Ok(())
}

/// Unbound result lifetimes fail the build unconditionally even without `CRUBIT_MUST_BIND`.
#[gtest]
fn test_unbound_result_lifetime_is_fatal_build_failure() -> Result<()> {
    let err = generate_bindings_tokens_from_assumed_lifetimes_cc(
        r#"
        struct LIFETIME_PARAMS("p") View { int* $p p; };
        View $a make(int& $b x);
        "#,
    )
    .map(|_| ())
    .expect_err("Expected fatal error for unbound result lifetime")
    .to_string();
    expect_that!(err, contains_substring("Fatal errors:"));
    expect_that!(err, contains_substring("lifetime `'a'` in return type of `make` is not bound"));
    Ok(())
}

/// Explicit `$unknown` outputs bind conservatively: raw pointers for references and pointers to
/// views, `unsafe fn` with Safety doc for returned views and views nested in references/bridges.
#[gtest]
fn test_explicit_unknown_result_binding_and_safety_docs() -> Result<()> {
    let BindingsTokens { rs_api, .. } = generate_bindings_tokens_from_assumed_lifetimes_cc(
        r#"
        struct LIFETIME_PARAMS("p") View { int* $p p; };
        View $unknown get_view();
        View $unknown* get_view_ptr();
        int& $unknown get_ref(int& x);
        int&& $unknown get_rref(int& x);
        const View $unknown& $a get_ref_to_unknown_view(int& $a x);
        "#,
    )?;
    assert_rs_matches!(
        rs_api,
        quote! {
            pub unsafe fn get_view() -> crate::View<'static> { ... }
        }
    );
    let rs_api_str = rs_api.to_string();
    expect_that!(
        rs_api_str,
        contains_substring(
            "The C++ function does not say what the return value borrows from (its lifetime is unknown), so it is bound as `'static`. The caller must ensure that the data it borrows outlives it."
        )
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn get_view_ptr() -> *mut crate::View<'static> { ... }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn get_ref<'x>(x: &'x mut ::ffi_11::c_int) -> *mut ::ffi_11::c_int { ... }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn get_rref<'x>(x: &'x mut ::ffi_11::c_int) -> *mut ::ffi_11::c_int { ... }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            pub unsafe fn get_ref_to_unknown_view<'a>(x: &'a mut ::ffi_11::c_int) -> ::cref::CRef<'a, crate::View<'static>> { ... }
        }
    );
    Ok(())
}

/// Explicit `$unknown` nested in `ExistingRustType` args or `FuncPtr` returns projects `View` to
/// `'static`, making the generated function `unsafe` with the Safety doc.
#[gtest]
fn test_explicit_unknown_nested_in_existing_rust_type_and_func_ptr() -> Result<()> {
    let BindingsTokens { rs_api, .. } = generate_bindings_tokens_from_assumed_lifetimes_cc(
        r#"
        namespace crubit::rust_type {
        template <typename...>
        struct Args {};
        }
        struct LIFETIME_PARAMS("p") View { int* $p p; };
        template <typename T, typename U>
        struct [[clang::annotate("crubit_internal_rust_type", "RustPairContainer<{}, {}>", crubit::rust_type::Args<T, U>())]]
               [[clang::annotate("crubit_internal_same_abi")]]
               Container2 final {};
        Container2<View $unknown, int> get_container2();
        Container2<View $unknown, int> (*get_container2_fn())();
        "#,
    )?;
    assert_rs_matches!(
        rs_api,
        quote! {
            pub unsafe fn get_container2() -> crate::RustPairContainer<crate::View<'static>, ::ffi_11::c_int> { ... }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            pub unsafe fn get_container2_fn() -> Option<extern "C" fn() -> crate::RustPairContainer<crate::View<'static>, ::ffi_11::c_int>> { ... }
        }
    );
    let rs_api_str = rs_api.to_string();
    expect_that!(
        rs_api_str
            .matches(
                "The C++ function does not say what the return value borrows from (its lifetime is unknown), so it is bound as `'static`. The caller must ensure that the data it borrows outlives it."
            )
            .count(),
        eq(2)
    );
    Ok(())
}

/// Explicit `$unknown` in the type arguments of `std::optional` and `std::pair` is lowered like
/// other nested `$unknown`s (projecting `View` to `'static`) instead of being emitted as an
/// undeclared `'unknown`, and functions whose results or parameters carry it become `unsafe fn`.
#[gtest]
fn test_explicit_unknown_in_optional_and_pair_type_args() -> Result<()> {
    let BindingsTokens { rs_api, .. } = generate_bindings_tokens_from_assumed_lifetimes_cc(
        r#"
        namespace std {
        template <typename T>
        class optional final {};
        template <typename T1, typename T2>
        struct pair {
            T1 first;
            T2 second;
        };
        }
        struct LIFETIME_PARAMS("p") View final { int value; };
        std::optional<View $unknown> opt_get();
        std::pair<View $unknown, int> pair_get();
        std::optional<std::pair<View $unknown, int>> opt_pair_get();
        void opt_take(std::optional<View $unknown> v);
        void pair_take(std::pair<View $unknown, int> v);
        std::optional<View $unknown>* opt_ptr_get();
        void opt_ptr_take(std::optional<View $unknown>* v);
        std::optional<View $unknown>** opt_pp_get();
        void opt_pp_take(std::optional<View $unknown>** pp);
        void opt_fill(std::optional<View $unknown>& out);
        void view_fill(View $unknown& out);
        void view_take(View $unknown v);
        void mixed_take(std::pair<int*, View $unknown> m);
        std::pair<View $a, int> pair_bound(int& $a x);
        "#,
    )?;
    let rs_api_str = rs_api.to_string();
    expect_that!(rs_api_str, not(contains_substring("'unknown")));
    assert_rs_matches!(
        rs_api,
        quote! {
            pub unsafe fn opt_get() -> ::cc_std::std::trivial_optional::<crate::View<'static>> { ... }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            pub unsafe fn pair_get() -> (crate::View<'static>, ::ffi_11::c_int) { ... }
        }
    );
    assert_rs_matches!(rs_api, quote! { pub unsafe fn opt_pair_get() });
    // Parameters that carry `$unknown` make the function unsafe, as for a plain `View $unknown&`:
    // through `opt_fill`, C++ may store a view of any lifetime that Rust reads as `'static`.
    assert_rs_matches!(
        rs_api,
        quote! {
            pub unsafe fn opt_take(v: ::cc_std::std::trivial_optional::<crate::View<'static>>)
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            pub unsafe fn pair_take(v: (crate::View<'static>, ::ffi_11::c_int))
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            pub unsafe fn opt_fill<'out>(
                out: &'out mut ::cc_std::std::trivial_optional::<crate::View<'static>>
            )
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! { pub unsafe fn view_fill<'out>(out: &'out mut crate::View<'static>) }
    );
    // A plain by-value `View $unknown` parameter is already unsafe through `rs_type_kind_safety`,
    // so `opt_take` and `pair_take` match it.
    assert_rs_matches!(rs_api, quote! { pub unsafe fn view_take(v: crate::View<'static>) });
    // Nested and plain `$unknown` parameters get the same safety line, in place of the generic
    // lifetime-arity reason: `out` of `opt_fill` and `view_fill`, and `v` of `opt_take`,
    // `pair_take` and `view_take`. (`v` of `opt_ptr_take` keeps "raw pointer".)
    let unknown_reason = |ident: &str| {
        format!(
            "* `{ident}`: the C++ function does not say how long it keeps this value or what it may store into it (its lifetime is unknown), so it is bound as `'static`"
        )
    };
    expect_that!(rs_api_str.matches(&unknown_reason("out")).count(), eq(2));
    expect_that!(rs_api_str.matches(&unknown_reason("v")).count(), eq(3));
    expect_that!(rs_api_str, not(contains_substring("* `v`: type View has 1 lifetime parameter")));
    // Another unsafe part of the same parameter is still listed next to the `$unknown` line.
    assert_rs_matches!(rs_api, quote! { pub unsafe fn mixed_take });
    expect_that!(rs_api_str.matches(&unknown_reason("m")).count(), eq(1));
    expect_that!(
        rs_api_str,
        contains_substring("* `m`: pair's first element is unsafe: raw pointer")
    );
    // A raw pointer is unsafe to dereference, so the pointer result stays safe.
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn opt_ptr_get() -> *mut ::cc_std::std::trivial_optional::<crate::View<'static>> { ... }
        }
    );
    assert_rs_not_matches!(rs_api, quote! { unsafe fn opt_ptr_get });
    assert_rs_matches!(
        rs_api,
        quote! {
            pub unsafe fn opt_ptr_take(v: *mut ::cc_std::std::trivial_optional::<crate::View<'static>>)
        }
    );
    // The same holds through any number of pointer levels.
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn opt_pp_get() -> *mut *mut ::cc_std::std::trivial_optional::<crate::View<'static>> { ... }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            pub unsafe fn opt_pp_take(
                pp: *mut *mut ::cc_std::std::trivial_optional::<crate::View<'static>>
            )
        }
    );
    // Control: a bound lifetime in a pair is kept and the function stays safe.
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn pair_bound<'a>(x: &'a mut ::ffi_11::c_int) -> (crate::View<'a>, ::ffi_11::c_int) { ... }
        }
    );
    Ok(())
}

/// An `$unknown` inside the template argument of a `lifetimebound` method's result is not a
/// written result lifetime, so `self` is not tied to it; the method is `unsafe` instead.
#[gtest]
fn test_explicit_unknown_in_optional_result_of_lifetimebound_method() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_assumed_lifetimes_cc(
        r#"
        namespace std {
        template <typename T>
        class optional final {};
        }
        struct LIFETIME_PARAMS("p") View final { int value; };
        struct LIFETIME_PARAMS("a") H final {
          std::optional<View $unknown> get() const [[clang::lifetimebound]];
         private:
          int* $a p;
        };"#,
    )?
    .rs_api;
    expect_that!(rs_api.to_string(), not(contains_substring("'unknown")));
    assert_rs_matches!(rs_api, quote! { pub unsafe fn get });
    assert_rs_not_matches!(rs_api, quote! { fn get(&'a self) });
    Ok(())
}

/// Invalid type-alias and wrong-arity lifetime annotations also produce unconditional fatal build
/// errors.
#[gtest]
fn test_invalid_type_alias_and_arity_lifetimes_are_fatal_build_failures() -> Result<()> {
    let alias_err = generate_bindings_tokens_from_assumed_lifetimes_cc("using BadAlias = int& $a;")
        .map(|_| ())
        .expect_err("Expected fatal error for unbound type alias lifetime")
        .to_string();
    expect_that!(alias_err, contains_substring("Fatal errors:"));
    expect_that!(
        alias_err,
        contains_substring(
            "lifetime `'a'` in underlying type of type alias `BadAlias` is not bound"
        )
    );

    let arity_err = generate_bindings_tokens_from_assumed_lifetimes_cc(
        r#"
        struct Plain { int x; };
        Plain $a f(int& $a x);
        "#,
    )
    .map(|_| ())
    .expect_err("Expected fatal error for wrong lifetime arity")
    .to_string();
    expect_that!(arity_err, contains_substring("Fatal errors:"));
    expect_that!(
        arity_err,
        contains_substring("wrong number of lifetime arguments for `Plain`: expected 0, found 1")
    );

    let derived_err = generate_bindings_tokens_from_assumed_lifetimes_cc(
        r#"
        struct Base { int& $a bad(); };
        struct Derived : Base {};
        "#,
    )
    .map(|_| ())
    .expect_err("Expected fatal error for base method")
    .to_string();
    expect_that!(derived_err, contains_substring("Fatal errors:"));
    expect_that!(
        derived_err,
        contains_substring("lifetime `'a'` in return type of `Base::bad` is not bound")
    );
    Ok(())
}

#[gtest]
fn test_assume_lifetimes_operator_returning_reference_uses_cref_and_cmut() -> Result<()> {
    let BindingsTokens { rs_api, .. } = generate_bindings_tokens_from_assumed_lifetimes_cc(
        r#"
        struct Elem final {
            int x;
        };
        struct Owner final {
            Owner& operator+(int) const;
            Owner& operator-(int) const;
            Owner& operator*(int) const;
            const Elem& operator&(int) const;
            Owner& operator/(int);
            Owner& operator+() const;
            Owner& operator-() const;
            Owner& operator+=(int);
            const int& operator[](unsigned int index) const;
            int& operator[](unsigned int index);
            int items[4];
        };
        Owner& operator|(const Owner& lhs, int rhs);
        Elem& operator^(Owner lhs, const Elem& rhs);

        struct NonUnpin final {
            ~NonUnpin();
            NonUnpin& operator+(int) const;
        };
        "#,
    )?;
    assert_rs_matches!(
        rs_api,
        quote! {
            impl<'__this> ::core::ops::Add<::ffi_11::c_int> for &'__this crate::Owner {
                type Output = ::cref::CMut<'__this, crate::Owner>;
                ...
            }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            impl<'__this> ::core::ops::Sub<::ffi_11::c_int> for &'__this crate::Owner {
                type Output = ::cref::CMut<'__this, crate::Owner>;
                ...
            }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            impl<'__this> ::core::ops::Mul<::ffi_11::c_int> for &'__this crate::Owner {
                type Output = ::cref::CMut<'__this, crate::Owner>;
                ...
            }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            impl<'__this> ::core::ops::BitAnd<::ffi_11::c_int> for &'__this crate::Owner {
                type Output = ::cref::CRef<'__this, crate::Elem>;
                ...
            }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            impl<'__this> ::core::ops::Div<::ffi_11::c_int> for &'__this mut crate::Owner {
                type Output = ::cref::CMut<'__this, crate::Owner>;
                ...
            }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn unary_plus<'__this>(&'__this self) -> ::cref::CMut<'__this, crate::Owner> {
                ...
            }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            impl<'__this> ::core::ops::Neg for &'__this crate::Owner {
                type Output = ::cref::CMut<'__this, crate::Owner>;
                ...
            }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            impl<'lhs> ::core::ops::BitOr<::ffi_11::c_int> for &'lhs crate::Owner {
                type Output = ::cref::CMut<'lhs, crate::Owner>;
                ...
            }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            impl<'rhs> ::core::ops::BitXor<&'rhs crate::Elem> for crate::Owner {
                type Output = ::cref::CMut<'rhs, crate::Elem>;
                ...
            }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            impl<'__this> ::core::ops::Add<::ffi_11::c_int> for &'__this crate::NonUnpin {
                type Output = ::cref::CMut<'__this, crate::NonUnpin>;
                ...
            }
        }
    );
    // Indexing operators must keep native Rust references for `core::ops::Index`/`IndexMut`.
    assert_rs_matches!(
        rs_api,
        quote! {
            impl ::core::ops::Index<::ffi_11::c_uint> for Owner {
                type Output = ::ffi_11::c_int;
                ...
            }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            impl ::core::ops::IndexMut<::ffi_11::c_uint> for Owner {
                ...
            }
        }
    );
    // Compound assignment drops its return value and keeps its `AddAssign` impl.
    assert_rs_matches!(
        rs_api,
        quote! {
            impl ::core::ops::AddAssign<::ffi_11::c_int> for Owner {
                #[inline(always)]
                fn add_assign<'__this>(&'__this mut self, __param_0: ::ffi_11::c_int) {
                    ...
                }
            }
        }
    );
    // No reference-returning operator other than `[]` gets a native `&mut` `Output`.
    assert_rs_not_matches!(rs_api, quote! { type Output = &'__this mut crate::Owner; });
    assert_rs_not_matches!(rs_api, quote! { type Output = &'lhs mut crate::Owner; });
    Ok(())
}

/// A free operator's reference result follows its own constness, not its parameters': a
/// `const T&` result is `CRef` and a `T&` result is `CMut`, whether the parameter is `const Owner&`
/// or `Owner&`. No reference-returning operator gets a native `&mut` `Output`.
#[gtest]
fn test_assume_lifetimes_free_operator_returning_reference_uses_cref_and_cmut() -> Result<()> {
    let BindingsTokens { rs_api, .. } = generate_bindings_tokens_from_assumed_lifetimes_cc(
        r#"
        struct Owner final { int x; };
        Owner& operator+(const Owner& o, int i);
        Owner& operator-(Owner& o, int i);
        const Owner& operator*(const Owner& o, int i);
        "#,
    )?;
    assert_rs_matches!(
        rs_api,
        quote! {
            impl<'o> ::core::ops::Add<::ffi_11::c_int> for &'o crate::Owner {
                type Output = ::cref::CMut<'o, crate::Owner>;
                ...
            }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            impl<'o> ::core::ops::Sub<::ffi_11::c_int> for &'o mut crate::Owner {
                type Output = ::cref::CMut<'o, crate::Owner>;
                ...
            }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            impl<'o> ::core::ops::Mul<::ffi_11::c_int> for &'o crate::Owner {
                type Output = ::cref::CRef<'o, crate::Owner>;
                ...
            }
        }
    );
    assert_rs_not_matches!(rs_api, quote! { type Output = &'o mut crate::Owner; });
    assert_rs_not_matches!(rs_api, quote! { type Output = &'o crate::Owner; });
    Ok(())
}

#[gtest]
fn test_operator_call_const_and_mut() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_assumed_lifetimes_cc(
        r#"
        struct Callable final {
            int operator()(int x) const { return value + x; }
            int operator()(int x) {
                value += x;
                return value;
            }
            int value;
        };"#,
    )?
    .rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn call<'__this>(__this: &'__this crate::Callable, x: ::ffi_11::c_int) -> ::ffi_11::c_int { ... }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn call_mut<'__this>(__this: &'__this mut crate::Callable, x: ::ffi_11::c_int) -> ::ffi_11::c_int { ... }
        }
    );
    Ok(())
}

#[gtest]
fn test_operator_call_non_unpin() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_assumed_lifetimes_cc(
        r#"
        struct NonUnpinCallable final {
            ~NonUnpinCallable() {}
            int operator()(int x) {
                value += x;
                return value;
            }
            int value;
        };"#,
    )?
    .rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn call_mut<'__this>(
                __this: ::core::pin::Pin<&'__this mut crate::NonUnpinCallable>,
                x: ::ffi_11::c_int
            ) -> ::ffi_11::c_int { ... }
        }
    );
    Ok(())
}

#[gtest]
fn test_operator_call_name_collision_appends_underscore() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_assumed_lifetimes_cc(
        r#"
        struct Clash final {
            int call() const { return 1; }
            int call_mut() { return 2; }
            int call_mut_() { return 3; }
            int operator()(int x) const { return value + x; }
            int operator()(int x) {
                value += x;
                return value;
            }
            int value;
        };"#,
    )?
    .rs_api;
    // The existing C++ methods keep their names.
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn call<'__this>(__this: &'__this crate::Clash) -> ::ffi_11::c_int { ... }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn call_mut<'__this>(__this: &'__this mut crate::Clash) -> ::ffi_11::c_int { ... }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn call_mut_<'__this>(__this: &'__this mut crate::Clash) -> ::ffi_11::c_int { ... }
        }
    );
    // `operator()` falls back to a free name.
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn call_<'__this>(__this: &'__this crate::Clash, x: ::ffi_11::c_int) -> ::ffi_11::c_int { ... }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn call_mut__<'__this>(__this: &'__this mut crate::Clash, x: ::ffi_11::c_int) -> ::ffi_11::c_int { ... }
        }
    );
    Ok(())
}

#[gtest]
fn test_operator_call_name_collision_with_crubit_rust_name() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_assumed_lifetimes_cc(
        r#"
        struct Clash final {
            [[clang::annotate("crubit_rust_name", "call")]]
            explicit Clash(int x) : value(x) {}
            [[clang::annotate("crubit_rust_name", "call_")]]
            int operator()(int x, int y) const { return value + x + y; }
            int operator()(int x) const { return value + x; }
            int value;
        };"#,
    )?
    .rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn call(x: ::ffi_11::c_int) -> crate::Clash { ... }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn call_<'__this>(
                __this: &'__this crate::Clash,
                x: ::ffi_11::c_int,
                y: ::ffi_11::c_int
            ) -> ::ffi_11::c_int { ... }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn call__<'__this>(__this: &'__this crate::Clash, x: ::ffi_11::c_int) -> ::ffi_11::c_int { ... }
        }
    );
    Ok(())
}

/// An `operator()` whose result has an explicit `$unknown` lifetime is bound as `unsafe`, the same
/// as a named method.
#[gtest]
fn test_operator_call_explicit_unknown_result_is_unsafe() -> Result<()> {
    let BindingsTokens { rs_api, .. } = generate_bindings_tokens_from_assumed_lifetimes_cc(
        r#"
        struct LIFETIME_PARAMS("p") View { int* $p p; };
        struct Callable final {
            View $unknown operator()() const;
        };
        "#,
    )?;
    assert_rs_matches!(
        rs_api,
        quote! {
            pub unsafe fn call<'__this>(__this: &'__this crate::Callable) -> crate::View<'static> { ... }
        }
    );
    expect_that!(
        rs_api.to_string(),
        contains_substring(
            "The C++ function does not say what the return value borrows from (its lifetime is unknown), so it is bound as `'static`. The caller must ensure that the data it borrows outlives it."
        )
    );
    Ok(())
}

#[gtest]
fn test_operator_call_with_unsafe_annotation_is_unsafe() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_assumed_lifetimes_cc(
        r#"
        struct UnsafeCallable final {
            [[clang::unsafe_buffer_usage]]
            int operator()(int x) const { return x; }
        };"#,
    )?
    .rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            pub unsafe fn call<'__this>(__this: &'__this crate::UnsafeCallable, x: ::ffi_11::c_int) -> ::ffi_11::c_int { ... }
        }
    );
    Ok(())
}

#[gtest]
fn test_operator_call_thread_safe_const_and_mut_distinct() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_assumed_lifetimes_cc(
        r#"
        struct [[clang::annotate("crubit_thread_safe")]] ThreadSafeCallable final {
            int operator()(int x) const { return x; }
            int operator()(int x) { return x + 1; }
        };"#,
    )?
    .rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn call<'__this>(__this: &'__this crate::ThreadSafeCallable, x: ::ffi_11::c_int) -> ::ffi_11::c_int { ... }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn call_mut<'__this>(__this: &'__this crate::ThreadSafeCallable, x: ::ffi_11::c_int) -> ::ffi_11::c_int { ... }
        }
    );
    Ok(())
}

#[gtest]
fn test_operator_call_name_collision_with_non_function_items_and_hidden_friends() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_assumed_lifetimes_cc(
        r#"
        struct NonFuncClash final {
            static constexpr int call = 1;
            static int call_;
            enum call__ { kValue = 2 };
            int operator()(int x) const { return x; }
        };
        struct HiddenFriendOnly final {
            friend int call(const HiddenFriendOnly&) { return 1; }
            int operator()(int x) const { return x; }
        };"#,
    )?
    .rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn call___<'__this>(__this: &'__this crate::NonFuncClash, x: ::ffi_11::c_int) -> ::ffi_11::c_int { ... }
        }
    );
    // A hidden friend emits at namespace scope, so `operator()` keeps `call`.
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn call<'__this>(__this: &'__this crate::HiddenFriendOnly, x: ::ffi_11::c_int) -> ::ffi_11::c_int { ... }
        }
    );
    Ok(())
}

#[gtest]
fn test_operator_call_name_collision_with_inherited_base_method() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_assumed_lifetimes_cc(
        r#"
        struct Base {
            int call() const { return 1; }
        };
        struct Derived : public Base {
            int operator()(int x) const { return x; }
        };"#,
    )?
    .rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn call_<'__this>(__this: &'__this crate::Derived, x: ::ffi_11::c_int) -> ::ffi_11::c_int { ... }
        }
    );
    Ok(())
}

/// `CRUBIT_THREAD_SAFE` asserts that no function returns a view into state that another function
/// can invalidate (see `annotations.h`), so a view of a thread-safe record's state binds as safe,
/// like one of any other record. The mutator, results without a safe read and `$static` results
/// are unchanged.
#[gtest]
fn test_thread_safe_record_view_of_self_is_safe() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_assumed_lifetimes_cc(
        r#"
        struct LIFETIME_PARAMS("a") View final { const char* data; };
        struct [[clang::annotate("crubit_thread_safe")]] TsBuf final {
            ~TsBuf();  // Not Unpin.
            View Name() const [[clang::lifetimebound]];
            void Grow();
            const int& Front() const;
            int Size() const;
            View $static Static() const;
        };
        "#,
    )?
    .rs_api;
    assert_rs_matches!(
        rs_api,
        quote! { pub fn Name<'__this>(&'__this self) -> crate::View<'__this> }
    );
    assert_rs_not_matches!(rs_api, quote! { pub unsafe fn Name });
    assert_rs_matches!(rs_api, quote! { pub fn Grow<'__this>(&'__this self) });
    assert_rs_not_matches!(rs_api, quote! { pub unsafe fn Grow });
    assert_rs_matches!(rs_api, quote! { pub fn Front<'__this>(&'__this self) -> ::cref::CRef });
    assert_rs_matches!(rs_api, quote! { pub fn Size<'__this>(&'__this self) -> ::ffi_11::c_int });
    assert_rs_matches!(
        rs_api,
        quote! { pub fn Static<'__this>(&'__this self) -> crate::View<'static> }
    );
    assert_rs_not_matches!(rs_api, quote! { pub unsafe fn Static });
    expect_that!(rs_api.to_string(), not(contains_substring("CRUBIT_THREAD_SAFE")));
    Ok(())
}

/// A thread-safe record whose function does return a view that another function can invalidate
/// breaks the `CRUBIT_THREAD_SAFE` contract unless that function is marked `CRUBIT_UNSAFE`, which
/// binds it as `unsafe fn`. Its mutator stays safe.
#[gtest]
fn test_thread_safe_record_view_marked_unsafe_is_unsafe() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_assumed_lifetimes_cc(
        r#"
        struct LIFETIME_PARAMS("a") View final { const char* data; };
        struct [[clang::annotate("crubit_thread_safe")]] TsBuf final {
            ~TsBuf();  // Not Unpin.
            [[clang::annotate("crubit_override_unsafe", true)]]
            View Name() const [[clang::lifetimebound]];
            void Grow();
        };
        "#,
    )?
    .rs_api;
    assert_rs_matches!(
        rs_api,
        quote! { pub unsafe fn Name<'__this>(&'__this self) -> crate::View<'__this> }
    );
    assert_rs_matches!(rs_api, quote! { pub fn Grow<'__this>(&'__this self) });
    assert_rs_not_matches!(rs_api, quote! { pub unsafe fn Grow });
    Ok(())
}

/// The same holds for a thread-safe record with inferred lifetimes (from a lifetimebound
/// constructor): a result with them binds as safe.
#[gtest]
fn test_thread_safe_inferred_record_view_of_self_is_safe() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_assumed_lifetimes_cc(
        r#"
        struct LIFETIME_PARAMS("a") View final { const char* data; };
        struct [[clang::annotate("crubit_thread_safe")]] TsMaybeOwned final {
            explicit TsMaybeOwned(View v [[clang::lifetimebound]]);
            View Name() const [[clang::lifetimebound]];
            void Reown();
          private:
            View v_;
        };
        "#,
    )?
    .rs_api;
    assert_rs_matches!(rs_api, quote! { pub fn Name });
    assert_rs_not_matches!(rs_api, quote! { pub unsafe fn Name });
    assert_rs_matches!(rs_api, quote! { pub fn Reown });
    assert_rs_not_matches!(rs_api, quote! { pub unsafe fn Reown });
    Ok(())
}

/// `T&` parameters of a thread-safe record become `&T`, and a free function's view of such a
/// parameter binds as safe too.
#[gtest]
fn test_thread_safe_record_view_of_param_is_safe() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_assumed_lifetimes_cc(
        r#"
        struct LIFETIME_PARAMS("a") View final { const char* data; };
        struct [[clang::annotate("crubit_thread_safe")]] TsBuf final {};
        View ViewOf(const TsBuf& b [[clang::lifetimebound]]);
        void GrowIt(TsBuf& b);
        "#,
    )?
    .rs_api;
    assert_rs_matches!(rs_api, quote! { pub fn ViewOf });
    assert_rs_not_matches!(rs_api, quote! { pub unsafe fn ViewOf });
    assert_rs_matches!(rs_api, quote! { pub fn GrowIt });
    assert_rs_not_matches!(rs_api, quote! { pub unsafe fn GrowIt });
    Ok(())
}

/// A conversion operator of a thread-safe record that returns a view of it is bound (as a `From`
/// impl), like one of any other record.
#[gtest]
fn test_thread_safe_record_operator_view_of_self_is_bound() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_assumed_lifetimes_cc(
        r#"
        struct LIFETIME_PARAMS("a") View final { const char* data; };
        struct [[clang::annotate("crubit_thread_safe")]] TsBuf final {
            ~TsBuf();  // Not Unpin.
            explicit operator View() const [[clang::lifetimebound]];
        };
        "#,
    )?
    .rs_api;
    assert_rs_matches!(
        rs_api,
        quote! { impl<'__this> From<&'__this crate::TsBuf> for crate::View<'__this> }
    );
    expect_that!(rs_api.to_string(), not(contains_substring("operators can't be `unsafe`")));
    Ok(())
}

/// A conversion operator annotated unsafe (here with `CRUBIT_UNSAFE`) is not bound, the same as a
/// constructor with an explicit unsafe annotation. This holds for a thread-safe record, whose
/// contract tells a view-returning function to be marked `CRUBIT_UNSAFE`, and for any other record.
#[gtest]
fn test_unsafe_conversion_operator_is_not_bound() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_assumed_lifetimes_cc(
        r#"
        struct LIFETIME_PARAMS("a") View final { const char* data; };
        struct [[clang::annotate("crubit_thread_safe")]] TsBuf final {
            ~TsBuf();  // Not Unpin.
            [[clang::annotate("crubit_override_unsafe", true)]]
            explicit operator View() const [[clang::lifetimebound]];
        };
        struct Plain final {
            [[clang::annotate("crubit_override_unsafe", true)]]
            explicit operator int() const;
        };
        "#,
    )?
    .rs_api;
    assert_rs_not_matches!(rs_api, quote! { From<&'__this crate::TsBuf> });
    assert_rs_not_matches!(rs_api, quote! { From<&'__this crate::Plain> });
    expect_that!(
        rs_api.to_string(),
        contains_substring("Unsafe annotations on conversion operators are not supported")
    );
    Ok(())
}

/// An `operator[]` of a thread-safe record that returns a reference into it is bound (as a
/// `CcIndex` impl), like one of any other record: no operator path of the removed rule is left.
#[gtest]
fn test_thread_safe_record_index_operator_view_of_self_is_bound() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_assumed_lifetimes_cc(
        r#"
        struct LIFETIME_PARAMS("a") View final { const char* data; };
        struct [[clang::annotate("crubit_thread_safe")]] TsBuf final {
            ~TsBuf();  // Not Unpin.
            const int& operator[](int i) const [[clang::lifetimebound]];
        };
        "#,
    )?
    .rs_api;
    assert_rs_matches!(rs_api, quote! { impl ::operator::CcIndex<::ffi_11::c_int> for TsBuf });
    expect_that!(rs_api.to_string(), not(contains_substring("operators can't be `unsafe`")));
    expect_that!(rs_api.to_string(), not(contains_substring("CRUBIT_THREAD_SAFE")));
    Ok(())
}

/// `CRUBIT_UNSAFE_MARK_SAFE` on a thread-safe record's view getter changes nothing: the getter
/// binds as safe with or without it.
#[gtest]
fn test_thread_safe_record_view_marked_safe_is_safe() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_assumed_lifetimes_cc(
        r#"
        struct LIFETIME_PARAMS("a") View final { const char* data; };
        struct [[clang::annotate("crubit_thread_safe")]] TsBuf final {
            ~TsBuf();  // Not Unpin.
            [[clang::annotate("crubit_override_unsafe", false)]]
            View Marked() const [[clang::lifetimebound]];
            View Unmarked() const [[clang::lifetimebound]];
            void Grow();
        };
        "#,
    )?
    .rs_api;
    assert_rs_matches!(
        rs_api,
        quote! { pub fn Marked<'__this>(&'__this self) -> crate::View<'__this> }
    );
    assert_rs_matches!(
        rs_api,
        quote! { pub fn Unmarked<'__this>(&'__this self) -> crate::View<'__this> }
    );
    assert_rs_not_matches!(rs_api, quote! { pub unsafe fn Marked });
    assert_rs_not_matches!(rs_api, quote! { pub unsafe fn Unmarked });
    Ok(())
}

/// Without `crubit_thread_safe`, `Grow` takes `&mut self`, so the borrow checker keeps it from
/// running while the view is alive, and `Name` is safe (the control for the tests above).
#[gtest]
fn test_non_thread_safe_record_view_of_self_is_safe() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_assumed_lifetimes_cc(
        r#"
        struct LIFETIME_PARAMS("a") View final { const char* data; };
        struct PlainBuf final {
            View Name() const [[clang::lifetimebound]];
            void Grow();
        };
        "#,
    )?
    .rs_api;
    assert_rs_matches!(rs_api, quote! { pub fn Name<'__this>(&'__this self) });
    assert_rs_not_matches!(rs_api, quote! { pub unsafe fn Name });
    assert_rs_matches!(rs_api, quote! { pub fn Grow<'__this>(&'__this mut self) });
    Ok(())
}

/// A public data member of a thread-safe record gets no Rust field: the body is an opaque
/// `UnsafeCell`, so safe Rust can't hold a reference to a member across a `&self` mutator.
#[gtest]
fn test_thread_safe_record_public_field_has_no_rust_field() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_assumed_lifetimes_cc(
        r#"
        struct LIFETIME_PARAMS("a") View final { const char* data; };
        struct [[clang::annotate("crubit_thread_safe")]] TsPublic final {
            View name;
            int count;
            void Grow();
        };
        "#,
    )?
    .rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            pub struct TsPublic {
                __opaque: ::core::cell::UnsafeCell<[::core::mem::MaybeUninit<u8>; ...]>,
            }
        }
    );
    assert_rs_not_matches!(rs_api, quote! { pub name });
    assert_rs_not_matches!(rs_api, quote! { pub count });
    Ok(())
}

/// A view held by a wrapper (`std::vector<View>`) of a thread-safe record's state binds as safe
/// too: no wrapper path of the removed rule is left.
#[gtest]
fn test_thread_safe_record_wrapped_view_of_self_is_safe() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_assumed_lifetimes_cc(
        r#"
        namespace std {
        template <typename T> struct allocator {};
        template <typename T, typename A = allocator<T>> class vector { T* b; T* e; T* c; };
        }  // namespace std
        struct LIFETIME_PARAMS("a") View final { const char* data; };
        struct [[clang::annotate("crubit_thread_safe")]] TsBuf final {
            ~TsBuf();  // Not Unpin.
            std::vector<View> Names() const [[clang::lifetimebound]];
            void Grow();
        };
        "#,
    )?
    .rs_api;
    assert_rs_matches!(rs_api, quote! { -> ::cc_std::std::vector::<crate::View<'__this>> });
    assert_rs_matches!(rs_api, quote! { pub fn Names });
    assert_rs_not_matches!(rs_api, quote! { pub unsafe fn Names });
    Ok(())
}

/// Class template methods whose C++20 trailing `requires` clause is unsatisfied are skipped with
/// "Function constraints are not satisfied" (whether or not their body would instantiate), while
/// methods whose constraints are satisfied are still bound.
#[gtest]
fn test_trailing_requires_constraints_on_template_methods() -> Result<()> {
    let proto = ir_proto_from_cc(
        r#"
        #pragma clang lifetime_elision
        template <typename T, bool kEnabled>
        class [[clang::annotate("crubit_always_instantiate")]] Box {
         public:
          int Satisfied() const requires(kEnabled) { return value_; }
          int UnsatisfiedInvalidBody() const requires(!kEnabled) {
            return T::nonexistent;
          }
          int UnsatisfiedValidBody() const requires(!kEnabled) { return value_; }

         private:
          int value_ = 42;
        };

        using IntBox = Box<int, true>;
        "#,
    )?;
    let ir = make_test_ir(&proto)?;
    for name in ["UnsatisfiedInvalidBody", "UnsatisfiedValidBody"] {
        let item = ir
            .unsupported_items()
            .find(|u| u.name().contains(name))
            .ok_or_else(|| anyhow!("Missing unsupported item for {name}"))?;
        expect_true!(
            item.errors()
                .iter()
                .any(|e| e.message.contains("Function constraints are not satisfied")),
            "Expected 'Function constraints are not satisfied' for {name}, got: {:?}",
            item.errors()
        );
    }
    let BindingsTokens { rs_api, .. } = generate_bindings_tokens_for_test(ir)?;
    assert_rs_matches!(
        rs_api,
        quote! {
            impl IntBox {
                ...
                pub fn Satisfied<'a>(&'a self) -> ::ffi_11::c_int { ... }
            }
        }
    );
    assert_rs_not_matches!(rs_api, quote! { UnsatisfiedInvalidBody });
    assert_rs_not_matches!(rs_api, quote! { UnsatisfiedValidBody });
    Ok(())
}

/// A hard error while checking a trailing `requires` clause must only drop the constrained method,
/// rather than fail the whole target.
#[gtest]
fn test_trailing_requires_hard_error_only_drops_constrained_method() -> Result<()> {
    let proto = ir_proto_from_cc(
        r#"
        #pragma clang lifetime_elision
        template <typename T>
        struct Trait {
          static_assert(sizeof(T) == 0);
          static constexpr bool value = true;
        };

        template <typename T>
        class [[clang::annotate("crubit_always_instantiate")]] Box {
         public:
          int Bad() const requires(Trait<T>::value) { return 1; }
          int Good() const { return 2; }
        };

        using IntBox = Box<int>;
        "#,
    )?;
    let ir = make_test_ir(&proto)?;
    let BindingsTokens { rs_api, .. } = generate_bindings_tokens_for_test(ir)?;
    assert_rs_not_matches!(rs_api, quote! { pub fn Bad });
    assert_rs_matches!(rs_api, quote! { pub fn Good });
    Ok(())
}

/// Clang reports a hard error in a trailing `requires` clause only once, and can cache the clause
/// as satisfied. The constrained method (and its callers) must be dropped regardless of whether
/// the error is first reported when importing the method or when instantiating one of its callers.
#[gtest]
fn test_trailing_requires_hard_error_is_remembered() -> Result<()> {
    let proto = ir_proto_from_cc(
        r#"
        #pragma clang lifetime_elision
        template <typename T>
        struct Trait {
          // Unlike a failed `static_assert`, this error leaves `Trait<T>` valid in Clang's eyes,
          // and `value` usable.
          typename T::nonexistent BadDeclaration();
          static constexpr bool value = true;
        };

        template <typename T>
        class [[clang::annotate("crubit_always_instantiate")]] CallerFirst {
         public:
          int Caller() const { return Bad(); }
          int Bad() const requires(Trait<T>::value) { return 1; }
        };
        using IntCallerFirst = CallerFirst<int>;

        template <typename T>
        class [[clang::annotate("crubit_always_instantiate")]] CallerLast {
         public:
          int Bad() const requires(Trait<T*>::value) { return 1; }
          int Caller() const { return Bad(); }
        };
        using IntCallerLast = CallerLast<int>;
        "#,
    )?;
    let ir = make_test_ir(&proto)?;
    let BindingsTokens { rs_api, .. } = generate_bindings_tokens_for_test(ir)?;
    assert_rs_matches!(rs_api, quote! { pub struct IntCallerFirst });
    assert_rs_matches!(rs_api, quote! { pub struct IntCallerLast });
    assert_rs_not_matches!(rs_api, quote! { pub fn Bad });
    assert_rs_not_matches!(rs_api, quote! { pub fn Caller });
    Ok(())
}

/// Checking a trailing `requires` clause can queue an instantiation. If the clause is satisfied,
/// then Crubit runs the queued instantiation together with the body of the method. If it fails,
/// then the method and its callers must be dropped.
#[gtest]
fn test_trailing_requires_pending_instantiation_error_drops_method_and_callers() -> Result<()> {
    let proto = ir_proto_from_cc(
        r#"
        #pragma clang lifetime_elision
        template <typename T>
        void BrokenRuntime() {
          (void)T::nonexistent;
        }

        template <typename T>
        constexpr bool CheckWithRuntimeBranch() {
          if (!__builtin_is_constant_evaluated()) {
            BrokenRuntime<T>();
          }
          return true;
        }

        template <typename T>
        class [[clang::annotate("crubit_always_instantiate")]] Box {
         public:
          int Bad() const requires(CheckWithRuntimeBranch<T>()) { return 1; }
          int Caller() const { return Bad(); }
          int Good() const { return 2; }
        };

        using IntBox = Box<int>;
        "#,
    )?;
    let ir = make_test_ir(&proto)?;
    let BindingsTokens { rs_api, .. } = generate_bindings_tokens_for_test(ir)?;
    assert_rs_not_matches!(rs_api, quote! { pub fn Bad });
    assert_rs_not_matches!(rs_api, quote! { pub fn Caller });
    assert_rs_matches!(rs_api, quote! { pub fn Good });
    Ok(())
}

/// Crubit can instantiate the body of a copy constructor in two places: when it imports the class
/// (`GetInvalidCallTarget`), and when it imports the constructor. Both must check the trailing
/// `requires` clause first, so a constrained-out copy constructor does not instantiate and poison
/// template specializations referenced only in its body.
#[gtest]
fn test_trailing_requires_skips_copy_ctor_body_instantiation() -> Result<()> {
    let proto = ir_proto_from_cc(
        r#"
        #pragma clang lifetime_elision
        template <typename T>
        struct Poison {
          static_assert(sizeof(T) == 0, "must not instantiate Poison");
        };

        template <typename T>
        class [[clang::annotate("crubit_always_instantiate")]] Box {
         public:
          Box() = default;
          Box(const Box&) requires(sizeof(T) == 0) { (void)sizeof(Poison<T>); }
          int value = 0;
        };

        using IntBox = Box<int>;
        void TakePoison(Poison<int>*);
        "#,
    )?;
    let ir = make_test_ir(&proto)?;
    let BindingsTokens { rs_api, .. } = generate_bindings_tokens_for_test(ir)?;
    let rs_api_str = rs_api.to_string();
    expect_that!(rs_api_str, contains_substring("must not instantiate Poison"));
    expect_that!(
        rs_api_str,
        not(contains_substring("in instantiation of member function 'Box<int>::Box'"))
    );
    Ok(())
}

/// `Holder::operator=` calls `Box<int>::operator=`, which already failed to instantiate. Then Clang
/// marks `Holder::operator=` as invalid without reporting an error, and it must not be bound.
#[gtest]
fn test_implicit_assignment_that_calls_invalid_template_method() -> Result<()> {
    let proto = ir_proto_from_cc(
        r#"
        #pragma clang lifetime_elision
        template <typename T>
        class [[clang::annotate("crubit_always_instantiate")]] Box {
         public:
          Box() = default;
          Box(const Box&) {}
          Box& operator=(const Box&) {
            (void)T::nonexistent;
            return *this;
          }
        };
        using IntBox = Box<int>;

        struct Holder {
          int value = 0;
          IntBox box;
        };
        "#,
    )?;
    let ir = make_test_ir(&proto)?;
    let BindingsTokens { rs_api, rs_api_impl } = generate_bindings_tokens_for_test(ir)?;
    assert_rs_matches!(rs_api, quote! { pub struct Holder });
    assert_cc_not_matches!(rs_api_impl, quote! { __this->operator=(...) });
    Ok(())
}

const ABSL_OPTIONAL_REF_PRELUDE: &str = r#"
namespace absl {
template <typename T>
class optional_ref {
 public:
  constexpr optional_ref(T* p) : ptr_(p) {}
 private:
  T* const ptr_;
};
}  // namespace absl
"#;

#[gtest]
fn test_absl_optional_ref_const_and_mut_params() -> Result<()> {
    let BindingsTokens { rs_api, rs_api_impl } =
        generate_bindings_tokens_from_assumed_lifetimes_cc(&format!(
            r#"
            {ABSL_OPTIONAL_REF_PRELUDE}
            struct UnpinStruct final {{ int x; }};
            struct NonUnpinStruct final {{ ~NonUnpinStruct(); int x; }};
            struct [[clang::annotate("crubit_thread_safe")]] ThreadSafeStruct final {{
                ~ThreadSafeStruct();
            }};
            struct Incomplete;
            struct [[clang::annotate("crubit_thread_safe")]] IncompleteThreadSafe;

            void TakesConstInt(absl::optional_ref<const int> x);
            void TakesMutInt(absl::optional_ref<int> x);
            void TakesConstUnpin(absl::optional_ref<const UnpinStruct> s);
            void TakesMutUnpin(absl::optional_ref<UnpinStruct> s);
            void TakesConstNonUnpin(absl::optional_ref<const NonUnpinStruct> s);
            void TakesMutNonUnpin(absl::optional_ref<NonUnpinStruct> s);
            void TakesThreadSafe(absl::optional_ref<ThreadSafeStruct> s);
            void TakesConstThreadSafe(absl::optional_ref<const ThreadSafeStruct> s);
            void TakesIncompleteConst(absl::optional_ref<const Incomplete> s);
            void TakesIncompleteMut(absl::optional_ref<Incomplete> s);
            void TakesIncompleteThreadSafe(absl::optional_ref<IncompleteThreadSafe> s);
            "#
        ))?;
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn TakesConstInt<'x>(x: ::core::option::Option<&'x ::ffi_11::c_int>) {
                unsafe {
                    crate::detail::...(
                        ::core::option::Option::map_or(
                            x,
                            ::core::ptr::null(),
                            ::core::ptr::from_ref
                        )
                    )
                }
            }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn TakesMutInt<'x>(x: ::core::option::Option<&'x mut ::ffi_11::c_int>) {
                unsafe {
                    crate::detail::...(
                        ::core::option::Option::map_or(
                            x,
                            ::core::ptr::null_mut(),
                            ::core::ptr::from_mut
                        )
                    )
                }
            }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn TakesConstUnpin<'s>(s: ::core::option::Option<&'s crate::UnpinStruct>)
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn TakesMutUnpin<'s>(s: ::core::option::Option<&'s mut crate::UnpinStruct>)
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn TakesConstNonUnpin<'s>(s: ::core::option::Option<&'s crate::NonUnpinStruct>)
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn TakesMutNonUnpin<'s>(
                s: ::core::option::Option<::core::pin::Pin<&'s mut crate::NonUnpinStruct>>
            ) {
                unsafe {
                    crate::detail::...(
                        ::core::option::Option::map_or(
                            s,
                            ::core::ptr::null_mut(),
                            |r| ::core::ptr::from_mut(::core::pin::Pin::into_inner_unchecked(r))
                        )
                    )
                }
            }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn TakesThreadSafe<'s>(s: ::core::option::Option<&'s crate::ThreadSafeStruct>) {
                unsafe {
                    crate::detail::...(
                        ::core::option::Option::map_or(
                            s,
                            ::core::ptr::null_mut(),
                            |r| ::core::ptr::from_ref(r).cast_mut()
                        )
                    )
                }
            }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn TakesConstThreadSafe<'s>(s: ::core::option::Option<&'s crate::ThreadSafeStruct>) {
                unsafe {
                    crate::detail::...(
                        ::core::option::Option::map_or(
                            s,
                            ::core::ptr::null(),
                            ::core::ptr::from_ref
                        )
                    )
                }
            }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn TakesIncompleteConst<'s>(
                s: ::core::option::Option<::cref::CRef<'s, crate::Incomplete>>
            ) {
                unsafe {
                    crate::detail::...(
                        ::core::option::Option::map_or(
                            s,
                            ::core::ptr::null(),
                            ::cref::CRef::as_ptr
                        )
                    )
                }
            }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn TakesIncompleteMut<'s>(
                s: ::core::option::Option<::cref::CMut<'s, crate::Incomplete>>
            ) {
                unsafe {
                    crate::detail::...(
                        ::core::option::Option::map_or(
                            s,
                            ::core::ptr::null_mut(),
                            ::cref::CMut::as_mut_ptr
                        )
                    )
                }
            }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn TakesIncompleteThreadSafe<'s>(
                s: ::core::option::Option<::cref::CMut<'s, crate::IncompleteThreadSafe>>
            )
        }
    );
    // The `extern "C"` thunk for `TakesConstInt` takes a raw pointer and retains
    // `func.lifetime_inputs()` (matching `c9::Co` and `ComposablyBridged` thunks).
    assert_rs_matches!(
        rs_api,
        quote! {
            mod detail {
                ...
                unsafe extern "C" {
                    ...
                    pub(crate) unsafe fn ...<'x>(x: *const ::ffi_11::c_int);
                    ...
                }
            }
        }
    );
    assert_cc_matches!(
        rs_api_impl,
        quote! {
            extern "C" void ...(int const* x) {
                TakesConstInt(static_cast<class absl::optional_ref<const int>>(x));
            }
        }
    );
    assert_cc_matches!(
        rs_api_impl,
        quote! {
            extern "C" void ...(struct ThreadSafeStruct* s) {
                TakesThreadSafe(static_cast<class absl::optional_ref<struct ThreadSafeStruct>>(s));
            }
        }
    );
    assert_cc_matches!(
        rs_api_impl,
        quote! {
            extern "C" void ...(struct ThreadSafeStruct const* s) {
                TakesConstThreadSafe(
                    static_cast<class absl::optional_ref<const struct ThreadSafeStruct>>(s)
                );
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_absl_optional_ref_unknown_lifetime_and_without_assume_lifetimes() -> Result<()> {
    let rs_api_unknown = generate_bindings_tokens_from_assumed_lifetimes_cc(&format!(
        r#"
        {ABSL_OPTIONAL_REF_PRELUDE}
        struct [[clang::annotate("crubit_thread_safe")]] ThreadSafe {{ int x; }};
        void TakesUnknown(absl::optional_ref<const int> $unknown x);
        void TakesUnknownThreadSafe(absl::optional_ref<ThreadSafe> $unknown s);
        "#
    ))?
    .rs_api;
    assert_rs_matches!(
        rs_api_unknown,
        quote! { pub unsafe fn TakesUnknown(x: *const ::ffi_11::c_int) }
    );
    assert_rs_matches!(
        rs_api_unknown,
        quote! { pub unsafe fn TakesUnknownThreadSafe(s: *mut crate::ThreadSafe) }
    );
    assert_rs_matches!(
        rs_api_unknown,
        quote! {
            unsafe extern "C" {
                ...
                pub(crate) unsafe fn ...(s: *mut crate::ThreadSafe);
            }
        }
    );

    let rs_api_legacy = generate_bindings_tokens_from_cc(&format!(
        r#"
        {ABSL_OPTIONAL_REF_PRELUDE}
        struct [[clang::annotate("crubit_thread_safe")]] ThreadSafe {{ int x; }};
        using OptThreadSafe = absl::optional_ref<ThreadSafe>;
        void TakesWithoutAssumeLifetimes(absl::optional_ref<const int> x);
        void TakesMutThreadSafeLegacy(absl::optional_ref<ThreadSafe> s);
        void TakesConstThreadSafeLegacy(absl::optional_ref<const ThreadSafe> s);
        void TakesAliasedThreadSafeLegacy(OptThreadSafe s);
        struct UnpinLegacy {{
          explicit UnpinLegacy(absl::optional_ref<const int> x);
          UnpinLegacy(absl::optional_ref<const int> a, absl::optional_ref<const int> b);
          UnpinLegacy& operator=(absl::optional_ref<const int> x);
          const int& operator[](absl::optional_ref<const int> idx) const;
          UnpinLegacy& operator+=(absl::optional_ref<const int> delta);
          UnpinLegacy operator+(absl::optional_ref<const int> rhs) const;
          int v;
        }};
        struct NonUnpin {{
          explicit NonUnpin(absl::optional_ref<const int> x);
          NonUnpin(const NonUnpin&) = delete;
        }};
        "#
    ))?
    .rs_api;
    assert_rs_matches!(
        rs_api_legacy,
        quote! { pub unsafe fn TakesWithoutAssumeLifetimes(x: *const ::ffi_11::c_int) }
    );
    // Both mutable and const `CRUBIT_THREAD_SAFE` (including via a type alias) map to safe
    // `Option<&ThreadSafe>` even without `assume_lifetimes`, matching `ThreadSafe&`.
    assert_rs_matches!(
        rs_api_legacy,
        quote! { pub fn TakesMutThreadSafeLegacy(s: ::core::option::Option<&crate::ThreadSafe>) }
    );
    assert_rs_matches!(
        rs_api_legacy,
        quote! { pub fn TakesConstThreadSafeLegacy(s: ::core::option::Option<&crate::ThreadSafe>) }
    );
    assert_rs_matches!(
        rs_api_legacy,
        quote! { pub fn TakesAliasedThreadSafeLegacy(s: ::core::option::Option<&crate::ThreadSafe>) }
    );
    assert_rs_matches!(
        rs_api_legacy,
        quote! {
            impl<'__unelided> From<::core::option::Option<&'__unelided ::ffi_11::c_int>>
                for UnpinLegacy
        }
    );
    assert_rs_matches!(
        rs_api_legacy,
        quote! {
            impl<'__unelided_0, '__unelided_1> From<(
                ::core::option::Option<&'__unelided_0 ::ffi_11::c_int>,
                ::core::option::Option<&'__unelided_1 ::ffi_11::c_int>
            )> for UnpinLegacy
        }
    );
    assert_rs_matches!(
        rs_api_legacy,
        quote! {
            impl<'__unelided> ::ctor::UnpinAssign<::core::option::Option<&'__unelided ::ffi_11::c_int>>
                for UnpinLegacy
        }
    );
    assert_rs_matches!(
        rs_api_legacy,
        quote! {
            impl<'__unelided> ::core::ops::Index<::core::option::Option<&'__unelided ::ffi_11::c_int>>
                for UnpinLegacy
        }
    );
    assert_rs_matches!(
        rs_api_legacy,
        quote! {
            impl<'__unelided> ::core::ops::AddAssign<::core::option::Option<&'__unelided ::ffi_11::c_int>>
                for UnpinLegacy
        }
    );
    assert_rs_matches!(
        rs_api_legacy,
        quote! {
            impl<'__unelided> ::core::ops::Add<::core::option::Option<&'__unelided ::ffi_11::c_int>>
                for &crate::UnpinLegacy
        }
    );
    assert_rs_matches!(
        rs_api_legacy,
        quote! {
            impl<'__unelided> ::ctor::CtorNew<::core::option::Option<&'__unelided ::ffi_11::c_int>>
                for NonUnpin
        }
    );
    Ok(())
}

#[gtest]
fn test_absl_optional_ref_pointers_typedef_const_and_alias_suppression() -> Result<()> {
    let BindingsTokens { rs_api, rs_api_impl } =
        generate_bindings_tokens_from_assumed_lifetimes_cc(&format!(
            r#"
            {ABSL_OPTIONAL_REF_PRELUDE}
            using ConstInt = const int;
            using OptConstInt = absl::optional_ref<const int>;
            void TakesTypedefConst(absl::optional_ref<ConstInt> x);
            void TakesMutPtrElem(absl::optional_ref<int*> p);
            void TakesPtrToConstElem(absl::optional_ref<const int*> p);
            void TakesConstPtrElem(absl::optional_ref<int* const> p);
            void TakesAliasParam(OptConstInt x);
            "#
        ))?;
    assert_rs_matches!(
        rs_api,
        quote! { pub fn TakesTypedefConst<'x>(x: ::core::option::Option<&'x ::ffi_11::c_int>) }
    );
    assert_rs_matches!(
        rs_api,
        quote! { pub unsafe fn TakesMutPtrElem<'p>(p: ::core::option::Option<&'p mut *mut ::ffi_11::c_int>) }
    );
    assert_rs_matches!(
        rs_api,
        quote! { pub unsafe fn TakesPtrToConstElem<'p>(p: ::core::option::Option<&'p mut *const ::ffi_11::c_int>) }
    );
    assert_rs_matches!(
        rs_api,
        quote! { pub unsafe fn TakesConstPtrElem<'p>(p: ::core::option::Option<&'p *mut ::ffi_11::c_int>) }
    );
    assert_rs_matches!(
        rs_api,
        quote! { pub fn TakesAliasParam<'x>(x: ::core::option::Option<&'x ::ffi_11::c_int>) }
    );
    // `OptConstInt` must not be emitted as a Rust type alias, and neither the alias nor the
    // optional_ref parameter should pull in composable bridging headers (`bridge.h` / `slot.h`).
    assert_rs_not_matches!(rs_api, quote! { pub type OptConstInt });
    let impl_str = rs_api_impl.to_string();
    expect_that!(impl_str, not(contains_substring("bridge.h")));
    expect_that!(impl_str, not(contains_substring("slot.h")));
    Ok(())
}

#[gtest]
fn test_absl_optional_ref_class_template_with_argument_lifetime() -> Result<()> {
    let BindingsTokens { rs_api, .. } =
        generate_bindings_tokens_from_assumed_lifetimes_cc(&format!(
            r#"
            {ABSL_OPTIONAL_REF_PRELUDE}
            template <class T>
            class [[clang::annotate("crubit_always_instantiate")]] Box {{
             public:
              using MaybeConstBox = absl::optional_ref<const Box>;
              using MaybeMutBox = absl::optional_ref<Box>;
              void CopyFrom(absl::optional_ref<const Box> other);
              void CopyFromAlias(MaybeConstBox other);
              Box& operator=(MaybeMutBox other);
              const Box& Pick(absl::optional_ref<const Box> other [[clang::lifetimebound]]) const;
             private:
              T value;
            }};
            Box<int& $a> MakeBox(int& $a x);
            "#
        ))?;
    // `other`'s inner `Box` lifetime must be tied to `'T` (the struct's template-argument
    // lifetime), including through type aliases and `[[clang::lifetimebound]]`, rather than
    // getting an unrelated lifetime parameter or projecting to `'static`.
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn CopyFrom<'__this, 'other>(
                &'__this mut self,
                other: ::core::option::Option<&'other Self>
            )
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn CopyFromAlias<'__this, 'other>(
                &'__this mut self,
                other: ::core::option::Option<&'other Self>
            )
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            impl<'T, 'other> ::ctor::UnpinAssign<::core::option::Option<&'other mut Self>>
                for __CcTemplateInst3BoxIRiE<'T>
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn Pick<'__rv, '__this>(
                &'__this self,
                other: ::core::option::Option<&'__rv Self>
            ) -> ::cref::CRef<'__rv, crate::zz_template_instantiations::__CcTemplateInst3BoxIRiE<'T>>
        }
    );
    Ok(())
}

#[gtest]
fn test_absl_optional_ref_private_field_and_template_arg_lifetime_soundness() -> Result<()> {
    let BindingsTokens { rs_api, .. } =
        generate_bindings_tokens_from_assumed_lifetimes_cc(&format!(
            r#"
            {ABSL_OPTIONAL_REF_PRELUDE}
            class Holder {{
             public:
              explicit Holder(absl::optional_ref<const int> x [[clang::lifetimebound]]) : x_(x) {{}}
             private:
              absl::optional_ref<const int> x_;
            }};

            template <class T>
            class [[clang::annotate("crubit_always_instantiate")]] Wrapper {{
             public:
              explicit Wrapper(T x) : x_(x) {{}}
             private:
              T x_;
            }};
            Wrapper<absl::optional_ref<const int> $a> MakeWrapper(
                absl::optional_ref<const int> $a x);

            class LIFETIME_PARAMS("a") View {{
             private:
              const int* $a p;
            }};
            using OptView = absl::optional_ref<const View>;
            void ReadAliasedView(OptView v);
            "#
        ))?;
    // Private `absl::optional_ref` field implies lifetime arity 1 from `[[clang::lifetimebound]]`.
    assert_rs_matches!(
        rs_api,
        quote! {
            impl<'__implicit> From<::core::option::Option<&'__implicit ::ffi_11::c_int>>
                for Holder<'__implicit>
        }
    );
    // `Wrapper<absl::optional_ref<const int>>` gets a template-argument lifetime `'T`.
    assert_rs_matches!(
        rs_api,
        quote! {
            impl<'T> From<::core::option::Option<&'T ::ffi_11::c_int>>
                for __CcTemplateInst7WrapperIN4absl12optional_refIKiEEE<'T>
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn MakeWrapper<'a>(
                x: ::core::option::Option<&'a ::ffi_11::c_int>
            ) -> crate::zz_template_instantiations::__CcTemplateInst7WrapperIN4absl12optional_refIKiEEE<'a>
        }
    );
    // Type alias to `absl::optional_ref<const View>` propagates inner `View` lifetime (not `'static`).
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn ReadAliasedView<'v, 'v_0>(v: ::core::option::Option<&'v_0 crate::View<'v>>)
        }
    );
    Ok(())
}

#[gtest]
fn test_absl_optional_ref_cross_target_unknown_alias_and_uniform_repr_thunk_lifetimes() -> Result<()>
{
    // Target A (without `assume_lifetimes`) defines a type alias to `absl::optional_ref`.
    // Target B (with `assume_lifetimes`) uses it with `$unknown` — must stay an `unsafe` raw ptr.
    // Also exercises `--lazy_import_alien_decls` + `--check_importer_invariants`.
    let dep = format!(
        r#"
        {ABSL_OPTIONAL_REF_PRELUDE}
        using LegacyOptInt = absl::optional_ref<const int>;
        "#
    );
    let proto = ir_testing::ir_proto_from_cc_dependency_with_lazy_import(
        test_platform(),
        r#"
        namespace std {
        template <typename T>
        class optional {
         public:
          alignas(T) char storage[sizeof(T)];
          bool engaged;
        };
        }  // namespace std
        class [[clang::annotate("lifetime_params", "a")]] View {
         private:
          const int* [[clang::annotate_type("lifetime", "a")]] p;
        };
        void TakesCrossTargetUnknown(
            LegacyOptInt [[clang::annotate_type("lifetime", "unknown")]] x);
        [[clang::annotate("lifetime_params", "a")]]
        void TakesOptStdOptionalView(
            absl::optional_ref<const std::optional<
                View [[clang::annotate_type("lifetime", "a")]]>> x);
        "#,
        &dep,
        Some("assume_lifetimes"),
    )?;
    let mut ir = make_test_ir_dependency(&proto, Some("assume_lifetimes"))?;
    *ir.target_crubit_features_mut(&ir::BazelLabel::from(ir_testing::DEPENDENCY_TARGET)) -=
        crubit_feature::CrubitFeature::AssumeLifetimes;
    let BindingsTokens { rs_api, .. } = generate_bindings_tokens_for_test(ir)?;
    assert_rs_matches!(
        rs_api,
        quote! { pub unsafe fn TakesCrossTargetUnknown(x: *const ::ffi_11::c_int) }
    );
    // Thunk for `absl::optional_ref<const std::optional<View $a>>` must declare `'a`.
    assert_rs_matches!(
        rs_api,
        quote! {
            mod detail {
                ...
                unsafe extern "C" {
                    ...
                    pub(crate) unsafe fn ...<'a, 'x>(
                        x: *const ::cc_std::std::trivial_optional::<crate::View<'a>>
                    );
                    ...
                }
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_absl_optional_ref_unsupported_positions() -> Result<()> {
    let BindingsTokens { rs_api, rs_api_impl } =
        generate_bindings_tokens_from_assumed_lifetimes_cc(&format!(
            r#"
            {ABSL_OPTIONAL_REF_PRELUDE}
            namespace std {{
            template <typename T> class optional {{ T x; }};
            template <typename T1, typename T2> struct pair {{ T1 first; T2 second; }};
            }}  // namespace std
            namespace c9 {{
            template <typename T> class Co {{ T* p; }};
            }}  // namespace c9
            namespace absl {{
            template <typename Sig> class AnyInvocable {{ void* p; }};
            template <typename Sig> class FunctionRef {{ void* p; }};
            }}  // namespace absl
            struct [[clang::annotate("crubit_bridge_rust_name", "MyBridge")]]
                   [[clang::annotate("crubit_bridge_abi_rust", "MyBridgeAbi")]]
                   [[clang::annotate("crubit_bridge_abi_cpp", "MyBridgeAbiCpp")]]
                   CustomBridged {{}};
            template <typename T>
            struct [[clang::annotate("crubit_bridge_rust_name", "MyGenericBridge")]]
                   [[clang::annotate("crubit_bridge_abi_rust", "MyGenericBridgeAbi")]]
                   [[clang::annotate("crubit_bridge_abi_cpp", "MyGenericBridgeAbiCpp")]]
                   GenericBridged {{}};

            using BadGenericBridgeAlias = GenericBridged<absl::optional_ref<const int>>;
            using BadAnyInvocableAlias = absl::AnyInvocable<void(absl::optional_ref<const int>)>;

            absl::optional_ref<const int> ReturnsOptionalRef();
            void TakesStdOptional(std::optional<absl::optional_ref<const int>> o);
            void TakesStdPair(std::pair<absl::optional_ref<const int>, int> p);
            c9::Co<absl::optional_ref<const int>> ReturnsCoOptionalRef();
            void TakesNestedOptionalRef(absl::optional_ref<const absl::optional_ref<const int>> n);
            void TakesCustomBridgedRef(absl::optional_ref<const CustomBridged> b);
            void TakesGenericBridged(GenericBridged<absl::optional_ref<const int>> g);
            void TakesAnyInvocable(absl::AnyInvocable<void(absl::optional_ref<const int>)> f);
            void TakesFunctionRef(absl::FunctionRef<void(absl::optional_ref<const int>)> f);
            extern absl::optional_ref<const int> kGlobalOptionalRef;
            struct HoldsOptionalRef {{
              absl::optional_ref<const int> field;
            }};
            "#
        ))?;
    let rs_api_str = rs_api.to_string();
    expect_that!(
        rs_api_str,
        contains_substring("returning `absl::optional_ref` is not yet supported")
    );
    expect_that!(
        rs_api_str,
        contains_substring("`absl::optional_ref` cannot be used inside `std::optional`")
    );
    expect_that!(
        rs_api_str,
        contains_substring("`absl::optional_ref` cannot be used inside `std::pair`")
    );
    expect_that!(
        rs_api_str,
        contains_substring("`absl::optional_ref` cannot be used inside `c9::Co`")
    );
    expect_that!(rs_api_str, contains_substring("nested `absl::optional_ref` is not supported"));
    expect_that!(
        rs_api_str,
        contains_substring("Bridging types are not supported as pointee/referent types.")
    );
    expect_that!(
        rs_api_str,
        contains_substring("`absl::optional_ref` cannot be used in bridge type arguments")
    );
    expect_that!(
        rs_api_str,
        contains_substring("`absl::optional_ref` cannot be used inside a callable signature")
    );
    expect_that!(
        rs_api_str,
        contains_substring("`absl::optional_ref` cannot be used as a global variable")
    );
    expect_that!(rs_api_str, contains_substring("crubit.rs/errors/bridge_field"));
    assert_rs_not_matches!(rs_api, quote! { pub type BadGenericBridgeAlias });
    assert_rs_not_matches!(rs_api, quote! { pub type BadAnyInvocableAlias });
    assert_rs_not_matches!(rs_api, quote! { pub fn ReturnsOptionalRef });
    assert_rs_not_matches!(rs_api, quote! { pub fn TakesStdOptional });
    assert_rs_not_matches!(rs_api, quote! { pub fn TakesStdPair });
    assert_rs_not_matches!(rs_api, quote! { pub fn ReturnsCoOptionalRef });
    assert_rs_not_matches!(rs_api, quote! { pub fn TakesNestedOptionalRef });
    assert_rs_not_matches!(rs_api, quote! { pub fn TakesCustomBridgedRef });
    assert_rs_not_matches!(rs_api, quote! { pub fn TakesGenericBridged });
    assert_rs_not_matches!(rs_api, quote! { pub fn TakesAnyInvocable });
    assert_rs_not_matches!(rs_api, quote! { pub fn TakesFunctionRef });
    assert_rs_not_matches!(rs_api, quote! { pub static kGlobalOptionalRef });
    assert_rs_not_matches!(rs_api, quote! { pub field: });
    let impl_str = rs_api_impl.to_string();
    expect_that!(impl_str, not(contains_substring("bridge.h")));
    expect_that!(impl_str, not(contains_substring("slot.h")));
    Ok(())
}

#[gtest]
fn test_absl_optional_ref_inline_cpp() -> Result<()> {
    // Without `assume_lifetimes`: raw pointer parameter passed directly into `inline_cpp!`.
    let proto_raw = ir_testing::ir_proto_from_cc_dependency(
        test_platform(),
        "inline int Read(absl::optional_ref<const int> x) { (void)x; return 0; }",
        ABSL_OPTIONAL_REF_PRELUDE,
        None,
        /* kythe_annotations= */ false,
        /* carcinize= */ true,
    )?;
    let BindingsTokens { rs_api: rs_api_raw, .. } =
        generate_bindings_tokens_for_test(make_test_ir(&proto_raw)?)?;
    assert_rs_matches!(
        rs_api_raw,
        quote! {
            pub unsafe fn Read(x: *const ::ffi_11::c_int) -> ::ffi_11::c_int {
                unsafe {
                    (::inline_cpp_macro::inline_cpp! {
                        (int const * __x) -> int {
                            auto x = static_cast<class absl::optional_ref<const int>>(__x);
                            { (void)x; return 0; }
                        }
                    })(x)
                }
            }
        }
    );

    // With `assume_lifetimes` + `proto_references`: regular `Option<&T>` / `ThreadSafe` /
    // `Pin<&mut NonUnpin>` / `CRef` map via `map_or`, while `Option<MyMessageView<'_>>`
    // transmutes to the tagged raw pointer expected by `inline_cpp!`.
    let dep_with_proto = format!(
        r#"
        {ABSL_OPTIONAL_REF_PRELUDE}
        namespace {PROTOBUF_NAMESPACE} {{
        struct MessageLite {{}};
        struct Message : public MessageLite {{}};
        }}  // namespace {PROTOBUF_NAMESPACE}
        class MyMessage : public {PROTOBUF_NAMESPACE}::Message {{}};
        using MyMessageAlias = MyMessage;
        struct [[clang::annotate("crubit_thread_safe")]] ThreadSafe {{ ~ThreadSafe(); }};
        struct NonUnpin {{ ~NonUnpin(); int x; }};
        struct Incomplete;
        "#
    );
    let proto_assumed = ir_testing::ir_proto_from_cc_dependency(
        test_platform(),
        r#"
        inline int ReadInt(absl::optional_ref<const int> x) { (void)x; return 0; }
        inline int ReadProto(absl::optional_ref<const MyMessage> m) { (void)m; return 0; }
        inline int ReadProtoAlias(absl::optional_ref<const MyMessageAlias> m) { (void)m; return 0; }
        inline int UseThreadSafe(absl::optional_ref<ThreadSafe> s) { (void)s; return 0; }
        inline int UseNonUnpin(absl::optional_ref<NonUnpin> s) { (void)s; return 0; }
        inline int UseIncomplete(absl::optional_ref<const Incomplete> s) { (void)s; return 0; }
        "#,
        &dep_with_proto,
        Some("assume_lifetimes,proto_references"),
        /* kythe_annotations= */ false,
        /* carcinize= */ true,
    )?;
    let BindingsTokens { rs_api: rs_api_assumed, .. } = generate_bindings_tokens_for_test(
        make_test_ir_dependency(&proto_assumed, Some("assume_lifetimes,proto_references"))?,
    )?;
    assert_rs_matches!(
        rs_api_assumed,
        quote! {
            pub fn ReadInt<'x>(x: ::core::option::Option<&'x ::ffi_11::c_int>) -> ::ffi_11::c_int {
                unsafe {
                    (::inline_cpp_macro::inline_cpp! {
                        (int const * __x) -> int {
                            auto x = static_cast<class absl::optional_ref<const int>>(__x);
                            { (void)x; return 0; }
                        }
                    })(::core::option::Option::map_or(
                        x,
                        ::core::ptr::null(),
                        ::core::ptr::from_ref
                    ))
                }
            }
        }
    );
    assert_rs_matches!(
        rs_api_assumed,
        quote! {
            pub fn ReadProto<'m>(
                m: ::core::option::Option<::dependency::MyMessageView<'m>>
            ) -> ::ffi_11::c_int {
                unsafe {
                    (::inline_cpp_macro::inline_cpp! {
                        (class MyMessage const * __m) -> int {
                            auto m = static_cast<class absl::optional_ref<const class MyMessage>>(__m);
                            { (void)m; return 0; }
                        }
                    })(::core::mem::transmute(m))
                }
            }
        }
    );
    assert_rs_matches!(
        rs_api_assumed,
        quote! {
            pub fn ReadProtoAlias<'m>(
                m: ::core::option::Option<::dependency::MyMessageView<'m>>
            ) -> ::ffi_11::c_int {
                unsafe {
                    (::inline_cpp_macro::inline_cpp! {
                        (class MyMessage const * __m) -> int {
                            auto m = static_cast<class absl::optional_ref<const class MyMessage>>(__m);
                            { (void)m; return 0; }
                        }
                    })(::core::mem::transmute(m))
                }
            }
        }
    );
    assert_rs_matches!(
        rs_api_assumed,
        quote! {
            pub fn UseThreadSafe<'s>(
                s: ::core::option::Option<&'s ::dependency::ThreadSafe>
            ) -> ::ffi_11::c_int {
                unsafe {
                    (::inline_cpp_macro::inline_cpp! {
                        (struct ThreadSafe * __s) -> int {
                            auto s = static_cast<class absl::optional_ref<struct ThreadSafe>>(__s);
                            { (void)s; return 0; }
                        }
                    })(::core::option::Option::map_or(
                        s,
                        ::core::ptr::null_mut(),
                        |r| ::core::ptr::from_ref(r).cast_mut()
                    ))
                }
            }
        }
    );
    assert_rs_matches!(
        rs_api_assumed,
        quote! {
            pub fn UseNonUnpin<'s>(
                s: ::core::option::Option<::core::pin::Pin<&'s mut ::dependency::NonUnpin>>
            ) -> ::ffi_11::c_int {
                unsafe {
                    (::inline_cpp_macro::inline_cpp! {
                        (struct NonUnpin * __s) -> int {
                            auto s = static_cast<class absl::optional_ref<struct NonUnpin>>(__s);
                            { (void)s; return 0; }
                        }
                    })(::core::option::Option::map_or(
                        s,
                        ::core::ptr::null_mut(),
                        |r| ::core::ptr::from_mut(::core::pin::Pin::into_inner_unchecked(r))
                    ))
                }
            }
        }
    );
    assert_rs_matches!(
        rs_api_assumed,
        quote! {
            pub fn UseIncomplete<'s>(
                s: ::core::option::Option<::cref::CRef<'s, ::dependency::Incomplete>>
            ) -> ::ffi_11::c_int {
                unsafe {
                    (::inline_cpp_macro::inline_cpp! {
                        (Incomplete const * __s) -> int {
                            auto s = static_cast<class absl::optional_ref<const struct Incomplete>>(__s);
                            { (void)s; return 0; }
                        }
                    })(::core::option::Option::map_or(
                        s,
                        ::core::ptr::null(),
                        ::cref::CRef::as_ptr
                    ))
                }
            }
        }
    );

    // Without `assume_lifetimes` + with `proto_references`: proto constructors / `operator=` must
    // unelide `MyMessageView<'__unelided>` (never `MyMessageView<>`).
    let proto_legacy = ir_testing::ir_proto_from_cc_dependency(
        test_platform(),
        r#"
        struct LegacyProtoHolder {
          explicit LegacyProtoHolder(absl::optional_ref<const MyMessage> m);
          LegacyProtoHolder& operator=(absl::optional_ref<MyMessage> m);
          int x;
        };
        "#,
        &dep_with_proto,
        Some("proto_references"),
        /* kythe_annotations= */ false,
        /* carcinize= */ false,
    )?;
    let BindingsTokens { rs_api: rs_api_proto_legacy, .. } = generate_bindings_tokens_for_test(
        make_test_ir_dependency(&proto_legacy, Some("proto_references"))?,
    )?;
    assert_rs_matches!(
        rs_api_proto_legacy,
        quote! {
            impl<'__unelided> From<::core::option::Option<::dependency::MyMessageView<'__unelided>>>
                for LegacyProtoHolder
        }
    );
    assert_rs_matches!(
        rs_api_proto_legacy,
        quote! {
            impl<'__unelided> ::ctor::UnpinAssign<::core::option::Option<::dependency::MyMessageMut<'__unelided>>>
                for LegacyProtoHolder
        }
    );

    // Without `proto_references`, proto `optional_ref` falls back to an `unsafe` function taking
    // `Option<&'m Incomplete<...>>` (matching `const MyMessage&` without `proto_references`).
    let proto_no_refs = ir_testing::ir_proto_from_cc_dependency(
        test_platform(),
        "void ReadProtoNoRefs(absl::optional_ref<const MyMessage> m);",
        &dep_with_proto,
        Some("assume_lifetimes"),
        /* kythe_annotations= */ false,
        /* carcinize= */ false,
    )?;
    let BindingsTokens { rs_api: rs_api_no_refs, .. } = generate_bindings_tokens_for_test(
        make_test_ir_dependency(&proto_no_refs, Some("assume_lifetimes"))?,
    )?;
    assert_rs_matches!(
        rs_api_no_refs,
        quote! {
            pub unsafe fn ReadProtoNoRefs<'m>(
                m: ::core::option::Option<
                    &'m ::forward_declare::Incomplete<
                        ::forward_declare::symbol!("MyMessage"),
                        ()
                    >
                >
            )
        }
    );
    Ok(())
}

#[gtest]
fn test_absl_optional_ref_alias_unknown_and_reserved_lifetimes() -> Result<()> {
    // `$unknown` nested behind a type alias to `absl::optional_ref` must still make the function
    // `unsafe` so safe Rust cannot read back a `'static`-projected view.
    let rs_api = generate_bindings_tokens_from_assumed_lifetimes_cc(&format!(
        r#"
        {ABSL_OPTIONAL_REF_PRELUDE}
        namespace std {{
        template <typename T>
        struct optional {{ T value; }};
        }}  // namespace std

        struct LIFETIME_PARAMS("a") View {{ const int* $a ptr; }};
        using MutOptViewUnknown = absl::optional_ref<std::optional<View $unknown>>;
        void StoreLocalView(MutOptViewUnknown out);

        using OptUnknown = absl::optional_ref<const int> $unknown;
        const int& PickUnknown(OptUnknown x [[clang::lifetimebound]]);

        using OptStatic = absl::optional_ref<const int> $static;
        const int& PickStatic(OptStatic x [[clang::lifetimebound]]);

        using OptSolo = absl::optional_ref<const int> $solo;
        void TakeTwoSolo(OptSolo a, OptSolo b);

        using OptStaticSolo = absl::optional_ref<const int> $static $solo;
        void TakeStaticSolo(OptStaticSolo x);
        "#
    ))?
    .rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            pub unsafe fn StoreLocalView<'out>(
                out: ::core::option::Option<&'out mut ::cc_std::std::trivial_optional::<crate::View<'static>>>
            )
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            pub unsafe fn PickUnknown(x: *const ::ffi_11::c_int) -> *const ::ffi_11::c_int
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn PickStatic(
                x: ::core::option::Option<&'static ::ffi_11::c_int>
            ) -> ::cref::CRef<'static, ::ffi_11::c_int>
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn TakeTwoSolo<'a, 'b>(
                a: ::core::option::Option<&'a ::ffi_11::c_int>,
                b: ::core::option::Option<&'b ::ffi_11::c_int>
            )
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn TakeStaticSolo(x: ::core::option::Option<&'static ::ffi_11::c_int>)
        }
    );

    // Passing a use-site lifetime to a lifetime-annotated `optional_ref` alias must be a fatal
    // arity error (expected 1, found 2).
    for (name, alias_def) in [
        ("OptUnknown", "using OptUnknown = absl::optional_ref<const int> $unknown;"),
        ("OptStatic", "using OptStatic = absl::optional_ref<const int> $static;"),
    ] {
        let err = generate_bindings_tokens_from_assumed_lifetimes_cc(&format!(
            r#"
            {ABSL_OPTIONAL_REF_PRELUDE}
            {alias_def}
            LIFETIME_PARAMS("a") void Bad({name} $a x);
            "#
        ))
        .map(|_| ())
        .expect_err("Expected fatal error for wrong lifetime arity on annotated optional_ref alias")
        .to_string();
        expect_that!(err, contains_substring("Fatal errors:"));
        expect_that!(
            err,
            contains_substring(format!(
                "wrong number of lifetime arguments for `{name}`: expected 1, found 2"
            ))
        );
    }
    Ok(())
}

#[gtest]
fn test_absl_optional_ref_nested_private_field_and_adl_and_traits() -> Result<()> {
    // 1. Private struct/optional fields transitively containing `absl::optional_ref` give the
    //    enclosing class lifetime arity 1 under `assume_lifetimes`.
    let rs_api_assumed = generate_bindings_tokens_from_assumed_lifetimes_cc(&format!(
        r#"
        {ABSL_OPTIONAL_REF_PRELUDE}
        namespace std {{
        template <typename T>
        struct optional {{ T value; }};
        }}  // namespace std

        class NestedPrivateHolder {{
         public:
          explicit NestedPrivateHolder(absl::optional_ref<const int> x [[clang::lifetimebound]]);
         private:
          struct State {{ absl::optional_ref<const int> ref; }};
          State s_;
        }};

        class OptionalPrivateHolder {{
         public:
          explicit OptionalPrivateHolder(absl::optional_ref<const int> x [[clang::lifetimebound]]);
         private:
          std::optional<absl::optional_ref<const int>> opt_;
        }};

        struct AdlAssumed {{
          int value;
          friend int ReadAssumedAdl(absl::optional_ref<const AdlAssumed> x) {{
            (void)x;
            return 0;
          }}
        }};
        "#
    ))?
    .rs_api;
    assert_rs_matches!(
        rs_api_assumed,
        quote! {
            impl<'__implicit> From<::core::option::Option<&'__implicit ::ffi_11::c_int>>
                for NestedPrivateHolder<'__implicit>
        }
    );
    assert_rs_matches!(
        rs_api_assumed,
        quote! {
            impl<'__implicit> From<::core::option::Option<&'__implicit ::ffi_11::c_int>>
                for OptionalPrivateHolder<'__implicit>
        }
    );
    assert_rs_matches!(
        rs_api_assumed,
        quote! {
            pub fn ReadAssumedAdl<'x>(
                x: ::core::option::Option<&'x crate::AdlAssumed>
            ) -> ::ffi_11::c_int
        }
    );

    // 2. Without `assume_lifetimes` (and without `#pragma clang lifetime_elision`):
    //    - Hidden friend ADL with `optional_ref` binds for both raw-pointer and `CRUBIT_THREAD_SAFE`
    //      records.
    //    - `operator[]` (`CcIndex`) drops unused `'key` from `fn cc_index`.
    //    - `!Unpin` constructor mixing an elided `const ThreadSafe&` and
    //      `absl::optional_ref<const ThreadSafe>` avoids `'__unelided` collision.
    //    - `ImplFor::RefT` `operator+` on a `CRUBIT_THREAD_SAFE` `!Unpin` struct avoids
    //      `'__unelided` collision with `self`.
    let rs_api_no_elision = generate_bindings_tokens_from_cc(&format!(
        r#"
        {ABSL_OPTIONAL_REF_PRELUDE}
        struct [[clang::annotate("crubit_thread_safe")]] ThreadSafe {{
          ~ThreadSafe();
          friend int ReadThreadSafeAdl(absl::optional_ref<const ThreadSafe> x) {{
            (void)x;
            return 0;
          }}
        }};

        struct [[clang::annotate("crubit_thread_safe")]] NonUnpinMixed {{
          explicit NonUnpinMixed(const ThreadSafe& a, absl::optional_ref<const ThreadSafe> b);
          NonUnpinMixed operator+(absl::optional_ref<const ThreadSafe> rhs) const;
          ~NonUnpinMixed();
          int x;
        }};

        struct RawAdl {{
          int value;
          friend int ReadRawAdl(absl::optional_ref<const RawAdl> x) {{
            (void)x;
            return 0;
          }}
        }};
        struct RawMap {{
          const int& operator[](absl::optional_ref<const int> key) const;
          int data;
        }};
        "#
    ))?
    .rs_api;
    assert_rs_matches!(
        rs_api_no_elision,
        quote! {
            pub fn ReadThreadSafeAdl(
                x: ::core::option::Option<&crate::ThreadSafe>
            ) -> ::ffi_11::c_int
        }
    );
    assert_rs_matches!(
        rs_api_no_elision,
        quote! {
            impl<'__unelided, '__unelided_0> ::ctor::CtorNew<(
                &'__unelided crate::ThreadSafe,
                ::core::option::Option<&'__unelided_0 crate::ThreadSafe>
            )> for NonUnpinMixed
        }
    );
    assert_rs_matches!(
        rs_api_no_elision,
        quote! {
            impl<'__self_unelided, '__unelided>
                ::core::ops::Add<::core::option::Option<&'__unelided crate::ThreadSafe>>
                for &'__self_unelided crate::NonUnpinMixed
        }
    );
    assert_rs_matches!(
        rs_api_no_elision,
        quote! {
            pub unsafe fn ReadRawAdl(x: *const crate::RawAdl) -> ::ffi_11::c_int
        }
    );
    assert_rs_matches!(
        rs_api_no_elision,
        quote! {
            impl<'__unelided> ::operator::CcIndex<::core::option::Option<&'__unelided ::ffi_11::c_int>>
                for RawMap
            {
                type Output<'ctnr> = &'ctnr ::ffi_11::c_int;
                #[inline(always)]
                fn cc_index<'ctnr>(
                    &'ctnr self,
                    key: ::core::option::Option<&'__unelided ::ffi_11::c_int>
                ) -> Self::Output<'ctnr> { ... }
            }
        }
    );

    Ok(())
}

#[gtest]
fn test_absl_optional_ref_layer3_soundness_and_nested_containers() -> Result<()> {
    // 1. Public `std::optional<absl::optional_ref>` field, private/public base class containing
    //    `absl::optional_ref`, constructor with `$unknown` behind `optional_ref` alias
    //    (`UnsafeFrom`), nested `std::optional<View>` in `From` & `CcIndex`, and `$static`/
    //    `$unknown` behind typedefs in template arguments (`Wrapper<OptStatic>`, `StaticView`).
    let rs_api_assumed = generate_bindings_tokens_from_assumed_lifetimes_cc(&format!(
        r#"
        {ABSL_OPTIONAL_REF_PRELUDE}
        namespace std {{
        template <typename T>
        class optional {{
         private:
          T value_;
        }};
        }}  // namespace std

        struct OptionalPublicHolder {{
          explicit OptionalPublicHolder(absl::optional_ref<const int> x [[clang::lifetimebound]]);
          std::optional<absl::optional_ref<const int>> opt_;
        }};

        struct BaseWithOptRef {{ absl::optional_ref<const int> ref; }};
        class DerivedFromOptRefBase : private BaseWithOptRef {{
         public:
          explicit DerivedFromOptRefBase(absl::optional_ref<const int> x [[clang::lifetimebound]]);
        }};

        class LIFETIME_PARAMS("a") View {{
         private:
          const int* $a ptr_;
        }};
        using MutOptViewUnknown = absl::optional_ref<std::optional<View $unknown>>;
        struct StoreInCtor {{
          explicit StoreInCtor(MutOptViewUnknown out);
          int x;
        }};

        struct ViewOptHolder {{
          LIFETIME_PARAMS("a")
          explicit ViewOptHolder(absl::optional_ref<const std::optional<View $a>> x);
          int val;
        }};

        struct ViewMap {{
          LIFETIME_PARAMS("a")
          const int& operator[](absl::optional_ref<const std::optional<View $a>> key) const;
          int data;
        }};

        template <class T>
        class [[clang::annotate("crubit_always_instantiate")]] Wrapper {{
         private:
          T x_;
        }};
        using OptIntStatic = absl::optional_ref<const int> $static;
        using OptIntUnknown = absl::optional_ref<const int> $unknown;
        void StashWrapper(Wrapper<OptIntStatic> w);
        void MutateWrapper(Wrapper<OptIntUnknown>& out);

        using StaticView = View $static;
        void StashStaticViewOpt(absl::optional_ref<const StaticView> v);
        "#
    ))?
    .rs_api;
    assert_rs_matches!(
        rs_api_assumed,
        quote! {
            impl<'__implicit> From<::core::option::Option<&'__implicit ::ffi_11::c_int>>
                for OptionalPublicHolder<'__implicit>
        }
    );
    assert_rs_matches!(
        rs_api_assumed,
        quote! {
            impl<'__implicit> From<::core::option::Option<&'__implicit ::ffi_11::c_int>>
                for DerivedFromOptRefBase<'__implicit>
        }
    );
    assert_rs_matches!(
        rs_api_assumed,
        quote! {
            impl<'out> ::ctor::UnsafeFrom<
                ::core::option::Option<&'out mut ::cc_std::std::trivial_optional::<crate::View<'static>>>
            > for StoreInCtor
        }
    );
    assert_rs_matches!(
        rs_api_assumed,
        quote! {
            impl<'a, 'x> From<
                ::core::option::Option<&'x ::cc_std::std::trivial_optional::<crate::View<'a>>>
            > for ViewOptHolder {
                #[inline(always)]
                fn from(
                    args: ::core::option::Option<
                        &'x ::cc_std::std::trivial_optional::<crate::View<'a>>
                    >
                ) -> Self { ... }
            }
        }
    );
    assert_rs_matches!(
        rs_api_assumed,
        quote! {
            impl<'a, 'key> ::operator::CcIndex<
                ::core::option::Option<&'key ::cc_std::std::trivial_optional::<crate::View<'a>>>
            > for ViewMap {
                type Output<'ctnr> = &'ctnr ::ffi_11::c_int;
                #[inline(always)]
                fn cc_index<'ctnr>(
                    &'ctnr self,
                    key: ::core::option::Option<
                        &'key ::cc_std::std::trivial_optional::<crate::View<'a>>
                    >
                ) -> Self::Output<'ctnr> { ... }
            }
        }
    );
    assert_rs_matches!(
        rs_api_assumed,
        quote! {
            pub fn StashWrapper(w: crate::zz_template_instantiations::...<'static>)
        }
    );
    assert_rs_matches!(
        rs_api_assumed,
        quote! {
            pub unsafe fn MutateWrapper<'out>(
                out: &'out mut crate::zz_template_instantiations::...<'static>
            )
        }
    );
    assert_rs_matches!(
        rs_api_assumed,
        quote! {
            pub type StaticView = crate::View<'static>;
        }
    );
    assert_rs_matches!(
        rs_api_assumed,
        quote! {
            pub fn StashStaticViewOpt<'v>(v: ::core::option::Option<&'v crate::StaticView>)
        }
    );

    Ok(())
}
