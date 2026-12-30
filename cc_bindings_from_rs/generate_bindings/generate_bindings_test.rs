// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#![feature(rustc_private)]

extern crate rustc_middle;
extern crate rustc_span;

use code_gen_utils::NamespaceQualifier;
use generate_bindings::format_namespace_bound_cc_tokens;
use googletest::matchers::{contains_substring, not};
use googletest::{
    expect_eq, expect_that, gtest, verify_eq, verify_false, verify_that, verify_true,
    GoogleTestSupport as _,
};
use proc_macro2::{Ident, TokenStream, TokenTree};
use quote::quote;
use run_compiler_test_support::{find_def_id_by_name, run_compiler_for_testing};
use rustc_span::symbol::Symbol;
use test_helpers::{
    bindings_db_for_tests, bindings_db_for_tests_with_features,
    bindings_db_for_tests_with_ignore_symbols_from_files, test_format_item,
    test_format_item_with_features, test_generated_bindings,
    test_generated_bindings_with_namespace,
};

use token_stream_matchers::{
    assert_cc_matches, assert_cc_not_matches, assert_rs_matches, assert_rs_not_matches,
};
use token_stream_printer::cc_tokens_to_formatted_string_for_tests;

/// This test covers only a single example of a function that should get a
/// C++ binding. The test focuses on verification that the output from
/// `generate_function` gets propagated all the way to
/// `GenerateBindings::new`. Additional coverage of how functions are
/// formatted is provided by `test_format_item_..._fn_...` tests (which
/// work at the `generate_function` level).
#[gtest]
fn test_generated_bindings_fn_no_mangle_extern_c() {
    let test_src = r#"
            #[unsafe(no_mangle)]
            pub extern "C" fn public_function() {
                println!("foo");
            }
        "#;
    test_generated_bindings(test_src, |bindings| {
        let bindings = bindings.unwrap();
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                extern "C" void public_function();
            }
        );

        // No Rust thunks should be generated in this test scenario.
        assert_rs_not_matches!(bindings.cc_api_impl, quote! { public_function });
    });
}

/// Tests that `toposort` is used to reorder item bindings.
#[gtest]
fn test_generated_bindings_prereq_defs_field_deps_require_reordering() {
    let test_src = r#"
            #![allow(dead_code)]

            // In the generated bindings `Outer` needs to come *after* `Inner`.
            pub struct Outer(pub Inner);
            pub struct Inner(pub bool);
        "#;
    test_generated_bindings(test_src, |bindings| {
        let bindings = bindings.unwrap();
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                namespace rust_out {
                ...
                    struct CRUBIT_INTERNAL_RUST_TYPE(...) [[clang::trivial_abi]] Inner final {
                      ... bool __field0{}; ...
                    };
                ...
                    struct CRUBIT_INTERNAL_RUST_TYPE(...) [[clang::trivial_abi]] Outer final {
                      ... ::rust_out::Inner __field0{}; ...
                    };
                ...
                }  // namespace rust_out
            }
        );
    });
}

/// Tests that item bindings have a stable order.
//  Because the source location of both calls to the proc macro are the same,
//  "span" will be the same, which means that without a stable sort for items
//  where the span is equivalent, the output will be non-deterministic.
#[gtest]
fn test_generated_bindings_have_stable_order() {
    fn idents_in_stream(stream: TokenStream, idents: &mut Vec<Ident>) {
        for tree in stream {
            match tree {
                TokenTree::Group(group) => idents_in_stream(group.stream(), idents),
                TokenTree::Ident(ident) => idents.push(ident),
                TokenTree::Punct(_) | TokenTree::Literal(_) => {}
            }
        }
    }

    /// Returns the index in `idents` of `{name} final`.
    #[track_caller]
    fn get_final_decl_position(idents: &[Ident], name: &str, debug_string: &str) -> usize {
        let Some((i, _ident)) = idents.iter().enumerate().find(|(i, ident)| {
            *ident == name && idents.get(i + 1).map(|next| next == "final").unwrap_or(false)
        }) else {
            panic!("`{name} final` declaration not found in input:\n{debug_string}")
        };
        i
    }

    let test_src = r#"
            #![allow(dead_code)]

            macro_rules! make_struct {
            ($ty: ty, $name:ident) => {
            pub struct $name {
                value: $ty
                }
            }
            }

            make_struct!(i32, HelloF32);
            make_struct!(f32, HelloI32);
        "#;

    const NUM_ITERATIONS: u8 = 5;
    // Check that the ordering of `HelloI32` and `HelloF32` is consistent across
    // all iterations.
    let mut i32_was_first: Option<bool> = None;
    for _ in 0..NUM_ITERATIONS {
        test_generated_bindings(test_src, |bindings| {
            let bindings = bindings.unwrap();
            let cc_api: TokenStream = bindings.cc_api;
            let cc_api_debug_string =
                cc_tokens_to_formatted_string_for_tests(cc_api.clone()).unwrap();

            let mut idents = Vec::new();
            idents_in_stream(cc_api, &mut idents);

            let i32_decl_position =
                get_final_decl_position(&idents, "HelloI32", &cc_api_debug_string);
            let f32_decl_position =
                get_final_decl_position(&idents, "HelloF32", &cc_api_debug_string);
            let i32_is_first = i32_decl_position < f32_decl_position;
            if let Some(i32_was_first) = i32_was_first {
                if i32_is_first != i32_was_first {
                    panic!("`HelloI32` declaration ordering is inconsistent.");
                }
            } else {
                i32_was_first = Some(i32_is_first);
            }
        });
    }
}

/// Tests that a forward declaration is present when it is required to
/// preserve the original source order.  In this test the
/// `CcPrerequisites::fwd_decls` dependency comes from a pointer parameter.
#[gtest]
fn test_generated_bindings_prereq_fwd_decls_for_ptr_param() {
    let test_src = r#"
            #![allow(dead_code, non_snake_case)]

            // To preserve original API order we need to forward declare S.
            pub fn F(_: *const S) {}
            pub struct S(bool);
        "#;
    test_generated_bindings(test_src, |bindings| {
        let bindings = bindings.unwrap();
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                namespace rust_out {
                    ...
                    // Verifying the presence of this forward declaration
                    // it the essence of this test.  The order of the items
                    // below also matters.
                    struct S;
                    ...
                    void F(::rust_out::S const* crubit_nullable __param_0);
                    ...
                    struct CRUBIT_INTERNAL_RUST_TYPE(...) alignas(...) [[clang::trivial_abi]] S final { ... }
                    ...
                    inline void F(::rust_out::S const* crubit_nullable __param_0) { ... }
                    ...
                }  // namespace rust_out
            }
        );
    });
}

/// Tests that a forward declaration is present when it is required to
/// preserve the original source order.  In this test the
/// `CcPrerequisites::fwd_decls` dependency comes from a
/// function declaration that has a parameter that takes a struct by value.
#[gtest]
fn test_generated_bindings_prereq_fwd_decls_for_cpp_fn_decl() {
    let test_src = r#"
            #[unsafe(no_mangle)]
            pub extern "C" fn F(s: S) -> bool { s.0 }

            #[repr(C)]
            pub struct S(bool);
        "#;

    test_generated_bindings(test_src, |bindings| {
        let bindings = bindings.unwrap();
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                namespace rust_out {
                    ...
                    // Verifying the presence of this forward declaration
                    // is the essence of this test.  The order also matters:
                    // 1. The fwd decl of `S` should come first,
                    // 2. Declaration of `f` and definition of `S` should come next
                    //    (in their original order - `f` first and then `S`).
                    struct S;
                    ...
                    // `CcPrerequisites` of `f` declaration below (the main api of `f`) should
                    // include `S` as a `fwd_decls` edge, rather than as a `defs` edge.
                    bool F(::rust_out::S s);
                    ...
                    struct CRUBIT_INTERNAL_RUST_TYPE(...) alignas(...) [[clang::trivial_abi]] S final { ... }
                    ...
                }  // namespace rust_out
            }
        );
    });
}

/// This test verifies that a forward declaration for a given ADT is only
/// emitted once (and not once for every API item that requires the
/// forward declaration as a prerequisite).
#[gtest]
fn test_generated_bindings_prereq_fwd_decls_no_duplication() {
    let test_src = r#"
            #![allow(dead_code, non_camel_case_types)]

            // All three functions below require a forward declaration of S.
            pub fn f1(_: *const s) {}
            pub fn f2(_: *const s) {}
            pub fn f3(_: *const s) {}

            pub struct s(bool);

            // This function also includes S in its CcPrerequisites::fwd_decls
            // (although here it is not required, because the definition of S
            // is already available above).
            pub fn f4(_: *const s) {}
        "#;
    test_generated_bindings(test_src, |bindings| {
        let bindings = bindings.unwrap().cc_api.to_string();

        // Only a single forward declaration is expected.
        expect_eq!(1, bindings.matches("struct s ;").count(), "bindings = {bindings}");
    });
}

#[gtest]
fn test_generated_bindings_prereq_fwd_decls_for_generic_struct() {
    let test_src = r#"
            #![allow(dead_code, non_camel_case_types)]

            pub fn f1(_: *const s<i32>) {}
            pub fn f2(_: *const s<i32>) {}

            pub struct s<T> {
                pub x: T,
            }
        "#;
    run_compiler_for_testing(test_src, |tcx| {
        let db = test_helpers::bindings_db_for_tests_with_features(
            tcx,
            crubit_feature::CrubitFeature::Supported | crubit_feature::CrubitFeature::Generics,
            /* with_kythe_annotations= */ false,
            None,
        );
        let bindings = generate_bindings::generate_bindings(&db).unwrap();
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                namespace rust_out {
                    ...
                    template <typename T>
                    struct s;
                    ...
                    void f1(::rust_out::s<::std::int32_t> const* crubit_nullable __param_0);
                    ...
                    void f2(::rust_out::s<::std::int32_t> const* crubit_nullable __param_0);
                    ...
                    template <typename T>
                    struct s {
                        static_assert(false, "This template can only be used via a specialization");
                    };
                    ...
                }
            }
        );
    });
}

/// This test verifies that forward declarations are emitted in a
/// deterministic order. The particular order doesn't matter _that_
/// much, but it definitely shouldn't change every time
/// `cc_bindings_from_rs` is invoked again.  The current order preserves
/// the original source order of the Rust API items.
#[gtest]
fn test_generated_bindings_prereq_fwd_decls_deterministic_order() {
    let test_src = r#"
            #![allow(dead_code)]

            // To try to mix things up, the bindings for the functions below
            // will *ask* for forward declarations in a different order:
            // * Different from the order in which the forward declarations
            //   are expected to be *emitted* (the original source order).
            // * Different from alphabetical order.
            pub fn f1(_: *const b::S3) {}
            pub fn f2(_: *const a::S2) {}
            pub fn f3(_: *const a::S1) {}

            pub mod a {
                pub struct S1(bool);
                pub struct S2(bool);
            }

            pub mod b {
                pub struct S3(bool);
            }
        "#;
    test_generated_bindings(test_src, |bindings| {
        let bindings = bindings.unwrap();
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                    ...
                    // Verifying that we get the same order in each test
                    // run is the essence of this test.
                    namespace rust_out::a { ...
                    struct CRUBIT_INTERNAL_RUST_TYPE(...) alignas(...) [[clang::trivial_abi]] S1 final { ... } ...
                    struct CRUBIT_INTERNAL_RUST_TYPE(...) alignas(...) [[clang::trivial_abi]] S2 final { ... } ...
                    } ...


                    namespace rust_out::b { ...
                    struct CRUBIT_INTERNAL_RUST_TYPE(...) alignas(...) [[clang::trivial_abi]] S3 final { ... } ...
                    } ...

                    namespace rust_out {
                    ...
                    void f1 ...
                    void f2 ...
                    void f3 ...
                    } ...
            }
        );
    });
}

/// This test verifies that a method declaration doesn't ask for a forward
/// declaration to the struct.
#[gtest]
fn test_generated_bindings_prereq_fwd_decls_not_needed_inside_struct_definition() {
    let test_src = r#"
            #![allow(dead_code)]

            pub struct S {
                // This shouldn't require a fwd decl of S.
                pub field: *const S,
            }

            impl S {
                // This shouldn't require a fwd decl of S.
                pub fn create() -> S { Self{ field: std::ptr::null() } }
            }
        "#;
    test_generated_bindings(test_src, |bindings| {
        let bindings = bindings.unwrap();
        assert_cc_not_matches!(bindings.cc_api, quote! { struct S; });
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                static ::rust_out::S create(); ...
                ::rust_out::S const* crubit_nullable field{}; ...
            }
        );
    });
}

#[gtest]
fn test_generated_bindings_module_basics() {
    let test_src = r#"
            pub mod some_module {
                pub fn some_func() {}
            }
        "#;
    test_generated_bindings(test_src, |bindings| {
        let bindings = bindings.unwrap();
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                ...
                namespace rust_out::some_module {
                    ...
                    inline void some_func() { ... }
                    ...
                }  // namespace rust_out::some_module
            }
        );
        assert_rs_matches!(
            bindings.cc_api_impl,
            quote! {
                #[unsafe(no_mangle)]
                unsafe extern "C"
                fn ...() -> () {
                    unsafe { ::rust_out::some_module::some_func() }
                }
            }
        );
    });
}

#[gtest]
fn test_generated_bindings_module_name_is_cpp_reserved_keyword() {
    let test_src = r#"
            pub mod reinterpret_cast {
                pub fn working_module_f1() {}
                pub fn working_module_f2() {}
            }
        "#;
    test_generated_bindings(test_src, |bindings| {
        let bindings = bindings.unwrap();

        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                ...
                namespace rust_out::reinterpret_cast_ {
                    ...
                    void working_module_f1();
                    ...
                    void working_module_f2();
                    ...
                }  // namespace rust_out::reinterpret_cast_
            }
        );
    });
}

/// `test_generated_bindings_non_pub_items` verifies that non-public items
/// are not present/propagated into the generated bindings.
#[gtest]
fn test_generated_bindings_non_pub_items() {
    let test_src = r#"
            #![allow(dead_code)]

            extern "C" fn private_function() {
                println!("foo");
            }

            struct PrivateStruct {
                x: i32,
                y: i32,
            }

            pub struct PublicStruct(i32);

            impl PublicStruct {
                fn private_method() {}
            }

            pub mod public_module {
                fn priv_func_in_pub_module() {}
            }

            mod private_module {
                pub fn pub_func_in_priv_module() { priv_func_in_priv_module() }
                fn priv_func_in_priv_module() {}
            }
        "#;
    test_generated_bindings(test_src, |bindings| {
        let bindings = bindings.unwrap();
        assert_cc_not_matches!(bindings.cc_api, quote! { private_function });
        assert_rs_not_matches!(bindings.cc_api_impl, quote! { private_function });
        assert_cc_not_matches!(bindings.cc_api, quote! { PrivateStruct });
        assert_rs_not_matches!(bindings.cc_api_impl, quote! { PrivateStruct });
        assert_cc_not_matches!(bindings.cc_api, quote! { private_method });
        assert_rs_not_matches!(bindings.cc_api_impl, quote! { private_method });
        assert_cc_not_matches!(bindings.cc_api, quote! { priv_func_in_priv_module });
        assert_rs_not_matches!(bindings.cc_api_impl, quote! { priv_func_in_priv_module });
        assert_cc_not_matches!(bindings.cc_api, quote! { priv_func_in_pub_module });
        assert_rs_not_matches!(bindings.cc_api_impl, quote! { priv_func_in_pub_module });
        assert_cc_not_matches!(bindings.cc_api, quote! { private_module });
        assert_rs_not_matches!(bindings.cc_api_impl, quote! { private_module });
        assert_cc_not_matches!(bindings.cc_api, quote! { pub_func_in_priv_module });
        assert_rs_not_matches!(bindings.cc_api_impl, quote! { pub_func_in_priv_module });
    });
}

#[gtest]
fn test_generated_bindings_top_level_items() {
    let test_src = "pub fn public_function() {}";
    test_generated_bindings(test_src, |bindings| {
        let bindings = bindings.unwrap();
        let expected_comment_txt =
            "Automatically @generated C++ bindings for the following Rust crate:\n\
             rust_out";
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                __COMMENT__ #expected_comment_txt
                ...
                __HASH_TOKEN__ pragma once
                ...
                __HASH_TOKEN__ pragma clang assume_nonnull begin
                namespace rust_out {
                    ...
                }
                __HASH_TOKEN__ pragma clang assume_nonnull end
                ...
            }
        );
        assert_cc_matches!(
            bindings.cc_api_impl,
            quote! {
                __COMMENT__ #expected_comment_txt
            }
        );
    })
}

#[gtest]
fn test_format_item_reexport_private_type() -> googletest::Result<()> {
    let test_src = r#"
        #![allow(dead_code)]
        mod test_mod {
            pub struct ReExportedStruct{
                pub field: i32
            }
            pub struct NotReExportedStruct{
                pub field: i32
            }
        }

        pub use test_mod::ReExportedStruct as Z;
        pub use test_mod::ReExportedStruct as X;
        pub use test_mod::ReExportedStruct as Y;
        #[allow(unused_imports)]
        use test_mod::ReExportedStruct as PrivateUse;
        "#;
    test_format_item(test_src, "NotReExportedStruct", |result| -> googletest::Result<()> {
        let result = result.unwrap();
        verify_true!(result.is_none())?;

        Ok(())
    })?;

    test_generated_bindings(test_src, |bindings| {
        let bindings = bindings.unwrap();
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                ...
                namespace rust_out {
                ...
                struct CRUBIT_INTERNAL_RUST_TYPE(":: rust_out :: X")
                [[clang::trivial_abi]] X final
                ...
                }
            }
        );

        assert_rs_matches!(
            bindings.cc_api_impl,
            quote! {
                const _: () = assert!(::core::mem::size_of::<::rust_out::X>() == 4);
            }
        );

        assert_rs_not_matches!(bindings.cc_api_impl, quote! { ::rust_out::Y });
        assert_rs_not_matches!(bindings.cc_api_impl, quote! { ::rust_out::Z });
    });

    Ok(())
}

#[gtest]
fn test_generic_adt_pub_use_preserves_doc_deprecated_and_kythe() {
    let test_src = r#"
        #![allow(deprecated)]
        pub mod submodule {
            /// Doc comment for SubGeneric.
            #[deprecated = "Use `NewGeneric` instead"]
            pub struct SubGeneric<T> {
                pub item: T,
            }
        }
        pub use submodule::SubGeneric;
        pub use submodule::SubGeneric as RenamedSubGeneric;
    "#;
    run_compiler_for_testing(test_src, |tcx| {
        let db = test_helpers::bindings_db_for_tests_with_features(
            tcx,
            crubit_feature::CrubitFeature::Supported | crubit_feature::CrubitFeature::Generics,
            /* with_kythe_annotations= */ true,
            None,
        );
        let bindings = generate_bindings::generate_bindings(&db).unwrap();
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                ...
                namespace rust_out {
                    __CAPTURE_TAG__ "<crubit_unittests.rs>" "181" "191"
                    __COMMENT__ " Doc comment for SubGeneric.\n\nGenerated from: <crubit_unittests.rs>;l=6"
                    template <typename T>
                    struct __CAPTURE_BEGIN__ RenamedSubGeneric __CAPTURE_END__ {
                        static_assert(false, "This template can only be used via a specialization");
                    };

                    __CAPTURE_TAG__ "<crubit_unittests.rs>" "181" "191"
                    __COMMENT__ " Doc comment for SubGeneric.\n\nGenerated from: <crubit_unittests.rs>;l=6"
                    template <typename T>
                    using __CAPTURE_BEGIN__ SubGeneric __CAPTURE_END__
                        [[deprecated("Use `NewGeneric` instead")]] =
                            ::rust_out::RenamedSubGeneric<T>;
                }
                ...
                namespace rust_out::submodule {
                    __CAPTURE_TAG__ "<crubit_unittests.rs>" "181" "191"
                    __COMMENT__ " Doc comment for SubGeneric.\n\nGenerated from: <crubit_unittests.rs>;l=6"
                    template <typename T>
                    using __CAPTURE_BEGIN__ SubGeneric __CAPTURE_END__
                        [[deprecated("Use `NewGeneric` instead")]] =
                            ::rust_out::RenamedSubGeneric<T>;
                }
                ...
            }
        );
    });
}

#[gtest]
fn test_generated_bindings_module_deprecated_no_args() {
    let test_src = r#"
            #[deprecated]
            pub mod some_module {
                pub fn some_function() {}
            }
        "#;
    test_generated_bindings(test_src, |bindings| {
        let bindings = bindings.unwrap();
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                ...
                    namespace [[deprecated]] some_module {
                        ...
                    }  // namespace some_module
                ...
            }
        );
    });
}

#[gtest]
fn test_generated_bindings_module_deprecated_with_message() {
    let test_src = r#"
            #[deprecated = "Use other_module instead"]
            pub mod some_module {
                pub fn some_function() {}
            }
        "#;
    test_generated_bindings(test_src, |bindings| {
        let bindings = bindings.unwrap();
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                ...
                    namespace
                    [[deprecated("Use other_module instead")]]
                    some_module {
                        ...
                    }  // namespace some_module
                ...
            }
        );
    });
}

#[gtest]
fn test_generated_bindings_module_deprecated_named_args() {
    let test_src = r#"
            #[deprecated(since = "3.14", note = "Use other_module instead")]
            pub mod some_module {
                pub fn some_function() {}
            }
        "#;
    test_generated_bindings(test_src, |bindings| {
        let bindings = bindings.unwrap();
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                ...
                    namespace
                    [[deprecated("Use other_module instead")]]
                    some_module {
                        ...
                    }  // namespace some_module
                ...
            }
        );
    });
}

#[gtest]
fn test_generated_bindings_top_level_reexport_from_deprecated_module() {
    let test_src = r#"
            #![allow(deprecated)]
            #[deprecated]
            pub mod dep_mod {
                pub struct S(pub i32);
            }
            pub use dep_mod::S;
        "#;
    test_generated_bindings(test_src, |bindings| {
        let bindings = bindings.unwrap();
        assert_cc_not_matches!(
            bindings.cc_api,
            quote! {
                namespace [[deprecated]] rust_out
            }
        );
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                namespace rust_out {
                    ...
                    struct CRUBIT_INTERNAL_RUST_TYPE(":: rust_out :: S") [[clang::trivial_abi]] S final {
                        ...
                    };
                    ...
                }  // namespace rust_out
                ...
                namespace rust_out {
                    namespace [[deprecated]] dep_mod {
                        using S CRUBIT_INTERNAL_RUST_TYPE(":: rust_out :: S") = ::rust_out::S;
                    }
                }  // namespace rust_out
            }
        );
    });
}

