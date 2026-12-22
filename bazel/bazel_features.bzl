# Part of the Crubit project, under the Apache License v2.0 with LLVM
# Exceptions. See /LICENSE for license information.
# SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

"""Bazel version feature flags for Crubit Starlark rules."""

load("@crubit_bazel_features//:features.bzl", _bazel_features = "bazel_features")

bazel_features = _bazel_features

def scoped_label_flag(name, scope = None, **kwargs):
    """Wrapper around `label_flag` that passes `scope` only on Bazel >= 9."""
    if scope != None and bazel_features.label_flag_scope:
        kwargs["scope"] = scope
    native.label_flag(name = name, **kwargs)
