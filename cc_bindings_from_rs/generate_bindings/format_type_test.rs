// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#![feature(rustc_private)]

extern crate rustc_middle;

use code_gen_utils::format_cc_includes;
use database::TypeLocation;
use format_type::{cpp_layout_equivalent_type, is_bridged_type};
use googletest::matchers::{contains, contains_substring, eq};
use googletest::{
    expect_false, expect_true, gtest, verify_eq, verify_false, verify_that, verify_true,
    GoogleTestSupport as _,
};
use proc_macro2::TokenStream;
use query_compiler::{is_c_abi_compatible_by_value, liberate_and_deanonymize_late_bound_regions};
use quote::quote;
use run_compiler_test_support::{find_def_id_by_name, run_compiler_for_testing};
use rustc_middle::ty::{Ty, TyCtxt};
use test_helpers::{
    bindings_db_for_tests, bindings_db_for_tests_with_features,
    bindings_db_for_tests_with_ignore_symbols_from_files,
};
use token_stream_matchers::assert_cc_matches;

fn test_ty<TestFn, Expectation>(
    type_location: TypeLocation,
    testcases: &[(&str, Expectation)],
    preamble: TokenStream,
    test_fn: TestFn,
) where
    TestFn: for<'tcx> Fn(
            /* testcase_description: */ &str,
            TyCtxt<'tcx>,
            Ty<'tcx>,
            &Expectation,
        ) -> googletest::Result<()>
        + Sync,
    Expectation: Sync,
{
    for (index, (input, expected)) in testcases.iter().enumerate() {
        test_single_ty(type_location, index, input, &preamble, &|desc, tcx, ty| {
            test_fn(desc, tcx, ty, expected)
        })
        .and_log_failure();
    }
}

