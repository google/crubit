load(
    "@rules_rust//rust:defs.bzl",
    "rust_library",
)
load(
    "//bazel:cpp_api_from_rust.bzl",
    "cpp_api_from_rust",
)
load(
    "//cc_bindings_from_rs/test/golden:golden_test.bzl",
    "golden_test",
)
load(
    "//common:crubit_wrapper_macros_oss.bzl",
    "crubit_cc_test",
)

package(default_applicable_licenses = ["//:license"])

rust_library(
    name = "arrays",
    srcs = ["arrays.rs"],
    aspect_hints = [
        "//features:movable_return_values",
        "//features:supported",
    ],
    edition = "2024",
    proc_macro_deps = [
        "//support:crubit_annotate",
    ],
)

golden_test(
    name = "arrays_golden_test",
    basename = "arrays",
    golden_h = "arrays_cc_api.h",
    golden_rs = "arrays_cc_api_impl.rs",
    rust_library = "arrays",
)

cpp_api_from_rust(
    name = "arrays_cc_api",
    testonly = 1,
    crate = ":arrays",
)

crubit_cc_test(
    name = "arrays_test",
    srcs = ["arrays_test.cc"],
    deps = [
        ":arrays_cc_api",
        "//support:movable",
        "//support/internal:bindings_support",
        "@googletest//:gtest_main",
    ],
)

rust_library(
    name = "layout_compat_tuple_arrays",
    srcs = ["layout_compat_tuple_arrays.rs"],
    aspect_hints = [
        "//features:layout_compat_tuple",
    ],
    edition = "2024",
    proc_macro_deps = [
        "//support:crubit_annotate",
    ],
)

golden_test(
    name = "layout_compat_tuple_arrays_golden_test",
    basename = "layout_compat_tuple_arrays",
    golden_h = "layout_compat_tuple_arrays_cc_api.h",
    golden_rs = "layout_compat_tuple_arrays_cc_api_impl.rs",
    rust_library = "layout_compat_tuple_arrays",
)

cpp_api_from_rust(
    name = "layout_compat_tuple_arrays_cc_api",
    testonly = 1,
    crate = ":layout_compat_tuple_arrays",
)

crubit_cc_test(
    name = "layout_compat_tuple_arrays_test",
    srcs = ["layout_compat_tuple_arrays_test.cc"],
    deps = [
        ":layout_compat_tuple_arrays_cc_api",
        "//support:movable",
        "//support/internal:bindings_support",
        "@googletest//:gtest_main",
    ],
)
