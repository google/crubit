"""Generates C++ bindings from Rust APIs."""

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
    default_visibility = [
        "//:__subpackages__",
        "//prototypes/projects/rust_team/crubit/crubyte:__subpackages__",
    ],
)

rust_library(
    name = "generate_bindings",
    srcs = ["lib.rs"],
    edition = "2024",
    deps = [
        ":avoid_colliding_types",
        ":format_type",
        ":generate_comment",
        ":generate_ctor",
        ":generate_enum",
        ":generate_function",
        ":generate_function_thunk",
        ":generate_struct_and_union",
        ":generate_template_specialization",
        ":generate_unsupported",
        ":get_generic_args",
        ":query_compiler",
        "//cc_bindings_from_rs:crubit_attr",
        "//cc_bindings_from_rs:rustversion",
        "//cc_bindings_from_rs:toposort",
        "//cc_bindings_from_rs/generate_bindings/database",
        "//common:arc_anyhow",
        "//common:code_gen_utils",
        "//common:crubit_abi_type",
        "//common:crubit_feature",
        "//common:dyn_format",
        "//common:error_report",
        "@crate_index//:flagset",  # v0_4
        "@crate_index//:itertools",  # v0_13
        "@crate_index//:proc-macro2",
        "@crate_index//:quote",  # v1
        "@crate_index//:syn",  # v1
    ],
)

rust_library(
    name = "avoid_colliding_types",
    srcs = ["avoid_colliding_types.rs"],
    edition = "2024",
    deps = [
        ":query_compiler",
        "//cc_bindings_from_rs:crubit_attr",
        "//cc_bindings_from_rs:rustversion",
        "//cc_bindings_from_rs:toposort",
        "//cc_bindings_from_rs/generate_bindings/database",
        "//common:arc_anyhow",
        "//common:code_gen_utils",
        "//common:crubit_abi_type",
        "//common:crubit_feature",
        "//common:dyn_format",
        "//common:error_report",
        "@crate_index//:flagset",  # v0_4
        "@crate_index//:itertools",  # v0_13
        "@crate_index//:proc-macro2",
        "@crate_index//:quote",  # v1
        "@crate_index//:syn",  # v1
    ],
)

rust_library(
    name = "format_type",
    srcs = ["format_type.rs"],
    edition = "2024",
    deps = [
        ":query_compiler",
        "//cc_bindings_from_rs:crubit_attr",
        "//cc_bindings_from_rs:rustversion",
        "//cc_bindings_from_rs:toposort",
        "//cc_bindings_from_rs/generate_bindings/database",
        "//common:arc_anyhow",
        "//common:code_gen_utils",
        "//common:crubit_abi_type",
        "//common:crubit_feature",
        "//common:dyn_format",
        "//common:error_report",
        "@crate_index//:flagset",  # v0_4
        "@crate_index//:itertools",  # v0_13
        "@crate_index//:proc-macro2",
        "@crate_index//:quote",  # v1
        "@crate_index//:syn",  # v1
    ],
)

rust_library(
    name = "generate_comment",
    srcs = ["generate_comment.rs"],
    edition = "2024",
    deps = [
        ":query_compiler",
        "//cc_bindings_from_rs:crubit_attr",
        "//cc_bindings_from_rs:rustversion",
        "//cc_bindings_from_rs:toposort",
        "//cc_bindings_from_rs/generate_bindings/database",
        "//common:arc_anyhow",
        "//common:code_gen_utils",
        "//common:crubit_abi_type",
        "//common:crubit_feature",
        "//common:dyn_format",
        "//common:error_report",
        "@crate_index//:flagset",  # v0_4
        "@crate_index//:itertools",  # v0_13
        "@crate_index//:proc-macro2",
        "@crate_index//:quote",  # v1
        "@crate_index//:syn",  # v1
    ],
)

rust_library(
    name = "get_generic_args",
    srcs = ["get_generic_args.rs"],
    edition = "2024",
    deps = [
        ":query_compiler",
        "//cc_bindings_from_rs:crubit_attr",
        "//cc_bindings_from_rs:rustversion",
        "//cc_bindings_from_rs:toposort",
        "//cc_bindings_from_rs/generate_bindings/database",
        "//common:arc_anyhow",
        "//common:code_gen_utils",
        "//common:crubit_abi_type",
        "//common:crubit_feature",
        "//common:dyn_format",
        "//common:error_report",
        "@crate_index//:flagset",  # v0_4
        "@crate_index//:itertools",  # v0_13
        "@crate_index//:proc-macro2",
        "@crate_index//:quote",  # v1
        "@crate_index//:syn",  # v1
    ],
)

