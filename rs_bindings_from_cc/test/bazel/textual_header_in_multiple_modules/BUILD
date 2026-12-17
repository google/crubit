load("//bazel:rust_api_from_cpp.bzl", "rust_api_from_cpp")
load("//common:crubit_wrapper_macros_oss.bzl", "crubit_rust_test")
load("//rs_bindings_from_cc/test:test_bindings.bzl", "crubit_test_cc_library")

package(
    # Build and use precompiled header modules (where supported).
    features = ["header_modules"],
)

licenses(["notice"])

# `fwd.h` is a public header of `:lib`. `session.h`, which is a public header of both `:session_a`
# and `:session_b`, includes `fwd.h` textually.
#
# When header modules are used, `:lib`'s header analysis can load the precompiled modules of both
# `:session_a` and `:session_b`. Each of them contains its own copy of the declarations of `fwd.h`,
# at the same position (the same `#include` in `session.h`). Crubit must still bind each
# declaration of `fwd.h` only once.
crubit_test_cc_library(
    name = "lib",
    hdrs = [
        "fwd.h",
        "lib.h",
    ],
    deps = [
        ":session_a",
        ":session_b",
    ],
)

crubit_test_cc_library(
    name = "session_a",
    hdrs = ["session.h"],
    textual_hdrs = ["fwd.h"],
)

crubit_test_cc_library(
    name = "session_b",
    hdrs = ["session.h"],
    textual_hdrs = ["fwd.h"],
)

rust_api_from_cpp(
    name = "lib_rust",
    cpp_target = ":lib",
)

crubit_rust_test(
    name = "test",
    srcs = ["test.rs"],
    proc_macro_deps = [
        "//common:item_exists",
    ],
    deps = [
        ":lib_rust",
        "@crate_index//:googletest",
    ],
)
