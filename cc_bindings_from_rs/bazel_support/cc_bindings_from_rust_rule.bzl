# Part of the Crubit project, under the Apache License v2.0 with LLVM
# Exceptions. See /LICENSE for license information.
# SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

"""`cc_bindings_from_rust` rule."""

load("@rules_cc//cc/common:cc_common.bzl", "cc_common")
load("@rules_cc//cc/common:cc_helper.bzl", "cc_helper")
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
    "AliasableDepInfo",
    "ExtraRustcFlagsInfo",
    "collect_deps",
    "collect_inputs",
    "construct_arguments",
)

# buildifier: disable=bzl-visibility
load(
    "@rules_rust//rust/private:utils.bzl",
    "find_toolchain",
)
load("@bazel_skylib//rules:common_settings.bzl", "BuildSettingInfo")
load(
    "//cc_bindings_from_rs/bazel_support:cc_bindings_from_rust_cli_flag_aspect_hint.bzl",
    "CcBindingsFromRustCliFlagInfo",
    "collect_cc_bindings_from_rust_cli_flags",
)
load(
    "//cc_bindings_from_rs/bazel_support:cc_bindings_from_rust_library_config_aspect_hint.bzl",
    "CcBindingsFromRustLibraryConfigInfo",
    "cc_bindings_from_rust_library_config",
    "crate_name_to_library_config",
    "get_additional_cc_hdrs_and_srcs",
)
load(
    "//cc_bindings_from_rs/bazel_support:providers.bzl",
    "CcBindingsFromRustInfo",
    "GeneratedBindingsInfo",
)
load(
    "//common/bazel_support:cc_info_util.bzl",
    "get_static_library_files",
)
load(
    "//features:crubit_feature_hint.bzl",
    "CrubitFeaturesInfo",
    "find_crubit_features",
    "find_denied_crubit_features",
)
load(
    "//features:global_features.bzl",
    "SUPPORTED_FEATURES",
)
load(
    "//rs_bindings_from_cc/bazel_support:compile_rust.bzl",
    "compile_rust",
)
load(
    "//rs_bindings_from_cc/bazel_support:encode_raw_string_as_crate_name.bzl",
    "encode_raw_string_as_crate_name",
)
load(
    "//rs_bindings_from_cc/bazel_support:providers.bzl",
    "RustBindingsFromCcInfo",
)

load("@bazel_tools//tools/cpp:toolchain_utils.bzl", "find_cpp_toolchain", "use_cpp_toolchain")

_RUST_TOOLCHAIN_TYPE = Label("@rules_rust//rust:toolchain_type")
_CC_BINDINGS_FROM_RS_TOOLCHAIN_TYPE = Label("//cc_bindings_from_rs/bazel_support:toolchain_type")

# Targets which do not receive C++ bindings at all.
targets_to_remove = [
]

def _encode_crate_key(crate_info, legacy_mangling_allowlist):
    """Returns the label-encoded crate name for `crate_info`, or its plain name if exempt."""
    owner_str = str(crate_info.owner)
    if crate_info.owner in legacy_mangling_allowlist or owner_str.endswith("/support/cc_std:cc_std"):
        return crate_info.name
    return encode_raw_string_as_crate_name(owner_str)

def _dep_crate_key(dep_bindings_info, use_label_encoded_names_for_deps):
    return dep_bindings_info.encoded_crate_key if use_label_encoded_names_for_deps else dep_bindings_info.crate_key

def _aliasable_dep_to_file(aliasable_dep):
    crate_info = aliasable_dep.dep
    if crate_info.metadata and getattr(crate_info, "metadata_supports_pipelining", True):
        return crate_info.metadata
    return crate_info.output

def _aliasable_dep_to_extern_flag(aliasable_dep):
    return "--extern={}={}".format(aliasable_dep.name, _aliasable_dep_to_file(aliasable_dep).path)

def _crates_to_aliasable_deps(crates, legacy_mangling_allowlist):
    """Wraps each non-proc-macro `CrateInfo` in an `AliasableDepInfo` under its encoded name.

    `crates` may contain either bare `CrateInfo`s or `AliasableDepInfo`s (as found in
    `DepInfo.transitive_crates`); the latter are unwrapped first.
    """
    result = []
    for raw in crates:
        c = raw.dep if hasattr(raw, "dep") else raw
        if "proc-macro" not in (c.type, getattr(c, "wrapped_crate_type", None)):
            result.append(AliasableDepInfo(
                name = _encode_crate_key(c, legacy_mangling_allowlist),
                dep = c,
            ))
    return result

def _collect_dep_extra_named_deps(target, attr, dep_info, legacy_mangling_allowlist):
    """Returns a depset of `AliasableDepInfo`s for every Rust crate reachable from `target`'s deps."""
    direct = []
    transitive = []

    for dep in getattr(attr, "deps", []) + getattr(attr, "cc_deps", []):
        if CcBindingsFromRustInfo in dep:
            transitive.append(dep[CcBindingsFromRustInfo].extra_named_deps)
        elif RustBindingsFromCcInfo in dep and dep[RustBindingsFromCcInfo].dep_variant_info != None:
            transitive.append(getattr(dep[RustBindingsFromCcInfo], "extra_named_deps", depset()))
        elif CrateInfo in dep:
            direct.extend(_crates_to_aliasable_deps(
                [dep[CrateInfo]] + dep[DepInfo].transitive_crates.to_list(),
                legacy_mangling_allowlist,
            ))
    return depset(direct = direct, transitive = transitive)

