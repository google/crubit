# Part of the Crubit project, under the Apache License v2.0 with LLVM
# Exceptions. See /LICENSE for license information.
# SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

# Regression test for absl::Span crate name hardcoding.
#
# Historically, the Crubit generator hardcoded the name of the `absl::Span`
# bindings crate as `::span`. This caused issues when:
# 1. Crate renaming was enabled (which mangles the crate name to its label-encoded version).
# 2. A user-defined Rust library also named `span` was present in the dependency
#    graph (e.g. via `additional_rust_srcs`), causing `::span` to resolve to the
#    wrong crate.
#
# This test verifies that we can compile bindings that use `absl::Span` even when
# a conflicting user-defined `span` crate is present in the dependencies,
# provided that crate renaming is enabled.

package(
    default_testonly = 1,
)
