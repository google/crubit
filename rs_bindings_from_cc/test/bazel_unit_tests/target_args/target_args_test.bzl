# Part of the Crubit project, under the Apache License v2.0 with LLVM
# Exceptions. See /LICENSE for license information.
# SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

"""This module contains unit tests for rust_bindings_from_cc_aspect."""

load("@rules_cc//cc:cc_library.bzl", "cc_library")
load("@bazel_skylib//lib:unittest.bzl", "analysistest", "asserts")
load("//bazel:rust_api_from_cpp.bzl", "rust_api_from_cpp")
load(
    "//features:global_features.bzl",
    "DEFAULT_RS_BINDINGS_FROM_CC_FEATURES",
)
load(
    "//common:crubit_wrapper_macros_oss.bzl",
    "crubit_make_analysis_test",
)
load(
    "//rs_bindings_from_cc/bazel_support:providers.bzl",
    "RustBindingsFromCcInfo",
)
load(
    "//rs_bindings_from_cc/test/bazel_unit_tests:defs.bzl",
    "ActionsInfo",
    "attach_aspect",
)

def _is_std(t):
    for std_pattern in [
        "//support/cc_std:cc_std",
        "//:_builtin_hdrs",
    ]:
        if std_pattern in str(t):
            return True
    return False

def _get_target_args(tut):
    return [
        x
        for x in [
            json.decode(args)
            for args in tut[RustBindingsFromCcInfo].target_args.to_list()
        ]
        if not _is_std(x["t"])
    ]

def _lib_has_toolchain_targets_and_headers_test_impl(ctx):
    env = analysistest.begin(ctx)
    target_under_test = analysistest.target_under_test(env)
    target_args = [
        json.decode(args)
        for args in target_under_test[RustBindingsFromCcInfo].target_args.to_list()
    ]

    asserts.equals(env, 3, len(target_args))
    asserts.true(
        env,
        "//support/cc_std:cc_std" in target_args[0]["t"],
    )
    asserts.equals(
        env,
        "//:_nothing_should_depend_on_private_builtin_hdrs",
        target_args[1]["t"],
    )
    asserts.equals(
        env,
        "//rs_bindings_from_cc/test/bazel_unit_tests/target_args:empty",
        target_args[2]["t"].lstrip("@"),
    )

    return analysistest.end(env)

lib_has_toolchain_targets_and_headers_test = crubit_make_analysis_test(
    _lib_has_toolchain_targets_and_headers_test_impl,
)

def _test_lib_has_toolchain_targets_and_headers():
    cc_library(name = "empty")
    attach_aspect(name = "empty_with_aspect", dep = ":empty")
    lib_has_toolchain_targets_and_headers_test(
        name = "lib_has_toolchain_targets_and_headers_test",
        target_under_test = ":empty_with_aspect",
    )

def _targets_and_headers_test_impl(ctx):
    env = analysistest.begin(ctx)
    target_under_test = analysistest.target_under_test(env)
    target_args = _get_target_args(target_under_test)

    asserts.equals(env, 2, len(target_args))
    asserts.equals(
        env,
        "//rs_bindings_from_cc/test/bazel_unit_tests/target_args:mylib",
        target_args[1]["t"].lstrip("@"),
    )
    asserts.equals(
        env,
        ["rs_bindings_from_cc/test/bazel_unit_tests/target_args/lib.h"],
        target_args[1]["h"],
    )

    return analysistest.end(env)

targets_and_headers_test = crubit_make_analysis_test(_targets_and_headers_test_impl)

def _test_targets_and_headers():
    cc_library(
        name = "mylib",
        hdrs = ["lib.h"],
        aspect_hints = ["//features/internal:testonly_supported"],
    )
    attach_aspect(name = "mylib_with_aspect", dep = ":mylib")

    targets_and_headers_test(
        name = "targets_and_headers_test",
        target_under_test = ":mylib_with_aspect",
    )