def _make_target_args(label, h_file, dep_bindings_infos):
    # Mark the headers as being owned by the (bindings for the) crate, so that
    # rs_bindings_from_cc doesn't assume that they're owned by the current target or
    # that they don't have bindings.
    return depset(
        direct = [
            json.encode({
                "t": str(label),
                "h": [h_file.path],
                # Note: the feature set is a lie, crubit won't run on this target.
                # The "pun" we're relying on is that Crubit will think that
                # "everything will get bindings if I run rs_bindings_from_cc on it".
                # In fact, we _won't_ run rs_bindings_from_cc on it, but everything "will
                # get bindings" because it was originally defined in Rust to begin with.
                # TODO(jeanpierreda): Maybe define an assume_bindings/round_trip feature?
                "f": ["all"],
            }),
        ],
        transitive = [dep.target_args for dep in dep_bindings_infos],
    )

def _get_dep_bindings_infos(attr):
    """Returns `CcBindingsFromRustInfo`s of direct, non-transitive dependencies.

    Only information about direct, non-transitive dependencies is needed,
    because bindings for the public APIs may need to refer to types from
    such dependencies (e.g. `fn foo(param: TypeFromDirectDependency)`),
    but they cannot refer to types from transitive dependencies.

    Args:
      attr: The rule attributes.

    Returns:
      A list of `CcBindingsFromRustInfo`s of all the direct, non-transitive Rust
      dependencies (dependencies of the Rust crate being used as input for
      `cc_bindings_from_rs`).
    """
    return [
        dep[CcBindingsFromRustInfo]
        for dep in getattr(attr, "deps", []) + getattr(attr, "cc_deps", [])
        if CcBindingsFromRustInfo in dep
    ]

def _target_name_to_include_guard(label):
    return "".join([
        c if c.isalnum() else "_"
        for c in (label.package + "/" + label.name).upper().elems()
    ])

def _get_dirname(file):
    return file.dirname

def _add_rustc_lib_env(ctx, tool_args):
    """Configures `LD_LIBRARY_PATH` via process_wrapper `--subst` for `rustc_lib`.

    Needed in Bazel where `rustc_private` dynamically links against `librustc_driver`
    (statically linked internally). Passing the directory via `--subst` lets Bazel path
    mapping rewrite it instead of baking an output-root path into the action environment.

    Args:
      ctx: The rule context.
      tool_args: `Args` object for process_wrapper flags before `--`.

    Returns:
      A dictionary of environment variables to merge into the action environment.
    """
    rust_toolchain = ctx.toolchains[_RUST_TOOLCHAIN_TYPE]
    rustc_lib = rust_toolchain.rustc_lib.to_list() if rust_toolchain != None else []
    if not rustc_lib:
        return {}
    tool_args.add_all(
        [rustc_lib[0]],
        before_each = "--subst",
        format_each = "rustc_lib_dir=%s",
        map_each = _get_dirname,
        expand_directories = False,
    )
    return {"LD_LIBRARY_PATH": "${rustc_lib_dir}"}

def _get_crate_dirname(crate):
    """A helper macro for getting the directory name of the current crate's output path.

    This must be a function because `map_each` does not accept a lambda.

    Args:
        crate (CrateInfo|AliasableDepInfo): A CrateInfo or an AliasableDepInfo provider

    Returns:
        str: The directory name of the the output File that will be produced.
    """
    if hasattr(crate, "dep"):
        return _aliasable_dep_to_file(crate).dirname
    return crate.output.dirname

def _build_crubit_rustc_args(ctx, toolchain, original_args = None, dep_info = None, dep_extra_named_deps = depset()):
    """Builds the subset of rustc arguments supported by `cc_bindings_from_rs`.

    Args:
      ctx: The rule context.
      toolchain: The Rust toolchain.
      original_args: Optional arguments from `construct_arguments` (for crate targets).
      dep_info: Optional `DepInfo` whose direct and transitive crates provide `-Ldependency=`.
      dep_extra_named_deps: Additional `AliasableDepInfo`s whose directories go in `-Ldependency=`.

    Returns:
      A struct with `process_wrapper_flags`, `rustc_flags`, and `supports_path_mapping`.
    """
    rustc_flags = ctx.actions.args()
    rustc_flags.add_all(
        toolchain.rust_std,
        before_each = "-L",
        map_each = _get_dirname,
        uniquify = True,
    )
    rustc_flags.add(toolchain.target_flag_value, format = "--target=%s")
    if dep_info != None:
        crates = depset(
            transitive = [
                dep_info.direct_crates,
                dep_info.transitive_crates,
                dep_extra_named_deps,
            ],
        )
        rustc_flags.add_all(
            crates,
            map_each = _get_crate_dirname,
            uniquify = True,
            format_each = "-Ldependency=%s",
        )
    supports_path_mapping = (
        getattr(original_args, "supports_path_mapping", False) if original_args != None else True
    )
    if toolchain._toolchain_generated_sysroot:
        sysroot_anchor = getattr(toolchain, "sysroot_anchor", None)
        if sysroot_anchor != None:
            rustc_flags.add_all(
                [sysroot_anchor],
                map_each = _get_dirname,
                format_each = "--sysroot=%s",
            )
        else:
            rustc_flags.add(toolchain.sysroot, format = "--sysroot=%s")
            supports_path_mapping = False
    return struct(
        process_wrapper_flags = (
            original_args.process_wrapper_flags if original_args != None else ctx.actions.args()
        ),
        rustc_flags = rustc_flags,
        supports_path_mapping = supports_path_mapping,
    )

