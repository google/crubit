# Part of the Crubit project, under the Apache License v2.0 with LLVM
# Exceptions. See /LICENSE for license information.
# SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

"""A shared list of supported features, including fine grained additions to `:supported`."""

visibility(["//..."])

SUPPORTED_FEATURES = [
    "supported",
    "assume_lifetimes",
    "template_instantiation",
    "proto_references",
    "always_specialize_generics_in_cpp_api_from_rust",
    "forward_declare",
    "iterator_item_references",
    "nonnull_smart_pointers",
    "reserve_standard_macros",
    "constant_arrays",
    "enum_api_v2",
    "param_name_insensitive_operator_lookup",
    "strong_ordering_traits",
    "absl_hash_value",
    "ctor_plain_values",
]

# Default Crubit features enabled on targets processed by `rs_bindings_from_cc`
# that do not specify explicit Crubit `aspect_hints`.
DEFAULT_RS_BINDINGS_FROM_CC_FEATURES = SUPPORTED_FEATURES

# Per-feature denylists live in features/denylists/supported_feature_denylists.bzl, not here, so
# that editing them only affects one package instead of every package that loads this file.