#[gtest]
fn test_generated_bindings_alias_namespace_deprecation_follows_enclosing_module() {
    let test_src = r#"
            #![allow(deprecated)]
            #[deprecated]
            pub mod dep_mod {
                pub struct DeprecatedModStruct(pub i32);
                pub use crate::TopLevelStruct as AliasedInDepMod;
            }
            pub struct TopLevelStruct(pub i32);
            pub mod outer {
                pub mod non_dep_mod {
                    pub use crate::dep_mod::DeprecatedModStruct;
                }
            }
        "#;
    test_generated_bindings(test_src, |bindings| {
        let bindings = bindings.unwrap();
        assert_cc_not_matches!(
            bindings.cc_api,
            quote! {
                namespace [[deprecated]] non_dep_mod
            }
        );
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                namespace rust_out::outer::non_dep_mod {
                    using DeprecatedModStruct CRUBIT_INTERNAL_RUST_TYPE(
                        ":: rust_out :: dep_mod :: DeprecatedModStruct") =
                        ::rust_out::dep_mod::DeprecatedModStruct;
                }
            }
        );
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                namespace rust_out {
                    namespace [[deprecated]] dep_mod {
                        ...
                        using AliasedInDepMod CRUBIT_INTERNAL_RUST_TYPE(
                            ":: rust_out :: TopLevelStruct") = ::rust_out::TopLevelStruct;
                    }
                }
            }
        );
    });
}

#[gtest]
fn test_format_bridged_type_pointer_like_errors() -> googletest::Result<()> {
    let test_src = r#"
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=const CppType*")]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: include_path=cpp_ns/cpp_type.h")]
            pub struct MissingReprTransparent {
                pub cpp_type: *const core::ffi::c_void,
            }

            #[unsafe(no_mangle)]
            pub fn with_missing_repr_transparent(_: MissingReprTransparent) {}

            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=const CppType*")]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: include_path=cpp_ns/cpp_type.h")]
            #[repr(transparent)]
            pub struct NotPointerLike {
                pub value: i32,
            }

            #[unsafe(no_mangle)]
            pub fn not_pointer_like(_: NotPointerLike) {}
    "#;

    test_format_item(
        test_src,
        "with_missing_repr_transparent",
        |result| -> googletest::Result<()> {
            let err = result.unwrap_err();
            verify_eq!(
                err,
                "Error handling parameter #0 of type `MissingReprTransparent`: Can't convert \
            MissingReprTransparent to a C++ pointer as it's not `repr(transparent)`"
            )?;

            Ok(())
        },
    )?;

    test_format_item(test_src, "not_pointer_like", |result| -> googletest::Result<()> {
        let err = result.unwrap_err();
        verify_eq!(
            err,
            "Error handling parameter #0 of type `NotPointerLike`: Can't convert \
            NotPointerLike to a C++ pointer as its layout is not pointer-like. To be \
            considered pointer-like it may only have one non-ZST field that needs to be a C \
            ABI compatible pointer."
        )?;

        Ok(())
    })?;

    Ok(())
}

#[gtest]
fn test_format_brided_type_deduplicate_extern_c_decls() -> googletest::Result<()> {
    let test_src = r#"
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=CppType*")]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: include_path=cpp_ns/cpp_type.h")]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: rust_to_cpp_converter=rust_struct_to_cpp_pointer")]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_to_rust_converter=cpp_pointer_to_rust_struct")]
            pub struct RustType1 {
                pub cpp_type: *const core::ffi::c_void,
            }

            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=CppType*")]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: include_path=cpp_ns/cpp_type.h")]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: rust_to_cpp_converter=rust_struct_to_cpp_pointer")]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_to_rust_converter=cpp_pointer_to_rust_struct")]
            pub struct RustType2 {
                pub cpp_type: *const core::ffi::c_void,
            }

            #[unsafe(no_mangle)]
            pub fn foo(_: RustType1, _: RustType2) { todo!() }
    "#;
    test_format_item(test_src, "foo", |result| -> googletest::Result<()> {
        let result = result.unwrap().unwrap();

        verify_eq!(result.rs_details.extern_c_decls.len(), 1)?;
        let extern_c_decl = result.rs_details.extern_c_decls.first().unwrap();
        verify_eq!(extern_c_decl.symbol, Symbol::intern("cpp_pointer_to_rust_struct"))?;
        assert_rs_matches!(
            extern_c_decl.decl,
            quote! {
                fn cpp_pointer_to_rust_struct(cpp_in: *const core::ffi::c_void,
                    rs_out: *mut core::ffi::c_void);
            }
        );

        Ok(())
    })?;

    Ok(())
}

#[gtest]
fn test_bridged_type_unsupported() -> googletest::Result<()> {
    let test_src = r#"
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=cpp_ns::CppType")]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: include_path=cpp_ns/cpp_type.h")]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: rust_to_cpp_converter=convert_rust_to_cpp_type")]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_to_rust_converter=convert_cpp_to_rust_type")]
            pub struct RustType {
                pub x: i32,
            }

            #[unsafe(no_mangle)]
            pub fn unsupported_thunk_arg(_: fn() -> RustType) {}

            #[unsafe(no_mangle)]
            pub fn unsupported_return_ref() -> &'static RustType { todo!(); }

            #[unsafe(no_mangle)]
            pub fn unsupported_return_ptr() -> *const RustType { todo!(); }

            #[unsafe(no_mangle)]
            pub fn unsupported_accept_ref<'a>(_: &'a RustType) {}

            #[unsafe(no_mangle)]
            pub fn unsupported_accept_ptr(_: *const RustType) {}
    "#;

    test_format_item(test_src, "unsupported_thunk_arg", |result| -> googletest::Result<()> {
        let err = result.unwrap_err();
        verify_eq!(
            err,
            "Error handling parameter #0 of type `fn() -> RustType`: Function pointers can't \
            have a thunk: Any calling convention other than `extern \"C\"` requires a thunk"
        )?;

        Ok(())
    })?;

    test_format_item(test_src, "unsupported_return_ref", |result| -> googletest::Result<()> {
        let err = result.unwrap_err();
        verify_eq!(err, "Error formatting function return type `&'static RustType`: Failed to format the referent of the reference type `&'static RustType`: crubit.rs/errors/bridge_compound_type: Non-bridgeable compound data types containing bridge types cannot receive bindings")?;

        Ok(())
    })?;

    test_format_item(test_src, "unsupported_return_ptr", |result| -> googletest::Result<()> {
        let err = result.unwrap_err();
        verify_eq!(err, "Error formatting function return type `*const RustType`: Failed to format the pointee of the pointer type `*const RustType`: crubit.rs/errors/bridge_compound_type: Non-bridgeable compound data types containing bridge types cannot receive bindings")?;

        Ok(())
    })?;

    test_format_item(test_src, "unsupported_accept_ref", |result| -> googletest::Result<()> {
        let err = result.unwrap_err();
        verify_eq!(err, "Error handling parameter #0 of type `&'a RustType`: Failed to format the referent of the reference type `&'a RustType`: crubit.rs/errors/bridge_compound_type: Non-bridgeable compound data types containing bridge types cannot receive bindings")?;

        Ok(())
    })?;

    test_format_item(test_src, "unsupported_accept_ptr", |result| -> googletest::Result<()> {
        let err = result.unwrap_err();
        verify_eq!(err, "Error handling parameter #0 of type `*const RustType`: Failed to format the pointee of the pointer type `*const RustType`: crubit.rs/errors/bridge_compound_type: Non-bridgeable compound data types containing bridge types cannot receive bindings")?;

        Ok(())
    })?;

    Ok(())
}

#[gtest]
fn test_format_item_slice() {
    let test_src = r#"
            pub fn foo(_a: *const [u32], _b: *const [u8], _c: *mut [i16], _d: *mut [bool]) { todo!() }
        "#;
    test_format_item(test_src, "foo", |result| {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        assert_cc_matches!(
            main_api.tokens,
            quote! {
              void
              foo(
                ::rs::SliceRef<const ::std::uint32_t> _a,
                ::rs::SliceRef<const ::std::uint8_t> _b,
                ::rs::SliceRef<::std::int16_t> _c,
                ::rs::SliceRef<bool> _d
              );
            }
        );
    });
}

#[gtest]
fn test_format_item_slice_of_const_pointers() {
    let test_src = r#"
            #![allow(dead_code)]
            use std::ffi::c_void;

            #[derive(Default)]
            pub struct PtrVec(Vec<*mut c_void>);

            impl PtrVec {
                pub fn new(contents: &[*const c_void]) -> Self {
                    Self(contents.into_iter().map(|p| *p as *mut c_void).collect())
                }
            }
        "#;
    test_format_item(test_src, "PtrVec", |result| {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        assert_cc_matches!(
            main_api.tokens,
            quote! {
                ...
                struct ... PtrVec final {
                    ...
                    public:
                      ...
                      static ::rust_out::PtrVec new_(
                          ::rs::SliceRef<const void* crubit_nullable const> contents
                      );
                    ...
                };
            }
        );
    });
}

#[gtest]
fn test_format_item_slice_of_mut_pointers() {
    let test_src = r#"
            #![allow(dead_code)]
            use std::ffi::c_void;

            pub fn to_vec(slice: &[*mut c_void]) -> Vec<*mut c_void> {
                slice.into()
            }
        "#;
    test_format_item(test_src, "to_vec", |result| {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        assert_cc_matches!(
            main_api.tokens,
            quote! {
                ::rs::Vec<void* crubit_nullable> to_vec(::rs::SliceRef<void* crubit_nullable const> slice);
            }
        );
    });
}

#[gtest]
fn test_format_item_static_method() {
    let test_src = r#"
            #![allow(dead_code)]

            /// No-op `f32` placeholder is used, because ZSTs are not supported
            /// (b/258259459).
            pub struct Math(f32);

            impl Math {
                pub fn add_i32(x: f32, y: f32) -> f32 {
                    x + y
                }
            }
        "#;
    test_format_item(test_src, "Math", |result| {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        assert_cc_matches!(
            main_api.tokens,
            quote! {
                ...
                struct ... Math final {
                    ...
                    public:
                      ...
                      static float add_i32(float x, float y);
                    ...
                };
            }
        );
        assert_cc_matches!(
            result.cc_details.tokens,
            quote! {
                namespace __crubit_internal {
                    extern "C" float ... (float, float);
                }
                inline float (Math::add_i32)(float x, float y) {
                  return __crubit_internal::...(x, y);
                }
            }
        );
        assert_rs_matches!(
            result.rs_details.tokens,
            quote! {
                #[unsafe(no_mangle)]
                unsafe extern "C" fn ...(x: f32, y: f32) -> f32 {
                    unsafe { ::rust_out::Math::add_i32(x, y) }
                }
            }
        );
    });
}

#[gtest]
fn test_format_item_static_method_with_generic_type_parameters() {
    let test_src = r#"
            #![allow(dead_code)]

            /// No-op `f32` placeholder is used, because ZSTs are not supported
            /// (b/258259459).
            pub struct SomeStruct(f32);

            impl SomeStruct {
                // To make this testcase distinct / non-overlapping wrt
                // test_format_item_static_method_with_generic_lifetime_parameters
                // `t` is taken by value below.
                pub fn generic_method<T: Clone>(t: T) -> T {
                    t.clone()
                }
            }
        "#;
    test_format_item(test_src, "SomeStruct", |result| {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        let unsupported_msg =
            "Error generating bindings for associated function `SomeStruct::generic_method`: \
                               No valid non-generic replacement for generic type param `T`";
        assert_cc_matches!(
            main_api.tokens,
            quote! {
                ...
                struct ... SomeStruct final {
                    ...
                    __COMMENT__ #unsupported_msg
                    ...
                };
                ...
            }
        );
        assert_cc_not_matches!(result.cc_details.tokens, quote! { SomeStruct::generic_method },);
        assert_rs_not_matches!(result.rs_details.tokens, quote! { generic_method },);
    });
}

#[gtest]
fn test_format_item_static_method_with_generic_lifetime_parameters_at_fn_level() {
    let test_src = r#"
            #![allow(dead_code)]

            /// No-op `f32` placeholder is used, because ZSTs are not supported
            /// (b/258259459).
            pub struct SomeStruct(f32);

            impl SomeStruct {
                pub fn fn_taking_reference<'a>(x: &'a i32) -> i32 { *x }
            }
        "#;
    test_format_item(test_src, "SomeStruct", |result| {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        assert_cc_matches!(
            main_api.tokens,
            quote! {
                ...
                struct ... SomeStruct final {
                    ...
                    static ::std::int32_t fn_taking_reference(
                        ::std::int32_t const* $a crubit_nonnull x);
                    ...
                };
                ...
            }
        );
        assert_cc_matches!(
            result.cc_details.tokens,
            quote! {
                namespace __crubit_internal {
                extern "C" ::std::int32_t ...(
                    ::std::int32_t const* $a crubit_nonnull);
                }
                inline ::std::int32_t (SomeStruct::fn_taking_reference)(
                    ::std::int32_t const* $a crubit_nonnull x) {
                  return __crubit_internal::...(x);
                }
            },
        );
        assert_rs_matches!(
            result.rs_details.tokens,
            quote! {
                #[unsafe(no_mangle)]
                unsafe extern "C" fn ...(x: &'static i32) -> i32 {
                    unsafe { ::rust_out::SomeStruct::fn_taking_reference(x) }
                }
            },
        );
    });
}

#[gtest]
fn test_format_item_static_method_with_generic_lifetime_parameters_at_impl_level() {
    let test_src = r#"
            #![allow(dead_code)]

            /// No-op `f32` placeholder is used, because ZSTs are not supported
            /// (b/258259459).
            pub struct SomeStruct(f32);

            impl<'a> SomeStruct {
                pub fn fn_taking_reference(x: &'a i32) -> i32 { *x }
            }
        "#;
    test_format_item(test_src, "SomeStruct", |result| {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        assert_cc_matches!(
            main_api.tokens,
            quote! {
                ...
                struct ... SomeStruct final {
                    ...
                    static ::std::int32_t fn_taking_reference(
                        ::std::int32_t const* $a crubit_nonnull x);
                    ...
                };
                ...
            }
        );
        assert_cc_matches!(result.cc_details.tokens, quote! { SomeStruct::fn_taking_reference },);
        assert_rs_matches!(result.rs_details.tokens, quote! { fn_taking_reference },);
    });
}

fn test_format_item_method_taking_self_by_value(test_src: &str) {
    test_format_item(test_src, "SomeStruct", |result| {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        assert_cc_matches!(
            main_api.tokens,
            quote! {
                ...
                struct ... SomeStruct final {
                    ...
                    float into_f32() &&;
                    ...
                };
                ...
            }
        );
        assert_cc_matches!(
            result.cc_details.tokens,
            quote! {
                namespace __crubit_internal {
                extern "C" float ...(::rust_out::SomeStruct*);
                }
                inline float (SomeStruct::into_f32)() && {
                  auto&& self = *this;
                  return __crubit_internal::...(&self);
                }
            },
        );
        assert_rs_matches!(
            result.rs_details.tokens,
            quote! {
                ...
                #[unsafe(no_mangle)]
                unsafe extern "C" fn ...(__self: *mut ::rust_out::SomeStruct) -> f32 {
                    unsafe {
                        let __self = __self.read();
                        ::rust_out::SomeStruct::into_f32(__self)
                    }
                }
                ...
            },
        );
    });
}

#[gtest]
fn test_format_item_method_taking_self_by_value_implicit_type() {
    let test_src = r#"
            pub struct SomeStruct(pub f32);

            impl SomeStruct {
                pub fn into_f32(self) -> f32 {
                    self.0
                }
            }
        "#;
    test_format_item_method_taking_self_by_value(test_src);
}

/// One difference from
/// `test_format_item_method_taking_self_by_value_implicit_type` is that
/// `fn_sig.decl.implicit_self` is `ImplicitSelfKind::None` here (vs
/// `ImplicitSelfKind::Imm` in the other test).
#[gtest]
fn test_format_item_method_taking_self_by_value_explicit_type() {
    let test_src = r#"
            pub struct SomeStruct(pub f32);

            impl SomeStruct {
                pub fn into_f32(self: SomeStruct) -> f32 {
                    self.0
                }
            }
        "#;
    test_format_item_method_taking_self_by_value(test_src);
}

#[gtest]
fn test_format_item_method_taking_copy_self_by_value() {
    let test_src = r#"
            #[derive(Clone, Copy)]
            pub struct SomeStruct(pub f32);

            impl SomeStruct {
                pub fn into_f32(self) -> f32 {
                    self.0
                }
            }
        "#;
    test_format_item(test_src, "SomeStruct", |result| {
        let result = result.unwrap().unwrap();
        assert_cc_matches!(
            result.main_api.tokens,
            quote! {
                ...
                struct ... SomeStruct final {
                    ...
                    float into_f32() const;
                    ...
                };
                ...
            }
        );
        assert_cc_matches!(
            result.cc_details.tokens,
            quote! {
                namespace __crubit_internal {
                extern "C" float ...(::rust_out::SomeStruct*);
                }
                inline float (SomeStruct::into_f32)() const {
                  auto& self = const_cast<::std::remove_cvref_t<decltype(*this)>&>(*this);
                  return __crubit_internal::...(&self);
                }
            },
        );
        assert_rs_matches!(
            result.rs_details.tokens,
            quote! {
                ...
                #[unsafe(no_mangle)]
                unsafe extern "C" fn ...(__self: *mut ::rust_out::SomeStruct) -> f32 {
                    unsafe {
                        let __self = __self.read();
                        ::rust_out::SomeStruct::into_f32(__self)
                    }
                }
                ...
            },
        );
    });
}

#[gtest]
fn test_by_pointer_ordinary_param_and_drop_self_use_by_ptr() {
    let test_src = r#"
            #[derive(Clone, Copy)]
            pub struct CopyStruct(pub f32);

            pub fn consume_copy_param(s: CopyStruct) -> f32 {
                s.0
            }

            #[derive(Default)]
            pub struct DropStruct(pub f32);
            impl Drop for DropStruct {
                fn drop(&mut self) {}
            }
            impl DropStruct {
                pub fn into_f32(self) -> f32 {
                    self.0
                }
            }
        "#;
    test_format_item(test_src, "consume_copy_param", |result| {
        let result = result.unwrap().unwrap();
        assert_rs_matches!(
            result.rs_details.tokens,
            quote! {
                #[unsafe(no_mangle)]
                unsafe extern "C" fn ...(s: __crubit::ByPtr<::rust_out::CopyStruct>) -> f32 {
                    unsafe {
                        let s = s.take();
                        ::rust_out::consume_copy_param(s)
                    }
                }
            },
        );
    });
    test_format_item(test_src, "DropStruct", |result| {
        let result = result.unwrap().unwrap();
        assert_rs_matches!(
            result.rs_details.tokens,
            quote! {
                ...
                #[unsafe(no_mangle)]
                unsafe extern "C" fn ...(__self: __crubit::ByPtr<::rust_out::DropStruct>) -> f32 {
                    unsafe {
                        let __self = __self.take();
                        ::rust_out::DropStruct::into_f32(__self)
                    }
                }
                ...
            },
        );
    });
}

fn test_format_item_method_taking_self_by_const_ref(test_src: &str) {
    test_format_item(test_src, "SomeStruct", |result| {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        assert_cc_matches!(
            main_api.tokens,
            quote! {
                ...
                struct ... SomeStruct final {
                    ...
                    float get_f32() const;
                    ...
                };
                ...
            }
        );
        assert_cc_matches!(
            result.cc_details.tokens,
            quote! {
                namespace __crubit_internal {
                extern "C" float ...(::rust_out::SomeStruct const&);
                }
                inline float (SomeStruct::get_f32)() const {
                  auto&& self = *this;
                  return __crubit_internal::...(self);
                }
            },
        );
        assert_rs_matches!(
            result.rs_details.tokens,
            quote! {
                #[unsafe(no_mangle)]
                unsafe extern "C" fn ...(__self: &'static ::rust_out::SomeStruct) -> f32 {
                    unsafe { ::rust_out::SomeStruct::get_f32(__self) }
                }
                ...
            },
        );
    });
}

#[gtest]
fn test_format_item_method_taking_self_by_const_ref_implicit_type() {
    let test_src = r#"
            pub struct SomeStruct(pub f32);

            impl SomeStruct {
                pub fn get_f32(&self) -> f32 {
                    self.0
                }
            }
        "#;
    test_format_item_method_taking_self_by_const_ref(test_src);
}

#[gtest]
fn test_format_item_method_taking_self_by_const_ref_explicit_type() {
    let test_src = r#"
            pub struct SomeStruct(pub f32);

            impl SomeStruct {
                pub fn get_f32(self: &SomeStruct) -> f32 {
                    self.0
                }
            }
        "#;
    test_format_item_method_taking_self_by_const_ref(test_src);
}

fn test_format_item_method_taking_self_by_mutable_ref(test_src: &str) {
    test_format_item(test_src, "SomeStruct", |result| {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        assert_cc_matches!(
            main_api.tokens,
            quote! {
                ...
                struct ... SomeStruct final {
                    ...
                    void set_f32(float new_value);
                    ...
                };
                ...
            }
        );
        assert_cc_matches!(
            result.cc_details.tokens,
            quote! {
                namespace __crubit_internal {
                extern "C" void ...(::rust_out::SomeStruct&, float);
                }
                inline void (SomeStruct::set_f32)(float new_value) {
                  auto&& self = *this;
                  return __crubit_internal::...(self, new_value);
                }
            },
        );
        assert_rs_matches!(
            result.rs_details.tokens,
            quote! {
                #[unsafe(no_mangle)]
                unsafe extern "C" fn ...(
                    __self: &'static mut ::rust_out::SomeStruct,
                    new_value: f32
                ) -> () {
                    unsafe { ::rust_out::SomeStruct::set_f32(__self, new_value) }
                }
                ...
            },
        );
    });
}

#[gtest]
fn test_format_item_method_taking_self_by_mutable_ref_implicit_type() {
    let test_src = r#"
            pub struct SomeStruct(pub f32);

            impl SomeStruct {
                pub fn set_f32(&mut self, new_value: f32) {
                    self.0 = new_value;
                }
            }
        "#;
    test_format_item_method_taking_self_by_mutable_ref(test_src);
}

#[gtest]
fn test_format_item_method_taking_self_by_mutable_ref_explicit_type() {
    let test_src = r#"
            pub struct SomeStruct(pub f32);

            impl SomeStruct {
                pub fn set_f32(self: &mut SomeStruct, new_value: f32) {
                    self.0 = new_value;
                }
            }
        "#;
    test_format_item_method_taking_self_by_mutable_ref(test_src);
}