rust_library(
    name = "generate_function_thunk",
    srcs = ["generate_function_thunk.rs"],
    edition = "2024",
    deps = [
        ":format_type",
        ":query_compiler",
        "//cc_bindings_from_rs:crubit_attr",
        "//cc_bindings_from_rs:rustversion",
        "//cc_bindings_from_rs:toposort",
        "//cc_bindings_from_rs/generate_bindings/database",
        "//common:arc_anyhow",
        "//common:code_gen_utils",
        "//common:crubit_abi_type",
        "//common:crubit_feature",
        "//common:dyn_format",
        "//common:error_report",
        "@crate_index//:flagset",  # v0_4
        "@crate_index//:itertools",  # v0_13
        "@crate_index//:proc-macro2",
        "@crate_index//:quote",  # v1
        "@crate_index//:syn",  # v1
    ],
)

rust_library(
    name = "generate_ctor",
    srcs = ["generate_ctor.rs"],
    edition = "2024",
    deps = [
        ":generate_function_thunk",
        ":query_compiler",
        "//cc_bindings_from_rs:crubit_attr",
        "//cc_bindings_from_rs:rustversion",
        "//cc_bindings_from_rs:toposort",
        "//cc_bindings_from_rs/generate_bindings/database",
        "//common:arc_anyhow",
        "//common:code_gen_utils",
        "//common:crubit_abi_type",
        "//common:crubit_feature",
        "//common:dyn_format",
        "//common:error_report",
        "@crate_index//:flagset",  # v0_4
        "@crate_index//:itertools",  # v0_13
        "@crate_index//:proc-macro2",
        "@crate_index//:quote",  # v1
        "@crate_index//:syn",  # v1
    ],
)

rust_library(
    name = "generate_enum",
    srcs = ["generate_enum.rs"],
    edition = "2024",
    deps = [
        ":format_type",
        ":generate_comment",
        ":query_compiler",
        "//cc_bindings_from_rs:crubit_attr",
        "//cc_bindings_from_rs:rustversion",
        "//cc_bindings_from_rs:toposort",
        "//cc_bindings_from_rs/generate_bindings/database",
        "//common:arc_anyhow",
        "//common:code_gen_utils",
        "//common:crubit_abi_type",
        "//common:dyn_format",
        "//common:error_report",
        "@crate_index//:itertools",  # v0_13
        "@crate_index//:proc-macro2",
        "@crate_index//:quote",  # v1
        "@crate_index//:syn",  # v1
    ],
)

rust_library(
    name = "generate_unsupported",
    srcs = ["generate_unsupported.rs"],
    edition = "2024",
    deps = [
        ":generate_comment",
        ":query_compiler",
        "//cc_bindings_from_rs:crubit_attr",
        "//cc_bindings_from_rs:rustversion",
        "//cc_bindings_from_rs:toposort",
        "//cc_bindings_from_rs/generate_bindings/database",
        "//common:arc_anyhow",
        "//common:code_gen_utils",
        "//common:crubit_abi_type",
        "//common:crubit_feature",
        "//common:dyn_format",
        "//common:error_report",
        "@crate_index//:flagset",  # v0_4
        "@crate_index//:itertools",  # v0_13
        "@crate_index//:proc-macro2",
        "@crate_index//:quote",  # v1
        "@crate_index//:syn",  # v1
    ],
)

rust_library(
    name = "generate_function",
    srcs = ["generate_function.rs"],
    edition = "2024",
    deps = [
        ":format_type",
        ":generate_comment",
        ":generate_function_thunk",
        ":get_generic_args",
        ":query_compiler",
        "//cc_bindings_from_rs:crubit_attr",
        "//cc_bindings_from_rs:rustversion",
        "//cc_bindings_from_rs:toposort",
        "//cc_bindings_from_rs/generate_bindings/database",
        "//common:arc_anyhow",
        "//common:code_gen_utils",
        "//common:crubit_abi_type",
        "//common:crubit_feature",
        "//common:dyn_format",
        "//common:error_report",
        "@crate_index//:flagset",  # v0_4
        "@crate_index//:itertools",  # v0_13
        "@crate_index//:proc-macro2",
        "@crate_index//:quote",  # v1
        "@crate_index//:syn",  # v1
    ],
)

rust_library(
    name = "generate_struct_and_union",
    srcs = ["generate_struct_and_union.rs"],
    edition = "2024",
    deps = [
        ":avoid_colliding_types",
        ":format_type",
        ":generate_comment",
        ":generate_ctor",
        ":generate_enum",
        ":generate_function",
        ":generate_function_thunk",
        ":generate_unsupported",
        ":get_generic_args",
        ":query_compiler",
        "//cc_bindings_from_rs:crubit_attr",
        "//cc_bindings_from_rs:rustversion",
        "//cc_bindings_from_rs:toposort",
        "//cc_bindings_from_rs/generate_bindings/database",
        "//common:arc_anyhow",
        "//common:code_gen_utils",
        "//common:crubit_abi_type",
        "//common:crubit_feature",
        "//common:dyn_format",
        "//common:error_report",
        "@crate_index//:flagset",  # v0_4
        "@crate_index//:itertools",  # v0_13
        "@crate_index//:proc-macro2",
        "@crate_index//:quote",  # v1
        "@crate_index//:syn",  # v1
    ],
)