def _additional_rust_srcs(dep):
    """Returns the hand-written Rust sources of the C++ libraries' Rust crates `dep` brings in.

    Their items have no C++ declarations, so the C++ bindings of a crate that depends on `dep`
    must not name them. A C++ library in `cc_deps` provides its own through
    `RustBindingsFromCcInfo`. Any other dependency provides, through `CcBindingsFromRustInfo`,
    those of every `rust_api_from_cpp` crate among itself and its transitive dependencies, since
    a crate can re-export such an item (as `pub use`) to its dependents.

    Args:
      dep: A direct dependency of the crate.

    Returns:
      A depset of Files.
    """
    if RustBindingsFromCcInfo in dep:
        return dep[RustBindingsFromCcInfo].additional_rust_srcs
    if CcBindingsFromRustInfo in dep:
        return getattr(dep[CcBindingsFromRustInfo], "additional_rust_srcs", None) or depset()
    return depset()

def _optional_executable(target):
    """Returns the executable File for a formatter target, or None if empty."""
    files_to_run = target[DefaultInfo].files_to_run
    if files_to_run.executable != None:
        return files_to_run.executable
    files = target[DefaultInfo].files.to_list()
    return files[0] if files else None

def _optional_tool(target):
    """Returns a tool entry for ctx.actions.run, or None if the target is empty."""
    files_to_run = target[DefaultInfo].files_to_run
    if files_to_run.executable != None:
        return files_to_run
    files = target[DefaultInfo].files.to_list()
    return files[0] if files else None

