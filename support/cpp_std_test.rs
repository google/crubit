// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use ctor::CtorNew;
use googletest::expect_eq;
use googletest::expect_gt;
use googletest::expect_true;
use googletest::gtest;

#[gtest]
fn test_cpp_std_vector() {
    let mut v = cpp_std::vector::<i32>::new();
    v.push(42);
    expect_eq!(v.len(), 1);
    expect_eq!(v[0], 42);
}

#[gtest]
fn test_cpp_std_string_view() {
    let sv = cpp_std::string_view::from("hello world");
    expect_eq!(sv.as_bytes(), b"hello world");
}

#[gtest]
fn test_cpp_std_unique_ptr_type() {
    // Verify unique_ptr is exposed and has the expected size.
    let size = size_of::<cpp_std::unique_ptr<i32>>();
    expect_gt!(size, 0);
}

#[gtest]
fn test_cpp_std_shared_ptr_deref() {
    let sp = cpp_std::shared_ptr::new(42);
    expect_eq!(*sp, 42);
}

#[gtest]
fn test_cpp_std_string_wrapper() {
    let s = cpp_std::string_wrapper::from("hello string");
    expect_eq!(s.as_slice(), b"hello string");
}

#[gtest]
fn test_cpp_std_string_wrapper_to_string_view() {
    let s = cpp_std::string_wrapper::from("hello string");
    let sv: cpp_std::string_view = (&s).into();
    expect_eq!(sv.as_bytes(), b"hello string");
}

#[gtest]
fn test_cpp_std_string_wrapper_as_string_view() {
    let s = cpp_std::string_wrapper::from("hello string");
    let sv: cpp_std::string_view = s.as_string_view();
    expect_eq!(sv.as_bytes(), b"hello string");
}

#[gtest]
fn test_cpp_std_condition_variable() {
    let mut cv = ctor::emplace!(cpp_std::condition_variable::ctor_new(()));
    cv.as_mut().notify_one();
    cv.as_mut().notify_all();
}

#[gtest]
fn test_cpp_std_condition_variable_any() {
    let mut cv = ctor::emplace!(cpp_std::condition_variable_any::ctor_new(()));
    cv.as_mut().notify_one();
    cv.as_mut().notify_all();
}

#[gtest]
fn test_cpp_std_endian() {
    expect_true!(
        cpp_std::endian::native == cpp_std::endian::little
            || cpp_std::endian::native == cpp_std::endian::big
    );
}

#[gtest]
fn test_cpp_std_source_location() {
    let loc = cpp_std::source_location::default();
    expect_eq!(loc.line(), 0);
    expect_eq!(loc.column(), 0);
}

#[gtest]
fn test_cpp_std_latch() {
    let mut latch = ctor::emplace!(cpp_std::latch::ctor_new(1));
    expect_eq!(latch.try_wait(), false);
    latch.as_mut().count_down(1);
    expect_eq!(latch.try_wait(), true);
}
