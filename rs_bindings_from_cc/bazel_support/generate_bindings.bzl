# Part of the Crubit project, under the Apache License v2.0 with LLVM
# Exceptions. See /LICENSE for license information.
# SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

"""Utility module for sharing logic between rules and aspects that generate Rust bindings from C++.
"""

load("@rules_cc//cc/common:cc_common.bzl", "cc_common")
load("@bazel_skylib//rules:common_settings.bzl", "BuildSettingInfo")
load(
    "//rs_bindings_from_cc/bazel_support:encode_raw_string_as_crate_name.bzl",
    "encode_raw_string_as_crate_name",
)
load("@bazel_tools//tools/build_defs/cc:action_names.bzl", "ACTION_NAMES")

_RS_BINDINGS_FROM_CC_TOOLCHAIN_TYPE = Label("//rs_bindings_from_cc/bazel_support:toolchain_type")

def escape_cpp_target_name(package_name, crate_name):
    """Produce a valid crate name from the label of the cc_library (or other C++ library-like target).

    Args:
        package_name: (string) Bazel package of cc_library target.
        crate_name: (string) name of the cc_library target.

    Returns:
        string: escaped crate name
    """

    # Crubit generates assertions with `::core`, which would resolve to current crate, if current
    # crate (i.e., cc_library) is named 'core'.
    if crate_name == "core":
        _, _, last_path_component = package_name.rpartition("/")
        crate_name = "core_" + last_path_component
    elif crate_name[0].isdigit():
        crate_name = "n" + crate_name

    # b/216587072: Sync the escaping logic with bazel_rules/rules_rust/rust/private:utils.bzl's
    # encode_label_as_crate_name. Currently, the encoding contains a (escaped and hence longer) copy
    # of both the package name _and_ the target name, which causes "File name too long" error.
    return "".join([char if char.isalnum() else "_" for char in crate_name.elems()])

def _collect_include_roots(label, compilation_context):
    """Returns the set of include search roots visible when compiling generated C++."""
    roots = {}
    if label and label.workspace_root:
        roots[label.workspace_root] = True
    for depset_field in (
        compilation_context.quote_includes,
        compilation_context.includes,
        compilation_context.system_includes,
        getattr(compilation_context, "external_includes", depset()),
    ):
        for root in depset_field.to_list():
            roots[root] = True
    return roots

def header_include_path(hdr, include_roots):
    """Returns the `#include "..."` spelling of `hdr` given the active include roots.

    Strips `hdr.root.path` for generated headers, and strips
    `hdr.owner.workspace_root` only when that external repository root (or its
    output-root counterpart) is present in `include_roots`.

    Args:
      hdr: (File) Header file whose `#include` spelling should be computed.
      include_roots: (dict[str, bool]) Active include search roots visible when
        compiling generated C++.

    Returns:
      string: Include path suitable for `#include "..."`.
    """
    path = hdr.path
    if hdr.root.path:
        path = path.removeprefix(hdr.root.path + "/")
    workspace_root = hdr.owner.workspace_root if hdr.owner else ""
    if workspace_root:
        output_workspace_root = (
            hdr.root.path + "/" + workspace_root if hdr.root.path else workspace_root
        )
        if workspace_root in include_roots or output_workspace_root in include_roots:
            path = path.removeprefix(workspace_root + "/")
    return path

def _get_hdrs_command_line(hdrs, pass_public_header_includes, include_roots):
    flags = ["--public_headers=" + ",".join([x.path for x in hdrs])]
    if pass_public_header_includes:
        flags.append(
            "--public_header_includes=" +
            ",".join([header_include_path(x, include_roots) for x in hdrs]),
        )
    return flags

def _get_extra_rs_srcs_command_line(extra_rs_srcs):
    extra_rs_src_info = []
    for (file, ns_path) in extra_rs_srcs:
        file_path = file.path
        if ns_path:
            file_path = file_path + "=" + ns_path
        extra_rs_src_info.append(file_path)
    return ["--extra_rs_srcs=" + ",".join(extra_rs_src_info)]

def _get_unstable_rust_features_command_line(unstable_rust_features):
    if not unstable_rust_features:
        return []
    return ["--unstable_rust_features=" + ",".join(unstable_rust_features)]

