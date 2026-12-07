// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
#![cfg(test)]

use arc_anyhow::Result;
use cc_api::new_database;
use database::db::Interner;
use error_report::{ErrorReport, FatalErrors, SourceLanguage};
use googletest::matchers::contains_substring;
use googletest::{assert_that, expect_that, expect_true, gtest};
use ir_matchers::assert_ir_matches;
use ir_testing::{make_test_ir_dependency, retrieve_record};
use lifetime_defaults_transform::{
    lifetime_defaults_transform, record_lifetime_arity, BindingContext,
};
use multiplatform_ir_testing::ir_proto_from_assumed_lifetimes_cc;
use quote::quote;
use std::rc::Rc;
use test_generators::TestDbFactory;

fn transform_ir(ir: ir::IR) -> Result<ir::IR> {
    let factory = TestDbFactory::new(ir);
    lifetime_defaults_transform(&factory.make_db(), factory.ir())
}

fn transform_from_proto(proto: &ir::ir_generated::IR) -> Result<ir::IR> {
    transform_ir(make_test_ir_dependency(proto, Some("assume_lifetimes"))?)
}

fn expect_fatal_transform_error(cc: &str) -> String {
    let proto = ir_proto_from_assumed_lifetimes_cc(cc).unwrap();
    let err = transform_from_proto(&proto).expect_err("Expected fatal transform error");
    expect_true!(error_report::is_fatal(&err), "Expected fatal error, got: {err}");
    err.to_string()
}

