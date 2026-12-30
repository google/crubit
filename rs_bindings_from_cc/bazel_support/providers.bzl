# Part of the Crubit project, under the Apache License v2.0 with LLVM
# Exceptions. See /LICENSE for license information.
# SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

"""All providers involved in C++/Rust interop."""

AdditionalRustSrcsProviderInfo = provider(
    doc = """
The provider that specifies the Rust source files to be included in the Rust crate along with
generated Rust bindings of this C++ target.
""",
    fields = {
        "srcs": "The Rust source files to be included in addition to generated Rust bindings.",
        "compile_data": "List of files available to the Rust source files at compile time " +
                        "(e.g. via `include_str!` or `include_bytes!`).",
        "compile_data_targets": "List of Target objects from `compile_data`, used for `$(execpath ...)` " +
                                "expansion in `rustc_flags` and `rustc_env`.",
        "namespace_path": "The namespace path for the Rust source files.",
        "deps": "List of DepVariantInfo of other libraries to be linked to this library target. " +
                "These can be either other `rust_library` targets or `cc_library` targets if " +
                "linking a native library.",
        "link_deps": "List of DepVariantInfo of native libraries to be linked to this library target.",
        "cc_deps": "List of DepVariantInfo of cc_library targets whose crubit-generated bindings " +
                   "will be linked to this library target.",
        "cpp_deps": "List of CcInfo of C++ dependencies of the generated C++ implementation " +
                    "(which also compiles `cpp_srcs`).",
        "cpp_deps_for_bindings": "List of Crubit-enabled Target objects from `cpp_deps` whose " +
                                 "bindings are made available locally when `cpp_srcs` is non-empty.",
        "unstable_rust_features": "List of unstable rustc features to enable via `#![feature(...)]`.",
        "crate_features": "List of features to enable for this crate via `--cfg feature=\"...\"`.",
        "rustc_flags": "List of additional compiler flags passed to `rustc`.",
        "rustc_env": "Dictionary of additional environment variables to set for `rustc`.",
        "rustc_env_files": "List of files containing additional environment variables to set for `rustc`.",
        "cpp_srcs": "List of C++ source files to be concatenated to the Crubit-generated C++ source.",
        "root_namespaces": "List of C++ namespaces to re-export at the root of the generated Rust bindings.",
        "aliases": "A target-to-string dictionary mapping targets to their crate names for renaming.",
        "crubit_target": "The label (string) that `extract_cpp` used for the embedded C++ in " +
                         "`srcs`, passed to rustc as `CRUBIT_TARGET`. Empty if the embedded C++ " +
                         "isn't extracted.",
        "format_generated_bindings": "Whether to format generated `*_rust_api_impl.cc` and " +
                                     "`*_rust_api.rs` files with `clang-format` and `rustfmt`.",
    },
)

RustBindingsFromCcInfo = provider(
    doc = ("A provider that contains compile and linking information for the generated" +
           " `.cc` and `.rs` files."),
    fields = {
        "cc_info": ("A CcInfo provider for the implementation of the API projection, " +
                    "or None if this is a real Rust target. Its compilation context exports " +
                    "only the module map of the C++ target and the module maps in " +
                    "`support_cc_info`, so that a dependent's `_rust_api_impl.cc` can include " +
                    "them under `layering_check`."),
        "support_cc_info": ("An optional CcInfo whose compilation context exports the module " +
                            "maps of the `cpp_deps` of this target and of its " +
                            "transitive dependencies. Generated code can include these support " +
                            "headers (for example `co_crubit_abi.h`) in any target that uses " +
                            "the corresponding bridged type, even through a type alias."),
        "dep_variant_info": ("A DepVariantInfo provider that carries information about the " +
                             "generated bindings (compiled `.rs` file)."),
        "pass_through_dep_variant_infos": ("A depset of DepVariantInfo providers that should be " +
                                           "passed through to downstream bindings in case the " +
                                           "target doesn't get bindings."),
        "extra_named_deps": "An optional AliasableDepInfo depset that lists the crates of " +
                            "the generated bindings of direct and indirect c++ dependencies.",
        "target_args": ("A depset of strings, each one representing a mapping of target " +
                        "to its per-target arguments (headers, features, crate name) in json format:\n\n" +
                        "{'t': <target>, 'h': [<header>], 'f': [<feature>], 'c': <crate_name>}"),
        "namespaces": ("A json file containing the namespace hierarchy for the target we " +
                       "are generating bindings for, or None."),
        "additional_rust_srcs": ("A depset of files containing all files that appear in an " +
                                 "additional_rust_srcs aspect hint."),
    },
)

RustToolchainHeadersInfo = provider(
    doc = "A provider that contains all toolchain C++ headers",
    fields = {"headers": "depset"},
)

GeneratedBindingsInfo = provider(
    doc = "A provider that contains the generated C++ and Rust source files.",
    fields = {
        "cc_file": "The generated C++ source file.",
        "rust_file": "The generated Rust source file.",
        "error_report_file": ("The generated error report in JSON format, or None if error " +
                              "reports are disabled (see the `generate_error_report` flag)."),
    },
)

DepsForBindingsInfo = provider(
    doc = """A provider that serves to pass on dependencies needed when compiling the generated
          Rust and C++ files.""",
    fields = {
        "deps_for_rs_file": "list[DepVariantInfo]",
        "deps_for_cc_file": "list[CcInfo]",
    },
)

RustBindingsFromCcToolchainInfo = provider(
    doc = """A provider for platform-specific data, provided as a toolchain.""",
    fields = {
        "binary": "The label for the rs_bindings_from_cc binary",
        "builtin_headers": "The list of clang builtin headers.",
        "stl_headers": "The list of STL headers.",
        "supports_public_header_includes": "Whether the rs_bindings_from_cc binary accepts --public_header_includes.",
    },
)