def _targets_and_headers_propagate_with_cc_info_test_impl(ctx):
    env = analysistest.begin(ctx)
    target_under_test = analysistest.target_under_test(env)
    target_args = _get_target_args(target_under_test)

    asserts.equals(env, 5, len(target_args))
    asserts.equals(
        env,
        "//:_nothing_should_depend_on_private_builtin_hdrs",
        target_args[0]["t"],
    )

    # Even though the dependency doesn't have public headers, Crubit should still get metadata.
    asserts.equals(
        env,
        "//rs_bindings_from_cc/test/bazel_unit_tests/target_args:bottommest_no_crubit_aspect_hint",
        target_args[1]["t"].lstrip("@"),
    )
    asserts.equals(
        env,
        "//rs_bindings_from_cc/test/bazel_unit_tests/target_args:bottom",
        target_args[2]["t"].lstrip("@"),
    )
    asserts.equals(
        env,
        ["rs_bindings_from_cc/test/bazel_unit_tests/target_args/lib.h"],
        target_args[2]["h"],
    )

    asserts.equals(
        env,
        "//rs_bindings_from_cc/test/bazel_unit_tests/target_args:middle",
        target_args[3]["t"].lstrip("@"),
    )
    asserts.true(
        env,
        target_args[3]["h"][0].endswith(
            "rs_bindings_from_cc/test/bazel_unit_tests/target_args/middle.empty_source_no_public_headers.h",
        ),
    )

    asserts.equals(
        env,
        "//rs_bindings_from_cc/test/bazel_unit_tests/target_args:top",
        target_args[4]["t"].lstrip("@"),
    )
    asserts.equals(
        env,
        ["rs_bindings_from_cc/test/bazel_unit_tests/target_args/top.h"],
        target_args[4]["h"],
    )

    return analysistest.end(env)

targets_and_headers_propagate_with_cc_info_test = crubit_make_analysis_test(
    _targets_and_headers_propagate_with_cc_info_test_impl,
)

def _test_targets_and_headers_propagate_with_cc_infos():
    cc_library(name = "bottommest_no_crubit_aspect_hint")
    cc_library(name = "bottom", hdrs = ["lib.h"], deps = [":bottommest_no_crubit_aspect_hint"], aspect_hints = ["//features/internal:testonly_supported"])
    cc_library(name = "middle", deps = [":bottom"], aspect_hints = ["//features/internal:testonly_supported"])
    cc_library(name = "top", hdrs = ["top.h"], deps = [":middle"], aspect_hints = ["//features/internal:testonly_supported"])
    attach_aspect(name = "top_with_aspect", dep = ":top")

    targets_and_headers_propagate_with_cc_info_test(
        name = "targets_and_headers_propagate_with_cc_info_test",
        target_under_test = ":top_with_aspect",
    )

def _textual_hdrs_not_in_targets_and_hdrs_impl(ctx):
    env = analysistest.begin(ctx)
    target_under_test = analysistest.target_under_test(env)
    target_args = _get_target_args(target_under_test)

    # Check that none of the textual headers made it into the target_args provider.
    asserts.equals(env, 2, len(target_args))
    asserts.equals(
        env,
        ["rs_bindings_from_cc/test/bazel_unit_tests/target_args/nontextual.h"],
        target_args[1]["h"],
    )

    return analysistest.end(env)

textual_hdrs_not_in_targets_and_hdrs_test = crubit_make_analysis_test(
    _textual_hdrs_not_in_targets_and_hdrs_impl,
)

def _toolchain_headers_in_header_analysis_action_test_impl(ctx):
    env = analysistest.begin(ctx)
    target_under_test = analysistest.target_under_test(env)
    analysis_action = [a for a in target_under_test[ActionsInfo].actions if a.mnemonic in ("CppHeaderAnalysis", "RustBindingsFromCc")][0]
    inputs = analysis_action.inputs.to_list()
    inttypes = [i.path for i in inputs if "inttypes.h" in i.path]

    asserts.true(
        env,
        any([
            path.endswith(("/include/inttypes.h", "/c++/v1/inttypes.h"))
            for path in inttypes
        ]),
        "inttypes: %s" % inttypes,
    )

    asserts.true(
        env,
        any([i.path.endswith("rs_bindings_from_cc/test/bazel_unit_tests/target_args/someheader.h") for i in inputs]),
    )

    return analysistest.end(env)

toolchain_headers_in_header_analysis_action_test = crubit_make_analysis_test(
    _toolchain_headers_in_header_analysis_action_test_impl,
)