#[gtest]
fn test_format_item_method_taking_self_by_arc() {
    let test_src = r#"
            use std::sync::Arc;

            pub struct SomeStruct(pub f32);

            impl SomeStruct {
                pub fn get_f32(self: Arc<Self>) -> f32 {
                    self.0
                }
            }
        "#;
    test_format_item(test_src, "SomeStruct", |result| {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        let unsupported_msg =
            "Error generating bindings for associated function `SomeStruct::get_f32`: \
                               Unsupported `self` type `std::sync::Arc<SomeStruct>`";
        assert_cc_matches!(
            main_api.tokens,
            quote! {
                ...
                struct ... SomeStruct final {
                    ...
                    __COMMENT__ #unsupported_msg
                    ...
                };
                ...
            }
        );
        assert_cc_not_matches!(result.cc_details.tokens, quote! { SomeStruct::get_f32 },);
        assert_rs_not_matches!(result.rs_details.tokens, quote! { get_f32 },);
    });
}

#[gtest]
fn test_format_item_method_taking_self_by_pinned_mut_ref() {
    let test_src = r#"
            use core::pin::Pin;

            pub struct SomeStruct(f32);

            impl SomeStruct {
                pub fn set_f32(mut self: Pin<&mut Self>, f: f32) {
                    self.0 = f;
                }
            }
        "#;
    test_format_item(test_src, "SomeStruct", |result| {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        let unsupported_msg =
            "Error generating bindings for associated function `SomeStruct::set_f32`: \
                               Unsupported `self` type `std::pin::Pin<&'__anon1 mut SomeStruct>`";
        assert_cc_matches!(
            main_api.tokens,
            quote! {
                ...
                struct ... SomeStruct final {
                    ...
                    __COMMENT__ #unsupported_msg
                    ...
                };
                ...
            }
        );
        assert_cc_not_matches!(result.cc_details.tokens, quote! { SomeStruct::set_f32 },);
        assert_rs_not_matches!(result.rs_details.tokens, quote! { set_f32 },);
    });
}

fn test_format_item_struct_with_custom_drop_and_no_default_and_clone(test_src: &str) {
    test_format_item(test_src, "TypeUnderTest", |result| {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        assert_cc_matches!(
            main_api.tokens,
            quote! {
                ...
                struct ... TypeUnderTest final {
                    ...
                    public:
                      ...
                      __COMMENT__ "Drop::drop"
                      ~TypeUnderTest();
                      ...
                      static ::rust_out::TypeUnderTest pass_by_value();
                      ...
                };
            }
        );

        // Implicit, but not `=default`-ed move constructor and move assignment
        // operator.
        assert_cc_not_matches!(main_api.tokens, quote! { TypeUnderTest(TypeUnderTest&&) });
        assert_cc_not_matches!(main_api.tokens, quote! { operator=(TypeUnderTest&&) });
        // No definition of a custom move constructor nor move assignment operator.
        assert_cc_not_matches!(result.cc_details.tokens, quote! { TypeUnderTest(TypeUnderTest&&) },);
        assert_cc_not_matches!(result.cc_details.tokens, quote! { operator=(TypeUnderTest&&) },);

        assert_cc_matches!(
            result.cc_details.tokens,
            quote! {
                namespace __crubit_internal {
                // `drop` thunk decl
                extern "C" void ...(::rust_out::TypeUnderTest&);
                }
                ...
                namespace __crubit_internal {  // `pass_by_value` thunk decl
                extern "C" void ...(::rust_out::TypeUnderTest* __ret_ptr);
                }
                inline ::rust_out::TypeUnderTest (TypeUnderTest::pass_by_value)() {
                    return ::crubit::ReturnVia<
                        __crubit_internal::__crubit_thunk_pass_uby_uvalue
                    >();
                }
                ...
            }
        );
        assert_rs_matches!(
            result.rs_details.tokens,
            quote! {
                ...
                #[unsafe(no_mangle)]
                extern "C" fn ...(__self: *mut ::rust_out::TypeUnderTest) {
                    unsafe { ::core::ptr::drop_in_place(__self) };
                }
                ...
                #[unsafe(no_mangle)]
                unsafe extern "C" fn ...(
                    __ret_ptr: __crubit::Return<::rust_out::TypeUnderTest>
                ) -> () {
                    unsafe {
                        __ret_ptr.write(::rust_out::TypeUnderTest::pass_by_value());
                    }
                }
                ...
            }
        );
    });
}

#[gtest]
fn test_format_item_struct_with_custom_drop_impl_and_no_default_and_clone() {
    let test_src = r#"
            #[derive(Clone)]
            pub struct TypeUnderTest {
                pub x: i32,
                pub y: i32,
            }

            impl Drop for TypeUnderTest {
                fn drop(&mut self) {}
            }

            impl TypeUnderTest {
                pub fn pass_by_value() -> Self { unimplemented!() }
            }
        "#;
    test_format_item_struct_with_custom_drop_and_no_default_and_clone(test_src);
}

#[gtest]
fn test_format_item_struct_with_custom_drop_glue_and_no_default_and_clone() {
    let test_src = r#"
            #![allow(dead_code)]

            // `i32` is present to avoid hitting the ZST checks related to (b/258259459)
            #[derive(Clone)]
            struct StructWithCustomDropImpl(i32);

            impl Drop for StructWithCustomDropImpl {
                fn drop(&mut self) {
                    println!("dropping!");
                }
            }

            #[derive(Clone)]
            pub struct TypeUnderTest {
                field: StructWithCustomDropImpl,
            }

            impl TypeUnderTest {
                pub fn pass_by_value() -> Self { unimplemented!() }
            }
        "#;
    test_format_item_struct_with_custom_drop_and_no_default_and_clone(test_src);
}

#[gtest]
fn test_format_item_source_loc_macro_rules() {
    let test_src = r#"
        #![allow(dead_code)]

        macro_rules! some_tuple_struct_macro_for_testing_source_loc {
            () => {
                /// Some doc on SomeTupleStructMacroForTesingSourceLoc.
                pub struct SomeTupleStructMacroForTesingSourceLoc(i32);
            };
        }

        some_tuple_struct_macro_for_testing_source_loc!();
    "#;
    test_format_item(test_src, "SomeTupleStructMacroForTesingSourceLoc", |result| {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        let source_loc_comment = " Some doc on SomeTupleStructMacroForTesingSourceLoc.";
        assert_cc_matches!(
            main_api.tokens,
            quote! {
                __COMMENT__ #source_loc_comment
                struct ... SomeTupleStructMacroForTesingSourceLoc final {
                    ...
                }
                ...
            },
        );
    });
}

#[gtest]
fn test_format_item_source_loc_with_no_doc_comment() {
    let test_src = r#"
        #![allow(dead_code)]

        pub struct SomeTupleStructWithNoDocComment(i32);
    "#;
    test_format_item(test_src, "SomeTupleStructWithNoDocComment", |result| {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        assert_cc_matches!(
            main_api.tokens,
            quote! {
                struct ... SomeTupleStructWithNoDocComment final {
                    ...
                }
                ...
            },
        );
    });
}

#[gtest]
fn test_format_item_unsupported_static_value() -> googletest::Result<()> {
    let test_src = r#"
            #[unsafe(no_mangle)]
            pub static STATIC_VALUE: i32 = 42;
        "#;
    test_format_item(test_src, "STATIC_VALUE", |result| -> googletest::Result<()> {
        let err = result.unwrap_err();
        verify_eq!(err, "Unsupported rustc_hir::hir::DefKind: Static { safety: Safe, mutability: Not, nested: false }")?;

        Ok(())
    })?;

    Ok(())
}

#[gtest]
fn test_generate_bindings_use_list_items() {
    let test_src = r#"
        pub mod test_mod {
            pub struct X{
                pub field: i32
            }
            pub struct Y{
                pub field: i32
            }
        }

        pub use test_mod::{X, Y};
        "#;

    test_generated_bindings(test_src, |bindings| {
        let bindings = bindings.unwrap();
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                ...
                namespace rust_out {
                ...
                struct CRUBIT_INTERNAL_RUST_TYPE(":: rust_out :: X")
                    [[clang::trivial_abi]] X final {
                    ...
                };

                ...
                struct CRUBIT_INTERNAL_RUST_TYPE(":: rust_out :: Y")
                    [[clang::trivial_abi]] Y final {
                    ...
                };
                ...
                }
                ...
                namespace rust_out::test_mod {

                using X CRUBIT_INTERNAL_RUST_TYPE(":: rust_out :: X") =
                    ::rust_out::X;

                }  // namespace rust_out::test_mod

                ...

                namespace rust_out::test_mod {

                using Y CRUBIT_INTERNAL_RUST_TYPE(":: rust_out :: Y") =
                    ::rust_out::Y;

                }  // namespace rust_out::test_mod

                ...
            }
        );
    });
}

#[gtest]
fn test_generate_bindings_use_glob() {
    let test_src = r#"
        pub mod test_mod {
            pub struct X{
                pub field: i32
            }
            pub struct Y{
                pub field: i32
            }
        }

        pub use test_mod::*;
        "#;

    test_generated_bindings(test_src, |bindings| {
        let bindings = bindings.unwrap();
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                ...
                namespace rust_out {
                ...
                struct CRUBIT_INTERNAL_RUST_TYPE(":: rust_out :: X")
                    [[clang::trivial_abi]] X final {
                    ...
                };

                ...
                struct CRUBIT_INTERNAL_RUST_TYPE(":: rust_out :: Y")
                    [[clang::trivial_abi]] Y final {
                    ...
                };
                ...
                }

                ...

                namespace rust_out::test_mod {
                ...
                using X CRUBIT_INTERNAL_RUST_TYPE (":: rust_out :: X") = ::rust_out::X;
                ...
                }  // namespace rust_out::test_mod
                ...

                namespace rust_out::test_mod {
                ...
                using Y CRUBIT_INTERNAL_RUST_TYPE (":: rust_out :: Y") = ::rust_out::Y;
                ...
                }  // namespace rust_out::test_mod
                ...
            }
        );
    });
}

#[gtest]
fn test_generate_bindings_use_const_collides_with_type_alias() {
    let test_src = r#"
        #![allow(non_camel_case_types)]

        pub mod m_src {
            pub const FOO: i32 = 1;
        }
        pub mod m_dst {
            // In Rust, types and constants occupy separate namespaces, so this is allowed.
            // In C++, a type **alias** (`using FOO = ...`) and a constant
            // cannot share a name in the same namespace, so both `FOO`s will
            // collide unless Crubit avoids the collision.
            //
            // Side-note: Contrast this with a different scenario where a
            // **type** like `struct FOO` (rather than a type alias) can
            // co-exist with a constant named `FOO`, as in
            // `test_generate_bindings_use_const_shadows_struct`.
            pub type FOO = i32;
            pub use super::m_src::FOO;
        }
    "#;

    test_generated_bindings(test_src, |bindings| {
        let bindings = bindings.unwrap();
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                namespace rust_out::m_dst {
                    ...
                    using FOO_ CRUBIT_INTERNAL_RUST_TYPE(":: rust_out :: m_dst :: FOO") = ::std::int32_t;
                    ...
                }
            }
        );
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                namespace rust_out::m_dst {
                    ...
                    using ::rust_out::m_src::FOO;
                    ...
                }
            }
        );
    });
}

#[gtest]
fn test_generate_bindings_use_const_collides_with_module() {
    let test_src = r#"
        #![allow(non_upper_case_globals)]

        pub mod m_src {
            pub const sub: i32 = 1;
        }
        pub mod m_dst {
            // In Rust modules and constants occupy separate namespaces, so this is allowed.
            // In C++, both `sub`s will collide, unless Crubit takes care to avoid the collision.
            pub mod sub {
                pub fn bar() -> i32 {
                    2
                }
            }
            pub use super::m_src::sub;
        }
    "#;

    test_generated_bindings(test_src, |bindings| {
        let bindings = bindings.unwrap();
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                namespace rust_out::m_dst::sub_ {
                    ...
                    ::std::int32_t bar();
                    ...
                }
            }
        );
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                namespace rust_out::m_dst {
                    ...
                    using ::rust_out::m_src::sub;
                    ...
                }
            }
        );
    });
}

#[gtest]
fn test_generate_bindings_use_const_shadows_struct() {
    let test_src = r#"
        #![allow(non_camel_case_types)]

        pub mod m_src {
            pub const FOO: i32 = 1;
        }
        pub mod m_dst {
            // In Rust types and constants occupy separate namespaces, so this is allowed.
            // In C++, a constant and a `struct` with the same name do not cause a redeclaration
            // error, but the constant shadows `struct FOO` for ordinary name lookup (i.e.
            // `FOO` refers to the constant, and `struct FOO` can be used to refer to the struct).
            pub struct FOO {
                pub x: i32,
            }
            pub use super::m_src::FOO;
        }
    "#;

    test_generated_bindings(test_src, |bindings| {
        let bindings = bindings.unwrap();
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                namespace rust_out::m_dst {
                    ...
                    struct CRUBIT_INTERNAL_RUST_TYPE(":: rust_out :: m_dst :: FOO")
                        [[clang::trivial_abi]] FOO final {
                        ...
                        ::std::int32_t x{};
                        ...
                    };
                    ...
                }
            }
        );
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                namespace rust_out::m_dst {
                    ...
                    using ::rust_out::m_src::FOO;
                    ...
                }
            }
        );
    });
}

#[gtest]
fn test_generate_bindings_use_const_glob_to_crate_root() {
    let test_src = r#"
        pub mod sub {
            pub const C: i32 = 1;
        }
        pub use sub::*;
    "#;

    test_generated_bindings(test_src, |bindings| {
        let bindings = bindings.unwrap();
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                namespace rust_out {
                    ...
                    static constexpr ::std::int32_t C = INT32_C(1);
                    ...
                }
            }
        );
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                namespace rust_out::sub {
                    ...
                    using ::rust_out::C;
                    ...
                }
            }
        );
    });
}

#[gtest]
fn test_generate_bindings_use_const_glob_and_rename() {
    let test_src = r#"
        pub mod src {
            pub const X: i32 = 2;
        }
        pub mod dst {
            pub use super::src::*;
        }
        pub mod renamed {
            pub use super::src::X as Y;
        }
    "#;

    test_generated_bindings(test_src, |bindings| {
        let bindings = bindings.unwrap();
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                namespace rust_out::src {
                    ...
                    static constexpr ::std::int32_t X = INT32_C(2);
                    ...
                }
            }
        );
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                namespace rust_out::dst {
                    ...
                    using ::rust_out::src::X;
                    ...
                }
            }
        );
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                namespace rust_out::renamed {
                    ...
                    constexpr auto Y = ::rust_out::src::X;
                    ...
                }
            }
        );
    });
}

#[gtest]
fn test_generate_bindings_use_const_cpp_keyword() {
    let test_src = r#"
        #![allow(non_upper_case_globals)]

        pub mod kw {
            pub const r#class: i32 = 3;
        }
        pub use kw::*;
    "#;

    test_generated_bindings(test_src, |bindings| {
        let bindings = bindings.unwrap();
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                namespace rust_out {
                    ...
                    static constexpr ::std::int32_t class_ = INT32_C(3);
                    ...
                }
            }
        );
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                namespace rust_out::kw {
                    ...
                    using ::rust_out::class_;
                    ...
                }
            }
        );
    });
}

#[gtest]
fn test_generate_bindings_use_const_unsupported() {
    let test_src = r#"
        pub mod bad {
            pub const UNIT: () = ();
        }
        pub mod bad_reexport {
            pub use super::bad::UNIT;
        }
    "#;

    test_generated_bindings(test_src, |bindings| {
        let bindings = bindings.unwrap();
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                namespace rust_out::bad {
                    __COMMENT__ "Error generating bindings for constant `bad::UNIT`: const of type `()` cannot be generated as zero-sized consts are not supported in C++."
                }
            }
        );
        assert_cc_not_matches!(bindings.cc_api, quote! { bad_reexport });
    });
}

#[gtest]
fn test_generate_bindings_use_glob_of_do_not_bind_fn() {
    // `rs_bindings_from_cc` marks the free functions that it generates for C++ methods as
    // `do_not_bind`. Re-exporting them must not generate anything in C++, not even an
    // "unsupported" comment.
    let test_src = r#"
        pub mod test_mod {
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
            pub fn hidden_fn() {}

            pub fn visible_fn() {}
        }

        pub use test_mod::*;
        "#;

    test_generated_bindings(test_src, |bindings| {
        let bindings = bindings.unwrap();
        assert_cc_matches!(bindings.cc_api, quote! { visible_fn });
        assert_cc_not_matches!(bindings.cc_api, quote! { hidden_fn });
        verify_that!(bindings.cc_api.to_string(), not(contains_substring("hidden_fn")))
            .with_failure_message(|| {
                format!("Unexpected mention of `hidden_fn` in:\n{}", bindings.cc_api)
            })
            .and_log_failure();
    });
}

#[gtest]
fn test_generate_bindings_use_external_crate_exports_header() {
    let test_src = r#"
        pub use std::string::String;

        pub fn takes_string(_s: String) {}
        "#;

    test_generated_bindings(test_src, |bindings| {
        let bindings = bindings.unwrap();
        let cc_api = cc_tokens_to_formatted_string_for_tests(bindings.cc_api).unwrap();
        verify_that!(
            cc_api,
            contains_substring(
                "#include \"fake_bindings_for_unittests/alloc_cc_api.h\"  // IWYU pragma: export\n"
            )
        )
        .with_failure_message(|| {
            format!("Expected exported include for alloc_cc_api.h in:\n{cc_api}")
        })
        .and_log_failure();
        verify_that!(
            cc_api,
            not(contains_substring("#include \"fake_bindings_for_unittests/alloc_cc_api.h\"\n"))
        )
        .with_failure_message(|| {
            format!(
                "Expected non-exported include for alloc_cc_api.h to be deduplicated in:\n{cc_api}"
            )
        })
        .and_log_failure();
    });
}

#[gtest]
fn test_format_item_type_alias() -> googletest::Result<()> {
    let test_src = r#"
            pub type TypeAlias = i32;
        "#;
    test_format_item(test_src, "TypeAlias", |result| -> googletest::Result<()> {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        verify_false!(main_api.prereqs.is_empty())?;
        assert_cc_matches!(
            main_api.tokens,
            quote! {
                using TypeAlias CRUBIT_INTERNAL_RUST_TYPE(":: rust_out :: TypeAlias") = ::std::int32_t;
            }
        );

        Ok(())
    })?;

    Ok(())
}

#[gtest]
fn test_format_item_type_alias_with_kythe_annotations() -> googletest::Result<()> {
    let test_src = r#"
            pub type TypeAlias = i32;
        "#;
    test_format_item_with_features(
        test_src,
        "TypeAlias",
        crubit_feature::CrubitFeature::Supported,
        /* with_kythe_annotations= */ true,
        |result| -> googletest::Result<()> {
            let result = result.unwrap().unwrap();
            let main_api = &result.main_api;
            verify_false!(main_api.prereqs.is_empty())?;
            assert_cc_matches!(
                main_api.tokens,
                quote! {
                    __CAPTURE_TAG__ "<crubit_unittests.rs>" "22" "31"
                    __COMMENT__ "Generated from: <crubit_unittests.rs>;l=2"
                    using __CAPTURE_BEGIN__ TypeAlias __CAPTURE_END__
                    CRUBIT_INTERNAL_RUST_TYPE(":: rust_out :: TypeAlias") = ::std::int32_t;
                }
            );

            Ok(())
        },
    )?;

    Ok(())
}

#[gtest]
fn test_format_item_type_alias_should_give_underlying_type() -> googletest::Result<()> {
    let test_src = r#"
            pub type TypeAlias1 = i32;
            pub type TypeAlias2 = TypeAlias1;
        "#;
    test_format_item(test_src, "TypeAlias2", |result| -> googletest::Result<()> {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        verify_false!(main_api.prereqs.is_empty())?;
        assert_cc_matches!(
            main_api.tokens,
            quote! {
                using TypeAlias2 CRUBIT_INTERNAL_RUST_TYPE(":: rust_out :: TypeAlias2") = ::std::int32_t;
            }
        );

        Ok(())
    })?;

    Ok(())
}

#[gtest]
fn test_generated_bindings_type_alias_explicit_cpp_name_avoids_collision() {
    let test_src = r#"
        #[doc="CRUBIT_ANNOTATE: cpp_name=CustomAlias"]
        pub type SameName = i32;

        #[allow(non_snake_case)]
        pub fn SameName(x: SameName) -> SameName {
            x
        }
    "#;
    test_generated_bindings(test_src, |bindings| {
        let bindings = bindings.unwrap();
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                using CustomAlias CRUBIT_INTERNAL_RUST_TYPE(":: rust_out :: SameName") = ::std::int32_t;
            }
        );
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                ::std::int32_t SameName(::std::int32_t x);
            }
        );
    });
}

#[gtest]
fn test_format_item_type_alias_explicit_cpp_name_collision_errors() -> googletest::Result<()> {
    let test_src = r#"
        #[doc="CRUBIT_ANNOTATE: cpp_name=Taken"]
        pub type Alias = i32;

        #[allow(non_snake_case)]
        pub fn Taken() {}
    "#;
    test_format_item(test_src, "Alias", |result| -> googletest::Result<()> {
        let err = result.unwrap_err();
        verify_eq!(err, "Type alias `Alias` has explicit `cpp_name` `Taken` that collides with another item in the same scope")?;

        Ok(())
    })?;

    Ok(())
}

#[gtest]
fn test_generated_bindings_type_alias_does_not_rename_for_same_name_macro() {
    let test_src = r#"
        #[macro_export]
        macro_rules! same_name {
            () => {};
        }

        #[allow(non_camel_case_types)]
        pub type same_name = i32;
    "#;
    test_generated_bindings(test_src, |bindings| {
        let bindings = bindings.unwrap();
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                using same_name CRUBIT_INTERNAL_RUST_TYPE(":: rust_out :: same_name") = ::std::int32_t;
            }
        );
    });
}

#[gtest]
fn test_generated_bindings_reexported_type_alias_renames_on_collision_only_in_colliding_mod() {
    let test_src = r#"
        pub mod source_mod {
            pub type Shared = u16;
        }
        pub mod colliding_mod {
            pub use crate::source_mod::Shared;

            #[allow(non_snake_case)]
            pub fn Shared() -> Shared {
                7
            }
        }
    "#;
    test_generated_bindings(test_src, |bindings| {
        let bindings = bindings.unwrap();
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                namespace rust_out::source_mod {
                    using Shared CRUBIT_INTERNAL_RUST_TYPE(":: rust_out :: source_mod :: Shared") = ::std::uint16_t;
                }
            }
        );
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                namespace rust_out::colliding_mod {
                    ::std::uint16_t Shared();
                }
            }
        );
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                namespace rust_out::colliding_mod {
                    ...
                    using Shared_ CRUBIT_INTERNAL_RUST_TYPE(":: rust_out :: source_mod :: Shared") = ::std::uint16_t;
                }
            }
        );
    });
}