fn test_single_ty(
    type_location: TypeLocation,
    index: usize,
    input: &str,
    preamble: &TokenStream,
    test_fn: &(dyn for<'tcx> Fn(&str, TyCtxt<'tcx>, Ty<'tcx>) -> googletest::Result<()> + Sync),
) -> googletest::Result<()> {
    let desc = format!("test #{index}: test input: `{input}`");
    let ty_tokens: TokenStream = input.parse().unwrap();
    let input = match type_location {
        TypeLocation::FnReturn => quote! {
            #preamble
            pub fn test_function() -> #ty_tokens { unimplemented!() }
        },
        TypeLocation::FnParam { .. } => quote! {
            #preamble
            pub fn test_function(_arg: #ty_tokens) { unimplemented!() }
        },
        _ => unimplemented!(),
    };
    run_compiler_for_testing(input.to_string(), |tcx| {
        let sig_mid = {
            let def_id = find_def_id_by_name(tcx, "test_function").to_def_id();
            liberate_and_deanonymize_late_bound_regions(
                tcx,
                tcx.fn_sig(def_id).instantiate_identity(),
                def_id,
            )
        };
        let ty = match type_location {
            TypeLocation::FnReturn => sig_mid.output(),
            TypeLocation::FnParam { .. } => sig_mid.inputs()[0],
            _ => unimplemented!(),
        };
        test_fn(&desc, tcx, ty)
    })
}

/// `test_format_ret_ty_for_cc_successes` provides test coverage for cases
/// where `format_ty_for_cc` takes `TypeLocation::FnReturn` and returns
/// an `Ok(...)`.  Additional testcases are covered by
/// `test_format_ty_for_cc_successes`.
#[gtest]
fn test_format_ret_ty_for_cc_successes() {
    let testcases = [
        // ( <Rust type>, <expected C++ type> )
        ("bool", "bool"), // TyKind::Bool
        ("()", "void"),
        // TODO(b/254507801): Expect `crubit::Never` instead (see the bug for more
        // details).
        ("!", "void"),
        (
            "extern \"C\" fn (f32, f32) -> f32",
            "crubit :: type_identity_t < float (float , float) > &",
        ),
        ("core::pin::Pin<&'static i32>", "::std::int32_t const & $static"),
        ("core::pin::Pin<&'static mut i32>", "::std::int32_t & $static"),
    ];
    test_ty(
        TypeLocation::FnReturn,
        &testcases,
        quote! {},
        |desc, tcx, ty, expected| -> googletest::Result<()> {
            let actual = {
                let db = bindings_db_for_tests(tcx);
                let cc_snippet = db.format_ty_for_cc(ty, TypeLocation::FnReturn).unwrap();
                cc_snippet.tokens.to_string()
            };
            let expected = expected.parse::<TokenStream>().unwrap().to_string();
            verify_eq!(actual, expected).with_failure_message(|| format!("{desc}"))?;

            Ok(())
        },
    );
}

#[gtest]
fn test_format_ret_ty_for_cc_failures() {
    let testcases =
        [("impl Eq", "The following Rust type is not supported yet: impl std::cmp::Eq")];
    test_ty(
        TypeLocation::FnReturn,
        &testcases,
        quote! { #![feature(never_type)] },
        |desc, tcx, ty, expected_msg| -> googletest::Result<()> {
            let db = bindings_db_for_tests(tcx);
            let anyhow_err = db
                .format_ty_for_cc(ty, TypeLocation::FnReturn)
                .expect_err(&format!("Expecting error for: {desc}"));
            let actual_msg = format!("{anyhow_err:#}");
            verify_eq!(&actual_msg, *expected_msg).with_failure_message(|| format!("{desc}"))?;

            Ok(())
        },
    );
}

/// `test_format_ty_for_cc_successes` provides test coverage for cases where
/// `format_ty_for_cc` returns an `Ok(...)`.
///
/// Note that using `std::int8_t` (instead of `::std::int8_t`) has been an
/// explicit decision. The "Google C++ Style Guide" suggests to "avoid
/// nested namespaces that match well-known top-level namespaces" and "in
/// particular, [...] not create any nested std namespaces.".  It
/// seems desirable if the generated bindings conform to this aspect of the
/// style guide, because it makes things easier for *users* of these
/// bindings.
#[gtest]
fn test_format_ty_for_cc_successes() {
    struct FormatCcExpectation {
        expected_tokens: &'static str,
        expected_includes: Vec<&'static str>,
        expected_prereq_def: Option<&'static str>,
        expected_prereq_fwd_decl: Option<&'static str>,
    }

    // Helper macro to create a `FormatCcExpectation`s. Handles all a variation of
    // relevant fields (e.g. expected includes or forward decls).
    macro_rules! case {
        (rs: $input_rust_ty:expr, cc: $expected_cc_ty:expr, includes: [$($includes:expr),*], prereq_def: $expected_prereq_def:expr, prereq_fwd_decl: $expected_prereq_fwd_decl:expr) => {
            (
                $input_rust_ty,
                FormatCcExpectation {
                    expected_tokens: $expected_cc_ty,
                    expected_includes: Vec::<&'static str>::from([$($includes),*]),
                    expected_prereq_def: $expected_prereq_def,
                    expected_prereq_fwd_decl: $expected_prereq_fwd_decl,
                }
        )
        };
        (rs: $input_rust_ty:expr, cc: $expected_cc_ty:expr) => {
            case!(rs: $input_rust_ty, cc: $expected_cc_ty, includes: [], prereq_def: None, prereq_fwd_decl: None)
        };
        (rs: $input_rust_ty:expr, cc: $expected_cc_ty:expr, includes: [$($includes:expr),*]) => {
            case!(rs: $input_rust_ty, cc: $expected_cc_ty, includes: [$($includes),*], prereq_def: None, prereq_fwd_decl: None)
        };
        (rs: $input_rust_ty:expr, cc: $expected_cc_ty:expr, includes: [$($includes:expr),*], prereq_def: $expected_prereq_def:expr) => {
            case!(rs: $input_rust_ty, cc: $expected_cc_ty, includes: [$($includes),*], prereq_def: Some($expected_prereq_def), prereq_fwd_decl: None)
        };
        (rs: $input_rust_ty:expr, cc: $expected_cc_ty:expr, includes: [$($includes:expr),*], prereq_fwd_decl: $expected_prereq_fwd_decl:expr) => {
            case!(rs: $input_rust_ty, cc: $expected_cc_ty, includes: [$($includes),*], prereq_def: None, prereq_fwd_decl: Some($expected_prereq_fwd_decl))
        };
    }

    let testcases = [
        case!(rs: "bool", cc:  "bool"),
        case!(rs: "f32", cc: "float"),
        case!(rs: "f64", cc: "double"),
        case!(rs: "i8", cc: "::std::int8_t", includes: ["<cstdint>"]),
        case!(rs: "i16", cc:  "::std::int16_t", includes: ["<cstdint>"]),
        case!(rs: "i32", cc:  "::std::int32_t", includes: ["<cstdint>"]),
        case!(rs: "i64", cc:  "::std::int64_t", includes: ["<cstdint>"]),
        case!(rs: "isize", cc: "::std::intptr_t", includes: ["<cstdint>"]),
        case!(rs: "u8", cc: "::std::uint8_t", includes: ["<cstdint>"]),
        case!(rs: "u16", cc: "::std::uint16_t", includes: ["<cstdint>"]),
        case!(rs: "u32", cc: "::std::uint32_t", includes: ["<cstdint>"]),
        case!(rs: "u64", cc: "::std::uint64_t", includes: ["<cstdint>"]),
        case!(rs: "usize", cc: "::std::uintptr_t", includes: ["<cstdint>"]),
        case!(
            rs: "char",
            cc: "::rs::char_",
            includes: ["<crubit/support/for/tests/rs/char.h>"]
        ),
        case!(rs: "SomeStruct", cc: "::rust_out::SomeStruct", includes: [],  prereq_def: "SomeStruct"),
        case!(rs: "SomeEnum", cc: "::rust_out::SomeEnum", includes: [], prereq_def: "SomeEnum"),
        case!(rs: "SomeUnion", cc: "::rust_out::SomeUnion", includes: [], prereq_def: "SomeUnion"),
        case!(
            rs: "*const i32",
            cc: "::std :: int32_t const * crubit_nullable",
            includes: ["<crubit/support/for/tests/annotations_internal.h>", "<cstdint>"]
        ),
        case!(
            rs: "*mut i32",
            cc: "::std :: int32_t * crubit_nullable",
            includes: ["<crubit/support/for/tests/annotations_internal.h>", "<cstdint>"]
        ),
        case!(
            rs: "&'static i32",
            cc: "::std :: int32_t const * $static crubit_nonnull",
            includes: ["<crubit/support/for/tests/annotations_internal.h>", "<crubit/support/for/tests/lifetime_annotations.h>", "<cstdint>"]
        ),
        case!(
            rs: "&'static mut i32",
            cc: "::std :: int32_t * $static crubit_nonnull",
            includes: ["<crubit/support/for/tests/annotations_internal.h>", "<crubit/support/for/tests/lifetime_annotations.h>", "<cstdint>"]
        ),
        case!(
            rs: "&'static &'static i32",
            cc: "::std :: int32_t const * $ static crubit_nonnull const * $ static crubit_nonnull",
            includes: ["<crubit/support/for/tests/annotations_internal.h>", "<crubit/support/for/tests/lifetime_annotations.h>", "<cstdint>"]
        ),
        case!(
            rs: "::std::ptr::NonNull<i32>",
            cc: "::std :: int32_t * crubit_nonnull",
            includes: ["<crubit/support/for/tests/annotations_internal.h>", "<cstdint>"]
        ),
        // Pin<&T> and Pin<&mut T>:
        case!(
            rs: "core::pin::Pin<&i32>",
            cc: "::std :: int32_t const &",
            includes: ["<cstdint>"]
        ),
        case!(
            rs: "core::pin::Pin<&'static i32>",
            cc: "::std :: int32_t const * $static crubit_nonnull",
            includes: ["<crubit/support/for/tests/annotations_internal.h>", "<crubit/support/for/tests/lifetime_annotations.h>", "<cstdint>"]
        ),
        case!(
            rs: "core::pin::Pin<&mut i32>",
            cc: "::std :: int32_t &",
            includes: ["<cstdint>"]
        ),
        case!(
            rs: "core::pin::Pin<&'static mut i32>",
            cc: "::std :: int32_t * $static crubit_nonnull",
            includes: ["<crubit/support/for/tests/annotations_internal.h>", "<crubit/support/for/tests/lifetime_annotations.h>", "<cstdint>"]
        ),
        case!(
            rs: "::std::ptr::NonNull<core::ffi::c_void>",
            cc: "void * crubit_nonnull",
            includes: ["<crubit/support/for/tests/annotations_internal.h>"]
        ),
        case!(
            rs: "::std::ptr::NonNull<SomeStruct>",
            cc: "::rust_out::SomeStruct * crubit_nonnull",
            includes: ["<crubit/support/for/tests/annotations_internal.h>"],
            prereq_fwd_decl: "SomeStruct"
        ),
        case!(
            rs: "::std::ptr::NonNull<core::mem::MaybeUninit<i32>>",
            cc: "::std :: int32_t * crubit_nonnull",
            includes: ["<crubit/support/for/tests/annotations_internal.h>", "<cstdint>"]
        ),
        // Slice pointers:
        case!(
            rs: "*const [i8]",
            cc: "::rs::SliceRef< const ::std::int8_t>",
            includes: ["<crubit/support/for/tests/rs/slice_ref.h>", "<cstdint>"]
        ),
        case!(
            rs: "*mut [i64]",
            cc: "::rs::SliceRef< ::std::int64_t>",
            includes: ["<crubit/support/for/tests/rs/slice_ref.h>", "<cstdint>"]
        ),
        case!(
            rs: "*mut [SomeStruct]",
            cc: "::rs::SliceRef< ::rust_out::SomeStruct>",
            includes: [ "<crubit/support/for/tests/rs/slice_ref.h>"],
            // Like a pointer, `SliceRef<T>` only needs `T` to be forward-declared.
            prereq_fwd_decl: "SomeStruct"
        ),
        case!(
            rs: "&'static [i32]",
            cc: "::rs::SliceRef< const ::std::int32_t>",
            includes: ["<crubit/support/for/tests/rs/slice_ref.h>", "<cstdint>"]
        ),
        case!(
            rs: "&'static mut [i32]",
            cc: "::rs::SliceRef< ::std::int32_t>",
            includes: ["<crubit/support/for/tests/rs/slice_ref.h>", "<cstdint>"]
        ),
        case!(
            rs: "*const [*const core::ffi::c_void]",
            cc: "::rs::SliceRef< const void * crubit_nullable const >",
            includes: ["<crubit/support/for/tests/annotations_internal.h>", "<crubit/support/for/tests/rs/slice_ref.h>"]
        ),
        case!(
            rs: "*const [*mut core::ffi::c_void]",
            cc: "::rs::SliceRef< void * crubit_nullable const >",
            includes: ["<crubit/support/for/tests/annotations_internal.h>", "<crubit/support/for/tests/rs/slice_ref.h>"]
        ),
        case!(
            rs: "*mut [*const core::ffi::c_void]",
            cc: "::rs::SliceRef< const void * crubit_nullable >",
            includes: ["<crubit/support/for/tests/annotations_internal.h>", "<crubit/support/for/tests/rs/slice_ref.h>"]
        ),
        case!(
            rs: "*mut [*mut core::ffi::c_void]",
            cc: "::rs::SliceRef< void * crubit_nullable >",
            includes: ["<crubit/support/for/tests/annotations_internal.h>", "<crubit/support/for/tests/rs/slice_ref.h>"]
        ),
        case!(
            rs: "&'static [*const core::ffi::c_void]",
            cc: "::rs::SliceRef< const void * crubit_nullable const >",
            includes: ["<crubit/support/for/tests/annotations_internal.h>", "<crubit/support/for/tests/rs/slice_ref.h>"]
        ),
        case!(
            rs: "&'static [*mut core::ffi::c_void]",
            cc: "::rs::SliceRef< void * crubit_nullable const >",
            includes: ["<crubit/support/for/tests/annotations_internal.h>", "<crubit/support/for/tests/rs/slice_ref.h>"]
        ),
        case!(
            rs: "&'static mut [*const core::ffi::c_void]",
            cc: "::rs::SliceRef< const void * crubit_nullable >",
            includes: ["<crubit/support/for/tests/annotations_internal.h>", "<crubit/support/for/tests/rs/slice_ref.h>"]
        ),
        case!(
            rs: "&'static mut [*mut core::ffi::c_void]",
            cc: "::rs::SliceRef< void * crubit_nullable >",
            includes: ["<crubit/support/for/tests/annotations_internal.h>", "<crubit/support/for/tests/rs/slice_ref.h>"]
        ),
        case!(
            rs: "&'static [*const i32]",
            cc: "::rs::SliceRef< ::std::int32_t const * crubit_nullable const >",
            includes: ["<crubit/support/for/tests/annotations_internal.h>", "<crubit/support/for/tests/rs/slice_ref.h>", "<cstdint>"]
        ),
        case!(
            rs: "&'static [*mut i32]",
            cc: "::rs::SliceRef< ::std::int32_t * crubit_nullable const >",
            includes: ["<crubit/support/for/tests/annotations_internal.h>", "<crubit/support/for/tests/rs/slice_ref.h>", "<cstdint>"]
        ),
        case!(
            rs: "&'static mut [*const i32]",
            cc: "::rs::SliceRef< ::std::int32_t const * crubit_nullable >",
            includes: ["<crubit/support/for/tests/annotations_internal.h>", "<crubit/support/for/tests/rs/slice_ref.h>", "<cstdint>"]
        ),
        case!(
            rs: "&'static mut [*mut i32]",
            cc: "::rs::SliceRef< ::std::int32_t * crubit_nullable >",
            includes: ["<crubit/support/for/tests/annotations_internal.h>", "<crubit/support/for/tests/rs/slice_ref.h>", "<cstdint>"]
        ),
        case!(
            rs: "*const [ConstVoidPtr]",
            cc: "::rs::SliceRef< const void * crubit_nullable const >",
            includes: ["<crubit/support/for/tests/annotations_internal.h>", "<crubit/support/for/tests/rs/slice_ref.h>"]
        ),
        case!(
            rs: "&'static [ConstVoidPtr]",
            cc: "::rs::SliceRef< const void * crubit_nullable const >",
            includes: ["<crubit/support/for/tests/annotations_internal.h>", "<crubit/support/for/tests/rs/slice_ref.h>"]
        ),
        case!(
            rs: "&'static [Identity<*const i32>]",
            cc: "::rs::SliceRef< ::std::int32_t const * crubit_nullable const >",
            includes: ["<crubit/support/for/tests/annotations_internal.h>", "<crubit/support/for/tests/rs/slice_ref.h>", "<cstdint>"]
        ),
        // `SomeStruct` is a `fwd_decls` prerequisite (not `defs` prerequisite):
        case!(
            rs: "*mut SomeStruct",
            cc: "::rust_out::SomeStruct* crubit_nullable",
            includes: ["<crubit/support/for/tests/annotations_internal.h>"],
            prereq_fwd_decl: "SomeStruct"
        ),
        // Testing propagation of deeper/nested `fwd_decls`:
        case!(
            rs: "*mut *mut SomeStruct",
            cc: ":: rust_out :: SomeStruct * crubit_nullable * crubit_nullable",
            includes: ["<crubit/support/for/tests/annotations_internal.h>"],
            prereq_fwd_decl: "SomeStruct"
        ),
        // Testing propagation of `const` / `mut` qualifiers:
        case!(
            rs: "*mut *const f32",
            cc: "float const * crubit_nullable * crubit_nullable",
            includes: ["<crubit/support/for/tests/annotations_internal.h>"]
        ),
        case!(
            rs: "*const *mut f32",
            cc: "float * crubit_nullable const * crubit_nullable",
            includes: ["<crubit/support/for/tests/annotations_internal.h>"]
        ),
        // Rust function pointers are non-nullable, so when function pointers are used as a
        // parameter type (i.e. in `TypeLocation::FnParam`) then we can translate to
        // generate a C++ function *reference*, rather than a C++ function *pointer*.
        case!(
            rs: "extern \"C\" fn (f32, f32) -> f32",
            cc: "crubit :: type_identity_t < float (float , float) > &",
            includes: ["<crubit/support/for/tests/internal/cxx20_backports.h>"]
        ),
        // Unsafe extern "C" function pointers are, to C++, just function pointers.
        case!(
            rs: "unsafe extern \"C\" fn(f32, f32) -> f32",
            cc: "crubit :: type_identity_t < float (float , float) > &",
            includes: ["<crubit/support/for/tests/internal/cxx20_backports.h>"]
        ),
        // Nested function pointer (i.e. `TypeLocation::Other`) means that
        // we need to generate a C++ function *pointer*, rather than a C++
        // function *reference*.
        case!(
            rs: "*const extern \"C\" fn (f32, f32) -> f32",
            cc: "crubit :: type_identity_t < float (float , float) > * crubit_nonnull const * crubit_nullable",
            includes: ["<crubit/support/for/tests/annotations_internal.h>", "<crubit/support/for/tests/internal/cxx20_backports.h>"]
        ),
        // Extra parens/sugar are expected to be ignored:
        case!(rs: "(bool)", cc: "bool"),
        // References to MaybeUninit:
        case!(
            rs: "*const std::mem::MaybeUninit<i32>",
            cc: "::std :: int32_t const * crubit_nullable",
            includes: ["<crubit/support/for/tests/annotations_internal.h>", "<cstdint>"]
        ),
        case!(
            rs: "&mut std::mem::MaybeUninit<i32>",
            cc: "::std :: int32_t &",
            includes: ["<cstdint>"]
        ),
        case!(
            rs: "()",
            cc: "::std::tuple < >",
            includes: ["<tuple>"]
        ),
        case!(
            rs: "(i32,)",
            cc: "::std::tuple < ::std::int32_t>",
            includes: ["<cstdint>", "<tuple>"]
        ),
        case!(
            rs: "(i32, i32)",
            cc: "::std::tuple < ::std::int32_t, ::std::int32_t>",
            includes: ["<cstdint>", "<tuple>"]
        ),
        // TyKind::Array
        case!(
            rs: "*mut [i32; 42]",
            cc: "::std::array < ::std::int32_t, 42> * crubit_nullable",
            includes: ["<crubit/support/for/tests/annotations_internal.h>", "<array>", "<cstdint>"]
        ),
        case!(
            rs: "*const [i32; 42]",
            cc: "::std::array < ::std::int32_t, 42> const * crubit_nullable",
            includes: ["<crubit/support/for/tests/annotations_internal.h>", "<array>", "<cstdint>"]
        ),
        case!(
            rs: "[i32; 42]",
            cc: "::std::array < ::std::int32_t, 42>",
            includes: ["<array>", "<cstdint>"]
        ),
        case!(
            rs: "std::cmp::Ordering",
            cc: "::rs::core::cmp::Ordering",
            includes: ["\"fake_bindings_for_unittests/core_cc_api.h\""]
        ),
    ];
    let preamble = quote! {
        #![allow(unused_parens)]
        #![feature(register_tool)]
        #![register_tool(__crubit)]

        pub struct SomeStruct {
            pub x: i32,
            pub y: i32,
        }
        pub enum SomeEnum {
            Cartesian{x: f64, y: f64},
            Polar{angle: f64, dist: f64},
        }
        pub union SomeUnion {
            pub x: i32,
            pub y: i32,
        }

        #[allow(unused)]
        type Identity<T> = T;
        #[allow(unused)]
        type ConstVoidPtr = *const core::ffi::c_void;
    };
    test_ty(
        TypeLocation::FnParam { is_self_param: false, elided_is_output: false },
        &testcases,
        preamble,
        |desc,
         tcx,
         ty,
         FormatCcExpectation {
             expected_tokens,
             expected_includes,
             expected_prereq_def,
             expected_prereq_fwd_decl,
         }|
         -> googletest::Result<()> {
            let db = bindings_db_for_tests(tcx);
            let s = db
                .format_ty_for_cc(
                    ty,
                    TypeLocation::FnParam { is_self_param: false, elided_is_output: false },
                )
                .unwrap_or_else(|e| panic!("Failed to format type {}: {}", ty, e));
            let actual_tokens = s.tokens.to_string();
            let (actual_includes, actual_prereq_defs, actual_prereq_fwd_decls) =
                (&s.prereqs.includes, &s.prereqs.defs, &s.prereqs.fwd_decls);

            let expected_tokens = expected_tokens.parse::<TokenStream>().unwrap().to_string();
            verify_eq!(actual_tokens, expected_tokens)
                .with_failure_message(|| format!("{desc}"))?;

            verify_eq!(expected_includes.len(), actual_includes.len()).with_failure_message(|| format!("{desc}: `actual_includes` is unexpectedly not of the same length as `expected_includes`. actual_includes: {actual_includes:#?}; expected_includes: {expected_includes:#?}"))?;

            if expected_includes.len() > 0 {
                let expected_includes = expected_includes
                    .into_iter()
                    .map(|include| include.parse::<TokenStream>().unwrap())
                    .collect::<Vec<_>>();
                assert_cc_matches!(
                    format_cc_includes(actual_includes),
                    quote! { #( __HASH_TOKEN__ include #expected_includes )*}
                );
            }

            if let Some(expected_prereq_def) = expected_prereq_def {
                let expected_def_id = find_def_id_by_name(tcx, expected_prereq_def).to_def_id();
                verify_eq!(1, actual_prereq_defs.len())?;
                verify_eq!(expected_def_id, *actual_prereq_defs.iter().next().unwrap())?;
            } else {
                verify_true!(actual_prereq_defs.is_empty()).with_failure_message(|| {
                    format!("{desc}: `actual_prereq_defs` is unexpectedly non-empty")
                })?;
            }

            if let Some(expected_prereq_fwd_decl) = expected_prereq_fwd_decl {
                let expected_def_id =
                    find_def_id_by_name(tcx, expected_prereq_fwd_decl).to_def_id();
                verify_eq!(1, actual_prereq_fwd_decls.len())?;
                verify_eq!(expected_def_id, *actual_prereq_fwd_decls.iter().next().unwrap())?;
            } else {
                verify_true!(actual_prereq_fwd_decls.is_empty()).with_failure_message(|| {
                    format!("{desc}: `actual_prereq_fwd_decls` is unexpectedly non-empty")
                })?;
            }

            Ok(())
        },
    );
}

/// `test_format_ty_for_cc_failures` provides test coverage for cases where
/// `format_ty_for_cc` returns an `Err(...)`.
///
/// It seems okay to have no test coverage for now for the following types
/// (which should never be encountered when generating bindings and where
/// `format_ty_for_cc` should panic):
/// - TyKind::Closure
/// - TyKind::Error
/// - TyKind::FnDef
/// - TyKind::Infer
///
/// TODO(lukasza): Add test coverage (here and in the "for_rs" flavours)
/// for:
/// - TyKind::Bound
/// - TyKind::Dynamic (`dyn Eq`)
/// - TyKind::Foreign (`extern type T`)
/// - https://doc.rust-lang.org/beta/unstable-book/language-features/generators.html:
///   TyKind::Generator, TyKind::GeneratorWitness
/// - TyKind::Param
/// - TyKind::Placeholder
#[gtest]
fn test_format_ty_for_cc_failures() {
    let testcases = [
        // ( <Rust type>, <expected error message> )
        (
            // TODO(b/254507801): Expect `crubit::Never` instead (see the bug for more
            // details).
            "!", // TyKind::Never
            "The never type `!` is only supported as a return type (b/254507801)",
        ),
        (
            "extern \"C\" fn (&i32)", // TyKind::Ref (nested reference - underneath fn ptr)
            "Generic function pointers are not supported yet (b/259749023)",
        ),
        (
            "impl Eq", // TyKind::Alias
            "crubit.rs/errors/unsupported_type: Generic type parameter `impl Eq` is not supported without monomorphization",
        ),
        (
            "fn(i32) -> i32", // TyKind::FnPtr (default ABI = "Rust")
            "Function pointers can't have a thunk: \
             Any calling convention other than `extern \"C\"` requires a thunk",
        ),
        (
            "extern \"C\" fn (SomeStruct, f32) -> f32",
            "Function pointers can't have a thunk: Type of parameter #0 requires a thunk",
        ),
        (
            "extern \"C\" fn (f32, f32) -> SomeStruct",
            "Function pointers can't have a thunk: Return type requires a thunk",
        ),
        // TODO(b/254094650): Consider mapping this to Clang's (and GCC's) `__int128`
        // or to `absl::in128`.
        ("i128", "C++ doesn't have a standard equivalent of `i128` (b/254094650)"),
        ("u128", "C++ doesn't have a standard equivalent of `u128` (b/254094650)"),
        ("ConstGenericStruct<42>", "Generic types are not supported yet (b/259749095)"),
        ("TypeGenericStruct<u8>", "Generic types are not supported yet (b/259749095)"),
        (
            // This double-checks that TyKind::Adt(..., substs) are present
            // even if the type parameter argument is not explicitly specified
            // (here it comes from the default: `...Struct<T = u8>`).
            "TypeGenericStruct",
            "Generic types are not supported yet (b/259749095)",
        ),
        (
            "core::alloc::LayoutError",
            "Failed to format type for the definition of `std::alloc::LayoutError`: \
             Zero-sized types (ZSTs) are not supported (b/258259459)",
        ),
        (
            "::std::ptr::NonNull<[i32]>",
            "NonNull with unsized pointee `[i32]` is not supported",
        ),
    ];
    let preamble = quote! {
        #![feature(never_type)]

        #[repr(C)]
        pub struct SomeStruct {
            pub x: i32,
            pub y: i32,
        }

        pub struct ConstGenericStruct<const N: usize> {
            pub arr: [u8; N],
        }

        pub struct TypeGenericStruct<T = u8> {
            pub t: T,
        }
    };
    test_ty(
        TypeLocation::FnParam { is_self_param: false, elided_is_output: false },
        &testcases,
        preamble,
        |desc, tcx, ty, expected_msg| -> googletest::Result<()> {
            let db = bindings_db_for_tests(tcx);
            let anyhow_err = db
                .format_ty_for_cc(
                    ty,
                    TypeLocation::FnParam { is_self_param: false, elided_is_output: false },
                )
                .expect_err(&format!("Expecting error for: {desc}"));
            let actual_msg = format!("{anyhow_err:#}");
            verify_eq!(&actual_msg, *expected_msg).with_failure_message(|| format!("{desc}"))?;

            Ok(())
        },
    );
}

#[gtest]
fn test_format_ty_for_rs_successes() {
    // Test coverage for cases where `format_ty_for_rs` returns an `Ok(...)`.
    let testcases = [
        // ( <Rust type>, <expected Rust spelling for ..._cc_api_impl.rs> )
        ("bool", "bool"),
        ("f32", "f32"),
        ("f64", "f64"),
        ("i8", "i8"),
        ("i16", "i16"),
        ("i32", "i32"),
        ("i64", "i64"),
        ("i128", "i128"),
        ("isize", "isize"),
        ("u8", "u8"),
        ("u16", "u16"),
        ("u32", "u32"),
        ("u64", "u64"),
        ("u128", "u128"),
        ("usize", "usize"),
        ("char", "char"),
        ("!", "!"),
        ("()", "()"),
        ("[i32; 2]", "[i32; 2]"),
        // ADTs:
        ("SomeStruct", "::rust_out::SomeStruct"),
        ("SomeEnum", "::rust_out::SomeEnum"),
        ("SomeUnion", "::rust_out::SomeUnion"),
        // Type from another crate:
        ("std::cmp::Ordering", "::core::cmp::Ordering"),
        // `const` and `mut` pointers:
        ("*const i32", "*const i32"),
        ("*mut i32", "*mut i32"),
        // References:
        ("&i32", "& '__anon1 i32"),
        ("&mut i32", "& '__anon1 mut i32"),
        ("&'_ i32", "& '__anon1 i32"),
        ("&'static i32", "& 'static i32"),
        // Pointer to an ADT:
        ("*mut SomeStruct", "* mut :: rust_out :: SomeStruct"),
        ("extern \"C\" fn(i32) -> i32", "extern \"C\" fn(i32) -> i32"),
        // Pointer to a Slice:
        ("*mut [i32]", "*mut [i32]"),
        // str reference:
        ("&'static str", "& 'static str"),
        // MaybeUninit (spelled through `::core` so it also resolves in `#![no_std]` crates):
        ("&'static std::mem::MaybeUninit<i32>", "& 'static ::core::mem::MaybeUninit < i32 >"),
        (
            "&'static mut std::mem::MaybeUninit<i32>",
            "& 'static mut ::core::mem::MaybeUninit < i32 >",
        ),
        ("*const std::mem::MaybeUninit<i32>", "*const ::core::mem::MaybeUninit<i32>"),
        ("*mut std::mem::MaybeUninit<i32>", "*mut ::core::mem::MaybeUninit<i32>"),
        ("std::ptr::NonNull<i32>", "::core::ptr::NonNull<i32>"),
        ("std::ptr::NonNull<SomeStruct>", "::core::ptr::NonNull< ::rust_out::SomeStruct >"),
        (
            "std::ptr::NonNull<std::mem::MaybeUninit<i32>>",
            "::core::ptr::NonNull< ::core::mem::MaybeUninit<i32> >",
        ),
        ("core::pin::Pin<&i32>", "::core::pin::Pin< & '__anon1 i32 >"),
        ("core::pin::Pin<&'static i32>", "::core::pin::Pin< & 'static i32 >"),
        ("core::pin::Pin<&mut i32>", "::core::pin::Pin< & '__anon1 mut i32 >"),
        ("core::pin::Pin<&'static mut i32>", "::core::pin::Pin< & 'static mut i32 >"),
        ("LifetimeGenericStruct<'static>", "::rust_out::LifetimeGenericStruct< 'static >"),
    ];
    let preamble = quote! {
        #![feature(never_type)]

        pub struct SomeStruct {
            pub x: i32,
        }
        pub enum SomeEnum {
            Cartesian{x: f64, y: f64},
            Polar{angle: f64, dist: f64},
        }
        pub union SomeUnion {
            pub x: i32,
            pub y: i32,
        }
        pub struct LifetimeGenericStruct<'a> {
            pub reference: &'a u8,
        }
    };
    test_ty(
        TypeLocation::FnParam { is_self_param: false, elided_is_output: false },
        &testcases,
        preamble,
        |desc, tcx, ty, expected_tokens| -> googletest::Result<()> {
            let db = bindings_db_for_tests(tcx);
            let actual_tokens = db.format_ty_for_rs(ty).unwrap().to_string();
            let expected_tokens = expected_tokens.parse::<TokenStream>().unwrap().to_string();
            verify_eq!(actual_tokens, expected_tokens)
                .with_failure_message(|| format!("{desc}"))?;

            Ok(())
        },
    );
}

#[gtest]
fn test_format_ty_for_rs_failures() {
    // This test provides coverage for cases where `format_ty_for_rs` returns an
    // `Err(...)`.
    let testcases = [
        // ( <Rust type>, <expected error message> )
        (
            "impl Eq", // TyKind::Alias
            "crubit.rs/errors/unsupported_type: Generic type parameter `impl Eq` is not supported without monomorphization",
        ),
        (
            "CppTypeConstGenericStruct<42>",
            "crubit.rs/errors/unsupported_type: `const`-generic ADTs are not supported yet (b/259749095)",
        ),
        (
            "ConstGenericStruct<42>",
            "crubit.rs/errors/unsupported_type: `const`-generic ADTs are not supported yet (b/259749095)",
        ),
    ];
    let preamble = quote! {
        #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=CppTypeConstGenericStruct")]
        pub struct CppTypeConstGenericStruct<const N: usize> {
            pub arr: [u8; N],
        }
        pub struct ConstGenericStruct<const N: usize> {
            pub arr: [u8; N],
        }
    };
    test_ty(
        TypeLocation::FnParam { is_self_param: false, elided_is_output: false },
        &testcases,
        preamble,
        |desc, tcx, ty, expected_err| -> googletest::Result<()> {
            let db = bindings_db_for_tests_with_features(
                tcx,
                crubit_feature::CrubitFeature::Supported | crubit_feature::CrubitFeature::Generics,
                /* with_kythe_annotations= */ false,
                None,
            );
            let anyhow_err =
                db.format_ty_for_rs(ty).expect_err(&format!("Expecting error for: {desc}"));
            let actual_err = format!("{anyhow_err:#}");
            verify_eq!(&actual_err, *expected_err).with_failure_message(|| format!("{desc}"))?;

            Ok(())
        },
    );
}

fn rvalue_reference_preamble() -> TokenStream {
    quote! {
        pub struct SomeStruct {
            pub x: i32,
        }
        pub mod ctor {
            pub struct RvalueReference<'a, T: ?Sized>(pub &'a mut T);
        }
    }
}

#[gtest]
fn test_format_ty_for_cc_rvalue_reference_param() {
    // Test as a top-level parameter (location = FnParam) which formats as "SomeStruct &&".
    test_ty(
        TypeLocation::FnParam { is_self_param: false, elided_is_output: false },
        &[("ctor::RvalueReference<'static, SomeStruct>", "::rust_out::SomeStruct &&")],
        rvalue_reference_preamble(),
        |desc, tcx, ty, expected| -> googletest::Result<()> {
            let db = bindings_db_for_tests(tcx);
            let cc_snippet = db
                .format_ty_for_cc(
                    ty,
                    TypeLocation::FnParam { is_self_param: false, elided_is_output: false },
                )
                .unwrap();
            let parsed_expected = expected.parse::<TokenStream>().unwrap().to_string();
            verify_eq!(cc_snippet.tokens.to_string(), parsed_expected)
                .with_failure_message(|| format!("{desc}"))?;

            Ok(())
        },
    );
}

#[gtest]
fn test_format_ty_for_cc_rvalue_reference_return() {
    test_ty(
        TypeLocation::FnReturn,
        &[("ctor::RvalueReference<'static, SomeStruct>", "::rust_out::SomeStruct &&")],
        rvalue_reference_preamble(),
        |desc, tcx, ty, expected| -> googletest::Result<()> {
            let db = bindings_db_for_tests(tcx);
            let cc_snippet = db.format_ty_for_cc(ty, TypeLocation::FnReturn).unwrap();
            let parsed_expected = expected.parse::<TokenStream>().unwrap().to_string();
            verify_eq!(cc_snippet.tokens.to_string(), parsed_expected)
                .with_failure_message(|| format!("{desc}"))?;

            Ok(())
        },
    );
}

#[gtest]
fn test_format_ty_for_cc_template_arg_integer_types() {
    test_ty(
        TypeLocation::FnParam { is_self_param: false, elided_is_output: false },
        &[("usize", "::std :: uint64_t"), ("isize", "::std::int64_t")],
        quote! {},
        |desc, tcx, ty, &expected_cc_ty| -> googletest::Result<()> {
            let db = bindings_db_for_tests(tcx);
            let cc_snippet = db.format_ty_for_cc(ty, TypeLocation::TemplateArg).unwrap();
            let parsed_expected = expected_cc_ty.parse::<TokenStream>().unwrap().to_string();
            verify_eq!(cc_snippet.tokens.to_string(), parsed_expected)
                .with_failure_message(|| format!("{desc}"))?;

            Ok(())
        },
    );
}
#[gtest]
fn test_format_ty_for_cc_const_array() {
    let test_src = quote! {
        pub const ARR: [i32; 42] = [0; 42];
    };
    run_compiler_for_testing(test_src.to_string(), |tcx| {
        let def_id = find_def_id_by_name(tcx, "ARR").to_def_id();
        let ty = generate_bindings::normalize_ty(
            tcx,
            tcx.param_env(def_id),
            tcx.type_of(def_id).instantiate_identity(),
        );
        let db = bindings_db_for_tests(tcx);
        let cc_snippet = db.format_ty_for_cc(ty, TypeLocation::Const).unwrap();
        assert_cc_matches!(cc_snippet.tokens, quote! { ::std::array<::std::int32_t, 42> });
        assert_cc_matches!(
            format_cc_includes(&cc_snippet.prereqs.includes),
            quote! {
                __HASH_TOKEN__ include <array>
                __HASH_TOKEN__ include <cstdint>
            }
        );
    });
}

fn unique_ptr_preamble() -> TokenStream {
    quote! {
        pub mod operator {
            pub unsafe trait Delete {
                unsafe fn delete(p: *mut Self);
            }
        }

        #[repr(C)]
        pub struct StructWithDelete {
            pub x: i32,
        }
        unsafe impl crate::operator::Delete for StructWithDelete {
            unsafe fn delete(_p: *mut Self) {}
        }

        #[repr(C)]
        pub struct StructWithoutDelete {
            pub x: i32,
        }

        pub mod cc_std {
            pub mod std {
                #[allow(non_camel_case_types)]
                #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type = ::std::unique_ptr<{T}>")]
                #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: include_path = <memory>")]
                #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible = ")]
                pub struct unique_ptr<T>(pub *mut T);

                #[allow(non_camel_case_types)]
                #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type = ::std::unique_ptr<{T}>")]
                #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: include_path = <memory>")]
                #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible = ")]
                pub struct virtual_unique_ptr<T: crate::operator::Delete>(pub *mut T);

                pub unsafe trait SupportsNullable {}
                unsafe impl<T> SupportsNullable for unique_ptr<T> {}
                unsafe impl<T: crate::operator::Delete> SupportsNullable for virtual_unique_ptr<T> {}

                #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type = {Ptr} crubit_nullable")]
                #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: include_path = <crubit/support/annotations_internal.h>")]
                pub struct Nullable<Ptr>(pub Ptr);
            }
        }
    }
}

#[gtest]
fn test_format_ty_for_cc_unique_ptr_without_delete_succeeds() {
    test_ty(
        TypeLocation::FnParam { is_self_param: false, elided_is_output: false },
        &[(
            "cc_std::std::unique_ptr<StructWithoutDelete>",
            "::std::unique_ptr<::rust_out::StructWithoutDelete> crubit_nonnull",
        )],
        unique_ptr_preamble(),
        |desc, tcx, ty, expected| -> googletest::Result<()> {
            let db = bindings_db_for_tests(tcx);
            let cc_snippet = db
                .format_ty_for_cc(
                    ty,
                    TypeLocation::FnParam { is_self_param: false, elided_is_output: false },
                )
                .unwrap();
            let parsed_expected = expected.parse::<TokenStream>().unwrap().to_string();
            verify_eq!(cc_snippet.tokens.to_string(), parsed_expected)
                .with_failure_message(|| format!("{desc}"))?;

            Ok(())
        },
    );
}

#[gtest]
fn test_format_ty_for_cc_virtual_unique_ptr_with_delete_succeeds() {
    test_ty(
        TypeLocation::FnParam { is_self_param: false, elided_is_output: false },
        &[(
            "cc_std::std::virtual_unique_ptr<StructWithDelete>",
            "::std::unique_ptr<::rust_out::StructWithDelete> crubit_nonnull",
        )],
        unique_ptr_preamble(),
        |desc, tcx, ty, expected| -> googletest::Result<()> {
            let db = bindings_db_for_tests(tcx);
            let cc_snippet = db
                .format_ty_for_cc(
                    ty,
                    TypeLocation::FnParam { is_self_param: false, elided_is_output: false },
                )
                .unwrap();
            let parsed_expected = expected.parse::<TokenStream>().unwrap().to_string();
            verify_eq!(cc_snippet.tokens.to_string(), parsed_expected)
                .with_failure_message(|| format!("{desc}"))?;

            Ok(())
        },
    );
}

#[gtest]
fn test_format_ty_for_cc_unique_ptr_with_delete_fails() {
    test_ty(
        TypeLocation::FnParam { is_self_param: false, elided_is_output: false },
        &[(
            "cc_std::std::unique_ptr<StructWithDelete>",
            "crubit.rs/errors/delete: `StructWithDelete` implements the `Delete` trait and cannot be used in a `unique_ptr`. Use `virtual_unique_ptr` instead.",
        )],
        unique_ptr_preamble(),
        |desc, tcx, ty, expected_err| -> googletest::Result<()> {
            let db = bindings_db_for_tests(tcx);
            let anyhow_err = db
                .format_ty_for_cc(
                    ty,
                    TypeLocation::FnParam { is_self_param: false, elided_is_output: false },
                )
                .expect_err(&format!("Expecting error for: {desc}"));
            let actual_err = format!("{anyhow_err:#}");
            verify_eq!(&actual_err, *expected_err).with_failure_message(|| format!("{desc}"))?;

Ok(())
},
    );
}

#[gtest]
fn test_format_ty_for_cc_nullable_unique_ptr_succeeds() {
    test_ty(
        TypeLocation::FnParam { is_self_param: false, elided_is_output: false },
        &[
            (
                "cc_std::std::Nullable<cc_std::std::unique_ptr<StructWithoutDelete>>",
                "::std::unique_ptr<::rust_out::StructWithoutDelete> crubit_nullable",
            ),
            (
                "cc_std::std::Nullable<cc_std::std::virtual_unique_ptr<StructWithDelete>>",
                "::std::unique_ptr<::rust_out::StructWithDelete> crubit_nullable",
            ),
        ],
        unique_ptr_preamble(),
        |desc, tcx, ty, expected| -> googletest::Result<()> {
            let db = bindings_db_for_tests(tcx);
            let cc_snippet = db
                .format_ty_for_cc(
                    ty,
                    TypeLocation::FnParam { is_self_param: false, elided_is_output: false },
                )
                .unwrap();
            let parsed_expected = expected.parse::<TokenStream>().unwrap().to_string();
            verify_eq!(cc_snippet.tokens.to_string(), parsed_expected)
                .with_failure_message(|| format!("{desc}"))?;

            Ok(())
        },
    );
}

#[gtest]
fn test_format_ty_for_cc_nullable_unique_ptr_with_delete_fails() {
    test_ty(
        TypeLocation::FnParam { is_self_param: false, elided_is_output: false },
        &[(
            "cc_std::std::Nullable<cc_std::std::unique_ptr<StructWithDelete>>",
            "`cc_std::std::unique_ptr<StructWithDelete>` has no layout-compatible C++ type, \
             but is used as a generic parameter\n  crubit.rs/errors/delete: \
             `StructWithDelete` implements the `Delete` trait and cannot be used in a \
             `unique_ptr`. Use `virtual_unique_ptr` instead.",
        )],
        unique_ptr_preamble(),
        |desc, tcx, ty, expected_err| -> googletest::Result<()> {
            let db = bindings_db_for_tests(tcx);
            let anyhow_err = db
                .format_ty_for_cc(
                    ty,
                    TypeLocation::FnParam { is_self_param: false, elided_is_output: false },
                )
                .expect_err(&format!("Expecting error for: {desc}"));
            let actual_err = format!("{anyhow_err:#}");
            verify_eq!(&actual_err, *expected_err).with_failure_message(|| format!("{desc}"))?;

            Ok(())
        },
    );
}

/// A bare smart pointer is non-null, so it is spelled with `crubit_nonnull`. `Nullable<Ptr>`
/// carries only its own `crubit_nullable` annotation, not also the bare pointer's.
#[gtest]
fn test_format_ty_for_cc_smart_pointers() {
    test_ty(
        TypeLocation::FnParam { is_self_param: false, elided_is_output: false },
        &[
            (
                "cc_std::std::unique_ptr<StructWithoutDelete>",
                "::std::unique_ptr<::rust_out::StructWithoutDelete> crubit_nonnull",
            ),
            (
                "cc_std::std::virtual_unique_ptr<StructWithDelete>",
                "::std::unique_ptr<::rust_out::StructWithDelete> crubit_nonnull",
            ),
            (
                "cc_std::std::Nullable<cc_std::std::unique_ptr<StructWithoutDelete>>",
                "::std::unique_ptr<::rust_out::StructWithoutDelete> crubit_nullable",
            ),
            (
                "cc_std::std::Nullable<cc_std::std::virtual_unique_ptr<StructWithDelete>>",
                "::std::unique_ptr<::rust_out::StructWithDelete> crubit_nullable",
            ),
        ],
        unique_ptr_preamble(),
        |desc, tcx, ty, expected| -> googletest::Result<()> {
            let db = bindings_db_for_tests(tcx);
            let cc_snippet = db
                .format_ty_for_cc(
                    ty,
                    TypeLocation::FnParam { is_self_param: false, elided_is_output: false },
                )
                .unwrap();
            let parsed_expected = expected.parse::<TokenStream>().unwrap().to_string();
            verify_eq!(cc_snippet.tokens.to_string(), parsed_expected)
                .with_failure_message(|| format!("{desc}"))?;

            Ok(())
        },
    );
}

#[gtest]
fn test_format_ty_for_cc_option_box() {
    // `Box<T>` is not C++-movable, so `Option<Box<T>>` is not bridged to `std::optional` even in
    // a bridgeable location; it is spelled with the layout-compatible `::rs::Option` instead.
    let location = TypeLocation::FnReturn;
    test_ty(
        location,
        &[("Option<Box<i32>>", ":: rs :: Option < :: rs :: Box < :: std :: int32_t > >")],
        quote! {},
        |desc, tcx, ty, expected| -> googletest::Result<()> {
            let db = bindings_db_for_tests(tcx);
            let cc_snippet = db.format_ty_for_cc(ty, location).unwrap();
            let parsed_expected = expected.parse::<TokenStream>().unwrap().to_string();
            verify_eq!(cc_snippet.tokens.to_string(), parsed_expected)
                .with_failure_message(|| format!("{desc}"))?;

            Ok(())
        },
    );
}

#[gtest]
fn test_format_ty_for_cc_ignored_symbols_fails() {
    let preamble = quote! {
        pub struct IgnoredStruct {
            pub x: i32,
        }
    };
    test_ty(
        TypeLocation::FnParam { is_self_param: false, elided_is_output: false },
        &[(
            "IgnoredStruct",
            "`IgnoredStruct` does not receive bindings because it is defined in an \
            additional Rust source on a `rust_api_from_cpp` rule. See \
            crubit.rs/cpp/best_practices#types-in-srcs-do-not-receive-cpp-bindings.",
        )],
        preamble,
        |desc, tcx, ty, expected_err| -> googletest::Result<()> {
            let mut ignore_files = std::collections::HashSet::new();
            ignore_files.insert(std::path::PathBuf::from("<crubit_unittests.rs>"));
            let db = bindings_db_for_tests_with_ignore_symbols_from_files(tcx, ignore_files);
            let anyhow_err = db
                .format_ty_for_cc(
                    ty,
                    TypeLocation::FnParam { is_self_param: false, elided_is_output: false },
                )
                .expect_err(&format!("Expecting error for: {desc}"));
            let actual_err = format!("{anyhow_err:#}");
            verify_eq!(&actual_err, *expected_err).with_failure_message(|| format!("{desc}"))?;

            Ok(())
        },
    );
}

/// `Vec` and `Result` are never bridged types: they are rendered as `::rs::Vec` and
/// `::rs::Result` template specializations. `is_bridged_type` must therefore report them as
/// `None` regardless of `always_specialize_generics_in_cpp_api_from_rust`. Otherwise a type
/// such as `Vec<SomeProto>`, whose element type is a bridged type that is not layout-compatible,
/// would be rejected before the specialization gets a chance to be formed.
// TODO(b/523234159): Delete this test as it will no longer be needed.
#[gtest]
fn test_is_bridged_type_never_bridges_vec_or_result() {
    let preamble = quote! {
        #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type = cpp_ns::CppType")]
        #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: include_path = cpp_ns/cpp_type.h")]
        #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: rust_to_cpp_converter = convert_rust_to_cpp_type")]
        #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_to_rust_converter = convert_cpp_to_rust_type")]
        pub struct BridgedRustType {
            pub x: i32,
        }
    };
    let supported = crubit_feature::CrubitFeature::Supported;
    for features in [
        supported.into(),
        supported | crubit_feature::CrubitFeature::AlwaysSpecializeGenericsInCppApiFromRust,
    ] {
        test_ty(
            TypeLocation::FnParam { is_self_param: false, elided_is_output: false },
            &[("Vec<BridgedRustType>", ()), ("Result<BridgedRustType, ()>", ())],
            preamble.clone(),
            |desc, tcx, ty, ()| {
                let db = bindings_db_for_tests_with_features(
                    tcx, features, /* with_kythe_annotations= */ false, None,
                );
                match is_bridged_type(&db, ty) {
                    Ok(None) => Ok(()),
                    Ok(Some(_)) => panic!("Expecting a non-bridged type for: {desc}"),
                    Err(err) => panic!("Unexpected error for: {desc}: {err:#}"),
                }
            },
        );
    }
}

#[gtest]
fn test_cpp_layout_equivalent_type_is_not_bridged_type() {
    let preamble = quote! {
        #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type = cpp_ns::LayoutEquivalentType")]
        #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: include_path = cpp_ns/layout_equivalent_type.h")]
        pub struct LayoutEquivalentRustType {
            pub x: i32,
        }

        #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type = cpp_ns::BridgedType")]
        #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: include_path = cpp_ns/bridged_type.h")]
        #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: rust_to_cpp_converter = convert_rust_to_cpp_type")]
        #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_to_rust_converter = convert_cpp_to_rust_type")]
        pub struct BridgedRustType {
            pub x: i32,
        }
    };
    test_ty(
        TypeLocation::FnParam { is_self_param: false, elided_is_output: false },
        &[("LayoutEquivalentRustType", true), ("BridgedRustType", false)],
        preamble,
        |desc, tcx, ty, &expect_layout_equivalent| -> googletest::Result<()> {
            let db = bindings_db_for_tests(tcx);
            verify_eq!(
                cpp_layout_equivalent_type(&db, ty).unwrap().is_some(),
                expect_layout_equivalent
            )
            .with_failure_message(|| format!("cpp_layout_equivalent_type for {desc}"))?;
            verify_eq!(is_bridged_type(&db, ty).unwrap().is_some(), !expect_layout_equivalent)
                .with_failure_message(|| format!("is_bridged_type for {desc}"))?;

            Ok(())
        },
    );
}

#[gtest]
fn test_repr_transparent_cpp_type_is_not_c_abi_compatible_by_value_without_same_abi(
) -> googletest::Result<()> {
    let preamble = quote! {
        #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type = cpp_ns::LayoutEquivalentType")]
        #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: include_path = cpp_ns/layout_equivalent_type.h")]
        #[repr(transparent)]
        pub struct TransparentLayoutEquivalentRustType {
            pub ptr: *mut core::ffi::c_void,
        }

        #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type = cpp_ns::SameAbiType")]
        #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: include_path = cpp_ns/same_abi_type.h")]
        #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: same_abi =")]
        #[repr(transparent)]
        pub struct TransparentSameAbiRustType {
            pub ptr: *mut core::ffi::c_void,
        }

        #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type = const cpp_ns::CppType*")]
        #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: include_path = cpp_ns/cpp_type.h")]
        #[repr(transparent)]
        pub struct TransparentCppPointerRustType {
            pub ptr: *const core::ffi::c_void,
        }
    };
    test_ty(
        TypeLocation::FnParam { is_self_param: false, elided_is_output: false },
        &[
            ("TransparentLayoutEquivalentRustType", false),
            ("TransparentSameAbiRustType", true),
            ("TransparentCppPointerRustType", true),
        ],
        preamble,
        |desc, tcx, ty, &expect_c_abi_compatible| -> googletest::Result<()> {
            let db = bindings_db_for_tests(tcx);
            verify_eq!(is_c_abi_compatible_by_value(&db, ty), expect_c_abi_compatible)
                .with_failure_message(|| format!("is_c_abi_compatible_by_value for {desc}"))?;

            Ok(())
        },
    );

    Ok(())
}

#[gtest]
fn test_format_ty_for_cc_iterator_item_references() {
    let default_features = crubit_feature::CrubitFeature::Supported;
    let enabled_features = default_features | crubit_feature::CrubitFeature::IteratorItemReferences;

    for (
        location,
        expected_disabled_imm,
        expected_disabled_mut,
        expected_enabled_imm,
        expected_enabled_mut,
    ) in [
        (
            TypeLocation::IteratorItem,
            "::std::int32_t const * $static crubit_nonnull",
            "::std::int32_t * $static crubit_nonnull",
            "::std::int32_t const & $static",
            "::std::int32_t & $static",
        ),
        (
            TypeLocation::Other,
            "::std::int32_t const * $static crubit_nonnull",
            "::std::int32_t * $static crubit_nonnull",
            "::std::int32_t const * $static crubit_nonnull",
            "::std::int32_t * $static crubit_nonnull",
        ),
        (
            TypeLocation::TemplateArg,
            "::std::int32_t const * $static crubit_nonnull",
            "::std::int32_t * $static crubit_nonnull",
            "::std::int32_t const * $static crubit_nonnull",
            "::std::int32_t * $static crubit_nonnull",
        ),
    ] {
        test_ty(
            TypeLocation::FnParam { is_self_param: false, elided_is_output: false },
            &[
                ("&'static i32", (expected_disabled_imm, expected_enabled_imm)),
                ("&'static mut i32", (expected_disabled_mut, expected_enabled_mut)),
            ],
            quote! {},
            |desc, tcx, ty, &(expected_disabled, expected_enabled)| -> googletest::Result<()> {
                let db_disabled = bindings_db_for_tests_with_features(
                    tcx,
                    default_features.into(),
                    /* with_kythe_annotations= */ false,
                    None,
                );
                let cc_disabled = db_disabled.format_ty_for_cc(ty, location).unwrap();
                let parsed_disabled = expected_disabled.parse::<TokenStream>().unwrap().to_string();
                verify_eq!(cc_disabled.tokens.to_string(), parsed_disabled)
                    .with_failure_message(|| format!("disabled {desc}"))?;

                let db_enabled = bindings_db_for_tests_with_features(
                    tcx,
                    enabled_features,
                    /* with_kythe_annotations= */ false,
                    None,
                );
                let cc_enabled = db_enabled.format_ty_for_cc(ty, location).unwrap();
                let parsed_enabled = expected_enabled.parse::<TokenStream>().unwrap().to_string();
                verify_eq!(cc_enabled.tokens.to_string(), parsed_enabled)
                    .with_failure_message(|| format!("enabled {desc}"))?;

                Ok(())
            },
        );
    }
}

#[gtest]
fn test_admits_movable() {
    let default_features = crubit_feature::CrubitFeature::Supported.into();
    let movable_ret_features = crubit_feature::CrubitFeature::Supported
        | crubit_feature::CrubitFeature::MovableReturnValues;

    for features in [default_features, movable_ret_features] {
        expect_true!(TypeLocation::FnParam { is_self_param: false, elided_is_output: false }
            .admits_movable(features));
        expect_true!(TypeLocation::FnParam { is_self_param: true, elided_is_output: true }
            .admits_movable(features));
        expect_true!(TypeLocation::NestedBridgeable.admits_movable(features));
        expect_false!(TypeLocation::Const.admits_movable(features));
        expect_false!(TypeLocation::TemplateArg.admits_movable(features));
        expect_false!(TypeLocation::OptionArg.admits_movable(features));
        expect_false!(TypeLocation::IteratorItem.admits_movable(features));
        expect_false!(TypeLocation::ClosureReturn.admits_movable(features));
        expect_false!(TypeLocation::Other.admits_movable(features));
        expect_false!(TypeLocation::Field.admits_movable(features));
    }

    expect_false!(TypeLocation::FnReturn.admits_movable(default_features));
    expect_true!(TypeLocation::FnReturn.admits_movable(movable_ret_features));
}

#[gtest]
fn test_format_ty_for_rs_cpp_specialization_alias() {
    let preamble = quote! {
        pub mod internal {
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type = cpp_ns::MyStatusOr<{T}>")]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: include_path = cpp_ns/my_status.h")]
            #[repr(C)]
            pub struct MyStatusOr<T> {
                pub has_value: bool,
                pub value: T,
            }
        }

        #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type = cpp_ns::MyStatus")]
        #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: include_path = cpp_ns/my_status.h")]
        #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: specializes_cpp_type =")]
        pub type MyStatus = internal::MyStatusOr<()>;

        mod private_mod {
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type = cpp_ns::MyStatusOr<{T}>")]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: include_path = cpp_ns/my_status.h")]
            #[repr(C)]
            pub struct UnexportedStatusOr<T> {
                pub has_value: bool,
                pub value: T,
            }
        }

        #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type = cpp_ns::MyStatus")]
        #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: include_path = cpp_ns/my_status.h")]
        #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: specializes_cpp_type =")]
        #[allow(private_interfaces)]
        pub type ReexportedStatusOnly = private_mod::UnexportedStatusOr<()>;
    };
    test_ty(
        TypeLocation::FnReturn,
        &[
            ("MyStatus", ":: rust_out :: internal :: MyStatusOr < () >"),
            ("internal::MyStatusOr<i32>", ":: rust_out :: internal :: MyStatusOr < i32 >"),
            ("ReexportedStatusOnly", ":: rust_out :: ReexportedStatusOnly"),
        ],
        preamble,
        |desc, tcx, ty, expected| -> googletest::Result<()> {
            let db = bindings_db_for_tests(tcx);
            let actual = db.format_ty_for_rs(ty).unwrap().to_string();
            let expected = expected.parse::<TokenStream>().unwrap().to_string();
            verify_eq!(actual, expected).with_failure_message(|| format!("{desc}"))?;

            Ok(())
        },
    );
}

