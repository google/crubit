# Part of the Crubit project, under the Apache License v2.0 with LLVM
# Exceptions. See /LICENSE for license information.
# SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

"""This module contains unit tests for the main generated files of cc_bindings_from_rs."""

load(
    "@rules_rust//rust:defs.bzl",
    "rust_binary",
    "rust_library",
    "rust_proc_macro",
    "rust_test",
)
load("@bazel_skylib//lib:unittest.bzl", "analysistest", "asserts")
load(
    "//cc_bindings_from_rs/bazel_support:cc_bindings_from_rust_aspect.bzl",
    "private_common_attrs",
)
load(
    "//cc_bindings_from_rs/bazel_support:providers.bzl",
    "CcBindingsFromRustInfo",
)
load(
    "//cc_bindings_from_rs/test/bazel/unit_tests/unit_test_helpers:attach_aspect.bzl",
    "ActionsInfo",
    "attach_aspect",
)
load(
    "//common:crubit_wrapper_macros_oss.bzl",
    "crubit_make_analysis_test",
)
load(
    "//rs_bindings_from_cc/bazel_support:encode_raw_string_as_crate_name.bzl",
    "encode_raw_string_as_crate_name",
)

def _find_actions_by_mnemonic(env, expected_mnemonic):
    """Searches `target_actions` for all actions with `expected_mnemonic`.

    Args:
      env: A test environment struct received from `analysistest.begin(ctx)`
      expected_mnemonic: string to be compared against `Action.mnemonic`
                         (see https://bazel.build/rules/lib/Action#mnemonic)

    Returns:
      Actions  - The actions with the given mnemonic.
    """
    return [
        a
        for a in analysistest.target_under_test(env)[ActionsInfo].actions
        if a.mnemonic == expected_mnemonic
    ]

def _find_action_by_mnemonic(env, expected_mnemonic):
    """Searches `target_actions` for a single one with `expected_mnemonic`.

    Will throw or assert if there are no matching actions, or if there is
    more than one matching action.

    Args:
      env: A test environment struct received from `analysistest.begin(ctx)`
      expected_mnemonic: string to be compared against `Action.mnemonic`
                         (see https://bazel.build/rules/lib/Action#mnemonic)

    Returns:
      Action  - The action with the given mnemonic.
    """
    matching_actions = _find_actions_by_mnemonic(env, expected_mnemonic)
    if len(matching_actions) != 1:
        fail("Expected exactly one action matching %s, got %d: %r" % (expected_mnemonic, len(matching_actions), matching_actions))
    return matching_actions[0]

def _remove_ext(f):
    """Takes a File and returns its `path` with `extension` removed.

    Args:
      f: File - https://bazel.build/rules/lib/File

    Returns:
      string - the path of `f` with `extension` removed
    """
    f.path.removesuffix(f.extension)

def _has_arg_with_suffix(cmdline, suffix):
    """Returns True if there is an arugment on the command line that ends with `suffix`.

    Args:
      cmdline - List[String]
      suffix - String

    Returns:
      bool - Whether `suffix` appears on the command line as a suffix.
    """
    for arg in cmdline:
        if arg.endswith(suffix):
            return True
    return False

def _has_arg_with_prefix(cmdline, prefix):
    """Returns True if there is an arugment on the command line that starts with `prefix`.

    Args:
      cmdline - List[String]
      prefix - String

    Returns:
      bool - Whether `prefix` appears on the command line as a prefix.
    """
    for arg in cmdline:
        if arg.startswith(prefix):
            return True
    return False

def _has_file_with_name_prefix(files, basename_prefix):
    """Returns true if `files` contains an element that starts with `basename_prefix`.

    Args:
      files - List[File]: https://bazel.build/rules/lib/File
      basename_prefix - String

    Returns:
      bool - Whether a file with the given basename prefix is found.
    """
    matching_files = [f for f in files if f.basename.startswith(basename_prefix)]
    return len(matching_files) > 0

