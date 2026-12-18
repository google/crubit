# Part of the Crubit project, under the Apache License v2.0 with LLVM
# Exceptions. See /LICENSE for license information.
# SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

load(
    "//rs_bindings_from_cc/bazel_support:public_headers_to_remove_rule.bzl",
    "public_headers_to_remove",
)
load(":public_headers_to_remove.bzl", "PUBLIC_HEADERS_TO_REMOVE")

package(default_applicable_licenses = ["//:license"])

public_headers_to_remove(
    name = "public_headers_to_remove",
    headers = PUBLIC_HEADERS_TO_REMOVE,
    visibility = ["//visibility:public"],
)
