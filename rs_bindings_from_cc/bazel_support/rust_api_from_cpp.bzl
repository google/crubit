# Part of the Crubit project, under the Apache License v2.0 with LLVM
# Exceptions. See /LICENSE for license information.
# SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
"""
Generates Rust bindings for a C++ target such as a `cc_library`.

This acts like a `rust_library`, and may be listed in `deps` of a rust rule.

The C++ target must enable bindings generation by adding the automatically
generated `<name>.hint` target to its `aspect_hints` attribute.

Example:
```python
load(
    "//bazel:rust_api_from_cpp.bzl",
    "rust_api_from_cpp",
)

cc_library(
    name = "foo",
    aspect_hints = [":foo_rust.hint"],
)

rust_api_from_cpp(
    name = "foo_rust",
    cpp_target = ":foo",
)
```

By default, `bazel build` will compile the bindings.
You can request bindings generation only via `--output_groups=sources`.
"""

load("@rules_cc//cc/common:cc_common.bzl", "cc_common")
load("@rules_cc//cc/common:cc_info.bzl", "CcInfo")
load("@rules_rust//rust:rust_common.bzl", "CrateInfo", "DepInfo")
load("//cc_bindings_from_rs/bazel_support:providers.bzl", "CcBindingsFromRustInfo")
load("//rs_bindings_from_cc/bazel_support:additional_rust_srcs_for_crubit_bindings_aspect_hint.bzl", "additional_rust_srcs_for_crubit_bindings")
load("//rs_bindings_from_cc/bazel_support:providers.bzl", "GeneratedBindingsInfo", "RustBindingsFromCcInfo")
load("//rs_bindings_from_cc/bazel_support:rust_bindings_from_cc_aspect.bzl", "rust_bindings_from_cc_aspect")
load("//support/extract_cpp_from_rust:extract_cpp.bzl", "extract_cpp")

_SUPPORTED_FEATURE = Label("//features:supported")
_TYPES_FEATURE = Label("//features:types")

def _normalize_feature_label(f):
    if type(f) == "string" and not (f.startswith("//") or f.startswith(":") or f.startswith("@")):
        return Label("//features:" + f)
    return native.package_relative_label(f)

rust_api_from_cpp_testing = struct(
    normalize_feature_label = _normalize_feature_label,
)

def _rust_api_from_cpp_generate_bindings_impl(ctx):
    """Implementation of the `rust_bindings_from_cc` rule."""

    variant = ctx.attr.target[RustBindingsFromCcInfo].dep_variant_info
    if not variant or not OutputGroupInfo in ctx.attr.target:
        fail("No bindings generated for target: %s" % ctx.attr.target.label)
    extra_cc_infos = [dep[CcInfo] for dep in ctx.attr.cpp_api_deps]
    cc_info = variant.cc_info
    if extra_cc_infos:
        cc_info = cc_common.merge_cc_infos(
            direct_cc_infos = extra_cc_infos,
            cc_infos = [cc_info],
        )
    providers = [
        variant.crate_info,
        variant.dep_info,
        cc_info,
        DefaultInfo(files = ctx.attr.target[OutputGroupInfo]["out_compiled"]),
        OutputGroupInfo(sources = ctx.attr.target[OutputGroupInfo]["out"]),
    ]
    if GeneratedBindingsInfo in ctx.attr.target:
        providers.append(ctx.attr.target[GeneratedBindingsInfo])
    if CcBindingsFromRustInfo in ctx.attr.target:
        cc_bindings_info = ctx.attr.target[CcBindingsFromRustInfo]
        if extra_cc_infos:
            cc_bindings_info = CcBindingsFromRustInfo(
                cc_info = cc_common.merge_cc_infos(
                    direct_cc_infos = extra_cc_infos,
                    cc_infos = [cc_bindings_info.cc_info],
                ),
                crate_key = cc_bindings_info.crate_key,
                encoded_crate_key = cc_bindings_info.encoded_crate_key,
                extra_named_deps = cc_bindings_info.extra_named_deps,
                headers = cc_bindings_info.headers,
                features = cc_bindings_info.features,
                target_args = cc_bindings_info.target_args,
                target_denied_features = getattr(cc_bindings_info, "target_denied_features", []),
                configuration = cc_bindings_info.configuration,
                transitive_infos = cc_bindings_info.transitive_infos,
                additional_rust_srcs = getattr(cc_bindings_info, "additional_rust_srcs", depset()),
            )
        providers.append(cc_bindings_info)
    return providers