def _test_textual_hdrs_not_in_targets_and_hdrs():
    cc_library(
        name = "textual",
        hdrs = [
            "nontextual.h",
            "textual_in_hdrs.inc",
        ],
        srcs = ["textual_in_srcs.inc"],
        aspect_hints = ["//features/internal:testonly_supported"],
        textual_hdrs = ["textual1.inc", "textual2.h"],
    )
    attach_aspect(name = "textual_with_aspect", dep = ":textual")

    textual_hdrs_not_in_targets_and_hdrs_test(
        name = "textual_hdrs_not_in_targets_and_hdrs_test",
        target_under_test = ":textual_with_aspect",
    )

def _test_toolchain_headers_in_header_analysis_action():
    cc_library(
        name = "somelib",
        hdrs = ["someheader.h"],
        deps = [":mylib"],
        aspect_hints = ["//features/internal:testonly_supported"],
    )
    attach_aspect(name = "somelib_with_aspect", dep = ":somelib")

    toolchain_headers_in_header_analysis_action_test(
        name = "toolchain_headers_in_header_analysis_action_test",
        target_under_test = ":somelib_with_aspect",
    )

def _extra_cpp_srcs_in_header_analysis_action_test_impl(ctx):
    env = analysistest.begin(ctx)
    target_under_test = analysistest.target_under_test(env)
    analysis_action = [a for a in target_under_test[ActionsInfo].actions if a.mnemonic in ("CppHeaderAnalysis", "RustBindingsFromCc")][0]
    inputs = analysis_action.inputs.to_list()
    argv = analysis_action.argv

    extra_cpp_src_paths = [
        i.path
        for i in inputs
        if i.path.endswith("rs_bindings_from_cc/test/bazel_unit_tests/target_args/extra_cpp_src.cc")
    ]
    asserts.equals(env, 1, len(extra_cpp_src_paths), "extra_cpp_src_paths: %s" % extra_cpp_src_paths)
    if not extra_cpp_src_paths:
        return analysistest.end(env)
    extra_cpp_src_path = extra_cpp_src_paths[0]

    asserts.true(
        env,
        "--extra_cpp_srcs=" + extra_cpp_src_path in argv,
        "Expected '--extra_cpp_srcs=%s' in argv: %s" % (extra_cpp_src_path, argv),
    )
    asserts.true(
        env,
        any([
            argv[i] == "-include" and argv[i + 1] == extra_cpp_src_path
            for i in range(len(argv) - 1)
        ]),
        "Expected '-include %s' in argv: %s" % (extra_cpp_src_path, argv),
    )

    return analysistest.end(env)

extra_cpp_srcs_in_header_analysis_action_test = crubit_make_analysis_test(
    _extra_cpp_srcs_in_header_analysis_action_test_impl,
)

def _test_extra_cpp_srcs_in_header_analysis_action():
    native.genrule(
        name = "generate_extra_cpp_src",
        outs = ["extra_cpp_src.cc"],
        cmd = "touch $@",
    )
    cc_library(
        name = "somelib_with_extra_cpp_srcs",
        hdrs = ["someheader.h"],
        deps = [":mylib"],
        aspect_hints = [":somelib_with_extra_cpp_srcs_rust.hint"],
        tags = ["manual"],
    )
    rust_api_from_cpp(
        name = "somelib_with_extra_cpp_srcs_rust",
        cpp_target = ":somelib_with_extra_cpp_srcs",
        cpp_srcs = ["extra_cpp_src.cc"],
        tags = ["manual"],
    )
    attach_aspect(
        name = "somelib_with_extra_cpp_srcs_with_aspect",
        dep = ":somelib_with_extra_cpp_srcs",
    )

    extra_cpp_srcs_in_header_analysis_action_test(
        name = "extra_cpp_srcs_in_header_analysis_action_test",
        target_under_test = ":somelib_with_extra_cpp_srcs_with_aspect",
    )

