# Part of the Crubit project, under the Apache License v2.0 with LLVM
# Exceptions. See /LICENSE for license information.
# SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

"""The `additional_rust_srcs_for_crubit_bindings` aspect hint, when attached to a `cc_library`,
specifies additional Rust source files to be included in the generated Rust crate by Crubit.

DEPRECATED: `additional_rust_srcs_for_crubit_bindings` is deprecated. Prefer `rust_api_from_cpp`,
which allows additional Rust source files to be specified directly in its `srcs` attribute.

WARNING: This presents novel compatibility problems, tread with caution. See below.

Typical uses:

 *  Adding trait implementations to a type defined in C++, which call existing C++ functions and
    methods.
 *  Renaming methods or functions to a more typical Rust name.
 *  Defining completely hand-written ABI-equivalent or automatically-bridged wrapper Rust types
    which substitute for a given C++ type. (Especially to support templates, or where Crubit's
    automatically generated struct is otherwise insufficient or unavailable.)
*   Defining inherently Rust-specific helper types, such as an iterator type for the `IntoIter`
    trait implementation of a C++ container type.

This should **not** be used to introduce substantial new functionality, because any new functions or
types defined in a `additional_rust_srcs_for_crubit_bindings` source file are inaccessible
to any C++ callers. Crubit cannot run on this file in the reverse direction (to generate C++
bindings from Rust source code).

Rust and C++ form one ecosystem: anything a Rust caller may want to do, a C++ caller may want to
do as well. Typically, abstractions should be defined in the C++ file, and exposed to Rust callers
through Crubit.

## Prelude and Standard Library

To allow Crubit bindings to be `#![no_std]` by default, the generated crate does
not include the regular `std` Rust prelude. Consequently, standard library types like `Box` have
to be imported manually:

```rust
extern crate std;

use std::boxed::Box;
```

## Compatibility

SUMMARY: If a newly-introduced item in an additional Rust source file might conflict with a future Crubit
release, then rename the C++ entity using CRUBIT_RUST_NAME.

Changes to Crubit can introduce new items into the automatically generated bindings,
which can introduce a conflict when you use `additional_rust_srcs_for_crubit_bindings`.

For example, suppose that Crubit could not generate bindings for a method `void Foo(CustomType x);`,
because `CustomType` was not yet supported. If the `additional_rust_srcs_for_crubit_bindings` source
file defines `impl MyType { pub fn Foo(&self) {} }`, then this will work... as long as Crubit does
not generate bindings for `Foo` in the future.

**Avoid this.** This will block Crubit releases!

Fortunately, Crubit supports a workaround: you can use `CRUBIT_RUST_NAME` to rename the C++ entity
to something else, if it ever receives bindings. Then the original name (or trait), which you
want to implement, cannot conflict with the future Crubit bindings.

"""

load("@rules_cc//cc/common:cc_info.bzl", "CcInfo")

# buildifier: disable=bzl-visibility
load("@rules_rust//rust/private:providers.bzl", "BuildInfo", "CrateInfo", "DepInfo", "DepVariantInfo")
load("@bazel_skylib//lib:collections.bzl", "collections")
load(
    "//bazel:additional_rust_srcs_for_crubit_bindings_allowlist.bzl",
    "ADDITIONAL_RUST_SRCS_FOR_CRUBIT_BINDINGS_USERS",
)
load("//features:crubit_feature_hint.bzl", "CrubitFeaturesInfo")
load("//rs_bindings_from_cc/bazel_support:providers.bzl", "AdditionalRustSrcsProviderInfo", "RustBindingsFromCcInfo")
load(
    "//rs_bindings_from_cc/bazel_support:rust_bindings_from_cc_aspect.bzl",
    "rust_bindings_from_cc_aspect",
)

# The allowlist lives next to the public entry point in //bazel,
# which is the only loader of this file outside Crubit's implementation once
# all users are migrated (b/315382130).
visibility(ADDITIONAL_RUST_SRCS_FOR_CRUBIT_BINDINGS_USERS + [
    "//bazel",
])

