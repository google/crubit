# Part of the Crubit project, under the Apache License v2.0 with LLVM
# Exceptions. See /LICENSE for license information.
# SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

"""Generates bindings for the toolchain headers."""

load("@rules_cc//cc/common:cc_common.bzl", "cc_common")
load("@rules_cc//cc/common:cc_info.bzl", "CcInfo")
load("@bazel_skylib//lib:collections.bzl", "collections")
load(
    "//rs_bindings_from_cc/bazel_support:providers.bzl",
    "AdditionalRustSrcsProviderInfo",
    "DepsForBindingsInfo",
    "RustToolchainHeadersInfo",
)
load(
    "//rs_bindings_from_cc/bazel_support:rust_bindings_from_cc_utils.bzl",
    "bindings_attrs",
    "generate_and_compile_bindings",
)

_RS_BINDINGS_FROM_CC_TOOLCHAIN_TYPE = Label("//rs_bindings_from_cc/bazel_support:toolchain_type")

def _has_suffix(input, suffixes):
    for suffix in suffixes:
        if input.short_path.endswith(suffix):
            return True
    return False

def _filter_headers_with_suffixes(input_list, suffixes):
    return [hdr for hdr in input_list if _has_suffix(hdr, suffixes)]

def _filter_headers_without_suffixes(input_list, suffixes):
    return [hdr for hdr in input_list if not _has_suffix(hdr, suffixes)]

def _add_prefix(strings, prefix):
    return [prefix + s for s in strings]

