// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use arc_anyhow::{anyhow, Result};
use crubit_feature::CrubitFeature;
use database::code_snippet::BindingsTokens;
use database::rs_snippet::{
    interpolate_spelled_rust_type, interpolate_spelled_rust_type_with_lifetimes, Mutability,
    RsTypeKind,
};
use googletest::matchers::{all, contains_substring, eq, not};
use googletest::{expect_death, expect_eq, expect_false, expect_that, expect_true, gtest};
use ir::{BazelLabel, IR};
use ir_matchers::assert_ir_matches;
use ir_testing::{make_test_ir, make_test_ir_dependency, retrieve_func, DEPENDENCY_TARGET};
use multiplatform_ir_testing::{
    ir_proto_from_assumed_lifetimes_cc, ir_proto_from_assumed_lifetimes_cc_dependency,
    ir_proto_from_cc, ir_proto_from_cc_dependency,
};
use multiplatform_testing::test_platform;
use quote::quote;
use static_assertions::{assert_impl_all, assert_not_impl_any};
use std::collections::HashMap;
use test_generators::{
    generate_bindings_tokens_for_test, generate_bindings_tokens_from_assumed_lifetimes_cc,
    generate_bindings_tokens_from_cc, generate_bindings_tokens_from_cc_dependency, TestDbFactory,
};
use token_stream_matchers::{
    assert_cc_matches, assert_cc_not_matches, assert_rs_matches, assert_rs_not_matches,
};
use token_stream_printer::rs_tokens_to_formatted_string_for_tests;

const PROTOBUF_NAMESPACE: &str = "google::protobuf";

#[gtest]
fn test_disable_thread_safety_warnings() -> Result<()> {
    let rs_api_impl = generate_bindings_tokens_from_cc("inline void foo() {}")?.rs_api_impl;
    assert_cc_matches!(
        rs_api_impl,
        quote! {
            ...
            __HASH_TOKEN__ pragma clang diagnostic push
            __HASH_TOKEN__ pragma clang diagnostic ignored "-Wthread-safety-analysis"
            ...

            __HASH_TOKEN__ pragma clang diagnostic pop
            ...
        }
    );
    Ok(())
}

/// Generated headers are passed to Crubit by their `bazel-out/<config>/bin/` execroot path, but
/// the `#include` in `rs_api_impl` must be workspace-relative to work under Bazel path mapping.
#[gtest]
fn test_rs_api_impl_includes_public_headers_without_output_dir_prefix() -> Result<()> {
    let mut proto = ir_proto_from_cc("inline void foo() {}")?;
    proto.set_public_headers(
        [
            "bazel-out/k8-fastbuild/bin/foo/bar/generated.h",
            "bazel-out/k8-opt-exec-ST-abc123/genfiles/foo/bar/generated_too.h",
            "foo/bar/source.h",
            "bazel-out/not/an/output_dir.h",
        ]
        .into_iter()
        .map(ir::HeaderName::from_str)
        .collect(),
    );
    let rs_api_impl = generate_bindings_tokens_for_test(make_test_ir(&proto)?)?.rs_api_impl;
    assert_cc_matches!(
        rs_api_impl,
        quote! {
            __HASH_TOKEN__ include "foo/bar/generated.h"
            __HASH_TOKEN__ include "foo/bar/generated_too.h"
            __HASH_TOKEN__ include "foo/bar/source.h"
            __HASH_TOKEN__ include "bazel-out/not/an/output_dir.h"
        }
    );
    Ok(())
}

#[gtest]
fn test_func_ptr_where_params_are_primitive_types() -> Result<()> {
    let BindingsTokens { rs_api, rs_api_impl } =
        generate_bindings_tokens_from_cc(r#" int (*get_ptr_to_func())(float, double); "#)?;
    assert_rs_matches!(
        rs_api,
        quote! {
            #[inline(always)]
            pub fn get_ptr_to_func() -> Option<extern "C" fn (f32, f64) -> ::ffi_11::c_int> {
                unsafe { crate::detail::...() }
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
                    pub(crate) unsafe fn ...()
                    -> Option<extern "C" fn(f32, f64) -> ::ffi_11::c_int>;
                }
            }
        }
    );
    // Verify that no C++ thunk got generated.
    assert_cc_not_matches!(rs_api_impl, quote! { return get_ptr_to_func(); });

    Ok(())
}

#[gtest]
fn test_func_ptr_requiring_thunk_is_rejected() -> Result<()> {
    let BindingsTokens { rs_api, rs_api_impl } = generate_bindings_tokens_from_cc(
        r#"
        struct SomeStruct {
          int field;
        };
        namespace ns {
        struct OtherStruct {
          int field;
        };
        }  // namespace ns
        using CallbackFn = void(int, ns::OtherStruct);
        SomeStruct (*get_ptr_to_func_returning_struct())();
        void (*get_ptr_to_func_taking_struct())(SomeStruct);
        void accept_ptr_to_func_taking_struct(void (*)(SomeStruct));
        void accept_ref_to_func_taking_second_param_struct(CallbackFn&);
        "#,
    )?;
    assert_rs_matches!(rs_api, quote! { pub struct SomeStruct { ... } });
    assert_rs_not_matches!(rs_api, quote! { pub fn get_ptr_to_func_returning_struct });
    assert_rs_not_matches!(rs_api, quote! { pub fn get_ptr_to_func_taking_struct });
    assert_rs_not_matches!(rs_api, quote! { pub fn accept_ptr_to_func_taking_struct });
    assert_rs_not_matches!(rs_api, quote! { pub fn accept_ref_to_func_taking_second_param_struct });
    assert_cc_not_matches!(rs_api_impl, quote! { get_ptr_to_func_returning_struct });
    assert_cc_not_matches!(rs_api_impl, quote! { get_ptr_to_func_taking_struct });
    assert_cc_not_matches!(rs_api_impl, quote! { accept_ptr_to_func_taking_struct });
    assert_cc_not_matches!(rs_api_impl, quote! { accept_ref_to_func_taking_second_param_struct });

    let rs_api_str = rs_tokens_to_formatted_string_for_tests(rs_api)?;
    expect_that!(
        rs_api_str,
        contains_substring(
            "// error: function `get_ptr_to_func_returning_struct` could not be bound\n\
            //   Return type is not supported: Function pointer return type `SomeStruct` \
            requires an FFI thunk (and function pointers don't have a thunk)"
        )
    );
    expect_that!(
        rs_api_str,
        contains_substring(
            "// error: function `get_ptr_to_func_taking_struct` could not be bound\n\
            //   Return type is not supported: Function pointer parameter #0 of type `SomeStruct` \
            requires an FFI thunk (and function pointers don't have a thunk)"
        )
    );
    expect_that!(
        rs_api_str,
        contains_substring(
            "// error: function `accept_ptr_to_func_taking_struct` could not be bound\n\
            //   Parameter #0 is not supported: Function pointer parameter #0 of type `SomeStruct` \
            requires an FFI thunk (and function pointers don't have a thunk)"
        )
    );
    expect_that!(
        rs_api_str,
        contains_substring(
            "// error: function `accept_ref_to_func_taking_second_param_struct` could not be bound\n\
            //   Parameter #0 is not supported: Function pointer parameter #1 of type \
            `ns::OtherStruct` requires an FFI thunk (and function pointers don't have a thunk)"
        )
    );
    Ok(())
}

#[gtest]
fn test_func_ref() -> Result<()> {
    let rs_api =
        generate_bindings_tokens_from_cc(r#" int (&get_ref_to_func())(float, double); "#)?.rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            #[inline(always)]
            pub fn get_ref_to_func() -> extern "C" fn (f32, f64) -> ::ffi_11::c_int {
                unsafe { crate::detail::...() }
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_func_ptr_where_params_are_raw_ptrs() -> Result<()> {
    let BindingsTokens { rs_api, rs_api_impl } =
        generate_bindings_tokens_from_cc(r#" const int* (*get_ptr_to_func())(const int*); "#)?;
    assert_rs_matches!(
        rs_api,
        quote! {
            #[inline(always)]
            pub fn get_ptr_to_func() -> Option<unsafe extern "C" fn (*const ::ffi_11::c_int) -> *const ::ffi_11::c_int> {
                unsafe { crate::detail::...() }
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
                    pub(crate) unsafe fn ...()
                    -> Option<unsafe extern "C" fn(*const ::ffi_11::c_int) -> *const ::ffi_11::c_int>;
                }
            }
        }
    );
    // Verify that no C++ thunk got generated.
    assert_cc_not_matches!(rs_api_impl, quote! { return get_ptr_to_func(); });

    // Note: `#pragma clang lifetime_elision` does not elide lifetimes inside nested returned
    // function pointer types (such as `const int& (*get_ptr_to_func())(const int&, const int&)`),
    // so unannotated references in returned function pointers also decay to raw pointers (`unsafe
    // extern "C" fn`).

    Ok(())
}

mod custom_abi_tests {
    use super::*;
    use ir_matchers::assert_ir_matches;
    #[gtest]
    fn test_func_ptr_with_custom_abi() -> Result<()> {
        if !test_platform().supports_vectorcall() {
            return Ok(());
        }
        let proto = ir_proto_from_cc(
            r#" int (*get_ptr_to_func())(float, double) [[clang::vectorcall]]; "#,
        )?;
        let ir = make_test_ir(&proto)?;

        // Verify that the test input correctly represents what we intend to
        // test - we want [[clang::vectorcall]] to apply to the returned
        // function pointer, but *not* apply to the `get_ptr_to_func` function.
        assert_ir_matches!(
            ir,
            quote! {
                Func(Func {
                    cc_name: "get_ptr_to_func", ...
                    return_type: CcType {
                        variant: FuncPointer {
                            non_null: false,
                            call_conv: X86VectorCall, ...
                        }, ...
                    }, ...
                    call_conv: Some(C), ...
                })
            }
        );

        let BindingsTokens { rs_api, rs_api_impl } = generate_bindings_tokens_for_test(ir)?;
        // Check that the custom "vectorcall" ABI gets propagated into the
        // return type (i.e. into `extern "vectorcall" fn`).
        assert_rs_matches!(
            rs_api,
            quote! {
                #[inline(always)]
                pub fn get_ptr_to_func() -> Option<extern "vectorcall" fn (f32, f64) -> ::ffi_11::c_int> {
                    unsafe { crate::detail::...() }
                }
            }
        );

        // The usual `extern "C"` ABI should be used for "get_ptr_to_func".
        assert_rs_matches!(
            rs_api,
            quote! {
                mod detail {
                    #[allow(unused_imports)]
                    use super::*;
                    unsafe extern "C" {
                        #[link_name = ...]
                        pub(crate) unsafe fn ...()
                        -> Option<extern "vectorcall" fn(f32, f64) -> ::ffi_11::c_int>;
                    }
                }
            }
        );

        // Verify that no C++ thunk got generated.
        assert_cc_not_matches!(rs_api_impl, quote! { return get_ptr_to_func(); });
        Ok(())
    }

    #[gtest]
    fn test_func_ptr_with_custom_abi_thunk() -> Result<()> {
        if !test_platform().supports_vectorcall() {
            return Ok(());
        }
        // Using an `inline` keyword forces generation of a C++ thunk in
        // `rs_api_impl` (i.e. exercises `format_cpp_type`,
        // `format_cc_call_conv_as_clang_attribute` and similar code).
        let proto = ir_proto_from_cc(
            r#"
            inline int (*inline_get_ptr_to_func())(float, double) [[clang::vectorcall]] {
              return nullptr;
            }
        "#,
        )?;
        let ir = make_test_ir(&proto)?;

        // Verify that the test input correctly represents what we intend to
        // test - we want [[clang::vectorcall]] to apply to the returned
        // function pointer, but *not* apply to the `get_ptr_to_func` function.
        assert_ir_matches!(
            ir,
            quote! {
                Func(Func {
                    cc_name: "inline_get_ptr_to_func", ...
                    return_type: CcType {
                        variant: FuncPointer {
                            non_null: false,
                            call_conv: X86VectorCall, ...
                        }, ...
                    }, ...
                    call_conv: Some(C), ...
                })
            }
        );

        // This test is quite similar to `test_func_ptr_thunk` - the main
        // difference is verification of the `__attribute__((vectorcall))` in
        // the expected signature of the generated thunk below.
        let rs_api_impl = generate_bindings_tokens_for_test(ir)?.rs_api_impl;
        assert_cc_matches!(
            rs_api_impl,
            quote! {
                extern "C" crubit::type_identity_t<
                        int(float , double) __attribute__((vectorcall))
                    >* ...() {
                    return inline_get_ptr_to_func();
                }
            }
        );
        Ok(())
    }

    #[gtest]
    fn test_custom_abi_thunk() -> Result<()> {
        if !test_platform().supports_vectorcall() {
            return Ok(());
        }
        let BindingsTokens { rs_api, rs_api_impl } = generate_bindings_tokens_from_cc(
            r#"
            float f_vectorcall_calling_convention(float p1, float p2) [[clang::vectorcall]];
            double f_c_calling_convention(double p1, double p2);
        "#,
        )?;
        assert_rs_matches!(
            rs_api,
            quote! {
                #[inline(always)]
                pub fn f_vectorcall_calling_convention(p1: f32, p2: f32) -> f32 {
                    unsafe { crate::detail::...(p1, p2) }
                }
            }
        );
        assert_rs_matches!(
            rs_api,
            quote! {
                #[inline(always)]
                pub fn f_c_calling_convention(p1: f64, p2: f64) -> f64 {
                    unsafe { crate::detail::...(p1, p2) }
                }
            }
        );
        // `link_name` (i.e. no thunk) for `f_c_calling_convention`. No
        // `link_name` (i.e. indicates presence of a thunk) for
        // `f_vectorcall_calling_convention`.
        assert_rs_matches!(
            rs_api,
            quote! {
                mod detail {
                    #[allow(unused_imports)]
                    use super::*;
                    unsafe extern "C" {
                        pub(crate) unsafe fn ...(p1: f32, p2: f32) -> f32;
                        #[link_name = ...]
                        pub(crate) unsafe fn ...(p1: f64, p2: f64) -> f64;
                    }
                }
            }
        );
        // C++ thunk needed for `f_vectorcall_calling_convention`.
        assert_cc_matches!(
            rs_api_impl,
            quote! {
                extern "C" float ...(float p1, float p2) {
                    return f_vectorcall_calling_convention(p1, p2);
                }
            }
        );
        // No C++ thunk expected for `f_c_calling_convention`.
        assert_cc_not_matches!(rs_api_impl, quote! { f_c_calling_convention ( ... ) });
        Ok(())
    }

    /// On 32-bit x86 Windows, `__thiscall` is the default calling convention
    /// of instance methods (including constructors and operators).  Such
    /// methods get bindings with the `supported` feature set, because a C++
    /// thunk takes care of the calling convention.  Other calling conventions
    /// (e.g. an explicit `[[clang::vectorcall]]`) still require the
    /// `experimental` feature.
    #[gtest]
    fn test_thiscall_with_supported_features() -> Result<()> {
        let proto = ir_testing::ir_proto_from_cc(
            multiplatform_testing::Platform::I686Windows,
            r#"
            struct SomeStruct final {
                SomeStruct();
                int GetValue() const { return value; }
                bool operator==(const SomeStruct& other) const;
                [[clang::vectorcall]] int GetValueVectorcall() const { return value; }
                int value;
            };
            "#,
        )?;
        let mut ir = make_test_ir(&proto)?;
        enable_supported(&mut ir);
        let BindingsTokens { rs_api, rs_api_impl } = generate_bindings_tokens_for_test(ir)?;

        assert_rs_matches!(rs_api, quote! { impl Default for SomeStruct });
        assert_cc_matches!(rs_api_impl, quote! { crubit::construct_at(__this); });

        assert_rs_matches!(
            rs_api,
            quote! { pub unsafe fn GetValue(__this: *const Self) -> ::ffi_11::c_int }
        );
        assert_cc_matches!(rs_api_impl, quote! { return __this->GetValue(); });

        assert_rs_matches!(rs_api, quote! { impl PartialEq for SomeStruct });
        assert_cc_matches!(rs_api_impl, quote! { return __this->operator==(*other); });

        assert_rs_not_matches!(rs_api, quote! { pub fn GetValueVectorcall });
        assert_cc_not_matches!(rs_api_impl, quote! { __this->GetValueVectorcall() });
        Ok(())
    }
}

#[gtest]
fn test_item_order() -> Result<()> {
    let proto = ir_proto_from_cc(
        "int first_func();
         struct FirstStruct {};
         int second_func();
         struct SecondStruct {};",
    )?;
    let ir = make_test_ir(&proto)?;

    let rs_api =
        rs_tokens_to_formatted_string_for_tests(generate_bindings_tokens_for_test(ir)?.rs_api)?;

    let idx = |s: &str| rs_api.find(s).ok_or_else(|| anyhow!("'{}' missing", s));

    let f1 = idx("fn first_func")?;
    let f2 = idx("fn second_func")?;
    let s1 = idx("struct FirstStruct")?;
    let s2 = idx("struct SecondStruct")?;

    // A thunk name embeds the target-specific mangled name, so look for the
    // function names inside the `detail` module instead.
    let detail_idx = idx("mod detail")?;
    let idx_in_detail = |s: &str| {
        rs_api[detail_idx..]
            .find(s)
            .map(|i| detail_idx + i)
            .ok_or_else(|| anyhow!("'{}' missing in `mod detail`", s))
    };
    let t1 = idx_in_detail("first_func")?;
    let t2 = idx_in_detail("second_func")?;

    expect_true!(f1 < s1);
    expect_true!(s1 < f2);
    expect_true!(f2 < s2);
    expect_true!(s2 < t1);
    expect_true!(t1 < t2);

    Ok(())
}

/// At the least, a trivial type should have no drop impl if or until we add
/// empty drop impls.
#[gtest]
fn test_no_impl_drop() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc("struct Trivial {};")?.rs_api;
    assert_rs_not_matches!(rs_api, quote! {impl Drop});
    assert_rs_not_matches!(rs_api, quote! {impl ::ctor::PinnedDrop});
    Ok(())
}

/// User-defined destructors *must* become Drop impls with ManuallyDrop
/// fields
#[gtest]
fn test_impl_drop_user_defined_destructor() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#" struct NontrivialStruct { ~NontrivialStruct(); };
        struct UserDefinedDestructor {
            ~UserDefinedDestructor();
            int x;
            NontrivialStruct nts;
        };"#,
    )?
    .rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            impl ::ctor::PinnedDrop for UserDefinedDestructor {
                #[inline(always)]
                unsafe fn pinned_drop<'a>(self: ::core::pin::Pin<&'a mut Self>) {
                    unsafe { crate::detail::...(self) }
                }
            }
        }
    );
    assert_rs_matches!(rs_api, quote! {pub x: ::ffi_11::c_int,});
    assert_rs_matches!(
        rs_api,
        quote! {pub nts: ::core::mem::ManuallyDrop<crate::NontrivialStruct>,}
    );
    Ok(())
}