def make_additional_rust_srcs_provider(
        srcs,
        namespace_path,
        cpp_srcs,
        deps,
        cc_deps,
        cpp_deps = [],
        cpp_deps_for_bindings = [],
        unstable_rust_features = [],
        root_namespaces = [],
        aliases = {},
        link_deps = [],
        compile_data = [],
        compile_data_targets = [],
        crate_features = [],
        rustc_flags = [],
        rustc_env = {},
        rustc_env_files = [],
        crubit_target = "",
        format_generated_bindings = True):
    return AdditionalRustSrcsProviderInfo(
        srcs = srcs,
        compile_data = compile_data,
        compile_data_targets = compile_data_targets,
        namespace_path = namespace_path,
        deps = _get_additional_rust_deps_variant_info(deps),
        link_deps = _get_additional_rust_link_deps_variant_info(link_deps),
        cc_deps = _get_additional_cc_deps_variant_info(cc_deps),
        cpp_deps = [
            dep[CcInfo]
            for dep in cpp_deps
        ],
        cpp_deps_for_bindings = [
            dep
            for dep in cpp_deps_for_bindings
            if RustBindingsFromCcInfo in dep
        ],
        cpp_srcs = cpp_srcs,
        unstable_rust_features = unstable_rust_features,
        crate_features = crate_features,
        rustc_flags = rustc_flags,
        rustc_env = rustc_env,
        rustc_env_files = rustc_env_files,
        root_namespaces = root_namespaces,
        aliases = aliases,
        crubit_target = crubit_target,
        format_generated_bindings = format_generated_bindings,
    )

def _additional_rust_srcs_for_crubit_bindings_impl(ctx):
    if ctx.attr.warn_on_raw_cc_deps:
        for dep in ctx.attr.deps:
            if CcInfo in dep and CrateInfo not in dep:
                rule_label = str(ctx.label)

                # If the aspect hint was generated by `rust_api_from_cpp`, its name ends with `.hint`.
                # Trim `.hint` so the warning references the user-facing `rust_api_from_cpp` target.
                if rule_label.endswith(".hint"):
                    rule_label = rule_label[:-5]

                # buildifier: disable=print
                print(
                    ("WARNING: in {target}: direct dependency '{dep}' is a raw C++ library. " +
                     "Rust sources cannot directly use Crubit bindings of raw C++ libraries in 'deps'. " +
                     "Please wrap '{dep}' in a 'rust_api_from_cpp' target and depend on that instead, " +
                     "or use 'link_deps' if it is a link-only dependency.").format(
                        target = rule_label,
                        dep = dep.label,
                    ),
                )

    if "CRUBIT_TARGET" in ctx.attr.rustc_env:
        fail("In {}: `rustc_env` cannot set reserved variable `CRUBIT_TARGET`.".format(ctx.label))

    providers = [make_additional_rust_srcs_provider(
        ctx.attr.srcs,
        ctx.attr.namespace_path,
        ctx.attr.cpp_srcs,
        ctx.attr.deps,
        ctx.attr.cc_deps,
        ctx.attr.cpp_deps,
        ctx.attr.cpp_deps_for_bindings,
        ctx.attr.unstable_rust_features,
        ctx.attr.root_namespaces,
        aliases = ctx.attr.aliases,
        link_deps = ctx.attr.link_deps,
        compile_data = ctx.files.compile_data,
        compile_data_targets = ctx.attr.compile_data,
        crate_features = ctx.attr.crate_features,
        rustc_flags = ctx.attr.rustc_flags,
        rustc_env = ctx.attr.rustc_env,
        rustc_env_files = ctx.files.rustc_env_files,
        crubit_target = ctx.attr.crubit_target,
        format_generated_bindings = ctx.attr.format_generated_bindings,
    )]
    crubit_features = []
    for hint in ctx.attr.crubit_features:
        for feature in hint[CrubitFeaturesInfo].crubit_features:
            if feature not in crubit_features:
                crubit_features.append(feature)
    if crubit_features:
        providers.append(CrubitFeaturesInfo(crubit_features = crubit_features))
    return providers

