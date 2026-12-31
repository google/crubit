// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use arc_anyhow::Result;
use code_gen_utils::make_rs_ident;
use database::code_snippet::BindingsTokens;
use generate_struct_and_union::generate_derives;
use googletest::matchers::{contains_substring, eq, not};
use googletest::{expect_eq, expect_false, expect_that, expect_true, gtest};
use ir_testing::{make_test_ir, make_test_ir_dependency, retrieve_record, with_lifetime_macros};
use multiplatform_ir_testing::{ir_proto_from_cc, ir_proto_from_record_impl_debug_cc};
use multiplatform_testing::test_platform;
use proc_macro2::{Literal, TokenStream};
use quote::quote;
use test_generators::{
    generate_bindings_tokens_for_test, generate_bindings_tokens_from_assumed_lifetimes_cc,
    generate_bindings_tokens_from_cc, generate_bindings_tokens_from_cc_dependency,
    generate_bindings_tokens_from_cc_with_features,
    generate_bindings_tokens_from_record_impl_debug_cc,
};
use token_stream_matchers::{
    assert_cc_matches, assert_cc_not_matches, assert_rs_matches, assert_rs_not_matches,
};
use token_stream_printer::{rs_tokens_to_formatted_string_for_tests, tokens_to_string};

#[gtest]
fn test_template_in_dependency_and_alias_in_current_target() -> Result<()> {
    // See also the test with the same name in `ir_proto_from_cc_test.rs`.
    let dependency_src = r#" #pragma clang lifetime_elision
                template <typename T>
                struct [[clang::annotate("crubit_always_instantiate")]] MyTemplate {
                    ~MyTemplate();
                    T GetValue() { return field; }
                    T field;
                }; "#;
    let current_target_src = r#"
                using MyAliasOfTemplate = MyTemplate<int>; "#;
    let BindingsTokens { rs_api, rs_api_impl } =
        generate_bindings_tokens_from_cc_dependency(current_target_src, dependency_src)?;
    assert_rs_matches!(
        rs_api,
        quote! {
            #[repr(C)]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=MyTemplate < int >")]
            pub struct MyAliasOfTemplate {
                pub field: ::ffi_11::c_int,
            }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            impl MyAliasOfTemplate {
                #[doc = " Generated from: test/dependency_header.h;l=5"]
                #[inline(always)]
                pub fn GetValue<'a>(self: ... Pin<&'a mut Self>) -> ::ffi_11::c_int {
                    unsafe { self::my_alias_of_template::GetValue(self) }
                }
            }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            #[doc(hidden)]
            pub type __CcTemplateInst10MyTemplateIiE = crate::MyAliasOfTemplate;
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            mod detail { ...  unsafe extern "C" {
                ...
                pub(crate) unsafe fn
                ...<'a>(
                    __this: ... Pin<&'a mut crate::MyAliasOfTemplate>
                ) -> ::ffi_11::c_int;
                ...
            } }
        }
    );
    assert_cc_matches!(
        rs_api_impl,
        quote! {
            extern "C"
            int ... (
                    struct MyTemplate<int>* __this) {
                return __this->GetValue();
            }
        }
    );

    Ok(())
}

#[gtest]
fn test_template_with_out_of_line_definition() -> Result<()> {
    // See also an end-to-end test in the `test/templates/out_of_line_definition`
    // directory.
    let BindingsTokens { rs_api_impl, .. } = generate_bindings_tokens_from_cc(
        r#"
            template <typename T>
            class [[clang::annotate("crubit_always_instantiate")]] MyTemplate final {
             public:
              static MyTemplate Create(T value);
              const T& value() const;

             private:
              T value_;
            };

            using MyTypeAlias = MyTemplate<int>; "#,
    )?;

    // Even though the member functions above are *not* defined inline (e.g.
    // IR::Func::is_inline is false), they still need to have thunks generated for
    // them (to force/guarantee that the class template and its members get
    // instantiated).  This is also covered in the following end-to-end
    // tests:
    // - test/templates/out_of_line_definition/ - without a thunk, the template won't be
    //   instantiated and Rust bindings won't be able to call the member function (there will be no
    //   instantiation of the member function in the C++ object files)
    // - test/templates/definition_in_cc/ - the instantiation happens in the .cc file and therefore
    //   the thunk is not *required* (but it doesn't hurt to have the thunk)
    assert_cc_matches!(
        rs_api_impl,
        quote! {
            extern "C" void
            ... (
                class MyTemplate<int>* __return, int value) {
              new (__return) auto(MyTemplate<int>::Create(value));
            }
        }
    );
    assert_cc_matches!(
        rs_api_impl,
        quote! {
            extern "C" int const*
            ... (
                    class MyTemplate<int> const * __this) {
                return std::addressof(__this->value());
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_simple_struct() -> Result<()> {
    let BindingsTokens { rs_api, rs_api_impl } = generate_bindings_tokens_from_cc(
        r#"
        struct SomeStruct final {
            ~SomeStruct() {}
            int public_int;
          protected:
            int protected_int;
          private:
           int private_int;
        };
    "#,
    )?;
    assert_rs_matches!(
        rs_api,
        quote! {
            #[::ctor::recursively_pinned(PinnedDrop)]
            #[cfi_encoding = "10SomeStruct"]
            #[repr(C, align(4))]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=SomeStruct")]
            pub struct SomeStruct {
                __non_field_data: [::core::cell::Cell<::core::mem::MaybeUninit<u8>>; 0],
                pub public_int: ::ffi_11::c_int,
                #[doc = " Reason for representing this field as a blob of bytes:\n Types of non-public C++ fields can be elided away"]
                pub(crate) protected_int: [::core::cell::Cell<::core::mem::MaybeUninit<u8>>; 4],
                #[doc = " Reason for representing this field as a blob of bytes:\n Types of non-public C++ fields can be elided away"]
                pub(crate) private_int: [::core::cell::Cell<::core::mem::MaybeUninit<u8>>; 4],
            }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            const _ : () = {
                ...
                assert!(::core::mem::size_of::<crate::SomeStruct>() == 12);
                assert!(::core::mem::align_of::<crate::SomeStruct>() == 4);
                static_assertions::assert_impl_all!(crate::SomeStruct: Drop);
                static_assertions::assert_not_impl_any!(crate::SomeStruct: Copy);
                assert!(::core::mem::offset_of!(crate::SomeStruct, public_int) == 0);
                assert!(::core::mem::offset_of!(crate::SomeStruct, protected_int) == 4);
                assert!(::core::mem::offset_of!(crate::SomeStruct, private_int) == 8);
                ...
            };
        }
    );
    assert_cc_matches!(
        rs_api_impl,
        quote! {
            extern "C" void ...(struct SomeStruct * __this) {
                std::destroy_at(__this);
            }
        }
    );
    assert_cc_matches!(
        rs_api_impl,
        quote! {
            static_assert(CRUBIT_SIZEOF(struct SomeStruct) == 12);
            static_assert(alignof(struct SomeStruct) == 4);
            static_assert(CRUBIT_OFFSET_OF(public_int, struct SomeStruct) == 0);
        }
    );
    Ok(())
}

#[gtest]
fn test_struct_vs_class() -> Result<()> {
    let BindingsTokens { rs_api, rs_api_impl } = generate_bindings_tokens_from_cc(
        r#"
        struct SomeStruct final {
            SomeStruct() {}
            int field;
        };
        class SomeClass final {
          public:
            SomeClass() {}
            int field;
        };
    "#,
    )?;

    // A Rust `struct` is generated for both `SomeStruct` and `SomeClass`.
    assert_rs_matches!(rs_api, quote! { pub struct SomeStruct },);
    assert_rs_matches!(rs_api, quote! { pub struct SomeClass },);

    // But in C++ we still should refer to `struct SomeStruct` and `class
    // SomeClass`. See also b/238212337.
    assert_cc_matches!(rs_api_impl, quote! { struct SomeStruct * __this });
    assert_cc_matches!(rs_api_impl, quote! { class SomeClass * __this });
    assert_cc_matches!(
        rs_api_impl,
        quote! { static_assert(CRUBIT_SIZEOF(struct SomeStruct) == 4); }
    );
    assert_cc_matches!(rs_api_impl, quote! { static_assert(CRUBIT_SIZEOF(class SomeClass) == 4); });
    Ok(())
}

#[gtest]
fn test_struct_vs_typedefed_struct() -> Result<()> {
    let BindingsTokens { rs_api, rs_api_impl } = generate_bindings_tokens_from_cc(
        r#"
        struct SomeStruct final {
          int x;
        } __attribute__((aligned(16)));
        typedef struct {
          int x;
        } SomeAnonStruct __attribute__((aligned(16)));
    "#,
    )?;

    // A `struct` is generated for both `SomeStruct` and `SomeAnonStruct`, both
    // in Rust and in C++.
    assert_rs_matches!(rs_api, quote! { pub struct SomeStruct },);
    assert_rs_matches!(rs_api, quote! { pub struct SomeAnonStruct },);
    assert_rs_matches!(rs_api_impl, quote! { struct SomeStruct * __this },);
    assert_rs_matches!(rs_api_impl, quote! { SomeAnonStruct * __this },);

    // In C++, both have align == 16, but size for `SomeAnonStruct` is not aligned.
    // `SomeAnonStruct` won't have `struct` in the assert.
    assert_cc_matches!(rs_api_impl, quote! { static_assert(alignof(struct SomeStruct) == 16); });
    assert_cc_matches!(rs_api_impl, quote! { static_assert(alignof(SomeAnonStruct) == 16); });
    assert_cc_matches!(
        rs_api_impl,
        quote! { static_assert(CRUBIT_SIZEOF(struct SomeStruct) == 16); }
    );
    assert_cc_matches!(rs_api_impl, quote! { static_assert(CRUBIT_SIZEOF(SomeAnonStruct) == 16); });

    // In Rust, both have align == 16 and size == 16.
    assert_rs_matches!(
        rs_api,
        quote! { assert!(::core::mem::size_of::<crate::SomeStruct>() == 16); }
    );
    assert_rs_matches!(
        rs_api,
        quote! { assert!(::core::mem::align_of::<crate::SomeStruct>() == 16); }
    );
    assert_rs_matches!(
        rs_api,
        quote! { assert!(::core::mem::size_of::<crate::SomeAnonStruct>() == 16); }
    );
    assert_rs_matches!(
        rs_api,
        quote! { assert!(::core::mem::align_of::<crate::SomeAnonStruct>() == 16); }
    );

    Ok(())
}

#[gtest]
fn test_record_with_unsupported_field_type() -> Result<()> {
    // Using a volatile field because it's currently not supported.
    // But... any other unsupported type would also work for this test.
    let rs_api = generate_bindings_tokens_from_cc(
        r#"
        struct StructWithUnsupportedField {
          // Doc comment for `my_field`.
          volatile int my_field;
        };
    "#,
    )?
    .rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            #[repr(C, align(4))]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=StructWithUnsupportedField")]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
            pub struct StructWithUnsupportedField {
                #[doc = " Doc comment for `my_field`.\n \n Reason for representing this field as a blob of bytes:\n Unsupported `volatile` qualifier: volatile int"]
                pub(crate) my_field: [::core::mem::MaybeUninit<u8>; 4],
            }
            ...
            const _: () = {
                ...
                assert!(
                ::core::mem::offset_of!(crate::StructWithUnsupportedField, my_field) == 0);
                ...
            };
        }
    );
    Ok(())
}

/// This is a regression test for b/283835873 where the alignment of the
/// generated struct was wrong/missing.
#[gtest]
fn test_struct_with_only_bitfields() -> Result<()> {
    let BindingsTokens { rs_api, .. } = generate_bindings_tokens_from_cc(
        r#"
            struct SomeStruct {
              char32_t code_point : 31;
              enum : char32_t {
                ok = 0,
                error = 1
              } status : 1;
            };
            static_assert(sizeof(SomeStruct) == 4);
            static_assert(alignof(SomeStruct) == 4);
        "#,
    )?;
    assert_rs_matches!(
        rs_api,
        quote! {
           #[repr(C, align(4))]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=SomeStruct")]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
           pub struct SomeStruct { ...  }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            const _: () = {
                ...
                assert!(::core::mem::size_of::<crate::SomeStruct>() == 4);
                assert!(::core::mem::align_of::<crate::SomeStruct>() == 4);
                ...
            };
        }
    );
    Ok(())
}

#[gtest]
fn test_struct_with_unnamed_bitfield_member() -> Result<()> {
    // This test input causes `field_decl->getName()` to return an empty string.
    // This example is based on `struct timex` from bits/timex.h
    let BindingsTokens { rs_api, .. } = generate_bindings_tokens_from_cc(
        r#"
        struct SomeStruct {
            int first_field;
            int :32;
            int last_field;
        }; "#,
    )?;
    assert_rs_matches!(
        rs_api,
        quote! {
            #[repr(C, align(4))]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=SomeStruct")]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
            pub struct SomeStruct {
                pub first_field: ::ffi_11::c_int, ...
                __bitfields1: [::core::mem::MaybeUninit<u8>; 4],
                pub last_field: ::ffi_11::c_int,
            }
            ...
            const _: () = {
                ...
                assert!(::core::mem::offset_of!(crate::SomeStruct, first_field) == 0);
                assert!(::core::mem::offset_of!(crate::SomeStruct, last_field) == 8);
                ...
            };
        }
    );
    Ok(())
}

/// Classes with a non-public destructor shouldn't be constructible, not
/// even via Copy/Clone.
#[gtest]
fn test_trivial_nonpublic_destructor() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_assumed_lifetimes_cc(
        r#"
        struct Indestructible final {
          Indestructible() = default;
          Indestructible(int);
          Indestructible(const Indestructible&) = default;
          void Foo() const;
         private:
          ~Indestructible() = default;
        };

        Indestructible ReturnsValue();
        void TakesValue(Indestructible);
        void TakesReference(const Indestructible& x);
    "#,
    )?
    .rs_api;
    // It isn't available by value:
    expect_that!(
        rs_api.to_string(),
        contains_substring("`Indestructible` can't be used by-value because it has a non-public or deleted destructor"),
    );
    assert_rs_not_matches!(rs_api, quote! {ReturnsValue});
    // ... but it is otherwise available:
    assert_rs_matches!(rs_api, quote! {struct Indestructible});
    assert_rs_matches!(rs_api, quote! {fn Foo<'__this>(&'__this self)});
    assert_rs_matches!(rs_api, quote! {fn TakesReference<'x>(x: &'x crate::Indestructible)});
    Ok(())
}

#[gtest]
fn test_nontrivial_nonpublic_destructor() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_assumed_lifetimes_cc(
        r#"
        struct Indestructible final {
          Indestructible() = default;
          Indestructible(int);
          Indestructible(const Indestructible&) = default;
          void Foo() const;
         private:
          ~Indestructible() {}
        };

        Indestructible ReturnsValue();
        void TakesValue(Indestructible);
        void TakesReference(const Indestructible& x);
    "#,
    )?
    .rs_api;
    // It isn't available by value:
    assert_rs_not_matches!(rs_api, quote! {CtorNew});
    assert_rs_not_matches!(rs_api, quote! {ReturnsValue});
    expect_that!(
        rs_api.to_string(),
        contains_substring("`Indestructible` can't be used by-value because it has a non-public or deleted destructor"),
    );
    // ... but it is otherwise available:
    assert_rs_matches!(rs_api, quote! {struct Indestructible});
    assert_rs_matches!(rs_api, quote! {fn Foo<'__this>(&'__this self)});
    assert_rs_matches!(rs_api, quote! {fn TakesReference<'x>(x: &'x crate::Indestructible)});
    Ok(())
}

/// A public field whose type has an explicit `$unknown` lifetime is left opaque, instead of being
/// emitted with an undeclared `'unknown` (a rustc error) or as `'static` (which would let safe code
/// read a dangling view).
#[gtest]
fn test_field_with_explicit_unknown_lifetime_is_opaque() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_assumed_lifetimes_cc(
        r#"
        struct LIFETIME_PARAMS("p") View final { int* $p p; };
        struct S final {
          View $unknown v;
          int x;
        };
    "#,
    )?
    .rs_api;
    let rs_api_str = rs_api.to_string();
    expect_that!(rs_api_str, not(contains_substring("'unknown")));
    expect_that!(rs_api_str, contains_substring("with an `$unknown` lifetime are not supported"));
    assert_rs_not_matches!(rs_api, quote! { pub v: });
    assert_rs_matches!(rs_api, quote! { pub x: ::ffi_11::c_int });
    Ok(())
}

