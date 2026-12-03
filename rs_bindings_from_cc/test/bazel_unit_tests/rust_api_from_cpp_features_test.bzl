# Part of the Crubit project, under the Apache License v2.0 with LLVM
# Exceptions. See /LICENSE for license information.
# SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

"""Tests for `normalize_feature_label` in `rust_api_from_cpp.bzl`."""

load("@bazel_skylib//lib:unittest.bzl", "asserts", "unittest")
load(
    "//rs_bindings_from_cc/bazel_support:rust_api_from_cpp.bzl",
    "rust_api_from_cpp_testing",
)

def _feature_label_test_impl(ctx):
    env = unittest.begin(ctx)
    asserts.equals(env, "Label", ctx.attr.actual_type)
    asserts.equals(env, ctx.attr.expected, ctx.attr.actual)
    return unittest.end(env)

_feature_label_test = unittest.make(
    _feature_label_test_impl,
    attrs = {
        "actual": attr.string(mandatory = True),
        "actual_type": attr.string(mandatory = True),
        "expected": attr.string(mandatory = True),
    },
)

def rust_api_from_cpp_features_test_suite(name):
    """Defines unit tests for `rust_api_from_cpp` feature label normalization.

    Args:
      name: Name of the generated `test_suite` target.
    """
    normalize_feature_label = rust_api_from_cpp_testing.normalize_feature_label
    supported = Label("//features:supported")
    types = Label("//features:types")
    local_target = native.package_relative_label(":local_feature")
    cases = [
        ("shorthand_supported", normalize_feature_label("supported"), supported),
        ("string_supported", normalize_feature_label("//features:supported"), supported),
        ("label_supported", normalize_feature_label(supported), supported),
        ("shorthand_types", normalize_feature_label("types"), types),
        ("string_types", normalize_feature_label("//features:types"), types),
        ("label_types", normalize_feature_label(types), types),
        ("relative_target", normalize_feature_label(":local_feature"), local_target),
    ]
    test_names = []
    for case_name, actual, expected in cases:
        target_name = "%s_%s" % (name, case_name)
        _feature_label_test(
            name = target_name,
            actual = str(actual),
            actual_type = type(actual),
            expected = str(expected),
        )
        test_names.append(target_name)
    native.test_suite(name = name, tests = test_names)