_additional_rust_srcs_for_crubit_bindings_rule = rule(
    attrs = {
        "srcs": attr.label_list(
            allow_files = True,
            mandatory = False,
            default = [],
        ),
        "compile_data": attr.label_list(
            doc = "Files available to `srcs` at compile time (e.g. via `include_str!` or `include_bytes!`).",
            allow_files = True,
            mandatory = False,
            default = [],
        ),
        "cpp_srcs": attr.label_list(
            allow_files = [".cc"],
            doc = "The C++ source files whose contents are parsed by Clang to generate Rust bindings, and prepended to the generated C++ implementation (`rs_api_impl.cc`).",
        ),
        "namespace_path": attr.string(
            mandatory = False,
            default = "",
        ),
        "deps": attr.label_list(
            mandatory = False,
            default = [],
        ),
        "link_deps": attr.label_list(
            doc = "List of other native libraries to be linked to this library target.",
            providers = [CcInfo],
            mandatory = False,
            default = [],
        ),
        "cc_deps": attr.label_list(
            mandatory = False,
            default = [],
            aspects = [rust_bindings_from_cc_aspect],
        ),
        "cpp_deps": attr.label_list(
            mandatory = False,
            default = [],
        ),
        "cpp_deps_for_bindings": attr.label_list(
            mandatory = False,
            default = [],
            aspects = [rust_bindings_from_cc_aspect],
        ),
        "unstable_rust_features": attr.string_list(
            mandatory = False,
            default = [],
        ),
        "crate_features": attr.string_list(
            doc = "List of features to enable for this crate (passed to `rustc` via `--cfg feature=\"...\"`).",
            mandatory = False,
            default = [],
        ),
        "rustc_flags": attr.string_list(
            doc = "List of compiler flags passed to `rustc`.",
            mandatory = False,
            default = [],
        ),
        "rustc_env": attr.string_dict(
            doc = "Dictionary of additional `\"key\": \"value\"` environment variables to set for `rustc`.",
            mandatory = False,
            default = {},
        ),
        "rustc_env_files": attr.label_list(
            doc = "Files containing additional environment variables to set for `rustc`.",
            allow_files = True,
            mandatory = False,
            default = [],
        ),
        "crubit_features": attr.label_list(
            providers = [CrubitFeaturesInfo],
            mandatory = False,
            default = [Label("//features:supported")],
        ),
        "root_namespaces": attr.string_list(
            mandatory = False,
            default = [],
        ),
        "aliases": attr.label_keyed_string_dict(
            doc = "A dictionary mapping targets (C++ or Rust) to their crate names for renaming.",
            mandatory = False,
            default = {},
        ),
        "warn_on_raw_cc_deps": attr.bool(
            doc = "Whether to emit a build warning when dependencies in `deps` are raw C++ libraries without Rust bindings.",
            mandatory = False,
            default = False,
        ),
        "crubit_target": attr.string(
            doc = "Internal, for extracting embedded C++ from `srcs`; don't set it directly. The " +
                  "label that `extract_cpp` used, passed to rustc as `CRUBIT_TARGET`.",
            mandatory = False,
            default = "",
        ),
        "format_generated_bindings": attr.bool(
            doc = "Whether to format generated `*_rust_api_impl.cc` and `*_rust_api.rs` files with `clang-format` and `rustfmt`.",
            mandatory = False,
            default = True,
        ),
    },
    implementation = _additional_rust_srcs_for_crubit_bindings_impl,
    provides = [AdditionalRustSrcsProviderInfo],
)

