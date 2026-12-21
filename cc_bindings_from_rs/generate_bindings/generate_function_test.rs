// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#![feature(rustc_private)]

use code_gen_utils::format_cc_includes;
use googletest::matchers::{contains_substring, not};
use googletest::{
    gtest, verify_eq, verify_false, verify_that, verify_true, GoogleTestSupport as _,
};
use proc_macro2::TokenStream;
use quote::quote;
use std::str::FromStr;
use test_helpers::{test_format_item, test_format_item_with_features, test_generated_bindings};
use token_stream_matchers::{assert_cc_matches, assert_rs_matches};

#[track_caller]
fn assert_cc_item(src: &str, item_name: &str, expected_cc: TokenStream) {
    let actual_cc_string = test_format_item(src, item_name, |result| {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        // Convert `TokenStream` to a string and back in order to avoid `TokenStream` not being
        // `Send`.
        main_api.tokens.to_string()
    });
    let actual_cc = TokenStream::from_str(&actual_cc_string).unwrap();
    assert_cc_matches!(actual_cc, expected_cc);
}

/// `test_generated_bindings_fn_export_name` covers a scenario where
/// `MixedSnippet::cc` is present but `MixedSnippet::rs` is empty
/// (because no Rust thunks are needed).
#[gtest]
fn test_generated_bindings_fn_export_name() {
    let test_src = r#"
            #[unsafe(export_name = "export_name")]
            pub extern "C" fn public_function(x: f64, y: f64) -> f64 { x + y }
        "#;
    test_generated_bindings(test_src, |bindings| {
        let bindings = bindings.unwrap();
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                namespace rust_out {
                    ...
                    double public_function(double x, double y);
                    namespace __crubit_internal {
                        extern "C" double export_name(double, double);
                    }
                    inline double public_function(double x, double y) {
                        return __crubit_internal::export_name(x, y);
                    }
                }
            }
        );
    });
}

/// The `test_generated_bindings_impl` test covers only a single example of
/// a non-trait `impl`. Additional coverage of how items are formatted
/// should be provided in the future by `test_format_item_...` tests.
///
/// We don't want to duplicate coverage already provided by
/// `test_format_item_static_method`, but we do want to verify that
/// * `generate_crate` won't process the `impl` as a standalone HIR item
/// * The actual shape of the bindings still looks okay at this level.
#[gtest]
fn test_generated_bindings_impl() {
    let test_src = r#"
            #![allow(dead_code)]

            pub struct SomeStruct(i32);

            impl SomeStruct {
                pub fn public_static_method() -> i32 { 123 }

                fn private_static_method() -> i32 { 123 }
            }
        "#;
    test_generated_bindings(test_src, |bindings| {
        let bindings = bindings.unwrap();
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                namespace rust_out {
                    ...
                    struct ... SomeStruct ... {
                        // No point replicating test coverage of
                        // `test_format_item_static_method`.
                        ...
                        ::std::int32_t public_static_method();
                        ...
                    };
                    ...
                    ::std::int32_t (SomeStruct::public_static_method)() {
                        ...
                    }
                    ...
                }  // namespace rust_out
            }
        );
        assert_rs_matches!(
            bindings.cc_api_impl,
            quote! {
                #[allow(unused_imports)]
                use ::crubit_support::internal as __crubit;
                ...
                unsafe extern "C" fn ...() -> i32 {
                    unsafe { ::rust_out::SomeStruct::public_static_method() }
                }
            }
        );
    });
}

#[gtest]
fn test_generated_bindings_includes() {
    let test_src = r#"
            #[unsafe(no_mangle)]
            pub extern "C" fn public_function(i: i32, d: isize, u: u64) {
                dbg!(i);
                dbg!(d);
                dbg!(u);
            }
        "#;
    test_generated_bindings(test_src, |bindings| {
        let bindings = bindings.unwrap();
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                __HASH_TOKEN__ include <cstdint> ...
                namespace ... {
                    ...
                    extern "C" void public_function(
                        ::std::int32_t i,
                        ::std::intptr_t d,
                        ::std::uint64_t u);
                }
            }
        );
    });
}

#[gtest]
fn test_format_item_fn_extern_c_no_mangle_no_params_no_return_type() -> googletest::Result<()> {
    let test_src = r#"
            #[unsafe(no_mangle)]
            pub extern "C" fn public_function() {}
        "#;
    test_format_item(test_src, "public_function", |result| -> googletest::Result<()> {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        verify_true!(main_api.prereqs.is_empty())?;
        assert_cc_matches!(
            main_api.tokens,
            quote! {
                extern "C" void public_function();
            }
        );

        // Sufficient to just re-declare the Rust API in C++.
        // (i.e. there is no need to have a C++-side definition of `public_function`).
        verify_true!(result.cc_details.tokens.is_empty())?;

        // There is no need to have a separate thunk for an `extern "C"` function.
        verify_true!(result.rs_details.tokens.is_empty())?;

        Ok(())
    })?;

    Ok(())
}

/// The `test_format_item_fn_explicit_unit_return_type` test below is very
/// similar to the
/// `test_format_item_fn_extern_c_no_mangle_no_params_no_return_type` above,
/// except that the return type is explicitly spelled out.  There is no
/// difference in `ty::FnSig` so our code behaves exactly the same, but the
/// test has been planned based on earlier, hir-focused approach and having
/// this extra test coverage shouldn't hurt. (`hir::FnSig`
/// and `hir::FnRetTy` _would_ see a difference between the two tests, even
/// though there is no different in the current `bindings.rs` code).
#[gtest]
fn test_format_item_fn_explicit_unit_return_type() {
    let test_src = r#"
            #[unsafe(no_mangle)]
            pub extern "C" fn explicit_unit_return_type() -> () {}
        "#;
    assert_cc_item(
        test_src,
        "explicit_unit_return_type",
        quote! {
            extern "C" void explicit_unit_return_type();
        },
    );
}

#[gtest]
fn test_format_item_fn_never_return_type() {
    let test_src = r#"
            #[unsafe(no_mangle)]
            pub extern "C" fn never_returning_function() -> ! {
                panic!("This function panics and therefore never returns");
            }
        "#;
    // TODO(b/254507801): Expect `crubit::Never` instead (see the bug for more
    // details).
    assert_cc_item(
        test_src,
        "never_returning_function",
        quote! {
            extern "C" [[noreturn]] void never_returning_function();
        },
    )
}

/// `test_format_item_fn_mangling` checks that bindings can be generated for
/// `extern "C"` functions that do *not* have `#[unsafe(no_mangle)]`
/// attribute.  The test elides away the mangled name in the
/// `assert_cc_matches` checks below, but end-to-end test coverage
/// should eventually be provided by `test/functions` (see b/262904507).
#[gtest]
fn test_format_item_fn_mangling() -> googletest::Result<()> {
    let test_src = r#"
            pub extern "C" fn public_function(x: f64, y: f64) -> f64 { x + y }
        "#;
    test_format_item(test_src, "public_function", |result| -> googletest::Result<()> {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        verify_true!(main_api.prereqs.is_empty())?;
        assert_cc_matches!(
            main_api.tokens,
            quote! {
                double public_function(double x, double y);
            }
        );
        // TODO(b/262904507): omit the thunk and uncomment the next line.
        // assert!(result.rs_details.tokens.is_empty());
        assert!(result.cc_details.prereqs.is_empty());
        assert_cc_matches!(
            result.cc_details.tokens,
            quote! {
                namespace __crubit_internal {
                    extern "C" double ...(double, double);
                }
                ...
                inline double public_function(double x, double y) {
                    return __crubit_internal::...(x, y);
                }
            }
        );

        Ok(())
    })?;

    Ok(())
}

#[gtest]
fn test_format_item_fn_export_name() -> googletest::Result<()> {
    let test_src = r#"
            #[unsafe(export_name = "export_name")]
            pub extern "C" fn public_function(x: f64, y: f64) -> f64 { x + y }
        "#;
    test_format_item(test_src, "public_function", |result| -> googletest::Result<()> {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        verify_true!(main_api.prereqs.is_empty())?;
        assert_cc_matches!(
            main_api.tokens,
            quote! {
                double public_function(double x, double y);
            }
        );

        // There is no need to have a separate thunk for an `extern "C"` function.
        verify_true!(result.rs_details.tokens.is_empty())?;

        // We generate a C++-side definition of `public_function` so that we
        // can call a differently-named (but same-signature) `export_name` function.
        verify_true!(result.cc_details.prereqs.is_empty())?;
        assert_cc_matches!(
            result.cc_details.tokens,
            quote! {
                namespace __crubit_internal {
                    extern "C" double export_name(double, double);
                }
                ...
                inline double public_function(double x, double y) {
                    return __crubit_internal::export_name(x, y);
                }
            }
        );

        Ok(())
    })?;

    Ok(())
}

#[gtest]
fn test_format_item_fn_extern_c_unsafe() -> googletest::Result<()> {
    let test_src = r#"
            #[unsafe(no_mangle)]
            pub unsafe extern "C" fn foo() {}
        "#;
    test_format_item(test_src, "foo", |result| -> googletest::Result<()> {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        verify_true!(main_api.prereqs.is_empty())?;
        assert_cc_matches!(
            main_api.tokens,
            quote! {
                void foo();
            }
        );
        verify_true!(result.rs_details.tokens.is_empty())?;

        Ok(())
    })?;

    Ok(())
}

/// For non-extern "C" unsafe functions, we need a thunk, and it needs some
/// `unsafe`.
///
/// The thunk itself needs to be unsafe, because it wraps an unsafe function
/// and is still in-principle itself directly callable. It also needs to
/// have an unsafe block inside of it due to RFC #2585
/// `unsafe_block_in_unsafe_fn`.
#[gtest]
fn test_format_item_fn_unsafe() -> googletest::Result<()> {
    let test_src = r#"
            #[unsafe(no_mangle)]
            pub unsafe fn foo() {}
        "#;
    test_format_item(test_src, "foo", |result| -> googletest::Result<()> {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        verify_true!(main_api.prereqs.is_empty())?;
        assert_cc_matches!(
            main_api.tokens,
            quote! {
                void foo();
            }
        );
        assert_cc_matches!(
            result.rs_details.tokens,
            quote! {
                #[unsafe(no_mangle)]
                unsafe extern "C" fn __crubit_thunk_foo() -> () {
                    unsafe { ::rust_out::foo() }
                }
            }
        );

        Ok(())
    })?;

    Ok(())
}

#[gtest]
fn test_format_item_fn_references() {
    let test_src = r#"
            #[unsafe(no_mangle)]
            pub fn foo(_x: &i32, _y: &i32) {}
        "#;
    test_format_item_with_features(
        test_src,
        "foo",
        <flagset::FlagSet<crubit_feature::CrubitFeature>>::default(),
        /* with_kythe_annotations= */ false,
        |result| {
            let main_api = result.unwrap().unwrap().main_api;
            assert_cc_matches!(
                main_api.tokens,
                quote! {
                    void foo(::std::int32_t const& _x, ::std::int32_t const& _y);
                }
            );
        },
    );
}

#[gtest]
fn test_format_item_fn_mut_reference_ensures_no_alias() {
    let test_src = r#"
            #[unsafe(no_mangle)]
            pub fn foo(_x: &mut i32, _y: &i32) {}
        "#;
    test_format_item(test_src, "foo", |result| {
        let result = result.unwrap().unwrap();
        let cc_details = &result.cc_details.tokens;
        assert_cc_matches!(cc_details, quote! { CheckNoMutableAliasing });
    });
}

#[gtest]
fn test_format_item_fn_pinned_mut_reference() {
    let test_src = r#"
            use core::pin::Pin;
            #[unsafe(no_mangle)]
            pub fn foo(_x: Pin<&mut i32>) {}
        "#;
    test_format_item(test_src, "foo", |result| {
        let result = result.unwrap().unwrap();
        assert_cc_matches!(
            result.main_api.tokens,
            quote! {
                void foo(::std::int32_t& _x);
            }
        );
        assert_rs_matches!(
            result.rs_details.tokens,
            quote! {
                #[unsafe(no_mangle)]
                unsafe extern "C" fn ...(
                    _x: ::core::pin::Pin<&'static mut i32>
                ) -> () {
                    unsafe { ::rust_out::foo(_x) }
                }
            }
        );
    });
}

#[gtest]
fn test_format_item_fn_pinned_mut_reference_explicit_lifetime() {
    let test_src = r#"
            use core::pin::Pin;
            #[unsafe(no_mangle)]
            pub fn foo<'a>(_x: Pin<&'a mut i32>) {}
        "#;
    test_format_item(test_src, "foo", |result| {
        let result = result.unwrap().unwrap();
        assert_cc_matches!(
            result.main_api.tokens,
            quote! {
                void foo(::std::int32_t* $a crubit_nonnull _x);
            }
        );
    });
}

#[gtest]
fn test_format_item_fn_pinned_mut_reference_static_lifetime() {
    let test_src = r#"
            use core::pin::Pin;
            #[unsafe(no_mangle)]
            pub fn foo(_x: Pin<&'static mut i32>) {}
        "#;
    test_format_item(test_src, "foo", |result| {
        let result = result.unwrap().unwrap();
        assert_cc_matches!(
            result.main_api.tokens,
            quote! {
                void foo(::std::int32_t* $static crubit_nonnull _x);
            }
        );
    });
}

#[gtest]
fn test_format_item_fn_pinned_mut_reference_lifetime_bound() {
    let test_src = r#"
            use core::pin::Pin;
            #[unsafe(no_mangle)]
            pub fn foo(_x: Pin<&mut i32>) -> &mut i32 {
                _x.get_mut()
            }
        "#;
    test_format_item(test_src, "foo", |result| {
        let result = result.unwrap().unwrap();
        assert_cc_matches!(
            result.main_api.tokens,
            quote! {
                ::std::int32_t& $(__anon1)
                foo(::std::int32_t* $(__anon1) crubit_nonnull _x CRUBIT_LIFETIME_BOUND);
            }
        );
    });
}

#[gtest]
fn test_format_item_fn_pinned_reference() {
    let test_src = r#"
            use core::pin::Pin;
            #[unsafe(no_mangle)]
            pub fn foo(_x: Pin<&i32>) {}
        "#;
    test_format_item(test_src, "foo", |result| {
        let result = result.unwrap().unwrap();
        assert_cc_matches!(
            result.main_api.tokens,
            quote! {
                void foo(::std::int32_t const& _x);
            }
        );
        assert_rs_matches!(
            result.rs_details.tokens,
            quote! {
                #[unsafe(no_mangle)]
                unsafe extern "C" fn ...(
                    _x: ::core::pin::Pin<&'static i32>
                ) -> () {
                    unsafe { ::rust_out::foo(_x) }
                }
            }
        );
    });
}

#[gtest]
fn test_format_item_fn_returning_pinned_reference() {
    let test_src = r#"
            use core::pin::Pin;
            #[unsafe(no_mangle)]
            pub fn foo<'a>(x: Pin<&'a i32>) -> Pin<&'a i32> {
                x
            }
        "#;
    test_format_item(test_src, "foo", |result| {
        let result = result.unwrap().unwrap();
        assert_cc_matches!(
            result.main_api.tokens,
            quote! {
                ::std::int32_t const& $a foo(::std::int32_t const* $a crubit_nonnull x);
            }
        );
        assert_rs_matches!(
            result.rs_details.tokens,
            quote! {
                #[unsafe(no_mangle)]
                unsafe extern "C" fn ...(
                    x: ::core::pin::Pin<&'static i32>
                ) -> ::core::pin::Pin<&'static i32> {
                    unsafe { ::rust_out::foo(x) }
                }
            }
        );
    });
}