def _header_generation_test_impl(ctx):
    env = analysistest.begin(ctx)

    # Verify that `CcBindingsFromRust` propagates inputs and rustc flags from the
    # target create.
    generate_action = _find_action_by_mnemonic(env, "CcBindingsFromRust")
    generate_action_inputs = generate_action.inputs.to_list()
    asserts.true(
        env,
        "rusty_lib.rs" in [i.basename for i in generate_action_inputs],
        "Expected to find `rusty_lib.rs` in the action inputs, got {}.".format(
            generate_action_inputs,
        ),
    )

    # ":emptylib" is a dependency of the crate for which we are generating bindings.
    # Similarly to how it's output libemptylib-{hash}.{rlib|rmeta} is an input to the `Rustc`
    # compile action, it should also be an input to the `CcBindingsFromRust` bindings generating
    # action.
    asserts.true(
        env,
        _has_file_with_name_prefix(generate_action_inputs, "libemptylib-"),
        "Expected to find `libemptylib-HASH` in the action inputs, got {}.".format(generate_action_inputs),
    )

    # Verify that `CcBindingsFromRust` generates:
    # 1) `generated_header` ("..._cc_api.h")
    # 2) `generated_impl` ("..._cc_api_impl.rs")
    generated_outputs = generate_action.outputs.to_list()
    asserts.equals(env, 2, len(generated_outputs))
    generated_header = generated_outputs[0]
    asserts.equals(env, "rusty_lib.h", generated_header.basename)
    generated_impl = generated_outputs[1]
    asserts.equals(env, "rusty_lib_cc_api_impl.rs", generated_impl.basename)

    [rustc_action] = [action for action in _find_actions_by_mnemonic(env, "Rustc") if generated_impl.path in [input.path for input in action.inputs.to_list()]]

    # Extract `rustc_rlib` output.
    rustc_rlibs = [o for o in rustc_action.outputs.to_list() if o.extension == "rlib"]
    asserts.equals(env, 1, len(rustc_rlibs))
    rustc_rlib = rustc_rlibs[0]

    # Verify that `cc_info.compilation_context.direct_headers` contains `generated_header`.
    target_under_test = analysistest.target_under_test(env)
    asserts.true(env, CcBindingsFromRustInfo in target_under_test)
    cc_info = target_under_test[CcBindingsFromRustInfo].cc_info
    asserts.true(env, len(cc_info.compilation_context.direct_headers) == 1)
    # cc_info_header = cc_info.compilation_context.direct_headers[0]
    # asserts.equals(env, generated_header, cc_info_header)

    # Verify that `cc_info.linker_input.linker_inputs` contains `rustc_rlib`.
    cc_info_links_rustc_output = False
    for linker_input in cc_info.linking_context.linker_inputs.to_list():
        static_libs = [lib.static_library for lib in linker_input.libraries if lib.static_library]
        for static_lib in static_libs:
            # Using `_remove_ext` because `rustc_rlib` has `.rlib`
            # extension, but `static_library` has `.a` extension.
            if _remove_ext(rustc_rlib) == _remove_ext(static_lib):
                cc_info_links_rustc_output = True
    asserts.true(env, cc_info_links_rustc_output)

    remap_actions = [
        action
        for action in target_under_test[ActionsInfo].actions
        if any([f.basename.endswith(".remap_paths") for f in action.outputs.to_list()])
    ]
    asserts.equals(
        env,
        [],
        remap_actions,
        "Expected no .remap_paths FileWrite action for cc_bindings_from_rs impl crate",
    )

    return analysistest.end(env)

header_generation_test = crubit_make_analysis_test(_header_generation_test_impl)

def _cmdline_flags_test_impl(ctx):
    env = analysistest.begin(ctx)

    bindings_action = _find_action_by_mnemonic(env, "CcBindingsFromRust")
    cmdline = bindings_action.argv

    rusty_lib_crate_name = encode_raw_string_as_crate_name(str(Label(":rusty_lib")))
    emptylib_crate_name = encode_raw_string_as_crate_name(str(Label(":emptylib")))

    asserts.true(
        env,
        rusty_lib_crate_name in cmdline,
        "Expected to find label-encoded --source-crate-name {} on the command line, got {}.".format(
            rusty_lib_crate_name,
            cmdline,
        ),
    )
    asserts.true(
        env,
        _has_arg_with_prefix(cmdline, "--extern=" + rusty_lib_crate_name + "="),
        "Expected to find label-encoded --extern={} on the command line, got {}.".format(
            rusty_lib_crate_name,
            cmdline,
        ),
    )
    asserts.true(
        env,
        _has_arg_with_prefix(cmdline, "--extern=" + emptylib_crate_name + "="),
        "Expected to find label-encoded --extern={} on the command line, got {}.".format(
            emptylib_crate_name,
            cmdline,
        ),
    )

    return analysistest.end(env)