def _get_extra_cpp_srcs_command_line(extra_cpp_srcs):
    if not extra_cpp_srcs:
        return []
    return ["--extra_cpp_srcs=" + ",".join([x.path for x in extra_cpp_srcs])]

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

def _get_stl_libcxx_dirs(stl_headers):
    """Returns deterministic unique `.../c++/v1` directories from `stl_headers`."""
    dirs = []
    seen = {}
    for hdr in stl_headers:
        idx = hdr.path.find("/c++/v1/")
        if idx != -1:
            d = hdr.path[:idx + len("/c++/v1")]
            if d not in seen:
                seen[d] = True
                dirs.append(d)
    return sorted(dirs, key = lambda d: (len(d), d))

def _override_stl_libcxx_flags(cc_cmd_line, stl_libcxx_dirs):
    """Replaces host C++ stdlib `-isystem` flags with `stl_libcxx_dirs`."""
    filtered = ["-nostdinc++"]
    for d in stl_libcxx_dirs:
        filtered.extend(["-isystem", d])
    skip_next = False
    for i, flag in enumerate(cc_cmd_line):
        if skip_next:
            skip_next = False
            continue
        if flag == "-nostdinc++":
            continue
        if flag == "-isystem" and i + 1 < len(cc_cmd_line):
            nxt = cc_cmd_line[i + 1]
            if nxt in stl_libcxx_dirs or "/c++/" in nxt or "/lib/gcc/" in nxt:
                skip_next = True
                continue
        elif flag.startswith("-isystem"):
            val = flag[len("-isystem"):]
            if val in stl_libcxx_dirs or "/c++/" in val or "/lib/gcc/" in val:
                continue
        filtered.append(flag)
    return filtered