#[gtest]
fn test_format_item_fn_returning_pinned_mut_reference() {
    let test_src = r#"
            use core::pin::Pin;
            #[unsafe(no_mangle)]
            pub fn foo<'a>(x: Pin<&'a mut i32>) -> Pin<&'a mut i32> {
                x
            }
        "#;
    test_format_item(test_src, "foo", |result| {
        let result = result.unwrap().unwrap();
        assert_cc_matches!(
            result.main_api.tokens,
            quote! {
                ::std::int32_t& $a foo(::std::int32_t* $a crubit_nonnull x);
            }
        );
        assert_rs_matches!(
            result.rs_details.tokens,
            quote! {
                #[unsafe(no_mangle)]
                unsafe extern "C" fn ...(
                    x: ::core::pin::Pin<&'static mut i32>
                ) -> ::core::pin::Pin<&'static mut i32> {
                    unsafe { ::rust_out::foo(x) }
                }
            }
        );
    });
}

#[gtest]
fn test_format_item_fn_pinned_mut_reference_ensures_no_alias() {
    let test_src = r#"
            use core::pin::Pin;
            #[unsafe(no_mangle)]
            pub fn foo(_x: Pin<&mut i32>, _y: Pin<&i32>) {}
        "#;
    test_format_item(test_src, "foo", |result| {
        let result = result.unwrap().unwrap();
        let cc_details = &result.cc_details.tokens;
        assert_cc_matches!(cc_details, quote! { CheckNoMutableAliasing });
    });
}

#[gtest]
fn test_format_item_fn_static_reference() {
    let test_src = r#"
            #[unsafe(no_mangle)]
            pub fn foo(_x: &'static i32) {}
        "#;
    assert_cc_item(
        test_src,
        "foo",
        quote! {
            void foo(::std::int32_t const* ... _x);
        },
    )
}

#[gtest]
fn test_format_item_fn_returned_static_reference() {
    let test_src = r#"
            #[unsafe(no_mangle)]
            pub fn foo() -> &'static i32 {todo!()}
        "#;
    assert_cc_item(
        test_src,
        "foo",
        quote! {
            ::std::int32_t const& ... foo();
        },
    );
}

#[gtest]
fn test_format_item_fn_reused_reference_lifetime() {
    let test_src = r#"
            #[unsafe(no_mangle)]
            pub fn foo<'a>(_x: &'a i32, _y: &'a i32) {}
        "#;
    assert_cc_item(
        test_src,
        "foo",
        quote! {
            void foo(::std::int32_t const* ... _x, ::std::int32_t const* ... _y);
        },
    );
}

// NOTE: If we gain support for lifetime generic parameters, we must _still_
// require :experimental.
#[gtest]
fn test_format_item_fn_reused_reference_lifetime_struct() {
    let test_src = r#"
            pub struct Foo<'a>(pub i32, core::marker::PhantomData<&'a i32>);
            #[unsafe(no_mangle)]
            pub fn foo<'a>(_x: &'a Foo<'a>) {}
        "#;
    assert_cc_item(
        test_src,
        "foo",
        quote! {
            void foo(::rust_out::Foo const* ... _x);
        },
    );
}

#[gtest]
fn test_format_fn_cpp_name() -> googletest::Result<()> {
    let test_src = r#"
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_name=Create")]
            pub fn foo() {}
        "#;
    test_format_item(test_src, "foo", |result| -> googletest::Result<()> {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        verify_true!(main_api.prereqs.is_empty())?;

        assert_rs_matches!(
            result.rs_details.tokens,
            quote! {
                #[unsafe(no_mangle)]
                unsafe extern "C" fn __crubit_thunk_foo() -> () {
                     unsafe { ::rust_out::foo() }
                }
            }
        );

        assert_cc_matches!(
            main_api.tokens,
            quote! {
                void Create();
            }
        );
        assert_cc_matches!(
            result.cc_details.tokens,
            quote! {
                namespace __crubit_internal {
                    extern "C" void __crubit_thunk_foo();
                }
                ...
                inline void Create() {
                    return __crubit_internal::__crubit_thunk_foo();
                }
            }
        );

        Ok(())
    })?;

    Ok(())
}

/// `test_format_item_fn_const` tests how bindings for an `const fn` are
/// generated.
///
/// Right now the `const` qualifier is ignored, but one can imagine that in
/// the (very) long-term future such functions (including their bodies)
/// could be translated into C++ `consteval` functions.
#[gtest]
fn test_format_item_fn_const() -> googletest::Result<()> {
    let test_src = r#"
            pub const fn foo(i: i32) -> i32 { i * 42 }
        "#;
    test_format_item(test_src, "foo", |result| -> googletest::Result<()> {
        // TODO(b/254095787): Update test expectations below once `const fn` from Rust
        // is translated into a `consteval` C++ function.
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        verify_false!(main_api.prereqs.is_empty())?;
        assert_cc_matches!(
            main_api.tokens,
            quote! {
                ::std::int32_t foo(::std::int32_t i);
            }
        );
        verify_false!(result.cc_details.prereqs.is_empty())?;
        assert_cc_matches!(
            result.cc_details.tokens,
            quote! {
                namespace __crubit_internal {
                    extern "C" ::std::int32_t ...( ::std::int32_t);
                }
                ...
                inline ::std::int32_t foo(::std::int32_t i) {
                    return __crubit_internal::...(i);
                }
            }
        );
        assert_rs_matches!(
            result.rs_details.tokens,
            quote! {
                #[unsafe(no_mangle)]
                unsafe extern "C"
                fn ...(i: i32) -> i32 {
                    unsafe { ::rust_out::foo(i) }
                }
            }
        );

        Ok(())
    })?;

    Ok(())
}

#[gtest]
fn test_format_item_fn_with_c_unwind_abi() -> googletest::Result<()> {
    // See also https://rust-lang.github.io/rfcs/2945-c-unwind-abi.html
    let test_src = r#"
            #![feature(c_unwind)]

            #[unsafe(no_mangle)]
            pub extern "C-unwind" fn may_throw() {}
        "#;
    test_format_item(test_src, "may_throw", |result| -> googletest::Result<()> {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        verify_true!(main_api.prereqs.is_empty())?;
        assert_cc_matches!(
            main_api.tokens,
            quote! {
                extern "C" void may_throw();
            }
        );

        Ok(())
    })?;

    Ok(())
}

/// This test mainly verifies that `generate_item` correctly propagates
/// `CcPrerequisites` of parameter types and return type.
#[gtest]
fn test_format_item_fn_cc_prerequisites_if_cpp_definition_needed() -> googletest::Result<()> {
    let test_src = r#"
            #![allow(dead_code)]

            pub fn foo(_i: i32) -> S { panic!("foo") }
            pub struct S(i32);
        "#;
    test_format_item(test_src, "foo", |result| -> googletest::Result<()> {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;

        // Minimal coverage, just to double-check that the test setup works.
        //
        // Note that this is a definition, and therefore `S` should be defined
        // earlier (not just forward declared).
        assert_cc_matches!(main_api.tokens, quote! { S foo(::std::int32_t _i);});
        assert_cc_matches!(result.cc_details.tokens, quote! { S foo(::std::int32_t _i) { ... }});

        // Main checks: `CcPrerequisites::includes`.
        assert_cc_matches!(
            format_cc_includes(&main_api.prereqs.includes),
            quote! { include <cstdint> }
        );
        assert_cc_matches!(
            format_cc_includes(&result.cc_details.prereqs.includes),
            quote! { include <cstdint> }
        );

        // Main checks: `CcPrerequisites::defs` and `CcPrerequisites::fwd_decls`.
        //
        // Verifying the actual def_id is tricky, because `test_format_item` doesn't
        // expose `tcx` to the verification function (and therefore calling
        // `find_def_id_by_name` is not easily possible).
        //
        // Note that `main_api` and `impl_details` have different expectations.
        verify_eq!(0, main_api.prereqs.defs.len())?;
        verify_eq!(1, main_api.prereqs.fwd_decls.len())?;
        verify_eq!(1, result.cc_details.prereqs.defs.len())?;
        verify_eq!(0, result.cc_details.prereqs.fwd_decls.len())?;

        Ok(())
    })?;

    Ok(())
}

/// This test verifies that `generate_item` uses
/// `CcPrerequisites::fwd_decls` rather than `CcPrerequisites::defs` for
/// function declarations in the `main_api`.
#[gtest]
fn test_format_item_fn_cc_prerequisites_if_only_cpp_declaration_needed() -> googletest::Result<()> {
    let test_src = r#"
            #[unsafe(no_mangle)]
            pub extern "C" fn foo(s: S) -> bool { s.0 }

            #[repr(C)]
            pub struct S(bool);
        "#;
    test_format_item(test_src, "foo", |result| -> googletest::Result<()> {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;

        // Minimal coverage, just to double-check that the test setup works.
        //
        // Note that this is only a function *declaration* (not a function definition -
        // there is no function body), and therefore `S` just needs to be
        // forward-declared earlier.
        assert_cc_matches!(main_api.tokens, quote! { bool foo(::rust_out::S s); });

        // Main checks: `CcPrerequisites::defs` and `CcPrerequisites::fwd_decls`.
        //
        // Verifying the actual def_id is tricky, because `test_format_item` doesn't
        // expose `tcx` to the verification function (and therefore calling
        // `find_def_id_by_name` is not easily possible).
        verify_eq!(0, main_api.prereqs.defs.len())?;
        verify_eq!(1, main_api.prereqs.fwd_decls.len())?;

        Ok(())
    })?;

    Ok(())
}

#[gtest]
fn test_format_item_fn_with_type_aliased_return_type() -> googletest::Result<()> {
    // Type aliases disappear at the `rustc_middle::ty::Ty` level and therefore in
    // the short-term the generated bindings also ignore type aliases.
    //
    // TODO(b/254096006): Consider preserving `type` aliases when generating
    // bindings.
    let test_src = r#"
            type MyTypeAlias = f64;

            #[unsafe(no_mangle)]
            pub extern "C" fn type_aliased_return() -> MyTypeAlias { 42.0 }
        "#;
    test_format_item(test_src, "type_aliased_return", |result| -> googletest::Result<()> {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        verify_true!(main_api.prereqs.is_empty())?;
        assert_cc_matches!(
            main_api.tokens,
            quote! {
                extern "C" double type_aliased_return();
            }
        );

        Ok(())
    })?;

    Ok(())
}

#[gtest]
fn test_format_item_fn_with_doc_comment_with_unmangled_name() -> googletest::Result<()> {
    let test_src = r#"
        /// Outer line doc.
        /** Outer block doc that spans lines.
         */
        #[doc = "Doc comment via doc attribute."]
        #[unsafe(no_mangle)]
        pub extern "C" fn fn_with_doc_comment_with_unmangled_name() {}
      "#;
    test_format_item(
        test_src,
        "fn_with_doc_comment_with_unmangled_name",
        |result| -> googletest::Result<()> {
            let result = result.unwrap().unwrap();
            let main_api = &result.main_api;
            verify_true!(main_api.prereqs.is_empty())?;
            let doc_comments = [
                " Outer line doc.",
                " Outer block doc that spans lines.",
                "         ",
                "Doc comment via doc attribute.",
            ]
            .join("\n");
            assert_cc_matches!(
                main_api.tokens,
                quote! {
                    __COMMENT__ #doc_comments
                    extern "C" void fn_with_doc_comment_with_unmangled_name();
                }
            );

            Ok(())
        },
    )?;

    Ok(())
}

#[gtest]
fn test_format_item_fn_with_inner_doc_comment_with_unmangled_name() -> googletest::Result<()> {
    let test_src = r#"
        /// Outer doc comment.
        #[unsafe(no_mangle)]
        pub extern "C" fn fn_with_inner_doc_comment_with_unmangled_name() {
            //! Inner doc comment.
        }
      "#;
    test_format_item(
        test_src,
        "fn_with_inner_doc_comment_with_unmangled_name",
        |result| -> googletest::Result<()> {
            let result = result.unwrap().unwrap();
            let main_api = &result.main_api;
            verify_true!(main_api.prereqs.is_empty())?;
            let doc_comments = [" Outer doc comment.", " Inner doc comment."].join("\n");
            assert_cc_matches!(
                main_api.tokens,
                quote! {
                    __COMMENT__ #doc_comments
                    extern "C" void fn_with_inner_doc_comment_with_unmangled_name();
                }
            );

            Ok(())
        },
    )?;

    Ok(())
}

#[gtest]
fn test_format_item_with_kythe_annotations() -> googletest::Result<()> {
    let test_src = r#"
            /// Doc comment of a function with provenance.
            pub fn fn_with_provenance() {}
        "#;
    test_format_item_with_features(
        test_src,
        "fn_with_provenance",
        crubit_feature::CrubitFeature::Supported,
        /* with_kythe_annotations= */ true,
        |result| -> googletest::Result<()> {
            let result = result.unwrap().unwrap();
            let main_api = &result.main_api;
            verify_true!(main_api.prereqs.is_empty())?;
            let comment = " Doc comment of a function with provenance.\n\n\
                       Generated from: <crubit_unittests.rs>;l=3";
            assert_cc_matches!(
                main_api.tokens,
                quote! {
                    __CAPTURE_TAG__ "<crubit_unittests.rs>" "79" "97" __COMMENT__ #comment
                    void __CAPTURE_BEGIN__ fn_with_provenance __CAPTURE_END__ ();
                }
            );

            Ok(())
        },
    )?;

    Ok(())
}

#[gtest]
fn test_format_item_fn_with_doc_comment_with_mangled_name() -> googletest::Result<()> {
    let test_src = r#"
            /// Doc comment of a function with mangled name.
            pub extern "C" fn fn_with_doc_comment_with_mangled_name() {}
        "#;
    test_format_item(
        test_src,
        "fn_with_doc_comment_with_mangled_name",
        |result| -> googletest::Result<()> {
            let result = result.unwrap().unwrap();
            let main_api = &result.main_api;
            verify_true!(main_api.prereqs.is_empty())?;
            let comment = " Doc comment of a function with mangled name.";
            assert_cc_matches!(
                main_api.tokens,
                quote! {
                    __COMMENT__ #comment
                    void fn_with_doc_comment_with_mangled_name();
                }
            );

            Ok(())
        },
    )?;

    Ok(())
}

#[gtest]
fn test_format_item_unsupported_fn_name_is_reserved_cpp_keyword() -> googletest::Result<()> {
    let test_src = r#"
            #[unsafe(no_mangle)]
            pub extern "C" fn reinterpret_cast() -> () {}
        "#;
    test_format_item(test_src, "reinterpret_cast", |result| -> googletest::Result<()> {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        verify_true!(main_api.prereqs.is_empty())?;
        assert_cc_matches!(
            main_api.tokens,
            quote! {
                extern "C" void reinterpret_cast_();
            }
        );

        Ok(())
    })?;

    Ok(())
}