/// nontrivial types without user-defined destructors should invoke
/// the C++ destructor to preserve the order of field destructions.
#[gtest]
fn test_impl_drop_nontrivial_member_destructor() -> Result<()> {
    // TODO(jeanpierreda): This would be cleaner if the UserDefinedDestructor code were
    // omitted. For example, we simulate it so that UserDefinedDestructor
    // comes from another library.
    let rs_api = generate_bindings_tokens_from_cc(
        r#"struct UserDefinedDestructor final {
            ~UserDefinedDestructor();
        };
        struct TrivialStruct final { int i; };
        struct NontrivialMembers final {
            UserDefinedDestructor udd;
            TrivialStruct ts;
            int x;
        };"#,
    )?
    .rs_api;
    assert_rs_not_matches!(
        rs_api,
        quote! {
            impl ::ctor::PinnedDrop for NontrivialMembers
        }
    );
    assert_rs_matches!(rs_api, quote! {pub x: ::ffi_11::c_int,});
    assert_rs_matches!(rs_api, quote! {pub ts: crate::TrivialStruct,});
    assert_rs_matches!(rs_api, quote! {pub udd: crate::UserDefinedDestructor,});
    Ok(())
}

#[gtest]
fn test_type_alias() -> Result<()> {
    let BindingsTokens { rs_api, rs_api_impl } = generate_bindings_tokens_from_cc(
        r#"
            // MyTypedefDecl doc comment
            typedef int MyTypedefDecl;

            using MyTypeAliasDecl = int;
            using MyTypeAliasDecl_Alias = MyTypeAliasDecl;

            struct S final {};
            using S_Alias = S;
            using S_Alias_Alias = S_Alias;

            inline void f(MyTypedefDecl t) {}
        "#,
    )?;
    assert_rs_matches!(
        rs_api,
        quote! {
            #[doc = " MyTypedefDecl doc comment\n \n Generated from: ir_from_cc_virtual_header.h;l=5"]
            pub type MyTypedefDecl = ::ffi_11::c_int;
        }
    );
    assert_rs_matches!(rs_api, quote! { pub type MyTypeAliasDecl = ::ffi_11::c_int; });
    assert_rs_matches!(rs_api, quote! { pub type MyTypeAliasDecl_Alias = crate::MyTypeAliasDecl; });
    assert_rs_matches!(rs_api, quote! { pub type S_Alias = crate::S; });
    assert_rs_matches!(rs_api, quote! { pub type S_Alias_Alias = crate::S_Alias; });
    assert_rs_matches!(rs_api, quote! { pub fn f(t: crate::MyTypedefDecl) });
    assert_cc_matches!(
        rs_api_impl,
        quote! {
            extern "C" void ...(MyTypedefDecl t) { f(t); }
        }
    );
    Ok(())
}

#[gtest]
fn test_type_alias_skips_dunder() -> Result<()> {
    let BindingsTokens { rs_api, .. } = generate_bindings_tokens_from_cc(
        r#"
            struct __DunderStruct final { int x; };
            using AliasToDunder = __DunderStruct;
        "#,
    )?;
    assert_rs_not_matches!(rs_api, quote! { pub type AliasToDunder });
    Ok(())
}

#[gtest]
fn test_rs_type_kind_implements_copy() -> Result<()> {
    let template = r#" LIFETIMES
        struct [[clang::trivial_abi]] TrivialStruct final { int i; };
        struct [[clang::trivial_abi]] UserDefinedCopyConstructor final {
            UserDefinedCopyConstructor(const UserDefinedCopyConstructor&);
        };
        using IntAlias = int;
        using TrivialAlias = TrivialStruct;
        using NonTrivialAlias = UserDefinedCopyConstructor;
        void func(PARAM_TYPE some_param);
    "#;
    assert_impl_all!(i32: Copy);
    assert_impl_all!(&i32: Copy);
    assert_not_impl_any!(&mut i32: Copy);
    assert_impl_all!(Option<&i32>: Copy);
    assert_not_impl_any!(Option<&mut i32>: Copy);
    assert_impl_all!(*const i32: Copy);
    assert_impl_all!(*mut i32: Copy);
    struct Test {
        // Test inputs:
        cc: &'static str,
        lifetimes: bool,
        // Expected test outputs:
        rs: &'static str,
        is_copy: bool,
    }
    let tests = vec![
        // Validity of the next few tests is verified via
        // `assert_[not_]impl_all!` static assertions above.
        Test { cc: "int", lifetimes: true, rs: ":: ffi_11 :: c_int", is_copy: true },
        Test { cc: "const int&", lifetimes: true, rs: "& 'a :: ffi_11 :: c_int", is_copy: true },
        Test { cc: "int&", lifetimes: true, rs: "& 'a mut :: ffi_11 :: c_int", is_copy: false },
        Test { cc: "const int*", lifetimes: true, rs: "* const :: ffi_11 :: c_int", is_copy: true },
        Test { cc: "int*", lifetimes: true, rs: "* mut :: ffi_11 :: c_int", is_copy: true },
        Test {
            cc: "const int*",
            lifetimes: false,
            rs: "* const :: ffi_11 :: c_int",
            is_copy: true,
        },
        Test { cc: "int*", lifetimes: false, rs: "* mut :: ffi_11 :: c_int", is_copy: true },
        Test { cc: "void*", lifetimes: false, rs: "* mut :: ffi_11 :: c_void", is_copy: true },
        Test {
            cc: "const void*",
            lifetimes: false,
            rs: "* const :: ffi_11 :: c_void",
            is_copy: true,
        },
        Test {
            cc: "void* const*",
            lifetimes: false,
            rs: "* const * mut :: ffi_11 :: c_void",
            is_copy: true,
        },
        // Tests below have been thought-through and verified "manually".
        // TrivialStruct is expected to derive Copy.
        Test { cc: "TrivialStruct", lifetimes: true, rs: "crate :: TrivialStruct", is_copy: true },
        Test {
            cc: "UserDefinedCopyConstructor",
            lifetimes: true,
            rs: "crate :: UserDefinedCopyConstructor",
            is_copy: false,
        },
        Test { cc: "IntAlias", lifetimes: true, rs: "crate :: IntAlias", is_copy: true },
        Test { cc: "TrivialAlias", lifetimes: true, rs: "crate :: TrivialAlias", is_copy: true },
        Test {
            cc: "NonTrivialAlias",
            lifetimes: true,
            rs: "crate :: NonTrivialAlias",
            is_copy: false,
        },
    ];
    for test in tests.iter() {
        let test_name = format!("cc='{}', lifetimes={}", test.cc, test.lifetimes);
        let cc_input = template.replace("PARAM_TYPE", test.cc).replace(
            "LIFETIMES",
            if test.lifetimes { "#pragma clang lifetime_elision" } else { "" },
        );
        let proto = ir_proto_from_cc(&cc_input)?;

        let ir = make_test_ir(&proto)?;

        let db_factory = TestDbFactory::new(ir);
        let db = db_factory.make_db();
        let ir = db.ir();

        let f = retrieve_func(ir, "func");
        let t = db.rs_type_kind(f.params()[0].type_().clone())?;

        let fmt = t.to_token_stream(&db).to_string();
        expect_eq!(test.rs, fmt, "Testing: {}", test_name);
        expect_eq!(test.is_copy, t.implements_copy(), "Testing: {}", test_name);
    }
    Ok(())
}

/// Error messages can reach the generated bindings and the error report, so they must name the
/// item instead of printing its `ItemId`, which is an AST node address.
#[gtest]
fn test_find_decl_error_names_item_instead_of_address() -> Result<()> {
    let proto = ir_proto_from_cc("struct SomeStruct {};")?;
    let ir = make_test_ir(&proto)?;
    let db_factory = TestDbFactory::new(ir);
    let db = db_factory.make_db();
    let record_id = db.ir().records().next().unwrap().id();

    let err = db.find_decl::<ir::FfiRc<ir::Func>>(record_id).unwrap_err();

    let message = format!("{err:#}");
    expect_that!(message, contains_substring("`SomeStruct` doesn't refer to a"));
    expect_that!(message, not(contains_substring("ItemId")));
    Ok(())
}

#[gtest]
fn test_find_untyped_decl_panic_does_not_dump_ir() -> Result<()> {
    let proto = ir_proto_from_cc("struct SomeStruct {};")?;
    let ir = make_test_ir(&proto)?;
    let db_factory = TestDbFactory::new(ir);
    let db = db_factory.make_db();
    let missing_id = ir::ItemId::new_for_testing(999_999);

    expect_death!(
        db.find_untyped_decl(missing_id),
        all!(
            contains_substring("Couldn't find decl_id"),
            not(contains_substring("SomeStruct")),
            not(contains_substring("TreeIR")),
        )
    );
    Ok(())
}

#[gtest]
fn test_rs_type_kind_is_shared_ref_to_with_lifetimes() -> Result<()> {
    let cc_input = "#pragma clang lifetime_elision
        struct SomeStruct {};
        void foo(const SomeStruct& foo_param);
        void bar(SomeStruct& bar_param);";
    let proto = ir_proto_from_cc(cc_input)?;

    let ir = make_test_ir(&proto)?;

    let db_factory = TestDbFactory::new(ir);
    let db = db_factory.make_db();
    let ir = db.ir();
    let record = ir.records().next().unwrap();
    let foo_func = retrieve_func(ir, "foo");
    let bar_func = retrieve_func(ir, "bar");

    // const-ref + lifetimes in C++  ===>  shared-ref in Rust
    assert_eq!(foo_func.params().len(), 1);
    let foo_param = &foo_func.params()[0];
    assert_eq!(foo_param.identifier().as_str(), "foo_param");
    let foo_type = db.rs_type_kind(foo_param.type_().clone())?;
    assert!(foo_type.is_shared_ref_to(record));
    assert!(matches!(foo_type, RsTypeKind::Reference { mutability: Mutability::Const, .. }));

    // non-const-ref + lifetimes in C++  ===>  mutable-ref in Rust
    assert_eq!(bar_func.params().len(), 1);
    let bar_param = &bar_func.params()[0];
    expect_eq!(bar_param.identifier().as_str(), "bar_param");
    let bar_type = db.rs_type_kind(bar_param.type_().clone())?;
    expect_false!(bar_type.is_shared_ref_to(record));
    expect_true!(matches!(bar_type, RsTypeKind::Reference { mutability: Mutability::Mut, .. }));

    Ok(())
}