cmdline_flags_test = crubit_make_analysis_test(_cmdline_flags_test_impl)

def _path_mapping_test_impl(ctx):
    env = analysistest.begin(ctx)

    bindings_action = _find_action_by_mnemonic(env, "CcBindingsFromRust")

    out_dir_prefix = analysistest.target_bin_dir_path(env).split("/")[0] + "/"
    for key, val in bindings_action.env.items():
        asserts.false(
            env,
            out_dir_prefix in val,
            "Expected no raw output-root path in CcBindingsFromRust env[{}], got {}.".format(key, val),
        )
    if "LD_LIBRARY_PATH" in bindings_action.env:
        asserts.equals(
            env,
            "${rustc_lib_dir}",
            bindings_action.env["LD_LIBRARY_PATH"],
            "Expected LD_LIBRARY_PATH to use process_wrapper placeholder",
        )
        asserts.true(
            env,
            _has_arg_with_prefix(bindings_action.argv, "rustc_lib_dir="),
            "Expected --subst rustc_lib_dir=... in argv, got {}.".format(bindings_action.argv),
        )

    return analysistest.end(env)

path_mapping_test = crubit_make_analysis_test(_path_mapping_test_impl)

_RUSTFMT_TEST_ATTRS = {
    "_rustfmt": private_common_attrs["_rustfmt"],
    "_rustfmt_cfg": private_common_attrs["_rustfmt_cfg"],
}

def _rs_impl_formatting_default_test_impl(ctx):
    env = analysistest.begin(ctx)
    bindings_action = _find_action_by_mnemonic(env, "CcBindingsFromRust")
    cmdline = bindings_action.argv
    inputs = [i.short_path for i in bindings_action.inputs.to_list()]
    rustfmt = ctx.executable._rustfmt.short_path
    rustfmt_cfg = ctx.file._rustfmt_cfg.short_path

    asserts.false(env, "--rustfmt-exe-path" in cmdline, "Expected no --rustfmt-exe-path by default: %s" % cmdline)
    asserts.false(env, "--rustfmt-config-path" in cmdline, "Expected no --rustfmt-config-path by default: %s" % cmdline)
    asserts.false(env, rustfmt_cfg in inputs, "Expected no rustfmt config (%s) input by default: %s" % (rustfmt_cfg, inputs))
    asserts.false(env, rustfmt in inputs, "Expected no rustfmt binary (%s) input by default: %s" % (rustfmt, inputs))
    asserts.true(env, "--clang-format-exe-path" in cmdline, "Expected --clang-format-exe-path by default: %s" % cmdline)

    return analysistest.end(env)

rs_impl_formatting_default_test = crubit_make_analysis_test(
    _rs_impl_formatting_default_test_impl,
    attrs = _RUSTFMT_TEST_ATTRS,
)

def _rs_impl_formatting_golden_test_impl(ctx):
    env = analysistest.begin(ctx)
    bindings_action = _find_action_by_mnemonic(env, "CcBindingsFromRust")
    cmdline = bindings_action.argv
    inputs = [i.short_path for i in bindings_action.inputs.to_list()]
    rustfmt = ctx.executable._rustfmt.short_path
    rustfmt_cfg = ctx.file._rustfmt_cfg.short_path

    asserts.true(env, "--rustfmt-exe-path" in cmdline, "Expected --rustfmt-exe-path for golden tests: %s" % cmdline)
    asserts.true(env, "--rustfmt-config-path" in cmdline, "Expected --rustfmt-config-path for golden tests: %s" % cmdline)
    asserts.true(env, rustfmt_cfg in inputs, "Expected rustfmt config (%s) input for golden tests: %s" % (rustfmt_cfg, inputs))
    asserts.true(env, rustfmt in inputs, "Expected rustfmt binary (%s) input for golden tests: %s" % (rustfmt, inputs))
    asserts.true(env, "--clang-format-exe-path" in cmdline, "Expected --clang-format-exe-path for golden tests: %s" % cmdline)

    return analysistest.end(env)

