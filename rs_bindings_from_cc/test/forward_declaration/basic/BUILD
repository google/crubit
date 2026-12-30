load("//bazel:rust_api_from_cpp.bzl", "rust_api_from_cpp")
load(
    "//common:crubit_wrapper_macros_oss.bzl",
    "crubit_rust_test",
)
load("//rs_bindings_from_cc/test:test_bindings.bzl", "crubit_test_cc_library")

package(default_applicable_licenses = ["//:license"])

crubit_test_cc_library(
    name = "forward_declaration",
    srcs = [
        "forward_declaration.cc",
    ],
    hdrs = ["forward_declaration.h"],
    aspect_hints = ["//features:supported"],
)

rust_api_from_cpp(
    name = "forward_declaration_rust",
    cpp_target = ":forward_declaration",
)

# Basic but odd uses of forward declaration. Actually, these usages aren't _that_ odd: Crubit
# constructs a 'virtual' header that `#include` headers in a target, so forward_declaration.h
# can happen after concatenating a few headers.
crubit_rust_test(
    name = "test",
    srcs = ["test.rs"],
    deps = [
        ":forward_declaration_rust",
        "@crate_index//:googletest",
    ],
)

crubit_test_cc_library(
    name = "elaborated_type_specifier",
    hdrs = ["elaborated_type_specifier.h"],
    aspect_hints = ["//features:supported"],
)

rust_api_from_cpp(
    name = "elaborated_type_specifier_rust",
    cpp_target = ":elaborated_type_specifier",
)

crubit_rust_test(
    name = "elaborated_type_specifier_test",
    srcs = ["elaborated_type_specifier_test.rs"],
    deps = [
        ":elaborated_type_specifier_rust",
        "@crate_index//:googletest",
    ],
)
