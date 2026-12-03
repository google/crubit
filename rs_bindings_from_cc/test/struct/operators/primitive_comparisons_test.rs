// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use core::cmp::Ordering;
use googletest::prelude::*;
use primitive_comparisons::{
    EqInt, EqIntByConstRef, EqSeveralPrimitives, LessThanInt, NeInt, SpaceshipDouble, SpaceshipInt,
    SpaceshipIntWithoutEq,
};

#[gtest]
fn test_eq_int() {
    let one = EqInt { i: 1 };

    expect_true!(one == 1);
    expect_false!(one == 2);
    expect_true!(one != 2);
    expect_false!(one != 1);
    // Comparing with an `int` doesn't make `EqInt` comparable with itself.
    static_assertions::assert_not_impl_any!(EqInt: PartialEq);
}

#[gtest]
fn test_eq_int_by_const_ref() {
    let one = EqIntByConstRef { i: 1 };

    expect_true!(one == 1);
    expect_false!(one == 2);
    expect_true!(one != 2);
}

#[gtest]
fn test_ne_int() {
    let one = NeInt { i: 1 };

    expect_true!(one == 1);
    expect_false!(one == 2);
    expect_true!(one != 2);
    expect_false!(one != 1);
}

#[gtest]
fn test_eq_several_primitives() {
    let one = EqSeveralPrimitives { i: 1 };

    expect_true!(one == EqSeveralPrimitives { i: 1 });
    expect_false!(one == EqSeveralPrimitives { i: 2 });
    expect_true!(one == ffi_11::new_c_long(1));
    expect_false!(one == ffi_11::new_c_long(2));
    expect_true!(one == ffi_11::new_c_longlong(1));
    expect_false!(one == ffi_11::new_c_longlong(2));
    expect_true!(one == 1.0);
    expect_false!(one == 1.5);
    expect_true!(one == true);
    expect_false!(EqSeveralPrimitives { i: 0 } == true);
    expect_true!(EqSeveralPrimitives { i: 97 } == ffi_11::new_c_char(b'a'));
    expect_false!(one == ffi_11::new_c_char(b'a'));
}

#[gtest]
fn test_spaceship_int() {
    let one = SpaceshipInt { i: 1 };

    expect_eq!(one.partial_cmp(&2), Some(Ordering::Less));
    expect_eq!(one.partial_cmp(&1), Some(Ordering::Equal));
    expect_eq!(one.partial_cmp(&0), Some(Ordering::Greater));
    expect_true!(one < 2);
    expect_true!(one <= 1);
    expect_true!(one > 0);
    expect_true!(one >= 1);
    expect_true!(one == 1);
    expect_true!(one != 2);

    // `Eq` and `Ord` only describe comparisons with `Self`.
    static_assertions::assert_not_impl_any!(SpaceshipInt: PartialEq, PartialOrd, Eq, Ord);
}

#[gtest]
fn test_spaceship_double() {
    let one = SpaceshipDouble { d: 1.0 };
    let nan = SpaceshipDouble { d: f64::NAN };

    expect_eq!(one.partial_cmp(&2.0), Some(Ordering::Less));
    expect_eq!(one.partial_cmp(&1.0), Some(Ordering::Equal));
    expect_eq!(one.partial_cmp(&0.5), Some(Ordering::Greater));
    expect_eq!(one.partial_cmp(&f64::NAN), None);
    expect_eq!(nan.partial_cmp(&1.0), None);
    expect_true!(one < 1.5);
    expect_false!(one < f64::NAN);
    expect_false!(one >= f64::NAN);
    expect_true!(nan != f64::NAN);
}

#[gtest]
fn test_spaceship_int_without_eq() {
    // `PartialOrd<c_int>` requires `PartialEq<c_int>`, which isn't declared.
    static_assertions::assert_not_impl_any!(
        SpaceshipIntWithoutEq: PartialOrd<ffi_11::c_int>,
        PartialEq<ffi_11::c_int>
    );
}

#[gtest]
fn test_less_than_int() {
    let one = LessThanInt { i: 1 };

    expect_true!(one == 1);
    expect_false!(one == 2);
    // The relational operators don't support a right-hand side of a different type yet.
    static_assertions::assert_not_impl_any!(LessThanInt: PartialOrd<ffi_11::c_int>);
}
