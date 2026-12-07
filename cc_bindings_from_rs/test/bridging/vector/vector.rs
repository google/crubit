// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use cc_std::std::vector;
use core::pin::Pin;
use test_helpers::vector_test::Target;

pub fn roundtrip_vector(val: vector<Target>) -> vector<Target> {
    val
}

pub fn create_vector(size: i32) -> vector<Target> {
    test_helpers::vector_test::create_vector(size)
}

pub fn get_destructor_count() -> i32 {
    Target::get_destructor_count()
}

pub fn reset_destructor_count() {
    Target::reset_destructor_count();
}

pub fn consume_vector(_val: vector<Target>) {}

pub type BoolAlias = bool;
pub type BoolVectorAlias = vector<bool>;
pub type VectorAlias<T> = vector<T>;

/// Methods and fields using `vector<bool>` must not receive C++ bindings because
/// C++'s `std::vector<bool>` specialization is not layout-compatible with
/// `cc_std::std::vector<bool>`.
pub struct BoolVectorApi {
    pub bool_vec: vector<bool>,
    pub int_vec: vector<i32>,
}

impl BoolVectorApi {
    pub fn return_bool_vector() -> vector<bool> {
        vector::from(vec![true, false, true])
    }

    pub fn accept_bool_vector(_val: vector<bool>) {}

    pub fn accept_bool_vector_ref(_val: &vector<bool>) {}

    pub fn accept_bool_vector_mut_ref(_val: &mut vector<bool>) {}

    pub fn accept_bool_vector_pin_ref(_val: Pin<&vector<bool>>) {}

    pub fn accept_bool_vector_pin_mut(_val: Pin<&mut vector<bool>>) {}

    pub fn accept_bool_vector_alias(_val: BoolVectorAlias) {}

    pub fn accept_bool_alias_vector(_val: vector<BoolAlias>) {}

    pub fn accept_vector_alias_of_bool(_val: VectorAlias<bool>) {}

    pub fn return_int_vector() -> vector<i32> {
        vector::from(vec![1, 2, 3])
    }
}
