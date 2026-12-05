// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#[unsafe(no_mangle)]
pub extern "C" fn rust_test_main() -> i32 {
    let square = shapes_rs::Square { side: 3 };
    assert_eq!(square.describe(), "3");
    assert_eq!(square.doubled_plus_other(), 11);
    assert_eq!(shapes_rs::shapes::detail::double_area(square), 18);
    assert_eq!(shapes_rs::shapes::detail::other_value_plus_one(), 6);
    0
}
