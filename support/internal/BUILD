load("@bazel_skylib//:bzl_library.bzl", "bzl_library")
load("@rules_cc//cc:cc_library.bzl", "cc_library")
load("@rules_cc//cc:cc_test.bzl", "cc_test")
load("//common:crubit_wrapper_macros_oss.bzl", "crubit_cc_test")

package(default_applicable_licenses = ["//:license"])

cc_library(
    name = "bindings_support",
    srcs = ["check_no_mutable_aliasing.cc"],
    hdrs = [
        "check.h",
        "check_no_mutable_aliasing.h",
        "cxx20_backports.h",
        "fmt.h",
        "memswap.h",
        "move_assign.h",
        "offsetof.h",
        "sizeof.h",
        "slot.h",
    ],
    compatible_with = ["//buildenv/target:non_prod"],
    copts = ["-Wshadow"],
    defines = select({
        "@platforms//os:none": ["CRUBIT_NO_STDIO"],
        "//conditions:default": [],
    }),
    visibility = [
        "//visibility:public",
    ],
    # It is important to be thoughtful when adding new dependencies for
    # `bindings_support` (and possibly other targets in this BUILD file).
    deps = [
        "//support:annotations_internal",
        "//support:unsafe_relocate_tag",
    ],
)

crubit_cc_test(
    name = "check_test",
    srcs = ["check_test.cc"],
    deps = [
        ":bindings_support",
        "@googletest//:gtest_main",
    ],
)

cc_test(
    name = "check_no_mutable_aliasing_test",
    srcs = ["check_no_mutable_aliasing_test.cc"],
    deps = [
        ":bindings_support",
        "@googletest//:gtest_main",
    ],
)

crubit_cc_test(
    name = "memswap_test",
    srcs = ["memswap_test.cc"],
    deps = [
        ":bindings_support",
        "@googletest//:gtest_main",
    ],
)

crubit_cc_test(
    name = "offsetof_test",
    srcs = ["offsetof_test.cc"],
    deps = [
        ":bindings_support",
        "@googletest//:gtest_main",
    ],
)

crubit_cc_test(
    name = "slot_test",
    srcs = ["slot_test.cc"],
    deps = [
        ":bindings_support",
        "@abseil-cpp//absl/base:core_headers",
        "@abseil-cpp//absl/log:absl_check",
        "@googletest//:gtest_main",
    ],
)

crubit_cc_test(
    name = "return_via_test",
    srcs = ["return_via_test.cc"],
    deps = [
        ":bindings_support",
        "//support:annotations_internal",
        "//support:movable",
        "//support:unsafe_relocate_tag",
        "@googletest//:gtest_main",
    ],
)

crubit_cc_test(
    name = "sizeof_test",
    srcs = ["sizeof_test.cc"],
    deps = [
        ":bindings_support",
        "@googletest//:gtest_main",
    ],
)

cc_library(
    name = "cpp_config",
    hdrs = ["cpp_config.h"],
    compatible_with = ["//buildenv/target:non_prod"],
    visibility = [
        "//visibility:public",
    ],
)

bzl_library(
    name = "rust_config_bzl",
    srcs = ["rust_config.bzl"],
    visibility = [
        "//visibility:public",
    ],
)