#[gtest]
fn test_format_cc_type_is_pointer() {
    let preamble = quote! {
        #[repr(C)]
        pub struct SomeStruct {
            pub x: i32,
        }

        pub mod ctor {
            pub struct RvalueReference<'a, T: ?Sized>(pub &'a mut T);
        }

        pub mod cc_std {
            pub mod std {
                #[allow(non_camel_case_types)]
                #[cfg_attr(not(doc), doc="CRUBIT_ANNOTATE: cpp_type = ::std::unique_ptr<{T}>")]
                #[cfg_attr(not(doc), doc="CRUBIT_ANNOTATE: include_path = <memory>")]
                #[cfg_attr(not(doc), doc="CRUBIT_ANNOTATE: cpp_move_constructible = ")]
                pub struct unique_ptr<T>(pub *mut T);

                pub unsafe trait SupportsNullable {}
                unsafe impl<T> SupportsNullable for unique_ptr<T> {}
                unsafe impl SupportsNullable for crate::MovableLayoutPtr {}

                #[cfg_attr(not(doc), doc="CRUBIT_ANNOTATE: cpp_type = {Ptr} crubit_nullable")]
                #[cfg_attr(not(doc), doc="CRUBIT_ANNOTATE: include_path = <crubit/support/annotations_internal.h>")]
                #[cfg_attr(not(doc), doc="CRUBIT_ANNOTATE: cpp_move_constructible = ")]
                #[repr(transparent)]
                pub struct Nullable<Ptr>(pub Ptr);
            }
        }

        #[cfg_attr(not(doc), doc="CRUBIT_ANNOTATE: cpp_type = CppType*")]
        #[cfg_attr(not(doc), doc="CRUBIT_ANNOTATE: include_path = cpp_ns/cpp_type.h")]
        #[derive(Clone, Copy)]
        #[repr(transparent)]
        pub struct MovableLayoutPtr(*mut core::ffi::c_void);

        #[cfg_attr(not(doc), doc="CRUBIT_ANNOTATE: cpp_type = CppType*")]
        #[cfg_attr(not(doc), doc="CRUBIT_ANNOTATE: include_path = cpp_ns/cpp_type.h")]
        #[repr(transparent)]
        pub struct NonMovableLayoutPtr(*mut core::ffi::c_void);
        impl Drop for NonMovableLayoutPtr {
            fn drop(&mut self) {}
        }

        #[cfg_attr(not(doc), doc="CRUBIT_ANNOTATE: cpp_type = CppType*")]
        #[cfg_attr(not(doc), doc="CRUBIT_ANNOTATE: include_path = cpp_ns/cpp_type.h")]
        #[cfg_attr(not(doc), doc="CRUBIT_ANNOTATE: cpp_to_rust_converter = cpp_ptr_to_rust")]
        #[cfg_attr(not(doc), doc="CRUBIT_ANNOTATE: rust_to_cpp_converter = rust_to_cpp_ptr")]
        #[repr(transparent)]
        pub struct BridgedPtr(*mut core::ffi::c_void);

        #[cfg_attr(not(doc), doc="CRUBIT_ANNOTATE: cpp_type = CppType")]
        #[cfg_attr(not(doc), doc="CRUBIT_ANNOTATE: include_path = cpp_ns/cpp_type.h")]
        #[cfg_attr(not(doc), doc="CRUBIT_ANNOTATE: cpp_to_rust_converter = cpp_val_to_rust")]
        #[cfg_attr(not(doc), doc="CRUBIT_ANNOTATE: rust_to_cpp_converter = rust_to_cpp_val")]
        pub struct BridgedVal(pub i32);

        pub mod spec_internal {
            #[cfg_attr(not(doc), doc="CRUBIT_ANNOTATE: cpp_type = cpp_ns::Generic<{T}>")]
            #[cfg_attr(not(doc), doc="CRUBIT_ANNOTATE: include_path = cpp_ns/generic.h")]
            #[repr(transparent)]
            pub struct Generic<T>(pub *mut T);
        }

        #[cfg_attr(not(doc), doc="CRUBIT_ANNOTATE: cpp_type = cpp_ns::SpecialPtr*")]
        #[cfg_attr(not(doc), doc="CRUBIT_ANNOTATE: include_path = cpp_ns/generic.h")]
        #[cfg_attr(not(doc), doc="CRUBIT_ANNOTATE: specializes_cpp_type =")]
        pub type SpecializedPtr = spec_internal::Generic<i32>;

        #[cfg_attr(not(doc), doc="CRUBIT_ANNOTATE: cpp_type = cpp_ns::SpecialVal")]
        #[cfg_attr(not(doc), doc="CRUBIT_ANNOTATE: include_path = cpp_ns/generic.h")]
        #[cfg_attr(not(doc), doc="CRUBIT_ANNOTATE: specializes_cpp_type =")]
        pub type SpecializedVal = spec_internal::Generic<u32>;
    };

    let fn_param = TypeLocation::FnParam { is_self_param: false, elided_is_output: false };
    let fn_return = TypeLocation::FnReturn;
    let cases: &[(&str, &[(TypeLocation, bool)])] = &[
        ("i32", &[(TypeLocation::Other, false)]),
        ("*const i32", &[(fn_param, true)]),
        ("*mut core::mem::MaybeUninit<i32>", &[(TypeLocation::Other, true)]),
        ("*const [i32]", &[(fn_param, false)]),
        ("&'static [i32]", &[(fn_param, false)]),
        ("&'static str", &[(fn_param, false)]),
        ("&i32", &[(fn_param, false)]),
        ("&'static i32", &[(fn_return, false), (fn_param, true), (TypeLocation::Field, true)]),
        ("core::pin::Pin<&i32>", &[(fn_param, false)]),
        (
            "core::pin::Pin<&'static i32>",
            &[(fn_return, false), (fn_param, true), (TypeLocation::Field, true)],
        ),
        ("core::ptr::NonNull<i32>", &[(fn_param, true)]),
        (
            "ctor::RvalueReference<'static, SomeStruct>",
            &[(fn_param, false), (fn_return, false), (TypeLocation::Field, true)],
        ),
        (
            "extern \"C\" fn(i32) -> i32",
            &[
                (fn_param, false),
                (fn_return, false),
                (TypeLocation::Const, false),
                (TypeLocation::Field, true),
                (TypeLocation::OptionArg, true),
            ],
        ),
        ("std::boxed::Box<i32>", &[(TypeLocation::Field, false)]),
        ("core::option::Option<*const i32>", &[(TypeLocation::Field, false), (fn_return, false)]),
        ("MovableLayoutPtr", &[(fn_param, true), (TypeLocation::OptionArg, true)]),
        (
            "NonMovableLayoutPtr",
            &[(fn_return, true), (TypeLocation::Other, true), (fn_param, false)],
        ),
        ("core::pin::Pin<NonMovableLayoutPtr>", &[(fn_return, true), (fn_param, false)]),
        ("cc_std::std::unique_ptr<SomeStruct>", &[(fn_param, false)]),
        ("cc_std::std::Nullable<cc_std::std::unique_ptr<SomeStruct>>", &[(fn_param, false)]),
        ("cc_std::std::Nullable<MovableLayoutPtr>", &[(fn_param, true)]),
        ("BridgedPtr", &[(fn_return, true)]),
        ("BridgedVal", &[(fn_return, false)]),
        ("SpecializedPtr", &[(fn_return, true)]),
        ("SpecializedVal", &[(fn_return, false)]),
    ];

    test_ty(fn_param, cases, preamble, |desc, tcx, ty, expectations| -> googletest::Result<()> {
        let db = bindings_db_for_tests_with_features(
            tcx,
            crubit_feature::CrubitFeature::Supported | crubit_feature::CrubitFeature::Generics,
            /* with_kythe_annotations= */ false,
            None,
        );
        for &(location, expected_is_pointer) in *expectations {
            let formatted = db.format_cc_type(ty, location).unwrap_or_else(|e| {
                panic!("format_cc_type failed for {desc} at {location:?}: {e:#}")
            });
            verify_eq!(formatted.is_pointer, expected_is_pointer).with_failure_message(|| {
                format!("{desc} at {location:?} formatted as `{}`", formatted.snippet.tokens)
            })?;
        }

        Ok(())
    });
}

