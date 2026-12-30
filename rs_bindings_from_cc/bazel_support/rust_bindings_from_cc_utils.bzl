# Part of the Crubit project, under the Apache License v2.0 with LLVM
# Exceptions. See /LICENSE for license information.
# SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

"""Utility module for sharing logic between rules and aspects that generate Rust bindings from C++.
"""

load("@rules_cc//cc/common:cc_common.bzl", "cc_common")
load("@rules_cc//cc/common:cc_info.bzl", "CcInfo")

# buildifier: disable=bzl-visibility
load("@rules_rust//rust/private:providers.bzl", "CrateInfo", "DepVariantInfo")

# buildifier: disable=bzl-visibility
load("@rules_rust//rust/private:rustc.bzl", "AliasableDepInfo")
load("@bazel_skylib//rules:common_settings.bzl", "BuildSettingInfo")
load(
    "//cc_bindings_from_rs/bazel_support:providers.bzl",
    "CcBindingsFromRustInfo",
)
load(
    "//common/bazel_support:cc_info_util.bzl",
    "get_static_library_files",
)
load("//rs_bindings_from_cc/bazel_support:compile_cc.bzl", "compile_cc")
load("//rs_bindings_from_cc/bazel_support:compile_rust.bzl", "compile_rust")
load("//rs_bindings_from_cc/bazel_support:encode_raw_string_as_crate_name.bzl", "encode_raw_string_as_crate_name")
load(
    "//rs_bindings_from_cc/bazel_support:generate_bindings.bzl",
    "escape_cpp_target_name",
    "generate_bindings",
)
load(
    "//rs_bindings_from_cc/bazel_support:providers.bzl",
    "GeneratedBindingsInfo",
    "RustBindingsFromCcInfo",
)
load("@bazel_tools//tools/cpp:toolchain_utils.bzl", "find_cpp_toolchain")

# Flags that turn Clang modules off. Precompiled `.pcm` files can't be loaded when one of them is
# passed ("modules semantics was enabled in precompiled file ... but is currently disabled").
_NO_MODULES_FLAGS = ["-fno-modules", "-fno-cxx-modules"]

def _per_file_copts(cc_toolchain, source_file, label):
    """Returns the `--per_file_copt`s that apply to the bindings action.

    Bazel adds the matching `--per_file_copt`s to the compile actions it creates itself (the
    `.pcm` header modules of the deps, `_rust_api_impl.cc`), but not to the bindings action, which
    is created with `cc_common.create_compile_action`. The bindings action must get the same flags,
    or it parses the headers in a different configuration than they are compiled in; with header
    modules, Clang then rejects the `.pcm`s ("configuration mismatch", b/582351896).

    Args:
      cc_toolchain: The C++ toolchain.
      source_file: The source file of the bindings action, which the regexes are matched against.
      label: The label of the target, which the regexes are also matched against.

    Returns:
      A list of flags; empty where `cc_common.per_file_copts` isn't available.
    """
    if not hasattr(cc_common, "per_file_copts"):
        return []
    return cc_common.per_file_copts(
        cc_toolchain = cc_toolchain,
        source_file = source_file,
        label = label,
    )

def _has_fno_modules(ctx, attr, per_file_copts):
    """Returns whether the bindings actions are passed a flag that turns modules off.

    The flags checked are the ones that both `generate_bindings` and `compile_cc` pass: the global
    `--copt`/`--cxxopt`s, the target's `copts`, and the matching `--per_file_copt`s.
    """
    flags = (
        ctx.fragments.cpp.copts + ctx.fragments.cpp.cxxopts + getattr(attr, "copts", []) +
        per_file_copts
    )
    return any([flag in flags for flag in _NO_MODULES_FLAGS])

