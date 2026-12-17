// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use googletest::{expect_true, gtest};
use has_bindings::crubit::has_bindings;
use item_exists::{type_exists, value_exists};
use static_assertions::assert_not_impl_any;

#[gtest]
fn test_void_function_non_extern_c() {
    has_bindings::crubit_void_function_non_extern_c();
}

#[gtest]
fn test_void_function() {
    has_bindings::crubit_void_function();
}

#[gtest]
fn test_non_inline_function() {
    has_bindings::crubit_non_inline_function();
}

#[gtest]
fn test_extern_c_directly_function() {
    has_bindings::crubit_extern_c_directly_function();
}

#[gtest]
fn test_void_ptr_function() {
    let value = 1;
    let ptr = &value as *const _ as *const ffi_11::c_void;
    // Safety: the pointer is valid in both C++ and Rust, and is not dereferenced.
    let result_ptr = unsafe { has_bindings::crubit_void_ptr_identity(ptr) };
    assert_eq!(ptr, result_ptr);
}

#[gtest]
fn test_nullability_annotated_function() {
    let value = 1;
    let ptr = &value as *const _ as *const ffi_11::c_void;
    // Regression test: Check that we produce bindings for a function that has
    // nullability annotations.
    unsafe { has_bindings::crubit_nullability_annotated_function(ptr) };
}

#[gtest]
fn test_parameter_lifetimebound() {
    let mut value = 1;
    let ptr = &mut value as *mut _ as *mut ffi_11::c_void;
    let result_ptr = unsafe { has_bindings::crubit_parameter_lifetimebound(ptr) };
    assert_eq!(ptr, result_ptr);
}

#[gtest]
fn test_user_struct() {
    let mut i: ffi_11::c_int = 123;
    let s = has_bindings::Struct { x: &mut i, y: 123i8.into(), z: 0 as *mut _ };
    let s2 = unsafe { has_bindings::crubit_anystruct(s, &s) };
    assert_eq!(s2.x, &mut i as *mut ffi_11::c_int);

    use std::any::Any;
    assert_eq!(s.x.type_id(), std::any::TypeId::of::<*mut ffi_11::c_int>());
    assert_eq!(s.y.type_id(), std::any::TypeId::of::<ffi_11::c_char>());
    assert_eq!(s.z.type_id(), std::any::TypeId::of::<*mut has_bindings::Struct>());
}

#[gtest]
fn test_nontrivial_struct() {
    let mut i = 0;
    {
        let s = has_bindings::NontrivialStruct { x: &mut i };
        let _s2 = s; // can still treat it like a normal Rust value!
    }
    // and the destructor gets invoked!
    assert_eq!(i, 42);
}

#[gtest]
fn test_user_enum() {
    let _: has_bindings::Enum = has_bindings::Enum::kEnumerator;
    // Can't really assert this due to how value_exists works, sadly.
    // assert!(!item_exists::value_exists!
    // (has_bindings::Enum::kUnkownAttrEnumerator));
}

#[gtest]
fn test_user_union() {
    // as close as one gets to verifying that it's a union. It is indeed a union!
    let _: has_bindings::Union = has_bindings::Union { x: 1 };
    let _: has_bindings::Union = has_bindings::Union { y: 3 };
}

#[gtest]
fn test_alias() {
    assert_eq!(
        std::any::TypeId::of::<has_bindings::Struct>(),
        std::any::TypeId::of::<has_bindings::StructAlias>(),
    )
}

#[gtest]
fn test_crubit_add() {
    assert_eq!(has_bindings::crubit_add(1, 2i8.into()), 3);
}

#[gtest]
fn test_crubit_enum_function() {
    assert_eq!(
        has_bindings::crubit_enum_function(has_bindings::Enum::kEnumerator),
        has_bindings::Enum::kEnumerator
    );
}

