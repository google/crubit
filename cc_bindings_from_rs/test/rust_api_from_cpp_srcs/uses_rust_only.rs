// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

//! Uses `RustOnly`, a type with no C++ declaration, from the hand-written
//! `srcs` of a `rust_api_from_cpp` dependency. The items that name it get no
//! C++ bindings; the rest of this crate does.

#[derive(Clone, Copy, Default)]
pub struct Local {
    pub value: i32,
}

/// Would be a C++ conversion operator from `Local` to a type C++ cannot name.
impl From<Local> for cc_type::RustOnly {
    fn from(local: Local) -> Self {
        cc_type::RustOnly { value: local.value }
    }
}

/// Would take a parameter of a type C++ cannot name.
pub fn takes_rust_only(rust_only: cc_type::RustOnly) -> i32 {
    rust_only.value
}

/// Gets C++ bindings.
pub fn local_value(local: Local) -> i32 {
    local.value
}
