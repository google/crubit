// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use googletest::prelude::*;
use operators::{
    AllRelationalOperators, IntEqWithBoolRelational, ManyOperators, OnlyGe, OnlyGt, OnlyLe,
    OperandAlias, OperandByRef, OperandByRefAndValue, OperandByValue, OperandByValueAndRef,
    OperandByValueWithDestructor, OperandForFreeFunc, OperandForOutOfLineDefinition,
    OperandForeign, TestStruct1, TestStruct2,
};
use static_assertions::{assert_impl_all, assert_not_impl_any};

#[gtest]
fn test_eq_member_func_same_operands() {
    let s1 = TestStruct2 { i: 1005 };
    let s2 = TestStruct2 { i: 2005 };
    let s3 = TestStruct2 { i: 3000 };
    expect_true!(s1 == s2);
    expect_true!(s1 != s3);
}

#[gtest]
fn test_eq_member_func_different_operands() {
    let s1 = TestStruct2 { i: 1005 };
    let s2 = TestStruct1 { i: 2005 };
    let s3 = TestStruct1 { i: 3000 };
    expect_true!(s1 == s2);
    expect_true!(s1 != s3);

    // The relation is not necessarily symmetrical:
    assert_impl_all!(TestStruct2: PartialEq<TestStruct1>);
    assert_not_impl_any!(TestStruct1: PartialEq<TestStruct2>);
}
#[gtest]
fn test_lt_member_func_same_operands() {
    let s1 = TestStruct2 { i: 1001 };
    let s2 = TestStruct2 { i: 2002 };
    let s3 = TestStruct2 { i: 3000 };
    expect_true!(s1 < s2);
    expect_true!(s1 >= s3);
}

#[gtest]
fn test_lt_member_func_different_operands() {
    // PartialOrd is only implemented if the operands of operator< are of the same
    // type.
    assert_not_impl_any!(TestStruct2: PartialOrd<TestStruct1>);
    assert_not_impl_any!(TestStruct1: PartialOrd<TestStruct2>);
}

#[gtest]
fn test_non_operator_method_name() {
    let s2 = TestStruct2 { i: 2005 };
    expect_eq!(2005, s2.operator1());
}

#[gtest]
fn test_eq_out_of_line_definition() {
    let s1 = OperandForOutOfLineDefinition { i: 1005 };
    let s2 = OperandForOutOfLineDefinition { i: 2005 };
    let s3 = OperandForOutOfLineDefinition { i: 3000 };
    expect_true!(s1 == s2);
    expect_true!(s1 != s3);
}

#[gtest]
fn test_eq_free_func() {
    let s1 = OperandForFreeFunc { i: 1005 };
    let s2 = OperandForFreeFunc { i: 2005 };
    expect_true!(s1 == s2);
}

#[gtest]
fn test_eq_by_ref() {
    let s1 = OperandByRef { i: 1005 };
    let s2 = OperandByRef { i: 2005 };
    expect_true!(s1 == s2);
}

#[gtest]
fn test_eq_by_value() {
    let s1 = OperandByValue { i: 1005 };
    let s2 = OperandByValue { i: 2005 };
    expect_true!(s1 == s2);
}

#[gtest]
fn test_eq_by_ref_and_value() {
    let s1 = OperandByRefAndValue { i: 1005 };
    let s2 = OperandByRefAndValue { i: 2005 };
    expect_true!(s1 == s2);
}

#[gtest]
fn test_eq_by_value_and_ref() {
    let s1 = OperandByValueAndRef { i: 1005 };
    let s2 = OperandByValueAndRef { i: 2005 };
    expect_true!(s1 == s2);
}

#[gtest]
fn test_eq_free_func_different_namespace() {
    // We probably should try to mimic "argument-dependent lookup" (ADL) and
    // only generate bindings for PartialEq if `operator==` free function is
    // defined in the same namespace as the lhs. See also
    // https://en.cppreference.com/w/cpp/language/adl

    // TODO(b/200066396): This test passed for the wrong reasons; we
    // *generate* bindings for PartialEq when the `operator==` free
    // function is defined in a different namespace. They currently don't
    // compile.

    // assert_not_impl_any!(OperandForFreeFuncInDifferentNamespace:
    // PartialEq);
}

#[gtest]
fn test_lt_out_of_line_definition() {
    let s1 = OperandForOutOfLineDefinition { i: 1001 };
    let s2 = OperandForOutOfLineDefinition { i: 2002 };
    let s3 = OperandForOutOfLineDefinition { i: 3000 };
    expect_true!(s1 < s2);
    expect_true!(s1 >= s3);
}

#[gtest]
fn test_lt_free_func() {
    let s1 = OperandForFreeFunc { i: 1001 };
    let s2 = OperandForFreeFunc { i: 2002 };
    expect_true!(s1 < s2);
}