def _bindings_for_toolchain_headers_impl(ctx):
    toolchain = ctx.toolchains[_RS_BINDINGS_FROM_CC_TOOLCHAIN_TYPE]
    if toolchain == None:
        return RustToolchainHeadersInfo(headers = depset())
    toolchain = toolchain.rs_bindings_from_cc_toolchain_info
    builtin_headers = toolchain.builtin_headers

    stl_headers = depset([
        hdr
        for hdr in toolchain.stl_headers
        if "/c++/v1/" in hdr.path or "/usr/" in hdr.path
    ] + ctx.files.extra_hdrs)
    stl_cc_headers = [ctx.attr._stl[CcInfo].compilation_context.headers] if hasattr(ctx.attr, "_stl") else []

    # TODO(b/803417336): depset(...).to_list() is necessary to deduplicate header files.
    std_files = depset(transitive = stl_cc_headers + [stl_headers]).to_list()
    std_and_builtin_files = depset(builtin_headers, transitive = [stl_headers] + stl_cc_headers)

    prefixed_libcxx_hdrs = _add_prefix(ctx.attr.public_libcxx_hdrs, "c++/v1/")

    # The clang builtin headers also contain some libc++ headers. We consider those part of
    # the libc++ target, so we generate bindings for them.
    builtin_libcxx_files = _filter_headers_with_suffixes(builtin_headers, prefixed_libcxx_hdrs)
    builtin_nonstd_files = _filter_headers_without_suffixes(
        builtin_headers,
        ctx.attr.public_libcxx_hdrs,
    )

    target_args = depset(
        direct = [
            json.encode({
                "t": str(ctx.label),
                "h": [hdr.path for hdr in std_files + builtin_libcxx_files],
                "f": ["all", "no_impl_cxx_extern_type", "no_assume_lifetimes"],
            }),
            json.encode({
                "t": "//:_nothing_should_depend_on_private_builtin_hdrs",
                "h": [h.path for h in builtin_nonstd_files],
            }),
        ],
    )

    public_libcxx_files = _filter_headers_with_suffixes(std_files, prefixed_libcxx_hdrs)

    prefixed_libc_hdrs = []

    prefixed_libc_hdrs += _add_prefix(ctx.attr.public_libc_hdrs, "usr/include/")
    prefixed_libc_hdrs += _add_prefix(ctx.attr.public_libc_hdrs, "include/")
    public_libc_files = _filter_headers_with_suffixes(std_files, prefixed_libc_hdrs)

    header_includes = []
    for hdr in ctx.attr.public_libcxx_hdrs + ctx.attr.public_libc_hdrs:
        header_includes.append("-include")
        header_includes.append(hdr)
    extra_rs_srcs = []
    extra_rs_compile_data = []
    extra_rs_compile_data_targets = []
    extra_rs_deps = []
    extra_crate_features = []
    extra_rustc_flags = []
    extra_rustc_env = {}
    rustc_env_owners = {}
    extra_rustc_env_files = []
    for target in ctx.attr.extra_rs_srcs:
        if AdditionalRustSrcsProviderInfo in target:
            provider = target[AdditionalRustSrcsProviderInfo]
            for src in provider.srcs:
                extra_rs_srcs.extend([(f, provider.namespace_path) for f in src.files.to_list()])
            extra_rs_compile_data.extend([
                (f, provider.namespace_path)
                for f in getattr(provider, "compile_data", [])
            ])
            extra_rs_compile_data_targets.extend(getattr(provider, "compile_data_targets", []))
            extra_crate_features.extend(getattr(provider, "crate_features", []))
            extra_rustc_flags.extend(getattr(provider, "rustc_flags", []))
            for key, value in getattr(provider, "rustc_env", {}).items():
                if key in extra_rustc_env and extra_rustc_env[key] != value:
                    fail("In {}: extra_rs_srcs {} and {} set different `rustc_env` values for `{}`: {} vs {}".format(
                        ctx.label,
                        rustc_env_owners[key],
                        target.label,
                        key,
                        repr(extra_rustc_env[key]),
                        repr(value),
                    ))
                extra_rustc_env[key] = value
                rustc_env_owners[key] = target.label
            extra_rustc_env_files.extend(getattr(provider, "rustc_env_files", []))
            extra_rs_deps.extend(provider.deps)
            if hasattr(provider, "link_deps"):
                extra_rs_deps.extend(provider.link_deps)
            if provider.cc_deps:
                fail("toolchain_headers do not accept additional Rust cc_deps")
        else:
            extra_rs_srcs.extend([(f, "") for f in target.files.to_list()])
    public_hdrs = public_libc_files + public_libcxx_files + ctx.files.extra_hdrs
    extra_cc_deps = []
    if hasattr(ctx.attr, "_stl"):
        stl_compilation_context = ctx.attr._stl[CcInfo].compilation_context
    else:
        # In OSS, `stl_headers` comes from an external toolchain `filegroup`
        # (such as `@llvm_toolchain//:include`) with no `CcInfo`. Add each
        # external header's repository root to `quote_includes` for both
        # binding generation and `compile_cc` so repo-relative `#include`
        # directives resolve even when `rules_crubit` is an external module.
        external_hdr_roots = depset([
            (hdr.root.path + "/" + hdr.owner.workspace_root) if hdr.root.path else hdr.owner.workspace_root
            for hdr in public_hdrs
            if hdr.owner and hdr.owner.workspace_root
        ])
        stl_compilation_context = cc_common.create_compilation_context(
            quote_includes = external_hdr_roots,
        )
        extra_cc_deps = [CcInfo(compilation_context = stl_compilation_context)]

    attr = ctx.attr

    bindings_providers = generate_and_compile_bindings(
        ctx,
        attr,
        compilation_context = stl_compilation_context,
        public_hdrs = public_hdrs,
        header_includes = header_includes,
        action_inputs = std_and_builtin_files,
        target_args = target_args,
        extra_rs_srcs = extra_rs_srcs,
        extra_rs_compile_data = extra_rs_compile_data,
        extra_rs_compile_data_targets = collections.uniq(extra_rs_compile_data_targets),
        crate_features = collections.uniq(extra_crate_features),
        rustc_flags = extra_rustc_flags,
        rustc_env = extra_rustc_env,
        rustc_env_files = collections.uniq(extra_rustc_env_files),
        deps_for_cc_file = ctx.attr._deps_for_bindings[DepsForBindingsInfo].deps_for_cc_file + extra_cc_deps,
        deps_for_rs_file = depset(extra_rs_deps + ctx.attr._deps_for_bindings[DepsForBindingsInfo].deps_for_rs_file),
        # No `CcInfo` owns the toolchain headers, so the `_rust_api_impl.cc` compile owns them.
        extra_hdrs = public_hdrs,
        # The Crubit toolchain's `stl_headers` may come from a different crosstool flavor than the
        # active C++ toolchain's module map, so don't use module maps for this compile.
        compile_textually = True,
    )
    bindings_providers = list(bindings_providers)
    for p in list(bindings_providers):
        if hasattr(p, "dep_variant_info"):
            if p.dep_variant_info:
                bindings_providers.append(p.dep_variant_info.crate_info)
                bindings_providers.append(p.dep_variant_info.dep_info)
                bindings_providers.append(p.dep_variant_info.cc_info)
            break
    return [RustToolchainHeadersInfo(headers = std_and_builtin_files)] + bindings_providers

bindings_for_toolchain_headers = rule(
    implementation = _bindings_for_toolchain_headers_impl,
    attrs = bindings_attrs | {
        # Additional internal headers that are not part of the standard library. These headers will
        # receive bindings which are exposed along with the standard library bindings.
        # Everything inside these under should be hidden within namespace `crubit_cc_std_internal`.
        "extra_hdrs": attr.label_list(default = []),
        "public_libc_hdrs": attr.string_list(),
        "public_libcxx_hdrs": attr.string_list(),
        "extra_rs_srcs": attr.label_list(allow_files = True),
        # This isn't read directly by _bindings_for_toolchain_headers_impl, but is read by
        # rules_rust when compiling the generated and additional Rust source code.
        "crate_features": attr.string_list(),
        # TODO: b/421934470 - Fix uses of exec groups and re-enable AEG
        "_use_auto_exec_groups": attr.bool(default = False),
    },
    toolchains = [
        Label("@rules_rust//rust:toolchain_type"),
        Label("@bazel_tools//tools/cpp:toolchain_type"),
        config_common.toolchain_type(_RS_BINDINGS_FROM_CC_TOOLCHAIN_TYPE, mandatory = False),
    ],
    fragments = [
        "cpp",
    ],
)
