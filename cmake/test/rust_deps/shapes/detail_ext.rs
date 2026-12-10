// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

pub fn double_area(square: crate::Square) -> i32 {
    renamed_helper::double(crate::shapes::detail::Area(square))
}
