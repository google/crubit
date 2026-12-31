// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

//! Utilities for generating IR for the `multiplatformat_testing::test_platform` in tests.

use arc_anyhow::Result;
use ir::ir_generated;
use ir_testing::with_full_lifetime_macros;
use multiplatform_testing::test_platform;

pub fn ir_proto_from_cc(header: &str) -> Result<ir_generated::IR> {
    ir_testing::ir_proto_from_cc(test_platform(), header)
}

pub fn ir_proto_from_cc_annotated(header: &str) -> Result<ir_generated::IR> {
    ir_testing::ir_proto_from_cc_annotated(test_platform(), header)
}

pub fn ir_proto_from_cc_dependency(header: &str, dep_header: &str) -> Result<ir_generated::IR> {
    ir_testing::ir_proto_from_cc_dependency(
        test_platform(),
        header,
        dep_header,
        None,
        /* kythe_annotations= */ false,
        /* carcinize= */ false,
    )
}

pub fn ir_proto_from_cc_with_inline_cpp(header: &str) -> Result<ir_generated::IR> {
    ir_testing::ir_proto_from_cc_dependency(
        test_platform(),
        header,
        "// empty header",
        None,
        /* kythe_annotations= */ false,
        /* carcinize= */ true,
    )
}

/// `extra_features` is a comma-separated list of Crubit feature names.
pub fn ir_proto_from_cc_with_features(
    header: &str,
    extra_features: &str,
) -> Result<ir_generated::IR> {
    ir_testing::ir_proto_from_cc_dependency(
        test_platform(),
        header,
        "// empty header",
        Some(extra_features),
        /* kythe_annotations= */ false,
        /* carcinize= */ false,
    )
}

pub fn ir_proto_from_cc_dependency_with_lazy_import(
    header: &str,
    dep_header: &str,
) -> Result<ir_generated::IR> {
    ir_testing::ir_proto_from_cc_dependency_with_lazy_import(
        test_platform(),
        header,
        dep_header,
        None,
    )
}

pub fn ir_proto_from_record_impl_debug_cc(header: &str) -> Result<ir_generated::IR> {
    ir_proto_from_cc_with_features(header, "record_impl_debug")
}

pub fn ir_proto_from_inherited_friend_operators_cc(
    header: &str,
    dep_header: &str,
) -> Result<ir_generated::IR> {
    ir_testing::ir_proto_from_cc_dependency(
        test_platform(),
        header,
        dep_header,
        Some("inherited_friend_operators"),
        /* kythe_annotations= */ false,
        /* carcinize= */ false,
    )
}

pub fn ir_proto_from_assumed_lifetimes_cc(program: &str) -> Result<ir_generated::IR> {
    let mut full_program = with_full_lifetime_macros();
    full_program.push_str(program);
    ir_proto_from_cc_with_features(&full_program, "assume_lifetimes")
}

pub fn ir_proto_from_assumed_lifetimes_cc_dependency(
    header: &str,
    dep_header: &str,
) -> Result<ir_generated::IR> {
    let mut full_program = with_full_lifetime_macros();
    full_program.push_str(header);
    ir_testing::ir_proto_from_cc_dependency(
        test_platform(),
        &full_program,
        dep_header,
        Some("assume_lifetimes"),
        /* kythe_annotations= */ false,
        /* carcinize= */ false,
    )
}
