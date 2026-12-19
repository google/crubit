# Part of the Crubit project, under the Apache License v2.0 with LLVM
# Exceptions. See /LICENSE for license information.
# SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

"""Analysis tests verifying `.remap_paths` is only emitted when remapping sources."""

load("@rules_cc//cc:cc_library.bzl", "cc_library")
load("@bazel_skylib//lib:unittest.bzl", "analysistest", "asserts")
load("//bazel:rust_api_from_cpp.bzl", "rust_api_from_cpp")
load(
    "//common:crubit_wrapper_macros_oss.bzl",
    "crubit_make_analysis_test",
)
load(
    "//rs_bindings_from_cc/bazel_support:providers.bzl",
    "RustBindingsFromCcInfo",
)
load("//rs_bindings_from_cc/test/bazel_unit_tests:defs.bzl", "ActionsInfo", "attach_aspect")

def _remap_paths_test_impl(ctx):
    env = analysistest.begin(ctx)
    target = analysistest.target_under_test(env)

    remap_actions = [
        a
        for a in target[ActionsInfo].actions
        if any([f.basename.endswith(".remap_paths") for f in a.outputs.to_list()])
    ]
    compile_data_remap_files = [
        f
        for f in target[RustBindingsFromCcInfo].dep_variant_info.crate_info.compile_data.to_list()
        if f.basename.endswith(".remap_paths")
    ]

    if ctx.attr.expected_remap_basename:
        asserts.equals(
            env,
            1,
            len(remap_actions),
            "Expected exactly one .remap_paths FileWrite action, got {}".format(remap_actions),
        )
        if remap_actions:
            action = remap_actions[0]
            asserts.equals(env, "FileWrite", action.mnemonic)
            asserts.equals(
                env,
                [ctx.attr.expected_remap_basename],
                [f.basename for f in action.outputs.to_list()],
            )
            expected_suffix = "=" + ctx.file.expected_remapped_source.path
            asserts.true(
                env,
                action.content.endswith(expected_suffix),
                "Expected .remap_paths content to end with {}, got {}".format(
                    repr(expected_suffix),
                    repr(action.content),
                ),
            )
        asserts.equals(
            env,
            [ctx.attr.expected_remap_basename],
            [f.basename for f in compile_data_remap_files],
            "Expected .remap_paths file in CrateInfo.compile_data",
        )
    else:
        asserts.equals(
            env,
            [],
            remap_actions,
            "Expected no .remap_paths action when remap_path_prefix is empty",
        )
        asserts.equals(
            env,
            [],
            compile_data_remap_files,
            "Expected no .remap_paths file in CrateInfo.compile_data when remap_path_prefix is empty",
        )

    return analysistest.end(env)

_remap_paths_test = crubit_make_analysis_test(
    _remap_paths_test_impl,
    attrs = {
        "expected_remap_basename": attr.string(default = ""),
        "expected_remapped_source": attr.label(allow_single_file = True),
    },
)

def remap_paths_test_suite(name):
    """Sets up analysis tests for `.remap_paths` emission.

    Args:
      name: Name of the generated test_suite.
    """
    cc_library(
        name = "no_extra_srcs_lib",
        hdrs = ["lib.h"],
        aspect_hints = [":no_extra_srcs_lib_rust.hint"],
        tags = ["manual"],
    )
    rust_api_from_cpp(
        name = "no_extra_srcs_lib_rust",
        cpp_target = ":no_extra_srcs_lib",
        tags = ["manual"],
    )
    attach_aspect(
        name = "no_extra_srcs_lib_bindings",
        dep = ":no_extra_srcs_lib",
        tags = ["manual"],
    )
    _remap_paths_test(
        name = "no_extra_srcs_test",
        target_under_test = ":no_extra_srcs_lib_bindings",
    )

    cc_library(
        name = "with_extra_srcs_lib",
        hdrs = ["lib.h"],
        aspect_hints = [":with_extra_srcs_lib_rust.hint"],
        tags = ["manual"],
    )
    rust_api_from_cpp(
        name = "with_extra_srcs_lib_rust",
        srcs = ["extra.rs"],
        cpp_target = ":with_extra_srcs_lib",
        tags = ["manual"],
    )
    attach_aspect(
        name = "with_extra_srcs_lib_bindings",
        dep = ":with_extra_srcs_lib",
        tags = ["manual"],
    )
    _remap_paths_test(
        name = "with_extra_srcs_test",
        expected_remap_basename = "with_extra_srcs_lib_rust_api.remap_paths",
        expected_remapped_source = "extra.rs",
        target_under_test = ":with_extra_srcs_lib_bindings",
    )

    native.test_suite(
        name = name,
        tests = [
            ":no_extra_srcs_test",
            ":with_extra_srcs_test",
        ],
    )
