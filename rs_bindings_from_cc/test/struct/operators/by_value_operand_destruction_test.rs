// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use by_value_operand_destruction::{Counted, CountedLessThan};
use core::cmp::Ordering;
use googletest::prelude::*;

// Each type has its own live count, which is only read by a single test, so the tests can run in
// parallel.

#[gtest]
fn test_by_value_operands_are_destroyed_once() {
    let one = Counted::from(1);
    let two = Counted::from(2);
    expect_eq!(Counted::LiveCount(), 2);

    // Records on both sides.
    expect_true!(one == one);
    expect_true!(one != two);
    expect_eq!(one.partial_cmp(&two), Some(Ordering::Less));
    expect_true!(one < two);
    expect_eq!(Counted::LiveCount(), 2);

    // An `int` on the right-hand side.
    expect_true!(one == 1);
    expect_eq!(one.partial_cmp(&2), Some(Ordering::Less));
    expect_eq!(Counted::LiveCount(), 2);

    // An `int` on the left-hand side.
    expect_true!(2 == two);
    expect_eq!(1_i32.partial_cmp(&two), Some(Ordering::Less));
    expect_eq!(Counted::LiveCount(), 2);

    drop(one);
    drop(two);
    expect_eq!(Counted::LiveCount(), 0);
}

#[gtest]
fn test_by_value_operands_of_synthesized_partial_cmp_are_destroyed_once() {
    let three = CountedLessThan::from(3);
    let four = CountedLessThan::from(4);
    expect_eq!(CountedLessThan::LiveCount(), 2);

    // `partial_cmp` is synthesized from `operator<` and `operator==`.
    expect_eq!(three.partial_cmp(&four), Some(Ordering::Less));
    expect_eq!(four.partial_cmp(&three), Some(Ordering::Greater));
    expect_eq!(three.partial_cmp(&three), Some(Ordering::Equal));
    expect_true!(three != four);
    expect_eq!(CountedLessThan::LiveCount(), 2);

    drop(three);
    drop(four);
    expect_eq!(CountedLessThan::LiveCount(), 0);
}