/// The Rust modules `unix` and `rs_unix` are both the C++ namespace `rs_unix`, so an alias in one
/// of them makes way for a function in the other.
#[gtest]
fn test_generated_bindings_type_alias_renames_on_collision_in_modules_with_one_cc_namespace() {
    let test_src = r#"
        pub mod unix {
            pub type Shared = u16;
            pub type OnlyInUnix = u16;
        }
        pub mod rs_unix {
            #[allow(non_snake_case)]
            pub fn Shared() {}
        }
    "#;
    test_generated_bindings(test_src, |bindings| {
        let bindings = bindings.unwrap();
        assert_cc_matches!(bindings.cc_api, quote! { void Shared(); });
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                using Shared_ CRUBIT_INTERNAL_RUST_TYPE(":: rust_out :: unix :: Shared") = ::std::uint16_t;
            }
        );
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                using OnlyInUnix CRUBIT_INTERNAL_RUST_TYPE(":: rust_out :: unix :: OnlyInUnix") = ::std::uint16_t;
            }
        );
    });
}

/// The Rust modules `r#struct` and `struct_` are both the C++ namespace `struct_`, so an alias
/// in one of them makes way for a function in the other.
#[gtest]
fn test_generated_bindings_type_alias_renames_on_collision_in_keyword_and_unkeyworded_modules() {
    let test_src = r#"
        pub mod r#struct {
            pub type Shared = u16;
        }
        pub mod struct_ {
            #[allow(non_snake_case)]
            pub fn Shared() {}
        }
    "#;
    test_generated_bindings(test_src, |bindings| {
        let bindings = bindings.unwrap();
        assert_cc_matches!(bindings.cc_api, quote! { void Shared(); });
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                using Shared_ CRUBIT_INTERNAL_RUST_TYPE(":: rust_out :: r#struct :: Shared") = ::std::uint16_t;
            }
        );
    });
}

#[gtest]
fn test_format_item_private_type_alias_wont_generate_bindings() -> googletest::Result<()> {
    let test_src = r#"
        #[allow(dead_code)]
        type TypeAlias = i32;
        "#;
    test_format_item(test_src, "TypeAlias", |result| -> googletest::Result<()> {
        let result = result.unwrap();
        verify_true!(result.is_none())?;

        Ok(())
    })?;

    Ok(())
}

#[gtest]
fn test_format_item_pub_type_alias_on_private_type_wont_generate_bindings() -> googletest::Result<()>
{
    let test_src = r#"
        #![allow(private_interfaces)]
        struct SomeStruct;
        pub type TypeAlias = SomeStruct;
        "#;
    test_format_item(test_src, "TypeAlias", |result| -> googletest::Result<()> {
        verify_true!(matches!(result, Ok(None)))?;

        Ok(())
    })?;

    Ok(())
}

#[gtest]
fn test_format_item_unsupported_generic_type_alias() -> googletest::Result<()> {
    let test_src = r#"
        pub type TypeAlias<T> = T;
        "#;
    test_format_item(test_src, "TypeAlias", |result| -> googletest::Result<()> {
        let err = result.unwrap_err();
        verify_eq!(err, "crubit.rs/errors/unsupported_type: Generic type parameter `T` is not supported without monomorphization")?;

        Ok(())
    })?;

    Ok(())
}

#[gtest]
fn test_format_item_unsupported_type_without_direct_existence() -> googletest::Result<()> {
    let test_src = r#"
        pub trait Evil {
            type Type;
        }

        const _ : () = {
            pub struct NamelessType;
            impl Evil for i64 {
                type Type = NamelessType;
            }
        };
        pub type EvilAlias = <i64 as Evil>::Type;
        "#;
    test_format_item(test_src, "EvilAlias", |result| -> googletest::Result<()> {
        verify_true!(matches!(result, Ok(None)))?;

        Ok(())
    })?;

    Ok(())
}

#[gtest]
fn test_format_item_type_alias_deprecated() -> googletest::Result<()> {
    let test_src = r#"
            #[deprecated = "Use `OtherTypeAlias` instead"]
            pub type TypeAlias = i32;
        "#;
    test_format_item(test_src, "TypeAlias", |result| -> googletest::Result<()> {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        verify_false!(main_api.prereqs.is_empty())?;
        assert_cc_matches!(
            main_api.tokens,
            quote! {
                using TypeAlias
                    CRUBIT_INTERNAL_RUST_TYPE(":: rust_out :: TypeAlias")
                    [[deprecated("Use `OtherTypeAlias` instead")]]
                    = ::std::int32_t;
            }
        );

        Ok(())
    })?;

    Ok(())
}

#[gtest]
fn test_format_item_generate_bindings_for_top_level_type_alias() -> googletest::Result<()> {
    let test_src = r#"
        #![feature(inherent_associated_types)]
        #![allow(incomplete_features)]
        #![allow(dead_code)]
        pub struct Evil {
            dumb: i32,
        }

        impl Evil {
            pub type Type = i64;
        }
        pub type EvilAlias = Evil::Type;
    "#;
    test_format_item(test_src, "Evil", |result| -> googletest::Result<()> {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        verify_false!(main_api.prereqs.is_empty())?;
        assert_cc_not_matches!(
            main_api.tokens,
            quote! {
                ::std::int64_t
            }
        );

        Ok(())
    })?;

    Ok(())
}

#[gtest]
fn test_generated_bindings_standard_macro_names_are_always_reserved() {
    let test_src = r#"
            pub mod stdin {
                pub fn errno() {}
            }
        "#;
    // Standard C macro names are reserved regardless of the crate's features.
    test_generated_bindings(test_src, |bindings| {
        let bindings = bindings.unwrap();
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                ...
                namespace rust_out::stdin_ {
                    ...
                    void errno_();
                    ...
                }  // namespace rust_out::stdin_
            }
        );
    });
}

#[gtest]
fn test_format_namespace_bound_cc_tokens() {
    run_compiler_for_testing("", |tcx| {
        let top_level = NamespaceQualifier::new::<&str>([], true);
        let m1 = NamespaceQualifier::new(["m1"], true);
        let m2 = NamespaceQualifier::new(["m2"], true);
        let input = [
            (None, top_level.clone(), quote! { void f0a(); }),
            (None, m1.clone(), quote! { void f1a(); }),
            (None, m1.clone(), quote! { void f1b(); }),
            (None, top_level.clone(), quote! { void f0b(); }),
            (None, top_level.clone(), quote! { void f0c(); }),
            (None, m2.clone(), quote! { void f2a(); }),
            (None, m1.clone(), quote! { void f1c(); }),
            (None, m1.clone(), quote! { void f1d(); }),
        ];
        assert_cc_matches!(
            format_namespace_bound_cc_tokens(input, tcx),
            quote! {
                void f0a();

                namespace m1 {
                void f1a();
                void f1b();
                }  // namespace m1

                void f0b();
                void f0c();

                namespace m2 {
                void f2a();
                }

                namespace m1 {
                void f1c();
                void f1d();
                }  // namespace m1
            },
        );
    });
}

#[gtest]
fn test_format_namespace_bound_cc_tokens_deprecated_empty_namespace() {
    run_compiler_for_testing("#[deprecated] pub mod dep_mod {}", |tcx| {
        let dep_mod_id = find_def_id_by_name(tcx, "dep_mod").to_def_id();
        let top_level = NamespaceQualifier::new::<&str>([], true);
        let input = [(Some(dep_mod_id), top_level, quote! { void f(); })];
        assert_cc_matches!(
            format_namespace_bound_cc_tokens(input, tcx),
            quote! {
                void f();
            },
        );
    });
}

#[gtest]
fn test_multiple_attributes() -> googletest::Result<()> {
    let test_src = r#"
    #[must_use = "Must use"]
    #[deprecated = "Deprecated"]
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
                [[nodiscard("Must use")]] [[deprecated("Deprecated")]] ::std::int32_t add(::std::int32_t x, ::std::int32_t y);
                    ...
            }
        );
        Ok(())
    })?;
    Ok(())
}

#[gtest]
fn test_trait_impl_for_std_iter_iterator_trait() {
    let test_src = r#"
            #![allow(unused)]

            pub struct MyStruct(i32);

            impl std::iter::Iterator for MyStruct {
                type Item = i32;
                fn next(&mut self) -> Option<Self::Item> {
                    todo!()
                }
            }
        "#;
    test_generated_bindings(test_src, |bindings| {
        let bindings = bindings.unwrap();

        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                template <>
                struct ::rs::impl<::rust_out::MyStruct, ::rs::core::iter::Iterator> {
                    static constexpr bool kIsImplemented = true;
                    ...
                    using Item CRUBIT_INTERNAL_RUST_TYPE(
                        "<MyStruct as :: core :: iter :: Iterator>::Item") = ::std::int32_t;
                    ...
                };
            }
        );

        // `next` bindings work now!
        assert_cc_matches!(bindings.cc_api, quote! { next ( ... ) },);
    });
}

#[gtest]
fn test_trait_impl_for_unpin_trait() {
    let test_src = r#"
            #![allow(unused)]

            pub struct MyStruct(i32);
            pub struct NonUnpinStruct(i32, std::marker::PhantomPinned);
        "#;
    test_generated_bindings(test_src, |bindings| {
        let bindings = bindings.unwrap();

        // `MyStruct` is Unpin, which defaults to `kIsImplemented = true` generally.
        // So we expect no specialization to be generated.
        assert_cc_not_matches!(
            bindings.cc_api,
            quote! {
                struct ::rs::impl<::rust_out::MyStruct, ::rs::core::marker::Unpin>
            }
        );

        // `NonUnpinStruct` is not Unpin, so it has `kIsImplemented = false` as a specialization.
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                template <>
                struct ::rs::impl<::rust_out::NonUnpinStruct, ::rs::core::marker::Unpin> {
                    static constexpr bool kIsImplemented = false;
                };
            }
        );
    });
}

#[gtest]
fn test_trait_impl_for_std_future_future_trait() {
    let test_src = r#"
            #![allow(unused)]

            pub struct MyStruct(i32);

            impl std::future::Future for MyStruct {
                type Output = i32;
                fn poll(
                    self: std::pin::Pin<&mut Self>,
                    cx: &mut std::task::Context<'_>,
                ) -> std::task::Poll<Self::Output> {
                    todo!()
                }
            }
        "#;
    test_generated_bindings(test_src, |bindings| {
        let bindings = bindings.unwrap();

        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                template <>
                struct ::rs::impl<::rust_out::MyStruct, ::rs::core::future::Future> {
                    static constexpr bool kIsImplemented = true;
                    ...
                    using Output CRUBIT_INTERNAL_RUST_TYPE(
                        "<MyStruct as :: core :: future :: Future>::Output") = ::std::int32_t;
                    ...
                };
            }
        );
    });
}
#[gtest]
fn test_const_generic_array() {
    let test_src = r#"
            pub type Arr<const N: usize> = [u8; N];
        "#;
    test_generated_bindings(test_src, |_| {
        // The test passes if there was no panic/crash.  Before cl/918701788, this input would have
        // panicked in `fn evaluate_const_as_u64` when generating `PartialEq` bindings:
        //
        // cc_bindings_from_rs/generate_bindings/format_type.rs:1341
        // Unable to get size from normalized type constant (N => N).
    });
}

#[gtest]
fn test_generate_bindings_c_stdlib_conflict_module() {
    let test_src = r#"
        pub mod remove {
            pub fn public_function() {}
        }
    "#;
    test_generated_bindings(test_src, |bindings| {
        let cc_api = &bindings.unwrap().cc_api;
        // `remove` is not top-level here (`rust_out::remove`), so it should NOT be renamed.
        assert_cc_matches!(
            cc_api,
            quote! {
                namespace rust_out::remove {
                    void public_function();
                    ...
                }
            }
        );
    });
}

#[gtest]
fn test_generate_bindings_c_stdlib_conflict_top_level() {
    let test_src = r#"
        pub fn public_function() {}
    "#;
    test_generated_bindings_with_namespace(test_src, "remove", |bindings| {
        let cc_api = &bindings.unwrap().cc_api;
        // `--crate-namespace=remove` is top-level, so it SHOULD be renamed to `rs_remove`.
        assert_cc_matches!(
            cc_api,
            quote! {
                namespace rs_remove {
                    void public_function();
                    ...
                }
            }
        );
        assert_cc_not_matches!(cc_api, quote! { namespace remove });
    });
}

#[gtest]
fn test_generate_bindings_c_stdlib_conflict_top_level_submod() {
    let test_src = r#"
        pub fn public_function() {}
    "#;
    test_generated_bindings_with_namespace(test_src, "my_crate::remove", |bindings| {
        let cc_api = &bindings.unwrap().cc_api;
        // `my_crate` is top-level (not colliding), `remove` is nested, so it stays
        // `my_crate::remove`.
        assert_cc_matches!(
            cc_api,
            quote! {
                namespace my_crate::remove {
                    void public_function();
                    ...
                }
            }
        );
    });
}

#[gtest]
fn test_trait_impl_for_mapped_cpp_type() {
    let test_src = r#"
            #![allow(unused)]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=::some_ns::SomeCppStruct")]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: include_path=some_ns/some_cpp_struct.h")]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: include_path=some_ns/another_header.h")]
            pub struct SomeCppStruct(i32);

            impl std::iter::Iterator for SomeCppStruct {
                type Item = i32;
                fn next(&mut self) -> Option<Self::Item> {
                    todo!()
                }
            }
        "#;
    test_generated_bindings(test_src, |bindings| {
        let bindings = bindings.unwrap();

        // Ensure the include path is present in the generated header.
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                ...
                __HASH_TOKEN__ include "some_ns/another_header.h"
                __HASH_TOKEN__ include "some_ns/some_cpp_struct.h"
                ...
                template <>
                struct ::rs::impl<::some_ns::SomeCppStruct, ::rs::core::iter::Iterator> {
                    ...
                };
                ...
            }
        );

        // Ensure no bogus forward declaration is emitted.
        expect_that!(bindings.cc_api.to_string(), not(contains_substring("struct SomeCppStruct;")));
    });
}

#[gtest]
fn test_trait_impl_for_generic_mapped_cpp_type_does_not_panic() {
    // Regression test for b/557521397: implementing a trait for a generic mapped C++ type
    // (such as `cc_std::std::shared_ptr<T>`) should be skipped rather than panicking in
    // `generate_function` with "Callers should filter out generics".
    let test_src = r#"
            #![allow(unused, non_camel_case_types)]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=std::shared_ptr")]
            pub struct shared_ptr<T>(std::marker::PhantomData<T>);

            pub struct RpcService(i32);

            pub trait IntoGrpcRpcService {
                fn into_grpc_rpc_service(self);
            }

            impl IntoGrpcRpcService for shared_ptr<RpcService> {
                fn into_grpc_rpc_service(self) {}
            }

            impl std::iter::Iterator for shared_ptr<RpcService> {
                type Item = i32;
                fn next(&mut self) -> Option<Self::Item> {
                    None
                }
            }
        "#;
    test_generated_bindings(test_src, |bindings| {
        let bindings = bindings.unwrap();
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                ...
                namespace rust_out {
                    ...
                    struct CRUBIT_INTERNAL_RUST_TYPE(...) alignas(4) [[clang::trivial_abi]] RpcService final {
                        ...
                    };
                    ...
                }
                ...
            }
        );
        expect_that!(bindings.cc_api.to_string(), not(contains_substring("::rs::impl")));
    });
}

#[gtest]
fn test_into_iterator_with_generic_into_iter_does_not_panic() {
    // Implementing `IntoIterator` with a concrete specialization of a generic iterator type
    // should gracefully report unsupported rather than panicking in `generate_function`.
    let test_src = r#"
            #![allow(unused)]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type = ::some_ns::GenericIter<{T}>")]
            pub struct GenericIter<T>(pub T);

            impl std::iter::Iterator for GenericIter<i32> {
                type Item = i32;
                fn next(&mut self) -> Option<Self::Item> {
                    None
                }
            }

            pub struct Container {
                pub x: i32,
            }

            impl std::iter::IntoIterator for Container {
                type Item = i32;
                type IntoIter = GenericIter<i32>;
                fn into_iter(self) -> Self::IntoIter {
                    GenericIter(self.x)
                }
            }
        "#;
    test_generated_bindings(test_src, |bindings| {
        let bindings = bindings.unwrap();
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                ...
                namespace rust_out {
                    ...
                    struct CRUBIT_INTERNAL_RUST_TYPE(...) [[clang::trivial_abi]] Container final {
                        ...
                    };
                    ...
                }
                ...
            }
        );
        expect_that!(bindings.cc_api.to_string(), not(contains_substring("::rs::impl")));
    });
}

#[gtest]
fn test_into_iterator_by_value_no_drop_uses_raw_ptr() {
    let test_src = r#"
            pub struct Iter {
                val: i32,
                done: bool,
            }

            impl std::iter::Iterator for Iter {
                type Item = i32;
                fn next(&mut self) -> Option<Self::Item> {
                    if self.done {
                        None
                    } else {
                        self.done = true;
                        Some(self.val)
                    }
                }
            }

            pub struct Container {
                pub x: i32,
            }

            impl std::iter::IntoIterator for Container {
                type Item = i32;
                type IntoIter = Iter;
                fn into_iter(self) -> Self::IntoIter {
                    Iter { val: self.x, done: false }
                }
            }
        "#;
    test_generated_bindings(test_src, |bindings| {
        let bindings = bindings.unwrap();
        assert_rs_matches!(
            bindings.cc_api_impl,
            quote! {
                ...
                #[unsafe(no_mangle)]
                unsafe extern "C" fn __crubit_thunk_IntoIterator_uinto_uiter_uContainer(
                    __self: *mut ::rust_out::Container,
                    __ret_ptr: __crubit::Return<::rust_out::Iter>
                ) -> () {
                    unsafe {
                        let __self = __self.read();
                        __ret_ptr.write(<::rust_out::Container as ::core::iter::IntoIterator>::into_iter(__self));
                    }
                }
                ...
                #[unsafe(no_mangle)]
                unsafe extern "C" fn __crubit_thunk_IntoIterator_uinto_uiter_uContainer(
                    __self: __crubit::ByPtr<::rust_out::Container>,
                    __ret_ptr: __crubit::Return<::rust_out::Iter>
                ) -> () {
                    unsafe {
                        let __self = __self.take();
                        __ret_ptr.write(<::rust_out::Container as ::core::iter::IntoIterator>::into_iter(__self));
                    }
                }
                ...
            }
        );
    });
}

#[gtest]
fn test_into_iterator_field_and_method_names_without_impl() {
    let test_src = r#"
            #![allow(unused)]
            pub struct StructWithFields {
                pub begin: i32,
                pub end: i32,
                pub into_iter: i32,
            }

            pub struct StructWithPrivateField {
                begin: i32,
            }

            pub enum EnumWithBeginField {
                Variant { begin: i32 },
            }

            pub struct StructWithMethods {
                pub x: i32,
            }

            impl StructWithMethods {
                pub fn begin(&self) -> i32 {
                    self.x
                }
                pub fn end(&self) -> i32 {
                    self.x
                }
                pub fn into_iter(self) -> i32 {
                    self.x
                }
            }
        "#;
    test_generated_bindings(test_src, |bindings| {
        let bindings = bindings.unwrap();
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                ...
                struct CRUBIT_INTERNAL_RUST_TYPE(":: rust_out :: StructWithFields")
                    [[clang::trivial_abi]] StructWithFields final {
                    ...
                    ::std::int32_t begin{};
                    ::std::int32_t end{};
                    ::std::int32_t into_iter{};
                    ...
                };
                ...
            }
        );
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                ...
                struct CRUBIT_INTERNAL_RUST_TYPE(":: rust_out :: StructWithPrivateField")
                    ... StructWithPrivateField final {
                    ...
                };
                ...
            }
        );
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                ...
                struct CRUBIT_INTERNAL_RUST_TYPE(":: rust_out :: EnumWithBeginField")
                    ... EnumWithBeginField final {
                    ...
                };
                ...
            }
        );
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                ...
                struct CRUBIT_INTERNAL_RUST_TYPE(":: rust_out :: StructWithMethods")
                    [[clang::trivial_abi]] StructWithMethods final {
                    ...
                    ::std::int32_t begin() const;
                    ::std::int32_t end() const;
                    ::std::int32_t into_iter() &&;
                    ...
                };
                ...
            }
        );
        expect_that!(
            bindings.cc_api.to_string(),
            not(contains_substring("Error generating bindings"))
        );
    });
}

#[gtest]
fn test_into_iterator_conflicting_field_reports_error() {
    let test_src = r#"
            pub struct Iter {
                pub val: i32,
            }

            impl std::iter::Iterator for Iter {
                type Item = i32;
                fn next(&mut self) -> Option<Self::Item> {
                    None
                }
            }

            pub struct IterWithBeginField {
                pub begin: i32,
            }

            impl std::iter::Iterator for IterWithBeginField {
                type Item = i32;
                fn next(&mut self) -> Option<Self::Item> {
                    None
                }
            }

            pub struct ContainerWithIntoIterField {
                pub into_iter: i32,
            }

            impl std::iter::IntoIterator for ContainerWithIntoIterField {
                type Item = i32;
                type IntoIter = Iter;
                fn into_iter(self) -> Self::IntoIter {
                    Iter { val: self.into_iter }
                }
            }

            pub struct RefContainerWithEndField {
                pub end: i32,
            }

            impl<'a> std::iter::IntoIterator for &'a RefContainerWithEndField {
                type Item = i32;
                type IntoIter = Iter;
                fn into_iter(self) -> Self::IntoIter {
                    Iter { val: self.end }
                }
            }

            pub struct MutRefContainerWithBeginField {
                pub begin: i32,
            }

            impl<'a> std::iter::IntoIterator for &'a mut MutRefContainerWithBeginField {
                type Item = i32;
                type IntoIter = Iter;
                fn into_iter(self) -> Self::IntoIter {
                    Iter { val: self.begin }
                }
            }
        "#;
    test_generated_bindings(test_src, |bindings| {
        let bindings = bindings.unwrap();
        for struct_name in [
            "IterWithBeginField",
            "ContainerWithIntoIterField",
            "RefContainerWithEndField",
            "MutRefContainerWithBeginField",
        ] {
            let ident = quote::format_ident!("{struct_name}");
            let expected_msg = format!(
                "Error generating bindings for struct `{struct_name}`: \
                 {struct_name} has a field named `begin`, `end`, or `into_iter`, \
                 which prevents binding methods for IntoIterator."
            );
            assert_cc_matches!(
                bindings.cc_api,
                quote! {
                    ...
                    struct CRUBIT_INTERNAL_RUST_TYPE(...) [[clang::trivial_abi]] #ident final {
                        ...
                        __COMMENT__ #expected_msg
                        ...
                    };
                    ...
                }
            );
        }
    });
}

