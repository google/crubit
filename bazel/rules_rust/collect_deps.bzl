# Part of the Crubit project, under the Apache License v2.0 with LLVM
# Exceptions. See /LICENSE for license information.
# SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
""""A helper function to gather providers from rust_bindings_from_cc_aspect."""

load(
    "@@//rs_bindings_from_cc/bazel_support:providers.bzl",
    "RustBindingsFromCcInfo",
)

# buildifier: disable=bzl-visibility
load(
    "@rules_rust//rust/private:providers.bzl",
    "BuildInfo",
    "CrateInfo",
    "DepInfo",
    "DepVariantInfo",
)
load("@rules_cc//cc/common:cc_info.bzl", "CcInfo")

def collect_transformed_deps(ctx):
    """Creates DepVariantInfos from all dependencies and from the rust_bindings_from_cc_aspect.

    Args:
        ctx (ctx): The target's context object.

    Returns:
        list[DepVariantInfo]: a list of DepVariantInfos that this target depends on.
    """
    deps = [DepVariantInfo(
        crate_info = dep[CrateInfo] if CrateInfo in dep else None,
        dep_info = dep[DepInfo] if DepInfo in dep else None,
        build_info = dep[BuildInfo] if BuildInfo in dep else None,
        cc_info = dep[CcInfo] if CcInfo in dep else None,
    ) for dep in ctx.attr.deps]

    for dep in ctx.attr.deps:
        if RustBindingsFromCcInfo in dep:
            deps.append(dep[RustBindingsFromCcInfo].dep_variant_info)
            deps.append(
                DepVariantInfo(
                    cc_info = dep[RustBindingsFromCcInfo].cc_info,
                    crate_info = None,
                    dep_info = None,
                    build_info = None,
                ),
            )

    if hasattr(ctx.attr, "cc_deps"):
        for dep in ctx.attr.cc_deps:
            if RustBindingsFromCcInfo in dep:
                deps.append(dep[RustBindingsFromCcInfo].dep_variant_info)
                deps.append(
                    DepVariantInfo(
                        cc_info = dep[RustBindingsFromCcInfo].cc_info,
                        crate_info = None,
                        dep_info = None,
                        build_info = None,
                    ),
                )

    return deps
