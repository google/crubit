# Part of the Crubit project, under the Apache License v2.0 with LLVM
# Exceptions. See /LICENSE for license information.
# SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

"""Utility module for sharing logic between rules and aspects that generate Rust bindings from C++.
"""

load("@rules_rust//:version.bzl", RUST_VERSION = "VERSION")

# buildifier: disable=bzl-visibility
load("@rules_rust//rust/private:providers.bzl", "CrateInfo", "DepVariantInfo")

# buildifier: disable=bzl-visibility
load(
    "@rules_rust//rust/private:rustc.bzl",
    "rustc_compile_action",
)

# buildifier: disable=bzl-visibility
load(
    "@rules_rust//rust/private:utils.bzl",
    "can_use_metadata_for_pipelining",
)
load("@bazel_skylib//lib:collections.bzl", "collections")
load("@bazel_skylib//lib:structs.bzl", "structs")

_RUST_TOOLCHAIN_TYPE = Label("@rules_rust//rust:toolchain_type")

_extra_rustc_flags = [
    # b/540237308: Hide thunk symbols to avoid unnecessary GOT/PLT overhead.
    "-Zdefault-visibility=hidden",
    "-A",
    "unknown_lints",
    "-A",
    "mismatched_lifetime_syntaxes",
]

def _version_parts(version):
    major, minor = version.split(".")[0:2]
    return (int(major), int(minor))

def _rust_version_ge(version):
    """Checks if the rust version as at least the given major.minor version."""
    return _version_parts(RUST_VERSION) >= _version_parts(version)

def _get_crate_info(providers):
    for provider in providers:
        if hasattr(provider, "name"):
            return provider
    fail("Couldn't find a CrateInfo in the list of providers")

def _get_dep_info(providers):
    for provider in providers:
        if hasattr(provider, "direct_crates"):
            return provider
    fail("Couldn't find a DepInfo in the list of providers")

def _get_cc_info(providers):
    for provider in providers:
        if hasattr(provider, "linking_context"):
            return provider
    fail("Couldn't find a CcInfo in the list of providers")

def _filter_rustc_flags(flags):
    ALLOWED_PREFIXES = [
        # Flags that logically apply to the whole program.
        "-Ccode-model=",
    ]
    return [
        flag
        for flag in flags
        if any([
            flag.startswith(prefix)
            for prefix in ALLOWED_PREFIXES
        ])
    ]