#[gtest]
fn test_rs_type_kind_is_shared_ref_to_without_lifetimes() -> Result<()> {
    let cc_input = "struct SomeStruct {};
         void foo(const SomeStruct& foo_param);";
    let proto = ir_proto_from_cc(cc_input)?;

    let ir = make_test_ir(&proto)?;

    let db_factory = TestDbFactory::new(ir);
    let db = db_factory.make_db();
    let ir = db.ir();
    let record = ir.records().next().unwrap();
    let foo_func = retrieve_func(ir, "foo");

    // const-ref + *no* lifetimes in C++  ===>  const-pointer in Rust
    assert_eq!(foo_func.params().len(), 1);
    let foo_param = &foo_func.params()[0];
    expect_eq!(foo_param.identifier().as_str(), "foo_param");
    let foo_type = db.rs_type_kind(foo_param.type_().clone())?;
    expect_false!(foo_type.is_shared_ref_to(record));
    expect_true!(matches!(foo_type, RsTypeKind::Pointer { mutability: Mutability::Const, .. }));

    Ok(())
}

#[gtest]
fn test_rs_type_kind_lifetimes() -> Result<()> {
    let cc_input = r#"
        #pragma clang lifetime_elision
        using TypeAlias = int&;
        struct SomeStruct {};
        void foo(int a, int& b, int&& c, int* d, int** e, TypeAlias f, SomeStruct g); "#;
    let proto = ir_proto_from_cc(cc_input)?;

    let ir = make_test_ir(&proto)?;

    let db_factory = TestDbFactory::new(ir);
    let db = db_factory.make_db();
    let ir = db.ir();
    let func = retrieve_func(ir, "foo");
    let ret = db.rs_type_kind(func.return_type().clone())?;
    let a = db.rs_type_kind(func.params()[0].type_().clone())?;
    let b = db.rs_type_kind(func.params()[1].type_().clone())?;
    let c = db.rs_type_kind(func.params()[2].type_().clone())?;
    let d = db.rs_type_kind(func.params()[3].type_().clone())?;
    let e = db.rs_type_kind(func.params()[4].type_().clone())?;
    let f = db.rs_type_kind(func.params()[5].type_().clone())?;
    let g = db.rs_type_kind(func.params()[6].type_().clone())?;

    expect_eq!(0, ret.lifetimes().count()); // No lifetimes on `void`.
    expect_eq!(0, a.lifetimes().count()); // No lifetimes on `int`.
    expect_eq!(1, b.lifetimes().count()); // `&'a i32` has a single lifetime.
    expect_eq!(1, c.lifetimes().count()); // `RvalueReference<'a, i32>` has a single lifetime.
    expect_eq!(0, d.lifetimes().count()); // `*mut i32` has no lifetimes.
    expect_eq!(0, e.lifetimes().count()); // `*mut *mut i32` has no lifetimes.
    expect_eq!(1, f.lifetimes().count()); // Lifetime of underlying type should show through.
    expect_eq!(0, g.lifetimes().count()); // No lifetimes on structs (yet).
    Ok(())
}

#[gtest]
fn test_rs_type_kind_lifetimes_raw_ptr() -> Result<()> {
    let cc_input = "void foo(int* a);";
    let proto = ir_proto_from_cc(cc_input)?;

    let ir = make_test_ir(&proto)?;

    let db_factory = TestDbFactory::new(ir);
    let db = db_factory.make_db();
    let ir = db.ir();
    let f = retrieve_func(ir, "foo");
    let a = db.rs_type_kind(f.params()[0].type_().clone())?;
    expect_eq!(0, a.lifetimes().count()); // No lifetimes on `int*`.
    Ok(())
}

#[gtest]
fn test_rs_type_kind_rejects_func_ptr_that_returns_struct_by_value() -> Result<()> {
    let cc_input = r#"
        struct SomeStruct {
          int field;
        };
        SomeStruct (*get_ptr_to_func())();
    "#;
    let proto = ir_proto_from_cc(cc_input)?;

    let ir = make_test_ir(&proto)?;

    let db_factory = TestDbFactory::new(ir);
    let db = db_factory.make_db();
    let ir = db.ir();
    let f = retrieve_func(ir, "get_ptr_to_func");

    // Expecting an error, because passing a struct by value requires a thunk and
    // function pointers don't have a thunk.
    let err = db.rs_type_kind(f.return_type().clone()).unwrap_err();
    let msg = err.to_string();
    expect_eq!(
        msg,
        "Function pointer return type `SomeStruct` requires \
                an FFI thunk (and function pointers don't have a thunk)",
    );
    Ok(())
}

#[gtest]
fn test_rs_type_kind_rejects_func_ptr_that_takes_struct_by_value() -> Result<()> {
    let cc_input = r#"
        struct SomeStruct {
          int field;
        };
        void (*get_ptr_to_func())(SomeStruct);
    "#;
    let proto = ir_proto_from_cc(cc_input)?;

    let ir = make_test_ir(&proto)?;

    let db_factory = TestDbFactory::new(ir);
    let db = db_factory.make_db();
    let ir = db.ir();
    let f = retrieve_func(ir, "get_ptr_to_func");

    // Expecting an error, because passing a struct by value requires a thunk and
    // function pointers don't have a thunk.
    let err = db.rs_type_kind(f.return_type().clone()).unwrap_err();
    let msg = err.to_string();
    expect_eq!(
        msg,
        "Function pointer parameter #0 of type `SomeStruct` requires \
                an FFI thunk (and function pointers don't have a thunk)",
    );
    Ok(())
}

#[gtest]
fn test_rust_keywords_are_escaped_in_rs_api_file() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc("struct type { int dyn; };")?.rs_api;
    assert_rs_matches!(rs_api, quote! { struct r#type { ... r#dyn: ::ffi_11::c_int ... } });
    Ok(())
}

#[gtest]
fn test_leading_colons_for_cpp_type() -> Result<()> {
    let proto = ir_proto_from_cc("struct S {};")?;

    let mut ir = make_test_ir(&proto)?;
    let target = ir.current_target().clone();
    let features = ir.target_crubit_features(&target);
    *ir.target_crubit_features_mut(&target) =
        features | crubit_feature::CrubitFeature::LeadingColonsForCppType;
    let rs_api = generate_bindings_tokens_for_test(ir)?.rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=:: S")]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
            pub struct S
        }
    );
    Ok(())
}

#[gtest]
fn test_rust_keywords_are_not_escaped_in_rs_api_impl_file() -> Result<()> {
    let rs_api_impl = generate_bindings_tokens_from_cc("struct type { int dyn; };")?.rs_api_impl;
    assert_cc_matches!(
        rs_api_impl,
        quote! { static_assert(CRUBIT_OFFSET_OF(dyn, struct type) ... ) }
    );
    Ok(())
}

#[gtest]
fn test_namespace_module_items() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"
        namespace test_namespace_bindings {
            int func();
            struct S {};
            namespace inner {
                int inner_func();
                struct InnerS {};
            }
        }
    "#,
    )?
    .rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            pub mod test_namespace_bindings {
                ...
                pub fn func() -> ::ffi_11::c_int { ... }
                ...
                pub struct S { ... }
                ...
                pub mod inner {
                    ...
                    pub fn inner_func() -> ::ffi_11::c_int { ... }
                    ...
                    pub struct InnerS { ... }
                    ...
                }
                ...
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_detail_outside_of_namespace_module() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"
        namespace test_namespace_bindings {
            int f();
        }
    "#,
    )?
    .rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            pub mod test_namespace_bindings {
                ...
            }
            ...
            mod detail {
                #[allow(unused_imports)]
                use super::*;
                unsafe extern "C" {
                    #[link_name = ...]
                    pub(crate) unsafe fn ...() -> ::ffi_11::c_int;
                }
            }
            ...
        }
    );
    Ok(())
}

#[gtest]
fn test_assertions_outside_of_namespace_module() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"
        namespace test_namespace_bindings {
            struct S {
                int i;
            };
        }
    "#,
    )?
    .rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            pub mod test_namespace_bindings {
                ...
            }
            ...
            const _: () = {
                ...
                assert!(::core::mem::size_of::<crate::test_namespace_bindings::S>() == 4);
                assert!(::core::mem::align_of::<crate::test_namespace_bindings::S>() == 4);
                ...
                assert!(::core::mem::offset_of!(crate::test_namespace_bindings::S, i) == 0);
                ...
            };
        }
    );
    Ok(())
}

#[gtest]
fn test_reopened_namespaces() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"
    namespace test_namespace_bindings {
    namespace inner {}
    }  // namespace test_namespace_bindings

    namespace test_namespace_bindings {
    namespace inner {}
    }  // namespace test_namespace_bindings"#,
    )?
    .rs_api;

    assert_rs_matches!(
        rs_api,
        quote! {
            ...
            pub mod test_namespace_bindings {
                pub mod inner {} ...
            }
            ...
        }
    );
    Ok(())
}

#[gtest]
fn test_qualified_identifiers_in_impl_file() -> Result<()> {
    let rs_api_impl = generate_bindings_tokens_from_cc(
        r#"
    namespace test_namespace_bindings {
        inline void f() {};
        struct S final {};
    }
    inline void useS(test_namespace_bindings::S s) {};"#,
    )?
    .rs_api_impl;

    assert_cc_matches!(
        rs_api_impl,
        quote! {
            extern "C" void ...() {
                test_namespace_bindings::f();
            }
            ...
            extern "C" void ...(struct test_namespace_bindings::S* s) {
                useS(crubit::UnsafeTakeValue(s));
            }
            ...
        }
    );
    Ok(())
}

#[gtest]
fn test_inline_namespace() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"
        namespace test_namespace_bindings {
            inline namespace inner {
                struct MyStruct final {};
            }
            void processMyStruct(MyStruct s);
        }
        void processMyStructOutsideNamespace(test_namespace_bindings::inner::MyStruct s);
        void processMyStructSkipInlineNamespaceQualifier(test_namespace_bindings::MyStruct s);
        "#,
    )?
    .rs_api;

    assert_rs_matches!(
        rs_api,
        quote! {
            ...
            pub mod test_namespace_bindings {
                ...
                pub mod inner {
                    ...
                    pub struct MyStruct {...} ...
                }
                __HASH_TOKEN__[allow(unused_imports)]
                #[doc(inline)]
                pub use inner::*;
                ...
                pub fn processMyStruct(
                    s: crate::test_namespace_bindings::inner::MyStruct)
                ...
            }
            ...
            pub fn processMyStructOutsideNamespace(
                s: crate::test_namespace_bindings::inner::MyStruct)
            ...
            pub fn processMyStructSkipInlineNamespaceQualifier(
                s: crate::test_namespace_bindings::inner::MyStruct)
            ...
        }
    );
    Ok(())
}

#[gtest]
fn test_inline_namespace_not_marked_inline() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"
        inline namespace my_inline {}
        namespace foo {}
        namespace my_inline {  // still an inline namespace!
            struct MyStruct final {};
        }
        "#,
    )?
    .rs_api;

    assert_rs_matches!(
        rs_api,
        quote! {
           ...
           pub mod foo {}
           pub mod my_inline {
               ...
               pub struct MyStruct {...}
               ...
           }
           __HASH_TOKEN__[allow(unused_imports)]
           #[doc(inline)]
           pub use my_inline::*;
           ...
        }
    );
    Ok(())
}

fn enable_supported(ir: &mut IR) {
    *ir.target_crubit_features_mut(&ir.current_target().clone()) =
        crubit_feature::CrubitFeature::Supported | crubit_feature::CrubitFeature::Types;
}

/// Enumerators with unknown attributes on otherwise-ok enums are omitted.
///
/// This is hard to test any other way than token comparison!
#[gtest]
fn test_supported_unknown_attr_enumerator() -> Result<()> {
    let proto = ir_proto_from_cc(
        r#"
        enum Enum {
            kHidden [[maybe_unused]] = 1,
        };
        "#,
    )?;

    let mut ir = make_test_ir(&proto)?;
    enable_supported(&mut ir);
    let BindingsTokens { rs_api, .. } = generate_bindings_tokens_for_test(ir)?;
    assert_rs_matches!(rs_api, quote! {pub struct Enum});
    assert_rs_not_matches!(rs_api, quote! {kHidden});
    Ok(())
}

/// Namespaces with an unknown attribute are not present in supported.
///
/// This is hard to test any other way than token comparison, because it's
/// hard to test for the nonexistence of a module.
#[gtest]
fn test_supported_unknown_attr_namespace() -> Result<()> {
    for nested_notpresent in ["struct NotPresent {};", "struct NotPresent;", "enum NotPresent {};"]
    {
        let proto = ir_proto_from_cc(&format!(
            r#"
            inline namespace [[gnu::abi_tag("tag")]] unknown_attr_namespace {{
                {nested_notpresent}
            }}
            extern "C" {{
                void NotPresent(unknown_attr_namespace::NotPresent);
                unknown_attr_namespace::NotPresent AlsoNotPresent();
            }}
            "#
        ))?;

        let mut ir = make_test_ir(&proto)?;
        enable_supported(&mut ir);
        let BindingsTokens { rs_api, .. } = generate_bindings_tokens_for_test(ir)?;
        // The namespace, and everything in it or using it, will be missing from the
        // output.
        assert_rs_not_matches!(rs_api, quote! {NotPresent});
        assert_rs_not_matches!(rs_api, quote! {AlsoNotPresent});
        assert_rs_not_matches!(rs_api, quote! {unknown_attr_namespace});
    }
    Ok(())
}

/// Namespaces with an unknown attribute are still merged with the same
/// namespace with no unknown attribute.
#[gtest]
fn test_supported_unknown_attr_namespace_merge() -> Result<()> {
    let proto = ir_proto_from_cc(
        r#"
        inline namespace unknown_attr_namespace {
            enum Present {};
        }
        inline namespace [[gnu::abi_tag("tag")]] unknown_attr_namespace {
            enum NotPresent {};
        }
        inline namespace unknown_attr_namespace {
            enum AlsoPresent {};
        }
        "#,
    )?;

    let mut ir = make_test_ir(&proto)?;
    enable_supported(&mut ir);
    let BindingsTokens { rs_api, .. } = generate_bindings_tokens_for_test(ir)?;
    // The namespace, and everything in it or using it, will be missing from the
    // output.
    assert_rs_not_matches!(rs_api, quote! {NotPresent});
    assert_rs_matches!(rs_api, quote! {Present});
    assert_rs_matches!(rs_api, quote! {AlsoPresent});
    assert_rs_matches!(rs_api, quote! {unknown_attr_namespace});
    Ok(())
}

