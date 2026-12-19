// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use googletest::{expect_eq, gtest};
use non_type_template_params::{BigNumericConst, MyMultiplierX100, MyMultiplierX1000};

#[gtest]
fn test_non_type_template_params() {
    expect_eq!(123 * 100, MyMultiplierX100::Multiply(123));
    expect_eq!(123 * 1000, MyMultiplierX1000::Multiply(123));
}

#[gtest]
fn test_big_const() {
    expect_eq!(18446744073709551615, BigNumericConst::GetValue());
}
