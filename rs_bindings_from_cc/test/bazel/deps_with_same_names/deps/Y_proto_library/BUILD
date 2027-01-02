# Part of the Crubit project, under the Apache License v2.0 with LLVM
# Exceptions. See /LICENSE for license information.
# SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

load("@protobuf//bazel:cc_proto_library.bzl", "cc_proto_library")
load("@protobuf//bazel:proto_library.bzl", "proto_library")

package(
    default_testonly = 1,
    default_visibility = [
        "//rs_bindings_from_cc/test/bazel/deps_with_same_names:__subpackages__",
    ],
)

proto_library(
    name = "proto",
    srcs = ["proto.proto"],
)

cc_proto_library(
    name = "a_cc_proto",
    deps = [":proto"],
)

# Regression test for cc_proto_library wrapping a proto_library named `core`:
# aliasing by `crate_info.owner` prevents shadowing Rust's `::core` stdlib.
proto_library(
    name = "core",
    srcs = ["core.proto"],
)

cc_proto_library(
    name = "core_cc_proto",
    deps = [":core"],
)