def _may_use_header_modules(ctx, attr, compilation_context, compile_textually, per_file_copts):
    """Returns whether bindings generation may use header modules.

    Header modules are only actually used if the target also uses header modules (that is, its
    feature configuration enables `use_header_modules`).

    Args:
      ctx: The rule context.
      attr: The current rule's attributes.
      compilation_context: The compilation context of the headers to generate bindings for.
      compile_textually: The `compile_textually` argument of `generate_and_compile_bindings`.
      per_file_copts: The `--per_file_copt`s that apply to the bindings action.

    Returns:
      Whether bindings generation may use header modules.
    """
    if not ctx.attr._use_header_modules[BuildSettingInfo].value:
        return False

    # `rs_bindings_from_cc` gets the same `copts` as the `_rust_api_impl.cc` compile, so the same
    # reasons to compile it textually apply. (`extra_cpp_srcs` doesn't matter here, because
    # `layering_check` is off for bindings generation, see `_configure_features_for_bindings`.)
    if compile_textually or _has_fno_modules(ctx, attr, per_file_copts):
        return False

    # The header modules of `@abseil-cpp//absl/status` are built without `CRUBIT_OLD_STATUS`, so
    # they map `absl::Status` and `absl::StatusOr` to the new Rust types even if the target defines
    # `CRUBIT_OLD_STATUS`. Parse the headers from source instead, so that the define takes effect.
    # TODO(b/490215742): Remove this once no target defines `CRUBIT_OLD_STATUS`.
    for d in getattr(attr, "local_defines", []):
        if d == "CRUBIT_OLD_STATUS" or d.startswith("CRUBIT_OLD_STATUS="):
            return False
    return getattr(compilation_context, "_module_map", None) != None

def _configure_features_for_bindings(ctx, cc_toolchain, use_header_modules):
    """Returns the feature configuration for bindings generation.

    Args:
      ctx: The rule context.
      cc_toolchain: The C++ toolchain.
      use_header_modules: Whether to use the precompiled `.pic.pcm` header modules of the
        dependencies.

    Returns:
      The feature configuration.
    """
    if use_header_modules:
        # Use the precompiled `.pic.pcm` header modules of the dependencies, instead of parsing
        # tens of thousands of transitive headers from source.
        # - `"header_modules"` is unsupported because `rs_bindings_from_cc` shouldn't produce a
        #   `.pcm`.
        # - `"layering_check"` is omitted from `requested_features` (rather than added to
        #   `unsupported_features`, which would trigger `validate_layering_check_features`)
        #   because bindings generation may include transitive headers via `header_includes` and
        #   `extra_cpp_srcs`.
        requested_features = [f for f in ctx.features if f != "layering_check"]
        unsupported_features = ctx.disabled_features + ["header_modules"]
    else:
        requested_features = ctx.features
        unsupported_features = ctx.disabled_features + ["module_maps"]
    return cc_common.configure_features(
        ctx = ctx,
        cc_toolchain = cc_toolchain,
        requested_features = requested_features + ["compiler_param_file"],
        unsupported_features = unsupported_features + [
            # `rs_bindings_from_cc` parses its param file using GCC-style quoting
            # (see `ExpandParamfiles` in `rs_bindings_from_cc/cmdline.cc`), so
            # Windows-style quoting would corrupt arguments containing spaces.
            "windows_quoting_for_param_files",
        ],
    )