/// An `$unknown` nested in a field type's template arguments or pointee also leaves the field
/// opaque. `$unknown` on a pointer level, including one inside a template argument, is dropped,
/// as for other raw pointers.
#[gtest]
fn test_field_with_nested_explicit_unknown_lifetime_is_opaque() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_assumed_lifetimes_cc(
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
        struct LIFETIME_PARAMS("p") View final { int* $p p; };
        struct S2 final { std::optional<View $unknown> o; int x; };
        struct S3 final { std::pair<View $unknown, int> p; };
        struct S4 final { View $unknown* vp; };
        struct S5 final { const int* $unknown ip; };
        struct S6 final { std::optional<const int* $unknown> oip; };
        struct S7 final { std::pair<int& $unknown, int> rp; };
    "#,
    )?
    .rs_api;
    let rs_api_str = rs_api.to_string();
    expect_that!(rs_api_str, not(contains_substring("'unknown")));
    // Each opaque field is a private blob of bytes with the `$unknown` error as its reason.
    // `std::optional<View $unknown>` (a uniform-repr template):
    assert_rs_matches!(rs_api, quote! { pub struct S2 });
    // (The blob sizes depend on the platform, so only the prefix is matched.)
    let opaque =
        |name: &str| format!("pub (crate) {name} : [:: core :: mem :: MaybeUninit < u8 > ;");
    expect_that!(rs_api_str, contains_substring(opaque("o")));
    assert_rs_matches!(rs_api, quote! { pub x: ::ffi_11::c_int });
    // `std::pair<View $unknown, int>` (a template instantiation):
    assert_rs_matches!(rs_api, quote! { pub struct S3 });
    expect_that!(rs_api_str, contains_substring(opaque("p")));
    // `View $unknown*`:
    expect_that!(rs_api_str, contains_substring(opaque("vp")));
    expect_that!(
        rs_api_str.matches("with an `$unknown` lifetime are not supported").count(),
        eq(3)
    );
    // `const int* $unknown`: the raw pointer carries no lifetime in Rust, also inside a template
    // argument.
    assert_rs_matches!(rs_api, quote! { pub ip: *const ::ffi_11::c_int });
    assert_rs_matches!(
        rs_api,
        quote! { pub oip: ::cc_std::std::trivial_optional::<*const ::ffi_11::c_int> }
    );
    // Likewise for a reference, which a field binds as a raw pointer.
    expect_that!(rs_api_str, not(contains_substring(opaque("rp"))));
    Ok(())
}

/// trivial abstract structs shouldn't be constructible, not even via
/// Copy/Clone.
///
/// Right now, a struct can only be Copy/Clone if it's final, but that
/// restriction will likely be lifted later.
#[gtest]
fn test_trivial_abstract_by_value() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_assumed_lifetimes_cc(
        r#"
        struct Abstract final {
          Abstract() = default;
          Abstract(int);
          Abstract(const Abstract&) = default;
          virtual void Foo() const = 0;
          void Nonvirtual() const;
        };
        void TakesAbstract(const Abstract& a);
    "#,
    )?
    .rs_api;
    // It isn't available by value:
    assert_rs_not_matches!(rs_api, quote! {Default});
    assert_rs_not_matches!(rs_api, quote! {From});
    assert_rs_not_matches!(rs_api, quote! {derive ( ... Copy ... )});
    assert_rs_not_matches!(rs_api, quote! {derive ( ... Clone ... )});
    // ... but it is otherwise available:
    assert_rs_matches!(rs_api, quote! {struct Abstract});
    assert_rs_matches!(rs_api, quote! {fn Foo<'__this>(&'__this self)});
    assert_rs_matches!(rs_api, quote! {fn Nonvirtual<'__this>(&'__this self)});
    assert_rs_matches!(rs_api, quote! {fn TakesAbstract<'a>(a: &'a crate::Abstract)});
    Ok(())
}

#[gtest]
fn test_nontrivial_abstract_by_value() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_assumed_lifetimes_cc(
        r#"
        struct Abstract final {
          Abstract() {};
          Abstract(int);
          Abstract(const Abstract&) {}
          virtual void Foo() const = 0;
          void Nonvirtual() const;
        };
        void TakesAbstract(const Abstract& a);
    "#,
    )?
    .rs_api;
    assert_rs_not_matches!(rs_api, quote! {CtorNew});
    // ... but it is otherwise available:
    assert_rs_matches!(rs_api, quote! {struct Abstract});
    assert_rs_matches!(rs_api, quote! {fn Foo<'__this>(&'__this self)});
    assert_rs_matches!(rs_api, quote! {fn Nonvirtual<'__this>(&'__this self)});
    assert_rs_matches!(rs_api, quote! {fn TakesAbstract<'a>(a: &'a crate::Abstract)});
    Ok(())
}

#[gtest]
fn test_struct_with_multiple_unused_lifetime_params() -> Result<()> {
    let cc_src = with_lifetime_macros(
        r#"
        struct LIFETIME_PARAMS("a", "b") EmptyPairView {};
        struct LIFETIME_PARAMS("a", "b") PairView {
          int count;
        };
    "#,
    );
    let rs_api = generate_bindings_tokens_from_assumed_lifetimes_cc(&cc_src)?.rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            pub struct EmptyPairView<'a, 'b> {
                __non_field_data: [::core::mem::MaybeUninit<u8>; 1],
                __marker_a: ::core::marker::PhantomData<fn(&'a ()) -> &'a ()>,
                __marker_b: ::core::marker::PhantomData<fn(&'b ()) -> &'b ()>,
            }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            pub struct PairView<'a, 'b> {
                pub count: ::ffi_11::c_int,
                __marker_a: ::core::marker::PhantomData<fn(&'a ()) -> &'a ()>,
                __marker_b: ::core::marker::PhantomData<fn(&'b ()) -> &'b ()>,
            }
        }
    );
    rs_tokens_to_formatted_string_for_tests(rs_api)?;
    Ok(())
}

#[gtest]
fn test_upcast_with_lifetime_params() -> Result<()> {
    let cc_src = with_lifetime_macros(
        r#"
        struct Base {
          virtual ~Base() {}
          void Method() const {}
        };
        struct LIFETIME_PARAMS("a") Derived : public Base {
          const int* $a ptr;
        };
        struct LIFETIME_PARAMS("a") VirtualDerived : public virtual Base {
          const int* $a ptr;
        };
        struct LIFETIME_PARAMS("a") BaseWithLifetime {
          const int* $a ptr;
        };
        struct DerivedFromBaseWithLifetime : public BaseWithLifetime {};
    "#,
    );
    let rs_api = generate_bindings_tokens_from_assumed_lifetimes_cc(&cc_src)?.rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            unsafe impl<'a> oops::Inherits<crate::Base> for crate::Derived<'a> {
                unsafe fn upcast_ptr(derived: *const Self) -> *const crate::Base {
                    ...
                }
            }
            unsafe impl<'a> oops::InheritsPinned<crate::Base> for crate::Derived<'a> {}
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            unsafe impl<'a> oops::InheritsVirtual<crate::Base> for crate::VirtualDerived<'a> {
                unsafe fn upcast_ptr_to_virtual_base(derived: *const Self) -> *const crate::Base {
                    ...
                }
            }
        }
    );
    assert_rs_not_matches!(
        rs_api,
        quote! {
            unsafe impl oops::Inherits<crate::BaseWithLifetime<'static>> for crate::DerivedFromBaseWithLifetime
        }
    );
    rs_tokens_to_formatted_string_for_tests(rs_api)?;
    Ok(())
}

#[gtest]
fn test_struct_with_unnamed_struct_and_union_members() -> Result<()> {
    // This test input causes `field_decl->getName()` to return an empty string.
    // See also:
    // - https://en.cppreference.com/w/c/language/struct: "[...] an unnamed member of a struct whose
    //   type is a struct without name is known as anonymous struct."
    // - https://rust-lang.github.io/rfcs/2102-unnamed-fields.html
    let BindingsTokens { rs_api, .. } = generate_bindings_tokens_from_cc(
        r#"
        struct StructWithUnnamedMembers {
          int first_field;

          struct {
            int anonymous_struct_field_1;
            int anonymous_struct_field_2;
          };
          union {
            int anonymous_union_field_1;
            int anonymous_union_field_2;
          };

          int last_field;
        }; "#,
    )?;
    // Once anonymous structs and unions are supported, `__unnamed_field1` and `__unnamed_field2`
    // should have a real, usable type.
    assert_rs_matches!(
        rs_api,
        quote! {
            #[repr(C, align(4))]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=StructWithUnnamedMembers")]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
            pub struct StructWithUnnamedMembers {
               pub first_field: ::ffi_11::c_int,
               #[doc =" Reason for representing this field as a blob of bytes:\n Unsupported type 'StructWithUnnamedMembers::(anonymous struct at ./ir_from_cc_virtual_header.h:7:11)': No generated bindings found for ''"]
               pub(crate) __unnamed_field1: [::core::mem::MaybeUninit<u8>; 8],
               #[doc =" Reason for representing this field as a blob of bytes:\n Unsupported type 'StructWithUnnamedMembers::(anonymous union at ./ir_from_cc_virtual_header.h:11:11)': No generated bindings found for ''"]
               pub(crate) __unnamed_field2: [::core::mem::MaybeUninit<u8>; 4],
               pub last_field: ::ffi_11::c_int,
            }
            ...
            const _: () = {
                ...
                assert!(::core::mem::offset_of!(
                    crate::StructWithUnnamedMembers, first_field) == 0);
                assert!(::core::mem::offset_of!(
                   crate::StructWithUnnamedMembers, __unnamed_field1) == 4);
                assert!(::core::mem::offset_of!(
                   crate::StructWithUnnamedMembers, __unnamed_field2) == 12);
                assert!(::core::mem::offset_of!(
                   crate::StructWithUnnamedMembers, last_field) == 16);
                ...
            };
        }
    );
    Ok(())
}

#[track_caller]
fn assert_derives(cc_src: &str, record_name: &str, expected: &[&str]) {
    let proto = ir_proto_from_cc(cc_src).unwrap();
    let ir = make_test_ir(&proto).unwrap();
    let record = retrieve_record(&ir, record_name);
    let derives: Vec<TokenStream> = generate_derives(record).0;
    let formatted_derives: Vec<String> =
        derives.into_iter().map(|d| tokens_to_string(d).unwrap()).collect();
    expect_eq!(formatted_derives, expected);
}

#[gtest]
fn test_copy_derives() {
    assert_derives("struct S final {};", "S", &["Clone", "Copy", "::ctor::MoveAndAssignViaCopy"]);
}

#[gtest]
fn test_copy_derives_not_rust_movable() {
    assert_derives("struct S final { ~S() {} };", "S", &[]);
}

#[gtest]
fn test_copy_derives_ctor_deleted() {
    assert_derives("struct S final { S(const S&) = delete; };", "S", &[]);
}

#[gtest]
fn test_copy_derives_ctor_nontrivial_members() {
    assert_derives("struct A { A(const A&) = delete; }; struct S final { A a; };", "S", &[]);
}

#[gtest]
fn test_copy_derives_ctor_nontrivial_self() {
    assert_derives("struct S final { S(const S&) {} };", "S", &[]);
}

/// In Rust, a Drop type cannot be Copy.
#[gtest]
fn test_copy_derives_dtor_nontrivial_self_because_of_direct_dtor() {
    assert_derives("struct S final { ~S() {} };", "S", &[]);
}

#[gtest]
fn test_copy_derives_dtor_nontrivial_self_because_of_indirect_dtor() {
    assert_derives("struct A { ~A() {} }; struct S final { A a; };", "S", &[]);
}

#[gtest]
fn test_base_class_subobject_layout() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"
        // We make `Base` non-POD to force `Derived::z` to live inside the tail padding of `Base`.
        // On the Itanium ABI, this would not happen if `Base` were a POD type.
        struct Base {
          Base() {}
          __INT64_TYPE__ x;
          char y;
        };
        struct Derived final : Base {
          __INT16_TYPE__ z;
        };
    "#,
    )?
    .rs_api;
    // The Microsoft C++ ABI does not reuse the tail padding of a base class
    // subobject, so `Derived::z` lands after the padding of `Base`.
    let base_subobject_size = if test_platform().uses_msvc_cxx_abi() {
        quote! { 16 }
    } else {
        quote! { 10 }
    };
    assert_rs_matches!(
        rs_api,
        quote! {
            #[repr(C, align(8))]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=Derived")]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
            pub struct Derived {
                __non_field_data: [::core::mem::MaybeUninit<u8>; #base_subobject_size],
                pub z: ::ffi_11::c_short,
            }
        }
    );
    Ok(())
}

/// The same as test_base_class_subobject_layout, but with multiple
/// inheritance.
#[gtest]
fn test_base_class_multiple_inheritance_subobject_layout() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"
        class Base1 {__INT64_TYPE__ x;};
        class Base2 {char y;};
        struct Derived final : Base1, Base2 {__INT16_TYPE__ z;};
    "#,
    )?
    .rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            #[repr(C, align(8))]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=Derived")]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
            pub struct Derived {
                __non_field_data: [::core::mem::MaybeUninit<u8>; 10],
                pub z: ::ffi_11::c_short,
            }
        }
    );
    Ok(())
}

/// The same as test_base_class_subobject_layout, but with a chain of
/// inheritance.
#[gtest]
fn test_base_class_deep_inheritance_subobject_layout() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"
        class Base1 {__INT64_TYPE__ x;};
        class Base2 : Base1 {char y;};
        struct Derived final : Base2 {__INT16_TYPE__ z;};
    "#,
    )?
    .rs_api;
    // The Microsoft C++ ABI does not reuse the tail padding of a base class
    // subobject, so `Derived::z` lands after the padding of `Base2`.
    let base_subobject_size = if test_platform().uses_msvc_cxx_abi() {
        quote! { 16 }
    } else {
        quote! { 10 }
    };
    assert_rs_matches!(
        rs_api,
        quote! {
            #[repr(C, align(8))]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=Derived")]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
            pub struct Derived {
                __non_field_data: [::core::mem::MaybeUninit<u8>; #base_subobject_size],
                pub z: ::ffi_11::c_short,
            }
        }
    );
    Ok(())
}

/// For derived classes with no data members, we can't use the offset of the
/// first member to determine the size of the base class subobjects.
#[gtest]
fn test_base_class_subobject_fieldless_layout() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"
        class Base {__INT64_TYPE__ x; char y;};
        struct Derived final : Base {};
    "#,
    )?
    .rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            #[repr(C, align(8))]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=Derived")]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
            pub struct Derived {
                __non_field_data: [::core::mem::MaybeUninit<u8>; 16],
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_base_class_subobject_empty_fieldless() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"
        class Base {};
        struct Derived final : Base {};
    "#,
    )?
    .rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            #[repr(C)]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=Derived")]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
            pub struct Derived {
                ...
                __non_field_data: [::core::mem::MaybeUninit<u8>; 1],
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_base_class_subobject_empty() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"
        class Base {};
        struct Derived final : Base {
            __INT16_TYPE__ x;
        };
    "#,
    )?
    .rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=Derived")]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
            pub struct Derived {
                pub x: ::ffi_11::c_short,
            }
        }
    );
    Ok(())
}

/// Non-aggregate structs can't be directly initialized, because we add
/// a zero-sized private field to the bindings.
#[gtest]
fn test_non_aggregate_struct_private_field() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"
        struct NonAggregate {
            NonAggregate() {}

            __INT16_TYPE__ x = 0;
        };
    "#,
    )?
    .rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            pub struct NonAggregate {
                __non_field_data:  [::core::mem::MaybeUninit<u8>; 0],
                pub x: ::ffi_11::c_short,
            }
        }
    );
    Ok(())
}

/// When a field is [[no_unique_address]], it occupies the space up to the
/// next field.
#[gtest]
fn test_no_unique_address() -> Result<()> {
    let no_unique_address_attr = test_platform().no_unique_address_attr();
    let rs_api = generate_bindings_tokens_from_cc(&format!(
        r#"
        class Field1 {{__INT64_TYPE__ x;}};
        class Field2 {{char y;}};
        struct Struct final {{
            {no_unique_address_attr} Field1 field1;
            {no_unique_address_attr} Field2 field2;
            __INT16_TYPE__ z;
        }};
    "#,
    ))?
    .rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            #[repr(C, align(8))]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=Struct")]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
            pub struct Struct {
                ...
                pub(crate) field1: [::core::mem::MaybeUninit<u8>; 8],
                ...
                pub(crate) field2: [::core::mem::MaybeUninit<u8>; 2],
                pub z: ::ffi_11::c_short,
            }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            impl Struct {
                pub fn field1(&self) -> &crate::Field1 {
                    unsafe {
                        let ptr = (self as *const Self as *const u8).offset(0);
                        &*(ptr as *const crate::Field1)
                    }
                }
                pub fn field2(&self) -> &crate::Field2 {
                    unsafe {
                        let ptr = (self as *const Self as *const u8).offset(8);
                        &*(ptr as *const crate::Field2)
                    }
                }
            }
        }
    );
    Ok(())
}

/// When a [[no_unique_address]] field is the last one, it occupies the rest
/// of the object.
#[gtest]
fn test_no_unique_address_last_field() -> Result<()> {
    let no_unique_address_attr = test_platform().no_unique_address_attr();
    let rs_api = generate_bindings_tokens_from_cc(&format!(
        r#"
        class Field1 {{__INT64_TYPE__ x;}};
        class Field2 {{char y;}};
        struct Struct final {{
            {no_unique_address_attr} Field1 field1;
            {no_unique_address_attr} Field2 field2;
        }};
    "#,
    ))?
    .rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            #[repr(C, align(8))]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=Struct")]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
            pub struct Struct {
                ...
                pub(crate) field1: [::core::mem::MaybeUninit<u8>; 8],
                ...
                pub(crate) field2: [::core::mem::MaybeUninit<u8>; 8],
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_no_unique_address_empty() -> Result<()> {
    let no_unique_address_attr = test_platform().no_unique_address_attr();
    let rs_api = generate_bindings_tokens_from_cc(&format!(
        r#"
        class Field {{}};
        class alignas(8) AlignedEmptyField {{}};
        struct Struct final {{
            // Doc comment for no_unique_address empty class type field.
            {no_unique_address_attr} Field field;
            int x;
        }};
        struct StructWithOveralignedEmpty final {{
            {no_unique_address_attr} AlignedEmptyField field;
            int x;
        }};
    "#,
    ))?
    .rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            #[repr(C, align(4))]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=Struct")]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
            pub struct Struct {
                pub x: ::ffi_11::c_int,
            }
            ...
            impl Struct {
              # [doc = " Doc comment for no_unique_address empty class type field."]
              pub fn field(&self) -> &crate::Field {
                    unsafe {
                        let ptr = (self as *const Self as *const u8).offset(0);
                        &*(ptr as *const crate::Field)
                    }
                  }
            }
            ...
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            #[repr(C, align(8))]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=StructWithOveralignedEmpty")]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
            pub struct StructWithOveralignedEmpty {
                pub x: ::ffi_11::c_int,
            }
            ...
            impl StructWithOveralignedEmpty {
                pub fn field(&self) -> &crate::AlignedEmptyField {
                    unsafe {
                        let ptr = (self as *const Self as *const u8).offset(0);
                        &*(ptr as *const crate::AlignedEmptyField)
                    }
                }
            }
            ...
        }
    );
    Ok(())
}

