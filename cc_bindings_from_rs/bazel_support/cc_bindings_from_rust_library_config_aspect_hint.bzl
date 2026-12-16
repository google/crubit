# Part of the Crubit project, under the Apache License v2.0 with LLVM
# Exceptions. See /LICENSE for license information.
# SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

"""The aspect hint, to be attached to a `rust_library`, specifies library configuration to be passed
to `cc_bindings_from_rust` when its Rust bindings are generated."""

load(
    "//cc_bindings_from_rs/bazel_support:cc_bindings_from_rust_library_config_util.bzl",
    _crate_name_to_library_config = "crate_name_to_library_config",
    _get_additional_cc_hdrs_and_srcs = "get_additional_cc_hdrs_and_srcs",
)
load(
    "//cc_bindings_from_rs/bazel_support:providers.bzl",
    _CcBindingsFromRustLibraryConfigInfo = "CcBindingsFromRustLibraryConfigInfo",
)

visibility([
    "public",
])

CcBindingsFromRustLibraryConfigInfo = _CcBindingsFromRustLibraryConfigInfo
crate_name_to_library_config = _crate_name_to_library_config
get_additional_cc_hdrs_and_srcs = _get_additional_cc_hdrs_and_srcs

def _cc_bindings_from_rust_library_config_impl(ctx):
    return [CcBindingsFromRustLibraryConfigInfo(
        namespace = ctx.attr.namespace,
        extra_cc_hdrs = ctx.attr.extra_cc_hdrs,
        extra_cc_srcs = ctx.attr.extra_cc_srcs,
    )]

cc_bindings_from_rust_library_config = rule(
    attrs = {
        "extra_cc_srcs": attr.label_list(
            doc = "The C++ source files to be included in addition to generated C++ bindings.",
            allow_files = [".cc"],
            mandatory = False,
        ),
        "extra_cc_hdrs": attr.label_list(
            doc = "The C++ header files to be included in addition to generated C++ bindings.",
            allow_files = [".h"],
            mandatory = False,
        ),
        "namespace": attr.string(
            doc = "The top level namespace of the C++ bindings.",
        ),
    },
    implementation = _cc_bindings_from_rust_library_config_impl,
    provides = [CcBindingsFromRustLibraryConfigInfo],
    doc = """
Defines an aspect hint that is used to pass configuration to the `cc_bindings_from_rust` tool,
which affects the tool behavior when generating the C++ binding for the Rust target.
""",
)