/// Namespaces with an unknown attribute are not present in supported, but
/// their typedefs are.
#[gtest]
fn test_supported_unknown_attr_namespace_typedef() -> Result<()> {
    let proto = ir_proto_from_cc(
        r#"
        inline namespace [[gnu::abi_tag("tag")]] unknown_attr_namespace {
            using NotPresent = int;
        }
        extern "C" {
            void Func(unknown_attr_namespace::NotPresent x);
            unknown_attr_namespace::NotPresent Func2();
        }
        "#,
    )?;

    let mut ir = make_test_ir(&proto)?;
    enable_supported(&mut ir);
    let BindingsTokens { rs_api, .. } = generate_bindings_tokens_for_test(ir)?;
    // The namespace, and everything in it or using it, will be missing from the
    // output.
    assert_rs_not_matches!(rs_api, quote! {NotPresent});
    assert_rs_matches!(rs_api, quote! {pub fn Func(x: ::ffi_11::c_int)});
    assert_rs_matches!(rs_api, quote! {pub fn Func2() -> ::ffi_11::c_int});
    Ok(())
}

#[gtest]
fn test_visibility_attribute_on_functions() -> Result<()> {
    let proto = ir_proto_from_cc(
        r#"
        __attribute__((visibility("default"))) void DefaultVisibilityFunc();
        __attribute__((visibility("hidden"))) void HiddenVisibilityFunc();
        "#,
    )?;

    let mut ir = make_test_ir(&proto)?;
    enable_supported(&mut ir);
    let BindingsTokens { rs_api, .. } = generate_bindings_tokens_for_test(ir)?;
    assert_rs_matches!(rs_api, quote! { pub fn DefaultVisibilityFunc() });
    assert_rs_matches!(rs_api, quote! { pub fn HiddenVisibilityFunc() });
    Ok(())
}

/// The default crubit feature set currently doesn't include supported.
#[gtest]
fn test_default_crubit_features_disabled_supported() -> Result<()> {
    for item in [
        "extern \"C\" void NotPresent() {}",
        "struct NotPresent {};",
        "extern \"C\" int NotPresent() {}",
    ] {
        let proto = ir_proto_from_cc(item)?;

        let mut ir = make_test_ir(&proto)?;
        ir.target_crubit_features_mut(&ir.current_target().clone()).clear();
        let BindingsTokens { rs_api, rs_api_impl } = generate_bindings_tokens_for_test(ir)?;
        assert_rs_not_matches!(rs_api, quote! {NotPresent});
        assert_cc_not_matches!(rs_api_impl, quote! {NotPresent});
    }
    Ok(())
}

/// The default crubit feature set currently doesn't include wrapper.
/// (Note that all experimental features are intended to also be included in
/// the wrapper feature set, so this subsumes any `disabled_experimental`
/// test.)
#[gtest]
fn test_default_crubit_features_disabled_wrapper() -> Result<()> {
    let proto = ir_proto_from_cc("struct NotPresent;")?;

    let mut ir = make_test_ir(&proto)?;
    ir.target_crubit_features_mut(&ir.current_target().clone()).clear();
    let BindingsTokens { rs_api, rs_api_impl } = generate_bindings_tokens_for_test(ir)?;
    assert_rs_not_matches!(rs_api, quote! {NotPresent});
    assert_cc_not_matches!(rs_api_impl, quote! {NotPresent});
    Ok(())
}

#[gtest]
fn test_default_crubit_features_disabled_dependency_supported_function_parameter() -> Result<()> {
    let proto = ir_proto_from_cc_dependency(
        "void Func(NotPresent);",
        /* dependency= */ "struct NotPresent {};",
    )?;

    let mut ir = make_test_ir_dependency(&proto, None)?;
    ir.target_crubit_features_mut(&ir::BazelLabel::from("//test:dependency")).clear();
    enable_supported(&mut ir);
    let BindingsTokens { rs_api, rs_api_impl } = generate_bindings_tokens_for_test(ir)?;
    assert_rs_not_matches!(rs_api, quote! {Func});
    assert_cc_not_matches!(rs_api_impl, quote! {Func});
    Ok(())
}

#[gtest]
fn test_default_crubit_features_disabled_dependency_wrapper_function_parameter() -> Result<()> {
    let proto = ir_proto_from_cc_dependency(
        "void Func(NotPresent);",
        "template <typename T> struct NotPresentTemplate {T x;}; using NotPresent = NotPresentTemplate<int>;",
    )?;

    let mut ir = make_test_ir_dependency(&proto, None)?;
    ir.target_crubit_features_mut(&ir::BazelLabel::from("//test:dependency")).clear();
    enable_supported(&mut ir);
    let BindingsTokens { rs_api, rs_api_impl } = generate_bindings_tokens_for_test(ir)?;
    assert_rs_not_matches!(rs_api, quote! {Func});
    assert_cc_not_matches!(rs_api_impl, quote! {Func});
    Ok(())
}

#[gtest]
fn test_default_crubit_features_disabled_dependency_supported_function_return_type() -> Result<()> {
    let proto = ir_proto_from_cc_dependency("NotPresent Func();", "struct NotPresent {};")?;

    let mut ir = make_test_ir_dependency(&proto, None)?;
    ir.target_crubit_features_mut(&ir::BazelLabel::from("//test:dependency")).clear();
    enable_supported(&mut ir);
    let BindingsTokens { rs_api, rs_api_impl } = generate_bindings_tokens_for_test(ir)?;
    assert_rs_not_matches!(rs_api, quote! {Func});
    assert_cc_not_matches!(rs_api_impl, quote! {Func});
    Ok(())
}

#[gtest]
fn test_default_crubit_features_disabled_dependency_wrapper_function_return_type() -> Result<()> {
    let proto = ir_proto_from_cc_dependency(
        "NotPresent Func();",
        "template <typename T> struct NotPresentTemplate {T x;}; using NotPresent = NotPresentTemplate<int>;")?;

    let mut ir = make_test_ir_dependency(&proto, None)?;
    ir.target_crubit_features_mut(&ir::BazelLabel::from("//test:dependency")).clear();
    enable_supported(&mut ir);
    let BindingsTokens { rs_api, rs_api_impl } = generate_bindings_tokens_for_test(ir)?;
    assert_rs_not_matches!(rs_api, quote! {Func});
    assert_cc_not_matches!(rs_api_impl, quote! {Func});
    Ok(())
}

#[gtest]
fn test_default_crubit_features_disabled_dependency_struct() -> Result<()> {
    for dependency in ["struct NotPresent {signed char x;};", "using NotPresent = signed char;"] {
        let proto = ir_proto_from_cc_dependency("struct Present {NotPresent field;};", dependency)?;

        let mut ir = make_test_ir_dependency(&proto, None)?;
        ir.target_crubit_features_mut(&ir::BazelLabel::from("//test:dependency")).clear();
        enable_supported(&mut ir);
        let BindingsTokens { rs_api, rs_api_impl: _ } = generate_bindings_tokens_for_test(ir)?;
        assert_rs_matches!(
            rs_api,
            quote! {
                pub struct Present {
                    ...
                    pub(crate) field: [::core::mem::MaybeUninit<u8>; 1],
                }
            }
        );
    }
    Ok(())
}

#[gtest]
fn test_default_crubit_features_disabled_template_explicit_specialization() -> Result<()> {
    let proto = ir_proto_from_cc(
        r#"
        template <typename T>
        struct X {
            T t;
        };

        template <>
        struct X<int> {
            int val;
            X<int>() : val(42) {}
        };

        inline X<int> NotPresent() { return X<int>(); }"#,
    )?;

    let mut ir = make_test_ir(&proto)?;
    enable_supported(&mut ir);
    let BindingsTokens { rs_api, rs_api_impl } = generate_bindings_tokens_for_test(ir)?;
    assert_rs_not_matches!(rs_api, quote! {NotPresent});
    assert_cc_not_matches!(rs_api_impl, quote! {NotPresent});
    Ok(())
}

#[gtest]
fn test_default_crubit_features_disabled_variadic_function() -> Result<()> {
    let proto = ir_proto_from_cc(
        r#"
        int sprintf(char* str, const char* format, ...);
        "#,
    )?;

    let mut ir = make_test_ir(&proto)?;
    enable_supported(&mut ir);
    let BindingsTokens { rs_api, rs_api_impl } = generate_bindings_tokens_for_test(ir)?;
    assert_rs_not_matches!(rs_api, quote! {sprintf});
    assert_cc_not_matches!(rs_api_impl, quote! {sprintf});
    Ok(())
}

#[gtest]
fn test_existing_rust_type_assert() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"
            // Broken class: uses i32 but has size 1.
            // (These asserts would fail if this were compiled.)
            class [[clang::annotate("crubit_internal_rust_type", "i32")]] Class final {};"#,
    )?
    .rs_api;

    assert_rs_matches!(
        rs_api,
        quote! {
            assert!(::core::mem::size_of::<i32>() == 1);
        }
    );

    assert_rs_matches!(
        rs_api,
        quote! {
            assert!(::core::mem::align_of::<i32>() == 1);
        }
    );
    Ok(())
}

#[gtest]
fn test_existing_rust_type_c_abi_incompatible() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"
            // Broken class: uses i32 but has size 1.
            // (These asserts would fail if this were compiled.)
            class [[clang::annotate("crubit_internal_rust_type", "i8")]] MyI8 {unsigned char field;};
            MyI8 Make();"#,
    )?.rs_api;

    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn Make() -> i8 {...}
        }
    );

    assert_rs_matches!(
        rs_api,
        quote! {
            pub(crate) unsafe fn ...(__return: *mut ::core::ffi::c_void);
        }
    );
    Ok(())
}

#[gtest]
fn test_existing_rust_type_c_abi_compatible() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"
            class
                [[clang::annotate("crubit_internal_rust_type", "i8")]]
                [[clang::annotate("crubit_internal_same_abi")]]
                MyI8 {unsigned char field;};
            MyI8 Make();"#,
    )?
    .rs_api;

    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn Make() -> i8 {...}
        }
    );

    assert_rs_matches!(
        rs_api,
        quote! {
            pub(crate) unsafe fn ...() -> i8;
        }
    );
    Ok(())
}

/// We cannot generate size/align assertions for incomplete types.
#[gtest]
fn test_existing_rust_type_assert_incomplete() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"
            // Broken class: uses i32 but has size 1.
            // (These asserts would fail if this were compiled.)
            class [[clang::annotate("crubit_internal_rust_type", "i32")]] Incomplete;
        "#,
    )?
    .rs_api;

    assert_rs_not_matches!(
        rs_api,
        quote! {
        const _: () = { ... ::core::mem::size_of::<i32>() ... } }
    );

    assert_rs_not_matches!(
        rs_api,
        quote! {
        const _: () = { ... ::core::mem::align_of::<i32>() ... }}
    );
    Ok(())
}

/// We cannot generate size/align assertions for types with incomplete template arguments.
#[gtest]
fn test_existing_rust_type_assert_incomplete_template_arg() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_assumed_lifetimes_cc(
        r#"
            namespace crubit::rust_type {
            template <typename...>
            struct Args {};
            }

            template <typename T>
            struct [[clang::annotate("crubit_internal_rust_type", "MyGeneric<{}>", crubit::rust_type::Args<T>())]] Generic {};

            struct ForwardDeclared;

            void Function(Generic<ForwardDeclared> x);
        "#,
    )?.rs_api;

    assert_rs_not_matches!(
        rs_api,
        quote! {
            ::core::mem::size_of
        }
    );

    assert_rs_not_matches!(
        rs_api,
        quote! {
            ::core::mem::align_of
        }
    );

    assert_rs_not_matches!(
        rs_api,
        quote! {
            pub fn Function
        }
    );
    Ok(())
}

#[gtest]
fn test_existing_rust_type_reordered_template_args() -> Result<()> {
    let proto = ir_proto_from_assumed_lifetimes_cc(
        r#"
            namespace crubit::rust_type {
            template <typename...>
            struct Args {};
            }

            template <typename T, typename U>
            struct [[clang::annotate("crubit_internal_rust_type", "RustTwoArgs", crubit::rust_type::Args<T, U>())]] TwoArgs {};

            template <typename T, typename U>
            using Reordered = TwoArgs<U, T>;
            
            void AcceptReordered(Reordered<int, float> x);
        "#,
    )?;
    let ir = make_test_ir(&proto)?;

    assert_ir_matches!(
        ir,
        quote! {
           ExistingRustType {
               rs_name: "RustTwoArgs", ...
               template_args: [
                   Type(CcType {
                       variant: Primitive(Float),
                       ...
                   }),
                   Type(CcType {
                       variant: Primitive(Int),
                       ...
                   }),
               ],
               ...
           }
        }
    );
    Ok(())
}

#[gtest]
fn test_existing_rust_type_default_template_args() -> Result<()> {
    let proto = ir_proto_from_assumed_lifetimes_cc(
        r#"
            namespace crubit::rust_type {
            template <typename...>
            struct Args {};
            }

            template <typename T, typename U = int>
            struct [[clang::annotate("crubit_internal_rust_type", "RustTypeWithDefault", crubit::rust_type::Args<T, U>())]] WithDefault {};

            void AcceptWithDefault(WithDefault<float> x);
        "#,
    )?;
    let ir = make_test_ir(&proto)?;

    assert_ir_matches!(
        ir,
        quote! {
           ExistingRustType {
               rs_name: "RustTypeWithDefault", ...
               template_args: [
                   Type(CcType {
                       variant: Primitive(Float),
                       ...
                   }),
                   Type(CcType {
                       variant: Primitive(Int),
                       ...
                   }),
               ],
               ...
           }
        }
    );
    Ok(())
}

#[gtest]
fn test_existing_rust_type_specialized_template_args() -> Result<()> {
    let proto = ir_proto_from_assumed_lifetimes_cc(
        r#"
            namespace crubit::rust_type {
            template <typename...>
            struct Args {};
            }
            template <typename T>
            struct [[clang::annotate("crubit_internal_rust_type", "RustContainer", crubit::rust_type::Args<T>())]] Container {};

            template <>
            struct [[clang::annotate("crubit_internal_rust_type", "RustVoidContainer", crubit::rust_type::Args<>())]] Container<void> {};

            void AcceptSpecialized(Container<float> a, Container<void> b);
        "#,
    )?;
    let ir = make_test_ir(&proto)?;

    assert_ir_matches!(
        ir,
        quote! {
           ExistingRustType(ExistingRustType {
               rs_name: "RustContainer", ...
               template_args: [
                   Type(CcType {
                       variant: Primitive(Float),
                       ...
                   })
               ],
               ...
           }), ...
           ExistingRustType(ExistingRustType {
               rs_name: "RustVoidContainer", ...
               template_args: [],
               ...
           })
        }
    );
    Ok(())
}

