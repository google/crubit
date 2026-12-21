# Part of the Crubit project, under the Apache License v2.0 with LLVM
# Exceptions. See /LICENSE for license information.
# SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

"""A transition that helps us build the rs_bindings_from_cc tool."""

_USE_ACTUAL_BINDINGS_GENERATOR = str(Label("//rs_bindings_from_cc/bazel_support:use_actual_bindings_generator"))
_USE_ACTUAL_DEPS = str(Label("//rs_bindings_from_cc/bazel_support:use_actual_deps"))

def _rust_bindings_from_cc_transition_impl(settings, _attr):
    out = {
        _USE_ACTUAL_BINDINGS_GENERATOR: False,
        _USE_ACTUAL_DEPS: False,
    }

    return out

rust_bindings_from_cc_transition = transition(
    implementation = _rust_bindings_from_cc_transition_impl,
    inputs = [
    ],
    outputs = [
        _USE_ACTUAL_BINDINGS_GENERATOR,
        _USE_ACTUAL_DEPS,
    ],
)