def generate_and_compile_bindings(
        ctx,
        attr,
        compilation_context,
        public_hdrs,
        header_includes,
        action_inputs,
        target_args,
        extra_rs_srcs,
        local_target_args = None,
        unstable_rust_features = [],
        deps_for_cc_file = [],
        deps_for_rs_file = depset(),
        extra_cc_compilation_action_inputs = [],
        extra_rs_bindings_from_cc_cli_flags = [],
        should_generate_bindings = True,
        aliases = {},
        additional_rust_srcs = depset(),
        extra_cpp_srcs = [],
        extra_named_deps = depset(),
        local_extra_named_deps = None,
        use_label_encoded_names_for_deps = False,
        extra_rs_compile_data = [],
        extra_rs_compile_data_targets = [],
        crate_features = [],
        rustc_flags = [],
        rustc_env = {},
        rustc_env_files = [],
        extra_hdrs = [],
        compile_textually = False,
        exported_cc_infos = [],
        support_cc_infos = [],
        format_generated_bindings = True):
    """Runs the bindings generator.

    Args:
      ctx: The rule context.
      attr: The current rule's attributes.
      compilation_context: The current compilation context.
      public_hdrs: A list of headers to be passed to the tool via the "--public_headers" flag.
      header_includes: A list of flags to be passed to the command line with "-include".
      action_inputs: A depset of inputs to the bindings generating action.
      target_args: A depset of strings, each one representing mapping of target to
                        its per-target arguments (headers, features, crate name) in json format.
      extra_rs_srcs: list[tuple[file, str]]: Additional source file and module path pairs for the Rust crate.
      local_target_args: An optional depset of per-target argument JSON strings passed only to this
        target's `rs_bindings_from_cc` invocation (e.g. from `cpp_deps`), and not exported in
        `RustBindingsFromCcInfo.target_args` to dependents.
      unstable_rust_features: list[str]: List of unstable rustc features to enable via `#![feature(...)]`.
      deps_for_cc_file: list[CcInfo]: CcInfos needed by the generated C++ source file.
      deps_for_rs_file: depset[DepVariantInfo]: DepVariantInfos needed by the generated Rust source file.
      extra_cc_compilation_action_inputs: A list of input files for the C++ compilation action.
      extra_rs_bindings_from_cc_cli_flags: CLI flags to pass to `rs_bindings_from_cc`, in addition
                                           to the flags that are passed by the build rule.
      should_generate_bindings: Whether this target should get actual bindings generated
        (for example because it has public headers), or it should only propagate its metadata
        (for example when the bindings are generated by protoc).
      aliases: (dict, optional) A dict of aliases to be passed to the rustc_compile_action.
      additional_rust_srcs: A depset of additional source files to be included in the generated
        Rust bindings.
      extra_cpp_srcs: list[File]: Additional C++ source files to concatenate to the generated C++ bindings.
      extra_named_deps: depset[AliasableDepInfo]: Extra dependencies with custom crate names.
      local_extra_named_deps: An optional depset of AliasableDepInfo passed only to this target's
        `compile_rust` invocation (e.g. from `cpp_deps`), and not exported in
        `RustBindingsFromCcInfo.extra_named_deps` to dependents.
      use_label_encoded_names_for_deps: Whether to use label-encoded crate names for deps.
      extra_rs_compile_data: list[tuple[file, str]]: Files (and the module path of the
        `extra_rs_srcs` which may use them) that must be available when compiling the Rust crate,
        e.g. for `include_str!` or `include_bytes!`.
      extra_rs_compile_data_targets: list[Target]: Targets from `compile_data` for `$(execpath ...)`
        expansion in `rustc_flags` and `rustc_env`.
      crate_features: list[str]: Crate features to enable via `--cfg feature="..."`.
      rustc_flags: list[str]: Additional compiler flags to pass to `rustc`.
      rustc_env: dict[str, str]: Environment variables to set when compiling the Rust crate.
      rustc_env_files: list[File]: Files containing additional environment variables for `rustc`.
      extra_hdrs: list[File]: Additional headers owned by the `_rust_api_impl.cc` compile itself
        (not already owned by a `CcInfo` in `deps_for_cc_file`), such as the headers of
        `bindings_for_toolchain_headers` or the synthetic empty header for headerless targets. When
        module maps are on, they belong to the module map of the `_rust_api_impl.cc` compile.
      compile_textually: Whether to compile `_rust_api_impl.cc` without module maps (and so without
        precompiled header modules or `layering_check`), regardless of the other conditions below.
        `bindings_for_toolchain_headers` sets this because the Crubit toolchain's `stl_headers` may
        come from a different crosstool flavor than the active C++ toolchain's module map.
      exported_cc_infos: list[CcInfo]: CcInfos whose module maps the `_rust_api_impl.cc` of a
        direct dependent may use (usually just the C++ target itself). They are exported one level
        through `RustBindingsFromCcInfo.cc_info`.
      support_cc_infos: list[CcInfo]: This target's `cpp_deps` and the
        `support_cc_info` of its bindings deps. They are exported transitively through
        `RustBindingsFromCcInfo.support_cc_info` and `RustBindingsFromCcInfo.cc_info`.
      format_generated_bindings: Whether to format generated `*_rust_api_impl.cc` and
        `*_rust_api.rs` files with `clang-format` and `rustfmt`.
    Returns:
      A RustBindingsFromCcInfo containing the result of the compilation of the generated source
      files, as well a GeneratedBindingsInfo provider containing the generated source files.
    """

    # Exports the module maps of `support_cc_infos` transitively, and nothing else.
    support_cc_info = cc_common.merge_cc_infos(direct_cc_infos = support_cc_infos)

    if not should_generate_bindings:
        return [
            RustBindingsFromCcInfo(
                cc_info = cc_common.merge_cc_infos(
                    direct_cc_infos = exported_cc_infos + [support_cc_info],
                    cc_infos = deps_for_cc_file,
                ),
                support_cc_info = support_cc_info,
                dep_variant_info = None,
                pass_through_dep_variant_infos = deps_for_rs_file,
                target_args = target_args,
                namespaces = None,
                additional_rust_srcs = additional_rust_srcs,
                extra_named_deps = extra_named_deps,
            ),
        ]

    cc_toolchain = find_cpp_toolchain(ctx)
    per_file_copts = _per_file_copts(cc_toolchain, public_hdrs[0], ctx.label)

    use_header_modules = _may_use_header_modules(
        ctx,
        attr,
        compilation_context,
        compile_textually,
        per_file_copts,
    )
    feature_configuration_for_bindings = _configure_features_for_bindings(
        ctx,
        cc_toolchain,
        use_header_modules,
    )
    if use_header_modules and not cc_common.is_enabled(
        feature_configuration = feature_configuration_for_bindings,
        feature_name = "use_header_modules",
    ):
        # The target doesn't use header modules, for example because it is built with
        # `features = ["-use_header_modules"]` (as the Kythe extractor does), or because the
        # toolchain doesn't support them. Handle it exactly as if header modules were disabled.
        use_header_modules = False
        feature_configuration_for_bindings = _configure_features_for_bindings(
            ctx,
            cc_toolchain,
            use_header_modules,
        )

    cc_output, rs_output, error_report_output = generate_bindings(
        ctx = ctx,
        attr = attr,
        cc_toolchain = cc_toolchain,
        feature_configuration = feature_configuration_for_bindings,
        compilation_context = compilation_context,
        public_hdrs = public_hdrs,
        header_includes = header_includes,
        action_inputs = action_inputs,
        target_args = target_args if local_target_args == None else depset(
            transitive = [target_args, local_target_args],
        ),
        extra_rs_srcs = extra_rs_srcs,
        extra_cpp_srcs = extra_cpp_srcs,
        unstable_rust_features = unstable_rust_features,
        extra_rs_bindings_from_cc_cli_flags = extra_rs_bindings_from_cc_cli_flags,
        use_header_modules = use_header_modules,
        per_file_copts = per_file_copts,
        format_generated_bindings = format_generated_bindings,
    )

    # Relocate the rs files so that they can be read by rustc using relative paths.
    extra_rs_srcs_relocated = []
    remap_paths = {}
    relocated_paths = {}
    for (file, ns_path) in extra_rs_srcs:
        file_path = file.path
        if ns_path:
            file_path = ns_path.replace("::", "/") + "/" + file_path
        new_file = ctx.actions.declare_file(file_path, sibling = rs_output)
        ctx.actions.symlink(output = new_file, target_file = file)
        extra_rs_srcs_relocated.append(new_file)
        remap_paths[new_file] = file.path
        relocated_paths[file_path] = new_file

    # Create symlinks to the compile data alongside the symlinked rs files, so that paths relative
    # to the rs files (e.g. in `include_str!("data.txt")`) resolve the same way they would in the
    # source tree. The original files are not moved.
    #
    # The root-relative path is used (rather than `file.path`) so that symlinks to generated compile
    # data (e.g. the output of a `genrule`) are placed next to the handwritten sources that use it.
    compile_data_relocated = []
    for (file, ns_path) in extra_rs_compile_data:
        file_path = file.path
        if file.root.path:
            file_path = file_path.removeprefix(file.root.path + "/")
        if ns_path:
            file_path = ns_path.replace("::", "/") + "/" + file_path
        new_file = relocated_paths.get(file_path)
        if new_file == None:
            new_file = ctx.actions.declare_file(file_path, sibling = rs_output)
            ctx.actions.symlink(output = new_file, target_file = file)
            relocated_paths[file_path] = new_file
        compile_data_relocated.append(new_file)

    # We use a separate feature_configuration for the clang compile action as the feature
    # configuration for bindings generation needs to use a param file. The clang wrapper script
    # however does not handle param files well today (b/326976757).
    #
    # By default, we disable only `"header_modules"` (the module producer feature) so that
    # `_rust_api_impl.cc` does not compile a redundant `.pcm` for the headers it owns (`extra_hdrs`;
    # for standard `cc_library` targets via `rust_bindings_from_cc_aspect`, the target's headers are
    # already owned by `target[CcInfo]` in `deps_for_cc_file`), while keeping `"module_maps"` and
    # `"use_header_modules"` enabled so it can consume precompiled `.pcm` header modules from
    # `target` and its dependencies.
    # `"module_maps"` is disabled instead, so that `_rust_api_impl.cc` is compiled textually as it
    # was before header modules were consumed here, when:
    # - The caller asks for it (`compile_textually`, see the docstring).
    # - `-fno-modules` (or `-fno-cxx-modules`) is passed. The `_rust_api_impl.cc` compile inherits
    #   the target's `copts` and the global `--copt`/`--cxxopt`s, and precompiled header modules
    #   cannot be loaded with these flags.
    # - `extra_cpp_srcs` is non-empty. Handwritten C++ (e.g. `rust_api_from_cpp(cpp_srcs=...)`) is
    #   concatenated into `_rust_api_impl.cc`. That code was never checked by `layering_check`
    #   (which needs `"module_maps"`), and may include headers of transitive deps.
    #   TODO(b/573160050): Remove this case once `cpp_srcs` users declare their includes in
    #   `cpp_deps`.
    compile_textually = (
        compile_textually or extra_cpp_srcs or _has_fno_modules(ctx, attr, per_file_copts)
    )
    feature_configuration_for_cc_compile = cc_common.configure_features(
        ctx = ctx,
        cc_toolchain = cc_toolchain,
        requested_features = ctx.features,
        unsupported_features = ctx.disabled_features + (
            ["module_maps"] if compile_textually else ["header_modules"]
        ),
    )

    # TODO(b/216587072): Remove this hacky escaping and use the import! macro once available
    crate_name = escape_cpp_target_name(ctx.label.package, ctx.label.name)

    # Compile the "_rust_api_impl.cc" file
    cc_info, impl_library_to_link = compile_cc(
        ctx,
        attr,
        cc_toolchain,
        feature_configuration_for_cc_compile,
        cc_output,
        deps_for_cc_file,
        extra_cc_compilation_action_inputs,
        extra_hdrs = extra_hdrs,
    )

    # Compile the "_rust_api.rs" file together with extra_rs_srcs.
    dep_variant_info = compile_rust(
        ctx,
        attr,
        rs_output,
        extra_rs_srcs_relocated,
        depset(
            direct = [
                # Bindings depend on the thunks at link time.
                DepVariantInfo(
                    cc_info = cc_info,
                    dep_info = None,
                    crate_info = None,
                    build_info = None,
                ),
            ],
            transitive = [deps_for_rs_file],
        ),
        crate_name,
        # TODO(b/323116926) For now, we don't generate baseline_coverage.dat for generated rust
        # bindings, because the baseline_coverage.dat this compile action generates conflicts with
        # the .dat file with the underlying cc_library. Once bazel supports baseline_coverage.dat
        # for aspects, we can remove this option.
        include_coverage = False,
        aliases = aliases,
        remap_path_prefix = remap_paths,
        extra_named_deps = extra_named_deps if local_extra_named_deps == None else depset(
            transitive = [extra_named_deps, local_extra_named_deps],
        ),
        compile_data = compile_data_relocated + [file for (file, _) in extra_rs_compile_data],
        compile_data_targets = extra_rs_compile_data_targets,
        crate_features = crate_features,
        rustc_flags = rustc_flags,
        rustc_env = rustc_env,
        rustc_env_files = rustc_env_files,
    )

    if use_label_encoded_names_for_deps:
        name = encode_raw_string_as_crate_name(str(dep_variant_info.crate_info.owner))
    else:
        name = dep_variant_info.crate_info.name

    self_extra_named_deps = depset(
        direct = [make_aliasable_dep_info(name = name, dep = dep_variant_info.crate_info)],
        transitive = [extra_named_deps],
    )

    # The headers, header modules, and linking information of the impl and its deps flow to
    # dependents as non-exported deps. Only `exported_cc_infos` (one level) and `support_cc_info`
    # (transitively) export their module maps, so that a dependent's `_rust_api_impl.cc` doesn't
    # receive a module map for every target in the bindings dependency graph.
    merged_cc_info = cc_common.merge_cc_infos(
        direct_cc_infos = exported_cc_infos + [support_cc_info],
        cc_infos = [cc_info, dep_variant_info.cc_info],
    )

    all_additional_rust_srcs = depset(
        direct = [file for (file, _) in extra_rs_srcs],
        transitive = [additional_rust_srcs],
    )

    return [
        RustBindingsFromCcInfo(
            cc_info = merged_cc_info,
            support_cc_info = support_cc_info,
            dep_variant_info = dep_variant_info,
            target_args = target_args,
            namespaces = None,
            pass_through_dep_variant_infos = depset(),
            additional_rust_srcs = all_additional_rust_srcs,
            extra_named_deps = self_extra_named_deps,
        ),
        GeneratedBindingsInfo(
            cc_file = cc_output,
            rust_file = rs_output,
            error_report_file = error_report_output,
        ),
        OutputGroupInfo(
            out = depset([x for x in [
                cc_output,
                rs_output,
                error_report_output,
            ] if x != None]),
            out_compiled = depset(
                [dep_variant_info.crate_info.output] +
                get_static_library_files(impl_library_to_link),
            ),
        ),
        # The C++ bindings of the generated Rust bindings are the original C++ file.
        CcBindingsFromRustInfo(
            cc_info = dep_variant_info.cc_info,
            crate_key = crate_name,
            encoded_crate_key = name,
            extra_named_deps = self_extra_named_deps,
            headers = public_hdrs,
            features = [],
            target_args = target_args,
            configuration = None,
            transitive_infos = depset(),
            # The hand-written Rust in the crate has no C++ declarations.
            additional_rust_srcs = all_additional_rust_srcs,
        ),
    ]