#[gtest]
fn test_base_class_subobject_empty_last_field() -> Result<()> {
    let no_unique_address_attr = test_platform().no_unique_address_attr();
    let rs_api = generate_bindings_tokens_from_cc(&format!(
        r#"
        class Field {{}};
        struct Struct final {{
            // Doc comment for no_unique_address empty class type field.
            {no_unique_address_attr} Field field;
        }};
    "#,
    ))?
    .rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            #[repr(C)]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=Struct")]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
            pub struct Struct {}
            ...
            impl Struct {
              # [doc = " Doc comment for no_unique_address empty class type field."]
              pub fn field(&self) -> &crate::Field {
                  unsafe {
                      let ptr = (self as *const Self as *const u8).offset(0);
                      &*(ptr as *const crate::Field)
                  }
              }
          }
          ...
        }
    );
    Ok(())
}

#[gtest]
fn test_doc_comment_record() -> Result<()> {
    assert_rs_matches!(
        generate_bindings_tokens_from_cc(
            "// Doc Comment\n\
        //\n\
        //  * with bullet\n\
        struct SomeStruct final {\n\
            // Field doc\n\
            int field;\
        };",
        )?
        .rs_api,
        quote! {
            #[doc = " Doc Comment\n \n  * with bullet\n \n Generated from: ir_from_cc_virtual_header.h;l=6"]
            #[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)]
            #[cfi_encoding = "10SomeStruct"]
            #[repr(C)]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=SomeStruct")]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
            pub struct SomeStruct {
                # [doc = " Field doc"]
                pub field: ::ffi_11::c_int,
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_basic_union() -> Result<()> {
    let BindingsTokens { rs_api, rs_api_impl } = generate_bindings_tokens_from_cc(
        r#"
        union SomeUnion {
            int some_field;
            long long some_bigger_field;
        };
        "#,
    )?;

    assert_rs_matches!(
        rs_api,
        quote! {
            #[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)]
            #[cfi_encoding = "9SomeUnion"]
            #[repr(C)]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=SomeUnion")]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
            pub union SomeUnion {
                pub some_field: ::ffi_11::c_int,
                pub some_bigger_field: ::ffi_11::c_longlong,
            }
        }
    );
    assert_cc_matches!(
        rs_api_impl,
        quote! {
            extern "C" void ...(union SomeUnion*__this) {...}
        }
    );
    assert_cc_matches!(rs_api_impl, quote! { static_assert(CRUBIT_SIZEOF(union SomeUnion)==8) });
    assert_cc_matches!(rs_api_impl, quote! { static_assert(alignof(union SomeUnion)==8) });
    assert_cc_matches!(
        rs_api_impl,
        quote! { static_assert(CRUBIT_OFFSET_OF(some_field, union SomeUnion)==0) }
    );
    assert_cc_matches!(
        rs_api_impl,
        quote! { static_assert(CRUBIT_OFFSET_OF(some_bigger_field, union SomeUnion)==0) }
    );
    Ok(())
}

#[gtest]
fn test_union_with_opaque_field() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"
        union MyUnion {
            volatile char first_field[56];
            int second_field;
          };
        "#,
    )?
    .rs_api;

    assert_rs_matches!(
        rs_api,
        quote! {
            #[repr(C, align(4))]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=MyUnion")]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
            pub union MyUnion { ...
                first_field: [::core::mem::MaybeUninit<u8>; 56],
                pub second_field: ::ffi_11::c_int,
            }
        }
    );

    assert_rs_matches!(
        rs_api,
        quote! {
            const _: () = {
                ...
                assert!(::core::mem::size_of::<crate::MyUnion>() == 56);
                assert!(::core::mem::align_of::<crate::MyUnion>() == 4);
                ...
            };
        }
    );
    Ok(())
}

#[gtest]
fn test_union_with_array_field() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"
        union MyUnion {
            char first_field[56];
            int second_field;
        };
        "#,
    )?
    .rs_api;

    assert_rs_matches!(
        rs_api,
        quote! {
            #[repr(C)]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=MyUnion")]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
            pub union MyUnion {
                pub first_field: [::ffi_11::c_char; 56],
                pub second_field: ::ffi_11::c_int,
            }
        }
    );

    assert_rs_matches!(
        rs_api,
        quote! {
            const _: () = {
                ...
                assert!(::core::mem::size_of::<crate::MyUnion>() == 56);
                assert!(::core::mem::align_of::<crate::MyUnion>() == 4);
                ...
                assert!(::core::mem::offset_of!(crate::MyUnion, first_field) == 0);
                assert!(::core::mem::offset_of!(crate::MyUnion, second_field) == 0);
                static_assertions::assert_impl_all!([::ffi_11::c_char; 56]: Copy);
                ...
            };
        }
    );
    Ok(())
}

#[gtest]
fn test_currently_no_offset_assertions_for_unions() -> Result<()> {
    let BindingsTokens { rs_api, .. } = generate_bindings_tokens_from_cc(
        r#"
        union SomeUnion {
            int some_field;
            long long some_bigger_field;
        };
        "#,
    )?;

    assert_rs_matches!(
        rs_api,
        quote! {
            const _: () = {
                ...
                assert!(::core::mem::offset_of!(
                    crate::SomeUnion, some_field) == 0);
                assert!(::core::mem::offset_of!(
                    crate::SomeUnion, some_bigger_field) == 0);
                ...
            };
        }
    );
    Ok(())
}

#[gtest]
fn test_union_with_private_fields() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"
        union SomeUnionWithPrivateFields {
          public:
            int public_field;
          private:
            long long private_field;
        };
        "#,
    )?
    .rs_api;

    assert_rs_matches!(
        rs_api,
        quote! {
            #[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)]
            #[cfi_encoding = "26SomeUnionWithPrivateFields"]
            #[repr(C, align(8))]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=SomeUnionWithPrivateFields")]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
            pub union SomeUnionWithPrivateFields {
                pub public_field: ::ffi_11::c_int,
                #[doc = " Reason for representing this field as a blob of bytes:\n Types of non-public C++ fields can be elided away"]
                pub(crate) private_field: [::core::mem::MaybeUninit<u8>; 8],
            }
        }
    );

    assert_rs_matches!(
        rs_api,
        quote! {
            const _: () = {
                ...
                assert!(::core::mem::size_of::<crate::SomeUnionWithPrivateFields>() == 8);
                assert!(::core::mem::align_of::<crate::SomeUnionWithPrivateFields>() == 8);
                static_assertions::assert_impl_all!(crate::SomeUnionWithPrivateFields: Copy,Clone);
                static_assertions::assert_not_impl_any!(crate::SomeUnionWithPrivateFields: Drop);
                ...
            };
        }
    );
    Ok(())
}

#[gtest]
fn test_nontrivial_unions() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc_dependency(
        r#"
        union UnionWithNontrivialField {
            NonTrivialStruct my_field;
        };
        "#,
        r#"
        struct NonTrivialStruct {
            NonTrivialStruct(NonTrivialStruct&&);
        };
        "#,
    )?
    .rs_api;

    assert_rs_not_matches!(rs_api, quote! {derive ( ... Copy ... )});
    assert_rs_not_matches!(rs_api, quote! {derive ( ... Clone ... )});
    assert_rs_matches!(
        rs_api,
        quote! {
            #[::ctor::recursively_pinned]
            #[cfi_encoding = "24UnionWithNontrivialField"]
            #[repr(C)]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=UnionWithNontrivialField")]
            pub union UnionWithNontrivialField { ... }
        }
    );
    Ok(())
}

#[gtest]
fn test_empty_struct() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"
        struct EmptyStruct final {};
        "#,
    )?
    .rs_api;

    assert_rs_matches!(
        rs_api,
        quote! {
            #[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)]
            #[cfi_encoding = "11EmptyStruct"]
            #[repr(C)]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=EmptyStruct")]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
            pub struct EmptyStruct {
                ...
                __non_field_data: [::core::mem::MaybeUninit<u8>; 1],
            }
        }
    );

    assert_rs_matches!(
        rs_api,
        quote! {
            const _: () = {
                ...
                assert!(::core::mem::size_of::<crate::EmptyStruct>() == 1);
                assert!(::core::mem::align_of::<crate::EmptyStruct>() == 1);
                ...
            };
        }
    );

    Ok(())
}

#[gtest]
fn test_empty_union() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"
        union EmptyUnion {};
        "#,
    )?
    .rs_api;

    assert_rs_matches!(
        rs_api,
        quote! {
            #[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)]
            #[cfi_encoding = "10EmptyUnion"]
            #[repr(C)]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=EmptyUnion")]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
            pub union EmptyUnion {
                ...
                __non_field_data: [::core::mem::MaybeUninit<u8>; 1],
            }
        }
    );

    assert_rs_matches!(
        rs_api,
        quote! {
            const _: () = {
                ...
                assert!(::core::mem::size_of::<crate::EmptyUnion>() == 1);
                assert!(::core::mem::align_of::<crate::EmptyUnion>() == 1);
                ...
            };
        }
    );

    Ok(())
}

#[gtest]
fn test_union_field_with_nontrivial_destructor() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"
        struct NontrivialStruct { ~NontrivialStruct(); };
        union UnionWithNontrivialField {
            int trivial_field;
            NontrivialStruct nontrivial_field;
        };
        "#,
    )?
    .rs_api;

    assert_rs_matches!(
        rs_api,
        quote! {
            #[repr(C)]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=UnionWithNontrivialField")]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
            pub union UnionWithNontrivialField {
                pub trivial_field: ::ffi_11::c_int,
                pub nontrivial_field: ::core::mem::ManuallyDrop<crate::NontrivialStruct>,
            }
        }
    );

    assert_rs_matches!(
        rs_api,
        quote! {
            const _: () = {
                ...
                assert!(::core::mem::size_of::<crate::UnionWithNontrivialField>() == 4);
                assert!(::core::mem::align_of::<crate::UnionWithNontrivialField>() == 4);
                ...
            };
        }
    );
    Ok(())
}

#[gtest]
fn test_union_with_constructors() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"
        union UnionWithDefaultConstructors {
            int a;
        };
        "#,
    )?
    .rs_api;

    assert_rs_matches!(
        rs_api,
        quote! {
            #[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)]
            #[cfi_encoding = "28UnionWithDefaultConstructors"]
            #[repr(C)]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=UnionWithDefaultConstructors")]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
            pub union UnionWithDefaultConstructors {
                pub a: ::ffi_11::c_int,
            }
        }
    );

    assert_rs_matches!(
        rs_api,
        quote! {
            impl Default for UnionWithDefaultConstructors {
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
    Ok(())
}

#[gtest]
fn test_unambiguous_public_bases() -> Result<()> {
    let bindings = generate_bindings_tokens_from_cc_dependency(
        "
        struct VirtualBase {};
        struct PrivateBase {};
        struct ProtectedBase {};
        struct UnambiguousPublicBase {};
        struct AmbiguousPublicBase {};
        struct MultipleInheritance : UnambiguousPublicBase, AmbiguousPublicBase {};
        struct Derived : private PrivateBase, protected ProtectedBase, MultipleInheritance, AmbiguousPublicBase, virtual VirtualBase {};
    ",
        "",
    )?;
    let rs_api = bindings.rs_api;
    assert_cc_matches!(
        bindings.rs_api_impl,
        quote! {
            extern "C" const struct VirtualBase*
            __crubit_dynamic_upcast__7Derived__to__11VirtualBase___2f_2ftest_3atesting_5ftarget(
                const struct Derived* from
            ) {
                return from;
            }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            unsafe impl oops::InheritsVirtual<crate::VirtualBase> for crate::Derived {
                unsafe fn upcast_ptr_to_virtual_base(derived: *const Self) -> *const crate::VirtualBase {
                    unsafe {
                        crate::detail::__crubit_dynamic_upcast__7Derived__to__11VirtualBase___2f_2ftest_3atesting_5ftarget(derived)
                    }
                }
            }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            unsafe impl oops::Inherits<crate::UnambiguousPublicBase> for crate::MultipleInheritance {
                unsafe fn upcast_ptr(derived: *const Self) -> *const crate::UnambiguousPublicBase {
                    unsafe {
                       (derived as *const _ as *const u8).offset(0) as *const crate::UnambiguousPublicBase
                    }
                }
            }
        }
    );
    // The Microsoft C++ ABI places only the first empty base class at offset 0.
    // Later empty base classes get distinct offsets.
    let ambiguous_base_offset = if test_platform().uses_msvc_cxx_abi() {
        quote! { 1 }
    } else {
        quote! { 0 }
    };
    assert_rs_matches!(
        rs_api,
        quote! {
            unsafe impl oops::Inherits<crate::AmbiguousPublicBase> for crate::MultipleInheritance {
                unsafe fn upcast_ptr(derived: *const Self) -> *const crate::AmbiguousPublicBase {
                    unsafe {
                        (derived as *const _ as *const u8).offset(#ambiguous_base_offset)
                            as *const crate::AmbiguousPublicBase
                    }
                }
            }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! { unsafe impl oops::InheritsVirtual<crate::VirtualBase> for crate::Derived }
    );
    assert_rs_not_matches!(
        rs_api,
        quote! {unsafe impl oops::Inherits<crate::PrivateBase> for crate::Derived}
    );
    assert_rs_not_matches!(
        rs_api,
        quote! {unsafe impl oops::Inherits<crate::ProtectedBase> for crate::Derived}
    );
    assert_rs_not_matches!(
        rs_api,
        quote! {unsafe impl oops::Inherits<crate::AmbiguousPublicBase> for crate::Derived}
    );
    // None of the bases are `!Unpin`, so `Pin<&mut _>` upcasts are not allowed.
    assert_rs_not_matches!(rs_api, quote! { oops::InheritsPinned });
    Ok(())
}

/// Upcasting a packed derived class could create a misaligned reference to the base class.
#[gtest]
fn test_no_upcast_from_packed_derived_class() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc_dependency(
        "
        struct Base { int x; int Get() const; };
        struct __attribute__((packed)) Derived : Base { char c; };
    ",
        "",
    )?
    .rs_api;
    assert_rs_not_matches!(rs_api, quote! { oops::Inherits<crate::Base> for crate::Derived });
    // Inherited methods are forwarded by upcasting, so they aren't forwarded either.
    assert_rs_not_matches!(rs_api, quote! { oops::Upcast });
    Ok(())
}

/// A `Copy` derived class represents its base class subobjects as plain bytes, so it can't be
/// upcast to a base class with interior mutability (b/481405536).
#[gtest]
fn test_no_upcast_from_copy_derived_class_to_interior_mutable_base() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc_dependency(
        "
        struct Base { mutable int x; int Get() const; };
        struct Derived : Base { int y; };
    ",
        "",
    )?
    .rs_api;
    assert_rs_matches!(
        rs_api,
        quote! { #[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)] ... pub struct Derived }
    );
    assert_rs_not_matches!(rs_api, quote! { oops::Inherits<crate::Base> for crate::Derived });
    assert_rs_not_matches!(rs_api, quote! { oops::Upcast });
    Ok(())
}

/// `oops::InheritsPinned` (which allows upcasting `Pin<&mut Derived>`) is only implemented for
/// bases that are not Rust-movable (`!Unpin`). See b/216195042#comment14.
#[gtest]
fn test_inherits_pinned_only_for_nonunpin_bases() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc_dependency(
        "
        struct UnpinBase {};
        struct NonUnpinBase { ~NonUnpinBase(); };
        struct Derived : UnpinBase, NonUnpinBase { ~Derived(); };
    ",
        "",
    )?
    .rs_api;
    assert_rs_matches!(
        rs_api,
        quote! { unsafe impl oops::InheritsPinned<crate::NonUnpinBase> for crate::Derived {} }
    );
    assert_rs_matches!(
        rs_api,
        quote! { unsafe impl oops::Inherits<crate::UnpinBase> for crate::Derived }
    );
    assert_rs_not_matches!(rs_api, quote! { oops::InheritsPinned<crate::UnpinBase> });
    Ok(())
}

/// Contrary to intuitions: a base class conversion is ambiguous even if the
/// ambiguity is from a private base class cast that you can't even
/// perform.
///
/// Explanation (courtesy James Dennett):
///
/// > Once upon a time, there was a rule in C++ that changing all access
/// > specifiers to "public" would not change the meaning of code.
/// > That's no longer true, but some of its effects can still be seen.
///
/// So, we need to be sure to not allow casting to privately-ambiguous
/// bases.
#[gtest]
fn test_unambiguous_public_bases_private_ambiguity() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc_dependency(
        "
        struct Base {};
        struct Intermediate : public Base {};
        struct Derived : Base, private Intermediate {};
    ",
        "",
    )?
    .rs_api;
    assert_rs_not_matches!(rs_api, quote! { unsafe impl oops::Inherits<crate::Base> for Derived });
    Ok(())
}

#[gtest]
fn test_unambiguous_public_bases_from_dependency_with_lazy_import() -> Result<()> {
    let proto = multiplatform_ir_testing::ir_proto_from_cc_dependency_with_lazy_import(
        "
        struct Derived : public dep_ns::DirectBase, public virtual dep_ns::VirtualBase {};
    ",
        "
        namespace dep_ns {
        struct IndirectBase {};
        struct DirectBase : public IndirectBase {};
        struct VirtualBase {};
        }  // namespace dep_ns
    ",
    )?;
    let ir = make_test_ir(&proto)?;
    let rs_api = generate_bindings_tokens_for_test(ir)?.rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            unsafe impl oops::Inherits<::dependency::dep_ns::DirectBase> for crate::Derived
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            unsafe impl oops::Inherits<::dependency::dep_ns::IndirectBase> for crate::Derived
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            unsafe impl oops::InheritsVirtual<::dependency::dep_ns::VirtualBase> for crate::Derived
        }
    );
    Ok(())
}

