# Part of the Crubit project, under the Apache License v2.0 with LLVM
# Exceptions. See /LICENSE for license information.
# SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

"""`cc_bindings_from_rust` rule."""

load("@rules_cc//cc/common:cc_common.bzl", "cc_common")
load("@rules_cc//cc/common:cc_info.bzl", "CcInfo")
load("@rules_rust//rust:defs.bzl", "rust_common")
load(
    "@rules_rust//rust:rust_common.bzl",
    "BuildInfo",
    "CrateInfo",
)

# buildifier: disable=bzl-visibility
load(
    "@rules_rust//rust/private:providers.bzl",
    "DepInfo",
    "DepVariantInfo",
)

# buildifier: disable=bzl-visibility
load(
    "@rules_rust//rust/private:rustc.bzl",
    "collect_deps",
    "collect_inputs",
)

# buildifier: disable=bzl-visibility
load(
    "@rules_rust//rust/private:utils.bzl",
    "find_toolchain",
)
load(
    "//cc_bindings_from_rs/bazel_support:cc_bindings_from_rust_aspect.bzl",
    _CC_BINDINGS_FROM_RS_TOOLCHAIN_TYPE = "CC_BINDINGS_FROM_RS_TOOLCHAIN_TYPE",
    _RUST_TOOLCHAIN_TYPE = "RUST_TOOLCHAIN_TYPE",
    _build_crubit_rustc_args = "build_crubit_rustc_args",
    _cc_bindings_from_rust_aspect = "cc_bindings_from_rust_aspect",
    _compile_rs_out_file = "compile_rs_out_file",
    _generate_bindings = "generate_bindings",
    _get_dep_bindings_infos = "get_dep_bindings_infos",
    _make_cc_info_for_h_out_file = "make_cc_info_for_h_out_file",
    _make_target_args = "make_target_args",
    _private_common_attrs = "private_common_attrs",
    _targets_to_remove = "targets_to_remove",
)
load(
    "//cc_bindings_from_rs/bazel_support:cc_bindings_from_rust_library_config_aspect_hint.bzl",
    "cc_bindings_from_rust_library_config",
)
load(
    "//cc_bindings_from_rs/bazel_support:cc_bindings_from_rust_library_config_util.bzl",
    "crate_name_to_library_config",
    "get_additional_cc_hdrs_and_srcs",
)
load(
    "//cc_bindings_from_rs/bazel_support:providers.bzl",
    "CcBindingsFromRustInfo",
)
load(
    "//common/bazel_support:cc_info_util.bzl",
    "get_static_library_files",
)
load(
    "//rs_bindings_from_cc/bazel_support:providers.bzl",
    "RustBindingsFromCcInfo",
)
load("@bazel_tools//tools/cpp:toolchain_utils.bzl", "find_cpp_toolchain", "use_cpp_toolchain")

# Re-exported for backwards compatibility with existing callers and `--aspects=...` flags.
cc_bindings_from_rust_aspect = _cc_bindings_from_rust_aspect
private_common_attrs = _private_common_attrs
targets_to_remove = _targets_to_remove

def _make_round_trip_rust_bindings_info(label, headers, dep_variant_info, dep_targets = [], extra_named_deps = depset(), target_args = None):
    """Creates a `RustBindingsFromCcInfo` so `rs_bindings_from_cc` recognizes Rust-defined headers."""
    return RustBindingsFromCcInfo(
        cc_info = None,
        dep_variant_info = dep_variant_info,
        extra_named_deps = extra_named_deps,
        pass_through_dep_variant_infos = depset(),
        target_args = target_args if target_args != None else depset(
            direct = [
                # Mark the headers as being owned by the (bindings for the) crate, so that
                # rs_bindings_from_cc doesn't assume that they're owned by the current target or
                # that they don't have bindings.
                json.encode(
                    {
                        "t": str(label),
                        "h": [h.path for h in headers],
                        # Note: the feature set is a lie, crubit won't run on this target.
                        # The "pun" we're relying on is that Crubit will think that
                        # "everything will get bindings if I run rs_bindings_from_cc on it".
                        # In fact, we _won't_ run rs_bindings_from_cc on it, but everything "will
                        # get bindings" because it was originally defined in Rust to begin with.
                        # TODO(jeanpierreda): Maybe define an assume_bindings/round_trip feature?
                        "f": ["all"],
                    },
                ),
            ],
            transitive = [
                dep[RustBindingsFromCcInfo].target_args
                for dep in dep_targets
                if RustBindingsFromCcInfo in dep
            ],
        ),
        namespaces = None,
        additional_rust_srcs = depset(),
    )