bindings_attrs = {
    "_cc_toolchain": attr.label(
        default = Label("@bazel_tools//tools/cpp:current_cc_toolchain"),
    ),
    "_deps_for_bindings": attr.label(
        doc = "Dependencies that are needed to compile the generated .cc and .rs file.",
        default = Label("//rs_bindings_from_cc/bazel_support:deps_for_bindings"),
    ),
    "_clang_format": attr.label(
        default = Label("@llvm_toolchain//:clang-format"),
        executable = True,
        allow_single_file = True,
        cfg = "exec",
    ),
    "_rustfmt": attr.label(
        default = Label("@rules_rust//tools/upstream_wrapper:rustfmt"),
        executable = True,
        allow_single_file = True,
        cfg = "exec",
    ),
    "_rustfmt_cfg": attr.label(
        default = Label("//:rustfmt.toml"),
        allow_single_file = True,
    ),
    # TODO(hlopko): Either 1) remove the unneeded `_error_format` and
    # `_extra_rustc_flags` attributes below *or* 2) actually start using them
    # (both for `rs_bindings_from_cc` and for `cc_bindings_from_rs`).
    "_error_format": attr.label(
        default = Label("@rules_rust//:error_format"),
    ),
    "_extra_rustc_flag": attr.label(
        default = Label("@rules_rust//:extra_rustc_flag"),
    ),
    "_extra_rustc_flags": attr.label(
        default = Label("@rules_rust//:extra_rustc_flags"),
    ),
    "_process_wrapper": attr.label(
        default = Label("@rules_rust//util/process_wrapper"),
        executable = True,
        allow_single_file = True,
        cfg = "exec",
    ),
    "_generate_error_report": attr.label(
        default = Label("//rs_bindings_from_cc/bazel_support:generate_error_report"),
    ),
    "_lazy_import_alien_decls": attr.label(
        default = Label("//rs_bindings_from_cc/bazel_support:lazy_import_alien_decls"),
    ),
    "_skip_dependency_function_bodies": attr.label(
        default = Label("//rs_bindings_from_cc/bazel_support:skip_dependency_function_bodies"),
    ),
    "_use_header_modules": attr.label(
        default = Label("//rs_bindings_from_cc/bazel_support:use_header_modules"),
    ),
    "_is_golden_test": attr.label(
        default = Label("//common/bazel_support:is_golden_test"),
    ),
    "_globally_enabled_features": attr.label(
        default = Label("//common/bazel_support:globally_enabled_features"),
    ),
    "_crubit_feature_denylists": attr.label(
        default = Label("//features/denylists:supported_feature_denylists"),
    ),
    "_template_blocklist_path_regex": attr.label(
        default = Label("//common/bazel_support:template_blocklist_path_regex"),
    ),
    "_verbose_log_targets": attr.label(
        default = Label("//common/bazel_support:verbose_log_targets"),
    ),
    "_use_label_encoded_names_for_deps": attr.label(
        default = Label("//common/bazel_support:use_label_encoded_names_for_deps"),
    ),
    "_legacy_mangling_allowlist": attr.label(
        default = Label("//rs_bindings_from_cc/bazel_support:legacy_mangling_allowlist"),
    ),
}

