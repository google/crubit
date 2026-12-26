// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
#![cfg(test)]

use arc_anyhow::Result;
use googletest::matcher::Matcher;
use googletest::matchers::{contains, eq, is_empty, none, not, pat, some};
use googletest::{
    expect_eq, expect_false, expect_ne, expect_that, expect_true, fail, gtest, OrFail,
};
use ir::FfiRc as Rc;
use ir::*;
use ir_matchers::{assert_ir_matches, assert_ir_not_matches, assert_items_match};
use ir_testing::{
    make_test_ir, retrieve_func, retrieve_record, retrieve_type_alias_record, DEPENDENCY_TARGET,
    TESTING_TARGET,
};
use itertools::Itertools;
use multiplatform_ir_testing::{
    ir_proto_from_assumed_lifetimes_cc, ir_proto_from_cc, ir_proto_from_cc_dependency,
    ir_proto_from_cc_dependency_with_lazy_import, ir_proto_from_inherited_friend_operators_cc,
    ir_proto_from_record_impl_debug_cc,
};
use multiplatform_testing::test_platform;
use quote::quote;
use std::collections::{HashMap, HashSet};
use std::iter::Iterator;

#[gtest]
fn test_function() {
    let proto = ir_proto_from_cc("int f(int a, int b);").unwrap();

    let ir = make_test_ir(&proto).unwrap();
    assert_ir_matches!(
        ir,
        quote! {
            Func {
                cc_name: "f",
                rs_name: "f",
                unique_name: "c:@F@f#I#I#",
                owning_target: BazelLabel("//test:testing_target"),
                mangled_name: ...,
                doc_comment: None,
                return_type: CcType {
                    variant: Primitive(Int),
                    is_const: false, ...
                },
                params: [
                    FuncParam {
                        type_: CcType {
                            variant: Primitive(Int),
                            is_const: false, ...
                        },
                        identifier: "a",
                        ...
                        unknown_attr: None,
                    },
                    FuncParam {
                        type_: CcType {
                            variant: Primitive(Int),
                            is_const: false, ...
                        },
                        identifier: "b",
                        ...
                        unknown_attr: None,
                    },
                ],
                lifetime_params: [],
                is_inline: false,
                is_always_inline: false,
                instance_method_metadata: None,
                is_extern_c: false,
                is_noreturn: false,
                is_variadic: false,
                is_consteval: false,
                nodiscard: None,
                deprecated: None,
                unknown_attr: None,
                call_conv: Some(C),
                is_member_or_descendant_of_class_template: false,
                safety_annotation: Unannotated,
                decl_loc: Some(DeclLocation {
                    spelling: Some(SourceLocation { path: "ir_from_cc_virtual_header.h", line: 3, }),
                    ...
                }),
                id: ItemId(...),
                enclosing_item_id: None,
                adl_enclosing_record: None,
                must_bind: false,
                inline_cpp_source_text: None,
                lifetime_inputs: [],
                rust_body: None,
                is_pub_crate: false,
            }
        }
    );
}

#[gtest]
fn test_function_with_asm_label() {
    let proto = ir_proto_from_cc("int f(int a, int b) asm(\"foo\");").unwrap();

    let ir = make_test_ir(&proto).unwrap();
    let mangled_name = format!("{}foo", test_platform().asm_label_mangled_name_prefix());
    assert_ir_matches!(
        ir,
        quote! {
            Func {
                cc_name: "f",
                rs_name: "f", ...
                mangled_name: #mangled_name, ...
            }
        }
    );
}

/// Checks the mangled name of the destructor of a class without virtual
/// bases.  The Rust bindings can link directly to a non-inline destructor,
/// so the mangled name has to refer to a symbol that the translation unit
/// that defines the destructor emits.  In the Microsoft C++ ABI, this is
/// the base destructor.
#[gtest]
fn test_mangled_name_of_destructor() {
    let proto = ir_proto_from_cc("struct Class { ~Class(); };").unwrap();

    let ir = make_test_ir(&proto).unwrap();
    let platform = test_platform();
    let mangled_name = if platform.uses_msvc_cxx_abi() {
        // Base destructor.
        format!("??1Class@@{}@XZ", platform.msvc_method_qualifiers())
    } else {
        "_ZN5ClassD1Ev".to_string() // Complete destructor.
    };
    assert_ir_matches!(
        ir,
        quote! {
            Func {
                cc_name: Destructor,
                rs_name: Destructor, ...
                mangled_name: #mangled_name, ...
            }
        }
    );
}

/// Checks the mangled name of the destructor of a class with virtual bases.
/// In the Microsoft C++ ABI, the base destructor does not destroy the
/// virtual bases.  Therefore the complete destructor ("vbase dtor") is
/// used, like in the Itanium C++ ABI.
#[gtest]
fn test_mangled_name_of_destructor_with_virtual_base() {
    let proto = ir_proto_from_cc(
        r#"
        struct Base {};
        struct Derived : virtual Base { ~Derived(); }; "#,
    )
    .unwrap();

    let ir = make_test_ir(&proto).unwrap();
    // All of these are complete destructors.
    let platform = test_platform();
    let mangled_name = if platform.uses_msvc_cxx_abi() {
        format!("??_DDerived@@{}XXZ", platform.msvc_method_qualifiers())
    } else {
        "_ZN7DerivedD1Ev".to_string()
    };
    assert_ir_matches!(
        ir,
        quote! {
            Func {
                cc_name: Destructor,
                rs_name: Destructor, ...
                mangled_name: #mangled_name, ...
            }
        }
    );
}

#[gtest]
fn test_function_with_unnamed_parameters() {
    let proto = ir_proto_from_cc("int f(int, int);").unwrap();

    let ir = make_test_ir(&proto).unwrap();
    assert_ir_matches!(
        ir,
        quote! {
            Func {
                cc_name: "f",
                rs_name: "f", ...
                mangled_name: ...,
                params: [
                    FuncParam {
                        ... identifier: "__param_0", ...
                    },
                    FuncParam {
                        ... identifier: "__param_1", ...
                    },
                ], ...
            }
        }
    );
}

#[gtest]
fn test_unescapable_rust_keywords_in_function_parameters() {
    let proto = ir_proto_from_cc("int f(int self, int crate, int super);").unwrap();

    let ir = make_test_ir(&proto).unwrap();
    assert_ir_matches!(
        ir,
        quote! {
            Func {
                cc_name: "f",
                rs_name: "f", ...
                params: [
                    FuncParam {
                        ... identifier: "__param_0", ...
                    },
                    FuncParam {
                        ... identifier: "__param_1", ...
                    },
                    FuncParam {
                        ... identifier: "__param_2", ...
                    },
                ], ...
            }
        }
    );
}

#[gtest]
fn test_unescapable_rust_keywords_in_struct_name() {
    let proto = ir_proto_from_cc("struct Self{ int field; };").unwrap();

    let ir = make_test_ir(&proto).unwrap();
    assert_ir_matches!(
        ir,
        quote! { UnsupportedItem {
            name: "Self", ...
            errors: [FormattedError {
                ... message: "Record name is not supported: Unescapable identifier: Self", ...
            }], ...
        }}
    );
}

#[gtest]
fn test_unescapable_rust_keywords_in_enum_name() {
    let proto = ir_proto_from_cc("enum Self{ kFoo = 1 };").unwrap();

    let ir = make_test_ir(&proto).unwrap();
    assert_ir_matches!(
        ir,
        quote! { UnsupportedItem {
            name: "Self", ...
            errors: [FormattedError {
                ... message: "Enum name is not supported: Unescapable identifier: Self", ...
            }], ...
        }}
    );
}

#[gtest]
fn test_unescapable_rust_keywords_in_enumerator_name() {
    let proto = ir_proto_from_cc("enum SomeEnum { self = 1 };").unwrap();

    let ir = make_test_ir(&proto).unwrap();
    assert_ir_matches!(
        ir,
        quote! { UnsupportedItem {
            name: "SomeEnum", ...
            errors: [FormattedError {
                ... message: "Enumerator name is not supported: Unescapable identifier: self", ...
            }], ...
        }}
    );
}

#[gtest]
fn test_unescapable_rust_keywords_in_anonymous_struct_type_alias() {
    let proto = ir_proto_from_cc("typedef struct { int field; } Self;").unwrap();

    let ir = make_test_ir(&proto).unwrap();
    assert_ir_matches!(
        ir,
        quote! { UnsupportedItem {
            name: "Self", ...
            errors: [FormattedError {
                ... message: "Record name is not supported: Unescapable identifier: Self", ...
            }], ...
        }}
    );
}

#[gtest]
fn test_unescapable_rust_keywords_in_field_name() {
    let proto = ir_proto_from_cc("struct SomeStruct { int self; };").unwrap();

    let ir = make_test_ir(&proto).unwrap();
    let record = ir.records().find(|record| record.rs_name() == "SomeStruct").unwrap();
    assert_eq!(record.fields().len(), 1);
    let field = &record.fields()[0];
    expect_eq!(field.rust_identifier().as_ref().map(|x| x.as_str()), Some("__field_0"));
    expect_eq!(field.cpp_identifier().as_ref().map(|x| x.as_str()), Some("self"));
}

#[gtest]
fn test_unescapable_rust_keywords_in_namespace_name() {
    let proto = ir_proto_from_cc("namespace self { void foo(); }").unwrap();

    let ir = make_test_ir(&proto).unwrap();
    assert_ir_matches!(
        ir,
        quote! { UnsupportedItem {
            name: "self", ...
            errors: [FormattedError {
                ... message: "Namespace name is not supported: Unescapable identifier: self", ...
            }], ...
        }}
    );
}

#[gtest]
fn test_unescapable_rust_keywords_in_function_name() {
    let proto = ir_proto_from_cc("void self();").unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();
    assert_ir_matches!(
        ir,
        quote! { UnsupportedItem {
            name: "self", ...
            errors: [FormattedError {
                ... message: "Function name is not supported: Unescapable identifier: self", ...
            }], ...
        }}
    );
}

#[gtest]
fn test_unescapable_rust_keywords_in_type_alias_name() {
    let proto = ir_proto_from_cc("using Self = int;").unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();
    assert_ir_matches!(
        ir,
        quote! { UnsupportedItem {
            name: "Self", ...
            errors: [FormattedError {
                ... message: "Type alias name is not supported: Unescapable identifier: Self", ...
            }], ...
        }}
    );
}

#[gtest]
fn test_function_with_custom_calling_convention() {
    if !test_platform().supports_vectorcall() {
        return;
    }
    let proto = ir_proto_from_cc("int f_vectorcall(int, int) [[clang::vectorcall]];").unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();
    assert_ir_matches!(
        ir,
        quote! {
            Func {
                cc_name: "f_vectorcall", ...
                call_conv: Some(X86VectorCall), ...
            }
        }
    );
}

#[gtest]
fn test_consteval_function() {
    let proto = ir_proto_from_cc("consteval int add(int a, int b) { return a + b; }").unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();
    assert_ir_matches!(
        ir,
        quote! {
            Func {
            cc_name: "add", ...
            is_consteval: true, ...
          }
        }
    );
}

#[gtest]
fn test_variadic_function() {
    let proto = ir_proto_from_cc("int sprintf(char* str, const char* format, ...);").unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();
    assert_ir_matches!(
        ir,
        quote! {
            Func {
            cc_name: "sprintf", ...
            is_variadic: true, ...
          }
        }
    );
}

#[gtest]
fn test_functions_from_dependency_are_not_emitted() -> Result<()> {
    let proto =
        ir_proto_from_cc_dependency("int Add(int a, int b);", "int Multiply(int a, int b);")?;

    let ir = ir_testing::make_test_ir_dependency(&proto, None)?;
    assert_ir_matches!(ir, quote! { Func { cc_name: "Add" ... } });
    assert_ir_not_matches!(ir, quote! { Func { cc_name: "Multiply" ... } });
    Ok(())
}

#[gtest]
fn test_dont_import_record_nested_in_func() {
    let proto = ir_proto_from_cc("inline void f() { struct S{}; }").unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();
    assert_ir_not_matches!(ir, quote! { Record { ... "S" ... } });
}

#[gtest]
fn test_explicit_class_template_instantiation_declaration_not_supported_yet() {
    let proto = ir_proto_from_cc(
        "
        template <class T> struct MyTemplate{};
        extern template struct MyTemplate<int>;
      ",
    )
    .unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();
    assert_ir_not_matches!(ir, quote! { Record });
    let unsupported_item = ir.unsupported_items().find(|item| item.name() == "MyTemplate").unwrap();
    expect_eq!(unsupported_item.kind(), UnsupportedItemKind::Class);
    let path = unsupported_item.path().unwrap();
    expect_eq!(path.ident(), "MyTemplate");
    expect_eq!(path.enclosing_item_id(), None);
}

#[gtest]
fn test_function_template_not_supported_yet() {
    let proto =
        ir_proto_from_cc("template<typename SomeParam> void SomeFunctionTemplate() {};").unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();
    let unsupported_item =
        ir.unsupported_items().find(|item| item.name() == "SomeFunctionTemplate").unwrap();
    expect_eq!(unsupported_item.kind(), UnsupportedItemKind::Func);
    let path = unsupported_item.path().unwrap();
    expect_eq!(path.ident(), "SomeFunctionTemplate");
    expect_eq!(path.enclosing_item_id(), None);
}

#[gtest]
fn test_function_template_with_deduction_guide_does_not_generate_ir() {
    let proto = ir_proto_from_cc(
        r#"
    template <typename T>
    class SomeFunctionTemplateWithDeductionGuide {
    public:
      SomeFunctionTemplateWithDeductionGuide(T value) : value(value) {};

    private:
      T value;
    };

    template<typename T>
    SomeFunctionTemplateWithDeductionGuide(T) -> SomeFunctionTemplateWithDeductionGuide<T>;
    "#,
    )
    .unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();
    // We should only generate bindings for the class template, not the deduction guide.
    let unsupported_item = ir
        .unsupported_items()
        .find(|item| item.name() == "SomeFunctionTemplateWithDeductionGuide")
        .unwrap();
    expect_eq!(unsupported_item.kind(), UnsupportedItemKind::Class);
    let path = unsupported_item.path().unwrap();
    expect_eq!(path.ident(), "SomeFunctionTemplateWithDeductionGuide");
    expect_eq!(path.enclosing_item_id(), None);
}

/// Regression test for b/569989494: the implicit copy deduction guide of a
/// class template that is declared more than once can have an inverted source
/// range. It begins at the `template` keyword of the most recent declaration,
/// and ends at the name of the declaration that the deduced type refers to
/// (here, the first one).
#[gtest]
fn test_implicit_deduction_guide_of_redeclared_class_template() {
    let proto = ir_proto_from_cc(
        r#"
    namespace ns {
    template <typename T>
    struct S;

    template <S s>
    constexpr int Get() { return 0; }

    // Comment between the two declarations of S.
    template <typename T>
    struct S;

    template <>
    struct S<int> {
      constexpr S(int) {}
    };
    S(int) -> S<int>;

    // Class template argument deduction declares the implicit deduction guides.
    inline constexpr int kX = Get<0>();

    // Comment after the implicit deduction guides are declared.

    }  // namespace ns
    "#,
    )
    .unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();
    let comments: HashSet<String> = ir.comments().map(|c| c.text().to_string()).collect();
    for expected in [
        "Comment between the two declarations of S.",
        "Comment after the implicit deduction guides are declared.",
    ] {
        expect_true!(comments.contains(expected), "missing {expected:?} in {comments:?}");
    }
}

#[gtest]
fn test_non_template_deduction_guide_does_not_generate_ir() {
    let proto = ir_proto_from_cc(
        r#"
    template <typename T>
    struct S {
      S(int) {}
    };

    S(int) -> S<int>;
    "#,
    )
    .unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();
    expect_eq!(ir.functions().count(), 0);
    expect_eq!(
        ir.unsupported_items().filter(|item| item.kind() == UnsupportedItemKind::Func).count(),
        0
    );
}

#[gtest]
fn test_function_with_rvalue_reference_parameter_without_lifetime_analysis_has_no_lifetime(
) -> googletest::Result<()> {
    let proto = ir_proto_from_cc("void f(int&& a) {};").unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();
    let function = ir.functions().find(|func| *func.cc_name() == "f").or_fail()?;
    let [param] = function.params() else { return fail!("expected exactly one parameter") };
    let ptr = param.type_().variant().as_pointer().or_fail()?;
    expect_eq!(ptr.kind(), PointerTypeKind::RValueRef);
    expect_eq!(ptr.lifetime(), None);
    Ok(())
}

#[gtest]
fn test_record_member_variable_access_specifiers() {
    let proto = ir_proto_from_cc(
        "
        struct SomeStruct {
            int default_access_int;
          public:
            int public_int;
          protected:
            int protected_int;
          private:
            int private_int;
        };

        class SomeClass {
          int default_access_int;
        };
    ",
    )
    .unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();

    assert_ir_matches!(
        ir,
        quote! {
            Record {
                rs_name: "SomeStruct", ...
                fields: [
                    Field {
                        rust_identifier: Some("default_access_int") ...
                        access: Public ...
                    },
                    Field {
                        rust_identifier: Some("public_int") ...
                        access: Public ...
                    },
                    Field {
                        rust_identifier: Some("protected_int") ...
                        access: Protected ...
                    },
                    Field {
                        rust_identifier: Some("private_int") ...
                        access: Private ...
                    },
                ] ...
            }
        }
    );
    assert_ir_matches!(
        ir,
        quote! {
            Record {
                rs_name: "SomeClass", ...
                fields: [
                    Field {
                        rust_identifier: Some("default_access_int") ...
                        access: Private ...
                    }
                ] ...
            }
        }
    );
}

#[gtest]
fn test_bitfields() {
    let proto = ir_proto_from_cc(
        r#"
        struct Bitfields {
            int b1: 1;
            int b2: 2;
            int b3: 13;
            int b4: 14;
        };"#,
    )
    .unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();

    assert_ir_matches!(
        ir,
        quote! {
            Record {
                rs_name: "Bitfields", ...
                fields: [
                       Field {
                           rust_identifier: Some("b1"), ...
                           type_: CcType { variant: Primitive(Int), ... }, ...
                           offset: 0,
                           size: 1, ...
                           is_bitfield: true, ...
                       },
                       Field {
                           rust_identifier: Some("b2"), ...
                           type_: CcType { variant: Primitive(Int), ... }, ...
                           offset: 1,
                           size: 2, ...
                           is_bitfield: true, ...
                       },
                       Field {
                           rust_identifier: Some("b3"), ...
                           type_: CcType { variant: Primitive(Int), ... }, ...
                           offset: 3,
                           size: 13, ...
                           is_bitfield: true, ...
                       },
                       Field {
                           rust_identifier: Some("b4"), ...
                           type_: CcType { variant: Primitive(Int), ... }, ...
                           offset: 16,
                           size: 14, ...
                           is_bitfield: true, ...
                       },
                ] ...
            }
        }
    );
}

/// This is a regression test for b/270748945.
#[gtest]
fn test_struct_with_packed_attribute() {
    let proto = ir_proto_from_cc(
        r#"
        struct __attribute__((packed)) PackedStruct {
          char char_var;
          int int_var;
        };"#,
    )
    .unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();

    assert_ir_matches!(
        ir,
        quote! { Record {
            rs_name: "PackedStruct", ...
            pack: Some(1), ...
        }}
    );
}

/// This is a regression test for b/270748945.
#[gtest]
fn test_struct_with_packed_field() {
    let proto = ir_proto_from_cc(
        r#"
        struct PackedStruct {
          char char_var;
          __attribute__((packed)) int int_var;
        };"#,
    )
    .unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();

    assert_ir_matches!(
        ir,
        quote! { UnsupportedItem {
            name: "PackedStruct", ...
            errors: [FormattedError {
                ... message: "Records with packed fields are not supported", ...
            }], ...
        }}
    );
}

/// This is a regression test for b/566312895: `#pragma pack(N)` attaches a
/// `MaxFieldAlignmentAttr` rather than a `PackedAttr`.
#[gtest]
fn test_struct_with_pragma_pack() {
    let proto = ir_proto_from_cc(
        r#"
        #pragma pack(push, 4)
        struct PackedStruct {
          int int_var;
          long long long_long_var;
        };
        #pragma pack(pop)"#,
    )
    .unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();

    assert_ir_matches!(
        ir,
        quote! { Record {
            rs_name: "PackedStruct", ...
            pack: Some(4), ...
        }}
    );
}

#[gtest]
fn test_struct_with_packed_and_greater_alignment_unsupported() {
    let proto = ir_proto_from_cc(
        r#"
        struct __attribute__((packed)) alignas(4) PackedStructWithAlignas {
          char char_var;
          int int_var;
        };"#,
    )
    .unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();

    assert_ir_matches!(
        ir,
        quote! { UnsupportedItem {
            name: "PackedStructWithAlignas", ...
            errors: [FormattedError {
                ... message: "Records with packed layout and explicit alignment greater than packed alignment are not supported", ...
            }], ...
        }}
    );
}

/// An explicit alignment on the typedef naming an anonymous packed record is
/// applied on top of the packed layout, so it must also be rejected.
#[gtest]
fn test_anon_struct_typedef_with_packed_and_greater_alignment_unsupported() {
    let proto = ir_proto_from_cc(
        r#"
        typedef struct __attribute__((packed)) {
          char char_var;
          int int_var;
        } PackedTypedefWithAligned __attribute__((aligned(4)));"#,
    )
    .unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();

    assert_ir_matches!(
        ir,
        quote! { UnsupportedItem {
            name: "PackedTypedefWithAligned", ...
            errors: [FormattedError {
                ... message: "Records with packed layout and explicit alignment greater than packed alignment are not supported", ...
            }], ...
        }}
    );
}

/// A `#pragma pack(N)` that doesn't lower the alignment of any field doesn't
/// affect the layout, so the record is still supported.
#[gtest]
fn test_struct_with_noop_pragma_pack() {
    let proto = ir_proto_from_cc(
        r#"
        #pragma pack(push, 8)
        struct MyStruct {
          int int_var;
        };
        #pragma pack(pop)"#,
    )
    .unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();

    assert_ir_matches!(ir, quote! { Record { ... cc_name: "MyStruct" ...}});
}

#[gtest]
fn test_struct_with_unnamed_bitfield_member() {
    // This test input causes `field_decl->getName()` to return an empty string.
    // This example is based on `struct timex` from bits/timex.h
    let proto = ir_proto_from_cc(
        r#"
        struct WithUnnamedFields {
            int foo;
            int :32;  // <- unnamed bitfield
        };"#,
    )
    .unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();

    assert_ir_matches!(
        ir,
        quote! {
            Record {
                rs_name: "WithUnnamedFields", ...
                fields: [
                    Field { rust_identifier: Some("foo") ... },
                    Field { rust_identifier: None ... },
                ] ...
            }
        }
    );
}

#[gtest]
fn test_struct_with_owned_ptr_type_annotation() -> googletest::Result<()> {
    let proto = ir_proto_from_cc(
        r#"
        struct [[clang::annotate("crubit_owned_pointee", "SomeOwnedPtrType")]]
                RecordWithOwnedPtrType {
            int foo;
        };"#,
    )
    .expect("Failed to generate IR from CC");

    let ir = ir_testing::make_test_ir(&proto).expect("Failed to generate IR from CC");

    let record =
        ir.records().find(|record| record.rs_name() == "RecordWithOwnedPtrType").or_fail()?;
    let owned_ptr_config = record.owned_ptr_config().or_fail()?;
    expect_that!(owned_ptr_config.owned_ptr_type(), eq("SomeOwnedPtrType"));
    Ok(())
}

#[gtest]
fn test_owned_ptr_as_return_type_annotation() -> googletest::Result<()> {
    let proto = ir_proto_from_cc(
        r#"
        struct SomeType;
        SomeType* [[clang::annotate_type("crubit_owned_pointer")]] f() { return nullptr; }
        "#,
    )
    .expect("Failed to generate IR from CC");

    let ir = ir_testing::make_test_ir(&proto).expect("Failed to generate IR from CC");

    let function = ir.functions().find(|f| *f.cc_name() == "f").or_fail()?;
    let pointer_type = &function.return_type().variant().as_pointer().or_fail()?;
    expect_eq!(pointer_type.kind(), PointerTypeKind::Owned);
    Ok(())
}

#[gtest]
fn test_owned_ptr_as_param_type_annotation() -> googletest::Result<()> {
    let proto = ir_proto_from_cc(
        r#"
        struct SomeType;
        void f(
            SomeType* [[clang::annotate_type("crubit_owned_pointer")]] owned_ptr
          ) {}
        "#,
    )
    .expect("Failed to generate IR from CC");

    let ir = ir_testing::make_test_ir(&proto).expect("Failed to generate IR from CC");

    let function = ir.functions().find(|f| *f.cc_name() == "f").or_fail()?;
    let first_param_pointer_type =
        &function.params()[0].type_().variant().as_pointer().or_fail()?;
    expect_eq!(first_param_pointer_type.kind(), PointerTypeKind::Owned);
    Ok(())
}

#[gtest]
fn test_struct_with_trait_derive_annotation() {
    let proto = ir_proto_from_cc(
        r#"
        struct [[clang::annotate("crubit_internal_trait_derive", "Debug"),
                 clang::annotate("crubit_internal_unsafe_impl", "Send")]]
                RecordWithDerives {
            int foo;
        };"#,
    )
    .unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();

    assert_ir_matches!(
        ir,
        quote! {
            Record {
                rs_name: "RecordWithDerives", ...
                trait_derives: TraitDerives { ...
                  debug: Positive, ...
                  send: Positive, ...
                }, ...
            }
        }
    );
}

#[gtest]
fn test_struct_with_custom_trait_derives_keeps_source_order() -> googletest::Result<()> {
    let proto = ir_proto_from_cc(
        r#"
        struct [[clang::annotate("crubit_internal_trait_derive",
                                 "Zeta", "Alpha", "Mu", "Beta", "Omega", "Gamma", "Kappa",
                                 "Delta", "Sigma", "Epsilon", "Rho", "Eta", "Pi", "Theta",
                                 "Omicron", "Iota", "Xi", "Lambda", "Nu", "Tau")]]
                RecordWithCustomDerives {
            int foo;
        };"#,
    )
    .expect("Failed to generate IR from CC");
    let ir = ir_testing::make_test_ir(&proto).expect("Failed to make test IR");

    let record =
        ir.records().find(|record| record.rs_name() == "RecordWithCustomDerives").or_fail()?;
    expect_eq!(
        record.trait_derives().custom.iter().map(|s| s.as_str()).collect::<Vec<_>>(),
        vec![
            "Zeta", "Alpha", "Mu", "Beta", "Omega", "Gamma", "Kappa", "Delta", "Sigma", "Epsilon",
            "Rho", "Eta", "Pi", "Theta", "Omicron", "Iota", "Xi", "Lambda", "Nu", "Tau",
        ]
    );
    Ok(())
}

#[gtest]
fn test_struct_with_negative_send_sync_trait_derive() {
    let proto = ir_proto_from_cc(
        r#"
        struct [[clang::annotate("crubit_internal_trait_derive", "!Send", "!Sync")]]
                NotSendNotSync {
            int foo;
        };"#,
    )
    .unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();

    assert_ir_matches!(
        ir,
        quote! {
            Record {
                rs_name: "NotSendNotSync", ...
                trait_derives: TraitDerives { ...
                  send: Negative,
                  sync: Negative, ...
                }, ...
            }
        }
    );
}

#[gtest]
fn test_struct_without_send_sync_annotation() {
    let proto = ir_proto_from_cc(
        r#"
        struct Unannotated {
            int foo;
        };"#,
    )
    .unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();

    assert_ir_matches!(
        ir,
        quote! {
            Record {
                rs_name: "Unannotated", ...
                trait_derives: TraitDerives { ...
                  send: None,
                  sync: None, ...
                }, ...
            }
        }
    );
}

#[gtest]
fn test_struct_with_positive_and_negative_send_is_unsupported() {
    let proto = ir_proto_from_cc(
        r#"
        struct [[clang::annotate("crubit_internal_trait_derive", "!Send"),
                 clang::annotate("crubit_internal_unsafe_impl", "Send")]]
                Conflicting {
            int foo;
        };"#,
    )
    .unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();

    assert_ir_matches!(
        ir,
        quote! {
            UnsupportedItem {
                name: "Conflicting", ...
                errors: [FormattedError {
                    ... message: "Trait 'Send' is derived both positively and negatively.", ...
                }], ...
            }
        }
    );
}

#[gtest]
fn test_crubit_internal_rust_type_annotation() {
    let proto = ir_proto_from_cc(
        r#"
        struct [[clang::annotate("crubit_internal_rust_type", "MyRustType")]]
                MyCppType {
            int foo;
        };"#,
    )
    .unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();

    assert_ir_matches!(
        ir,
        quote! {
            ExistingRustType {
                rs_name: "MyRustType", ...
                cc_name: "MyCppType", ...
            }
        }
    );
}

#[gtest]
fn test_crubit_internal_rust_type_annotation_with_template_args() {
    let proto = ir_proto_from_cc(
        r#"
        namespace crubit::rust_type {
        template <typename...>
        struct Args {};
        }

        template <typename T>
        struct [[clang::annotate("crubit_internal_rust_type", "RustPtr", crubit::rust_type::Args<T>())]]
                CppPtr {
              T* ptr;
        };
        
        CppPtr<int> instantiate();
        "#,
    ).unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();

    assert_ir_matches!(
        ir,
        quote! {
            ExistingRustType {
                rs_name: "RustPtr",
                cc_name: "CppPtr<int>", ...
                template_args: [Type(CcType {
                  variant: Primitive(Int), ...
                })], ...
            }
        }
    );
}

#[gtest]
fn test_crubit_internal_rust_type_annotation_with_const_generic() {
    let proto = ir_proto_from_cc(
        r#"
        namespace crubit::rust_type {
        template <typename...>
        struct Args {};
        template <auto>
        struct Const {};
        }

        struct [[clang::annotate("crubit_internal_rust_type", "MyType",
               crubit::rust_type::Args<crubit::rust_type::Const<true>, int>())]] MyType {};
        "#,
    )
    .unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();

    let ty = ir.existing_rust_types().find(|t| t.rs_name() == "MyType").unwrap();
    let template_args = ty.template_args();
    expect_true!(matches!(
        &template_args[..],
        [
            TemplateArg::Bool(true),
            TemplateArg::Type(t)
        ] if matches!(t.variant(), CcTypeVariant::Primitive(Primitive::Int))
    ));
}

#[gtest]
fn test_crubit_internal_rust_type_annotation_with_templates() {
    let proto = ir_proto_from_cc(
        r#"
        namespace crubit::rust_type {
        template <typename...>
        struct Args {};
        }

        template <typename T>
        struct [[clang::annotate("crubit_internal_rust_type", "MyType",
               crubit::rust_type::Args<T>())]] MyType {};

        MyType<int> Instantiate();
        "#,
    )
    .unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();

    assert_ir_matches!(
        ir,
        quote! {
            ExistingRustType {
                rs_name: "MyType",
                cc_name: "MyType<int>", ...
                template_args: [Type(CcType {
                  variant: Primitive(Int), ...
                })], ...
            }
        }
    );
}

#[gtest]
fn test_crubit_internal_rust_type_annotation_with_lifetime_params() {
    let proto = ir_proto_from_cc(
        r#"
        struct [[clang::annotate("crubit_internal_rust_type", "MyRustType<{'a}, {'b}>")]]
               [[clang::annotate("lifetime_params", "a", "b")]]
               MyCppType {
            int foo;
        };
        using MyAlias [[clang::annotate("crubit_internal_rust_type", "MyRustAlias<{'a}>")]]
                      [[clang::annotate("lifetime_params", "a")]] = MyCppType;
        "#,
    )
    .unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();

    assert_ir_matches!(
        ir,
        quote! {
            ExistingRustType {
                rs_name: "MyRustType<{'a}, {'b}>",
                cc_name: "MyCppType", ...
                lifetime_inputs: ["a", "b"], ...
            }
        }
    );
    assert_ir_matches!(
        ir,
        quote! {
            ExistingRustType {
                rs_name: "MyRustAlias<{'a}>",
                cc_name: "MyAlias", ...
                lifetime_inputs: ["a"], ...
            }
        }
    );
}

#[gtest]
fn test_struct_with_unsafe_annotation() {
    let proto = ir_proto_from_cc(
        r#"
        struct [[clang::annotate("crubit_override_unsafe", true)]]
                UnsafeType {
            int foo;
        };"#,
    )
    .unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();

    assert_ir_matches!(
        ir,
        quote! {
            Record {
                rs_name: "UnsafeType", ...
                safety_annotation: Unsafe, ...
            }
        }
    );
}

#[gtest]
fn test_conflicting_unsafe_annotation() {
    let proto = ir_proto_from_cc(
        r#"
        struct [[clang::annotate("crubit_override_unsafe", true)]] S;
        struct [[clang::annotate("crubit_override_unsafe", false)]] S {
            int foo;
        };
        "#,
    )
    .unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();

    assert_ir_not_matches!(ir, quote! { Record { ... "S" ... } });
    assert_ir_matches!(
        ir,
        quote! { UnsupportedItem {
            name: "S",
            unique_name: Some ("c:@S@S"),
            kind: Struct,
            path: Some(UnsupportedItemPath { ident: "S", enclosing_item_id: None, }),
            errors: [FormattedError {
                ... message: "Different declarations have inconsistent `crubit_override_unsafe` annotations.", ...
            }], ...
        }}
    );
}

#[gtest]
fn test_function_with_conflicting_safety_annotations() {
    let proto = ir_proto_from_cc(
        r#"
        [[clang::unsafe_buffer_usage]]
        [[clang::annotate("crubit_override_unsafe", false)]]
        void Fill(int* p, int n);
        "#,
    )
    .unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();

    assert_ir_not_matches!(ir, quote! { Func { ... "Fill" ... } });
    assert_ir_matches!(
        ir,
        quote! { UnsupportedItem {
            name: "Fill", ...
            errors: [FormattedError {
                ... message: "Function is annotated with both `unsafe_buffer_usage` and `CRUBIT_OVERRIDE_UNSAFE(false)`", ...
            }], ...
            must_bind: true, ...
        }}
    );
}

#[gtest]
fn test_struct_with_thread_safe_annotation() {
    let proto = ir_proto_from_cc(
        r#"
        struct [[clang::annotate("crubit_thread_safe")]]
                ThreadSafeType {
            int foo;
        };"#,
    )
    .unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();

    assert_ir_matches!(
        ir,
        quote! {
            Record {
                rs_name: "ThreadSafeType", ...
                is_thread_safe: true, ...
            }
        }
    );
}

#[gtest]
fn test_struct_without_thread_safe_annotation() {
    let proto = ir_proto_from_cc(
        r#"
        struct NotThreadSafe {
            int foo;
        };"#,
    )
    .unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();

    assert_ir_matches!(
        ir,
        quote! {
            Record {
                rs_name: "NotThreadSafe", ...
                is_thread_safe: false, ...
            }
        }
    );
}

#[gtest]
fn test_struct_with_unnamed_struct_and_union_members() {
    // This test input causes `field_decl->getName()` to return an empty string.
    // See also:
    // - https://en.cppreference.com/w/c/language/struct: "[...] an unnamed member of a struct whose
    //   type is a struct without name is known as anonymous struct."
    // - https://rust-lang.github.io/rfcs/2102-unnamed-fields.html
    let proto = ir_proto_from_cc(
        r#"
        struct StructWithUnnamedMembers {
          struct {
            int anonymous_struct_field_1;
            int anonymous_struct_field_2;
          };
          union {
            int anonymous_union_field_1;
            int anonymous_union_field_2;
          };
        }; "#,
    )
    .unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();

    assert_ir_matches!(
        ir,
        quote! {
            Record {
                rs_name: "StructWithUnnamedMembers" ...
                cc_name: "StructWithUnnamedMembers" ...
                fields: [
                    Field {
                        rust_identifier: None, ...
                        type_ : CcType {variant: Error(...), ...}, ...
                        offset: 0, ...
                    } ...
                    Field {
                        rust_identifier: None, ...
                        type_ : CcType {variant: Error(...), ...}, ...
                        offset: 64, ...
                    } ...
                ], ...
                size_align: SizeAlign {
                    size: 12,
                    alignment: 4,
                } ...
            }
        }
    );
}

