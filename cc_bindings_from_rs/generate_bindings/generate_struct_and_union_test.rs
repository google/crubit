// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#![feature(rustc_private)]

use quote::quote;
use test_helpers::{test_format_item, test_format_item_with_features, test_generated_bindings};
use token_stream_matchers::{
    assert_cc_matches, assert_cc_not_matches, assert_rs_matches, assert_rs_not_matches,
};

/// The `test_generated_bindings_struct` test covers only a single example
/// of an ADT (struct/enum/union) that should get a C++ binding.
/// Additional coverage of how items are formatted is provided by
/// `test_format_item_..._struct_...`, `test_format_item_..._enum_...`,
/// and `test_format_item_..._union_...` tests.
///
/// We don't want to duplicate coverage already provided by
/// `test_format_item_struct_with_fields`, but we do want to verify that
/// * `format_crate` will actually find and process the struct (`test_format_item_...` doesn't cover
///   this aspect - it uses a test-only `find_def_id_by_name` instead)
/// * The actual shape of the bindings still looks okay at this level.
#[test]
fn test_generated_bindings_struct() {
    let test_src = r#"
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
                namespace rust_out {
                    ...
                    struct CRUBIT_INTERNAL_RUST_TYPE(":: rust_out :: Point") [[clang::trivial_abi]] Point final {
                        // No point replicating test coverage of
                        // `test_format_item_struct_with_fields`.
                        ...
                    };
                    static_assert(sizeof(::rust_out::Point) == 8, ...);
                    static_assert(alignof(::rust_out::Point) == 4, ...);
                    ... // Other static_asserts are covered by
                        // `test_format_item_struct_with_fields`
                }  // namespace rust_out
            }
        );
        assert_rs_matches!(
            bindings.cc_api_impl,
            quote! {
                // No point replicating test coverage of
                // `test_format_item_struct_with_fields`.
                const _: () = assert!(::core::mem::size_of::<::rust_out::Point>() == 8);
                const _: () = assert!(::core::mem::align_of::<::rust_out::Point>() == 4);
                const _: () = assert!(::core::mem::offset_of!(::rust_out::Point, x) == 0);
                const _: () = assert!(::core::mem::offset_of!(::rust_out::Point, y) == 4);
            }
        );
    });
}

#[test]
fn test_format_bridged_type_in_generic_types() {
    let test_src = r#"
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type = cpp_ns::CppType")]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: include_path = cpp_ns/cpp_type.h")]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: rust_to_cpp_converter = convert_rust_to_cpp_type")]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_to_rust_converter = convert_cpp_to_rust_type")]
            pub struct RustType {
                pub x: i32,
            }

            #[unsafe(no_mangle)]
            pub fn foo(_: Box<RustType>) {}

            #[unsafe(no_mangle)]
            pub fn bar(_: Option<Box<Result<RustType, ()>>>) {}
    "#;
    test_format_item(test_src, "foo", |result| {
        let err = result.unwrap_err();
        assert_eq!(
            err,
            "Error handling parameter #0 of type `std::boxed::Box<RustType>`: \
            Template arguments do not support bridgeable types"
        );
    });

    test_format_item(test_src, "bar", |result| {
        let err = result.unwrap_err();
        assert_eq!(
            err,
            "Error handling parameter #0 of type \
            `std::option::Option<std::boxed::Box<std::result::Result<RustType, ()>>>`: \
            Template arguments do not support bridgeable types"
        );
    });
}

#[test]
fn test_format_struct_cpp_name() {
    let test_src = r#"
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_name=Bar")]
            pub struct Foo {
                pub x: i32,
            }
        "#;
    test_format_item(test_src, "Foo", |result| {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        assert!(!main_api.prereqs.is_empty());

        assert_rs_matches!(
            result.rs_details.tokens,
            quote! {
                const _: () = assert!(::core::mem::size_of::<::rust_out::Foo>() == 4);
                const _: () = assert!(::core::mem::align_of::<::rust_out::Foo>() == 4);
                const _: () = assert!(::core::mem::offset_of!(::rust_out::Foo, x) == 0);
            }
        );

        assert_cc_matches!(
            main_api.tokens,
            quote! {
                struct CRUBIT_INTERNAL_RUST_TYPE(":: rust_out :: Foo")
                [[clang::trivial_abi]] Bar final
            }
        );
    });
}

#[test]
fn test_format_struct_cpp_name_with_kythe_annotations() {
    let test_src = r#"
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_name=Bar")]
            pub struct Foo {
                pub x: i32,
            }
        "#;
    test_format_item_with_features(
        test_src,
        "Foo",
        crubit_feature::CrubitFeature::Supported,
        /* with_kythe_annotations= */ true,
        |result| {
            let result = result.unwrap().unwrap();
            let main_api = &result.main_api;
            let comment =
                "CRUBIT_ANNOTATE: cpp_name=Bar\n\nGenerated from: <crubit_unittests.rs>;l=3";
            let field_comment = "Generated from: <crubit_unittests.rs>;l=4";
            assert_cc_matches!(
                main_api.tokens,
                quote! {
                    __CAPTURE_TAG__ "<crubit_unittests.rs>" "97" "100"
                    __COMMENT__ #comment
                    struct CRUBIT_INTERNAL_RUST_TYPE(":: rust_out :: Foo")
                    [[clang::trivial_abi]] __CAPTURE_BEGIN__ Bar __CAPTURE_END__ final {
                      ...
                      __CAPTURE_TAG__ "<crubit_unittests.rs>" "123" "124"
                      __COMMENT__ #field_comment
                      ::std :: int32_t __CAPTURE_BEGIN__ x __CAPTURE_END__ {};
                      ...
                    };
                }
            );
        },
    );
}

#[test]
fn test_format_item_generic_struct_without_feature() {
    let test_src = r#"
            pub struct Point<T> {
                pub x: T,
                pub y: T,
            }
        "#;
    test_format_item(test_src, "Point", |result| {
        let err = result.unwrap_err();
        assert_eq!(
            err,
            "crubit.rs/errors/unsupported_type: Generic types are not supported yet (b/259749095)"
        );
    });
}

#[test]
fn test_format_item_generic_struct() {
    let test_src = r#"
            pub struct Point<T> {
                pub x: T,
                pub y: T,
            }
        "#;
    test_format_item_with_features(
        test_src,
        "Point",
        crubit_feature::CrubitFeature::Supported | crubit_feature::CrubitFeature::Generics,
        /* with_kythe_annotations= */ false,
        |result| {
            let result = result.unwrap().unwrap();
            let main_api = &result.main_api;
            assert_cc_matches!(
                main_api.tokens,
                quote! {
                    template <typename T>
                    struct Point {
                        static_assert(false, "This template can only be used via a specialization");
                    };
                }
            );
        },
    );
}

#[test]
fn test_format_item_unsupported_lifetime_generic_struct() {
    let test_src = r#"
            pub struct Point<'a> {
                pub x: &'a i32,
                pub y: &'a i32,
            }

            impl<'a> Point<'a> {
                // Some lifetimes are bound at the `impl` / `struct` level (the lifetime is
                // hidden underneath the `Self` type), and some at the `fn` level.
                pub fn new<'b, 'c>(_x: &'b i32, _y: &'c i32) -> Self { unimplemented!() }
            }
        "#;
    test_format_item(test_src, "Point", |result| {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        assert!(!main_api.prereqs.is_empty());

        assert_cc_matches!(
            main_api.tokens,
            quote! {
                struct CRUBIT_INTERNAL_RUST_TYPE(":: rust_out :: Point < { 'a } >")
                $lifetime_params("a") alignas(8)
                [[clang::trivial_abi]] Point final
                {
                 public:
                  ...
                  static ::rust_out::Point new_(
                    ::std::int32_t const* $b crubit_nonnull _x,
                    ::std::int32_t const* $c crubit_nonnull _y);
                  ...
                };
            }
        );
    });
}

#[test]
fn test_format_item_generic_enum() {
    let test_src = r#"
            pub enum Point<T> {
                Cartesian{x: T, y: T},
                Polar{angle: T, dist: T},
            }
        "#;
    test_format_item_with_features(
        test_src,
        "Point",
        crubit_feature::CrubitFeature::Supported | crubit_feature::CrubitFeature::Generics,
        /* with_kythe_annotations= */ false,
        |result| {
            let result = result.unwrap().unwrap();
            let main_api = &result.main_api;
            assert_cc_matches!(
                main_api.tokens,
                quote! {
                    template <typename T>
                    struct Point {
                        static_assert(false, "This template can only be used via a specialization");
                    };
                }
            );
        },
    );
}

#[test]
fn test_format_item_generic_union() {
    let test_src = r#"
            pub union SomeUnion<T> {
                pub x: std::mem::ManuallyDrop<T>,
                pub y: i32,
            }
        "#;
    test_format_item_with_features(
        test_src,
        "SomeUnion",
        crubit_feature::CrubitFeature::Supported | crubit_feature::CrubitFeature::Generics,
        /* with_kythe_annotations= */ false,
        |result| {
            let result = result.unwrap().unwrap();
            let main_api = &result.main_api;
            assert_cc_matches!(
                main_api.tokens,
                quote! {
                    template <typename T>
                    union SomeUnion {
                        static_assert(false, "This template can only be used via a specialization");
                    };
                }
            );
        },
    );
}

#[test]
fn test_format_item_enum_with_one_byte_size() {
    let test_src = r#"
            #[derive(Clone, Copy)]
            pub enum StringType {
                Literal,
                NotLiteral,
            }
        "#;
    // The input above used to crash (tag size is 8 bytes - size of an `usize`, but
    // the ADT size is only 1 byte).  This test just makes sure that this input no
    // longer triggers a crash (i.e. there is intentionally no other
    // verification).
    test_format_item(test_src, "StringType", |result| {
        result.unwrap().unwrap();
    });
}

#[test]
fn test_format_item_unsupported_struct_with_name_that_is_reserved_keyword() {
    let test_src = r#"
            #[allow(non_camel_case_types)]
            pub struct reinterpret_cast {
                pub x: i32,
                pub y: i32,
            }
        "#;
    test_format_item(test_src, "reinterpret_cast", |result| {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        assert_cc_matches!(
            main_api.tokens,
            quote! {
                struct ... reinterpret_cast_ final
            }
        );
    });
}

/// This test verifies that `generate_trait_thunks(..., drop_trait_id,
/// ...).expect(...)` won't panic - the `generate_adt_core` needs to
/// verify that formatting of the fully qualified C++ name of the struct
/// works fine.
#[test]
fn test_format_item_unsupported_struct_with_custom_drop_impl_in_reserved_name_module() {
    let test_src = r#"
            // This mimics the name of a public module used by
            // `icu_locid` in `extensions/mod.rs`.
            pub mod private {
                #[derive(Default)]
                pub struct SomeStruct {
                    pub x: i32,
                    pub y: i32,
                }

                impl Drop for SomeStruct {
                    fn drop(&mut self) {}
                }
            }
        "#;
    test_format_item(test_src, "SomeStruct", |result| {
        let result = result.unwrap().unwrap();
        let cc_details = &result.cc_details;
        assert_cc_matches!(
            cc_details.tokens,
            quote! {
                ::rust_out::private_::SomeStruct
            }
        );
    });
}

/// This test covers how ZSTs (zero-sized-types) are handled.
/// https://doc.rust-lang.org/reference/items/structs.html refers to this kind of struct as a
/// "unit-like struct".
#[test]
fn test_format_item_unsupported_struct_zero_sized_type_with_no_fields() {
    let test_src = r#"
            pub struct ZeroSizedType1;
            pub struct ZeroSizedType2();
            pub struct ZeroSizedType3{}
        "#;
    for name in ["ZeroSizedType1", "ZeroSizedType2", "ZeroSizedType3"] {
        test_format_item(test_src, name, |result| {
            let err = result.unwrap_err();
            assert_eq!(err, "Zero-sized types (ZSTs) are not supported (b/258259459)");
        });
    }
}