#[gtest]
fn test_fn_with_no_unbound_lifetimes_is_unchanged() -> Result<()> {
    let proto = ir_proto_from_assumed_lifetimes_cc(
        r#"
      LIFETIME_PARAMS("a")
      int& $a f(int& $a i1, int& $a i2);
      "#,
    )?;

    let dir = transform_from_proto(&proto)?;
    assert_ir_matches!(
        dir,
        quote! {
            Func {
                cc_name: "f",
                rs_name: "f", ...
                return_type: CcType { ... explicit_lifetimes: ["a"] ... }, ...
                params: [
                    FuncParam {
                        type_: CcType { ... explicit_lifetimes: ["a"] ... },
                        identifier: "i1", ...
                    },
                    FuncParam {
                        type_: CcType { ... explicit_lifetimes: ["a"] ... },
                        identifier: "i2", ...
                    },
                ],
                ...
                lifetime_inputs: ["a"],
                ...
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_no_change_if_binder_is_already_added_to_function() -> Result<()> {
    let proto = ir_proto_from_assumed_lifetimes_cc(
        r#"
      int& $a f(int& $a i1, int& $a i2);
      "#,
    )?;

    let dir = transform_from_proto(&proto)?;
    assert_ir_matches!(
        dir,
        quote! {
            Func {
                cc_name: "f",
                rs_name: "f", ...
                return_type: CcType { ... explicit_lifetimes: ["a"] ... }, ...
                params: [
                    FuncParam {
                        type_: CcType { ... explicit_lifetimes: ["a"] ... },
                        identifier: "i1", ...
                    },
                    FuncParam {
                        type_: CcType { ... explicit_lifetimes: ["a"] ... },
                        identifier: "i2", ...
                    },
                ],
                ...
                lifetime_inputs: ["a"],
                ...
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_unique_lifetime_ascribed_to_single_ref() -> Result<()> {
    let proto = ir_proto_from_assumed_lifetimes_cc(
        r#"
      void f(int& i1);
      "#,
    )?;

    let dir = transform_from_proto(&proto)?;
    assert_ir_matches!(
        dir,
        quote! {
            Func {
                cc_name: "f",
                rs_name: "f", ...
                params: [
                    FuncParam {
                        type_: CcType { ... explicit_lifetimes: ["i1"] ... },
                       identifier: "i1", ...
                    }
                ],
                ...
                lifetime_inputs: ["i1"],
                ...
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_unbound_return_lifetime_with_unrelated_param_is_fatal_error() -> Result<()> {
    let err = expect_fatal_transform_error(
        r#"
      int& $b f(int& $a i1);
      "#,
    );
    expect_that!(err, contains_substring("lifetime `'b'` in return type of `f` is not bound"));
    Ok(())
}

#[gtest]
fn test_unique_lifetime_returned_for_single_ref() -> Result<()> {
    let proto = ir_proto_from_assumed_lifetimes_cc(
        r#"
      int& f(int& i1);
      "#,
    )?;

    let dir = transform_from_proto(&proto)?;
    assert_ir_matches!(
        dir,
        quote! {
            Func {
                cc_name: "f",
                rs_name: "f", ...
                return_type: CcType { ... explicit_lifetimes: ["i1"] ... }, ...
                params: [
                    FuncParam {
                        type_: CcType { ... explicit_lifetimes: ["i1"] ... },
                        identifier: "i1", ...
                    }
                ],
                ...
                lifetime_inputs: ["i1"],
                ...
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_unknown_lifetime_inhibits_default_lifetimes() -> Result<()> {
    let proto = ir_proto_from_assumed_lifetimes_cc(
        r#"
      int& f(int& $unknown i1);
      "#,
    )?;

    let dir = transform_from_proto(&proto)?;
    assert_ir_matches!(
        dir,
        quote! {
            Func {
                cc_name: "f",
                rs_name: "f", ...
                return_type: CcType { ... explicit_lifetimes: [] ... }, ...
                params: [
                    FuncParam {
                        type_: CcType { ... explicit_lifetimes: [] ... },
                        identifier: "i1", ...
                    }
                ],
                ...
                lifetime_inputs: [],
                ...
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_no_lifetime_returned_for_distinct_ref_parameters() -> Result<()> {
    let proto = ir_proto_from_assumed_lifetimes_cc(
        r#"
      int& f(int& i1, int& i2);
      "#,
    )?;

    let dir = transform_from_proto(&proto)?;
    assert_ir_matches!(
        dir,
        quote! {
            Func {
                cc_name: "f",
                rs_name: "f", ...
                return_type: CcType { ... explicit_lifetimes: [] ... }, ...
                params: [
                    FuncParam {
                        type_: CcType { ... explicit_lifetimes: ["i1"] ... },
                        identifier: "i1", ...
                    },
                    FuncParam {
                        type_: CcType { ... explicit_lifetimes: ["i2"] ... },
                        identifier: "i2", ...
                    },
                ],
                ...
                lifetime_inputs: ["i1", "i2"],
                ...
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_no_lifetime_assigned_for_nullary_fn() -> Result<()> {
    let proto = ir_proto_from_assumed_lifetimes_cc(
        r#"
      int& f();
      "#,
    )?;

    let dir = transform_from_proto(&proto)?;
    assert_ir_matches!(
        dir,
        quote! {
            Func {
                cc_name: "f",
                rs_name: "f", ...
                return_type: CcType { ... explicit_lifetimes: [] ... }, ...
                params: [],
                lifetime_params: [],
                ...
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_lifetimebound_param_with_decl_type() -> Result<()> {
    let proto = ir_proto_from_assumed_lifetimes_cc(
        r#"
      struct S {};
      S f(S i1 [[clang::lifetimebound]]);
      "#,
    )?;

    let dir = transform_from_proto(&proto)?;
    assert_ir_matches!(
        dir,
        quote! {
            Func {
                cc_name: "f",
                rs_name: "f", ...
                return_type: CcType { ... explicit_lifetimes: [] ... }, ...
                ...
                params: [
                    FuncParam {
                       type_: CcType { ... explicit_lifetimes: [] ... },
                       identifier: "i1", ...
                       ...
                       clang_lifetimebound: true,
                       ...
                    }
                ],
                ...
                lifetime_inputs: [],
                ...
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_lifetimebound_param_with_existing_rust_type_return() -> Result<()> {
    // Regression test for b/572982724: an existing Rust type (such as
    // `absl::StatusOr<absl::string_view>` under `CRUBIT_NEW_STATUS`) returned from a function with
    // `[[clang::lifetimebound]]` parameters used to fail with "Existing Rust types unhandled for
    // lifetimes".
    let proto = ir_proto_from_assumed_lifetimes_cc(
        r#"
      namespace std {
        template<typename T> struct char_traits {};
        template<typename T, typename Traits> struct basic_string_view {};
        using string_view = basic_string_view<char, char_traits<char>>;
      }
      namespace crubit::rust_type {
        template <typename...> struct Args {};
      }
      template <typename T>
      struct [[clang::annotate("crubit_internal_rust_type", "::status::absl::NewStatusOr<{}>",
                               crubit::rust_type::Args<T>())]] StatusOr final {
        T value;
      };
      StatusOr<std::string_view> f(std::string_view sv1 [[clang::lifetimebound]],
                                   std::string_view sv2 [[clang::lifetimebound]],
                                   std::string_view other);
      "#,
    )?;

    let dir = transform_from_proto(&proto)?;
    assert_ir_matches!(
        dir,
        quote! {
            Func {
                cc_name: "f",
                rs_name: "f", ...
                return_type: CcType { ... explicit_lifetimes: [] ... }, ...
                ...
                params: [
                    FuncParam {
                       type_: CcType { ... explicit_lifetimes: ["sv1"] ... },
                       identifier: "sv1", ...
                       ...
                       clang_lifetimebound: true,
                       ...
                    },
                    FuncParam {
                       type_: CcType { ... explicit_lifetimes: ["sv2"] ... },
                       identifier: "sv2", ...
                       ...
                       clang_lifetimebound: true,
                       ...
                    },
                    FuncParam {
                       type_: CcType { ... explicit_lifetimes: ["other"] ... },
                       identifier: "other", ...
                       ...
                       clang_lifetimebound: false,
                       ...
                    },
                ],
                ...
                lifetime_inputs: ["sv1", "sv2", "other"],
                ...
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_lifetimebound_param_with_existing_rust_type_with_lifetime_params() -> Result<()> {
    let proto = ir_proto_from_assumed_lifetimes_cc(
        r#"
      struct [[clang::annotate("crubit_internal_rust_type", "::my_crate::RustView")]]
      LIFETIME_PARAMS("a") RustView final {};

      RustView f(const int& x [[clang::lifetimebound]], const int& other);
      "#,
    )?;

    let dir = transform_from_proto(&proto)?;
    assert_ir_matches!(
        dir,
        quote! {
            ExistingRustType {
                rs_name: "::my_crate::RustView",
                cc_name: "RustView", ...
                lifetime_inputs: ["a"], ...
            }
        }
    );
    assert_ir_matches!(
        dir,
        quote! {
            Func {
                cc_name: "f",
                rs_name: "f", ...
                return_type: CcType { ... explicit_lifetimes: ["__rv"] ... }, ...
                params: [
                    FuncParam {
                       type_: CcType { ... explicit_lifetimes: ["__rv"] ... },
                       identifier: "x", ...
                       clang_lifetimebound: true, ...
                    },
                    FuncParam {
                       type_: CcType { ... explicit_lifetimes: ["other"] ... },
                       identifier: "other", ...
                       clang_lifetimebound: false, ...
                    },
                ],
                ...
                lifetime_inputs: ["__rv", "other"],
                ...
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_elided_return_with_several_lifetimes() -> Result<()> {
    let proto = ir_proto_from_assumed_lifetimes_cc(
        r#"
      struct [[clang::annotate("crubit_internal_rust_type", "::my_crate::Pair<{'a}, {'b}>")]]
      LIFETIME_PARAMS("a", "b") Pair final {};

      Pair OneInput(const int& x);
      Pair TwoInputs(const int& x, const int& y);
      "#,
    )?;

    let dir = transform_from_proto(&proto)?;
    // As in Rust's lifetime elision, every lifetime of the result is the single input lifetime.
    assert_ir_matches!(
        dir,
        quote! {
            Func {
                cc_name: "OneInput",
                rs_name: "OneInput", ...
                return_type: CcType { ... explicit_lifetimes: ["x", "x"] ... }, ...
            }
        }
    );
    // With two input lifetimes there is no single one to use, so the result's lifetimes stay
    // unknown.
    assert_ir_matches!(
        dir,
        quote! {
            Func {
                cc_name: "TwoInputs",
                rs_name: "TwoInputs", ...
                return_type: CcType { ... explicit_lifetimes: [] ... }, ...
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_lifetimebound_param_with_fnptr_type() -> Result<()> {
    let proto = ir_proto_from_assumed_lifetimes_cc(
        r#"
      void (*f (void (*i1 [[clang::lifetimebound]])())) ();
      "#,
    )?;

    let dir = transform_from_proto(&proto);
    assert!(dir.is_err());
    Ok(())
}

#[gtest]
fn test_lifetimebound_param_is_returned_with_lifetime() -> Result<()> {
    let proto = ir_proto_from_assumed_lifetimes_cc(
        r#"
      int& f(int& i1 [[clang::lifetimebound]]);
      "#,
    )?;

    let dir = transform_from_proto(&proto)?;
    assert_ir_matches!(
        dir,
        quote! {
            Func {
                cc_name: "f",
                rs_name: "f", ...
                return_type: CcType { ... explicit_lifetimes: ["__rv"] ... }, ...
                ...
                params: [
                    FuncParam {
                       type_: CcType { ... explicit_lifetimes: ["__rv"] ... },
                       identifier: "i1", ...
                       ...
                       clang_lifetimebound: true,
                       ...
                    }
                ],
                ...
                lifetime_inputs: ["__rv"],
                ...
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_lifetimebound_param_is_returned_with_lifetime_and_other_param() -> Result<()> {
    let proto = ir_proto_from_assumed_lifetimes_cc(
        r#"
      int& f(int& i1 [[clang::lifetimebound]], int& i2);
      "#,
    )?;

    let dir = transform_from_proto(&proto)?;
    assert_ir_matches!(
        dir,
        quote! {
            Func {
                cc_name: "f",
                rs_name: "f", ...
                return_type: CcType { ... explicit_lifetimes: ["__rv"] ... }, ...
                ...
                params: [
                    FuncParam {
                       type_: CcType { ... explicit_lifetimes: ["__rv"] ... },
                       identifier: "i1", ...
                       ...
                       clang_lifetimebound: true,
                       ...
                    },
                    FuncParam {
                       type_: CcType { ... explicit_lifetimes: ["i2"] ... },
                       identifier: "i2", ...
                       ...
                       clang_lifetimebound: false,
                       ...
                    },
                ],
                ...
                lifetime_inputs: ["__rv", "i2"],
                ...
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_lifetimebound_param_is_returned_with_rv_unified_lifetime() -> Result<()> {
    let proto = ir_proto_from_assumed_lifetimes_cc(
        r#"
      int& $a f(int& i1 [[clang::lifetimebound]]);
      "#,
    )?;

    let dir = transform_from_proto(&proto)?;
    assert_ir_matches!(
        dir,
        quote! {
            Func {
                cc_name: "f",
                rs_name: "f", ...
                return_type: CcType { ... explicit_lifetimes: ["a"] ... }, ...
                ...
                params: [
                    FuncParam {
                       type_: CcType { ... explicit_lifetimes: ["a"] ... },
                       identifier: "i1", ...
                       ...
                       clang_lifetimebound: true,
                       ...
                    }
                ],
                ...
                lifetime_inputs: ["a"],
                ...
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_lifetimebound_param_is_returned_with_param_unified_lifetime() -> Result<()> {
    let proto = ir_proto_from_assumed_lifetimes_cc(
        r#"
      int& f(int& i1 [[clang::lifetimebound]], int& $a i2 [[clang::lifetimebound]]);
      "#,
    )?;

    let dir = transform_from_proto(&proto)?;
    assert_ir_matches!(
        dir,
        quote! {
            Func {
                cc_name: "f",
                rs_name: "f", ...
                return_type: CcType { ... explicit_lifetimes: ["a"] ... }, ...
                ...
                params: [
                    FuncParam {
                       type_: CcType { ... explicit_lifetimes: ["a"] ... },
                       identifier: "i1", ...
                       ...
                       clang_lifetimebound: true,
                       ...
                    },
                    FuncParam {
                       type_: CcType { ... explicit_lifetimes: ["a"] ... },
                       identifier: "i2", ...
                       ...
                       clang_lifetimebound: true,
                       ...
                    },
                ],
                ...
                lifetime_inputs: ["a"],
                ...
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_lifetimebound_param_is_returned_with_param_fresh_unified_lifetime() -> Result<()> {
    let proto = ir_proto_from_assumed_lifetimes_cc(
        r#"
      int& f(int& i1 [[clang::lifetimebound]], int& i2 [[clang::lifetimebound]]);
      "#,
    )?;

    let dir = transform_from_proto(&proto)?;
    assert_ir_matches!(
        dir,
        quote! {
            Func {
                cc_name: "f",
                rs_name: "f", ...
                return_type: CcType { ... explicit_lifetimes: ["__rv"] ... }, ...
                ...
                params: [
                    FuncParam {
                       type_: CcType { ... explicit_lifetimes: ["__rv"] ... },
                       identifier: "i1", ...
                       ...
                       clang_lifetimebound: true,
                       ...
                    },
                    FuncParam {
                       type_: CcType { ... explicit_lifetimes: ["__rv"] ... },
                       identifier: "i2", ...
                       ...
                       clang_lifetimebound: true,
                       ...
                    },
                ],
                ...
                lifetime_inputs: ["__rv"],
                ...
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_this_lifetime_returned_for_nullary_member_function() -> Result<()> {
    let proto = ir_proto_from_assumed_lifetimes_cc(
        r#"
      struct S { int& f() const; };
      "#,
    )?;

    let dir = transform_from_proto(&proto)?;
    assert_ir_matches!(
        dir,
        quote! {
            Func {
                cc_name: "f",
                rs_name: "f", ...
                return_type: CcType { ... explicit_lifetimes: ["__this"] ... }, ...
                params: [
                    FuncParam {
                        type_: CcType { ... explicit_lifetimes: ["__this"] ... },
                        identifier: "__this", ...
                    }
                ],
                lifetime_params: [],
                ...
                lifetime_inputs: ["__this"],
                ...
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_explicit_this_lifetime_returned_for_nullary_member_function() -> Result<()> {
    let proto = ir_proto_from_assumed_lifetimes_cc(
        r#"
      struct S { int& f() const $a; };
      "#,
    )?;

    let dir = transform_from_proto(&proto)?;
    assert_ir_matches!(
        dir,
        quote! {
            Func {
                cc_name: "f",
                rs_name: "f", ...
                return_type: CcType { ... explicit_lifetimes: ["a"] ... }, ...
                params: [
                    FuncParam {
                        type_: CcType { ... explicit_lifetimes: ["a"] ... },
                        identifier: "__this", ...
                    }
                ],
                lifetime_params: [],
                ...
                lifetime_inputs: ["a"],
                ...
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_very_explicit_this_lifetime_returned_for_nullary_member_function() -> Result<()> {
    let proto = ir_proto_from_assumed_lifetimes_cc(
        r#"
      struct S { int& $a f() $a; };
      "#,
    )?;

    let dir = transform_from_proto(&proto)?;
    assert_ir_matches!(
        dir,
        quote! {
            Func {
                cc_name: "f",
                rs_name: "f", ...
                return_type: CcType { ... explicit_lifetimes: ["a"] ... }, ...
                params: [
                    FuncParam {
                        type_: CcType { ... explicit_lifetimes: ["a"] ... },
                        identifier: "__this", ...
                    }
                ],
                lifetime_params: [],
                ...
                lifetime_inputs: ["a"],
                ...
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_this_lifetime_returned_for_member_function_with_reference_param() -> Result<()> {
    let proto = ir_proto_from_assumed_lifetimes_cc(
        r#"
      struct S { int& f(int& i1) const; };
      "#,
    )?;

    let dir = transform_from_proto(&proto)?;
    assert_ir_matches!(
        dir,
        quote! {
            Func {
                cc_name: "f",
                rs_name: "f", ...
                return_type: CcType { ... explicit_lifetimes: ["__this"] ... }, ...
                params: [
                    FuncParam {
                        type_: CcType { ... explicit_lifetimes: ["__this"] ... },
                        identifier: "__this", ...
                    },
                    FuncParam {
                        type_: CcType { ... explicit_lifetimes: ["i1"] ... },
                        identifier: "i1", ...
                    },
                ],
                lifetime_params: [],
                ...
                lifetime_inputs: ["__this", "i1"],
                ...
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_this_lifetime_applied_for_constructor() -> Result<()> {
    let proto = ir_proto_from_assumed_lifetimes_cc(
        r#"
      struct S { S(); S(const S& o) = delete; S(const S&& o) = delete; };
      "#,
    )?;

    let dir = transform_from_proto(&proto)?;
    assert_ir_matches!(
        dir,
        quote! {
            Func {
                cc_name: Constructor,
                rs_name: Constructor, ...
                return_type: CcType { ... variant: Primitive(Void) ... }, ...
                params: [
                    FuncParam {
                        type_: CcType { ... explicit_lifetimes: [] ... },
                        identifier: "__this", ...
                    }
                ],
                lifetime_params: [],
                ...
                lifetime_inputs: [],
                ...
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_undeclared_this_lifetime_on_constructor_is_fatal_error() -> Result<()> {
    let err = expect_fatal_transform_error(
        r#"
      struct S { S() $a; S(const S& o) = delete; S(const S&& o) = delete; };
      "#,
    );
    expect_that!(
        err,
        contains_substring("constructor of `S` uses undeclared lifetime `'a'` on `this`")
    );
    Ok(())
}

#[gtest]
fn test_param_lifetime_inferred_for_constructor() -> Result<()> {
    let proto = ir_proto_from_assumed_lifetimes_cc(
        r#"
      struct S { S(int& i1); S(const S& o) = delete; S(const S&& o) = delete; };
      "#,
    )?;

    let dir = transform_from_proto(&proto)?;
    assert_ir_matches!(
        dir,
        quote! {
            Func {
                cc_name: Constructor,
                rs_name: Constructor, ...
                return_type: CcType { ... variant: Primitive(Void) ... }, ...
                params: [
                    FuncParam {
                        // TODO(zarko): __this should possibly have an explicit lifetime set.
                        type_: CcType { ... explicit_lifetimes: [] ... },
                        identifier: "__this", ...
                    },
                    FuncParam {
                        type_: CcType { ... explicit_lifetimes: ["i1"] ... },
                        identifier: "i1", ...
                    },
                ],
                lifetime_params: [],
                ...
                // TODO(zarko): __this should possibly be a lifetime_input.
                lifetime_inputs: ["i1"],
                ...
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_param_lifetimebound_to_this_in_constructor() -> Result<()> {
    let proto = ir_proto_from_assumed_lifetimes_cc(
        r#"
      struct S {
        int& member;
        S(int& i1 [[clang::lifetimebound]]);
        S(const S& o) = delete;
        S(const S&& o) = delete;
      };
      "#,
    )?;

    let dir = transform_from_proto(&proto)?;
    assert_ir_matches!(
        dir,
        quote! {
            Func {
                cc_name: Constructor,
                rs_name: Constructor, ...
                return_type: CcType { ... variant: Primitive(Void) ... }, ...
                params: [
                    FuncParam {
                        type_: CcType {
                            ...
                            variant: Pointer(PointerType {
                                ...
                                pointee_type: CcType {
                                    ...
                                    explicit_lifetimes: ["__implicit"]
                                    ...
                                },
                                ...
                            }),
                            ...
                            explicit_lifetimes: [],
                            ...
                        },
                        identifier: "__this",
                        ...
                    },
                    FuncParam {
                        type_: CcType { ... explicit_lifetimes: ["__implicit"] ... },
                        identifier: "i1", ...
                    },
                ],
                lifetime_params: [],
                ...
                lifetime_inputs: [],
                ...
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_undeclared_this_lifetime_with_lifetimebound_ctor_param_is_fatal_error() -> Result<()> {
    let err = expect_fatal_transform_error(
        r#"
      struct S {
        S(int& i1 [[clang::lifetimebound]]) $a;
        S(const S& o) = delete;
        S(const S&& o) = delete;
      };
      "#,
    );
    expect_that!(
        err,
        contains_substring("constructor of `S` uses undeclared lifetime `'a'` on `this`")
    );
    Ok(())
}

#[gtest]
fn test_binding_context_has_builtin_lifetimes() -> Result<()> {
    let mut ctx = BindingContext::new();
    let mut called = false;
    assert_eq!(
        ctx.get_or_push_new_binding(&Rc::from("static"), |_| called = true),
        "static".into()
    );
    assert!(!called);
    assert_eq!(
        ctx.get_or_push_new_binding(&Rc::from("unknown"), |_| called = true),
        "unknown".into()
    );
    assert!(!called);
    Ok(())
}

#[gtest]
fn test_binding_context_shadows_static() -> Result<()> {
    let mut ctx = BindingContext::new();
    assert_eq!(ctx.push_new_binding(&Rc::from("static")), "static_0".into());
    Ok(())
}

#[gtest]
fn test_binding_context_push_and_pop_unique_names() -> Result<()> {
    let mut ctx = BindingContext::new();
    let mut called = false;
    assert_eq!(ctx.get_or_push_new_binding(&Rc::from("a"), |a| called = **a == *"a"), "a".into());
    assert!(called);
    called = false;
    assert_eq!(ctx.get_or_push_new_binding(&Rc::from("a"), |_| called = true), "a".into());
    assert!(!called);
    assert_eq!(ctx.push_new_binding(&Rc::from("a")), "a_0".into());
    assert_eq!(ctx.get_or_push_new_binding(&Rc::from("a"), |_| called = true), "a_0".into());
    assert!(!called);
    ctx.pop_binding(&Rc::from("a"));
    assert_eq!(ctx.get_or_push_new_binding(&Rc::from("a"), |_| called = true), "a".into());
    assert!(!called);
    assert_eq!(ctx.push_new_binding(&Rc::from("a")), "a_1".into());
    ctx.pop_binding(&Rc::from("a"));
    ctx.pop_binding(&Rc::from("a"));
    assert_eq!(
        ctx.get_or_push_new_binding(&Rc::from("a"), |a| called = **a == *"a_2"),
        "a_2".into()
    );
    assert!(called);
    Ok(())
}

#[gtest]
fn test_binding_context_pushes_fresh_names() -> Result<()> {
    let mut ctx = BindingContext::new();
    assert_eq!(ctx.push_fresh_binding(None), "lt".into());
    assert_eq!(ctx.push_fresh_binding(None), "lt_0".into());
    assert_eq!(ctx.push_fresh_binding(None), "lt_1".into());
    let mut called = false;
    assert_eq!(ctx.get_or_push_new_binding(&Rc::from("lt"), |_| called = true), "lt".into());
    assert_eq!(ctx.get_or_push_new_binding(&Rc::from("lt_0"), |_| called = true), "lt_0".into());
    assert_eq!(ctx.get_or_push_new_binding(&Rc::from("lt_1"), |_| called = true), "lt_1".into());
    assert!(!called);
    Ok(())
}

#[gtest]
fn test_struct_binds_lifetime_param() -> Result<()> {
    let proto = ir_proto_from_assumed_lifetimes_cc(
        r#"
      struct LIFETIME_PARAMS("a") S { int& $a f(); };
      "#,
    )?;

    let dir = transform_from_proto(&proto)?;
    assert_ir_matches!(
        dir,
        quote! {
            Record {
                ...
                cc_name: "S",
                ...
                lifetime_inputs: ["a"],
                ...
            }
        }
    );
    assert_ir_matches!(
        dir,
        quote! {
            Func {
                cc_name: "f",
                rs_name: "f", ...
                return_type: CcType { ... explicit_lifetimes: ["a"] ... }, ...
                lifetime_params: [],
                ...
                lifetime_inputs: ["__this"],
                ...
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_struct_shadows_unknown_lifetime_param() -> Result<()> {
    let proto = ir_proto_from_assumed_lifetimes_cc(
        r#"
      struct LIFETIME_PARAMS("unknown") S { int& $unknown f(); };
      "#,
    )?;

    let dir = transform_from_proto(&proto)?;
    assert_ir_matches!(
        dir,
        quote! {
            Record {
                ...
                cc_name: "S",
                ...
                lifetime_inputs: ["unknown_0"],
                ...
            }
        }
    );
    assert_ir_matches!(
        dir,
        quote! {
            Func {
                cc_name: "f",
                rs_name: "f", ...
                return_type: CcType { ... explicit_lifetimes: ["unknown_0"] ... }, ...
                lifetime_params: [],
                ...
                lifetime_inputs: ["__this"],
                ...
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_unrelated_unbound_return_lifetime_on_method_is_fatal_error() -> Result<()> {
    let err = expect_fatal_transform_error(
        r#"
      struct LIFETIME_PARAMS("b") S { int& $a f(); };
      "#,
    );
    expect_that!(err, contains_substring("lifetime `'a'` in return type of `S::f` is not bound"));
    Ok(())
}

#[gtest]
fn test_struct_renames_shadowed_lifetime_param_in_function() -> Result<()> {
    let proto = ir_proto_from_assumed_lifetimes_cc(
        r#"
      struct LIFETIME_PARAMS("a") S { LIFETIME_PARAMS("a") int& $a f(int& $a x); };
      "#,
    )?;

    let dir = transform_from_proto(&proto)?;
    assert_ir_matches!(
        dir,
        quote! {
            Record {
                ...
                cc_name: "S",
                ...
                lifetime_inputs: ["a"],
                ...
            }
        }
    );
    assert_ir_matches!(
        dir,
        quote! {
            Func {
                cc_name: "f",
                rs_name: "f", ...
                return_type: CcType { ... explicit_lifetimes: ["a_0"] ... }, ...
                lifetime_params: [],
                ...
                lifetime_inputs: ["a_0", "__this"],
                ...
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_struct_renames_multiple_shadowed_lifetime_param_in_function() -> Result<()> {
    let proto = ir_proto_from_assumed_lifetimes_cc(
        r#"
      struct LIFETIME_PARAMS("a") T {
        struct LIFETIME_PARAMS("a", "a") S { LIFETIME_PARAMS("a") int& $a f(int& $a x); };
      };
      "#,
    )?;

    let dir = transform_from_proto(&proto)?;
    assert_ir_matches!(
        dir,
        quote! {
            Record {
                ...
                cc_name: "T",
                ...
                lifetime_inputs: ["a"],
                ...
            }
        }
    );
    assert_ir_matches!(
        dir,
        quote! {
            Record {
                ...
                cc_name: "S",
                ...
                lifetime_inputs: ["a_0", "a_1"],
                ...
            }
        }
    );
    assert_ir_matches!(
        dir,
        quote! {
            Func {
                cc_name: "f",
                rs_name: "f", ...
                return_type: CcType { ... explicit_lifetimes: ["a_2"] ... }, ...
                lifetime_params: [],
                ...
                lifetime_inputs: ["a_2", "__this"],
                ...
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_function_uses_top_of_renamed_lifetime_stack() -> Result<()> {
    let proto = ir_proto_from_assumed_lifetimes_cc(
        r#"
      struct LIFETIME_PARAMS("a") T {
        struct LIFETIME_PARAMS("a", "a") S { int& $a f(); };
      };
      "#,
    )?;

    let dir = transform_from_proto(&proto)?;
    assert_ir_matches!(
        dir,
        quote! {
            Record {
                ...
                cc_name: "T",
                ...
                lifetime_inputs: ["a"],
                ...
            }
        }
    );
    assert_ir_matches!(
        dir,
        quote! {
            Record {
                ...
                cc_name: "S",
                ...
                lifetime_inputs: ["a_0", "a_1"],
                ...
            }
        }
    );
    assert_ir_matches!(
        dir,
        quote! {
            Func {
                cc_name: "f",
                rs_name: "f", ...
                return_type: CcType { ... explicit_lifetimes: ["a_1"] ... }, ...
                lifetime_params: [],
                ...
                lifetime_inputs: ["__this"],
                ...
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_string_view_alias_detected() -> Result<()> {
    let proto = ir_proto_from_assumed_lifetimes_cc(
        r#"
      namespace std {
        template<typename T> struct char_traits {};
        template<typename T, typename Traits> struct basic_string_view {};
        using string_view = basic_string_view<char, char_traits<char>>;
      }
      void f(std::string_view sv);
      "#,
    )?;

    let dir = transform_from_proto(&proto)?;
    assert_ir_matches!(
        dir,
        quote! {
            Func {
                cc_name: "f",
                rs_name: "f", ...
                params: [
                    FuncParam {
                        type_: CcType { ... explicit_lifetimes: ["sv"] ... },
                       identifier: "sv", ...
                    }
                ],
                ...
                lifetime_inputs: ["sv"],
                ...
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_string_view_annotated_alias_detected() -> Result<()> {
    let proto = ir_proto_from_assumed_lifetimes_cc(
        r#"
      namespace std {
        template<typename T> struct char_traits {};
        template<typename T, typename Traits> struct basic_string_view {};
        using string_view = basic_string_view<char, char_traits<char>>;
      }
      void f(std::string_view $a sv);
      "#,
    )?;

    let dir = transform_from_proto(&proto)?;
    assert_ir_matches!(
        dir,
        quote! {
            Func {
                cc_name: "f",
                rs_name: "f", ...
                params: [
                    FuncParam {
                        type_: CcType { ... explicit_lifetimes: ["a"] ... },
                       identifier: "sv", ...
                    }
                ],
                ...
                lifetime_inputs: ["a"],
                ...
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_string_view_assumed_output_lifetime_matches_input() -> Result<()> {
    let proto = ir_proto_from_assumed_lifetimes_cc(
        r#"
      namespace std {
        template<typename T> struct char_traits {};
        template<typename T, typename Traits> struct basic_string_view {};
        using string_view = basic_string_view<char, char_traits<char>>;
      }
      std::string_view f(std::string_view sv);
      "#,
    )?;

    let dir = transform_from_proto(&proto)?;
    assert_ir_matches!(
        dir,
        quote! {
            Func {
                cc_name: "f",
                rs_name: "f", ...
                return_type: CcType { ... explicit_lifetimes: ["sv"] ... }, ...
                params: [
                    FuncParam {
                        type_: CcType { ... explicit_lifetimes: ["sv"] ... },
                       identifier: "sv", ...
                    }
                ],
                ...
                lifetime_inputs: ["sv"],
                ...
            }
        }
    );
    Ok(())
}

fn arity_of_record(ir: &ir::IR, record_name: &str) -> Result<usize> {
    let record = retrieve_record(ir, record_name);
    let errors = ErrorReport::new(SourceLanguage::Cpp);
    let fatal_errors = FatalErrors::new();
    let interner = Interner::new();
    let db = new_database(ir, &errors, &fatal_errors, false, false, &interner);
    record_lifetime_arity(&db, record)
}

#[gtest]
fn test_arity_of_noparam_struct_is_zero() -> Result<()> {
    let proto = ir_proto_from_assumed_lifetimes_cc(
        r#"
      struct S { S(); };
      "#,
    )?;

    let ir = make_test_ir_dependency(&proto, Some("assume_lifetimes"))?;
    assert_eq!(arity_of_record(&ir, "S"), Ok(0));
    let dir = transform_ir(ir)?;
    assert_eq!(arity_of_record(&dir, "S"), Ok(0));
    Ok(())
}

#[gtest]
fn test_arity_of_explicit_param_struct() -> Result<()> {
    let proto = ir_proto_from_assumed_lifetimes_cc(
        r#"
      struct LIFETIME_PARAMS("a", "b") S { S(); };
      "#,
    )?;

    let ir = make_test_ir_dependency(&proto, Some("assume_lifetimes"))?;
    assert_eq!(arity_of_record(&ir, "S"), Ok(2));
    let dir = transform_ir(ir)?;
    assert_eq!(arity_of_record(&dir, "S"), Ok(2));
    Ok(())
}

#[gtest]
fn test_arity_of_simple_lifetimebound_constructor() -> Result<()> {
    let proto = ir_proto_from_assumed_lifetimes_cc(
        r#"
      struct LIFETIME_PARAMS("a", "b") R {};
      struct S { R member; S(R ref [[clang::lifetimebound]]); };
      "#,
    )?;

    let ir = make_test_ir_dependency(&proto, Some("assume_lifetimes"))?;
    assert_eq!(arity_of_record(&ir, "S"), Ok(2));
    let dir = transform_ir(ir)?;
    assert_eq!(arity_of_record(&dir, "S"), Ok(2));
    Ok(())
}

#[gtest]
fn test_arity_of_simple_lifetimebound_return() -> Result<()> {
    let proto = ir_proto_from_assumed_lifetimes_cc(
        r#"
      struct LIFETIME_PARAMS("a", "b") R {};
      struct S { R member; R f() [[clang::lifetimebound]]; };
      "#,
    )?;

    let ir = make_test_ir_dependency(&proto, Some("assume_lifetimes"))?;
    assert_eq!(arity_of_record(&ir, "S"), Ok(2));
    let dir = transform_ir(ir)?;
    assert_eq!(arity_of_record(&dir, "S"), Ok(2));
    Ok(())
}

#[gtest]
fn test_arity_of_lifetimebound_without_lifetime_members_is_zero() -> Result<()> {
    let proto = ir_proto_from_assumed_lifetimes_cc(
        r#"
      struct LIFETIME_PARAMS("a", "b") R {};
      struct S { R f() [[clang::lifetimebound]]; };
      "#,
    )?;
    let ir = make_test_ir_dependency(&proto, Some("assume_lifetimes"))?;
    assert_eq!(arity_of_record(&ir, "S"), Ok(0));
    let dir = transform_ir(ir)?;
    assert_eq!(arity_of_record(&dir, "S"), Ok(0));
    Ok(())
}

#[gtest]
fn test_arity_of_lifetimebound_with_pointer_member() -> Result<()> {
    let proto = ir_proto_from_assumed_lifetimes_cc(
        r#"
      class S { int* i; public: int* f() [[clang::lifetimebound]]; };
      "#,
    )?;
    let ir = make_test_ir_dependency(&proto, Some("assume_lifetimes"))?;
    assert_eq!(arity_of_record(&ir, "S"), Ok(1));
    let dir = transform_ir(ir)?;
    assert_eq!(arity_of_record(&dir, "S"), Ok(1));
    Ok(())
}

#[gtest]
fn test_arity_of_lifetimebound_with_indirect_pointer_member() -> Result<()> {
    let proto = ir_proto_from_assumed_lifetimes_cc(
        r#"
      struct S { int* i; };
      class C { S s; public: int* f() [[clang::lifetimebound]]; };
      "#,
    )?;
    let ir = make_test_ir_dependency(&proto, Some("assume_lifetimes"))?;
    assert_eq!(arity_of_record(&ir, "C"), Ok(0));
    let dir = transform_ir(ir)?;
    assert_eq!(arity_of_record(&dir, "C"), Ok(0));
    Ok(())
}

#[gtest]
fn test_spurious_lifetimebound_on_return() -> Result<()> {
    let proto = ir_proto_from_assumed_lifetimes_cc(
        r#"
        struct PlainStruct {};
        struct DropStructWithRefCtorAndMemberFunction {
            explicit DropStructWithRefCtorAndMemberFunction(const PlainStruct& s
                                                            [[clang::lifetimebound]]) {}
            const PlainStruct f() const [[clang::lifetimebound]];
            ~DropStructWithRefCtorAndMemberFunction();
        };
      "#,
    )?;

    let dir = transform_from_proto(&proto)?;
    // Check that the return type doesn't incorrectly get the __implicit lifetime applied.
    assert_ir_matches!(
        dir,
        quote! {
            Func {
                cc_name: "f",
                rs_name: "f", ...
                return_type: CcType { ... explicit_lifetimes: [/*"__implicit"*/] ... }, ...
                lifetime_inputs: ["__this"],
                ...
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_lifetimebound_cycle_with_owner() -> Result<()> {
    let proto = ir_proto_from_assumed_lifetimes_cc(
        r#"
        struct Impossible {
            Impossible f() [[clang::lifetimebound]];
            Impossible() = delete;
            ~Impossible() = delete;
            Impossible(const Impossible&) = delete;
            Impossible(Impossible&&) = delete;
            Impossible& operator=(const Impossible&) = delete;
            Impossible& operator=(Impossible&&) = delete;
        };
      "#,
    )?;
    let ir_out = transform_from_proto(&proto);
    assert!(ir_out.is_ok());
    Ok(())
}

#[gtest]
fn test_lifetimebound_cycle_with_view() -> Result<()> {
    let proto = ir_proto_from_assumed_lifetimes_cc(
        r#"
        struct Impossible {
            int* k;
            Impossible f() [[clang::lifetimebound]];
            Impossible() = delete;
            ~Impossible() = delete;
            Impossible(const Impossible&) = delete;
            Impossible(Impossible&&) = delete;
            Impossible& operator=(const Impossible&) = delete;
            Impossible& operator=(Impossible&&) = delete;
        };
      "#,
    )?;
    let error_message = transform_from_proto(&proto).expect_err("Expected an error").to_string();
    assert_that!(error_message, contains_substring("Cycle detected: decl_lifetime_arity"));
    Ok(())
}

#[gtest]
fn test_static_lifetime_is_not_abstracted() -> Result<()> {
    let proto = ir_proto_from_assumed_lifetimes_cc(
        r#"
        int& $static f(int& $static a) { return a; }
      "#,
    )?;

    let dir = transform_from_proto(&proto)?;
    assert_ir_matches!(
        dir,
        quote! {
            Func {
                cc_name: "f",
                rs_name: "f", ...
                return_type: CcType { ... explicit_lifetimes: ["static"] ... }, ...
                params: [
                    FuncParam {
                        type_: CcType { ... explicit_lifetimes: ["static"], }, ...
                        identifier: "a", ...
                    }
                ],
                lifetime_params: [],
                ...
                lifetime_inputs: [],
                ...
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_propagate_explicit_lifetime_to_this_member() -> Result<()> {
    let proto = ir_proto_from_assumed_lifetimes_cc(
        r#"
      struct LIFETIME_PARAMS("a") S { void f(); };
      "#,
    )?;

    let dir = transform_from_proto(&proto)?;
    assert_ir_matches!(
        dir,
        quote! {
            Func {
                cc_name: "f",
                rs_name: "f", ...
                params: [
                    FuncParam {
                        type_: CcType {
                            variant: Pointer(PointerType {
                                ...
                                pointee_type: CcType {
                                    ...
                                    explicit_lifetimes: ["a"], ...
                                }, ...
                            }), ...
                        },
                        identifier: "__this", ...
                    }
                ],
                ...
                lifetime_inputs: ["__this"],
                ...
            }
        }
    );
    Ok(())
}

/// `lifetimebound` on `this` with a written result lifetime on a record with lifetimes: the
/// result may borrow from the object itself, so `this` itself (the reference) gets the result's
/// lifetime, not just the record's.
#[gtest]
fn test_this_lifetimebound_with_written_result_ties_this() -> Result<()> {
    let proto = ir_proto_from_assumed_lifetimes_cc(
        r#"
        struct LIFETIME_PARAMS("a") V {
          int& $a f() const [[clang::lifetimebound]];
          int* $a p;
        };
      "#,
    )?;
    let dir = transform_from_proto(&proto)?;
    assert_ir_matches!(
        dir,
        quote! {
            Func {
                cc_name: "f",
                rs_name: "f", ...
                return_type: CcType { ... explicit_lifetimes: ["a"] ... }, ...
                params: [
                    FuncParam {
                        type_: CcType {
                            variant: Pointer(PointerType {
                                ...
                                pointee_type: CcType { ... explicit_lifetimes: ["a"], ... }, ...
                            }),
                            ...,
                            explicit_lifetimes: ["a"], ...
                        },
                        identifier: "__this", ...
                    }
                ],
                ...
            }
        }
    );
    Ok(())
}

/// With an elided result, `lifetimebound` on `this` of a view type keeps its existing reading
/// (the result at the record's lifetime) and `this` keeps its own lifetime.
/// TODO(b/562840657): Tie the result to `self` here too.
#[gtest]
fn test_this_lifetimebound_with_elided_result_does_not_tie_this() -> Result<()> {
    let proto = ir_proto_from_assumed_lifetimes_cc(
        r#"
        struct LIFETIME_PARAMS("a") V {
          int& f() const [[clang::lifetimebound]];
          int* $a p;
        };
      "#,
    )?;
    let dir = transform_from_proto(&proto)?;
    assert_ir_matches!(
        dir,
        quote! {
            Func {
                cc_name: "f",
                rs_name: "f", ...
                return_type: CcType { ... explicit_lifetimes: ["a"] ... }, ...
                params: [
                    FuncParam {
                        type_: CcType {
                            variant: Pointer(PointerType {
                                ...
                                pointee_type: CcType { ... explicit_lifetimes: ["a"], ... }, ...
                            }),
                            ...,
                            explicit_lifetimes: ["__this"], ...
                        },
                        identifier: "__this", ...
                    }
                ],
                ...
            }
        }
    );
    Ok(())
}

/// On a non-`const` method the tie gives `&'a mut self` on `V<'a>`, which keeps the object
/// mutably borrowed for all of `'a`.
#[gtest]
fn test_non_const_this_lifetimebound_with_written_result_ties_this() -> Result<()> {
    let proto = ir_proto_from_assumed_lifetimes_cc(
        r#"
        struct LIFETIME_PARAMS("a") V {
          int& $a f() [[clang::lifetimebound]];
          int* $a p;
        };
      "#,
    )?;
    let dir = transform_from_proto(&proto)?;
    assert_ir_matches!(
        dir,
        quote! {
            Func {
                cc_name: "f",
                rs_name: "f", ...
                params: [
                    FuncParam {
                        type_: CcType {
                            variant: Pointer(PointerType {
                                ...
                                pointee_type: CcType { ... explicit_lifetimes: ["a"], ... }, ...
                            }),
                            ...,
                            explicit_lifetimes: ["a"], ...
                        },
                        identifier: "__this", ...
                    }
                ],
                ...
            }
        }
    );
    Ok(())
}

/// `self` can be tied to only one lifetime, so a written result with two different lifetimes is
/// not supported.
#[gtest]
fn test_this_lifetimebound_with_two_written_result_lifetimes_is_rejected() -> Result<()> {
    let proto = ir_proto_from_assumed_lifetimes_cc(
        r#"
        struct LIFETIME_PARAMS("a", "b") R { int* $a p; int* $b q; };
        struct LIFETIME_PARAMS("a", "b") V {
          R $a $b f() const [[clang::lifetimebound]];
          int* $a p;
          int* $b q;
        };
      "#,
    )?;
    let error_message = transform_from_proto(&proto).expect_err("Expected an error").to_string();
    assert_that!(error_message, contains_substring("has more than one lifetime"));
    Ok(())
}

#[gtest]
fn test_unknown_lifetime_generates_non_null_pointer_input() -> Result<()> {
    let proto = ir_proto_from_assumed_lifetimes_cc(
        r#"
      void f(int& $unknown i1);
      "#,
    )?;

    let dir = transform_from_proto(&proto)?;
    assert_ir_matches!(
        dir,
        quote! {
            Func {
                cc_name: "f",
                rs_name: "f", ...
                params: [
                    FuncParam {
                        type_: CcType {
                            variant: Pointer(PointerType {
                                kind: NonNull, ...
                            }),
                            ...,
                            explicit_lifetimes: [], ...
                        },
                        identifier: "i1", ...
                    }
                ],
                ...
            }
        }
    );
    Ok(())
}

/// Declares a type `View` that binds one lifetime, and a stand-in for `absl::Span` (recognized by
/// name), whose element type the transform rewrites.
const SPAN_OF_VIEW_PRELUDE: &str = r#"
      struct LIFETIME_PARAMS("a") View { int* $a p; };
      namespace absl {
      template <typename T> class Span { public: T* ptr; unsigned long len; };
      }  // namespace absl
      "#;

/// A lifetime written on the element type of a span must survive the transform. The
/// `absl::Span<View>` record is shared by every use, so its element type has lost the `$a`; only
/// the use site's `template_args` still carry it.
#[gtest]
fn test_as_written_template_arg_lifetime_kept_for_input() -> Result<()> {
    let proto = ir_proto_from_assumed_lifetimes_cc(&format!(
        "{SPAN_OF_VIEW_PRELUDE}\nvoid f(absl::Span<View $a> s);\n"
    ))?;

    let dir = transform_from_proto(&proto)?;
    assert_ir_matches!(
        dir,
        quote! {
            Func {
                cc_name: "f",
                rs_name: "f", ...
                params: [
                    FuncParam {
                        type_: CcType {
                            variant: Decl {
                                ...
                                template_args: Some([
                                    CcType { ... explicit_lifetimes: ["a"], ... }
                                ]),
                            },
                            ...
                            explicit_lifetimes: ["s"], ...
                        },
                        identifier: "s", ...
                    }
                ],
                ...
                // `a` comes from the element type as written; `s` is fresh, for the span itself.
                lifetime_inputs: ["a", "s"],
                ...
            }
        }
    );
    Ok(())
}

/// As above, but in output position.
#[gtest]
fn test_as_written_template_arg_lifetime_kept_for_output() -> Result<()> {
    let proto = ir_proto_from_assumed_lifetimes_cc(&format!(
        "{SPAN_OF_VIEW_PRELUDE}\nabsl::Span<View $a> f(absl::Span<View $a> s);\n"
    ))?;

    let dir = transform_from_proto(&proto)?;
    assert_ir_matches!(
        dir,
        quote! {
            Func {
                cc_name: "f",
                rs_name: "f", ...
                return_type: CcType {
                    variant: Decl {
                        ...
                        template_args: Some([
                            CcType { ... explicit_lifetimes: ["a"], ... }
                        ]),
                    },
                    ...
                    explicit_lifetimes: ["s"], ...
                }, ...
            }
        }
    );
    Ok(())
}

/// Declares a stand-in for `c9::Co` (recognized by name), which is `[[clang::coro_lifetimebound]]`.
const C9_CO_PRELUDE: &str = r#"
      namespace c9 {
      template <typename T> class Co {};
      }  // namespace c9
      "#;

/// Every parameter of a function returning `c9::Co` that can carry a lifetime is lifetimebound, as
/// with `[[clang::coro_lifetimebound]]`, so the result shares one lifetime with all of them.
/// Otherwise `a` and `b` would get distinct lifetimes, and the result none (that is, `'static`).
#[gtest]
fn test_c9_co_params_are_lifetimebound() -> Result<()> {
    let proto = ir_proto_from_assumed_lifetimes_cc(&format!(
        "{C9_CO_PRELUDE}\nc9::Co<int> f(int& a, const int& b, int c);\n"
    ))?;

    let dir = transform_from_proto(&proto)?;
    assert_ir_matches!(
        dir,
        quote! {
            Func {
                cc_name: "f",
                rs_name: "f", ...
                return_type: CcType { ... explicit_lifetimes: ["__rv"] ... }, ...
                params: [
                    FuncParam {
                        type_: CcType { ... explicit_lifetimes: ["__rv"] ... },
                        identifier: "a", ...
                    },
                    FuncParam {
                        type_: CcType { ... explicit_lifetimes: ["__rv"] ... },
                        identifier: "b", ...
                    },
                    FuncParam {
                        type_: CcType { ... explicit_lifetimes: [] ... },
                        identifier: "c", ...
                    },
                ],
                ...
                lifetime_inputs: ["__rv"],
                ...
            }
        }
    );
    Ok(())
}

/// In a member function returning `c9::Co`, the implicit object parameter is lifetimebound too.
/// The coroutine frame keeps the pointer `this`, so the result shares the lifetime of the
/// reference to the object, as well as that of `a`. Otherwise it would not be tied to `a`.
#[gtest]
fn test_c9_co_member_function_params_are_lifetimebound() -> Result<()> {
    let proto = ir_proto_from_assumed_lifetimes_cc(&format!(
        "{C9_CO_PRELUDE}\nstruct S {{ c9::Co<int> f(const int& a); }};\n"
    ))?;

    let dir = transform_from_proto(&proto)?;
    assert_ir_matches!(
        dir,
        quote! {
            Func {
                cc_name: "f",
                rs_name: "f", ...
                return_type: CcType { ... explicit_lifetimes: ["__rv"] ... }, ...
                params: [
                    FuncParam {
                        type_: CcType { ... explicit_lifetimes: ["__rv"] ... },
                        identifier: "__this", ...
                    },
                    FuncParam {
                        type_: CcType { ... explicit_lifetimes: ["__rv"] ... },
                        identifier: "a", ...
                    },
                ],
                ...
                lifetime_inputs: ["__rv"],
                ...
            }
        }
    );
    Ok(())
}

/// Correct behaviour; control for `test_lifetime_on_class_template_argument_is_bound`. With the
/// borrow spelled out on a non-template record, the returned view is tied to
/// `x` and the function binds `'a`.
#[gtest]
fn test_lifetime_on_nontemplate_record_is_bound() -> Result<()> {
    let proto = ir_proto_from_assumed_lifetimes_cc(
        r#"
      struct LIFETIME_PARAMS("a") View {
        View();
        int* $a value;
      };

      View $a make(int* $a x, int* $b y);
      "#,
    )?;

    let dir = transform_from_proto(&proto)?;
    assert_ir_matches!(
        dir,
        quote! {
            Func {
                cc_name: "make", ...
                return_type: CcType {
                    variant: Decl { ... },
                    ...
                    explicit_lifetimes: ["a"],
                }, ...
                lifetime_inputs: ["a"], ...
            }
        }
    );
    Ok(())
}

/// `$a` is written on the template *argument* of `View<int* $a>`. `View<int*>` takes a lifetime
/// parameter on behalf of its argument, which this use binds to `$a`, so `make` behaves like the
/// non-template control above.
#[gtest]
fn test_lifetime_on_class_template_argument_is_bound() -> Result<()> {
    let proto = ir_proto_from_assumed_lifetimes_cc(
        r#"
      template <class T>
      struct View {
        View();
        T value;
      };

      // Contract: the returned `View` borrows from `x`, NOT from `y`.
      View<int* $a> make(int* $a x, int* $b y);
      "#,
    )?;

    let dir = transform_from_proto(&proto)?;
    assert_ir_matches!(
        dir,
        quote! {
            Func {
                cc_name: "make", ...
                return_type: CcType {
                    variant: Decl {
                        ...
                        template_args: Some([
                            CcType { ... explicit_lifetimes: ["a"], ... }
                        ]),
                    },
                    ...
                    explicit_lifetimes: ["a"],
                }, ...
                lifetime_inputs: ["a"], ...
            }
        }
    );
    assert_ir_matches!(
        dir,
        quote! {
            Record {
                rs_name: "__CcTemplateInst4ViewIPiE", ...
                lifetime_inputs: ["T"], ...
            }
        }
    );
    Ok(())
}

/// A constructor of a specialization with a lifetime parameter for its template argument must not
/// take a lifetime-carrying input that isn't tied to that lifetime parameter: otherwise callers
/// could pick any lifetime for it. Raw pointers may carry a lifetime too.
#[gtest]
fn test_unconstrained_ctors_of_class_template_with_argument_lifetime_are_rejected() -> Result<()> {
    for (ctor, param) in [("Box(int& other);", "other"), ("explicit Box(int* p);", "p")] {
        let proto = ir_proto_from_assumed_lifetimes_cc(&format!(
            r#"
          template <class T>
          struct Box {{
            {ctor}
            T value;
          }};
          Box<int& $a> make(int& $a x);
          "#
        ))?;
        let error_message =
            transform_from_proto(&proto).expect_err("Expected an error").to_string();
        assert_that!(
            error_message,
            contains_substring(format!(
                "constructor parameter `{param}` of `Box<int &>` may carry a lifetime"
            ))
        );
    }
    Ok(())
}

/// Constructors that take the template argument (directly or by reference), that take
/// [[lifetimebound]] or lifetime-free inputs, and copy/move constructors are allowed on a
/// specialization with a lifetime parameter for its template argument.
#[gtest]
fn test_constrained_ctors_of_class_template_with_argument_lifetime_are_accepted() -> Result<()> {
    let proto = ir_proto_from_assumed_lifetimes_cc(
        r#"
      template <class T>
      struct Box {
        Box();
        explicit Box(T t, int i);
        explicit Box(const T& t);
        Box(int& i [[clang::lifetimebound]], long l);
        Box(void (*f)(), char c);
        Box(const Box&);
        Box(Box&&);
        T value;
      };
      Box<int& $a> make(int& $a x);
      "#,
    )?;
    transform_from_proto(&proto)?;
    Ok(())
}

/// Copy constructors, assignment operators, and `swap`-like member and friend functions of a
/// specialization with a lifetime parameter for its template argument preserve that lifetime,
/// rather than converting between (or exchanging values of) arbitrary lifetimes. Returned
/// references to the specialization have it too.
#[gtest]
fn test_self_types_of_class_template_with_argument_lifetime_are_tied() -> Result<()> {
    let proto = ir_proto_from_assumed_lifetimes_cc(
        r#"
      template <class T>
      struct [[clang::annotate("crubit_always_instantiate")]] Box {
        Box(const Box& other);
        Box& operator=(const Box& other);
        void swap(Box& other);
        friend void swap(Box& a, Box& b) {}
        T value;
      };
      Box<int& $a> make(int& $a x);
      "#,
    )?;
    let dir = transform_from_proto(&proto)?;
    assert_ir_matches!(
        dir,
        quote! {
            Func {
                cc_name: Constructor, ...
                params: [
                    FuncParam { ... identifier: "__this", ... },
                    FuncParam {
                        type_: CcType {
                            variant: Pointer(PointerType {
                                ...
                                pointee_type: CcType { ... explicit_lifetimes: ["T"] ... },
                                ...
                            }),
                            ...
                        },
                        identifier: "other", ...
                    },
                ], ...
            }
        }
    );
    assert_ir_matches!(
        dir,
        quote! {
            Func {
                ...
                return_type: CcType {
                    variant: Pointer(PointerType {
                        ...
                        pointee_type: CcType { ... explicit_lifetimes: ["T"] ... },
                        ...
                    }),
                    ...
                }, ...
                params: [
                    FuncParam { ... identifier: "__this", ... },
                    FuncParam {
                        type_: CcType {
                            variant: Pointer(PointerType {
                                ...
                                pointee_type: CcType { ... explicit_lifetimes: ["T"] ... },
                                ...
                            }),
                            ...
                        },
                        identifier: "other", ...
                    },
                ], ...
            }
        }
    );
    assert_ir_matches!(
        dir,
        quote! {
            Func {
                cc_name: "swap", ...
                params: [
                    FuncParam { ... identifier: "__this", ... },
                    FuncParam {
                        type_: CcType {
                            variant: Pointer(PointerType {
                                ...
                                pointee_type: CcType { ... explicit_lifetimes: ["T"] ... },
                                ...
                            }),
                            ...
                        },
                        identifier: "other", ...
                    },
                ], ...
            }
        }
    );
    // A friend function isn't a member, so it gets its own lifetime parameter, shared by both
    // uses of the record.
    assert_ir_matches!(
        dir,
        quote! {
            Func {
                cc_name: "swap", ...
                params: [
                    FuncParam {
                        type_: CcType {
                            variant: Pointer(PointerType {
                                ...
                                pointee_type: CcType { ... explicit_lifetimes: ["T"] ... },
                                ...
                            }),
                            ...
                        },
                        identifier: "a", ...
                    },
                    FuncParam {
                        type_: CcType {
                            variant: Pointer(PointerType {
                                ...
                                pointee_type: CcType { ... explicit_lifetimes: ["T"] ... },
                                ...
                            }),
                            ...
                        },
                        identifier: "b", ...
                    },
                ], ...
                lifetime_inputs: ["T", ...], ...
            }
        }
    );
    Ok(())
}

/// A reserved name is stripped before binding: with no other name on a level, the level is
/// elided (here tied to `r`), not unknown; another name on the level is kept.
#[gtest]
fn test_reserved_lifetime_name_is_stripped() -> Result<()> {
    let proto = ir_proto_from_assumed_lifetimes_cc(
        r#"
      int& $solo f(int& $solo r);
      LIFETIME_PARAMS("a") int& $a g(int& $a $solo r, int* $solo p);
      "#,
    )?;

    let dir = transform_from_proto(&proto)?;
    assert_ir_matches!(
        dir,
        quote! {
            Func {
                cc_name: "f",
                rs_name: "f", ...
                return_type: CcType { ... explicit_lifetimes: ["r"] ... }, ...
                params: [
                    FuncParam {
                        type_: CcType { ... explicit_lifetimes: ["r"] ... },
                        identifier: "r", ...
                    }
                ],
                ...
                lifetime_inputs: ["r"],
                ...
            }
        }
    );
    assert_ir_matches!(
        dir,
        quote! {
            Func {
                cc_name: "g",
                rs_name: "g", ...
                return_type: CcType { ... explicit_lifetimes: ["a"] ... }, ...
                params: [
                    FuncParam {
                        type_: CcType { ... explicit_lifetimes: ["a"] ... },
                        identifier: "r", ...
                    },
                    FuncParam {
                        type_: CcType { ... explicit_lifetimes: [] ... },
                        identifier: "p", ...
                    },
                ],
                ...
                lifetime_inputs: ["a"],
                ...
            }
        }
    );
    Ok(())
}

/// A reserved entry in a declared lifetime parameter list (in either spelling) is dropped before
/// the arity is computed.
#[gtest]
fn test_reserved_lifetime_param_is_dropped() -> Result<()> {
    let proto = ir_proto_from_assumed_lifetimes_cc(
        r#"
      struct $lifetime_param("solo") S { int x; };
      struct LIFETIME_PARAMS("p", "solo") V { int* $p p; };
      "#,
    )?;

    let dir = transform_from_proto(&proto)?;
    assert_ir_matches!(
        dir,
        quote! {
            Record {
                ...
                cc_name: "S",
                ...
                lifetime_inputs: [],
                ...
            }
        }
    );
    assert_ir_matches!(
        dir,
        quote! {
            Record {
                ...
                cc_name: "V",
                ...
                lifetime_inputs: ["p"],
                ...
            }
        }
    );
    Ok(())
}

/// Regression test for b/591505596: undeclared field and constructor lifetimes fail with
/// fatal transform errors instead of synthesizing missing record lifetimes or degrading.
#[gtest]
fn test_undeclared_field_and_constructor_lifetimes_are_fatal_errors() -> Result<()> {
    let field_err = expect_fatal_transform_error(
        r#"
      class S {
        const int* $a p_;
       public:
        explicit S(const int& $a x) : p_(&x) {}
      };
      "#,
    );
    expect_that!(field_err, contains_substring("field of `S` uses undeclared lifetime(s) ('a)"));

    let ctor_err = expect_fatal_transform_error(
        r#"
      class S {
        const int* p_;
       public:
        explicit S(const int& $a x) : p_(&x) {}
      };
      "#,
    );
    expect_that!(
        ctor_err,
        contains_substring(
            "lifetime `'a'` on constructor parameter `x` of `S` does not match any lifetime parameter of `S`"
        )
    );

    let ctor_lb_err = expect_fatal_transform_error(
        r#"
      struct S {
        explicit S(const int& $a x [[clang::lifetimebound]]);
      };
      "#,
    );
    expect_that!(
        ctor_lb_err,
        contains_substring(
            "lifetime `'a'` on [[clang::lifetimebound]] constructor parameter `x` of `S` is not declared in `$lifetime_params(...)` on `S`"
        )
    );
    Ok(())
}

#[gtest]
fn test_unbound_result_lifetime_cases_are_fatal_errors() -> Result<()> {
    // Free function without inputs.
    expect_that!(
        expect_fatal_transform_error("int& $a f();"),
        contains_substring("lifetime `'a'` in return type of `f` is not bound")
    );
    // Return lifetime differs from single input.
    expect_that!(
        expect_fatal_transform_error(
            r#"
          struct LIFETIME_PARAMS("p") View { int* $p p; };
          View $a f(int& $b x);
          "#
        ),
        contains_substring("lifetime `'a'` in return type of `f` is not bound")
    );
    // Static member function cannot borrow enclosing record lifetime.
    expect_that!(
        expect_fatal_transform_error(
            r#"
          struct LIFETIME_PARAMS("a") S { static int& $a f(); };
          "#
        ),
        contains_substring("lifetime `'a'` in return type of `S::f` is not bound")
    );
    // Method that shadows enclosing record lifetime without binding it on any parameter.
    expect_that!(
        expect_fatal_transform_error(
            r#"
          struct LIFETIME_PARAMS("a") S { LIFETIME_PARAMS("a") int& $a f(); };
          "#
        ),
        contains_substring("lifetime `'a'` in return type of `S::f` is not bound")
    );
    // Pointer to view carrying unbound lifetime.
    expect_that!(
        expect_fatal_transform_error(
            r#"
          struct LIFETIME_PARAMS("p") View { int* $p p; };
          View $a* f();
          "#
        ),
        contains_substring("lifetime `'a'` in return type of `f` is not bound")
    );
    // Callback parameter does not bind enclosing function return lifetime.
    expect_that!(
        expect_fatal_transform_error("int& $a f(void (*cb)(int& $a));"),
        contains_substring("lifetime `'a'` in return type of `f` is not bound")
    );
    Ok(())
}

#[gtest]
fn test_wrong_lifetime_arity_and_placement_are_fatal_errors() -> Result<()> {
    expect_that!(
        expect_fatal_transform_error(
            r#"
          struct Plain { int x; };
          Plain $a f(int& $a x);
          "#
        ),
        contains_substring("wrong number of lifetime arguments for `Plain`: expected 0, found 1")
    );
    expect_that!(
        expect_fatal_transform_error(
            r#"
          struct LIFETIME_PARAMS("a", "b") Pair { int* $a p; int* $b q; };
          Pair $a f(int& $a x);
          "#
        ),
        contains_substring("wrong number of lifetime arguments for `Pair`: expected 2, found 1")
    );
    expect_that!(
        expect_fatal_transform_error("int $a * f();"),
        contains_substring("primitive type `int` cannot carry lifetime annotations")
    );
    expect_that!(
        expect_fatal_transform_error("void f(int& $a $b x);"),
        contains_substring("pointers and references may only have one lifetime")
    );
    expect_that!(
        expect_fatal_transform_error("int& $b f(int& $a x [[clang::lifetimebound]]);"),
        contains_substring("lifetimebound: lifetime mismatch")
    );
    expect_that!(
        expect_fatal_transform_error(
            r#"
          struct LIFETIME_PARAMS("b") S {
            const int& $a get() const [[clang::lifetimebound]];
          };
          "#
        ),
        contains_substring("do not match enclosing record's lifetime parameters")
    );
    expect_that!(
        expect_fatal_transform_error("LIFETIME_PARAMS(\"a\") void f();"),
        contains_substring("declared lifetime `'a'` in `$lifetime_params(...)` of `f` is unused")
    );
    expect_that!(
        expect_fatal_transform_error("using BadAlias = int& $a;"),
        contains_substring(
            "lifetime `'a'` in underlying type of type alias `BadAlias` is not bound"
        )
    );
    expect_that!(
        expect_fatal_transform_error(
            r#"
          struct Plain { int x; };
          using BadAlias = Plain $a;
          "#
        ),
        contains_substring("wrong number of lifetime arguments for `Plain`: expected 0, found 1")
    );
    Ok(())
}

#[gtest]
fn test_explicit_unknown_outputs_are_bound_conservatively() -> Result<()> {
    let proto = ir_proto_from_assumed_lifetimes_cc(
        r#"
      struct LIFETIME_PARAMS("p") View { int* $p p; };
      int& $unknown ret_lref(int& x);
      int&& $unknown ret_rref(int& x);
      View $unknown ret_view(int& x);
      View $unknown* ret_view_ptr();
      const View $unknown& $a ret_ref_to_unknown_view(int& $a x);
      "#,
    )?;
    let dir = transform_from_proto(&proto)?;
    assert_ir_matches!(
        dir,
        quote! {
            Func {
                cc_name: "ret_lref", ...
                return_type: CcType {
                    variant: Pointer(PointerType { kind: NonNull, ... }),
                    ...,
                    explicit_lifetimes: [], ...
                }, ...
                lifetime_inputs: ["x"], ...
            }
        }
    );
    assert_ir_matches!(
        dir,
        quote! {
            Func {
                cc_name: "ret_rref", ...
                return_type: CcType {
                    variant: Pointer(PointerType { kind: NonNull, ... }),
                    ...,
                    explicit_lifetimes: [], ...
                }, ...
                lifetime_inputs: ["x"], ...
            }
        }
    );
    assert_ir_matches!(
        dir,
        quote! {
            Func {
                cc_name: "ret_view", ...
                return_type: CcType {
                    variant: Decl { ... },
                    ...,
                    explicit_lifetimes: [], ...
                }, ...
                lifetime_inputs: ["x"], ...
            }
        }
    );
    assert_ir_matches!(
        dir,
        quote! {
            Func {
                cc_name: "ret_view_ptr", ...
                return_type: CcType {
                    variant: Pointer(PointerType {
                        ...
                        pointee_type: CcType {
                            variant: Decl { ... },
                            ...,
                            explicit_lifetimes: [], ...
                        }, ...
                    }), ...
                }, ...
            }
        }
    );
    assert_ir_matches!(
        dir,
        quote! {
            Func {
                cc_name: "ret_ref_to_unknown_view", ...
                return_type: CcType {
                    variant: Pointer(PointerType {
                        kind: LValueRef,
                        ...
                        pointee_type: CcType {
                            variant: Decl { ... },
                            ...,
                            explicit_lifetimes: [], ...
                        }, ...
                    }),
                    ...,
                    explicit_lifetimes: ["a"], ...
                }, ...
                lifetime_inputs: ["a"], ...
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_nested_class_in_template_with_argument_lifetime() -> Result<()> {
    let proto = ir_proto_from_assumed_lifetimes_cc(
        r#"
      template <typename T>
      struct Outer {
        struct Token {
          Token(Outer* parent, T req);
          T get() const;
        };
        Token make(T req);
      };
      struct Holder {
        Outer<const int*>::Token t;
      };
      "#,
    )?;
    let dir = transform_from_proto(&proto)?;
    assert_ir_matches!(
        dir,
        quote! {
            Func {
                cc_name: Constructor, ...
                params: [
                    FuncParam { ... identifier: "__this", ... },
                    FuncParam { ... identifier: "parent", ... },
                    FuncParam {
                        type_: CcType { ... explicit_lifetimes: ["T"], ... },
                        identifier: "req", ...
                    },
                ], ...
            }
        }
    );
    assert_ir_matches!(
        dir,
        quote! {
            Func {
                cc_name: "get", ...
                return_type: CcType { ... explicit_lifetimes: ["T"], ... }, ...
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_coro_and_lifetimebound_with_enum_parameter() -> Result<()> {
    let proto = ir_proto_from_assumed_lifetimes_cc(&format!(
        "{C9_CO_PRELUDE}\n\
         enum class CacheKeyType {{ kA, kB }};\n\
         struct Store {{ c9::Co<int> lookup(const int& key, CacheKeyType kind); }};\n\
         const int& borrow(const int& x [[clang::lifetimebound]], CacheKeyType kind);\n"
    ))?;
    let dir = transform_from_proto(&proto)?;
    assert_ir_matches!(
        dir,
        quote! {
            Func {
                cc_name: "lookup", ...
                return_type: CcType { ... explicit_lifetimes: ["__rv"] ... }, ...
                params: [
                    FuncParam {
                        type_: CcType { ... explicit_lifetimes: ["__rv"] ... },
                        identifier: "__this", ...
                    },
                    FuncParam {
                        type_: CcType { ... explicit_lifetimes: ["__rv"] ... },
                        identifier: "key", ...
                    },
                    FuncParam {
                        type_: CcType { ... explicit_lifetimes: [] ... },
                        identifier: "kind", ...
                    },
                ], ...
            }
        }
    );
    assert_ir_matches!(
        dir,
        quote! {
            Func {
                cc_name: "borrow", ...
                return_type: CcType { ... explicit_lifetimes: ["__rv"] ... }, ...
                params: [
                    FuncParam {
                        type_: CcType { ... explicit_lifetimes: ["__rv"] ... },
                        identifier: "x", ...
                    },
                    FuncParam {
                        type_: CcType { ... explicit_lifetimes: [] ... },
                        identifier: "kind", ...
                    },
                ], ...
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_unknown_lifetime_inside_func_pointer_is_lowered() -> Result<()> {
    let proto = ir_proto_from_assumed_lifetimes_cc(
        r#"
      struct LIFETIME_PARAMS("p") View { int* $p p; };
      const View $unknown& (*get_view_ref_fn())();
      int& $unknown (*get_int_ref_fn())();
      void take_cb(int& $unknown (*cb)(const View $unknown&));
      using FnAlias = int& $unknown (*)();
      using ViewRefFnAlias = const View $unknown& (*)();
      using TakeViewFnAlias = void (*)(const View $unknown&);
      struct FieldStruct {
        void (*cb)(const View $unknown&);
        const View $unknown& (*get_view)();
      };
      LIFETIME_PARAMS("a") int& $a (*get_named_fn(int& $a x))();
      "#,
    )?;
    let dir = transform_from_proto(&proto)?;
    assert_ir_matches!(
        dir,
        quote! {
            Func {
                cc_name: "get_view_ref_fn", ...
                return_type: CcType {
                    variant: FuncPointer {
                        ...
                        param_and_return_types: [CcType {
                            variant: Pointer(PointerType {
                                kind: NonNull, ...
                                pointee_type: CcType {
                                    variant: Decl { ... }, ...
                                    explicit_lifetimes: [], ...
                                }, ...
                            }), ...
                            explicit_lifetimes: [], ...
                        }], ...
                    }, ...
                }, ...
                lifetime_inputs: [], ...
            }
        }
    );
    assert_ir_matches!(
        dir,
        quote! {
            Func {
                cc_name: "get_int_ref_fn", ...
                return_type: CcType {
                    variant: FuncPointer {
                        ...
                        param_and_return_types: [CcType {
                            variant: Pointer(PointerType { kind: NonNull, ... }), ...
                            explicit_lifetimes: [], ...
                        }], ...
                    }, ...
                }, ...
                lifetime_inputs: [], ...
            }
        }
    );
    assert_ir_matches!(
        dir,
        quote! {
            Func {
                cc_name: "take_cb", ...
                params: [FuncParam {
                    type_: CcType {
                        variant: FuncPointer {
                            ...
                            param_and_return_types: [
                                CcType {
                                    variant: Pointer(PointerType {
                                        kind: NonNull, ...
                                        pointee_type: CcType {
                                            variant: Decl { ... }, ...
                                            explicit_lifetimes: [], ...
                                        }, ...
                                    }), ...
                                },
                                CcType {
                                    variant: Pointer(PointerType { kind: NonNull, ... }), ...
                                    explicit_lifetimes: [], ...
                                },
                            ], ...
                        }, ...
                    },
                    identifier: "cb", ...
                }], ...
                lifetime_inputs: [], ...
            }
        }
    );
    assert_ir_matches!(
        dir,
        quote! {
            TypeAlias {
                cc_name: "FnAlias", ...
                underlying_type: CcType {
                    variant: FuncPointer {
                        ...
                        param_and_return_types: [CcType {
                            variant: Pointer(PointerType { kind: NonNull, ... }), ...
                            explicit_lifetimes: [], ...
                        }], ...
                    }, ...
                }, ...
                lifetime_inputs: [], ...
            }
        }
    );
    assert_ir_matches!(
        dir,
        quote! {
            TypeAlias {
                cc_name: "ViewRefFnAlias", ...
                underlying_type: CcType {
                    variant: FuncPointer {
                        ...
                        param_and_return_types: [CcType {
                            variant: Pointer(PointerType {
                                kind: NonNull, ...
                                pointee_type: CcType {
                                    variant: Decl { ... }, ...
                                    explicit_lifetimes: [], ...
                                }, ...
                            }), ...
                            explicit_lifetimes: [], ...
                        }], ...
                    }, ...
                }, ...
                lifetime_inputs: [], ...
            }
        }
    );
    assert_ir_matches!(
        dir,
        quote! {
            TypeAlias {
                cc_name: "TakeViewFnAlias", ...
                underlying_type: CcType {
                    variant: FuncPointer {
                        ...
                        param_and_return_types: [
                            CcType {
                                variant: Pointer(PointerType {
                                    kind: NonNull, ...
                                    pointee_type: CcType {
                                        variant: Decl { ... }, ...
                                        explicit_lifetimes: [], ...
                                    }, ...
                                }), ...
                            },
                            CcType { variant: Primitive(Void), ... },
                        ], ...
                    }, ...
                }, ...
                lifetime_inputs: [], ...
            }
        }
    );
    assert_ir_matches!(
        dir,
        quote! {
            Record {
                ...
                cc_name: "FieldStruct", ...
                fields: [
                    Field {
                        rust_identifier: Some("cb"), ...
                        type_: CcType {
                            variant: FuncPointer {
                                ...
                                param_and_return_types: [
                                    CcType {
                                        variant: Pointer(PointerType {
                                            kind: NonNull, ...
                                            pointee_type: CcType {
                                                variant: Decl { ... }, ...
                                                explicit_lifetimes: [], ...
                                            }, ...
                                        }), ...
                                    },
                                    CcType { variant: Primitive(Void), ... },
                                ], ...
                            }, ...
                        }, ...
                    },
                    Field {
                        rust_identifier: Some("get_view"), ...
                        type_: CcType {
                            variant: FuncPointer {
                                ...
                                param_and_return_types: [CcType {
                                    variant: Pointer(PointerType {
                                        kind: NonNull, ...
                                        pointee_type: CcType {
                                            variant: Decl { ... }, ...
                                            explicit_lifetimes: [], ...
                                        }, ...
                                    }), ...
                                }], ...
                            }, ...
                        }, ...
                    },
                ], ...
            }
        }
    );
    assert_ir_matches!(
        dir,
        quote! {
            Func {
                cc_name: "get_named_fn", ...
                return_type: CcType {
                    variant: FuncPointer {
                        ...
                        param_and_return_types: [CcType {
                            variant: Pointer(PointerType { kind: LValueRef, ... }), ...
                            explicit_lifetimes: ["a"], ...
                        }], ...
                    }, ...
                }, ...
                lifetime_inputs: ["a"], ...
            }
        }
    );
    Ok(())
}