_rust_api_from_cpp_generate_bindings = rule(
    implementation = _rust_api_from_cpp_generate_bindings_impl,
    doc = "Generates Rust bindings for a C++ target.",
    provides = [CrateInfo, DepInfo],
    attrs = {
        "target": attr.label(
            doc = "The C++ target to generate bindings for.",
            allow_files = False,
            mandatory = True,
            providers = [RustBindingsFromCcInfo],
            aspects = [rust_bindings_from_cc_aspect],
        ),
        "cpp_api_deps": attr.label_list(
            doc = "Additional C++ dependencies propagated to C++ bindings generated from Rust crates that depend on this target.",
            providers = [CcInfo],
        ),
    },
)

def rust_api_from_cpp(
        name,
        cpp_target,
        srcs = [],
        compile_data = [],
        cpp_srcs = [],
        deps = [],
        link_deps = [],
        cpp_api_deps = [],
        srcs_mod = "",
        root_namespaces = [],
        cpp_deps = [],
        unstable_rust_features = [],
        crate_features = [],
        rustc_flags = [],
        rustc_env = {},
        rustc_env_files = [],
        crubit_features = [],
        types_only = False,
        aliases = {},
        warn_on_raw_cc_deps = True,
        embedded_cpp = False,
        format_generated_bindings = True,
        **kwargs):
    """Generates Rust bindings for a C++ target.

    This macro automatically generates an aspect hint target named `<name>.hint`
    (e.g., `foo_rust.hint` if `name` is `foo_rust`). This hint target MUST be
    manually added to the `aspect_hints` attribute of the C++ target specified
    in `cpp_target` to enable bindings generation and pass configuration to the
    bindings generator.

    Args:
      name: The name of the rule.
      cpp_target: The C++ target to generate bindings for.
      srcs: Handwritten Rust code to merge into the bindings. Note: to allow
        Crubit bindings to be `#![no_std]` by default, these files do not include
        the regular `std` Rust prelude, meaning that types like `Box` have to be
        imported manually: `extern crate std; use std::boxed::Box;`.
      compile_data: List of files used by `srcs` at compile time (e.g. via
        `include_str!` or `include_bytes!`). These files can be referenced from
        `srcs` using paths relative to the source file, just like the
        `compile_data` attribute of `rust_library`.
      cpp_srcs: Additional C++ source files (e.g. from inline_cpp!). Note: if
        `cpp_srcs` is non-empty, the generated `_rust_api_impl.cc` is compiled
        textually, without precompiled header modules (slower) and without
        `layering_check` (b/573160050).
        Other than the wrapped library's own headers, headers included by
        `cpp_srcs` should come from `cpp_deps`.
      deps: Dependencies for the Rust API.
      link_deps: Native C++ dependencies to link into the Rust library.
      cpp_api_deps: Additional C++ dependencies propagated to `cpp_api_from_rust`
        bindings for Rust crates that depend on this target (for example, C++
        libraries whose headers are referenced via `CRUBIT_ANNOTATE: include_path=...`
        in `srcs` and cannot be added to `cpp_target` or `<name>.hint` without
        creating a dependency cycle).
      srcs_mod: Controls which module inside the Rust crate the additional rust sources are added to.
      root_namespaces: List of C++ namespaces to re-export at the root of the generated Rust bindings.
      cpp_deps: C++ dependencies of the generated C++ implementation (`_rust_api_impl.cc`),
        which also compiles `cpp_srcs` and C++ embedded via `inline_cpp!`/`global_cpp!`: for
        example, ABI support libraries for bridged types and headers included by `cpp_srcs`.
        When `cpp_srcs` is non-empty or `embedded_cpp` is True, Crubit-enabled `cpp_deps` are
        treated as bindings dependencies of the generated crate (their types may appear in
        `inline_cpp!`/`global_cpp!`/`cpp_srcs` signatures and their crates are available to the
        generated Rust); otherwise, and for non-Crubit-enabled entries, they remain C++-only.
        Unlike `cpp_api_deps`, these are not propagated to `cpp_api_from_rust` dependents.
      unstable_rust_features: List of unstable rustc features to enable via `#![feature(...)]`.
      crate_features: List of features to enable for this crate (passed to `rustc` via
        `--cfg feature="..."`, matching `rust_library.crate_features`).
      rustc_flags: List of compiler flags passed to `rustc` (matching `rust_library.rustc_flags`).
      rustc_env: Dictionary of additional `"key": "value"` environment variables to set for `rustc`
        (matching `rust_library.rustc_env`).
      rustc_env_files: Files containing additional environment variables to set for `rustc`
        (matching `rust_library.rustc_env_files`).
      crubit_features: List of additional Crubit features to enable on top of
        `supported` for bindings generation (e.g. `["experimental"]`). Valid features are defined in
        `//features:BUILD`.
      types_only: If True, only generates bindings for types
        (`//features:types`), disabling `supported` features
        such as named functions and methods. Cannot be combined with
        `crubit_features`.
      aliases: A dictionary mapping targets (C++ or Rust) to their crate names for renaming.
            The keys can be Rust libraries, or either C++ libraries (e.g. `cc_library`) or their corresponding
            generated Rust bindings (e.g. `rust_api_from_cpp`).
      warn_on_raw_cc_deps: Whether to emit a warning when a direct dependency in `deps` is a raw C++ library without Rust bindings.
      embedded_cpp: If True, `srcs` may contain `global_cpp!` and `inline_cpp!` blocks. The
        embedded C++ is extracted and added to `cpp_srcs` (see there for the build cost).
        `inline_cpp!` in `srcs` fails to compile without it. `global_cpp!` blocks must
        `#include` every header the embedded C++ uses, including the headers of `cpp_target`.
        Include only headers of `cpp_target` or `cpp_deps`: other headers
        build today, but will break once `cpp_srcs` is compiled with `layering_check`
        (b/573160050). Types from `cpp_target` and Crubit-enabled `cpp_deps` can be used in
        `inline_cpp!` signatures since their bindings are made available to the generated Rust
        crate.
      format_generated_bindings: Whether to format generated `*_rust_api_impl.cc` and
        `*_rust_api.rs` files with `clang-format` and `rustfmt`. Setting this to `False` omits
        the formatter flags and tool inputs from the `rs_bindings_from_cc` action.
      **kwargs: Additional arguments passed to the underlying rule.
    """

    hint_kwargs = {}
    if "compatible_with" in kwargs:
        hint_kwargs["compatible_with"] = kwargs["compatible_with"]
    if "restricted_to" in kwargs:
        hint_kwargs["restricted_to"] = kwargs["restricted_to"]
    if "testonly" in kwargs:
        hint_kwargs["testonly"] = kwargs["testonly"]

    normalized_features = [_normalize_feature_label(f) for f in crubit_features]
    if _SUPPORTED_FEATURE in normalized_features:
        fail("In rust_api_from_cpp target '%s': 'supported' is enabled by default and should not be specified in `crubit_features`." % name)
    if _TYPES_FEATURE in normalized_features:
        fail("In rust_api_from_cpp target '%s': use `types_only = True` instead of specifying 'types' in `crubit_features`." % name)
    if types_only and normalized_features:
        fail("In rust_api_from_cpp target '%s': `types_only = True` cannot be combined with `crubit_features`." % name)

    if types_only:
        crubit_features = [_TYPES_FEATURE]
    elif not normalized_features:
        crubit_features = [_SUPPORTED_FEATURE]
    else:
        crubit_features = normalized_features

    target_label = "//{}:{}".format(native.package_name(), name)

    # Must match the `target` passed to `extract_cpp`: `inline_cpp!` hashes it into thunk names.
    crubit_target = target_label if embedded_cpp else ""
    if embedded_cpp:
        if not srcs:
            fail("In rust_api_from_cpp target '%s': `embedded_cpp = True` requires `srcs`." % name)
        extracted_cpp = name + "_embedded_cpp"
        extract_cpp(
            name = extracted_cpp,
            srcs = srcs,
            out = extracted_cpp + ".cc",
            target = target_label,
            **hint_kwargs
        )
        cpp_srcs = cpp_srcs + [":" + extracted_cpp]

    hint_name = name + ".hint"
    if (
        not srcs and
        not compile_data and
        not cpp_srcs and
        not deps and
        not link_deps and
        not root_namespaces and
        not cpp_deps and
        not unstable_rust_features and
        not crate_features and
        not rustc_flags and
        not rustc_env and
        not rustc_env_files and
        not aliases and
        # Compare explicitly to `True` because `bool(select(...))` is `True` in Starlark.
        format_generated_bindings == True and
        len(crubit_features) == 1
    ):
        native.alias(
            name = hint_name,
            actual = crubit_features[0],
            **hint_kwargs
        )
    else:
        additional_rust_srcs_for_crubit_bindings(
            name = hint_name,
            srcs = srcs,
            compile_data = compile_data,
            cpp_srcs = cpp_srcs,
            deps = [d for d in deps if d != cpp_target],
            link_deps = [d for d in link_deps if d != cpp_target],
            namespace_path = srcs_mod,
            root_namespaces = root_namespaces,
            cpp_deps = cpp_deps,
            unstable_rust_features = unstable_rust_features,
            crate_features = crate_features,
            rustc_flags = rustc_flags,
            rustc_env = rustc_env,
            rustc_env_files = rustc_env_files,
            crubit_features = crubit_features,
            aliases = aliases,
            warn_on_raw_cc_deps = warn_on_raw_cc_deps,
            crubit_target = crubit_target,
            format_generated_bindings = format_generated_bindings,
            **hint_kwargs
        )

    # Note: This macro relies on the user attaching `hint_name` to their `cpp_target`'s `aspect_hints` manually.

    _rust_api_from_cpp_generate_bindings(
        name = name,
        target = cpp_target,
        cpp_api_deps = cpp_api_deps,
        **kwargs
    )