#[gtest]
fn test_record_private_member_functions_not_present() {
    let proto = ir_proto_from_cc(
        "
        struct SomeStruct {
          public:
            int public_method();
          protected:
            int protected_method();
          private:
            int private_method();
        };
    ",
    )
    .unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();

    assert_ir_matches!(ir, quote! { Func { cc_name: "public_method" ... } });
    assert_ir_not_matches!(ir, quote! { Func { cc_name: "protected_method" ... } });
    assert_ir_not_matches!(ir, quote! { Func { cc_name: "private_method" ... } });
}

#[gtest]
fn test_record_private_static_member_functions_not_present() {
    let proto = ir_proto_from_cc(
        "
        struct SomeStruct {
          public:
            static int public_method();
          protected:
            static int protected_method();
          private:
            static int private_method();
        };
    ",
    )
    .unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();

    assert_ir_matches!(ir, quote! { Func { cc_name: "public_method" ... } });
    assert_ir_not_matches!(ir, quote! { Func { cc_name: "protected_method" ... } });
    assert_ir_not_matches!(ir, quote! { Func { cc_name: "private_method" ... } });
}

#[gtest]
fn test_record_special_member_access_specifiers() {
    let proto = ir_proto_from_cc(
        "
        struct SomeStruct {
          private:
            SomeStruct(SomeStruct& s);
          protected:
            SomeStruct(SomeStruct&& s);
          public:
            ~SomeStruct();
        };
    ",
    )
    .unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();

    assert_ir_matches!(
        ir,
        quote! {
            Record {
                rs_name: "SomeStruct" ...
                copy_constructor: Unavailable,
                move_constructor: Unavailable,
                destructor: NontrivialUserDefined ...
            }
        }
    );
}

#[gtest]
fn test_record_special_member_definition() {
    let proto = ir_proto_from_cc(
        "
        struct SomeStruct {
          private:
            SomeStruct(SomeStruct& s);
          protected:
            SomeStruct(SomeStruct&& s) = delete;
        };
    ",
    )
    .unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();

    assert_ir_matches!(
        ir,
        quote! {
            Record {
                rs_name: "SomeStruct" ...
                copy_constructor: Unavailable,
                move_constructor: Unavailable,
                destructor: Trivial ...
            }
        }
    );
}

#[gtest]
fn test_pointer_member_variable() {
    let proto = ir_proto_from_cc(
        "struct SomeStruct {
            SomeStruct* ptr;
        };",
    )
    .unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();
    assert_ir_matches!(
        ir,
        quote! {
            Field {
                rust_identifier: Some("ptr"), ...
                type_: CcType {
                    variant: Pointer(PointerType {
                        kind: Nullable,
                        lifetime: None,
                        pointee_type: CcType {
                            variant: Decl{...}, ...
                        }, ...
                    }), ...
                } ...
            }
        }
    );
}

#[gtest]
fn test_nonnull_annotation_is_recorded() {
    let proto = ir_proto_from_cc("void f(int* _Nonnull annotated, int* plain);").unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();
    assert_ir_matches!(
        ir,
        quote! {
            params: [
                FuncParam {
                    type_: CcType {
                        ...
                        is_nonnull: true,
                        // `_Nonnull` must not be reported as an unknown attribute: types with
                        // unknown attributes get no bindings at all.
                        unknown_attr: "", ...
                    },
                    identifier: "annotated", ...
                },
                FuncParam {
                    type_: CcType {
                        ...
                        is_nonnull: false, ...
                    },
                    identifier: "plain", ...
                },
            ]
        }
    );
}

#[gtest]
fn test_nonnull_raw_pointer_kind() {
    let proto = ir_proto_from_cc("void f(int* _Nonnull annotated, int* plain);").unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();
    assert_ir_matches!(
        ir,
        quote! {
            params: [
                FuncParam {
                    type_: CcType {
                        variant: Pointer(PointerType { kind: NonNull, ... }), ...
                    },
                    identifier: "annotated", ...
                },
                FuncParam {
                    type_: CcType {
                        variant: Pointer(PointerType { kind: Nullable, ... }), ...
                    },
                    identifier: "plain", ...
                },
            ]
        }
    );
}

#[gtest]
fn test_nonnull_file_default_pragma() {
    let proto = ir_proto_from_cc(
        r#"
        #pragma nullability file_default nonnull
        void f(int* plain, int* _Nullable nullable);
        "#,
    )
    .unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();
    assert_ir_matches!(
        ir,
        quote! {
            params: [
                FuncParam {
                    type_: CcType {
                        variant: Pointer(PointerType { kind: NonNull, ... }),
                        ...
                        is_nonnull: true, ...
                    },
                    identifier: "plain", ...
                },
                FuncParam {
                    type_: CcType {
                        variant: Pointer(PointerType { kind: Nullable, ... }),
                        ...
                        is_nonnull: false, ...
                    },
                    identifier: "nullable", ...
                },
            ]
        }
    );
}

#[gtest]
fn test_nullable_file_default_pragma() {
    let proto = ir_proto_from_cc(
        r#"
        #pragma nullability file_default nullable
        void f(int* plain);
        "#,
    )
    .unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();
    assert_ir_matches!(
        ir,
        quote! {
            params: [
                FuncParam {
                    type_: CcType {
                        variant: Pointer(PointerType { kind: Nullable, ... }),
                        ...
                        is_nonnull: false, ...
                    },
                    identifier: "plain", ...
                }
            ]
        }
    );
}

#[gtest]
fn test_nonnull_file_default_pragma_through_typedef() {
    let proto = ir_proto_from_cc(
        r#"
        #pragma nullability file_default nonnull
        using IntPtr = int*;
        void f(IntPtr plain);
        "#,
    )
    .unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();
    assert_ir_matches!(
        ir,
        quote! {
            params: [
                FuncParam {
                    type_: CcType {
                        variant: Pointer(PointerType { kind: NonNull, ... }),
                        ...
                        is_nonnull: true, ...
                    },
                    identifier: "plain", ...
                }
            ]
        }
    );
}

/// Nullability written on a template argument is recorded on the use site's `template_args`: the
/// specialization decl is shared by every use with the same canonical arguments, so it can't
/// carry it. An argument without any known nullability says nothing more than the decl's, so it
/// is not recorded.
#[gtest]
fn test_nonnull_template_argument() {
    let proto = ir_proto_from_cc(
        r#"
        template <class T> struct W { T value; };
        void f(W<int* _Nonnull> nonnull, W<int*> plain);
        "#,
    )
    .unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();
    assert_ir_matches!(
        ir,
        quote! {
            params: [
                FuncParam {
                    type_: CcType {
                        variant: Decl {
                            ...
                            template_args: Some([
                                CcType { ... is_nonnull: true, ... }
                            ]),
                        },
                        ...
                    },
                    identifier: "nonnull", ...
                },
                FuncParam {
                    type_: CcType {
                        variant: Decl {
                            ...
                            template_args: None,
                        },
                        ...
                    },
                    identifier: "plain", ...
                },
            ]
        }
    );
}

/// A non-callable template with a function-type argument carrying nullability must not have its
/// `FunctionProtoType` unpacked into `[return_type, param_0, ...]` in `template_args`.
#[gtest]
fn test_non_callable_function_proto_template_argument_not_unpacked() {
    let proto = ir_proto_from_cc(
        r#"
        template <class T> struct Foo { T* field; };
        void f(Foo<int(int* _Nonnull)> x);
        "#,
    )
    .unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();
    assert_ir_matches!(
        ir,
        quote! {
            params: [
                FuncParam {
                    type_: CcType {
                        variant: Decl {
                            ...
                            template_args: None,
                        },
                        ...
                    },
                    identifier: "x", ...
                }
            ]
        }
    );
}

/// The file default applies to template arguments written in that file.
#[gtest]
fn test_nonnull_file_default_pragma_template_argument() {
    let proto = ir_proto_from_cc(
        r#"
        #pragma nullability file_default nonnull
        template <class T> struct W { T value; };
        void f(W<int*> plain);
        "#,
    )
    .unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();
    assert_ir_matches!(
        ir,
        quote! {
            FuncParam {
                type_: CcType {
                    variant: Decl {
                        ...
                        template_args: Some([
                            CcType { ... is_nonnull: true, ... }
                        ]),
                    },
                    ...
                },
                identifier: "plain", ...
            }
        }
    );
}

/// Defaulted arguments are not written, so only the written arguments are recorded: e.g.
/// `std::vector<T>` has one written argument.
#[gtest]
fn test_template_args_ignore_defaulted_arguments() {
    let proto = ir_proto_from_cc(
        r#"
        template <class T, class U = int> struct W { T t; U u; };
        void f(W<int* _Nonnull> x);
        "#,
    )
    .unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();
    assert_ir_matches!(
        ir,
        quote! {
            FuncParam {
                type_: CcType {
                    variant: Decl {
                        ...
                        template_args: Some([
                            CcType { ... is_nonnull: true, ... }
                        ]),
                    },
                    ...
                },
                identifier: "x", ...
            }
        }
    );
}

/// When any written argument carries nullability or (under `assume_lifetimes`) an explicit
/// lifetime, all written type arguments are recorded.
#[gtest]
fn test_template_args_recorded_for_multiple_arguments() {
    let proto = ir_proto_from_assumed_lifetimes_cc(
        r#"
        struct LIFETIME_PARAMS("a") View {};
        template <class T, class U> struct W { T t; U u; };
        void f(W<int* _Nonnull, int> nonnull,
               W<int* _Nonnull, View $a> both,
               W<int*, View $a> lifetime_only);
        "#,
    )
    .unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();
    assert_ir_matches!(
        ir,
        quote! {
            params: [
                FuncParam {
                    type_: CcType {
                        variant: Decl {
                            ...
                            template_args: Some([
                                CcType { ... is_nonnull: true, ... },
                                CcType { variant: Primitive(Int), ... },
                            ]),
                        },
                        ...
                    },
                    identifier: "nonnull", ...
                },
                FuncParam {
                    type_: CcType {
                        variant: Decl {
                            ...
                            template_args: Some([
                                CcType { ... is_nonnull: true, ... },
                                CcType { ... explicit_lifetimes: ["a"], ... },
                            ]),
                        },
                        ...
                    },
                    identifier: "both", ...
                },
                FuncParam {
                    type_: CcType {
                        variant: Decl {
                            ...
                            template_args: Some([
                                CcType { ... is_nonnull: false, ... },
                                CcType { ... explicit_lifetimes: ["a"], ... },
                            ]),
                        },
                        ...
                    },
                    identifier: "lifetime_only", ...
                },
            ]
        }
    );
}

#[gtest]
fn test_doc_comment() -> Result<()> {
    let proto = ir_proto_from_cc(
        r#"
            /// Doc comment
            ///
            ///  * with three slashes
            struct DocCommentSlashes {};

            //! Doc comment
            //!
            //!  * with slashes and bang
            struct DocCommentBang {};

            /** Multiline comment

                * with two stars */
            struct MultilineCommentTwoStars {};

            // Line comment
            //
            //  * with two slashes
            struct LineComment {};

            /* Multiline comment

                * with one star */
            struct MultilineOneStar {};
        "#,
    )?;

    let ir = ir_testing::make_test_ir(&proto)?;
    let comments: HashMap<_, _> =
        ir.records().map(|r| (r.rs_name().as_str(), r.doc_comment().unwrap())).collect();

    assert_eq!(comments["DocCommentSlashes"], "Doc comment\n\n * with three slashes");
    assert_eq!(comments["DocCommentBang"], "Doc comment\n\n * with slashes and bang");

    // TODO(forster): The bullet point is not retained in this
    // case. Instead we get the space at the end. Not sure if this
    // can be fixed easily...
    assert_eq!(comments["MultilineCommentTwoStars"], "Multiline comment\n\n with two stars ");
    assert_eq!(comments["LineComment"], "Line comment\n\n * with two slashes");

    // TODO(forster): The bullet point is not retained in this
    // case. Instead we get the space at the end. Not sure if this
    // can be fixed easily...
    expect_eq!(comments["MultilineOneStar"], "Multiline comment\n\n with one star ");

    Ok(())
}

#[gtest]
fn test_doc_comment_vs_tooling_directives() -> Result<()> {
    let proto = ir_proto_from_cc(concat!(
        " // Doc comment for `f1`\n",
        " // NOLINTNEXTLINE(directive-name)\n",
        r#" void f1();

            // Doc comment for `f2`
            // // NOLINT
            void f2();

            // // NOLINT
            static void f3();

            // Mid-sentence usage: [...] this is why we need NOLINT / virtual [...].
            void f4();

            // No closing paren still suppresses
        "#,
        " // NOLINTNEXTLINE(directive-name]\n",
        r#" void f5();

            // Multiple, comma-separated directives listed in parens
            // NOLINTNEXTLINE(foo,bar)
            void f6();

            // NOLINTBEGIN/NOLINTEND and trailing space variants
            // NOLINTBEGIN(foo)   
            // NOLINTEND
            // /// NOLINT
            // Doc for f7
            void f7();

            // Space inside parens is not matched as a directive
            // NOLINT(foo bar)
            void f8();

            // NOLINT with explanation is kept
            // NOLINT: intentional
            void f9();
        "#,
    ))?;

    let ir = ir_testing::make_test_ir(&proto)?;

    let comments: HashMap<&str, Option<&str>> = ir
        .functions()
        .map(|f| {
            if let UnqualifiedIdentifier::Identifier(id) = f.rs_name() {
                (id.as_str(), f.doc_comment())
            } else {
                panic!("No constructors/destructors expected in this test.")
            }
        })
        .collect();

    assert_eq!(comments["f1"], Some("Doc comment for `f1`"));
    assert_eq!(comments["f2"], Some("Doc comment for `f2`"));
    assert_eq!(comments["f3"], None);
    expect_eq!(
        comments["f4"],
        Some("Mid-sentence usage: [...] this is why we need NOLINT / virtual [...].")
    );
    assert_eq!(comments["f5"], Some("No closing paren still suppresses"));
    expect_eq!(comments["f6"], Some("Multiple, comma-separated directives listed in parens"));
    expect_eq!(
        comments["f7"],
        Some("NOLINTBEGIN/NOLINTEND and trailing space variants\nDoc for f7")
    );
    expect_eq!(
        comments["f8"],
        Some("Space inside parens is not matched as a directive\nNOLINT(foo bar)")
    );
    expect_eq!(comments["f9"], Some("NOLINT with explanation is kept\nNOLINT: intentional"));
    Ok(())
}