#[gtest]
fn test_interpolate_spelled_rust_type() {
    let substs = [Ok(quote! { ::ffi_11::c_int }), Ok(quote! { true })];
    let input = quote! { Result<{}, {}> };
    let expected = quote! { Result<::ffi_11::c_int, true> };
    assert_rs_matches!(
        interpolate_spelled_rust_type(input, &mut substs.into_iter()).unwrap(),
        expected
    );
}

#[gtest]
fn test_interpolate_spelled_rust_type_with_lifetimes() {
    let substs = [Ok(quote! { ::ffi_11::c_int })];
    let lifetime_substs = HashMap::from([("a", quote! { 'a }), ("b", quote! { 'static })]);
    let mut used = false;
    let input = quote! { MyType<{'a}, {}, {'b}> };
    let expected = quote! { MyType<'a, ::ffi_11::c_int, 'static> };
    assert_rs_matches!(
        interpolate_spelled_rust_type_with_lifetimes(
            input,
            &mut substs.into_iter(),
            &lifetime_substs,
            &mut used,
        )
        .unwrap(),
        expected
    );
    assert!(used);

    let mut used_unknown = false;
    let err = interpolate_spelled_rust_type_with_lifetimes(
        quote! { MyType<{'missing}> },
        &mut std::iter::empty(),
        &lifetime_substs,
        &mut used_unknown,
    )
    .unwrap_err();
    expect_that!(err.to_string(), contains_substring("Lifetime `'missing` is not declared"));
}

#[gtest]
fn test_existing_rust_type_with_bridge_type_template_arg_fails() -> Result<()> {
    let proto = ir_proto_from_assumed_lifetimes_cc(&format!(
        r#"
            namespace crubit::rust_type {{
            template <typename...>
            struct Args {{}};
            }}
            template <typename T>
            struct [[clang::annotate("crubit_internal_rust_type", "RustContainer<{{}}>", crubit::rust_type::Args<T>())]] Container {{}};

            namespace {PROTOBUF_NAMESPACE} {{
            struct MessageLite {{}};
            struct Message : public MessageLite {{}};
            }}
            class MyMessage : public {PROTOBUF_NAMESPACE}::Message {{}};

            void Accept(Container<MyMessage> a);
        "#
    ))?;
    let ir = make_test_ir(&proto)?;
    let db_factory = TestDbFactory::new(ir);
    let db = db_factory.make_db();
    let func = retrieve_func(db.ir(), "Accept");
    let rs_type = db.rs_type_kind(func.params()[0].type_().clone())?;
    match rs_type {
        RsTypeKind::Error { error, .. } => {
            expect_that!(
                error.to_string(),
                contains_substring("Type parameter `crate::MyMessage` is a bridged type (such as a Protobuf message or std::string) and is not layout-compatible between Rust and C++. See crubit.rs/types.")
            );
        }
        other => panic!("Expected RsTypeKind::Error, got {other:?}"),
    }
    Ok(())
}

#[gtest]
fn test_existing_rust_type_with_incomplete_template_arg_fails() -> Result<()> {
    let proto = ir_proto_from_assumed_lifetimes_cc(
        r#"
            namespace crubit::rust_type {
            template <typename...>
            struct Args {};
            }
            template <typename T>
            struct [[clang::annotate("crubit_internal_rust_type", "RustContainer<{}>", crubit::rust_type::Args<T>())]] Container {};

            struct ForwardDeclared;

            void Accept(Container<ForwardDeclared> a);
        "#,
    )?;
    let ir = make_test_ir(&proto)?;
    let db_factory = TestDbFactory::new(ir);
    let db = db_factory.make_db();
    let func = retrieve_func(db.ir(), "Accept");
    let rs_type = db.rs_type_kind(func.params()[0].type_().clone())?;
    match rs_type {
        RsTypeKind::Error { error, .. } => {
            expect_that!(
                error.to_string(),
                contains_substring("Type `Container<ForwardDeclared>` uses forward-declared type `crate::ForwardDeclared` as an argument to a layout-compatible generic type. This is not supported. For more on why, see crubit.rs/types#incomplete_types.")
            );
        }
        other => panic!("Expected RsTypeKind::Error, got {other:?}"),
    }
    Ok(())
}

#[gtest]
fn test_std_vector_with_incomplete_type_without_forward_declarations() -> Result<()> {
    let proto = ir_proto_from_cc(
        r#"
        namespace std {
            template <typename T> class allocator {};
            template <typename T, typename Alloc = std::allocator<T>>
            class vector {};
        }
        struct Incomplete;
        void TestVector(std::vector<Incomplete> v);
        "#,
    )?;
    let mut ir = make_test_ir(&proto)?;
    *ir.target_crubit_features_mut(&ir.current_target().clone()) =
        crubit_feature::CrubitFeature::Types.into();
    let db_factory = TestDbFactory::new(ir);
    let db = db_factory.make_db();
    let func = retrieve_func(db.ir(), "TestVector");
    let rs_type = db.rs_type_kind(func.params()[0].type_().clone())?;
    match rs_type {
        RsTypeKind::Error { error, cc_name, .. } => {
            expect_that!(
                error.to_string(),
                contains_substring("Type `std::vector<struct Incomplete, class std::allocator<struct Incomplete>>` has an unsupported template argument `Incomplete`:
  incomplete type")
            );
            expect_that!(
                &*cc_name,
                eq("std::vector<struct Incomplete, class std::allocator<struct Incomplete>>")
            );
        }
        other => panic!("Expected RsTypeKind::Error, got {other:?}"),
    }
    Ok(())
}

#[gtest]
fn test_std_optional_with_incomplete_type_fails() -> Result<()> {
    let proto = ir_proto_from_cc(
        r#"
        namespace std {
            template <typename T>
            class optional {};
        }
        struct Incomplete;
        void TestOptional(std::optional<Incomplete> o);
        "#,
    )?;
    let ir = make_test_ir(&proto)?;
    let db_factory = TestDbFactory::new(ir);
    let db = db_factory.make_db();
    let func = retrieve_func(db.ir(), "TestOptional");
    let rs_type = db.rs_type_kind(func.params()[0].type_().clone())?;
    match rs_type {
        RsTypeKind::Error { error, .. } => {
            expect_that!(
                error.to_string(),
                contains_substring("Type `std::optional<struct Incomplete>` uses forward-declared type `crate::Incomplete` as an argument to a layout-compatible generic type. This is not supported. For more on why, see crubit.rs/types#incomplete_types.")
            );
        }
        other => panic!("Expected RsTypeKind::Error, got {other:?}"),
    }
    Ok(())
}

#[gtest]
fn test_std_pair_with_incomplete_type_fails() -> Result<()> {
    let proto = ir_proto_from_cc(
        r#"
        namespace std {
            template <typename T, typename U>
            struct pair {};
        }
        struct Incomplete;
        void TestPair(std::pair<Incomplete, int> p);
        "#,
    )?;
    let ir = make_test_ir(&proto)?;
    let db_factory = TestDbFactory::new(ir);
    let db = db_factory.make_db();
    let func = retrieve_func(db.ir(), "TestPair");
    let rs_type = db.rs_type_kind(func.params()[0].type_().clone())?;
    match rs_type {
        RsTypeKind::Error { error, .. } => {
            expect_that!(
                error.to_string(),
                contains_substring("Type `std::pair<struct Incomplete, int>` uses forward-declared type `crate::Incomplete` as an argument to a layout-compatible generic type. This is not supported. For more on why, see crubit.rs/types#incomplete_types.")
            );
        }
        other => panic!("Expected RsTypeKind::Error, got {other:?}"),
    }
    Ok(())
}

#[gtest]
fn test_nested_ir_end_to_end() -> Result<()> {
    let header_source = "namespace outer { struct Inner { int x; }; }";

    let proto = ir_testing::ir_proto_from_cc_dependency(
        test_platform(),
        header_source,
        "// no dependencies",
        None,
        /* kythe_annotations= */ false,
        /* carcinize= */ false,
    )?;

    let ir = ir_testing::make_test_ir_dependency(&proto, None)?;

    let rs_api = generate_bindings_tokens_for_test(ir)?.rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            pub mod outer {
                ...
                pub struct Inner {
                    pub x: ::ffi_11::c_int,
                }
                ...
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_std_string_without_layout_compat_feature() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc_dependency(
        "void takes_string_by_value(std::string s);",
        r#"
        namespace std {
            template <typename T> struct char_traits {};
            template <typename T> struct allocator {};
            template <typename CharT, typename Traits = char_traits<CharT>, typename Alloc = allocator<CharT>>
            class basic_string {};
            using string = basic_string<char>;
        }
        "#,
    )?.rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn takes_string_by_value(
                s: ::cc_std::std::string_wrapper
            )
        }
    );
    Ok(())
}

#[gtest]
fn test_std_string_with_layout_compat_feature() -> Result<()> {
    let proto = ir_proto_from_cc_dependency(
        "void takes_string_by_value(std::string s); void takes_string_ref(const std::string& s);",
        r#"
        namespace std {
            template <typename T> struct char_traits {};
            template <typename T> struct allocator {};
            template <typename CharT, typename Traits = char_traits<CharT>, typename Alloc = allocator<CharT>>
            class basic_string {};
            using string = basic_string<char>;
        }
        "#,
    )?;
    let mut ir = make_test_ir_dependency(&proto, None)?;
    let target = ir.current_target().clone();
    let features = ir.target_crubit_features(&target);
    *ir.target_crubit_features_mut(&target) =
        features | crubit_feature::CrubitFeature::LayoutCompatString;
    let rs_api = generate_bindings_tokens_for_test(ir)?.rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn takes_string_by_value(
                s: ::ctor::Ctor![::cc_std::std::string]
            )
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            pub unsafe fn takes_string_ref(
                s: *const ::cc_std::std::string
            )
        }
    );
    Ok(())
}

#[gtest]
fn test_existing_rust_type_with_std_string_without_layout_compat_feature() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc_dependency(
        r#"
        namespace crubit::rust_type {
        template <typename...>
        struct Args {};
        }

        template <typename T>
        struct [[clang::annotate("crubit_internal_rust_type", "MyGeneric<{}>", crubit::rust_type::Args<T>())]] Generic {};

        Generic<std::string> returns_generic_string();
        "#,
        r#"
        namespace std {
            template <typename T> struct char_traits {};
            template <typename T> struct allocator {};
            template <typename CharT, typename Traits = char_traits<CharT>, typename Alloc = allocator<CharT>>
            class basic_string {};
            using string = basic_string<char>;
        }
        "#,
    )?.rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn returns_generic_string() -> ::ctor::Ctor![crate::MyGeneric<::cc_std::std::string>]
        }
    );
    Ok(())
}

#[gtest]
fn test_existing_rust_type_with_std_optional_without_layout_compat_feature() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc_dependency(
        r#"
        namespace crubit::rust_type {
        template <typename...>
        struct Args {};
        }

        template <typename T>
        struct [[clang::annotate("crubit_internal_rust_type", "MyGeneric<{}>", crubit::rust_type::Args<T>())]] Generic {};

        Generic<std::optional<int>> returns_generic_optional();
        "#,
        FAKE_STD_OPTIONAL,
    )?.rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn returns_generic_optional() -> crate::MyGeneric<::cc_std::std::trivial_optional::<::ffi_11::c_int>>
        }
    );
    Ok(())
}

#[gtest]
fn test_existing_rust_type_with_nested_optional_string_without_layout_compat_feature() -> Result<()>
{
    let rs_api = generate_bindings_tokens_from_cc_dependency(
        r#"
        namespace crubit::rust_type {
        template <typename...>
        struct Args {};
        }

        template <typename T>
        struct [[clang::annotate("crubit_internal_rust_type", "MyGeneric<{}>", crubit::rust_type::Args<T>())]] Generic {};

        Generic<std::optional<std::string>> returns_generic_optional_string();
        "#,
        r#"
        namespace std {
            template <typename T> class optional { T t; bool b; };

            template <typename T> struct char_traits {};
            template <typename T> struct allocator {};
            template <typename CharT, typename Traits = char_traits<CharT>, typename Alloc = allocator<CharT>>
            class basic_string {};
            using string = basic_string<char>;
        }
        "#,
    )?.rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn returns_generic_optional_string() -> ::ctor::Ctor![crate::MyGeneric<::cc_std::std::optional::<::cc_std::std::string>>]
        }
    );
    Ok(())
}

/// The C++ source of a fake `std::optional`, laid out the way libc++ and libstdc++ lay it out.
const FAKE_STD_OPTIONAL: &str = r#"
    namespace std {
        template <typename T> class optional { T t; bool b; };
    }
"#;

/// `std::optional<T>` is layout-compatible in every position, including by value. `int` is
/// `Copy`, so the binding is `trivial_optional<T>`.
#[gtest]
fn test_std_optional_is_layout_compatible() -> Result<()> {
    let proto = ir_proto_from_cc_dependency(
        r#"
        struct StructWithOptional final { std::optional<int> o; };
        void takes_optional_by_value(std::optional<int> o);
        void takes_optional_ref(const std::optional<int>& o);
        "#,
        FAKE_STD_OPTIONAL,
    )?;
    let ir = make_test_ir_dependency(&proto, None)?;
    let rs_api = generate_bindings_tokens_for_test(ir)?.rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            pub struct StructWithOptional {
                pub o: ::cc_std::std::trivial_optional::<::ffi_11::c_int>,
            }
        }
    );
    // `std::optional<int>` is trivially copyable in C++, and `cc_std::std::trivial_optional<T>`
    // has no `Drop` impl, so the struct stays `Copy` just as it is in C++.
    assert_rs_matches!(
        rs_api,
        quote! {
            static_assertions::assert_impl_all!(crate::StructWithOptional: Copy, Clone);
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            static_assertions::assert_not_impl_any!(crate::StructWithOptional: Drop);
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn takes_optional_by_value(
                o: ::cc_std::std::trivial_optional::<::ffi_11::c_int>
            )
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            pub unsafe fn takes_optional_ref(
                o: *const ::cc_std::std::trivial_optional::<::ffi_11::c_int>
            )
        }
    );
    Ok(())
}

/// `cc_std::std::optional<T>` stores `T` inline, so it is `!Unpin` exactly when `T` is. Such a
/// `T` is supported: the generated API goes through the same `Ctor` machinery as any other
/// non-Rust-movable type.
#[gtest]
fn test_std_optional_of_non_unpin_type() -> Result<()> {
    let proto = ir_proto_from_cc_dependency(
        r#"
        struct StructWithNonUnpinOptional final { std::optional<NonUnpin> o; };
        void takes_optional_by_value(std::optional<NonUnpin> o);
        "#,
        r#"
        struct NonUnpin final {
            NonUnpin(NonUnpin&&);
        };
        namespace std {
            template <typename T> class optional { T t; bool b; };
        }
        "#,
    )?;
    let ir = make_test_ir_dependency(&proto, None)?;
    let rs_api = generate_bindings_tokens_for_test(ir)?.rs_api;
    // The payload is not Rust-movable, so neither is the `optional` which stores it inline: the
    // by-value parameter is a `Ctor`, exactly as it would be for the payload itself.
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn takes_optional_by_value(
                o: ::ctor::Ctor![::cc_std::std::optional::<::dependency::NonUnpin>]
            )
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            pub struct StructWithNonUnpinOptional {
                pub o: ::cc_std::std::optional::<::dependency::NonUnpin>,
            }
        }
    );
    Ok(())
}