def get_alias_owner_label(target):
    """Returns the owner label that `rules_rust` resolves an alias key target to.

    Matches `rules_rust`'s `collect_deps` resolution: `target[CrateInfo].owner` when `target`
    provides `CrateInfo` (e.g. a `rust_library` or `rust_api_from_cpp` target), and `target.label`
    otherwise (e.g. a `cc_library` target).
    """
    if CrateInfo in target:
        return target[CrateInfo].owner
    return target.label

def make_aliasable_dep_info(name, dep):
    """Constructs an AliasableDepInfo provider with an immutable CrateInfo.

    This is a helper to avoid loading AliasableDepInfo directly in other files
    (which violates bzl-visibility rules) and to omit mutable list/dict fields
    from CrateInfo so the AliasableDepInfo is immediately immutable when added
    to a depset under --incompatible_always_check_depset_elements.

    Args:
        name: The alias name.
        dep: The dependency CrateInfo.

    Returns:
        An AliasableDepInfo provider.
    """
    return AliasableDepInfo(
        name = name,
        dep = CrateInfo(
            name = dep.name,
            type = dep.type,
            output = dep.output,
            metadata = dep.metadata,
            metadata_supports_pipelining = dep.metadata_supports_pipelining,
            owner = dep.owner,
        ),
    )
