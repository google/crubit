load("@bazel_skylib//:bzl_library.bzl", "bzl_library")
load(
    "@bazel_skylib//rules:common_settings.bzl",
    "bool_flag",
    "string_list_flag",
)
load("@rules_rust//rust:defs.bzl", "rust_binary", "rust_test")
load(
    "//rs_bindings_from_cc/bazel_support:deps_for_bindings.bzl",
    "deps_for_bindings",
)

package(default_applicable_licenses = ["//:license"])

bzl_library(
    name = "encode_raw_string_as_crate_name_bzl",
    srcs = ["encode_raw_string_as_crate_name.bzl"],
    visibility = ["//:__subpackages__"],
)

bzl_library(
    name = "rust_bindings_from_cc_aspect",
    srcs = ["rust_bindings_from_cc_aspect.bzl"],
    visibility = [
        "//:__subpackages__",
    ],
    deps = [
        ":encode_raw_string_as_crate_name_bzl",
        ":providers_bzl",
        ":rust_bindings_from_cc_cli_flag_aspect_hint",
        ":rust_bindings_from_cc_utils_bzl",
        "//bazel:bazel_features_bzl",
        "//features:crubit_feature_hint_bzl",
        "//features:global_features_bzl",
        "@bazel_skylib//lib:collections",
        "@rules_cc//cc/common",
    ],
)

bzl_library(
    name = "rust_api_from_cpp",
    srcs = ["rust_api_from_cpp.bzl"],
    visibility = [
        "//:__subpackages__",
    ],
    deps = [
        ":additional_rust_srcs_for_crubit_bindings_aspect_hint_bzl",
        ":providers_bzl",
        ":rust_bindings_from_cc_aspect",
        "//cc_bindings_from_rs/bazel_support:providers_bzl",
        "//support/extract_cpp_from_rust:extract_cpp_bzl",
        "@rules_cc//cc/common",
        "@rules_rust//rust:bzl_lib",
    ],
)

bzl_library(
    name = "toolchain_headers_bzl",
    srcs = ["toolchain_headers.bzl"],
    deps = [
        ":providers_bzl",
        ":rust_bindings_from_cc_utils_bzl",
        "@bazel_skylib//lib:collections",
        "@rules_cc//cc/common",
    ],
)

rust_binary(
    name = "discover_toolchain_headers",
    srcs = ["discover_toolchain_headers.rs"],
    compatible_with = [
        "//buildenv/target:non_prod",
    ],
    edition = "2024",
    visibility = ["//visibility:public"],
    deps = [
        "@crate_index//:clap",  # v4
        "@crate_index//:serde_json",  # v1
    ],
)

rust_test(
    name = "discover_toolchain_headers_test",
    crate = ":discover_toolchain_headers",
    deps = [
        "@crate_index//:googletest",
    ],
)

bzl_library(
    name = "rust_bindings_from_cc_transition",
    srcs = ["rust_bindings_from_cc_transition.bzl"],
)

bzl_library(
    name = "rust_bindings_from_cc_binary_bzl",
    srcs = ["rust_bindings_from_cc_binary.bzl"],
    visibility = ["//visibility:private"],
    deps = [":rust_bindings_from_cc_transition"],
)

bzl_library(
    name = "deps_for_bindings_bzl",
    srcs = ["deps_for_bindings.bzl"],
    visibility = ["//visibility:private"],
    deps = [
        ":providers_bzl",
        ":rust_bindings_from_cc_transition",
        "@rules_cc//cc/common",
    ],
)

bzl_library(
    name = "rust_bindings_from_cc_utils_bzl",
    srcs = ["rust_bindings_from_cc_utils.bzl"],
    visibility = ["//:__subpackages__"],
    deps = [
        ":compile_cc_bzl",
        ":compile_rust_bzl",
        ":encode_raw_string_as_crate_name_bzl",
        ":generate_bindings_bzl",
        ":providers_bzl",
        "//cc_bindings_from_rs/bazel_support:providers_bzl",
        "//common/bazel_support:cc_info_util_bzl",
        "@bazel_skylib//rules:common_settings",
        "@rules_cc//cc/common",
    ],
)

bzl_library(
    name = "providers_bzl",
    srcs = ["providers.bzl"],
    visibility = [
        "//bazel:__pkg__",
        "//cc_bindings_from_rs/bazel_support:__pkg__",
        "//rs_bindings_from_cc/test:__subpackages__",
    ],
)

bzl_library(
    name = "compile_cc_bzl",
    srcs = ["compile_cc.bzl"],
    deps = [
        ":generate_bindings_bzl",
        "@rules_cc//cc/common",
    ],
)

bzl_library(
    name = "generate_bindings_bzl",
    srcs = ["generate_bindings.bzl"],
    deps = [
        ":encode_raw_string_as_crate_name_bzl",
        "@bazel_skylib//rules:common_settings",
        "@bazel_tools//tools/build_defs/cc:action_names",
        "@rules_cc//cc/common",
    ],
)

