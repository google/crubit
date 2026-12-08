// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

//! Uses `RustOnly` through a re-export, from a crate that does not depend on
//! its `rust_api_from_cpp` crate directly. The items that name it get no C++
//! bindings; the rest of this crate does.

#[derive(Clone, Copy, Default)]
pub struct Reexported {
    pub value: i32,
}

/// Would be a C++ conversion operator from `Reexported` to a type C++ cannot
/// name.
impl From<Reexported> for reexporter::RustOnly {
    fn from(reexported: Reexported) -> Self {
        reexporter::RustOnly { value: reexported.value }
    }
}

/// Would take a parameter of a type C++ cannot name.
pub fn takes_reexported(rust_only: reexporter::RustOnly) -> i32 {
    rust_only.value
}

/// Gets C++ bindings.
pub fn reexported_value(reexported: Reexported) -> i32 {
    reexported.value
}
