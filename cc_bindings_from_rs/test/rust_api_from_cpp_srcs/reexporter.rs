// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

//! Re-exports `RustOnly`, so that a crate that does not depend on its
//! `rust_api_from_cpp` crate can name it.

pub use cc_type::RustOnly;