#[test]
fn test_format_item_unsupported_struct_with_only_zero_sized_type_fields() {
    let test_src = r#"
            pub struct ZeroSizedType;
            pub struct SomeStruct {
                pub zst1: ZeroSizedType,
                pub zst2: ZeroSizedType,
            }
        "#;
    test_format_item(test_src, "SomeStruct", |result| {
        let err = result.unwrap_err();
        assert_eq!(err, "Zero-sized types (ZSTs) are not supported (b/258259459)",);
    });
}

#[test]
fn test_format_item_struct_with_dynamically_sized_field() {
    let test_src = r#"
            #![allow(dead_code)]
            pub struct DynamicallySizedStruct {
                /// Having a non-ZST field avoids hitting the following error:
                /// "Zero-sized types (ZSTs) are not supported (b/258259459)"
                _non_zst_field: f32,
                _dynamically_sized_field: [i32],
            }
        "#;
    test_format_item(test_src, "DynamicallySizedStruct", |result| {
        let err = result.unwrap_err();
        assert_eq!(err, "Bindings for dynamically sized types are not supported.");
    });
}

#[test]
fn test_format_item_struct_fields_with_doc_comments() {
    let test_src = r#"
            pub struct SomeStruct {
                /// Documentation of `successful_field`.
                pub successful_field: i32,

                /// Documentation of `unsupported_field`.
                pub unsupported_field: std::mem::ManuallyDrop<i64>,
            }
        "#;
    test_format_item(test_src, "SomeStruct", |result| {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        let comment_for_successful_field = " Documentation of `successful_field`.";
        let comment_for_unsupported_field = "Field type has been replaced with a blob of bytes: \
             Generic types are not supported yet (b/259749095)";
        assert_cc_matches!(
            main_api.tokens,
            quote! {
                ...
                struct ... SomeStruct final {
                    ...
                    private:
                        __COMMENT__ #comment_for_unsupported_field
                        ::std::array<unsigned char, 8> unsupported_field;
                    public:
                        union {
                            __COMMENT__ #comment_for_successful_field
                            ::std::int32_t successful_field;
                        };
                        ...
                    private:
                        static void __crubit_field_offset_assertions();
                };
                ...
            }
        );
    });
}

#[test]
fn test_format_item_enum_with_kythe_annotations() {
    let test_src = r#"
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_enum=enum class")]
            #[repr(transparent)]
            pub struct SomeEnum(i32);
            impl SomeEnum {
                pub const VARIANT_0: SomeEnum = SomeEnum(0);
                pub const VARIANT_1: SomeEnum = SomeEnum(1);
                pub const VARIANT_2: SomeEnum = SomeEnum(2);
            }
        "#;
    test_format_item_with_features(
        test_src,
        "SomeEnum",
        crubit_feature::CrubitFeature::Supported,
        /* with_kythe_annotations= */ true,
        |result| {
            let result = result.unwrap().unwrap();
            let main_api = &result.main_api;
            let comment =
                "CRUBIT_ANNOTATE: cpp_enum=enum class\n\nGenerated from: <crubit_unittests.rs>;l=4";
            let provenance_0 = quote! { __CAPTURE_TAG__ "<crubit_unittests.rs>" "206" "215" __COMMENT__ "Generated from: <crubit_unittests.rs>;l=6" };
            let provenance_1 = quote! { __CAPTURE_TAG__ "<crubit_unittests.rs>" "267" "276" __COMMENT__ "Generated from: <crubit_unittests.rs>;l=7" };
            let provenance_2 = quote! { __CAPTURE_TAG__ "<crubit_unittests.rs>" "328" "337" __COMMENT__ "Generated from: <crubit_unittests.rs>;l=8" };
            assert_cc_matches!(
                main_api.tokens,
                quote! {
                    ...
                    __CAPTURE_TAG__ "<crubit_unittests.rs>" "137" "145" __COMMENT__ #comment
                    enum class CRUBIT_INTERNAL_RUST_TYPE(...) __CAPTURE_BEGIN__ SomeEnum __CAPTURE_END__
                    ... {
                    ... #provenance_0 __CAPTURE_BEGIN__ VARIANT_0 __CAPTURE_END__ = ...
                    ... #provenance_1 __CAPTURE_BEGIN__ VARIANT_1 __CAPTURE_END__ = ...
                    ... #provenance_2 __CAPTURE_BEGIN__ VARIANT_2 __CAPTURE_END__ = ...
                    }
                    ...
                }
            );
        },
    );
}

/// This test covers how zero-variant enums are handled.  See also
/// https://doc.rust-lang.org/reference/items/enumerations.html#zero-variant-enums
#[test]
fn test_format_item_unsupported_enum_zero_variants() {
    let test_src = r#"
            pub enum ZeroVariantEnum {}
        "#;
    test_format_item(test_src, "ZeroVariantEnum", |result| {
        let err = result.unwrap_err();
        assert_eq!(err, "Zero-sized types (ZSTs) are not supported (b/258259459)");
    });
}

#[test]
fn test_format_item_doc_comments_union() {
    let test_src = r#"
        /// Doc for some union.
        pub union SomeUnionWithDocs {
            /// Doc for a field in a union.
            pub i: i32,
            pub f: f64
        }
    "#;
    test_format_item(test_src, "SomeUnionWithDocs", |result| {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        let comment = " Doc for some union.";
        assert_cc_matches!(
            main_api.tokens,
            quote! {
                __COMMENT__ #comment
                union ... SomeUnionWithDocs final {
                    ...
                }
                ...
            }
        );
    });
}

#[test]
fn test_format_item_doc_comments_enum() {
    let test_src = r#"
        /** Doc for some enum. */
        pub enum SomeEnumWithDocs {
            Kind1(i32),
        }
    "#;
    test_format_item(test_src, "SomeEnumWithDocs", |result| {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        let comment = " Doc for some enum. ";
        assert_cc_matches!(
            main_api.tokens,
            quote! {
                __COMMENT__ #comment
                struct ... SomeEnumWithDocs final {
                    ...
                }
                ...
            }
        );
    });
}

#[test]
fn test_format_item_doc_comments_struct() {
    let test_src = r#"
        #![allow(dead_code)]
        #[doc = "Doc for some struct."]
        pub struct SomeStructWithDocs {
            #[doc = "Doc for first field."]
            some_field : i32,
        }
    "#;
    test_format_item(test_src, "SomeStructWithDocs", |result| {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        let comment = "Doc for some struct.";
        assert_cc_matches!(
            main_api.tokens,
            quote! {
                __COMMENT__ #comment
                struct ... SomeStructWithDocs final {
                    ...
                }
                ...
            }
        );
    });
}

#[test]
fn test_format_item_doc_comments_tuple_struct() {
    let test_src = r#"
        #![allow(dead_code)]

        /// Doc for some tuple struct.
        pub struct SomeTupleStructWithDocs(i32);
    "#;
    test_format_item(test_src, "SomeTupleStructWithDocs", |result| {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        let comment = " Doc for some tuple struct.";
        assert_cc_matches!(
            main_api.tokens,
            quote! {
                __COMMENT__ #comment
                struct ... SomeTupleStructWithDocs final {
                    ...
                }
                ...
            },
        );
    });
}

#[test]
#[should_panic]
fn test_cpp_enum_fails_if_not_repr_transparent() {
    let test_src = r#"
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_enum=enum class")]
    pub struct Color(i32);

    impl Color {
        pub const RED: Color = Color(0);
        pub const BLUE: Color = Color(2);
    }
    "#;

    test_format_item(test_src, "Color", |_result| {});
}

#[test]
#[should_panic]
fn test_cpp_enum_fails_if_implements_method() {
    let test_src = r#"
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_enum=enum class")]
    #[repr(transparent)]
    pub struct Color(i32);

    impl Color {
        pub const RED: Color = Color(0);
        pub const BLUE: Color = Color(2);

        pub fn f(&self) -> i32 {
            0
        }
    }
    "#;

    test_format_item(test_src, "Color", |_result| {});
}

#[test]
fn test_cpp_enum_fails_for_rust_union() {
    let test_src = r#"
    #![feature(transparent_unions)]

    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_enum=enum class")]
    #[repr(transparent)]
    pub union Color {
        value: i32,
    }
    "#;

    test_format_item(test_src, "Color", |result| {
        assert_cc_matches!(
            result.unwrap().unwrap().main_api.tokens,
            quote! {
                ...
                __COMMENT__ "CRUBIT_ANNOTATE: cpp_enum=enum class"
                union CRUBIT_INTERNAL_RUST_TYPE(":: rust_out :: Color") Color : ::std::int32_t {};
                ...
            }
        );
    });
}

#[test]
#[should_panic]
fn test_cpp_enum_fails_for_rust_enum() {
    let test_src = r#"
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_enum=enum class")]
    #[repr(transparent)]
    enum Color {
        Value(i32),
    }
    "#;

    test_format_item(test_src, "Color", |_result| {});
}

#[test]
fn test_cpp_enum_fails_for_generic_struct() {
    let test_src = r#"
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_enum=enum class")]
    #[repr(transparent)]
    pub struct Color<T>(pub T);
    "#;

    test_format_item_with_features(
        test_src,
        "Color",
        crubit_feature::CrubitFeature::Supported | crubit_feature::CrubitFeature::Generics,
        /* with_kythe_annotations= */ false,
        |result| {
            let err = result.unwrap_err();
            assert_eq!(err, "`cpp_enum` structs cannot be generic");
        },
    );
}

#[test]
fn test_repr_c_union_unknown_fields() {
    let test_src = r#"
    #[repr(C)]
    pub union SomeUnion {
        pub z: std::mem::ManuallyDrop<i64>,
    }

    const _: () = assert!(std::mem::size_of::<SomeUnion>() == 8);
    const _: () = assert!(std::mem::align_of::<SomeUnion>() == 8);
    "#;

    test_format_item(test_src, "SomeUnion", |result| {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        assert!(!main_api.prereqs.is_empty());
        assert_cc_matches!(
            main_api.tokens,
            quote! {
                ...
                union CRUBIT_INTERNAL_RUST_TYPE(...) alignas(8) [[clang::trivial_abi]] SomeUnion final {
                    public:
                        ...
                    private:
                        __COMMENT__ "Field type has been replaced with a blob of bytes: Generic types are not supported yet (b/259749095)"
                        ::std::array<unsigned char, 8> z;
                    ...
                };
            }
        );
        assert_cc_matches!(
            result.cc_details.tokens,
            quote! {
                static_assert(sizeof(::rust_out::SomeUnion) == 8, ...);
                static_assert(alignof(::rust_out::SomeUnion) == 8, ...);
                ...
            }
        );
        assert_rs_matches!(
            result.rs_details.tokens,
            quote! {
                const _: () = assert!(::core::mem::size_of::<::rust_out::SomeUnion>() == 8);
                const _: () = assert!(::core::mem::align_of::<::rust_out::SomeUnion>() == 8);
                const _: () = assert!( ::core::mem::offset_of!(::rust_out::SomeUnion, z) == 0);
            }
        );
    })
}

#[test]
fn test_format_cpp_name_for_struct() {
    let test_src = r#"
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=cpp_ns::CppType")]
            pub struct RustType {
                pub x: i32,
            }
        "#;
    test_format_item(test_src, "RustType", |result| {
        // Types mapped to an existing C++ type silently generate nothing.
        assert!(result.unwrap().is_none());
    });
}

#[test]
fn test_must_use_attr_for_struct_no_msg() {
    let test_src = r#"
    #[must_use]
    pub struct SomeStruct {
        pub x: u32,
        pub y: u32,
    }"#;

    test_format_item(test_src, "SomeStruct", |result| {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        assert!(!main_api.prereqs.is_empty());
        assert_cc_matches!(
            main_api.tokens,
            quote! {
                ...
                struct ... [[nodiscard]] ... SomeStruct final {
                    ...
                };
            }
        )
    })
}