#[gtest]
fn test_crubit_union_function() {
    let u = unsafe { has_bindings::crubit_union_function(has_bindings::Union { x: 42 }) };
    assert_eq!(
        // SAFETY: x is initialized, because crubit_union_function is the identity function.
        unsafe { u.x },
        42
    );
}

#[gtest]
fn test_function_pointer() {
    extern "C" fn my_callback(a: *mut ffi_11::c_int) {
        // SAFETY: we're going to pass it a valid pointer to an integer, it's OK!
        unsafe {
            *a = 42;
        }
    }
    let f: has_bindings::Callback = my_callback;
    let mut state = 0;

    // SAFETY: this is the other half of the promise above. `state` is valid, and so
    // this is safe.
    unsafe {
        has_bindings::crubit_invoke_callback(f, &mut state);
    }
    assert_eq!(state, 42);
}

#[gtest]
fn test_nullable_function_pointer() {
    extern "C" fn my_callback(a: *mut ffi_11::c_int) {
        // SAFETY: we're going to pass it a valid pointer to an integer, it's OK!
        unsafe {
            *a = 42;
        }
    }
    let f: has_bindings::NullableCallback = Some(my_callback);
    let mut state = 0;

    // SAFETY: this is the other half of the promise above. `state` is valid, and so
    // this is safe.
    unsafe {
        has_bindings::crubit_invoke_nullable_callback(f, &mut state);
    }
    assert_eq!(state, 42);
}

/// You can use a class that uses inheritance, but to Rust, it looks like
/// private inheritance: the struct is only available as an opaque thunk within
/// the derived class.
#[gtest]
fn test_oop() {
    assert_not_impl_any!(has_bindings::MyDerivedStruct : oops::Inherits<has_bindings::Struct>);
}

#[gtest]
fn test_nontrivial_type() {
    assert!(type_exists!(has_bindings::Nontrivial));
}

#[gtest]
fn test_noreturn_destructor() {
    expect_true!(type_exists!(has_bindings::NoreturnDestructor));
    static_assertions::assert_impl_all!(has_bindings::NoreturnDestructor: Drop);
}

#[gtest]
fn test_cold_and_hot() {
    expect_true!(type_exists!(has_bindings::ColdDestructor));
    static_assertions::assert_impl_all!(has_bindings::ColdDestructor: Drop);
    expect_true!(value_exists!(has_bindings::crubit_cold));
    expect_true!(value_exists!(has_bindings::crubit_hot));
}

#[gtest]
fn test_nontrivial_alias() {
    assert!(type_exists!(has_bindings::NontrivialAlias));
}

#[gtest]
fn test_returns_nontrivial_ptr() {
    assert!(value_exists!(has_bindings::crubit_returns_nontrivial_ptr));
}

#[gtest]
fn test_accepts_nontrivial_ptr() {
    assert!(value_exists!(has_bindings::crubit_accepts_nontrivial_ptr));
}

#[gtest]
fn test_consteval() {
    assert!(value_exists!(has_bindings::consteval_add));
}

#[gtest]
fn test_nodiscard() {
    assert!(value_exists!(has_bindings::crubit_nodiscard));
}

#[gtest]
fn test_deprecated_alias() {
    assert!(type_exists!(has_bindings::DeprecatedAlias));
}

#[gtest]
fn test_deprecated() {
    assert!(value_exists!(has_bindings::crubit_deprecated));
}

#[gtest]
fn test_no_sanitize_cfi() {
    assert!(value_exists!(has_bindings::crubit_no_sanitize_cfi));
}

#[gtest]
fn test_instantiated_template_struct() {
    assert!(type_exists!(has_bindings::InstantiatedTemplatedStruct));
}

#[gtest]
fn test_std_set() {
    assert!(value_exists!(has_bindings::UseSetByReference));
    assert!(value_exists!(has_bindings::UseSetByPointer));
    fn uses_use_set_by_value(s: has_bindings::IntSet) {
        // we can't use value_exists! here because UseSetByValue is generic.
        has_bindings::UseSetByValue(s);
    }
}