def _generated_headers_specified_with_full_path_impl(ctx):
    env = analysistest.begin(ctx)
    target_under_test = analysistest.target_under_test(env)
    target_args = _get_target_args(target_under_test)

    asserts.equals(env, 2, len(target_args))
    header_path = target_args[1]["h"][0]
    asserts.true(
        env,
        header_path
            .endswith("rs_bindings_from_cc/test/bazel_unit_tests/target_args/generated.h"),
    )
    asserts.true(
        env,
        header_path.startswith(analysistest.target_bin_dir_path(env).split("/")[0] + "/"),
    )

    return analysistest.end(env)

generated_headers_specified_with_full_path_test = crubit_make_analysis_test(
    _generated_headers_specified_with_full_path_impl,
)

def _test_generated_headers_specified_with_full_path():
    native.genrule(
        name = "generate_header",
        outs = ["generated.h"],
        cmd = "touch $@",
    )
    cc_library(
        name = "use_generated",
        hdrs = [
            "generated.h",
        ],
        aspect_hints = ["//features/internal:testonly_supported"],
    )
    attach_aspect(name = "generated_header_with_aspect", dep = ":use_generated")

    generated_headers_specified_with_full_path_test(
        name = "generated_headers_specified_with_full_path_test",
        target_under_test = ":generated_header_with_aspect",
    )

def _target_features_empty_test_impl(ctx):
    env = analysistest.begin(ctx)
    target_under_test = analysistest.target_under_test(env)
    target_args = _get_target_args(target_under_test)

    asserts.equals(env, 2, len(target_args))
    asserts.equals(
        env,
        "//rs_bindings_from_cc/test/bazel_unit_tests/target_args:mylib_empty_features",
        target_args[1]["t"].lstrip("@"),
    )
    asserts.equals(
        env,
        sorted(DEFAULT_RS_BINDINGS_FROM_CC_FEATURES) if DEFAULT_RS_BINDINGS_FROM_CC_FEATURES else None,
        target_args[1].get("f"),
    )

    return analysistest.end(env)

target_features_empty_test = crubit_make_analysis_test(
    _target_features_empty_test_impl,
    config_settings = {
        str(Label("//common/bazel_support:globally_enabled_features")): [],
    },
)

def _test_target_features_empty():
    cc_library(name = "mylib_empty_features", hdrs = ["lib.h"])
    attach_aspect(name = "mylib_empty_features_with_aspect", dep = ":mylib_empty_features")

    target_features_empty_test(
        name = "target_features_empty_test",
        target_under_test = ":mylib_empty_features_with_aspect",
    )

def _target_features_nonempty_test_impl(ctx):
    env = analysistest.begin(ctx)
    target_under_test = analysistest.target_under_test(env)
    target_args = _get_target_args(target_under_test)

    asserts.equals(env, 2, len(target_args))
    asserts.equals(
        env,
        "//rs_bindings_from_cc/test/bazel_unit_tests/target_args:mylib_nonempty_features",
        target_args[1]["t"].lstrip("@"),
    )
    asserts.equals(
        env,
        ["supported", "types"],
        target_args[1]["f"],
    )

    return analysistest.end(env)

target_features_nonempty_test = crubit_make_analysis_test(
    _target_features_nonempty_test_impl,
    config_settings = {
        str(Label("//common/bazel_support:globally_enabled_features")): [],
    },
)

def _test_target_features_nonempty():
    cc_library(name = "mylib_nonempty_features", hdrs = ["lib.h"], aspect_hints = [
        "//features/internal:testonly_supported",
        "//features/internal:testonly_types",  # merged in as well
    ])
    attach_aspect(name = "mylib_nonempty_features_with_aspect", dep = ":mylib_nonempty_features")

    target_features_nonempty_test(
        name = "target_features_nonempty_test",
        target_under_test = ":mylib_nonempty_features_with_aspect",
    )