#[test]
fn test_format_item_rename_field_with_conflicting_name() {
    let test_src = r#"
    pub struct X {
        pub a: i32,
        b: i32,
        #[allow(dead_code)]
        c: i32,
    }

    impl X {
        pub fn a(&self) -> i32 {
            self.a
        }
        pub fn b(&self) -> i32 {
            self.b
        }
    }
    "#;

    test_format_item(test_src, "X", |result| {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        assert!(!main_api.prereqs.is_empty());
        assert_cc_matches!(
            main_api.tokens,
            quote! {
                ::std::int32_t a_;
            }
        );
        assert_cc_matches!(
            main_api.tokens,
            quote! {
                ::std::array<unsigned char, 4> b_;
            }
        );
        assert_cc_matches!(
            main_api.tokens,
            quote! {
                ::std::array<unsigned char, 4> c;
            }
        );
        // Check that the fields are not renamed in the Rust side.
        assert_rs_matches!(
            result.rs_details.tokens,
            quote! {
                ::core::mem::offset_of!(::rust_out::X, a) == 0
            }
        );
    })
}

#[test]
fn test_must_use_attr_for_struct_msg() {
    let test_src = r#"
    #[must_use = "foo"]
    pub struct SomeStruct {
        pub x: u32,
        pub y: u32,
    }"#;

    test_format_item(test_src, "SomeStruct", |result| {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        assert!(!main_api.prereqs.is_empty());
        assert_cc_matches!(
            main_api.tokens,
            quote! {
                ...
                struct ... [[nodiscard("foo")]] ... SomeStruct final {
                    ...
                };
            }
        )
    })
}

#[test]
fn test_must_use_attr_for_enum_no_msg() {
    let test_src = r#"
    #[must_use]
    pub enum SomeEnum {
        A(i32),
        B(u32),
    }"#;

    test_format_item(test_src, "SomeEnum", |result| {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        assert!(!main_api.prereqs.is_empty());
        assert_cc_matches!(
            main_api.tokens,
            quote! {
                ...
                struct ... [[nodiscard]] ... SomeEnum final {
                    ...
                };
            }
        )
    })
}

#[test]
fn test_must_use_attr_for_enum_msg() {
    let test_src = r#"
    #[must_use = "foo"]
    pub enum SomeEnum {
        A(i32),
        B(u32),
    }"#;

    test_format_item(test_src, "SomeEnum", |result| {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        assert!(!main_api.prereqs.is_empty());
        assert_cc_matches!(
            main_api.tokens,
            quote! {
                ...
                struct ... [[nodiscard("foo")]] ... SomeEnum final {
                    ...
                };
            }
        )
    })
}

#[test]
fn test_must_use_attr_for_union_no_msg() {
    let test_src = r#"
    #[must_use]
    pub union SomeUnion {
        pub x: u32,
        pub y: u32,
    }"#;

    test_format_item(test_src, "SomeUnion", |result| {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        assert!(!main_api.prereqs.is_empty());
        assert_cc_matches!(
            main_api.tokens,
            quote! {
                ...
                union ... [[nodiscard]] ... SomeUnion final {
                    ...
                };
            }
        )
    })
}
#[test]
fn test_must_use_attr_for_union_msg() {
    let test_src = r#"
    #[must_use = "foo"]
    pub union SomeUnion {
        pub x: u32,
        pub y: u32,
    }"#;

    test_format_item(test_src, "SomeUnion", |result| {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        assert!(!main_api.prereqs.is_empty());
        assert_cc_matches!(
            main_api.tokens,
            quote! {
                ...
                union ... [[nodiscard("foo")]] ... SomeUnion final {
                    ...
                };
            }
        )
    })
}

#[test]
fn test_deprecated_attr_for_struct_no_args() {
    let test_src = r#"
    #[deprecated]
    pub struct SomeStruct {
        pub x: u32,
        pub y: u32,
    }"#;

    test_format_item(test_src, "SomeStruct", |result| {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        assert!(!main_api.prereqs.is_empty());
        assert_cc_matches!(
            main_api.tokens,
            quote! {
                struct ... [[deprecated]] ... SomeStruct final {
                    ...
                };
            }
        )
    })
}

#[test]
fn test_deprecated_attr_for_struct_with_message() {
    let test_src = r#"
    #[deprecated = "Use AnotherStruct instead"]
    pub struct SomeStruct {
        pub x: u32,
        pub y: u32,
    }"#;

    test_format_item(test_src, "SomeStruct", |result| {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        assert!(!main_api.prereqs.is_empty());
        assert_cc_matches!(
            main_api.tokens,
            quote! {
                struct ... [[deprecated("Use AnotherStruct instead")]] ... SomeStruct final {
                    ...
                };
            }
        )
    })
}

#[test]
fn test_deprecated_attr_for_struct_with_named_args() {
    let test_src = r#"
    #[deprecated(since = "3.14", note = "Use AnotherStruct instead")]
    pub struct SomeStruct {
        pub x: u32,
        pub y: u32,
    }"#;

    test_format_item(test_src, "SomeStruct", |result| {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        assert!(!main_api.prereqs.is_empty());
        assert_cc_matches!(
            main_api.tokens,
            quote! {
                struct ... [[deprecated("Use AnotherStruct instead")]] ... SomeStruct final {
                    ...
                };
            }
        )
    })
}

#[test]
fn test_deprecated_attr_for_union_with_named_args() {
    let test_src = r#"
    #[deprecated(since = "3.14", note = "Use AnotherUnion instead")]
    pub struct SomeUnion {
        pub x: u32,
        pub y: u32,
    }"#;

    test_format_item(test_src, "SomeUnion", |result| {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        assert!(!main_api.prereqs.is_empty());
        assert_cc_matches!(
            main_api.tokens,
            quote! {
                struct ... [[deprecated("Use AnotherUnion instead")]] ... SomeUnion final {
                    ...
                };
            }
        )
    })
}

#[test]
fn test_deprecated_attr_for_enum_with_named_args() {
    let test_src = r#"
    #[deprecated(since = "3.14", note = "Use AnotherEnum instead")]
    pub enum SomeEnum {
        Integer(i32),
        FloatingPoint(f64),
    }"#;

    test_format_item(test_src, "SomeEnum", |result| {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        assert!(!main_api.prereqs.is_empty());
        assert_cc_matches!(
            main_api.tokens,
            quote! {
                struct ... [[deprecated("Use AnotherEnum instead")]] ... SomeEnum final {
                    ...
                };
            }
        )
    })
}

#[test]
fn test_deprecated_attr_for_struct_fields() {
    let test_src = r#"
    pub struct SomeStruct {
        #[deprecated = "Use `y` instead"]
        pub x: u32,

        pub y: u32,
    }"#;

    test_format_item(test_src, "SomeStruct", |result| {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        assert!(!main_api.prereqs.is_empty());
        assert_cc_matches!(
            main_api.tokens,
            quote! {
                struct ... SomeStruct final {
                    public:
                    ...
                    [[deprecated("Use `y` instead")]] ::std::uint32_t x {};
                    ...
                    ::std::uint32_t y {};
                    ...
                };
            }
        )
    })
}

#[test]
fn test_deprecated_attr_for_impl_block() {
    let test_src = r#"
    pub struct SomeStruct {
        pub x: u32,
        pub y: u32,
    }

    #[deprecated = "Use AnotherStruct instead"]
    impl SomeStruct {
        pub fn sum(&self) -> u32 {
            self.x + self.y
        }

        pub fn product(&self) -> u32 {
            self.x * self.y
        }
    }"#;

    test_format_item(test_src, "SomeStruct", |result| {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        assert!(!main_api.prereqs.is_empty());
        assert_cc_matches!(
            main_api.tokens,
            quote! {
                struct ... SomeStruct final {
                    ...
                    ... [[deprecated("Use AnotherStruct instead")]] ::std::uint32_t sum() const ...
                    ...
                    ... [[deprecated("Use AnotherStruct instead")]] ::std::uint32_t product() const ...
                    ...
                };
            }
        )
    })
}

#[test]
fn test_format_item_struct_aggregate_basic() {
    let test_src = r#"
        pub struct Point {
            pub x: i32,
            pub y: i32,
        }
    "#;
    test_format_item(test_src, "Point", |result| {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        assert_cc_matches!(
            main_api.tokens,
            quote! {
                struct ... Point final {
                    public:
                    ::std::int32_t x {};
                    ::std::int32_t y {};
                    private:
                    static void __crubit_field_offset_assertions();
                };
            }
        );
    });
}

#[test]
fn test_format_item_struct_aggregate_with_one_drop_field() {
    let test_src = r#"
        pub struct StructWithDrop(pub String);
    "#;
    test_format_item(test_src, "StructWithDrop", |result| {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        assert_cc_matches!(
            main_api.tokens,
            quote! {
                struct ... StructWithDrop final {
                    public:
                    ::rs::alloc::string::String __field0 {};
                    private:
                    static void __crubit_field_offset_assertions();
                };
            }
        );
    });
}

#[test]
fn test_format_item_struct_not_aggregate_with_two_drop_fields() {
    let test_src = r#"
        pub struct TwoDrops(pub String, pub String);
    "#;
    test_format_item(test_src, "TwoDrops", |result| {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        // Two drop fields without annotation -> not an aggregate -> has comment, unions and
        // destructor
        let comment = "Type is not a C++ aggregate: Multiple fields require drop glue (annotate with `#[crubit_annotate::field_drop_order_does_not_matter]` if field drop order does not matter)";
        assert_cc_matches!(
            main_api.tokens,
            quote! {
                struct ... TwoDrops final {
                    public:
                    __COMMENT__ #comment
                    ...
                    ~TwoDrops();
                    ...
                    union {
                        ::rs::alloc::string::String __field0;
                    };
                    union {
                        ::rs::alloc::string::String __field1;
                    };
                    ...
                };
            }
        );
    });
}

#[test]
fn test_format_item_struct_aggregate_with_two_drop_fields_annotated() {
    let test_src = r#"
        #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: field_drop_order_does_not_matter=")]
        pub struct TwoDrops(pub String, pub String);
    "#;
    test_format_item(test_src, "TwoDrops", |result| {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        // Two drop fields with annotation -> IS an aggregate -> direct fields, no custom destructor
        assert_cc_matches!(
            main_api.tokens,
            quote! {
                struct ... TwoDrops final {
                    public:
                    ::rs::alloc::string::String __field0 {};
                    ::rs::alloc::string::String __field1 {};
                    private:
                    static void __crubit_field_offset_assertions();
                };
            }
        );
    });
}

#[test]
fn test_format_item_struct_not_aggregate_with_private_field() {
    let test_src = r#"
        pub struct SecretField {
            pub x: i32,
            #[expect(dead_code)]
            y: i32,
        }
    "#;
    test_format_item(test_src, "SecretField", |result| {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        // Private field -> not an aggregate -> has comment, union and private padding / field
        let comment = "Type is not a C++ aggregate: Field `y` is not public";
        assert_cc_matches!(
            main_api.tokens,
            quote! {
                struct ... SecretField final {
                    public:
                    __COMMENT__ #comment
                    ...
                    union {
                        ::std::int32_t x;
                    };
                    private:
                    ...
                };
            }
        );
    });
}

#[test]
fn test_format_item_struct_not_aggregate_non_exhaustive() {
    let test_src = r#"
        #[non_exhaustive]
        pub struct NonExhaustiveStruct {
            pub x: i32,
            pub y: i32,
        }
    "#;
    test_format_item(test_src, "NonExhaustiveStruct", |result| {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        // Non-exhaustive -> not an aggregate -> has comment, unions
        let comment = "Type is not a C++ aggregate: Type is marked `#[non_exhaustive]`";
        assert_cc_matches!(
            main_api.tokens,
            quote! {
                struct ... NonExhaustiveStruct final {
                    public:
                    __COMMENT__ #comment
                    ...
                    union {
                        ::std::int32_t x;
                    };
                    union {
                        ::std::int32_t y;
                    };
                    ...
                };
            }
        );
    });
}

