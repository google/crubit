load(
    "@rules_cc//cc:cc_library.bzl",
    "cc_library",
)
load(
    "@rules_rust//rust:defs.bzl",
    "rust_library",
)
load(
    "//bazel:cpp_api_from_rust.bzl",
    "cpp_api_from_rust",
)
load(
    "//bazel:rust_api_from_cpp.bzl",
    "rust_api_from_cpp",
)
load(
    "//cc_bindings_from_rs/test/golden:golden_test.bzl",
    "golden_test",
)
load(
    "//common:crubit_wrapper_macros_oss.bzl",
    "crubit_cc_test",
)

package(default_applicable_licenses = ["//:license"])

cc_library(
    name = "cc_type",
    testonly = 1,
    hdrs = ["cc_type.h"],
    aspect_hints = [":cc_type_rust.hint"],
)

# `RustOnly`, in the hand-written `srcs`, has no C++ declaration.
rust_api_from_cpp(
    name = "cc_type_rust",
    testonly = 1,
    srcs = ["rust_only.rs"],
    cpp_target = ":cc_type",
)

rust_library(
    name = "uses_rust_only",
    testonly = 1,
    srcs = ["uses_rust_only.rs"],
    edition = "2024",
    deps = [":cc_type_rust"],
)

cpp_api_from_rust(
    name = "uses_rust_only_cc_api",
    testonly = 1,
    crate = ":uses_rust_only",
)

golden_test(
    name = "uses_rust_only_golden_test",
    basename = "uses_rust_only",
    golden_h = "uses_rust_only_cc_api.h",
    golden_rs = "uses_rust_only_cc_api_impl.rs",
    rust_library = "uses_rust_only",
    # TODO(b/580795136): header analysis of `cc_std` fails for windows_arm64.
    tags = ["no_test_windows_arm64"],
)

rust_library(
    name = "reexporter",
    testonly = 1,
    srcs = ["reexporter.rs"],
    edition = "2024",
    deps = [":cc_type_rust"],
)

# Depends on `RustOnly`'s `rust_api_from_cpp` crate only transitively.
rust_library(
    name = "uses_reexported",
    testonly = 1,
    srcs = ["uses_reexported.rs"],
    edition = "2024",
    deps = [":reexporter"],
)

cpp_api_from_rust(
    name = "uses_reexported_cc_api",
    testonly = 1,
    crate = ":uses_reexported",
)

golden_test(
    name = "uses_reexported_golden_test",
    basename = "uses_reexported",
    golden_h = "uses_reexported_cc_api.h",
    golden_rs = "uses_reexported_cc_api_impl.rs",
    rust_library = "uses_reexported",
    # TODO(b/580795136): header analysis of `cc_std` fails for windows_arm64.
    tags = ["no_test_windows_arm64"],
)

crubit_cc_test(
    name = "uses_rust_only_test",
    srcs = ["uses_rust_only_test.cc"],
    tags = ["no_test_android_x86"],
    deps = [
        ":uses_reexported_cc_api",
        ":uses_rust_only_cc_api",
        "@googletest//:gtest_main",
    ],
)
