// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

/// A type in the hand-written Rust `srcs` of a `rust_api_from_cpp` crate. It
/// has no C++ declaration: the C++ API of that crate is the C++ header it was
/// generated from.
#[derive(Clone, Copy, Default)]
pub struct RustOnly {
    pub value: i32,
}
