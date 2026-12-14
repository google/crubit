# Part of the Crubit project, under the Apache License v2.0 with LLVM
# Exceptions. See /LICENSE for license information.
# SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

load(
    "@rules_rust//rust:defs.bzl",
    "rust_library",
)
load(
    "//bazel:cpp_api_from_rust.bzl",
    "cpp_api_from_rust",
)
load(
    "//cc_bindings_from_rs/test/golden:golden_test.bzl",
    "golden_test",
)
load("//common:crubit_wrapper_macros_oss.bzl", "crubit_cc_test")

package(default_applicable_licenses = ["//:license"])

rust_library(
    name = "pair",
    testonly = 1,
    srcs = [
        "pair.rs",
    ],
    edition = "2024",
    proc_macro_deps = ["//support:crubit_annotate"],
    deps = ["//support:cpp_std"],
)

golden_test(
    name = "pair_golden_test",
    basename = "pair",
    golden_h = "pair_cc_api.h",
    golden_rs = "pair_cc_api_impl.rs",
    rust_library = "pair",
    # TODO(b/580795136): header analysis of `cc_std` fails for windows_arm64.
    tags = ["no_test_windows_arm64"],
)

cpp_api_from_rust(
    name = "pair_cc_api",
    testonly = 1,
    crate = ":pair",
)

crubit_cc_test(
    name = "pair_test",
    srcs = ["pair_test.cc"],
    # TODO(b/575815022): Re-enable once `cc_std` links on macOS.
    tags = [
        "no_ios",
        "no_macos",
        "no_test_android_x86",
    ],
    deps = [
        ":pair_cc_api",
        "@googletest//:gtest_main",
    ],
)
