load("@rules_shell//shell:sh_test.bzl", "sh_test")
load("//rs_bindings_from_cc/test:test_bindings.bzl", "crubit_test_cc_library")
load("//rs_bindings_from_cc/test/golden:golden_test.bzl", "generated_bindings", "golden_test")

package(
    features = ["header_modules"],
)

licenses(["notice"])

# Checks that the bindings don't depend on the order in which precompiled header
# modules are loaded: `:lib_ab` and `:lib_ba` have the same header, but their
# dependencies are in different orders, so their `-fmodule-file` flags are too.
# The two must get the same bindings, except for the target names.
#
# Without header modules (when
# `//rs_bindings_from_cc/bazel_support:use_header_modules` is
# off), both parse the same headers textually in the same order, so the test
# passes trivially.

crubit_test_cc_library(
    name = "lib_ab",
    # Do not sort: `lib.h` must come first so `a_macro.h` and `b_macro.h` are
    # loaded from `:shared_a` and `:shared_b` before their textual includes.
    hdrs = [
        "lib.h",
        "a_macro.h",
        "b_macro.h",
    ],
    aspect_hints = [
        "//features:macro_constants",
        "//features:supported",
    ],
    deps = [
        ":a",
        ":b",
        ":shared_a",
        ":shared_b",
        ":template",
    ],
)

crubit_test_cc_library(
    name = "lib_ba",
    # Do not sort: `lib.h` must come first so `a_macro.h` and `b_macro.h` are
    # loaded from `:shared_a` and `:shared_b` before their textual includes.
    hdrs = [
        "lib.h",
        "a_macro.h",
        "b_macro.h",
    ],
    aspect_hints = [
        "//features:macro_constants",
        "//features:supported",
    ],
    # Do not sort: `:b`/`:shared_b` must come before `:a`/`:shared_a`, the reverse of `:lib_ab`.
    deps = [
        ":b",
        ":a",
        ":shared_b",
        ":shared_a",
        ":template",
    ],
)

# `a_system_macro.h` and `b_system_macro.h` define `SYSTEM_MACRO_WITH_DIFFERENT_DEFINITIONS`
# differently. Both definitions are loaded from precompiled header modules (via `a.h` and `b.h`),
# and Clang doesn't report the macro as ambiguous, because they are system headers. Crubit must
# report it as unsupported (see `lib_system_macros_golden_test`).
crubit_test_cc_library(
    name = "lib_system_macros",
    # Do not sort: `lib_system_macros.h` must come first so `a_system_macro.h` and
    # `b_system_macro.h` are loaded from `:shared_a` and `:shared_b` before their textual includes.
    hdrs = [
        "lib_system_macros.h",
        "a_system_macro.h",
        "b_system_macro.h",
    ],
    aspect_hints = [
        "//features:macro_constants",
        "//features:supported",
    ],
    deps = [
        ":a",
        ":b",
        ":shared_a",
        ":shared_b",
    ],
)

crubit_test_cc_library(
    name = "a",
    hdrs = ["a.h"],
    deps = [
        ":shared_a",
        ":template",
        "//support:annotations",
    ],
)

crubit_test_cc_library(
    name = "b",
    hdrs = ["b.h"],
    deps = [
        ":shared_b",
        ":template",
        "//support:annotations",
    ],
)

# Named alphabetically after the `:lib_*` targets so that the `*_macro.h` headers (which are in
# `hdrs` of both `:shared_*` and `:lib_*`) are owned by `:lib_*` during `:lib_*` header analysis.
crubit_test_cc_library(
    name = "shared_a",
    hdrs = [
        "a_macro.h",
        "a_system_macro.h",
    ],
)

crubit_test_cc_library(
    name = "shared_b",
    hdrs = [
        "b_macro.h",
        "b_system_macro.h",
    ],
)

crubit_test_cc_library(
    name = "template",
    hdrs = ["template.h"],
    deps = ["//support:annotations"],
)

generated_bindings(
    name = "lib_ab_bindings",
    cc_library = ":lib_ab",
)

generated_bindings(
    name = "lib_ba_bindings",
    cc_library = ":lib_ba",
)

[
    filegroup(
        name = "%s_%s" % (lib, group),
        srcs = [":%s_bindings" % lib],
        output_group = group,
    )
    for lib in [
        "lib_ab",
        "lib_ba",
    ]
    for group in [
        "rust_file",
        "cc_file",
    ]
]

[
    sh_test(
        name = "same_%s_test" % group,
        srcs = ["same_bindings_test.sh"],
        args = [
            "$(rootpath :lib_ab_%s)" % group,
            "$(rootpath :lib_ba_%s)" % group,
        ],
        data = [
            ":lib_ab_%s" % group,
            ":lib_ba_%s" % group,
        ],
    )
    for group in [
        "rust_file",
        "cc_file",
    ]
]

golden_test(
    name = "lib_system_macros_golden_test",
    basename = "lib_system_macros",
    cc_library = ":lib_system_macros",
    golden_rs = "lib_system_macros_rs_api.rs",
    requires_header_modules = True,
)