def additional_rust_srcs_for_crubit_bindings(
        name,
        srcs = [],
        compile_data = [],
        cpp_srcs = [],
        namespace_path = "",
        deps = [],
        link_deps = [],
        cc_deps = [],
        cpp_deps = [],
        unstable_rust_features = [],
        crate_features = [],
        rustc_flags = [],
        rustc_env = {},
        rustc_env_files = [],
        crubit_features = ["supported"],
        root_namespaces = [],
        aliases = {},
        warn_on_raw_cc_deps = False,
        crubit_target = "",
        format_generated_bindings = True,
        **kwargs):
    """
    Defines an aspect hint that is used to pass extra Rust source files to `rs_bindings_from_cc` tool's `extra_rs_srcs` CLI argument.

    DEPRECATED: `additional_rust_srcs_for_crubit_bindings` is deprecated. Prefer `rust_api_from_cpp`,
    which allows additional Rust source files to be specified directly in its `srcs` attribute.

    Note: to allow Crubit bindings to be `#![no_std]` by default, the generated
    crate does not include the regular `std` Rust prelude. Standard library types
    like `Box` have to be imported manually:

    ```rust
    extern crate std;

    use std::boxed::Box;
    ```

    Args:
        name: Aspect hint name.
        srcs: The Rust source files to be included in addition to generated Rust bindings.
            Note: to allow Crubit bindings to be `#![no_std]` by default, these files do not
            include the regular `std` Rust prelude, meaning that types like `Box` have to be
            imported manually even after declaring `extern crate std;`.
        compile_data: List of files used by `srcs` at compile time (e.g. via `include_str!` or
            `include_bytes!`). These files can be referenced from `srcs` using paths relative to
            the source file, just like the `compile_data` attribute of `rust_library`.
        cpp_srcs: The C++ source files whose contents are parsed by Clang to generate Rust bindings, and prepended to the generated C++ implementation (`rs_api_impl.cc`).
            Note: if `cpp_srcs` is non-empty, the generated C++ implementation is compiled
            textually, without precompiled header modules, which is slower. Other than the wrapped
            library's own headers, headers included by `cpp_srcs` should come from
            `cpp_deps`.
        namespace_path: This allows Rust source files define new entries inside of a specific
            existing C++ namespace instead of the top level namespace. For modules which are not
            existing namespace names, use `pub mod` statement in the Rust source file instead.
        deps: List of other libraries to be linked to this library target. This accepts the same
            deps as rust_library.
        link_deps: List of other native libraries to be linked to this library target.
        cc_deps: List of cc_library targets whose crubit-generated bindings will be made available
            to this library target.
        cpp_deps: C++ dependencies of the generated C++ implementation (`_rust_api_impl.cc`),
            which also compiles `cpp_srcs`: for example, ABI support libraries for bridged types
            and headers included by `cpp_srcs`. When `cpp_srcs` is non-empty, Crubit-enabled
            `cpp_deps` are treated as bindings dependencies of the generated crate (their types may
            appear in `cpp_srcs` signatures and their crates are available to the generated Rust);
            otherwise, and for non-Crubit-enabled entries, they remain C++-only.
        root_namespaces: List of C++ namespaces to re-export at the root of the generated Rust bindings.
        unstable_rust_features: List of unstable rustc features to enable via `#![feature(...)]`.
        crate_features: List of features to enable for this crate (passed to `rustc` via
            `--cfg feature="..."`, matching `rust_library.crate_features`).
        rustc_flags: List of compiler flags passed to `rustc` (matching `rust_library.rustc_flags`).
        rustc_env: Dictionary of additional `"key": "value"` environment variables to set for
            `rustc` (matching `rust_library.rustc_env`).
        rustc_env_files: Files containing additional environment variables to set for `rustc`
            (matching `rust_library.rustc_env_files`).
        crubit_features: List of Crubit features to enable.
        aliases: A dictionary mapping targets (C++ or Rust) to their crate names for renaming.
            The keys can be Rust libraries, or either C++ libraries (e.g. `cc_library`) or their corresponding
            generated Rust bindings (e.g. `rust_api_from_cpp`).
        warn_on_raw_cc_deps: Whether to emit a warning when a direct dependency in `deps` is a raw C++ library without Rust bindings.
        crubit_target: Internal, for extracting embedded C++ from `srcs`; don't set it directly.
            The label that `extract_cpp` used, passed to rustc as `CRUBIT_TARGET`.
        format_generated_bindings: Whether to format generated `*_rust_api_impl.cc` and `*_rust_api.rs` files with `clang-format` and `rustfmt`.
        **kwargs: Args passed through to the underlying rule (visibility, etc.).
    """
    has_cpp_srcs = type(cpp_srcs) != type([]) or len(cpp_srcs) > 0
    cpp_deps_for_bindings = cpp_deps if has_cpp_srcs else []
    _additional_rust_srcs_for_crubit_bindings_rule(
        name = name,
        srcs = srcs,
        compile_data = compile_data,
        cpp_srcs = cpp_srcs,
        namespace_path = namespace_path,
        deps = deps,
        link_deps = link_deps,
        cc_deps = cc_deps,
        cpp_deps = cpp_deps,
        cpp_deps_for_bindings = cpp_deps_for_bindings,
        unstable_rust_features = unstable_rust_features,
        crate_features = crate_features,
        rustc_flags = rustc_flags,
        rustc_env = rustc_env,
        rustc_env_files = rustc_env_files,
        crubit_features = [
            f if (type(f) != "string" or f.startswith("//") or f.startswith(":") or f.startswith("@")) else Label("//features:" + f)
            for f in crubit_features
        ],
        root_namespaces = root_namespaces,
        aliases = aliases,
        warn_on_raw_cc_deps = warn_on_raw_cc_deps,
        crubit_target = crubit_target,
        format_generated_bindings = format_generated_bindings,
        **kwargs
    )