#[gtest]
fn test_format_ty_for_cc_bridged_pointer_types_get_crubit_nullable() {
    let preamble = quote! {
        #[doc="CRUBIT_ANNOTATE: cpp_type = const cpp_ns::CppType*"]
        #[doc="CRUBIT_ANNOTATE: include_path = cpp_ns/cpp_type.h"]
        #[repr(transparent)]
        pub struct LayoutEquivalentCppPtr {
            pub ptr: *const core::ffi::c_void,
        }

        #[doc="CRUBIT_ANNOTATE: cpp_type = cpp_ns::CppType*"]
        #[doc="CRUBIT_ANNOTATE: include_path = cpp_ns/cpp_type.h"]
        #[doc="CRUBIT_ANNOTATE: rust_to_cpp_converter = convert_rust_to_cpp"]
        #[doc="CRUBIT_ANNOTATE: cpp_to_rust_converter = convert_cpp_to_rust"]
        pub struct ConvertibleCppPtr {
            pub ptr: *mut core::ffi::c_void,
        }
    };
    test_ty(
        TypeLocation::FnParam { is_self_param: false, elided_is_output: false },
        &[
            ("LayoutEquivalentCppPtr", "const cpp_ns :: CppType * crubit_nullable"),
            ("ConvertibleCppPtr", "cpp_ns :: CppType * crubit_nullable"),
        ],
        preamble,
        |desc, tcx, ty, expected| -> googletest::Result<()> {
            let db = bindings_db_for_tests(tcx);
            let actual = db
                .format_ty_for_cc(
                    ty,
                    TypeLocation::FnParam { is_self_param: false, elided_is_output: false },
                )
                .unwrap();
            let expected = expected.parse::<TokenStream>().unwrap().to_string();
            verify_eq!(actual.tokens.to_string(), expected)
                .with_failure_message(|| format!("{desc}"))?;
            verify_that!(
                actual.prereqs.includes,
                contains(eq(&db.support_header("annotations_internal.h")))
            )
            .with_failure_message(|| {
                format!("expected annotations_internal.h include for {desc}")
            })?;

            Ok(())
        },
    );
}

