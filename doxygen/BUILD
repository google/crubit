# Part of the Crubit project, under the Apache License v2.0 with LLVM
# Exceptions. See /LICENSE for license information.
# SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

load(":doxygen.bzl", "crubit_doxygen")

package(default_applicable_licenses = ["//:license"])

crubit_doxygen(
    name = "crubit_stdlib_doxygen",
    doxyfile = "Doxyfile",
    deps = [
        "//support/rs:box",
        "//support/rs:char",
        "//support/rs:dyn_callable",
        "//support/rs:enum",
        "//support/rs:fn",
        "//support/rs:fn_ref",
        "//support/rs:int",
        "//support/rs:iterator_adapter",
        "//support/rs:option",
        "//support/rs:pin_box",
        "//support/rs:result",
        "//support/rs:rs_alloc",
        "//support/rs:rs_core",
        "//support/rs:rs_std",
        "//support/rs:slice_box",
        "//support/rs:slice_ref",
        "//support/rs:str_box",
        "//support/rs:str_ref",
        "//support/rs:traits",
        "//support/rs:tuple",
        "//support/rs:unit",
        "//support/rs:vec",
    ],
)