/// This test verifies handling of inferred, anonymous lifetimes.
///
/// Note that `Region::get_name_or_anon()` may return the same name (e.g.
/// `"anon"` for both lifetimes, but bindings should use 2 distinct
/// lifetime names in the generated bindings and in the thunk impl.
#[gtest]
fn test_format_item_lifetime_generic_fn_with_inferred_lifetimes() {
    let test_src = r#"
            pub fn foo(arg: &i32) -> &i32 {
                unimplemented!("arg = {arg}")
            }
        "#;
    test_format_item(test_src, "foo", |result| {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        assert_cc_matches!(
            main_api.tokens,
            quote! {
                ::std::int32_t const& $(__anon1)
                foo(::std::int32_t const* $(__anon1) crubit_nonnull arg CRUBIT_LIFETIME_BOUND);
            }
        );
        assert_cc_matches!(
            result.cc_details.tokens,
            quote! {
                namespace __crubit_internal {
                extern "C"
                ::std::int32_t const& $(__anon1) ...(
                    ::std::int32_t const* $(__anon1) crubit_nonnull);
                }
                inline
                ::std::int32_t const& $(__anon1)
                foo(::std::int32_t const* $(__anon1) crubit_nonnull arg CRUBIT_LIFETIME_BOUND) {
                  return __crubit_internal::...(arg);
                }
            }
        );
        assert_rs_matches!(
            result.rs_details.tokens,
            quote! {
                #[unsafe(no_mangle)]
                unsafe extern "C" fn ...(arg: &'static i32) -> &'static i32 {
                    unsafe { ::rust_out::foo(arg) }
                }
            }
        );
    });
}

/// This test verifies handling of various explicit (i.e. non-inferred)
/// lifetimes.
///
/// * Note that the two `'_` specify two distinct lifetimes (i.e. two distinct names need to be used
///   in the generated bindings and thunk impl).
/// * Note that `'static` doesn't need to be listed in the generic parameters of the thunk impl
/// * Note that even though `'foo` is used in 2 parameter types, it should only appear once in the
///   list of generic parameters of the thunk impl
/// * Note that in the future the following translation may be preferable:
///     * `'a` => `$a` (no parens)
///     * `'foo` => `$(foo)` (note the extra parens)
#[gtest]
fn test_format_item_lifetime_generic_fn_with_various_lifetimes() {
    let test_src = r#"
            pub fn foo<'a, 'foo>(
                arg1: &'a i32,  // Single letter lifetime = `$a` is possible
                arg2: &'foo i32,  // Multi-character lifetime
                arg3: &'foo i32,  // Same lifetime used for 2 places
                arg4: &'static i32,
                arg5: &'_ i32,
                arg6: &'_ i32,
            ) -> &'foo i32 {
                unimplemented!("args: {arg1}, {arg2}, {arg3}, {arg4}, {arg5}, {arg6}")
            }
        "#;
    test_format_item(test_src, "foo", |result| {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        assert_cc_matches!(
            main_api.tokens,
            quote! {
              ::std::int32_t const& $(foo)
              foo(
                ::std::int32_t const* $a crubit_nonnull arg1,
                ::std::int32_t const* $(foo) crubit_nonnull arg2,
                ::std::int32_t const* $(foo) crubit_nonnull arg3,
                ::std::int32_t const* $static crubit_nonnull arg4,
                ::std::int32_t const& arg5,
                ::std::int32_t const& arg6);
            }
        );
        assert_cc_matches!(
            result.cc_details.tokens,
            quote! {
                namespace __crubit_internal {
                extern "C"
                ::std::int32_t const& $(foo)
                ...(
                    ::std::int32_t const* $a crubit_nonnull,
                    ::std::int32_t const* $(foo) crubit_nonnull,
                    ::std::int32_t const* $(foo) crubit_nonnull,
                    ::std::int32_t const* $static crubit_nonnull,
                    ::std::int32_t const&,
                    ::std::int32_t const&);
                }
                inline
                ::std::int32_t const& $(foo)
                foo(
                    ::std::int32_t const* $a crubit_nonnull arg1,
                    ::std::int32_t const* $(foo) crubit_nonnull arg2,
                    ::std::int32_t const* $(foo) crubit_nonnull arg3,
                    ::std::int32_t const* $static crubit_nonnull arg4,
                    ::std::int32_t const& arg5,
                    ::std::int32_t const& arg6) {
                  return __crubit_internal::...(arg1, arg2, arg3, arg4, arg5, arg6);
                }
            }
        );
        assert_rs_matches!(
            result.rs_details.tokens,
            quote! {
                #[unsafe(no_mangle)]
                unsafe extern "C" fn ...(
                    arg1: &'static i32,
                    arg2: &'static i32,
                    arg3: &'static i32,
                    arg4: &'static i32,
                    arg5: &'static i32,
                    arg6: &'static i32
                ) -> &'static i32 {
                    unsafe { ::rust_out::foo(arg1, arg2, arg3, arg4, arg5, arg6) }
                }
            }
        );
    });
}

#[gtest]
fn test_format_item_generic_fn_into_trait_basic_replacement() {
    let test_src = r#"
            #![allow(unused)]
            pub fn generic_function(arg: impl Into<i32>) { todo!() }
        "#;
    test_format_item(test_src, "generic_function", |result| {
        let result = result.unwrap().unwrap();
        assert_cc_matches!(
            result.main_api.tokens,
            quote! {
              void generic_function(::std::int32_t arg);
            }
        );
        assert_rs_matches!(
            result.rs_details.tokens,
            quote! {
                unsafe extern "C" fn __crubit_thunk_generic_ufunction_ui32(arg: i32) -> () {
                    unsafe { ::rust_out::generic_function(arg) }
                }
            }
        );
    });
}

#[gtest]
fn test_format_item_generic_fn_as_ref_trait_basic_replacement() {
    let test_src = r#"
            #![allow(unused)]
            pub fn generic_function(arg: impl AsRef<[u8]>) { todo!() }
        "#;
    test_format_item(test_src, "generic_function", |result| {
        let result = result.unwrap().unwrap();
        assert_cc_matches!(
            result.main_api.tokens,
            quote! {
              void generic_function(::rs::SliceRef<const ::std::uint8_t> arg);
            }
        );
        assert_rs_matches!(
            result.rs_details.tokens,
            quote! {
                unsafe extern "C" fn __crubit_thunk_generic_ufunction_u_x00000026_x0000005bu8_x0000005d(
                    arg: __crubit::ByPtr<&'static [u8]>
                ) -> () {
                    unsafe {
                        let arg = arg.take();
                        ::rust_out::generic_function(arg)
                    }
                }
            }
        );
    });
}

#[gtest]
fn test_format_item_generic_fn_impl_fn_trait() {
    let test_src = r#"
            #![allow(unused)]
            pub fn call_fn(f: impl Fn(i32) -> i32) -> i32 { f(42) }
        "#;
    test_format_item(test_src, "call_fn", |result| {
        let result = result.unwrap().unwrap();
        assert_cc_matches!(
            result.main_api.tokens,
            quote! {
                ::std::int32_t call_fn(::rs::FnRef<::std::int32_t(::std::int32_t) const> f);
            }
        );
        assert_rs_matches!(
            result.rs_details.tokens,
            quote! {
                unsafe extern "C" fn __crubit_thunk_call_ufn_u_x00000026dyn_x00000020std_x0000003a_x0000003aops_x0000003a_x0000003aFn_x00000028i32_x00000029_x00000020_x0000002d_x0000003e_x00000020i32(
                    f: ::crubit_support::bridge::FnRefPayload
                ) -> i32 {
                    unsafe {
                        ::rust_out::call_fn(move |__arg_0: i32| {
                            let __invoker: unsafe extern "C" fn(*mut core::ffi::c_void, i32) -> i32 =
                                unsafe { ::core::mem::transmute(f.invoker()) };
                            unsafe { __invoker(f.data(), __arg_0) }
                        })
                    }
                }
            }
        );
    });
}