#[test]
fn test_format_item_struct_not_aggregate_custom_drop() {
    let test_src = r#"
        pub struct CustomDrop {
            pub x: i32,
        }
        impl Drop for CustomDrop {
            fn drop(&mut self) {}
        }
    "#;
    test_format_item(test_src, "CustomDrop", |result| {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        // Custom drop -> not an aggregate -> has comment, ~CustomDrop()
        let comment = "Type is not a C++ aggregate: Type implements `Drop`";
        assert_cc_matches!(
            main_api.tokens,
            quote! {
                struct ... CustomDrop final {
                    public:
                    __COMMENT__ #comment
                    ...
                    ~CustomDrop();
                    ...
                    union {
                        ::std::int32_t x;
                    };
                    ...
                };
            }
        );
    });
}

#[test]
fn test_format_item_struct_aggregate_with_derived_default() {
    let test_src = r#"
        #[derive(Default)]
        pub struct DerivedDefault {
            pub x: i32,
            pub y: i32,
        }
    "#;
    test_format_item(test_src, "DerivedDefault", |result| {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        // Derived default -> IS an aggregate -> direct members, no user-declared default
        // constructor
        assert_cc_matches!(
            main_api.tokens,
            quote! {
                struct ... DerivedDefault final {
                    public:
                    ::std::int32_t x {};
                    ::std::int32_t y {};
                    private:
                    static void __crubit_field_offset_assertions();
                };
            }
        );
    });
}

#[test]
fn test_format_item_struct_not_aggregate_with_manual_default() {
    let test_src = r#"
        pub struct ManualDefault {
            pub x: i32,
            pub y: i32,
        }
        impl Default for ManualDefault {
            fn default() -> Self {
                Self { x: 1, y: 2 }
            }
        }
    "#;
    test_format_item(test_src, "ManualDefault", |result| {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        // Manual default -> NOT an aggregate -> has comment, default constructor ManualDefault()
        // calling Rust default
        let comment = "Type is not a C++ aggregate: Type has a manual `Default` implementation";
        assert_cc_matches!(
            main_api.tokens,
            quote! {
                __COMMENT__ #comment
            }
        );
        assert_cc_matches!(
            main_api.tokens,
            quote! {
                ManualDefault();
            }
        );
        assert_cc_matches!(
            main_api.tokens,
            quote! {
                union {
                    ::std::int32_t x;
                };
                union {
                    ::std::int32_t y;
                };
            }
        );
    });
}

#[test]
fn test_format_item_struct_not_aggregate_with_non_default_field() {
    let test_src = r#"
        pub struct NonDefault {
            pub x: i32,
            #[expect(dead_code)]
            private_field: (),
        }
        pub struct Outer {
            pub f: NonDefault,
        }
    "#;
    test_format_item(test_src, "Outer", |result| {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        let comment = "Type is not a C++ aggregate: Field `f` is not default-constructible in C++";
        assert_cc_matches!(
            main_api.tokens,
            quote! {
                struct ... Outer final {
                    public:
                    __COMMENT__ #comment
                    ...
                    union {
                        ::rust_out::NonDefault f;
                    };
                    ...
                };
            }
        );
    });
}

#[test]
fn test_format_item_struct_not_aggregate_with_result_field() {
    let test_src = r#"
        pub struct WithResult {
            pub res: Result<u32, u32>,
        }
    "#;
    test_format_item(test_src, "WithResult", |result| {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        let comment =
            "Type is not a C++ aggregate: Field `res` is not default-constructible in C++";
        assert_cc_matches!(
            main_api.tokens,
            quote! {
                struct ... WithResult final {
                    public:
                    __COMMENT__ #comment
                    ...
                    union {
                        ::rs::Result<::std::uint32_t, ::std::uint32_t> res;
                    };
                    ...
                };
            }
        );
    });
}

#[test]
fn test_format_item_struct_aggregate_suppressed_constructors() {
    let test_src = r#"
        pub struct Source(pub i32);
        pub struct OtherSource(pub i32);
        pub struct Target {
            pub x: i32,
            pub y: i32,
        }
        impl From<Source> for Target {
            fn from(s: Source) -> Self {
                Self { x: s.0, y: 0 }
            }
        }
        impl Into<Target> for OtherSource {
            fn into(self) -> Target {
                Target { x: 0, y: self.0 }
            }
        }
    "#;
    test_format_item(test_src, "Target", |result| {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        let from_comment = "Constructor from `<Target as std::convert::From<Source>>` is suppressed because `Target` is a C++ aggregate.";
        let into_comment = "Constructor from `<OtherSource as std::convert::Into<Target>>` is suppressed because `Target` is a C++ aggregate.";
        assert_cc_matches!(
            main_api.tokens,
            quote! {
                struct ... Target final {
                    public:
                    __COMMENT__ #from_comment
                    __COMMENT__ #into_comment
                    ::std::int32_t x {};
                    ::std::int32_t y {};
                    private:
                    static void __crubit_field_offset_assertions();
                };
            }
        );
        assert_cc_not_matches!(result.cc_details.tokens, quote! { __crubit_thunk_From });
        assert_cc_not_matches!(result.cc_details.tokens, quote! { __crubit_thunk_Into });
        assert_rs_not_matches!(result.rs_details.tokens, quote! { __crubit_thunk_From });
        assert_rs_not_matches!(result.rs_details.tokens, quote! { __crubit_thunk_Into });
    });
}

#[test]
fn test_hash_trait_support() {
    let test_src = r#"
    #[derive(Hash)]
    pub struct Point {
        pub x: i32,
        pub y: i32,
    }
    "#;

    test_format_item(test_src, "Point", |result| {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        assert_cc_matches!(
            main_api.tokens,
            quote! {
                struct ... Point final {
                    ...
                    template <typename H>
                    friend H AbslHashValue(H h, const ::rust_out::Point& self);
                    ...
                };
            }
        );
        let cc_details = &result.cc_details;
        assert_cc_matches!(
            cc_details.tokens,
            quote! {
                namespace __crubit_internal {
                    extern "C" ::std::uint64_t __crubit_thunk_Hash_uhash_uPoint(...);
                }
                template <typename H>
                inline H AbslHashValue(H h, const ::rust_out::Point& self) {
                    return H::combine(::std::move(h), __crubit_internal::__crubit_thunk_Hash_uhash_uPoint(self));
                }
            }
        );
        let rs_details = &result.rs_details;
        assert_rs_matches!(
            rs_details.tokens,
            quote! {
                #[unsafe(no_mangle)]
                extern "C" fn __crubit_thunk_Hash_uhash_uPoint (self_: &::rust_out::Point) -> u64 {
                    ::crubit_support::hash::hash_u64(self_)
                }
            }
        );
    });
}

#[test]
fn test_no_hash_trait_no_bindings() {
    let test_src = r#"
    pub struct Point {
        pub x: i32,
        pub y: i32,
    }
    "#;

    test_format_item(test_src, "Point", |result| {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        assert_cc_not_matches!(main_api.tokens, quote! { AbslHashValue });
        let rs_details = &result.rs_details;
        assert_rs_not_matches!(rs_details.tokens, quote! { Hash });
    });
}

#[test]
fn test_hash_trait_support_for_enum() {
    let test_src = r#"
    #[derive(Hash)]
    pub enum Color {
        Red,
        Green,
        Blue,
    }
    "#;

    test_format_item(test_src, "Color", |result| {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        assert_cc_matches!(
            main_api.tokens,
            quote! {
                struct ... Color final {
                    ...
                    template <typename H>
                    friend H AbslHashValue(H h, const ::rust_out::Color& self);
                    ...
                };
            }
        );
        let cc_details = &result.cc_details;
        assert_cc_matches!(
            cc_details.tokens,
            quote! {
                namespace __crubit_internal {
                    extern "C" ::std::uint64_t __crubit_thunk_Hash_uhash_uColor(...);
                }
                template <typename H>
                inline H AbslHashValue(H h, const ::rust_out::Color& self) {
                    return H::combine(::std::move(h), __crubit_internal::__crubit_thunk_Hash_uhash_uColor(self));
                }
            }
        );
    });
}

#[test]
fn test_format_item_zst_and_unsupported_field_at_same_offset() {
    let test_src = r#"
    #[repr(align(4))]
    pub struct Zst;

    pub struct WithZst {
        pub unsupported_field: std::mem::ManuallyDrop<u8>,
        pub zst: Zst,
    }
    "#;

    test_format_item(test_src, "WithZst", |result| {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        assert_cc_matches!(
            main_api.tokens,
            quote! {
                ...
                __COMMENT__ "Field `zst` omitted: C++ does not support zero-sized types."
                private:
                    __COMMENT__ "Field type has been replaced with a blob of bytes: Generic types are not supported yet (b/259749095)"
                    ::std::array<unsigned char, 4> unsupported_field;
                ...
            }
        );
    });
}

#[test]
fn test_format_item_public_empty_array_field() {
    let test_src = r#"
    pub struct EmptyArrayAggregate {
        pub x: u64,
        pub empty: [u8; 0],
    }

    pub struct EmptyArrayWithTailPadding {
        pub x: u64,
        pub y: u32,
        pub empty: [u8; 0],
    }

    pub struct TupleWithEmptyArray(pub u32, pub [u8; 0]);
    "#;

    test_format_item(test_src, "EmptyArrayAggregate", |result| {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        assert_cc_matches!(
            main_api.tokens,
            quote! {
                ...
                __COMMENT__ "Type is not a C++ aggregate: Field `empty` has a type unsupported in C++"
                ...
                __COMMENT__ "Field `empty` omitted: C++ does not support zero-sized types."
                ...
            }
        );
        assert_cc_not_matches!(main_api.tokens, quote! { ::std::array<::std::uint8_t, 0> });
        assert_cc_matches!(
            result.cc_details.tokens,
            quote! {
                static_assert(sizeof(::rust_out::EmptyArrayAggregate) == 8, ...);
            }
        );
    });

    test_format_item(test_src, "EmptyArrayWithTailPadding", |result| {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        assert_cc_not_matches!(main_api.tokens, quote! { ::std::array<::std::uint8_t, 0> });
        assert_cc_matches!(
            main_api.tokens,
            quote! {
                ...
                __COMMENT__ "Zero-sized field has been replaced with padding: Zero-sized types (ZSTs) are not supported (b/258259459)"
                ::std::array<unsigned char, 4> empty;
                ...
            }
        );
        assert_cc_matches!(
            result.cc_details.tokens,
            quote! {
                static_assert(sizeof(::rust_out::EmptyArrayWithTailPadding) == 16, ...);
            }
        );
    });

    test_format_item(test_src, "TupleWithEmptyArray", |result| {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        assert_cc_not_matches!(main_api.tokens, quote! { ::std::array<::std::uint8_t, 0> });
        assert_cc_matches!(
            main_api.tokens,
            quote! {
                ...
                __COMMENT__ "Field `__field1` omitted: C++ does not support zero-sized types."
                ...
            }
        );
    });
}
#[test]
fn test_format_item_struct_with_pinned_reference_fields() {
    let test_src = r#"
            use core::pin::Pin;
            pub struct StructWithPinnedRefs<'a> {
                pub pinned_ref: Pin<&'a i32>,
                pub pinned_mut_ref: Pin<&'a mut i32>,
            }
        "#;
    test_format_item(test_src, "StructWithPinnedRefs", |result| {
        let result = result.unwrap().unwrap();
        assert_cc_matches!(
            result.main_api.tokens,
            quote! {
                struct CRUBIT_INTERNAL_RUST_TYPE(":: rust_out :: StructWithPinnedRefs < { 'a } >")
                $lifetime_params("a") alignas(8)
                [[clang::trivial_abi]] StructWithPinnedRefs final {
                 public:
                  ...
                  StructWithPinnedRefs() = delete;
                  ...
                  union {
                    ::std::int32_t const* crubit_nonnull pinned_ref;
                  };
                  union {
                    ::std::int32_t* crubit_nonnull pinned_mut_ref;
                  };
                  ...
                };
            }
        );
    });
}

