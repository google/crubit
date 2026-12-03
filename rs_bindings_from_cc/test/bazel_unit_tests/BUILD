load(
    "//rs_bindings_from_cc/test/bazel_unit_tests:escape_cpp_target_name_test.bzl",
    "escape_cpp_target_name_test_suite",
)
load(
    "//rs_bindings_from_cc/test/bazel_unit_tests:rust_api_from_cpp_features_test.bzl",
    "rust_api_from_cpp_features_test_suite",
)

package(default_applicable_licenses = ["//:license"])

escape_cpp_target_name_test_suite(name = "escape_cpp_target_name_test")

rust_api_from_cpp_features_test_suite(name = "rust_api_from_cpp_features_test")