/// A record can force a `Copy` derive with `CRUBIT_DERIVE("Copy")`, which bypasses the
/// `is_unpin()` check in `Record::should_derive_copy`. `trivial_optional<T>` is `Copy` and has no
/// `Drop` impl, so it must not be used for a `T` which is not Rust-movable, however `Copy` the
/// C++ type claims to be.
#[gtest]
fn test_std_optional_of_non_unpin_copy_type_is_not_trivial() -> Result<()> {
    let proto = ir_proto_from_cc_dependency(
        r#"
        void takes_optional_by_value(std::optional<NonUnpinCopy> o);
        "#,
        r#"
        struct [[clang::annotate("crubit_internal_trait_derive", "Copy")]] NonUnpinCopy final {
            NonUnpinCopy(NonUnpinCopy&&);
        };
        namespace std {
            template <typename T> class optional { T t; bool b; };
        }
        "#,
    )?;
    let ir = make_test_ir_dependency(&proto, None)?;
    let rs_api = generate_bindings_tokens_for_test(ir)?.rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn takes_optional_by_value(
                o: ::ctor::Ctor![::cc_std::std::optional::<::dependency::NonUnpinCopy>]
            )
        }
    );
    assert_rs_not_matches!(rs_api, quote! { trivial_optional });
    Ok(())
}

/// A `CRUBIT_BRIDGE` type has no layout-compatible form, so `cc_std::std::optional<T>` cannot
/// hold it. `std::optional<T>` of such a type keeps the composable bridging to `Option<T>` rather
/// than losing its bindings entirely.
#[gtest]
fn test_std_optional_of_bridge_type() -> Result<()> {
    let proto = ir_proto_from_cc_dependency(
        r#"
        void takes_optional_bridge(std::optional<CppStruct> o);
        std::optional<CppStruct> returns_optional_bridge();
        "#,
        r#"
        struct
            [[clang::annotate("crubit_bridge_rust_name", "RustStruct")]]
            [[clang::annotate("crubit_bridge_abi_rust", "RustStructAbi")]]
            [[clang::annotate("crubit_bridge_abi_cpp", "::crubit::CppStructAbi")]]
            CppStruct {};
        namespace std {
            template <typename T> class optional { T t; bool b; };
        }
        "#,
    )?;
    let ir = make_test_ir_dependency(&proto, None)?;
    let rs_api = generate_bindings_tokens_for_test(ir)?.rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn takes_optional_bridge(o: ::core::option::Option<::dependency::RustStruct>)
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn returns_optional_bridge() -> ::core::option::Option<::dependency::RustStruct>
        }
    );
    assert_rs_not_matches!(rs_api, quote! { cc_std::std::optional });
    assert_rs_not_matches!(rs_api, quote! { trivial_optional });
    Ok(())
}

/// A `CRUBIT_INTERNAL_RUST_TYPE` which is not trivially destructible in C++ needs its destructor
/// (in Rust, its `Drop` impl) to run. `trivial_optional<T>` has no `Drop` impl, so it would leak
/// the payload; the binding must be `cc_std::std::optional<T>` instead.
#[gtest]
fn test_std_optional_of_non_trivial_existing_rust_type_is_not_trivial() -> Result<()> {
    let proto = ir_proto_from_cc_dependency(
        r#"
        void takes_optional_by_value(std::optional<NonTrivial> o);
        "#,
        r#"
        class [[clang::annotate("crubit_internal_rust_type", "RustNonTrivial")]] NonTrivial final {
          public:
            NonTrivial(const NonTrivial&);
            ~NonTrivial();
          private:
            void* rep_;
        };
        namespace std {
            template <typename T> class optional { T t; bool b; };
        }
        "#,
    )?;
    let ir = make_test_ir_dependency(&proto, None)?;
    let rs_api = generate_bindings_tokens_for_test(ir)?.rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn takes_optional_by_value(o: ::cc_std::std::optional::<::dependency::RustNonTrivial>)
        }
    );
    assert_rs_not_matches!(rs_api, quote! { trivial_optional });
    Ok(())
}

/// Like `test_std_optional_of_non_trivial_existing_rust_type_is_not_trivial`, but with the
/// `CRUBIT_INTERNAL_RUST_TYPE` annotation on a forward declaration and `[[clang::trivial_abi]]`, as
/// `absl::Status` has.
#[gtest]
fn test_std_optional_of_forward_declared_non_trivial_existing_rust_type_is_not_trivial(
) -> Result<()> {
    let proto = ir_proto_from_cc_dependency(
        r#"
        void takes_optional_by_value(std::optional<NonTrivial> o);
        "#,
        r#"
        class [[clang::trivial_abi]]
            [[clang::annotate("crubit_internal_rust_type", "RustNonTrivial")]] NonTrivial;
        class [[clang::trivial_abi]] NonTrivial final {
          public:
            NonTrivial(const NonTrivial&);
            ~NonTrivial();
          private:
            void* rep_;
        };
        namespace std {
            template <typename T> class optional { T t; bool b; };
        }
        "#,
    )?;
    let ir = make_test_ir_dependency(&proto, None)?;
    let rs_api = generate_bindings_tokens_for_test(ir)?.rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn takes_optional_by_value(o: ::cc_std::std::optional::<::dependency::RustNonTrivial>)
        }
    );
    assert_rs_not_matches!(rs_api, quote! { trivial_optional });
    Ok(())
}

/// An owned protobuf message is bridged by value and has no layout-compatible form, so
/// `std::optional<Message>` keeps the composable bridging to `Option<Message>`.
#[gtest]
fn test_std_optional_of_owned_proto() -> Result<()> {
    let proto = ir_proto_from_assumed_lifetimes_cc_dependency(
        r#"
        void takes_optional_message(std::optional<MyMessage> o);
        "#,
        &format!(
            r#"
            namespace {PROTOBUF_NAMESPACE} {{
            struct MessageLite {{}};
            struct Message : public MessageLite {{}};
            }}
            class MyMessage : public {PROTOBUF_NAMESPACE}::Message {{}};
            namespace std {{
                template <typename T> class optional {{ T t; bool b; }};
            }}
            "#
        ),
    )?;
    let ir = make_test_ir_dependency(&proto, Some("assume_lifetimes"))?;
    let rs_api = generate_bindings_tokens_for_test(ir)?.rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn takes_optional_message(o: ::core::option::Option<::dependency::MyMessage>)
        }
    );
    assert_rs_not_matches!(rs_api, quote! { cc_std::std::optional });
    assert_rs_not_matches!(rs_api, quote! { trivial_optional });
    Ok(())
}

#[gtest]
fn test_proto_message_references() -> Result<()> {
    let proto = ir_proto_from_assumed_lifetimes_cc_dependency(
        r#"
        void takes_const_ref(const MyMessage& msg);
        void takes_mut_ref(MyMessage& msg);
        const MyMessage& returns_const_ref(const MyMessage& msg);
        "#,
        &format!(
            r#"
            namespace {PROTOBUF_NAMESPACE} {{
            struct MessageLite {{}};
            struct Message : public MessageLite {{}};
            }}
            class MyMessage : public {PROTOBUF_NAMESPACE}::Message {{}};
            "#
        ),
    )?;
    let mut ir = make_test_ir_dependency(&proto, Some("assume_lifetimes"))?;
    let target = ir.current_target().clone();
    let features = ir.target_crubit_features(&target);
    *ir.target_crubit_features_mut(&target) =
        features | crubit_feature::CrubitFeature::ProtoReferences;
    let rs_api = generate_bindings_tokens_for_test(ir)?.rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn takes_const_ref<'msg>(
                msg: ::dependency::MyMessageView<'msg>
            )
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn takes_mut_ref<'msg>(
                msg: ::dependency::MyMessageMut<'msg>
            )
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn returns_const_ref<'msg>(
                msg: ::dependency::MyMessageView<'msg>
            ) -> ::dependency::MyMessageView<'msg>
        }
    );
    Ok(())
}

#[gtest]
fn test_existing_rust_type_with_label_hint() -> Result<()> {
    let mut proto = ir_proto_from_assumed_lifetimes_cc(
        r#"
            struct [[clang::annotate("crubit_internal_rust_type", "::my_crate::MyType")]]
            [[clang::annotate("crubit_internal_rust_type_label_hint", "//other/pkg:my_crate")]]
            MyStruct {};
            void Func(MyStruct x);
        "#,
    )?;
    proto.crate_names.insert("//other/pkg:my_crate".into(), "mangled_my_crate".into());
    let ir = make_test_ir(&proto)?;
    let rs_api = generate_bindings_tokens_for_test(ir)?.rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn Func(x: ::mangled_my_crate::MyType)
        }
    );
    Ok(())
}

#[gtest]
fn test_existing_rust_type_auto_infer_owning_target() -> Result<()> {
    let mut proto = ir_proto_from_assumed_lifetimes_cc_dependency(
        r#"
            void Func(MyType x);
        "#,
        r#"
            struct [[clang::annotate("crubit_internal_rust_type", "::dependency::MyType")]]
            MyType {};
        "#,
    )?;
    proto.crate_names.insert("//test:dependency".into(), "mangled_dependency".into());
    let ir = make_test_ir_dependency(&proto, None)?;
    let rs_api = generate_bindings_tokens_for_test(ir)?.rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn Func(x: ::mangled_dependency::MyType)
        }
    );
    Ok(())
}

/// A relative `rs_name` (no leading `::`) is relative to the crate root of the
/// owning target, so its first segment is a module and must not be mistaken for
/// a crate name -- even when it happens to match the owning target's name.
///
/// This is the shape produced for proto enums: `MyMessage::MyEnum` in
/// `//test:dependency` is imported with `rs_name` `dependency::MyEnum`.
#[gtest]
fn test_existing_rust_type_relative_path_matching_target_name_does_not_infer_hint() -> Result<()> {
    let mut proto = ir_proto_from_assumed_lifetimes_cc_dependency(
        r#"
            void Func(MyType x);
        "#,
        r#"
            struct [[clang::annotate("crubit_internal_rust_type", "dependency::MyType")]]
            MyType {};
        "#,
    )?;
    proto.crate_names.insert("//test:dependency".into(), "mangled_dependency".into());
    let ir = make_test_ir_dependency(&proto, None)?;
    let rs_api = generate_bindings_tokens_for_test(ir)?.rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn Func(x: ::mangled_dependency::dependency::MyType)
        }
    );
    Ok(())
}

/// An `rs_name` beginning with the `crate` keyword refers to the crate of the
/// target defining the annotated declaration, so it resolves to that target's
/// (possibly mangled) crate name without needing a label hint.
#[gtest]
fn test_existing_rust_type_crate_relative_path() -> Result<()> {
    let mut proto = ir_proto_from_assumed_lifetimes_cc_dependency(
        r#"
            void Func(MyType x);
        "#,
        r#"
            struct [[clang::annotate("crubit_internal_rust_type", "crate::MyType")]]
            MyType {};
        "#,
    )?;
    proto.crate_names.insert("//test:dependency".into(), "mangled_dependency".into());
    let ir = make_test_ir_dependency(&proto, None)?;
    let rs_api = generate_bindings_tokens_for_test(ir)?.rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn Func(x: ::mangled_dependency::MyType)
        }
    );
    Ok(())
}

#[gtest]
fn test_existing_rust_type_label_hint_mismatch_fails() -> Result<()> {
    let proto = ir_proto_from_assumed_lifetimes_cc(
        r#"
            struct [[clang::annotate("crubit_internal_rust_type", "::my_crate::MyType")]]
            [[clang::annotate("crubit_internal_rust_type_label_hint", "//other/pkg:other_crate")]]
            MyStruct {};
            void Func(MyStruct x);
        "#,
    )?;
    let ir = make_test_ir(&proto)?;
    let db_factory = TestDbFactory::new(ir);
    let db = db_factory.make_db();
    let func = retrieve_func(db.ir(), "Func");
    let rs_type = db.rs_type_kind(func.params()[0].type_().clone())?;
    match rs_type {
        RsTypeKind::Error { error, .. } => {
            expect_that!(
                error.to_string(),
                contains_substring("CRUBIT_INTERNAL_RUST_TYPE error: crate name `my_crate` in Rust path `::my_crate::MyType` does not match target name `other_crate` in hint `//other/pkg:other_crate`")
            );
        }
        other => panic!("Expected RsTypeKind::Error, got {other:?}"),
    }
    Ok(())
}

#[gtest]
fn test_cc_type_debug_name_for_c_arrays() -> Result<()> {
    let proto = ir_proto_from_assumed_lifetimes_cc(
        r#"
        struct DebugTypes {
            int matrix[2][4];
            const int const_row[3];
            int (*ptr_to_arr)[4];
            const int (&ref_to_matrix)[2][4];
        };
        "#,
    )?;
    let ir = make_test_ir(&proto)?;
    let db_factory = TestDbFactory::new(ir);
    let db = db_factory.make_db();
    let rec = db.ir().records().find(|r| r.cc_name() == "DebugTypes").unwrap();
    assert_eq!(db.cc_type_debug_name(rec.fields()[0].type_()), "int[2][4]");
    assert_eq!(db.cc_type_debug_name(rec.fields()[1].type_()), "const int[3]");
    assert_eq!(db.cc_type_debug_name(rec.fields()[2].type_()), "int (*)[4]");
    expect_eq!(db.cc_type_debug_name(rec.fields()[3].type_()), "const int (&)[2][4]");
    Ok(())
}

#[gtest]
fn test_existing_rust_type_single_ident_matching_target_name_does_not_infer_hint() -> Result<()> {
    let proto = ir_proto_from_assumed_lifetimes_cc(
        r#"
            struct [[clang::annotate("crubit_internal_rust_type", "testing_target")]]
            MyStruct {};
            void Func(MyStruct x);
        "#,
    )?;
    let ir = make_test_ir(&proto)?;
    let db_factory = TestDbFactory::new(ir);
    let db = db_factory.make_db();
    let func = retrieve_func(db.ir(), "Func");
    let rs_type = db.rs_type_kind(func.params()[0].type_().clone())?;
    let fmt = rs_type.to_token_stream(&db).to_string();
    expect_eq!("crate :: testing_target", fmt);
    Ok(())
}

