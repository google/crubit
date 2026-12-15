load("//bazel:rust_api_from_cpp.bzl", "rust_api_from_cpp")
load("//common:crubit_wrapper_macros_oss.bzl", "crubit_rust_test")
load("//rs_bindings_from_cc/test:test_bindings.bzl", "crubit_test_cc_library")

package(default_applicable_licenses = ["//:license"])

crubit_rust_test(
    name = "main",
    srcs = ["test.rs"],
    deps = [
        "//support:ctor",
        "//support/cc_std",
        "//support/ffi_11",
        "@crate_index//:googletest",
    ],
)

crubit_rust_test(
    name = "check_cc_std_in_deps",
    srcs = ["test.rs"],
    deps = [
        "//support:ctor",
        "//support/cc_std",
        "//support/ffi_11",
        "@crate_index//:googletest",
    ],
)

crubit_test_cc_library(
    name = "source_location",
    hdrs = ["source_location.h"],
)

rust_api_from_cpp(
    name = "source_location_rust",
    cpp_target = ":source_location",
    # Only built via `crubit_rust_test` (on-demand Crubit at HEAD) until the
    # `std::source_location` suppression rolls into the prebuilt Crosstool.
    tags = ["manual"],
)

crubit_rust_test(
    name = "source_location_test",
    srcs = ["source_location_test.rs"],
    proc_macro_deps = [
        "//common:item_exists",
    ],
    deps = [
        ":source_location_rust",
        "//support/cc_std",
        "@crate_index//:googletest",
    ],
)