#[gtest]
fn test_generic_mapped_cpp_type_with_derived_trait() {
    let test_src = r#"
            #![allow(unused)]
            #[derive(Debug, PartialEq, Eq)]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=::some_ns::SomeCppStruct<{T}>")]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: include_path=some_ns/some_cpp_struct.h")]
            pub struct SomeCppStruct<T>(i32, std::marker::PhantomData<T>);

            impl<T> std::iter::Iterator for SomeCppStruct<T> {
                type Item = i32;
                fn next(&mut self) -> Option<Self::Item> {
                    None
                }
            }

            pub fn make_it() -> SomeCppStruct<i32> {
                SomeCppStruct(42, std::marker::PhantomData)
            }
        "#;
    test_generated_bindings(test_src, |bindings| {
        let bindings = bindings.unwrap();
        let cc_api_str = bindings.cc_api.to_string();
        // Trait impl specializations (::rs::impl) should not be emitted for generic types.
        verify_that!(cc_api_str, not(contains_substring("rs_std :: impl")))
            .with_failure_message(|| format!("Unexpected trait impl specialization:\n{cc_api_str}"))
            .and_log_failure();
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                ...
                __HASH_TOKEN__ include "some_ns/some_cpp_struct.h"
                ...
                namespace rust_out {
                    ...
                    ::some_ns::SomeCppStruct<::std::int32_t> make_it();
                    ...
                }
                ...
            }
        );
    });
}

#[gtest]
fn test_generated_bindings_hash_trait() {
    let test_src = r#"
        #[derive(Hash)]
        pub struct Point {
            pub x: i32,
            pub y: i32,
        }
    "#;
    test_generated_bindings(test_src, |bindings| {
        let bindings = bindings.unwrap();
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                ...
                namespace rust_out {
                    ...
                    struct CRUBIT_INTERNAL_RUST_TYPE(...) [[clang::trivial_abi]] Point final {
                        ...
                        template <typename H>
                        friend H AbslHashValue(H h, const ::rust_out::Point& self);
                        ...
                    };
                    ...
                }
                ...
                namespace std {
                template <>
                struct hash<::rust_out::Point> {
                    ::std::size_t operator()(const ::rust_out::Point& self) const {
                        return static_cast<::std::size_t>(__crubit_internal::__crubit_thunk_Hash_uhash_uPoint(self));
                    }
                };
                }
                ...
                namespace rust_out {
                    ...
                    namespace __crubit_internal {
                        extern "C" ::std::uint64_t __crubit_thunk_Hash_uhash_uPoint(...);
                    }
                    template <typename H>
                    inline H AbslHashValue(H h, const ::rust_out::Point& self) {
                        return H::combine(::std::move(h), __crubit_internal::__crubit_thunk_Hash_uhash_uPoint(self));
                    }
                    ...
                }
            }
        );
    });
}

#[gtest]
fn test_const_simple_struct() {
    let test_src = r#"
        pub struct Point {
            pub x: i32,
            pub y: i32,
        }
        pub const ORIGIN: Point = Point { x: 1, y: 2 };
    "#;
    test_generated_bindings(test_src, |bindings| {
        let cc_api = &bindings.unwrap().cc_api;
        assert_cc_matches!(
            cc_api,
            quote! {
                static constexpr ::rust_out::Point ORIGIN =
                    ::rust_out::Point { .x = INT32_C(1), .y = INT32_C(2) };
            }
        );
    });
}

#[gtest]
fn test_const_tuple_struct() {
    let test_src = r#"
        pub struct TupleStruct(pub i32, pub u32);
        pub const MY_TUPLE: TupleStruct = TupleStruct(42, 70000);
    "#;
    test_generated_bindings(test_src, |bindings| {
        let cc_api = &bindings.unwrap().cc_api;
        assert_cc_matches!(
            cc_api,
            quote! {
                static constexpr ::rust_out::TupleStruct MY_TUPLE =
                    ::rust_out::TupleStruct { .__field0 = INT32_C(42), .__field1 = UINT32_C(70000) };
            }
        );
    });
}

#[gtest]
fn test_const_nested_struct() {
    let test_src = r#"
        pub struct Inner {
            pub a: i32,
        }
        pub struct Outer {
            pub inner: Inner,
            pub b: i32,
        }
        pub const NESTED: Outer = Outer {
            inner: Inner { a: 10 },
            b: 20,
        };
    "#;
    test_generated_bindings(test_src, |bindings| {
        let cc_api = &bindings.unwrap().cc_api;
        assert_cc_matches!(
            cc_api,
            quote! {
                static constexpr ::rust_out::Outer NESTED =
                    ::rust_out::Outer {
                        .inner = ::rust_out::Inner { .a = INT32_C(10) },
                        .b = INT32_C(20)
                    };
            }
        );
    });
}

#[gtest]
fn test_const_array() {
    let test_src = r#"
        pub const ARR: [i32; 3] = [1, 2, 3];
    "#;
    test_generated_bindings(test_src, |bindings| {
        let cc_api = &bindings.unwrap().cc_api;
        assert_cc_matches!(
            cc_api,
            quote! {
                static constexpr ::std::array<::std::int32_t, 3> ARR =
                    ::std::array<::std::int32_t, 3> { INT32_C(1), INT32_C(2), INT32_C(3) };
            }
        );
    });
}

#[gtest]
fn test_const_non_aggregate_struct_fails() {
    let test_src = r#"
        #[allow(dead_code)]
        pub struct NonAggregate {
            pub x: i32,
            y: i32,
        }
        impl NonAggregate {
            pub const fn new(x: i32, y: i32) -> Self {
                Self { x, y }
            }
        }
        pub const NON_AGG: NonAggregate = NonAggregate::new(1, 2);
    "#;
    test_generated_bindings(test_src, |bindings| {
        let cc_api = &bindings.unwrap().cc_api;
        assert_cc_not_matches!(
            cc_api,
            quote! { static constexpr ::rust_out::NonAggregate NON_AGG }
        );
    });
}

#[gtest]
fn test_const_transparent_cpp_layout_equivalent_scalar() {
    let test_src = r#"
        #[derive(Clone, Copy)]
        #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=::some_ns::Wrapper<{T}>")]
        #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: include_path=some_ns/wrapper.h")]
        #[repr(transparent)]
        pub struct Wrapper<T>(pub T);

        pub const U8: Wrapper<u8> = Wrapper(127);
        pub const BOOL: Wrapper<bool> = Wrapper(true);
        pub const F32: Wrapper<f32> = Wrapper(1.5);
        pub const F64: Wrapper<f64> = Wrapper(-2.5);
    "#;
    test_generated_bindings(test_src, |bindings| {
        let cc_api = &bindings.unwrap().cc_api;
        assert_cc_matches!(cc_api, quote! { __HASH_TOKEN__ include <bit> });
        assert_cc_matches!(
            cc_api,
            quote! {
                static constexpr ::some_ns::Wrapper<::std::uint8_t> U8 =
                    ::std::bit_cast<::some_ns::Wrapper<::std::uint8_t>>(
                        static_cast<::std::uint8_t>(127));
            }
        );
        assert_cc_matches!(
            cc_api,
            quote! {
                static constexpr ::some_ns::Wrapper<bool> BOOL =
                    ::std::bit_cast<::some_ns::Wrapper<bool>>(static_cast<bool>(true));
            }
        );
        assert_cc_matches!(
            cc_api,
            quote! {
                static constexpr ::some_ns::Wrapper<float> F32 =
                    ::std::bit_cast<::some_ns::Wrapper<float>>(static_cast<float>(1.5f));
            }
        );
        assert_cc_matches!(
            cc_api,
            quote! {
                static constexpr ::some_ns::Wrapper<double> F64 =
                    ::std::bit_cast<::some_ns::Wrapper<double>>(static_cast<double>(-2.5));
            }
        );
        assert_cc_matches!(
            cc_api,
            quote! {
                static_assert(
                    sizeof(::some_ns::Wrapper<double>) == 8
                        && alignof(::some_ns::Wrapper<double>) == 8,
                    "Verify that C++ layout-equivalent type has the same size and alignment as the Rust type");
            }
        );
    });
}

#[gtest]
fn test_const_nested_cpp_layout_equivalent_scalar() {
    let test_src = r#"
        #[derive(Clone, Copy, Default)]
        #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=::some_ns::Wrapper")]
        #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: include_path=some_ns/wrapper.h")]
        #[repr(transparent)]
        pub struct Wrapper(pub u16);

        pub struct Outer {
            pub inner: Wrapper,
            pub b: i32,
        }
        pub const NESTED: Outer = Outer { inner: Wrapper(3), b: 20 };
        pub const ARR: [Wrapper; 2] = [Wrapper(4), Wrapper(5)];
    "#;
    test_generated_bindings(test_src, |bindings| {
        let cc_api = &bindings.unwrap().cc_api;
        assert_cc_matches!(
            cc_api,
            quote! {
                static constexpr ::rust_out::Outer NESTED =
                    ::rust_out::Outer {
                        .inner = ::std::bit_cast<::some_ns::Wrapper>(
                            static_cast<::std::uint16_t>(3)),
                        .b = INT32_C(20)
                    };
            }
        );
        assert_cc_matches!(
            cc_api,
            quote! {
                static constexpr ::std::array<::some_ns::Wrapper, 2> ARR =
                    ::std::array<::some_ns::Wrapper, 2> {
                        ::std::bit_cast<::some_ns::Wrapper>(static_cast<::std::uint16_t>(4)),
                        ::std::bit_cast<::some_ns::Wrapper>(static_cast<::std::uint16_t>(5))
                    };
            }
        );
        // One check per const, even though `ARR` has two elements.
        expect_eq!(cc_api.to_string().matches("alignof (:: some_ns :: Wrapper) == 2").count(), 2);
    });
}

#[gtest]
fn test_const_unsupported_cpp_layout_equivalent_struct_fails() {
    let test_src = r#"
        #[derive(Clone, Copy)]
        #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=::some_ns::ReprC")]
        #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: include_path=some_ns/types.h")]
        #[repr(C)]
        pub struct ReprC(pub i32);
        pub const REPR_C: ReprC = ReprC(1);

        #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=::some_ns::NonCopy")]
        #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: include_path=some_ns/types.h")]
        #[repr(transparent)]
        pub struct NonCopy(pub i32);
        pub const NON_COPY: NonCopy = NonCopy(2);

        #[derive(Clone, Copy)]
        #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=::some_ns::NonScalar")]
        #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: include_path=some_ns/types.h")]
        #[repr(transparent)]
        pub struct NonScalar(pub [u8; 4]);
        pub const NON_SCALAR: NonScalar = NonScalar([1, 2, 3, 4]);

        #[derive(Clone, Copy)]
        #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=const int*")]
        #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: include_path=some_ns/types.h")]
        #[repr(transparent)]
        pub struct Pointer(pub *const i32);
        pub const POINTER: Pointer = Pointer(std::ptr::null());
    "#;
    test_generated_bindings(test_src, |bindings| {
        let cc_api = &bindings.unwrap().cc_api;
        assert_cc_not_matches!(cc_api, quote! { static constexpr ::some_ns::ReprC REPR_C });
        assert_cc_not_matches!(cc_api, quote! { static constexpr ::some_ns::NonCopy NON_COPY });
        assert_cc_not_matches!(cc_api, quote! { static constexpr ::some_ns::NonScalar NON_SCALAR });
        let cc_api_str = cc_api.to_string();
        for (name, reason) in [
            ("ReprC", "is not `#[repr(transparent)]`"),
            ("NonCopy", "is not `Copy`"),
            ("NonScalar", "does not wrap a bool, integer, or float"),
            ("Pointer", "maps to a C++ pointer type"),
        ] {
            let msg = cc_api_str
                .split("const of type `")
                .find(|msg| msg.split('`').next().is_some_and(|ty| ty.ends_with(name)))
                .unwrap_or_default();
            expect_that!(msg, contains_substring(reason), "for {name}");
        }
    });
}

#[gtest]
fn test_const_float() {
    let test_src = r#"
        pub const WHOLE_F32: f32 = 64.0;
        pub const LARGE_WHOLE_F32: f32 = 12583039.0;
        pub const SCI_F32: f32 = 1e-7;
        pub const NEG_ZERO_F32: f32 = -0.0;
        pub const INF_F32: f32 = f32::INFINITY;
        pub const NEG_INF_F32: f32 = f32::NEG_INFINITY;
        pub const NAN_F32: f32 = f32::NAN;
        pub const NEG_NAN_F32: f32 = -f32::NAN;
        pub const PAYLOAD_NAN_F32: f32 = f32::from_bits(0x7fc0_0042);
        pub const NEG_PAYLOAD_NAN_F32: f32 = f32::from_bits(0xffc0_0042);
        pub const MAX_PAYLOAD_NAN_F32: f32 = f32::from_bits(0x7fff_ffff);
        pub const SIGNALING_NAN_F32: f32 = f32::from_bits(0x7f80_0001);
        pub const NEG_SIGNALING_NAN_F32: f32 = f32::from_bits(0xff80_0001);
        pub const WHOLE_F64: f64 = 64.0;
        pub const INF_F64: f64 = f64::INFINITY;
        pub const NEG_INF_F64: f64 = f64::NEG_INFINITY;
        pub const NAN_F64: f64 = f64::NAN;
        pub const NEG_NAN_F64: f64 = -f64::NAN;
        pub const PAYLOAD_NAN_F64: f64 = f64::from_bits(0x7ff8_0000_0000_0042);
        pub const NEG_PAYLOAD_NAN_F64: f64 = f64::from_bits(0xfff8_0000_0000_0042);
        pub const MAX_PAYLOAD_NAN_F64: f64 = f64::from_bits(0x7fff_ffff_ffff_ffff);
        pub const SIGNALING_NAN_F64: f64 = f64::from_bits(0x7ff0_0000_0000_0001);
        pub const NEG_SIGNALING_NAN_F64: f64 = f64::from_bits(0xfff0_0000_0000_0001);
    "#;
    test_generated_bindings(test_src, |bindings| {
        let cc_api = &bindings.unwrap().cc_api;
        assert_cc_matches!(
            cc_api,
            quote! {
                static constexpr float WHOLE_F32 = 64.0f;
            }
        );
        assert_cc_matches!(
            cc_api,
            quote! {
                static constexpr float LARGE_WHOLE_F32 = 12583039.0f;
            }
        );
        assert_cc_matches!(
            cc_api,
            quote! {
                static constexpr float SCI_F32 = 1.00000001E-7f;
            }
        );
        assert_cc_matches!(
            cc_api,
            quote! {
                static constexpr float NEG_ZERO_F32 = -0.0f;
            }
        );
        assert_cc_matches!(
            cc_api,
            quote! {
                static constexpr float INF_F32 = __builtin_inff();
            }
        );
        assert_cc_matches!(
            cc_api,
            quote! {
                static constexpr float NEG_INF_F32 = -__builtin_inff();
            }
        );
        assert_cc_matches!(
            cc_api,
            quote! {
                static constexpr float NAN_F32 = __builtin_nanf("");
            }
        );
        assert_cc_matches!(
            cc_api,
            quote! {
                static constexpr float NEG_NAN_F32 = -__builtin_nanf("");
            }
        );
        assert_cc_matches!(
            cc_api,
            quote! {
                static constexpr float PAYLOAD_NAN_F32 = __builtin_nanf("0x42");
            }
        );
        assert_cc_matches!(
            cc_api,
            quote! {
                static constexpr float NEG_PAYLOAD_NAN_F32 = -__builtin_nanf("0x42");
            }
        );
        assert_cc_matches!(
            cc_api,
            quote! {
                static constexpr float MAX_PAYLOAD_NAN_F32 = __builtin_nanf("0x3fffff");
            }
        );
        assert_cc_matches!(
            cc_api,
            quote! {
                static constexpr float SIGNALING_NAN_F32 = __builtin_nansf("0x1");
            }
        );
        assert_cc_matches!(
            cc_api,
            quote! {
                static constexpr float NEG_SIGNALING_NAN_F32 = -__builtin_nansf("0x1");
            }
        );
        assert_cc_matches!(
            cc_api,
            quote! {
                static constexpr double WHOLE_F64 = 64.0;
            }
        );
        assert_cc_matches!(
            cc_api,
            quote! {
                static constexpr double INF_F64 = __builtin_inf();
            }
        );
        assert_cc_matches!(
            cc_api,
            quote! {
                static constexpr double NEG_INF_F64 = -__builtin_inf();
            }
        );
        assert_cc_matches!(
            cc_api,
            quote! {
                static constexpr double NAN_F64 = __builtin_nan("");
            }
        );
        assert_cc_matches!(
            cc_api,
            quote! {
                static constexpr double NEG_NAN_F64 = -__builtin_nan("");
            }
        );
        assert_cc_matches!(
            cc_api,
            quote! {
                static constexpr double PAYLOAD_NAN_F64 = __builtin_nan("0x42");
            }
        );
        assert_cc_matches!(
            cc_api,
            quote! {
                static constexpr double NEG_PAYLOAD_NAN_F64 = -__builtin_nan("0x42");
            }
        );
        assert_cc_matches!(
            cc_api,
            quote! {
                static constexpr double MAX_PAYLOAD_NAN_F64 = __builtin_nan("0x7ffffffffffff");
            }
        );
        assert_cc_matches!(
            cc_api,
            quote! {
                static constexpr double SIGNALING_NAN_F64 = __builtin_nans("0x1");
            }
        );
        assert_cc_matches!(
            cc_api,
            quote! {
                static constexpr double NEG_SIGNALING_NAN_F64 = -__builtin_nans("0x1");
            }
        );
    });
}

#[gtest]
fn test_unbindable_types_warning() -> googletest::Result<()> {
    let test_src = r#"
            pub struct SomeStruct {
                pub x: i32,
            }

            pub enum SomeEnum {
                A,
            }

            pub union SomeUnion {
                pub a: i32,
            }

            pub type SomeType = i32;

            pub fn some_fn() {}
    "#;
    run_compiler_for_testing(test_src, |tcx| -> googletest::Result<()> {
        let mut ignore_files = std::collections::HashSet::new();
        ignore_files.insert(std::path::PathBuf::from("<crubit_unittests.rs>"));
        let db = bindings_db_for_tests_with_ignore_symbols_from_files(tcx, ignore_files);
        let bindings = generate_bindings::generate_bindings(&db).unwrap();

        // Ignored types/symbols shouldn't receive C++ bindings.
        verify_that!(bindings.cc_api.to_string(), not(contains_substring("SomeStruct")))?;
        verify_that!(bindings.cc_api.to_string(), not(contains_substring("SomeEnum")))?;
        verify_that!(bindings.cc_api.to_string(), not(contains_substring("SomeUnion")))?;
        verify_that!(bindings.cc_api.to_string(), not(contains_substring("SomeType")))?;
        verify_that!(bindings.cc_api.to_string(), not(contains_substring("some_fn")))?;

        Ok(())
    })?;

    Ok(())
}

#[gtest]
fn test_ignore_symbols_from_files_as_param() -> googletest::Result<()> {
    let test_src = r#"
        pub struct IgnoredStruct {
            pub x: i32,
        }
        pub fn fn_with_ignored_param(_param: IgnoredStruct) {}
    "#;
    run_compiler_for_testing(test_src, |tcx| -> googletest::Result<()> {
        let mut ignore_files = std::collections::HashSet::new();
        ignore_files.insert(std::path::PathBuf::from("<crubit_unittests.rs>"));
        let db = bindings_db_for_tests_with_ignore_symbols_from_files(tcx, ignore_files);
        let bindings = generate_bindings::generate_bindings(&db).unwrap();

        verify_that!(bindings.cc_api.to_string(), not(contains_substring("IgnoredStruct")))?;
        verify_that!(
            bindings.cc_api.to_string(),
            not(contains_substring("fn_with_ignored_param"))
        )?;

        Ok(())
    })?;

    Ok(())
}

#[gtest]
fn test_should_receive_bindings_ignored_file() -> googletest::Result<()> {
    let test_src = r#"
        pub struct IgnoredStruct {
            pub x: i32,
        }
        pub struct NotIgnoredStruct {
            pub x: i32,
        }
    "#;
    run_compiler_for_testing(test_src, |tcx| -> googletest::Result<()> {
        let mut ignore_files = std::collections::HashSet::new();
        ignore_files.insert(std::path::PathBuf::from("<crubit_unittests.rs>"));
        let db = bindings_db_for_tests_with_ignore_symbols_from_files(tcx, ignore_files);

        let ignored_def_id = find_def_id_by_name(tcx, "IgnoredStruct");
        let err = generate_bindings::should_receive_bindings(&db, ignored_def_id.to_def_id())
            .unwrap_err();
        verify_that!(
            err.to_string(),
            contains_substring(
                "does not receive bindings because it is defined in an additional Rust source"
            )
        )?;

        let not_ignored_def_id = find_def_id_by_name(tcx, "NotIgnoredStruct");
        let empty_ignore_files = std::collections::HashSet::new();
        let db_empty =
            bindings_db_for_tests_with_ignore_symbols_from_files(tcx, empty_ignore_files);
        verify_true!(generate_bindings::should_receive_bindings(
            &db_empty,
            not_ignored_def_id.to_def_id()
        )
        .is_ok())?;

        Ok(())
    })?;

    Ok(())
}

#[gtest]
fn test_should_receive_bindings_do_not_bind() -> googletest::Result<()> {
    let test_src = r#"
        #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
        pub fn fn_do_not_bind() {}
        pub fn fn_allowed() {}
    "#;
    run_compiler_for_testing(test_src, |tcx| -> googletest::Result<()> {
        let db = bindings_db_for_tests(tcx);
        let def_id = find_def_id_by_name(tcx, "fn_do_not_bind");
        let err = generate_bindings::should_receive_bindings(&db, def_id.to_def_id()).unwrap_err();
        verify_that!(
            err.to_string(),
            contains_substring("does not receive bindings because it is marked `#[do_not_bind]`")
        )?;

        let allowed_def_id = find_def_id_by_name(tcx, "fn_allowed");
        verify_true!(
            generate_bindings::should_receive_bindings(&db, allowed_def_id.to_def_id()).is_ok()
        )?;

        Ok(())
    })?;

    Ok(())
}