#[test]
fn test_format_item_struct_with_reference_field_not_default_constructible() {
    let test_src = r#"
        pub struct StructWithRef<'a> {
            pub r: &'a i32,
        }
    "#;
    test_format_item(test_src, "StructWithRef", |result| {
        let result = result.unwrap().unwrap();
        assert_cc_matches!(
            result.main_api.tokens,
            quote! {
                struct CRUBIT_INTERNAL_RUST_TYPE(":: rust_out :: StructWithRef < { 'a } >")
                $lifetime_params("a") alignas(8)
                [[clang::trivial_abi]] StructWithRef final {
                 public:
                  ...
                  StructWithRef() = delete;
                  ...
                  union {
                    ::std::int32_t const* crubit_nonnull r;
                  };
                  ...
                };
            }
        );
    });
}

#[test]
fn test_format_item_struct_with_non_null_field_not_default_constructible() {
    let test_src = r#"
        pub struct StructWithNonNull {
            pub ptr: core::ptr::NonNull<i32>,
        }
    "#;
    test_format_item(test_src, "StructWithNonNull", |result| {
        let result = result.unwrap().unwrap();
        assert_cc_matches!(
            result.main_api.tokens,
            quote! {
                struct CRUBIT_INTERNAL_RUST_TYPE(":: rust_out :: StructWithNonNull") alignas(8)
                [[clang::trivial_abi]] StructWithNonNull final {
                 public:
                  ...
                  StructWithNonNull() = delete;
                  ...
                  union {
                    ::std::int32_t* crubit_nonnull ptr;
                  };
                  ...
                };
            }
        );
    });
}

#[test]
fn test_format_item_struct_with_str_reference_is_default_constructible() {
    let test_src = r#"
        pub struct StructWithStr<'a> {
            pub s: &'a str,
        }
    "#;
    test_format_item(test_src, "StructWithStr", |result| {
        let result = result.unwrap().unwrap();
        assert_cc_matches!(
            result.main_api.tokens,
            quote! {
                struct CRUBIT_INTERNAL_RUST_TYPE(":: rust_out :: StructWithStr < { 'a } >")
                $lifetime_params("a")
                [[clang::trivial_abi]] StructWithStr final {
                  ...
                  ::rs::StrRef s{};
                  ...
                };
            }
        );
    });
}

#[test]
fn test_format_item_struct_with_slice_reference_is_default_constructible() {
    let test_src = r#"
        pub struct StructWithSlice<'a> {
            pub s: &'a [i32],
        }
    "#;
    test_format_item(test_src, "StructWithSlice", |result| {
        let result = result.unwrap().unwrap();
        assert_cc_matches!(
            result.main_api.tokens,
            quote! {
                struct CRUBIT_INTERNAL_RUST_TYPE(":: rust_out :: StructWithSlice < { 'a } >")
                $lifetime_params("a")
                [[clang::trivial_abi]] StructWithSlice final {
                  ...
                  ::rs::SliceRef<const ::std::int32_t> s{ ::crubit::internal::SliceRefDanglingTag{}, 4 };
                  ...
                };
            }
        );
    });
}

#[test]
fn test_format_item_struct_with_mut_slice_reference_is_default_constructible() {
    let test_src = r#"
        pub struct StructWithMutSlice<'a> {
            pub s: &'a mut [i32],
        }
    "#;
    test_format_item(test_src, "StructWithMutSlice", |result| {
        let result = result.unwrap().unwrap();
        assert_cc_matches!(
            result.main_api.tokens,
            quote! {
                struct CRUBIT_INTERNAL_RUST_TYPE(":: rust_out :: StructWithMutSlice < { 'a } >")
                $lifetime_params("a")
                [[clang::trivial_abi]] StructWithMutSlice final {
                  ...
                  ::rs::SliceRef<::std::int32_t> s{ ::crubit::internal::SliceRefDanglingTag{}, 4 };
                  ...
                };
            }
        );
    });
}

#[test]
fn test_format_item_private_struct_fields_elided() {
    let test_src = r#"
    pub struct Inner(pub i32);

    pub struct Outer {
        pub public_field: i32,
        #[allow(dead_code)]
        private_field: Inner,
    }
    "#;

    test_format_item(test_src, "Outer", |result| {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        assert!(main_api.prereqs.defs.is_empty());
        assert_cc_matches!(
            main_api.tokens,
            quote! {
                ...
                public:
                    ...
                    union {
                        ::std::int32_t public_field;
                    };
                private:
                    __COMMENT__ "Field type has been replaced with a blob of bytes: Field is private"
                    ::std::array<unsigned char, 4> private_field;
                ...
            }
        );
    });
}

#[test]
fn test_format_item_zst_and_private_field_at_same_offset() {
    let test_src = r#"
    pub struct WithZst {
        #[allow(dead_code)]
        private_field: u8,
        #[allow(dead_code)]
        zst: [u32; 0],
    }
    "#;

    test_format_item(test_src, "WithZst", |result| {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        assert_cc_matches!(
            main_api.tokens,
            quote! {
                ...
                __COMMENT__ "Field `zst` omitted: C++ does not support zero-sized types."
                private:
                    __COMMENT__ "Field type has been replaced with a blob of bytes: Field is private"
                    ::std::array<unsigned char, 4> private_field;
                ...
            }
        );
    });
}

#[test]
fn test_format_item_repr_c_union_private_fields() {
    let test_src = r#"
    #[repr(C)]
    pub union SomeUnion {
        pub public_field: u8,
        private_field: u64,
    }
    "#;

    test_format_item(test_src, "SomeUnion", |result| {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        assert_cc_matches!(
            main_api.tokens,
            quote! {
                ...
                union CRUBIT_INTERNAL_RUST_TYPE(...) alignas(8) [[clang::trivial_abi]] SomeUnion final {
                    public:
                        ...
                        ::std::uint8_t public_field;
                    private:
                        __COMMENT__ "Field type has been replaced with a blob of bytes: Field is private"
                        ::std::array<unsigned char, 8> private_field;
                    ...
                };
            }
        );
    });
}

/// Non-final union fields end at offset 0 (the next field's offset), so their size must come from
/// the field's own layout.
#[test]
fn test_format_item_repr_c_union_non_final_private_field() {
    let test_src = r#"
    #[repr(C)]
    pub union SomeUnion {
        private_field: u64,
        pub public_field: u8,
    }
    "#;

    test_format_item(test_src, "SomeUnion", |result| {
        let result = result.unwrap().unwrap();
        let main_api = &result.main_api;
        assert_cc_matches!(
            main_api.tokens,
            quote! {
                ...
                union CRUBIT_INTERNAL_RUST_TYPE(...) alignas(8) [[clang::trivial_abi]] SomeUnion final {
                    ...
                    private:
                        __COMMENT__ "Field type has been replaced with a blob of bytes: Field is private"
                        ::std::array<unsigned char, 8> private_field;
                    public:
                        ...
                        ::std::uint8_t public_field;
                    ...
                };
            }
        );
    });
}

fn enum_api_v2_features() -> flagset::FlagSet<crubit_feature::CrubitFeature> {
    crubit_feature::CrubitFeature::Supported.into()
}

/// With `enum_api_v2`, a directly-tagged enum gets a struct per variant, each storing its own tag.
/// (rustc widens the tag to 4 bytes here, to fill what would otherwise be padding before the
/// `i32` fields.)
#[test]
fn test_format_item_enum_api_v2_direct() {
    let test_src = r#"
        #[derive(Clone, Copy)]
        pub enum Shape {
            Point,
            Circle(i32),
            Rect { w: i32, h: i32 },
        }
    "#;
    test_format_item_with_features(
        test_src,
        "Shape",
        enum_api_v2_features(),
        /* with_kythe_annotations= */ false,
        |result| {
            let result = result.unwrap().unwrap();
            assert_cc_matches!(
                result.main_api.tokens,
                quote! {
                    ...
                    using Discriminant = ::std::uint32_t;
                    struct Point : public ::crubit::internal::Variant<
                        Point, ::rust_out::Shape, 0> {
                        public:
                        constexpr explicit Point(::crubit::internal::VariantKey) {}
                        private:
                        ...
                        template <typename...>
                        friend union ::crubit::internal::VariadicUnion;
                        Point(const Point&) = default;
                        Point(Point&&) = default;
                        Point& operator=(const Point&) = default;
                        Point& operator=(Point&&) = default;
                        [[maybe_unused]] ::std::uint32_t __crubit_tag = 0;
                    };
                    struct Circle : public ::crubit::internal::Variant<
                        Circle, ::rust_out::Shape, 1> {
                        public:
                        constexpr explicit Circle(
                            ::crubit::internal::VariantKey, ::std::int32_t __field0)
                            : __field0(::std::move(__field0)) {}
                        private:
                        ...
                        Circle& operator=(Circle&&) = default;
                        [[maybe_unused]] ::std::uint32_t __crubit_tag = 1;
                        public:
                        ::std::int32_t __field0;
                    };
                    struct Rect : public ::crubit::internal::Variant<
                        Rect, ::rust_out::Shape, 2> {
                        public:
                        constexpr explicit Rect(
                            ::crubit::internal::VariantKey, ::std::int32_t w, ::std::int32_t h)
                            : w(::std::move(w)), h(::std::move(h)) {}
                        private:
                        ...
                        Rect& operator=(Rect&&) = default;
                        [[maybe_unused]] ::std::uint32_t __crubit_tag = 2;
                        public:
                        ::std::int32_t w;
                        ::std::int32_t h;
                    };
                    ...
                    template <typename __Variant, typename... __Args>
                        requires ::crubit::internal::ConstructibleVariantOf<
                            __Variant, ::rust_out::Shape, __Args...>
                    constexpr explicit Shape(
                        ::std::in_place_type_t<__Variant> __variant, __Args&&... __args)
                        : storage_(__variant, ::std::forward<__Args>(__args)...) {}
                    private:
                    friend struct ::crubit::internal::EnumAccess;
                    ::crubit::internal::VariadicUnionStorage<
                        ::crubit::internal::tag_encoding::Direct<::std::uint32_t, 0>,
                        Point, Circle, Rect> storage_;
                    ...
                }
            );
            // Variants are constructed with `Shape::Circle::Make`, not `Shape::MakeCircle`.
            assert_cc_not_matches!(result.main_api.tokens, quote! { MakeCircle });
            assert_cc_not_matches!(result.main_api.tokens, quote! { __opaque_blob_of_bytes });
            assert_cc_matches!(
                result.cc_details.tokens,
                quote! {
                    inline void ::rust_out::Shape::__crubit_field_offset_assertions() {
                        {
                            using __crubit_assert_type = ::rust_out::Shape::Circle;
                            static_assert(4 == offsetof(__crubit_assert_type, __field0));
                        }
                        {
                            using __crubit_assert_type = ::rust_out::Shape::Rect;
                            static_assert(4 == offsetof(__crubit_assert_type, w));
                        }
                        {
                            using __crubit_assert_type = ::rust_out::Shape::Rect;
                            static_assert(8 == offsetof(__crubit_assert_type, h));
                        }
                    }
                }
            );
        },
    );
}

/// Gaps between a variant's members become explicit padding, so that every member lands at the
/// offset rustc chose.
#[test]
fn test_format_item_enum_api_v2_padding() {
    let test_src = r#"
        #[derive(Clone, Copy)]
        pub enum Padded {
            A(u8, u64),
            B,
        }
    "#;
    test_format_item_with_features(
        test_src,
        "Padded",
        enum_api_v2_features(),
        /* with_kythe_annotations= */ false,
        |result| {
            let result = result.unwrap().unwrap();
            assert_cc_matches!(
                result.main_api.tokens,
                quote! {
                    ...
                    struct A : public ::crubit::internal::Variant<A, ::rust_out::Padded, 0> {
                        ...
                        private:
                        ...
                        A& operator=(A&&) = default;
                        [[maybe_unused]] ::std::uint8_t __crubit_tag = 0;
                        public:
                        ::std::uint8_t __field0;
                        private:
                        [[maybe_unused]] unsigned char __crubit_padding0[6] = {};
                        public:
                        ::std::uint64_t __field1;
                    };
                    ...
                }
            );
        },
    );
}