#[gtest]
fn test_format_ty_for_cc_rejects_non_bitwise_relocatable_by_value() {
    let preamble = quote! {
        #[doc = "CRUBIT_ANNOTATE: cpp_type=::MockDynamic"]
        #[repr(C)]
        pub struct MockDynamic {
            _data: usize,
            _pin: std::marker::PhantomPinned,
        }
        impl Drop for MockDynamic {
            fn drop(&mut self) {}
        }

        pub struct StructWithDynamic {
            pub dynamic: MockDynamic,
        }
    };
    for location in [
        TypeLocation::FnParam { is_self_param: false, elided_is_output: false },
        TypeLocation::FnReturn,
    ] {
        test_ty(
            location,
            &[
                (
                    "StructWithDynamic",
                    "crubit.rs/errors/unsupported_type: Type `StructWithDynamic` cannot be passed \
                     or returned by value because it is neither C++ move-constructible nor \
                     bitwise-relocatable",
                ),
                (
                    "MockDynamic",
                    "crubit.rs/errors/unsupported_type: Type `MockDynamic` cannot be passed \
                     or returned by value because it is neither C++ move-constructible nor \
                     bitwise-relocatable",
                ),
            ],
            preamble.clone(),
            |desc, tcx, ty, expected_err| -> googletest::Result<()> {
                let db = bindings_db_for_tests(tcx);
                let err = db
                    .format_ty_for_cc(ty, location)
                    .expect_err(&format!("Expecting error for: {desc}"));
                verify_eq!(format!("{err:#}"), *expected_err)
                    .with_failure_message(|| format!("{desc}"))?;

                Ok(())
            },
        );
        let expected_ref = if matches!(location, TypeLocation::FnParam { .. }) {
            ":: rust_out :: StructWithDynamic const * $ static crubit_nonnull"
        } else {
            ":: rust_out :: StructWithDynamic const & $ static"
        };
        let expected_box =
            if location.admits_movable(crubit_feature::CrubitFeature::Supported.into()) {
                ":: rs :: Movable < :: rs :: Box < :: rust_out :: StructWithDynamic > >"
            } else {
                ":: rs :: Box < :: rust_out :: StructWithDynamic >"
            };
        test_ty(
            location,
            &[
                ("&'static StructWithDynamic", expected_ref),
                ("Box<StructWithDynamic>", expected_box),
            ],
            preamble.clone(),
            |desc, tcx, ty, expected| -> googletest::Result<()> {
                let db = bindings_db_for_tests(tcx);
                let actual = db.format_ty_for_cc(ty, location).unwrap().tokens.to_string();
                let expected = expected.parse::<TokenStream>().unwrap().to_string();
                verify_eq!(actual, expected).with_failure_message(|| format!("{desc}"))?;

                Ok(())
            },
        );
    }
}