#[gtest]
fn test_allow_unbindable_type_suppresses_warning() -> googletest::Result<()> {
    let test_src = r#"
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: allow_unbindable_type=")]
            pub struct SomeStruct {
                pub x: i32,
            }

            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: allow_unbindable_type=")]
            pub enum SomeEnum {
                A,
            }

            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: allow_unbindable_type=")]
            pub union SomeUnion {
                pub a: i32,
            }

            pub type SomeType = i32;
    "#;
    run_compiler_for_testing(test_src, |tcx| -> googletest::Result<()> {
        let mut ignore_files = std::collections::HashSet::new();
        ignore_files.insert(std::path::PathBuf::from("<crubit_unittests.rs>"));
        let db = bindings_db_for_tests_with_ignore_symbols_from_files(tcx, ignore_files);
        let bindings = generate_bindings::generate_bindings(&db).unwrap();

        verify_that!(bindings.cc_api.to_string(), not(contains_substring("SomeStruct")))?;
        verify_that!(bindings.cc_api.to_string(), not(contains_substring("SomeEnum")))?;
        verify_that!(bindings.cc_api.to_string(), not(contains_substring("SomeUnion")))?;
        verify_that!(bindings.cc_api.to_string(), not(contains_substring("SomeType")))?;

        Ok(())
    })?;

    Ok(())
}

#[gtest]
fn test_unbindable_types_warning_on_private_defs() -> googletest::Result<()> {
    let test_src = r#"
            #![allow(dead_code)]

            struct PrivateStruct {
                x: i32,
            }

            enum PrivateEnum {
                A,
            }

            union PrivateUnion {
                a: i32,
            }

            mod inner {
                struct NestedPrivateStruct {
                    y: i32,
                }

                #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: allow_unbindable_type=")]
                struct AnnotatedNestedPrivateStruct {
                    z: i32,
                }
            }
    "#;
    run_compiler_for_testing(test_src, |tcx| -> googletest::Result<()> {
        let mut ignore_files = std::collections::HashSet::new();
        ignore_files.insert(std::path::PathBuf::from("<crubit_unittests.rs>"));
        let db = bindings_db_for_tests_with_ignore_symbols_from_files(tcx, ignore_files);
        let bindings = generate_bindings::generate_bindings(&db).unwrap();

        verify_that!(bindings.cc_api.to_string(), not(contains_substring("PrivateStruct")))?;
        verify_that!(bindings.cc_api.to_string(), not(contains_substring("PrivateEnum")))?;
        verify_that!(bindings.cc_api.to_string(), not(contains_substring("PrivateUnion")))?;
        verify_that!(bindings.cc_api.to_string(), not(contains_substring("NestedPrivateStruct")))?;
        verify_that!(
            bindings.cc_api.to_string(),
            not(contains_substring("AnnotatedNestedPrivateStruct"))
        )?;

        Ok(())
    })?;

    Ok(())
}

#[gtest]
fn test_is_cpp_move_constructible() -> googletest::Result<()> {
    let test_src = r#"
        #![allow(dead_code)]

        pub struct PureRustMovable(pub i32);

        pub struct PureRustNonMovable {
            ptr: *mut i32,
        }
        impl Drop for PureRustNonMovable {
            fn drop(&mut self) {}
        }

        #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=CppMovable")]
        #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
        pub struct CppMovable {
            ptr: *mut i32,
        }
        impl Drop for CppMovable {
            fn drop(&mut self) {}
        }

        #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=CppNonMovable")]
        pub struct CppNonMovable {
            ptr: *mut i32,
        }
        impl Drop for CppNonMovable {
            fn drop(&mut self) {}
        }

        #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=absl::StatusOr<{T}>")]
        pub struct StatusOr<T> {
            data: std::mem::MaybeUninit<T>,
        }
        impl<T> Drop for StatusOr<T> {
            fn drop(&mut self) {}
        }

        pub type MovableTuple = (i32, CppMovable);
        pub type NonMovableTuple = (i32, CppNonMovable);
        pub type MovableOption = Option<PureRustNonMovable>;
        pub type NonMovableResult = Result<PureRustNonMovable, i32>;
        pub type MovableStatusOr = StatusOr<PureRustMovable>;
        pub type NonMovableStatusOr = StatusOr<PureRustNonMovable>;
    "#;
    run_compiler_for_testing(test_src, |tcx| -> googletest::Result<()> {
        let db = bindings_db_for_tests(tcx);
        let find_ty = |name: &str| {
            let local_def_id = find_def_id_by_name(tcx, name);
            tcx.type_of(local_def_id).instantiate_identity().skip_normalization()
        };

        // Primitives
        verify_true!(db.is_cpp_move_constructible(tcx.types.i32))?;
        verify_true!(db.is_cpp_move_constructible(tcx.types.bool))?;

        // Pure Rust struct with trivial drop (no drop glue)
        verify_true!(db.is_cpp_move_constructible(find_ty("PureRustMovable")))?;

        // Pure Rust struct with custom Drop and no Default/Clone
        verify_false!(db.is_cpp_move_constructible(find_ty("PureRustNonMovable")))?;

        // Imported C++ type with cpp_move_constructible attribute (even with custom Drop and no
        // Default/Clone)
        verify_true!(db.is_cpp_move_constructible(find_ty("CppMovable")))?;

        // Imported C++ type without cpp_move_constructible attribute
        verify_false!(db.is_cpp_move_constructible(find_ty("CppNonMovable")))?;

        // Tuple of movable types
        verify_true!(db.is_cpp_move_constructible(find_ty("MovableTuple")))?;

        // Tuple containing non-movable type
        verify_false!(db.is_cpp_move_constructible(find_ty("NonMovableTuple")))?;

        // Option of a non-movable type is movable because Option implements Default (None)
        // unconditionally
        verify_true!(db.is_cpp_move_constructible(find_ty("MovableOption")))?;

        // Result containing a non-movable type is not movable (Result doesn't implement Default)
        verify_false!(db.is_cpp_move_constructible(find_ty("NonMovableResult")))?;

        // Bridged type with placeholder is C++-movable if and only if its type argument is
        // C++-movable
        verify_true!(db.is_cpp_move_constructible(find_ty("MovableStatusOr")))?;
        verify_false!(db.is_cpp_move_constructible(find_ty("NonMovableStatusOr")))?;

        Ok(())
    })?;

    Ok(())
}

#[gtest]
fn test_is_cpp_constexpr_move_constructible() -> googletest::Result<()> {
    let test_src = r#"
        #![allow(dead_code)]

        pub struct AggregateStruct {
            pub x: i32,
        }

        pub struct NonAggregateStruct {
            x: i32,
        }

        // A manual `Default` impl makes these structs non-aggregate, so they get a synthesized
        // tuple constructor instead of aggregate initialization.
        pub struct TupleStructManualDefault(pub u32, pub u32, pub u32);
        impl Default for TupleStructManualDefault {
            fn default() -> Self {
                Self(0, 0, 0)
            }
        }

        pub struct NestedTupleStructManualDefault(pub TupleStructManualDefault, pub u16);
        impl Default for NestedTupleStructManualDefault {
            fn default() -> Self {
                Self(TupleStructManualDefault::default(), 0)
            }
        }

        // Same as `TupleStructManualDefault` except for named fields, so there's no tuple
        // constructor to make it a literal type.
        pub struct BracedStructManualDefault {
            pub x: i32,
        }
        impl Default for BracedStructManualDefault {
            fn default() -> Self {
                Self { x: 0 }
            }
        }

        pub struct TupleStructWithPrivateField(pub i32, i32);

        #[non_exhaustive]
        pub struct TupleStructNonExhaustive(pub i32);

        pub struct TupleStructWithZstField(pub u32, pub [u8; 0]);
        impl Default for TupleStructWithZstField {
            fn default() -> Self {
                Self(0, [])
            }
        }

        pub struct TupleStructWithDrop(pub i32);
        impl Drop for TupleStructWithDrop {
            fn drop(&mut self) {}
        }

        #[derive(Default)]
        pub struct StructWithDrop {
            pub x: i32,
        }
        impl Drop for StructWithDrop {
            fn drop(&mut self) {}
        }

        pub enum TrivialEnum {
            A(i32),
            B(AggregateStruct),
        }

        pub enum EnumWithDrop {
            None,
            Some(StructWithDrop),
        }
    "#;
    run_compiler_for_testing(test_src, |tcx| -> googletest::Result<()> {
        let db = bindings_db_for_tests_with_features(
            tcx,
            crubit_feature::CrubitFeature::Supported.into(),
            /* with_kythe_annotations= */ false,
            None,
        );
        let find_ty = |name: &str| {
            let local_def_id = find_def_id_by_name(tcx, name);
            tcx.type_of(local_def_id).instantiate_identity().skip_normalization()
        };

        verify_true!(db.is_cpp_constexpr_move_constructible(tcx.types.i32))?;
        verify_true!(db.is_cpp_constexpr_move_constructible(find_ty("AggregateStruct")))?;
        verify_false!(db.is_cpp_constexpr_move_constructible(find_ty("NonAggregateStruct")))?;
        verify_true!(db.is_cpp_constexpr_move_constructible(find_ty("TupleStructManualDefault")))?;
        verify_true!(
            db.is_cpp_constexpr_move_constructible(find_ty("NestedTupleStructManualDefault"))
        )?;
        verify_false!(db.is_cpp_constexpr_move_constructible(find_ty("BracedStructManualDefault")))?;
        verify_false!(
            db.is_cpp_constexpr_move_constructible(find_ty("TupleStructWithPrivateField"))
        )?;
        verify_false!(db.is_cpp_constexpr_move_constructible(find_ty("TupleStructNonExhaustive")))?;
        // No synthesized tuple constructor is generated for a struct with a zero-sized field.
        verify_false!(db.is_cpp_constexpr_move_constructible(find_ty("TupleStructWithZstField")))?;
        verify_false!(db.is_cpp_constexpr_move_constructible(find_ty("TupleStructWithDrop")))?;
        verify_false!(db.is_cpp_constexpr_move_constructible(find_ty("StructWithDrop")))?;
        verify_true!(db.is_cpp_constexpr_move_constructible(find_ty("TrivialEnum")))?;
        verify_false!(db.is_cpp_constexpr_move_constructible(find_ty("EnumWithDrop")))?;

        Ok(())
    })?;

    Ok(())
}

/// Verifies that generating bindings for types implementing operator traits (like
/// `#[derive(PartialEq)]` or `bitflags!` on `Source` in `libs/input/rust`) when `--crate-header`
/// for `core` is not provided gracefully emits an unsupported comment instead of panicking.
#[gtest]
fn test_trait_operator_without_core_crate_header_returns_error() -> googletest::Result<()> {
    let test_src = r#"
        #[derive(PartialEq)]
        pub struct Source(pub u32);
    "#;
    run_compiler_for_testing(test_src, |tcx| -> googletest::Result<()> {
        let db = test_helpers::bindings_db_for_tests_with_crate_headers(tcx, &[]);
        let bindings = generate_bindings::generate_bindings(&db).unwrap();
        let cc_api = cc_tokens_to_formatted_string_for_tests(bindings.cc_api).unwrap();
        verify_that!(cc_api, contains_substring("public or a supported reexported type"))
            .with_failure_message(|| {
                format!("Expected unsupported error message in cc_api, got:\n{cc_api}")
            })?;

        Ok(())
    })?;

    Ok(())
}

#[gtest]
fn test_method_returning_self_in_tuple() {
    let test_src = r#"
        pub struct Foo {
            pub x: i32,
        }
        impl Foo {
            pub fn split(self) -> (Foo, i32) {
                (self, 42)
            }
        }
    "#;
    run_compiler_for_testing(test_src, |tcx| {
        let db = test_helpers::bindings_db_for_tests_with_features(
            tcx,
            crubit_feature::CrubitFeature::Supported
                | crubit_feature::CrubitFeature::LayoutCompatTuple,
            /* with_kythe_annotations= */ false,
            None,
        );
        let bindings = generate_bindings::generate_bindings(&db).unwrap();
        let cc_api = bindings.cc_api;
        assert_cc_matches!(
            cc_api,
            quote! {
                ...
                namespace rust_out {
                    ...
                    struct CRUBIT_INTERNAL_RUST_TYPE(...) [[clang::trivial_abi]] Foo final {
                        ...
                        ::rs::Tuple<::rust_out::Foo, ::std::int32_t> split() &&;
                        ...
                    };
                    ...
                }
                ...
                template <>
                struct alignas(4) CRUBIT_INTERNAL_RUST_TYPE(...)
                    ::rs::Tuple<::rust_out::Foo, ::std::int32_t> {
                    ...
                    union {
                        ::rust_out::Foo __field0;
                    };
                    union {
                        ::std::int32_t __field1;
                    };
                    ...
                };
                ...
            }
        );
    });
}

