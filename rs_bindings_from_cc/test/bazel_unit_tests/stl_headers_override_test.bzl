# Part of the Crubit project, under the Apache License v2.0 with LLVM
# Exceptions. See /LICENSE for license information.
# SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

"""Unit tests for STL libc++ include directory override helpers in `generate_bindings.bzl`."""

load("@bazel_skylib//lib:unittest.bzl", "asserts", "unittest")
load(
    "//rs_bindings_from_cc/bazel_support:generate_bindings.bzl",
    "generate_bindings_testing",
)

def _stl_libcxx_dirs_test_impl(ctx):
    env = unittest.begin(ctx)
    get_dirs = generate_bindings_testing.get_stl_libcxx_dirs

    asserts.equals(env, [], get_dirs([]))
    asserts.equals(
        env,
        [],
        get_dirs([struct(path = "external/sysroot+/usr/include/stdlib.h")]),
    )
    asserts.equals(
        env,
        [
            "external/docker_toolchain+/stl_headers/include/c++/v1",
            "external/docker_toolchain+/stl_headers/include/x86_64-unknown-linux-gnu/c++/v1",
        ],
        get_dirs([
            struct(path = "external/docker_toolchain+/stl_headers/include/x86_64-unknown-linux-gnu/c++/v1/__config_site"),
            struct(path = "external/docker_toolchain+/stl_headers/include/c++/v1/vector"),
            struct(path = "external/docker_toolchain+/stl_headers/include/c++/v1/string"),
            struct(path = "external/docker_toolchain+/usr/include/stdio.h"),
        ]),
    )
    return unittest.end(env)

_stl_libcxx_dirs_test = unittest.make(_stl_libcxx_dirs_test_impl)

def _override_stl_libcxx_flags_test_impl(ctx):
    env = unittest.begin(ctx)
    override_flags = generate_bindings_testing.override_stl_libcxx_flags

    stl_dirs = [
        "external/docker_toolchain+/stl_headers/include/c++/v1",
        "external/docker_toolchain+/stl_headers/include/x86_64-unknown-linux-gnu/c++/v1",
    ]
    cmd = [
        "-std=c++20",
        "-nostdinc++",
        "-isystem/opt/llvm/include/c++/v1",
        "-isystem",
        "/opt/llvm/include/x86_64-unknown-linux-gnu/c++/v1",
        "-isystem",
        "/usr/local/lib/gcc/x86_64-linux-gnu/16.2.0/include",
        "-isystem",
        "/opt/llvm/lib/clang/23/include",
        "-isystem/usr/include",
        "-isystem",
        "external/docker_toolchain+/stl_headers/include/c++/v1",
        "-fno-exceptions",
    ]
    expected = [
        "-nostdinc++",
        "-isystem",
        "external/docker_toolchain+/stl_headers/include/c++/v1",
        "-isystem",
        "external/docker_toolchain+/stl_headers/include/x86_64-unknown-linux-gnu/c++/v1",
        "-std=c++20",
        "-isystem",
        "/opt/llvm/lib/clang/23/include",
        "-isystem/usr/include",
        "-fno-exceptions",
    ]
    asserts.equals(env, expected, override_flags(cmd, stl_dirs))
    return unittest.end(env)

_override_stl_libcxx_flags_test = unittest.make(_override_stl_libcxx_flags_test_impl)

def stl_headers_override_test_suite(name):
    unittest.suite(
        name,
        _stl_libcxx_dirs_test,
        _override_stl_libcxx_flags_test,
    )
