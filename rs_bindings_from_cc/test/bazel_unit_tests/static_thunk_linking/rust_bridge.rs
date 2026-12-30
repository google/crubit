// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

pub fn compute(a: i32, b: i32) -> i32 {
    let sum = cpp_lib::AddOutOfLine(a, b);
    let prod = cpp_lib::MultiplyInline(a, b);
    let mapped = cpp_lib::MapIntCallback(Box::new(|x| x + 10), a);
    sum + prod + mapped
}