#[gtest]
fn test_must_bind_annotation_on_record() -> googletest::Result<()> {
    let proto =
        ir_proto_from_cc(r#"struct [[clang::annotate("crubit_must_bind")]] S {};"#).or_fail()?;

    let ir = ir_testing::make_test_ir(&proto).or_fail()?;
    let record = ir.records().find(|record| record.rs_name() == "S").or_fail()?;
    expect_eq!(record.must_bind(), true);
    Ok(())
}

#[gtest]
fn test_must_bind_annotation_on_function() -> googletest::Result<()> {
    let proto =
        ir_proto_from_cc(r#"[[clang::annotate("crubit_must_bind")]] void f() {}"#).or_fail()?;

    let ir = ir_testing::make_test_ir(&proto).or_fail()?;
    let func = ir.functions().find(|func| *func.rs_name() == "f").or_fail()?;
    expect_eq!(func.must_bind(), true);
    Ok(())
}

#[gtest]
fn test_must_bind_annotation_on_unbindable_type_produces_must_bind_error() -> googletest::Result<()>
{
    let proto = ir_proto_from_cc(
        r#"template<typename T> struct [[clang::annotate("crubit_must_bind", 7)]] S {};"#,
    )
    .or_fail()?;

    let ir = ir_testing::make_test_ir(&proto).or_fail()?;
    let record = ir.unsupported_items().find(|item| item.name() == "S").or_fail()?;
    expect_eq!(record.must_bind(), true);
    Ok(())
}

#[gtest]
fn test_must_bind_annotation_on_unbindable_function_produces_must_bind_error(
) -> googletest::Result<()> {
    let proto = ir_proto_from_cc(r#"[[clang::annotate("crubit_must_bind")]] inline void f();"#)
        .or_fail()?;

    let ir = ir_testing::make_test_ir(&proto).or_fail()?;
    let func = ir.unsupported_items().find(|item| item.name() == "f").or_fail()?;
    expect_eq!(func.must_bind(), true);
    Ok(())
}

#[gtest]
fn test_pub_crate_annotation_on_function() -> googletest::Result<()> {
    let proto =
        ir_proto_from_cc(r#"[[clang::annotate("crubit_pub_crate")]] void f() {}"#).or_fail()?;
    let ir = ir_testing::make_test_ir(&proto).or_fail()?;
    let func = ir.functions().find(|func| *func.rs_name() == "f").or_fail()?;
    expect_eq!(func.is_pub_crate(), true);
    Ok(())
}

#[gtest]
fn test_pub_crate_annotation_on_method() -> googletest::Result<()> {
    let proto = ir_proto_from_cc(
        r#"
        struct S {
            [[clang::annotate("crubit_pub_crate")]] void f() {}
        };
        "#,
    )
    .or_fail()?;
    let ir = ir_testing::make_test_ir(&proto).or_fail()?;
    let func = ir.functions().find(|func| *func.rs_name() == "f").or_fail()?;
    expect_eq!(func.is_pub_crate(), true);
    Ok(())
}

#[gtest]
fn test_pub_crate_annotation_on_struct_produces_error() -> googletest::Result<()> {
    let proto =
        ir_proto_from_cc(r#"struct [[clang::annotate("crubit_pub_crate")]] S {};"#).or_fail()?;
    let ir = ir_testing::make_test_ir(&proto).or_fail()?;
    let item = ir.unsupported_items().find(|item| item.name() == "S").or_fail()?;
    expect_eq!(item.must_bind(), true);
    assert_ir_matches!(
        ir,
        quote! { UnsupportedItem {
            name: "S",
            ...
            errors: [FormattedError {
                ... message: "`CRUBIT_PUB_CRATE` cannot be used on types; it can only be used on functions and methods", ...
            }],
            ...
            must_bind: true,
            ...
        }}
    );
    Ok(())
}

#[gtest]
fn test_pub_crate_annotation_on_enum_produces_error() -> googletest::Result<()> {
    let proto = ir_proto_from_cc(r#"enum [[clang::annotate("crubit_pub_crate")]] E { kVal };"#)
        .or_fail()?;
    let ir = ir_testing::make_test_ir(&proto).or_fail()?;
    let item = ir.unsupported_items().find(|item| item.name() == "E").or_fail()?;
    expect_eq!(item.must_bind(), true);
    assert_ir_matches!(
        ir,
        quote! { UnsupportedItem {
            name: "E",
            ...
            errors: [FormattedError {
                ... message: "`CRUBIT_PUB_CRATE` cannot be used on types; it can only be used on functions and methods", ...
            }],
            ...
            must_bind: true,
            ...
        }}
    );
    Ok(())
}

#[gtest]
fn test_pub_crate_annotation_on_type_alias_produces_error() -> googletest::Result<()> {
    let proto =
        ir_proto_from_cc(r#"using T [[clang::annotate("crubit_pub_crate")]] = int;"#).or_fail()?;
    let ir = ir_testing::make_test_ir(&proto).or_fail()?;
    let item = ir.unsupported_items().find(|item| item.name() == "T").or_fail()?;
    expect_eq!(item.must_bind(), true);
    assert_ir_matches!(
        ir,
        quote! { UnsupportedItem {
            name: "T",
            ...
            errors: [FormattedError {
                ... message: "`CRUBIT_PUB_CRATE` cannot be used on types; it can only be used on functions and methods", ...
            }],
            ...
            must_bind: true,
            ...
        }}
    );
    Ok(())
}

#[gtest]
fn test_pub_crate_annotation_on_class_template_produces_error() -> googletest::Result<()> {
    let proto = ir_proto_from_cc(
        r#"template <typename T> struct [[clang::annotate("crubit_pub_crate")]] S {};"#,
    )
    .or_fail()?;
    let ir = ir_testing::make_test_ir(&proto).or_fail()?;
    let item = ir.unsupported_items().find(|item| item.name() == "S").or_fail()?;
    expect_eq!(item.must_bind(), true);
    assert_ir_matches!(
        ir,
        quote! { UnsupportedItem {
            name: "S",
            ...
            errors: [FormattedError {
                ... message: "`CRUBIT_PUB_CRATE` cannot be used on types; it can only be used on functions and methods", ...
            }],
            ...
            must_bind: true,
            ...
        }}
    );
    Ok(())
}

/// Returns the `do_not_bind` reasons and the (format string, message) of the errors of `item`.
fn do_not_bind_reasons_and_errors(item: &UnsupportedItem) -> (Vec<&str>, Vec<(&str, &str)>) {
    (
        item.do_not_bind().iter().map(|reason| reason.as_str()).collect(),
        item.errors().iter().map(|e| (e.fmt.as_str(), e.message.as_str())).collect(),
    )
}

#[gtest]
fn test_do_not_bind_is_reported_as_unsupported_item() -> googletest::Result<()> {
    let proto = ir_proto_from_cc(
        r#"[[clang::annotate("crubit_do_not_bind")]] void f(int);
           void f(double);"#,
    )
    .or_fail()?;
    let ir = ir_testing::make_test_ir(&proto).or_fail()?;
    let item = ir.unsupported_items().find(|item| item.name() == "f").or_fail()?;
    expect_eq!(item.must_bind(), false);
    // Without a reason, the default reason is used.
    expect_eq!(
        do_not_bind_reasons_and_errors(item),
        (
            vec!["no reason given"],
            vec![(
                "Not bound because of CRUBIT_DO_NOT_BIND:{0}",
                "Not bound because of CRUBIT_DO_NOT_BIND:\n* no reason given"
            )]
        )
    );
    // The other overload is still imported.
    expect_eq!(ir.functions().filter(|func| *func.cc_name() == "f").count(), 1);
    Ok(())
}

#[gtest]
fn test_do_not_bind_with_reason_is_reported_as_unsupported_item() -> googletest::Result<()> {
    let proto = ir_proto_from_cc(
        r#"[[clang::annotate("crubit_do_not_bind", "some reason")]] void f(int);
           void f(double);"#,
    )
    .or_fail()?;
    let ir = ir_testing::make_test_ir(&proto).or_fail()?;
    let item = ir.unsupported_items().find(|item| item.name() == "f").or_fail()?;
    expect_eq!(item.must_bind(), false);
    // The format string is the same for any reasons, so that the error report groups them.
    expect_eq!(
        do_not_bind_reasons_and_errors(item),
        (
            vec!["some reason"],
            vec![(
                "Not bound because of CRUBIT_DO_NOT_BIND:{0}",
                "Not bound because of CRUBIT_DO_NOT_BIND:\n* some reason"
            )]
        )
    );
    // The other overload is still imported.
    expect_eq!(ir.functions().filter(|func| *func.cc_name() == "f").count(), 1);
    Ok(())
}

#[gtest]
fn test_do_not_bind_with_two_reasons_is_reported_as_unsupported_item() -> googletest::Result<()> {
    let proto = ir_proto_from_cc(
        r#"[[clang::annotate("crubit_do_not_bind", "reason one", "reason two")]] void f() {}"#,
    )
    .or_fail()?;
    let ir = ir_testing::make_test_ir(&proto).or_fail()?;
    let item = ir.unsupported_items().find(|item| item.name() == "f").or_fail()?;
    expect_eq!(item.must_bind(), false);
    expect_eq!(
        do_not_bind_reasons_and_errors(item),
        (
            vec!["reason one", "reason two"],
            vec![(
                "Not bound because of CRUBIT_DO_NOT_BIND:{0}",
                "Not bound because of CRUBIT_DO_NOT_BIND:\n* reason one\n* reason two"
            )]
        )
    );
    Ok(())
}

#[gtest]
fn test_do_not_bind_with_non_string_argument_produces_error() -> googletest::Result<()> {
    let proto = ir_proto_from_cc(r#"[[clang::annotate("crubit_do_not_bind", 1)]] void f() {}"#)
        .or_fail()?;
    let ir = ir_testing::make_test_ir(&proto).or_fail()?;
    let item = ir.unsupported_items().find(|item| item.name() == "f").or_fail()?;
    expect_eq!(item.must_bind(), true);
    expect_that!(item.do_not_bind(), is_empty());
    assert_ir_matches!(
        ir,
        quote! { UnsupportedItem {
            name: "f",
            ...
            errors: [FormattedError {
                ... message: "Annotation crubit_do_not_bind arguments must be string literals.", ...
            }],
            ...
            must_bind: true,
            ...
        }}
    );
    Ok(())
}

#[gtest]
fn test_pub_crate_and_do_not_bind_conflict_produces_error() -> googletest::Result<()> {
    let proto = ir_proto_from_cc(
        r#"[[clang::annotate("crubit_pub_crate"), clang::annotate("crubit_do_not_bind")]] void f() {}"#,
    )
    .or_fail()?;
    let ir = ir_testing::make_test_ir(&proto).or_fail()?;
    let item = ir.unsupported_items().find(|item| item.name() == "f").or_fail()?;
    expect_eq!(item.must_bind(), true);
    assert_ir_matches!(
        ir,
        quote! { UnsupportedItem {
            name: "f",
            ...
            errors: [FormattedError {
                ... message: "Conflicting CRUBIT_PUB_CRATE and CRUBIT_DO_NOT_BIND annotations", ...
            }],
            ...
            must_bind: true,
            ...
        }}
    );
    Ok(())
}

#[gtest]
fn test_typedef() -> Result<()> {
    let proto = ir_proto_from_cc(
        r#"
            // Doc comment for MyTypedefDecl.
            typedef int MyTypedefDecl;

            // Doc comment for MyTypeAliasDecl.
            using MyTypeAliasDecl = int;
        "#,
    )?;

    let ir = ir_testing::make_test_ir(&proto)?;

    let int = quote! {
      CcType {
        variant: Primitive(Int),
        is_const: false, ...
      }
    };
    assert_ir_matches!(
        ir,
        quote! {
          TypeAlias {
            cc_name: "MyTypedefDecl",
            rs_name: "MyTypedefDecl",
            unique_name: "c:ir_from_cc_virtual_header.h@T@MyTypedefDecl",
            id: ItemId(...),
            owning_target: BazelLabel("//test:testing_target"),
            doc_comment: Some("Doc comment for MyTypedefDecl."),
            unknown_attr: None,
            underlying_type: #int,
            ...
            enclosing_item_id: None,
            names_template_instantiation: false,
            must_bind: false,
            deprecated: None,
            lifetime_inputs: [],
          }
        }
    );
    assert_ir_matches!(
        ir,
        quote! {
          TypeAlias {
            cc_name: "MyTypeAliasDecl",
            rs_name: "MyTypeAliasDecl",
            unique_name: "c:@MyTypeAliasDecl",
            id: ItemId(...),
            owning_target: BazelLabel("//test:testing_target"),
            doc_comment: Some("Doc comment for MyTypeAliasDecl."),
            unknown_attr: None,
            underlying_type: #int,
            ...
            enclosing_item_id: None,
            names_template_instantiation: false,
            must_bind: false,
            deprecated: None,
            lifetime_inputs: [],
          }
        }
    );

    Ok(())
}

#[gtest]
fn test_typedef_duplicate() -> Result<()> {
    let proto = ir_proto_from_cc(
        r#"
            struct MyStruct {};
            // First doc comment.
            using MyTypeAlias = MyStruct;
            // Second doc comment.
            using MyTypeAlias = MyStruct;
        "#,
    )?;

    let ir = ir_testing::make_test_ir(&proto)?;
    // Only the doc comment from the first C++ declaration is preserved.
    assert_ir_matches!(
        ir,
        quote! {
          TypeAlias {
            cc_name: "MyTypeAlias",
            ...
            doc_comment: Some("First doc comment."),
            ...
          }
        }
    );
    // Emitting duplicated TypeAliases is undesirable, because Rust disallows
    // redefining a type alias even when the underlying type matches.  See
    // https://play.rust-lang.org/?edition=2021&gist=1c6f79ed41994fa6c89472742ded2f14
    //
    // The implementation avoids duplicated TypeAliases in the following way:
    // 1) LookupDecl gets called with `decl->getCanonicalDecl()`,
    // 2) LookupDecl deduplicates via `lookup_cache_`.
    assert_ir_not_matches!(
        ir,
        quote! {
          TypeAlias {
            cc_name: "MyTypeAlias",
            ...
          }
          ...
          TypeAlias {
            cc_name: "MyTypeAlias",
            ...
          }
        }
    );
    Ok(())
}

#[gtest]
fn test_typedef_of_full_template_specialization() -> Result<()> {
    let proto = ir_proto_from_cc(
        r#"
            namespace test_namespace_bindings {
                // Doc comment of MyStruct template.
                template <typename T>
                struct [[clang::annotate("crubit_always_instantiate")]] MyStruct {
                  // Doc comment of GetValue method.
                  const T& GetValue() const { return value; }

                  // Doc comment of `value` field.
                  T value;
                };

                // Doc comment of MyTypeAlias.
                using MyTypeAlias = MyStruct<int>;
            }"#,
    )?;

    let ir = ir_testing::make_test_ir(&proto)?;
    // Instantiation of MyStruct<int> specialization:
    assert_ir_matches!(
        ir,
        quote! {
          Record {
            rs_name: "MyTypeAlias",
            cc_name: "test_namespace_bindings::MyStruct<int>",
            unique_name: "c:@N@test_namespace_bindings@S@MyStruct>#I", ...
            owning_target: BazelLabel("//test:testing_target"), ...
            doc_comment: Some("Doc comment of MyTypeAlias."), ...
            fields: [Field {
                rust_identifier: Some("value"), ...
                doc_comment: Some("Doc comment of `value` field."), ...
                type_: CcType { variant: Primitive(Int), ... },
                access: Public,
                offset: 0, ...
            }], ...
          }
        }
    );
    let record_id = retrieve_record(&ir, "test_namespace_bindings::MyStruct<int>").id();
    // The instantiation of the class template is named after `MyTypeAlias`, so it is placed in
    // the namespace of the alias instead of in the `top_level_items`.
    expect_eq!(0, ir.top_level_items().iter().filter(|item| item.id() == record_id).count());
    // Type alias for the class template specialization.
    assert_ir_matches!(
        ir,
        quote! {
          TypeAlias {
            cc_name: "MyTypeAlias", ...
            unique_name: "c:@N@test_namespace_bindings@MyTypeAlias", ...
            owning_target: BazelLabel("//test:testing_target"), ...
            doc_comment: Some("Doc comment of MyTypeAlias."), ...
            underlying_type: CcType {
              variant: Decl{id: ItemId(#record_id) ... }, ...
            }, ...
            names_template_instantiation: true, ...
          }
        }
    );
    // Member function of the MyTemplate<int> specialization:
    assert_ir_matches!(
        ir,
        quote! {
          Func {
            cc_name: "GetValue",
            rs_name: "GetValue",
            unique_name: "c:@N@test_namespace_bindings@S@MyStruct>#I@F@GetValue#1",
            owning_target: BazelLabel("//test:testing_target"),
            mangled_name: ...,
            doc_comment: Some("Doc comment of GetValue method."), ...
            is_inline: true, ...
            instance_method_metadata: Some(InstanceMethodMetadata { ... }), ...
            enclosing_item_id: Some(ItemId(#record_id)), ...
          }
        }
    );
    // Implicitly defined assignment operator inside the struct template is
    // represented in the AST slightly differently (not marked as instantiated)
    // because it is generated by the compiler for the complete, instantiated type
    // according to general rules.
    assert_ir_matches!(
        ir,
        quote! {
          Func {
              cc_name: "operator=",
              rs_name: "operator=",
              unique_name: "c:@N@test_namespace_bindings@S@MyStruct>#I@F@operator=#&1$@N@test_namespace_bindings@S@MyStruct>#I#",
              owning_target: BazelLabel("//test:testing_target"),
              mangled_name: ...,
              doc_comment: None, ...
          }
        }
    );
    Ok(())
}

#[gtest]
fn test_typedef_for_explicit_template_specialization() -> Result<()> {
    let proto = ir_proto_from_cc(
        r#"
            namespace test_namespace_bindings {
                template <typename T>
                struct [[clang::annotate("crubit_always_instantiate")]] MyStruct final {};

                // Doc comment for template specialization for T=int.
                template<>
                struct MyStruct<int> final {
                  // Doc comment of the GetValue method specialization for T=int.
                  const int& GetValue() const { return value; }

                  // Doc comment of the `value` field specialization for T=int.
                  int value;
                };

                // Doc comment of MyTypeAlias.
                using MyTypeAlias = MyStruct<int>;
              }"#,
    )?;

    let ir = ir_testing::make_test_ir(&proto)?;
    // Instantiation of the explicit MyStruct<int> specialization:
    assert_ir_matches!(
        ir,
        quote! {
          Record {
            rs_name: "MyTypeAlias",
            cc_name: "test_namespace_bindings::MyStruct<int>",
            unique_name: "c:@N@test_namespace_bindings@S@MyStruct>#I", ...
            owning_target: BazelLabel("//test:testing_target"),
            template_specialization: Some(TemplateSpecialization { ...
                defining_target: BazelLabel("//test:testing_target"), ...
            }), ...
            doc_comment: Some("Doc comment of MyTypeAlias." ...), ...
            fields: [Field {
                rust_identifier: Some("value"), ...
                doc_comment: Some("Doc comment of the `value` field specialization for T=int." ...), ...
                type_: CcType { variant: Primitive(Int), ... },
                access: Public,
                offset: 0, ...
            }], ...
          }
        }
    );
    let record_id = retrieve_record(&ir, "test_namespace_bindings::MyStruct<int>").id();

    // TODO(b/200067826) This assertion worked because the template specialization
    // was top level already.
    // Make sure the explicit specialization of the struct template appears exactly
    // once in the `top_level_item_ids`.
    // assert_eq!(1, ir.top_level_item_ids().filter(|&&id| id ==
    // record_id).count());

    // Instance method inside the explicit MyStruct<int> specialization:
    assert_ir_matches!(
        ir,
        quote! {
          Func {
            cc_name: "GetValue",
            rs_name: "GetValue",
            unique_name: "c:@N@test_namespace_bindings@S@MyStruct>#I@F@GetValue#1",
            owning_target: BazelLabel("//test:testing_target"),
            mangled_name: ...,
            doc_comment: Some("Doc comment of the GetValue method specialization for T=int." ...), ...
            is_inline: true, ...
            instance_method_metadata: Some(InstanceMethodMetadata { ... }), ...
            enclosing_item_id: Some(ItemId(#record_id)), ...
          }
        }
    );
    Ok(())
}

#[gtest]
fn test_multiple_typedefs_to_same_specialization() -> Result<()> {
    let proto = ir_proto_from_cc(
        r#"
            template <typename T>
            struct [[clang::annotate("crubit_always_instantiate")]] MyStruct {
              void MyMethod() {}
            };
            using MyIntAlias = MyStruct<int>;
            using MyIntAlias = MyStruct<int>;
            using MyIntAlias2 = MyStruct<int>;
            using MyFloatAlias = MyStruct<float>;
            "#,
    )?;

    let ir = ir_testing::make_test_ir(&proto)?;

    // Verify that there is only 1 record for each specialization.
    assert_eq!(1, ir.records().filter(|r| r.cc_name().as_str() == "MyStruct<int>").count());
    assert_eq!(1, ir.records().filter(|r| r.cc_name().as_str() == "MyStruct<float>").count());
    let functions = ir.functions().filter(|f| *f.rs_name() == "MyMethod").collect_vec();

    // Verify that there is only 1 function per instantiation.
    assert_eq!(2, functions.len());
    let rec_id1 = functions[0].enclosing_item_id().unwrap();
    let rec_id2 = functions[1].enclosing_item_id().unwrap();
    expect_ne!(rec_id1, rec_id2);
    Ok(())
}

#[gtest]
fn test_implicit_specialization_items_are_deterministically_ordered() -> Result<()> {
    let proto = ir_proto_from_cc(
        r#"
            template <typename T>
            struct [[clang::annotate("crubit_always_instantiate")]] MyStruct {
              void MyMethod();
            };
            struct Str {};
            // We use functions to instantiate the templates without providing an eligible alias,
            // so they retain their mangled names and we can test their determinism.
            void use1(MyStruct<int>);
            void use2(MyStruct<long long>);
            void use3(MyStruct<Str>);
            namespace test_namespace_bindings {
              void use4(MyStruct<MyStruct<int>>);
              void use5(MyStruct<bool>);
            }
            "#,
    )?;

    let ir = ir_testing::make_test_ir(&proto)?;

    // Implicit class template specializations and their methods all have the same
    // source location. Test that they are sorted deterministically. (Implementation
    // detail: the ordering is by mangled name).
    let class_template_specialization_names = ir
        .top_level_items()
        .iter()
        .filter_map(|item| match item {
            ir::Item::Record(r) if r.rs_name().as_str().contains("__CcTemplateInst") => {
                Some(r.rs_name().as_str())
            }
            _ => None,
        })
        .collect_vec();
    expect_eq!(
        vec![
            "__CcTemplateInst8MyStructI3StrE",
            "__CcTemplateInst8MyStructIS_IiEE",
            "__CcTemplateInst8MyStructIbE",
            "__CcTemplateInst8MyStructIiE",
            "__CcTemplateInst8MyStructIxE"
        ],
        class_template_specialization_names
    );

    // The mangled names are target-specific, so check that the methods follow
    // the order of their enclosing specializations instead of pinning them.
    let method_record_names = ir
        .functions()
        .filter(|f| *f.rs_name() == "MyMethod")
        .map(|f| {
            let Some(Item::Record(r)) = ir.get_decl(f.enclosing_item_id().unwrap()) else {
                panic!("Expected enclosing item to be a Record");
            };
            r.rs_name().as_str()
        })
        .collect_vec();
    expect_eq!(class_template_specialization_names, method_record_names);

    Ok(())
}

#[gtest]
fn test_templates_inheritance() -> Result<()> {
    let proto = ir_proto_from_cc(
        r#"
            template <typename T>
            class BaseTemplate {
             protected:
              BaseTemplate(T base_value) : base_value_(base_value) {}
              const T& base_value() const { return base_value_; }
             private:
              T base_value_;
            };

            template <typename T>
            class ClassTemplateDerivedFromClassTemplate : public BaseTemplate<T> {
             public:
              ClassTemplateDerivedFromClassTemplate(T base_value, T derived_value)
                  : BaseTemplate<T>(base_value), derived_value_(derived_value) {}
              T combined_value() const {
                return 1000 * BaseTemplate<T>::base_value() + derived_value_;
              }
             private:
              T derived_value_;
            };

            using TypeAliasForClassTemplateDerivedFromClassTemplate =
                    ClassTemplateDerivedFromClassTemplate<int>;
            "#,
    )?;

    let ir = ir_testing::make_test_ir(&proto)?;

    // ClassTemplateDerivedFromClassTemplate is instantiated because of
    // TypeAliasForClassTemplateDerivedFromClassTemplate..
    expect_eq!(
        1,
        ir.records()
            .filter(|r| r.cc_name().as_str().contains("ClassTemplateDerivedFromClassTemplate"))
            .count()
    );

    // BaseTemplate is *not* instantiated in the generated bindings/IR.  The derived
    // class's bindings work fine without the bindings for the base class (this
    // is also true for non-templated base/derived classes).
    expect_eq!(0, ir.records().filter(|r| r.cc_name().as_str().contains("BaseTemplate")).count());
    Ok(())
}

#[gtest]
fn test_aliased_class_template_instantiated_in_header() -> Result<()> {
    // This aliased class template specialization is instantiated due to the code
    // that is present in the header. We should not corrupt the AST by
    // instantiating again.
    let proto = ir_proto_from_cc(
        r#"
            template <typename T>
            struct [[clang::annotate("crubit_always_instantiate")]] MyTemplate {
                const T& GetValue() { return field; }
                T field;
            };

            inline void my_full_instantiation() {
                MyTemplate<int> t;
                t.field = 123;
                t.field = t.GetValue() * 123;
            }

            using MyAlias = MyTemplate<int>; "#,
    )?;

    let ir = ir_testing::make_test_ir(&proto)?;
    assert_ir_matches!(
        ir,
        quote! {
          Record {
            rs_name: "MyAlias", ...
            cc_name: "MyTemplate<int>", ...
            fields: [Field { rust_identifier: Some("field"), ... }], ...
          }
        }
    );
    assert_ir_matches!(ir, quote! { Func { ...rs_name: "GetValue", ...  } });
    Ok(())
}

#[gtest]
fn test_aliased_class_template_partially_instantiated_in_header() -> Result<()> {
    // Similar to `test_aliased_class_template_instantiated_in_header`, but doesn't
    // instantiate all members.
    let proto = ir_proto_from_cc(
        r#"
            template <typename T>
            struct [[clang::annotate("crubit_always_instantiate")]] MyTemplate {
                const T& GetValue() { return field; }
                T field;
            };

            inline void my_instantiation() {
                MyTemplate<int> t;
                // Members of MyTemplate are not used/instantiated.
            }

            using MyAlias = MyTemplate<int>; "#,
    )?;

    let ir = ir_testing::make_test_ir(&proto)?;
    assert_ir_matches!(
        ir,
        quote! {
          Record {
            rs_name: "MyAlias", ...
            cc_name: "MyTemplate<int>", ...
            fields: [Field { rust_identifier: Some("field"), ... }], ...
          }
        }
    );
    assert_ir_matches!(ir, quote! { Func { cc_name: "GetValue", rs_name: "GetValue", ...  } });
    Ok(())
}

#[gtest]
fn test_subst_template_type_parm_pack_type() -> Result<()> {
    let proto = ir_proto_from_cc(
        r#"
            template <typename... TArgs>
            struct [[clang::annotate("crubit_always_instantiate")]] MyStruct {
                static int GetSum(TArgs... my_args) { return (0 + ... + my_args); }
            };
            using MyTypeAlias = MyStruct<int, int>; "#,
    )?;

    let ir = ir_testing::make_test_ir(&proto)?;
    assert_ir_matches!(
        ir,
        quote! {
          Record(Record {
            rs_name: "MyTypeAlias", ...
            cc_name: "MyStruct<int, int>", ...
          }),
        }
    );
    assert_ir_matches!(
        ir,
        quote! {
            Func {
                cc_name: "GetSum", ...
                mangled_name: ...,
                params: [
                    FuncParam {
                        type_: CcType { variant: Primitive(Int), ... },
                        identifier: "__my_args_0",
                        ...
                        unknown_attr: None,
                    },
                    FuncParam {
                        type_: CcType { variant: Primitive(Int), ... },
                        identifier: "__my_args_1",
                        ...
                        unknown_attr: None,
                    },
                ], ...
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_subst_template_type_parm_pack_type_behind_reference_and_pointer() -> Result<()> {
    // Regression test: parameters expanded from a pack must get distinct names
    // even when the pack element type is wrapped in a reference or a pointer.
    let proto = ir_proto_from_cc(
        r#"
            template <typename... TArgs>
            struct [[clang::annotate("crubit_always_instantiate")]] MyStruct {
                static int SumRefs(const TArgs&... my_refs) { return (0 + ... + my_refs); }
                static int SumPtrs(TArgs*... my_ptrs) { return (0 + ... + *my_ptrs); }
            };
            using MyTypeAlias = MyStruct<int, int>; "#,
    )?;

    let ir = ir_testing::make_test_ir(&proto)?;
    assert_ir_matches!(
        ir,
        quote! {
            Func {
                cc_name: "SumRefs", ...
                params: [
                    FuncParam { type_: CcType { ... }, identifier: "__my_refs_0", ... },
                    FuncParam { type_: CcType { ... }, identifier: "__my_refs_1", ... },
                ], ...
            }
        }
    );
    assert_ir_matches!(
        ir,
        quote! {
            Func {
                cc_name: "SumPtrs", ...
                params: [
                    FuncParam { type_: CcType { ... }, identifier: "__my_ptrs_0", ... },
                    FuncParam { type_: CcType { ... }, identifier: "__my_ptrs_1", ... },
                ], ...
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_subst_template_type_parm_pack_type_with_pointer_and_ref_elements() -> Result<()> {
    // Regression test: parameters expanded from a pack must get distinct names
    // even when the pack elements are themselves pointers or references (as in
    // `std::function<void(Foo*, bool*)>::operator()(ArgTypes... __args)`), or
    // wrapped in additional pointer layers.
    let proto = ir_proto_from_cc(
        r#"
            template <typename... TArgs>
            struct [[clang::annotate("crubit_always_instantiate")]] MyStruct {
                static void Take(TArgs... my_args) {}
            };
            using MyTypeAlias = MyStruct<int, int*, const int&, int**>;

            template <typename... TArgs>
            struct [[clang::annotate("crubit_always_instantiate")]] MyPtrStruct {
                static void TakePtrs(TArgs*... my_ptrs) {}
            };
            using MyPtrTypeAlias = MyPtrStruct<int*, bool*>; "#,
    )?;

    let ir = ir_testing::make_test_ir(&proto)?;
    assert_ir_matches!(
        ir,
        quote! {
            Func {
                cc_name: "Take", ...
                params: [
                    FuncParam { type_: CcType { ... }, identifier: "__my_args_0", ... },
                    FuncParam { type_: CcType { ... }, identifier: "__my_args_1", ... },
                    FuncParam { type_: CcType { ... }, identifier: "__my_args_2", ... },
                    FuncParam { type_: CcType { ... }, identifier: "__my_args_3", ... },
                ], ...
            }
        }
    );
    assert_ir_matches!(
        ir,
        quote! {
            Func {
                cc_name: "TakePtrs", ...
                params: [
                    FuncParam { type_: CcType { ... }, identifier: "__my_ptrs_0", ... },
                    FuncParam { type_: CcType { ... }, identifier: "__my_ptrs_1", ... },
                ], ...
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_fully_instantiated_template_in_function_return_type() -> Result<()> {
    let proto = ir_proto_from_cc(
        r#"
            template <typename T>
            struct MyStruct { T value; };

            MyStruct<int> MyFunction(); "#,
    )?;

    let ir = ir_testing::make_test_ir(&proto)?;
    // Instantiation of the struct template:
    assert_ir_matches!(
        ir,
        quote! {
          Record {
            rs_name: "__CcTemplateInst8MyStructIiE",
            cc_name: "MyStruct<int>",
            unique_name: "c:@S@MyStruct>#I", ...
            owning_target: BazelLabel("//test:testing_target"), ...
          }
        }
    );
    let record_id = retrieve_record(&ir, "MyStruct<int>").id();
    // Function that used the class template as a return type.
    assert_ir_matches!(
        ir,
        quote! {
          Func {
            cc_name: "MyFunction",
            rs_name: "MyFunction",
            unique_name: "c:@F@MyFunction#",
            owning_target: BazelLabel("//test:testing_target"), ...
            return_type: CcType {
                variant: Decl{ id: ItemId(#record_id) ...}, ...
            },
            params: [], ...
            is_inline: false, ...
            instance_method_metadata: None, ...
            call_conv: Some(C), ...
            is_member_or_descendant_of_class_template: false, ...
          }
        }
    );
    Ok(())
}

#[gtest]
fn test_fully_instantiated_template_in_function_param_type() -> Result<()> {
    let proto = ir_proto_from_assumed_lifetimes_cc(
        r#"
            template <typename T>
            struct MyStruct { T value; };

            void MyFunction(const MyStruct<int>& my_param); "#,
    )?;

    let ir = ir_testing::make_test_ir_dependency(&proto, Some("assume_lifetimes"))?;
    // Instantiation of the struct template:
    assert_ir_matches!(
        ir,
        quote! {
          Record {
            rs_name: "__CcTemplateInst8MyStructIiE", ...
            cc_name: "MyStruct<int>", ...
            owning_target: BazelLabel("//test:testing_target"), ...
          }
        }
    );
    let record_id = retrieve_record(&ir, "MyStruct<int>").id();
    // Function that used the class template as a param type:
    assert_ir_matches!(
        ir,
        quote! {
          Func {
            cc_name: "MyFunction",
            rs_name: "MyFunction",
            unique_name: "c:@F@MyFunction#&1$@S@MyStruct>#I#",
            owning_target: BazelLabel("//test:testing_target"), ...
            params: [FuncParam {
                type_: CcType {
                    variant: Pointer(PointerType {
                        kind: LValueRef,
                        lifetime: None,
                        pointee_type: CcType {
                            variant: Decl{ id: ItemId(#record_id), ...}, ...
                        }, ...
                    }),
                    is_const: false, ...
                },
                identifier: "my_param",
                ...
                unknown_attr: None,
            }], ...
            is_inline: false, ...
            instance_method_metadata: None, ...
            call_conv: Some(C), ...
            is_member_or_descendant_of_class_template: false, ...
          }
        }
    );
    Ok(())
}

#[gtest]
fn test_fully_instantiated_template_in_public_field() -> Result<()> {
    let proto = ir_proto_from_cc(
        r#"
            template <typename T>
            struct MyTemplate { T field; };

            class MyStruct {
             public:
              MyTemplate<int> public_field;
            }; "#,
    )?;

    let ir = ir_testing::make_test_ir(&proto)?;
    // Instantiation of the struct template:
    assert_ir_matches!(
        ir,
        quote! {
          Record {
            rs_name: "__CcTemplateInst10MyTemplateIiE", ...
            cc_name: "MyTemplate<int>", ...
            owning_target: BazelLabel("//test:testing_target"), ...
          }
        }
    );
    let record_id = retrieve_record(&ir, "MyTemplate<int>").id();
    // Struct that used the class template as a type of a public field:
    assert_ir_matches!(
        ir,
        quote! {
               Record {
                   rs_name: "MyStruct",
                   cc_name: "MyStruct", ...
                   owning_target: BazelLabel("//test:testing_target"), ...
                   fields: [Field {
                       rust_identifier: Some("public_field"), ...
                       type_: CcType {
                           variant: Decl{ id: ItemId(#record_id), ... }, ...
                       },
                       access: Public,
                       offset: 0,
                       size: 32,
                       unknown_attr: Ok(None),
                       is_no_unique_address: false,
                       is_bitfield: false,
                       is_inheritable: true,
                       is_mutable: false,
                       deprecated: None,
                   }], ...
               }
        }
    );
    Ok(())
}

#[gtest]
fn test_fully_instantiated_template_in_private_field() -> Result<()> {
    let proto = ir_proto_from_cc(
        r#"
            template <typename T>
            struct MyTemplate { T field; };

            class MyStruct {
             private:
              MyTemplate<int> private_field_;
            }; "#,
    )?;

    let ir = ir_testing::make_test_ir(&proto)?;
    // There should be no instantiated template, just because of the private field.
    // To some extent this test is an early enforcement of the long-term plan for
    // b/226580208 and <internal link>.
    assert_ir_not_matches!(ir, quote! { "field" });
    // Struct that used the class template as a type of a private field:
    assert_ir_matches!(
        ir,
        quote! {
            Record {
                rs_name: "MyStruct",
                cc_name: "MyStruct", ...
                owning_target: BazelLabel("//test:testing_target"), ...
                fields: [Field {
                    rust_identifier: Some("private_field_"), ...
                    type_: CcType {
                        variant: Error(ErrorType {
                            error: FormattedError {
                                fmt: "Types of non-public C++ fields can be elided away",
                                ...
                            },
                            ...
                        }),
                        ...
                    }, ...
                    access: Private,
                    offset: 0,
                    size: 32,
                    unknown_attr: Ok(None),
                    is_no_unique_address: false,
                    is_bitfield: false,
                    is_inheritable: false,
                    is_mutable: false,
                    deprecated: None,
                }], ...
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_template_with_decltype_and_with_auto() -> Result<()> {
    let proto = ir_proto_from_cc(
        r#"
            template <typename T1, typename T2>
            struct [[clang::annotate("crubit_always_instantiate")]] MyTemplate {
                static decltype(auto) TemplatedAdd(T1 a, T2 b) { return a + b; }
            };
            using MyAlias = MyTemplate<unsigned int, long long>; "#,
    )?;

    let ir = ir_testing::make_test_ir(&proto)?;
    assert_ir_matches!(
        ir,
        quote! {
            Func {
              cc_name: "TemplatedAdd",
               rs_name: "TemplatedAdd", ...
               return_type: CcType { variant: Primitive(LongLong), ... }, ...
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_subst_template_type_parm_type_vs_const_when_non_const_template_param() -> Result<()> {
    // This test (and
    // `test_subst_template_type_parm_type_vs_const_when_const_template_param`)
    // verifies that `importer.cc` preserves `const` qualifier attached *both* to
    // QualType associated with:
    // 1) SubstTemplateTypeParm (i.e. the template *argument* has `const`:
    // `MyTemplate<const int>`) 2) TemplateTypeParmType used inside the template
    // definition: `const T& GetConstRef()`
    let proto = ir_proto_from_assumed_lifetimes_cc(
        r#"
            template <typename T>
            struct [[clang::annotate("crubit_always_instantiate")]] MyTemplate {
                const T& GetConstRef() const { return value; }
                T& GetRef() { return value; }
                T value;
            };

            // Just like the other test_subst_template_type_parm_type_vs_const...
            // test, but using non-*const* int template parameter.
            using MyAlias = MyTemplate<int>; "#,
    )?;

    let ir = ir_testing::make_test_ir_dependency(&proto, Some("assume_lifetimes"))?;
    assert_ir_matches!(
        ir,
        quote! {
            Func {
                cc_name: "GetConstRef",
                rs_name: "GetConstRef", ...
                return_type: CcType {
                    variant: Pointer(PointerType {
                        kind: LValueRef,
                        lifetime: None,
                        pointee_type: CcType {
                            variant: Primitive(Int),
                            is_const: true, ...
                        }, ...
                    }),
                    is_const: false, ...
                }, ...
            }
        }
    );
    assert_ir_matches!(
        ir,
        quote! {
            Func {
                cc_name: "GetRef",
                rs_name: "GetRef", ...
                return_type: CcType {
                    variant: Pointer(PointerType {
                        kind: LValueRef,
                        lifetime: None,
                        pointee_type: CcType {
                            variant: Primitive(Int),
                            is_const: false, ...
                        }, ...
                    }),
                    is_const: false, ...
                }, ...
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_subst_template_type_parm_type_vs_const_when_const_template_param() -> Result<()> {
    // This test (and
    // `test_subst_template_type_parm_type_vs_const_when_non_const_template_param`)
    // verifies that `importer.cc` preserves `const` qualifier attached *both* to
    // QualType associated with:
    // 1) SubstTemplateTypeParm (i.e. the template *argument* has `const`:
    // `MyTemplate<const int>`) 2) TemplateTypeParmType used inside the template
    // definition: `const T& GetConstRef()`
    let proto = ir_proto_from_assumed_lifetimes_cc(
        r#"
            template <typename T>
            struct [[clang::annotate("crubit_always_instantiate")]] MyTemplate {
                const T& GetConstRef() const { return value; }
                T& GetRef() { return value; }
                T value;
            };

            // Just like the other test_subst_template_type_parm_type_vs_const...
            // test, but using *const* int template parameter.
            using MyAlias = MyTemplate<const int>; "#,
    )?;

    let ir = ir_testing::make_test_ir_dependency(&proto, Some("assume_lifetimes"))?;
    assert_ir_matches!(
        ir,
        quote! {
            Func {
                cc_name: "GetConstRef",
                rs_name: "GetConstRef", ...
                return_type: CcType {
                    variant: Pointer(PointerType {
                        kind: LValueRef,
                        lifetime: None,
                        pointee_type: CcType {
                            variant: Primitive(Int),
                            is_const: true, ...
                        }, ...
                    }),
                    is_const: false, ...
                }, ...
            }
        }
    );
    assert_ir_matches!(
        ir,
        quote! {
            Func {
                cc_name: "GetRef",
                rs_name: "GetRef", ...
                return_type: CcType {
                    variant: Pointer(PointerType {
                        kind: LValueRef,
                        lifetime: None,
                        pointee_type: CcType {
                            variant: Primitive(Int),
                            is_const: true, ...
                        }, ...
                    }),
                    is_const: false, ...
                }, ...
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_template_and_alias_are_both_in_dependency() -> Result<()> {
    // See also the `test_template_in_dependency_and_alias_in_current_target` test.
    let dependency_src = r#"
                template <typename T>
                struct [[clang::annotate("crubit_always_instantiate")]] MyTemplate {
                    T GetValue();
                    T field;
                };
                using MyAliasOfTemplate = MyTemplate<int>;
                struct StructInDependency {}; "#;
    let current_target_src = r#"
                /* no references to MyTemplate or MyAliasOfTemplate */
                struct StructInCurrentTarget {}; "#;
    let proto = ir_proto_from_cc_dependency(current_target_src, dependency_src)?;
    let ir = ir_testing::make_test_ir_dependency(&proto, None)?;

    // Just double-checking the test inputs VS target names.
    let current_target = ir_testing::TESTING_TARGET;
    let dependency = ir_testing::DEPENDENCY_TARGET;
    assert_ir_matches!(
        ir,
        quote! {
            Record { ...
                cc_name: "StructInCurrentTarget", ...
                owning_target: BazelLabel(#current_target), ...
            }
        }
    );
    assert_ir_matches!(
        ir,
        quote! {
            Record { ...
                cc_name: "StructInDependency", ...
                owning_target: BazelLabel(#dependency), ...
            }
        }
    );

    // Type alias is only defined in `dependency`.
    assert_ir_matches!(
        ir,
        quote! {
            TypeAlias { ...
                cc_name: "MyAliasOfTemplate", ...
                owning_target: BazelLabel(#dependency), ...
            }
        }
    );
    assert_ir_not_matches!(
        ir,
        quote! {
            TypeAlias { ...
                cc_name: "MyAliasOfTemplate", ...
                owning_target: BazelLabel(#current_target), ...
            }
        }
    );

    // In eager import mode (`--lazy_import_alien_decls=false`; see
    // `test_template_and_alias_are_both_in_dependency_with_lazy_import` below
    // for default lazy import), `MyAliasOfTemplate` in `dependency` is imported
    // and `Importer::GetOwningTarget` attributes class template specializations
    // to `current_target`.
    assert_ir_not_matches!(
        ir,
        quote! {
            Record { ...
                cc_name: "MyTemplate<int>", ...
                owning_target: BazelLabel(#dependency), ...
            }
        }
    );
    assert_ir_matches!(
        ir,
        quote! {
            Record { ...
                cc_name: "MyTemplate<int>", ...
                owning_target: BazelLabel(#current_target), ...
            }
        }
    );

    // Likewise, `Importer::GetOwningTarget` attributes member functions of the
    // instantiated class template specialization to `current_target` rather
    // than `dependency`.
    assert_ir_not_matches!(
        ir,
        quote! {
            Func { ...
                rs_name: "GetValue", ...
                owning_target: BazelLabel(#dependency), ...
            }
        }
    );
    assert_ir_matches!(
        ir,
        quote! {
            Func { ...
                rs_name: "GetValue", ...
                owning_target: BazelLabel(#current_target), ...
            }
        }
    );

    Ok(())
}

#[gtest]
fn test_template_and_alias_are_both_in_dependency_with_lazy_import() -> Result<()> {
    // Like `test_template_and_alias_are_both_in_dependency`, but with lazy
    // import of alien declarations enabled.
    let dependency_src = r#"
                template <typename T>
                struct [[clang::annotate("crubit_always_instantiate")]] MyTemplate {
                    T GetValue();
                    T field;
                };
                using MyAliasOfTemplate = MyTemplate<int>;
                struct StructInDependency {}; "#;
    let current_target_src = r#"
                /* no references to MyTemplate or MyAliasOfTemplate */
                struct StructInCurrentTarget { StructInDependency d; }; "#;
    let proto = ir_proto_from_cc_dependency_with_lazy_import(current_target_src, dependency_src)?;
    let ir = ir_testing::make_test_ir_dependency(&proto, None)?;

    // Just double-checking the test inputs VS target names.
    let current_target = ir_testing::TESTING_TARGET;
    let dependency = ir_testing::DEPENDENCY_TARGET;
    assert_ir_matches!(
        ir,
        quote! {
            Record { ...
                cc_name: "StructInCurrentTarget", ...
                owning_target: BazelLabel(#current_target), ...
            }
        }
    );
    assert_ir_matches!(
        ir,
        quote! {
            Record { ...
                cc_name: "StructInDependency", ...
                owning_target: BazelLabel(#dependency), ...
            }
        }
    );

    // Unreferenced type alias in `dependency` is not imported.
    assert_ir_not_matches!(
        ir,
        quote! {
            TypeAlias { ...
                cc_name: "MyAliasOfTemplate", ...
                owning_target: BazelLabel(#dependency), ...
            }
        }
    );
    assert_ir_not_matches!(
        ir,
        quote! {
            TypeAlias { ...
                cc_name: "MyAliasOfTemplate", ...
                owning_target: BazelLabel(#current_target), ...
            }
        }
    );

    // Unreferenced template in `dependency` is not instantiated in either target.
    assert_ir_not_matches!(
        ir,
        quote! {
            Record { ...
                cc_name: "MyTemplate<int>", ...
                owning_target: BazelLabel(#dependency), ...
            }
        }
    );
    assert_ir_not_matches!(
        ir,
        quote! {
            Record { ...
                cc_name: "MyTemplate<int>", ...
                owning_target: BazelLabel(#current_target), ...
            }
        }
    );

    assert_ir_not_matches!(
        ir,
        quote! {
            Func { ...
                rs_name: "GetValue", ...
                owning_target: BazelLabel(#dependency), ...
            }
        }
    );
    assert_ir_not_matches!(
        ir,
        quote! {
            Func { ...
                rs_name: "GetValue", ...
                owning_target: BazelLabel(#current_target), ...
            }
        }
    );

    Ok(())
}

#[gtest]
fn test_referenced_alias_in_dependency_is_imported_lazily() -> Result<()> {
    // With lazy import enabled, alien declarations are only imported when
    // referenced from the current target. See also
    // `test_template_and_alias_are_both_in_dependency_with_lazy_import`.
    let dependency_src = r#"
                template <typename T>
                struct [[clang::annotate("crubit_always_instantiate")]] MyTemplate {
                    T field;
                };
                using MyAliasOfTemplate = MyTemplate<int>;
                struct UnreferencedInDependency {}; "#;
    let current_target_src = r#"
                struct StructInCurrentTarget { MyAliasOfTemplate field; }; "#;
    let proto = ir_proto_from_cc_dependency_with_lazy_import(current_target_src, dependency_src)?;
    let ir = ir_testing::make_test_ir_dependency(&proto, None)?;

    let dependency = ir_testing::DEPENDENCY_TARGET;
    assert_ir_matches!(
        ir,
        quote! {
            TypeAlias { ...
                cc_name: "MyAliasOfTemplate", ...
                owning_target: BazelLabel(#dependency), ...
            }
        }
    );
    assert_ir_matches!(
        ir,
        quote! {
            Record { ...
                cc_name: "MyTemplate<int>", ...
            }
        }
    );
    assert_ir_not_matches!(
        ir,
        quote! {
            Record { ...
                cc_name: "UnreferencedInDependency", ...
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_referenced_nested_record_in_dependency_namespace_is_imported_lazily() -> Result<()> {
    // Lazily importing `dep_ns::Outer::Inner` must import its enclosing record
    // top-down (so `Outer`'s own field of type `Inner` resolves and `Outer`'s
    // nested items stay in source order) as well as its enclosing namespace,
    // but not unrelated declarations in that namespace.
    let dependency_src = r#"
                namespace dep_ns {
                struct Outer {
                  struct Inner { int x; };
                  struct Inner2 { int y; };
                  Inner inner_field;
                };
                struct UnreferencedInDependency {};
                }  // namespace dep_ns "#;
    let current_target_src = r#"
                struct StructInCurrentTarget { dep_ns::Outer::Inner field; }; "#;
    let proto = ir_proto_from_cc_dependency_with_lazy_import(current_target_src, dependency_src)?;
    let ir = ir_testing::make_test_ir_dependency(&proto, None)?;

    let inner_id = retrieve_record(&ir, "Inner").id();
    let dependency = ir_testing::DEPENDENCY_TARGET;
    assert_ir_matches!(
        ir,
        quote! {
            Record { ...
                cc_name: "Inner", ...
                owning_target: BazelLabel(#dependency), ...
            }
        }
    );
    assert_ir_matches!(
        ir,
        quote! {
            Record { ...
                cc_name: "Outer", ...
                owning_target: BazelLabel(#dependency), ...
                fields: [Field {
                    rust_identifier: Some("inner_field"), ...
                    type_: CcType {
                        variant: Decl { id: ItemId(#inner_id), ... }, ...
                    }, ...
                }], ...
                children: [
                    Record(Record { ... cc_name: "Inner", ... }),
                    Record(Record { ... cc_name: "Inner2", ... }),
                ], ...
            }
        }
    );
    assert_ir_matches!(
        ir,
        quote! {
            Namespace { ...
                cc_name: "dep_ns", ...
            }
        }
    );
    assert_ir_not_matches!(
        ir,
        quote! {
            Record { ...
                cc_name: "UnreferencedInDependency", ...
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_referenced_nested_enum_in_dependency_record_is_imported_lazily() -> Result<()> {
    // Like `test_referenced_nested_record_in_dependency_namespace_is_imported_lazily`,
    // but for a nested enum: `Outer`'s own field of type `E2` must resolve, and
    // `Outer`'s nested enums must stay in source order.
    let dependency_src = r#"
                namespace dep_ns {
                struct Outer {
                  enum class E1 { kA };
                  enum class E2 { kB };
                  enum class E3 { kC };
                  E2 e2_field;
                };
                }  // namespace dep_ns "#;
    let current_target_src = r#"
                struct StructInCurrentTarget { dep_ns::Outer::E2 field; }; "#;
    let proto = ir_proto_from_cc_dependency_with_lazy_import(current_target_src, dependency_src)?;
    let ir = ir_testing::make_test_ir_dependency(&proto, None)?;

    assert_ir_matches!(
        ir,
        quote! {
            Record { ...
                cc_name: "Outer", ...
                fields: [Field {
                    rust_identifier: Some("e2_field"), ...
                    type_: CcType {
                        variant: Decl { ... }, ...
                    }, ...
                }], ...
                children: [
                    Enum(Enum { ... cc_name: "E1", ... }),
                    Enum(Enum { ... cc_name: "E2", ... }),
                    Enum(Enum { ... cc_name: "E3", ... }),
                ], ...
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_referenced_forward_declared_nested_record_in_dependency_is_imported_lazily() -> Result<()> {
    // Lazily importing a nested record that is forward-declared inside its
    // enclosing record and used through a pointer there.
    let dependency_src = r#"
                namespace dep_ns {
                struct Outer {
                  struct Before { int w; };
                  struct Inner;
                  Inner* inner_ptr;
                  struct Inner { int x; };
                  struct After { int y; };
                };
                }  // namespace dep_ns "#;
    let current_target_src = r#"
                struct StructInCurrentTarget { dep_ns::Outer::Inner* field; }; "#;
    let proto = ir_proto_from_cc_dependency_with_lazy_import(current_target_src, dependency_src)?;
    let ir = ir_testing::make_test_ir_dependency(&proto, None)?;

    let inner_id = retrieve_record(&ir, "Inner").id();
    assert_ir_matches!(
        ir,
        quote! {
            Record { ...
                cc_name: "Outer", ...
                fields: [Field {
                    rust_identifier: Some("inner_ptr"), ...
                    type_: CcType {
                        variant: Pointer(PointerType { ...
                            pointee_type: CcType {
                                variant: Decl { id: ItemId(#inner_id), ... }, ...
                            }, ...
                        }), ...
                    }, ...
                }], ...
                children: [
                    Record(Record { ... cc_name: "Before", ... }),
                    Record(Record { ... cc_name: "Inner", ... }),
                    Record(Record { ... cc_name: "After", ... }),
                ], ...
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_elaborated_type_specifier_in_dependency_class_is_imported_lazily() -> Result<()> {
    // An elaborated type specifier inside a class body in a dependency header
    // declares an incomplete tag in the enclosing namespace, not in the class.
    // Even after lazy namespace refreshes, the incomplete record must be a
    // child of the namespace so it is reachable in the IR tree.
    let dependency_src = r#"
                namespace dep_ns {
                class Holder {
                 public:
                  typedef const struct Fwd* FwdPtr;
                };
                }  // namespace dep_ns "#;
    let current_target_src = r#"
                struct User { dep_ns::Holder* holder; }; "#;
    let proto = ir_proto_from_cc_dependency_with_lazy_import(current_target_src, dependency_src)?;
    let ir = ir_testing::make_test_ir_dependency(&proto, None)?;

    let dep_ns = ir.namespaces().find(|ns| ns.rs_name().as_str() == "dep_ns").unwrap();
    let holder = retrieve_record(&ir, "Holder");
    expect_true!(
        !holder
            .children()
            .iter()
            .any(|c| matches!(c, Item::IncompleteRecord(r) if r.cc_name().as_str() == "Fwd")),
        "Fwd must not be a child of Holder"
    );
    expect_true!(
        dep_ns
            .children()
            .iter()
            .any(|c| matches!(c, Item::IncompleteRecord(r) if r.cc_name().as_str() == "Fwd")),
        "Fwd must be a child of dep_ns"
    );
    Ok(())
}

#[gtest]
fn test_base_classes_in_dependency_are_imported_lazily() -> Result<()> {
    // Regression test for b/584422449: direct and indirect base classes in a
    // dependency header must be imported lazily when a derived class in the
    // current target inherits from them, even if nothing else in the current
    // target names those base classes.
    let dependency_src = r#"
                namespace dep_ns {
                struct IndirectBase {};
                struct DirectBase : public IndirectBase {};
                struct VirtualBase {};
                struct UnreferencedInDependency {};
                }  // namespace dep_ns "#;
    let current_target_src = r#"
                struct Derived : public dep_ns::DirectBase,
                                 public virtual dep_ns::VirtualBase {}; "#;
    let proto = ir_proto_from_cc_dependency_with_lazy_import(current_target_src, dependency_src)?;
    let ir = ir_testing::make_test_ir_dependency(&proto, None)?;

    let direct_base_id = retrieve_record(&ir, "DirectBase").id();
    let indirect_base_id = retrieve_record(&ir, "IndirectBase").id();
    let virtual_base_id = retrieve_record(&ir, "VirtualBase").id();
    assert_ir_matches!(
        ir,
        quote! {
            Record { ...
                cc_name: "Derived", ...
                unambiguous_public_bases: [
                    BaseClass {
                        base_record_id: ItemId(#direct_base_id), ...
                    },
                    BaseClass {
                        base_record_id: ItemId(#indirect_base_id), ...
                    },
                    BaseClass {
                        base_record_id: ItemId(#virtual_base_id), ...
                    },
                ], ...
            }
        }
    );
    assert_ir_not_matches!(
        ir,
        quote! {
            Record { ...
                cc_name: "UnreferencedInDependency", ...
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_unreferenced_decls_in_dependency_are_imported_eagerly_by_default() -> Result<()> {
    // Lazy import of alien declarations is opt-in: by default, unreferenced
    // declarations from dependencies are still imported.
    let dependency_src = r#"
                namespace dep_ns {
                struct ReferencedInDependency {};
                struct UnreferencedInDependency {};
                }  // namespace dep_ns "#;
    let current_target_src = r#"
                struct StructInCurrentTarget { dep_ns::ReferencedInDependency field; }; "#;
    let unreferenced = quote! {
        Record { ...
            cc_name: "UnreferencedInDependency", ...
        }
    };

    let eager_proto = ir_proto_from_cc_dependency(current_target_src, dependency_src)?;
    let eager_ir = ir_testing::make_test_ir_dependency(&eager_proto, None)?;
    assert_ir_matches!(eager_ir, unreferenced);

    let lazy_proto =
        ir_proto_from_cc_dependency_with_lazy_import(current_target_src, dependency_src)?;
    let lazy_ir = ir_testing::make_test_ir_dependency(&lazy_proto, None)?;
    assert_ir_not_matches!(lazy_ir, unreferenced);
    Ok(())
}

#[gtest]
fn test_template_in_dependency_and_alias_in_current_target() -> Result<()> {
    // See also the `test_template_and_alias_are_both_in_dependency` test.
    let dependency_src = r#"
                template <typename T>
                struct [[clang::annotate("crubit_always_instantiate")]] MyTemplate {
                    T GetValue();
                    T field;
                };
                struct StructInDependency{}; "#;
    let current_target_src = r#"
                using MyAliasOfTemplate = MyTemplate<int>;
                struct StructInCurrentTarget{}; "#;
    let proto = ir_proto_from_cc_dependency(current_target_src, dependency_src)?;
    let ir = ir_testing::make_test_ir_dependency(&proto, None)?;

    // Just double-checking the test inputs VS target names.
    let current_target = ir_testing::TESTING_TARGET;
    let dependency = ir_testing::DEPENDENCY_TARGET;
    assert_ir_matches!(
        ir,
        quote! {
            Record { ...
                cc_name: "StructInCurrentTarget", ...
                owning_target: BazelLabel(#current_target), ...
            }
        }
    );
    assert_ir_matches!(
        ir,
        quote! {
            Record { ...
                cc_name: "StructInDependency", ...
                owning_target: BazelLabel(#dependency), ...
            }
        }
    );

    // Type alias is only defined in `current_target`
    assert_ir_not_matches!(
        ir,
        quote! {
            TypeAlias { ...
                cc_name: "MyAliasOfTemplate", ...
                owning_target: BazelLabel(#dependency), ...
            }
        }
    );
    assert_ir_matches!(
        ir,
        quote! {
            TypeAlias { ...
                cc_name: "MyAliasOfTemplate", ...
                owning_target: BazelLabel(#current_target), ...
            }
        }
    );

    // The template should be instantiated in `current_target`, rather than in
    // `dependency`.
    assert_ir_not_matches!(
        ir,
        quote! {
            Record { ...
                cc_name: "MyTemplate<int>", ...
                owning_target: BazelLabel(#dependency), ...
            }
        }
    );
    assert_ir_matches!(
        ir,
        quote! {
            Record { ...
                cc_name: "MyTemplate<int>", ...
                owning_target: BazelLabel(#current_target), ...
            }
        }
    );

    // There should be nothing template-instantiation-related in the dependency
    // (since there is no instantiation there).
    assert_ir_not_matches!(
        ir,
        quote! {
            Func { ...
                rs_name: "GetValue", ...
                owning_target: BazelLabel(#dependency), ...
            }
        }
    );
    // The template instantiations in the current target should produce not only
    // type information (e.g. TypeAlias, Record) but also Func items (for
    // methods of the instantiated class template).
    assert_ir_matches!(
        ir,
        quote! {
            Func { ...
                rs_name: "GetValue", ...
                owning_target: BazelLabel(#current_target), ...
            }
        }
    );

    Ok(())
}

#[gtest]
fn test_well_known_types_check_namespaces() -> Result<()> {
    let proto = ir_proto_from_cc(
        r#"
            namespace my_namespace {
              using int32_t = int;
            }
            void f(my_namespace::int32_t i);
        "#,
    )?;

    let ir = ir_testing::make_test_ir(&proto)?;
    assert_ir_matches!(
        ir,
        quote! {
          Func { ...
            rs_name: "f", ...
            params: [
             FuncParam {
              type_: CcType { variant: Decl{...}, ... },
              identifier: "i",
              ...
              unknown_attr: None,
             }], ...
          }
        }
    );
    Ok(())
}

#[gtest]
fn test_dont_import_typedef_nested_in_func() {
    let proto = ir_proto_from_cc("inline void f() { typedef int MyTypedefDecl; }").unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();
    assert_ir_not_matches!(ir, quote! { TypeAlias { identifier: "MyTypedefDecl" ... } });
}

#[gtest]
fn test_dont_import_typedef_for_structs_from_c() {
    let proto = ir_proto_from_cc("struct MyStruct {}; typedef struct MyStruct MyStruct;").unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();
    assert_ir_matches!(ir, quote! { Record { ... cc_name: "MyStruct" ...}});
    assert_ir_not_matches!(ir, quote! { TypeAlias { identifier: "MyStruct" ... } });
}

#[gtest]
fn test_ignore_typedef_but_import_struct_from_c() {
    let proto = ir_proto_from_cc("typedef struct {} MyStruct;").unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();
    assert_ir_matches!(ir, quote! { Record { ... cc_name: "MyStruct" ...}});
    assert_ir_not_matches!(ir, quote! { TypeAlias { identifier: "MyStruct" ... } });
}

#[gtest]
fn test_typedef_and_import_struct_from_c() {
    let proto = ir_proto_from_cc("typedef struct MyStruct {} MyTypedef;").unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();
    assert_ir_matches!(ir, quote! { Record { ... cc_name: "MyStruct" ...}});
    assert_ir_matches!(ir, quote! { TypeAlias { cc_name: "MyTypedef" ... } });
}

#[gtest]
fn test_import_struct_typedef_from_different_decl_context() {
    let proto = ir_proto_from_cc(
        "struct MyStruct {}; namespace test_namespace_bindings { typedef MyStruct MyStruct; }",
    )
    .unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();
    assert_ir_matches!(ir, quote! { Record { ... cc_name: "MyStruct" ...}});
    assert_ir_matches!(ir, quote! { TypeAlias { cc_name: "MyStruct" ... } });
}

// TODO(b/214901011): This only worked because we didn't generate bindings for
// the second reopened namespace.
// #[gtest]
#[allow(dead_code)]
fn test_ignore_struct_typedef_from_decl_context_redecl() {
    let proto = ir_proto_from_cc(
        r#"
        namespace test_namespace_bindings { struct MyStruct {}; }
        namespace test_namespace_bindings { typedef MyStruct MyStruct; }
    "#,
    )
    .unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();
    assert_ir_matches!(ir, quote! { Record { ... cc_name: "MyStruct" ...}});
    assert_ir_not_matches!(ir, quote! { TypeAlias { identifier: "MyStruct" ... } });
}

// TODO(b/214901011): This only worked because we didn't generate IR for the
// namespace coming from the dependency.
// #[gtest]
#[allow(dead_code)]
fn test_ignore_struct_typedef_from_decl_context_redecl_from_multiple_targets() {
    let proto = ir_proto_from_cc_dependency(
        "namespace test_namespace_bindings { typedef MyStruct MyStruct; }",
        "namespace test_namespace_bindings { struct MyStruct {}; }",
    )
    .unwrap();

    let ir = ir_testing::make_test_ir_dependency(&proto, None).unwrap();
    assert_ir_not_matches!(ir, quote! { TypeAlias { identifier: "MyStruct" ... } });
}

#[gtest]
fn test_dont_import_typedef_for_unions_from_c() {
    let proto = ir_proto_from_cc("union MyUnion {}; typedef union MyUnion MyUnion;").unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();
    assert_ir_matches!(ir, quote! { Record { ... cc_name: "MyUnion" ...}});
    assert_ir_not_matches!(ir, quote! { TypeAlias { identifier: "MyUnion" ... } });
}

#[gtest]
fn test_ignore_typedef_but_import_union_from_c() {
    let proto = ir_proto_from_cc("typedef union {} MyUnion;").unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();
    assert_ir_matches!(ir, quote! { Record { ... cc_name: "MyUnion" ...}});
    assert_ir_not_matches!(ir, quote! { TypeAlias { identifier: "MyUnion" ... } });
}

#[gtest]
fn test_typedef_and_import_union_from_c() {
    let proto = ir_proto_from_cc("typedef union MyUnion {} MyTypedef;").unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();
    assert_ir_matches!(ir, quote! { Record { ... cc_name: "MyUnion" ...}});
    assert_ir_matches!(ir, quote! { TypeAlias { cc_name: "MyTypedef" ... } });
}

#[gtest]
fn test_import_union_typedef_from_different_decl_context() {
    let proto = ir_proto_from_cc(
        "union MyUnion {}; namespace test_namespace_bindings { typedef MyUnion MyUnion; }",
    )
    .unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();
    assert_ir_matches!(ir, quote! { Record { ... cc_name: "MyUnion" ...}});
    assert_ir_matches!(ir, quote! { TypeAlias { cc_name: "MyUnion" ... } });
}

// TODO(b/214901011): This only worked because we didn't generate bindings for
// the second reopened namespace.
// #[gtest]
#[allow(dead_code)]
fn test_ignore_union_typedef_from_decl_context_redecl() {
    let proto = ir_proto_from_cc(
        r#"
        namespace test_namespace_bindings { union MyUnion {}; }
        namespace test_namespace_bindings { typedef MyUnion MyUnion; }
    "#,
    )
    .unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();
    assert_ir_matches!(ir, quote! { Record { ... cc_name: "MyUnion" ...}});
    assert_ir_not_matches!(ir, quote! { TypeAlias { identifier: "MyUnion" ... } });
}

// TODO(b/214901011): This only worked because we didn't generate IR for the
// namespace coming from the dependency.
// #[gtest]
#[allow(dead_code)]
fn test_ignore_union_typedef_from_decl_context_redecl_from_multiple_targets() {
    let proto = ir_proto_from_cc_dependency(
        "namespace test_namespace_bindings { typedef MyUnion MyUnion; }",
        "namespace test_namespace_bindings { union MyUnion {}; }",
    )
    .unwrap();

    let ir = ir_testing::make_test_ir_dependency(&proto, None).unwrap();
    assert_ir_not_matches!(ir, quote! { TypeAlias { identifier: "MyUnion" ... } });
}

#[gtest]
fn test_record_with_unsupported_field_type() -> Result<()> {
    // Using `Self` because records with name `Self` are unsupported.
    // Any other unsupported type would also work for this test.
    let proto = ir_proto_from_cc(
        r#"
        struct Self {};
        struct StructWithUnsupportedField {
          // Doc comment for `my_field`.
          Self my_field;
        };
    "#,
    )?;

    let ir = ir_testing::make_test_ir(&proto)?;
    assert_ir_matches!(
        ir,
        quote! {
           Record {
               rs_name: "StructWithUnsupportedField",
               cc_name: "StructWithUnsupportedField",
               ...
               fields: [Field {
                  rust_identifier: Some("my_field"),
                  cpp_identifier: Some("my_field"),
                  doc_comment: Some("Doc comment for `my_field`."),
                  type_: CcType {
                      variant: Error(ErrorType {
                          error: FormattedError {
                              fmt: "No generated bindings found for '{0}'",
                              message: "Unsupported type 'Self': No generated bindings found for 'Self'",
                          },
                          blocked_by: None,
                      }), ... },
                  access: Public,
                  offset: 0,
                  size: 8,
                  unknown_attr: Ok(None),
                  is_no_unique_address: false,
                  is_bitfield: false,
                  is_inheritable: false,
                  is_mutable: false,
                  deprecated: None,
               }],
               ...
                size_align: SizeAlign {
                    size: 1,
                    alignment: 1,
                } ...
               ...
           }
        }
    );
    assert_ir_matches!(
        ir,
        quote! {
            UnsupportedItem {
                name: "Self", ...
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_record_with_unsupported_base() -> Result<()> {
    let proto = ir_proto_from_cc(
        r#"
            struct Self {
              // Having a field here avoids empty base class optimization
              // and forces `derived_field` to be at a non-zero offset.
              // See also: https://en.cppreference.com/w/cpp/language/ebo
              char nested_field;
            };

            // Using `Self` as a base class because records named `Self` are
            // unsupported. Any other unsupported base class would also work for this test.
            struct DerivedClass : public Self {
              int derived_field;
            }; "#,
    )?;

    let ir = ir_testing::make_test_ir(&proto)?;
    // Verify that `unambiguous_public_bases` are empty (instead of containing a
    // dangling `ItemId` of the `Self` (which got imported as
    // `UnsupportedItem` rather than as a `Record`).
    assert_ir_matches!(
        ir,
        quote! {
           Record {
              rs_name: "DerivedClass",
              cc_name: "DerivedClass",
              unique_name: "c:@S@DerivedClass",
              mangled_cc_name: "12DerivedClass",
              id: ItemId(...),
              owning_target: BazelLabel("//test:testing_target"),
              template_specialization: None,
              unknown_attr: None,
              doc_comment: Some(...),
              bridge_type: None, ...
              unambiguous_public_bases: [],
              fields: [Field {
                  rust_identifier: Some("derived_field"), ...
                  offset: 32, ...
              }], ...
              size_align: SizeAlign {
                  size: 8,
                  alignment: 4,
              }, ...
              is_derived_class: true,
              has_virtual_bases: false,
              override_alignment: true,
              ...
           }
        }
    );
    // Verify that Self is unsupported (this is mostly verification
    // that the test input correctly sets up the test scenario; the real
    // verification is above).
    assert_ir_matches!(
        ir,
        quote! {
           UnsupportedItem {
                name: "Self", ...
           }
        }
    );
    Ok(())
}

#[gtest]
fn test_record_with_virtual_bases() -> Result<()> {
    let proto = ir_proto_from_cc(
        r#"
            struct Base {};
            struct NonVirtualDerived : Base {};
            struct VirtualDerived : virtual Base {};
            struct IndirectlyVirtualDerived : VirtualDerived {}; "#,
    )?;

    let ir = ir_testing::make_test_ir(&proto)?;
    assert_ir_matches!(
        ir,
        quote! { Record { rs_name: "NonVirtualDerived", ... has_virtual_bases: false, ... } }
    );
    assert_ir_matches!(
        ir,
        quote! { Record { rs_name: "VirtualDerived", ... has_virtual_bases: true, ... } }
    );
    assert_ir_matches!(
        ir,
        quote! { Record { rs_name: "IndirectlyVirtualDerived", ... has_virtual_bases: true, ... } }
    );
    Ok(())
}

/// `__declspec(empty_bases)` only changes the record layout, which Crubit
/// takes from Clang.  libc++ uses it for `std::optional`, `std::variant` and
/// `std::tuple` (see `_LIBCPP_DECLSPEC_EMPTY_BASES`).
#[gtest]
fn test_record_with_empty_bases_attr() -> Result<()> {
    if !test_platform().uses_msvc_cxx_abi() {
        // `__declspec(empty_bases)` is only supported in the Microsoft C++ ABI.
        return Ok(());
    }
    let proto = ir_proto_from_cc(
        r#"
            struct Empty1 {};
            struct Empty2 {};
            struct __declspec(empty_bases) S : Empty1, Empty2 { int field; }; "#,
    )?;

    let ir = ir_testing::make_test_ir(&proto)?;
    // Without `__declspec(empty_bases)` the size would be 8, because the
    // Microsoft C++ ABI would only apply the empty base optimization to
    // `Empty1`.
    assert_ir_matches!(
        ir,
        quote! {
            Record {
                rs_name: "S", ...
                unknown_attr: None, ...
                size_align: SizeAlign { size: 4, alignment: 4, }, ...
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_do_not_import_static_member_functions_when_record_not_supported_yet() {
    // only using `Self` as an example of a record we cannot import yet.
    let proto = ir_proto_from_cc(
        "
        struct Self {
          static void StaticMemberFunction();
        };",
    )
    .unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();
    assert_ir_matches!(
        ir,
        quote! {
          top_level_items: [
            ...
            (
                BazelLabel("//test:testing_target"),
                [UnsupportedItem(UnsupportedItem { name: "Self" ... })]
                ...
            ),
            ...
          ]
        }
    );
}

#[gtest]
fn test_do_not_import_nonstatic_member_functions_when_record_not_supported_yet() {
    // only using `Self` as an example of a record we cannot import yet.
    let proto = ir_proto_from_cc(
        "
        struct Self {
          void NonStaticMemberFunction();
        };",
    )
    .unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();
    assert_ir_matches!(
        ir,
        quote! {
          top_level_items: [
            ...
            (
                BazelLabel("//test:testing_target"),
                [UnsupportedItem(UnsupportedItem { name: "Self" ... })]
                ...
            ),
            ...
          ]
        }
    );
}

#[gtest]
fn test_dont_import_injected_class_name() {
    let proto = ir_proto_from_cc("struct SomeStruct {};").unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();
    let names = ir.records().map(|r| r.rs_name().as_str()).filter(|n| n.contains("SomeStruct"));
    // we support nested structs, so we should not emit record for injected class name
    expect_eq!(names.count(), 1);
}

#[gtest]
fn test_integer_typedef_usage() -> Result<()> {
    // This is a regression test. We used to incorrectly desugar typedefs of
    // builtin types and treat them as if they were the underlying builtin type.
    // As a result, this test would produce a binding for f(MyTypedef) with a
    // parameter of type `int` instead of `MyTypedef`. This test therefore
    // checks that the type has a `decl_id` but doesn't have a `name`. More
    // specific checks are done in the code generation tests.
    let proto = ir_proto_from_cc(
        r#"
            typedef int MyTypedef;
            void f(MyTypedef my_typedef);
        "#,
    )?;

    let ir = ir_testing::make_test_ir(&proto)?;
    assert_ir_matches!(
        ir,
        quote! { Func {
         cc_name: "f",
         rs_name: "f", ...
         params: [
           FuncParam {
            type_: CcType { variant: Decl{...}, ... },
            identifier: "my_typedef",
            ...
            unknown_attr: None,
           }], ...
        } }
    );

    Ok(())
}

#[gtest]
fn test_struct() {
    let proto =
        ir_proto_from_cc("struct SomeStruct { int first_field; int second_field; };").unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();
    assert_ir_matches!(
        ir,
        quote! {
            Record {
                rs_name: "SomeStruct" ...
                cc_name: "SomeStruct" ...
                mangled_cc_name: "10SomeStruct" ...
                fields: [
                    Field {
                        rust_identifier: Some("first_field"), ...
                        type_: CcType { variant: Primitive(Int), ... }, ...
                        offset: 0, ...
                        size: 32, ...
                        is_bitfield: false, ...
                    },
                    Field {
                        rust_identifier: Some("second_field"), ...
                        type_: CcType { variant: Primitive(Int), ... }, ...
                        offset: 32, ...
                        size: 32, ...
                        is_bitfield: false, ...
                    },
                ], ...
                size_align: SizeAlign {
                  size: 8,
                  alignment: 4,
                }, ...
                record_type: Struct, ...
            }
        }
    );
}

/// `mangled_cc_name` is used to build Rust and C++ identifiers (e.g. thunk
/// names and template instantiation names) and to provide `#[cfi_encoding]`.
/// All of these require an *Itanium*-mangled name, on all target platforms.
/// Crubit therefore must not use the Microsoft mangling scheme, even when
/// targeting an MSVC-ABI platform such as `x86_64-pc-windows-msvc` (where
/// `rs_bindings_from_cc` used to abort - see b/561578105).
#[gtest]
fn test_mangled_cc_name_does_not_depend_on_target_cxx_abi() -> Result<()> {
    const HEADER: &str = "struct SomeStruct {}; enum SomeEnum { kSomeEnumerator };";
    for platform in
        [multiplatform_testing::Platform::X86Linux, multiplatform_testing::Platform::X86Windows]
    {
        let proto = ir_testing::ir_proto_from_cc(platform, HEADER)?;
        let ir = ir_testing::make_test_ir(&proto)?;
        expect_eq!(retrieve_record(&ir, "SomeStruct").mangled_cc_name(), "10SomeStruct");
        expect_eq!(ir.enums().map(|e| e.mangled_cc_name()).collect::<Vec<_>>(), vec!["8SomeEnum"]);
    }
    Ok(())
}

/// A record is "Rust-movable" when Rust may move it with `memcpy`, without
/// running the C++ destructor on the old location.  `is_rust_movable` carries
/// this property, and it decides whether a record is `Unpin`, whether it
/// derives `Copy`, whether it is `cxx::kind::Trivial`, and whether it is
/// passed as `&mut T` rather than `Pin<&mut T>`.
///
/// Crubit clients such as Chromium build the same Rust code for several target
/// platforms, so this property must not depend on the target.  The rows below
/// where the two expectations differ document where Crubit does not meet that
/// goal yet - see b/564616479.
#[gtest]
fn test_is_rust_movable_across_target_platforms() -> Result<()> {
    struct TestCase {
        record_name: &'static str,
        input_cpp: &'static str,
        expected_rust_movable_on_linux: bool,
        expected_rust_movable_on_windows: bool,
    }
    const CASES: &[TestCase] = &[
        TestCase {
            record_name: "Trivial",
            input_cpp: "struct Trivial { char c; };",
            expected_rust_movable_on_linux: true,
            expected_rust_movable_on_windows: true,
        },
        TestCase {
            record_name: "AnnotatedLeaf",
            input_cpp: "struct [[clang::annotate(\"crubit_unsafe_bitwise_relocatable\")]] AnnotatedLeaf { AnnotatedLeaf() = default; AnnotatedLeaf(const AnnotatedLeaf&) = delete; AnnotatedLeaf(AnnotatedLeaf&&) = delete; ~AnnotatedLeaf() {} int* p; };",
            expected_rust_movable_on_linux: true,
            expected_rust_movable_on_windows: true,
        },
        TestCase {
            record_name: "StructWithAnnotatedField",
            input_cpp: "struct [[clang::annotate(\"crubit_unsafe_bitwise_relocatable\")]] AnnotatedLeaf { AnnotatedLeaf() = default; AnnotatedLeaf(const AnnotatedLeaf&) = delete; AnnotatedLeaf(AnnotatedLeaf&&) = delete; ~AnnotatedLeaf() {} int* p; }; struct StructWithAnnotatedField { AnnotatedLeaf f; };",
            expected_rust_movable_on_linux: true,
            expected_rust_movable_on_windows: true,
        },
        TestCase {
            record_name: "NestedStruct",
            input_cpp: "struct [[clang::annotate(\"crubit_unsafe_bitwise_relocatable\")]] AnnotatedLeaf { AnnotatedLeaf() = default; AnnotatedLeaf(const AnnotatedLeaf&) = delete; AnnotatedLeaf(AnnotatedLeaf&&) = delete; ~AnnotatedLeaf() {} int* p; }; struct NestedStruct { struct Inner { AnnotatedLeaf f; } i; };",
            expected_rust_movable_on_linux: true,
            expected_rust_movable_on_windows: true,
        },
        TestCase {
            record_name: "ArrayField",
            input_cpp: "struct [[clang::annotate(\"crubit_unsafe_bitwise_relocatable\")]] AnnotatedLeaf { AnnotatedLeaf() = default; AnnotatedLeaf(const AnnotatedLeaf&) = delete; AnnotatedLeaf(AnnotatedLeaf&&) = delete; ~AnnotatedLeaf() {} int* p; }; struct ArrayField { AnnotatedLeaf f[3]; };",
            expected_rust_movable_on_linux: true,
            expected_rust_movable_on_windows: true,
        },
        TestCase {
            record_name: "ExplicitDefaultedMoveWithAnnotatedField",
            input_cpp: "struct [[clang::annotate(\"crubit_unsafe_bitwise_relocatable\")]] AnnotatedLeaf { AnnotatedLeaf() = default; AnnotatedLeaf(const AnnotatedLeaf&) = delete; AnnotatedLeaf(AnnotatedLeaf&&) = delete; ~AnnotatedLeaf() {} int* p; }; struct ExplicitDefaultedMoveWithAnnotatedField { ExplicitDefaultedMoveWithAnnotatedField(ExplicitDefaultedMoveWithAnnotatedField&&) = default; AnnotatedLeaf f; };",
            expected_rust_movable_on_linux: true,
            expected_rust_movable_on_windows: true,
        },
        TestCase {
            record_name: "MoveOnlyWithAnnotatedField",
            input_cpp: "struct [[clang::annotate(\"crubit_unsafe_bitwise_relocatable\")]] AnnotatedLeaf { AnnotatedLeaf() = default; AnnotatedLeaf(const AnnotatedLeaf&) = delete; AnnotatedLeaf(AnnotatedLeaf&&) = delete; ~AnnotatedLeaf() {} int* p; }; struct MoveOnlyWithAnnotatedField { MoveOnlyWithAnnotatedField(MoveOnlyWithAnnotatedField&&) = default; MoveOnlyWithAnnotatedField(const MoveOnlyWithAnnotatedField&) = delete; AnnotatedLeaf f; };",
            expected_rust_movable_on_linux: true,
            expected_rust_movable_on_windows: true,
        },
        TestCase {
            record_name: "AnonUnionWithAnnotatedField",
            input_cpp: "struct [[clang::annotate(\"crubit_unsafe_bitwise_relocatable\")]] AnnotatedLeaf { AnnotatedLeaf() = default; AnnotatedLeaf(const AnnotatedLeaf&) = delete; AnnotatedLeaf(AnnotatedLeaf&&) = delete; ~AnnotatedLeaf() {} int* p; }; struct [[clang::annotate(\"crubit_unsafe_bitwise_relocatable_if_eligible\")]] AnonUnionWithAnnotatedField { union { char none_; AnnotatedLeaf f; }; ~AnonUnionWithAnnotatedField() {} };",
            expected_rust_movable_on_linux: true,
            expected_rust_movable_on_windows: true,
        },
        TestCase {
            record_name: "UserProvidedMoveWithAnnotatedField",
            input_cpp: "struct [[clang::annotate(\"crubit_unsafe_bitwise_relocatable\")]] AnnotatedLeaf { AnnotatedLeaf() = default; AnnotatedLeaf(const AnnotatedLeaf&) = delete; AnnotatedLeaf(AnnotatedLeaf&&) = delete; ~AnnotatedLeaf() {} int* p; }; struct UserProvidedMoveWithAnnotatedField { UserProvidedMoveWithAnnotatedField(UserProvidedMoveWithAnnotatedField&&) {} AnnotatedLeaf f; };",
            expected_rust_movable_on_linux: false,
            expected_rust_movable_on_windows: false,
        },
        TestCase {
            record_name: "DeletedMoveInts",
            input_cpp: "struct DeletedMoveInts { DeletedMoveInts(DeletedMoveInts&&) = delete; int i; };",
            expected_rust_movable_on_linux: false,
            expected_rust_movable_on_windows: false,
        },
        TestCase {
            record_name: "DeletedMoveAssignInts",
            input_cpp: "struct DeletedMoveAssignInts { DeletedMoveAssignInts& operator=(DeletedMoveAssignInts&&) = delete; int i; };",
            expected_rust_movable_on_linux: false,
            expected_rust_movable_on_windows: false,
        },
        TestCase {
            record_name: "NonTrivialField",
            input_cpp: "struct [[clang::annotate(\"crubit_unsafe_bitwise_relocatable\")]] AnnotatedLeaf { AnnotatedLeaf() = default; AnnotatedLeaf(const AnnotatedLeaf&) = delete; AnnotatedLeaf(AnnotatedLeaf&&) = delete; ~AnnotatedLeaf() {} int* p; }; struct NonTrivial { NonTrivial(NonTrivial&&) {} }; struct NonTrivialField { AnnotatedLeaf a; NonTrivial f; };",
            expected_rust_movable_on_linux: false,
            expected_rust_movable_on_windows: false,
        },
        TestCase {
            record_name: "HolderWithDeletedDtor",
            input_cpp: "struct [[clang::annotate(\"crubit_unsafe_bitwise_relocatable\")]] AnnotatedLeaf { AnnotatedLeaf() = default; AnnotatedLeaf(const AnnotatedLeaf&) = delete; AnnotatedLeaf(AnnotatedLeaf&&) = delete; ~AnnotatedLeaf() {} int* p; }; struct HolderWithDeletedDtor { ~HolderWithDeletedDtor() = delete; AnnotatedLeaf f; };",
            expected_rust_movable_on_linux: false,
            expected_rust_movable_on_windows: false,
        },
        // Crubit does not analyze destructor bodies, and a destructor may
        // observe `this`, so a non-trivial destructor forces the conservative
        // answer.
        TestCase {
            record_name: "SmallWithNontrivialDtor",
            input_cpp: "struct SmallWithNontrivialDtor { char c; ~SmallWithNontrivialDtor(); };",
            expected_rust_movable_on_linux: false,
            expected_rust_movable_on_windows: false,
        },
        // `[[clang::trivial_abi]]` is how the author opts back in - on every
        // target platform.
        TestCase {
            record_name: "SmallWithTrivialAbiAttr",
            input_cpp: "struct [[clang::trivial_abi]] SmallWithTrivialAbiAttr { \
                          char c; ~SmallWithTrivialAbiAttr(); };",
            expected_rust_movable_on_linux: true,
            expected_rust_movable_on_windows: true,
        },
        // A non-trivial move constructor also forces the conservative answer.
        TestCase {
            record_name: "TrivialCopyNontrivialMove",
            input_cpp: "struct TrivialCopyNontrivialMove { \
                          TrivialCopyNontrivialMove(const TrivialCopyNontrivialMove&) = default; \
                          TrivialCopyNontrivialMove(TrivialCopyNontrivialMove&&) {} int i; };",
            expected_rust_movable_on_linux: false,
            expected_rust_movable_on_windows: false,
        },
        // A move-only class is movable by `memcpy` when its move constructor
        // is trivial.
        TestCase {
            record_name: "MoveOnly",
            input_cpp: "struct MoveOnly { MoveOnly(MoveOnly&&) = default; \
                          MoveOnly(const MoveOnly&) = delete; int i; };",
            expected_rust_movable_on_linux: true,
            expected_rust_movable_on_windows: true,
        },
        // A class that can be neither copied nor moved is usually
        // address-sensitive by design, even when it is trivially destructible.
        TestCase {
            record_name: "NeitherCopyableNorMovable",
            input_cpp: "struct NeitherCopyableNorMovable { \
                          NeitherCopyableNorMovable(const NeitherCopyableNorMovable&) = delete; \
                          NeitherCopyableNorMovable(NeitherCopyableNorMovable&&) = delete; \
                          int i; };",
            expected_rust_movable_on_linux: false,
            expected_rust_movable_on_windows: false,
        },
        // Union members are checked like struct fields: this union is not
        // Rust-movable because `nontrivial_dtor_member` has a user-provided
        // destructor.
        TestCase {
            record_name: "UnionWithDeletedDtor",
            input_cpp: "struct SmallWithNontrivialDtor { char c; ~SmallWithNontrivialDtor(); }; \
                        union UnionWithDeletedDtor { \
                          int trivial_member; SmallWithNontrivialDtor nontrivial_dtor_member; };",
            expected_rust_movable_on_linux: false,
            expected_rust_movable_on_windows: false,
        },
        // Same idea for a deleted copy constructor: `MoveOnlyWrapper` is
        // movable by `memcpy` even though the copy constructor it would
        // inherit from its field is non-trivial.
        TestCase {
            record_name: "MoveOnlyWrapper",
            input_cpp: "struct NontrivialCopyButTrivialMove { \
                          NontrivialCopyButTrivialMove(const NontrivialCopyButTrivialMove&); \
                          NontrivialCopyButTrivialMove(NontrivialCopyButTrivialMove&&) = default; \
                        }; \
                        struct MoveOnlyWrapper { \
                          MoveOnlyWrapper(const MoveOnlyWrapper&) = delete; \
                          MoveOnlyWrapper(MoveOnlyWrapper&&) = default; \
                          NontrivialCopyButTrivialMove field; };",
            expected_rust_movable_on_linux: true,
            expected_rust_movable_on_windows: true,
        },
        TestCase {
            record_name: "NontrivialCopyButTrivialMove",
            input_cpp: "struct NontrivialCopyButTrivialMove { \
                          NontrivialCopyButTrivialMove(const NontrivialCopyButTrivialMove&); \
                          NontrivialCopyButTrivialMove(NontrivialCopyButTrivialMove&&) = default; \
                        };",
            expected_rust_movable_on_linux: true,
            expected_rust_movable_on_windows: true,
        },
        // Only the constructor selected for an xvalue matters - here the
        // defaulted `const&` copy constructor - so it is Rust-movable.
        TestCase {
            record_name: "OverloadedCopyCtor",
            input_cpp: "struct OverloadedCopyCtor { \
                          OverloadedCopyCtor(const OverloadedCopyCtor&) = default; \
                          OverloadedCopyCtor(OverloadedCopyCtor&); };",
            expected_rust_movable_on_linux: true,
            expected_rust_movable_on_windows: true,
        },
        // TODO(b/564616479): Clang drops `[[clang::trivial_abi]]` when a field
        // cannot be passed in registers on the target ABI, so the attribute
        // itself is target-dependent.  Crubit cannot fix this on its own.
        TestCase {
            record_name: "TrivialAbiWithMoveOnlyField",
            input_cpp: "struct [[clang::trivial_abi]] MoveOnly { \
                          MoveOnly(MoveOnly&&) = default; \
                          MoveOnly(const MoveOnly&) = delete; int i; }; \
                        struct [[clang::trivial_abi]] TrivialAbiWithMoveOnlyField { \
                          TrivialAbiWithMoveOnlyField(TrivialAbiWithMoveOnlyField&&) = default; \
                          ~TrivialAbiWithMoveOnlyField(); MoveOnly field; };",
            expected_rust_movable_on_linux: true,
            expected_rust_movable_on_windows: false,
        },
    ];
    for case in CASES {
        for (platform, expected) in [
            (multiplatform_testing::Platform::X86Linux, case.expected_rust_movable_on_linux),
            (multiplatform_testing::Platform::X86Windows, case.expected_rust_movable_on_windows),
        ] {
            let proto = ir_testing::ir_proto_from_cc(platform, case.input_cpp)?;
            let ir = ir_testing::make_test_ir(&proto)?;
            let record = retrieve_record(&ir, case.record_name);
            expect_eq!(
                record.is_rust_movable(),
                expected,
                "{}, platform = {platform:?}",
                case.record_name
            );
        }
    }
    Ok(())
}

#[gtest]
fn test_class() {
    // This test verifies that `record_type` correectly captures whether the C++
    // RecordDecl was for a `struct` VS for a `class`.
    let proto = ir_proto_from_cc("class SomeClass { int field; };").unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();
    assert_ir_matches!(
        ir,
        quote! {
            Record {
                rs_name: "SomeClass" ...
                cc_name: "SomeClass" ...
                record_type: Class, ...
            }
        }
    );
}

#[gtest]
fn test_struct_forward_declaration() {
    let proto = ir_proto_from_cc("struct Struct;").unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();
    expect_false!(ir.records().any(|r| r.rs_name().as_str() == "Struct"));
}

#[gtest]
fn test_struct_forward_declaration_in_namespace() -> Result<()> {
    let proto = ir_proto_from_cc(
        r#"
        namespace MyNamespace {
        struct FwdDeclared;
        }
        "#,
    )?;

    let ir = ir_testing::make_test_ir(&proto)?;

    assert_eq!(1, ir.namespaces().count());
    let ns = ir.namespaces().next().unwrap();
    assert_eq!("MyNamespace", ns.rs_name().as_str());
    assert_eq!(1, ns.children().len());

    let ns_id = ns.id();
    let child_id = ns.children()[0].id();
    assert_ir_matches!(
        ir,
        quote! {
          top_level_items: [
            ...
            (
                BazelLabel("//test:testing_target"),
                [Namespace(Namespace {
                    cc_name: "MyNamespace",
                    rs_name: "MyNamespace" ...
                    id: ItemId(#ns_id) ...
                    enclosing_item_id: None ...
                    children: [IncompleteRecord(IncompleteRecord {
                        cc_name: "FwdDeclared" ...
                        rs_name: "FwdDeclared" ...
                        id: ItemId(#child_id) ...
                        enclosing_item_id: Some(ItemId(#ns_id)) ...
                    })],
                })],
            ),
            ...
          ]
        }
    );

    Ok(())
}

#[gtest]
fn test_elaborated_type_specifier_in_class_in_namespace() -> Result<()> {
    let proto = ir_proto_from_cc(
        r#"
        namespace MyNamespace {
        class Holder {
         public:
          typedef const struct Fwd* FwdPtr;
        };
        }
        "#,
    )?;

    let ir = ir_testing::make_test_ir(&proto)?;
    let ns = ir.namespaces().next().unwrap();
    let holder = retrieve_record(&ir, "Holder");
    expect_true!(
        !holder
            .children()
            .iter()
            .any(|c| matches!(c, Item::IncompleteRecord(r) if r.cc_name().as_str() == "Fwd")),
        "Fwd must not be a child of Holder"
    );
    let fwd = ns
        .children()
        .iter()
        .find_map(|c| match c {
            Item::IncompleteRecord(r) if r.cc_name().as_str() == "Fwd" => Some(r),
            _ => None,
        })
        .expect("Fwd must be a child of MyNamespace");
    expect_eq!(fwd.enclosing_item_id(), Some(ns.id()));
    Ok(())
}

#[gtest]
fn test_elaborated_type_specifier_in_class_at_global_scope() -> Result<()> {
    let proto = ir_proto_from_cc(
        r#"
        class Holder {
         public:
          typedef const struct GlobalFwd* FwdPtr;
        };
        "#,
    )?;

    let ir = ir_testing::make_test_ir(&proto)?;
    let holder = retrieve_record(&ir, "Holder");
    expect_true!(
        !holder
            .children()
            .iter()
            .any(|c| matches!(c, Item::IncompleteRecord(r) if r.cc_name().as_str() == "GlobalFwd")),
        "GlobalFwd must not be a child of Holder"
    );
    let fwd = ir
        .top_level_items()
        .iter()
        .find_map(|item| match item {
            Item::IncompleteRecord(r) if r.cc_name().as_str() == "GlobalFwd" => Some(r),
            _ => None,
        })
        .expect("GlobalFwd must be a top-level item");
    expect_eq!(fwd.enclosing_item_id(), None);
    Ok(())
}

#[gtest]
fn test_union() {
    let proto =
        ir_proto_from_cc("union SomeUnion { int first_field; int second_field; };").unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();
    assert_ir_matches!(
        ir,
        quote! {
            Record {
                rs_name: "SomeUnion" ...
                cc_name: "SomeUnion" ...
                fields: [
                    Field {
                        rust_identifier: Some("first_field"), ...
                        type_: CcType { variant: Primitive(Int), ... }, ...
                        offset: 0, ...
                        size: 32, ...
                        is_bitfield: false, ...
                    },
                    Field {
                        rust_identifier: Some("second_field"), ...
                        type_: CcType { variant: Primitive(Int), ... }, ...
                        offset: 0, ...
                        size: 32, ...
                        is_bitfield: false, ...
                    },
                ], ...
                size_align: SizeAlign {
                    size: 4,
                    alignment: 4,
                }, ...
                record_type: Union, ...
            }
        }
    );
}

#[gtest]
fn test_union_with_data_members_with_different_sizes() {
    let proto = ir_proto_from_cc(
        r#"
    union MyUnion {
      char first_field[56];
      int second_field;
    };
  "#,
    )
    .unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();
    assert_ir_matches!(
        ir,
        quote! {
              Record { ...
                rs_name: "MyUnion"...
                fields: [
                  Field {
                    rust_identifier: Some("first_field") ...
                    offset: 0 ...
                    size: 448 ...
                  },
                  Field {
                    rust_identifier: Some("second_field") ...
                    offset: 0 ...
                    size: 32 ...
                  } ...
                ] ...
              }
        }
    );
}

#[gtest]
fn test_member_function_params() {
    let proto = ir_proto_from_cc(
        r#"
            struct Struct {
                void Foo(int x, int y);
            };
        "#,
    )
    .unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();
    let foo_func = ir.functions().find(|f| *f.rs_name() == "Foo").unwrap();
    let param_names: Vec<_> = foo_func.params().iter().map(|p| p.identifier().as_str()).collect();
    expect_eq!(param_names, vec!["__this", "x", "y"]);
}

fn assert_member_function_with_predicate_has_instance_method_metadata<F: FnMut(&Func) -> bool>(
    ir: &IR,
    record_name: &str,
    mut func_predicate: F,
    expected_metadata: ir::InstanceMethodMetadata,
) {
    let record =
        ir.records().find(|r| r.rs_name().as_str() == record_name).expect("Struct not found");
    let function = ir.functions().find(|f| func_predicate(f)).expect("Function not found");
    expect_eq!(function.enclosing_item_id(), Some(record.id()));
    expect_eq!(function.instance_method_metadata(), Some(expected_metadata));
}

fn assert_member_function_has_instance_method_metadata(
    name: &str,
    definition: &str,
    expected_metadata: ir::InstanceMethodMetadata,
) {
    let mut file = String::new();
    file += "struct Struct {\n  ";
    file += definition;
    file += "\n};";
    let proto = ir_proto_from_cc(&file).unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();

    assert_member_function_with_predicate_has_instance_method_metadata(
        &ir,
        "Struct",
        |f| *f.rs_name() == name,
        expected_metadata,
    );
}

#[gtest]
fn test_member_function_static() {
    let proto = ir_proto_from_cc("struct Struct {\n  static void Function();\n};").unwrap();
    let ir = ir_testing::make_test_ir(&proto).unwrap();
    let function = ir.functions().find(|f| *f.rs_name() == "Function").expect("Function not found");
    expect_eq!(function.instance_method_metadata(), None);
}

#[gtest]
fn test_member_function() {
    assert_member_function_has_instance_method_metadata(
        "Function",
        "void Function();",
        ir::InstanceMethodMetadata::new(ir::ReferenceQualification::Unqualified, false, false),
    );
}

#[gtest]
fn test_member_function_const() {
    assert_member_function_has_instance_method_metadata(
        "Function",
        "void Function() const;",
        ir::InstanceMethodMetadata::new(ir::ReferenceQualification::Unqualified, true, false),
    );
}

#[gtest]
fn test_member_function_virtual() {
    assert_member_function_has_instance_method_metadata(
        "Function",
        "virtual void Function();",
        ir::InstanceMethodMetadata::new(ir::ReferenceQualification::Unqualified, false, true),
    );
}

#[gtest]
fn test_member_function_lvalue() {
    assert_member_function_has_instance_method_metadata(
        "Function",
        "void Function() &;",
        ir::InstanceMethodMetadata::new(ir::ReferenceQualification::LValue, false, false),
    );
}

#[gtest]
fn test_member_function_rvalue() {
    assert_member_function_has_instance_method_metadata(
        "Function",
        "void Function() &&;",
        ir::InstanceMethodMetadata::new(ir::ReferenceQualification::RValue, false, false),
    );
}

#[gtest]
fn test_member_function_rvalue_ref_qualified_this_param_type() {
    let proto = ir_proto_from_assumed_lifetimes_cc(
        r#"
            struct StructWithRvalueRefQualifiedMethod final {
                void rvalue_ref_qualified_method() &&;
                void rvalue_ref_const_qualified_method() const &&;
            };
        "#,
    )
    .unwrap();

    let ir = ir_testing::make_test_ir_dependency(&proto, Some("assume_lifetimes")).unwrap();

    let rvalue_ref_method =
        ir.functions().find(|f| *f.rs_name() == "rvalue_ref_qualified_method").unwrap();
    let this_param = &rvalue_ref_method.params()[0].type_().variant().as_pointer().unwrap();
    assert_eq!(this_param.kind(), PointerTypeKind::RValueRef);
    assert!(!this_param.pointee_type().is_const());

    let rvalue_ref_const_method =
        ir.functions().find(|f| *f.rs_name() == "rvalue_ref_const_qualified_method").unwrap();
    let const_this_param =
        rvalue_ref_const_method.params()[0].type_().variant().as_pointer().unwrap();
    expect_eq!(const_this_param.kind(), PointerTypeKind::RValueRef);
    expect_true!(const_this_param.pointee_type().is_const());
}

#[gtest]
fn test_member_function_explicit_constructor() {
    let proto = ir_proto_from_cc(
        r#"
        struct SomeStruct {
          explicit SomeStruct(int i);
          SomeStruct() = delete;
          SomeStruct(const SomeStruct&) = delete;
        }; "#,
    )
    .unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();
    assert_member_function_with_predicate_has_instance_method_metadata(
        &ir,
        "SomeStruct",
        |f| *f.rs_name() == UnqualifiedIdentifier::Constructor,
        ir::InstanceMethodMetadata::new(ir::ReferenceQualification::Unqualified, false, false),
    );
}

#[gtest]
fn test_member_function_constructor() {
    for explicit_prefix in ["", "explicit"] {
        let proto = ir_proto_from_cc(&format!(
            r#"
                struct SomeStruct {{
                  {explicit_prefix} SomeStruct(int i);
                }}; "#
        ))
        .unwrap();

        let ir = ir_testing::make_test_ir(&proto).unwrap();
        assert_member_function_with_predicate_has_instance_method_metadata(
            &ir,
            "SomeStruct",
            |f| *f.rs_name() == UnqualifiedIdentifier::Constructor,
            ir::InstanceMethodMetadata::new(ir::ReferenceQualification::Unqualified, false, false),
        );
    }
}

fn get_func_names(proto: &ir_generated::IR) -> Vec<ir::UnqualifiedIdentifier> {
    let ir = ir_testing::make_test_ir(proto).unwrap();
    ir.functions().map(|f| f.rs_name().clone()).collect()
}

#[gtest]
fn test_identifier_function_name() {
    let proto = ir_proto_from_cc("void Function();").unwrap();
    let func_names = get_func_names(&proto);
    assert_eq!(func_names.len(), 1);
    expect_eq!(func_names[0], "Function");
}

#[gtest]
fn test_constructor_function_name() {
    let proto = ir_proto_from_cc("struct Struct {Struct();};").unwrap();
    expect_true!(get_func_names(&proto).contains(&ir::UnqualifiedIdentifier::Constructor));
}

#[gtest]
fn test_destructor_function_name() {
    let proto = ir_proto_from_cc("struct Struct {~Struct();};").unwrap();
    expect_true!(get_func_names(&proto).contains(&ir::UnqualifiedIdentifier::Destructor));
}

#[gtest]
fn test_unsupported_items_are_emitted() -> Result<()> {
    let proto = ir_proto_from_cc("struct Self {};")?;

    let ir = ir_testing::make_test_ir(&proto)?;
    assert_strings_contain(
        ir.unsupported_items().map(|i| i.name()).collect_vec().as_slice(),
        "Self",
    );
    Ok(())
}

#[gtest]
fn test_unsupported_items_from_dependency_are_not_emitted() -> Result<()> {
    let proto = ir_proto_from_cc_dependency(
        "struct MyOtherStruct { ImportantLibaryTypeThatsUnsupported my_field; };",
        "struct __attribute__((packed)) alignas(4) ImportantLibaryTypeThatsUnsupported {};",
    )?;

    let ir = ir_testing::make_test_ir_dependency(&proto, None)?;
    let names = ir.unsupported_items().map(|i| i.name()).collect_vec();
    assert_strings_dont_contain(names.as_slice(), "ImportantLibaryTypeThatsUnsupported");
    Ok(())
}

#[gtest]
fn test_user_of_unsupported_type_is_unsupported() -> Result<()> {
    let proto = ir_proto_from_cc(
        r#"struct Self {};
           void f(Self n);
        "#,
    )?;

    let ir = ir_testing::make_test_ir(&proto)?;
    assert_ir_matches!(
        ir,
        quote! {
            UnsupportedItem {
                name: "Self",
                ...
                kind: Struct,
                ...
            }
        }
    );
    assert_ir_matches!(
        ir,
        quote! {
            Func {
                cc_name: "f",
                ...
            }
        }
    );
    Ok(())
}

fn assert_strings_contain(strings: &[&str], expected_string: &str) {
    expect_true!(
        strings.contains(&expected_string),
        "Value '{}' was unexpectedly missing from {:?}",
        expected_string,
        strings
    );
}

fn assert_strings_dont_contain(strings: &[&str], unexpected_pattern: &str) {
    expect_true!(
        strings.iter().all(|s| !s.contains(unexpected_pattern)),
        "Pattern {:?} was unexpectedly found in {:?}",
        unexpected_pattern,
        strings
    );
}

#[gtest]
fn test_elided_lifetimes() {
    let proto = ir_proto_from_cc(
        r#"#pragma clang lifetime_elision
        struct S {
          int& f(int& i);
        };"#,
    )
    .unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();
    let func = retrieve_func(&ir, "f");
    let lifetime_params = func.lifetime_params();
    assert_eq!(lifetime_params.iter().map(|p| p.name()).collect_vec(), vec!["a", "b"]);
    let a_id = lifetime_params[0].id();
    let b_id = lifetime_params[1].id();
    assert_eq!(func.return_type().variant().as_pointer().unwrap().lifetime().unwrap(), a_id);

    assert_eq!(func.params()[0].identifier(), "__this");
    let ptr = &func.params()[0].type_().variant().as_pointer().unwrap();
    assert!(!ptr.pointee_type().is_const());
    assert_eq!(ptr.lifetime().unwrap(), a_id);

    assert_eq!(func.params()[1].identifier(), "i");
    let ptr = &func.params()[1].type_().variant().as_pointer().unwrap();
    assert!(!ptr.pointee_type().is_const());
    expect_eq!(ptr.lifetime().unwrap(), b_id);
}

fn verify_elided_lifetimes_in_default_constructor(ir: &IR) {
    let r = ir.records().next().expect("IR should contain `struct S`");
    assert_eq!(r.rs_name().as_str(), "S");
    assert!(r.is_rust_movable());

    let f = ir
        .functions()
        .find(|f| {
            matches!(f.rs_name(), UnqualifiedIdentifier::Constructor) && f.params().len() == 1
        })
        .expect("IR should contain the default constructor");
    assert_eq!(f.lifetime_params().len(), 1);

    let p = f.params().first().expect("IR should contain `__this` parameter");
    assert_eq!(p.identifier(), "__this");

    let p_ptr = p.type_().variant().as_pointer().unwrap();
    expect_eq!(p_ptr.lifetime().unwrap(), f.lifetime_params()[0].id());
    expect_false!(p_ptr.pointee_type().is_const());
}

#[gtest]
fn test_operator_names() {
    let proto = ir_proto_from_cc(
        r#"
        // `__SIZE_TYPE__` is a macro defined by Clang (and GCC) with
        // target-specific definitions:
        //
        // * x86_64-pc-windows-msvc (LLP64): unsigned long long
        // * x86_64-unknown-linux-gnu (LP64): unsigned long
        //
        // TOOD(b/208377928): Use #include <stddef.h> instead of declaring `size_t` ourselves...
        using size_t = __SIZE_TYPE__;

        struct SomeStruct {
          // There is an implicit/default `oparator=` hidden here as well.
          void* operator new(size_t size);
          void* operator new[](size_t size);
          bool operator==(const SomeStruct& other) const;
        };"#,
    )
    .unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();
    let operator_names: HashSet<&str> = ir
        .functions()
        .filter_map(|f| {
            // Only SomeStruct member functions (excluding stddef.h stuff).
            let Some(Item::Record(r)) = ir.get_decl(f.enclosing_item_id()?) else {
                return None;
            };
            if r.rs_name().as_str() != "SomeStruct" {
                return None;
            }

            match f.rs_name() {
                UnqualifiedIdentifier::Operator(op) => Some(op.name()),
                _ => None,
            }
        })
        .collect();
    expect_true!(operator_names.contains("="));
    expect_true!(operator_names.contains("new"));
    expect_true!(operator_names.contains("new[]"));
    expect_true!(operator_names.contains("=="));
}

#[gtest]
fn test_elided_lifetimes_in_default_constructor_with_implicit_default() {
    let proto = ir_proto_from_cc(
        r#"#pragma clang lifetime_elision
        struct S {
          int i;
        };"#,
    )
    .unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();
    verify_elided_lifetimes_in_default_constructor(&ir);
}

#[gtest]
fn test_elided_lifetimes_in_default_constructor_with_explicit_default() {
    let proto = ir_proto_from_cc(
        r#"#pragma clang lifetime_elision
        struct S {
          S() = default;
          int i;
        };"#,
    )
    .unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();
    verify_elided_lifetimes_in_default_constructor(&ir);
}

#[gtest]
fn test_no_aligned_attr() {
    let proto = ir_proto_from_cc("struct SomeStruct {};").unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();

    assert_ir_matches! {ir, quote! {
      Record {
        ... rs_name: "SomeStruct" ...
        ... size_align: SizeAlign {
            size: 1,
            alignment: 1,
        } ...
        ... override_alignment: false ...
      }}
    };
}

#[gtest]
fn test_aligned_attr() {
    let proto = ir_proto_from_cc("struct SomeStruct {} __attribute__((aligned(64)));").unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();
    assert_ir_matches! {ir, quote! {
      Record {
        ... rs_name: "SomeStruct" ...
        ... size_align: SizeAlign {
            size: 64,
            alignment: 64,
        } ...
        ... override_alignment: true ...
      }}
    };
}

#[gtest]
fn test_std_string_view() {
    let proto = ir_proto_from_cc(
        r#"
      namespace std {
      template<typename T> struct char_traits {};
      template<typename T, typename Traits = char_traits<T>> struct basic_string_view {};
      using string_view = basic_string_view<char>;
      }
      "#,
    )
    .unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();
    assert_ir_matches! {ir, quote! {
      ...
      Record {
        ... cc_name: "std::basic_string_view<char, struct std::char_traits<char>>" ...
        ... template_specialization: Some(TemplateSpecialization {
          ... kind: StdStringView ...
          ...
        }) ...
      }
      ...
    }
    };
}

#[gtest]
fn test_record_with_pointer_attribute() {
    let proto = ir_proto_from_cc(
        r#"
      class [[gsl::Pointer(int)]] Struct {};
      "#,
    )
    .unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();
    assert_ir_matches! {ir, quote! {
      Record {
        ... rs_name: "Struct" ...
        ... unknown_attr: None ...
      }
    }
    };
}

#[gtest]
fn test_record_with_owner_attribute() {
    let proto = ir_proto_from_cc(
        r#"
      class [[gsl::Owner(int)]] Struct {};
      "#,
    )
    .unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();
    assert_ir_matches! {ir, quote! {
      Record {
        ... rs_name: "Struct" ...
        ... unknown_attr: None ...
      }
    }
    };
}

#[gtest]
fn test_c_style_struct_with_typedef_and_aligned_attr() {
    let proto =
        ir_proto_from_cc("typedef struct {} SomeStruct __attribute__((aligned(64)));").unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();

    assert_ir_matches! {ir, quote! {
      Record {
        ... rs_name: "SomeStruct" ...
        ... size_align: SizeAlign {
            size: 64,
            alignment: 64,
        } ...
        ... override_alignment: true ...
      }}
    };
}

#[gtest]
fn test_volatile_is_unsupported() {
    let proto = ir_proto_from_cc("volatile int* foo();").unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();
    assert_ir_matches!(
        ir,
        quote! {
            Func {
                cc_name: "foo",
                ...
            }
        }
    );
}

#[gtest]
fn test_literal_operator_unsupported() {
    let proto = ir_proto_from_cc(
        r#"
        // clang::DeclarationName::NameKind::CXXLiteralOperatorName
        unsigned operator ""_foobar(const char*);
    "#,
    )
    .unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();
    assert_ir_matches!(
        ir,
        quote! {
            UnsupportedItem {
                name: "operator\"\"_foobar",
                unique_name: Some("c:@F@operator\"\"_foobar#*1C#"),
                kind: Func,
                path: None,
                errors: [FormattedError {
                    ... message: "Function name is not supported: Unsupported name: operator\"\"_foobar", ...
                }], ...
            }
        }
    );
}

#[gtest]
fn test_unsupported_item_has_item_id() {
    let proto = ir_proto_from_cc("struct Self {};").unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();
    let unsupported = ir.unsupported_items().find(|i| i.name() == "Self").unwrap();
    expect_ne!(unsupported.id(), ItemId::new_for_testing(0));
}

#[gtest]
fn test_comment_has_item_id() {
    let proto = ir_proto_from_cc("// Comment").unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();
    let comment = ir.comments().find(|i| i.text() == "Comment").unwrap();
    expect_ne!(comment.id(), ItemId::new_for_testing(0));
}

#[gtest]
fn test_function_has_item_id() {
    let proto = ir_proto_from_cc("int foo();").unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();
    let function = ir.functions().find(|i| *i.rs_name() == "foo").unwrap();
    expect_ne!(function.id(), ItemId::new_for_testing(0));
}

#[gtest]
fn test_top_level_items() {
    let proto = ir_proto_from_cc(
        r#"
        struct ForwardDeclaredTopLevelStruct;
        struct TopLevelStruct;
        struct TopLevelStruct {};
        // Top level comment

        // Function comment
        void top_level_func();
        namespace top_level_namespace {
        struct Nested {};
        // free nested comment

        // nested_func comment
        void nested_func();
        }  // namespace top_level_namespace"#,
    )
    .unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();

    let top_level_items = ir.top_level_items().iter().collect_vec();

    assert_items_match!(
        top_level_items,
        vec![
            quote! {
              IncompleteRecord {
                ... cc_name: "ForwardDeclaredTopLevelStruct" ...
              }
            },
            quote! {
              Record {
                ... rs_name: "TopLevelStruct" ...
              }
            },
            quote! {
              Comment {
                ... text: "Top level comment" ...
              }
            },
            quote! {
              Func { ... rs_name: "top_level_func" ... }
            },
            quote! {
              Namespace { ... rs_name: "top_level_namespace" ... }
            },
            quote! {
              Comment {
                ... text: "namespace top_level_namespace" ...
              }
            },
        ]
    );
}

#[gtest]
fn test_record_items() {
    let proto = ir_proto_from_cc(
        r#"
        struct TopLevelStruct {
          // A free comment

          // foo comment
          int foo;

          int bar();
          struct Nested {};
          int baz();

          // clang::DeclarationName::NameKind::CXXConversionFunctionName
          explicit operator int() const { return 123; }
        };"#,
    )
    .unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();

    let record = ir.records().find(|i| i.rs_name() == "TopLevelStruct").unwrap();
    let record_items = record.children().iter().collect_vec();

    assert_items_match!(
        record_items,
        vec![
            quote! {
              Func { ... rs_name: Constructor ... }
            },
            quote! {
              Func { ... rs_name: Constructor ... }
            },
            quote! {
              Func { ... rs_name: Constructor, ... }
            },
            quote! {
              Func { ... rs_name: Destructor ... }
            },
            quote! {
              Func { ... rs_name: "operator=" ... }
            },
            quote! {
              Func { ... rs_name: "operator=" ... }
            },
            quote! {
              ...Comment {
                ... text: "A free comment" ...
              }
            },
            quote! {
              ... Func { ... rs_name: "bar" ... }
            },
            quote! {
              ... Record { ... rs_name: "Nested" ... }
            },
            quote! {
              ...Func {
                ... rs_name: "baz" ...
              }
            },
            quote! {
              Func {
                ...
                rs_name: ConversionOperator,
                ...
              }
            },
        ]
    );
}

#[gtest]
fn test_namespaces() {
    let proto = ir_proto_from_cc(
        r#"
        namespace test_namespace_bindings {
          // A free comment

          // Struct comment
          struct StructWithinNamespace {};

          void function_within_namespace();

          namespace inner_namespace {
          struct InnerStruct {};
          }  // namespace inner_namespace
          }  // namespace test_namespace_bindings"#,
    )
    .unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();

    let namespace = ir.namespaces().find(|n| n.rs_name() == "test_namespace_bindings").unwrap();
    let namespace_items = namespace.children().iter().collect_vec();

    assert_ir_matches!(
        ir,
        quote! {
            ...
            Namespace {
                cc_name: "test_namespace_bindings",
                rs_name: "test_namespace_bindings" ...
                id: ItemId(...) ...
                canonical_namespace_id: ItemId(...) ...
                owning_target: BazelLabel("//test:testing_target") ...
            }
            ...
        }
    );

    assert_items_match!(
        namespace_items,
        vec![
            quote! {
              Comment {
                ... text: "A free comment" ...
              }
            },
            quote! {
              Record {
                ... rs_name : "StructWithinNamespace" ...
              }
            },
            quote! {
              Func { ... rs_name: "function_within_namespace" ... }
            },
            quote! {
              Namespace { ... rs_name: "inner_namespace" ... }
            },
            quote! {
              Comment {
                ... text: "namespace inner_namespace" ...
              }
            },
        ]
    );
}

#[gtest]
fn test_nested_namespace_definition() {
    let proto = ir_proto_from_cc(
        r#"
        namespace test_namespace_bindings::inner {
        void func();
        }"#,
    )
    .unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();

    let namespace = ir.namespaces().find(|n| n.rs_name() == "test_namespace_bindings").unwrap();
    let namespace_items = namespace.children().iter().collect_vec();

    assert_items_match!(
        namespace_items,
        vec![quote! {
          Namespace { ... rs_name: "inner" ... }
        },]
    );

    let inner_namespace = ir.namespaces().find(|n| n.rs_name() == "inner").unwrap();
    let inner_namespace_items = inner_namespace.children().iter().collect_vec();

    assert_items_match!(
        inner_namespace_items,
        vec![quote! {
          Func { ... rs_name: "func" ... }
        },]
    );
}

#[gtest]
fn test_enclosing_item_ids() {
    let proto = ir_proto_from_cc(
        r#"
        namespace test_namespace_bindings {
          struct T {};
          struct S {
            void processT();
          };
          void f();
          enum E {};
          typedef int TypedefDecl;
          using TypeAliasDecl = int;
          namespace inner {
            struct InnerS {};
            void inner_f();
            enum InnerE {};
            typedef int InnerTypedefDecl;
            using InnerTypeAliasDecl = int;
          }
        }"#,
    )
    .unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();

    let namespace = ir.namespaces().find(|n| n.rs_name() == "test_namespace_bindings").unwrap();
    let namespace_items: Vec<&Item> = namespace.children().iter().collect_vec();

    assert_eq!(namespace.enclosing_item_id(), None);
    assert!(namespace_items.iter().all(|item| item.enclosing_item_id() == Some(namespace.id())));

    let inner_namespace = ir.namespaces().find(|n| n.rs_name() == "inner").unwrap();
    let inner_namespace_items: Vec<&Item> = inner_namespace.children().iter().collect_vec();

    assert!(inner_namespace_items
        .iter()
        .all(|item| item.enclosing_item_id() == Some(inner_namespace.id())));

    let record = ir.records().find(|r| r.rs_name().as_str() == "S").unwrap();
    let record_items: Vec<&Item> = record.children().iter().collect_vec();
    for item in record_items.iter() {
        match item {
            Item::UnsupportedItem(_) => {}
            Item::Comment(_) => {}
            _ => {
                expect_eq!(item.enclosing_item_id(), Some(record.id()));
            }
        }
    }
}

#[gtest]
fn test_namespace_canonical_id() {
    let proto = ir_proto_from_cc(
        r#"
        namespace test_namespace_bindings {
          struct T {};
        }
        int i;
        namespace test_namespace_bindings {
          struct Y {};
        }"#,
    )
    .unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();

    assert_ir_matches!(
        ir,
        quote! {
            ...
            Namespace {
                cc_name: "test_namespace_bindings",
                rs_name: "test_namespace_bindings" ...
                id: ItemId(...) ...
                canonical_namespace_id: ItemId(...) ...
            }
            ...
        }
    );

    let namespaces = ir.namespaces().collect_vec();
    assert_eq!(namespaces.len(), 2);
    assert_eq!(namespaces[0].id(), namespaces[0].canonical_namespace_id());
    expect_eq!(namespaces[0].canonical_namespace_id(), namespaces[1].canonical_namespace_id());
}

#[gtest]
fn test_reopened_namespaces() {
    let proto = ir_proto_from_cc(
        r#"
        namespace test_namespace_bindings {
        namespace inner {}
        }

        namespace test_namespace_bindings {
        namespace inner {}
        }"#,
    )
    .unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();

    assert_ir_matches!(
        ir,
        quote! {
          top_level_items: [
            ...
            (
                BazelLabel("//test:testing_target"),
                [
                    Namespace(Namespace {
                        cc_name: "test_namespace_bindings",
                        ...
                        children: [Namespace(Namespace {
                            cc_name: "inner",
                            ...
                        })],
                    }),
                    Namespace(Namespace {
                        cc_name: "test_namespace_bindings",
                        ...
                        children: [Namespace(Namespace {
                            cc_name: "inner",
                            ...
                        })],
                    }),
                ],
            ),
            ...
          ]
        }
    );
}

#[gtest]
fn test_namespace_stored_data_in_ir() {
    let proto = ir_proto_from_cc(
        r#"
        namespace test_namespace_bindings {
          namespace inner {}
        }
        namespace test_namespace_bindings {
          namespace inner {}
          namespace inner {}
        }"#,
    )
    .unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();

    let outer_namespaces =
        ir.namespaces().filter(|ns| ns.rs_name() == "test_namespace_bindings").collect_vec();
    assert_eq!(outer_namespaces.len(), 2);

    assert_eq!(ir.get_reopened_namespace_idx(outer_namespaces[0].id()).unwrap(), 0);
    assert_eq!(ir.get_reopened_namespace_idx(outer_namespaces[1].id()).unwrap(), 1);

    assert!(!ir
        .is_last_reopened_namespace(
            outer_namespaces[0].id(),
            outer_namespaces[0].canonical_namespace_id()
        )
        .unwrap());
    assert!(ir
        .is_last_reopened_namespace(
            outer_namespaces[1].id(),
            outer_namespaces[1].canonical_namespace_id()
        )
        .unwrap());

    let inner_namespaces = ir.namespaces().filter(|ns| ns.rs_name() == "inner").collect_vec();
    assert_eq!(inner_namespaces.len(), 3);

    assert_eq!(ir.get_reopened_namespace_idx(inner_namespaces[0].id()).unwrap(), 0);
    assert_eq!(ir.get_reopened_namespace_idx(inner_namespaces[1].id()).unwrap(), 1);
    assert_eq!(ir.get_reopened_namespace_idx(inner_namespaces[2].id()).unwrap(), 2);

    assert!(!ir
        .is_last_reopened_namespace(
            inner_namespaces[0].id(),
            inner_namespaces[0].canonical_namespace_id()
        )
        .unwrap());
    assert!(!ir
        .is_last_reopened_namespace(
            inner_namespaces[1].id(),
            inner_namespaces[1].canonical_namespace_id()
        )
        .unwrap());
    expect_true!(ir
        .is_last_reopened_namespace(
            inner_namespaces[2].id(),
            inner_namespaces[2].canonical_namespace_id()
        )
        .unwrap());
}

#[gtest]
fn test_items_inside_linkage_spec_decl_are_imported() {
    let proto = ir_proto_from_cc(
        r#"
          extern "C" {
            struct MyStruct {};
          }
      "#,
    )
    .unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();
    assert_ir_matches!(ir, quote! { Record { ... cc_name: "MyStruct" ... } })
}

#[gtest]
fn test_items_inside_linkage_spec_decl_are_considered_toplevel() {
    // The test below assumes the first top_level_items element is the one added
    // by the the source code under test. Let's double check that assumption here.
    let assert_proto = ir_proto_from_cc("").unwrap();
    let assert_ir = ir_testing::make_test_ir(&assert_proto).unwrap();
    assert!(assert_ir.top_level_items().is_empty());

    let proto = ir_proto_from_cc(
        r#"
    extern "C" {
      struct MyStruct {};
    }"#,
    )
    .unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();
    let item_id = ir.top_level_items().first().expect("should have a first item").id();

    assert_ir_matches!(
        ir,
        quote! {
          ...
          Record {
            ... cc_name: "MyStruct" ...
            ... id: ItemId(#item_id) ...
          }
          ...
        }
    );
}

#[gtest]
fn test_inline_namespace() {
    let proto = ir_proto_from_cc(
        r#"
        namespace test_namespace_bindings {
          inline namespace inner {
            struct MyStruct {};
          }
        }"#,
    )
    .unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();

    assert_ir_matches!(
        ir,
        quote! {
          top_level_items: [
            ...
            (
                BazelLabel("//test:testing_target"),
                [Namespace(Namespace {
                    cc_name: "test_namespace_bindings",
                    ...
                    children: [Namespace(Namespace {
                        cc_name: "inner",
                        ...
                    })],
                })],
            ),
            ...
          ]
        }
    );
}

#[gtest]
fn test_function_redeclared_as_friend() {
    let proto = ir_proto_from_cc(
        r#"
            class SomeClass final {
              friend constexpr int bar();
            };
            constexpr int bar() { return 123; }
        "#,
    )
    .unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();

    // The function should appear only once in IR items.  (This is a bit redundant
    // with the assert below, but double-checks that `...` didn't miss a Func
    // item.)

    // There should only be a single Func item.
    //
    // Additionally, this assert also verifies that `child_item_ids` and
    // `top_level_item_ids` have the right length, which indirectly verifies
    // that the `function_id` is not included in `top_level_item_ids` and is
    // included in the record's `child_item_ids`).
    assert_ir_matches!(
        ir,
        quote! {
          top_level_items: [
            ...
            (
                BazelLabel(#TESTING_TARGET),
                [
                    Record(Record {
                        rs_name: "SomeClass",
                        ...
                        children: [
                            Func(Func { cc_name: Constructor, rs_name: Constructor ... }),
                            Func(Func { cc_name: Constructor, rs_name: Constructor ... }),
                            Func(Func { cc_name: Constructor, rs_name: Constructor ... }),
                            Func(Func { cc_name: Destructor, rs_name: Destructor ... }),
                            Func(Func { cc_name: "operator=", rs_name: "operator=" ... }),
                            Func(Func { cc_name: "operator=", rs_name: "operator=" ... }),
                        ],
                    }),
                    Func(Func {
                        cc_name: "bar",
                        rs_name: "bar",
                        ...
                        enclosing_item_id: None,
                        adl_enclosing_record: None,
                        ...
                    }),
                ]
                ...
            ),
            ...
          ]
        }
    );
}

#[gtest]
fn test_friend_not_definition_not_redeclared() {
    let proto = ir_proto_from_cc(
        r#"
            class SomeClass final {
              friend void some_friend_func();
            };
        "#,
    )
    .unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();

    let functions = ir.functions().filter(|f| *f.rs_name() == "some_friend_func").collect_vec();
    expect_eq!(1, functions.len());
}

#[gtest]
fn test_function_redeclared_in_separate_namespace_chunk() {
    let proto = ir_proto_from_cc(
        r#"
        namespace ns { inline void f(); }
        namespace ns { inline void f() {} }
        "#,
    )
    .unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();

    // The function should appear only once in IR items.  (This is a bit redundant
    // with the assert below, but double-checks that `...` didn't miss a Func
    // item.)
    let functions = ir.functions().filter(|f| *f.rs_name() == "f").collect_vec();
    assert_eq!(1, functions.len());

    // The function should appear only once.
    assert_ir_matches!(
        ir,
        quote! {
          top_level_items: [
            ...
            (
                BazelLabel("//test:testing_target"),
                [
                    Namespace(Namespace {
                        cc_name: "ns",
                        rs_name: "ns",
                        ...
                        enclosing_item_id: None,
                        ...
                        children: [Func(Func {
                            cc_name: "f",
                            rs_name: "f",
                            ...
                            enclosing_item_id: Some(ItemId(...)),
                            ...
                        })],
                        ...
                    }),
                    Namespace(Namespace {
                        cc_name: "ns",
                        rs_name: "ns",
                        ...
                        children: [],
                        ...
                    }),
                ]
                ...
            ),
            ...
          ]
        }
    );
}

#[gtest]
fn test_forward_declared_specialization_has_rs_name() {
    let proto = ir_proto_from_cc(
        r#"
        namespace test_namespace_bindings {
          template <typename T>
          struct MyTemplate {
            void processT(T t);
          };

          struct Param {};

          template<> struct MyTemplate<Param>;

          using MyTypeAlias = MyTemplate<Param>;
        }"#,
    )
    .unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();

    assert_ir_matches!(
        ir,
        quote! {
            ...
            IncompleteRecord {
              cc_name: "test_namespace_bindings::MyTemplate<struct test_namespace_bindings::Param>",
              rs_name: "__CcTemplateInstN23test_namespace_bindings10MyTemplateINS_5ParamEEE",
              ...
            } ...
        }
    );
}

#[gtest]
fn test_friend() {
    let proto = ir_proto_from_cc(
        r#"
        struct MyStruct {
          friend int Invisible();
          friend int VisibleByADL(MyStruct& x);
        };"#,
    )
    .unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();

    // NOTE: Actual ADL visibility determination is handled by the IR consumer.
    // These two friend functions have similar IR representations.
    assert_ir_matches!(
        ir,
        quote! {
            ...
            Func { ... rs_name: "Invisible", ... adl_enclosing_record: Some(...) ... } ...
        }
    );
    assert_ir_matches!(
        ir,
        quote! {
            ...
            Func { ... rs_name: "VisibleByADL", ... adl_enclosing_record: Some(...) ... } ...
        }
    );
}

/// A CRTP mixin in `DEPENDENCY_TARGET` that defines `operator==` for the derived class as a hidden
/// friend.
const EQUALITY_MIXIN_SRC: &str = r#"
    namespace mixins {
    template <typename T>
    struct EqualityMixin {
      friend bool operator==(const T& lhs, const T& rhs) { return lhs.value == rhs.value; }
    };
    }  // namespace mixins"#;

/// Records in `TESTING_TARGET`: `S` inherits `operator==` from `EqualityMixin`, while
/// `DerivedFromS` inherits from `S` (whose operator takes `const S&`, not `const DerivedFromS&`).
const INHERITS_EQUALITY_SRC: &str = r#"
    namespace ns {
    struct S : mixins::EqualityMixin<S> { int value; };
    struct DerivedFromS : S {};
    }  // namespace ns"#;

fn eq_operators(ir: &IR) -> Vec<&Rc<Func>> {
    ir.functions()
        .filter(|f| matches!(f.rs_name(), UnqualifiedIdentifier::Operator(op) if op.name() == "=="))
        .collect()
}

fn check_inherited_friend_operator(ir: &IR) {
    let record = retrieve_record(ir, "S");
    let derived = retrieve_record(ir, "DerivedFromS");

    let operators = eq_operators(ir);
    assert_eq!(operators.len(), 1);
    let operator = operators[0];
    let operator_id = operator.id();
    // The operator is imported as if it were a hidden friend of `S`.
    expect_eq!(operator.owning_target(), Some(BazelLabel::from(TESTING_TARGET)));
    expect_eq!(operator.adl_enclosing_record(), Some(record.id()));
    expect_eq!(operator.enclosing_item_id(), record.enclosing_item_id());
    expect_that!(
        record.children().iter().map(|child| child.id()).collect_vec(),
        contains(eq(&operator_id))
    );
    expect_that!(
        derived.children().iter().map(|child| child.id()).collect_vec(),
        not(contains(eq(&operator_id)))
    );
}

#[gtest]
fn test_inherited_friend_operator() -> Result<()> {
    let proto =
        ir_proto_from_inherited_friend_operators_cc(INHERITS_EQUALITY_SRC, EQUALITY_MIXIN_SRC)?;
    let ir = ir_testing::make_test_ir_dependency(&proto, Some("inherited_friend_operators"))?;
    check_inherited_friend_operator(&ir);
    Ok(())
}

#[gtest]
fn test_inherited_friend_operator_with_lazy_import() -> Result<()> {
    let proto = ir_testing::ir_proto_from_cc_dependency_with_lazy_import(
        test_platform(),
        INHERITS_EQUALITY_SRC,
        EQUALITY_MIXIN_SRC,
        Some("inherited_friend_operators"),
    )?;
    let ir = ir_testing::make_test_ir_dependency(&proto, Some("inherited_friend_operators"))?;
    check_inherited_friend_operator(&ir);
    Ok(())
}

#[gtest]
fn test_inherited_friend_operator_requires_feature() -> Result<()> {
    let proto = ir_proto_from_cc_dependency(INHERITS_EQUALITY_SRC, EQUALITY_MIXIN_SRC)?;
    let ir = ir_testing::make_test_ir_dependency(&proto, None)?;
    expect_that!(eq_operators(&ir), is_empty());
    Ok(())
}

fn generate_member_func_with_visibility(record_type: &str, visibility: &str) -> String {
    format!(
        r#"
{record_type} Bar {{
 {visibility}
  void myfunc() {{}}
}};"#
    )
}

#[gtest]
fn test_private_method() {
    let ir_with_function = quote! {
      ...
      Func { ... rs_name: "myfunc", ... }
      ...
    };
    for (record_type, visibility, expect_function) in vec![
        ("struct", "public:", true),
        ("struct", "protected:", false),
        ("struct", "private:", false),
        // tests without visiblity keyword, public is the default for struct
        ("struct", "", true),
        ("class", "public:", true),
        ("class", "protected:", false),
        ("class", "private:", false),
        // tests without visiblity keyword, private is the default for class
        ("class", "", false),
    ] {
        let record = generate_member_func_with_visibility(record_type, visibility);
        let proto = ir_proto_from_cc(&record).unwrap();

        let ir = ir_testing::make_test_ir(&proto).unwrap();
        eprintln!("{}", record);
        if expect_function {
            assert_ir_matches!(ir, ir_with_function);
        } else {
            assert_ir_not_matches!(ir, ir_with_function);
        }
    }
}

#[gtest]
fn test_visibility_attribute_on_user_declarations() {
    let assert_matches = |cc_snippet: &str, expected: proc_macro2::TokenStream| {
        let proto = ir_proto_from_cc(cc_snippet).unwrap();

        let ir = ir_testing::make_test_ir(&proto).unwrap();
        assert_ir_matches!(ir, expected);
    };

    assert_matches(
        r#"struct __attribute__((visibility("default"))) StructWithDefaultVisibility {
            int field;
            void method();
        };"#,
        quote! { Record { ... rs_name: "StructWithDefaultVisibility", ... } },
    );
    assert_matches(
        r#"struct __attribute__((visibility("hidden"))) StructWithHiddenVisibility {
            int field;
        };"#,
        quote! { Record { ... rs_name: "StructWithHiddenVisibility", ... } },
    );
    // Note: `assert_ir_matches!(ir, quote! { Func { ... unknown_attr: None, ... } })`
    // would also match `unknown_attr` of a nested `FuncParam` or `CcType`.
    for cc_snippet in [
        r#"__attribute__((visibility("default"))) void free_function_with_default_visibility();"#,
        r#"__attribute__((visibility("hidden"))) void free_function_with_hidden_visibility();"#,
        r#"struct StructWithMethods {
            __attribute__((visibility("default"))) void method_with_default_visibility();
            __attribute__((visibility("hidden"))) void method_with_hidden_visibility();
            __attribute__((visibility("protected"))) void method_with_protected_visibility();
        };"#,
    ] {
        let proto = ir_proto_from_cc(cc_snippet).unwrap();
        let ir = ir_testing::make_test_ir(&proto).unwrap();
        let funcs = ir.functions().filter(|f| format!("{:?}", f.rs_name()).contains("visibility"));
        let funcs = funcs.collect_vec();
        expect_eq!(funcs.len(), cc_snippet.matches("__attribute__").count(), "for {cc_snippet}");
        for func in funcs {
            expect_eq!(func.unknown_attr(), None, "for {:?}", func.rs_name());
        }
    }
    assert_matches(
        r#"enum __attribute__((visibility("default"))) EnumWithDefaultVisibility {
            kValue = 1,
        };"#,
        quote! { Enum { ... rs_name: "EnumWithDefaultVisibility", ... } },
    );
    assert_matches(
        r#"enum __attribute__((visibility("hidden"))) EnumWithHiddenVisibility {
            kValue = 1,
        };"#,
        quote! { Enum { ... rs_name: "EnumWithHiddenVisibility", ... } },
    );
    assert_matches(
        r#"typedef int __attribute__((visibility("default"))) TypedefWithDefaultVisibility;"#,
        quote! { TypeAlias { ... rs_name: "TypedefWithDefaultVisibility", ... } },
    );
    assert_matches(
        r#"typedef int __attribute__((visibility("hidden"))) TypedefWithHiddenVisibility;"#,
        quote! { TypeAlias { ... rs_name: "TypedefWithHiddenVisibility", ... } },
    );
    assert_matches(
        r#"__attribute__((visibility("default"))) int global_var_with_default_visibility = 1;"#,
        quote! { GlobalVar { ... rs_name: "global_var_with_default_visibility", ... } },
    );
    assert_matches(
        r#"__attribute__((visibility("hidden"))) int global_var_with_hidden_visibility = 1;"#,
        quote! { GlobalVar { ... rs_name: "global_var_with_hidden_visibility", ... } },
    );
}

/// `__declspec(dllimport)` and `__declspec(dllexport)` (e.g. from Chromium's
/// `COMPONENT_EXPORT` macro on Windows) are accepted like the default
/// visibility attribute.  Clang adds an inherited copy of a class-level
/// attribute to each member, so members have to be accepted too.
#[gtest]
fn test_dllimport_and_dllexport_attributes() -> Result<()> {
    if !test_platform().uses_msvc_cxx_abi() {
        // Clang ignores `__declspec(dllimport)` for non-Windows targets.
        return Ok(());
    }
    // Note: `assert_ir_matches!(ir, quote! { Func { ... unknown_attr: None, ... } })`
    // would also match `unknown_attr` of a nested `FuncParam` or `CcType`.
    fn unknown_attrs(ir: &IR) -> Vec<&str> {
        ir.items().filter_map(|item| item.unknown_attr()).collect_vec()
    }

    for attr in ["dllimport", "dllexport"] {
        let proto = ir_proto_from_cc(&format!(
            r#"class __declspec({attr}) ClassWithDllAttr {{
                 public:
                  ClassWithDllAttr();
                  ~ClassWithDllAttr();
                  void method();
                  static constexpr int kStaticConstant = 1;
                  static int static_var;
                  int field;
                }};
                __declspec({attr}) void free_function_with_dll_attr();"#
        ))?;
        let ir = ir_testing::make_test_ir(&proto)?;
        expect_that!(unknown_attrs(&ir), is_empty(), "for {attr}");
        retrieve_record(&ir, "ClassWithDllAttr");
        retrieve_func(&ir, "method");
        retrieve_func(&ir, "free_function_with_dll_attr");
        expect_eq!(expect_constant(&ir).cc_name(), "kStaticConstant", "for {attr}");
        if attr == "dllimport" {
            // `static_var` inherits `dllimport` from the class.
            assert_ir_matches!(
                ir,
                quote! {
                    UnsupportedItem {
                        name: "ClassWithDllAttr::static_var", ...
                        errors: [FormattedError {
                            ... message: "dllimport variables are not supported", ...
                        }], ...
                    }
                }
            );
        } else {
            assert_ir_matches!(ir, quote! { GlobalVar { ... rs_name: "static_var", ... } });
        }
    }

    // Clang replaces `dllexport` on an explicit instantiation declaration with
    // `DLLExportOnDeclAttr`.
    let proto = ir_proto_from_cc(
        r#"template <typename T> class Template { public: T value; };
           extern template class __declspec(dllexport) Template<int>;
           using TemplateInt = Template<int>;"#,
    )?;
    let ir = ir_testing::make_test_ir(&proto)?;
    expect_that!(unknown_attrs(&ir), is_empty());
    retrieve_record(&ir, "Template<int>");

    let proto = ir_proto_from_cc("__declspec(dllexport) extern int dllexport_global_var;")?;
    let ir = ir_testing::make_test_ir(&proto)?;
    assert_ir_matches!(ir, quote! { GlobalVar { ... rs_name: "dllexport_global_var", ... } });
    expect_that!(unknown_attrs(&ir), is_empty());

    // Only `__imp_<mangled name>` is available for a dllimport variable, so
    // Rust can't refer to it directly.
    let proto = ir_proto_from_cc("__declspec(dllimport) extern int dllimport_global_var;")?;
    let ir = ir_testing::make_test_ir(&proto)?;
    assert_ir_matches!(
        ir,
        quote! {
            UnsupportedItem {
                name: "dllimport_global_var", ...
                errors: [FormattedError {
                    ... message: "dllimport variables are not supported", ...
                }], ...
            }
        }
    );
    Ok(())
}

/// Returns how the location of each item that has one is displayed in doc comments.
fn displayed_decl_locs(ir: &IR) -> Vec<String> {
    ir.items().filter_map(|item| item.decl_loc()).map(|decl_loc| decl_loc.to_string()).collect()
}

#[gtest]
fn test_displayed_decl_location() -> Result<()> {
    let loc = "Generated from: ir_from_cc_virtual_header.h;l=3";
    for header in [
        "void no_op_func_to_test_source_location();",
        "typedef float SomeTypedefToTestSourceLocation;",
        "template <typename T> void unsupported_templated_func_to_test_source_location() {}",
        "enum SomeEmptyEnumToTestSourceLocation {};",
        "struct SomeEmptyStructToTestSourceLocation {};",
        "int global_var_to_test_source_location = 1;",
    ] {
        let proto = ir_proto_from_cc(header)?;
        let ir = ir_testing::make_test_ir(&proto)?;
        expect_that!(displayed_decl_locs(&ir), contains(eq(loc)), "for {header}");
    }
    Ok(())
}

#[gtest]
fn test_displayed_decl_location_with_macro() -> Result<()> {
    for (header, loc) in [
        (
            r#"
#define NO_OP_FUNC(func_name) \
  void fun_name();

NO_OP_FUNC(no_op_func_to_test_source_location_with_macro);"#,
            "Generated from: ir_from_cc_virtual_header.h;l=5\n\
             Expanded at: ir_from_cc_virtual_header.h;l=7",
        ),
        (
            r#"
#define TYPE_ALIAS_TO_INT(type_alias) using type_alias = int;
TYPE_ALIAS_TO_INT(MyIntToTestSourceLocationWithMacro);"#,
            "Generated from: ir_from_cc_virtual_header.h;l=4\n\
             Expanded at: ir_from_cc_virtual_header.h;l=5",
        ),
        (
            r#"
#define TEMPLATE_NO_OP_FUNC(func_name) \
template <typename T> void func_name() {};
  TEMPLATE_NO_OP_FUNC(unsupported_templated_no_op_func_to_test_source_location_with_macro);"#,
            "Generated from: ir_from_cc_virtual_header.h;l=4\n\
             Expanded at: ir_from_cc_virtual_header.h;l=6",
        ),
        (
            r#"
#define DEFINE_EMPTY_ENUM(enum_name) \
  enum enum_name {};
DEFINE_EMPTY_ENUM(EmptyEnumToTestSourceLocationWithMacro);"#,
            "Generated from: ir_from_cc_virtual_header.h;l=5\n\
             Expanded at: ir_from_cc_virtual_header.h;l=6",
        ),
        (
            r#"
#define DEFINE_EMPTY_STRUCT(struct_name) \
  struct struct_name {};
DEFINE_EMPTY_STRUCT(EmptyStructToTestSourceLocationWithMacro);"#,
            "Generated from: ir_from_cc_virtual_header.h;l=5\n\
             Expanded at: ir_from_cc_virtual_header.h;l=6",
        ),
    ] {
        let proto = ir_proto_from_cc(header)?;
        let ir = ir_testing::make_test_ir(&proto)?;
        expect_that!(displayed_decl_locs(&ir), contains(eq(loc)), "for {header}");
    }
    Ok(())
}

#[gtest]
fn test_displayed_decl_location_with_macro_defined_in_another_file() -> Result<()> {
    let dependency_header = r#"
#define MyIntTypeAliasToTestSourceLocation(type_alias_name) using type_alias_name = int;"#;
    let header = "MyIntTypeAliasToTestSourceLocation(my_int);";
    let proto = ir_proto_from_cc_dependency(header, dependency_header)?;

    let ir = ir_testing::make_test_ir_dependency(&proto, None)?;
    expect_that!(
        displayed_decl_locs(&ir),
        contains(eq("Generated from: test/dependency_header.h;l=2\n\
                     Expanded at: ir_from_cc_virtual_header.h;l=3"))
    );
    Ok(())
}

#[gtest]
fn test_displayed_decl_location_class_template_specialization() -> Result<()> {
    let cc_snippet = "template <typename T> class MyClassTemplateToTestSourceLocation { T t_; };
    using MyClassTemplateSpecializationToTestSourceLocation = MyClassTemplateToTestSourceLocation<bool>;";
    let proto = ir_proto_from_cc(cc_snippet)?;

    let ir = ir_testing::make_test_ir(&proto)?;
    expect_that!(
        displayed_decl_locs(&ir),
        contains(eq("Generated from: ir_from_cc_virtual_header.h;l=4"))
    );
    Ok(())
}

#[gtest]
fn test_decl_location() {
    let proto = ir_proto_from_cc("struct SomeStructToTestDeclLocation {};").unwrap();
    let ir = ir_testing::make_test_ir(&proto).unwrap();
    // `ir_proto_from_cc` prepends two lines to the header, so the snippet starts on line 3.
    assert_ir_matches!(
        ir,
        quote! {
            Record {
                ...
                decl_loc: Some(DeclLocation {
                    spelling: Some(SourceLocation { path: "ir_from_cc_virtual_header.h", line: 3, }),
                    expansion: None,
                    name_range: None,
                }),
                ...
            }
        }
    );
}

#[gtest]
fn test_decl_location_with_macro_defined_in_another_file() {
    let dependency_header = r#"
#define MyIntTypeAliasToTestDeclLocation(type_alias_name) using type_alias_name = int;"#;
    let header = "MyIntTypeAliasToTestDeclLocation(my_int);";
    let proto = ir_proto_from_cc_dependency(header, dependency_header).unwrap();

    let ir = ir_testing::make_test_ir_dependency(&proto, None).unwrap();
    assert_ir_matches!(
        ir,
        quote! {
            TypeAlias {
                ...
                decl_loc: Some(DeclLocation {
                    spelling: Some(SourceLocation { path: "test/dependency_header.h", line: 2, }),
                    expansion: Some(SourceLocation { path: "ir_from_cc_virtual_header.h", line: 3, }),
                    name_range: None,
                }),
                ...
            }
        }
    );
}

#[gtest]
fn test_top_level_items_from_multiple_targets() {
    let dependency_header = r#"struct FromDependency {};"#;
    let header = "struct FromHeader {};";
    let proto = ir_proto_from_cc_dependency(header, dependency_header).unwrap();

    let ir = ir_testing::make_test_ir_dependency(&proto, None).unwrap();
    assert_ir_matches!(
        ir,
        quote! {
          top_level_items: [
            (BazelLabel("//_unknown_target:<unknown>"), [ ... ] ... ),
            (BazelLabel(#DEPENDENCY_TARGET), [ ... ] ... ),
            (BazelLabel(#TESTING_TARGET), [ ... ] ... ),
            ...
          ]
        }
    );
}

#[gtest]
fn test_assumed_lifetimes_function() {
    let proto = ir_proto_from_assumed_lifetimes_cc("void f(int& $a x);").unwrap();

    let ir = ir_testing::make_test_ir_dependency(&proto, Some("assume_lifetimes")).unwrap();
    assert_ir_matches!(
        ir,
        quote! {
            Func {
                cc_name: "f",
                ...
                params: [
                    FuncParam {
                        type_: CcType {
                            variant: Pointer(PointerType {
                                kind: LValueRef,
                                lifetime: None,
                                pointee_type: CcType {
                                    variant: Primitive(Int),
                                    is_const: false,
                                    is_nonnull: false,
                                    unknown_attr: "",
                                    explicit_lifetimes: [],
                                },
                            }),
                            is_const: false,
                            is_nonnull: false,
                            unknown_attr: "",
                            explicit_lifetimes: ["a"],
                        },
                        identifier: "x",
                        clang_lifetime_capture_by: [],
                        clang_lifetimebound: false,
                        clang_noescape: false,
                        unknown_attr: None,
                    }
                ],
                ...
                lifetime_params: [],
                ...
            }
        }
    );
}

#[gtest]
fn test_assumed_lifetimes_function_with_explicit_binding() {
    let proto =
        ir_proto_from_assumed_lifetimes_cc("LIFETIME_PARAMS(\"a\") void f(int& $a x);").unwrap();

    let ir = ir_testing::make_test_ir_dependency(&proto, Some("assume_lifetimes")).unwrap();
    assert_ir_matches!(
        ir,
        quote! {
            Func {
                cc_name: "f",
                ...
                params: [
                    FuncParam {
                        type_: CcType {
                            variant: Pointer(PointerType {
                                kind: LValueRef,
                                lifetime: None,
                                pointee_type: CcType {
                                    variant: Primitive(Int),
                                    is_const: false,
                                    is_nonnull: false,
                                    unknown_attr: "",
                                    explicit_lifetimes: [],
                                },
                            }),
                            is_const: false,
                            is_nonnull: false,
                            unknown_attr: "",
                            explicit_lifetimes: ["a"],
                        },
                        identifier: "x",
                        clang_lifetime_capture_by: [],
                        clang_lifetimebound: false,
                        clang_noescape: false,
                        unknown_attr: None,
                    }
                ],
                ...
                lifetime_params: [],
                ...
                lifetime_inputs: ["a"],
                ...
            }
        }
    );
}

#[gtest]
fn test_assumed_lifetimes_function_with_explicit_bindings() {
    let proto = ir_proto_from_assumed_lifetimes_cc(
        "LIFETIME_PARAMS(\"a\", \"b\") LIFETIME_PARAMS(\"c\", \"d\") void f(int& $a x);",
    )
    .unwrap();

    let ir = ir_testing::make_test_ir_dependency(&proto, Some("assume_lifetimes")).unwrap();
    assert_ir_matches!(
        ir,
        quote! {
            Func {
                cc_name: "f",
                ...
                params: [
                    FuncParam {
                        type_: CcType {
                            variant: Pointer(PointerType {
                                kind: LValueRef,
                                lifetime: None,
                                pointee_type: CcType {
                                    variant: Primitive(Int),
                                    is_const: false,
                                    is_nonnull: false,
                                    unknown_attr: "",
                                    explicit_lifetimes: [],
                                },
                            }),
                            is_const: false,
                            is_nonnull: false,
                            unknown_attr: "",
                            explicit_lifetimes: ["a"],
                        },
                        identifier: "x",
                        clang_lifetime_capture_by: [],
                        clang_lifetimebound: false,
                        clang_noescape: false,
                        unknown_attr: None,
                    }
                ],
                ...
                lifetime_params: [],
                ...
                lifetime_inputs: ["a", "b", "c", "d"],
                ...
            }
        }
    );
}

// A lifetime written on a class template argument reaches the Rust IR on the
// use site. It cannot be carried by the record itself: Clang creates one
// `ClassTemplateSpecializationDecl` per canonical argument list, so
// `Wrapper<int* $a>` and `Wrapper<int* $b>` share one record.
#[gtest]
fn test_assumed_lifetimes_on_class_template_argument() {
    let proto = ir_proto_from_assumed_lifetimes_cc(
        "template <class T> struct Wrapper { T value; }; void f(Wrapper<int* $a> x);",
    )
    .unwrap();

    let ir = ir_testing::make_test_ir_dependency(&proto, Some("assume_lifetimes")).unwrap();
    assert_ir_matches!(
        ir,
        quote! {
            Func {
                cc_name: "f",
                ...
                params: [
                    FuncParam {
                        type_: CcType {
                            variant: Decl {
                                ...
                                template_args: Some([
                                    CcType {
                                        ...
                                        explicit_lifetimes: ["a"],
                                    }
                                ]),
                            },
                            ...
                        },
                        ...
                    }
                ],
                ...
            }
        }
    );
}

#[gtest]
fn test_assumed_lifetimes_lifetimebound_free_function() {
    let proto =
        ir_proto_from_assumed_lifetimes_cc("int& f(int& x [[clang::lifetimebound]], int& y);")
            .unwrap();

    let ir = ir_testing::make_test_ir_dependency(&proto, Some("assume_lifetimes")).unwrap();
    assert_ir_matches!(
        ir,
        quote! {
            Func {
                cc_name: "f",
                ...
                params: [
                    FuncParam {
                        type_: CcType {
                            variant: Pointer(PointerType {
                                kind: LValueRef,
                                lifetime: None,
                                pointee_type: CcType {
                                    variant: Primitive(Int),
                                    is_const: false,
                                    is_nonnull: false,
                                    unknown_attr: "",
                                    explicit_lifetimes: [],
                                },
                            }),
                            is_const: false,
                            is_nonnull: false,
                            unknown_attr: "",
                            explicit_lifetimes: [],
                        },
                        identifier: "x",
                        clang_lifetime_capture_by: [],
                        clang_lifetimebound: true,
                        clang_noescape: false,
                        unknown_attr: None,
                    },
                    FuncParam {
                        type_: CcType {
                            variant: Pointer(PointerType {
                                kind: LValueRef,
                                lifetime: None,
                                pointee_type: CcType {
                                    variant: Primitive(Int),
                                    is_const: false,
                                    is_nonnull: false,
                                    unknown_attr: "",
                                    explicit_lifetimes: [],
                                },
                            }),
                            is_const: false,
                            is_nonnull: false,
                            unknown_attr: "",
                            explicit_lifetimes: [],
                        },
                        identifier: "y",
                        clang_lifetime_capture_by: [],
                        clang_lifetimebound: false,
                        clang_noescape: false,
                        unknown_attr: None,
                    },
                ],
                ...
                lifetime_params: [],
                ...
            }
        }
    );
}

#[gtest]
fn test_assumed_lifetimes_lifetime_capture_by_free_function() {
    let proto = ir_proto_from_assumed_lifetimes_cc(
        "int& f(int& x [[clang::lifetime_capture_by(y)]], int& y);",
    )
    .unwrap();

    let ir = ir_testing::make_test_ir_dependency(&proto, Some("assume_lifetimes")).unwrap();
    assert_ir_matches!(
        ir,
        quote! {
            Func {
                cc_name: "f",
                ...
                params: [
                    FuncParam {
                        type_: CcType {
                            variant: Pointer(PointerType {
                                kind: LValueRef,
                                lifetime: None,
                                pointee_type: CcType {
                                    variant: Primitive(Int),
                                    is_const: false,
                                    is_nonnull: false,
                                    unknown_attr: "",
                                    explicit_lifetimes: [],
                                },
                            }),
                            is_const: false,
                            is_nonnull: false,
                            unknown_attr: "",
                            explicit_lifetimes: [],
                        },
                        identifier: "x",
                        clang_lifetime_capture_by: [1],
                        clang_lifetimebound: false,
                        clang_noescape: false,
                        unknown_attr: None,
                    },
                    FuncParam {
                        type_: CcType {
                            variant: Pointer(PointerType {
                                kind: LValueRef,
                                lifetime: None,
                                pointee_type: CcType {
                                    variant: Primitive(Int),
                                    is_const: false,
                                    is_nonnull: false,
                                    unknown_attr: "",
                                    explicit_lifetimes: [],
                                },
                            }),
                            is_const: false,
                            is_nonnull: false,
                            unknown_attr: "",
                            explicit_lifetimes: [],
                        },
                        identifier: "y",
                        clang_lifetime_capture_by: [],
                        clang_lifetimebound: false,
                        clang_noescape: false,
                        unknown_attr: None,
                    },
                ],
                ...
                lifetime_params: [],
                ...
            }
        }
    );
}

#[gtest]
fn test_assumed_lifetimes_lifetimebound_member_function() {
    let proto =
        ir_proto_from_assumed_lifetimes_cc("struct S { int& f() [[clang::lifetimebound]]; }; ")
            .unwrap();

    let ir = ir_testing::make_test_ir_dependency(&proto, Some("assume_lifetimes")).unwrap();
    assert_ir_matches!(
        ir,
        quote! {
            ...
            Func {
                cc_name: "f",
                ...
                params: [
                    FuncParam {
                        ...
                        identifier: "__this",
                        clang_lifetime_capture_by: [],
                        clang_lifetimebound: true,
                        clang_noescape: false,
                        unknown_attr: None,
                    }
                ],
                ...
            }
            ...
        }
    );
}

#[gtest]
fn test_assumed_lifetimes_lifetimebound_internal_param_member_function() {
    let proto = ir_proto_from_assumed_lifetimes_cc(
        "struct S { int& f(int& x [[clang::lifetimebound]]); }; ",
    )
    .unwrap();

    let ir = ir_testing::make_test_ir_dependency(&proto, Some("assume_lifetimes")).unwrap();
    assert_ir_matches!(
        ir,
        quote! {
            ...
            Func {
                cc_name: "f",
                ...
                params: [
                    FuncParam {
                        ...
                        identifier: "__this",
                        clang_lifetime_capture_by: [],
                        clang_lifetimebound: false,
                        clang_noescape: false,
                        unknown_attr: None,
                    },
                    FuncParam {
                        ...
                        identifier: "x",
                        clang_lifetime_capture_by: [],
                        clang_lifetimebound: true,
                        clang_noescape: false,
                        unknown_attr: None,
                    },
                ],
                ...
            }
            ...
        }
    );
}

#[gtest]
fn test_assumed_lifetimes_lifetimebound_member_function_with_param() {
    let proto = ir_proto_from_assumed_lifetimes_cc(
        "struct S { int& f(int x) [[clang::lifetimebound]]; }; ",
    )
    .unwrap();

    let ir = ir_testing::make_test_ir_dependency(&proto, Some("assume_lifetimes")).unwrap();
    assert_ir_matches!(
        ir,
        quote! {
            ...
            Func {
                cc_name: "f",
                ...
                params: [
                    FuncParam {
                        ...
                        identifier: "__this",
                        clang_lifetime_capture_by: [],
                        clang_lifetimebound: true,
                        clang_noescape: false,
                        unknown_attr: None,
                    },
                    FuncParam {
                        ...
                        identifier: "x",
                        clang_lifetime_capture_by: [],
                        clang_lifetimebound: false,
                        clang_noescape: false,
                        unknown_attr: None,
                    },
                ],
                ...
            }
            ...
        }
    );
}

#[gtest]
fn test_assumed_lifetimes_lifetime_capture_by_member_function() {
    let proto = ir_proto_from_assumed_lifetimes_cc(
        "struct S { void f(int& x, int& y) [[clang::lifetime_capture_by(y)]]; }; ",
    )
    .unwrap();

    let ir = ir_testing::make_test_ir_dependency(&proto, Some("assume_lifetimes")).unwrap();
    assert_ir_matches!(
        ir,
        quote! {
            ...
            Func {
                cc_name: "f",
                ...
                params: [
                    FuncParam {
                        ...
                        identifier: "__this",
                        clang_lifetime_capture_by: [2],
                        clang_lifetimebound: false,
                        clang_noescape: false,
                        unknown_attr: None,
                    },
                    FuncParam {
                        ...
                        identifier: "x",
                        clang_lifetime_capture_by: [],
                        clang_lifetimebound: false,
                        clang_noescape: false,
                        unknown_attr: None,
                    },
                    FuncParam {
                        ...
                        identifier: "y",
                        clang_lifetime_capture_by: [],
                        clang_lifetimebound: false,
                        clang_noescape: false,
                        unknown_attr: None,
                    },
                ],
                ...
            }
            ...
        }
    );
}

#[gtest]
fn test_assumed_lifetimes_lifetime_capture_by_member_function_this() {
    let proto = ir_proto_from_assumed_lifetimes_cc("struct S { int& f(int& x [[clang::lifetime_capture_by(this)]], int& y) [[clang::lifetimebound]]; }; ").unwrap();

    let ir = ir_testing::make_test_ir_dependency(&proto, Some("assume_lifetimes")).unwrap();
    assert_ir_matches!(
        ir,
        quote! {
            ...
            Func {
                cc_name: "f",
                ...
                params: [
                    FuncParam {
                        ...
                        identifier: "__this",
                        clang_lifetime_capture_by: [],
                        clang_lifetimebound: true,
                        clang_noescape: false,
                        unknown_attr: None,
                    },
                    FuncParam {
                        ...
                        identifier: "x",
                        clang_lifetime_capture_by: [0],
                        clang_lifetimebound: false,
                        clang_noescape: false,
                        unknown_attr: None,
                    },
                    FuncParam {
                        ...
                        identifier: "y",
                        clang_lifetime_capture_by: [],
                        clang_lifetimebound: false,
                        clang_noescape: false,
                        unknown_attr: None,
                    },
                ],
                ...
            }
            ...
        }
    );
}

#[gtest]
fn test_assumed_lifetimes_lifetime_capture_by_multiple_params() {
    let proto = ir_proto_from_assumed_lifetimes_cc(
        "void f(int& x, int& y [[clang::lifetime_capture_by(x, z)]], int& z);",
    )
    .unwrap();

    let ir = ir_testing::make_test_ir_dependency(&proto, Some("assume_lifetimes")).unwrap();
    assert_ir_matches!(
        ir,
        quote! {
            ...
            Func {
                cc_name: "f",
                ...
                params: [
                    FuncParam {
                        ...
                        identifier: "x",
                        clang_lifetime_capture_by: [],
                        clang_lifetimebound: false,
                        clang_noescape: false,
                        unknown_attr: None,
                    },
                    FuncParam {
                        ...
                        identifier: "y",
                        clang_lifetime_capture_by: [0, 2],
                        clang_lifetimebound: false,
                        clang_noescape: false,
                        unknown_attr: None,
                    },
                    FuncParam {
                        ...
                        identifier: "z",
                        clang_lifetime_capture_by: [],
                        clang_lifetimebound: false,
                        clang_noescape: false,
                        unknown_attr: None,
                    },
                ],
                ...
            }
            ...
        }
    );
}

#[gtest]
fn test_detects_formatter() {
    let proto = ir_proto_from_cc(
        r#"
        struct Foo {
          template <typename Sink>
          friend void AbslStringify(Sink&, const Foo&) {}
        };"#,
    )
    .unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();
    assert_ir_matches!(
        ir,
        quote! {
          ...
          Record {
            ...
            cc_name: "Foo",
            ...
            detected_formatter: true,
            ...
          }
          ...
        }
    );
}

#[gtest]
fn test_detects_absl_hash_value() {
    let proto = ir_proto_from_cc(
        r#"
        struct HashedByFriend {
          template <typename H>
          friend H AbslHashValue(H h, const HashedByFriend&) { return h; }
        };

        struct HashedByFreeFunction {};
        template <typename H>
        H AbslHashValue(H h, HashedByFreeFunction) { return h; }

        struct NotHashable {};

        struct HashedByConstrainedFriend {
          template <typename H>
            requires requires(H h) { H::combine(h); }
          friend H AbslHashValue(H h, const HashedByConstrainedFriend&) { return h; }
        };

        struct HashesOtherType {
          template <typename H>
          friend H AbslHashValue(H h, const NotHashable&) { return h; }
        };

        struct HashedByDeletedFriend {
          template <typename H>
          friend H AbslHashValue(H h, const HashedByDeletedFriend&) = delete;
        };

        struct HashedBySfinaeFriend {
          template <typename H, typename = typename H::NoSuchType>
          friend H AbslHashValue(H h, const HashedBySfinaeFriend&) { return h; }
        };"#,
    )
    .unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();
    for (cc_name, expected) in [
        ("HashedByFriend", quote! { AbslHashValue }),
        ("HashedByFreeFunction", quote! { AbslHashValue }),
        ("NotHashable", quote! { None }),
        ("HashedByConstrainedFriend", quote! { None }),
        ("HashesOtherType", quote! { None }),
        ("HashedByDeletedFriend", quote! { None }),
        ("HashedBySfinaeFriend", quote! { None }),
    ] {
        assert_ir_matches!(
            ir,
            quote! {
              ...
              Record {
                ...
                cc_name: #cc_name,
                ...
                detected_hasher: #expected,
                ...
              }
              ...
            }
        );
    }
}

#[gtest]
fn test_assumed_lifetimes_struct_with_explicit_binding() {
    let proto = ir_proto_from_assumed_lifetimes_cc("struct LIFETIME_PARAMS(\"a\") S { };").unwrap();

    let ir = ir_testing::make_test_ir_dependency(&proto, Some("assume_lifetimes")).unwrap();
    assert_ir_matches!(
        ir,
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
}

fn expect_constant(ir: &ir::IR) -> &ir::Constant {
    let constant = ir.items().find_map(|item| match item {
        Item::Constant(constant) => Some(constant),
        _ => None,
    });
    let Some(constant) = constant else {
        panic!("Expected a constant, none found in IR:\n{ir:#?}");
    };
    constant
}

/// Matches the `value()` of a scalar constant with the given `wrapped_value`.
fn integer_constant_value<'a>(wrapped_value: u64) -> impl Matcher<&'a ir::ConstantValue> {
    pat!(ir::ConstantValue::Integer(property!(
        &ir::IntegerConstant.wrapped_value(),
        eq(wrapped_value)
    )))
}

#[gtest]
fn test_top_level_constexpr_int() {
    let proto = ir_proto_from_cc("constexpr int x = 1;").unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();
    let constant = expect_constant(&ir);
    expect_eq!(constant.cc_name(), "x");
    expect_that!(constant.value(), integer_constant_value(1));
}

#[gtest]
fn test_top_level_constexpr_bool() {
    let proto = ir_proto_from_cc("constexpr bool x = false;").unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();
    let constant = expect_constant(&ir);
    expect_eq!(constant.cc_name(), "x");
    expect_that!(constant.value(), integer_constant_value(0));
}

/// Matches the `value()` of a scalar `float` or `double` constant with the given IEEE `bits`.
///
/// Bits are compared instead of values so that `-0.0` and NaN payloads are checked exactly.
fn float_constant_bits<'a>(bits: u64) -> impl Matcher<&'a ir::ConstantValue> {
    pat!(ir::ConstantValue::Float(property!(&ir::FloatConstant.bits(), eq(bits))))
}

#[gtest]
fn test_top_level_constexpr_float() {
    let proto = ir_proto_from_cc("constexpr float x = 1.5f;").unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();
    let constant = expect_constant(&ir);
    expect_eq!(constant.cc_name(), "x");
    expect_that!(constant.value(), float_constant_bits(1.5f32.to_bits() as u64));
    expect_true!(matches!(
        constant.type_().unwrap().variant(),
        CcTypeVariant::Primitive(Primitive::Float)
    ));
}

#[gtest]
fn test_top_level_constexpr_double() {
    let proto = ir_proto_from_cc("constexpr double x = 1.5;").unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();
    let constant = expect_constant(&ir);
    expect_eq!(constant.cc_name(), "x");
    expect_that!(constant.value(), float_constant_bits(1.5f64.to_bits()));
    expect_true!(matches!(
        constant.type_().unwrap().variant(),
        CcTypeVariant::Primitive(Primitive::Double)
    ));
}

#[gtest]
fn test_top_level_const_double() {
    // Not `constexpr`, but `const` with a constant initializer.
    let proto = ir_proto_from_cc("const double x = 0.25;").unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();
    let constant = expect_constant(&ir);
    expect_eq!(constant.cc_name(), "x");
    expect_that!(constant.value(), float_constant_bits(0.25f64.to_bits()));
}

#[gtest]
fn test_top_level_constexpr_float_initialized_from_integer() {
    // The value is converted to the type of the variable.
    let proto = ir_proto_from_cc("constexpr float x = 3;").unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();
    let constant = expect_constant(&ir);
    expect_that!(constant.value(), float_constant_bits(3.0f32.to_bits() as u64));
}

#[gtest]
fn test_top_level_constexpr_double_initialized_from_integer() {
    let proto = ir_proto_from_cc("constexpr double x = -7;").unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();
    let constant = expect_constant(&ir);
    expect_that!(constant.value(), float_constant_bits((-7.0f64).to_bits()));
    expect_true!(matches!(
        constant.type_().unwrap().variant(),
        CcTypeVariant::Primitive(Primitive::Double)
    ));
}

#[gtest]
fn test_top_level_constexpr_float_initialized_from_unrepresentable_integer() {
    // 2^24 + 1 has no exact `float` representation. The value is the one C++ converts it to
    // (2^24), not the integer.
    let proto = ir_proto_from_cc("constexpr float x = 16777217;").unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();
    let constant = expect_constant(&ir);
    expect_that!(constant.value(), float_constant_bits(16777216.0f32.to_bits() as u64));
}

#[gtest]
fn test_top_level_constexpr_floating_point_bits_are_exact() {
    // Values that a decimal literal can't (NaN payloads) or might not (signed zero, subnormals)
    // round-trip keep their exact bits.
    let proto = ir_proto_from_cc(
        r#"
        constexpr double kNegativeZero = -0.0;
        constexpr double kInfinity = __builtin_inf();
        constexpr double kNegativeInfinity = -__builtin_inf();
        constexpr double kQuietNaN = __builtin_nan("");
        constexpr double kQuietNaNWithPayload = __builtin_nan("0x1234");
        constexpr double kSignalingNaN = __builtin_nans("0x1234");
        constexpr double kSmallestSubnormal = 0x1p-1074;
        constexpr float kFloatNegativeZero = -0.0f;
        constexpr float kFloatQuietNaNWithPayload = __builtin_nanf("0x1234");
        constexpr float kFloatSmallestSubnormal = 0x1p-149f;
        "#,
    )
    .unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();
    let negative_zero = ir.constants().find(|c| c.cc_name() == "kNegativeZero").unwrap();
    expect_that!(negative_zero.value(), float_constant_bits(0x8000_0000_0000_0000));
    let infinity = ir.constants().find(|c| c.cc_name() == "kInfinity").unwrap();
    expect_that!(infinity.value(), float_constant_bits(0x7ff0_0000_0000_0000));
    let negative_infinity = ir.constants().find(|c| c.cc_name() == "kNegativeInfinity").unwrap();
    expect_that!(negative_infinity.value(), float_constant_bits(0xfff0_0000_0000_0000));
    let quiet_nan = ir.constants().find(|c| c.cc_name() == "kQuietNaN").unwrap();
    expect_that!(quiet_nan.value(), float_constant_bits(0x7ff8_0000_0000_0000));
    let quiet_nan_with_payload =
        ir.constants().find(|c| c.cc_name() == "kQuietNaNWithPayload").unwrap();
    expect_that!(quiet_nan_with_payload.value(), float_constant_bits(0x7ff8_0000_0000_1234));
    let signaling_nan = ir.constants().find(|c| c.cc_name() == "kSignalingNaN").unwrap();
    expect_that!(signaling_nan.value(), float_constant_bits(0x7ff0_0000_0000_1234));
    let smallest_subnormal = ir.constants().find(|c| c.cc_name() == "kSmallestSubnormal").unwrap();
    expect_that!(smallest_subnormal.value(), float_constant_bits(1));
    let float_negative_zero = ir.constants().find(|c| c.cc_name() == "kFloatNegativeZero").unwrap();
    expect_that!(float_negative_zero.value(), float_constant_bits(0x8000_0000));
    let float_quiet_nan_with_payload =
        ir.constants().find(|c| c.cc_name() == "kFloatQuietNaNWithPayload").unwrap();
    expect_that!(float_quiet_nan_with_payload.value(), float_constant_bits(0x7fc0_1234));
    let float_smallest_subnormal =
        ir.constants().find(|c| c.cc_name() == "kFloatSmallestSubnormal").unwrap();
    expect_that!(float_smallest_subnormal.value(), float_constant_bits(1));
}

#[gtest]
fn test_top_level_constexpr_long_double_is_unsupported() {
    let proto = ir_proto_from_cc("constexpr long double x = 1.5L;").unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();
    expect_eq!(ir.constants().count(), 0);
    assert_ir_matches!(
        ir,
        quote! { UnsupportedItem {
            name: "x", ...
            errors: [FormattedError {
                ... message: "only boolean, integer, float, double, and string_view constexpr variables are supported", ...
            }], ...
        }}
    );
}

/// A simplified `ir::ArrayValue`, for testing.
#[derive(Debug, PartialEq)]
enum TestArrayValue {
    Integers { elements: Vec<i128>, filler: Option<i128> },
    Floats { elements: Vec<u64>, filler: Option<u64> },
    Arrays { elements: Vec<TestArrayValue>, filler: Option<Box<TestArrayValue>> },
    StringLiteral(Vec<u8>),
}

fn simplify_integer(value: &ir::IntegerConstant) -> i128 {
    if value.is_negative() {
        value.wrapped_value() as i64 as i128
    } else {
        value.wrapped_value() as i128
    }
}

fn simplify_array_value(value: &ir::ArrayValue) -> TestArrayValue {
    match value.kind() {
        ir::ArrayValueKind::Integers(integers) => TestArrayValue::Integers {
            elements: integers
                .elements()
                .iter()
                .map(|element| simplify_integer(&element))
                .collect(),
            filler: integers.filler().as_ref().map(simplify_integer),
        },
        ir::ArrayValueKind::Floats(floats) => TestArrayValue::Floats {
            elements: floats.elements().iter().map(ir::FloatConstant::bits).collect(),
            filler: floats.filler().as_ref().map(ir::FloatConstant::bits),
        },
        ir::ArrayValueKind::Arrays(arrays) => TestArrayValue::Arrays {
            elements: arrays.elements().iter().map(simplify_array_value).collect(),
            filler: arrays.filler().map(|filler| Box::new(simplify_array_value(filler))),
        },
        ir::ArrayValueKind::StringLiteral(bytes) => TestArrayValue::StringLiteral(bytes.to_vec()),
    }
}

/// Returns the length of each dimension of `value`, outermost first.
fn array_dimensions(value: &ir::ArrayValue) -> Vec<u64> {
    let mut dimensions = vec![value.length()];
    if let ir::ArrayValueKind::Arrays(arrays) = value.kind() {
        // All elements, including the filler, have the same shape.
        let element = arrays.elements().iter().next().or(arrays.filler()).unwrap();
        dimensions.extend(array_dimensions(element));
    }
    dimensions
}

/// Returns the dimensions and the (simplified) value of an array constant.
fn expect_array_constant(constant: &ir::Constant) -> (Vec<u64>, TestArrayValue) {
    let ir::ConstantValue::Array(array) = constant.value() else {
        panic!("Expected an array constant, got: {constant:#?}");
    };
    (array_dimensions(array), simplify_array_value(array))
}

/// Fully initialized integer elements.
fn integer_elements(elements: &[i128]) -> TestArrayValue {
    TestArrayValue::Integers { elements: elements.to_vec(), filler: None }
}

/// Integer elements, followed by `filler`.
fn padded_integer_elements(elements: &[i128], filler: i128) -> TestArrayValue {
    TestArrayValue::Integers { elements: elements.to_vec(), filler: Some(filler) }
}

/// Array elements, followed by `filler`.
fn padded_array_elements(elements: Vec<TestArrayValue>, filler: TestArrayValue) -> TestArrayValue {
    TestArrayValue::Arrays { elements, filler: Some(Box::new(filler)) }
}

/// A char row initialized by a string literal.
fn string_literal_row(bytes: &[u8]) -> TestArrayValue {
    TestArrayValue::StringLiteral(bytes.to_vec())
}

/// Fully initialized integer elements for the given chars.
fn char_elements(bytes: &[u8]) -> TestArrayValue {
    integer_elements(&bytes.iter().map(|&b| b as i128).collect::<Vec<_>>())
}

/// Integer elements for the given chars, followed by NUL fillers.
fn padded_char_elements(bytes: &[u8]) -> TestArrayValue {
    padded_integer_elements(&bytes.iter().map(|&b| b as i128).collect::<Vec<_>>(), 0)
}

/// Fully initialized `float` elements, as their IEEE bits.
fn f32_elements(elements: &[f32]) -> TestArrayValue {
    TestArrayValue::Floats {
        elements: elements.iter().map(|f| f.to_bits() as u64).collect(),
        filler: None,
    }
}

/// `float` elements, followed by `filler`, as their IEEE bits.
fn padded_f32_elements(elements: &[f32], filler: f32) -> TestArrayValue {
    TestArrayValue::Floats {
        elements: elements.iter().map(|f| f.to_bits() as u64).collect(),
        filler: Some(filler.to_bits() as u64),
    }
}

/// Fully initialized `double` elements, as their IEEE bits.
fn f64_elements(elements: &[f64]) -> TestArrayValue {
    TestArrayValue::Floats {
        elements: elements.iter().map(|f| f.to_bits()).collect(),
        filler: None,
    }
}

/// `double` elements, followed by `filler`, as their IEEE bits.
fn padded_f64_elements(elements: &[f64], filler: f64) -> TestArrayValue {
    TestArrayValue::Floats {
        elements: elements.iter().map(|f| f.to_bits()).collect(),
        filler: Some(filler.to_bits()),
    }
}

fn array_constant_from_cc(cc: &str) -> (Vec<u64>, TestArrayValue) {
    let proto = ir_proto_from_cc(cc).unwrap();
    let ir = ir_testing::make_test_ir(&proto).unwrap();
    let constant = expect_constant(&ir);
    expect_eq!(constant.cc_name(), "x");
    expect_array_constant(constant)
}

#[gtest]
fn test_top_level_constexpr_int_array() {
    expect_eq!(
        array_constant_from_cc("constexpr int x[] = {1, -2, 3};"),
        (vec![3], integer_elements(&[1, -2, 3]))
    );
}

#[gtest]
fn test_top_level_const_array_with_filler() {
    // Not `constexpr`, but `const` with a constant initializer. Only the explicitly initialized
    // elements are recorded individually; the trailing elements are recorded as the filler.
    expect_eq!(
        array_constant_from_cc("const unsigned char x[4] = {7, 8};"),
        (vec![4], padded_integer_elements(&[7, 8], 0))
    );
}

#[gtest]
fn test_top_level_constexpr_value_initialized_array() {
    expect_eq!(
        array_constant_from_cc("constexpr int x[3] = {};"),
        (vec![3], padded_integer_elements(&[], 0))
    );
}

#[gtest]
fn test_top_level_constexpr_multidimensional_array() {
    // The last row is not explicitly initialized, and neither is the last element of the first
    // row.
    expect_eq!(
        array_constant_from_cc("constexpr int x[3][2] = {{1}, {3, 4}};"),
        (
            vec![3, 2],
            padded_array_elements(
                vec![padded_integer_elements(&[1], 0), integer_elements(&[3, 4])],
                padded_integer_elements(&[], 0)
            )
        )
    );
}

#[gtest]
fn test_top_level_constexpr_char_array_from_string_literal() {
    // The dimension includes the NUL terminator, but the row doesn't.
    expect_eq!(
        array_constant_from_cc(r#"constexpr char x[] = "ab";"#),
        (vec![3], string_literal_row(b"ab"))
    );
}

#[gtest]
fn test_top_level_constexpr_char_array_from_braced_string_literal() {
    expect_eq!(
        array_constant_from_cc(r#"constexpr char x[8] = {"a\0b"};"#),
        (vec![8], string_literal_row(b"a\0b"))
    );
}

#[gtest]
fn test_top_level_constexpr_multidimensional_char_array_from_string_literals() {
    // The last row is not explicitly initialized, so it is not a string literal row.
    expect_eq!(
        array_constant_from_cc(r#"constexpr char x[3][8] = {"NOOP", "DROP"};"#),
        (
            vec![3, 8],
            padded_array_elements(
                vec![string_literal_row(b"NOOP"), string_literal_row(b"DROP")],
                padded_char_elements(b"")
            )
        )
    );
}

#[gtest]
fn test_top_level_constexpr_char_array_from_chars() {
    // Not a string literal, so the chars are recorded as integer elements, and no room is
    // needed for a NUL terminator.
    expect_eq!(
        array_constant_from_cc("constexpr char x[] = {'a', 'b'};"),
        (vec![2], char_elements(b"ab"))
    );
}

#[gtest]
fn test_top_level_constexpr_char_array_from_chars_with_nuls() {
    // Explicitly initialized NULs are recorded.
    expect_eq!(
        array_constant_from_cc(r"constexpr char x[6] = {'a', '\0', 'b', '\0'};"),
        (vec![6], padded_char_elements(b"a\0b\0"))
    );
}

#[gtest]
fn test_top_level_constexpr_multidimensional_char_array_mixed() {
    expect_eq!(
        array_constant_from_cc(r#"constexpr char x[3][4] = {"ab", {'c', 'd', 'e', 'f'}};"#),
        (
            vec![3, 4],
            padded_array_elements(
                vec![string_literal_row(b"ab"), char_elements(b"cdef")],
                padded_char_elements(b"")
            )
        )
    );
}

#[gtest]
fn test_top_level_constexpr_unsigned_char_array_from_string_literal() {
    // Only plain `char` (`ffi_11::c_char`) uses string literal rows. The NUL terminator is not
    // explicitly initialized.
    expect_eq!(
        array_constant_from_cc(r#"constexpr unsigned char x[] = "a";"#),
        (vec![2], padded_integer_elements(&['a' as i128], 0))
    );
}

#[gtest]
fn test_top_level_constexpr_double_array() {
    // The bits of each element are kept exactly, including the sign of zero.
    let proto = ir_proto_from_cc("constexpr double x[] = {1.5, -0.0};").unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();
    let constant = expect_constant(&ir);
    expect_eq!(constant.cc_name(), "x");
    expect_eq!(expect_array_constant(constant), (vec![2], f64_elements(&[1.5, -0.0])));
    expect_true!(matches!(
        constant.type_().unwrap().variant(),
        CcTypeVariant::Primitive(Primitive::Double)
    ));
}

#[gtest]
fn test_top_level_constexpr_float_array() {
    // The 32 bits of each element are kept exactly, including the sign of zero, which must not be
    // sign-extended into the 64 bits of the IR.
    expect_eq!(
        array_constant_from_cc("constexpr float x[] = {-0.0f, 1.5f};"),
        (vec![2], f32_elements(&[-0.0, 1.5]))
    );
}

#[gtest]
fn test_top_level_constexpr_float_array_with_filler() {
    let proto = ir_proto_from_cc("constexpr float x[4] = {1.5f, 2.5f};").unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();
    let constant = expect_constant(&ir);
    expect_eq!(constant.cc_name(), "x");
    expect_eq!(expect_array_constant(constant), (vec![4], padded_f32_elements(&[1.5, 2.5], 0.0)));
    expect_true!(matches!(
        constant.type_().unwrap().variant(),
        CcTypeVariant::Primitive(Primitive::Float)
    ));
}

#[gtest]
fn test_top_level_constexpr_multidimensional_double_array() {
    // The last row is not explicitly initialized, and neither is the last element of the first
    // row.
    expect_eq!(
        array_constant_from_cc("constexpr double x[3][2] = {{1.5}, {2.5, 3.5}};"),
        (
            vec![3, 2],
            padded_array_elements(
                vec![padded_f64_elements(&[1.5], 0.0), f64_elements(&[2.5, 3.5])],
                padded_f64_elements(&[], 0.0)
            )
        )
    );
}

#[gtest]
fn test_top_level_constexpr_double_array_initialized_from_integers() {
    // Each element is converted to `double`, whether it is given as an integer or not, and so is
    // the filler.
    expect_eq!(
        array_constant_from_cc("constexpr double x[4] = {1, 2.5, -3};"),
        (vec![4], padded_f64_elements(&[1.0, 2.5, -3.0], 0.0))
    );
}

#[gtest]
fn test_top_level_constexpr_unsupported_arrays() {
    let proto = ir_proto_from_cc(
        r#"
        struct S { int i; };
        constexpr S struct_array[] = {{1}};
        constexpr long double long_double_array[] = {1.0L};
        constexpr long double multidimensional_long_double_array[1][1] = {{1.0L}};
        "#,
    )
    .unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();
    expect_eq!(ir.constants().count(), 0);
    for name in ["struct_array", "long_double_array", "multidimensional_long_double_array"] {
        assert_ir_matches!(
            ir,
            quote! { UnsupportedItem {
                name: #name, ...
                errors: [FormattedError {
                    ... message: "only C-style arrays of boolean, integer, float, and double elements are supported", ...
                }], ...
            }}
        );
    }
}

#[gtest]
fn test_top_level_constexpr_zero_length_array() {
    // A GNU extension. With no elements and no filler, the shape of nested arrays is unknown.
    let proto = ir_proto_from_cc("constexpr int x[0][2] = {};").unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();
    expect_eq!(ir.constants().count(), 0);
    assert_ir_matches!(
        ir,
        quote! { UnsupportedItem {
            name: "x", ...
            errors: [FormattedError {
                ... message: "zero-length C-style arrays are not supported", ...
            }], ...
        }}
    );
}

#[gtest]
fn test_top_level_constexpr_array_with_too_many_initialized_elements() {
    let elements = |n| vec!["1"; n].join(", ");
    let proto = ir_proto_from_cc(&format!(
        r#"
        // Up to the limit, and fillers don't count towards it.
        constexpr int at_limit[100000] = {{{}}};
        constexpr int over_limit[2][1024] = {{{{{}}}, {{1}}}};
        "#,
        elements(1024),
        elements(1024),
    ))
    .unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();
    expect_eq!(ir.constants().count(), 1);
    expect_true!(ir.constants().any(|c| c.cc_name() == "at_limit"));
    let message = "C-style array constants can have at most 1024 explicitly initialized \
                   elements, but this one has 1025. Each one is emitted in the generated \
                   bindings, which would make them slow to compile. To use this array from Rust, \
                   expose it through a function instead, e.g. one that returns an `absl::Span` \
                   or a pointer to its first element.";
    assert_ir_matches!(
        ir,
        quote! { UnsupportedItem {
            name: "over_limit", ...
            errors: [FormattedError {
                ... message: #message, ...
            }], ...
        }}
    );
}

#[gtest]
fn test_top_level_constexpr_array_with_too_large_dimension() {
    let proto = ir_proto_from_cc("constexpr char x[1ull << 31] = {};").unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();
    expect_eq!(ir.constants().count(), 0);
    assert_ir_matches!(
        ir,
        quote! { UnsupportedItem {
            name: "x", ...
            errors: [FormattedError {
                ... message: "C-style array dimension is too large", ...
            }], ...
        }}
    );
}

#[gtest]
fn test_top_level_constexpr_array_with_unrepresentable_element() {
    if !test_platform().supports_int128() {
        return;
    }
    let proto = ir_proto_from_cc("constexpr __int128 x[] = {1, (__int128)1 << 64};").unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();
    expect_eq!(ir.constants().count(), 0);
    assert_ir_matches!(
        ir,
        quote! { UnsupportedItem {
            name: "x", ...
            errors: [FormattedError {
                ... message: "value is too large to fit in 64 bits: 18446744073709551616", ...
            }], ...
        }}
    );
}

const MOCK_STD_STRING_VIEW: &str = r#"
    namespace std {
    template <typename T>
    struct char_traits {};

    template <typename T, typename Traits = char_traits<T>>
    class basic_string_view {
     public:
      constexpr basic_string_view() : data_(nullptr), size_(0) {}
      constexpr basic_string_view(const T* s)
          : data_(s), size_(__builtin_strlen(s)) {}
      constexpr basic_string_view(const T* s, unsigned long count)
          : data_(s), size_(count) {}
      constexpr basic_string_view substr(unsigned long pos, unsigned long count) const {
        return basic_string_view(data_ + pos, count);
      }
      constexpr const T* data() const { return data_; }
      constexpr unsigned long size() const { return size_; }

     private:
      const T* data_;
      unsigned long size_;
    };

    using string_view = basic_string_view<char>;
    using wstring_view = basic_string_view<wchar_t>;
    }  // namespace std
"#;

#[gtest]
fn test_top_level_constexpr_std_string_view() {
    let proto = ir_proto_from_cc(&format!(
        r#"
        {MOCK_STD_STRING_VIEW}
        constexpr std::string_view kHello = "hello";
        constexpr std::string_view kDefaultEmpty;
        constexpr std::string_view kWithEmbeddedNul("a\0b", 3);
        constexpr std::string_view kSubstring = kHello.substr(1, 3);
        constexpr char kCharArray[] = "world";
        constexpr std::string_view kFromCharArray = kCharArray;
        constexpr std::string_view kNonUtf8 = "\xff";
        struct HasCharArray {{ char chars[4]; }};
        constexpr HasCharArray kHasCharArray = {{"abc"}};
        constexpr std::string_view kFromMemberArray(kHasCharArray.chars + 1, 2);
        "#
    ))
    .unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();
    let string_views: Vec<(&str, &[u8])> = ir
        .constants()
        .filter_map(|c| match c.value() {
            ir::ConstantValue::StringView(bytes) => Some((c.cc_name().as_str(), bytes.as_slice())),
            _ => None,
        })
        .collect();
    expect_eq!(
        string_views,
        vec![
            ("kHello", &b"hello"[..]),
            ("kDefaultEmpty", &b""[..]),
            ("kWithEmbeddedNul", &b"a\0b"[..]),
            ("kSubstring", &b"ell"[..]),
            ("kFromCharArray", &b"world"[..]),
            ("kNonUtf8", &b"\xff"[..]),
            ("kFromMemberArray", &b"bc"[..]),
        ]
    );
}

#[gtest]
fn test_top_level_constexpr_standalone_absl_string_view() {
    // The contents are read through `data()` and `size()`, so the private layout doesn't matter.
    let proto = ir_proto_from_cc(
        r#"
        namespace absl {
        inline namespace lts_1 {
        class string_view {
         public:
          constexpr string_view(const char* s)
              : size_(__builtin_strlen(s)), ptr_(s) {}
          constexpr const char* data() const { return ptr_; }
          constexpr unsigned long size() const { return size_; }

         private:
          unsigned long size_;
          const char* ptr_;
        };
        }  // namespace lts_1
        }  // namespace absl

        constexpr absl::string_view x = "absl";
        "#,
    )
    .unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();
    let constant = expect_constant(&ir);
    expect_eq!(constant.cc_name(), "x");
    expect_eq!(constant.value(), &ir::ConstantValue::StringView((&b"absl"[..]).into()));
}

#[gtest]
fn test_top_level_constexpr_wstring_view_is_unsupported() {
    let proto = ir_proto_from_cc(&format!(
        r#"
        {MOCK_STD_STRING_VIEW}
        constexpr std::wstring_view x(L"wide", 4);
        "#
    ))
    .unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();
    expect_eq!(ir.constants().count(), 0);
    assert_ir_matches!(
        ir,
        quote! { UnsupportedItem {
            name: "x", ...
            errors: [FormattedError {
                ... message: "only boolean, integer, float, double, and string_view constexpr variables are supported", ...
            }], ...
        }}
    );
}

#[gtest]
fn test_top_level_constexpr_string_view_array_is_unsupported() {
    let proto = ir_proto_from_cc(&format!(
        r#"
        {MOCK_STD_STRING_VIEW}
        constexpr std::string_view x[] = {{"a", "b"}};
        "#
    ))
    .unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();
    expect_eq!(ir.constants().count(), 0);
    assert_ir_matches!(
        ir,
        quote! { UnsupportedItem {
            name: "x", ...
            errors: [FormattedError {
                ... message: "only C-style arrays of boolean, integer, float, and double elements are supported", ...
            }], ...
        }}
    );
}

#[gtest]
fn test_top_level_constexpr_string_view_from_mutable_array_is_unsupported() {
    let proto = ir_proto_from_cc(&format!(
        r#"
        {MOCK_STD_STRING_VIEW}
        char mutable_buf[] = "hello";
        constexpr std::string_view x(mutable_buf, 5);
        "#
    ))
    .unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();
    expect_eq!(ir.constants().count(), 0);
    assert_ir_matches!(
        ir,
        quote! { UnsupportedItem {
            name: "x", ...
            errors: [FormattedError {
                ... message: "string_view constant does not refer to constant characters", ...
            }], ...
        }}
    );
}

#[gtest]
fn test_only_constexpr_out_of_line_member_definitions_are_constants() {
    // A static data member that is defined `constexpr` outside its class is a constant, like one
    // that is initialized in the class. Other variables that are defined after they are declared
    // keep referring to the C++ object, as they did before out-of-line definitions were looked
    // at: their authors chose an object with an address over an `inline constexpr`.
    let proto = ir_proto_from_cc(
        r#"
        struct S {
          static const int kConstexprOutOfLine;
          static const int kConstOutOfLine;
        };
        inline constexpr int S::kConstexprOutOfLine = 5;
        inline const int S::kConstOutOfLine = 6;

        extern const int kExternThenConstexpr;
        constexpr int kExternThenConstexpr = 7;
        "#,
    )
    .unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();
    assert_ir_matches!(ir, quote! { Constant { ... rs_name: "kConstexprOutOfLine", ... } });
    assert_ir_not_matches!(ir, quote! { GlobalVar { ... rs_name: "kConstexprOutOfLine", ... } });
    // The value comes from the definition.
    let constant = ir.constants().find(|c| c.cc_name() == "kConstexprOutOfLine").unwrap();
    expect_that!(constant.value(), integer_constant_value(5));

    assert_ir_matches!(ir, quote! { GlobalVar { ... rs_name: "kConstOutOfLine", ... } });
    assert_ir_not_matches!(ir, quote! { Constant { ... rs_name: "kConstOutOfLine", ... } });
    assert_ir_matches!(ir, quote! { GlobalVar { ... rs_name: "kExternThenConstexpr", ... } });
    assert_ir_not_matches!(ir, quote! { Constant { ... rs_name: "kExternThenConstexpr", ... } });
}

#[gtest]
fn test_constexpr_out_of_line_string_view_member_definition_is_constant() {
    // The contents of an out-of-line `constexpr` `string_view` member come from its definition,
    // like its value would for an integer member.
    let proto = ir_proto_from_cc(&format!(
        r#"
        {MOCK_STD_STRING_VIEW}
        struct S {{
          static const std::string_view kName;
        }};
        inline constexpr std::string_view S::kName = "out of line";
        "#
    ))
    .unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();
    assert_ir_not_matches!(ir, quote! { GlobalVar { ... rs_name: "kName", ... } });
    let constant = ir.constants().find(|c| c.cc_name() == "kName").unwrap();
    expect_eq!(constant.value(), &ir::ConstantValue::StringView((&b"out of line"[..]).into()));
}

#[gtest]
fn test_constexpr_out_of_line_array_member_definitions_are_constants() {
    // An array's (outermost) bound may be given only by its out-of-line definition, in which case
    // the in-class declaration has an incomplete type. The dimensions and the element type of the
    // constant come from the definition.
    let proto = ir_proto_from_cc(
        r#"
        struct S {
          static const char kChars[];
          static const char kCharsWithBoundInClass[4];
          static const int kInts[];
          static const char kRows[][4];
        };
        inline constexpr char S::kChars[] = "abc";
        inline constexpr char S::kCharsWithBoundInClass[] = "abc";
        inline constexpr int S::kInts[] = {1, 2, 3};
        inline constexpr char S::kRows[][4] = {"ab", "cd"};
        "#,
    )
    .unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();
    assert_ir_not_matches!(ir, quote! { GlobalVar { ... rs_name: "kChars", ... } });
    assert_ir_not_matches!(ir, quote! { GlobalVar { ... rs_name: "kCharsWithBoundInClass", ... } });
    assert_ir_not_matches!(ir, quote! { GlobalVar { ... rs_name: "kInts", ... } });
    assert_ir_not_matches!(ir, quote! { GlobalVar { ... rs_name: "kRows", ... } });

    let chars = ir.constants().find(|c| c.cc_name() == "kChars").unwrap();
    expect_eq!(expect_array_constant(chars), (vec![4], string_literal_row(b"abc")));
    expect_true!(matches!(
        chars.type_().unwrap().variant(),
        CcTypeVariant::Primitive(Primitive::Char)
    ));

    let chars_with_bound_in_class =
        ir.constants().find(|c| c.cc_name() == "kCharsWithBoundInClass").unwrap();
    expect_eq!(
        expect_array_constant(chars_with_bound_in_class),
        (vec![4], string_literal_row(b"abc"))
    );
    expect_true!(matches!(
        chars_with_bound_in_class.type_().unwrap().variant(),
        CcTypeVariant::Primitive(Primitive::Char)
    ));

    let ints = ir.constants().find(|c| c.cc_name() == "kInts").unwrap();
    expect_eq!(expect_array_constant(ints), (vec![3], integer_elements(&[1, 2, 3])));
    expect_true!(matches!(
        ints.type_().unwrap().variant(),
        CcTypeVariant::Primitive(Primitive::Int)
    ));

    let rows = ir.constants().find(|c| c.cc_name() == "kRows").unwrap();
    expect_eq!(
        expect_array_constant(rows),
        (
            vec![2, 4],
            TestArrayValue::Arrays {
                elements: vec![string_literal_row(b"ab"), string_literal_row(b"cd")],
                filler: None
            }
        )
    );
    expect_true!(matches!(
        rows.type_().unwrap().variant(),
        CcTypeVariant::Primitive(Primitive::Char)
    ));
}

#[gtest]
fn test_unsupported_constexpr_out_of_line_member_definitions_are_unsupported() {
    // A member with an out-of-line `constexpr` definition is treated like one that is initialized
    // in the class, including when its type isn't supported for constants: here a `long double`
    // member, and a member of the class's own type (which can only be defined out of line).
    let proto = ir_proto_from_cc(
        r#"
        struct S {
          static const long double kLongDouble;
          static const S kDefault;
          int i;
        };
        inline constexpr long double S::kLongDouble = 1.5L;
        inline constexpr S S::kDefault = {1};
        "#,
    )
    .unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();
    assert_ir_matches!(ir, quote! { UnsupportedItem { name: "S::kLongDouble", ... } });
    assert_ir_matches!(ir, quote! { UnsupportedItem { name: "S::kDefault", ... } });
    assert_ir_not_matches!(ir, quote! { GlobalVar { ... rs_name: "kLongDouble", ... } });
    assert_ir_not_matches!(ir, quote! { Constant { ... rs_name: "kLongDouble", ... } });
    assert_ir_not_matches!(ir, quote! { GlobalVar { ... rs_name: "kDefault", ... } });
    assert_ir_not_matches!(ir, quote! { Constant { ... rs_name: "kDefault", ... } });
}

#[gtest]
fn test_anonymous_enum() {
    let proto = ir_proto_from_cc("enum { kFoo = 1, kBar = 2 };").unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();
    let kfoo = ir.constants().find(|c| c.cc_name() == "kFoo").unwrap();
    expect_that!(kfoo.value(), integer_constant_value(1));
    let kbar = ir.constants().find(|c| c.cc_name() == "kBar").unwrap();
    expect_that!(kbar.value(), integer_constant_value(2));
}

#[gtest]
fn test_typedef_anonymous_enum() {
    let proto = ir_proto_from_cc("typedef enum { kFoo = 1, kBar = 2 } MyEnum;").unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();
    let my_enum = ir.enums().find(|e| e.cc_name() == "MyEnum").unwrap();
    expect_eq!(my_enum.enumerators().unwrap().len(), 2);
    expect_eq!(my_enum.enumerators().unwrap()[0].identifier().identifier(), "kFoo");
    expect_eq!(my_enum.enumerators().unwrap()[1].identifier().identifier(), "kBar");

    // The typedef itself shouldn't also be emitted as a TypeAlias
    let my_enum_alias = ir.type_aliases().find(|a| a.cc_name() == "MyEnum");
    expect_that!(my_enum_alias, none());

    // Top-level constants SHOULD be emitted for backward compatibility
    let kfoo_constant = ir.constants().find(|c| c.cc_name() == "kFoo").unwrap();
    expect_that!(kfoo_constant.value(), integer_constant_value(1));
}

#[gtest]
fn test_typedef_anonymous_enum_explicit_type() {
    let proto = ir_proto_from_cc("typedef enum : unsigned char { kFoo8 = 1 } MyEnum8;").unwrap();
    let ir = ir_testing::make_test_ir(&proto).unwrap();
    let my_enum = ir.enums().find(|e| e.cc_name() == "MyEnum8").unwrap();
    expect_eq!(my_enum.enumerators().unwrap().len(), 1);
}

#[gtest]
fn test_typedef_anonymous_enum_in_namespace() {
    let proto =
        ir_proto_from_cc("namespace my_ns { typedef enum { kFooNs = 1 } MyEnumNs; }").unwrap();
    let ir = ir_testing::make_test_ir(&proto).unwrap();
    let my_enum = ir.enums().find(|e| e.cc_name() == "MyEnumNs").unwrap();
    expect_eq!(my_enum.enumerators().unwrap().len(), 1);
}

#[gtest]
fn test_typedef_anonymous_enum_alias() {
    let proto =
        ir_proto_from_cc("typedef enum { kFooA = 1 } MyEnum; typedef MyEnum MyEnumAlias;").unwrap();
    let ir = ir_testing::make_test_ir(&proto).unwrap();
    let my_enum = ir.enums().find(|e| e.cc_name() == "MyEnum").unwrap();
    expect_eq!(my_enum.enumerators().unwrap().len(), 1);

    // The second typedef MUST be emitted as a TypeAlias
    let my_enum_alias = ir.type_aliases().find(|a| a.cc_name() == "MyEnumAlias").unwrap();
    expect_eq!(my_enum_alias.cc_name(), "MyEnumAlias");
}

#[gtest]
fn test_anonymous_enum_in_record() {
    let proto = ir_proto_from_cc("struct S { enum { kFoo = 1 }; };").unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();
    let record = retrieve_record(&ir, "S");
    let constant = ir.constants().find(|c| c.cc_name() == "kFoo").unwrap();
    expect_eq!(constant.enclosing_item_id(), Some(record.id()));
    expect_that!(constant.value(), integer_constant_value(1));
}

#[gtest]
fn test_has_private_or_deleted_operator_delete() {
    let proto = ir_proto_from_cc(
        "
        struct S1 { private: void operator delete(void*); };
        struct S2 { void operator delete(void*) = delete; };
        struct S3 { void operator delete(void*); };
        struct S4 : S1 {};
        ",
    )
    .unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();
    let s1 = retrieve_record(&ir, "S1");
    expect_true!(s1.has_private_or_deleted_operator_delete());
    let s2 = retrieve_record(&ir, "S2");
    expect_true!(s2.has_private_or_deleted_operator_delete());
    let s3 = retrieve_record(&ir, "S3");
    expect_false!(s3.has_private_or_deleted_operator_delete());
    let s4 = retrieve_record(&ir, "S4");
    expect_true!(s4.has_private_or_deleted_operator_delete());
}
#[gtest]
fn test_absl_container_template_specialization_kind() {
    let proto = ir_proto_from_cc(
        "
        namespace absl {

        template <typename K, typename V>
        class flat_hash_map {};

        template <typename T>
        class flat_hash_set {};

        }  // namespace absl

        using IntFloatMap = absl::flat_hash_map<int, float>;
        using DoubleSet = absl::flat_hash_set<double>;
        ",
    )
    .unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();

    let record = retrieve_type_alias_record(&ir, "IntFloatMap");
    expect_that!(
        &record.template_specialization().map(|ts| ts.kind().clone()),
        some(pat!(TemplateSpecializationKind::AbslFlatHashMap(pat!(
            ir_generated::template_specialization::AbslFlatHashMap {
                key_type: property!(
                    &CcType.variant(),
                    pat!(CcTypeVariant::Primitive(eq(&Primitive::Int)))
                ),
                value_type: property!(
                    &CcType.variant(),
                    pat!(CcTypeVariant::Primitive(eq(&Primitive::Float)))
                ),
            }
        )))),
    );

    let record = retrieve_type_alias_record(&ir, "DoubleSet");
    expect_that!(
        &record.template_specialization().map(|ts| ts.kind().clone()),
        some(pat!(TemplateSpecializationKind::AbslFlatHashSet(pat!(
            ir_generated::template_specialization::AbslFlatHashSet {
                element_type: property!(
                    &CcType.variant(),
                    pat!(CcTypeVariant::Primitive(eq(&Primitive::Double)))
                ),
            }
        )))),
    );
}

#[gtest]
fn test_impl_debug_default_true() {
    let proto = ir_proto_from_record_impl_debug_cc("struct S {};").unwrap();

    let ir = ir_testing::make_test_ir_dependency(&proto, Some("record_impl_debug")).unwrap();
    let s = retrieve_record(&ir, "S");
    expect_true!(s.impl_debug());
}

#[gtest]
fn test_read_field_rust_body() {
    let proto = ir_proto_from_cc(
        "
        struct Inner { int v; };
        struct BaseA { long pad; };
        struct BaseB { int base_x_; };
        class S : public BaseA, public BaseB {
         public:
          int x() const { return x_; }
          int explicit_this_x() const { return this->x_; }
          Inner inner() const { return inner_; }
          friend int free_get_x(const S& s) { return s.x_; }
          friend int free_get_x_by_value(S s) { return s.x_; }
          int inherited_x() const { return base_x_; }
          friend int free_inherited_x(const S& s) { return s.base_x_; }
          int not_getter() const { return 42; }
         private:
          int x_;
          Inner inner_;
        };
        ",
    )
    .unwrap();

    let ir = make_test_ir(&proto).unwrap();
    let func_x = ir.functions().find(|f| f.rs_name() == "x").expect("should find x()");
    let body_x = func_x.rust_body().expect("x() should have a ReadField body");
    let RustBody::ReadField(g_x) = body_x else {
        panic!("expected Getter");
    };

    let func_exp = ir
        .functions()
        .find(|f| f.rs_name() == "explicit_this_x")
        .expect("should find explicit_this_x()");
    let body_exp = func_exp.rust_body().expect("explicit_this_x() should have a ReadField body");
    let RustBody::ReadField(g_exp) = body_exp else {
        panic!("expected Getter");
    };
    expect_eq!(g_x.offset, g_exp.offset);
    expect_eq!(g_x.type_, g_exp.type_);

    let func_free =
        ir.functions().find(|f| f.rs_name() == "free_get_x").expect("should find free_get_x()");
    let body_free = func_free.rust_body().expect("free_get_x() should have a ReadField body");
    let RustBody::ReadField(g_free) = body_free else {
        panic!("expected Getter");
    };
    expect_eq!(g_x.offset, g_free.offset);
    expect_eq!(g_x.type_, g_free.type_);

    let func_inner = ir.functions().find(|f| f.rs_name() == "inner").expect("should find inner()");
    let body_inner = func_inner.rust_body().expect("inner() should have a ReadField body");
    expect_true!(matches!(body_inner, RustBody::ReadField(_)));

    let func_by_val = ir
        .functions()
        .find(|f| f.rs_name() == "free_get_x_by_value")
        .expect("should find free_get_x_by_value()");
    expect_eq!(func_by_val.rust_body(), None);

    let func_inherited =
        ir.functions().find(|f| f.rs_name() == "inherited_x").expect("should find inherited_x()");
    expect_eq!(func_inherited.rust_body(), None);

    let func_free_inherited = ir
        .functions()
        .find(|f| f.rs_name() == "free_inherited_x")
        .expect("should find free_inherited_x()");
    expect_eq!(func_free_inherited.rust_body(), None);

    let func_not =
        ir.functions().find(|f| f.rs_name() == "not_getter").expect("should find not_getter()");
    expect_eq!(func_not.rust_body(), None);
}

#[gtest]
fn test_write_field_rust_body() {
    let proto = ir_proto_from_cc(
        "
        class S {
         public:
          void set_x(int x) { x_ = x; }
          void explicit_this_set_x(int x) { this->x_ = x; }
          void not_setter_const(int x) { x_ = 42; }
          void not_setter_wrong_param_count(int x, int y) { x_ = x; }
         private:
          int x_;
        };
        ",
    )
    .unwrap();

    let ir = make_test_ir(&proto).unwrap();
    let func_x = ir.functions().find(|f| f.rs_name() == "set_x").expect("should find set_x()");
    let body_x = func_x.rust_body().expect("set_x() should have a WriteField body");
    let RustBody::WriteField(s_x) = body_x else {
        panic!("expected Setter");
    };

    let func_exp = ir
        .functions()
        .find(|f| f.rs_name() == "explicit_this_set_x")
        .expect("should find explicit_this_set_x()");
    let body_exp =
        func_exp.rust_body().expect("explicit_this_set_x() should have a WriteField body");
    let RustBody::WriteField(s_exp) = body_exp else {
        panic!("expected Setter");
    };
    expect_eq!(s_x.offset, s_exp.offset);
    expect_eq!(s_x.type_, s_exp.type_);

    let func_not_const = ir
        .functions()
        .find(|f| f.rs_name() == "not_setter_const")
        .expect("should find not_setter_const()");
    expect_eq!(func_not_const.rust_body(), None);

    let func_not_param = ir
        .functions()
        .find(|f| f.rs_name() == "not_setter_wrong_param_count")
        .expect("should find not_setter_wrong_param_count()");
    expect_eq!(func_not_param.rust_body(), None);
}

#[gtest]
fn test_maybe_unused_on_record_and_field() -> Result<()> {
    let proto = ir_proto_from_cc(
        r#"
        struct [[maybe_unused]] MyStruct {
          [[maybe_unused]] int x;
        };
        "#,
    )?;
    let ir = make_test_ir(&proto)?;
    assert_ir_matches!(
        ir,
        quote! {
            Record {
                rs_name: "MyStruct",
                cc_name: "MyStruct", ...
                unknown_attr: None, ...
                fields: [Field {
                    rust_identifier: Some("x"), ...
                    type_: CcType {
                        variant: Primitive(Int), ...
                    },
                    access: Public,
                    offset: 0,
                    size: 32,
                    unknown_attr: Ok(None), ...
                }], ...
            }
        }
    );
    Ok(())
}

// `[[gnu::warn_unused]]` only enables `-Wunused-variable` diagnostics for
// unused objects of the record type (used by libc++ via `_LIBCPP_WARN_UNUSED`
// on containers such as `std::basic_string`) and does not affect ABI or layout.
#[gtest]
fn test_warn_unused_on_record() -> Result<()> {
    let proto = ir_proto_from_cc(
        r#"
        struct [[gnu::warn_unused]] WarnUnusedStruct {
          int x;
        };
        struct [[__gnu__::__warn_unused__]] LibcppWarnUnusedStruct {
          int x;
        };
        "#,
    )?;
    let ir = make_test_ir(&proto)?;
    assert_ir_matches!(
        ir,
        quote! {
            Record {
                rs_name: "WarnUnusedStruct",
                cc_name: "WarnUnusedStruct", ...
                unknown_attr: None, ...
            }
        }
    );
    assert_ir_matches!(
        ir,
        quote! {
            Record {
                rs_name: "LibcppWarnUnusedStruct",
                cc_name: "LibcppWarnUnusedStruct", ...
                unknown_attr: None, ...
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_constant_array_fields_and_bounds() {
    let proto = ir_proto_from_cc(
        r#"
        constexpr int kLen = 5;
        template <typename T, int N>
        struct TemplatedArray {
          T data[N];
        };
        struct ArrayFields {
          int ints[4];
          bool flags[2];
          double matrix[2][4];
          const int const_ints[3];
          int constexpr_arr[kLen];
          TemplatedArray<float, 6> templated;
        };
        "#,
    )
    .unwrap();

    let ir = make_test_ir(&proto).unwrap();
    assert_ir_matches!(
        ir,
        quote! {
            Record {
                rs_name: "ArrayFields",
                cc_name: "ArrayFields", ...
                fields: [
                    Field {
                        rust_identifier: Some("ints"), ...
                        type_: CcType {
                            variant: ConstantArray(ConstantArrayType {
                                num_elements: 4,
                                element_type: CcType {
                                    variant: Primitive(Int),
                                    is_const: false, ...
                                },
                            }),
                            is_const: false, ...
                        }, ...
                    },
                    Field {
                        rust_identifier: Some("flags"), ...
                        type_: CcType {
                            variant: ConstantArray(ConstantArrayType {
                                num_elements: 2,
                                element_type: CcType {
                                    variant: Primitive(Bool),
                                    is_const: false, ...
                                },
                            }),
                            is_const: false, ...
                        }, ...
                    },
                    Field {
                        rust_identifier: Some("matrix"), ...
                        type_: CcType {
                            variant: ConstantArray(ConstantArrayType {
                                num_elements: 2,
                                element_type: CcType {
                                    variant: ConstantArray(ConstantArrayType {
                                        num_elements: 4,
                                        element_type: CcType {
                                            variant: Primitive(Double),
                                            is_const: false, ...
                                        },
                                    }),
                                    is_const: false, ...
                                },
                            }),
                            is_const: false, ...
                        }, ...
                    },
                    Field {
                        rust_identifier: Some("const_ints"), ...
                        type_: CcType {
                            variant: ConstantArray(ConstantArrayType {
                                num_elements: 3,
                                element_type: CcType {
                                    variant: Primitive(Int),
                                    is_const: true, ...
                                },
                            }),
                            is_const: true, ...
                        }, ...
                    },
                    Field {
                        rust_identifier: Some("constexpr_arr"), ...
                        type_: CcType {
                            variant: ConstantArray(ConstantArrayType {
                                num_elements: 5,
                                element_type: CcType {
                                    variant: Primitive(Int),
                                    is_const: false, ...
                                },
                            }),
                            is_const: false, ...
                        }, ...
                    },
                    Field {
                        rust_identifier: Some("templated"), ...
                    },
                ], ...
            }
        }
    );
    assert_ir_matches!(
        ir,
        quote! {
            Record {
                rs_name: "__CcTemplateInst14TemplatedArrayIfLi6EE",
                cc_name: "TemplatedArray<float, 6>", ...
                fields: [
                    Field {
                        rust_identifier: Some("data"), ...
                        type_: CcType {
                            variant: ConstantArray(ConstantArrayType {
                                num_elements: 6,
                                element_type: CcType {
                                    variant: Primitive(Float),
                                    is_const: false, ...
                                },
                            }),
                            is_const: false, ...
                        }, ...
                    }
                ], ...
            }
        }
    );
}

#[gtest]
fn test_zero_length_and_incomplete_array_rejected_as_error() {
    let proto = ir_proto_from_cc(
        r#"
        struct ZeroAndFlex {
          int header;
          int zero[0];
          char flex[];
        };
        "#,
    )
    .unwrap();

    let ir = make_test_ir(&proto).unwrap();
    let rec = ir.records().find(|r| r.cc_name() == "ZeroAndFlex").unwrap();
    let zero_field = rec
        .fields()
        .iter()
        .find(|f| f.rust_identifier().map(|i| i.as_str()) == Some("zero"))
        .unwrap();
    assert!(
        matches!(zero_field.type_().variant(), ir::CcTypeVariant::Error(_)),
        "expected Error for zero[0], got {:?}",
        zero_field.type_()
    );
    let flex_field = rec
        .fields()
        .iter()
        .find(|f| f.rust_identifier().map(|i| i.as_str()) == Some("flex"))
        .unwrap();
    expect_true!(
        matches!(flex_field.type_().variant(), ir::CcTypeVariant::Error(_)),
        "expected Error for flex[], got {:?}",
        flex_field.type_()
    );
}

#[gtest]
fn test_array_parameter_decay_vs_array_ref_and_multidim_param() {
    let proto = ir_proto_from_cc(
        r#"
        using Arr = int[4];
        void decayed_param(int x[4]);
        void decayed_alias(Arr x);
        void array_ref(int (&x)[4]);
        void array_ptr(int (*x)[4]);
        void multidim_param(int x[2][4]);
        "#,
    )
    .unwrap();

    let ir = make_test_ir(&proto).unwrap();

    let f_decayed = ir.functions().find(|f| f.rs_name() == "decayed_param").unwrap();
    assert!(
        matches!(f_decayed.params()[0].type_().variant(), ir::CcTypeVariant::Pointer(_)),
        "1D array parameter should decay to Pointer, got {:?}",
        f_decayed.params()[0].type_()
    );

    let f_alias = ir.functions().find(|f| f.rs_name() == "decayed_alias").unwrap();
    assert!(
        matches!(f_alias.params()[0].type_().variant(), ir::CcTypeVariant::Pointer(_)),
        "1D array alias parameter should decay to Pointer, got {:?}",
        f_alias.params()[0].type_()
    );

    let f_ref = ir.functions().find(|f| f.rs_name() == "array_ref").unwrap();
    let ir::CcTypeVariant::Pointer(ref_ptr) = f_ref.params()[0].type_().variant() else {
        panic!("expected Pointer(LValueRef)");
    };
    assert!(matches!(ref_ptr.pointee_type().variant(), ir::CcTypeVariant::ConstantArray(_)));

    let f_ptr = ir.functions().find(|f| f.rs_name() == "array_ptr").unwrap();
    let ir::CcTypeVariant::Pointer(raw_ptr) = f_ptr.params()[0].type_().variant() else {
        panic!("expected Pointer");
    };
    assert!(matches!(raw_ptr.pointee_type().variant(), ir::CcTypeVariant::ConstantArray(_)));

    let f_multi = ir.functions().find(|f| f.rs_name() == "multidim_param").unwrap();
    let ir::CcTypeVariant::Pointer(multi_ptr) = f_multi.params()[0].type_().variant() else {
        panic!("expected outer Pointer to inner ConstantArray");
    };
    expect_true!(matches!(multi_ptr.pointee_type().variant(), ir::CcTypeVariant::ConstantArray(_)));
}

#[gtest]
fn test_constant_array_enum_and_alias_template_fields() {
    let proto = ir_proto_from_cc(
        r#"
        enum UnscopedEnum { kZero = 0, kOne = 1 };
        enum class ScopedEnum { kAlpha, kBeta };
        enum class ByteEnum : unsigned char { kLo = 1, kHi = 2 };
        using EnumRow = ScopedEnum[3];
        template <typename T, int N>
        using FixedArr = T[N];

        struct EnumArrayFields {
          UnscopedEnum unscoped[2];
          ScopedEnum scoped[3];
          ByteEnum fixed_u8[4];
          ScopedEnum matrix[2][3];
          EnumRow grid[2];
          FixedArr<int, 4> tmpl_ints;
          FixedArr<ScopedEnum, 2> tmpl_enums;
        };
        "#,
    )
    .unwrap();

    let ir = make_test_ir(&proto).unwrap();
    let unscoped_id = ir.enums().find(|e| e.cc_name() == "UnscopedEnum").unwrap().id();
    let scoped_id = ir.enums().find(|e| e.cc_name() == "ScopedEnum").unwrap().id();
    let byte_id = ir.enums().find(|e| e.cc_name() == "ByteEnum").unwrap().id();
    let row_id = ir.type_aliases().find(|t| t.cc_name() == "EnumRow").unwrap().id();

    assert_ir_matches!(
        ir,
        quote! {
            Record {
                rs_name: "EnumArrayFields",
                cc_name: "EnumArrayFields", ...
                fields: [
                    Field {
                        rust_identifier: Some("unscoped"), ...
                        type_: CcType {
                            variant: ConstantArray(ConstantArrayType {
                                num_elements: 2,
                                element_type: CcType {
                                    variant: Decl { id: ItemId(#unscoped_id), ... }, ...
                                },
                            }), ...
                        }, ...
                    },
                    Field {
                        rust_identifier: Some("scoped"), ...
                        type_: CcType {
                            variant: ConstantArray(ConstantArrayType {
                                num_elements: 3,
                                element_type: CcType {
                                    variant: Decl { id: ItemId(#scoped_id), ... }, ...
                                },
                            }), ...
                        }, ...
                    },
                    Field {
                        rust_identifier: Some("fixed_u8"), ...
                        type_: CcType {
                            variant: ConstantArray(ConstantArrayType {
                                num_elements: 4,
                                element_type: CcType {
                                    variant: Decl { id: ItemId(#byte_id), ... }, ...
                                },
                            }), ...
                        }, ...
                    },
                    Field {
                        rust_identifier: Some("matrix"), ...
                        type_: CcType {
                            variant: ConstantArray(ConstantArrayType {
                                num_elements: 2,
                                element_type: CcType {
                                    variant: ConstantArray(ConstantArrayType {
                                        num_elements: 3,
                                        element_type: CcType {
                                            variant: Decl { id: ItemId(#scoped_id), ... }, ...
                                        },
                                    }), ...
                                },
                            }), ...
                        }, ...
                    },
                    Field {
                        rust_identifier: Some("grid"), ...
                        type_: CcType {
                            variant: ConstantArray(ConstantArrayType {
                                num_elements: 2,
                                element_type: CcType {
                                    variant: Decl { id: ItemId(#row_id), ... }, ...
                                },
                            }), ...
                        }, ...
                    },
                    Field {
                        rust_identifier: Some("tmpl_ints"), ...
                        type_: CcType {
                            variant: ConstantArray(ConstantArrayType {
                                num_elements: 4,
                                element_type: CcType {
                                    variant: Primitive(Int), ...
                                },
                            }), ...
                        }, ...
                    },
                    Field {
                        rust_identifier: Some("tmpl_enums"), ...
                        type_: CcType {
                            variant: ConstantArray(ConstantArrayType {
                                num_elements: 2,
                                element_type: CcType {
                                    variant: Decl { id: ItemId(#scoped_id), ... }, ...
                                },
                            }), ...
                        }, ...
                    },
                ], ...
            }
        }
    );
}

#[gtest]
fn test_non_primitive_non_enum_arrays_rejected() {
    let proto = ir_proto_from_cc(
        r#"
        struct SubStruct { int x; };

        struct RejectedArrays {
          SubStruct structs[2];
          int* ptrs[2];
          void (*fn_ptrs[2])();
        };
        "#,
    )
    .unwrap();

    let ir = make_test_ir(&proto).unwrap();

    let rec = ir.records().find(|r| r.cc_name() == "RejectedArrays").unwrap();
    for field_name in ["structs", "ptrs", "fn_ptrs"] {
        let field = rec
            .fields()
            .iter()
            .find(|f| f.rust_identifier().map(|i| i.as_str()) == Some(field_name))
            .unwrap();
        let ir::CcTypeVariant::Error(err) = field.type_().variant() else {
            panic!("expected CcTypeVariant::Error for {field_name}, got {:?}", field.type_());
        };
        expect_that!(
            err.error.message.as_ref(),
            googletest::matchers::contains_substring(
                "C-style arrays of non-primitive, non-enum types are not yet supported"
            )
        );
    }
}

#[gtest]
fn test_static_data_members_of_nested_class_in_template_specialization() {
    let proto = ir_proto_from_cc(
        r#"
        template <typename T>
        struct Outer {
          struct Nested {
            static constexpr int kConstValue = 42;
            static T value;
          };
        };
        using OuterInt = Outer<int>;
        static_assert(sizeof(OuterInt::Nested) > 0);
        "#,
    )
    .unwrap();

    let ir = make_test_ir(&proto).unwrap();
    assert_ir_matches!(
        ir,
        quote! {
            ...
            Record {
                ...
                cc_name: "Outer<int>", ...
                children: [
                    ...
                    Record(Record {
                        rs_name: "Nested",
                        cc_name: "Nested", ...
                        children: [
                            ...
                            UnsupportedItem(UnsupportedItem {
                                name: "Outer<int>::Nested::kConstValue", ...
                                errors: [FormattedError {
                                    ...
                                    message: "static data members of class template specializations are not supported", ...
                                }], ...
                            }),
                            UnsupportedItem(UnsupportedItem {
                                name: "Outer<int>::Nested::value", ...
                                errors: [FormattedError {
                                    ...
                                    message: "static data members of class template specializations are not supported", ...
                                }], ...
                            }), ...
                        ], ...
                    }), ...
                ], ...
            } ...
        }
    );
}
#[gtest]
fn test_predefined_sugar_types() -> Result<()> {
    let header = r#"
        using SizeAlias = decltype(sizeof(0));
        using PtrDiffAlias = decltype(static_cast<const char*>(nullptr) - static_cast<const char*>(nullptr));
        constexpr auto kSizeOfInt = sizeof(int);
        constexpr auto kPtrDiff = static_cast<const int*>(nullptr) - static_cast<const int*>(nullptr);
        #define MACRO_SIZE_ZU 1zu
        #define MACRO_SIZE_UZ 1uz
        #define MACRO_SIGNED_SIZE_Z 1z
    "#;
    let proto = ir_testing::ir_proto_from_cc_dependency(
        test_platform(),
        header,
        "// empty header",
        Some("macro_constants"),
        /* kythe_annotations= */ false,
        /* carcinize= */ false,
    )?;
    let ir = ir_testing::make_test_ir_dependency(&proto, Some("macro_constants"))?;

    let expected_signed_size_primitive = match test_platform() {
        multiplatform_testing::Platform::X86Linux
        | multiplatform_testing::Platform::ArmLinux
        | multiplatform_testing::Platform::X86MacOS
        | multiplatform_testing::Platform::ArmMacOS => quote! { Primitive(Long) },
        multiplatform_testing::Platform::X86Windows => quote! { Primitive(LongLong) },
        multiplatform_testing::Platform::I686Windows => quote! { Primitive(Int) },
        other => unreachable!("unexpected platform: {other:?}"),
    };

    assert_ir_matches!(
        ir,
        quote! {
            TypeAlias {
                cc_name: "SizeAlias",
                rs_name: "SizeAlias",
                ...
                underlying_type: CcType {
                    variant: Primitive(StdSizeT),
                    is_const: false,
                    ...
                },
                ...
            }
        }
    );
    assert_ir_matches!(
        ir,
        quote! {
            TypeAlias {
                cc_name: "PtrDiffAlias",
                rs_name: "PtrDiffAlias",
                ...
                underlying_type: CcType {
                    variant: Primitive(StdPtrdiffT),
                    is_const: false,
                    ...
                },
                ...
            }
        }
    );
    assert_ir_matches!(
        ir,
        quote! {
            Constant {
                ...
                cc_name: "kSizeOfInt",
                rs_name: "kSizeOfInt",
                ...
                type_: Some(CcType {
                    variant: Primitive(StdSizeT),
                    is_const: true,
                    ...
                }),
                ...
            }
        }
    );
    assert_ir_matches!(
        ir,
        quote! {
            Constant {
                ...
                cc_name: "kPtrDiff",
                rs_name: "kPtrDiff",
                ...
                type_: Some(CcType {
                    variant: Primitive(StdPtrdiffT),
                    is_const: true,
                    ...
                }),
                ...
            }
        }
    );
    assert_ir_matches!(
        ir,
        quote! {
            Constant {
                ...
                cc_name: "MACRO_SIZE_ZU",
                rs_name: "MACRO_SIZE_ZU",
                ...
                type_: Some(CcType {
                    variant: Primitive(StdSizeT),
                    is_const: true,
                    ...
                }),
                ...
            }
        }
    );
    assert_ir_matches!(
        ir,
        quote! {
            Constant {
                ...
                cc_name: "MACRO_SIZE_UZ",
                rs_name: "MACRO_SIZE_UZ",
                ...
                type_: Some(CcType {
                    variant: Primitive(StdSizeT),
                    is_const: true,
                    ...
                }),
                ...
            }
        }
    );
    assert_ir_matches!(
        ir,
        quote! {
            Constant {
                ...
                cc_name: "MACRO_SIGNED_SIZE_Z",
                rs_name: "MACRO_SIGNED_SIZE_Z",
                ...
                type_: Some(CcType {
                    variant: #expected_signed_size_primitive,
                    is_const: true,
                    ...
                }),
                ...
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_macro_constants_with_unbalanced_brackets() {
    // Each macro is parsed on its own, up to its end, so unbalanced brackets in a macro don't
    // affect the other macros, or the rest of the header. (This is tested here rather than in a
    // golden test, because clang-format can't format a header with unbalanced brackets.)
    let unbalanced_macros = [
        ("UNBALANCED_OPEN_BRACE", "{"),
        ("UNBALANCED_CLOSE_BRACE", "}"),
        ("UNBALANCED_OPEN_PAREN", "(1"),
        ("UNBALANCED_CLOSE_PAREN", "1)"),
        ("UNBALANCED_OPEN_SQUARE", "["),
        ("UNBALANCED_CLOSE_SQUARE", "]"),
        ("UNBALANCED_OPEN_STATEMENT_EXPRESSION", "({ 1;"),
        ("UNBALANCED_CLOSE_STATEMENT_EXPRESSION", "1; })"),
        ("UNBALANCED_OPEN_LAMBDA", "[] {"),
        ("UNBALANCED_CLOSE_LAMBDA", "return 1; }()"),
        ("UNBALANCED_OPEN_TEMPLATE", "static_cast<int"),
        ("UNBALANCED_OPEN_ATTRIBUTE", "[["),
    ];
    let mut header = String::new();
    for (i, (name, expansion)) in unbalanced_macros.iter().enumerate() {
        header.push_str(&format!("#define {name} {expansion}\n#define BALANCED_{i} {i}\n"));
    }
    header.push_str("constexpr int kAfterUnbalancedMacros = 1;\n");
    let proto = ir_testing::ir_proto_from_cc_dependency(
        test_platform(),
        &header,
        "// empty header",
        Some("macro_constants"),
        /* kythe_annotations= */ false,
        /* carcinize= */ false,
    )
    .unwrap();

    let ir = ir_testing::make_test_ir(&proto).unwrap();
    let is_bound = |name: &str| ir.constants().any(|c| c.cc_name() == name);
    let bound_unbalanced_macros: Vec<&str> =
        unbalanced_macros.iter().map(|(name, _)| *name).filter(|name| is_bound(name)).collect();
    expect_that!(bound_unbalanced_macros, is_empty());
    let unbound_balanced_macros: Vec<String> = (0..unbalanced_macros.len())
        .map(|i| format!("BALANCED_{i}"))
        .filter(|name| !is_bound(name))
        .collect();
    expect_that!(unbound_balanced_macros, is_empty());
    expect_true!(is_bound("kAfterUnbalancedMacros"));
}

#[gtest]
fn test_param_noescape() {
    let proto = ir_proto_from_cc(
        r#"
        void f([[clang::noescape]] int* p, int* q);
        "#,
    )
    .unwrap();
    let ir = ir_testing::make_test_ir(&proto).unwrap();
    let func = retrieve_func(&ir, "f");
    let params = func.params();
    expect_eq!(params[0].identifier(), "p");
    expect_true!(params[0].clang_noescape());
    // The attribute is still reported as unknown: nothing reads the field yet.
    expect_eq!(params[0].unknown_attr(), Some("clang::noescape"));
    expect_eq!(params[1].identifier(), "q");
    expect_true!(!params[1].clang_noescape());
    expect_eq!(params[1].unknown_attr(), None);
}

#[gtest]
fn test_param_noescape_assumed_lifetimes() {
    let proto = ir_proto_from_assumed_lifetimes_cc(
        "int& f(int& x [[clang::lifetimebound]], [[clang::noescape]] int& y, int& z);",
    )
    .unwrap();
    let ir = ir_testing::make_test_ir_dependency(&proto, Some("assume_lifetimes")).unwrap();
    let func = retrieve_func(&ir, "f");
    let params = func.params();
    expect_true!(params[0].clang_lifetimebound());
    expect_true!(!params[0].clang_noescape());
    expect_true!(!params[1].clang_lifetimebound());
    expect_true!(params[1].clang_noescape());
    expect_true!(!params[2].clang_noescape());
}

#[gtest]
fn test_param_noescape_ignored_attr() {
    let proto = ir_proto_from_cc(
        r#"
        void f([[clang::annotate("crubit_unsafe_ignore_attr", "clang::noescape")]]
               [[clang::noescape]] int* p);
        "#,
    )
    .unwrap();
    let ir = ir_testing::make_test_ir(&proto).unwrap();
    let func = retrieve_func(&ir, "f");
    let params = func.params();
    expect_true!(!params[0].clang_noescape());
    expect_eq!(params[0].unknown_attr(), None);
}

/// Ignoring `clang::noescape` on a parameter that doesn't have it is a no-op: the parameter is
/// not noescape.
#[gtest]
fn test_param_noescape_ignored_attr_without_noescape() {
    let proto = ir_proto_from_cc(
        r#"
        void f([[clang::annotate("crubit_unsafe_ignore_attr", "clang::noescape")]] int* p);
        "#,
    )
    .unwrap();
    let ir = ir_testing::make_test_ir(&proto).unwrap();
    let func = retrieve_func(&ir, "f");
    let params = func.params();
    expect_true!(!params[0].clang_noescape());
    expect_eq!(params[0].unknown_attr(), None);
}
#[gtest]
fn test_absl_function_ref() {
    let proto = multiplatform_ir_testing::ir_proto_from_cc(
        r#"
        #pragma clang diagnostic push
        #pragma clang diagnostic ignored "-Wunused-template"
        namespace absl {
            template <typename Sig> class FunctionRef {};
        }
        using FnMutRef = absl::FunctionRef<int(int)>;
        #pragma clang diagnostic pop
        "#,
    )
    .unwrap();
    let ir = ir_testing::make_test_ir(&proto).unwrap();
    assert_ir_matches!(
        ir,
        quote! {
            Record {
                ...
                cc_name: "absl::FunctionRef<int (int)>",
                ...
                ...
            }
        }
    );
}

#[gtest]
fn test_rs_fn_ref() {
    let proto = multiplatform_ir_testing::ir_proto_from_cc(
        r#"
        #pragma clang diagnostic push
        #pragma clang diagnostic ignored "-Wunused-template"
        namespace rs {
            template <typename Sig> class FnRef {};
        }
        using MyFnRef = rs::FnRef<int(int)>;
        #pragma clang diagnostic pop
        "#,
    )
    .unwrap();
    let ir = ir_testing::make_test_ir(&proto).unwrap();
    assert_ir_matches!(
        ir,
        quote! {
            Record {
                ...
                cc_name: "rs::FnRef<int (int)>",
                ...
                ...
            }
        }
    );
}

#[gtest]
fn test_std_function_ref() {
    let proto = multiplatform_ir_testing::ir_proto_from_cc(
        r#"
        #pragma clang diagnostic push
        #pragma clang diagnostic ignored "-Wunused-template"
        namespace std {
            template <typename Sig> class function_ref {};
        }
        using StdFnRef = std::function_ref<int(int)>;
        #pragma clang diagnostic pop
        "#,
    )
    .unwrap();
    let ir = ir_testing::make_test_ir(&proto).unwrap();
    assert_ir_matches!(
        ir,
        quote! {
            Record {
                ...
                cc_name: "std::function_ref<int (int)>",
                ...
                ...
            }
        }
    );
}

#[gtest]
fn test_record_field_explicit_lifetimes_collected_from_private_and_public_fields() {
    let proto = ir_proto_from_assumed_lifetimes_cc(
        r#"
        class MixedFields {
          const int* $a priv_p_;
          const int* $a dup_p_;
         public:
          const int* $b pub_p_;
        };
        "#,
    )
    .unwrap();
    let ir = ir_testing::make_test_ir_dependency(&proto, Some("assume_lifetimes")).unwrap();
    let record = retrieve_record(&ir, "MixedFields");
    let lifetimes: Vec<&str> =
        record.field_explicit_lifetimes().iter().map(|s| s.as_str()).collect();
    expect_eq!(lifetimes, vec!["a", "b"]);
}

#[gtest]
fn test_noreturn_attributes_are_known() {
    let proto = ir_proto_from_cc(
        r#"
        [[noreturn]] void Cxx11NoReturn();
        __attribute__((noreturn)) void GnuNoReturn();
        _Noreturn void C11NoReturn();
        "#,
    )
    .unwrap();
    let ir = make_test_ir(&proto).unwrap();
    for name in ["Cxx11NoReturn", "GnuNoReturn", "C11NoReturn"] {
        let func = retrieve_func(&ir, name);
        expect_true!(func.is_noreturn(), "expected {name} to have is_noreturn=true");
        expect_eq!(func.unknown_attr(), None, "expected {name} to have unknown_attr=None");
    }
}

#[gtest]
fn test_cold_and_hot_attributes_are_ignored() {
    let proto = ir_proto_from_cc(
        r#"
        [[gnu::cold]] void Cxx11Cold();
        __attribute__((cold)) void GnuCold();
        [[gnu::hot]] void Cxx11Hot();
        __attribute__((hot)) void GnuHot();
        "#,
    )
    .unwrap();
    let ir = make_test_ir(&proto).unwrap();
    for name in ["Cxx11Cold", "GnuCold", "Cxx11Hot", "GnuHot"] {
        let func = retrieve_func(&ir, name);
        expect_eq!(func.unknown_attr(), None, "expected {name} to have unknown_attr=None");
    }
}