bzl_library(
    name = "compile_rust_bzl",
    srcs = ["compile_rust.bzl"],
    visibility = ["//cc_bindings_from_rs/bazel_support:__pkg__"],
    deps = [
        "@bazel_skylib//lib:collections",
        "@bazel_skylib//lib:structs",
    ],
)

bzl_library(
    name = "rust_bindings_from_cc_cli_flag_aspect_hint",
    srcs = ["rust_bindings_from_cc_cli_flag_aspect_hint.bzl"],
)

bzl_library(
    name = "additional_rust_srcs_for_crubit_bindings_aspect_hint_bzl",
    srcs = ["additional_rust_srcs_for_crubit_bindings_aspect_hint.bzl"],
    visibility = ["//bazel:__pkg__"],
    deps = [
        ":providers_bzl",
        ":rust_bindings_from_cc_aspect",
        "//bazel:additional_rust_srcs_for_crubit_bindings_allowlist_bzl",
        "//features:crubit_feature_hint_bzl",
        "@bazel_skylib//lib:collections",
        "@rules_cc//cc/common",
    ],
)

bool_flag(
    name = "use_actual_bindings_generator",
    build_setting_default = True,
    scope = "target",
    visibility = ["//visibility:public"],
)

filegroup(
    name = "fake_rust_bindings_from_cc",
    srcs = ["fake_rust_bindings_from_cc.sh"],
    visibility = ["//:__subpackages__"],
)

alias(
    name = "deps_for_bindings",
    actual = select({
        ":remove_deps": ":empty_deps",
        "//conditions:default": "//rs_bindings_from_cc:deps_for_bindings",
    }),
    visibility = ["//visibility:public"],
)

config_setting(
    name = "remove_deps",
    flag_values = {
        ":use_actual_deps": "False",
    },
)

bool_flag(
    name = "use_actual_deps",
    build_setting_default = True,
    scope = "target",
    visibility = ["//visibility:public"],
)

deps_for_bindings(
    name = "empty_deps",
)

bool_flag(
    name = "generate_error_report",
    build_setting_default = False,
    scope = "target",
    visibility = ["//visibility:public"],
)

# If true, `rs_bindings_from_cc` only imports declarations from dependencies
# when they are (transitively) referenced from the current target, instead of
# importing all of them eagerly.
bool_flag(
    name = "lazy_import_alien_decls",
    build_setting_default = True,
    scope = "target",
    visibility = ["//visibility:public"],
)

# If true, `rs_bindings_from_cc` doesn't parse the bodies of non-templated
# functions from other targets that it doesn't need. Setting it to False passes
# `--skip_dependency_function_bodies=false`, which older `rs_bindings_from_cc`
# binaries (which never skip bodies) don't accept.
#
# `scope = "universal"` makes a value set on the command line also apply to
# tools built in the exec configuration.
bool_flag(
    name = "skip_dependency_function_bodies",
    build_setting_default = True,
    scope = "universal",
    visibility = ["//visibility:public"],
)

# If true, `rs_bindings_from_cc` uses the precompiled `.pic.pcm` header modules
# of the dependencies, for targets that use header modules (the
# `use_header_modules` feature). Otherwise, it parses all transitive headers
# from source. (The compile of the generated `*_rust_api_impl.cc` uses header
# modules regardless of this flag.)
#
# `scope = "universal"` makes a value set on the command line also apply to
# tools built in the exec configuration. `rs_bindings_from_cc` can only load
# `.pcm`s built by a Clang of the same LLVM revision. Builds that pair it with
# a different Clang turn header modules off, and need them off for those tools
# too (b/589661615).
bool_flag(
    name = "use_header_modules",
    build_setting_default = True,
    scope = "universal",
    visibility = ["//visibility:public"],
)

toolchain_type(
    name = "toolchain_type",
    visibility = ["//visibility:public"],
)

# Targets on this allowlist will use legacy (non-mangled) crate names even if
# use_label_encoded_names_for_deps is enabled. This is used as a transition
# helper for targets that have cyclic dependencies when using renamed crates.
# Note: Shorthand labels (e.g. "//package") are not supported in the allowlist;
# they must be fully qualified (e.g. "//package:package").
string_list_flag(
    name = "legacy_mangling_allowlist",
    # TODO(b/541216309): clear this up.
    build_setting_default = [
        "//examples/cpp/virtual:base",
        "//rs_bindings_from_cc/test/annotations:owned_ptr",
        "//rs_bindings_from_cc/test/golden:nested_types_cc",
        "//rs_bindings_from_cc/test/golden:trivial_type_cc",
        "//rs_bindings_from_cc/test/golden:unsupported_cc",
        "//rs_bindings_from_cc/test/proto:my_proto",
    ],
    scope = "target",
    visibility = ["//visibility:public"],
)

bzl_library(
    name = "toolchain_bzl",
    srcs = ["toolchain.bzl"],
    visibility = ["//bazel:__pkg__"],
    deps = [":providers_bzl"],
)