#[gtest]
fn test_existing_rust_type_const_generic_int_is_unsuffixed() -> Result<()> {
    let proto = ir_proto_from_assumed_lifetimes_cc(
        r#"
            namespace crubit::rust_type {
            template <typename...>
            struct Args {};
            template <auto>
            struct Const {};
            }  // namespace crubit::rust_type

            template <typename T, unsigned long N, int Tag, long long MinVal>
            struct [[clang::annotate(
                "crubit_internal_rust_type",
                "crate::RustConstGeneric<{}, {}, {}, {}>",
                crubit::rust_type::Args<
                    T, crubit::rust_type::Const<N>,
                    crubit::rust_type::Const<Tag>,
                    crubit::rust_type::Const<MinVal>>())]]
            CppConstGeneric {
              T elements[N];
            };

            void Func(
                CppConstGeneric<int, 3, -5, -9223372036854775807LL - 1LL> x);
        "#,
    )?;
    let ir = make_test_ir(&proto)?;
    let rs_api = generate_bindings_tokens_for_test(ir)?.rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn Func(
                x: crate::RustConstGeneric<::ffi_11::c_int, 3, -5, -9223372036854775808>
            )
        }
    );
    Ok(())
}

#[gtest]
fn test_c_array_globals_and_type_aliases() -> Result<()> {
    let proto = ir_proto_from_assumed_lifetimes_cc(
        r#"
        using IntRow = int[4];
        using PtrToArr = int (*)[4];
        using RefToArr = int (&)[4];
        extern int global_arr[4];
        extern const int const_global_arr[4];
        extern IntRow global_alias_arr;
        extern int normal_global;
        "#,
    )?;
    let ir = make_test_ir(&proto)?;
    let rs_api = generate_bindings_tokens_for_test(ir)?.rs_api;

    // Type aliases to supported C-style arrays generate a public Rust type alias.
    // Type aliases to pointers or references to C-style arrays are not yet supported.
    assert_rs_matches!(
        rs_api,
        quote! {
            pub type IntRow = [::ffi_11::c_int; 4];
        }
    );
    assert_rs_not_matches!(rs_api, quote! { pub type PtrToArr });
    assert_rs_not_matches!(rs_api, quote! { pub type RefToArr });

    // Global variables of C-style array type (direct or aliased) are not supported and are omitted,
    // while normal globals are supported.
    assert_rs_not_matches!(rs_api, quote! { static mut global_arr });
    assert_rs_not_matches!(rs_api, quote! { static const_global_arr });
    assert_rs_not_matches!(rs_api, quote! { static mut global_alias_arr });
    assert_rs_matches!(
        rs_api,
        quote! {
            pub static mut normal_global: ::ffi_11::c_int;
        }
    );
    Ok(())
}

#[gtest]
fn test_c_array_template_args() -> Result<()> {
    let proto = ir_proto_from_assumed_lifetimes_cc(
        r#"
        template <typename T>
        struct Wrapper {
            T val;
            T* ptr;
        };
        void use_wrapper(Wrapper<int[4]> w);
        void use_matrix_wrapper(Wrapper<int[2][4]> w);

        namespace crubit::rust_type {
        template <typename...>
        struct Args {};
        }

        template <typename T>
        struct [[clang::annotate("crubit_internal_rust_type", "RustContainer<{}>",
                 crubit::rust_type::Args<T>())]] Container {};
        void use_generic_container(Container<int[4]> c);
        "#,
    )?;
    let ir = make_test_ir(&proto)?;
    let BindingsTokens { rs_api, rs_api_impl } = generate_bindings_tokens_for_test(ir)?;

    // Concrete monomorphized C++ class templates receive monomorphized struct bindings: direct
    // array fields (`T val`) get typed `[T; N]` bindings, while pointers to arrays (`T* ptr`)
    // fall back to opaque byte blobs. Generic Rust container instantiations with C-style array
    // type parameters are not supported and are omitted.
    assert_rs_matches!(
        rs_api,
        quote! {
            pub struct __CcTemplateInst7WrapperIA4_iE {
                pub val: [::ffi_11::c_int; 4],
                ...
                pub(crate) ptr: [::core::mem::MaybeUninit<u8>; ...],
            }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            pub struct __CcTemplateInst7WrapperIA2_A4_iE {
                pub val: [[::ffi_11::c_int; 4]; 2],
                ...
                pub(crate) ptr: [::core::mem::MaybeUninit<u8>; ...],
            }
        }
    );
    assert_cc_matches!(
        rs_api_impl,
        quote! {
            static_assert(CRUBIT_SIZEOF(struct Wrapper<int[2][4]>) == ...);
        }
    );
    assert_rs_not_matches!(rs_api, quote! { pub unsafe fn use_generic_container });
    expect_true!(
        rs_api.to_string().contains("uses C-style array type `int[4]`"),
        "expected diagnostic mentioning C-style array type in generic container: {rs_api}"
    );
    Ok(())
}

#[gtest]
fn test_box_rejects_non_unpin_and_incomplete_pointees() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"
            namespace crubit::rust_type {
            template <typename...>
            struct Args {};
            }

            namespace rs {
            template <typename T>
            struct [[clang::annotate("crubit_internal_rust_type", "::alloc::boxed::Box<{}>",
                                     crubit::rust_type::Args<T>())]] Box {
              T* ptr_;
            };
            template <typename T>
            struct [[clang::annotate(
                "crubit_internal_rust_type",
                "::core::pin::Pin<::alloc::boxed::Box<{}>>",
                crubit::rust_type::Args<T>())]] PinBox {
              T* ptr_;
            };
            template <typename T>
            struct [[clang::annotate("crubit_internal_rust_type", "::alloc::boxed::Box<[{}]>",
                                     crubit::rust_type::Args<T>())]] SliceBox {
              T* ptr_;
              unsigned long len_;
            };
            }  // namespace rs

            struct NonTrivial {
              NonTrivial(NonTrivial&&) {}
              ~NonTrivial() {}
            };
            struct ForwardDeclared;

            rs::PinBox<NonTrivial> AcceptedPinBox();
            rs::Box<NonTrivial> RejectedBox();
            rs::SliceBox<NonTrivial> RejectedSliceBox();
            rs::Box<ForwardDeclared> RejectedIncompleteBox();
        "#,
    )?
    .rs_api;

    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn AcceptedPinBox() -> ::core::pin::Pin<::alloc::boxed::Box<crate::NonTrivial>>
        }
    );
    assert_rs_not_matches!(rs_api, quote! { pub fn RejectedBox });
    assert_rs_not_matches!(rs_api, quote! { pub fn RejectedSliceBox });
    assert_rs_not_matches!(rs_api, quote! { pub fn RejectedIncompleteBox });
    let rendered = rs_api.to_string();
    expect_that!(rendered, contains_substring("`rs::Box<T>` cannot be used with `T` = `crate::NonTrivial` because `T` is not Rust-movable (`!Unpin`)"));
    expect_that!(rendered, contains_substring("`rs::SliceBox<T>` cannot be used with `T` = `crate::NonTrivial` because `T` is not Rust-movable (`!Unpin`)"));
    expect_that!(
        rendered,
        contains_substring("uses forward-declared type `crate::ForwardDeclared`")
    );
    Ok(())
}
#[gtest]
fn test_unnameable_template_instantiation_with_nested_static_var_has_doc_hidden_mod() -> Result<()>
{
    let mut proto = ir_proto_from_cc(
        r#"
        #pragma clang lifetime_elision
        struct Donor {
            static int count;
        };
        template <typename T>
        struct [[clang::annotate("crubit_always_instantiate")]] MyTemplate {
            void Method() const {}
        };
        void Foo(MyTemplate<int> t);
        "#,
    )?;

    // Clang importer does not yet import nested items of template specializations directly, so
    // reparent `Donor::count` onto `MyTemplate<int>` in `IRProto` to verify that any non-empty
    // nested-items module on a mangled template instantiation is `#[doc(hidden)]` and omits method
    // free functions.
    let target = proto.current_target.clone();
    let mut items = proto.top_level_items.get(&target).unwrap().to_vec();
    let mut count_item = None;
    let mut template_id = None;
    for item in &mut items {
        if let ir::Item::Record(ref mut rec) = *item {
            if rec.rs_name.identifier.as_str() == "Donor" {
                let rec_mut = rec.make_mut();
                for child in rec_mut.children.as_slice() {
                    if matches!(child, ir::Item::GlobalVar(_)) {
                        count_item = Some(child.clone());
                    }
                }
                rec_mut.children = Default::default();
            } else if rec.rs_name.identifier.as_str() == "__CcTemplateInst10MyTemplateIiE" {
                template_id = Some(rec.id);
            }
        }
    }
    let mut count_item = count_item.expect("Donor::count GlobalVar should exist");
    let template_id = template_id.expect("__CcTemplateInst10MyTemplateIiE should exist");
    if let ir::Item::GlobalVar(ref mut gv) = count_item {
        gv.make_mut().set_enclosing_item_id(template_id);
    }
    for item in &mut items {
        if let ir::Item::Record(ref mut rec) = *item
            && rec.id == template_id
        {
            let mut children = rec.children.to_vec();
            children.push(count_item);
            rec.make_mut().children = children.into();
            break;
        }
    }
    proto.top_level_items.insert(target, items.into());

    let ir = make_test_ir(&proto)?;
    let BindingsTokens { rs_api, .. } = generate_bindings_tokens_for_test(ir)?;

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
                }
                ...
                #[doc(hidden)]
                pub mod cc_template_inst10_my_template_ii_e {
                    unsafe extern "C" {
                        ...
                        pub static mut count: ::ffi_11::c_int;
                    }
                }
            }
        }
    );
    assert_rs_not_matches!(
        rs_api,
        quote! {
            pub mod cc_template_inst10_my_template_ii_e {
                ...
                pub fn Method ...
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_reexported_namespaces() -> Result<()> {
    let mut proto = ir_testing::ir_proto_from_cc(
        multiplatform_testing::Platform::X86Linux,
        r#"
        namespace test_namespace {}
        namespace outer { namespace inner {} }
        "#,
    )?;
    proto.reexported_namespaces.push("test_namespace".into());
    proto.reexported_namespaces.push("outer::inner".into());

    let ir = ir_testing::make_test_ir(&proto)?;
    let BindingsTokens { rs_api, .. } = generate_bindings_tokens_for_test(ir)?;

    assert_rs_matches!(
        rs_api,
        quote! {
            #[doc(inline)]
            pub use crate::test_namespace::*;

            #[doc(inline)]
            pub use crate::outer::inner::*;
        }
    );
    Ok(())
}

#[gtest]
fn test_predefined_sugar_types_without_cstddef_include() -> Result<()> {
    let BindingsTokens { rs_api, rs_api_impl } = generate_bindings_tokens_from_cc(
        r#"
            using Size = decltype(sizeof(0));
            using PtrDiff = decltype(static_cast<int*>(nullptr) - static_cast<int*>(nullptr));
            inline decltype(sizeof(0)) identity_size(decltype(sizeof(0)) x) { return x; }
            inline PtrDiff identity_ptrdiff(PtrDiff x) { return x; }
        "#,
    )?;
    assert_rs_matches!(
        rs_api,
        quote! {
            pub type Size = usize;
            ...
            pub type PtrDiff = isize;
            ...
            pub fn identity_size(x: usize) -> usize { ... }
            ...
            pub fn identity_ptrdiff(x: crate::PtrDiff) -> crate::PtrDiff { ... }
        }
    );
    assert_cc_matches!(
        rs_api_impl,
        quote! {
            ...
            __HASH_TOKEN__ include < cstddef >
            ...
        }
    );
    Ok(())
}
#[gtest]
fn test_std_variant_trivial() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"
        namespace std { template <typename... Ts> class variant { char c; }; }
        std::variant<int, float> v;
    "#,
    )?
    .rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            pub static mut v: ::cc_std::trivial_variant![::ffi_11::c_int, f32];
        }
    );
    Ok(())
}

#[gtest]
fn test_std_variant_one_element() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"
        namespace std { template <typename... Ts> class variant { char c; }; }
        std::variant<int> v;
    "#,
    )?
    .rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            pub static mut v: ::cc_std::trivial_variant![::ffi_11::c_int];
        }
    );
    Ok(())
}

#[gtest]
fn test_std_variant_non_trivial() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"
        namespace std { template <typename... Ts> class variant { char c; }; }
        struct NonTrivial {
            ~NonTrivial();
        };
        std::variant<int, NonTrivial> v;
    "#,
    )?
    .rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            pub static mut v: ::cc_std::variant![::ffi_11::c_int, crate::NonTrivial];
        }
    );
    Ok(())
}

#[gtest]
fn test_std_variant_of_non_trivial_existing_rust_type_is_not_trivial() -> Result<()> {
    let proto = ir_proto_from_cc_dependency(
        r#"
        void takes_variant_by_value(std::variant<int, NonTrivial> v);
        "#,
        r#"
        class [[clang::annotate("crubit_internal_rust_type", "RustNonTrivial")]] NonTrivial final {
          public:
            NonTrivial(const NonTrivial&);
            ~NonTrivial();
          private:
            void* rep_;
        };
        namespace std {
            template <typename... Ts> class variant { char c; };
        }
        "#,
    )?;
    let ir = make_test_ir_dependency(&proto, None)?;
    let rs_api = generate_bindings_tokens_for_test(ir)?.rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn takes_variant_by_value(
                v: ::cc_std::variant![::ffi_11::c_int, ::dependency::RustNonTrivial]
            )
        }
    );
    assert_rs_not_matches!(rs_api, quote! { trivial_variant });
    Ok(())
}

#[gtest]
fn test_std_variant_seventeen_elements() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"
        namespace std { template <typename... Ts> class variant { char c; }; }
        std::variant<
            int, int, int, int,
            int, int, int, int,
            int, int, int, int,
            int, int, int, int,
            int> v;
    "#,
    )?
    .rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
                    pub static mut v: ::cc_std::trivial_variant![
        ::ffi_11::c_int,
        ::ffi_11::c_int,
        ::ffi_11::c_int,
        ::ffi_11::c_int,
        ::ffi_11::c_int,
        ::ffi_11::c_int,
        ::ffi_11::c_int,
        ::ffi_11::c_int,
        ::ffi_11::c_int,
        ::ffi_11::c_int,
        ::ffi_11::c_int,
        ::ffi_11::c_int,
        ::ffi_11::c_int,
        ::ffi_11::c_int,
        ::ffi_11::c_int,
        ::ffi_11::c_int,
        ::ffi_11::c_int
        ];
                }
    );
    Ok(())
}