#[gtest]
fn test_virtual_thunk() -> Result<()> {
    assert_cc_matches!(
        generate_bindings_tokens_from_cc("struct Polymorphic { virtual void Foo(); };")?
            .rs_api_impl,
        quote! {
            extern "C" void ...(struct Polymorphic * __this)
        }
    );
    Ok(())
}

/// A trivially relocatable final struct is safe to use in Rust as normal,
/// and is Unpin.
#[gtest]
fn test_no_negative_impl_unpin() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc("struct Trivial final {};")?.rs_api;
    assert_rs_not_matches!(rs_api, quote! {#[::ctor::recursively_pinned]});
    Ok(())
}

#[gtest]
fn test_no_aligned_attr() {
    let rs_api = generate_bindings_tokens_from_cc("struct SomeStruct {};").unwrap().rs_api;

    assert_rs_matches! {rs_api, quote! {
        #[repr(C)]
        #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=SomeStruct")]
        #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
        pub struct SomeStruct { ... }
    }};
}

#[gtest]
fn test_aligned_attr() {
    let rs_api =
        generate_bindings_tokens_from_cc("struct SomeStruct {} __attribute__((aligned(64)));")
            .unwrap()
            .rs_api;

    assert_rs_matches! {rs_api, quote! {
       #[repr(C, align(64))]
        #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=SomeStruct")]
        #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
       pub struct SomeStruct { ... }
      }
    };
}

#[gtest]
fn test_aligned_fields() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc_dependency(
        r#"
        using UserAlignedInt __attribute__((aligned(8))) = int;

        struct AlignedFields final {
            char prefix;
            UserAlignedInt user_x;
            char mid;
            alignas(8) short x;
            SysAlignedInt sys_x;
            unsigned char reserved[16] __attribute__((__aligned__(16)));
        };
        "#,
        r#"
        typedef int SysAlignedInt __attribute__((aligned(8)));
        "#,
    )?
    .rs_api;

    // Each aligned field is placed at a larger offset than its natural Rust type alignment would
    // produce (`user_x` at 8 instead of 4, `x` at 16 instead of 14, `sys_x` at 24 instead of 20,
    // and `reserved` at 32 instead of 28). Opaque fields stretch to the start offset of the
    // following field (so `x` at offset 16 stretches 8 bytes to `sys_x` at offset 24, and `sys_x`
    // at offset 24 stretches 8 bytes to `reserved` at offset 32).
    assert_rs_matches!(
        rs_api,
        quote! {
            #[repr(C, align(16))]
            ...
            pub struct AlignedFields {
                pub prefix: ::ffi_11::c_char,
                __padding1: [::core::mem::MaybeUninit<u8>; 7],
                #[doc = " Reason for representing this field as a blob of bytes:\n Fields with explicit alignment attributes are not supported"]
                pub(crate) user_x: [::core::mem::MaybeUninit<u8>; 4],
                pub mid: ::ffi_11::c_char,
                __padding3: [::core::mem::MaybeUninit<u8>; 3],
                #[doc = " Reason for representing this field as a blob of bytes:\n Fields with explicit alignment attributes are not supported"]
                pub(crate) x: [::core::mem::MaybeUninit<u8>; 8],
                #[doc = " Reason for representing this field as a blob of bytes:\n Fields with explicit alignment attributes are not supported"]
                pub(crate) sys_x: [::core::mem::MaybeUninit<u8>; 8],
                #[doc = " Reason for representing this field as a blob of bytes:\n Fields with explicit alignment attributes are not supported"]
                pub(crate) reserved: [::core::mem::MaybeUninit<u8>; 16],
            }
        }
    );

    Ok(())
}

#[gtest]
fn test_forward_declared() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"
        struct ForwardDeclared;"#,
    )?
    .rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            forward_declare::forward_declare!(pub ForwardDeclared = forward_declare::symbol!("ForwardDeclared"));
        }
    );
    assert_rs_not_matches!(rs_api, quote! {struct ForwardDeclared});
    Ok(())
}

#[gtest]
fn test_private_struct_not_present() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(&with_lifetime_macros(
        r#"
        template <typename T> class MyTemplate {};
        class HasPrivateType {
         private:
          struct PrivateType {
            using Foo = MyTemplate<PrivateType>;
            Foo* get();
          };
         protected:
          HasPrivateType(MyTemplate<PrivateType> x) {}
        };"#,
    ))?
    .rs_api;

    assert_rs_not_matches!(
        rs_api,
        quote! { __CcTemplateInst10MyTemplateIN14HasPrivateType11PrivateTypeEE }
    );
    Ok(())
}

#[gtest]
fn test_implicit_template_specializations_are_sorted_by_mangled_name() -> Result<()> {
    let bindings = generate_bindings_tokens_from_cc(
        r#"
            template <typename T>
            struct [[clang::annotate("crubit_always_instantiate")]] MyStruct {
                T getT();
            };

            // We use functions to instantiate the templates without providing an eligible alias,
            // so they retain their mangled names and we can test their ordering.
            void use1(MyStruct<int>);
            void use2(MyStruct<double>);

            namespace test_namespace_bindings {
                void use3(MyStruct<bool>);
            }
            "#,
    )?;

    // Mangled name order: bool < double < int
    let my_struct_bool = make_rs_ident("__CcTemplateInst8MyStructIbE");
    let my_struct_double = make_rs_ident("__CcTemplateInst8MyStructIdE");
    let my_struct_int = make_rs_ident("__CcTemplateInst8MyStructIiE");

    assert_rs_matches!(
        &bindings.rs_api,
        quote! {
            ...
            pub mod zz_template_instantiations {
                ...
                pub struct #my_struct_bool {...}
                ...
                pub struct #my_struct_double {...}
                ...
                pub struct #my_struct_int {...}
                ...
            }
            ...
            const _: () = {
                ...
                assert!(::core::mem::size_of::<crate::zz_template_instantiations::#my_struct_bool>() == 1);
                ...
                assert!(::core::mem::size_of::<crate::zz_template_instantiations::#my_struct_double>() == 1);
                ...
                assert!(::core::mem::size_of::<crate::zz_template_instantiations::#my_struct_int>() == 1);
                ...
            }
            ...
        }
    );

    assert_cc_matches!(
        &bindings.rs_api_impl,
        quote! {
            ...
            extern "C" bool ...(struct MyStruct<bool>*__this) {...} ...
            extern "C" double ...(struct MyStruct<double>*__this) {...} ...
            extern "C" int ...(struct MyStruct<int>*__this) {...} ...
        }
    );
    Ok(())
}

#[gtest]
fn test_implicit_template_specialization_namespace_qualifier() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"
            namespace test_namespace_bindings {
                template <typename T>
                struct MyTemplate final {
                    T value_;
                };

                using MyTypeAlias = MyTemplate<int>;
            }"#,
    )?
    .rs_api;

    assert_rs_matches!(
        rs_api,
        quote! {
            ...
            pub mod test_namespace_bindings {
                ...
                pub struct MyTypeAlias {
                    pub value_: ::ffi_11::c_int,
                }
                ...
            }
            ...
            pub mod zz_template_instantiations {
                ...
                #[doc(hidden)]
                pub type __CcTemplateInstN23test_namespace_bindings10MyTemplateIiEE = crate::test_namespace_bindings::MyTypeAlias;
                ...
            }
            ...
        }
    );
    Ok(())
}

#[gtest]
fn test_derived_class_inherits_unambiguous_public_functions_bases() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"
        namespace test{
        class Base1 {
          public:
            void NonColliding();
            void Colliding();
        };

        class Base2 {
          public:
            void Colliding();
          private:
            void PrivateFunc();
        };

        class Derived : public Base1, public Base2 {
        };
        }
        "#,
    )?
    .rs_api;

    assert_rs_matches!(
        rs_api,
        quote! {
            ...
            impl Derived {
                ...
                #[inline(always)]
                pub unsafe fn NonColliding(__this: *mut Self) {
                    unsafe {
                        self::derived::NonColliding(unsafe {
                            oops::RawUpcast::<_>::raw_upcast(__this)
                        })
                    }
                }
            }
            ...
        }
    );
    Ok(())
}

#[gtest]
fn test_member_in_derived_class_overwrites_inherited_ones() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"
        namespace test{
        class Base1 {
          public:
            void Colliding();
        };

        class Derived : public Base1 {
          public:
            void Colliding();
        };
        }
        "#,
    )?
    .rs_api;

    assert_rs_matches!(
        rs_api,
        quote! {
            ...
            impl Derived {
                ...
                #[inline(always)]
                pub unsafe fn Colliding(__this: *mut Self) {
                    unsafe { self::derived::Colliding(__this) }
                }
            }
            ...
        }
    );
    Ok(())
}

#[gtest]
fn test_forward_declared_class_template_specialization_symbol() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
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
    )?
    .rs_api;

    assert_rs_matches!(
        rs_api,
        quote! {
            ...
            forward_declare::forward_declare!(pub __CcTemplateInstN23test_namespace_bindings10MyTemplateINS_5ParamEEE = forward_declare::symbol!("test_namespace_bindings :: MyTemplate < struct test_namespace_bindings :: Param >"));
            ...
        }
    );
    Ok(())
}

fn enable_supported(ir: &mut ir::IR) {
    *ir.target_crubit_features_mut(&ir.current_target().clone()) =
        crubit_feature::CrubitFeature::Supported
            | crubit_feature::CrubitFeature::Types
            | crubit_feature::CrubitFeature::ImplCxxExternType;
}

/// Unsupported fields on supported structs are replaced with opaque blobs.
///
/// This is hard to test any other way than token comparison!
#[gtest]
fn test_supported_suppressed_field_types() -> Result<()> {
    // Ideally we'd use a cross-platform test, but it's hard to craft an unsupported
    // type that is still returned successfully by db.rs_type_kind(), and so
    // results in a secondary failure when we check afterwards for the
    // required features for the type.
    if !test_platform().supports_vectorcall() {
        return Ok(());
    }
    let proto = ir_proto_from_cc(
        r#"
        struct Trivial {
            // An example of a field which has a type that is not supported,
            // but _is_ successfully retrieved by db.rs_type_kind().
            void(*hidden_field)() [[clang::vectorcall]];
        };

    "#,
    )?;

    let mut ir = make_test_ir(&proto)?;
    enable_supported(&mut ir);
    let BindingsTokens { rs_api, .. } = generate_bindings_tokens_for_test(ir)?;
    let pointer_size = Literal::usize_unsuffixed(test_platform().pointer_size());
    assert_rs_matches!(
        rs_api,
        quote! {
        struct Trivial {
            ...
            pub(crate) hidden_field: [::core::mem::MaybeUninit<u8>; #pointer_size],
            ...
        }}
    );
    Ok(())
}

/// By value nontrivial fields are NOT replaced with opaque blobs if they are
/// layout-compatible and we can bypass Drop.
#[gtest]
fn test_supported_nontrivial_field() -> Result<()> {
    let proto = ir_proto_from_cc(
        r#"
        struct [[clang::trivial_abi]] Inner {~Inner();};
        struct [[clang::trivial_abi]] Outer {Inner inner_field; Inner* inner_ptr_field;};
        "#,
    )?;

    let mut ir = make_test_ir(&proto)?;
    enable_supported(&mut ir);
    let BindingsTokens { rs_api, .. } = generate_bindings_tokens_for_test(ir)?;
    assert_rs_matches!(rs_api, quote! {pub struct Inner});
    // Outer has only one nontrivial field, so it bypasses Drop and Inner is not erased.
    assert_rs_matches!(
        rs_api,
        quote! {
        pub struct Outer {
            pub inner_field: crate::Inner,
            pub inner_ptr_field: *mut crate::Inner,
        }}
    );
    Ok(())
}

#[gtest]
fn test_supported_no_unique_address_field() -> Result<()> {
    let no_unique_address_attr = test_platform().no_unique_address_attr();
    let proto = ir_proto_from_cc(&format!(
        r#"
        struct Struct final {{
            {no_unique_address_attr} char field;
        }};
    "#,
    ))?;

    let mut ir = make_test_ir(&proto)?;
    enable_supported(&mut ir);
    let BindingsTokens { rs_api, .. } = generate_bindings_tokens_for_test(ir)?;
    assert_rs_matches!(
        rs_api,
        quote! {
            pub struct Struct {
                ...
                pub(crate) field: [::core::mem::MaybeUninit<u8>; 1],
            }
        }
    );
    assert_rs_not_matches!(rs_api, quote! {pub fn field});
    Ok(())
}

#[gtest]
fn test_supported_no_unique_address_nontrivial_field_does_not_bypass_drop() -> Result<()> {
    let no_unique_address_attr = test_platform().no_unique_address_attr();
    let proto = ir_proto_from_cc(&format!(
        r#"
        struct [[clang::trivial_abi]] Inner {{
            char x;
            ~Inner();
        }};
        struct [[clang::trivial_abi]] Outer {{
            {no_unique_address_attr} Inner inner_field;
            int y;
        }};
    "#,
    ))?;

    let mut ir = make_test_ir(&proto)?;
    enable_supported(&mut ir);
    let BindingsTokens { rs_api, .. } = generate_bindings_tokens_for_test(ir)?;
    assert_rs_matches!(rs_api, quote! {pub struct Inner});
    // Outer has a nontrivial field that cannot be represented for layout,
    // so it must not bypass Drop.
    assert_rs_matches!(
        rs_api,
        quote! {
            pub struct Outer {
                ...
                pub(crate) inner_field: [::core::cell::Cell<::core::mem::MaybeUninit<u8>>; 4],
                ...
                pub y: ::ffi_11::c_int,
            }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            impl Drop for Outer {
                #[inline(always)]
                fn drop<'a>(&'a mut self) {
                    ...
                }
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_nested_type_definitions() -> Result<()> {
    for nested_type in ["enum Present {};", "struct Present {};"] {
        let proto = ir_proto_from_cc(&format!(
            r#"
                struct SomeStruct final {{
                    {nested_type}
                }};
                SomeStruct::Present* AlsoPresent();
            "#
        ))?;

        let mut ir = make_test_ir(&proto)?;
        enable_supported(&mut ir);
        let BindingsTokens { rs_api, .. } = generate_bindings_tokens_for_test(ir)?;
        assert_rs_matches!(rs_api, quote! { Present });
        assert_rs_matches!(rs_api, quote! { AlsoPresent });
    }
    Ok(())
}

/// Unlike other nested type definitions, typedefs can use the aliased type
/// instead.
#[gtest]
fn test_typedef_member() -> Result<()> {
    let BindingsTokens { rs_api, rs_api_impl } = generate_bindings_tokens_from_cc(
        r#"
        struct SomeStruct final {
          typedef int Type;
        };
        inline SomeStruct::Type Function() {return 0;}
    "#,
    )?;
    assert_rs_matches!(rs_api, quote! { pub fn Function() -> crate::some_struct::Type { ... } },);

    assert_cc_matches!(
        rs_api_impl,
        quote! {
            extern "C" SomeStruct::Type ...(){ return Function(); }
        },
    );
    Ok(())
}

#[gtest]
fn test_struct_from_other_target() -> Result<()> {
    let BindingsTokens { rs_api, rs_api_impl } = generate_bindings_tokens_from_cc_dependency(
        "// intentionally empty",
        "struct SomeStruct {};",
    )?;
    assert_rs_not_matches!(rs_api, quote! { SomeStruct });
    assert_cc_not_matches!(rs_api_impl, quote! { SomeStruct });
    Ok(())
}

#[gtest]
fn test_multiple_member_functions_grouped_in_impl() -> Result<()> {
    let BindingsTokens { rs_api, .. } = generate_bindings_tokens_from_assumed_lifetimes_cc(
        r#"
        struct SomeStruct final {
            void Method1() {}
            void Method2() {}
            void Method3() {}
        };
        "#,
    )?;

    assert_rs_matches!(
        rs_api,
        quote! {
            impl SomeStruct {
                ...
                #[inline(always)]
                pub fn Method1<'__this>(&'__this mut self) {
                    unsafe { self::some_struct::Method1(self) }
                }
                ...
                #[inline(always)]
                pub fn Method2<'__this>(&'__this mut self) {
                    unsafe { self::some_struct::Method2(self) }
                }
                ...
                #[inline(always)]
                pub fn Method3<'__this>(&'__this mut self) {
                    unsafe { self::some_struct::Method3(self) }
                }
            }
        }
    );

    Ok(())
}

#[gtest]
fn test_display() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"
        struct CanDisplay {
            template <typename Sink>
            friend void AbslStringify(Sink& sink, const CanDisplay&) {
                sink.Append("CanDisplay");
            }
        };
    "#,
    )?
    .rs_api;

    assert_rs_matches!(
        rs_api,
        quote! {
            impl ::core::fmt::Display for CanDisplay {
              ...
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_absl_hash_value() -> Result<()> {
    let proto = ir_proto_from_cc(
        r#"
        struct Hashable final {
            template <typename H>
            friend H AbslHashValue(H h, const Hashable&) { return h; }
        };
    "#,
    )?;
    let hash_impl = quote! { impl ::core::hash::Hash for Hashable { ... } };

    // Verify that `hash_impl` is generated when the `absl_hash_value` feature is enabled.
    let rs_api = generate_bindings_tokens_for_test(make_test_ir_dependency(
        &proto,
        Some("absl_hash_value"),
    )?)?
    .rs_api;
    assert_rs_matches!(rs_api, hash_impl.clone());

    // Verify that `hash_impl` is missing when the `absl_hash_value` feature is disabled.
    let rs_api = generate_bindings_tokens_for_test(make_test_ir_dependency(&proto, None)?)?.rs_api;
    assert_rs_not_matches!(rs_api, hash_impl);

    Ok(())
}

#[gtest]
fn test_thread_safe_annotation_generates_send_sync() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"
        struct [[clang::annotate("crubit_thread_safe")]] ThreadSafeStruct final {
            int field;
        };
    "#,
    )?
    .rs_api;

    // Thread-safe types should get `unsafe impl Send` and `unsafe impl Sync`.
    assert_rs_matches!(rs_api, quote! { unsafe impl Send for ThreadSafeStruct {} });
    assert_rs_matches!(rs_api, quote! { unsafe impl Sync for ThreadSafeStruct {} });
    assert_rs_matches!(
        rs_api,
        quote! {
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_thread_safe=")]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
            pub struct ThreadSafeStruct
        }
    );

    Ok(())
}

#[gtest]
fn test_thread_safe_annotation_generates_unsafe_cell_body() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"
        struct [[clang::annotate("crubit_thread_safe")]] ThreadSafeStruct final {
            int field;
        };
    "#,
    )?
    .rs_api;

    // Thread-safe types should have an opaque UnsafeCell body instead of individual fields.
    assert_rs_matches!(
        rs_api,
        quote! {
            pub struct ThreadSafeStruct {
                __opaque: ::core::cell::UnsafeCell<[::core::mem::MaybeUninit<u8>; 4]>,
            }
        }
    );

    // Individual fields should NOT appear.
    assert_rs_not_matches!(rs_api, quote! { pub field });

    Ok(())
}