#[gtest]
fn test_format_item_generic_fn_impl_fn_once_static() {
    let test_src = r#"
            #![allow(unused)]
            pub fn call_fn_once_static(f: impl FnOnce(i32) -> i32 + 'static) -> i32 { f(42) }
        "#;
    test_format_item(test_src, "call_fn_once_static", |result| {
        let result = result.unwrap().unwrap();
        assert_cc_matches!(
            result.main_api.tokens,
            quote! {
                ::std::int32_t call_fn_once_static(::rs::Fn<::std::int32_t(::std::int32_t) &&> f);
            }
        );
        assert_rs_matches!(
            result.rs_details.tokens,
            quote! {
                unsafe extern "C" fn __crubit_thunk_call_ufn_uonce_ustatic_ustd_x0000003a_x0000003aboxed_x0000003a_x0000003aBox_x0000003c_x00000028dyn_x00000020std_x0000003a_x0000003aops_x0000003a_x0000003aFnOnce_x00000028i32_x00000029_x00000020_x0000002d_x0000003e_x00000020i32_x00000020_x0000002b_x00000020_x00000027static_x00000029_x0000003e(
                    f: ::crubit_support::bridge::FnPayload
                ) -> i32 {
                    unsafe {
                        ::rust_out::call_fn_once_static(move |__arg_0: i32| {
                            let __invoker: unsafe extern "C" fn(*mut core::ffi::c_void, i32) -> i32 =
                                unsafe { ::core::mem::transmute(f.invoker()) };
                            unsafe { __invoker(f.data(), __arg_0) }
                        })
                    }
                }
            }
        );
    });
}

#[gtest]
fn test_format_item_dyn_fn_ref() {
    let test_src = r#"
            #![allow(unused)]
            pub fn call_dyn_ref(f: &dyn Fn(i32) -> i32) -> i32 { f(42) }
        "#;
    test_format_item(test_src, "call_dyn_ref", |result| {
        let result = result.unwrap().unwrap();
        assert_cc_matches!(
            result.main_api.tokens,
            quote! {
                ::std::int32_t call_dyn_ref(::rs::FnRef<::std::int32_t(::std::int32_t) const> f);
            }
        );
    });
}

#[gtest]
fn test_format_item_box_dyn_fn_once() {
    let test_src = r#"
            #![allow(unused)]
            pub fn call_boxed(f: Box<dyn FnOnce(i32) -> i32>) -> i32 { f(42) }
        "#;
    test_format_item(test_src, "call_boxed", |result| {
        let result = result.unwrap().unwrap();
        assert_cc_matches!(
            result.main_api.tokens,
            quote! {
                ::std::int32_t call_boxed(::rs::Fn<::std::int32_t(::std::int32_t) &&> f);
            }
        );
    });
}

#[gtest]
fn test_format_item_fn_abi_compatible_types() {
    let test_src = r#"
            #![allow(unused)]
            pub fn call_abi_compat(f: impl Fn(i32, bool, *const i32) -> f64) -> f64 {
                f(42, true, core::ptr::null())
            }
        "#;
    test_format_item(test_src, "call_abi_compat", |result| {
        let result = result.unwrap().unwrap();
        assert_cc_matches!(
            result.main_api.tokens,
            quote! {
                double call_abi_compat(
                    ::rs::FnRef<double(::std::int32_t, bool, ::std::int32_t const* crubit_nullable) const> f);
            }
        );
        assert_rs_matches!(
            result.rs_details.tokens,
            quote! {
                unsafe extern "C" fn __crubit_thunk_call_uabi_ucompat_u_x00000026dyn_x00000020std_x0000003a_x0000003aops_x0000003a_x0000003aFn_x00000028i32_x0000002c_x00000020bool_x0000002c_x00000020_x0000002aconst_x00000020i32_x00000029_x00000020_x0000002d_x0000003e_x00000020f64(
                    f: ::crubit_support::bridge::FnRefPayload
                ) -> f64 {
                    unsafe {
                        ::rust_out::call_abi_compat(move |__arg_0: i32, __arg_1: bool, __arg_2: *const i32| {
                            let __invoker: unsafe extern "C" fn(
                                *mut core::ffi::c_void,
                                i32,
                                bool,
                                *const i32
                            ) -> f64 = unsafe { ::core::mem::transmute(f.invoker()) };
                            unsafe { __invoker(f.data(), __arg_0, __arg_1, __arg_2) }
                        })
                    }
                }
            }
        );
    });
}

#[gtest]
fn test_format_item_fn_layout_compatible_not_abi_compatible_type() {
    let test_src = r#"
            #![allow(unused)]
            pub struct Point {
                pub x: i32,
                pub y: i32,
            }
            pub fn call_point(f: impl Fn(Point) -> Point) -> Point {
                f(Point { x: 1, y: 2 })
            }
        "#;
    test_format_item(test_src, "call_point", |result| {
        let result = result.unwrap().unwrap();
        assert_cc_matches!(
            result.main_api.tokens,
            quote! {
                ::rust_out::Point call_point(
                    ::rs::FnRef<::rust_out::Point(::rust_out::Point) const> f);
            }
        );
        assert_rs_matches!(
            result.rs_details.tokens,
            quote! {
                unsafe extern "C" fn __crubit_thunk_call_upoint_u_x00000026dyn_x00000020std_x0000003a_x0000003aops_x0000003a_x0000003aFn_x00000028Point_x00000029_x00000020_x0000002d_x0000003e_x00000020Point(
                    f: ::crubit_support::bridge::FnRefPayload,
                    __ret_ptr: __crubit::Return<::rust_out::Point>
                ) -> () {
                    unsafe {
                        __ret_ptr.write(::rust_out::call_point(move |__arg_0: ::rust_out::Point| {
                                let mut __arg_0 = ::core::mem::ManuallyDrop::new(__arg_0);
                                let __invoker: unsafe extern "C" fn(
                                    *mut core::ffi::c_void,
                                    *mut ::rust_out::Point,
                                    *mut core::ffi::c_void
                                ) -> () = unsafe { ::core::mem::transmute(f.invoker()) };
                                let mut __ret_storage = ::core::mem::MaybeUninit::<::rust_out::Point>::uninit();
                                unsafe {
                                    __invoker(
                                        f.data(),
                                        &mut *__arg_0 as *mut _,
                                        __ret_storage.as_mut_ptr() as *mut _
                                    );
                                    __ret_storage.assume_init()
                                }
                            }));
                    }
                }
            }
        );
    });
}

#[gtest]
fn test_format_item_fn_bridged_type() {
    let test_src = r#"
            #![allow(unused)]
            pub fn call_str(f: impl Fn(&str)) {
                f("hello")
            }
        "#;
    test_format_item(test_src, "call_str", |result| {
        let result = result.unwrap().unwrap();
        assert_cc_matches!(
            result.main_api.tokens,
            quote! {
                void call_str(::rs::FnRef<void(::rs::StrRef) const> f);
            }
        );
        assert_rs_matches!(
            result.rs_details.tokens,
            quote! {
                unsafe extern "C" fn __crubit_thunk_call_ustr_u_x00000026dyn_x00000020for_x0000003c_x00000027a_x0000003e_x00000020std_x0000003a_x0000003aops_x0000003a_x0000003aFn_x00000028_x00000026_x00000027a_x00000020str_x00000029(
                    f: ::crubit_support::bridge::FnRefPayload
                ) -> () {
                    unsafe {
                        ::rust_out::call_str(move |__arg_0: &str| {
                            let mut __arg_0 = ::core::mem::ManuallyDrop::new(__arg_0);
                            let __invoker: unsafe extern "C" fn(
                                *mut core::ffi::c_void,
                                *mut &str
                            ) -> () = unsafe { ::core::mem::transmute(f.invoker()) };
                            unsafe { __invoker(f.data(), &mut *__arg_0 as *mut _); }
                        })
                    }
                }
            }
        );
    });
}

#[gtest]
fn test_format_item_fn_with_bridgeable_types() {
    let test_src = r#"
            #![allow(unused)]
            pub fn take_fn_with_bridgeable_types(
                f: Box<dyn FnOnce((i32, Option<i32>)) -> (i32, Option<i32>)>,
            ) {}
        "#;
    test_format_item(test_src, "take_fn_with_bridgeable_types", |result| {
        let result = result.unwrap().unwrap();
        assert_cc_matches!(
            result.main_api.tokens,
            quote! {
                void take_fn_with_bridgeable_types(
                    ::rs::Fn<::rs::Tuple<::std::int32_t, ::rs::Option<::std::int32_t>>(
                        ::rs::Tuple<::std::int32_t, ::rs::Option<::std::int32_t>>) &&> f);
            }
        );
        assert_rs_matches!(
            result.rs_details.tokens,
            quote! {
                unsafe extern "C" fn __crubit_thunk_take_ufn_uwith_ubridgeable_utypes(
                    f: ::crubit_support::bridge::FnPayload
                ) -> () {
                    unsafe {
                        ::rust_out::take_fn_with_bridgeable_types(::alloc::boxed::Box::new(
                            move |__arg_0: (i32, ::core::option::Option<i32>,)| {
                                let mut __arg_0 = ::core::mem::ManuallyDrop::new(__arg_0);
                                let __invoker: unsafe extern "C" fn(
                                    *mut core::ffi::c_void,
                                    *mut (i32, ::core::option::Option<i32>,),
                                    *mut core::ffi::c_void
                                ) -> () = unsafe { ::core::mem::transmute(f.invoker()) };
                                let mut __ret_storage = ::core::mem::MaybeUninit::<(i32, ::core::option::Option<i32>,)>::uninit();
                                unsafe {
                                    __invoker(
                                        f.data(),
                                        &mut *__arg_0 as *mut _,
                                        __ret_storage.as_mut_ptr() as *mut _
                                    );
                                    __ret_storage.assume_init()
                                }
                            }
                        ))
                    }
                }
            }
        );
    });
}

/// This test was initially added to provide coverage/verification that
/// _all_ generic parameters need to have valid replacements.
#[gtest]
fn test_format_item_generic_fn_into_trait_and_unsupported_trait() -> googletest::Result<()> {
    let test_src = r#"
            pub trait MyTrait {}
            pub fn generic_function(_i: impl Into<i32>, _t: impl MyTrait) { todo!() }
        "#;
    test_format_item(test_src, "generic_function", |result| -> googletest::Result<()> {
        let err = result.unwrap_err();
        verify_eq!(err, "No valid non-generic replacement for generic type param `impl MyTrait`")?;

        Ok(())
    })?;

    Ok(())
}

/// This test was initially added to provide coverage/verification that
/// _all_ clauses/constraints of `T` have to be considered in
/// `is_valid_replacement_for_generic_type_param`.
#[gtest]
fn test_format_item_generic_fn_into_trait_when_failed_substitiution() -> googletest::Result<()> {
    let test_src = r#"
            pub trait MyTrait {}
            pub fn generic_function<T>(_t: T) where T: Into<i32>, T: MyTrait { todo!() }
        "#;
    test_format_item(test_src, "generic_function", |result| -> googletest::Result<()> {
        let err = result.unwrap_err();
        verify_eq!(err, "No valid non-generic replacement for generic type param `T`")?;

        Ok(())
    })?;

    Ok(())
}

#[gtest]
fn test_format_item_generic_fn_unsupported_const_param() -> googletest::Result<()> {
    let test_src = r#"
            pub fn generic_function<const N: usize>() { todo!() }
        "#;
    test_format_item(test_src, "generic_function", |result| -> googletest::Result<()> {
        let err = result.unwrap_err();
        verify_eq!(err, "crubit.rs/errors/unsupported_type: `const`-generic functions are not supported (b/259749023)")?;

        Ok(())
    })?;

    Ok(())
}

#[gtest]
fn test_format_item_generic_fn_unsupported_type_param() -> googletest::Result<()> {
    let test_src = r#"
            use std::fmt::Display;
            pub fn generic_function<T: Default + Display>(_: T) {
                println!("{}", T::default());
            }
        "#;
    test_format_item(test_src, "generic_function", |result| -> googletest::Result<()> {
        let err = result.unwrap_err();
        verify_eq!(err, "No valid non-generic replacement for generic type param `T`")?;

        Ok(())
    })?;

    Ok(())
}

#[gtest]
fn test_format_item_fn_async() {
    let test_src = r#"
            pub async fn async_function() {}
        "#;
    test_format_item(test_src, "async_function", |result| {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        assert_cc_matches!(
            main_api.tokens,
            quote! {
                ::crubit::DynErasedFuture<void> async_function();
            }
        );
        assert_cc_matches!(
            result.cc_details.tokens,
            quote! {
                namespace __crubit_internal {
                    extern "C" void ...(::crubit::DynErasedFuture<void>* __ret_ptr);
                }
                ...
                inline ::crubit::DynErasedFuture<void> async_function() {
                    ::crubit::Slot<::crubit::DynErasedFuture<void>> __return_value_ret_val_holder;
                    __crubit_internal::...(__return_value_ret_val_holder.Get());
                    return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
                }
            }
        );
        assert_rs_matches!(
            result.rs_details.tokens,
            quote! {
                #[unsafe(no_mangle)]
                unsafe extern "C" fn ...(__ret_ptr: *mut ::crubit_support::dyn_erased_future::DynErasedFuture<'_>) -> () {
                    unsafe {
                        __ret_ptr.write(::crubit_support::dyn_erased_future::DynErasedFuture::new(::rust_out::async_function()));
                    }
                }
            }
        );
    });
}

#[gtest]
fn test_format_item_fn_async_returning_type() {
    let test_src = r#"
            pub async fn async_function() -> i32 { 42 }
        "#;
    test_format_item(test_src, "async_function", |result| {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        assert_cc_matches!(
            main_api.tokens,
            quote! {
                ::crubit::DynErasedFuture<::std::int32_t> async_function();
            }
        );
        assert_cc_matches!(
            result.cc_details.tokens,
            quote! {
                namespace __crubit_internal {
                    extern "C" void ...(::crubit::DynErasedFuture<::std::int32_t>* __ret_ptr);
                }
                ...
                inline ::crubit::DynErasedFuture<::std::int32_t> async_function() {
                    ::crubit::Slot<::crubit::DynErasedFuture<::std::int32_t>> __return_value_ret_val_holder;
                    __crubit_internal::...(__return_value_ret_val_holder.Get());
                    return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
                }
            }
        );
        assert_rs_matches!(
            result.rs_details.tokens,
            quote! {
                #[unsafe(no_mangle)]
                unsafe extern "C" fn ...(__ret_ptr: *mut ::crubit_support::dyn_erased_future::DynErasedFuture<'_>) -> () {
                    unsafe {
                        __ret_ptr.write(::crubit_support::dyn_erased_future::DynErasedFuture::new(::rust_out::async_function()));
                    }
                }
            }
        );
    });
}

#[gtest]
fn test_format_item_fn_returning_impl_fn_once_is_not_a_future() {
    // `impl FnOnce() -> i32` has an associated `Output` type too, but isn't a future.
    let test_src = r#"
            pub fn returns_closure() -> impl FnOnce() -> i32 {
                || 42
            }
        "#;
    test_format_item(test_src, "returns_closure", |result| {
        let result = result.unwrap().unwrap();
        assert_cc_matches!(
            result.main_api.tokens,
            quote! {
                ::rs::Fn<::std::int32_t() &&> returns_closure();
            }
        );
    });
}

#[gtest]
fn test_format_item_unsupported_fn_returning_pin_box_dyn_future_not_send() -> googletest::Result<()>
{
    let test_src = r#"
            use std::future::Future;
            use std::pin::Pin;

            pub fn returns_future() -> Pin<Box<dyn Future<Output = i32>>> {
                Box::pin(async { 42 })
            }
        "#;
    test_format_item(test_src, "returns_future", |result| -> googletest::Result<()> {
        let err = result.unwrap_err();
        verify_eq!(
            err,
            "Crubit currently only supports async functions that return a Send future."
        )?;

        Ok(())
    })?;

    Ok(())
}

#[gtest]
fn test_format_item_unsupported_fn_returning_pin_box_dyn_future_bridged_associated_type(
) -> googletest::Result<()> {
    let test_src = r#"
            use std::future::Future;
            use std::pin::Pin;

            pub trait HasOutput {
                type Output;
            }
            pub struct S;
            impl HasOutput for S {
                type Output = Option<i32>;
            }

            pub fn returns_future() -> Pin<Box<dyn Future<Output = <S as HasOutput>::Output> + Send>> {
                Box::pin(async { Some(42) })
            }
        "#;
    test_format_item(test_src, "returns_future", |result| -> googletest::Result<()> {
        let err = result.unwrap_err();
        verify_eq!(err, "Crubit currently does not support async functions returning bridged types that require conversion thunks, found `std::option::Option<i32>`.")?;

        Ok(())
    })?;

    Ok(())
}

#[gtest]
fn test_format_item_unsupported_fn_async_not_send() -> googletest::Result<()> {
    let test_src = r#"
            pub async fn async_function(_: *const ()) {}
        "#;
    test_format_item(test_src, "async_function", |result| -> googletest::Result<()> {
        let err = result.unwrap_err();
        verify_eq!(
            err,
            "Crubit currently only supports async functions that return a Send future."
        )?;

        Ok(())
    })?;

    Ok(())
}

#[gtest]
fn test_format_item_fn_async_with_slice() {
    let test_src = r#"
            pub async fn sum_slice(slice: &[i32]) -> i32 {
                slice.iter().sum()
            }
        "#;
    test_format_item(test_src, "sum_slice", |result| {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        assert_cc_matches!(
            main_api.tokens,
            quote! {
                ::crubit::DynErasedFuture<::std::int32_t> sum_slice(
                    ::rs::SliceRef<const ::std::int32_t> slice CRUBIT_LIFETIME_BOUND);
            }
        );
    });
}

#[gtest]
fn test_format_item_fn_async_unmovable_not_wrapped_under_movable_return_values() {
    let test_src = r#"
            pub struct Unmovable {
                pub x: i32,
            }

            impl Drop for Unmovable {
                fn drop(&mut self) {}
            }

            pub async fn async_unmovable() -> Unmovable {
                Unmovable { x: 1 }
            }
        "#;
    test_format_item_with_features(
        test_src,
        "async_unmovable",
        crubit_feature::CrubitFeature::Supported
            | crubit_feature::CrubitFeature::MovableReturnValues,
        /* with_kythe_annotations= */ false,
        |result| {
            let result = result.unwrap().unwrap();
            assert_cc_matches!(
                result.main_api.tokens,
                quote! {
                    ::crubit::DynErasedFuture<::rust_out::Unmovable> async_unmovable();
                }
            );
            assert_cc_matches!(
                result.cc_details.tokens,
                quote! {
                    namespace __crubit_internal {
                        extern "C" void ...(::crubit::DynErasedFuture<::rust_out::Unmovable>* __ret_ptr);
                    }
                    ...
                    inline ::crubit::DynErasedFuture<::rust_out::Unmovable> async_unmovable() {
                        ::crubit::Slot<::crubit::DynErasedFuture<::rust_out::Unmovable>> __return_value_ret_val_holder;
                        __crubit_internal::...(__return_value_ret_val_holder.Get());
                        return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
                    }
                }
            );
        },
    );
}

#[gtest]
fn test_format_item_fn_async_returning_ref_uses_pointer() {
    let test_src = r#"
            pub async fn async_ref() -> &'static i32 {
                &42
            }
        "#;
    test_format_item(test_src, "async_ref", |result| {
        let result = result.unwrap().unwrap();
        assert_cc_matches!(
            result.main_api.tokens,
            quote! {
                ::crubit::DynErasedFuture<::std::int32_t const* $static crubit_nonnull> async_ref();
            }
        );
    });
}

#[gtest]
fn test_format_item_fn_async_returning_tuple_uses_layout_compatible_tuple() {
    let test_src = r#"
            pub async fn async_tuple() -> (i32, i32) {
                (1, 2)
            }
        "#;
    test_format_item(test_src, "async_tuple", |result| {
        let result = result.unwrap().unwrap();
        assert_cc_matches!(
            result.main_api.tokens,
            quote! {
                ::crubit::DynErasedFuture<::rs::Tuple<::std::int32_t, ::std::int32_t>> async_tuple();
            }
        );
    });
}

#[gtest]
fn test_format_item_fn_rust_abi() -> googletest::Result<()> {
    let test_src = r#"
            pub fn add(x: f64, y: f64) -> f64 { x * y }
        "#;
    test_format_item(test_src, "add", |result| -> googletest::Result<()> {
        // TODO(lukasza): b/261074843 - Re-add thunk name verification once we are using
        // stable name mangling. (This might mean reverting cl/492333432 + manual review
        // and tweaks.)
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        verify_true!(main_api.prereqs.is_empty())?;
        assert_cc_matches!(
            main_api.tokens,
            quote! {
                double add(double x, double y);
            }
        );
        verify_true!(result.cc_details.prereqs.is_empty())?;
        assert_cc_matches!(
            result.cc_details.tokens,
            quote! {
                namespace __crubit_internal {
                    extern "C" double ...(double, double);
                }
                ...
                inline double add(double x, double y) {
                    return __crubit_internal::...(x, y);
                }
            }
        );
        assert_rs_matches!(
            result.rs_details.tokens,
            quote! {
                #[unsafe(no_mangle)]
                unsafe extern "C"
                fn ...(x: f64, y: f64) -> f64 {
                    unsafe { ::rust_out::add(x, y) }
                }
            }
        );

        Ok(())
    })?;

    Ok(())
}

#[gtest]
fn test_format_item_fn_rust_abi_with_param_taking_struct_by_value22() {
    let test_src = r#"
            use std::slice;
            pub struct S(i32);
            pub unsafe fn transmute_slice(
                slice_ptr: *const u8,
                slice_len: usize,
                element_size: usize,
                s: S,
            ) -> i32 {
                let len_in_bytes = slice_len * element_size;
                let b = slice::from_raw_parts(slice_ptr as *const u8, len_in_bytes);
                if b.len() == len_in_bytes {
                    s.0
                } else {
                    0
                }
            }
        "#;
    test_format_item(test_src, "transmute_slice", |result| {
        let result = result.unwrap().unwrap();
        assert_rs_matches!(
            result.rs_details.tokens,
            quote! {
                #[unsafe(no_mangle)]
                unsafe extern "C"
                fn ...(...) -> i32 {
                    unsafe {
                        let s = s.take();
                        ::rust_out::transmute_slice(..., ..., ..., s)
                    }
                }
            }
        );
    });
}

#[gtest]
fn test_format_item_fn_rust_abi_with_param_taking_struct_by_value() {
    let test_src = r#"
            pub struct S(i32);
            pub fn into_i32(s: S) -> i32 { s.0 }
        "#;
    test_format_item(test_src, "into_i32", |result| {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        assert_cc_matches!(
            main_api.tokens,
            quote! {
                ::std::int32_t into_i32(::rust_out::S s);
            }
        );
        assert_cc_matches!(
            result.cc_details.tokens,
            quote! {
                namespace __crubit_internal {
                    extern "C" ::std::int32_t ...(::rust_out::S*);
                }
                ...
                inline ::std::int32_t into_i32(::rust_out::S s) {
                    return __crubit_internal::...(&s);
                }
            }
        );
        assert_rs_matches!(
            result.rs_details.tokens,
            quote! {
                #[unsafe(no_mangle)]
                unsafe extern "C"
                fn ...(s: __crubit::ByPtr<::rust_out::S>) -> i32 {
                    unsafe {
                        let s = s.take();
                        ::rust_out::into_i32(s)
                    }
                }
            }
        );
    });
}

