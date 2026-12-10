# Part of the Crubit project, under the Apache License v2.0 with LLVM
# Exceptions. See /LICENSE for license information.
# SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

"""A rule that generates bindings source files for a given Rust library."""

load(
    "@rules_rust//rust:defs.bzl",
    rust_library_rule = "rust_library",
)
load("@rules_rust//rust/private:providers.bzl", "CrateInfo")  # buildifier: disable=bzl-visibility
load(
    "//cc_bindings_from_rs/bazel_support:cc_bindings_from_rust_cli_flag_aspect_hint.bzl",
    "cc_bindings_from_rust_cli_flag",
)
load("//cc_bindings_from_rs/bazel_support:cc_bindings_from_rust_library_config_aspect_hint.bzl", "cc_bindings_from_rust_library_config")
load(
    "//cc_bindings_from_rs/bazel_support:cc_bindings_from_rust_rule.bzl",
    "cc_bindings_from_rust_aspect",
)
load(
    "//cc_bindings_from_rs/bazel_support:providers.bzl",
    "GeneratedBindingsInfo",
)
load("//common:golden_test.bzl", "bindings_golden_test")
load(
    "//common:crubit_wrapper_macros_oss.bzl",
    "ENABLE_CRUBIT_ASSERTIONS_ATTR",
    "crubit_golden_flavor_transition",
)

def _generate_bindings_impl(ctx):
    rust_library = ctx.attr.rust_library[0]
    if GeneratedBindingsInfo not in rust_library:
        fail("Bindings were not generated for the given rust_library.")
    bindings = rust_library[GeneratedBindingsInfo]
    return OutputGroupInfo(
        h_file = [bindings.h_file],
        rust_file = [bindings.rust_file],
    )

_generate_bindings = rule(
    attrs = ENABLE_CRUBIT_ASSERTIONS_ATTR | {
        "rust_library": attr.label(
            providers = [CrateInfo],
            aspects = [cc_bindings_from_rust_aspect],
            cfg = crubit_golden_flavor_transition,
        ),
        "target_platform": attr.label(),
        # Synthetic dependency to ensure even a coarse `bazel query` analysis finds a transitive
        # dependency from Crubit tool sources to golden test bindings.
        "_cc_bindings_from_rs_binary": attr.label(
            default = "//cc_bindings_from_rs",
            executable = True,
            allow_single_file = True,
            cfg = "exec",
        ),
    },
    implementation = _generate_bindings_impl,
)

def golden_test(
        name,
        rust_library,
        tags = None,
        basename = None,
        golden_h = None,
        golden_rs = None,
        kythe_annotations = False,
        custom_namespace = False):
    """Generates a golden test for `rust_library`.

    Besides the host test, this also generates golden subtests for Android, iOS, macOS and
    Windows. Use the `no_android`, `no_ios`, `no_macos` and `no_windows` tags to opt out of a
    platform.

    Args:
        name: The name of the golden test.
        rust_library: The Rust library whose outputs should be checked.
        tags: The test tags.
        basename: The name to use for generated files.
        golden_h: The generated C++ source code for the bindings.
        golden_rs: The generated Rust source code for the bindings.
        kythe_annotations: Whether to generate Kythe annotations.
        custom_namespace: If true, the test does not inject its own namespace
            configuration; use this when `rust_library` already carries a
            configuration hint (e.g. the `<name>.hint` of a `cpp_api_from_rust`
            with `namespace`), since a crate may only have one namespace configuration.
    """
    tags = list(tags) if tags else []

    # Turn on annotations if necessary.
    # TODO(jeanpierreda): Move this out to a separate
    # target.
    kythe_annotations_flag = []
    if kythe_annotations:
        tags.append("manual")
        kythe_annotations_flag_name = "kythe_annotations_" + rust_library
        cc_bindings_from_rust_cli_flag(
            name = kythe_annotations_flag_name,
            flags = "--kythe-annotations",
        )
        kythe_annotations_flag = [":" + kythe_annotations_flag_name]

    args = {}
    namespace_hints = []
    if not custom_namespace:
        # Since we have patched the rust_library name, we need to keep the original crate
        # name as the namespace name otherwise users get confused.
        top_level_namespace = "top_level_namespace" + rust_library
        cc_bindings_from_rust_library_config(
            name = top_level_namespace,
            namespace = rust_library,
        )
        namespace_hints = [":" + top_level_namespace]
    for key, value in native.existing_rule(rust_library).items():
        if key != "kind" and key != "name" and value:
            args[key] = value
    patched_name = rust_library + "_golden"
    args["name"] = patched_name
    if "aspect_hints" in args:
        args["aspect_hints"] = list(args["aspect_hints"])
    else:
        args["aspect_hints"] = []
    args["aspect_hints"] += namespace_hints
    args["aspect_hints"] += kythe_annotations_flag
    rust_library_rule(
        **args
    )

    bindings_golden_test(
        name = name,
        basename = basename,
        generate_bindings_rule = _generate_bindings,
        target_kwargs = {"rust_library": patched_name},
        output_groups = {
            "h_file": golden_h,
            "rust_file": golden_rs,
        },
        tags = tags,
        multiplatform = True,
    )