#[gtest]
fn test_non_thread_safe_struct_has_no_unsafe_send_sync() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"
        struct RegularStruct final {
            int field;
        };
    "#,
    )?
    .rs_api;

    // Non-thread-safe types should NOT have `unsafe impl Send/Sync`.
    assert_rs_not_matches!(rs_api, quote! { unsafe impl Send for RegularStruct {} });
    assert_rs_not_matches!(rs_api, quote! { unsafe impl Sync for RegularStruct {} });

    // And should have normal fields, not UnsafeCell wrapping.
    assert_rs_matches!(rs_api, quote! { pub field: ::ffi_11::c_int });
    assert_rs_not_matches!(rs_api, quote! { __opaque });

    Ok(())
}

#[gtest]
fn test_send_sync_omits_negative_impls() -> Result<()> {
    let proto = ir_proto_from_cc(
        r#"
        struct RegularStruct final {
            int field;
        };
    "#,
    )?;
    let ir = make_test_ir(&proto)?;
    let rs_api = generate_bindings_tokens_for_test(ir)?.rs_api;

    // No impls at all: rustc infers `Send` and `Sync` from the fields.
    assert_rs_not_matches!(rs_api, quote! { impl !Send for RegularStruct {} });
    assert_rs_not_matches!(rs_api, quote! { impl !Sync for RegularStruct {} });
    assert_rs_not_matches!(rs_api, quote! { unsafe impl Send for RegularStruct {} });
    assert_rs_not_matches!(rs_api, quote! { unsafe impl Sync for RegularStruct {} });
    assert_rs_not_matches!(rs_api, quote! { PhantomData<*mut ()> });
    Ok(())
}

#[gtest]
fn test_send_sync_documents_negative_impls_for_erased_fields() -> Result<()> {
    let proto = ir_proto_from_cc(
        r#"
        struct StructWithUnsupportedField final {
          volatile int my_field;
        };
    "#,
    )?;
    let ir = make_test_ir(&proto)?;
    let rs_api = generate_bindings_tokens_for_test(ir)?.rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            pub struct StructWithUnsupportedField {
                #[doc = ...]
                pub(crate) my_field: [::core::mem::MaybeUninit<u8>; 4],
            }
            #[doc = " Cannot infer `Send` because:\n * field `my_field` is represented as opaque bytes"]
            impl !Send for StructWithUnsupportedField {}
            #[doc = " Cannot infer `Sync` because:\n * field `my_field` is represented as opaque bytes"]
            impl !Sync for StructWithUnsupportedField {}
        }
    );
    assert_rs_not_matches!(rs_api, quote! { PhantomData<*mut ()> });
    Ok(())
}

#[gtest]
fn test_send_sync_documents_negative_impls_for_base_class_subobjects() -> Result<()> {
    let proto = ir_proto_from_cc(
        r#"
        struct Base {
            int base_field;
        };
        struct Derived final : Base {
            int derived_field;
        };
    "#,
    )?;
    let ir = make_test_ir(&proto)?;
    let rs_api = generate_bindings_tokens_for_test(ir)?.rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            pub struct Derived {
                __non_field_data: [::core::mem::MaybeUninit<u8>; 4],
                pub derived_field: ::ffi_11::c_int,
            }
            #[doc = " Cannot infer `Send` because:\n * base class subobjects are not represented as Rust fields"]
            impl !Send for Derived {}
            #[doc = " Cannot infer `Sync` because:\n * base class subobjects are not represented as Rust fields"]
            impl !Sync for Derived {}
        }
    );
    Ok(())
}

#[gtest]
fn test_send_sync_documents_negative_impls_for_vtable_pointer() -> Result<()> {
    let proto = ir_proto_from_cc(
        r#"
        struct Polymorphic {
            virtual ~Polymorphic();
            int x;
        };
    "#,
    )?;
    let ir = make_test_ir(&proto)?;
    let rs_api = generate_bindings_tokens_for_test(ir)?.rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            #[doc = " Cannot infer `Send` because:\n * non-field data (such as a vtable pointer) is represented as opaque bytes"]
            impl !Send for Polymorphic {}
            #[doc = " Cannot infer `Sync` because:\n * non-field data (such as a vtable pointer) is represented as opaque bytes"]
            impl !Sync for Polymorphic {}
        }
    );
    Ok(())
}

#[gtest]
fn test_send_sync_does_not_emit_negative_impls_for_empty_struct() -> Result<()> {
    let proto = ir_proto_from_cc(
        r#"
        struct Empty final {
            Empty() {}
        };
    "#,
    )?;
    let ir = make_test_ir(&proto)?;
    let rs_api = generate_bindings_tokens_for_test(ir)?.rs_api;
    assert_rs_not_matches!(rs_api, quote! { impl !Send for Empty {} });
    assert_rs_not_matches!(rs_api, quote! { impl !Sync for Empty {} });
    Ok(())
}

#[gtest]
fn test_send_sync_documents_negative_impls_for_empty_base_class_subobjects() -> Result<()> {
    let proto = ir_proto_from_cc(
        r#"
        struct EmptyBase {};
        struct AggregateDerived final : EmptyBase {
            int derived_field;
        };
        struct NonAggregateDerived final : EmptyBase {
            NonAggregateDerived() : derived_field(0) {}
            int derived_field;
        };
    "#,
    )?;
    let ir = make_test_ir(&proto)?;
    let rs_api = generate_bindings_tokens_for_test(ir)?.rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            pub struct AggregateDerived {
                pub derived_field: ::ffi_11::c_int,
            }
            #[doc = " Cannot infer `Send` because:\n * base class subobjects are not represented as Rust fields"]
            impl !Send for AggregateDerived {}
            #[doc = " Cannot infer `Sync` because:\n * base class subobjects are not represented as Rust fields"]
            impl !Sync for AggregateDerived {}
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            pub struct NonAggregateDerived {
                __non_field_data: [::core::mem::MaybeUninit<u8>; 0],
                pub derived_field: ::ffi_11::c_int,
            }
            #[doc = " Cannot infer `Send` because:\n * base class subobjects are not represented as Rust fields"]
            impl !Send for NonAggregateDerived {}
            #[doc = " Cannot infer `Sync` because:\n * base class subobjects are not represented as Rust fields"]
            impl !Sync for NonAggregateDerived {}
        }
    );
    Ok(())
}

#[gtest]
fn test_send_sync_does_not_emit_negative_impls_for_non_aggregate_plain_struct() -> Result<()> {
    let proto = ir_proto_from_cc(
        r#"
        struct NonAggregatePlain final {
            NonAggregatePlain() : x(0) {}
            int x;
        };
    "#,
    )?;
    let ir = make_test_ir(&proto)?;
    let rs_api = generate_bindings_tokens_for_test(ir)?.rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            pub struct NonAggregatePlain {
                __non_field_data: [::core::mem::MaybeUninit<u8>; 0],
                pub x: ::ffi_11::c_int,
            }
        }
    );
    assert_rs_not_matches!(rs_api, quote! { impl !Send for NonAggregatePlain {} });
    assert_rs_not_matches!(rs_api, quote! { impl !Sync for NonAggregatePlain {} });
    Ok(())
}

#[gtest]
fn test_send_sync_documents_zero_sized_fields_but_not_zero_width_bitfields() -> Result<()> {
    let no_unique_address_attr = test_platform().no_unique_address_attr();
    let proto = ir_proto_from_cc(&format!(
        r#"
        struct Empty {{}};
        struct WithNoUniqueAddressEmpty final {{
            {no_unique_address_attr} Empty tag;
            int x;
        }};
        struct WithZeroWidthBitfield final {{
            int a : 4;
            int : 0;
            int b : 4;
        }};
    "#,
    ))?;
    let ir = make_test_ir(&proto)?;
    let rs_api = generate_bindings_tokens_for_test(ir)?.rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            pub struct WithNoUniqueAddressEmpty {
                pub x: ::ffi_11::c_int,
            }
            #[doc = " Cannot infer `Send` because:\n * zero-sized field `tag` is not represented as a Rust field"]
            impl !Send for WithNoUniqueAddressEmpty {}
            #[doc = " Cannot infer `Sync` because:\n * zero-sized field `tag` is not represented as a Rust field"]
            impl !Sync for WithNoUniqueAddressEmpty {}
        }
    );
    assert_rs_not_matches!(rs_api, quote! { impl !Send for WithZeroWidthBitfield {} });
    assert_rs_not_matches!(rs_api, quote! { impl !Sync for WithZeroWidthBitfield {} });
    Ok(())
}

#[gtest]
fn test_send_sync_documents_multiple_reasons() -> Result<()> {
    let proto = ir_proto_from_cc(
        r#"
        struct Base {};
        struct MultiReason final : Base {
            volatile int first_bad;
            volatile int second_bad;
        };
    "#,
    )?;
    let ir = make_test_ir(&proto)?;
    let rs_api = generate_bindings_tokens_for_test(ir)?.rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            #[doc = " Cannot infer `Send` because:\n * base class subobjects are not represented as Rust fields\n * fields `first_bad`, `second_bad` are represented as opaque bytes"]
            impl !Send for MultiReason {}
            #[doc = " Cannot infer `Sync` because:\n * base class subobjects are not represented as Rust fields\n * fields `first_bad`, `second_bad` are represented as opaque bytes"]
            impl !Sync for MultiReason {}
        }
    );
    Ok(())
}

#[gtest]
fn test_send_sync_documents_cell_storage_of_non_copy_records() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"
        struct NonCopy final {
          NonCopy();
          ~NonCopy();
          int field;
        };
    "#,
    )?
    .rs_api;
    // `Send` is still inferred, but the `Cell` storage makes the record `!Sync`.
    assert_rs_not_matches!(rs_api, quote! { impl !Send for NonCopy {} });
    assert_rs_matches!(
        rs_api,
        quote! {
            #[doc = " Cannot infer `Sync` because:\n * the type isn't trivially copyable, so C++ data that isn't represented as a Rust field is stored in `Cell`s, in case it holds `mutable` state"]
            impl !Sync for NonCopy {}
        }
    );
    Ok(())
}

#[gtest]
fn test_send_sync_documents_mutable_fields() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"
        struct HasMutableField final {
          mutable int counter;
        };
    "#,
    )?
    .rs_api;
    assert_rs_not_matches!(rs_api, quote! { impl !Send for HasMutableField {} });
    assert_rs_matches!(
        rs_api,
        quote! {
            #[doc = " Cannot infer `Sync` because:\n * field `counter` is `mutable`, so it is a `Cell`"]
            impl !Sync for HasMutableField {}
        }
    );
    Ok(())
}

#[gtest]
fn test_send_sync_honors_explicit_annotations() -> Result<()> {
    let proto = ir_proto_from_cc(
        r#"
        struct [[clang::annotate("crubit_internal_trait_derive", "!Send")]] NotSend final {
            int field;
        };
        struct [[clang::annotate("crubit_internal_unsafe_impl", "Send", "Sync")]] SendSync final {
            volatile int field;
        };
        struct [[clang::annotate("crubit_internal_unsafe_impl", "Send")]] OnlySendWithOpaque final {
            volatile int field;
        };
    "#,
    )?;
    let ir = make_test_ir(&proto)?;
    let rs_api = generate_bindings_tokens_for_test(ir)?.rs_api;

    assert_rs_matches!(rs_api, quote! { impl !Send for NotSend {} });
    assert_rs_not_matches!(
        rs_api,
        quote! {
            #[doc = ...]
            impl !Send for NotSend {}
        }
    );
    assert_rs_not_matches!(rs_api, quote! { impl !Sync for NotSend {} });

    assert_rs_matches!(rs_api, quote! { unsafe impl Send for SendSync {} });
    assert_rs_matches!(rs_api, quote! { unsafe impl Sync for SendSync {} });
    assert_rs_not_matches!(rs_api, quote! { impl !Send for SendSync {} });
    assert_rs_not_matches!(rs_api, quote! { impl !Sync for SendSync {} });

    assert_rs_matches!(rs_api, quote! { unsafe impl Send for OnlySendWithOpaque {} });
    assert_rs_matches!(
        rs_api,
        quote! {
            #[doc = " Cannot infer `Sync` because:\n * field `field` is represented as opaque bytes"]
            impl !Sync for OnlySendWithOpaque {}
        }
    );

    // Explicitly annotated `Send`/`Sync` are asserted. The inferred `Sync` of `NotSend` and
    // unannotated `!Sync` of `OnlySendWithOpaque` are not.
    assert_rs_matches!(
        rs_api,
        quote! {
            static_assertions::assert_not_impl_any!(crate::NotSend: Drop, Send);
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            static_assertions::assert_impl_all!(crate::SendSync: Copy, Clone, Send, Sync);
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            static_assertions::assert_impl_all!(crate::OnlySendWithOpaque: Copy, Clone, Send);
        }
    );
    Ok(())
}

#[gtest]
fn test_raw_string_view_is_send_sync() -> Result<()> {
    let proto = ir_proto_from_cc(
        r#"
        namespace std {
        template <typename T> struct char_traits {};
        template <typename T, typename Traits = char_traits<T>>
        struct basic_string_view;
        using string_view = basic_string_view<char>;
        template <typename T, typename Traits>
        struct [[clang::preferred_name(string_view)]] basic_string_view {};
        template struct basic_string_view<char>;
        }
    "#,
    )?;
    let ir = make_test_ir(&proto)?;
    let rs_api = generate_bindings_tokens_for_test(ir)?.rs_api;

    assert_rs_matches!(rs_api, quote! { unsafe impl Send for raw_string_view {} });
    assert_rs_matches!(rs_api, quote! { unsafe impl Sync for raw_string_view {} });
    assert_rs_matches!(
        rs_api,
        quote! {
            static_assertions::assert_impl_all!(crate::std::raw_string_view: Copy, Clone, Send, Sync);
        }
    );
    Ok(())
}

#[gtest]
fn test_impl_debug() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_record_impl_debug_cc("struct S { int x; };")?.rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            impl ::core::fmt::Debug for S { ... }
        }
    );
    Ok(())
}

#[gtest]
fn test_crubit_override_debug_false() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_record_impl_debug_cc(
        r#"struct [[clang::annotate("crubit_override_debug", false)]] S { int x; };"#,
    )?
    .rs_api;
    assert_rs_not_matches!(
        rs_api,
        quote! {
            impl ::core::fmt::Debug for S { ... }
        }
    );
    Ok(())
}