#[gtest]
fn test_error_scope_with_generic_args_reports_distinct_specializations() -> googletest::Result<()> {
    let test_src = r#"
        pub struct Point<T> {
            pub x: T,
            pub y: T,
        }

        impl<T> Point<T> {
            pub fn generic_method<U>(&self, _u: U) {}
        }

        pub fn generic_fn<T>(_x: T) {}
    "#;
    run_compiler_for_testing(test_src, |tcx| -> googletest::Result<()> {
        let (db, error_report, fatal_errors) =
            test_helpers::bindings_db_for_tests_with_error_report(
                tcx,
                crubit_feature::CrubitFeature::Supported.into(),
            );
        let point_def_id = find_def_id_by_name(tcx, "Point").to_def_id();
        let method_def_id = tcx
            .inherent_impls(point_def_id)
            .iter()
            .flat_map(|&impl_id| tcx.associated_items(impl_id).in_definition_order())
            .find(|item| item.name().as_str() == "generic_method")
            .unwrap()
            .def_id;
        let fn_def_id = find_def_id_by_name(tcx, "generic_fn").to_def_id();

        let i32_args = tcx.mk_args(&[rustc_middle::ty::GenericArg::from(tcx.types.i32)]);
        let u32_args = tcx.mk_args(&[rustc_middle::ty::GenericArg::from(tcx.types.u32)]);
        let type_err = error_report::anyhow!("Generic types are not supported");
        let fn_err = error_report::anyhow!("Generic functions are not supported");

        let point_i32_snippet = {
            generate_bindings::error_scope!(&db, point_def_id, i32_args);
            generate_bindings::report_must_bind_error(&db, point_def_id, i32_args, &type_err);
            generate_bindings::generate_unsupported_def_with_args(
                &db,
                point_def_id,
                i32_args,
                error_report::anyhow!("Generic types are not supported"),
            )
        };
        let point_u32_snippet = {
            generate_bindings::error_scope!(&db, point_def_id, u32_args);
            generate_bindings::report_must_bind_error(&db, point_def_id, u32_args, &type_err);
            generate_bindings::generate_unsupported_def_with_args(
                &db,
                point_def_id,
                u32_args,
                error_report::anyhow!("Generic types are not supported"),
            )
        };
        let i32_snippet = {
            generate_bindings::error_scope!(&db, method_def_id, i32_args);
            generate_bindings::report_must_bind_error(&db, method_def_id, i32_args, &fn_err);
            generate_bindings::generate_unsupported_def_with_args(
                &db,
                method_def_id,
                i32_args,
                error_report::anyhow!("Generic functions are not supported"),
            )
        };
        let u32_snippet = {
            generate_bindings::error_scope!(&db, method_def_id, u32_args);
            generate_bindings::report_must_bind_error(&db, method_def_id, u32_args, &fn_err);
            generate_bindings::generate_unsupported_def_with_args(
                &db,
                method_def_id,
                u32_args,
                error_report::anyhow!("Generic functions are not supported"),
            )
        };
        let fn_i32_snippet = {
            generate_bindings::error_scope!(&db, fn_def_id, i32_args);
            generate_bindings::report_must_bind_error(&db, fn_def_id, i32_args, &fn_err);
            generate_bindings::generate_unsupported_def_with_args(
                &db,
                fn_def_id,
                i32_args,
                error_report::anyhow!("Generic functions are not supported"),
            )
        };
        let fn_u32_snippet = {
            generate_bindings::error_scope!(&db, fn_def_id, u32_args);
            generate_bindings::report_must_bind_error(&db, fn_def_id, u32_args, &fn_err);
            generate_bindings::generate_unsupported_def_with_args(
                &db,
                fn_def_id,
                u32_args,
                error_report::anyhow!("Generic functions are not supported"),
            )
        };

        let point_i32_unsupported_msg = "Error generating bindings for struct `Point<i32>`: \
             Generic types are not supported";
        let point_u32_unsupported_msg = "Error generating bindings for struct `Point<u32>`: \
             Generic types are not supported";
        let i32_unsupported_msg =
            "Error generating bindings for associated function `Point::<i32>::generic_method`: \
             Generic functions are not supported";
        let u32_unsupported_msg =
            "Error generating bindings for associated function `Point::<u32>::generic_method`: \
             Generic functions are not supported";
        let fn_i32_unsupported_msg = "Error generating bindings for function `generic_fn::<i32>`: \
             Generic functions are not supported";
        let fn_u32_unsupported_msg = "Error generating bindings for function `generic_fn::<u32>`: \
             Generic functions are not supported";
        assert_cc_matches!(
            point_i32_snippet.tokens,
            quote! { __COMMENT__ #point_i32_unsupported_msg }
        );
        assert_cc_matches!(
            point_u32_snippet.tokens,
            quote! { __COMMENT__ #point_u32_unsupported_msg }
        );
        assert_cc_matches!(i32_snippet.tokens, quote! { __COMMENT__ #i32_unsupported_msg });
        assert_cc_matches!(u32_snippet.tokens, quote! { __COMMENT__ #u32_unsupported_msg });
        assert_cc_matches!(fn_i32_snippet.tokens, quote! { __COMMENT__ #fn_i32_unsupported_msg });
        assert_cc_matches!(fn_u32_snippet.tokens, quote! { __COMMENT__ #fn_u32_unsupported_msg });

        let report_json = error_report.to_json_string();
        for expected_item in [
            "rust_out::Point<i32>",
            "rust_out::Point<u32>",
            "rust_out::Point::<i32>::generic_method",
            "rust_out::Point::<u32>::generic_method",
            "rust_out::generic_fn::<i32>",
            "rust_out::generic_fn::<u32>",
        ] {
            verify_that!(report_json, contains_substring(format!("\"name\": \"{expected_item}\""))).with_failure_message(|| format!("Expected error report to contain entry for {expected_item}, got:\n{report_json}"))?;
        }

        let fatal_msg = fatal_errors.take_string();
        for expected_item in [
            "Point<i32>",
            "Point<u32>",
            "Point::<i32>::generic_method",
            "Point::<u32>::generic_method",
            "generic_fn::<i32>",
            "generic_fn::<u32>",
        ] {
            verify_that!(fatal_msg, contains_substring(format!(
                    "hard error because `#[crubit_annotate::must_bind]` was applied to \
                     `{expected_item}`"
                ))).with_failure_message(|| format!("Expected fatal_errors to record must_bind error for {expected_item}, got:\n{fatal_msg}"))?;
        }

        Ok(())
    })?;

    Ok(())
}

#[gtest]
fn test_error_scope_with_only_lifetime_args_omits_lifetimes() -> googletest::Result<()> {
    let test_src = r#"
        pub struct Borrowed<'a> {
            pub x: &'a i32,
        }

        impl<'a> Borrowed<'a> {
            pub fn generic_method<U>(&self, _u: U) {}
        }

        pub fn lifetime_fn<'a: 'a>(_x: &'a i32) {}
    "#;
    run_compiler_for_testing(test_src, |tcx| -> googletest::Result<()> {
        let (db, error_report, fatal_errors) =
            test_helpers::bindings_db_for_tests_with_error_report(
                tcx,
                crubit_feature::CrubitFeature::Supported.into(),
            );
        let borrowed_def_id = find_def_id_by_name(tcx, "Borrowed").to_def_id();
        let method_def_id = tcx
            .inherent_impls(borrowed_def_id)
            .iter()
            .flat_map(|&impl_id| tcx.associated_items(impl_id).in_definition_order())
            .find(|item| item.name().as_str() == "generic_method")
            .unwrap()
            .def_id;
        let fn_def_id = find_def_id_by_name(tcx, "lifetime_fn").to_def_id();

        let static_args =
            tcx.mk_args(&[rustc_middle::ty::GenericArg::from(tcx.lifetimes.re_static)]);
        let erased_args =
            tcx.mk_args(&[rustc_middle::ty::GenericArg::from(tcx.lifetimes.re_erased)]);
        let type_err = error_report::anyhow!("Lifetime types are not supported");
        let fn_err = error_report::anyhow!("Lifetime functions are not supported");

        let borrowed_snippet = {
            generate_bindings::error_scope!(&db, borrowed_def_id, static_args);
            generate_bindings::report_must_bind_error(&db, borrowed_def_id, static_args, &type_err);
            generate_bindings::generate_unsupported_def_with_args(
                &db,
                borrowed_def_id,
                static_args,
                error_report::anyhow!("Lifetime types are not supported"),
            )
        };
        let borrowed_erased_snippet = {
            generate_bindings::error_scope!(&db, borrowed_def_id, erased_args);
            generate_bindings::generate_unsupported_def_with_args(
                &db,
                borrowed_def_id,
                erased_args,
                error_report::anyhow!("Lifetime types are not supported"),
            )
        };
        let method_snippet = {
            generate_bindings::error_scope!(&db, method_def_id, static_args);
            generate_bindings::report_must_bind_error(&db, method_def_id, static_args, &fn_err);
            generate_bindings::generate_unsupported_def_with_args(
                &db,
                method_def_id,
                static_args,
                error_report::anyhow!("Lifetime functions are not supported"),
            )
        };
        let fn_snippet = {
            generate_bindings::error_scope!(&db, fn_def_id, static_args);
            generate_bindings::report_must_bind_error(&db, fn_def_id, static_args, &fn_err);
            generate_bindings::generate_unsupported_def_with_args(
                &db,
                fn_def_id,
                static_args,
                error_report::anyhow!("Lifetime functions are not supported"),
            )
        };

        let borrowed_unsupported_msg = "Error generating bindings for struct `Borrowed`: \
             Lifetime types are not supported";
        let method_unsupported_msg =
            "Error generating bindings for associated function `Borrowed::<'a>::generic_method`: \
             Lifetime functions are not supported";
        let fn_unsupported_msg = "Error generating bindings for function `lifetime_fn`: \
             Lifetime functions are not supported";
        assert_cc_matches!(
            borrowed_snippet.tokens,
            quote! { __COMMENT__ #borrowed_unsupported_msg }
        );
        assert_cc_matches!(
            borrowed_erased_snippet.tokens,
            quote! { __COMMENT__ #borrowed_unsupported_msg }
        );
        assert_cc_matches!(method_snippet.tokens, quote! { __COMMENT__ #method_unsupported_msg });
        assert_cc_matches!(fn_snippet.tokens, quote! { __COMMENT__ #fn_unsupported_msg });

        let report_json = error_report.to_json_string();
        verify_eq!(report_json.matches("\"name\": \"rust_out::Borrowed\"").count(), 1)
            .with_failure_message(|| {
                format!(
                    "Expected a single merged error report entry for Borrowed, got:\n{report_json}"
                )
            })?;
        verify_that!(report_json, contains_substring("\"name\": \"rust_out::Borrowed::<'a>::generic_method\"")).with_failure_message(|| format!("Expected error report to contain entry for Borrowed::<'a>::generic_method, got:\n{report_json}"))?;
        verify_that!(report_json, contains_substring("\"name\": \"rust_out::lifetime_fn\""))
            .with_failure_message(|| {
                format!(
                    "Expected error report to contain entry for lifetime_fn, got:\n{report_json}"
                )
            })?;

        let fatal_msg = fatal_errors.take_string();
        for expected_item in ["Borrowed", "Borrowed::<'a>::generic_method", "lifetime_fn"] {
            verify_that!(fatal_msg, contains_substring(format!(
                    "hard error because `#[crubit_annotate::must_bind]` was applied to \
                     `{expected_item}`"
                ))).with_failure_message(|| format!("Expected fatal_errors to record must_bind error for {expected_item}, got:\n{fatal_msg}"))?;
        }

        Ok(())
    })?;

    Ok(())
}

#[gtest]
fn test_error_scope_with_lifetime_and_non_lifetime_args_reports_distinct_specializations(
) -> googletest::Result<()> {
    let test_src = r#"
        pub struct BorrowedPoint<'a, T> {
            pub x: &'a T,
            pub y: &'a T,
        }

        impl<'a, T> BorrowedPoint<'a, T> {
            pub fn generic_method<U>(&self, _u: U) {}
        }

        pub fn borrowed_generic_fn<'a, T: 'a>(_x: &'a T) {}
    "#;
    run_compiler_for_testing(test_src, |tcx| -> googletest::Result<()> {
        let (db, error_report, fatal_errors) =
            test_helpers::bindings_db_for_tests_with_error_report(
                tcx,
                crubit_feature::CrubitFeature::Supported.into(),
            );
        let point_def_id = find_def_id_by_name(tcx, "BorrowedPoint").to_def_id();
        let method_def_id = tcx
            .inherent_impls(point_def_id)
            .iter()
            .flat_map(|&impl_id| tcx.associated_items(impl_id).in_definition_order())
            .find(|item| item.name().as_str() == "generic_method")
            .unwrap()
            .def_id;
        let fn_def_id = find_def_id_by_name(tcx, "borrowed_generic_fn").to_def_id();

        let i32_args = tcx.mk_args(&[
            rustc_middle::ty::GenericArg::from(tcx.lifetimes.re_static),
            rustc_middle::ty::GenericArg::from(tcx.types.i32),
        ]);
        let u32_args = tcx.mk_args(&[
            rustc_middle::ty::GenericArg::from(tcx.lifetimes.re_static),
            rustc_middle::ty::GenericArg::from(tcx.types.u32),
        ]);
        let type_err = error_report::anyhow!("Generic types are not supported");
        let fn_err = error_report::anyhow!("Generic functions are not supported");

        let point_i32_snippet = {
            generate_bindings::error_scope!(&db, point_def_id, i32_args);
            generate_bindings::report_must_bind_error(&db, point_def_id, i32_args, &type_err);
            generate_bindings::generate_unsupported_def_with_args(
                &db,
                point_def_id,
                i32_args,
                error_report::anyhow!("Generic types are not supported"),
            )
        };
        let point_u32_snippet = {
            generate_bindings::error_scope!(&db, point_def_id, u32_args);
            generate_bindings::report_must_bind_error(&db, point_def_id, u32_args, &type_err);
            generate_bindings::generate_unsupported_def_with_args(
                &db,
                point_def_id,
                u32_args,
                error_report::anyhow!("Generic types are not supported"),
            )
        };
        let method_i32_snippet = {
            generate_bindings::error_scope!(&db, method_def_id, i32_args);
            generate_bindings::report_must_bind_error(&db, method_def_id, i32_args, &fn_err);
            generate_bindings::generate_unsupported_def_with_args(
                &db,
                method_def_id,
                i32_args,
                error_report::anyhow!("Generic functions are not supported"),
            )
        };
        let method_u32_snippet = {
            generate_bindings::error_scope!(&db, method_def_id, u32_args);
            generate_bindings::report_must_bind_error(&db, method_def_id, u32_args, &fn_err);
            generate_bindings::generate_unsupported_def_with_args(
                &db,
                method_def_id,
                u32_args,
                error_report::anyhow!("Generic functions are not supported"),
            )
        };
        let fn_i32_snippet = {
            generate_bindings::error_scope!(&db, fn_def_id, i32_args);
            generate_bindings::report_must_bind_error(&db, fn_def_id, i32_args, &fn_err);
            generate_bindings::generate_unsupported_def_with_args(
                &db,
                fn_def_id,
                i32_args,
                error_report::anyhow!("Generic functions are not supported"),
            )
        };
        let fn_u32_snippet = {
            generate_bindings::error_scope!(&db, fn_def_id, u32_args);
            generate_bindings::report_must_bind_error(&db, fn_def_id, u32_args, &fn_err);
            generate_bindings::generate_unsupported_def_with_args(
                &db,
                fn_def_id,
                u32_args,
                error_report::anyhow!("Generic functions are not supported"),
            )
        };

        let point_i32_unsupported_msg =
            "Error generating bindings for struct `BorrowedPoint<'static, i32>`: \
             Generic types are not supported";
        let point_u32_unsupported_msg =
            "Error generating bindings for struct `BorrowedPoint<'static, u32>`: \
             Generic types are not supported";
        let method_i32_unsupported_msg = "Error generating bindings for associated function \
             `BorrowedPoint::<'static, i32>::generic_method`: \
             Generic functions are not supported";
        let method_u32_unsupported_msg = "Error generating bindings for associated function \
             `BorrowedPoint::<'static, u32>::generic_method`: \
             Generic functions are not supported";
        let fn_i32_unsupported_msg =
            "Error generating bindings for function `borrowed_generic_fn::<'static, i32>`: \
             Generic functions are not supported";
        let fn_u32_unsupported_msg =
            "Error generating bindings for function `borrowed_generic_fn::<'static, u32>`: \
             Generic functions are not supported";
        assert_cc_matches!(
            point_i32_snippet.tokens,
            quote! { __COMMENT__ #point_i32_unsupported_msg }
        );
        assert_cc_matches!(
            point_u32_snippet.tokens,
            quote! { __COMMENT__ #point_u32_unsupported_msg }
        );
        assert_cc_matches!(
            method_i32_snippet.tokens,
            quote! { __COMMENT__ #method_i32_unsupported_msg }
        );
        assert_cc_matches!(
            method_u32_snippet.tokens,
            quote! { __COMMENT__ #method_u32_unsupported_msg }
        );
        assert_cc_matches!(fn_i32_snippet.tokens, quote! { __COMMENT__ #fn_i32_unsupported_msg });
        assert_cc_matches!(fn_u32_snippet.tokens, quote! { __COMMENT__ #fn_u32_unsupported_msg });

        let report_json = error_report.to_json_string();
        for expected_item in [
            "rust_out::BorrowedPoint<'static, i32>",
            "rust_out::BorrowedPoint<'static, u32>",
            "rust_out::BorrowedPoint::<'static, i32>::generic_method",
            "rust_out::BorrowedPoint::<'static, u32>::generic_method",
            "rust_out::borrowed_generic_fn::<'static, i32>",
            "rust_out::borrowed_generic_fn::<'static, u32>",
        ] {
            verify_that!(report_json, contains_substring(format!("\"name\": \"{expected_item}\""))).with_failure_message(|| format!("Expected error report to contain entry for {expected_item}, got:\n{report_json}"))?;
        }

        let fatal_msg = fatal_errors.take_string();
        for expected_item in [
            "BorrowedPoint<'static, i32>",
            "BorrowedPoint<'static, u32>",
            "BorrowedPoint::<'static, i32>::generic_method",
            "BorrowedPoint::<'static, u32>::generic_method",
            "borrowed_generic_fn::<'static, i32>",
            "borrowed_generic_fn::<'static, u32>",
        ] {
            verify_that!(fatal_msg, contains_substring(format!(
                    "hard error because `#[crubit_annotate::must_bind]` was applied to \
                     `{expected_item}`"
                ))).with_failure_message(|| format!("Expected fatal_errors to record must_bind error for {expected_item}, got:\n{fatal_msg}"))?;
        }

        Ok(())
    })?;

    Ok(())
}

#[gtest]
fn test_no_std_crate() {
    let test_src = r#"
        #![no_std]
        pub struct S;
    "#;
    test_generated_bindings(test_src, |bindings| {
        let bindings = bindings.unwrap();
        assert_rs_matches!(bindings.cc_api_impl, quote! { #![no_std] });
    });
}

#[gtest]
fn test_into_constructor_emits_thunk_when_src_is_unmovable() {
    let test_src = r#"
        #![allow(dead_code)]
        pub struct UnmovableSrc(pub i32);
        impl Drop for UnmovableSrc {
            fn drop(&mut self) {}
        }

        pub struct Target {
            val: i32,
        }

        impl Into<Target> for UnmovableSrc {
            fn into(self) -> Target {
                Target { val: self.0 }
            }
        }
    "#;
    test_generated_bindings(test_src, |bindings| {
        let bindings = bindings.unwrap();
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                ...
                struct ... Target final {
                    public:
                        ...
                        explicit Target(::rs::Movable<::rust_out::UnmovableSrc> value);
                        ...
                };
                ...
            }
        );
        assert_rs_matches!(
            bindings.cc_api_impl,
            quote! {
                ...
                <::rust_out::UnmovableSrc as ::core::convert::Into<::rust_out::Target>>::into
                ...
            }
        );
    });
}

#[gtest]
fn test_into_constructor_and_operator_share_single_thunk() {
    let test_src = r#"
        #![allow(dead_code)]
        pub struct Src(pub i32);

        pub struct Dst {
            val: i32,
        }

        impl Into<Dst> for Src {
            fn into(self) -> Dst {
                Dst { val: self.0 }
            }
        }
    "#;
    test_generated_bindings(test_src, |bindings| {
        let bindings = bindings.unwrap();
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                ...
                struct ... Dst final {
                    public:
                        ...
                        explicit Dst(::rust_out::Src value);
                        ...
                };
                ...
                struct ... Src final {
                    public:
                        ...
                        explicit operator ::rust_out::Dst();
                        ...
                };
                ...
            }
        );
        assert_rs_matches!(
            bindings.cc_api_impl,
            quote! {
                ...
                <::rust_out::Src as ::core::convert::Into<::rust_out::Dst>>::into
                ...
            }
        );
        assert_rs_not_matches!(
            bindings.cc_api_impl,
            quote! {
                ...
                <::rust_out::Src as ::core::convert::Into<::rust_out::Dst>>::into
                ...
                <::rust_out::Src as ::core::convert::Into<::rust_out::Dst>>::into
                ...
            }
        );
    });
}

#[gtest]
fn test_into_operator_wraps_unmovable_target_under_movable_return_values() {
    let test_src = r#"
        #![allow(dead_code)]
        pub struct Src(pub i32);

        pub struct UnmovableDst {
            val: i32,
        }
        impl Drop for UnmovableDst {
            fn drop(&mut self) {}
        }

        impl Into<UnmovableDst> for Src {
            fn into(self) -> UnmovableDst {
                UnmovableDst { val: self.0 }
            }
        }
    "#;
    run_compiler_for_testing(test_src, |tcx| {
        let db_default = test_helpers::bindings_db_for_tests_with_features(
            tcx,
            crubit_feature::CrubitFeature::Supported.into(),
            /* with_kythe_annotations= */ false,
            None,
        );
        let default_bindings = generate_bindings::generate_bindings(&db_default).unwrap();
        assert_cc_matches!(
            default_bindings.cc_api,
            quote! {
                ...
                struct ... Src final {
                    public:
                        ...
                        explicit operator ::rust_out::UnmovableDst();
                        ...
                };
                ...
                inline ::rust_out::Src::operator ::rust_out::UnmovableDst() {
                    auto&& self = *this;
                    return ::crubit::ReturnVia<
                        __crubit_internal::__crubit_thunk_Into_uinto_uSrc_uUnmovableDst
                    >(&self);
                }
                ...
            }
        );

        let db_movable_ret = test_helpers::bindings_db_for_tests_with_features(
            tcx,
            crubit_feature::CrubitFeature::Supported
                | crubit_feature::CrubitFeature::MovableReturnValues,
            /* with_kythe_annotations= */ false,
            None,
        );
        let movable_bindings = generate_bindings::generate_bindings(&db_movable_ret).unwrap();
        assert_cc_matches!(
            movable_bindings.cc_api,
            quote! {
                ...
                struct ... Src final {
                    public:
                        ...
                        explicit operator ::rs::Movable<::rust_out::UnmovableDst>();
                        ...
                };
                ...
                inline ::rust_out::Src::operator ::rs::Movable<::rust_out::UnmovableDst>() {
                    auto&& self = *this;
                    return ::crubit::ReturnVia<
                        ::rs::Movable,
                        __crubit_internal::__crubit_thunk_Into_uinto_uSrc_uUnmovableDst
                    >(&self);
                }
                ...
            }
        );
    });
}

#[gtest]
fn test_iterator_item_references() {
    let test_src = r#"
        pub type MyRefAlias<'a> = &'a i32;

        pub struct RefIter<'a> {
            pub slice: &'a [i32],
        }

        impl<'a> Iterator for RefIter<'a> {
            type Item = &'a i32;
            fn next(&mut self) -> Option<Self::Item> {
                self.slice.split_off_first()
            }
        }

        pub struct MutRefIter<'a> {
            pub slice: &'a mut [i32],
        }

        impl<'a> Iterator for MutRefIter<'a> {
            type Item = &'a mut i32;
            fn next(&mut self) -> Option<Self::Item> {
                self.slice.split_off_first_mut()
            }
        }
    "#;
    run_compiler_for_testing(test_src, |tcx| {
        let db = test_helpers::bindings_db_for_tests_with_features(
            tcx,
            crubit_feature::CrubitFeature::Supported
                | crubit_feature::CrubitFeature::AlwaysSpecializeGenericsInCppApiFromRust
                | crubit_feature::CrubitFeature::IteratorItemReferences,
            /* with_kythe_annotations= */ false,
            None,
        );
        let bindings = generate_bindings::generate_bindings(&db).unwrap();
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                ...
                using MyRefAlias CRUBIT_INTERNAL_RUST_TYPE(":: rust_out :: MyRefAlias < { 'a } >")
                    $lifetime_params("a") = ::std::int32_t const* $a crubit_nonnull;
                ...
            }
        );
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                ...
                template<>
                struct ::rs::impl<::rust_out::MutRefIter, ::rs::core::iter::Iterator> {
                    static constexpr bool kIsImplemented = true;
                    using Item CRUBIT_INTERNAL_RUST_TYPE(...) = ::std::int32_t& $a;
                    static ::rs::Option<::std::int32_t* $static crubit_nonnull> next(::rust_out::MutRefIter& self);
                };
                ...
            }
        );
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                ...
                template<>
                struct ::rs::impl<::rust_out::RefIter, ::rs::core::iter::Iterator> {
                    static constexpr bool kIsImplemented = true;
                    using Item CRUBIT_INTERNAL_RUST_TYPE(...) = ::std::int32_t const& $a;
                    static ::rs::Option<::std::int32_t const* $static crubit_nonnull> next(::rust_out::RefIter& self);
                };
                ...
            }
        );
    });
}

/// With `option_references`, `Option<&T>` and `Option<&mut T>` are `rs::Option<T const&>` and
/// `rs::Option<T&>`, which keeps them distinct from `Option<*const T>` (`rs::Option<T const*>`).
/// See b/575916406.
#[gtest]
fn test_option_references() {
    let test_src = r#"
        pub struct Value {
            pub x: i32,
        }

        pub fn by_ref(v: &Value) -> Option<&Value> {
            Some(v)
        }

        pub fn by_mut_ref(v: &mut Value) -> Option<&mut Value> {
            Some(v)
        }

        pub fn by_ptr(v: &Value) -> Option<*const Value> {
            Some(v as *const Value)
        }

        pub fn get_x(v: Option<&Value>) -> i32 {
            v.map_or(0, |v| v.x)
        }

        pub struct RefIter<'a> {
            pub slice: &'a [i32],
        }

        impl<'a> Iterator for RefIter<'a> {
            type Item = &'a i32;
            fn next(&mut self) -> Option<Self::Item> {
                self.slice.split_off_first()
            }
        }
    "#;
    run_compiler_for_testing(test_src, |tcx| {
        let db = test_helpers::bindings_db_for_tests_with_features(
            tcx,
            crubit_feature::CrubitFeature::Supported
                | crubit_feature::CrubitFeature::AlwaysSpecializeGenericsInCppApiFromRust
                | crubit_feature::CrubitFeature::IteratorItemReferences
                | crubit_feature::CrubitFeature::OptionReferences,
            /* with_kythe_annotations= */ false,
            None,
        );
        let bindings = generate_bindings::generate_bindings(&db).unwrap();
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                ...
                ::rs::Option<::rust_out::Value const& $static> by_ref(...);
                ...
            }
        );
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                ...
                ::rs::Option<::rust_out::Value& $static> by_mut_ref(...);
                ...
            }
        );
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                ...
                ::rs::Option<::rust_out::Value const* crubit_nullable> by_ptr(...);
                ...
            }
        );
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                ...
                ::std::int32_t get_x(::rs::Option<::rust_out::Value const& $static> v);
                ...
            }
        );
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                ...
                template<>
                struct ::rs::impl<::rust_out::RefIter, ::rs::core::iter::Iterator> {
                    static constexpr bool kIsImplemented = true;
                    using Item CRUBIT_INTERNAL_RUST_TYPE(...) = ::std::int32_t const& $a;
                    static ::rs::Option<::std::int32_t const& $static> next(::rust_out::RefIter& self);
                };
                ...
            }
        );
        // `Option<&Value>` and `Option<*const Value>` get separate specializations.
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                ...
                template<>
                struct alignas(...) CRUBIT_INTERNAL_RUST_TYPE(...)
                ::rs::Option<::rust_out::Value const& $static>
                    : public ::rs::OptionBase<
                        ::rs::Option<::rust_out::Value const& $static>,
                        ::rust_out::Value const& $static> {
                    ...
                };
                ...
            }
        );
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                ...
                template<>
                struct alignas(...) CRUBIT_INTERNAL_RUST_TYPE(...)
                ::rs::Option<::rust_out::Value const* crubit_nullable>
                    : public ::rs::OptionBase<
                        ::rs::Option<::rust_out::Value const* crubit_nullable>,
                        ::rust_out::Value const* crubit_nullable> {
                    ...
                };
                ...
            }
        );
    });
}

/// `option_references` applies to `Iterator::next` even if `iterator_item_references` is disabled
/// (and `Iterator::Item` is a pointer). `rs::IteratorAdapter` supports both.
#[gtest]
fn test_option_references_without_iterator_item_references() {
    let test_src = r#"
        pub struct RefIter<'a> {
            pub slice: &'a [i32],
        }

        impl<'a> Iterator for RefIter<'a> {
            type Item = &'a i32;
            fn next(&mut self) -> Option<Self::Item> {
                self.slice.split_off_first()
            }
        }
    "#;
    run_compiler_for_testing(test_src, |tcx| {
        let db = test_helpers::bindings_db_for_tests_with_features(
            tcx,
            crubit_feature::CrubitFeature::Supported
                | crubit_feature::CrubitFeature::AlwaysSpecializeGenericsInCppApiFromRust
                | crubit_feature::CrubitFeature::OptionReferences,
            /* with_kythe_annotations= */ false,
            None,
        );
        let bindings = generate_bindings::generate_bindings(&db).unwrap();
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                ...
                template<>
                struct ::rs::impl<::rust_out::RefIter, ::rs::core::iter::Iterator> {
                    static constexpr bool kIsImplemented = true;
                    using Item CRUBIT_INTERNAL_RUST_TYPE(...) = ::std::int32_t const* $a crubit_nonnull;
                    static ::rs::Option<::std::int32_t const& $static> next(::rust_out::RefIter& self);
                };
                ...
            }
        );
    });
}

/// Tests the API of an `rs::Option<T&>` specialization: unlike other specializations of
/// `rs::Option`, its state is a pointer stored in `rs::OptionBase<Derived, T&>`.
#[gtest]
fn test_option_references_specialization() {
    let test_src = r#"
        pub fn by_ref(v: &i32) -> Option<&i32> {
            Some(v)
        }
    "#;
    run_compiler_for_testing(test_src, |tcx| {
        let db = test_helpers::bindings_db_for_tests_with_features(
            tcx,
            crubit_feature::CrubitFeature::Supported
                | crubit_feature::CrubitFeature::AlwaysSpecializeGenericsInCppApiFromRust
                | crubit_feature::CrubitFeature::OptionReferences,
            /* with_kythe_annotations= */ false,
            None,
        );
        let bindings = generate_bindings::generate_bindings(&db).unwrap();
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                ...
                template<>
                struct alignas(8) CRUBIT_INTERNAL_RUST_TYPE("core :: option :: Option < & 'static i32 >")
                ::rs::Option<::std::int32_t const& $static>
                    : public ::rs::OptionBase<
                        ::rs::Option<::std::int32_t const& $static>,
                        ::std::int32_t const& $static> {
                    public:
                    ...
                    Option(const Option&) = default;
                    Option& operator=(const Option&) = default;
                    ...
                    using base_type = ::rs::OptionBase<
                        ::rs::Option<::std::int32_t const& $static>,
                        ::std::int32_t const& $static>;
                    constexpr Option() = default;
                    constexpr Option(::std::nullopt_t) noexcept;
                    constexpr Option& operator=(::std::nullopt_t) noexcept;
                    template <typename U>
                      requires ::rs::OptionRefBindable<::std::int32_t const& $static, U>
                    constexpr Option(U&& value) noexcept;
                    template <typename U>
                      requires ::rs::OptionRefBindable<::std::int32_t const& $static, U>
                    constexpr Option& operator=(U&& value) noexcept;
                    ~Option() noexcept = default;
                };
                ...
            }
        );
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                ...
                static_assert(sizeof(::rs::Option<::std::int32_t const& $static>) == 8);
                static_assert(alignof(::rs::Option<::std::int32_t const& $static>) == 8);
                ...
            }
        );
        // The state of the option is owned by `rs::OptionBase<Derived, T&>`.
        assert_cc_not_matches!(bindings.cc_api, quote! { storage_ });
        assert_cc_not_matches!(bindings.cc_api, quote! { some_ptr });
    });
}