def _virtual_include_headers_in_target_args_impl(ctx):
    env = analysistest.begin(ctx)
    target_under_test = analysistest.target_under_test(env)
    target_args = _get_target_args(target_under_test)

    asserts.equals(env, 2, len(target_args))
    asserts.equals(
        env,
        "//rs_bindings_from_cc/test/bazel_unit_tests/target_args:mylib_with_include_prefix",
        target_args[1]["t"].lstrip("@"),
    )
    headers = target_args[1]["h"]

    # The original header and its `_virtual_includes` symlink, but not the symlink of the textual
    # header, which is not mapped to the target.
    asserts.equals(env, 2, len(headers), "headers: %s" % headers)
    asserts.equals(
        env,
        "rs_bindings_from_cc/test/bazel_unit_tests/target_args/lib.h",
        headers[0],
    )
    asserts.true(
        env,
        headers[1].startswith("bazel-out"),
        "headers: %s" % headers,
    )
    asserts.true(
        env,
        "/_virtual_includes/" in headers[1],
        "headers: %s" % headers,
    )
    asserts.true(
        env,
        headers[1].endswith("/some/prefix/target_args/lib.h"),
        "headers: %s" % headers,
    )

    return analysistest.end(env)

virtual_include_headers_in_target_args_test = crubit_make_analysis_test(
    _virtual_include_headers_in_target_args_impl,
)

def _test_virtual_include_headers_in_target_args():
    cc_library(
        name = "mylib_with_include_prefix",
        hdrs = [
            "lib.h",
            "textual_in_hdrs.inc",
        ],
        strip_include_prefix = "/rs_bindings_from_cc/test/bazel_unit_tests",
        include_prefix = "some/prefix",
        aspect_hints = ["//features/internal:testonly_supported"],
    )
    attach_aspect(name = "mylib_with_include_prefix_with_aspect", dep = ":mylib_with_include_prefix")

    virtual_include_headers_in_target_args_test(
        name = "virtual_include_headers_in_target_args_test",
        target_under_test = ":mylib_with_include_prefix_with_aspect",
    )

def _cpp_deps_target_args_are_local_test_impl(ctx):
    env = analysistest.begin(ctx)
    target_under_test = analysistest.target_under_test(env)

    # `cpp_deps` mappings must be passed to this target's own bindings action...
    analysis_action = [
        a
        for a in target_under_test[ActionsInfo].actions
        if a.mnemonic in ("CppHeaderAnalysis", "RustBindingsFromCc")
    ][0]
    argv = analysis_action.argv
    action_targets = [
        json.decode(argv[i + 1])["t"].lstrip("@")
        for i in range(len(argv) - 1)
        if argv[i] == "--target_to_arg"
    ]
    asserts.true(
        env,
        "//rs_bindings_from_cc/test/bazel_unit_tests/target_args:mylib" in action_targets,
        "Expected :mylib in action --target_to_arg: %s" % action_targets,
    )

    # ...but must not leak into the `RustBindingsFromCcInfo` providers exported to dependents.
    exported_targets = [x["t"].lstrip("@") for x in _get_target_args(target_under_test)]
    asserts.equals(
        env,
        [
            "//:_nothing_should_depend_on_private_builtin_hdrs",
            "//rs_bindings_from_cc/test/bazel_unit_tests/target_args:somelib_with_cpp_deps",
        ],
        exported_targets,
    )
    exported_named_dep_owners = [
        str(d.dep.owner).lstrip("@")
        for d in target_under_test[RustBindingsFromCcInfo].extra_named_deps.to_list()
        if not _is_std(d.dep.owner)
    ]
    asserts.equals(
        env,
        [
            "//rs_bindings_from_cc/test/bazel_unit_tests/target_args:somelib_with_cpp_deps",
        ],
        exported_named_dep_owners,
    )
    asserts.equals(
        env,
        [],
        target_under_test[RustBindingsFromCcInfo].pass_through_dep_variant_infos.to_list(),
    )

    return analysistest.end(env)

cpp_deps_target_args_are_local_test = crubit_make_analysis_test(
    _cpp_deps_target_args_are_local_test_impl,
)

def _test_cpp_deps_target_args_are_local():
    cc_library(
        name = "somelib_with_cpp_deps",
        hdrs = ["someheader.h"],
        aspect_hints = [":somelib_with_cpp_deps_rust.hint"],
        tags = ["manual"],
    )
    rust_api_from_cpp(
        name = "somelib_with_cpp_deps_rust",
        cpp_target = ":somelib_with_cpp_deps",
        cpp_srcs = ["extra_cpp_src.cc"],
        cpp_deps = [":mylib"],
        tags = ["manual"],
    )
    attach_aspect(
        name = "somelib_with_cpp_deps_with_aspect",
        dep = ":somelib_with_cpp_deps",
    )

    cpp_deps_target_args_are_local_test(
        name = "cpp_deps_target_args_are_local_test",
        target_under_test = ":somelib_with_cpp_deps_with_aspect",
    )