#[gtest]
fn test_packed_impl_debug_copies_fields() -> Result<()> {
    let proto =
        ir_proto_from_record_impl_debug_cc("struct __attribute__((packed)) S { char a; int b; };")?;
    let ir = make_test_ir(&proto)?;
    let rs_api = generate_bindings_tokens_for_test(ir)?.rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            impl ::core::fmt::Debug for S {
                fn fmt(&self, formatter: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                    formatter.debug_struct("S")
                        .field("a", &{ self.a })
                        .field("b", &{ self.b })
                        .finish()
                }
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_packed_impl_debug_pragma_pack() -> Result<()> {
    let proto = ir_proto_from_record_impl_debug_cc(
        r#"
        #pragma pack(push, 2)
        struct S { char a; int b; };
        #pragma pack(pop)
        "#,
    )?;
    let ir = make_test_ir(&proto)?;
    let rs_api = generate_bindings_tokens_for_test(ir)?.rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            impl ::core::fmt::Debug for S {
                fn fmt(&self, formatter: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                    formatter.debug_struct("S")
                        .field("a", &{ self.a })
                        .field("b", &{ self.b })
                        .finish()
                }
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_packed_impl_debug_with_non_copy_field_prints_no_fields() -> Result<()> {
    let proto = ir_proto_from_record_impl_debug_cc(
        "struct __attribute__((packed)) S { char a; mutable int b; };",
    )?;
    let ir = make_test_ir(&proto)?;
    let rs_api = generate_bindings_tokens_for_test(ir)?.rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            impl ::core::fmt::Debug for S {
                fn fmt(&self, formatter: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                    formatter.debug_struct("S").finish_non_exhaustive()
                }
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_packed_impl_debug_with_formatter_and_non_copy_field_prints_no_fields() -> Result<()> {
    // The C++ formatter is only used for `Display`, never for `Debug`.
    let proto = ir_proto_from_record_impl_debug_cc(
        r#"
        struct __attribute__((packed)) S {
            char a;
            mutable int b;

            template <typename Sink>
            friend void AbslStringify(Sink& sink, const S& s) {}
        };
        "#,
    )?;
    let ir = make_test_ir(&proto)?;
    let rs_api = generate_bindings_tokens_for_test(ir)?.rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            impl ::core::fmt::Display for S { ... }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            impl ::core::fmt::Debug for S {
                fn fmt(&self, formatter: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                    formatter.debug_struct("S").finish_non_exhaustive()
                }
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_packed_no_impl_debug_override_false() -> Result<()> {
    let proto = ir_proto_from_record_impl_debug_cc(
        r#"struct __attribute__((packed)) [[clang::annotate("crubit_override_debug", false)]] S {
            char a;
            int b;
        };"#,
    )?;
    let ir = make_test_ir(&proto)?;
    let rs_api = generate_bindings_tokens_for_test(ir)?.rs_api;
    assert_rs_not_matches!(
        rs_api,
        quote! {
            impl ::core::fmt::Debug for S { ... }
        }
    );
    Ok(())
}

#[gtest]
fn test_impl_debug_prints_field_of_packed_type_with_non_copy_field() -> Result<()> {
    let proto = ir_proto_from_record_impl_debug_cc(
        r#"
        struct __attribute__((packed)) Packed { char a; mutable int b; };
        struct Outer { Packed packed; };
        "#,
    )?;
    let ir = make_test_ir(&proto)?;
    let rs_api = generate_bindings_tokens_for_test(ir)?.rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            impl ::core::fmt::Debug for Outer {
                fn fmt(&self, formatter: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                    formatter.debug_struct("Outer").field("packed", &self.packed).finish()
                }
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_cpp_move_constructible_annotation() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc("struct Movable {};")?.rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=Movable")]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
            pub struct Movable { ... }
        }
    );
    Ok(())
}

#[gtest]
fn test_cpp_move_constructible_annotation_non_movable() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"
        struct NonMovable {
            NonMovable(NonMovable&&) = delete;
        };
        "#,
    )?
    .rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=NonMovable")]
            pub struct NonMovable { ... }
        }
    );
    assert_rs_not_matches!(
        rs_api,
        quote! {
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
        }
    );
    Ok(())
}

#[gtest]
fn test_static_function() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"
        class BaseWithStaticFunc {
        public:
        static void hello(BaseWithStaticFunc& a) {}
        static void hello_ptr(BaseWithStaticFunc* a) {}
        static void hello_ptr_const(const BaseWithStaticFunc* a) {}
        };
        class DerivedClass : public BaseWithStaticFunc {
        public:
        };
        "#,
    )?
    .rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            pub unsafe fn hello(a: *mut Self) {
                unsafe { self::base_with_static_func::hello(a) }
            }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            pub unsafe fn hello(a: *mut crate::BaseWithStaticFunc) {
                unsafe { self::derived_class::hello(a) }
            }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            pub unsafe fn hello_ptr(a: *mut Self) {
                unsafe { self::base_with_static_func::hello_ptr(a) }
            }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            pub unsafe fn hello_ptr(a: *mut crate::BaseWithStaticFunc) {
                unsafe { self::derived_class::hello_ptr(a) }
            }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            pub unsafe fn hello_ptr_const(a: *const Self) {
                unsafe { self::base_with_static_func::hello_ptr_const(a) }
            }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            pub unsafe fn hello_ptr_const(a: *const crate::BaseWithStaticFunc) {
                unsafe { self::derived_class::hello_ptr_const(a) }
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_impl_cxx_extern_type_enabled_by_default() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"
        struct TrivialStruct final {
            int field;
        };
        struct NonTrivialStruct final {
            ~NonTrivialStruct();
            int field;
        };
        template <typename T>
        struct [[clang::annotate("crubit_always_instantiate")]] MyTemplate {
            T field;
        };
        using MyAlias = MyTemplate<int>;
        "#,
    )?
    .rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            unsafe impl ::cxx::ExternType for TrivialStruct {
                type Id = ::cxx::type_id!("TrivialStruct");
                type Kind = ::cxx::kind::Trivial;
            }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            unsafe impl ::cxx::ExternType for NonTrivialStruct {
                type Id = ::cxx::type_id!("NonTrivialStruct");
                type Kind = ::cxx::kind::Opaque;
            }
        }
    );
    // Template specializations cannot implement ::cxx::ExternType because cxx::type_id!
    // cannot parse '<' or '>'.
    assert_rs_not_matches!(
        rs_api,
        quote! {
            unsafe impl ::cxx::ExternType for __CcTemplateInst10MyTemplateIiE
        }
    );
    Ok(())
}

#[gtest]
fn test_no_impl_cxx_extern_type() -> Result<()> {
    let proto = ir_proto_from_cc(
        r#"
        struct TrivialStruct final {
            int field;
        };
        struct NonTrivialStruct final {
            ~NonTrivialStruct();
            int field;
        };
        "#,
    )?;
    let ir = make_test_ir_dependency(&proto, Some("no_impl_cxx_extern_type"))?;
    let rs_api = generate_bindings_tokens_for_test(ir)?.rs_api;
    assert_rs_not_matches!(rs_api, quote! { ::cxx::ExternType });
    Ok(())
}

#[gtest]
fn test_supported_struct_primitive_and_multidim_array_fields() -> Result<()> {
    let no_unique_address_attr = test_platform().no_unique_address_attr();
    let rs_api = generate_bindings_tokens_from_cc(&format!(
        r#"
        using Uint8 = unsigned char;
        using Row = int[4];
        struct StructWithArrays {{
            int bar[4];
            int matrix[2][4];
            Uint8 bytes[16];
            Row grid[2];
        }};
        struct MutableArrayHolder {{
            mutable int cache[4];
        }};
        struct NoUniqueAddressArrayHolder {{
            {no_unique_address_attr} int nua_ints[2];
        }};
        "#
    ))?
    .rs_api;

    assert_rs_matches!(
        rs_api,
        quote! {
            pub type Row = [::ffi_11::c_int; 4];
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            #[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)]
            ...
            #[repr(C)]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=StructWithArrays")]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
            pub struct StructWithArrays {
                pub bar: [::ffi_11::c_int; 4],
                pub matrix: [[::ffi_11::c_int; 4]; 2],
                pub bytes: [crate::Uint8; 16],
                pub grid: [crate::Row; 2],
            }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            pub struct MutableArrayHolder {
                ...
                pub cache: ::core::cell::Cell<[::ffi_11::c_int; 4]>,
            }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            pub struct NoUniqueAddressArrayHolder {
                ...
                pub(crate) nua_ints: [::core::mem::MaybeUninit<u8>; ...],
            }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            impl NoUniqueAddressArrayHolder {
                pub fn nua_ints(&self) -> &[::ffi_11::c_int; 2] { ... }
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_private_and_protected_array_fields() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"
        class ClassWithPrivateArrays {
            enum SecretEnum : int { kSecret = 0 };
          public:
            int visible;
            SecretEnum secret_enums[2];
          protected:
            char prot_arr[8];
          private:
            int priv_arr[4];
            int* priv_ptrs[2];
        };
        "#,
    )?
    .rs_api;

    // Non-public array fields (or public array fields of private element types) remain opaque
    // blobs.
    assert_rs_matches!(
        rs_api,
        quote! {
            pub struct ClassWithPrivateArrays {
                ...
                pub visible: ::ffi_11::c_int,
                ...
                pub(crate) secret_enums: [::core::mem::MaybeUninit<u8>; 8],
                ...
                pub(crate) prot_arr: [::core::mem::MaybeUninit<u8>; 8],
                ...
                pub(crate) priv_arr: [::core::mem::MaybeUninit<u8>; ...],
                ...
                pub(crate) priv_ptrs: [::core::mem::MaybeUninit<u8>; ...],
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_supported_struct_and_union_enum_array_fields() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"
        enum UnscopedEnum { kOne = 1, kTwo = 2 };
        enum class ScopedEnum { kAlpha = 0, kBeta = 1 };
        enum class ByteEnum : unsigned char { kLo = 1, kHi = 2 };
        using EnumRow = ScopedEnum[3];
        template <typename T, int N>
        using FixedArr = T[N];

        struct EnumStruct {
            UnscopedEnum unscoped[2];
            ScopedEnum scoped[3];
            ByteEnum bytes[4];
            ScopedEnum matrix[2][3];
            EnumRow grid[2];
            FixedArr<ScopedEnum, 2> tmpl_enums;
        };

        union EnumUnion {
            UnscopedEnum unscoped[2];
            ScopedEnum scoped[2];
            int raw[2];
        };
        "#,
    )?
    .rs_api;

    assert_rs_matches!(
        rs_api,
        quote! {
            pub type EnumRow = [crate::ScopedEnum; 3];
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            #[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)]
            ...
            #[repr(C)]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=EnumStruct")]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
            pub struct EnumStruct {
                pub unscoped: [crate::UnscopedEnum; 2],
                pub scoped: [crate::ScopedEnum; 3],
                pub bytes: [crate::ByteEnum; 4],
                pub matrix: [[crate::ScopedEnum; 3]; 2],
                pub grid: [crate::EnumRow; 2],
                pub tmpl_enums: [crate::ScopedEnum; 2],
            }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            #[repr(C)]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=EnumUnion")]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
            pub union EnumUnion {
                pub unscoped: [crate::UnscopedEnum; 2],
                pub scoped: [crate::ScopedEnum; 2],
                pub raw: [::ffi_11::c_int; 2],
            }
        }
    );

    Ok(())
}

#[gtest]
fn test_zero_length_array_fields_omitted_and_preserve_alignment() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"
        struct AlignedElem { __INT64_TYPE__ x; };
        struct TrailingZeroLengthArray {
            __UINT16_TYPE__ count;
            unsigned char pad[6];
            AlignedElem items[0];
        };
        "#,
    )?
    .rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            #[repr(C, align(8))]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=TrailingZeroLengthArray")]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
            pub struct TrailingZeroLengthArray {
                pub count: ::ffi_11::c_ushort,
                pub pad: [::ffi_11::c_uchar; 6],
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_out_of_scope_array_fields_fallback_to_opaque_blobs() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"
        struct SubStruct { int x; };
        enum FwdEnum : int;
        enum [[clang::annotate("crubit_internal_rust_type", "MyForeignEnum")]] ForeignEnum : int {
            kForeign = 0,
        };
        struct OutOfScopeArrays {
            int header;
            SubStruct structs[2];
            int* ptrs[2];
            int (*ptr_to_arr)[4];
            int (&ref_to_arr)[4];
            FwdEnum fwd_enums[2];
            enum { kAnon = 1 } anon_enums[2];
            ForeignEnum foreign_enums[2];
            void (*fn_ptrs[2])();
            volatile int vol_ints[2];
            long double long_doubles[2];
        };
        "#,
    )?
    .rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            pub struct OutOfScopeArrays {
                ...
                pub header: ::ffi_11::c_int,
                ...
                structs: [::core::mem::MaybeUninit<u8>; ...],
                ...
                ptrs: [::core::mem::MaybeUninit<u8>; ...],
                ...
                ptr_to_arr: [::core::mem::MaybeUninit<u8>; ...],
                ...
                ref_to_arr: [::core::mem::MaybeUninit<u8>; ...],
                ...
                fwd_enums: [::core::mem::MaybeUninit<u8>; 8],
                ...
                anon_enums: [::core::mem::MaybeUninit<u8>; 8],
                ...
                foreign_enums: [::core::mem::MaybeUninit<u8>; 8],
                ...
                fn_ptrs: [::core::mem::MaybeUninit<u8>; ...],
                ...
                vol_ints: [::core::mem::MaybeUninit<u8>; ...],
                ...
                long_doubles: [::core::mem::MaybeUninit<u8>; ...],
            }
        }
    );

    Ok(())
}

#[gtest]
fn test_c_array_feature_gating() -> Result<()> {
    let proto = ir_proto_from_cc(
        r#"
        struct ArrayStruct {
            int data[4];
        };
        "#,
    )?;

    // 1. Enabled with `:supported` (`CrubitFeature::Supported | CrubitFeature::Types`, even
    // without `CrubitFeature::ConstantArrays`): typed array field is emitted.
    let mut ir_enabled = make_test_ir(&proto)?;
    *ir_enabled.target_crubit_features_mut(&ir_enabled.current_target().clone()) =
        crubit_feature::CrubitFeature::Supported | crubit_feature::CrubitFeature::Types;
    let rs_api_enabled = generate_bindings_tokens_for_test(ir_enabled)?.rs_api;
    assert_rs_matches!(
        rs_api_enabled,
        quote! {
            pub struct ArrayStruct {
                pub data: [::ffi_11::c_int; 4],
            }
        }
    );

    // 2. Without `CrubitFeature::Supported` (`:types` alone, or `:types` with the now no-op
    // `CrubitFeature::ConstantArrays`), array fields are erased to opaque padding bytes.
    for features in [
        crubit_feature::CrubitFeature::Types.into(),
        crubit_feature::CrubitFeature::Types | crubit_feature::CrubitFeature::ConstantArrays,
    ] {
        let mut ir_types = make_test_ir(&proto)?;
        *ir_types.target_crubit_features_mut(&ir_types.current_target().clone()) = features;
        let rs_api_types = generate_bindings_tokens_for_test(ir_types)?.rs_api;
        assert_rs_matches!(
            rs_api_types,
            quote! {
                pub struct ArrayStruct {
                    ...
                    pub(crate) data: [::core::mem::MaybeUninit<u8>; 16],
                }
            }
        );
    }

    Ok(())
}

