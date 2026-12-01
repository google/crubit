"""End-to-end tests of `cc_bindings_from_rs` with the `repr_c_enum_api_v2` feature."""

load(
    "@rules_rust//rust:defs.bzl",
    "rust_library",
)
load(
    "//bazel:cpp_api_from_rust.bzl",
    "cpp_api_from_rust",
)
load("//common:crubit_wrapper_macros_oss.bzl", "crubit_cc_test")

package(default_applicable_licenses = ["//:license"])

rust_library(
    name = "repr_c_enum_api_v2",
    testonly = 1,
    srcs = ["repr_c_enum_api_v2.rs"],
    aspect_hints = [
        "//features:repr_c_enum_api_v2",
    ],
    edition = "2024",
)

cpp_api_from_rust(
    name = "repr_c_enum_api_v2_cc_api",
    testonly = 1,
    crate = ":repr_c_enum_api_v2",
)

crubit_cc_test(
    name = "repr_c_enum_api_v2_test",
    srcs = ["repr_c_enum_api_v2_test.cc"],
    deps = [
        ":repr_c_enum_api_v2_cc_api",
        "//support/rs_std:enum",
        "@googletest//:gtest_main",
    ],
)
