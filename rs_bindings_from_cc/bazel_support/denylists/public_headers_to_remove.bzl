# Part of the Crubit project, under the Apache License v2.0 with LLVM
# Exceptions. See /LICENSE for license information.
# SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

"""Specific headers, in specific targets, which do not receive Rust bindings."""

visibility("private")

# NOTE: Only the BUILD file in this package may load this file (enforced by `visibility("private")`).
# `rust_bindings_from_cc_aspect` reads the denylist through the `:public_headers_to_remove` target
# instead. If a widely loaded .bzl file loaded it, every edit here would affect every package that
# uses Crubit, and BTR Guardian (<internal link>) would throttle even one-line header denylist
# changes.
#
# There are three reasons to add a header to this list:
# 1. The header triggers a bug in Crubit. In that case, it should be associated with a bug link.
# 2. The header is unparseable on its own. In that case, a comment like `# unparseable` suffices.
#    (For example, this is expected on targets with `features=["-parse_headers"]`.)
# 3. The header is owned by another target as well, and we want to mark the _other_ one as
#    canonically owning it. In that case, the comment should point to the other target.
#    Note: If a non-Crubit `cc_library` with compiled `srcs` delegates header ownership to a
#    dependency, it must also be listed in `_NON_CRUBIT_TARGETS_DELEGATING_HEADERS` in
#    `rs_bindings_from_cc/bazel_support/rust_bindings_from_cc_aspect.bzl` so the aspect still
#    propagates through it.
PUBLIC_HEADERS_TO_REMOVE = {
    "//rs_bindings_from_cc/test/disable/disable_header:test_lib": [
        "rs_bindings_from_cc/test/disable/disable_header/disabled_header.h",
    ],
}