#[gtest]
fn test_virtual_base_subobject_layout() -> Result<()> {
    let no_unique_address_attr = test_platform().no_unique_address_attr();
    let rs_api = generate_bindings_tokens_from_cc(&format!(
        r#"
        struct VirtualBase {{
            __INT64_TYPE__ x;
        }};
        struct SmallVirtualBase {{
            __INT32_TYPE__ x;
        }};
        struct Empty {{}};
        struct DerivedWithField : virtual VirtualBase {{
            char derived_field;
        }};
        struct DerivedSmallVBase : virtual SmallVirtualBase {{
            __INT32_TYPE__ derived_field;
        }};
        struct DerivedBitfield : virtual VirtualBase {{
            int b : 3;
        }};
        struct DerivedOnlyEmptyField : virtual VirtualBase {{
            {no_unique_address_attr} Empty empty_field;
        }};
        struct DerivedEmptyBeforeRegularField : virtual VirtualBase {{
            {no_unique_address_attr} Empty empty_field;
            __INT32_TYPE__ derived_field;
        }};
        "#
    ))?
    .rs_api;

    let ptr_size = test_platform().pointer_size();
    let head = Literal::usize_unsuffixed(ptr_size);
    let vbase_offset = (ptr_size + 1).next_multiple_of(8);
    let total_size = vbase_offset + 8;
    let tail = Literal::usize_unsuffixed(total_size - (ptr_size + 1));
    let total_size_lit = Literal::usize_unsuffixed(total_size);

    assert_rs_matches!(
        rs_api,
        quote! {
            #[repr(C, align(8))]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=DerivedWithField")]
            #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
            pub struct DerivedWithField {
                __non_field_data: [::core::cell::Cell<::core::mem::MaybeUninit<u8>>; #head],
                pub derived_field: ::ffi_11::c_char,
                __trailing_non_field_data: [::core::cell::Cell<::core::mem::MaybeUninit<u8>>; #tail],
            }
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            assert!(::core::mem::size_of::<crate::DerivedWithField>() == #total_size_lit);
            assert!(::core::mem::align_of::<crate::DerivedWithField>() == 8);
        }
    );

    // Even when `SmallVirtualBase` fits inside the 8-byte alignment rounding of `DerivedSmallVBase`
    // under the Itanium ABI (`8 + 4 + 4 == 16`), explicit `Cell` bytes must be emitted for it
    // rather than leaving the virtual base subobject in implicit Rust struct padding.
    let small_tail =
        Literal::usize_unsuffixed(if test_platform().uses_msvc_cxx_abi() && ptr_size == 8 {
            12
        } else {
            4
        });
    assert_rs_matches!(
        rs_api,
        quote! {
            pub struct DerivedSmallVBase {
                __non_field_data: [::core::cell::Cell<::core::mem::MaybeUninit<u8>>; #head],
                pub derived_field: ::ffi_11::c_int,
                __trailing_non_field_data: [::core::cell::Cell<::core::mem::MaybeUninit<u8>>; #small_tail],
            }
        }
    );

    assert_rs_matches!(
        rs_api,
        quote! {
            pub struct DerivedBitfield {
                __non_field_data: [::core::cell::Cell<::core::mem::MaybeUninit<u8>>; #head],
                #[doc = " * `b` : 3 bits."]
                __bitfields0: [::core::cell::Cell<::core::mem::MaybeUninit<u8>>; 1],
                __trailing_non_field_data: [::core::cell::Cell<::core::mem::MaybeUninit<u8>>; #tail],
            }
        }
    );

    let only_empty_size =
        Literal::usize_unsuffixed(if test_platform().uses_msvc_cxx_abi() && ptr_size == 8 {
            24
        } else {
            16
        });
    assert_rs_matches!(
        rs_api,
        quote! {
            pub struct DerivedOnlyEmptyField {
                __non_field_data: [::core::cell::Cell<::core::mem::MaybeUninit<u8>>; #only_empty_size],
            }
        }
    );

    let after_int_vbase_offset = (ptr_size + 4).next_multiple_of(8);
    let empty_before_reg_tail =
        Literal::usize_unsuffixed(after_int_vbase_offset + 8 - (ptr_size + 4));
    assert_rs_matches!(
        rs_api,
        quote! {
            pub struct DerivedEmptyBeforeRegularField {
                __non_field_data: [::core::cell::Cell<::core::mem::MaybeUninit<u8>>; #head],
                pub derived_field: ::ffi_11::c_int,
                __trailing_non_field_data: [::core::cell::Cell<::core::mem::MaybeUninit<u8>>; #empty_before_reg_tail],
            }
        }
    );

    Ok(())
}

/// b/589368736: a record lifetime is invariant even with no `mutable` field and no `const` method
/// that takes it, because C++ can write through `const V&` from code that this header doesn't
/// show (a friend, another record, a helper over the public API).
#[gtest]
fn test_record_lifetime_marker_is_invariant() -> Result<()> {
    let BindingsTokens { rs_api, .. } = generate_bindings_tokens_from_assumed_lifetimes_cc(
        r#"
        class LIFETIME_PARAMS("a") V final {
         public:
          int Get() const;
          void Set(int& $a x);
         private:
          int* $a p_;
        };
        "#,
    )?;
    assert_rs_matches!(
        rs_api,
        quote! { __marker_a: ::core::marker::PhantomData<fn(&'a ()) -> &'a ()> }
    );
    assert_rs_not_matches!(rs_api, quote! { PhantomData<&'a ()> });
    Ok(())
}

/// b/589368736: each of several record lifetimes gets an invariant marker, also one that a public
/// field mentions.
#[gtest]
fn test_every_record_lifetime_gets_invariant_marker() -> Result<()> {
    let BindingsTokens { rs_api, .. } = generate_bindings_tokens_from_assumed_lifetimes_cc(
        r#"
        struct LIFETIME_PARAMS("a", "b") V final {
          int* $a p;
          const int* $b q;
        };
        "#,
    )?;
    assert_rs_matches!(
        rs_api,
        quote! {
            __marker_a: ::core::marker::PhantomData<fn(&'a ()) -> &'a ()>,
            __marker_b: ::core::marker::PhantomData<fn(&'b ()) -> &'b ()>,
        }
    );
    Ok(())
}

/// b/594985758: nested C++ types inside a `CRUBIT_INTERNAL_RUST_TYPE` record cannot be attached
/// as IR children of `ExistingRustType` and must degrade to unsupported types (or desugar for
/// typedefs) instead of panicking with a dangling `ItemId`.
#[gtest]
fn test_nested_types_in_existing_rust_type_do_not_panic() -> Result<()> {
    let BindingsTokens { rs_api, .. } = generate_bindings_tokens_from_cc(
        r#"
        namespace crubit::rust_type {
        template <typename...>
        struct Args {};
        }  // namespace crubit::rust_type

        struct Base {
          struct BaseNested {
            int x;
          };
        };

        struct [[clang::annotate("crubit_internal_rust_type", "MyOuter")]] Outer : Base {
          struct Nested {
            int x;
          };
          struct Middle {
            struct Inner {
              int y;
            };
          };
          struct FwdNested;
          struct OutOfLine;
          enum NestedEnum { kA = 0 };
          enum OutOfLineEnum : int;
          using NestedAlias = int;
          using AliasToNested = Nested;
          using Base::BaseNested;
          struct [[clang::annotate("crubit_internal_rust_type", "MyInner")]] NestedRustType {};
        };

        struct Outer::OutOfLine {
          int z;
        };
        enum Outer::OutOfLineEnum : int { kOutOfLine = 1 };

        template <typename T>
        struct [[clang::annotate("crubit_internal_rust_type", "MyBox<{}>",
                                 crubit::rust_type::Args<T>())]] Box {
          using value_type = T;
          struct Iter {
            T* ptr;
          };
        };

        struct [[clang::annotate("crubit_do_not_bind")]] DoNotBindOuter {
          struct [[clang::annotate("crubit_internal_rust_type", "MyHidden")]] HiddenRustType {};
        };

        namespace ns {
        struct [[clang::annotate("crubit_internal_rust_type", "NsOuter")]] Outer {
          struct Nested {
            int x;
          };
        };
        void UseNsNested(Outer::Nested* p);
        }  // namespace ns

        struct NormalOuter {
          struct [[clang::annotate("crubit_internal_rust_type", "i8")]] Inner {
            signed char x;
          };
        };

        struct Holder {
          Outer::Nested* p;
        };
        using TopAlias = Outer::Nested;

        void UseNested(Outer::Nested* p);
        void UseDeepNested(Outer::Middle::Inner* p);
        void UseFwdNested(Outer::FwdNested* p);
        void UseOutOfLine(Outer::OutOfLine* p);
        void UseNestedEnum(Outer::NestedEnum e);
        void UseOutOfLineEnum(Outer::OutOfLineEnum e);
        int UseNestedAlias(Outer::NestedAlias a);
        void UseAliasToNested(Outer::AliasToNested* p);
        void UseUsingNested(Outer::BaseNested* p);
        void UseNestedRustType(Outer::NestedRustType* p);
        void UseBoxIter(Box<int>::Iter* it);
        int UseBoxValueType(Box<int>::value_type v);
        void UseHiddenRustType(DoNotBindOuter::HiddenRustType* p);
        NormalOuter::Inner UseNormalInner(NormalOuter::Inner x);
        "#,
    )?;
    // Type aliases nested in `CRUBIT_INTERNAL_RUST_TYPE` records transparently desugar to their
    // underlying types when those types are supported.
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn UseNestedAlias(a: ::ffi_11::c_int) -> ::ffi_11::c_int
        }
    );
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn UseBoxValueType(v: ::ffi_11::c_int) -> ::ffi_11::c_int
        }
    );
    // A `CRUBIT_INTERNAL_RUST_TYPE` nested inside a normal `Record` still gets bindings.
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn UseNormalInner(x: i8) -> i8
        }
    );
    // A struct with a field pointing to an unsupported nested type still binds as an opaque field.
    assert_rs_matches!(
        rs_api,
        quote! {
            pub struct Holder {
                ...
                p: [::core::mem::MaybeUninit<u8>; ...],
            }
        }
    );
    // Functions and aliases referencing unsupported nested types should not get bindings
    // (and must not panic).
    assert_rs_not_matches!(rs_api, quote! { pub fn UseNested });
    assert_rs_not_matches!(rs_api, quote! { pub fn UseDeepNested });
    assert_rs_not_matches!(rs_api, quote! { pub fn UseFwdNested });
    assert_rs_not_matches!(rs_api, quote! { pub fn UseOutOfLine });
    assert_rs_not_matches!(rs_api, quote! { pub fn UseNestedEnum });
    assert_rs_not_matches!(rs_api, quote! { pub fn UseOutOfLineEnum });
    assert_rs_not_matches!(rs_api, quote! { pub fn UseAliasToNested });
    assert_rs_not_matches!(rs_api, quote! { pub fn UseUsingNested });
    assert_rs_not_matches!(rs_api, quote! { pub fn UseNestedRustType });
    assert_rs_not_matches!(rs_api, quote! { pub fn UseBoxIter });
    assert_rs_not_matches!(rs_api, quote! { pub fn UseHiddenRustType });
    assert_rs_not_matches!(rs_api, quote! { pub fn UseNsNested });
    assert_rs_not_matches!(rs_api, quote! { pub type TopAlias });
    Ok(())
}

/// b/594985758: nested types inside a `CRUBIT_INTERNAL_RUST_TYPE` record from an alien dependency
/// with lazy import enabled must not panic or violate lazy-import invariants.
#[gtest]
fn test_nested_types_in_existing_rust_type_from_dependency_with_lazy_import() -> Result<()> {
    let proto = multiplatform_ir_testing::ir_proto_from_cc_dependency_with_lazy_import(
        r#"
        void UseDepNested(dep_ns::Outer::Nested* p);
        void UseDepInner(dep_ns::Outer::Middle::Inner* p);
        int UseDepAlias(dep_ns::Outer::NestedAlias a);
        "#,
        r#"
        namespace dep_ns {
        struct [[clang::annotate("crubit_internal_rust_type", "DepOuter")]] Outer {
          struct Nested {
            int x;
          };
          struct Middle {
            struct Inner {
              int y;
            };
          };
          using NestedAlias = int;
        };
        }  // namespace dep_ns
        "#,
    )?;
    let ir = make_test_ir(&proto)?;
    let rs_api = generate_bindings_tokens_for_test(ir)?.rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn UseDepAlias(a: ::ffi_11::c_int) -> ::ffi_11::c_int
        }
    );
    assert_rs_not_matches!(rs_api, quote! { pub fn UseDepNested });
    assert_rs_not_matches!(rs_api, quote! { pub fn UseDepInner });
    Ok(())
}

/// b/594985758: nested types inside a `CRUBIT_INTERNAL_RUST_TYPE` record are omitted cleanly
/// without generating `UnsupportedItem` errors (including out-of-line enum/record definitions).
#[gtest]
fn test_nested_types_in_existing_rust_type_omitted_without_unsupported_items() -> Result<()> {
    let proto = multiplatform_ir_testing::ir_proto_from_cc(
        r#"
        struct [[clang::annotate("crubit_internal_rust_type", "MyOuter")]] Outer {
          struct Nested {
            int x;
          };
          struct OutOfLine;
          enum OutOfLineEnum : int;
          using NestedAlias = int;
          struct [[clang::annotate("crubit_internal_rust_type", "MyInner")]] NestedRustType {};
        };
        struct Outer::OutOfLine {
          int z;
        };
        enum Outer::OutOfLineEnum : int { kOutOfLine = 1 };
        void UseNested(Outer::Nested* p);
        void UseOutOfLineEnum(Outer::OutOfLineEnum e);
        int UseNestedAlias(Outer::NestedAlias a);
        "#,
    )?;
    let ir = make_test_ir(&proto)?;
    expect_eq!(ir.unsupported_items().count(), 0);
    let rs_api = generate_bindings_tokens_for_test(ir)?.rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            pub fn UseNestedAlias(a: ::ffi_11::c_int) -> ::ffi_11::c_int
        }
    );
    assert_rs_not_matches!(rs_api, quote! { pub fn UseNested });
    assert_rs_not_matches!(rs_api, quote! { pub fn UseOutOfLineEnum });
    Ok(())
}

/// An alien base class returning `UnsupportedItem` after `MarkAsSuccessfullyImported` is stripped
/// from the IR by `IsUnsupportedAndAlien` while its `ItemId` remains in
/// `unambiguous_public_bases`. A derived class exercising nontrivial destructors, `operator()`,
/// `assume_lifetimes`, `oo_casting`, and a factory returning it must handle the missing base ID
/// across all `unambiguous_public_bases` IR consumers without panicking.
#[gtest]
fn test_missing_alien_base_does_not_panic() -> Result<()> {
    let proto = ir_testing::ir_proto_from_cc_dependency(
        test_platform(),
        r#"
        struct Derived : public AlienUnsupportedBase {
          int operator()() const { return 1; }
        };
        Derived MakeDerived();
        "#,
        r#"
        // Use an invalid `crubit_thread_safe` argument to make binding
        // generation fail for `AlienUnsupportedBase` after
        // `MarkAsSuccessfullyImported`, which triggers `IsUnsupportedAndAlien`.
        // `CRUBIT_DO_NOT_BIND` cannot reproduce this scenario because it fails
        // earlier in `Importer::ImportDecl`, before
        // `MarkAsSuccessfullyImported` runs.
        struct [[clang::annotate("crubit_thread_safe", "unexpected_arg")]] AlienUnsupportedBase {
          ~AlienUnsupportedBase() {}
        };
        "#,
        Some("assume_lifetimes,oo_casting"),
        /* kythe_annotations= */ false,
        /* carcinize= */ false,
    )?;
    let ir = make_test_ir_dependency(&proto, Some("assume_lifetimes,oo_casting"))?;
    let derived = retrieve_record(&ir, "Derived");
    expect_false!(derived.unambiguous_public_bases().is_empty());
    for base in derived.unambiguous_public_bases() {
        expect_true!(ir.get_decl(base.base_record_id()).is_none());
    }
    let rs_api = generate_bindings_tokens_for_test(ir)?.rs_api;
    assert_rs_matches!(rs_api, quote! { pub struct Derived });
    Ok(())
}

/// `CRUBIT_INTERNAL_RUST_TYPE` bases (for example, non-`final` C++ base classes generated by
/// `cc_bindings_from_rs` for Rust traits) are imported as `Item::ExistingRustType` rather than
/// `Item::Record`, so `oo_casting` must skip them instead of failing binding generation for the
/// derived struct.
#[gtest]
fn test_oo_casting_skips_existing_rust_type_base() -> Result<()> {
    let proto = ir_testing::ir_proto_from_cc_dependency(
        test_platform(),
        r#"
        struct [[clang::annotate("crubit_internal_rust_type", "::my_crate::MyTrait")]] MyTrait {};
        struct DerivedFromTrait : public MyTrait {};
        "#,
        "// empty header",
        Some("oo_casting"),
        /* kythe_annotations= */ false,
        /* carcinize= */ false,
    )?;
    let ir = make_test_ir_dependency(&proto, Some("oo_casting"))?;
    let rs_api = generate_bindings_tokens_for_test(ir)?.rs_api;
    assert_rs_matches!(rs_api, quote! { pub struct DerivedFromTrait });
    assert_rs_not_matches!(rs_api, quote! { oops::Inherits<...> for crate::DerivedFromTrait });
    Ok(())
}

/// TODO(b/599419760): Support `oops::Inherits` for `UniformReprTemplateType` base classes (such
/// as `std::optional`).
///
/// Upcasting to `!Unpin` handwritten Rust types such as `cc_std::std::optional<NonUnpin>` is
/// currently blocked conservatively because, unlike generated `#[recursively_pinned]` structs,
/// they can be constructed by value in safe Rust (`optional::nullopt()`), so emitting
/// `oops::InheritsPinned` for them would allow `Pin::set` to overwrite derived-class fields
/// placed in tail padding.
#[gtest]
fn test_oo_casting_blocks_std_optional_base() -> Result<()> {
    let proto = ir_testing::ir_proto_from_cc_dependency(
        test_platform(),
        r#"
        namespace std {
        template <typename T>
        class optional {
          T val;
          bool engaged;
        };
        }  // namespace std
        struct NonUnpin {
          int x;
          ~NonUnpin() {}
        };
        using OptAlias = std::optional<NonUnpin>;
        struct DerivedFromOpt : public OptAlias {
          bool flag = true;
          ~DerivedFromOpt() {}
        };
        "#,
        "// empty header",
        Some("oo_casting"),
        /* kythe_annotations= */ false,
        /* carcinize= */ false,
    )?;
    let ir = make_test_ir_dependency(&proto, Some("oo_casting"))?;
    let rs_api = generate_bindings_tokens_for_test(ir)?.rs_api;
    assert_rs_matches!(rs_api, quote! { pub struct DerivedFromOpt });
    assert_rs_not_matches!(rs_api, quote! { oops::Inherits<...> for crate::DerivedFromOpt });
    assert_rs_not_matches!(rs_api, quote! { oops::InheritsPinned<...> for crate::DerivedFromOpt });
    let formatted = rs_tokens_to_formatted_string_for_tests(rs_api)?;
    expect_that!(
        formatted,
        contains_substring(
            "'DerivedFromOpt' cannot be upcasted to 'std::optional<struct NonUnpin>' because \
             'std::optional<struct NonUnpin>' is bound as a handwritten Rust type (b/599419760)."
        )
    );
    Ok(())
}

/// A `preferred_name` template specialization owned by another target (such as `std::string_view`)
/// does not emit C++ thunks in the current crate, so `oo_casting` must skip forwarding its methods
/// onto a local derived struct.
#[gtest]
fn test_oo_casting_skips_forwarding_from_alien_preferred_name_base() -> Result<()> {
    let proto = ir_testing::ir_proto_from_cc_dependency(
        test_platform(),
        r#"
        void Use(std::string_view);
        struct Derived : public std::string_view {};
        "#,
        r#"
        #pragma clang lifetime_elision
        namespace std {
        template <typename T>
        struct char_traits {};
        template <typename T, typename Traits = char_traits<T>>
        struct basic_string_view;
        using string_view = basic_string_view<char>;
        template <typename T, typename Traits>
        struct [[clang::preferred_name(string_view)]] basic_string_view {
          int Public() const { return 2; }
        };
        }  // namespace std
        "#,
        Some("oo_casting"),
        /* kythe_annotations= */ false,
        /* carcinize= */ false,
    )?;
    let ir = make_test_ir_dependency(&proto, Some("oo_casting"))?;
    expect_true!(ir.functions().any(|f| *f.rs_name() == "Public"));
    let rs_api = generate_bindings_tokens_for_test(ir)?.rs_api;
    assert_rs_matches!(rs_api, quote! { pub struct Derived });
    assert_rs_matches!(rs_api, quote! { unsafe impl oops::Inherits<...> for crate::Derived });
    assert_rs_not_matches!(rs_api, quote! { fn Public });
    Ok(())
}

/// `absl::flat_hash_map<K, V>` has `customize_methods: Some(_)`, which suppresses raw C++ inherent
/// methods in favor of handwritten Rust methods, so `oo_casting` must still allow upcasting
/// (`oops::Inherits`) while skipping raw C++ method forwarding (`Public`) whose methods/thunks
/// are not emitted.
#[gtest]
fn test_oo_casting_skips_customize_methods_base() -> Result<()> {
    let proto = ir_testing::ir_proto_from_cc_dependency(
        test_platform(),
        r#"
        namespace absl {
        template <typename K, typename V>
        struct flat_hash_map {
          int Public() const { return 1; }
        };
        }  // namespace absl
        using MapAlias = absl::flat_hash_map<int, int>;
        struct DerivedFromMap : public MapAlias {};
        "#,
        "// empty header",
        Some("oo_casting"),
        /* kythe_annotations= */ false,
        /* carcinize= */ false,
    )?;
    let ir = make_test_ir_dependency(&proto, Some("oo_casting"))?;
    expect_true!(ir.functions().any(|f| *f.rs_name() == "Public"));
    let rs_api = generate_bindings_tokens_for_test(ir)?.rs_api;
    assert_rs_matches!(rs_api, quote! { pub struct DerivedFromMap });
    assert_rs_matches!(
        rs_api,
        quote! { unsafe impl oops::Inherits<...> for crate::DerivedFromMap }
    );
    assert_rs_not_matches!(rs_api, quote! { fn Public });
    Ok(())
}

/// Bridged base classes are not represented as C++ structs in Rust, so `oo_casting` must not
/// generate `oops::Inherits` for them and must emit an explanatory upcast comment instead.
#[gtest]
fn test_oo_casting_blocks_bridged_base() -> Result<()> {
    let proto = ir_testing::ir_proto_from_cc_dependency(
        test_platform(),
        r#"
        struct
            [[clang::annotate("crubit_bridge_rust_name", "MyBridgedBase")]]
            [[clang::annotate("crubit_bridge_abi_rust", "MyAbi")]]
            [[clang::annotate("crubit_bridge_abi_cpp", "MyCppAbi")]]
            BridgedBase {};
        struct DerivedFromBridge : public BridgedBase {};
        "#,
        "// empty header",
        Some("oo_casting"),
        /* kythe_annotations= */ false,
        /* carcinize= */ false,
    )?;
    let ir = make_test_ir_dependency(&proto, Some("oo_casting"))?;
    let rs_api = generate_bindings_tokens_for_test(ir)?.rs_api;
    assert_rs_matches!(rs_api, quote! { pub struct DerivedFromBridge });
    assert_rs_not_matches!(rs_api, quote! { oops::Inherits<...> for crate::DerivedFromBridge });
    let formatted = rs_tokens_to_formatted_string_for_tests(rs_api)?;
    expect_that!(
        formatted,
        contains_substring(
            "'DerivedFromBridge' cannot be upcasted to 'BridgedBase' because 'BridgedBase' is a \
             bridged type."
        )
    );
    Ok(())
}

/// Regression tests for b/600186948: base class methods hidden by a member in a
/// derived or intermediate class must not be forwarded onto the derived struct,
/// even when the hiding member has no bindings.
#[gtest]
fn test_oo_casting_hidden_by_template_specialization() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"
        struct Base {
          static int Value() { return 1; }
          static int Unhidden() { return 10; }
        };
        template <typename T>
        struct Derived : public Base {
          static int Value() { return 2; }
        };
        using DerivedInt = Derived<int>;

        template <typename T>
        struct Middle : public Base {
          static int Value() { return 3; }
        };
        struct Leaf : public Middle<int> {};
        "#,
    )?
    .rs_api;
    assert_rs_matches!(
        rs_api,
        quote! { impl DerivedInt { ... pub fn Unhidden() -> ::ffi_11::c_int ... } }
    );
    assert_rs_not_matches!(rs_api, quote! { impl DerivedInt { ... fn Value ... } });
    assert_rs_matches!(
        rs_api,
        quote! { impl Leaf { ... pub fn Unhidden() -> ::ffi_11::c_int ... } }
    );
    assert_rs_not_matches!(rs_api, quote! { impl Leaf { ... fn Value ... } });
    Ok(())
}

#[gtest]
fn test_oo_casting_hidden_by_unimported_derived_member() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"
        struct Base {
          static int FromTemplate() { return 1; }
          static int FromPrivate() { return 1; }
          static int FromDeleted() { return 1; }
          static int FromField() { return 1; }
          static int FromStaticMember() { return 1; }
          static int FromEnumerator() { return 1; }
          static int FromNestedType() { return 1; }
          static int FromPrivateUsing() { return 1; }
          static int Unhidden() { return 10; }
        };
        struct Derived : public Base {
          template <typename T>
          static int FromTemplate(T) { return 2; }
          static int FromDeleted() = delete;
          int FromField;
          static constexpr int FromStaticMember = 2;
          enum { FromEnumerator = 2 };
          struct FromNestedType {};
         private:
          static int FromPrivate() { return 2; }
          using Base::FromPrivateUsing;
        };
        "#,
    )?
    .rs_api;
    assert_rs_matches!(
        rs_api,
        quote! { impl Derived { ... pub fn Unhidden() -> ::ffi_11::c_int ... } }
    );
    assert_rs_not_matches!(rs_api, quote! { impl Derived { ... fn FromTemplate ... } });
    assert_rs_not_matches!(rs_api, quote! { impl Derived { ... fn FromPrivate ... } });
    assert_rs_not_matches!(rs_api, quote! { impl Derived { ... fn FromDeleted ... } });
    assert_rs_not_matches!(rs_api, quote! { impl Derived { ... fn FromField ... } });
    assert_rs_not_matches!(rs_api, quote! { impl Derived { ... fn FromStaticMember ... } });
    assert_rs_not_matches!(rs_api, quote! { impl Derived { ... fn FromEnumerator ... } });
    assert_rs_not_matches!(rs_api, quote! { impl Derived { ... fn FromNestedType ... } });
    assert_rs_not_matches!(rs_api, quote! { impl Derived { ... fn FromPrivateUsing ... } });
    Ok(())
}

#[gtest]
fn test_oo_casting_hidden_by_non_upcastable_middle() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"
        struct CopyBase {
          static int Value() { return 1; }
          static int Unhidden() { return 10; }
        };
        struct BlockedMiddle : public CopyBase {
          static int Value() { return 2; }
         protected:
          ~BlockedMiddle() = default;
        };
        struct BlockedLeaf : public BlockedMiddle {};
        "#,
    )?
    .rs_api;
    assert_rs_matches!(
        rs_api,
        quote! { impl BlockedLeaf { ... pub fn Unhidden() -> ::ffi_11::c_int ... } }
    );
    assert_rs_not_matches!(rs_api, quote! { impl BlockedLeaf { ... fn Value ... } });
    Ok(())
}

