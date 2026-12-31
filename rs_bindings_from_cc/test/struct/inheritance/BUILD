load("@rules_cc//cc:cc_library.bzl", "cc_library")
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
    name = "upcast",
    hdrs = ["upcast.h"],
)

rust_api_from_cpp(
    name = "upcast_rust",
    cpp_target = ":upcast",
)

crubit_rust_test(
    name = "upcast_test",
    srcs = ["upcast_test.rs"],
    deps = [
        ":upcast_rust",
        "//support:ctor",
        "//support:oops",
        "@crate_index//:googletest",
        "@crate_index//:static_assertions",  # v1
    ],
)

cc_library(
    name = "not_crubit_enabled",
    hdrs = ["not_crubit_enabled.h"],
)

crubit_test_cc_library(
    name = "inherited_methods",
    hdrs = ["inherited_methods.h"],
    deps = [":not_crubit_enabled"],
)

rust_api_from_cpp(
    name = "inherited_methods_rust",
    cpp_target = ":inherited_methods",
)

golden_test(
    name = "inherited_methods_golden_test",
    basename = "inherited_methods",
    cc_library = "inherited_methods",
    golden_rs = "inherited_methods_rs_api.rs",
)

crubit_rust_test(
    name = "inherited_methods_test",
    srcs = ["inherited_methods_test.rs"],
    deps = [
        ":inherited_methods_rust",
        "//support:oops",
        "@crate_index//:googletest",
    ],
)

crubit_test_cc_library(
    name = "virtual_base_ctor_dtor",
    srcs = ["virtual_base_ctor_dtor.cc"],
    hdrs = ["virtual_base_ctor_dtor.h"],
)

rust_api_from_cpp(
    name = "virtual_base_ctor_dtor_rust",
    cpp_target = ":virtual_base_ctor_dtor",
)

crubit_rust_test(
    name = "virtual_base_ctor_dtor_test",
    srcs = ["virtual_base_ctor_dtor_test.rs"],
    deps = [
        ":virtual_base_ctor_dtor_rust",
        "//support:ctor",
        "@crate_index//:googletest",
    ],
)

crubit_test_cc_library(
    name = "template_base",
    hdrs = ["template_base.h"],
    aspect_hints = ["//features:oo_casting_crtp_or_other_template"],
    deps = ["//support:annotations"],
)

rust_api_from_cpp(
    name = "template_base_rust",
    cpp_target = ":template_base",
)

crubit_rust_test(
    name = "template_base_test",
    srcs = ["template_base_test.rs"],
    deps = [
        ":template_base_rust",
        "//support:oops",
        "@crate_index//:googletest",
    ],
)