#[gtest]
fn test_cpp_layout_equivalent_variant() -> googletest::Result<()> {
    let test_src = r#"
        #![feature(custom_inner_attributes, register_tool)]
        #![register_tool(crubit_annotate)]
        #![recursion_limit = "512"]
        pub mod cc_std {
            pub mod std {
                pub mod coproduct {
                    pub enum CNil {}
                    pub enum Coproduct<H, T> {
                        Inl(H),
                        Inr(T),
                    }
                }

                #[doc="CRUBIT_ANNOTATE: cpp_type = ::std::variant<{Ts...}>"]
                #[doc="CRUBIT_ANNOTATE: include_path = <variant>"]
                #[repr(C)]
                pub struct variant<Ts> {
                    pub raw: Ts,
                    pub index: u8,
                }

                #[doc="CRUBIT_ANNOTATE: cpp_type = ::std::variant<{Ts...}>"]
                #[doc="CRUBIT_ANNOTATE: include_path = <variant>"]
                #[repr(C)]
                pub struct trivial_variant<Ts> {
                    pub raw: Ts,
                    pub index: u8,
                }
            }
        }

        use cc_std::std::coproduct::{CNil, Coproduct};

        type C1<Tail> = Coproduct<i32, Tail>;
        type C4<Tail> = C1<C1<C1<C1<Tail>>>>;
        type C16<Tail> = C4<C4<C4<C4<Tail>>>>;
        type C64<Tail> = C16<C16<C16<C16<Tail>>>>;
        type Coproduct254 = C64<C64<C64<C16<C16<C16<C4<C4<C4<C1<C1<CNil>>>>>>>>>>>;
        type Coproduct255 = C1<Coproduct254>;

        pub mod user_types {
            pub struct NonMovable {
                _field: i32,
            }
            impl Drop for NonMovable {
                fn drop(&mut self) {}
            }

            pub struct CNil(pub NonMovable);
            pub struct Coproduct<const N: usize>(pub [NonMovable; N]);
        }

        pub struct SomeStruct {
            pub v: cc_std::std::variant<(i32, f64)>,
            pub t: cc_std::std::trivial_variant<(i32, f64)>,
            pub coproduct_v: cc_std::std::variant<Coproduct<i32, Coproduct<f64, CNil>>>,
            pub non_list: cc_std::std::variant<i32>,
            pub bad_tail: cc_std::std::variant<Coproduct<i32, u32>>,
            pub empty_tuple: cc_std::std::variant<()>,
            pub empty_cnil: cc_std::std::variant<CNil>,
            pub max_arity: cc_std::std::variant<Coproduct254>,
            pub too_many: cc_std::std::variant<Coproduct255>,
            pub user_cnil_variant: cc_std::std::variant<user_types::CNil>,
            pub user_cnil: user_types::CNil,
            pub user_coproduct: user_types::Coproduct<1>,
            pub non_movable_coproduct: Coproduct<user_types::NonMovable, CNil>,
        }
    "#;
    run_compiler_for_testing(test_src, |tcx| -> googletest::Result<()> {
        let db = bindings_db_for_tests(tcx);
        let struct_def_id = find_def_id_by_name(tcx, "SomeStruct");
        let adt_def = tcx.adt_def(struct_def_id);
        let fields = &adt_def.non_enum_variant().fields;
        let field_ty = |idx: usize| {
            tcx.type_of(fields.iter().nth(idx).unwrap().did)
                .instantiate_identity()
                .skip_normalization()
        };

        let formatted_v = db.format_cc_type(field_ty(0), TypeLocation::Other).unwrap();
        verify_eq!(
            formatted_v.snippet.tokens.to_string(),
            ":: std :: variant <:: std :: int32_t , double >"
        )?;

        let formatted_t = db.format_cc_type(field_ty(1), TypeLocation::Other).unwrap();
        verify_eq!(
            formatted_t.snippet.tokens.to_string(),
            ":: std :: variant <:: std :: int32_t , double >"
        )?;

        let formatted_coproduct = db.format_cc_type(field_ty(2), TypeLocation::Other).unwrap();
        verify_eq!(
            formatted_coproduct.snippet.tokens.to_string(),
            ":: std :: variant <:: std :: int32_t , double >"
        )?;
        verify_true!(db.is_cpp_move_constructible(field_ty(2)))?;

        let non_list_err = db.format_cc_type(field_ty(3), TypeLocation::Other).unwrap_err();
        verify_that!(non_list_err.to_string(), contains_substring("Unable to splat"))
            .with_failure_message(|| {
                format!("unexpected error for non-list type: {non_list_err:#}")
            })?;

        let bad_tail_err = db.format_cc_type(field_ty(4), TypeLocation::Other).unwrap_err();
        verify_that!(bad_tail_err.to_string(), contains_substring("Unable to splat"))
            .with_failure_message(|| {
                format!("unexpected error for invalid Coproduct tail: {bad_tail_err:#}")
            })?;

        let empty_tuple_err = db.format_cc_type(field_ty(5), TypeLocation::Other).unwrap_err();
        verify_that!(
            empty_tuple_err.to_string(),
            contains_substring("std::variant must have between 1 and 254 types, got 0")
        )
        .with_failure_message(|| {
            format!("unexpected error for empty tuple variant: {empty_tuple_err:#}")
        })?;

        let empty_cnil_err = db.format_cc_type(field_ty(6), TypeLocation::Other).unwrap_err();
        verify_that!(
            empty_cnil_err.to_string(),
            contains_substring("std::variant must have between 1 and 254 types, got 0")
        )
        .with_failure_message(|| {
            format!("unexpected error for CNil variant: {empty_cnil_err:#}")
        })?;

        verify_true!(db.format_cc_type(field_ty(7), TypeLocation::Other).is_ok())?;

        let too_many_err = db.format_cc_type(field_ty(8), TypeLocation::Other).unwrap_err();
        verify_that!(
            too_many_err.to_string(),
            contains_substring("std::variant must have between 1 and 254 types, got 255")
        )
        .with_failure_message(|| {
            format!("unexpected error for 255-element variant: {too_many_err:#}")
        })?;

        let user_cnil_err = db.format_cc_type(field_ty(9), TypeLocation::Other).unwrap_err();
        verify_that!(
            user_cnil_err.to_string(),
            contains_substring("expected a tuple or `Coproduct<..., CNil>`")
        )
        .with_failure_message(|| {
            format!("unexpected error for user-defined CNil: {user_cnil_err:#}")
        })?;

        verify_false!(db.is_cpp_move_constructible(field_ty(10)))?;
        verify_false!(db.is_cpp_move_constructible(field_ty(11)))?;
        verify_false!(db.is_cpp_move_constructible(field_ty(12)))?;

        Ok(())
    })?;

    Ok(())
}