def compile_rust(
        ctx,
        attr,
        src,
        extra_srcs,
        deps,
        crate_name,
        include_coverage,
        allow_lto = True,
        aliases = {},
        remap_path_prefix = {},
        extra_named_deps = depset(),
        compile_data = [],
        compile_data_targets = [],
        crate_features = [],
        rustc_flags = [],
        rustc_env = {},
        rustc_env_files = []):
    """Compiles a Rust source file.

    Args:
      ctx: The rule context.
      attr: The current rule's attributes.
      src: The source file to be compiled.
      extra_srcs: Additional source files to include in the crate.
      deps: depset[DepVariantInfo]: A depset of dependencies needed.
      crate_name: (string) crate name for naming the output files (.rlib, .rmeta...))
      include_coverage: (bool) Whether or not coverage information should be generated.
      allow_lto: (bool, optional) Whether to allow LTO
      aliases: (dict, optional) A dict of aliases to be passed to the rustc_compile_action.
      remap_path_prefix: (dict, optional) A dict of {symlink_file: source_path} to be remapped by rustc.
      extra_named_deps: (depset[AliasableDepInfo], optional) Extra dependencies with custom crate names used for the compilation of the generated bindings.
      compile_data: (list[File], optional) Additional files needed at compile time (e.g. for `include_str!`).
      compile_data_targets: (list[Target], optional) Targets from `compile_data` for `$(execpath ...)` expansion.
      crate_features: (list[str], optional) Features to enable via `--cfg feature="..."`.
      rustc_flags: (list[str], optional) Additional compiler flags to pass to `rustc`.
      rustc_env: (dict, optional) Environment variables to set when running rustc.
      rustc_env_files: (list[File], optional) Files containing additional environment variables for `rustc`.

    Returns:
      A DepVariantInfo provider.
    """
    toolchain = ctx.toolchains[_RUST_TOOLCHAIN_TYPE]

    output_hash = repr(hash(src.short_path))

    lib_name = "{prefix}{name}-{lib_hash}{extension}".format(
        prefix = "lib",
        name = crate_name,
        lib_hash = output_hash,
        extension = ".rlib",
    )

    rmeta_name = "{prefix}{name}-{lib_hash}{extension}".format(
        prefix = "lib",
        name = crate_name,
        lib_hash = output_hash,
        extension = ".rmeta",
    )

    lib = ctx.actions.declare_file(lib_name)

    rmeta = ctx.actions.declare_file(rmeta_name)

    metadata_supports_pipelining = can_use_metadata_for_pipelining(toolchain, "rlib")

    # TODO(b/336367148): We should inherit almost nothing from `attr`, but for now, at least, we
    # should omit the rustc_flags.
    attr_args = structs.to_dict(attr)
    if crate_features:
        attr_args["crate_features"] = collections.uniq(
            attr_args.get("crate_features", []) + crate_features,
        )
    if "rustc_flags" in attr_args or rustc_flags:
        attr_args["rustc_flags"] = _filter_rustc_flags(attr_args.get("rustc_flags", [])) + rustc_flags
    if rustc_env:
        attr_args["rustc_env"] = attr_args.get("rustc_env", {}) | rustc_env

    if _rust_version_ge("0.67"):
        srcs = [src] + extra_srcs
    else:
        srcs = depset([src] + extra_srcs)

    # Pass `(format_string, File)` tuples so `rules_rust` routes the symlink path through
    # `Args.add_all` and Bazel's path mapping (`--experimental_output_paths=strip`) rewrites
    # `bazel-out/<cfg>/bin/...` to `bazel-out/cfg/bin/...` to match the path passed to `rustc`.
    remapped_flags = []
    for symlink, source in remap_path_prefix.items():
        remapped_flags.append(("--remap-path-prefix=%s=" + source.replace("%", "%%"), symlink))

    remap_paths_files = []
    if remap_path_prefix:
        # Named after `src`, which is unique per target (unlike `crate_name`).
        # Only emitted when there are symlinked sources to remap, avoiding an empty FileWrite
        # action on targets without extra Rust sources.
        remap_paths_file = ctx.actions.declare_file(src.basename.removesuffix("." + src.extension) + ".remap_paths")
        ctx.actions.write(
            output = remap_paths_file,
            content = "\n".join(["{}={}".format(k.path, v) for k, v in remap_path_prefix.items()]),
        )
        remap_paths_files.append(remap_paths_file)

    providers = rustc_compile_action(
        ctx = ctx,
        attr = struct(**attr_args),
        toolchain = toolchain,
        crate_info_dict = dict(
            name = crate_name,
            type = "rlib",
            root = src,
            srcs = srcs,
            deps = deps.to_list(),
            proc_macro_deps = [],
            aliases = aliases,
            output = lib,
            metadata = rmeta,
            metadata_supports_pipelining = metadata_supports_pipelining,
            edition = "2024",
            is_test = False,
            rustc_env = rustc_env,
            rustc_env_files = rustc_env_files,
            compile_data = depset(remap_paths_files + compile_data),
            compile_data_targets = depset(compile_data_targets),
            owner = ctx.label,
        ),
        extra_named_deps = extra_named_deps,
        rust_flags = remapped_flags + _extra_rustc_flags,
        output_hash = output_hash,
        include_coverage = include_coverage,
        # LINT.IfChange
        allowed_unstable_rust_features = [
            # <internal link> start
            "allocator_api",
            "arbitrary_self_types",
            "cfg_sanitize",
            "custom_inner_attributes",
            "extern_types",
            "impl_trait_in_assoc_type",
            "negative_impls",
            "register_tool",
            # <internal link> end
        ],
        # LINT.ThenChange(//docs/overview/unstable_features.md)
    )

    crate_info = _get_crate_info(providers)
    extra_named_deps_list = extra_named_deps.to_list() if extra_named_deps else []
    if extra_named_deps_list:
        deps_list = deps.to_list()
        existing_dep_owners = {
            dep.crate_info.owner: True
            for dep in deps_list
            if dep.crate_info
        }
        existing_dep_names = {
            dep.crate_info.name: True
            for dep in deps_list
            if dep.crate_info
        }
        merged_aliases = dict(aliases)
        existing_alias_labels = {
            k.label: True
            for k in merged_aliases
        }
        extra_dep_variants = []
        for item in extra_named_deps_list:
            if not item.dep or not item.dep.owner:
                continue
            was_existing_dep = item.dep.owner in existing_dep_owners
            if not was_existing_dep:
                existing_dep_owners[item.dep.owner] = True
                extra_dep_variants.append(
                    DepVariantInfo(
                        crate_info = item.dep,
                        dep_info = None,
                        cc_info = None,
                        build_info = None,
                    ),
                )
            if item.dep.owner not in existing_alias_labels and not (
                was_existing_dep and item.name in existing_dep_names
            ):
                existing_alias_labels[item.dep.owner] = True
                merged_aliases[struct(label = item.dep.owner)] = item.name

        updated_crate_info = structs.to_dict(crate_info)
        updated_crate_info["deps"] = depset(
            direct = extra_dep_variants,
            transitive = [crate_info.deps],
        )
        updated_crate_info["aliases"] = merged_aliases
        crate_info = CrateInfo(**updated_crate_info)

    return DepVariantInfo(
        crate_info = crate_info,
        dep_info = _get_dep_info(providers),
        cc_info = _get_cc_info(providers),
        build_info = None,
    )
