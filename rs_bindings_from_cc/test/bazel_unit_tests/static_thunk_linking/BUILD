load("@bazel_skylib//rules:build_test.bzl", "build_test")
load("@rules_cc//cc:cc_library.bzl", "cc_library")
load("@rules_rust//rust:defs.bzl", "rust_library")
load("//bazel:cpp_api_from_rust.bzl", "cpp_api_from_rust")
load("//bazel:rust_api_from_cpp.bzl", "rust_api_from_cpp")
load(
    "//common:crubit_wrapper_macros_oss.bzl",
    "crubit_cc_binary",
    "crubit_cc_test",
    "crubit_rust_test",
)

package(default_applicable_licenses = ["//:license"])

cc_library(
    name = "cpp_lib",
    srcs = ["cpp_lib.cc"],
    hdrs = ["cpp_lib.h"],
    aspect_hints = [":cpp_lib_rust.hint"],
    deps = [
        "//support/rs_std:dyn_callable",
    ],
)

rust_api_from_cpp(
    name = "cpp_lib_rust",
    cpp_target = ":cpp_lib",
)

rust_library(
    name = "rust_bridge",
    srcs = ["rust_bridge.rs"],
    edition = "2024",
    deps = [":cpp_lib_rust"],
)

cpp_api_from_rust(
    name = "rust_bridge_cc",
    crate = ":rust_bridge",
)

crubit_rust_test(
    name = "rust_link_test",
    srcs = ["rust_link_test.rs"],
    deps = [
        ":cpp_lib_rust",
        "@crate_index//:googletest",
    ],
)

crubit_cc_test(
    name = "cc_dynamic_link_test",
    srcs = ["cc_link_test.cc"],
    linkstatic = False,
    deps = [
        ":rust_bridge_cc",
        "@googletest//:gtest_main",
    ],
)

crubit_cc_test(
    name = "cc_static_link_test",
    srcs = ["cc_link_test.cc"],
    linkstatic = True,
    deps = [
        ":rust_bridge_cc",
        "@googletest//:gtest_main",
    ],
)

crubit_cc_binary(
    name = "shared_bridge.so",
    srcs = ["shared_lib_entry.cc"],
    linkshared = True,
    deps = [":rust_bridge_cc"],
)

build_test(
    name = "shared_bridge_build_test",
    targets = [":shared_bridge.so"],
)