def _cc_bindings_from_rust_rule_impl(ctx):
    crate = ctx.attr.crate

    if ctx.attr.config_hint:
        labels = getattr(crate[CcBindingsFromRustInfo], "config_hint_labels", [])
        if ctx.attr.config_hint.label not in labels:
            fail('cpp_api_from_rust(name = "%s") configures the generated C++ API, but "%s" is not attached to %s. Add aspect_hints = ["%s"] to that rust_library.' % (ctx.label.name, ctx.attr.config_hint.label, crate.label, ctx.attr.config_hint.label))

    providers = [
        crate[CcBindingsFromRustInfo].cc_info,
        # If we try to generate rust bindings of c++ bindings of this rust crate, we get back
        # the original rust crate again.
        _make_round_trip_rust_bindings_info(
            label = crate.label,
            headers = crate[CcBindingsFromRustInfo].headers,
            dep_variant_info = DepVariantInfo(
                crate_info = crate[CrateInfo] if CrateInfo in crate else None,
                dep_info = crate[DepInfo] if DepInfo in crate else None,
                build_info = crate[BuildInfo] if BuildInfo in crate else None,
                cc_info = crate[CcInfo] if CcInfo in crate else None,
            ),
            extra_named_deps = crate[CcBindingsFromRustInfo].extra_named_deps,
            target_args = crate[CcBindingsFromRustInfo].target_args,
        ),
    ]
    if OutputGroupInfo in crate:
        providers.append(DefaultInfo(files = crate[OutputGroupInfo].out))
    return providers

cc_bindings_from_rust = rule(
    implementation = _cc_bindings_from_rust_rule_impl,
    doc = "Rule for generating C++ bindings for a Rust library.",
    attrs = {
        "crate": attr.label(
            doc = "Rust library to generate C++ bindings for",
            allow_files = False,
            mandatory = True,
            providers = [CcBindingsFromRustInfo],
            aspects = [cc_bindings_from_rust_aspect],
        ),
        "config_hint": attr.label(
            doc = "Set by the cpp_api_from_rust macro; the generated config hint that must be attached to `crate`.",
            mandatory = False,
        ),
    },
)

def cpp_api_from_rust(name, crate, namespace = None, extra_cc_hdrs = [], extra_cc_srcs = [], **kwargs):
    """Generates C++ bindings for a Rust library.

    This macro automatically generates an aspect hint target named `<name>.hint`
    (e.g., `foo_cc.hint` if `name` is `foo_cc`) which passes the configuration
    below (`namespace`, `extra_cc_hdrs`, `extra_cc_srcs`) to the bindings
    generator. Add it to the `aspect_hints` attribute of the `rust_library`
    specified in `crate`:

    ```python
    rust_library(
        name = "foo",
        aspect_hints = [":foo_cc.hint"],
    )

    cpp_api_from_rust(
        name = "foo_cc",
        crate = ":foo",
        namespace = "foo",
    )
    ```

    If configuration is given but the hint is not attached to `crate`, analysis
    fails. Crates that only need a configuration for *transitively* generated
    bindings (no bindings target of their own) can use the standalone
    `cpp_api_from_rust_library_config` from
    `//bazel:cpp_api_from_rust_library_config.bzl`.

    Args:
        name: Name of the bindings target.
        crate: Rust library to generate bindings for.
        namespace: The top level C++ namespace of the generated bindings
            (defaults to the crate name).
        extra_cc_hdrs: C++ header files to be included in addition to the generated C++ bindings.
        extra_cc_srcs: C++ source files to be compiled in addition to the generated C++ bindings.
        **kwargs: Additional arguments to pass to the bindings rule.
    """
    hint_name = name + ".hint"
    hint_kwargs = {
        k: v
        for k, v in kwargs.items()
        if k in ("compatible_with", "restricted_to", "testonly", "visibility")
    }

    cc_bindings_from_rust_library_config(
        name = hint_name,
        namespace = namespace,
        extra_cc_hdrs = extra_cc_hdrs,
        extra_cc_srcs = extra_cc_srcs,
        **hint_kwargs
    )

    config_hint = ":" + hint_name if (namespace or extra_cc_hdrs or extra_cc_srcs) else None

    cc_bindings_from_rust(
        name = name,
        crate = crate,
        config_hint = config_hint,
        **kwargs
    )

cc_bindings_from_rs = cc_bindings_from_rust

