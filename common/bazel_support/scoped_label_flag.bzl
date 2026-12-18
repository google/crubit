# Part of the Crubit project, under the Apache License v2.0 with LLVM
# Exceptions. See /LICENSE for license information.
# SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

"""Compatibility wrapper around native `label_flag` with `scope`."""

load("@bazel_features//:features.bzl", "bazel_features")

def scoped_label_flag(name, scope = None, **kwargs):
    """Declares a native `label_flag`, forwarding `scope` only when supported.

    Bazel 8's native `label_flag` does not support the `scope` attribute (added in Bazel 9).

    Args:
      name: Target name for the `label_flag`.
      scope: Optional build setting scope, omitted on Bazel versions without `scope` support.
      **kwargs: Remaining keyword arguments forwarded to `native.label_flag`.
    """
    if scope != None and bazel_features.rules.label_build_setting_has_scope:
        kwargs["scope"] = scope
    native.label_flag(name = name, **kwargs)