def _generate_bindings(ctx, dep_bindings_infos, config, label, features, cli_flags, crate_name, basename, inputs, args, rustc_env, proto_crate_renames, self_rmeta, dep_extra_named_deps = depset(), use_label_encoded_names_for_deps = False, is_golden_test_override = None, target_denied_features = [], ignore_symbols_from_files = []):
    """Invokes the `cc_bindings_from_rs` tool to generate C++ bindings for a Rust crate.

    Args:
      ctx: The rule context.
      dep_bindings_infos: `CcBindingsFromRustInfo`s of direct, non-transitive dependencies.
      config: Configuration for `cc_bindings_from_rs`.
      label: The label of the target crate.
      features: C++ feature configuration.
      cli_flags: Crubit CLI flags.
      crate_name: The name of the target crate.
      basename: The basename for the generated files
      inputs: `cc_bindings_from_rs` inputs specific to the target `crate`
      args: Struct from `_build_crubit_rustc_args` with `process_wrapper_flags`, `rustc_flags`, and
        `supports_path_mapping`.
      rustc_env: `rustc` environment to use when running `cc_bindings_from_rs`
      proto_crate_renames: Mapping of the `rust_proto_library` to the `proto_library` crate name.
      self_rmeta: The rmeta file for the current crate.
      dep_extra_named_deps: Depset of `AliasableDepInfo`s for label-encoded dependencies.
      use_label_encoded_names_for_deps: Whether dependency crate keys use label-encoded names.
      is_golden_test_override: Overrides value of `--is-golden-test` flag instead of checking for the transition.
      target_denied_features: Features denied for this target by `SUPPORTED_FEATURE_DENYLISTS`, overriding `--default-features`.
      ignore_symbols_from_files: List of Files whose symbols should be ignored (passed via `--ignore-symbols-from-files`).

    Returns:
      A tuple of (GeneratedBindingsInfo, features, current_config, output_depset).
    """
    h_out_file = ctx.actions.declare_file(basename + ".h")
    rs_out_file = ctx.actions.declare_file(basename + "_cc_api_impl.rs")

    if ctx.label in [Label(x) for x in ctx.attr._verbose_log_targets[BuildSettingInfo].value]:
        verbose_log_env = {"RUST_LOG": "info"}
    else:
        verbose_log_env = {"RUST_LOG": "error"}

    crubit_args = ctx.actions.args()
    crubit_args.add("--h-out", h_out_file)
    crubit_args.add("--rs-out", rs_out_file)
    crubit_args.add("--h-out-include-guard", _target_name_to_include_guard(label))

    crubit_args.add("--crubit-support-path-format", "\"support/{header}\"")

    clang_format = _optional_executable(ctx.attr._clang_format)
    rustfmt = _optional_executable(ctx.attr._rustfmt)
    if clang_format != None:
        crubit_args.add("--clang-format-exe-path", clang_format)
    if rustfmt != None:
        crubit_args.add("--rustfmt-exe-path", rustfmt)
        crubit_args.add("--rustfmt-config-path", ctx.file._rustfmt_cfg)

    for dep_bindings_info in dep_bindings_infos:
        dep_key = _dep_crate_key(dep_bindings_info, use_label_encoded_names_for_deps)
        for header in dep_bindings_info.headers:
            crubit_args.add("--crate-header", dep_key + "=" + header.short_path)
        for feature in dep_bindings_info.features:
            crubit_args.add("--crate-feature", dep_key + "=" + feature)

    toolchain = ctx.toolchains[_CC_BINDINGS_FROM_RS_TOOLCHAIN_TYPE]
    if toolchain != None:
        unsupported_features = getattr(toolchain.cc_bindings_from_rs_toolchain_info, "unsupported_features", [])
        default_features = [f for f in SUPPORTED_FEATURES if f not in unsupported_features]
        features = [f for f in features if f not in unsupported_features]
    else:
        unsupported_features = []
        default_features = SUPPORTED_FEATURES

    crubit_args.add("--default-features", ",".join(default_features))

    for feature in features:
        crubit_args.add("--crate-feature", "self=" + feature)

    # Features denied by `SUPPORTED_FEATURE_DENYLISTS` would otherwise come back via
    # `--default-features`.
    for dep_bindings_info in dep_bindings_infos:
        dep_key = _dep_crate_key(dep_bindings_info, use_label_encoded_names_for_deps)
        for feature in getattr(dep_bindings_info, "target_denied_features", []):
            if feature not in unsupported_features:
                crubit_args.add("--crate-disabled-feature", dep_key + "=" + feature)
    for feature in target_denied_features:
        if feature not in unsupported_features:
            crubit_args.add("--crate-disabled-feature", "self=" + feature)

    outputs = [h_out_file, rs_out_file]
    if ctx.attr._generate_error_report[BuildSettingInfo].value:
        error_report_output = ctx.actions.declare_file(basename + "_cc_api_error_report.json")
        crubit_args.add(
            "--error-report-out",
            error_report_output,
        )
        outputs.append(error_report_output)
    current_config = config.get("self", None)
    for _crate_name, crate_config in config.items():
        if crate_config.namespace:
            crubit_args.add("--crate-namespace", _crate_name + "=" + crate_config.namespace)
    for mapping in proto_crate_renames:
        crubit_args.add("--crate-rename", mapping.crate_name + "=" + mapping.old_crate_name)
    self_crate_name = None
    for flag in cli_flags:
        # If --source-crate-name was specified manually, prefer that over passing the default.
        if flag.startswith("--source-crate-name="):
            self_crate_name = flag.removeprefix("--source-crate-name=")
        crubit_args.add(flag)
    if ignore_symbols_from_files:
        crubit_args.add_all(
            ignore_symbols_from_files,
            format_each = "--ignore-symbols-from-files=%s",
        )
    if self_crate_name == None:
        self_crate_name = crate_name
        crubit_args.add("--source-crate-name", self_crate_name)
        if self_rmeta != None:
            crubit_args.add(self_rmeta, format = "--extern=" + self_crate_name + "=%s")

    crubit_args.add_all(dep_extra_named_deps, uniquify = True, map_each = _aliasable_dep_to_extern_flag)

    crubit_args.add("--enable-rmeta-interface")
    crubit_args.add("--portable-abi-compatible")
    is_golden_test = is_golden_test_override if is_golden_test_override != None else ctx.attr._is_golden_test[BuildSettingInfo].value
    if is_golden_test:
        crubit_args.add("--is-golden-test")
    toolchain = ctx.toolchains[_CC_BINDINGS_FROM_RS_TOOLCHAIN_TYPE]
    if toolchain == None:
        ctx.actions.run_shell(
            command = (
                "echo 'Crubit (cc_bindings_from_rs) is not available on this platform\n" +
                "To debug, rerun with --toolchain_resolution_debug=" + str(_CC_BINDINGS_FROM_RS_TOOLCHAIN_TYPE) + "'" +
                " && false"
            ),
            outputs = outputs,
            mnemonic = "CcBindingsFromRustUnsupported",
        )
    else:
        toolchain = toolchain.cc_bindings_from_rs_toolchain_info
        tool_args = ctx.actions.args()
        action_env = rustc_env | verbose_log_env | _add_rustc_lib_env(ctx, tool_args)
        tool_args.add("--", toolchain.binary)
        out_dir_prefix = ctx.bin_dir.path.split("/")[0] + "/"
        supports_path_mapping = (
            args.supports_path_mapping and
            not any([
                out_dir_prefix in v
                for v in action_env.values()
            ])
        )
        ctx.actions.run(
            outputs = outputs,
            inputs = depset(
                [f for f in [ctx.file._rustfmt_cfg if rustfmt != None else None, self_rmeta] if f != None] + [
                    _aliasable_dep_to_file(d)
                    for d in dep_extra_named_deps.to_list()
                ],
                transitive = [inputs],
            ),
            env = action_env,
            tools = [toolchain.binary] + [
                t
                for t in [
                    _optional_tool(ctx.attr._rustfmt),
                    _optional_tool(ctx.attr._clang_format),
                ]
                if t != None
            ],
            executable = ctx.executable._process_wrapper,
            mnemonic = "CcBindingsFromRust",
            progress_message = "Generating C++ bindings from Rust: %s" % h_out_file,
            # We don't pass `construct_arguments(...).all` here, because we want to replace the
            # rustc path with the path to crubit.
            #
            # That said, if we passed arguments to crubit via environment variables or via flags that
            # can be interleaved with rustc flags in any order, and if we used toolchain.binary
            # as the tool_path for construct_arguments, then this could be `args.all` instead.
            arguments = [args.process_wrapper_flags, tool_args, crubit_args, args.rustc_flags],
            execution_requirements = {"supports-path-mapping": ""} if supports_path_mapping else None,
            toolchain = _CC_BINDINGS_FROM_RS_TOOLCHAIN_TYPE,
        )

    generated_bindings_info = GeneratedBindingsInfo(
        h_file = h_out_file,
        rust_file = rs_out_file,
    )
    output_depset = [x for x in outputs if x != None]

    return generated_bindings_info, features, current_config, output_depset