fn vector_preamble() -> TokenStream {
    quote! {
        pub mod cc_std {
            pub mod std {
                #[allow(non_camel_case_types)]
                #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type = ::std::vector<{T}>")]
                #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: include_path = <vector>")]
                #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible = ")]
                #[repr(C)]
                pub struct vector<T> {
                    pub begin: *const T,
                    pub len: usize,
                    pub capacity: usize,
                }
            }
        }

        pub mod user_types {
            #[allow(non_camel_case_types)]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type = ::my_ns::vector<{T}>")]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: include_path = my_ns/vector.h")]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible = ")]
            #[repr(C)]
            pub struct vector<T> {
                pub ptr: *const T,
            }
        }

        pub type BoolAlias = bool;
        pub type BoolVectorAlias = cc_std::std::vector<bool>;

        pub trait AssocBool {
            type Elem;
        }
        pub struct HasAssocBool;
        impl AssocBool for HasAssocBool {
            type Elem = bool;
        }
    }
}

#[gtest]
fn test_format_ty_for_cc_vector_non_bool_and_user_vector_succeed() {
    let location = TypeLocation::FnParam { is_self_param: false, elided_is_output: false };
    test_ty(
        location,
        &[
            ("cc_std::std::vector<i32>", "::std::vector<::std::int32_t>"),
            ("cc_std::std::vector<u8>", "::std::vector<::std::uint8_t>"),
            ("&cc_std::std::vector<i32>", "::std::vector<::std::int32_t> const&"),
            ("user_types::vector<bool>", "::my_ns::vector<bool>"),
        ],
        vector_preamble(),
        |desc, tcx, ty, expected| -> googletest::Result<()> {
            let db = bindings_db_for_tests(tcx);
            let cc_snippet = db.format_ty_for_cc(ty, location).unwrap();
            let parsed_expected = expected.parse::<TokenStream>().unwrap().to_string();
            verify_eq!(cc_snippet.tokens.to_string(), parsed_expected)
                .with_failure_message(|| format!("{desc}"))?;

            Ok(())
        },
    );
}