#[gtest]
fn test_format_item_fn_rust_abi_returning_struct_by_value() {
    let test_src = r#"
            #![allow(dead_code)]

            pub struct S(i32);
            pub fn create(i: i32) -> S { S(i) }
        "#;
    test_format_item(test_src, "create", |result| {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        assert_cc_matches!(
            main_api.tokens,
            quote! {
                ::rust_out::S create(::std::int32_t i);
            }
        );
        assert_cc_matches!(
            result.cc_details.tokens,
            quote! {
                namespace __crubit_internal {
                    extern "C" void ...(::std::int32_t, ::rust_out::S* __ret_ptr);
                }
                ...
                inline ::rust_out::S create(::std::int32_t i) {
                    return ::crubit::ReturnVia<__crubit_internal::__crubit_thunk_create>(i);
                }
            }
        );
        assert_rs_matches!(
            result.rs_details.tokens,
            quote! {
                #[unsafe(no_mangle)]
                unsafe extern "C"
                fn ...(
                    i: i32,
                    __ret_ptr: __crubit::Return<::rust_out::S>
                ) -> () {
                    unsafe {
                        __ret_ptr.write(::rust_out::create(i));
                    }
                }
            }
        );
    });
}

/// `test_format_item_fn_rust_abi` tests a function call that is not a
/// C-ABI, and is not the default Rust ABI.  It can't use `"stdcall"`,
/// because it is not supported on the targets where Crubit's tests run.
/// So, it ended up using `"vectorcall"`.
///
/// This test almost entirely replicates `test_format_item_fn_rust_abi`,
/// except for the `extern "vectorcall"` part in the `test_src` test
/// input.
///
/// This test verifies the current behavior that gives reasonable and
/// functional FFI bindings.  OTOH, in the future we may decide to avoid
/// having the extra thunk for cases where the given non-C-ABI function
/// call convention is supported by both C++ and Rust
/// (see also `format_cc_call_conv_as_clang_attribute` in
/// `rs_bindings_from_cc/src_code_gen.rs`)
#[gtest]
fn test_format_item_fn_vectorcall_abi() -> googletest::Result<()> {
    let test_src = r#"
            #![feature(abi_vectorcall)]
            pub extern "vectorcall" fn add(x: f64, y: f64) -> f64 { x * y }
        "#;
    test_format_item(test_src, "add", |result| -> googletest::Result<()> {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        verify_true!(main_api.prereqs.is_empty())?;
        assert_cc_matches!(
            main_api.tokens,
            quote! {
                double add(double x, double y);
            }
        );
        verify_true!(result.cc_details.prereqs.is_empty())?;
        assert_cc_matches!(
            result.cc_details.tokens,
            quote! {
                namespace __crubit_internal {
                    extern "C" double ...(double, double);
                }
                ...
                inline double add(double x, double y) {
                    return __crubit_internal::...(x, y);
                }
            }
        );
        assert_rs_matches!(
            result.rs_details.tokens,
            quote! {
                #[unsafe(no_mangle)]
                unsafe extern "C"
                fn ...(x: f64, y: f64) -> f64 {
                    unsafe { ::rust_out::add(x, y) }
                }
            }
        );

        Ok(())
    })?;

    Ok(())
}

#[gtest]
fn test_format_item_unsupported_fn_variadic() -> googletest::Result<()> {
    let test_src = r#"
            #![feature(c_variadic)]

            #[unsafe(no_mangle)]
            pub unsafe extern "C" fn variadic_function(_fmt: *const u8, _: ...) {}
        "#;
    test_format_item(test_src, "variadic_function", |result| -> googletest::Result<()> {
        // TODO(b/254097940): Add support for variadic functions.
        let err = result.unwrap_err();
        verify_eq!(err, "C variadic functions are not supported (b/254097940)")?;

        Ok(())
    })?;

    Ok(())
}

#[gtest]
fn test_format_item_fn_params() -> googletest::Result<()> {
    let test_src = r#"
            #[allow(unused_variables)]
            #[unsafe(no_mangle)]
            pub extern "C" fn foo(b: bool, f: f64) {}
        "#;
    test_format_item(test_src, "foo", |result| -> googletest::Result<()> {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        verify_true!(main_api.prereqs.is_empty())?;
        assert_cc_matches!(
            main_api.tokens,
            quote! {
                ...
                extern "C" void foo(bool b, double f);
            }
        );

        Ok(())
    })?;

    Ok(())
}

#[gtest]
fn test_format_item_fn_param_name_reserved_keyword() -> googletest::Result<()> {
    let test_src = r#"
            #[allow(unused_variables)]
            #[unsafe(no_mangle)]
            pub extern "C" fn some_function(reinterpret_cast: f64) {}
        "#;
    test_format_item(test_src, "some_function", |result| -> googletest::Result<()> {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        verify_true!(main_api.prereqs.is_empty())?;
        assert_cc_matches!(
            main_api.tokens,
            quote! {
                ...
                extern "C" void some_function(double reinterpret_cast_);
            }
        );

        Ok(())
    })?;

    Ok(())
}

#[gtest]
fn test_format_item_fn_with_multiple_anonymous_parameter_names() -> googletest::Result<()> {
    let test_src = r#"
            pub fn foo(_: f64, _: f64) {}
        "#;
    test_format_item(test_src, "foo", |result| -> googletest::Result<()> {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        verify_true!(main_api.prereqs.is_empty())?;
        assert_cc_matches!(
            main_api.tokens,
            quote! {
                void foo(double __param_0, double __param_1);
            }
        );
        verify_true!(result.cc_details.prereqs.is_empty())?;
        assert_cc_matches!(
            result.cc_details.tokens,
            quote! {
                namespace __crubit_internal {
                    extern "C" void ...(double, double);
                }
                ...
                inline void foo(double __param_0, double __param_1) {
                    return __crubit_internal::...(__param_0, __param_1);
                }
            }
        );
        assert_rs_matches!(
            result.rs_details.tokens,
            quote! {
                #[unsafe(no_mangle)]
                unsafe extern "C" fn ...(__param_0: f64, __param_1: f64) -> () {
                    unsafe { ::rust_out::foo(__param_0, __param_1) }
                }
            }
        );

        Ok(())
    })?;

    Ok(())
}

#[gtest]
fn test_format_item_fn_with_destructuring_parameter_name() {
    let test_src = r#"
            pub struct S {
                pub f1: i32,
                pub f2: i32,
            }

            // This test mostly focuses on the weird parameter "name" below.
            // See also
            // https://doc.rust-lang.org/reference/items/functions.html#function-parameters
            // which points out that function parameters are just irrefutable patterns.
            pub fn func(S{f1, f2}: S) -> i32 { f1 + f2 }
        "#;
    test_format_item(test_src, "func", |result| {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        assert_cc_matches!(
            main_api.tokens,
            quote! {
                ::std::int32_t func(::rust_out::S __param_0);
            }
        );
        assert_cc_matches!(
            result.cc_details.tokens,
            quote! {
                namespace __crubit_internal {
                    extern "C" ::std::int32_t ...(::rust_out::S*);
                }
                ...
                inline ::std::int32_t func(::rust_out::S __param_0) {
                    return __crubit_internal::...(&__param_0);
                }
            }
        );
        assert_rs_matches!(
            result.rs_details.tokens,
            quote! {
                #[unsafe(no_mangle)]
                unsafe extern "C" fn ...(
                    __param_0: __crubit::ByPtr<::rust_out::S>
                ) -> i32 {
                    unsafe {
                        let __param_0 = __param_0.take();
                        ::rust_out::func(__param_0)
                    }
                }
            }
        );
    });
}

#[gtest]
fn test_format_item_unsupported_fn_param_type_never() -> googletest::Result<()> {
    let test_src = r#"
            #![feature(never_type)]

            #[unsafe(no_mangle)]
            pub extern "C" fn fn_with_params(_param: !) {}
        "#;
    test_format_item(test_src, "fn_with_params", |result| -> googletest::Result<()> {
        let err = result.unwrap_err();
        verify_eq!(
            err,
            "Error handling parameter #0 of type `!`: \
             The never type `!` is only supported as a return type (b/254507801)"
        )?;

        Ok(())
    })?;

    Ok(())
}

#[gtest]
fn test_must_use_attr_for_fn_no_msg() -> googletest::Result<()> {
    let test_src = r#"
    #[must_use]
    pub fn add(x: i32, y: i32) -> i32 {
        x + y
    }"#;

    test_format_item(test_src, "add", |result| -> googletest::Result<()> {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        verify_false!(main_api.prereqs.is_empty())?;
        assert_cc_matches!(
            main_api.tokens,
            quote! {
                [[nodiscard]] ::std::int32_t add(::std::int32_t x, ::std::int32_t y);
            }
        );
        Ok(())
    })?;
    Ok(())
}

#[gtest]
fn test_must_use_attr_for_fn_msg() -> googletest::Result<()> {
    let test_src = r#"
    #[must_use = "hello!"]
    pub fn add(x: i32, y: i32) -> i32 {
        x + y
    }"#;

    test_format_item(test_src, "add", |result| -> googletest::Result<()> {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        verify_false!(main_api.prereqs.is_empty())?;
        assert_cc_matches!(
            main_api.tokens,
            quote! {
                [[nodiscard("hello!")]] ::std::int32_t add(::std::int32_t x, ::std::int32_t y);
            }
        );
        Ok(())
    })?;
    Ok(())
}

#[gtest]
fn test_deprecated_attr_for_fn_no_args() -> googletest::Result<()> {
    let test_src = r#"
    #[deprecated]
    pub fn add(x: i32, y: i32) -> i32 {
        x + y
    }"#;

    test_format_item(test_src, "add", |result| -> googletest::Result<()> {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        verify_false!(main_api.prereqs.is_empty())?;
        assert_cc_matches!(
            main_api.tokens,
            quote! {
                [[deprecated]] ::std::int32_t add(::std::int32_t x, ::std::int32_t y);
            }
        );
        Ok(())
    })?;
    Ok(())
}

#[gtest]
fn test_deprecated_attr_for_fn_with_message() -> googletest::Result<()> {
    let test_src = r#"
    #[deprecated = "Use add_i32 instead"]
    pub fn add(x: i32, y: i32) -> i32 {
        x + y
    }"#;

    test_format_item(test_src, "add", |result| -> googletest::Result<()> {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        verify_false!(main_api.prereqs.is_empty())?;
        assert_cc_matches!(
            main_api.tokens,
            quote! {
                [[deprecated("Use add_i32 instead")]] ::std::int32_t add(::std::int32_t x, ::std::int32_t y);
            }
        );
        Ok(())
    })?;
    Ok(())
}

#[gtest]
fn test_deprecated_attr_for_fn_with_named_args() -> googletest::Result<()> {
    let test_src = r#"
    #[deprecated(since = "3.14", note = "Use add_i32 instead")]
    pub fn add(x: i32, y: i32) -> i32 {
        x + y
    }"#;

    test_format_item(test_src, "add", |result| -> googletest::Result<()> {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        verify_false!(main_api.prereqs.is_empty())?;
        assert_cc_matches!(
            main_api.tokens,
            quote! {
                [[deprecated("Use add_i32 instead")]] ::std::int32_t add(::std::int32_t x, ::std::int32_t y);
            }
        );
        Ok(())
    })?;
    Ok(())
}

#[gtest]
fn test_format_item_fn_repr_transparent_generic_struct_param() -> googletest::Result<()> {
    let test_src = r#"
            #![allow(dead_code)]

            pub struct Inner(i32);

            #[repr(transparent)]
            pub struct Wrapper<T>(T);

            pub fn foo(_: Wrapper<Inner>) {}
        "#;
    test_format_item(test_src, "foo", |result| -> googletest::Result<()> {
        let err = result.unwrap_err();
        verify_eq!(
            err,
            "Error handling parameter #0 of type `Wrapper<Inner>`: \
            Generic types are not supported yet (b/259749095)"
        )?;

        Ok(())
    })?;

    Ok(())
}

#[gtest]
fn test_format_item_fn_repr_transparent_coroutine() -> googletest::Result<()> {
    let test_src = r#"
            #![allow(dead_code)]

            #[repr(transparent)]
            pub struct Wrapper<F>(F);

            pub fn foo() -> Wrapper<impl core::future::Future<Output = ()>> {
                Wrapper(async {})
            }
        "#;
    test_format_item(test_src, "foo", |result| -> googletest::Result<()> {
        let err = result.unwrap_err();
        verify_that!(err, contains_substring("Generic types are not supported yet"))
            .with_failure_message(|| {
                format!("Expected error about generic types, but got: {}", err)
            })?;

        Ok(())
    })?;

    Ok(())
}

#[gtest]
fn test_imported_cpp_type_pass_by_value_unmovable() {
    let test_src = r#"
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=SomeCppType")]
            pub struct ImportedCppType {
                pub x: i32,
            }

            impl Drop for ImportedCppType {
                fn drop(&mut self) {}
            }

            pub fn pass_by_value(_x: ImportedCppType) {}
        "#;
    test_format_item(test_src, "pass_by_value", |result| {
        let result = result.unwrap().unwrap();
        assert_cc_matches!(
            result.main_api.tokens,
            quote! {
                void pass_by_value(::rs::Movable<::SomeCppType> _x);
            }
        );
        assert_cc_matches!(
            result.cc_details.tokens,
            quote! {
                namespace __crubit_internal {
                    extern "C" void __crubit_thunk_pass_uby_uvalue(::SomeCppType*);
                }
                inline void pass_by_value(::rs::Movable<::SomeCppType> _x) {
                    crubit::Slot<::SomeCppType> _x_slot;
                    ::std::move(_x).MoveToSlot(_x_slot);
                    return __crubit_internal::__crubit_thunk_pass_uby_uvalue(_x_slot.Get());
                }
            }
        );
    });
}

#[gtest]
fn test_imported_cpp_type_pass_by_value_movable() {
    let test_src = r#"
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=SomeCppType")]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
            pub struct ImportedCppType {
                pub x: i32,
            }

            impl Drop for ImportedCppType {
                fn drop(&mut self) {}
            }

            pub fn pass_by_value(_x: ImportedCppType) {}
        "#;
    test_format_item(test_src, "pass_by_value", |result| {
        let snippet = result.unwrap().unwrap();
        assert_cc_matches!(
            snippet.main_api.tokens,
            quote! {
                void pass_by_value(::SomeCppType _x);
            }
        );
    });
}

#[gtest]
fn test_imported_cpp_type_return_by_value_movable() {
    let test_src = r#"
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=SomeCppType")]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
            pub struct ImportedCppType {
                pub x: i32,
            }

            impl Drop for ImportedCppType {
                fn drop(&mut self) {}
            }

            pub fn return_by_value() -> ImportedCppType {
                ImportedCppType { x: 42 }
            }
        "#;
    test_format_item(test_src, "return_by_value", |result| {
        let snippet = result.unwrap().unwrap();
        assert_cc_matches!(
            snippet.main_api.tokens,
            quote! {
                ::SomeCppType return_by_value();
            }
        );
        assert_cc_matches!(
            snippet.cc_details.tokens,
            quote! {
                inline ::SomeCppType return_by_value() {
                    return ::crubit::ReturnVia<__crubit_internal::__crubit_thunk_return_uby_uvalue>();
                }
            }
        );
    });
}

