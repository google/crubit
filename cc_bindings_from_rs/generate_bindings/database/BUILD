load(
    "@rules_rust//rust:defs.bzl",
    "rust_library",
)
load(
    "//common:crubit_wrapper_macros_oss.bzl",
    "crubit_rust_test",
)

package(
    default_applicable_licenses = ["//:license"],
    default_visibility = ["//:__subpackages__"],
)

rust_library(
    name = "database",
    srcs = [
        "adt_core_bindings.rs",
        "code_snippet.rs",
        "db.rs",
        "fully_qualified_name.rs",
        "include_guard.rs",
        "lib.rs",
        "static_method_mode.rs",
        "ty_category.rs",
        "type_location.rs",
    ],
    edition = "2024",
    deps = [
        "//cc_bindings_from_rs:crubit_attr",
        "//cc_bindings_from_rs:rustversion",
        "//common:arc_anyhow",
        "//common:code_gen_utils",
        "//common:crubit_abi_type",
        "//common:crubit_feature",
        "//common:dyn_format",
        "//common:error_report",
        "//common:memoized",
        "@crate_index//:flagset",  # v0_4
        "@crate_index//:proc-macro2",
        "@crate_index//:quote",  # v1
    ],
)

crubit_rust_test(
    name = "fully_qualified_name_test",
    srcs = ["fully_qualified_name_test.rs"],
    deps = [
        ":database",
        "//cc_bindings_from_rs:run_compiler_test_support",
        "@crate_index//:googletest",
    ],
)