/// Without `option_references`, `Option<&i32>` and `Option<*const i32>` would both be
/// `rs::Option<std::int32_t const*>`, so only the former is bound (b/575916406).
#[gtest]
fn test_colliding_specializations_are_not_bound() -> googletest::Result<()> {
    let test_src = r#"
        pub fn by_ref(v: &i32) -> Option<&i32> {
            Some(v)
        }

        pub fn by_ptr(v: &i32) -> Option<*const i32> {
            Some(v)
        }

        pub fn nested_by_ptr(v: &i32) -> Option<Option<*const i32>> {
            Some(Some(v))
        }

        #[derive(Clone, Copy, Default)]
        pub struct SomeStruct {
            pub x: i32,
        }

        impl SomeStruct {
            pub fn method_by_ptr(&self) -> Option<*const i32> {
                Some(&self.x)
            }

            pub fn method_by_value(&self) -> i32 {
                self.x
            }
        }
    "#;
    run_compiler_for_testing(test_src, |tcx| -> googletest::Result<()> {
        let db = test_helpers::bindings_db_for_tests_with_features(
            tcx,
            crubit_feature::CrubitFeature::Supported
                | crubit_feature::CrubitFeature::AlwaysSpecializeGenericsInCppApiFromRust,
            /* with_kythe_annotations= */ false,
            None,
        );
        let bindings = generate_bindings::generate_bindings(&db).unwrap();
        let cc_api = bindings.cc_api.to_string();
        verify_that!(cc_api, contains_substring("\"core :: option :: Option < & 'static i32 >\""))
            .with_failure_message(|| format!("{cc_api}"))?;
        verify_that!(cc_api, not(contains_substring("Option < * const i32 >")))
            .with_failure_message(|| format!("{cc_api}"))?;
        assert_cc_matches!(bindings.cc_api, quote! { ... by_ref(...); ... });
        assert_cc_not_matches!(bindings.cc_api, quote! { by_ptr(...); });
        assert_cc_not_matches!(bindings.cc_api, quote! { nested_by_ptr(...); });
        assert_cc_not_matches!(bindings.cc_api, quote! { method_by_ptr(...) const; });
        // Only the method that uses the rejected specialization is unsupported, not the struct.
        assert_cc_matches!(bindings.cc_api, quote! { ... method_by_value() const; ... });
        let error = "`std::option::Option<*const i32>` can't be bound because it would have the \
                     same C++ type as `std::option::Option<&i32>`, which is also used by this \
                     crate (b/575916406). Enabling the `option_references` Crubit feature makes \
                     `Option<&T>` a distinct C++ type, `rs::Option<T const&>`";
        verify_eq!(cc_api.matches(error).count(), 3)
            .with_failure_message(|| format!("{cc_api}"))?;

        Ok(())
    })?;

    Ok(())
}

/// The bindings are generated again after rejecting the colliding specializations, but errors are
/// only reported once.
#[gtest]
fn test_colliding_specializations_error_report() -> googletest::Result<()> {
    let test_src = r#"
        pub fn by_ref(v: &i32) -> Option<&i32> {
            Some(v)
        }

        pub fn by_ptr(v: &i32) -> Option<*const i32> {
            Some(v)
        }

        pub struct SomeStruct(i32);

        impl SomeStruct {
            pub fn get_arc(self: std::sync::Arc<Self>) -> i32 {
                self.0
            }
        }
    "#;
    run_compiler_for_testing(test_src, |tcx| -> googletest::Result<()> {
        let (db, error_report, _fatal_errors) =
            test_helpers::bindings_db_for_tests_with_error_report(
                tcx,
                crubit_feature::CrubitFeature::Supported
                    | crubit_feature::CrubitFeature::AlwaysSpecializeGenericsInCppApiFromRust,
            );
        generate_bindings::generate_bindings(&db).unwrap();
        let report = error_report.to_json_string();
        verify_eq!(report.matches("`std::option::Option<*const i32>` can't be bound").count(), 1)?;
        verify_eq!(
            report.matches("Unsupported `self` type `std::sync::Arc<SomeStruct>`").count(),
            1
        )?;

        Ok(())
    })?;

    Ok(())
}

/// With `option_references`, `Option<&i32>` is `rs::Option<std::int32_t const&>`, so it doesn't
/// collide with `Option<*const i32>`. But `Option<NonNull<i32>>` still collides with
/// `Option<*mut i32>`.
#[gtest]
fn test_colliding_specializations_with_option_references() -> googletest::Result<()> {
    let test_src = r#"
        use std::ptr::NonNull;

        pub fn by_ref(v: &i32) -> Option<&i32> {
            Some(v)
        }

        pub fn by_ptr(v: &i32) -> Option<*const i32> {
            Some(v)
        }

        pub fn by_mut_ptr(v: &mut i32) -> Option<*mut i32> {
            Some(v)
        }

        pub fn by_non_null(v: &mut i32) -> Option<NonNull<i32>> {
            Some(NonNull::from(v))
        }
    "#;
    run_compiler_for_testing(test_src, |tcx| -> googletest::Result<()> {
        let db = test_helpers::bindings_db_for_tests_with_features(
            tcx,
            crubit_feature::CrubitFeature::Supported
                | crubit_feature::CrubitFeature::AlwaysSpecializeGenericsInCppApiFromRust
                | crubit_feature::CrubitFeature::OptionReferences,
            /* with_kythe_annotations= */ false,
            None,
        );
        let bindings = generate_bindings::generate_bindings(&db).unwrap();
        let cc_api = bindings.cc_api.to_string();
        assert_cc_matches!(bindings.cc_api, quote! { ... by_ref(...); ... });
        assert_cc_matches!(bindings.cc_api, quote! { ... by_ptr(...); ... });
        assert_cc_matches!(bindings.cc_api, quote! { ... by_mut_ptr(...); ... });
        assert_cc_not_matches!(bindings.cc_api, quote! { by_non_null(...); });
        let error = "`std::option::Option<std::ptr::NonNull<i32>>` can't be bound because it \
                     would have the same C++ type as `std::option::Option<*mut i32>`, which is \
                     also used by this crate (b/575916406)";
        verify_eq!(cc_api.matches(error).count(), 1)
            .with_failure_message(|| format!("{cc_api}"))?;
        verify_that!(cc_api, not(contains_substring("option_references")))
            .with_failure_message(|| format!("{cc_api}"))?;

        Ok(())
    })?;

    Ok(())
}

#[gtest]
fn test_user_defined_generic_adt_specialization() {
    let test_src = r#"
            pub struct Point<T> {
                pub x: T,
                pub y: T,
            }

            pub fn create_point() -> Point<i32> {
                Point { x: 10, y: 20 }
            }
        "#;
    run_compiler_for_testing(test_src, |tcx| {
        let db = test_helpers::bindings_db_for_tests_with_features(
            tcx,
            crubit_feature::CrubitFeature::Supported | crubit_feature::CrubitFeature::Generics,
            /* with_kythe_annotations= */ false,
            None,
        );
        let bindings = generate_bindings::generate_bindings(&db).unwrap();
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                namespace rust_out {
                    ...
                    template <typename T>
                    struct Point {
                        static_assert(false, "This template can only be used via a specialization");
                    };
                    ...
                }
                ...
                template <>
                struct CRUBIT_INTERNAL_RUST_TYPE(":: rust_out :: Point < i32 >")
                [[clang::trivial_abi]] ::rust_out::Point<::std::int32_t> final {
                    public:
                        ...
                        ::std::int32_t x{};
                        ::std::int32_t y{};
                        ...
                };
                ...
                namespace rust_out {
                    ...
                    inline ::rust_out::Point<::std::int32_t> create_point() { ... }
                    ...
                }
            }
        );
    });
}

#[gtest]
fn test_generic_adt_unsupported_method_reports_errors_per_specialization() -> googletest::Result<()>
{
    let test_src = r#"
            pub struct Point<T> {
                pub x: T,
                pub y: T,
            }

            impl<T> Point<T> {
                #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: must_bind=")]
                pub fn generic_method<U>(&self, _u: U) {}
            }

            pub fn create_i32_point() -> Point<i32> {
                Point { x: 1, y: 2 }
            }

            pub fn create_u32_point() -> Point<u32> {
                Point { x: 1, y: 2 }
            }
        "#;
    run_compiler_for_testing(test_src, |tcx| -> googletest::Result<()> {
        let (db, error_report, fatal_errors) =
            test_helpers::bindings_db_for_tests_with_error_report(
                tcx,
                crubit_feature::CrubitFeature::Supported | crubit_feature::CrubitFeature::Generics,
            );
        let bindings = generate_bindings::generate_bindings(&db).unwrap();
        let fatal_msg = fatal_errors.take_string();
        let i32_unsupported_msg =
            "Error generating bindings for associated function `Point::<i32>::generic_method`: \
             Generic methods are not supported";
        let u32_unsupported_msg =
            "Error generating bindings for associated function `Point::<u32>::generic_method`: \
             Generic methods are not supported";
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                ...
                template <>
                struct ... ::rust_out::Point<::std::int32_t> final {
                    public:
                        ...
                        __COMMENT__ #i32_unsupported_msg
                        ...
                };
                ...
                template <>
                struct ... ::rust_out::Point<::std::uint32_t> final {
                    public:
                        ...
                        __COMMENT__ #u32_unsupported_msg
                        ...
                };
                ...
            }
        );

        let report_json = error_report.to_json_string();
        verify_that!(report_json, contains_substring("\"name\": \"rust_out::Point::<i32>::generic_method\"")).with_failure_message(|| format!("Expected error report to contain entry for Point::<i32>::generic_method, got:\n{report_json}"))?;
        verify_that!(report_json, contains_substring("\"name\": \"rust_out::Point::<u32>::generic_method\"")).with_failure_message(|| format!("Expected error report to contain entry for Point::<u32>::generic_method, got:\n{report_json}"))?;

        verify_that!(fatal_msg, contains_substring("hard error because `#[crubit_annotate::must_bind]` was applied to \
                 `Point::<i32>::generic_method`")).with_failure_message(|| format!("Expected fatal_errors to record must_bind error for Point::<i32>::generic_method, got:\n{fatal_msg}"))?;
        verify_that!(fatal_msg, contains_substring("hard error because `#[crubit_annotate::must_bind]` was applied to \
                 `Point::<u32>::generic_method`")).with_failure_message(|| format!("Expected fatal_errors to record must_bind error for Point::<u32>::generic_method, got:\n{fatal_msg}"))?;

        Ok(())
    })?;

    Ok(())
}

#[gtest]
fn test_generic_adt_into_constructor_emits_thunk_when_src_into_is_recursive() {
    let test_src = r#"
        #![allow(dead_code)]
        pub struct Wrapper<T>(pub T);

        pub struct Target<T> {
            val: T,
        }

        impl<T> Into<Target<Wrapper<T>>> for Wrapper<T> {
            fn into(self) -> Target<Wrapper<T>> {
                Target { val: self }
            }
        }

        pub fn instantiate() -> Target<Wrapper<i32>> {
            Target { val: Wrapper(42) }
        }
    "#;
    run_compiler_for_testing(test_src, |tcx| {
        let db = test_helpers::bindings_db_for_tests_with_features(
            tcx,
            crubit_feature::CrubitFeature::Supported | crubit_feature::CrubitFeature::Generics,
            /* with_kythe_annotations= */ false,
            None,
        );
        let bindings = generate_bindings::generate_bindings(&db).unwrap();
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                ...
                template <>
                struct ... ::rust_out::Target<::rust_out::Wrapper<::std::int32_t>> final {
                    public:
                        ...
                        explicit Target(::rust_out::Wrapper<::std::int32_t> value);
                        ...
                };
                ...
            }
        );
        assert_rs_matches!(
            bindings.cc_api_impl,
            quote! {
                ...
                <::rust_out::Wrapper<i32> as ::core::convert::Into<
                    ::rust_out::Target<::rust_out::Wrapper<i32>>
                >>::into
                ...
            }
        );
    });
}

#[gtest]
fn test_generic_adt_type_arg_with_lifetime_or_hrtb_fn_ptr() {
    let test_src = r#"
        #![allow(dead_code)]
        pub struct GenericStruct<T>(pub T);

        pub struct Borrowing<'a>(pub &'a i32);

        pub fn with_borrowing_adt<'a>(x: Borrowing<'a>) -> GenericStruct<Borrowing<'a>> {
            GenericStruct(x)
        }

        pub fn with_hrtb_fn_ptr(f: extern "C" fn(&i32)) -> GenericStruct<extern "C" fn(&i32)> {
            GenericStruct(f)
        }
    "#;
    run_compiler_for_testing(test_src, |tcx| {
        let db = test_helpers::bindings_db_for_tests_with_features(
            tcx,
            crubit_feature::CrubitFeature::Supported | crubit_feature::CrubitFeature::Generics,
            /* with_kythe_annotations= */ false,
            None,
        );
        let bindings = generate_bindings::generate_bindings(&db).unwrap();
        let borrowing_err = "Error generating bindings for function `with_borrowing_adt`: \
            Error formatting function return type \
            `GenericStruct<Borrowing<'a>>`: \
            Generic type arguments containing references or lifetimes are not supported yet (b/259749095)";
        let fn_ptr_err = "Error generating bindings for function `with_hrtb_fn_ptr`: \
            Error formatting function return type \
            `GenericStruct<for<'a> extern \"C\" fn(&'a i32)>`: \
            Generic function pointers are not supported yet (b/259749023)";
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                ...
                __COMMENT__ #borrowing_err
                ...
                __COMMENT__ #fn_ptr_err
                ...
            }
        );
    });
}

#[gtest]
fn test_generate_source_location_placeholder_and_empty_spans() -> googletest::Result<()> {
    run_compiler_for_testing("", |tcx| -> googletest::Result<()> {
        let db = bindings_db_for_tests(tcx);
        verify_eq!(
            generate_bindings::generate_source_location(
                &db,
                rustc_span::def_id::LOCAL_CRATE.as_def_id()
            ),
            "unknown location"
        )?;

        Ok(())
    })?;

    run_compiler_for_testing("pub fn real_fn() {}\n", |tcx| -> googletest::Result<()> {
        let db = bindings_db_for_tests(tcx);
        let prelude_def_id = tcx
            .hir_crate_items(())
            .free_items()
            .map(|item_id| item_id.owner_id.to_def_id())
            .find(|&def_id| tcx.def_span(def_id).is_dummy())
            .expect("expected compiler-injected prelude item with placeholder span");
        verify_eq!(
            generate_bindings::generate_source_location(&db, prelude_def_id),
            "unknown location"
        )?;

        let real_def_id = find_def_id_by_name(tcx, "real_fn").to_def_id();
        verify_eq!(
            generate_bindings::generate_source_location(&db, real_def_id),
            "<crubit_unittests.rs>;l=1"
        )?;

        Ok(())
    })?;

    Ok(())
}

#[gtest]
fn test_option_and_result_multi_level_pointer_accessors_nullability() {
    let test_src = r#"
        pub struct Holder {
            pub val_opt: Option<i32>,
            pub ptr_opt: Option<*const i32>,
            pub box_ptr_opt: Option<Box<*const i32>>,
            pub mixed_res: Result<*const i32, i32>,
        }
    "#;
    test_generated_bindings(test_src, |bindings| {
        let bindings = bindings.unwrap();
        // Single-level value and pointer-bearing container specializations omit `crubit_nonnull`
        // (covered by `#pragma clang assume_nonnull`), while true pointer payloads receive
        // `crubit_nonnull` on the outer accessor pointer.
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                ...
                ::std::int32_t* some_ptr() noexcept
                ...
                ::std::int32_t const* some_const_ptr() const noexcept
                ...
            }
        );
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                ...
                ::rs::Box<::std::int32_t const* ...>* some_ptr() noexcept
                ...
                ::rs::Box<::std::int32_t const* ...> const* some_const_ptr() const noexcept
                ...
            }
        );
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                ...
                ::std::int32_t const* ... * crubit_nonnull some_ptr() noexcept
                ...
                ::std::int32_t const* ... const* crubit_nonnull some_const_ptr() const noexcept
                ...
            }
        );
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                ...
                ::std::int32_t const* ... * crubit_nonnull ok_ptr() noexcept
                ...
                ::std::int32_t const* ... const* crubit_nonnull ok_const_ptr() const noexcept
                ...
                ::std::int32_t* err_ptr() noexcept
                ...
                ::std::int32_t const* err_const_ptr() const noexcept
                ...
            }
        );
    });
}

#[gtest]
fn test_module_conflicts_with_fn_renames_module_namespace() {
    let test_src = r#"
        pub struct Shared(pub i32);

        pub fn foo() -> foo::Bar {
            foo::Bar(1)
        }

        pub mod foo {
            pub struct Bar(pub i32);
            pub fn inner_fn() {}
            pub use crate::Shared;
        }
    "#;
    test_generated_bindings(test_src, |bindings| {
        let bindings = bindings.unwrap();
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                ...
                namespace rust_out::foo_ {
                    ...
                    struct CRUBIT_INTERNAL_RUST_TYPE(":: rust_out :: foo :: Bar")
                        [[clang::trivial_abi]] Bar final {
                        ...
                    };
                    ...
                    void inner_fn();
                    ...
                }
                ...
                namespace rust_out {
                    ...
                    ::rust_out::foo_::Bar foo();
                    ...
                }
                ...
                namespace rust_out::foo_ {
                    ...
                    using Shared CRUBIT_INTERNAL_RUST_TYPE(":: rust_out :: Shared") =
                        ::rust_out::Shared;
                    ...
                }
                ...
            }
        );
        assert_rs_matches!(
            bindings.cc_api_impl,
            quote! {
                ...
                unsafe { ::rust_out::foo::inner_fn() }
                ...
            }
        );
    });
}

#[gtest]
fn test_module_conflict_chained_and_non_conflicting_annotations() {
    let test_src = r#"
        pub fn dup() {}

        pub mod dup {
            pub fn in_dup() {}
        }

        pub mod dup_ {
            pub fn in_dup_underscore() {}
        }

        #[doc = "CRUBIT_ANNOTATE: cpp_name=no_conflict_fn"]
        pub fn no_conflict() {}

        pub mod no_conflict {
            pub fn in_no_conflict() {}
        }

        #[doc = "CRUBIT_ANNOTATE: do_not_bind="]
        pub fn skipped() {}

        pub mod skipped {
            pub fn in_skipped() {}
        }

        #[macro_export]
        macro_rules! mac {
            () => {};
        }

        pub mod mac {
            pub fn in_mac() {}
        }
    "#;
    test_generated_bindings(test_src, |bindings| {
        let bindings = bindings.unwrap();
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                ...
                namespace rust_out {
                    ...
                    void dup();
                    ...
                }
                ...
            }
        );
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                ...
                namespace rust_out::dup_1 {
                    void in_dup();
                }
                ...
            }
        );
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                ...
                namespace rust_out::dup_ {
                    void in_dup_underscore();
                }
                ...
            }
        );
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                ...
                namespace rust_out {
                    ...
                    void no_conflict_fn();
                    ...
                }
                ...
            }
        );
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                ...
                namespace rust_out::no_conflict {
                    void in_no_conflict();
                }
                ...
            }
        );
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                ...
                namespace rust_out::skipped {
                    void in_skipped();
                }
                ...
            }
        );
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                ...
                namespace rust_out::mac {
                    void in_mac();
                }
                ...
            }
        );
    });
}

#[gtest]
fn test_module_and_alias_collision_resolution() {
    let test_src = r#"
        // `pub type rs_unix` yields to `pub mod unix` (which normalizes to `rs_unix`)
        // via `cc_alias_names`, leaving the module namespace unrenamed.
        #[allow(non_camel_case_types)]
        pub type rs_unix = i32;

        pub mod unix {
            pub fn in_unix() {}
        }

        // Three-way collision: `fn three_way` keeps `three_way`, `mod three_way`
        // becomes `three_way_`, and `type three_way_` yields to `three_way_1`.
        pub fn three_way() {}

        pub mod three_way {
            pub fn in_three_way() {}
        }

        #[allow(non_camel_case_types)]
        pub type three_way_ = i32;

        // Module with trailing underscore avoids `__` on collision.
        pub fn trailing_() {}

        pub mod trailing_ {
            pub fn in_trailing() {}
        }

        // Normalized module names (`linux` -> `rs_linux`, `r#struct` -> `struct_`)
        // still rename when colliding with a sibling item.
        pub fn rs_linux() {}

        pub mod linux {
            pub fn in_linux() {}
        }

        pub fn struct_() {}

        pub mod r#struct {
            pub fn in_struct() {}
        }

        // Moving `mod moved` to `moved_1` (because `mod moved_` exists) keeps
        // `moved::Inner` out of `moved_::Inner`'s C++ namespace.
        pub fn moved() {}

        pub mod moved {
            pub type Inner = i32;
        }

        pub mod moved_ {
            #[allow(non_snake_case)]
            pub fn Inner() {}
        }
    "#;
    test_generated_bindings(test_src, |bindings| {
        let bindings = bindings.unwrap();
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                ...
                namespace rust_out::rs_unix {
                    void in_unix();
                }
                ...
            }
        );
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                ...
                using rs_unix_ CRUBIT_INTERNAL_RUST_TYPE(":: rust_out :: rs_unix") = ::std::int32_t;
                ...
            }
        );
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                ...
                using three_way_1 CRUBIT_INTERNAL_RUST_TYPE(":: rust_out :: three_way_") = ::std::int32_t;
                ...
            }
        );
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                ...
                namespace rust_out::three_way_ {
                    void in_three_way();
                }
                ...
            }
        );
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                ...
                namespace rust_out::trailing_1 {
                    void in_trailing();
                }
                ...
            }
        );
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                ...
                namespace rust_out::rs_linux_ {
                    void in_linux();
                }
                ...
            }
        );
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                ...
                namespace rust_out::struct_1 {
                    void in_struct();
                }
                ...
            }
        );
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                ...
                namespace rust_out::moved_1 {
                    using Inner CRUBIT_INTERNAL_RUST_TYPE(":: rust_out :: moved :: Inner") = ::std::int32_t;
                }
                ...
            }
        );
        assert_cc_matches!(
            bindings.cc_api,
            quote! {
                ...
                namespace rust_out::moved_ {
                    void Inner();
                }
                ...
            }
        );
    });
}
