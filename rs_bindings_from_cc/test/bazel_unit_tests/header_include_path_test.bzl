# Part of the Crubit project, under the Apache License v2.0 with LLVM
# Exceptions. See /LICENSE for license information.
# SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

"""Tests for `header_include_path`."""

load("@bazel_skylib//lib:unittest.bzl", "asserts", "unittest")
load(
    "//rs_bindings_from_cc/bazel_support:generate_bindings.bzl",
    "header_include_path",
)

def _fake_hdr(path, root_path = "", workspace_root = ""):
    return struct(
        path = path,
        root = struct(path = root_path),
        owner = struct(workspace_root = workspace_root) if workspace_root != None else None,
    )

def _header_include_path_test_impl(ctx):
    env = unittest.begin(ctx)

    # Main-repo source header.
    asserts.equals(
        env,
        "foo/bar.h",
        header_include_path(_fake_hdr("foo/bar.h"), {}),
    )

    # Main-repo generated header.
    asserts.equals(
        env,
        "foo/gen.h",
        header_include_path(
            _fake_hdr("bazel-out/k8-fastbuild/bin/foo/gen.h", root_path = "bazel-out/k8-fastbuild/bin"),
            {},
        ),
    )

    # External-repo source header whose workspace root is in include_roots.
    asserts.equals(
        env,
        "absl/base/internal/endian.h",
        header_include_path(
            _fake_hdr(
                "external/abseil-cpp+/absl/base/internal/endian.h",
                workspace_root = "external/abseil-cpp+",
            ),
            {"external/abseil-cpp+": True},
        ),
    )

    # External-repo generated header whose output workspace root is in include_roots.
    asserts.equals(
        env,
        "absl/base/gen.h",
        header_include_path(
            _fake_hdr(
                "bazel-out/k8-fastbuild/bin/external/abseil-cpp+/absl/base/gen.h",
                root_path = "bazel-out/k8-fastbuild/bin",
                workspace_root = "external/abseil-cpp+",
            ),
            {"bazel-out/k8-fastbuild/bin/external/abseil-cpp+": True},
        ),
    )

    # External-repo header whose workspace root is NOT in include_roots
    # (for example, a filegroup with no CcInfo quote-include root).
    asserts.equals(
        env,
        "external/llvm_toolchain_llvm/include/c++/v1/vector",
        header_include_path(
            _fake_hdr(
                "external/llvm_toolchain_llvm/include/c++/v1/vector",
                workspace_root = "external/llvm_toolchain_llvm",
            ),
            {"external/llvm_toolchain_llvm/include/c++/v1": True},
        ),
    )

    return unittest.end(env)

header_include_path_test = unittest.make(_header_include_path_test_impl)

def header_include_path_test_suite(name):
    unittest.suite(
        name,
        header_include_path_test,
    )