def _cpp_api_from_rust_toolchain_bindings_impl(ctx):
    crate_name = ctx.attr.crate_name
    basename = ctx.label.name

    toolchain = find_toolchain(ctx)
    cc_toolchain = find_cpp_toolchain(ctx)
    feature_configuration = cc_common.configure_features(
        ctx = ctx,
        cc_toolchain = cc_toolchain,
    )

    dep_info, build_info, linkstamps = collect_deps(
        deps = [],
        proc_macro_deps = [],
        aliases = {},
    )

    # This will be a depset of all the .rlib/.rmeta files in the stdlib.
    srcs = toolchain.rust_std

    crate_info = rust_common.create_crate_info(
        name = crate_name,
        compile_data = depset(),
        edition = toolchain.default_edition,
        owner = ctx.label,
        srcs = depset(),
        type = "rlib",
    )

    compile_inputs, _, _, _, _, _ = collect_inputs(
        ctx = ctx,
        file = ctx.file,
        files = ctx.files,
        linkstamps = linkstamps,
        toolchain = toolchain,
        cc_toolchain = cc_toolchain,
        feature_configuration = feature_configuration,
        crate_info = crate_info,
        dep_info = dep_info,
        build_info = build_info,
        stamp = False,
        experimental_use_cc_common_link = False,
        lint_files = [],
    )

    args = _build_crubit_rustc_args(ctx, toolchain)

    env = {
        "CARGO_PKG_NAME": crate_name,
    }

    dep_bindings_infos = _get_dep_bindings_infos(ctx.attr)

    config = crate_name_to_library_config(aspect_hints = [], rust_infos = dep_bindings_infos)
    if ctx.attr.cpp_namespace:
        config["self"] = struct(namespace = ctx.attr.cpp_namespace)
        config[crate_name] = struct(namespace = ctx.attr.cpp_namespace)
    bindings_info, features, config, output_depset = _generate_bindings(
        ctx,
        dep_bindings_infos = dep_bindings_infos,
        # Hardcode renaming of generated C++ namespaces so they don't conflict with existing C++
        # namespaces.
        config = config,
        label = ctx.label,
        features = [],
        cli_flags = [],
        crate_name = crate_name,
        basename = basename,
        inputs = depset(transitive = [srcs, compile_inputs]),
        args = args,
        rustc_env = env,
        proto_crate_renames = {},
        self_rmeta = None,
        is_golden_test_override = False,
    )

    dep_variant_info = _compile_rs_out_file(ctx, ctx.attr, bindings_info.rust_file, crate_name, [])

    (extra_cc_hdrs, extra_cc_srcs) = get_additional_cc_hdrs_and_srcs([])

    cc_info, extra_cc_library_to_link = _make_cc_info_for_h_out_file(
        ctx,
        bindings_info.h_file,
        extra_cc_hdrs,
        extra_cc_srcs,
        cc_infos = [dep_variant_info.cc_info] + [
            dep_bindings_info.cc_info
            for dep_bindings_info in dep_bindings_infos
        ],
    )

    out_compiled = depset(
        [dep_variant_info.crate_info.output] +
        get_static_library_files(extra_cc_library_to_link),
    )

    self_info = CcBindingsFromRustInfo(
        cc_info = cc_info,
        crate_key = crate_name,
        encoded_crate_key = crate_name,
        headers = [bindings_info.h_file],
        features = features,
        target_args = _make_target_args(ctx.label, bindings_info.h_file, dep_bindings_infos),
        configuration = config,
        transitive_infos = depset(
            direct = dep_bindings_infos,
            transitive = [
                getattr(dep, "transitive_infos", depset())
                for dep in dep_bindings_infos
            ],
        ),
        extra_named_deps = depset(),
        config_hint_labels = [],
    )

    rust_bindings_from_cc_info = _make_round_trip_rust_bindings_info(
        label = ctx.label,
        headers = [bindings_info.h_file],
        dep_variant_info = None,
        dep_targets = ctx.attr.deps,
    )

    return [
        self_info,
        bindings_info,
        cc_info,
        rust_bindings_from_cc_info,
        OutputGroupInfo(out = output_depset, out_compiled = out_compiled),
    ]

cpp_api_from_rust_toolchain_bindings = rule(
    implementation = _cpp_api_from_rust_toolchain_bindings_impl,
    doc = "Rule for generating C++ bindings for Rust code that lives in the toolchain. Notably this includes std, core, and alloc.",
    attrs = private_common_attrs | {
        "crate_name": attr.string(
            doc = "The name of the Rust crate.",
            mandatory = True,
        ),
        "deps": attr.label_list(
            doc = "Dependencies needed to build the Rust sources generated by cc_bindings_from_rs.",
            mandatory = False,
        ),
        "cpp_namespace": attr.string(
            doc = "The namespace to use for the generated C++ bindings.",
            mandatory = False,
        ),
    },
    toolchains = [
        _RUST_TOOLCHAIN_TYPE,
        config_common.toolchain_type(_CC_BINDINGS_FROM_RS_TOOLCHAIN_TYPE, mandatory = False),
    ] + use_cpp_toolchain(),
    fragments = ["cpp"],
)
