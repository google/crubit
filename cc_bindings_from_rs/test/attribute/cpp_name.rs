// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#[crubit_annotate::cpp_name("kTopLevel")]
pub const TOP_LEVEL: i32 = 42;

#[crubit_annotate::cpp_name("Replaced")]
pub struct Original {
    pub x: i32,
}

impl Original {
    #[crubit_annotate::cpp_name("kAssoc")]
    pub const ASSOC: i32 = 7;

    #[crubit_annotate::cpp_name("kDefault")]
    pub const DEFAULT: Self = Self { x: 42 };

    #[crubit_annotate::cpp_name("create")]
    pub fn new() -> Self {
        Self { x: 42 }
    }
}

#[crubit_annotate::cpp_enum(kind = "enum class")]
#[repr(transparent)]
pub struct Color(i32);

impl Color {
    #[crubit_annotate::cpp_name("kRed")]
    pub const RED: Self = Self(1);
}