def generate_bindings(
        ctx,
        attr,
        cc_toolchain,
        feature_configuration,
        compilation_context,
        public_hdrs,
        header_includes,
        action_inputs,
        target_args,
        extra_rs_srcs,
        extra_cpp_srcs,
        unstable_rust_features,
        extra_rs_bindings_from_cc_cli_flags,
        use_header_modules = False,
        per_file_copts = []):
    """Runs the bindings generator.

    Args:
      ctx: The rule context.
      attr: The current rule's attributes.
      cc_toolchain: The cc_toolchain.
      feature_configuration: The feature configuration.
      compilation_context: The compilation context for this action.
      public_hdrs: A list of headers to be passed to the tool via the "--public_headers" flag.
      header_includes: A list of flags to be passed to the command line with "-include".
      action_inputs: A depset of inputs to the bindings generating action.
      target_args: A depset of strings, each one representing mapping of target to
                        its per-target arguments (headers, features, crate name) in json format.
      extra_rs_srcs: A list of extra source file and module path pairs to add.
      extra_cpp_srcs: A list of extra C++ source files to add.
      unstable_rust_features: A list of unstable rustc features to enable.
      extra_rs_bindings_from_cc_cli_flags: CLI flags to be passed to `rs_bindings_from_cc`.
      use_header_modules: Whether to use the precompiled `.pic.pcm` header modules of the
        dependencies. `feature_configuration` must enable `module_maps` iff this is true.
      per_file_copts: The `--per_file_copt`s that apply to the bindings action. They are added
        after the other flags, like `cc_common.compile` does.

    Returns:
      tuple(cc_output, rs_output, error_report_output): The generated source files.
    """

    # The generated files are named after the target, encoded reversibly: the crate name's escaping
    # maps different targets (e.g. `foo-bar` and `foo_bar`) to the same name, and the raw target
    # name can contain `/` (names derived from the files' basenames would collide) and characters
    # that don't belong in paths or flags. The encoding leaves names of letters, digits and `_`
    # unchanged.
    file_stem = encode_raw_string_as_crate_name(ctx.label.name)
    cc_output = ctx.actions.declare_file(file_stem + "_rust_api_impl.cc")
    rs_output = ctx.actions.declare_file(file_stem + "_rust_api.rs")
    error_report_output = None

    verbose_log_flags = []

    clang_format = _optional_executable(ctx.attr._clang_format)
    rustfmt = _optional_executable(ctx.attr._rustfmt)

    rs_bindings_from_cc_flags = verbose_log_flags + [
        "--target=" + str(ctx.label),
        "--rs_out",
        rs_output.path,
        "--cc_out",
        cc_output.path,
        "--crubit_support_path_format",
        "\"support/{header}\"",
    ]
    if clang_format != None:
        rs_bindings_from_cc_flags += [
            "--clang_format_exe_path",
            clang_format.path,
        ]
    if rustfmt != None:
        rs_bindings_from_cc_flags += [
            "--rustfmt_exe_path",
            rustfmt.path,
            "--rustfmt_config_path",
            ctx.file._rustfmt_cfg.path,
        ]

    if ctx.attr._lazy_import_alien_decls[BuildSettingInfo].value:
        rs_bindings_from_cc_flags.append("--lazy_import_alien_decls")
    if not ctx.attr._skip_dependency_function_bodies[BuildSettingInfo].value:
        rs_bindings_from_cc_flags.append("--skip_dependency_function_bodies=false")

    if ctx.attr._generate_error_report[BuildSettingInfo].value:
        error_report_output = ctx.actions.declare_file(file_stem + "_rust_api_error_report.json")
        rs_bindings_from_cc_flags += [
            "--error_report_out",
            error_report_output.path,
        ]

    toolchain = ctx.toolchains[_RS_BINDINGS_FROM_CC_TOOLCHAIN_TYPE]
    if toolchain == None:
        # Fail at action execution time.
        # Note: we can't just keep going with an error shell script as the binary,
        # because the Crubit analysis phase is likely not configured on this platform.
        # So instead, we directly error out on actions producing the output files.
        ctx.actions.run_shell(
            command = (
                "echo 'Crubit (rs_bindings_from_cc) is not available on this platform.\n" + "To debug, rerun with --toolchain_resolution_debug=" + str(_RS_BINDINGS_FROM_CC_TOOLCHAIN_TYPE) + "'" + " && false"
            ),
            outputs = [cc_output, rs_output] + ([error_report_output] if error_report_output != None else []),
            mnemonic = "RustBindingsFromCcUnsupported",
        )
        return (cc_output, rs_output, error_report_output)

    toolchain_info = toolchain.rs_bindings_from_cc_toolchain_info
    rs_bindings_from_cc_tool = toolchain_info.binary
    has_external_hdrs = any([x.owner and x.owner.workspace_root for x in public_hdrs])
    include_roots = (
        _collect_include_roots(ctx.label, compilation_context) if toolchain_info.supports_public_header_includes and has_external_hdrs else {}
    )
    hdrs_flags = _get_hdrs_command_line(
        public_hdrs,
        pass_public_header_includes = toolchain_info.supports_public_header_includes,
        include_roots = include_roots,
    )

    if ctx.attr._template_blocklist_path_regex[BuildSettingInfo].value:
        rs_bindings_from_cc_flags += [
            "--template_blocklist_path_regex",
            "|".join(ctx.attr._template_blocklist_path_regex[BuildSettingInfo].value),
        ]

    # Order any overrides *after* defaults set above.
    rs_bindings_from_cc_flags += extra_rs_bindings_from_cc_cli_flags

    stl_libcxx_dirs = _get_stl_libcxx_dirs(toolchain.rs_bindings_from_cc_toolchain_info.stl_headers)
    use_stl_libcxx_override = bool(stl_libcxx_dirs) and not any([
        d in cc_toolchain.built_in_include_directories
        for d in stl_libcxx_dirs
    ])
    if use_stl_libcxx_override:
        direct_system_includes = stl_libcxx_dirs + [
            d
            for d in cc_toolchain.built_in_include_directories
            if "/c++/" not in d and "/lib/gcc/" not in d
        ]
    else:
        direct_system_includes = cc_toolchain.built_in_include_directories
    system_include_directories = depset(
        direct = direct_system_includes,
        transitive = [compilation_context.system_includes],
    )

    local_defines = []
    for d in getattr(attr, "local_defines", []):
        local_defines.append(ctx.expand_make_variables("local_defines", d, {}))

    use_pic = False
    header_module_variables = {}
    if use_header_modules:
        # Use PIC mode when supported by the toolchain so `create_compile_action` selects
        # `.pic.pcm` header modules (matching the `.pic.pcm` modules built by `cc_library`). In PIC
        # mode, the crosstool `pic` feature adds the PIC flags (`-fPIC` etc.) to the
        # `rs-bindings-from-cc` action, which Clang needs to accept the `.pic.pcm` modules.
        use_pic = (
            cc_common.is_enabled(
                feature_configuration = feature_configuration,
                feature_name = "pic",
            ) or
            cc_common.is_enabled(
                feature_configuration = feature_configuration,
                feature_name = "supports_pic",
            )
        )
        header_module_variables = {
            "cpp_module_map": getattr(compilation_context, "_module_map", None),
            "direct_module_maps": getattr(compilation_context, "_direct_module_maps", depset()),
        }
        if use_pic:
            header_module_variables["use_pic"] = True

    variables = cc_common.create_compile_variables(
        feature_configuration = feature_configuration,
        cc_toolchain = cc_toolchain,
        system_include_directories = system_include_directories,
        include_directories = compilation_context.includes,
        quote_include_directories = compilation_context.quote_includes,
        # TODO(b/571633624): Remove this intermediate filter once Crubit handles
        # driver diagnostics / flag filtering in rs_bindings_from_cc and the
        # release stabilizes.
        user_compile_flags = [
            f
            for f in (
                ctx.fragments.cpp.copts +
                ctx.fragments.cpp.cxxopts +
                header_includes + (
                    attr.copts if hasattr(attr, "copts") else []
                )
            )
            if not f.startswith("-Xactionanalyzer")
        ] + per_file_copts,
        preprocessor_defines = depset(
            local_defines,
            transitive = [compilation_context.defines],
        ),
        variables_extension = {
            "rs_bindings_from_cc_tool": rs_bindings_from_cc_tool.path,
            "rs_bindings_from_cc_flags": rs_bindings_from_cc_flags + hdrs_flags + _get_extra_rs_srcs_command_line(extra_rs_srcs) + _get_unstable_rust_features_command_line(unstable_rust_features) + _get_extra_cpp_srcs_command_line(extra_cpp_srcs),
            "target_args": target_args,
        },
        **header_module_variables
    )

    # Run the `rs_bindings_from_cc` to generate the _rust_api_impl.cc and _rust_api.rs files.
    args = ctx.actions.args()
    args.use_param_file("@%s", use_always = True)
    args.set_param_file_format("shell")
    args.add("--driver_path=" + cc_toolchain.compiler_executable)
    args.add_all(target_args, before_each = "--target_to_arg")
    args.add_all(rs_bindings_from_cc_flags + hdrs_flags + _get_extra_rs_srcs_command_line(extra_rs_srcs) + _get_unstable_rust_features_command_line(unstable_rust_features) + _get_extra_cpp_srcs_command_line(extra_cpp_srcs))
    cc_cmd_line = cc_common.get_memory_inefficient_command_line(
        feature_configuration = feature_configuration,
        action_name = ACTION_NAMES.cpp_compile,
        variables = variables,
    )
    if use_stl_libcxx_override:
        cc_cmd_line = _override_stl_libcxx_flags(cc_cmd_line, stl_libcxx_dirs)
    args.add("--")
    args.add_all(cc_cmd_line)
    ctx.actions.run(
        outputs = [x for x in [cc_output, rs_output, error_report_output] if x != None],
        inputs = depset(
            direct = (ctx.files._rustfmt_cfg if rustfmt != None else []) + extra_cpp_srcs + public_hdrs,
            transitive = [
                action_inputs,
                compilation_context.headers,
                cc_toolchain.all_files,
            ],
        ),
        tools = [
            t
            for t in [
                _optional_tool(ctx.attr._clang_format),
                _optional_tool(ctx.attr._rustfmt),
            ]
            if t != None
        ],
        executable = rs_bindings_from_cc_tool,
        arguments = [args],
        mnemonic = "RustBindingsFromCc",
        env = cc_common.get_environment_variables(
            feature_configuration = feature_configuration,
            action_name = ACTION_NAMES.cpp_compile,
            variables = variables,
        ),
    )
    return (cc_output, rs_output, error_report_output)

generate_bindings_testing = struct(
    get_stl_libcxx_dirs = _get_stl_libcxx_dirs,
    override_stl_libcxx_flags = _override_stl_libcxx_flags,
)
