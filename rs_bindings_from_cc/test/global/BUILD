load("//bazel:rust_api_from_cpp.bzl", "rust_api_from_cpp")
load(
    "//common:crubit_wrapper_macros_oss.bzl",
    "crubit_rust_test",
)
load("//rs_bindings_from_cc/test:test_bindings.bzl", "crubit_test_cc_library")
load(
    "//rs_bindings_from_cc/test/golden:golden_test.bzl",
    "golden_test",
)

package(default_applicable_licenses = ["//:license"])

crubit_test_cc_library(
    name = "global",
    srcs = [
        "global.cc",
    ],
    hdrs = ["global.h"],
    deps = ["@abseil-cpp//absl/strings:string_view"],
)

rust_api_from_cpp(
    name = "global_rust",
    cpp_target = ":global",
)

crubit_test_cc_library(
    name = "global_lifetimes",
    srcs = ["global_lifetimes.cc"],
    hdrs = ["global_lifetimes.h"],
    deps = [
        "//support:lifetime_annotations",
        "@abseil-cpp//absl/types:span",
    ],
)

rust_api_from_cpp(
    name = "global_lifetimes_rust",
    cpp_target = ":global_lifetimes",
)

golden_test(
    name = "global_lifetimes_golden_test",
    basename = "global_lifetimes",
    cc_library = "global_lifetimes",
    golden_cc = "global_lifetimes_api_impl.cc",
    golden_rs = "global_lifetimes_rs_api.rs",
    requires_header_modules = True,
)

golden_test(
    name = "global_golden_test",
    basename = "global",
    cc_library = "global",
    golden_cc = "global_api_impl.cc",
    golden_rs = "global_rs_api.rs",
)

crubit_rust_test(
    name = "test",
    srcs = ["test.rs"],
    deps = [
        ":global_rust",
        "//support/ffi_11",
        "@crate_index//:googletest",
    ],
)

crubit_rust_test(
    name = "lifetimes_test",
    srcs = ["lifetimes_test.rs"],
    deps = [
        ":global_lifetimes_rust",
        "//support/ffi_11",
        "@abseil-cpp//absl/types:span_rust",
        "@crate_index//:googletest",
    ],
)
