// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

extern crate std;

use std::string::String;

impl crate::Square {
    pub fn describe(&self) -> String {
        let mut buffer = itoa::Buffer::new();
        String::from(buffer.format(self.side))
    }

    pub fn doubled_plus_other(&self) -> i32 {
        renamed_helper::double(self.side) + renamed_other::OtherValue()
    }
}

pub fn other_value_plus_one() -> i32 {
    renamed_other::other_value_plus_one()
}