rs_impl_formatting_golden_test = crubit_make_analysis_test(
    _rs_impl_formatting_golden_test_impl,
    attrs = _RUSTFMT_TEST_ATTRS,
    config_settings = {
        str(Label("//common/bazel_support:is_golden_test")): True,
    },
)

def _skips_non_library_target_test_impl(ctx):
    env = analysistest.begin(ctx)
    target_under_test = analysistest.target_under_test(env)

    asserts.false(
        env,
        CcBindingsFromRustInfo in target_under_test,
        "Expected cc_bindings_from_rust_aspect not to produce CcBindingsFromRustInfo for non-library Rust targets.",
    )
    asserts.equals(
        env,
        [],
        _find_actions_by_mnemonic(env, "CcBindingsFromRust"),
    )

    return analysistest.end(env)

skips_non_library_target_test = crubit_make_analysis_test(_skips_non_library_target_test_impl)

def _tests():
    rust_library(
        name = "rusty_lib",
        srcs = ["rusty_lib.rs", "other_file.rs"],
        deps = [":emptylib"],
        tags = ["manual"],
    )

    rust_library(
        name = "emptylib",
        srcs = ["empty.rs"],
    )
    attach_aspect(name = "rusty_lib_bindings", dep = ":rusty_lib")

    rust_test(
        name = "rusty_test",
        srcs = ["empty.rs"],
        aspect_hints = ["//features:supported"],
        deps = [":rusty_lib"],
        tags = ["manual"],
    )
    attach_aspect(
        name = "rusty_test_bindings",
        testonly = True,
        dep = ":rusty_test",
    )

    rust_test(
        name = "rusty_crate_test",
        crate = ":rusty_lib",
        tags = ["manual"],
    )
    attach_aspect(
        name = "rusty_crate_test_bindings",
        testonly = True,
        dep = ":rusty_crate_test",
    )

    rust_binary(
        name = "rusty_bin",
        srcs = ["empty_bin.rs"],
        deps = [":rusty_lib"],
        tags = ["manual"],
    )
    attach_aspect(
        name = "rusty_bin_bindings",
        dep = ":rusty_bin",
    )

    rust_proc_macro(
        name = "rusty_proc_macro",
        srcs = ["empty.rs"],
        tags = ["manual"],
    )
    attach_aspect(
        name = "rusty_proc_macro_bindings",
        dep = ":rusty_proc_macro",
    )

    header_generation_test(
        name = "header_generation_test",
        target_under_test = ":rusty_lib_bindings",
    )

    cmdline_flags_test(
        name = "cmdline_flags_test",
        target_under_test = ":rusty_lib_bindings",
    )

    path_mapping_test(
        name = "path_mapping_test",
        target_under_test = ":rusty_lib_bindings",
    )

    rs_impl_formatting_default_test(
        name = "rs_impl_formatting_default_test",
        target_under_test = ":rusty_lib_bindings",
    )

    rs_impl_formatting_golden_test(
        name = "rs_impl_formatting_golden_test",
        target_under_test = ":rusty_lib_bindings",
    )

    skips_non_library_target_test(
        name = "skips_rust_test_test",
        target_under_test = ":rusty_test_bindings",
    )

    skips_non_library_target_test(
        name = "skips_rust_crate_test_test",
        target_under_test = ":rusty_crate_test_bindings",
    )

    skips_non_library_target_test(
        name = "skips_rust_binary_test",
        target_under_test = ":rusty_bin_bindings",
    )

    skips_non_library_target_test(
        name = "skips_rust_proc_macro_test",
        target_under_test = ":rusty_proc_macro_bindings",
    )

def generating_files_test(name):
    """Sets up generating_files_test test suite.

    Args:
      name: name of the test suite"""
    _tests()

    native.test_suite(
        name = name,
        tests = [
            ":header_generation_test",
            ":cmdline_flags_test",
            ":path_mapping_test",
            ":rs_impl_formatting_default_test",
            ":rs_impl_formatting_golden_test",
            ":skips_rust_test_test",
            ":skips_rust_crate_test_test",
            ":skips_rust_binary_test",
            ":skips_rust_proc_macro_test",
        ],
    )