_SKIP_DEPENDENCY_FUNCTION_BODIES_FLAG = "--skip_dependency_function_bodies"
_FORMATTER_FLAGS = (
    "--clang_format_exe_path",
    "--rustfmt_exe_path",
    "--rustfmt_config_path",
)

def _get_header_analysis_action(target_under_test):
    return [
        a
        for a in target_under_test[ActionsInfo].actions
        if a.mnemonic in ("CppHeaderAnalysis", "RustBindingsFromCc")
    ][0]

def _get_header_analysis_argv(target_under_test):
    return _get_header_analysis_action(target_under_test).argv

def _skip_dependency_function_bodies_default_test_impl(ctx):
    env = analysistest.begin(ctx)
    argv = _get_header_analysis_argv(analysistest.target_under_test(env))

    # The flag is omitted by default, because older `rs_bindings_from_cc`
    # binaries don't accept it.
    asserts.equals(
        env,
        [],
        [arg for arg in argv if arg.startswith(_SKIP_DEPENDENCY_FUNCTION_BODIES_FLAG)],
    )

    return analysistest.end(env)

skip_dependency_function_bodies_default_test = crubit_make_analysis_test(
    _skip_dependency_function_bodies_default_test_impl,
)

def _skip_dependency_function_bodies_disabled_test_impl(ctx):
    env = analysistest.begin(ctx)
    argv = _get_header_analysis_argv(analysistest.target_under_test(env))

    asserts.true(env, _SKIP_DEPENDENCY_FUNCTION_BODIES_FLAG + "=false" in argv)

    return analysistest.end(env)

skip_dependency_function_bodies_disabled_test = crubit_make_analysis_test(
    _skip_dependency_function_bodies_disabled_test_impl,
    config_settings = {
        str(Label("//rs_bindings_from_cc/bazel_support:skip_dependency_function_bodies")): False,
    },
)

def _test_skip_dependency_function_bodies():
    skip_dependency_function_bodies_default_test(
        name = "skip_dependency_function_bodies_default_test",
        target_under_test = ":somelib_with_aspect",
    )
    skip_dependency_function_bodies_disabled_test(
        name = "skip_dependency_function_bodies_disabled_test",
        target_under_test = ":somelib_with_aspect",
    )

def _format_generated_bindings_default_test_impl(ctx):
    env = analysistest.begin(ctx)
    action = _get_header_analysis_action(analysistest.target_under_test(env))
    input_paths = {f.path: True for f in action.inputs.to_list()}
    for flag in _FORMATTER_FLAGS:
        asserts.true(env, flag in action.argv, "expected {} in argv".format(flag))
        flag_value = action.argv[action.argv.index(flag) + 1]
        asserts.true(env, flag_value in input_paths, "expected {} in inputs".format(flag_value))

    return analysistest.end(env)

format_generated_bindings_default_test = crubit_make_analysis_test(
    _format_generated_bindings_default_test_impl,
)

def _format_generated_bindings_disabled_test_impl(ctx):
    env = analysistest.begin(ctx)
    target_under_test = analysistest.target_under_test(env)
    action = _get_header_analysis_action(target_under_test)
    for flag in _FORMATTER_FLAGS:
        asserts.equals(
            env,
            [],
            [arg for arg in action.argv if arg.startswith(flag)],
        )
    inputs = action.inputs.to_list()
    asserts.equals(
        env,
        [],
        [f.path for f in inputs if f.basename == "rustfmt.toml"],
    )
    if action.mnemonic == "CppHeaderAnalysis":
        asserts.equals(
            env,
            [],
            [f.path for f in inputs if "clang-format" in f.basename or "rustfmt" in f.basename],
        )

    # Skipping the `native.alias` fast path must still preserve default `supported` features.
    expected_suffix = ":" + target_under_test.label.name.removesuffix("_with_aspect")
    self_args = [
        x
        for x in _get_target_args(target_under_test)
        if x["t"].endswith(expected_suffix)
    ]
    asserts.equals(env, 1, len(self_args))
    asserts.true(env, "supported" in self_args[0].get("f", []))

    return analysistest.end(env)

