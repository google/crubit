// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use core::cmp::Ordering;
use googletest::prelude::*;
use primitive_lhs_comparisons::{BothSides, DoubleOnLeft, IntOnLeft, SeveralOnLeft};

#[gtest]
fn test_int_on_left() {
    let one = IntOnLeft { i: 1 };

    expect_true!(1 == one);
    expect_false!(2 == one);
    expect_true!(2 != one);
    expect_eq!(0_i32.partial_cmp(&one), Some(Ordering::Less));
    expect_eq!(1_i32.partial_cmp(&one), Some(Ordering::Equal));
    expect_eq!(2_i32.partial_cmp(&one), Some(Ordering::Greater));
    expect_true!(0 < one);
    expect_true!(1 >= one);

    // Nothing is implemented with `IntOnLeft` on the left-hand side.
    static_assertions::assert_not_impl_any!(
        IntOnLeft: PartialEq,
        PartialEq<ffi_11::c_int>,
        PartialOrd<ffi_11::c_int>
    );
}

#[gtest]
fn test_double_on_left() {
    let one = DoubleOnLeft { d: 1.0 };

    expect_true!(1.0 == one);
    expect_false!(1.5 == one);
    expect_true!(1.5 != one);
    expect_false!(1.0 != one);

    static_assertions::assert_not_impl_any!(DoubleOnLeft: PartialEq, PartialEq<f64>);
}

#[gtest]
fn test_several_on_left() {
    let one = SeveralOnLeft { i: 1 };

    expect_true!(1 == one);
    expect_false!(2 == one);
    expect_true!(1.0 == one);
    expect_false!(1.5 == one);
    expect_true!(ffi_11::new_c_char(1) == one);
    expect_false!(ffi_11::new_c_char(b'a') == one);
    expect_eq!(0_i32.partial_cmp(&one), Some(Ordering::Less));
    expect_eq!(2_i32.partial_cmp(&one), Some(Ordering::Greater));
    expect_eq!(0.5_f64.partial_cmp(&one), Some(Ordering::Less));
    expect_eq!(1.0_f64.partial_cmp(&one), Some(Ordering::Equal));
    expect_eq!(f64::NAN.partial_cmp(&one), None);
    expect_true!(1.5 > one);

    // Nothing is implemented with `SeveralOnLeft` on the left-hand side.
    static_assertions::assert_not_impl_any!(
        SeveralOnLeft: PartialEq,
        PartialEq<ffi_11::c_int>,
        PartialEq<f64>,
        PartialOrd<ffi_11::c_int>,
        PartialOrd<f64>
    );
}

#[gtest]
fn test_both_sides() {
    let one = BothSides { i: 1 };

    // `BothSides` on the left-hand side calls the members.
    expect_true!(one == 1);
    expect_false!(one == 2);
    expect_eq!(one.partial_cmp(&1), Some(Ordering::Equal));
    expect_eq!(one.partial_cmp(&2), Some(Ordering::Less));
    expect_true!(one < 2);

    // `int` on the left-hand side calls the free functions, which are off by one.
    expect_true!(2 == one);
    expect_false!(1 == one);
    expect_eq!(2_i32.partial_cmp(&one), Some(Ordering::Equal));
    expect_eq!(1_i32.partial_cmp(&one), Some(Ordering::Less));
    expect_true!(1 < one);
}