#[gtest]
fn test_cpp_layout_equivalent_return_by_value_uses_return_via() {
    let test_src = r#"
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=SomeCppType")]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: include_path=some/header.h")]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
            pub struct LayoutEquivalentCppType {
                pub x: i32,
            }

            impl Drop for LayoutEquivalentCppType {
                fn drop(&mut self) {}
            }

            pub fn return_by_value() -> LayoutEquivalentCppType {
                LayoutEquivalentCppType { x: 42 }
            }
        "#;
    test_format_item(test_src, "return_by_value", |result| {
        let snippet = result.unwrap().unwrap();
        assert_cc_matches!(
            snippet.main_api.tokens,
            quote! {
                SomeCppType return_by_value();
            }
        );
        assert_cc_matches!(
            snippet.cc_details.tokens,
            quote! {
                inline SomeCppType return_by_value() {
                    static_assert(
                        sizeof(SomeCppType) == 4 && alignof(SomeCppType) == 4,
                        "Verify that C++ layout-equivalent type has the same size and alignment as the Rust type");
                    return ::crubit::ReturnVia<__crubit_internal::__crubit_thunk_return_uby_uvalue>();
                }
            }
        );
    });
}

#[gtest]
fn test_unmovable_return_value_uses_movable_return_via() {
    let test_src = r#"
            pub struct Unmovable {
                pub x: i32,
            }

            impl Drop for Unmovable {
                fn drop(&mut self) {}
            }

            pub fn make_unmovable(x: i32) -> Unmovable {
                Unmovable { x }
            }
        "#;
    test_format_item_with_features(
        test_src,
        "make_unmovable",
        crubit_feature::CrubitFeature::Supported
            | crubit_feature::CrubitFeature::MovableReturnValues,
        /* with_kythe_annotations= */ false,
        |result| {
            let result = result.unwrap().unwrap();
            assert_cc_matches!(
                result.main_api.tokens,
                quote! {
                    ::rs::Movable<::rust_out::Unmovable> make_unmovable(::std::int32_t x);
                }
            );
            assert_cc_matches!(
                result.cc_details.tokens,
                quote! {
                    inline ::rs::Movable<::rust_out::Unmovable> make_unmovable(::std::int32_t x) {
                        return ::crubit::ReturnVia<
                            ::rs::Movable,
                            __crubit_internal::__crubit_thunk_make_uunmovable>(x);
                    }
                }
            );
        },
    );
}

#[gtest]
fn test_unmovable_type_param_wrapped_in_movable() {
    let test_src = r#"
            pub struct Unmovable {
                pub x: i32,
            }

            impl Drop for Unmovable {
                fn drop(&mut self) {}
            }

            pub fn pass_unmovable(_x: Unmovable) {}
        "#;
    test_format_item(test_src, "pass_unmovable", |result| {
        let result = result.unwrap().unwrap();
        assert_cc_matches!(
            result.main_api.tokens,
            quote! {
                void pass_unmovable(::rs::Movable<::rust_out::Unmovable> _x);
            }
        );
        assert_cc_matches!(
            result.cc_details.tokens,
            quote! {
                inline void pass_unmovable(::rs::Movable<::rust_out::Unmovable> _x) {
                    crubit::Slot<::rust_out::Unmovable> _x_slot;
                    ::std::move(_x).MoveToSlot(_x_slot);
                    return __crubit_internal::__crubit_thunk_pass_uunmovable(_x_slot.Get());
                }
            }
        );
    });
}

#[gtest]
fn test_unmovable_result_param_wrapped_in_movable() {
    let test_src = r#"
            pub struct Unmovable {
                pub x: i32,
            }

            impl Drop for Unmovable {
                fn drop(&mut self) {}
            }

            pub fn pass_unmovable_result(_x: Result<(), Unmovable>) {}
        "#;
    test_format_item(test_src, "pass_unmovable_result", |result| {
        let result = result.unwrap().unwrap();
        assert_cc_matches!(
            result.main_api.tokens,
            quote! {
                void pass_unmovable_result(::rs::Movable<::rs::Result<::rs::unit_t, ::rust_out::Unmovable>> _x);
            }
        );
        assert_cc_matches!(
            result.cc_details.tokens,
            quote! {
                inline void pass_unmovable_result(::rs::Movable<::rs::Result<::rs::unit_t, ::rust_out::Unmovable>> _x) {
                    crubit::Slot<::rs::Result<::rs::unit_t, ::rust_out::Unmovable>> _x_slot;
                    ::std::move(_x).MoveToSlot(_x_slot);
                    return __crubit_internal::__crubit_thunk_pass_uunmovable_uresult(_x_slot.Get());
                }
            }
        );
    });
}

#[gtest]
fn test_unmovable_result_ok_param_wrapped_in_movable() {
    let test_src = r#"
            pub struct Unmovable {
                pub x: i32,
            }

            impl Drop for Unmovable {
                fn drop(&mut self) {}
            }

            pub fn pass_unmovable_result_ok(_x: Result<Unmovable, i32>) {}
        "#;
    test_format_item(test_src, "pass_unmovable_result_ok", |result| {
        let result = result.unwrap().unwrap();
        assert_cc_matches!(
            result.main_api.tokens,
            quote! {
                void pass_unmovable_result_ok(::rs::Movable<::rs::Result<::rust_out::Unmovable, ::std::int32_t>> _x);
            }
        );
        assert_cc_matches!(
            result.cc_details.tokens,
            quote! {
                inline void pass_unmovable_result_ok(::rs::Movable<::rs::Result<::rust_out::Unmovable, ::std::int32_t>> _x) {
                    crubit::Slot<::rs::Result<::rust_out::Unmovable, ::std::int32_t>> _x_slot;
                    ::std::move(_x).MoveToSlot(_x_slot);
                    return __crubit_internal::__crubit_thunk_pass_uunmovable_uresult_uok(_x_slot.Get());
                }
            }
        );
    });
}

#[gtest]
fn test_unmovable_result_both_param_wrapped_in_movable() {
    let test_src = r#"
            pub struct Unmovable {
                pub x: i32,
            }

            impl Drop for Unmovable {
                fn drop(&mut self) {}
            }

            pub fn pass_unmovable_result_both(_x: Result<Unmovable, Unmovable>) {}
        "#;
    test_format_item(test_src, "pass_unmovable_result_both", |result| {
        let result = result.unwrap().unwrap();
        assert_cc_matches!(
            result.main_api.tokens,
            quote! {
                void pass_unmovable_result_both(::rs::Movable<::rs::Result<::rust_out::Unmovable, ::rust_out::Unmovable>> _x);
            }
        );
        assert_cc_matches!(
            result.cc_details.tokens,
            quote! {
                inline void pass_unmovable_result_both(::rs::Movable<::rs::Result<::rust_out::Unmovable, ::rust_out::Unmovable>> _x) {
                    crubit::Slot<::rs::Result<::rust_out::Unmovable, ::rust_out::Unmovable>> _x_slot;
                    ::std::move(_x).MoveToSlot(_x_slot);
                    return __crubit_internal::__crubit_thunk_pass_uunmovable_uresult_uboth(_x_slot.Get());
                }
            }
        );
    });
}

#[gtest]
fn test_unmovable_result_in_tuple_param() {
    let test_src = r#"
            pub struct Unmovable {
                pub x: i32,
            }

            impl Drop for Unmovable {
                fn drop(&mut self) {}
            }

            pub fn pass_unmovable_result_tuple(_x: (Result<(), Unmovable>,)) {}
        "#;
    test_format_item(test_src, "pass_unmovable_result_tuple", |result| {
        let result = result.unwrap().unwrap();
        assert_cc_matches!(
            result.main_api.tokens,
            quote! {
                void pass_unmovable_result_tuple(::std::tuple<::rs::Movable<::rs::Result<::rs::unit_t, ::rust_out::Unmovable>>> _x);
            }
        );
    });
}

#[gtest]
fn test_unmovable_result_in_tuple_return() {
    let test_src = r#"
            pub struct Unmovable {
                pub x: i32,
            }

            impl Drop for Unmovable {
                fn drop(&mut self) {}
            }

            pub fn return_unmovable_result_tuple() -> (Result<(), Unmovable>,) {
                loop {}
            }
        "#;
    test_format_item(test_src, "return_unmovable_result_tuple", |result| {
        let result = result.unwrap().unwrap();
        assert_cc_matches!(
            result.main_api.tokens,
            quote! {
                ::std::tuple<::rs::Movable<::rs::Result<::rs::unit_t, ::rust_out::Unmovable>>> return_unmovable_result_tuple();
            }
        );
        assert_cc_matches!(
            result.cc_details.tokens,
            quote! {
                inline ::std::tuple<::rs::Movable<::rs::Result<::rs::unit_t, ::rust_out::Unmovable>>> return_unmovable_result_tuple() {
                    crubit::Slot<::rs::Result<::rs::unit_t, ::rust_out::Unmovable>> __return_value_0_ret_val_holder;
                    auto* __return_value_0_storage = __return_value_0_ret_val_holder.Get();
                    void* __return_value_storage[] = { __return_value_0_storage };
                    __crubit_internal::__crubit_thunk_return_uunmovable_uresult_utuple(__return_value_storage);
                    return ::std::make_tuple(::rs::Movable<::rs::Result<::rs::unit_t, ::rust_out::Unmovable>>::TakeFromSlot(::std::move(__return_value_0_ret_val_holder)));
                }
            }
        );
    });
}

#[gtest]
fn test_imported_cpp_type_unmovable_in_tuple() {
    let test_src = r#"
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=SomeCppType")]
            pub struct ImportedCppType {
                pub x: i32,
            }

            impl Drop for ImportedCppType {
                fn drop(&mut self) {}
            }

            pub fn pass_tuple(_x: (ImportedCppType,)) {}
            pub fn return_tuple() -> (ImportedCppType,) {
                loop {}
            }
        "#;
    test_format_item(test_src, "pass_tuple", |result| {
        let result = result.unwrap().unwrap();
        assert_cc_matches!(
            result.main_api.tokens,
            quote! {
                void pass_tuple(::std::tuple<::rs::Movable<::SomeCppType>> _x);
            }
        );
        assert_cc_matches!(
            result.cc_details.tokens,
            quote! {
                inline void pass_tuple(::std::tuple<::rs::Movable<::SomeCppType>> _x) {
                    ...
                    ::std::move(...).MoveToSlot(...);
                    ...
                }
            }
        );
    });
    test_format_item(test_src, "return_tuple", |result| {
        let result = result.unwrap().unwrap();
        assert_cc_matches!(
            result.main_api.tokens,
            quote! {
                ::std::tuple<::rs::Movable<::SomeCppType>> return_tuple();
            }
        );
        assert_cc_matches!(
            result.cc_details.tokens,
            quote! {
                inline ::std::tuple<::rs::Movable<::SomeCppType>> return_tuple() {
                    crubit::Slot<::SomeCppType> __return_value_0_ret_val_holder;
                    auto* __return_value_0_storage = __return_value_0_ret_val_holder.Get();
                    void* __return_value_storage[] = { __return_value_0_storage };
                    __crubit_internal::__crubit_thunk_return_utuple(__return_value_storage);
                    return ::std::make_tuple(::rs::Movable<::SomeCppType>::TakeFromSlot(::std::move(__return_value_0_ret_val_holder)));
                }
            }
        );
    });
}

#[gtest]
fn test_unmovable_array_in_tuple_return_wrapped_in_movable() {
    let test_src = r#"
            pub struct Unmovable {
                pub x: i32,
            }

            impl Drop for Unmovable {
                fn drop(&mut self) {}
            }

            pub fn return_array_tuple() -> ([Unmovable; 2],) {
                loop {}
            }
        "#;
    for features in [
        crubit_feature::CrubitFeature::Supported.into(),
        crubit_feature::CrubitFeature::Supported
            | crubit_feature::CrubitFeature::MovableReturnValues,
    ] {
        test_format_item_with_features(
            test_src,
            "return_array_tuple",
            features,
            /* with_kythe_annotations= */ false,
            |result| {
                let result = result.unwrap().unwrap();
                assert_cc_matches!(
                    result.main_api.tokens,
                    quote! {
                        ::std::tuple<::rs::Movable<::std::array<::rust_out::Unmovable, 2>>>
                        return_array_tuple();
                    }
                );
                assert_cc_matches!(
                    result.cc_details.tokens,
                    quote! {
                        inline ::std::tuple<::rs::Movable<::std::array<::rust_out::Unmovable, 2>>>
                        return_array_tuple() {
                            crubit::Slot<::std::array<::rust_out::Unmovable, 2>> __return_value_0_ret_val_holder;
                            auto* __return_value_0_storage = __return_value_0_ret_val_holder.Get();
                            void* __return_value_storage[] = { __return_value_0_storage };
                            __crubit_internal::__crubit_thunk_return_uarray_utuple(__return_value_storage);
                            return ::std::make_tuple(::rs::Movable<::std::array<::rust_out::Unmovable, 2>>::TakeFromSlot(::std::move(__return_value_0_ret_val_holder)));
                        }
                    }
                );
            },
        );
    }
}

#[gtest]
fn test_param_composable_bridged_type_in_tuple() -> googletest::Result<()> {
    let test_src = r#"
            pub fn foo(_opt: (Option<i32>,)) {}
        "#;
    test_format_item(test_src, "foo", |result| -> googletest::Result<()> {
        let err = result.unwrap_err();
        verify_eq!(err, "Error handling parameter #0 of type `(std::option::Option<i32>,)`: crubit.rs/errors/bridge_compound_type: Tuples containing bridged type `std::option::Option<i32>` are not supported. Pass `std::option::Option<i32>` directly as a parameter or return value instead of inside a tuple.")?;

        Ok(())
    })?;

    Ok(())
}

#[gtest]
fn test_return_composable_bridged_type_in_tuple() -> googletest::Result<()> {
    let test_src = r#"
            pub fn foo() -> (Option<i32>,) { (None,) }
        "#;
    test_format_item(test_src, "foo", |result| -> googletest::Result<()> {
        let err = result.unwrap_err();
        verify_eq!(err, "Error formatting function return type `(std::option::Option<i32>,)`: crubit.rs/errors/bridge_compound_type: Tuples containing bridged type `std::option::Option<i32>` are not supported. Pass `std::option::Option<i32>` directly as a parameter or return value instead of inside a tuple.")?;

        Ok(())
    })?;

    Ok(())
}

#[gtest]
fn test_callable_param_non_movable_type_error() -> googletest::Result<()> {
    let test_src = r#"
            pub struct NonCppMovable(pub i32);
            impl Drop for NonCppMovable {
                fn drop(&mut self) {}
            }
            pub fn call_with_non_movable(_f: impl Fn(NonCppMovable)) {}
        "#;
    test_format_item(test_src, "call_with_non_movable", |result| -> googletest::Result<()> {
        let err = result.unwrap_err();
        verify_eq!(err, "Error handling parameter #0 of type `&dyn std::ops::Fn(NonCppMovable)`: Callable parameter type `NonCppMovable` is not C++-movable. Types without C++ move constructors cannot be passed by value to a callable. See crubit.rs/rust/movable_types for what types are C++ movable.")?;

        Ok(())
    })?;

    Ok(())
}