rust_library(
    name = "generate_template_specialization",
    srcs = ["generate_template_specialization.rs"],
    edition = "2024",
    deps = [
        ":format_type",
        ":generate_ctor",
        ":generate_enum",
        ":generate_struct_and_union",
        ":generate_unsupported",
        ":query_compiler",
        "//cc_bindings_from_rs:crubit_attr",
        "//cc_bindings_from_rs:rustversion",
        "//cc_bindings_from_rs:toposort",
        "//cc_bindings_from_rs/generate_bindings/database",
        "//common:arc_anyhow",
        "//common:code_gen_utils",
        "//common:crubit_abi_type",
        "//common:crubit_feature",
        "//common:dyn_format",
        "//common:error_report",
        "@crate_index//:flagset",  # v0_4
        "@crate_index//:itertools",  # v0_13
        "@crate_index//:proc-macro2",
        "@crate_index//:quote",  # v1
        "@crate_index//:syn",  # v1
    ],
)

crubit_rust_test(
    name = "format_type_test",
    srcs = ["format_type_test.rs"],
    deps = [
        ":format_type",
        ":generate_bindings",
        ":query_compiler",
        ":test_helpers",
        "//cc_bindings_from_rs:run_compiler_test_support",
        "//cc_bindings_from_rs/generate_bindings/database",
        "//common:code_gen_utils",
        "//common:crubit_feature",
        "//common:token_stream_matchers",
        "@crate_index//:proc-macro2",
        "@crate_index//:quote",  # v1
    ],
)

crubit_rust_test(
    name = "avoid_colliding_types_test",
    srcs = ["avoid_colliding_types_test.rs"],
    deps = [
        ":avoid_colliding_types",
        ":generate_bindings",
        "//cc_bindings_from_rs:run_compiler_test_support",
    ],
)

crubit_rust_test(
    name = "generate_bindings_test",
    srcs = ["generate_bindings_test.rs"],
    # Each test runs rustc on a snippet (~0.5s each), so shard the ~85 tests.
    shard_count = 16,
    deps = [
        ":generate_bindings",
        ":test_helpers",
        "//cc_bindings_from_rs:run_compiler_test_support",
        "//cc_bindings_from_rs:rustversion",
        "//common:code_gen_utils",
        "//common:crubit_feature",
        "//common:error_report",
        "//common:token_stream_matchers",
        "//common:token_stream_printer",
        "@crate_index//:googletest",
        "@crate_index//:proc-macro2",
        "@crate_index//:quote",  # v1
    ],
)

crubit_rust_test(
    name = "generate_function_test",
    srcs = ["generate_function_test.rs"],
    deps = [
        ":test_helpers",
        "//common:code_gen_utils",
        "//common:crubit_feature",
        "//common:token_stream_matchers",
        "@crate_index//:flagset",  # v0_4
        "@crate_index//:proc-macro2",
        "@crate_index//:quote",  # v1
    ],
)

crubit_rust_test(
    name = "generate_struct_and_union_test",
    srcs = ["generate_struct_and_union_test.rs"],
    deps = [
        ":test_helpers",
        "//common:crubit_feature",
        "//common:token_stream_matchers",
        "@crate_index//:flagset",  # v0_4
        "@crate_index//:quote",  # v1
    ],
)

rust_library(
    name = "test_helpers",
    testonly = True,
    srcs = [
        "test_helpers.rs",
    ],
    edition = "2024",
    deps = [
        ":generate_bindings",
        "//cc_bindings_from_rs:run_compiler_test_support",
        "//cc_bindings_from_rs/generate_bindings/database",
        "//common:arc_anyhow",
        "//common:code_gen_utils",
        "//common:crubit_feature",
        "//common:dyn_format",
        "//common:error_report",
        "@crate_index//:flagset",  # v0_4
    ],
)

rust_library(
    name = "query_compiler",
    srcs = [
        "query_compiler.rs",
    ],
    edition = "2024",
    deps = [
        "//cc_bindings_from_rs:crubit_attr",
        "//cc_bindings_from_rs:rustversion",
        "//cc_bindings_from_rs/generate_bindings/database",
        "//common:arc_anyhow",
        "//common:error_report",
        "@crate_index//:itertools",  # v0_13
    ],
)