#[gtest]
fn test_format_ty_for_cc_vector_bool_fails() -> googletest::Result<()> {
    let expected_sub =
        "crubit.rs/errors/unsupported_type: `cc_std::std::vector<bool>` is not layout-compatible \
         with C++'s bit-packed `std::vector<bool>` specialization.";
    let preamble = vector_preamble();
    let input = quote! {
        #preamble
        pub fn test_function(
            _by_val: cc_std::std::vector<bool>,
            _bool_alias: cc_std::std::vector<BoolAlias>,
            _vec_alias: BoolVectorAlias,
            _assoc_bool: cc_std::std::vector<<HasAssocBool as AssocBool>::Elem>,
            _shared_ref: &cc_std::std::vector<bool>,
            _mut_ref: &mut cc_std::std::vector<bool>,
            _const_ptr: *const cc_std::std::vector<bool>,
            _mut_ptr: *mut cc_std::std::vector<bool>,
            _non_null: core::ptr::NonNull<cc_std::std::vector<bool>>,
            _pin_ref: core::pin::Pin<&cc_std::std::vector<bool>>,
            _pin_mut: core::pin::Pin<&mut cc_std::std::vector<bool>>,
            _pin_box: core::pin::Pin<Box<cc_std::std::vector<bool>>>,
            _boxed: Box<cc_std::std::vector<bool>>,
            _option: Option<cc_std::std::vector<bool>>,
            _option_nested_vec: Option<cc_std::std::vector<cc_std::std::vector<bool>>>,
            _result: Result<cc_std::std::vector<bool>, i32>,
            _rs_vec: Vec<cc_std::std::vector<bool>>,
            _nested_vec: cc_std::std::vector<cc_std::std::vector<bool>>,
            _array: [cc_std::std::vector<bool>; 2],
            _slice: &[cc_std::std::vector<bool>],
            _tuple: (cc_std::std::vector<bool>, i32),
            _fn_ptr: extern "C" fn(*const cc_std::std::vector<bool>),
        ) {
            unimplemented!()
        }

        pub fn test_callable(_cb: &dyn Fn(cc_std::std::vector<bool>)) {
            unimplemented!()
        }
    };
    run_compiler_for_testing(input.to_string(), |tcx| -> googletest::Result<()> {
        let db = bindings_db_for_tests(tcx);
        let def_id = find_def_id_by_name(tcx, "test_function").to_def_id();
        let sig_mid = liberate_and_deanonymize_late_bound_regions(
            tcx,
            tcx.fn_sig(def_id).instantiate_identity(),
            def_id,
        );
        for ty in sig_mid.inputs() {
            for location in [
                TypeLocation::FnParam { is_self_param: false, elided_is_output: false },
                TypeLocation::FnReturn,
                TypeLocation::Field,
                TypeLocation::Other,
            ] {
                let anyhow_err = db
                    .format_ty_for_cc(*ty, location)
                    .expect_err(&format!("Expecting error for: `{ty}` at `{location:?}`"));
                let actual_err = format!("{anyhow_err:#}");
                verify_that!(actual_err, contains_substring(expected_sub)).with_failure_message(|| format!("Unexpected error for `{ty}` at `{location:?}`:\n  actual: {actual_err}\n  expected substring: {expected_sub}"))?;
            }
        }

        let callable_def_id = find_def_id_by_name(tcx, "test_callable").to_def_id();
        let callable_sig = liberate_and_deanonymize_late_bound_regions(
            tcx,
            tcx.fn_sig(callable_def_id).instantiate_identity(),
            callable_def_id,
        );
        let callable_ty = callable_sig.inputs()[0];
        let callable_err = db
            .format_ty_for_cc(
                callable_ty,
                TypeLocation::FnParam { is_self_param: false, elided_is_output: false },
            )
            .expect_err("Expecting error for callable taking vector<bool>");
        let actual_callable_err = format!("{callable_err:#}");
        verify_that!(actual_callable_err, contains_substring(expected_sub)).with_failure_message(|| format!("Unexpected error for `{callable_ty}`:\n  actual: {actual_callable_err}\n  expected substring: {expected_sub}"))?;

        Ok(())
    })?;

    Ok(())
}

#[gtest]
fn test_cpp_layout_equivalent_type_rejects_vector_bool() {
    let expected_sub =
        "crubit.rs/errors/unsupported_type: `cc_std::std::vector<bool>` is not layout-compatible \
         with C++'s bit-packed `std::vector<bool>` specialization.";
    let location = TypeLocation::FnParam { is_self_param: false, elided_is_output: false };
    test_ty(
        location,
        &[("cc_std::std::vector<bool>", ()), ("core::pin::Pin<cc_std::std::vector<bool>>", ())],
        vector_preamble(),
        |desc, tcx, ty, ()| -> googletest::Result<()> {
            let db = bindings_db_for_tests(tcx);
            let err = cpp_layout_equivalent_type(&db, ty)
                .expect_err(&format!("Expecting cpp_layout_equivalent_type error for: {desc}"));
            let actual_err = format!("{err:#}");
            verify_that!(actual_err, contains_substring(expected_sub))
                .with_failure_message(|| format!("Unexpected error for `{desc}`: {actual_err}"))?;

            Ok(())
        },
    );
}