def _create_dep_variant_info(dep):
    return DepVariantInfo(
        crate_info = dep[CrateInfo] if CrateInfo in dep else None,
        dep_info = dep[DepInfo] if DepInfo in dep else None,
        build_info = dep[BuildInfo] if BuildInfo in dep else None,
        cc_info = dep[CcInfo] if CcInfo in dep else None,
    )

def _create_link_dep_variant_info(dep):
    return DepVariantInfo(
        crate_info = None,
        dep_info = None,
        build_info = None,
        cc_info = dep[CcInfo] if CcInfo in dep else None,
    )

def _get_additional_rust_deps_variant_info(deps_list):
    """Returns DepVariantInfo of `deps` associated with the `_target`.

    Args:
        deps_list: label list of deps.

    Returns:
        A list of `DepVariantInfo` of the given `deps`.
    """
    return [
        _create_dep_variant_info(dep)
        for dep in deps_list
    ]

def _get_additional_rust_link_deps_variant_info(link_deps_list):
    """Returns DepVariantInfo of `link_deps` associated with the `_target`.

    Args:
        link_deps_list: label list of link_deps.

    Returns:
        A list of `DepVariantInfo` of the given `link_deps`.
    """
    return [
        _create_link_dep_variant_info(dep)
        for dep in link_deps_list
    ]

def _get_additional_cc_deps_variant_info(cc_deps_list):
    """Returns DepVariantInfo of `cc_deps` associated with the `_target`.

    Args:
        cc_deps_list: label list of cc_deps.

    Returns:
        A list of `DepVariantInfo` of the given `cc_deps`.
    """
    additional_cc_deps = []
    for cc_dep in cc_deps_list:
        if RustBindingsFromCcInfo not in cc_dep:
            fail("cc_dep (%s) does not provide RustBindingsFromCcInfo" % cc_dep)
        if cc_dep[RustBindingsFromCcInfo].dep_variant_info:
            additional_cc_deps.extend([cc_dep[RustBindingsFromCcInfo].dep_variant_info])
    return collections.uniq(additional_cc_deps)