def _make_cc_info_for_h_out_file(ctx, h_out_file, extra_cc_hdrs, extra_cc_srcs, cc_infos):
    """Creates and returns CcInfo for the generated ..._cc_api.h header file.

    Args:
      ctx: The rule context.
      h_out_file: The generated "..._cc_api.h" header file
      extra_cc_hdrs: Additional C++ header files to expose as public headers.
      extra_cc_srcs: Additional C++ source files to compile with the header.
      cc_infos: cc_infos for dependencies of the h_out_file - should include both:
          1) the target `crate` and
          2) the compiled Rust glue crate (`..._cc_api_impl.rs` file).

    Returns:
      A tuple `(cc_info, library_to_link)`: the `CcInfo` provider for the header and its
      dependencies, and the `LibraryToLink` holding only the result of compiling `extra_cc_srcs`
      (`None` if there is none).
    """
    cc_info = cc_common.merge_cc_infos(cc_infos = [
        dep[CcInfo]
        for dep in ctx.attr._cc_deps_for_bindings
    ] + cc_infos)
    cc_toolchain = find_cpp_toolchain(ctx)
    feature_configuration = cc_common.configure_features(
        ctx = ctx,
        cc_toolchain = cc_toolchain,
    )

    (compilation_context, compilation_outputs) = cc_common.compile(
        name = ctx.label.name,
        actions = ctx.actions,
        feature_configuration = feature_configuration,
        cc_toolchain = cc_toolchain,
        srcs = extra_cc_srcs,
        public_hdrs = [h_out_file] + extra_cc_hdrs,
        compilation_contexts = [cc_info.compilation_context],
    )
    (linking_context, linking_outputs) = cc_common.create_linking_context_from_compilation_outputs(
        name = ctx.label.name,
        actions = ctx.actions,
        feature_configuration = feature_configuration,
        cc_toolchain = cc_toolchain,
        compilation_outputs = compilation_outputs,
        linking_contexts = [cc_info.linking_context],
    )

    debug_context = cc_helper.merge_cc_debug_contexts(compilation_outputs, [cc_info])

    cc_info = CcInfo(
        compilation_context = compilation_context,
        linking_context = linking_context,
        debug_context = debug_context,
    )
    return cc_info, linking_outputs.library_to_link

def _compile_rs_out_file(ctx, attr, rs_out_file, crate_name, deps, aliases = {}, extra_named_deps = None):
    """Compiles the generated "..._cc_api_impl.rs" file.

    Args:
      ctx: The rule context.
      attr: The rule attributes.
      rs_out_file: The generated "..._cc_api_impl.rs" file
      crate_name: The name of the crate.
      deps: The dependencies of the target crate.
      aliases: Crate aliases passed to `compile_rust`.
      extra_named_deps: Optional depset of `AliasableDepInfo`s for label-encoded dependencies.

    Returns:
      DepVariantInfo for the generated "..._cc_api_impl.rs".
    """
    _deps = [
        DepVariantInfo(
            crate_info = dep[CrateInfo],
            dep_info = dep[DepInfo],
            cc_info = dep[CcInfo],
            build_info = None,
        )
        for dep in ctx.attr._rs_deps_for_bindings + deps
    ]

    if extra_named_deps == None:
        # The `..._cc_api_impl.rs` file needs to depend on all the deps of the target crate.
        _deps += [dep for target in deps for dep in target[CrateInfo].deps.to_list()]
        extra_named_deps = depset()

    return compile_rust(
        ctx,
        attr = attr,
        src = rs_out_file,
        extra_srcs = [],
        deps = depset(_deps),
        crate_name = crate_name + "_cc_api_impl",
        include_coverage = True,
        aliases = aliases,
        extra_named_deps = extra_named_deps,
    )

