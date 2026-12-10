# Part of the Crubit project, under the Apache License v2.0 with LLVM
# Exceptions. See /LICENSE for license information.
# SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

"""The aspect hint, to be attached to a `rust_library`, specifies library configuration to be passed
to `cc_bindings_from_rust` when its Rust bindings are generated."""

load("@bazel_skylib//lib:collections.bzl", "collections")

visibility([
    "public",
])

CcBindingsFromRustLibraryConfigInfo = provider(
    doc = "The provider that specifies the configuration and values for `cc_bindings_from_rust`.",
    fields = {
        "namespace": "The top level namespace of the C++ bindings.",
        "extra_cc_hdrs": "The C++ header files to be included in addition to the generated C++ bindings.",
        "extra_cc_srcs": "The C++ source files to be included in addition to generated C++ bindings.",
    },
)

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

def crate_name_to_library_config(aspect_hints, rust_infos, use_label_encoded_names_for_deps = False):
    """Returns the configuration for `cc_bindings_from_rust`.

    Args:
        aspect_hints: The aspect hints from the target.
        rust_infos: The CcBindingsFromRustInfo from the target's dependencies.
        use_label_encoded_names_for_deps: Whether dependency crate keys use label-encoded names.

    Returns:
        A map from crate name to the configuration for `cc_bindings_from_rust`.
    """
    crate_config_map = {}
    namespace_hints = []
    merged_namespace = ""
    merged_extra_cc_hdrs = []
    merged_extra_cc_srcs = []

    for hint in aspect_hints:
        if CcBindingsFromRustLibraryConfigInfo in hint:
            info = hint[CcBindingsFromRustLibraryConfigInfo]

            if info.namespace:
                namespace_hints.append(hint)
                merged_namespace = info.namespace

            if info.extra_cc_hdrs:
                merged_extra_cc_hdrs.extend(info.extra_cc_hdrs)

            if info.extra_cc_srcs:
                merged_extra_cc_srcs.extend(info.extra_cc_srcs)

    if len(namespace_hints) > 1:
        fail("A crate may have at most one namespace configuration, but found: " + ", ".join([str(h.label) for h in namespace_hints]))

    merged_extra_cc_hdrs = collections.uniq(merged_extra_cc_hdrs)
    merged_extra_cc_srcs = collections.uniq(merged_extra_cc_srcs)

    if merged_namespace or merged_extra_cc_hdrs or merged_extra_cc_srcs:
        crate_config_map["self"] = CcBindingsFromRustLibraryConfigInfo(
            namespace = merged_namespace,
            extra_cc_hdrs = merged_extra_cc_hdrs,
            extra_cc_srcs = merged_extra_cc_srcs,
        )

    for rust_info in rust_infos:
        if rust_info.configuration:
            key = rust_info.encoded_crate_key if use_label_encoded_names_for_deps else rust_info.crate_key
            crate_config_map[key] = rust_info.configuration
    return crate_config_map

def get_additional_cc_hdrs_and_srcs(aspect_hints):
    """Returns any additional C++ headers and sources that should be compiled with the generated bindings.

    Args:
        aspect_hints: A list of aspect hints (Target list).

    Returns:
        A list of `File` and its module paths as specified by the `extra_rs_srcs`.
    """
    additional_cc_hdrs = []
    additional_cc_srcs = []

    for hint in aspect_hints:
        if CcBindingsFromRustLibraryConfigInfo in hint:
            for target in hint[CcBindingsFromRustLibraryConfigInfo].extra_cc_hdrs:
                additional_cc_hdrs.extend(target.files.to_list())
            for target in hint[CcBindingsFromRustLibraryConfigInfo].extra_cc_srcs:
                additional_cc_srcs.extend(target.files.to_list())
    return (collections.uniq(additional_cc_hdrs), collections.uniq(additional_cc_srcs))
