load("@bazel_skylib//:bzl_library.bzl", "bzl_library")
load(
    "@bazel_skylib//rules:common_settings.bzl",
    "bool_flag",
    "string_list_flag",
)
load("//cc_bindings_from_rs/bazel_support:toolchain.bzl", "cc_bindings_from_rs_toolchain")
load("//rs_bindings_from_cc/bazel_support:toolchain.bzl", "rs_bindings_from_cc_toolchain")

package(
    default_applicable_licenses = ["//:license"],
    default_visibility = ["//common/bazel_support:__subpackages__"],
)

bzl_library(
    name = "cc_info_util_bzl",
    srcs = ["cc_info_util.bzl"],
    visibility = ["//:__subpackages__"],
)

bzl_library(
    name = "external_binaries_bzl",
    srcs = ["external_binaries.bzl"],
    visibility = ["//visibility:private"],
)

# FLAGS
# =====
#
# The following flags can be used by either direction of interop to control behavior of the tool.
# Explicit `scope = "target"` keeps transitions on these flags from propagating into `exec`
# configurations in OSS (where bazel_skylib defaults `scope` to `"universal"` instead of
# `"target"`), avoiding duplicate host-tool and LLVM builds.

bool_flag(
    name = "is_golden_test",
    build_setting_default = False,
    scope = "target",
    visibility = ["//:__subpackages__"],
)

bool_flag(
    name = "use_label_encoded_names_for_deps",
    build_setting_default = True,
    scope = "target",
    visibility = ["//:__subpackages__"],
)

string_list_flag(
    name = "globally_enabled_features",
    build_setting_default = ["no_impl_cxx_extern_type"],
    scope = "target",
    visibility = ["//visibility:public"],
)

string_list_flag(
    name = "template_blocklist_path_regex",
    build_setting_default = [],
    scope = "target",
    visibility = ["//visibility:public"],
)

string_list_flag(
    name = "verbose_log_targets",
    build_setting_default = [],
    scope = "target",
    visibility = ["//:__subpackages__"],
)

filegroup(
    name = "no_formatter",
    visibility = ["//visibility:public"],
)

# Formatter executables for generated bindings. Point to `:no_formatter` (or any empty target)
# to skip formatting without fetching the default formatter toolchains.
label_flag(
    name = "clang_format",
    build_setting_default = "@llvm_toolchain//:clang-format",
    visibility = ["//visibility:public"],
)

label_flag(
    name = "rustfmt",
    build_setting_default = "@rules_rust//tools/upstream_wrapper:rustfmt",
    visibility = ["//visibility:public"],
)

# TOOLCHAINS
# ==========
#
# The following are all of the Crubit toolchain implementations.
# The actual registration happens in MODULE.bazel and toolchains/BUILD.

# cc_bindings_from_rs
# -------------------

cc_bindings_from_rs_toolchain(
    name = "cc_bindings_from_rs_on_demand_impl",
    binary = "//cc_bindings_from_rs:cc_bindings_from_rs",
    supports_label_encoded_deps = True,
)

# rs_bindings_from_cc
# -------------------

config_setting(
    name = "use_fake_rs_bindings_from_cc_setting",
    flag_values = {
        "//rs_bindings_from_cc/bazel_support:use_actual_bindings_generator": "False",
    },
)

config_setting(
    name = "use_actual_rs_bindings_from_cc_setting",
    flag_values = {
        "//rs_bindings_from_cc/bazel_support:use_actual_bindings_generator": "True",
    },
)

label_flag(
    name = "stl_headers",
    build_setting_default = "@llvm_toolchain//:include",
    visibility = ["//visibility:public"],
)

rs_bindings_from_cc_toolchain(
    name = "rs_bindings_from_cc_on_demand_impl",
    binary = "//rs_bindings_from_cc:rs_bindings_from_cc",
    builtin_headers = [
        "@llvm-project//clang:builtin_headers_gen",
    ],
    stl_headers = [":stl_headers"],
    supports_public_header_includes = True,
)

rs_bindings_from_cc_toolchain(
    name = "rs_bindings_from_cc_fake_impl",
    binary = "//rs_bindings_from_cc/bazel_support:fake_rust_bindings_from_cc",
    builtin_headers = [],
    stl_headers = [],
)

config_setting(
    name = "cpu_arm",
    constraint_values = [
        "@platforms//cpu:aarch64",
    ],
    visibility = [
    ],
)

config_setting(
    name = "cpu_x86",
    constraint_values = [
        "@platforms//cpu:x86_64",
    ],
    visibility = [
    ],
)

config_setting(
    name = "cpu_riscv64",
    constraint_values = [
        "@platforms//cpu:riscv64",
    ],
    visibility = [
    ],
)