#[gtest]
fn test_lt_by_ref() {
    let s1 = OperandByRef { i: 1001 };
    let s2 = OperandByRef { i: 2002 };
    expect_true!(s1 < s2);
}

#[gtest]
fn test_lt_by_value() {
    let s1 = OperandByValue { i: 1001 };
    let s2 = OperandByValue { i: 2002 };
    expect_true!(s1 < s2);
}

#[gtest]
fn test_lt_by_ref_and_value() {
    let s1 = OperandByRefAndValue { i: 1001 };
    let s2 = OperandByRefAndValue { i: 2002 };
    expect_true!(s1 < s2);
}

#[gtest]
fn test_lt_by_value_and_ref() {
    let s1 = OperandByValueAndRef { i: 1001 };
    let s2 = OperandByValueAndRef { i: 2002 };
    expect_true!(s1 < s2);
}

#[gtest]
fn test_many_operators_neg() {
    let s = ManyOperators { i: 7 };
    expect_eq!(-7, (-&s).i);
}

#[gtest]
fn test_many_operators_not() {
    let s = ManyOperators { i: 7 };
    expect_eq!(0, (!&s).i);
}

#[gtest]
fn test_many_operators_add() {
    let s1 = ManyOperators { i: 7 };
    let s2 = ManyOperators { i: 3 };
    expect_eq!(10, (&s1 + s2).i);
}

#[gtest]
fn test_many_operators_sub() {
    let s1 = ManyOperators { i: 7 };
    let s2 = ManyOperators { i: 3 };
    expect_eq!(4, (&s1 - s2).i);
}

#[gtest]
fn test_many_operators_mul() {
    let s1 = ManyOperators { i: 7 };
    let s2 = ManyOperators { i: 3 };
    expect_eq!(21, (&s1 * s2).i);
}

#[gtest]
fn test_many_operators_div() {
    let s1 = ManyOperators { i: 7 };
    let s2 = ManyOperators { i: 3 };
    expect_eq!(2, (&s1 / s2).i);
}

#[gtest]
fn test_many_operators_rem() {
    let s1 = ManyOperators { i: 7 };
    let s2 = ManyOperators { i: 3 };
    expect_eq!(1, (&s1 % s2).i);
}

#[gtest]
fn test_many_operators_bit_and() {
    let s1 = ManyOperators { i: 7 };
    let s2 = ManyOperators { i: 3 };
    expect_eq!(3, (&s1 & s2).i);
}

#[gtest]
fn test_many_operators_bit_or() {
    let s1 = ManyOperators { i: 7 };
    let s2 = ManyOperators { i: 3 };
    expect_eq!(7, (&s1 | s2).i);
}

#[gtest]
fn test_many_operators_bit_xor() {
    let s1 = ManyOperators { i: 7 };
    let s2 = ManyOperators { i: 3 };
    expect_eq!(4, (&s1 ^ s2).i);
}

#[gtest]
fn test_many_operators_shl() {
    let s1 = ManyOperators { i: 7 };
    let s2 = ManyOperators { i: 3 };
    expect_eq!(56, (&s1 << s2).i);
}

#[gtest]
fn test_many_operators_shr() {
    let s1 = ManyOperators { i: 7 };
    let s2 = ManyOperators { i: 3 };
    expect_eq!(0, (&s1 >> s2).i);
}

#[gtest]
fn test_many_operators_add_assign() {
    let mut s1 = ManyOperators { i: 7 };
    let s2 = ManyOperators { i: 3 };
    s1 += s2;
    expect_eq!(10, s1.i);
}

#[gtest]
fn test_many_operators_sub_assign() {
    let mut s1 = ManyOperators { i: 7 };
    let s2 = ManyOperators { i: 3 };
    s1 -= s2;
    expect_eq!(4, s1.i);
}

#[gtest]
fn test_many_operators_mul_assign() {
    let mut s1 = ManyOperators { i: 7 };
    let s2 = ManyOperators { i: 3 };
    s1 *= s2;
    expect_eq!(21, s1.i);
}

#[gtest]
fn test_many_operators_div_assign() {
    let mut s1 = ManyOperators { i: 7 };
    let s2 = ManyOperators { i: 3 };
    s1 /= s2;
    expect_eq!(2, s1.i);
}

#[gtest]
fn test_many_operators_rem_assign() {
    let mut s1 = ManyOperators { i: 7 };
    let s2 = ManyOperators { i: 3 };
    s1 %= s2;
    expect_eq!(1, s1.i);
}

#[gtest]
fn test_many_operators_bit_and_assign() {
    let mut s1 = ManyOperators { i: 7 };
    let s2 = ManyOperators { i: 3 };
    s1 &= s2;
    expect_eq!(3, s1.i);
}

#[gtest]
fn test_many_operators_bit_or_assign() {
    let mut s1 = ManyOperators { i: 7 };
    let s2 = ManyOperators { i: 3 };
    s1 |= s2;
    expect_eq!(7, s1.i);
}

