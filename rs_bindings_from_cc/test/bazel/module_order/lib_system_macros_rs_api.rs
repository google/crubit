// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

// Automatically @generated Rust bindings for the following C++ target:
// //rs_bindings_from_cc/test/bazel/module_order:lib_system_macros

#![rustfmt::skip]
#![feature(custom_inner_attributes)]
#![allow(stable_features)]
#![allow(improper_ctypes)]
#![allow(nonstandard_style)]
#![allow(unused)]
#![allow(deprecated)]
#![allow(unknown_lints, suspicious_runtime_symbol_definitions)]
#![deny(warnings)]
// Defined as 2 in `b_system_macro.h`. Since these are system headers,
// Clang doesn't report the macro as ambiguous.

// When the header is compiled on its own (e.g. by `parse_headers`), it is the
// main file, where the pragma has no effect.

// Defined as 1 in `a_system_macro.h`. Since these are system headers,
// Clang doesn't report the macro as ambiguous.

// When the header is compiled on its own (e.g. by `parse_headers`), it is the
// main file, where the pragma has no effect.

// error: macro `SYSTEM_MACRO_WITH_DIFFERENT_DEFINITIONS` could not be bound
//   the macro has different definitions

// Loads `a_system_macro.h` and `b_system_macro.h` from the precompiled modules
// of `:shared_a` and `:shared_b`, through those of `:a` and `:b`.

// IWYU pragma: keep

// IWYU pragma: keep