/// Discriminants keep the signedness of the tag, so negative ones stay negative.
#[test]
fn test_format_item_enum_api_v2_negative_discriminants() {
    let test_src = r#"
        #[derive(Clone, Copy)]
        #[repr(i8)]
        pub enum Sign {
            Negative = -1,
            Positive = 1,
        }
    "#;
    test_format_item_with_features(
        test_src,
        "Sign",
        enum_api_v2_features(),
        /* with_kythe_annotations= */ false,
        |result| {
            let result = result.unwrap().unwrap();
            assert_cc_matches!(
                result.main_api.tokens,
                quote! {
                    ...
                    using Discriminant = ::std::int8_t;
                    struct Negative : public ::crubit::internal::Variant<
                        Negative, ::rust_out::Sign, -1> {
                        ...
                        private:
                        ...
                        Negative& operator=(Negative&&) = default;
                        [[maybe_unused]] ::std::int8_t __crubit_tag = -1;
                    };
                    ...
                }
            );
        },
    );
}

/// A single-variant enum has no tag: its discriminant is a constant of the tag encoding.
#[test]
fn test_format_item_enum_api_v2_single() {
    let test_src = r#"
        #[derive(Clone, Copy)]
        pub enum Wrapper {
            Only(i32),
        }
    "#;
    test_format_item_with_features(
        test_src,
        "Wrapper",
        enum_api_v2_features(),
        /* with_kythe_annotations= */ false,
        |result| {
            let result = result.unwrap().unwrap();
            assert_cc_matches!(
                result.main_api.tokens,
                quote! {
                    ...
                    using Discriminant = ::std::int64_t;
                    struct Only : public ::crubit::internal::Variant<
                        Only, ::rust_out::Wrapper, INT64_C(0)> {
                        ...
                        public:
                        ::std::int32_t __field0;
                    };
                    ...
                    ::crubit::internal::VariadicUnionStorage<
                        ::crubit::internal::tag_encoding::Single<::std::int64_t, INT64_C(0)>,
                        Only> storage_;
                    ...
                }
            );
            assert_cc_not_matches!(result.main_api.tokens, quote! { __crubit_tag });
        },
    );
}

/// A niche-encoded enum omits `__crubit_tag` on the untagged variant and writes consecutive niche
/// values on the other variants.
#[test]
fn test_format_item_enum_api_v2_niche() {
    let test_src = r#"
        #[derive(Clone, Copy)]
        pub enum Command {
            SetFlag(bool),
            Start,
            Stop,
        }
    "#;
    test_format_item_with_features(
        test_src,
        "Command",
        enum_api_v2_features(),
        /* with_kythe_annotations= */ false,
        |result| {
            let result = result.unwrap().unwrap();
            assert_cc_matches!(
                result.main_api.tokens,
                quote! {
                    ...
                    using Discriminant = ::std::uint8_t;
                    struct SetFlag : public ::crubit::internal::Variant<
                        SetFlag, ::rust_out::Command, 0> {
                        ...
                        SetFlag& operator=(SetFlag&&) = default;
                        public:
                        bool __field0;
                    };
                    struct Start : public ::crubit::internal::Variant<
                        Start, ::rust_out::Command, 1> {
                        ...
                        Start& operator=(Start&&) = default;
                        [[maybe_unused]] ::std::uint8_t __crubit_tag = 2;
                    };
                    struct Stop : public ::crubit::internal::Variant<
                        Stop, ::rust_out::Command, 2> {
                        ...
                        Stop& operator=(Stop&&) = default;
                        [[maybe_unused]] ::std::uint8_t __crubit_tag = 3;
                    };
                    ...
                    ::crubit::internal::VariadicUnionStorage<
                        ::crubit::internal::tag_encoding::Niche<
                            ::std::uint8_t, 0, 0, 1, 2, 2>,
                        SetFlag, Start, Stop> storage_;
                    ...
                }
            );
        },
    );
}