def _cc_bindings_from_rust_aspect_impl(target, ctx):
    basename = target.label.name

    # Non-library Rust targets (`rust_test`, `rust_binary`, `rust_proc_macro`)
    # provide `CrateInfo` without `CcInfo` and cannot be linked from C++.
    if CrateInfo not in target or CcInfo not in target or DepInfo not in target:
        return []
    if getattr(target[CrateInfo], "is_test", False):
        return []
    if CcBindingsFromRustInfo in target:
        return []
    if target.label in targets_to_remove:
        return []

    cc_bindings_toolchain = ctx.toolchains[Label("//cc_bindings_from_rs/bazel_support:toolchain_type")]
    toolchain_supports_label_encoded_deps = (
        cc_bindings_toolchain != None and
        cc_bindings_toolchain.cc_bindings_from_rs_toolchain_info.supports_label_encoded_deps
    )
    legacy_mangling_allowlist = [
        Label(t)
        for t in ctx.attr._legacy_mangling_allowlist[BuildSettingInfo].value
    ]

    # `enable_label_encoded_deps` controls whether label-encoded `extra_named_deps` are collected
    # and propagated to dependents at all; `use_label_encoded_names_for_deps` controls whether
    # *this* target's bindings are generated with label-encoded names. Allowlisted targets keep
    # plain names themselves but still propagate `extra_named_deps` for their dependents.
    enable_label_encoded_deps = (
        ctx.attr._use_label_encoded_names_for_deps[BuildSettingInfo].value and
        toolchain_supports_label_encoded_deps and
        not ctx.attr._is_golden_test[BuildSettingInfo].value
    )
    use_label_encoded_names_for_deps = (
        enable_label_encoded_deps and
        target.label not in legacy_mangling_allowlist
    )

    crate_info = target[CrateInfo]
    encoded_crate_key = _encode_crate_key(crate_info, legacy_mangling_allowlist)
    self_crate_key = encoded_crate_key if use_label_encoded_names_for_deps else crate_info.name

    if target.label == Label("//support:cpp_std"):
        # `cpp_std` is a pure Rust re-export of `cc_std::std::*`. Its C++ bindings are the
        # C++ standard library headers from `cc_std` in namespace `::std`, rather than a
        # `cc_bindings_from_rs`-generated `cpp_std.h` header.
        cc_std_infos = _get_dep_bindings_infos(ctx.rule.attr)
        if len(cc_std_infos) != 1:
            fail("Expected //support:cpp_std to have 1 bindings dep, got: %s" % cc_std_infos)
        cc_std_info = cc_std_infos[0]
        return [
            CcBindingsFromRustInfo(
                cc_info = cc_std_info.cc_info,
                crate_key = crate_info.name,
                encoded_crate_key = encoded_crate_key,
                headers = cc_std_info.headers,
                features = cc_std_info.features,
                target_args = cc_std_info.target_args,
                target_denied_features = getattr(cc_std_info, "target_denied_features", []),
                configuration = CcBindingsFromRustLibraryConfigInfo(
                    namespace = "std",
                    extra_cc_hdrs = [],
                    extra_cc_srcs = [],
                ),
                transitive_infos = depset(
                    direct = [cc_std_info],
                    transitive = [getattr(cc_std_info, "transitive_infos", depset())] if hasattr(cc_std_info, "transitive_infos") else [],
                ),
                extra_named_deps = depset(
                    direct = [AliasableDepInfo(name = encoded_crate_key, dep = crate_info)],
                    transitive = [cc_std_info.extra_named_deps],
                ) if enable_label_encoded_deps else depset(),
            ),
        ]
    proto_crate_renames = []

    toolchain = find_toolchain(ctx)
    cc_toolchain = find_cpp_toolchain(ctx)
    feature_configuration = cc_common.configure_features(
        ctx = ctx,
        cc_toolchain = cc_toolchain,
    )

    dep_info, build_info, linkstamps = collect_deps(
        deps = crate_info.deps.to_list(),
        proc_macro_deps = crate_info.proc_macro_deps.to_list(),
        aliases = crate_info.aliases,
    )

    compile_inputs, out_dir, build_env_files, _, linkstamp_outs, ambiguous_libs = collect_inputs(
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

    # TODO(b/282958841): The `collect_inputs` call above should take the `data`
    # dependency into account.
    data_files = [target.files for target in getattr(ctx.rule.attr, "data", [])]
    compile_inputs = depset(transitive = [compile_inputs] + data_files)

    dep_extra_named_deps = (
        _collect_dep_extra_named_deps(target, ctx.rule.attr, dep_info, legacy_mangling_allowlist) if enable_label_encoded_deps else depset()
    )
    active_extra_named_deps = dep_extra_named_deps if use_label_encoded_names_for_deps else depset()

    original_args, env = construct_arguments(
        ctx = ctx,
        attr = ctx.rule.attr,
        file = ctx.file,
        toolchain = toolchain,
        tool_path = toolchain.rustc.path,
        cc_toolchain = cc_toolchain,
        emit = [],
        feature_configuration = feature_configuration,
        crate_info = crate_info,
        dep_info = dep_info,
        linkstamp_outs = linkstamp_outs,
        ambiguous_libs = ambiguous_libs,
        # TODO(lukasza): Do we need to pass an output_hash here?
        # b/254690602 suggests that we want to include a hash in
        # the names of namespaces generated by cc_bindings_from_rs.
        output_hash = "",
        rust_flags = ctx.attr._extra_rustc_flags[ExtraRustcFlagsInfo].extra_rustc_flags +
                     ctx.attr._extra_rustc_flag[ExtraRustcFlagsInfo].extra_rustc_flags,
        out_dir = out_dir,
        build_env_files = build_env_files,
        build_flags_files = depset(),
        force_all_deps_direct = False,
        stamp = False,
        use_json_output = False,
        skip_expanding_rustc_env = True,
    )
    args = _build_crubit_rustc_args(
        ctx,
        toolchain,
        original_args = original_args,
        dep_info = dep_info,
        dep_extra_named_deps = active_extra_named_deps,
    )

    if target[CrateInfo].metadata != None:
        rmeta = target[CrateInfo].metadata
    else:
        # Expectation is this will be an rlib file.
        rmeta = target[CrateInfo].output

    features = find_crubit_features(target, ctx)
    target_denied_features = find_denied_crubit_features(target, ctx)
    cli_flags = collect_cc_bindings_from_rust_cli_flags(target, ctx)

    additional_rust_srcs = depset(transitive = [
        _additional_rust_srcs(dep)
        for dep in getattr(ctx.rule.attr, "deps", []) + getattr(ctx.rule.attr, "cc_deps", [])
    ])
    ignore_symbols_from_files = [
        file
        for file in additional_rust_srcs.to_list()
        # These are internal to Crubit and we want them receive bindings despite being in additional
        # sources.
        if "cc_std_impl" not in file.path and "cc_std_impl" not in file.short_path
    ]
    stdlib_info = ctx.attr._stdlib_bindings[CcBindingsFromRustInfo]
    stdlib_bindings_infos = [stdlib_info] + stdlib_info.transitive_infos.to_list()
    user_dep_bindings_infos = _get_dep_bindings_infos(ctx.rule.attr)
    dep_bindings_infos = user_dep_bindings_infos + stdlib_bindings_infos

    config = crate_name_to_library_config(
        aspect_hints = ctx.rule.attr.aspect_hints,
        rust_infos = dep_bindings_infos,
        use_label_encoded_names_for_deps = use_label_encoded_names_for_deps,
    )
    (extra_cc_hdrs, extra_cc_srcs) = get_additional_cc_hdrs_and_srcs(ctx.rule.attr.aspect_hints)
    for hdr in extra_cc_hdrs:
        if hdr.short_path.endswith("_extracted_cc.h"):
            cli_flags.append("--extra-rs-srcs-include=" + hdr.short_path)

    bindings_info, features, config, output_depset = _generate_bindings(
        ctx,
        dep_bindings_infos = dep_bindings_infos,
        config = config,
        label = target.label,
        features = features,
        cli_flags = cli_flags,
        crate_name = self_crate_key,
        basename = basename,
        inputs = compile_inputs,
        args = args,
        rustc_env = env,
        proto_crate_renames = proto_crate_renames,
        self_rmeta = rmeta,
        dep_extra_named_deps = active_extra_named_deps,
        use_label_encoded_names_for_deps = use_label_encoded_names_for_deps,
        target_denied_features = target_denied_features,
        ignore_symbols_from_files = ignore_symbols_from_files,
    )

    dep_variant_info = _compile_rs_out_file(
        ctx,
        ctx.rule.attr,
        bindings_info.rust_file,
        crate_info.name,
        [target],
        aliases = {target: self_crate_key} if use_label_encoded_names_for_deps else {},
        extra_named_deps = dep_extra_named_deps if use_label_encoded_names_for_deps else None,
    )

    cc_info, extra_cc_library_to_link = _make_cc_info_for_h_out_file(
        ctx,
        bindings_info.h_file,
        extra_cc_hdrs,
        extra_cc_srcs,
        cc_infos = [target[CcInfo], dep_variant_info.cc_info] + [
            dep_bindings_info.cc_info
            for dep_bindings_info in dep_bindings_infos
        ],
    )

    out_compiled = depset(
        [dep_variant_info.crate_info.output] +
        get_static_library_files(extra_cc_library_to_link),
    )

    return [
        CcBindingsFromRustInfo(
            cc_info = cc_info,
            crate_key = crate_info.name,
            encoded_crate_key = encoded_crate_key,
            headers = [bindings_info.h_file],
            features = features,
            target_args = _make_target_args(target.label, bindings_info.h_file, user_dep_bindings_infos),
            target_denied_features = target_denied_features,
            configuration = config,
            transitive_infos = depset(
                direct = dep_bindings_infos,
                transitive = [dep.transitive_infos for dep in dep_bindings_infos],
            ),
            additional_rust_srcs = additional_rust_srcs,
            extra_named_deps = depset(
                direct = [AliasableDepInfo(name = encoded_crate_key, dep = crate_info)],
                transitive = [dep_extra_named_deps],
            ) if enable_label_encoded_deps else depset(),
            config_hint_labels = [hint.label for hint in getattr(ctx.rule.attr, "aspect_hints", []) if CcBindingsFromRustLibraryConfigInfo in hint],
        ),
        bindings_info,
        OutputGroupInfo(out = output_depset, out_compiled = out_compiled),
    ]

# These are shared between cc_bindings_from_rust_aspect and cpp_api_from_rust_toolchain_bindings.
private_common_attrs = {
    "_clang_format": attr.label(
        default = Label("//common/bazel_support:clang_format"),
        allow_files = True,
        cfg = "exec",
    ),
    "_cc_deps_for_bindings": attr.label_list(
        doc = "Dependencies needed to build the C++ sources generated by cc_bindings_from_rs.",
        default = [
            Label("//support/internal:bindings_support"),
            Label("//support:annotations_internal"),
            Label("//support:lifetime_annotations"),
            Label("//support:movable"),
            Label("//support/rs:char"),
            Label("//support/rs:enum"),
            Label("//support/rs:int"),
            Label("//support/rs:slice_ref"),
            Label("//support/rs:str_ref"),
            Label("//support/rs:fn_ref"),
            Label("//support/rs:fn"),
            Label("//support:bridge_cpp"),
            Label("//support/rs:traits"),
            Label("//support/rs:option"),
            Label("//support/rs:result"),
            Label("//support/rs:tuple"),
            Label("//support/rs:unit"),
            Label("//support/rs:vec"),
            Label("//support/rs:box"),
            Label("//support/rs:pin_box"),
            Label("//support/rs:slice_box"),
            Label("//support/rs:str_box"),
            Label("//support/protobuf:rust"),
            Label("//support/rs:iterator_adapter"),
            Label("//support/rs:dyn_erased_future_cc"),
            Label("//common:include_allocator_symbols"),
        ],
    ),
    "_process_wrapper": attr.label(
        default = Label("@rules_rust//util/process_wrapper"),
        executable = True,
        allow_single_file = True,
        cfg = "exec",
    ),
    "_rs_deps_for_bindings": attr.label_list(
        doc = "Dependencies needed to build the Rust sources generated by cc_bindings_from_rs.",
        default = [
            Label("//support:bridge_rust"),
            Label("//support:crubit_support"),
            Label("//support:hash_rust"),
        ],
    ),
    "_rustfmt": attr.label(
        default = Label("//common/bazel_support:rustfmt"),
        allow_files = True,
        cfg = "exec",
    ),
    "_rustfmt_cfg": attr.label(
        default = Label("//:rustfmt.toml"),
        allow_single_file = True,
    ),
    "_extra_rustc_flags": attr.label(
        default = Label("@rules_rust//:extra_rustc_flags"),
    ),
    "_extra_rustc_flag": attr.label(
        default = Label("@rules_rust//:extra_rustc_flag"),
    ),
    "_generate_error_report": attr.label(
        default = Label("//cc_bindings_from_rs/bazel_support:generate_error_report"),
    ),
    "_is_golden_test": attr.label(
        default = Label("//common/bazel_support:is_golden_test"),
    ),
    "_use_label_encoded_names_for_deps": attr.label(
        default = Label("//common/bazel_support:use_label_encoded_names_for_deps"),
    ),
    "_legacy_mangling_allowlist": attr.label(
        default = Label("//rs_bindings_from_cc/bazel_support:legacy_mangling_allowlist"),
    ),
    "_globally_enabled_features": attr.label(
        default = Label("//common/bazel_support:globally_enabled_features"),
    ),
    "_crubit_feature_denylists": attr.label(
        default = Label("//features/denylists:supported_feature_denylists"),
    ),
    "_verbose_log_targets": attr.label(
        default = Label("//common/bazel_support:verbose_log_targets"),
    ),
}

cc_bindings_from_rust_aspect = aspect(
    implementation = _cc_bindings_from_rust_aspect_impl,
    doc = "Aspect for generating C++ bindings for a Rust library.",
    attr_aspects = ["deps"],
    attrs = private_common_attrs | {
        "_stdlib_bindings": attr.label(
            doc = "Standard library crates (core, alloc, std). These are implicitly imported by all bindings.",
            default = Label("//support/rs_std:stdlib"),
        ),
    },
    toolchains = [
        _RUST_TOOLCHAIN_TYPE,
        config_common.toolchain_type(_CC_BINDINGS_FROM_RS_TOOLCHAIN_TYPE, mandatory = False),
    ] + use_cpp_toolchain(),
    fragments = ["cpp"],
)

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
