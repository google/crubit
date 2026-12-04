load("//bazel:rust_api_from_cpp.bzl", "rust_api_from_cpp")
load("//common:crubit_wrapper_macros_oss.bzl", "crubit_rust_test")
load("//rs_bindings_from_cc/test:test_bindings.bzl", "crubit_test_cc_library")
load("//rs_bindings_from_cc/test/golden:golden_test.bzl", "golden_test")

package(
    # Build and use precompiled header modules (where supported).
    features = ["header_modules"],
)

licenses(["notice"])

# `shared.h` and `shared_macros.h` are public headers of both `:lib` and `:shared`.
#
# When header modules are used, `:lib`'s header analysis parses `shared.h` textually (as a header
# of `:lib` itself), and also loads the declarations of `shared.h` from the precompiled module of
# `:shared` (which `uses_shared.h` imports via `:user_of_shared`). Clang doesn't merge all of these
# declarations, so some of them are in the AST twice. Crubit must still bind each one only once.
#
# The same goes for macros: each macro of `shared.h` and `shared_macros.h` has a textual definition
# and a definition in `:shared`'s module, and Crubit must bind each macro once.
crubit_test_cc_library(
    name = "lib",
    hdrs = [
        "shared.h",
        "shared_macros.h",
        "uses_shared.h",
    ],
    aspect_hints = [
        "//features:macro_constants",
        "//features:supported",
    ],
    deps = [
        ":shared",
        ":user_of_shared",
    ],
)

crubit_test_cc_library(
    name = "user_of_shared",
    hdrs = ["user_of_shared.h"],
    deps = [":shared"],
)

crubit_test_cc_library(
    name = "shared",
    hdrs = [
        "shared.h",
        "shared_macros.h",
    ],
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

# Checks the bindings of `:lib`. In particular, they must contain the ordinary `//` comments of
# `shared.h` and `shared_macros.h`. When header modules are used, these comments aren't in the
# precompiled header modules, so `rs_bindings_from_cc` reads them from the source of the headers
# instead. `shared_macros.h` only contains macros, so its comments must be read from the same
# (textual) copy as its macros.
#
# The golden file is specific to header modules (without them, `shared.h` is parsed once, in a
# different place), so the test doesn't compare it when they're off.
golden_test(
    name = "lib_golden_test",
    basename = "lib",
    cc_library = ":lib",
    golden_rs = "lib_rs_api.rs",
    requires_header_modules = True,
)