#[gtest]
fn test_callable_param_boxed_non_movable_type_error() -> googletest::Result<()> {
    let test_src = r#"
            pub struct NonCppMovable(pub i32);
            impl Drop for NonCppMovable {
                fn drop(&mut self) {}
            }
            pub fn call_with_boxed_non_movable(_f: Box<dyn FnOnce(NonCppMovable)>) {}
        "#;
    test_format_item(
        test_src,
        "call_with_boxed_non_movable",
        |result| -> googletest::Result<()> {
            let err = result.unwrap_err();
            verify_eq!(err, "Error handling parameter #0 of type `std::boxed::Box<(dyn std::ops::FnOnce(NonCppMovable) + 'static)>`: Callable parameter type `NonCppMovable` is not C++-movable. Types without C++ move constructors cannot be passed by value to a callable. See crubit.rs/rust/movable_types for what types are C++ movable.")?;

            Ok(())
        },
    )?;

    Ok(())
}

#[gtest]
fn test_callable_param_non_movable_by_ref() {
    let test_src = r#"
            pub struct NonCppMovable(pub i32);
            impl Drop for NonCppMovable {
                fn drop(&mut self) {}
            }
            pub fn call_with_non_movable_ref(_f: impl Fn(&NonCppMovable)) {}
        "#;
    test_format_item(test_src, "call_with_non_movable_ref", |result| {
        let result = result.unwrap().unwrap();
        assert_cc_matches!(
            result.main_api.tokens,
            quote! {
                void call_with_non_movable_ref(
                    ::rs::FnRef<void(::rust_out::NonCppMovable const* ...) const> ...);
            }
        );
    });
}

#[gtest]
fn test_callable_return_non_movable() {
    let test_src = r#"
            pub struct NonCppMovable(pub i32);
            impl Drop for NonCppMovable {
                fn drop(&mut self) {}
            }
            pub fn call_ret_non_movable(f: impl Fn() -> NonCppMovable) -> NonCppMovable {
                f()
            }
        "#;
    test_format_item(test_src, "call_ret_non_movable", |result| {
        let result = result.unwrap().unwrap();
        assert_cc_matches!(
            result.main_api.tokens,
            quote! {
                ::rust_out::NonCppMovable call_ret_non_movable(
                    ::rs::FnRef<::rust_out::NonCppMovable() const> f);
            }
        );
        assert_cc_matches!(
            result.cc_details.tokens,
            quote! {
                auto __f_invoker = [](void* __data, void* __ret_ptr) -> void {
                    new (__ret_ptr) ::rust_out::NonCppMovable(
                        (*reinterpret_cast<::rs::FnRef<::rust_out::NonCppMovable() const>*>(__data))());
                };
            }
        );
    });
}

#[gtest]
fn test_return_boxed_callable() {
    let test_src = r#"
            pub fn make_callback() -> Box<dyn FnOnce(i32) -> i32 + Send> {
                Box::new(|x| x)
            }
        "#;
    test_format_item(test_src, "make_callback", |result| {
        let result = result.unwrap().unwrap();
        assert_cc_matches!(
            result.main_api.tokens,
            quote! {
                ::rs::Fn<::std::int32_t(::std::int32_t) &&> make_callback();
            }
        );
        assert_cc_matches!(
            result.cc_details.tokens,
            quote! {
                namespace __crubit_internal {
                    extern "C" void* ...();
                }
                inline ::rs::Fn<::std::int32_t(::std::int32_t) &&> make_callback() {
                    static_assert(::rs::internal::kPassedToRustByValue<::std::int32_t>);
                    return ::rs::Fn<::std::int32_t(::std::int32_t) &&>(
                        ::rs::internal::RustCallable{__crubit_internal::...()});
                }
            }
        );
        assert_rs_matches!(
            result.rs_details.tokens,
            quote! {
                unsafe extern "C" fn __crubit_invoker<F: ::core::ops::FnOnce(i32) -> i32>(
                    __crubit_data: *mut ::core::ffi::c_void,
                    __arg_0: i32
                ) -> i32 {
                    ...
                }
            }
        );
    });
}

#[gtest]
fn test_return_impl_callable() {
    let test_src = r#"
            pub fn make_callback() -> impl Fn(i32) + 'static {
                |_| {}
            }
        "#;
    test_format_item(test_src, "make_callback", |result| {
        let result = result.unwrap().unwrap();
        assert_cc_matches!(
            result.main_api.tokens,
            quote! {
                ::rs::Fn<void(::std::int32_t) const> make_callback();
            }
        );
    });
}

#[gtest]
fn test_return_borrowed_callable_error() -> googletest::Result<()> {
    let test_src = r#"
            pub fn get_callback() -> &'static dyn Fn() {
                &|| {}
            }
        "#;
    test_format_item(test_src, "get_callback", |result| -> googletest::Result<()> {
        let err = result.unwrap_err();
        verify_that!(
            err,
            contains_substring(
                "is only supported as a function parameter. Return an owned callable"
            )
        )
        .with_failure_message(|| format!("Unexpected error: {err}"))?;

        Ok(())
    })?;

    Ok(())
}

#[gtest]
fn test_return_non_static_callable_lifetime_annotations() {
    let test_src = r#"
            pub fn make_callback<'a>(x: &'a i32) -> Box<dyn Fn() -> i32 + Send + Sync + 'a> {
                Box::new(move || *x)
            }
        "#;
    test_format_item(test_src, "make_callback", |result| {
        let result = result.unwrap().unwrap();
        assert_cc_matches!(
            result.main_api.tokens,
            quote! {
                ::rs::Fn<::std::int32_t() const> $a make_callback(
                    ::std::int32_t const* $a crubit_nonnull x CRUBIT_LIFETIME_BOUND
                );
            }
        );
    });
}

#[gtest]
fn test_return_impl_callable_hrtb_str() {
    let test_src = r#"
            pub fn make_callback() -> impl Fn(&str) -> &str {
                |s| &s[1..]
            }
        "#;
    test_format_item(test_src, "make_callback", |result| {
        let result = result.unwrap().unwrap();
        assert_cc_matches!(
            result.main_api.tokens,
            quote! {
                ::rs::Fn<::rs::StrRef(::rs::StrRef) const> make_callback();
            }
        );
    });
}

#[gtest]
fn test_return_impl_callable_disambiguates_output_assoc_type() {
    let test_src = r#"
            pub struct S;
            impl core::ops::Neg for S {
                type Output = u64;
                fn neg(self) -> u64 { 0 }
            }
            pub fn make_callback() -> Box<dyn Fn() -> i32 + Send + Sync> {
                Box::new(|| 42)
            }
            pub trait OtherOutput {
                type Output;
            }
            impl<F: Fn() -> i32> OtherOutput for F {
                type Output = u64;
            }
            pub fn make_opaque() -> impl OtherOutput<Output = u64> + Fn() -> i32 {
                || 42
            }
        "#;
    test_format_item(test_src, "make_opaque", |result| {
        let result = result.unwrap().unwrap();
        assert_cc_matches!(
            result.main_api.tokens,
            quote! {
                ::rs::Fn<::std::int32_t() const> make_opaque();
            }
        );
    });
}

#[gtest]
fn test_return_impl_iterator_of_callable_is_not_misclassified_as_callable() -> googletest::Result<()>
{
    let test_src = r#"
            pub fn make_iter() -> impl Iterator<Item: Fn(i32) -> i32> {
                core::iter::once(|x: i32| x + 1)
            }
        "#;
    test_format_item(test_src, "make_iter", |result| -> googletest::Result<()> {
        let err = result.unwrap_err();
        verify_that!(err, not(contains_substring("kPassedToRustByValue"))).with_failure_message(
            || format!("Iterator with callable Item should not be classified as a callable: {err}"),
        )?;
        verify_that!(err, not(contains_substring("Callable"))).with_failure_message(|| {
            format!("Iterator with callable Item should not be classified as a callable: {err}")
        })?;
        Ok(())
    })?;
    Ok(())
}

#[gtest]
fn test_return_impl_callable_ignores_assoc_type_fn_bound() {
    let test_src = r#"
            pub trait WithAssoc {
                type Assoc;
            }
            impl<F: Fn() -> i32> WithAssoc for F {
                type Assoc = fn() -> u64;
            }
            pub fn make_opaque() -> impl WithAssoc<Assoc: Fn() -> u64> + Fn() -> i32 {
                || 42
            }
        "#;
    test_format_item(test_src, "make_opaque", |result| {
        let result = result.unwrap().unwrap();
        assert_cc_matches!(
            result.main_api.tokens,
            quote! {
                ::rs::Fn<::std::int32_t() const> make_opaque();
            }
        );
    });
}

#[gtest]
fn test_return_callable_with_nonnull_and_fn_ptr() {
    let test_src = r#"
            pub fn make_callback() -> Box<
                dyn Fn(core::ptr::NonNull<i32>, extern "C" fn(i32) -> i32) -> core::ptr::NonNull<i32>
                    + Send
                    + Sync,
            > {
                Box::new(|p, _| p)
            }
        "#;
    test_format_item(test_src, "make_callback", |result| {
        let result = result.unwrap().unwrap();
        assert_cc_matches!(
            result.cc_details.tokens,
            quote! {
                static_assert(::rs::internal::kPassedToRustByValue<::std::int32_t* ...>);
                static_assert(::rs::internal::kPassedToRustByValue<
                    crubit::type_identity_t<::std::int32_t(::std::int32_t)>* ...>);
            }
        );
    });
}

#[gtest]
fn test_return_non_send_or_sync_callables_allowed() {
    let test_src = r#"
            pub fn non_send_fn() -> Box<dyn Fn()> {
                Box::new(|| {})
            }
            pub fn non_sync_fn() -> Box<dyn Fn() + Send> {
                Box::new(|| {})
            }
            pub fn non_send_fn_mut() -> Box<dyn FnMut()> {
                Box::new(|| {})
            }
        "#;
    test_format_item(test_src, "non_send_fn", |result| {
        let result = result.unwrap().unwrap();
        assert_cc_matches!(
            result.main_api.tokens,
            quote! { ::rs::Fn<void() const> non_send_fn(); }
        );
    });
    test_format_item(test_src, "non_sync_fn", |result| {
        let result = result.unwrap().unwrap();
        assert_cc_matches!(
            result.main_api.tokens,
            quote! { ::rs::Fn<void() const> non_sync_fn(); }
        );
    });
    test_format_item(test_src, "non_send_fn_mut", |result| {
        let result = result.unwrap().unwrap();
        assert_cc_matches!(result.main_api.tokens, quote! { ::rs::Fn<void()> non_send_fn_mut(); });
    });
}

#[gtest]
fn test_return_nested_callable_error() -> googletest::Result<()> {
    let test_src = r#"
            pub fn maybe_make_callback() -> Option<Box<dyn FnOnce() + Send>> {
                None
            }
        "#;
    test_format_item(test_src, "maybe_make_callback", |result| -> googletest::Result<()> {
        let err = result.unwrap_err();
        verify_that!(
            err,
            contains_substring(
                "is only supported as a function parameter or return type, \
                 not as a field or nested inside another type"
            )
        )
        .with_failure_message(|| format!("Unexpected error: {err}"))?;

        Ok(())
    })?;

    Ok(())
}

#[gtest]
fn test_return_callable_with_layout_compatible_types() {
    let test_src = r#"
            pub struct Point {
                pub x: i32,
                pub y: i32,
            }
            pub fn make_callback() -> Box<dyn Fn(Point) -> Point + Send + Sync> {
                Box::new(|p| p)
            }
        "#;
    test_format_item(test_src, "make_callback", |result| {
        let result = result.unwrap().unwrap();
        assert_cc_matches!(
            result.main_api.tokens,
            quote! {
                ::rs::Fn<::rust_out::Point(::rust_out::Point) const> make_callback();
            }
        );
        assert_rs_matches!(
            result.rs_details.tokens,
            quote! {
                unsafe extern "C" fn __crubit_invoker<
                    F: ::core::ops::Fn(::rust_out::Point) -> ::rust_out::Point
                >(
                    __crubit_data: *mut ::core::ffi::c_void,
                    __arg_0: *mut ::rust_out::Point,
                    __crubit_ret: *mut ::rust_out::Point
                ) {
                    ...
                }
            }
        );
    });
}

#[gtest]
fn test_unmovable_template_specialization_param_wrapped_in_movable() {
    let test_src = r#"
            pub struct Unmovable {
                pub x: i32,
            }

            impl Drop for Unmovable {
                fn drop(&mut self) {}
            }

            pub fn pass_unmovable_result(_x: Result<(), Unmovable>) {}
        "#;
    test_format_item(test_src, "pass_unmovable_result", |result| {
        let result = result.unwrap().unwrap();
        assert_cc_matches!(
            result.main_api.tokens,
            quote! {
                void pass_unmovable_result(
                    ::rs::Movable<::rs::Result<::rs::unit_t, ::rust_out::Unmovable>> _x);
            }
        );
        assert_cc_matches!(
            result.cc_details.tokens,
            quote! {
                inline void pass_unmovable_result(
                    ::rs::Movable<::rs::Result<::rs::unit_t, ::rust_out::Unmovable>> _x) {
                    crubit::Slot<::rs::Result<::rs::unit_t, ::rust_out::Unmovable>> _x_slot;
                    ::std::move(_x).MoveToSlot(_x_slot);
                    return __crubit_internal::__crubit_thunk_pass_uunmovable_uresult(_x_slot.Get());
                }
            }
        );
    });
}

#[gtest]
fn test_bridged_type_with_derive_rust_movable() -> googletest::Result<()> {
    let test_src = r#"
        #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=absl::StatusOr<{T}>")]
        #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: include_path=absl/status/statusor.h")]
        #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: derive_rust_movable=")]
        pub struct StatusOr<T>(std::marker::PhantomData<T>);
        // Has Drop and no Default/Copy -> not C++ move-constructible, but Rust-movable (has UnsafeRelocateTag).
        pub struct Unmovable(pub i32);
        impl Drop for Unmovable {
            fn drop(&mut self) {}
        }
        // Imported C++ type without cpp_move_constructible -> neither C++ move-constructible nor relocatable.
        #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=CppUnmovable")]
        pub struct CppUnmovable(pub i32);
        impl Drop for CppUnmovable {
            fn drop(&mut self) {}
        }
        pub fn returns_status_or_unmovable() -> StatusOr<Unmovable> {
            todo!()
        }
        pub fn takes_status_or_unmovable(_x: StatusOr<Unmovable>) {}
        pub fn returns_status_or_cpp_unmovable() -> StatusOr<CppUnmovable> {
            todo!()
        }
    "#;
    test_format_item(test_src, "returns_status_or_unmovable", |result| {
        let result = result.unwrap().unwrap();
        assert_cc_matches!(
            result.main_api.tokens,
            quote! {
                absl::StatusOr<::rust_out::Unmovable> returns_status_or_unmovable();
            }
        );
    });
    test_format_item(test_src, "takes_status_or_unmovable", |result| {
        let result = result.unwrap().unwrap();
        assert_cc_matches!(
            result.main_api.tokens,
            quote! {
                void takes_status_or_unmovable(::rs::Movable<absl::StatusOr<::rust_out::Unmovable>> _x);
            }
        );
    });
    test_format_item(
        test_src,
        "returns_status_or_cpp_unmovable",
        |result| -> googletest::Result<()> {
            let err = result.unwrap_err();
            verify_that!(err, contains_substring("Error formatting function return type `StatusOr<CppUnmovable>`: crubit.rs/errors/unsupported_type: Bridged type `StatusOr` cannot be passed by value because `CppUnmovable` is not C++ move-constructible.")).with_failure_message(|| format!("Unexpected error message: {err}"))?;

            Ok(())
        },
    )?;

    Ok(())
}