/// Pointer-niched enums (like `Option<&T>`) use a pointer-sized unsigned integer for the tag.
#[test]
fn test_format_item_enum_api_v2_niche_pointer() {
    let test_src = r#"
        #[derive(Clone, Copy)]
        pub enum MaybeRef {
            None,
            Some(&'static i32),
        }
    "#;
    test_format_item_with_features(
        test_src,
        "MaybeRef",
        enum_api_v2_features(),
        /* with_kythe_annotations= */ false,
        |result| {
            let result = result.unwrap().unwrap();
            assert_cc_matches!(
                result.main_api.tokens,
                quote! {
                    ...
                    using Discriminant = ::std::uint64_t;
                    struct None : public ::crubit::internal::Variant<
                        None, ::rust_out::MaybeRef, 0> {
                        ...
                        None& operator=(None&&) = default;
                        [[maybe_unused]] ::std::uint64_t __crubit_tag = 0;
                    };
                    struct Some : public ::crubit::internal::Variant<
                        Some, ::rust_out::MaybeRef, 1> {
                        ...
                        Some& operator=(Some&&) = default;
                        public:
                        ::std::int32_t const* $static crubit_nonnull __field0;
                    };
                    ...
                    ::crubit::internal::VariadicUnionStorage<
                        ::crubit::internal::tag_encoding::Niche<
                            ::std::uint64_t, 0, 1, 0, 0, 0>,
                        None, Some> storage_;
                    ...
                }
            );
        },
    );
}

/// When the niche sits at a non-zero offset inside the untagged variant, the tagged variants pad
/// up to that offset before writing `__crubit_tag`.
#[test]
fn test_format_item_enum_api_v2_niche_nonzero_offset() {
    let test_src = r#"
        #[derive(Clone, Copy)]
        pub enum PaddedNiche {
            Untagged { a: u16, b: u8, flag: bool },
            Other,
        }
    "#;
    test_format_item_with_features(
        test_src,
        "PaddedNiche",
        enum_api_v2_features(),
        /* with_kythe_annotations= */ false,
        |result| {
            let result = result.unwrap().unwrap();
            assert_cc_matches!(
                result.main_api.tokens,
                quote! {
                    ...
                    struct Untagged : public ::crubit::internal::Variant<
                        Untagged, ::rust_out::PaddedNiche, 0> {
                        ...
                        public:
                        ::std::uint16_t a;
                        ::std::uint8_t b;
                        bool flag;
                    };
                    struct Other : public ::crubit::internal::Variant<
                        Other, ::rust_out::PaddedNiche, 1> {
                        ...
                        Other& operator=(Other&&) = default;
                        [[maybe_unused]] unsigned char __crubit_padding0[3] = {};
                        [[maybe_unused]] ::std::uint8_t __crubit_tag = 2;
                    };
                    ...
                    ::crubit::internal::VariadicUnionStorage<
                        ::crubit::internal::tag_encoding::Niche<
                            ::std::uint8_t, 3, 0, 1, 1, 2>,
                        Untagged, Other> storage_;
                    ...
                }
            );
        },
    );
}

/// `#[non_exhaustive]` only restricts exhaustive matching, which C++ can't do anyway
/// (`::rs::get_if` returns null for any other variant), so such enums still get `enum_api_v2`
/// bindings.
#[test]
fn test_format_item_enum_api_v2_non_exhaustive() {
    let test_src = r#"
        #[derive(Clone, Copy)]
        #[non_exhaustive]
        pub enum NonExhaustive {
            A,
            B(i32),
        }
    "#;
    test_format_item_with_features(
        test_src,
        "NonExhaustive",
        enum_api_v2_features(),
        /* with_kythe_annotations= */ false,
        |result| {
            let result = result.unwrap().unwrap();
            assert_cc_matches!(result.main_api.tokens, quote! { ... VariadicUnionStorage ... });
            assert_cc_not_matches!(result.main_api.tokens, quote! { __opaque_blob_of_bytes });
        },
    );
}

/// Uninhabited variants get no bindings. Here rustc lays the enum out as `Single`, because the
/// other variant is uninhabited and zero-sized.
#[test]
fn test_format_item_enum_api_v2_uninhabited_variant_single() {
    let test_src = "#[derive(Clone, Copy)] pub enum OnlyA { A(i32), B(std::convert::Infallible) }";
    test_format_item_with_features(
        test_src,
        "OnlyA",
        enum_api_v2_features(),
        /* with_kythe_annotations= */ false,
        |result| {
            let result = result.unwrap().unwrap();
            assert_cc_matches!(result.main_api.tokens, quote! { ... struct A ... Single ... });
            assert_cc_not_matches!(result.main_api.tokens, quote! { struct B });
            assert_cc_not_matches!(result.main_api.tokens, quote! { __opaque_blob_of_bytes });
        },
    );
}

/// Uninhabited variants get no bindings. Here rustc keeps a tag for the uninhabited variant,
/// because it isn't zero-sized.
#[test]
fn test_format_item_enum_api_v2_uninhabited_variant_direct() {
    let test_src =
        "#[derive(Clone, Copy)] pub enum NoC { A, B(i32), C(i32, std::convert::Infallible) }";
    test_format_item_with_features(
        test_src,
        "NoC",
        enum_api_v2_features(),
        /* with_kythe_annotations= */ false,
        |result| {
            let result = result.unwrap().unwrap();
            assert_cc_matches!(
                result.main_api.tokens,
                quote! { ... struct A ... struct B ... Direct ... }
            );
            assert_cc_not_matches!(result.main_api.tokens, quote! { struct C });
            assert_cc_not_matches!(result.main_api.tokens, quote! { __opaque_blob_of_bytes });
        },
    );
}

/// Non-`Copy` `Clone` enums without drop glue delegate copy to Rust (`Clone::clone`) while
/// keeping `= default` move and destructor. Variants keep their private, defaulted copy and move
/// operations; `VariadicUnionStorage` checks copy and move triviality separately, so the storage
/// stays trivially movable even when a variant's copy is non-trivial.
#[test]
fn test_format_item_enum_api_v2_clone() {
    let test_src = r#"
        #[derive(Clone)]
        pub enum CloneOnly {
            Empty,
            Value(i32),
        }
    "#;
    test_format_item_with_features(
        test_src,
        "CloneOnly",
        enum_api_v2_features(),
        /* with_kythe_annotations= */ false,
        |result| {
            let result = result.unwrap().unwrap();
            assert_cc_matches!(
                result.main_api.tokens,
                quote! {
                    struct ... CloneOnly final {
                        public:
                        ...
                        ~CloneOnly() = default;
                        ...
                        CloneOnly(CloneOnly&&) = default;
                        CloneOnly& operator=(CloneOnly&&) = default;
                        ...
                        CloneOnly(const CloneOnly&) noexcept;
                        ...
                        ::rust_out::CloneOnly& operator=(const CloneOnly&) noexcept;
                        ...
                        struct Empty : public ::crubit::internal::Variant<
                            Empty, ::rust_out::CloneOnly, 0> {
                            public:
                            constexpr explicit Empty(::crubit::internal::VariantKey) {}
                            private:
                            ...
                            template <typename...>
                            friend union ::crubit::internal::VariadicUnion;
                            Empty(const Empty&) = default;
                            Empty(Empty&&) = default;
                            Empty& operator=(const Empty&) = default;
                            Empty& operator=(Empty&&) = default;
                            ...
                        };
                        ...
                        ::crubit::internal::VariadicUnionStorage<
                            ::crubit::internal::tag_encoding::Direct<::std::uint32_t, 0>,
                            Empty, Value> storage_;
                        ...
                    };
                }
            );
        },
    );
}

/// Enums with drop glue (but no `Drop` impl of their own) get a `constexpr` destructor that skips
/// the Rust drop thunk during constant evaluation.
#[test]
fn test_format_item_enum_api_v2_drop_glue() {
    let test_src = r#"
        pub struct Payload(pub i32);
        impl Drop for Payload {
            fn drop(&mut self) {}
        }
        impl Default for Payload {
            fn default() -> Self { Self(0) }
        }

        #[derive(Default)]
        pub enum MaybePayload {
            #[default]
            Empty,
            Some(Payload),
        }
    "#;
    test_format_item_with_features(
        test_src,
        "MaybePayload",
        enum_api_v2_features(),
        /* with_kythe_annotations= */ false,
        |result| {
            let result = result.unwrap().unwrap();
            assert_cc_matches!(
                result.main_api.tokens,
                quote! {
                    struct ... MaybePayload final {
                        public:
                        ...
                        constexpr ~MaybePayload();
                        ...
                        struct Empty : public ::crubit::internal::Variant<
                            Empty, ::rust_out::MaybePayload, 0> {
                            public:
                            constexpr explicit Empty(::crubit::internal::VariantKey) {}
                            ...
                        };
                        struct Some : public ::crubit::internal::Variant<
                            Some, ::rust_out::MaybePayload, 1> {
                            public:
                            explicit Some(::crubit::internal::VariantKey, ::rust_out::Payload __field0)
                                : __field0(::std::move(__field0)) {}
                            ...
                        };
                        ...
                        ::crubit::internal::VariadicUnionStorage<...> storage_;
                        ...
                    };
                }
            );
            assert_cc_matches!(
                result.cc_details.tokens,
                quote! {
                    ...
                    constexpr ::rust_out::MaybePayload::~MaybePayload() {
                        if (!::std::is_constant_evaluated()) {
                            __crubit_internal::__crubit_thunk_Drop_udrop_uMaybePayload(*this);
                        }
                    }
                    ...
                }
            );
        },
    );
}

/// Enums with an explicit `Drop` impl of their own keep a non-`constexpr` destructor, since even
/// trivially-destructible variants run `<Self as Drop>::drop`.
#[test]
fn test_format_item_enum_api_v2_custom_drop() {
    let test_src = r#"
        pub enum CustomDrop {
            A,
            B(i32),
        }
        impl Drop for CustomDrop {
            fn drop(&mut self) {}
        }
    "#;
    test_format_item_with_features(
        test_src,
        "CustomDrop",
        enum_api_v2_features(),
        /* with_kythe_annotations= */ false,
        |result| {
            let result = result.unwrap().unwrap();
            assert_cc_matches!(
                result.main_api.tokens,
                quote! {
                    struct ... CustomDrop final {
                        public:
                        ...
                        __COMMENT__ "Drop::drop"
                        ~CustomDrop();
                        ...
                        ::crubit::internal::VariadicUnionStorage<...> storage_;
                        ...
                    };
                }
            );
            assert_cc_matches!(
                result.cc_details.tokens,
                quote! {
                    ...
                    inline ::rust_out::CustomDrop::~CustomDrop() {
                        __crubit_internal::__crubit_thunk_Drop_udrop_uCustomDrop(*this);
                    }
                    ...
                }
            );
        },
    );
}

/// Enums that `enum_api_v2` doesn't support yet keep the opaque blob of bytes, and say why.
#[test]
fn test_format_item_enum_api_v2_fallback() {
    let cases = [
        (
            "pub struct NonMovable(pub i32); \
             impl Drop for NonMovable { fn drop(&mut self) {} } \
             pub enum HasNonMovableField { A, B(NonMovable) }",
            "HasNonMovableField",
            "Not using the `enum_api_v2` bindings for this enum: Variant `B`: Field `0` is not \
             movable in C++",
        ),
        (
            "#[derive(Clone, Copy)] pub enum Collides { Discriminant, B(i32) }",
            "Collides",
            "Not using the `enum_api_v2` bindings for this enum: Variant `Discriminant` would \
             collide with another member of the enum's C++ class",
        ),
        (
            "#[derive(Clone, Copy)] pub enum FieldCollides { A, B { #[allow(non_snake_case)] Make: i32 } }",
            "FieldCollides",
            "Not using the `enum_api_v2` bindings for this enum: Field `Make` of variant `B` \
             would collide with the variant's `Make` function, which constructs the enum; \
             consider renaming the field",
        ),
        (
            "#[derive(Clone, Copy)] pub enum FieldIsDiscriminant { A, B { #[allow(non_snake_case)] kDiscriminant: i32 } }",
            "FieldIsDiscriminant",
            "Not using the `enum_api_v2` bindings for this enum: Field `kDiscriminant` of variant \
             `B` would collide with the variant's `kDiscriminant` constant; consider renaming the \
             field",
        ),
        (
            "#[derive(Clone, Copy)] pub enum FieldNamedLikeVariant { A, B { #[allow(non_snake_case)] B: i32 } }",
            "FieldNamedLikeVariant",
            "Not using the `enum_api_v2` bindings for this enum: Field `B` of variant `B` has the \
             same name as the variant, which C++ doesn't allow for a class with a constructor; \
             consider renaming the field or the variant",
        ),
        (
            "#[derive(Clone, Copy)] pub enum Never { A(i32, std::convert::Infallible) }",
            "Never",
            "Not using the `enum_api_v2` bindings for this enum: Uninhabited enums have no \
             variants to bind",
        ),
    ];
    for (test_src, name, expected_comment) in cases {
        test_format_item_with_features(
            test_src,
            name,
            enum_api_v2_features(),
            /* with_kythe_annotations= */ false,
            |result| {
                let result = result.unwrap().unwrap();
                assert_cc_matches!(
                    result.main_api.tokens,
                    quote! { ... __COMMENT__ #expected_comment ... __opaque_blob_of_bytes ... }
                );
                assert_cc_not_matches!(result.main_api.tokens, quote! { VariadicUnionStorage });
            },
        );
    }
}

#[test]
fn test_multiple_inherent_impl_blocks_ordered_by_def_path() {
    let test_src = r#"
        pub struct SomeStruct(pub i32);

        impl SomeStruct {
            pub fn z_from_first_impl(&self) -> i32 { self.0 }
            pub fn b_from_first_impl(&self) -> i32 { self.0 }
        }

        impl SomeStruct {
            pub fn a_from_second_impl(&self) -> i32 { self.0 }
        }

        impl SomeStruct {
            pub fn c_from_third_impl(&self) -> i32 { self.0 }
        }
    "#;
    test_format_item(test_src, "SomeStruct", |result| {
        let result = result.unwrap().unwrap();
        assert_cc_matches!(
            result.main_api.tokens,
            quote! {
                struct ... SomeStruct final {
                    ...
                    ::std::int32_t z_from_first_impl() const;
                    ...
                    ::std::int32_t b_from_first_impl() const;
                    ...
                    ::std::int32_t a_from_second_impl() const;
                    ...
                    ::std::int32_t c_from_third_impl() const;
                    ...
                };
            }
        );
    });
}

#[test]
fn test_non_bitwise_relocatable_cpp_field_omits_relocating_ctor_and_trivial_abi() {
    let test_src = r#"
        #[doc = "CRUBIT_ANNOTATE: cpp_type=::MockDynamic"]
        #[repr(C)]
        pub struct MockDynamic {
            _data: usize,
            _pin: std::marker::PhantomPinned,
        }
        impl Drop for MockDynamic {
            fn drop(&mut self) {}
        }

        pub struct StructWithCppDynamicField {
            pub dynamic: MockDynamic,
        }

        #[doc = "CRUBIT_ANNOTATE: cpp_type=::MockDynamicNoDtor"]
        #[repr(C)]
        pub struct MockDynamicNoDtor {
            _data: usize,
            _pin: std::marker::PhantomPinned,
        }

        pub struct StructWithCppDynamicNoDtorField {
            pub dynamic: MockDynamicNoDtor,
        }

        pub struct RustOnlyNonUnpin {
            _private: i32,
            _pin: std::marker::PhantomPinned,
        }

        pub struct StructWithBoxedCppDynamicField {
            _boxed: Box<MockDynamic>,
        }
    "#;
    test_format_item(test_src, "StructWithCppDynamicField", |result| {
        let result = result.unwrap().unwrap();
        assert_cc_not_matches!(result.main_api.tokens, quote! { [[clang::trivial_abi]] });
        assert_cc_not_matches!(result.main_api.tokens, quote! { UnsafeRelocateTag });
        assert_cc_not_matches!(result.cc_details.tokens, quote! { memcpy });
        assert_cc_matches!(
            result.main_api.tokens,
            quote! {
                struct ... StructWithCppDynamicField final {
                    ...
                    StructWithCppDynamicField(StructWithCppDynamicField&&) = delete;
                    ...
                };
            }
        );
    });
    test_format_item(test_src, "StructWithCppDynamicNoDtorField", |result| {
        let result = result.unwrap().unwrap();
        assert_cc_not_matches!(result.main_api.tokens, quote! { [[clang::trivial_abi]] });
        assert_cc_not_matches!(result.main_api.tokens, quote! { UnsafeRelocateTag });
        assert_cc_not_matches!(
            result.cc_details.tokens,
            quote! { is_trivially_move_constructible_v }
        );
        assert_cc_matches!(
            result.main_api.tokens,
            quote! {
                struct ... StructWithCppDynamicNoDtorField final {
                    ...
                    ~StructWithCppDynamicNoDtorField() = default;
                    ...
                    StructWithCppDynamicNoDtorField(StructWithCppDynamicNoDtorField&&) = delete;
                    ...
                };
            }
        );
    });
    test_format_item(test_src, "RustOnlyNonUnpin", |result| {
        let result = result.unwrap().unwrap();
        assert_cc_matches!(result.main_api.tokens, quote! { [[clang::trivial_abi]] });
        assert_cc_matches!(result.main_api.tokens, quote! { UnsafeRelocateTag });
    });
    test_format_item(test_src, "StructWithBoxedCppDynamicField", |result| {
        let result = result.unwrap().unwrap();
        assert_cc_not_matches!(result.main_api.tokens, quote! { [[clang::trivial_abi]] });
        assert_cc_matches!(result.main_api.tokens, quote! { UnsafeRelocateTag });
    });
}

#[test]
fn test_format_item_struct_without_copy_or_move_omits_trivial_abi() {
    let test_src = r#"
        pub struct CustomDrop {
            pub x: i32,
        }
        impl Drop for CustomDrop {
            fn drop(&mut self) {}
        }
    "#;
    test_format_item(test_src, "CustomDrop", |result| {
        let result = result.unwrap().unwrap();
        assert_cc_not_matches!(result.main_api.tokens, quote! { [[clang::trivial_abi]] });
    });
}

#[test]
fn test_format_item_struct_with_drop_and_default_keeps_trivial_abi() {
    let test_src = r#"
        #[derive(Default)]
        pub struct CustomDrop {
            pub x: i32,
        }
        impl Drop for CustomDrop {
            fn drop(&mut self) {}
        }
    "#;
    test_format_item(test_src, "CustomDrop", |result| {
        let result = result.unwrap().unwrap();
        assert_cc_matches!(result.main_api.tokens, quote! { [[clang::trivial_abi]] });
    });
}

/// Verifies that a `constexpr` synthesized tuple constructor initializes fields in memory order
/// (which can differ from declaration order) and value-initializes padding members. The padding
/// members are real C++ array members, and constant evaluation requires every member to be
/// initialized, so without this a `constexpr` variable of the type would fail to compile.
#[test]
fn test_synthesized_tuple_struct_ctor_constexpr_reordered_with_padding() {
    let test_src = r#"
        pub struct PaddedManualDefaultTuple(pub u8, pub u32);
        impl Default for PaddedManualDefaultTuple {
            fn default() -> Self {
                Self(0, 0)
            }
        }
    "#;

    test_format_item(test_src, "PaddedManualDefaultTuple", |result| {
        let result = result.unwrap().unwrap();
        assert_cc_matches!(
            result.main_api.tokens,
            quote! {
                constexpr PaddedManualDefaultTuple(
                    ::std::uint8_t __field0,
                    ::std::uint32_t __field1
                ) : __field1(::std::move(__field1)),
                    __field0(::std::move(__field0)),
                    __padding0 {} {}
            }
        );
    });
}

#[test]
fn test_constructor_string_like_priority_constraints() {
    let test_src = r#"
        #[doc = "CRUBIT_ANNOTATE: cpp_type = ::std::string_view"]
        #[doc = "CRUBIT_ANNOTATE: include_path = <string_view>"]
        pub struct MyStringView(pub u8);

        #[doc = "CRUBIT_ANNOTATE: cpp_type = ::std::string"]
        #[doc = "CRUBIT_ANNOTATE: include_path = <string>"]
        pub struct MyString(pub u8);

        pub struct AllFour {
            _x: i32,
        }
        impl From<&str> for AllFour {
            fn from(_: &str) -> Self { Self { _x: 1 } }
        }
        impl From<MyStringView> for AllFour {
            fn from(_: MyStringView) -> Self { Self { _x: 2 } }
        }
        impl From<MyString> for AllFour {
            fn from(_: MyString) -> Self { Self { _x: 3 } }
        }
        impl From<&[u8]> for AllFour {
            fn from(_: &[u8]) -> Self { Self { _x: 4 } }
        }

        pub struct WithoutStrRef {
            _x: i32,
        }
        impl From<MyStringView> for WithoutStrRef {
            fn from(_: MyStringView) -> Self { Self { _x: 2 } }
        }
        impl From<MyString> for WithoutStrRef {
            fn from(_: MyString) -> Self { Self { _x: 3 } }
        }
        impl From<&[u8]> for WithoutStrRef {
            fn from(_: &[u8]) -> Self { Self { _x: 4 } }
        }

        pub struct StrAndViewOnly {
            _x: i32,
        }
        impl From<&str> for StrAndViewOnly {
            fn from(_: &str) -> Self { Self { _x: 1 } }
        }
        impl From<MyStringView> for StrAndViewOnly {
            fn from(_: MyStringView) -> Self { Self { _x: 2 } }
        }

        pub struct BytesOnly {
            _x: i32,
        }
        impl From<&[u8]> for BytesOnly {
            fn from(_: &[u8]) -> Self { Self { _x: 4 } }
        }

        pub struct RustStringAndView {
            _x: i32,
        }
        impl From<String> for RustStringAndView {
            fn from(_: String) -> Self { Self { _x: 1 } }
        }
        impl From<MyStringView> for RustStringAndView {
            fn from(_: MyStringView) -> Self { Self { _x: 2 } }
        }
    "#;

    // Full priority set: `&str` > `string_view` > `string` > `&[u8]`.
    test_format_item(test_src, "AllFour", |result| {
        let result = result.unwrap().unwrap();
        assert_cc_matches!(
            result.main_api.tokens,
            quote! {
                explicit AllFour(::rs::StrRef value);
                ...
                template <typename __CrubitParamT>
                  requires(::std::is_convertible_v<__CrubitParamT&&, ::std::string_view> &&
                           !::std::is_convertible_v<const ::std::remove_reference_t<__CrubitParamT>&, const char*> &&
                           ::std::is_trivially_copyable_v<::std::remove_cvref_t<__CrubitParamT>> &&
                           !::std::is_convertible_v<const ::std::remove_reference_t<__CrubitParamT>&, ::std::span<const ::std::uint8_t>>)
                explicit AllFour(__CrubitParamT&& __crubit_arg);
                ...
                template <typename __CrubitParamT>
                  requires(::std::is_convertible_v<__CrubitParamT&&, ::std::string> &&
                           !::std::is_trivially_copyable_v<::std::remove_cvref_t<__CrubitParamT>>)
                explicit AllFour(__CrubitParamT&& __crubit_arg);
                ...
                template <typename __CrubitParamT>
                  requires(::std::is_convertible_v<__CrubitParamT&&, ::rs::SliceRef<const ::std::uint8_t>> &&
                           (!::std::is_convertible_v<const ::std::remove_reference_t<__CrubitParamT>&, ::std::string_view> ||
                            ::std::is_convertible_v<const ::std::remove_reference_t<__CrubitParamT>&, ::std::span<const ::std::uint8_t>>))
                explicit AllFour(__CrubitParamT&& __crubit_arg);
            }
        );
    });

    // Without `&str`, `string_view` accepts C strings while yielding `std::string` and byte slices.
    test_format_item(test_src, "WithoutStrRef", |result| {
        let result = result.unwrap().unwrap();
        assert_cc_matches!(
            result.main_api.tokens,
            quote! {
                template <typename __CrubitParamT>
                  requires(::std::is_convertible_v<__CrubitParamT&&, ::std::string_view> &&
                           ::std::is_trivially_copyable_v<::std::remove_cvref_t<__CrubitParamT>> &&
                           !::std::is_convertible_v<const ::std::remove_reference_t<__CrubitParamT>&, ::std::span<const ::std::uint8_t>>)
                explicit WithoutStrRef(__CrubitParamT&& __crubit_arg);
            }
        );
        assert_cc_not_matches!(result.main_api.tokens, quote! { const char* });
    });

    // With only `&str` and `string_view`, `string_view` only excludes C strings.
    test_format_item(test_src, "StrAndViewOnly", |result| {
        let result = result.unwrap().unwrap();
        assert_cc_matches!(
            result.main_api.tokens,
            quote! {
                explicit StrAndViewOnly(::rs::StrRef value);
                ...
                template <typename __CrubitParamT>
                  requires(::std::is_convertible_v<__CrubitParamT&&, ::std::string_view> &&
                           !::std::is_convertible_v<const ::std::remove_reference_t<__CrubitParamT>&, const char*>)
                explicit StrAndViewOnly(__CrubitParamT&& __crubit_arg);
            }
        );
        assert_cc_not_matches!(result.main_api.tokens, quote! { is_trivially_copyable_v });
        assert_cc_not_matches!(result.main_api.tokens, quote! { ::std::span });
    });

    // `&[u8]` alone stays unconstrained so `ByteSliceTarget` continues to work.
    test_format_item(test_src, "BytesOnly", |result| {
        let result = result.unwrap().unwrap();
        assert_cc_matches!(
            result.main_api.tokens,
            quote! {
                explicit BytesOnly(::rs::SliceRef<const ::std::uint8_t> value);
            }
        );
        assert_cc_not_matches!(result.main_api.tokens, quote! { __CrubitParamT });
    });

    // Rust `alloc::string::String` is not C++ `::std::string`, so `string_view` stays unconstrained.
    test_format_item(test_src, "RustStringAndView", |result| {
        let result = result.unwrap().unwrap();
        assert_cc_matches!(
            result.main_api.tokens,
            quote! {
                explicit RustStringAndView(::std::string_view value);
            }
        );
        assert_cc_not_matches!(result.main_api.tokens, quote! { __CrubitParamT });
    });
}

#[test]
fn test_constructor_string_like_ref_classification_matches_format_ref() {
    let test_src = r#"
        #[doc = "CRUBIT_ANNOTATE: cpp_type = ::std::string"]
        #[doc = "CRUBIT_ANNOTATE: include_path = <string>"]
        pub struct MyString(pub u8);

        pub struct ExplicitLifetimeStringRef {
            _x: i32,
        }
        impl From<&str> for ExplicitLifetimeStringRef {
            fn from(_: &str) -> Self { Self { _x: 1 } }
        }
        impl<'a> From<&'a MyString> for ExplicitLifetimeStringRef {
            fn from(_: &'a MyString) -> Self { Self { _x: 2 } }
        }

        pub struct ElidedLifetimeStringRef {
            _x: i32,
        }
        impl From<&str> for ElidedLifetimeStringRef {
            fn from(_: &str) -> Self { Self { _x: 1 } }
        }
        impl From<&MyString> for ElidedLifetimeStringRef {
            fn from(_: &MyString) -> Self { Self { _x: 2 } }
        }

        pub struct NestedStringRef {
            _x: i32,
        }
        impl From<&str> for NestedStringRef {
            fn from(_: &str) -> Self { Self { _x: 1 } }
        }
        impl From<&&MyString> for NestedStringRef {
            fn from(_: &&MyString) -> Self { Self { _x: 2 } }
        }

        pub struct ExplicitLifetimeStrAndBytes {
            _x: i32,
        }
        impl<'a> From<&'a str> for ExplicitLifetimeStrAndBytes {
            fn from(_: &'a str) -> Self { Self { _x: 1 } }
        }
        impl<'a> From<&'a [u8]> for ExplicitLifetimeStrAndBytes {
            fn from(_: &'a [u8]) -> Self { Self { _x: 2 } }
        }
    "#;

    // `&'a MyString` formats as a C++ pointer, so it must NOT get `ExcludeBorrowedStrings`.
    test_format_item(test_src, "ExplicitLifetimeStringRef", |result| {
        let result = result.unwrap().unwrap();
        assert_cc_matches!(
            result.main_api.tokens,
            quote! {
                explicit ExplicitLifetimeStringRef(::rs::StrRef value);
                ...
                explicit ExplicitLifetimeStringRef(::std::string const* $a crubit_nonnull value);
            }
        );
        assert_cc_not_matches!(result.main_api.tokens, quote! { __CrubitParamT });
    });

    // Elided `&MyString` formats as `::std::string const&`, so it DOES get
    // `ExcludeBorrowedStrings`.
    test_format_item(test_src, "ElidedLifetimeStringRef", |result| {
        let result = result.unwrap().unwrap();
        assert_cc_matches!(
            result.main_api.tokens,
            quote! {
                explicit ElidedLifetimeStringRef(::rs::StrRef value);
                ...
                template <typename __CrubitParamT>
                  requires(::std::is_convertible_v<__CrubitParamT&&, ::std::string const&> &&
                           !::std::is_trivially_copyable_v<::std::remove_cvref_t<__CrubitParamT>>)
                explicit ElidedLifetimeStringRef(__CrubitParamT&& __crubit_arg);
            }
        );
    });

    // `&&MyString` formats the inner ref in `TypeLocation::Other` as a C++ pointer, so it must
    // NOT get `ExcludeBorrowedStrings`.
    test_format_item(test_src, "NestedStringRef", |result| {
        let result = result.unwrap().unwrap();
        assert_cc_matches!(
            result.main_api.tokens,
            quote! {
                explicit NestedStringRef(::rs::StrRef value);
                ...
                explicit NestedStringRef(::std::string const* crubit_nonnull const& value);
            }
        );
        assert_cc_not_matches!(result.main_api.tokens, quote! { __CrubitParamT });
    });

    // `&'a str` and `&'a [u8]` still format as `::rs::StrRef` and `::rs::SliceRef` despite
    // explicit lifetimes, so `&'a [u8]` still gets `ExcludeAllStrings`.
    test_format_item(test_src, "ExplicitLifetimeStrAndBytes", |result| {
        let result = result.unwrap().unwrap();
        assert_cc_matches!(
            result.main_api.tokens,
            quote! {
                explicit ExplicitLifetimeStrAndBytes(::rs::StrRef value);
                ...
                template <typename __CrubitParamT>
                  requires(::std::is_convertible_v<__CrubitParamT&&, ::rs::SliceRef<const ::std::uint8_t>> &&
                           (!::std::is_convertible_v<const ::std::remove_reference_t<__CrubitParamT>&, ::std::string_view> ||
                            ::std::is_convertible_v<const ::std::remove_reference_t<__CrubitParamT>&, ::std::span<const ::std::uint8_t>>))
                explicit ExplicitLifetimeStrAndBytes(__CrubitParamT&& __crubit_arg);
            }
        );
    });
}