#[gtest]
fn test_oo_casting_inherits_middle_method_hiding_base() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"
        struct Base {
          static int Value() { return 1; }
        };
        struct Middle : public Base {
          static bool Value() { return true; }
        };
        struct Leaf : public Middle {};
        "#,
    )?
    .rs_api;
    assert_rs_matches!(
        rs_api,
        quote! {
            impl Leaf {
                ...
                pub fn Value() -> bool {
                    unsafe { self::leaf::Value() }
                }
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_oo_casting_diamond_hiding_and_ambiguity() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"
        struct A {
          int Value() const { return 1; }
        };
        struct NonVirtualB : public A {
          bool Value() const { return true; }
        };
        struct NonVirtualC : public A {};
        struct NonVirtualD : public NonVirtualB, public NonVirtualC {};

        struct VirtualB : public virtual A {
          bool Value() const { return true; }
        };
        struct VirtualC : public virtual A {};
        struct VirtualD : public VirtualB, public VirtualC {};
        "#,
    )?
    .rs_api;
    // In non-virtual diamond, `NonVirtualB::Value` and `NonVirtualC`'s `A::Value` are ambiguous.
    assert_rs_not_matches!(rs_api, quote! { impl NonVirtualD { ... fn Value ... } });
    assert_rs_not_matches!(rs_api, quote! { pub mod non_virtual_d { ... fn Value ... } });
    // In virtual diamond, `VirtualB::Value` dominates `A::Value`.
    assert_rs_matches!(
        rs_api,
        quote! {
            pub mod virtual_d {
                ...
                pub unsafe fn Value(__this: *const crate::VirtualB) -> bool {
                    unsafe { crate::detail::...(__this) }
                }
            }
        }
    );
    Ok(())
}

#[gtest]
fn test_oo_casting_hidden_base_call_method_does_not_collide_with_operator_call() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"
        struct Base {
          static int call() { return 1; }
        };
        struct Derived : public Base {
          int operator()() const { return 2; }
         private:
          static int call() { return 3; }
        };
        "#,
    )?
    .rs_api;
    // `Base::call` is hidden by `Derived::call`, so `Derived::operator()` binds as `call`
    // rather than being disambiguated to `call_`.
    assert_rs_matches!(
        rs_api,
        quote! {
            impl Derived {
                ...
                pub unsafe fn call(__this: *const Self) -> ::ffi_11::c_int ...
            }
        }
    );
    assert_rs_not_matches!(rs_api, quote! { fn call_ });
    Ok(())
}

#[gtest]
fn test_oo_casting_inherits_methods_named_by_using_declarations() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"
        struct Base {
          int Value() const { return 1; }
        };
        struct Derived : public Base {
          using Base::Value;
        };
        struct Leaf : public Derived {};

        struct Other {
          bool Value() const { return true; }
        };
        struct DerivedFromTwo : public Base, public Other {
          using Other::Value;
        };
        "#,
    )?
    .rs_api;
    assert_rs_matches!(
        rs_api,
        quote! { impl Derived { ... fn Value(__this: *const Self) -> ::ffi_11::c_int ... } }
    );
    assert_rs_matches!(
        rs_api,
        quote! { impl Leaf { ... fn Value(__this: *const Self) -> ::ffi_11::c_int ... } }
    );
    assert_rs_matches!(
        rs_api,
        quote! { impl DerivedFromTwo { ... fn Value(__this: *const Self) -> bool ... } }
    );
    Ok(())
}

/// Looking up `Base::operator int` in `Derived` would instantiate `Fail<int>`, and then fail for
/// the whole target.
#[gtest]
fn test_oo_casting_does_not_look_up_conversion_functions() -> Result<()> {
    let rs_api = generate_bindings_tokens_from_cc(
        r#"
        template <typename T>
        struct Fail {
          static_assert(sizeof(T) == 0);
          using Type = int;
        };
        struct Base {
          operator int() const { return 1; }
          static int Value() { return 1; }
        };
        struct Derived : public Base {
          template <typename T, typename U = typename Fail<T>::Type>
          operator T() const;
        };
        "#,
    )?
    .rs_api;
    assert_rs_matches!(rs_api, quote! { impl Derived { ... pub fn Value ... } });
    Ok(())
}

/// A templated `CRUBIT_INTERNAL_RUST_TYPE` base (for example, `absl::StatusOr<T>`) is imported
/// as `Item::ExistingRustType` rather than `Item::Record` when instantiated via
/// `oo_casting_crtp_or_other_template`. Upcast generation must skip it instead of failing
/// bindings for the derived struct.
#[gtest]
fn test_oo_casting_skips_existing_rust_type_template_base() -> Result<()> {
    let BindingsTokens { rs_api, .. } = generate_bindings_tokens_from_cc_with_features(
        r#"
        template <typename T>
        struct [[clang::annotate("crubit_internal_rust_type", "::my_crate::MyRustType")]] RustBase {};
        struct DerivedFromExisting : public RustBase<int> {};
        "#,
        "oo_casting,oo_casting_crtp_or_other_template",
    )?;
    assert_rs_matches!(rs_api, quote! { pub struct DerivedFromExisting });
    assert_rs_not_matches!(rs_api, quote! { oops::Inherits<...> for crate::DerivedFromExisting });
    Ok(())
}

/// Bridged records, special-cased template records (such as `std::atomic<int>`), and alien
/// records (such as `std::string_view` owned by a dependency target) do not emit upcasts or
/// forwarded methods in the current crate, so their public template bases must not be imported
/// into the IR.
#[gtest]
fn test_oo_casting_does_not_import_template_base_for_special_or_alien_records() -> Result<()> {
    let proto = ir_testing::ir_proto_from_cc_dependency(
        test_platform(),
        r#"
        template <typename T>
        struct BridgeBase {
          int FromBridgeBase() const { return 2; }
        };
        struct [[clang::annotate("crubit_bridge_rust_name", "RustBridge")]]
        [[clang::annotate("crubit_bridge_abi_rust", "RustBridgeAbi")]]
        [[clang::annotate("crubit_bridge_abi_cpp", "CppBridgeAbi")]]
        BridgedDerived : public BridgeBase<int> {};
        void UseAlien(std::string_view a);

        namespace std {
        template <typename T>
        struct __atomic_base {
          int InternalBase() const { return 3; }
        };
        template <typename T>
        struct atomic : public __atomic_base<T> {};
        }  // namespace std
        void UseAtomic(std::atomic<int>* a);
        "#,
        r#"
        template <typename T>
        struct AlienBase {
          int FromAlienBase() const { return 1; }
        };
        namespace std {
        template <typename T>
        struct char_traits {};
        template <typename T, typename Traits = char_traits<T>>
        struct basic_string_view;
        using string_view = basic_string_view<char>;
        template <typename T, typename Traits>
        struct [[clang::preferred_name(string_view)]] basic_string_view
            : public AlienBase<T> {};
        }  // namespace std
        "#,
        Some("experimental,oo_casting,oo_casting_crtp_or_other_template"),
        /* kythe_annotations= */ false,
        /* carcinize= */ false,
    )?;
    let ir = make_test_ir_dependency(
        &proto,
        Some("experimental,oo_casting,oo_casting_crtp_or_other_template"),
    )?;
    let cc_names: Vec<_> = ir.records().map(|r| r.cc_name().as_str()).collect();
    expect_true!(
        cc_names.iter().any(|name| name.contains("BridgedDerived")),
        "Expected BridgedDerived in IR records, got: {cc_names:?}"
    );
    expect_true!(
        cc_names.iter().any(|name| name.contains("string_view")),
        "Expected string_view in IR records, got: {cc_names:?}"
    );
    expect_true!(
        cc_names.iter().any(|name| name.contains("atomic<")),
        "Expected atomic<int> in IR records, got: {cc_names:?}"
    );
    expect_false!(
        cc_names.iter().any(|name| name.contains("BridgeBase")),
        "Unexpected BridgeBase imported into IR: {cc_names:?}"
    );
    expect_false!(
        cc_names.iter().any(|name| name.contains("AlienBase")),
        "Unexpected AlienBase imported into IR: {cc_names:?}"
    );
    expect_false!(
        cc_names.iter().any(|name| name.contains("__atomic_base")),
        "Unexpected __atomic_base imported into IR: {cc_names:?}"
    );
    Ok(())
}

/// A bridged derived record doesn't inherit methods. So it must not make Crubit import the methods
/// of its template base, even if that base is imported for another reason (here: `UseBridgeBase`).
#[gtest]
fn test_oo_casting_bridged_derived_does_not_instantiate_used_template_base_methods() -> Result<()> {
    let BindingsTokens { rs_api, .. } = generate_bindings_tokens_from_cc_with_features(
        r#"
        template <typename T>
        struct UsedBridgeBase {
          int UsedBridgeBaseMethod() const { return 7; }
        };
        void UseBridgeBase(UsedBridgeBase<int>*);

        struct [[clang::annotate("crubit_bridge_rust_name", "RustBridge")]]
        [[clang::annotate("crubit_bridge_abi_rust", "RustBridgeAbi")]]
        [[clang::annotate("crubit_bridge_abi_cpp", "CppBridgeAbi")]]
        BridgedDerived : public UsedBridgeBase<int> {};
        "#,
        "experimental,oo_casting,oo_casting_crtp_or_other_template",
    )?;
    assert_rs_matches!(rs_api, quote! { pub struct __CcTemplateInst14UsedBridgeBaseIiE });
    assert_rs_not_matches!(rs_api, quote! { UsedBridgeBaseMethod });
    Ok(())
}

/// Like `test_oo_casting_bridged_derived_does_not_instantiate_used_template_base_methods`, but
/// `AlienDerived` has no struct in the current crate, because it belongs to another target. The
/// alias makes Crubit import the base class before `AlienDerived`.
#[gtest]
fn test_oo_casting_alien_derived_does_not_instantiate_used_template_base_methods() -> Result<()> {
    let features = Some("oo_casting,oo_casting_crtp_or_other_template");
    let proto = ir_testing::ir_proto_from_cc_dependency(
        test_platform(),
        "void UseAlienBase(UsedAlienBase<int>*);",
        r#"
        template <typename T>
        struct UsedAlienBase {
          int UsedAlienBaseMethod() const { return 7; }
        };
        using UsedAlienBaseInt = UsedAlienBase<int>;
        struct AlienDerived : public UsedAlienBase<int> {};
        "#,
        features,
        /* kythe_annotations= */ false,
        /* carcinize= */ false,
    )?;
    let ir = make_test_ir_dependency(&proto, features)?;
    let BindingsTokens { rs_api, .. } = generate_bindings_tokens_for_test(ir)?;
    assert_rs_matches!(rs_api, quote! { pub struct __CcTemplateInst13UsedAlienBaseIiE });
    assert_rs_not_matches!(rs_api, quote! { UsedAlienBaseMethod });
    Ok(())
}