format_generated_bindings_disabled_test = crubit_make_analysis_test(
    _format_generated_bindings_disabled_test_impl,
)

def _test_format_generated_bindings():
    cc_library(
        name = "somelib_with_default_formatting",
        hdrs = ["someheader.h"],
        aspect_hints = [":somelib_with_default_formatting_rust.hint"],
        tags = ["manual"],
    )
    rust_api_from_cpp(
        name = "somelib_with_default_formatting_rust",
        cpp_target = ":somelib_with_default_formatting",
        tags = ["manual"],
    )
    attach_aspect(
        name = "somelib_with_default_formatting_with_aspect",
        dep = ":somelib_with_default_formatting",
    )
    format_generated_bindings_default_test(
        name = "format_generated_bindings_default_test",
        target_under_test = ":somelib_with_default_formatting_with_aspect",
    )

    cc_library(
        name = "somelib_without_formatting",
        hdrs = ["someheader.h"],
        aspect_hints = [":somelib_without_formatting_rust.hint"],
        tags = ["manual"],
    )
    rust_api_from_cpp(
        name = "somelib_without_formatting_rust",
        cpp_target = ":somelib_without_formatting",
        format_generated_bindings = False,
        tags = ["manual"],
    )
    attach_aspect(
        name = "somelib_without_formatting_with_aspect",
        dep = ":somelib_without_formatting",
    )
    format_generated_bindings_disabled_test(
        name = "format_generated_bindings_disabled_test",
        target_under_test = ":somelib_without_formatting_with_aspect",
    )

    cc_library(
        name = "somelib_without_formatting_select",
        hdrs = ["someheader.h"],
        aspect_hints = [":somelib_without_formatting_select_rust.hint"],
        tags = ["manual"],
    )
    rust_api_from_cpp(
        name = "somelib_without_formatting_select_rust",
        cpp_target = ":somelib_without_formatting_select",
        format_generated_bindings = select({"//conditions:default": False}),
        tags = ["manual"],
    )
    attach_aspect(
        name = "somelib_without_formatting_select_with_aspect",
        dep = ":somelib_without_formatting_select",
    )
    format_generated_bindings_disabled_test(
        name = "format_generated_bindings_select_disabled_test",
        target_under_test = ":somelib_without_formatting_select_with_aspect",
    )

def target_args_test(name):
    """Sets up rust_bindings_from_cc_aspect test suite.

    Args:
      name: name of the test suite"""
    _test_targets_and_headers()
    _test_targets_and_headers_propagate_with_cc_infos()
    _test_textual_hdrs_not_in_targets_and_hdrs()
    _test_lib_has_toolchain_targets_and_headers()
    _test_toolchain_headers_in_header_analysis_action()
    _test_extra_cpp_srcs_in_header_analysis_action()
    _test_generated_headers_specified_with_full_path()
    _test_target_features_empty()
    _test_target_features_nonempty()
    _test_virtual_include_headers_in_target_args()
    _test_cpp_deps_target_args_are_local()
    _test_skip_dependency_function_bodies()
    _test_format_generated_bindings()

    native.test_suite(
        name = name,
        tests = [
            ":targets_and_headers_test",
            ":targets_and_headers_propagate_with_cc_info_test",
            ":textual_hdrs_not_in_targets_and_hdrs_test",
            ":lib_has_toolchain_targets_and_headers_test",
            ":toolchain_headers_in_header_analysis_action_test",
            ":extra_cpp_srcs_in_header_analysis_action_test",
            ":generated_headers_specified_with_full_path_test",
            ":target_features_empty_test",
            ":target_features_nonempty_test",
            ":virtual_include_headers_in_target_args_test",
            ":cpp_deps_target_args_are_local_test",
            ":skip_dependency_function_bodies_default_test",
            ":skip_dependency_function_bodies_disabled_test",
            ":format_generated_bindings_default_test",
            ":format_generated_bindings_disabled_test",
            ":format_generated_bindings_select_disabled_test",
        ],
    )