#[gtest]
fn test_bridged_type_with_non_cpp_movable_type_arg_rejected() -> googletest::Result<()> {
    let test_src = r#"
        #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=absl::StatusOr<{T}>")]
        #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: include_path=absl/status/statusor.h")]
        pub struct StatusOr<T>(std::marker::PhantomData<T>);
        #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=MyWrapper<{T}>")]
        #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: include_path=my_wrapper.h")]
        pub struct MyWrapper<T>(std::marker::PhantomData<T>);
        // Has Drop and no Default/Copy -> not C++ move-constructible.
        pub struct Unmovable(pub i32);
        impl Drop for Unmovable {
            fn drop(&mut self) {}
        }
        pub fn returns_status_or_unmovable() -> StatusOr<Unmovable> {
            todo!()
        }
        pub fn returns_wrapper_unmovable() -> MyWrapper<Unmovable> {
            todo!()
        }
    "#;
    test_format_item(
        test_src,
        "returns_status_or_unmovable",
        |result| -> googletest::Result<()> {
            let err = result.unwrap_err();
            verify_that!(err, contains_substring("Error formatting function return type `StatusOr<Unmovable>`: crubit.rs/errors/unsupported_type: Bridged type `StatusOr` cannot be passed by value because `Unmovable` is not C++ move-constructible.")).with_failure_message(|| format!("Unexpected error message: {err}"))?;

            Ok(())
        },
    )?;
    test_format_item(test_src, "returns_wrapper_unmovable", |result| -> googletest::Result<()> {
        let err = result.unwrap_err();
        verify_that!(err, contains_substring("Error formatting function return type `MyWrapper<Unmovable>`: crubit.rs/errors/unsupported_type: Bridged type `MyWrapper` cannot be passed by value because `Unmovable` is not C++ move-constructible.")).with_failure_message(|| format!("Unexpected error message: {err}"))?;

        Ok(())
    })?;

    Ok(())
}

#[gtest]
fn test_bridged_type_with_cpp_move_constructible_allows_unmovable_type_arg() {
    let test_src = r#"
        #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=std::unique_ptr<{T}>")]
        #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: include_path=<memory>")]
        #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
        pub struct UniquePtr<T>(std::marker::PhantomData<T>);
        pub struct Unmovable(pub i32);
        impl Drop for Unmovable {
            fn drop(&mut self) {}
        }
        pub fn returns_unique_ptr_unmovable() -> UniquePtr<Unmovable> {
            todo!()
        }
    "#;
    test_format_item(test_src, "returns_unique_ptr_unmovable", |result| {
        let result = result.unwrap().unwrap();
        assert_cc_matches!(
            result.main_api.tokens,
            quote! {
                std::unique_ptr<::rust_out::Unmovable> returns_unique_ptr_unmovable();
            }
        );
    });
}

#[gtest]
fn test_callable_param_borrowed_in_return_error() -> googletest::Result<()> {
    let test_src = r#"
            pub fn return_borrowed_callable<'a>(_f: &'a dyn Fn(i32) -> i32, x: &'a i32) -> &'a i32 {
                x
            }
        "#;
    test_format_item(test_src, "return_borrowed_callable", |result| -> googletest::Result<()> {
        let err = result.unwrap_err();
        verify_that!(err, contains_substring("is a borrowed callable"))
            .with_failure_message(|| format!("Unexpected error: {err}"))?;
        verify_that!(
            err,
            contains_substring("whose lifetime is captured by the return type `&'a i32`")
        )
        .with_failure_message(|| format!("Unexpected error: {err}"))?;
        verify_that!(err, contains_substring("This is not supported because callable trampoline closures are temporary and cannot outlive the function call.")).with_failure_message(|| format!("Unexpected error: {err}"))?;

        Ok(())
    })?;

    Ok(())
}

#[gtest]
fn test_callable_param_borrowed_in_return_struct_error() -> googletest::Result<()> {
    let test_src = r#"
            pub struct StructWithLifetime<'a>(pub &'a i32);
            pub fn return_struct_with_callable<'a>(_f: &'a dyn Fn(f64), x: &'a i32) -> StructWithLifetime<'a> {
                StructWithLifetime(x)
            }
        "#;
    test_format_item(
        test_src,
        "return_struct_with_callable",
        |result| -> googletest::Result<()> {
            let err = result.unwrap_err();
            verify_that!(
                err,
                contains_substring(
                    "whose lifetime is captured by the return type `StructWithLifetime<'a>`"
                )
            )
            .with_failure_message(|| format!("Unexpected error: {err}"))?;

            Ok(())
        },
    )?;

    Ok(())
}

#[gtest]
fn test_format_item_non_null() {
    let test_src = r#"
            pub fn foo(ptr: std::ptr::NonNull<i32>) -> std::ptr::NonNull<i32> {
                ptr
            }
        "#;
    test_format_item(test_src, "foo", |result| {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        assert_cc_matches!(
            main_api.tokens,
            quote! {
                ::std::int32_t* crubit_nonnull foo(::std::int32_t* crubit_nonnull ptr);
            }
        );
        assert_cc_matches!(
            result.cc_details.tokens,
            quote! {
                namespace __crubit_internal {
                extern "C" ::std::int32_t* crubit_nonnull ...(::std::int32_t* crubit_nonnull);
                }
                inline ::std::int32_t* crubit_nonnull foo(::std::int32_t* crubit_nonnull ptr) {
                    return __crubit_internal::...(ptr);
                }
            }
        );
        assert_rs_matches!(
            result.rs_details.tokens,
            quote! {
                #[unsafe(no_mangle)]
                unsafe extern "C" fn ...(ptr: ::core::ptr::NonNull<i32>) -> ::core::ptr::NonNull<i32> {
                    unsafe { ::rust_out::foo(ptr) }
                }
            }
        );
    });
}

#[gtest]
fn test_format_item_non_null_c_void() {
    let test_src = r#"
            pub fn foo(ptr: std::ptr::NonNull<core::ffi::c_void>) -> std::ptr::NonNull<core::ffi::c_void> {
                ptr
            }
        "#;
    test_format_item(test_src, "foo", |result| {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        assert_cc_matches!(
            main_api.tokens,
            quote! {
                void* crubit_nonnull foo(void* crubit_nonnull ptr);
            }
        );
        assert_cc_matches!(
            result.cc_details.tokens,
            quote! {
                namespace __crubit_internal {
                extern "C" void* crubit_nonnull ...(void* crubit_nonnull);
                }
                inline void* crubit_nonnull foo(void* crubit_nonnull ptr) {
                    return __crubit_internal::...(ptr);
                }
            }
        );
        assert_rs_matches!(
            result.rs_details.tokens,
            quote! {
                #[unsafe(no_mangle)]
                unsafe extern "C" fn ...(ptr: ::core::ptr::NonNull<::core::ffi::c_void>) -> ::core::ptr::NonNull<::core::ffi::c_void> {
                    unsafe { ::rust_out::foo(ptr) }
                }
            }
        );
    });
}

#[gtest]
fn test_unmovable_type_with_unsatisfied_copy_where_bound_in_fn() {
    let test_src = r#"
        pub struct Unmovable<'a> {
            pub x: &'a i32,
        }

        impl<'a> Drop for Unmovable<'a> {
            fn drop(&mut self) {}
        }

        pub fn pass_unmovable<'a>(_x: Unmovable<'a>)
        where
            Unmovable<'a>: Copy,
        {}
    "#;
    test_format_item(test_src, "pass_unmovable", |result| {
        let result = result.unwrap().unwrap();
        assert_cc_matches!(
            result.main_api.tokens,
            quote! {
                void pass_unmovable(::rs::Movable<::rust_out::Unmovable> _x);
            }
        );
        assert_cc_matches!(
            result.cc_details.tokens,
            quote! {
                inline void pass_unmovable(::rs::Movable<::rust_out::Unmovable> _x) {
                    crubit::Slot<::rust_out::Unmovable> _x_slot;
                    ::std::move(_x).MoveToSlot(_x_slot);
                    return __crubit_internal::__crubit_thunk_pass_uunmovable_u_x00000027a(_x_slot.Get());
                }
            }
        );
    });
}

#[gtest]
fn test_unmovable_self_with_unsatisfied_copy_where_bound_in_method() {
    let test_src = r#"
        pub struct Unmovable<'a> {
            pub x: &'a i32,
        }

        impl<'a> Drop for Unmovable<'a> {
            fn drop(&mut self) {}
        }

        impl<'a> Unmovable<'a> {
            pub fn consume(self)
            where
                Self: Copy,
            {}
        }
    "#;
    test_format_item(test_src, "Unmovable", |result| {
        let result = result.unwrap().unwrap();
        assert_cc_matches!(
            result.main_api.tokens,
            quote! {
                struct ... Unmovable final {
                    ...
                    __COMMENT__ "Error generating bindings for associated function `Unmovable::<'a>::consume`: Can't pass `self` by value for an unmovable type without a move constructor."
                    ...
                };
            }
        );
    });
}

#[gtest]
fn test_legacy_tuple_thunk_multi_level_pointer_nullability() {
    let test_src = r#"
        pub fn swap_tuple(t: (i32, i64)) -> (i64, i32) {
            (t.1, t.0)
        }
    "#;
    test_format_item(test_src, "swap_tuple", |result| {
        let result = result.unwrap().unwrap();
        assert_cc_matches!(
            format_cc_includes(&result.cc_details.prereqs.includes),
            quote! {
                ...
                __HASH_TOKEN__ include <crubit/support/for/tests/annotations_internal.h>
                ...
            }
        );
        assert_cc_matches!(
            result.cc_details.tokens,
            quote! {
                namespace __crubit_internal {
                extern "C" void ...(
                    void* crubit_nonnull* crubit_nonnull,
                    void* crubit_nonnull* crubit_nonnull __ret_ptr);
                }
                ...
            }
        );
    });
}

#[gtest]
fn test_bridged_pointer_return_thunk_multi_level_nullability() -> googletest::Result<()> {
    let test_src = r#"
        #[doc = "CRUBIT_ANNOTATE: cpp_type=CppType*"]
        #[doc = "CRUBIT_ANNOTATE: include_path=cpp_ns/cpp_type.h"]
        #[doc = "CRUBIT_ANNOTATE: rust_to_cpp_converter=rust_struct_to_cpp_pointer"]
        #[doc = "CRUBIT_ANNOTATE: cpp_to_rust_converter=cpp_pointer_to_rust_struct"]
        pub struct BridgedPtr {
            pub ptr: *const core::ffi::c_void,
        }

        #[doc = "CRUBIT_ANNOTATE: cpp_type=CppStruct"]
        #[doc = "CRUBIT_ANNOTATE: include_path=cpp_ns/cpp_type.h"]
        #[doc = "CRUBIT_ANNOTATE: rust_to_cpp_converter=rust_to_cpp_struct"]
        #[doc = "CRUBIT_ANNOTATE: cpp_to_rust_converter=cpp_to_rust_struct"]
        pub struct BridgedStruct {
            pub x: i32,
        }

        pub fn roundtrip_ptr(p: BridgedPtr) -> BridgedPtr { p }
        pub fn roundtrip_struct(s: BridgedStruct) -> BridgedStruct { s }
    "#;
    test_format_item(test_src, "roundtrip_ptr", |result| {
        let result = result.unwrap().unwrap();
        assert_cc_matches!(
            format_cc_includes(&result.cc_details.prereqs.includes),
            quote! {
                ...
                __HASH_TOKEN__ include <crubit/support/for/tests/annotations_internal.h>
                ...
            }
        );
        assert_cc_matches!(
            result.cc_details.tokens,
            quote! {
                namespace __crubit_internal {
                extern "C" void ...(CppType* ..., CppType* ...* crubit_nonnull __ret_ptr);
                }
                ...
            }
        );
    });
    test_format_item(test_src, "roundtrip_struct", |result| -> googletest::Result<()> {
        let result = result.unwrap().unwrap();
        let includes = format_cc_includes(&result.cc_details.prereqs.includes).to_string();
        verify_that!(includes, not(contains_substring("annotations_internal")))
            .with_failure_message(|| format!("includes: {includes}"))?;
        assert_cc_matches!(
            result.cc_details.tokens,
            quote! {
                namespace __crubit_internal {
                extern "C" void ...(CppStruct*, CppStruct* __ret_ptr);
                }
                ...
            }
        );

        Ok(())
    })?;

    Ok(())
}

#[gtest]
fn test_by_pointer_cpp_layout_equivalent_pointer_thunk_multi_level_nullability() {
    // `#[repr(transparent)]` `cpp_layout_equivalent` pointer types that are non-movable (forcing
    // `!is_c_abi_compatible_by_value` and `::rs::Movable<CppType*>` unwrapping via
    // `TypeLocation::Other`) or wrapped in `cc_std::std::Nullable<Ptr>` are passed and returned
    // `ByPointer` across the `extern "C"` thunk boundary (`CppType**`), requiring `crubit_nonnull`
    // on both the parameter pointer and `__ret_ptr`.
    let test_src = r#"
        pub mod cc_std {
            pub mod std {
                pub unsafe trait SupportsNullable {}
                unsafe impl SupportsNullable for crate::MovablePtr {}

                #[doc = "CRUBIT_ANNOTATE: cpp_type={Ptr} crubit_nullable"]
                #[doc = "CRUBIT_ANNOTATE: include_path=<crubit/support/annotations_internal.h>"]
                #[doc = "CRUBIT_ANNOTATE: cpp_move_constructible="]
                #[repr(transparent)]
                pub struct Nullable<Ptr>(pub Ptr);
            }
        }

        #[doc = "CRUBIT_ANNOTATE: cpp_type=CppType*"]
        #[doc = "CRUBIT_ANNOTATE: include_path=cpp_ns/cpp_type.h"]
        #[derive(Clone, Copy)]
        #[repr(transparent)]
        pub struct MovablePtr(*mut core::ffi::c_void);

        #[doc = "CRUBIT_ANNOTATE: cpp_type=CppType*"]
        #[doc = "CRUBIT_ANNOTATE: include_path=cpp_ns/cpp_type.h"]
        #[repr(transparent)]
        pub struct NonMovableByPtr(*mut core::ffi::c_void);
        impl Drop for NonMovableByPtr {
            fn drop(&mut self) {}
        }

        pub fn roundtrip_nullable(
            p: cc_std::std::Nullable<MovablePtr>,
        ) -> cc_std::std::Nullable<MovablePtr> {
            p
        }
        pub fn roundtrip_non_movable(p: NonMovableByPtr) -> NonMovableByPtr { p }
    "#;
    for fn_name in ["roundtrip_nullable", "roundtrip_non_movable"] {
        test_format_item(test_src, fn_name, |result| {
            let result = result.unwrap().unwrap();
            assert_cc_matches!(
                format_cc_includes(&result.cc_details.prereqs.includes),
                quote! {
                    ...
                    __HASH_TOKEN__ include <crubit/support/for/tests/annotations_internal.h>
                    ...
                }
            );
            assert_cc_matches!(
                result.cc_details.tokens,
                quote! {
                    namespace __crubit_internal {
                    extern "C" void ...(
                        CppType* ...* crubit_nonnull,
                        CppType* ...* crubit_nonnull __ret_ptr);
                    }
                    ...
                }
            );
        });
    }
}
