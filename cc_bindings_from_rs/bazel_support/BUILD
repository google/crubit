load("@bazel_skylib//:bzl_library.bzl", "bzl_library")
load(
    "@bazel_skylib//rules:common_settings.bzl",
    "bool_flag",
)

package(default_applicable_licenses = ["//:license"])

bool_flag(
    name = "generate_error_report",
    build_setting_default = False,
    scope = "target",
    visibility = ["//visibility:public"],
)

bzl_library(
    name = "cc_bindings_from_rust_aspect_bzl",
    srcs = ["cc_bindings_from_rust_aspect.bzl"],
    visibility = [
        "//:__subpackages__",
    ],
    deps = [
        ":cc_bindings_from_rust_cli_flag_aspect_hint_bzl",
        ":cc_bindings_from_rust_library_config_util_bzl",
        ":providers_bzl",
        "//common/bazel_support:cc_info_util_bzl",
        "//features:crubit_feature_hint_bzl",
        "//features:global_features_bzl",
        "//rs_bindings_from_cc/bazel_support:compile_rust_bzl",
        "//rs_bindings_from_cc/bazel_support:encode_raw_string_as_crate_name_bzl",
        "//rs_bindings_from_cc/bazel_support:providers_bzl",
        "@bazel_skylib//rules:common_settings",
        "@rules_cc//cc/common",
        "@rules_rust//rust:bzl_lib",
    ],
)

bzl_library(
    name = "cc_bindings_from_rust_rule_bzl",
    srcs = ["cc_bindings_from_rust_rule.bzl"],
    visibility = [
        "//:__subpackages__",
    ],
    deps = [
        ":cc_bindings_from_rust_aspect_bzl",
        ":cc_bindings_from_rust_library_config_aspect_hint_bzl",
        ":cc_bindings_from_rust_library_config_util_bzl",
        ":providers_bzl",
        "//common/bazel_support:cc_info_util_bzl",
        "//rs_bindings_from_cc/bazel_support:providers_bzl",
        "@rules_cc//cc/common",
        "@rules_rust//rust:bzl_lib",
    ],
)

bzl_library(
    name = "providers_bzl",
    srcs = ["providers.bzl"],
    visibility = [
        "//:__subpackages__",
    ],
)

bzl_library(
    name = "cc_bindings_from_rust_cli_flag_aspect_hint_bzl",
    srcs = ["cc_bindings_from_rust_cli_flag_aspect_hint.bzl"],
    visibility = ["//visibility:private"],
)

bzl_library(
    name = "cc_bindings_from_rust_library_config_util_bzl",
    srcs = ["cc_bindings_from_rust_library_config_util.bzl"],
    visibility = ["//visibility:private"],
    deps = [
        ":providers_bzl",
        "@bazel_skylib//lib:collections",
    ],
)

bzl_library(
    name = "cc_bindings_from_rust_library_config_aspect_hint_bzl",
    srcs = ["cc_bindings_from_rust_library_config_aspect_hint.bzl"],
    visibility = ["//bazel:__pkg__"],
    deps = [
        ":cc_bindings_from_rust_library_config_util_bzl",
        ":providers_bzl",
    ],
)

bzl_library(
    name = "toolchain_bzl",
    srcs = ["toolchain.bzl"],
    visibility = ["//bazel:__pkg__"],
    deps = [":providers_bzl"],
)

toolchain_type(
    name = "toolchain_type",
    visibility = ["//visibility:public"],
)
