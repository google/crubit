// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use googletest::{expect_eq, gtest};

#[gtest]
fn test_embedded_cpp() {
    expect_eq!(library_with_embedded_cpp::call_add_two_ints(5, 7), 12);
}

#[gtest]
fn test_get_magic_number() {
    expect_eq!(library_with_embedded_cpp::call_get_magic_number(), 42);
}

#[gtest]
fn test_multiply_ints() {
    expect_eq!(library_with_embedded_cpp::call_multiply_ints(3, 4), 12);
}

#[gtest]
fn test_make_point() {
    expect_eq!(library_with_embedded_cpp::call_make_point(10, 20), (10, 20));
}

#[gtest]
fn test_extracted_function() {
    expect_eq!(library_with_embedded_cpp::call_my_test_function(10), 15);
}

#[gtest]
fn test_static_namespace_method() {
    expect_eq!(library_with_embedded_cpp::call_static_method(), 3);
}

#[gtest]
fn test_char_with_brace() {
    expect_eq!(library_with_embedded_cpp::call_get_char_with_brace(), b'{');
}

#[gtest]
fn test_string_with_brace() {
    expect_eq!(
        library_with_embedded_cpp::call_get_string_with_brace(),
        "String with { and } in it!"
    );
}

#[gtest]
fn test_inline_thunk_sync() {
    expect_eq!(library_with_embedded_cpp::call_get_test_global_val(), 0);
    library_with_embedded_cpp::set_global_val_to_99();
    expect_eq!(library_with_embedded_cpp::call_get_test_global_val(), 99);
}

#[gtest]
fn test_inline_add() {
    expect_eq!(library_with_embedded_cpp::call_inline_add(5, 10), 15);
}

#[gtest]
fn test_inline_string_length() {
    let c_str = std::ffi::CString::new("Hello exhaustive world!").unwrap();
    expect_eq!(library_with_embedded_cpp::call_inline_string_length(&c_str), 23);
}

#[gtest]
fn test_inline_point_sum() {
    expect_eq!(library_with_embedded_cpp::call_inline_point_sum(40, 2), 42);
}

#[gtest]
fn test_inline_max_ptr() {
    let val1 = 100;
    let val2 = 200;
    expect_eq!(library_with_embedded_cpp::call_inline_max_ptr(&val1, &val2), &val2);
}

#[gtest]
fn test_inline_non_pod_transform() {
    expect_eq!(library_with_embedded_cpp::call_inline_non_pod_transform(5), 15);
}

#[gtest]
fn test_inline_non_pod_return_transform() {
    expect_eq!(library_with_embedded_cpp::call_inline_non_pod_return_transform(42), 42);
}