#[gtest]
fn test_many_operators_bit_xor_assign() {
    let mut s1 = ManyOperators { i: 7 };
    let s2 = ManyOperators { i: 3 };
    s1 ^= s2;
    expect_eq!(4, s1.i);
}

#[gtest]
fn test_many_operators_shl_assign() {
    let mut s1 = ManyOperators { i: 7 };
    let s2 = ManyOperators { i: 3 };
    s1 <<= s2;
    expect_eq!(56, s1.i);
}

#[gtest]
fn test_many_operators_shr_assign() {
    let mut s1 = ManyOperators { i: 7 };
    let s2 = ManyOperators { i: 3 };
    s1 >>= s2;
    expect_eq!(0, s1.i);
}

#[gtest]
fn test_foreign_eq() {
    let s1 = OperandForeign::default();
    let s2 = foreign_lib::foreign::ForeignType::default();
    expect_true!(s1 == s2);
    expect_true!(s2 == s1);
}

#[gtest]
fn test_alias_eq() {
    let s1 = OperandAlias::default();
    let s2 = foreign_lib::foreign::ForeignType::default();
    expect_true!(s1 == s2);
    expect_true!(s2 == s1);
}

#[gtest]
fn test_all_relational_operators_only_binds_lt() {
    let s1 = AllRelationalOperators { i: 1 };
    let s2 = AllRelationalOperators { i: 2 };
    expect_true!(s1 < s2);
    // These are derived from `partial_cmp` (and therefore from `operator<`), not from the C++
    // `operator>`, `operator<=`, and `operator>=`, which always return `false`.
    expect_true!(s2 > s1);
    expect_true!(s1 <= s2);
    expect_true!(s1 <= s1);
    expect_true!(s2 >= s1);
    expect_true!(s2 >= s2);
    expect_eq!(s1.partial_cmp(&s2), Some(core::cmp::Ordering::Less));
    expect_eq!(s2.partial_cmp(&s1), Some(core::cmp::Ordering::Greater));
    expect_eq!(s1.partial_cmp(&s1), Some(core::cmp::Ordering::Equal));
}

#[gtest]
fn test_only_gt() {
    let s1 = OnlyGt { i: 1 };
    let s2 = OnlyGt { i: 2 };
    expect_true!(s2 > s1);
    expect_true!(s1 < s2);
    expect_true!(s1 <= s2);
    expect_true!(s1 <= s1);
    expect_true!(s2 >= s1);
    expect_false!(s1 > s2);
    expect_eq!(s1.partial_cmp(&s2), Some(core::cmp::Ordering::Less));
    expect_eq!(s2.partial_cmp(&s1), Some(core::cmp::Ordering::Greater));
    expect_eq!(s1.partial_cmp(&s1), Some(core::cmp::Ordering::Equal));
}

#[gtest]
fn test_only_le() {
    let s1 = OnlyLe { i: 1 };
    let s2 = OnlyLe { i: 2 };
    expect_true!(s1 <= s2);
    expect_true!(s1 <= s1);
    expect_true!(s1 < s2);
    expect_true!(s2 > s1);
    expect_true!(s2 >= s1);
    expect_false!(s2 <= s1);
    expect_eq!(s1.partial_cmp(&s2), Some(core::cmp::Ordering::Less));
    expect_eq!(s2.partial_cmp(&s1), Some(core::cmp::Ordering::Greater));
    expect_eq!(s1.partial_cmp(&s1), Some(core::cmp::Ordering::Equal));
}

#[gtest]
fn test_only_ge() {
    let s1 = OnlyGe { i: 1 };
    let s2 = OnlyGe { i: 2 };
    expect_true!(s2 >= s1);
    expect_true!(s2 >= s2);
    expect_true!(s1 < s2);
    expect_true!(s2 > s1);
    expect_true!(s1 <= s2);
    expect_false!(s1 >= s2);
    expect_eq!(s1.partial_cmp(&s2), Some(core::cmp::Ordering::Less));
    expect_eq!(s2.partial_cmp(&s1), Some(core::cmp::Ordering::Greater));
    expect_eq!(s1.partial_cmp(&s1), Some(core::cmp::Ordering::Equal));
}

#[gtest]
fn test_int_eq_with_bool_relational_does_not_implement_partial_ord() {
    assert_not_impl_any!(IntEqWithBoolRelational: PartialEq, PartialOrd);
}

#[gtest]
fn test_eq_by_value_with_destructor() {
    let s1 = OperandByValueWithDestructor::default();
    let s2 = s1.clone();
    // Each operand is cloned in Rust and moved into C++, so each comparison
    // destroys 2 moved-from husks + 2 by-value C++ parameters = 4 objects.
    expect_true!(s1 == s2);
    expect_eq!(s1.dtor_calls(), 4);
    expect_false!(s1 < s2);
    expect_eq!(s1.dtor_calls(), 8);
}
