# Part of the Crubit project, under the Apache License v2.0 with LLVM
# Exceptions. See /LICENSE for license information.
# SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

"""Rule and provider for the Crubit `public_headers_to_remove` header denylist."""

visibility(["//rs_bindings_from_cc/bazel_support/..."])

PublicHeadersToRemoveInfo = provider(
    doc = "Provider for headers excluded from Crubit bindings generation.",
    fields = {
        "headers": "A dict[Label, list[str]] mapping a target label to header short_paths to exclude.",
    },
)

def _public_headers_to_remove_impl(ctx):
    return [
        PublicHeadersToRemoveInfo(
            headers = {Label(k): v for k, v in ctx.attr.headers.items()},
        ),
    ]

public_headers_to_remove = rule(
    implementation = _public_headers_to_remove_impl,
    attrs = {
        "headers": attr.string_list_dict(
            doc = "A dict mapping a target label string to a list of header short_paths to exclude.",
        ),
    },
    provides = [PublicHeadersToRemoveInfo],
)