#[gtest]
fn test_std_variant_of_non_unpin_type() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc_dependency(
        r#"
        namespace std { template <typename... Ts> class variant { char c; }; }
        void takes_variant_by_value(std::variant<int, dependency::NonUnpin> v);
    "#,
        r#"
        namespace dependency {
            struct NonUnpin {
                NonUnpin();
                NonUnpin(const NonUnpin&);
                ~NonUnpin();
            };
        }
        "#,
    )?
    .rs_api;

    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn takes_variant_by_value(
               v: ::ctor::Ctor![::cc_std::variant![::ffi_11::c_int, ::dependency::dependency::NonUnpin]]
            )
        }
    );
    Ok(())
}

#[gtest]
fn test_std_variant_with_incomplete_type_fails() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"
        namespace std { template <typename... Ts> class variant { char c; }; }
        struct Incomplete;
        void f(std::variant<int, Incomplete> v);
    "#,
    )?
    .rs_api;
    assert_rs_not_matches!(rs_api, quote! { pub fn f });
    expect_true!(rs_api.to_string().contains("uses forward-declared type"));
    Ok(())
}

#[gtest]
fn test_std_variant_ebo_failure() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"
        namespace std {
        struct EmptyBase {};
        template <typename... Ts>
        struct VariantImpl;
        template <typename T, typename... Rest>
        struct VariantImpl<T, Rest...> {
          T head;
        };
        template <typename... Ts>
        class variant : private EmptyBase {
          VariantImpl<Ts...> impl;
          unsigned char index;
        };
        }
        struct CollidesWithEmptyBase : std::EmptyBase {
          int x;
        };
        void f(std::variant<CollidesWithEmptyBase, double> v);
    "#,
    )?
    .rs_api;
    if test_platform().uses_msvc_cxx_abi() {
        assert_rs_matches!(
            rs_api,
            quote! {
                pub fn f(v: ::cc_std::trivial_variant![crate::CollidesWithEmptyBase, f64])
            }
        );
    } else {
        assert_rs_not_matches!(rs_api, quote! { pub fn f });
        expect_true!(rs_api
            .to_string()
            .contains("std::variant fails Itanium ABI empty base optimization"));
    }
    Ok(())
}

#[gtest]
fn test_unsupported_type_alias_includes_missing_feature_reason() -> Result<()> {
    let proto =
        ir_proto_from_cc_dependency("void UsesDepAlias(DepAlias x);", "using DepAlias = int;")?;
    let mut ir = make_test_ir(&proto)?;
    let current_target = ir.current_target().clone();
    *ir.target_crubit_features_mut(&current_target) =
        CrubitFeature::Supported | CrubitFeature::Types;
    *ir.target_crubit_features_mut(&BazelLabel::from(DEPENDENCY_TARGET)) = Default::default();

    let rs_api =
        rs_tokens_to_formatted_string_for_tests(generate_bindings_tokens_for_test(ir)?.rs_api)?;
    expect_that!(
        rs_api,
        contains_substring(
            "//   Unsupported parameter type `DepAlias x`:\n\
             //     Unsupported type alias DepAlias:\n\
             //       Crubit is not enabled on defining target:\n\
             //         //test:dependency"
        )
    );
    Ok(())
}

#[gtest]
fn test_unsupported_type_alias_includes_underlying_type_reason() -> Result<()> {
    let proto = ir_proto_from_cc_dependency(
        "using LocalAlias = DepStruct;\nvoid UsesLocalAlias(LocalAlias* x);",
        "struct DepStruct { int x; };",
    )?;
    let mut ir = make_test_ir(&proto)?;
    let current_target = ir.current_target().clone();
    *ir.target_crubit_features_mut(&current_target) =
        CrubitFeature::Supported | CrubitFeature::Types;
    *ir.target_crubit_features_mut(&BazelLabel::from(DEPENDENCY_TARGET)) = Default::default();

    let rs_api =
        rs_tokens_to_formatted_string_for_tests(generate_bindings_tokens_for_test(ir)?.rs_api)?;
    expect_that!(
        rs_api,
        contains_substring(
            "//   Unsupported parameter type `LocalAlias* x`:\n\
             //     Unsupported type alias LocalAlias:\n\
             //       Crubit is not enabled on defining target:\n\
             //         //test:dependency"
        )
    );
    Ok(())
}

#[gtest]
fn test_unsupported_type_alias_includes_translation_error() -> Result<()> {
    let proto = ir_proto_from_cc(
        r#"
        struct __DunderType { int x; };
        using AliasToDunder = __DunderType;
        void UsesAlias(AliasToDunder x);
        "#,
    )?;
    let ir = make_test_ir(&proto)?;
    let rs_api =
        rs_tokens_to_formatted_string_for_tests(generate_bindings_tokens_for_test(ir)?.rs_api)?;
    expect_that!(
        rs_api,
        contains_substring(
            "//   Unsupported parameter type `AliasToDunder x`:\n\
             //     Unsupported type alias AliasToDunder:\n\
             //       Skipping generating bindings for '__DunderType' because it has a leading `__`"
        )
    );
    Ok(())
}

#[gtest]
fn test_failed_type_alias_comprehensive_fallback() -> Result<()> {
    let proto = ir_proto_from_cc(
        r#"
        enum Legacy { kLegacyA = 0 };
        using BadAlias = __underlying_type(Legacy);
        void foo(BadAlias x);
        "#,
    )?;
    let ir = make_test_ir(&proto)?;
    let db_factory = TestDbFactory::new(ir);
    let db = db_factory.make_db();
    let func = retrieve_func(db.ir(), "foo");
    let rs_type = db.rs_type_kind(func.params()[0].type_().clone())?;
    match rs_type {
        RsTypeKind::Error { symbol, error, .. } => {
            expect_eq!(&*symbol, "BadAlias");
            expect_that!(error.to_string(), contains_substring("Unsupported type alias BadAlias"));
        }
        other => panic!("Expected RsTypeKind::Error, got {other:?}"),
    }
    Ok(())
}

#[gtest]
fn test_generate_bindings_global_var_with_failed_type() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"
        enum Legacy { kLegacyA = 0 };
        using BadAlias = __underlying_type(Legacy);
        extern BadAlias g_val;
        extern BadAlias* g_ptr;
        "#,
    )?
    .rs_api;
    // The global variables should NOT be generated, because their types evaluate to
    // RsTypeKind::Error.
    assert_rs_not_matches!(rs_api, quote! { pub static g_val });
    assert_rs_not_matches!(rs_api, quote! { pub static mut g_val });
    assert_rs_not_matches!(rs_api, quote! { pub static mut g_ptr });
    assert_rs_not_matches!(rs_api, quote! { Incomplete });
    Ok(())
}

#[gtest]
fn test_generate_bindings_constant_with_failed_type() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"
        enum Legacy { kLegacyA = 0 };
        using BadAlias = __underlying_type(Legacy);
        const BadAlias kMyConst = 1;
        "#,
    )?;
    assert_rs_not_matches!(rs_api.rs_api, quote! { pub const kMyConst });
    assert_rs_not_matches!(rs_api.rs_api, quote! { Incomplete });
    Ok(())
}

#[gtest]
fn test_extern_crate_alloc_emitted_for_tokenized_existing_rust_type() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"
        struct [[clang::annotate("crubit_internal_rust_type", ":: alloc :: vec :: Vec < u8 >")]] VecU8 {
          void* ptr;
          unsigned long cap;
          unsigned long len;
        };
        void UseVec(VecU8& v);
        "#,
    )?
    .rs_api;
    assert_rs_matches!(rs_api, quote! { extern crate alloc; });
    Ok(())
}

#[gtest]
fn test_extern_crate_alloc_emitted_for_nested_alloc_existing_rust_type() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"
        struct [[clang::annotate("crubit_internal_rust_type", ":: core :: option :: Option < :: alloc :: string :: String >")]] OptString {
          void* ptr;
          unsigned long cap;
          unsigned long len;
        };
        void UseOptString(OptString& s);
        "#,
    )?
    .rs_api;
    assert_rs_matches!(rs_api, quote! { extern crate alloc; });
    Ok(())
}

#[gtest]
fn test_extern_crate_alloc_not_emitted_for_non_alloc_crates() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"
        struct [[clang::annotate("crubit_internal_rust_type", "::my_alloc::Foo")]] MyAllocFoo {
          int x;
        };
        struct [[clang::annotate("crubit_internal_rust_type", "::alloc_utils::Bar")]] AllocUtilsBar {
          int x;
        };
        struct [[clang::annotate("crubit_internal_rust_type", "alloc::Baz")]] RelativeAllocBaz {
          int x;
        };
        void UseTypes(MyAllocFoo a, AllocUtilsBar b, RelativeAllocBaz c);
        "#,
    )?
    .rs_api;
    assert_rs_not_matches!(rs_api, quote! { extern crate alloc; });
    Ok(())
}

#[gtest]
fn test_supported_noreturn_function_error_reason() -> Result<()> {
    let proto = ir_proto_from_cc("[[noreturn]] void Abort();")?;
    let mut ir = make_test_ir(&proto)?;
    enable_supported(&mut ir);
    let BindingsTokens { rs_api, .. } = generate_bindings_tokens_for_test(ir)?;
    assert_rs_not_matches!(rs_api, quote! { pub fn Abort });
    let rs_api_str = rs_api.to_string();
    expect_that!(rs_api_str, contains_substring("[[noreturn]] attribute"));
    expect_that!(rs_api_str, not(contains_substring("unknown_attribute")));
    Ok(())
}

#[gtest]
fn test_supported_noreturn_destructor() -> Result<()> {
    let proto = ir_proto_from_cc(
        r#"
        struct Fatal final {
          Fatal() = default;
          [[noreturn]] ~Fatal();
        };
        "#,
    )?;
    let mut ir = make_test_ir(&proto)?;
    enable_supported(&mut ir);
    let BindingsTokens { rs_api, .. } = generate_bindings_tokens_for_test(ir)?;
    assert_rs_matches!(
        rs_api,
        quote! {
            #[::ctor::recursively_pinned(PinnedDrop)]
            ...
            pub struct Fatal
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            impl ::ctor::PinnedDrop for Fatal
        }
    );
    Ok(())
}

#[gtest]
fn test_supported_cold_and_hot_functions_and_destructor() -> Result<()> {
    let proto = ir_proto_from_cc(
        r#"
        [[gnu::cold]] void ColdFunc();
        [[gnu::hot]] void HotFunc();
        struct ColdDestructor final {
          ColdDestructor() = default;
          [[gnu::cold]] ~ColdDestructor();
        };
        "#,
    )?;
    let mut ir = make_test_ir(&proto)?;
    enable_supported(&mut ir);
    let BindingsTokens { rs_api, .. } = generate_bindings_tokens_for_test(ir)?;
    assert_rs_matches!(rs_api, quote! { pub fn ColdFunc() });
    assert_rs_matches!(rs_api, quote! { pub fn HotFunc() });
    assert_rs_matches!(
        rs_api,
        quote! {
            #[::ctor::recursively_pinned(PinnedDrop)]
            ...
            pub struct ColdDestructor
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            impl ::ctor::PinnedDrop for ColdDestructor
        }
    );
    Ok(())
}

#[gtest]
fn test_elaborated_type_specifier_in_class_in_namespace() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"
        namespace my_ns {
        class Holder {
         public:
          typedef const struct Fwd* FwdPtr;
        };
        }  // namespace my_ns
        "#,
    )?
    .rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            pub mod my_ns {
                ...
                pub mod holder {
                    ...
                    pub type FwdPtr = *const crate::my_ns::Fwd;
                }
                ...
                forward_declare::forward_declare!(pub Fwd = forward_declare::symbol!("my_ns :: Fwd"));
            }
        }
    );
    assert_rs_not_matches!(
        rs_api,
        quote! {
            pub mod holder {
                ...
                forward_declare::forward_declare!(pub Fwd = ...);
                ...
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_elaborated_type_specifier_in_class_at_global_scope() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"
        class Holder {
         public:
          typedef const struct GlobalFwd* FwdPtr;
        };
        "#,
    )?
    .rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            pub mod holder {
                ...
                pub type FwdPtr = *const crate::GlobalFwd;
            }
            ...
            forward_declare::forward_declare!(pub GlobalFwd = forward_declare::symbol!("GlobalFwd"));
        }
    );
    assert_rs_not_matches!(
        rs_api,
        quote! {
            pub mod holder {
                ...
                forward_declare::forward_declare!(pub GlobalFwd = ...);
                ...
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_elaborated_type_specifier_in_nested_class() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"
        namespace my_ns {
        class Outer {
         public:
          class Inner {
           public:
            typedef const struct SiblingFwd* FwdPtr;
          };
        };
        }  // namespace my_ns
        "#,
    )?
    .rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            pub mod my_ns {
                ...
                pub mod outer {
                    ...
                    pub mod inner {
                        ...
                        pub type FwdPtr = *const crate::my_ns::SiblingFwd;
                    }
                }
                ...
                forward_declare::forward_declare!(pub SiblingFwd = forward_declare::symbol!("my_ns :: SiblingFwd"));
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_elaborated_type_specifier_in_function_parameter() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"
        namespace my_ns {
        void Take(struct ParamFwd* p);
        }  // namespace my_ns
        "#,
    )?
    .rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            pub mod my_ns {
                ...
                pub unsafe fn Take(p: *mut crate::my_ns::ParamFwd) { ... }
                ...
                forward_declare::forward_declare!(pub ParamFwd = forward_declare::symbol!("my_ns :: ParamFwd"));
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_elaborated_type_specifier_redeclared_or_defined_in_namespace() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"
        namespace my_ns {
        class Holder {
         public:
          typedef const struct RedeclaredFwd* RedeclaredPtr;
          typedef const struct LaterDefined* DefinedPtr;
        };
        }  // namespace my_ns

        namespace my_ns {
        struct RedeclaredFwd;
        struct LaterDefined {
          int x;
        };
        }  // namespace my_ns
        "#,
    )?
    .rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            pub mod my_ns {
                ...
                pub mod holder {
                    ...
                    pub type RedeclaredPtr = *const crate::my_ns::RedeclaredFwd;
                    ...
                    pub type DefinedPtr = *const crate::my_ns::LaterDefined;
                }
                ...
                forward_declare::forward_declare!(pub RedeclaredFwd = forward_declare::symbol!("my_ns :: RedeclaredFwd"));
                ...
                pub struct LaterDefined {
                    pub x: ::ffi_11::c_int,
                }
                ...
            }
        }
    );
    // Ensure `RedeclaredFwd` is only forward-declared once, not duplicated across
    // the two namespace blocks.
    let rs_api_str = rs_api.to_string();
    expect_eq!(rs_api_str.matches("pub RedeclaredFwd").count(), 1, "{rs_api_str}");
    assert_rs_not_matches!(
        rs_api,
        quote! {
            forward_declare::forward_declare!(pub LaterDefined = ...);
        }
    );
    Ok(())
}
