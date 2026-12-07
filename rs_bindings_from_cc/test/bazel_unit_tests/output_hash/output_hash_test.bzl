# Part of the Crubit project, under the Apache License v2.0 with LLVM
# Exceptions. See /LICENSE for license information.
# SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

"""Tests that the crate hash of generated bindings does not depend on the output directory."""

load("@bazel_skylib//lib:unittest.bzl", "analysistest", "asserts")
load(
    "//common:crubit_wrapper_macros_oss.bzl",
    "crubit_make_analysis_test",
)
load("//rs_bindings_from_cc/test:test_bindings.bzl", "crubit_test_cc_library")
load(
    "//rs_bindings_from_cc/test/bazel_unit_tests:defs.bzl",
    "ActionsInfo",
    "attach_aspect",
)

def _output_hash_test_impl(ctx):
    env = analysistest.begin(ctx)
    target_under_test = analysistest.target_under_test(env)

    rustc_action = [a for a in target_under_test[ActionsInfo].actions if a.mnemonic == "Rustc"][0]

    # The test pins the crate hash to `short_path` of the crate root. The
    # platform suffix only makes `path` visibly configuration-specific.
    roots = [i for i in rustc_action.inputs.to_list() if i.basename == "output_hash_lib_rust_api.rs"]
    asserts.equals(env, 1, len(roots))

    expected_hash = repr(hash(roots[0].short_path))

    rlibs = [o for o in rustc_action.outputs.to_list() if o.basename.endswith(".rlib")]
    asserts.equals(env, 1, len(rlibs))
    asserts.true(
        env,
        rlibs[0].basename.endswith("-{}.rlib".format(expected_hash)),
        "{} must end with -{}.rlib".format(rlibs[0].basename, expected_hash),
    )
    asserts.true(
        env,
        "--codegen=metadata=-{}".format(expected_hash) in rustc_action.argv,
        "Rustc argv must contain --codegen=metadata=-{}".format(expected_hash),
    )

    return analysistest.end(env)

_output_hash_analysis_test = crubit_make_analysis_test(
    _output_hash_test_impl,
    config_settings = {"//command_line_option:platform_suffix": "output_hash_test"},
)

def output_hash_test(name):
    """Sets up the output hash test suite.

    Args:
      name: name of the test suite"""
    crubit_test_cc_library(
        name = "output_hash_lib",
        hdrs = ["lib.h"],
    )

    attach_aspect(name = "output_hash_lib_with_aspect", dep = ":output_hash_lib")

    _output_hash_analysis_test(
        name = "output_hash_test",
        target_under_test = ":output_hash_lib_with_aspect",
    )

    native.test_suite(
        name = name,
        tests = [":output_hash_test"],
    )
