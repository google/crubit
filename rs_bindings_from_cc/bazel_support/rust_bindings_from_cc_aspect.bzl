# Part of the Crubit project, under the Apache License v2.0 with LLVM
# Exceptions. See /LICENSE for license information.
# SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
"""
The tool creates Rust source code with the C++ API projection as well as implementation of the API
projection. See <internal link> and <internal link> for
more context.
"""

load("@rules_cc//cc/common:cc_common.bzl", "cc_common")
load("@rules_cc//cc/common:cc_info.bzl", "CcInfo")
load("@bazel_skylib//lib:collections.bzl", "collections")
load("@bazel_skylib//rules:common_settings.bzl", "BuildSettingInfo")
load("//bazel:bazel_features.bzl", "bazel_features")
load(
    "//features:crubit_feature_hint.bzl",
    "CrubitFeaturesInfo",
    "find_crubit_features",
)
load(
    "//features:global_features.bzl",
    "DEFAULT_RS_BINDINGS_FROM_CC_FEATURES",
)
load(
    "//rs_bindings_from_cc/bazel_support:encode_raw_string_as_crate_name.bzl",
    crubit_encode_raw_string_as_crate_name = "encode_raw_string_as_crate_name",
)
load(
    "//rs_bindings_from_cc/bazel_support:providers.bzl",
    "AdditionalRustSrcsProviderInfo",
    "DepsForBindingsInfo",
    "RustBindingsFromCcInfo",
    "RustToolchainHeadersInfo",
)
load(
    "//rs_bindings_from_cc/bazel_support:rust_bindings_from_cc_cli_flag_aspect_hint.bzl",
    "RustBindingsFromCcCliFlagInfo",
    "collect_rust_bindings_from_cc_cli_flags",
)
load(
    "//rs_bindings_from_cc/bazel_support:rust_bindings_from_cc_utils.bzl",
    "bindings_attrs",
    "generate_and_compile_bindings",
    "get_alias_owner_label",
    "make_aliasable_dep_info",
)

_RS_BINDINGS_FROM_CC_TOOLCHAIN_TYPE = Label("//rs_bindings_from_cc/bazel_support:toolchain_type")

# <internal link>/127#naming-header-files-h-and-inc recommends declaring textual headers either in the
# `textual_hdrs` attribute of the Bazel C++ rules, or using the `.inc` file extension. Therefore
# we are omitting ["inc"] from the list below.
_hdr_extensions = ["h", "hh", "hpp", "ipp", "hxx", "h++", "inl", "tlh", "tli", "H", "tcc"]

def _is_hdr(input):
    return input.path.split(".")[-1] in _hdr_extensions

def _filter_hdrs(input_list):
    return [hdr for hdr in input_list if _is_hdr(hdr)]

# Targets which do not receive rust bindings at all. Most significantly, the header is not
# attributed to belonging to this target. So, the main use for this list is to resolve
# ambiguously-owned headers by disabling one of the targets.
targets_to_remove = [Label(t) for t in [
]]

# Specific headers, in specific targets, which do not receive Rust bindings.
#
# There are three reasons to add a header to this list:
# 1. The header triggers a bug in Crubit. In that case, it should be associated with a bug link.
# 2. The header is unparseable on its own. In that case, a comment like `# unparseable` suffices.
#    (For example, this is expected on targets with `features=["-parse_headers"]`.)
# 3. The header is owned by another target as well, and we want to mark the _other_ one as
#    canonically owning it. In that case, the comment should point to the other target.
public_headers_to_remove = {Label(k): v for k, v in {
    "//rs_bindings_from_cc/test/disable/disable_header:test_lib": [
        "rs_bindings_from_cc/test/disable/disable_header/disabled_header.h",
    ],
}.items()}

def _get_additional_rust_srcs_from_provider(provider):
    """Returns `extra_rs_srcs` associated with the `provider`.
    """

    srcs = []
    ns_path = provider.namespace_path
    for target in provider.srcs:
        # This is a label
        if "files" in dir(target):
            srcs.extend([(f, ns_path) for f in target.files.to_list()])
        else:
            # This is a file.
            srcs.extend([(target, ns_path)])
    return srcs

def _get_additional_rust_srcs(aspect_ctx):
    """Returns `extra_rs_srcs` associated with the `_target`.

    Args:
        aspect_ctx: The ctx from an aspect_hint.

    Returns:
        A list of `File` and its module paths as specified by the `extra_rs_srcs`.
    """
    additional_rust_srcs = []
    for hint in aspect_ctx.rule.attr.aspect_hints:
        if AdditionalRustSrcsProviderInfo in hint:
            additional_rust_srcs.extend(
                _get_additional_rust_srcs_from_provider(hint[AdditionalRustSrcsProviderInfo]),
            )
    return collections.uniq(additional_rust_srcs)

def _get_additional_rust_compile_data_from_provider(provider):
    """Returns `compile_data` associated with the `provider`, paired with its namespace path.

    The namespace path is needed because the additional Rust sources are relocated into a
    directory derived from it, and compile data must be relocated alongside them so that
    relative paths (e.g. in `include_str!`) continue to resolve.
    """
    ns_path = provider.namespace_path
    return [(f, ns_path) for f in getattr(provider, "compile_data", [])]

def _get_additional_rust_compile_data(aspect_ctx):
    """Returns `compile_data` associated with the `_target`.

    Args:
        aspect_ctx: The ctx from an aspect_hint.

    Returns:
        A list of `File` and the namespace path of the sources which may use it.
    """
    compile_data = []
    for hint in aspect_ctx.rule.attr.aspect_hints:
        if AdditionalRustSrcsProviderInfo in hint:
            compile_data.extend(
                _get_additional_rust_compile_data_from_provider(hint[AdditionalRustSrcsProviderInfo]),
            )
    return collections.uniq(compile_data)

def _get_additional_rust_compile_data_targets(aspect_ctx):
    compile_data_targets = []
    for hint in aspect_ctx.rule.attr.aspect_hints:
        if AdditionalRustSrcsProviderInfo in hint:
            compile_data_targets.extend(
                getattr(hint[AdditionalRustSrcsProviderInfo], "compile_data_targets", []),
            )
    return collections.uniq(compile_data_targets)

def _get_additional_cpp_srcs_from_provider(provider):
    """Returns `extra_cpp_srcs` associated with the `provider`."""
    srcs = []
    for target in getattr(provider, "cpp_srcs", []):
        srcs.extend(target.files.to_list())
    return srcs

def _get_additional_cpp_srcs(aspect_ctx):
    """Returns extra `cpp_srcs` associated with the `_target`."""
    additional_cpp_srcs = []
    for hint in aspect_ctx.rule.attr.aspect_hints:
        if AdditionalRustSrcsProviderInfo in hint:
            additional_cpp_srcs.extend(
                _get_additional_cpp_srcs_from_provider(hint[AdditionalRustSrcsProviderInfo]),
            )
    return collections.uniq(additional_cpp_srcs)

def _get_unstable_rust_features(aspect_ctx):
    features = []
    for hint in aspect_ctx.rule.attr.aspect_hints:
        if AdditionalRustSrcsProviderInfo in hint:
            features.extend(hint[AdditionalRustSrcsProviderInfo].unstable_rust_features)
    return collections.uniq(features)

def _get_crate_features(aspect_ctx):
    features = []
    for hint in aspect_ctx.rule.attr.aspect_hints:
        if AdditionalRustSrcsProviderInfo in hint:
            features.extend(getattr(hint[AdditionalRustSrcsProviderInfo], "crate_features", []))
    return collections.uniq(features)

def _get_rustc_flags(aspect_ctx):
    flags = []
    for hint in aspect_ctx.rule.attr.aspect_hints:
        if AdditionalRustSrcsProviderInfo in hint:
            # Do not deduplicate: repeated flag prefixes such as `["--cfg", "a", "--cfg", "b"]`
            # or `["-A", "dead_code", "-A", "unused_imports"]` are order- and count-sensitive.
            flags.extend(getattr(hint[AdditionalRustSrcsProviderInfo], "rustc_flags", []))
    return flags

def _get_rustc_env_files(aspect_ctx):
    env_files = []
    for hint in aspect_ctx.rule.attr.aspect_hints:
        if AdditionalRustSrcsProviderInfo in hint:
            env_files.extend(getattr(hint[AdditionalRustSrcsProviderInfo], "rustc_env_files", []))
    return collections.uniq(env_files)

def _get_rustc_env(aspect_ctx, extra_rs_srcs):
    """Returns the rustc env for the bindings crate.

    Merges user-specified `rustc_env` from `AdditionalRustSrcsProviderInfo` hints (failing on
    conflicting values for the same key). Also sets `CRUBIT_TARGET` whenever the crate has extra
    Rust srcs: `CRUBIT_TARGET` is read by the `inline_cpp!` macro to compute thunk names, so that
    `inline_cpp!` there fails to compile (missing thunk) instead of expanding to its
    `unreachable!()` placeholder and panicking if called. It must match the label used by
    `extract_cpp` only if a hint extracts the embedded C++; otherwise any value works.
    """
    rustc_env = {}
    env_owners = {}
    for hint in aspect_ctx.rule.attr.aspect_hints:
        if AdditionalRustSrcsProviderInfo in hint:
            hint_env = getattr(hint[AdditionalRustSrcsProviderInfo], "rustc_env", {})
            for key, value in hint_env.items():
                if key == "CRUBIT_TARGET":
                    fail("In {}: aspect hint {} cannot set reserved `rustc_env` variable `CRUBIT_TARGET`.".format(
                        aspect_ctx.label,
                        hint.label,
                    ))
                if key in rustc_env and rustc_env[key] != value:
                    fail("In {}: aspect hints {} and {} set different `rustc_env` values for `{}`: {} vs {}".format(
                        aspect_ctx.label,
                        env_owners[key],
                        hint.label,
                        key,
                        repr(rustc_env[key]),
                        repr(value),
                    ))
                rustc_env[key] = value
                env_owners[key] = hint.label
    if not extra_rs_srcs:
        return rustc_env
    hints_by_crubit_target = {}
    for hint in aspect_ctx.rule.attr.aspect_hints:
        if AdditionalRustSrcsProviderInfo in hint:
            crubit_target = getattr(hint[AdditionalRustSrcsProviderInfo], "crubit_target", "")
            if crubit_target:
                hints_by_crubit_target.setdefault(crubit_target, []).append(str(hint.label))
    if len(hints_by_crubit_target) > 1:
        fail(("In {}: aspect hints set different `crubit_target` values; only one " +
              "`rust_api_from_cpp` per C++ target can extract embedded C++: {}").format(
            aspect_ctx.label,
            hints_by_crubit_target,
        ))
    crubit_targets = hints_by_crubit_target.keys()
    rustc_env["CRUBIT_TARGET"] = crubit_targets[0] if crubit_targets else str(aspect_ctx.label)
    return rustc_env

def _get_root_namespaces(aspect_ctx):
    root_namespaces = []
    for hint in aspect_ctx.rule.attr.aspect_hints:
        if AdditionalRustSrcsProviderInfo in hint:
            root_namespaces.extend(hint[AdditionalRustSrcsProviderInfo].root_namespaces)
    return collections.uniq(root_namespaces)

def _get_additional_rust_deps_from_provider(provider):
    """Returns `deps`, `link_deps`, and `cc_deps` associated with the `provider`.
    """
    return provider.deps + getattr(provider, "link_deps", []) + provider.cc_deps

def _get_additional_rust_deps(aspect_ctx):
    """Returns DepVariantInfo of `deps` and `cc_deps` associated with the `_target`.

    Args:
        aspect_ctx: The ctx from an aspect_hint.

    Returns:
        A list of `DepVariantInfo` of the given `deps` and `cc_deps`.
    """
    additional_rust_deps = []
    for hint in aspect_ctx.rule.attr.aspect_hints:
        if AdditionalRustSrcsProviderInfo in hint:
            additional_rust_deps.extend(
                _get_additional_rust_deps_from_provider(hint[AdditionalRustSrcsProviderInfo]),
            )
    return collections.uniq(additional_rust_deps)

def _get_cpp_deps_for_bindings(aspect_ctx):
    """Returns Crubit-enabled `cpp_deps` `Target`s associated with the target."""
    if not hasattr(aspect_ctx.rule.attr, "aspect_hints"):
        return []
    targets = []
    for hint in aspect_ctx.rule.attr.aspect_hints:
        if AdditionalRustSrcsProviderInfo in hint:
            targets.extend(
                getattr(hint[AdditionalRustSrcsProviderInfo], "cpp_deps_for_bindings", []),
            )
    return collections.uniq(targets)

def _get_additional_aliases(aspect_ctx):
    aliases = {}
    for hint in aspect_ctx.rule.attr.aspect_hints:
        if AdditionalRustSrcsProviderInfo in hint:
            provider = hint[AdditionalRustSrcsProviderInfo]
            if hasattr(provider, "aliases") and provider.aliases:
                aliases.update(provider.aliases)
    return aliases

def _get_cpp_deps(aspect_ctx):
    cpp_deps = []
    for hint in aspect_ctx.rule.attr.aspect_hints:
        if AdditionalRustSrcsProviderInfo in hint:
            info = hint[AdditionalRustSrcsProviderInfo]
            cpp_deps.extend(info.cpp_deps)
    return cpp_deps

def _get_support_cc_infos(binding_infos):
    """Returns the `support_cc_info`s of `binding_infos` that have one."""
    return [
        b.support_cc_info
        for b in binding_infos
        if getattr(b, "support_cc_info", None)
    ]

def _collect_hdrs(ctx, crubit_features):
    public_hdrs = _filter_hdrs(ctx.rule.files.hdrs)
    public_hdrs = [
        h
        for h in public_hdrs
        if h.short_path not in public_headers_to_remove.get(ctx.label, [])
    ]

    # If Crubit is not enabled for this target, then disable header parsing by removing all headers
    # from the list of public headers. This allows Crubit to work on target A, even if it
    # transitively depends on a target B which would cause Crubit to crash (e.g. because the headers
    # are unparseable).
    #
    # Note: We cannot e.g. check `if "parse_headers" in ctx.disabled_features:`, because some build
    # configurations (like AddressSanitizer) set `-parse_headers`, even if the headers are
    # parseable, just to save work. So if we want to avoid attempting to parse unparseable headers,
    # we must for now make the worst-case assumption that anything which does not explicitly support
    # Crubit cannot work with Crubit.
    #
    # In principle, we can modify bazel someday to allow us to detect when parse_headers is disabled
    # for a target in all build configurations, instead of as part of a build configuration like
    # AddressSanitizer.
    if not crubit_features:
        # By keeping the header assignment around, we allow for continued
        # good error messages that mention the build target.
        return []
    return public_hdrs

def _collect_virtual_include_aliases(target, public_hdrs):
    """Returns symlink paths in `direct_public_headers` that point to `public_hdrs`.

    When a C++ library sets `strip_include_prefix` or `include_prefix`, Bazel creates `Symlink`
    actions for its headers under a `_virtual_includes` directory and exposes the symlinks in
    `CcInfo.compilation_context.direct_public_headers`. Other headers `#include` them via those
    symlinks, so Clang reports the symlink path rather than the original header path. The symlink
    paths must therefore also be mapped to the owning target; otherwise, declarations in these
    headers get assigned to an unknown target (b/471240594).

    Args:
        target: The target the aspect is being applied to.
        public_hdrs: The (original, non-symlinked) headers that Crubit maps to `target`.

    Returns:
        A list of paths of symlinks in `direct_public_headers` whose target is in `public_hdrs`.
    """
    if not public_hdrs:
        return []
    symlink_actions = [a for a in target.actions if a.mnemonic == "Symlink"]
    if not symlink_actions:
        return []
    public_hdrs_set = {hdr: True for hdr in public_hdrs}
    direct_public_hdrs_set = {
        hdr: True
        for hdr in target[CcInfo].compilation_context.direct_public_headers
    }
    aliases = []
    for action in symlink_actions:
        inputs = action.inputs.to_list()
        outputs = action.outputs.to_list()
        if (
            len(inputs) == 1 and
            len(outputs) == 1 and
            inputs[0] in public_hdrs_set and
            outputs[0] in direct_public_hdrs_set
        ):
            aliases.append(outputs[0].path)
    return sorted(aliases)

def _make_all_deps_and_target_args(ctx, extra_rule_specific_deps, direct):
    all_deps = getattr(ctx.rule.attr, "deps", []) + extra_rule_specific_deps + [
        ctx.attr._std,
    ]

    target_args = depset(
        direct = direct,
        transitive = [
            t[RustBindingsFromCcInfo].target_args
            for t in all_deps
            if RustBindingsFromCcInfo in t
        ],
    )

    return (all_deps, target_args)

def _is_cc_proto_library(rule):
    return rule.kind == "cc_proto_library"

def retain_proto_dot_h_headers(headers):
    return [h for h in headers if h.path.endswith("proto.h")]

def _rust_bindings_from_cc_aspect_impl(target, ctx):

    # We use a fake generator only when we are building the real one, in order to avoid
    # dependency cycles.
    toolchain = ctx.toolchains[_RS_BINDINGS_FROM_CC_TOOLCHAIN_TYPE]
    if toolchain != None:
        toolchain = toolchain.rs_bindings_from_cc_toolchain_info
    if toolchain != None and toolchain.binary.basename == "fake_rust_bindings_from_cc":
        return []

    # If this target already provides bindings, we don't need to run the bindings generator.
    if RustBindingsFromCcInfo in target:
        return []

    use_label_encoded_names_for_deps = ctx.attr._use_label_encoded_names_for_deps[BuildSettingInfo].value
    if use_label_encoded_names_for_deps:
        legacy_mangling_allowlist = [
            Label(t)
            for t in ctx.attr._legacy_mangling_allowlist[BuildSettingInfo].value
        ]
        if target.label in legacy_mangling_allowlist:
            use_label_encoded_names_for_deps = False

    # If this is a header target for a cc_public_library, we can't assign ownership of the headers
    # to this target. The header-only target actually cannot usefully get bindings (e.g.
    # non-inline functions would have no implementation to link against), and should
    # only be used by the implementation. For getting Rust bindings, the non-header-only target
    # is the target that gets bindings.
    if str(ctx.label).endswith("_cc_public_library_headers"):
        # Concretely, if we don't filter it out, then additional_rust_srcs will still be added
        # by the cc_public_library macro to the _cc_public_library_headers, which can't get
        # bindings! that won't get bindings. This unavoidably causes the additional Rust sources to
        # fail to compile, unless we filter it out early, as here.
        return []

    # We generate bindings for these headers via the
    # support/cc_std:cc_std target.
    if target.label == Label("//third_party/stl:stl"):
        return [ctx.attr._std[RustBindingsFromCcInfo]]

    # This is not a C++ rule
    if CcInfo not in target:
        return []

    if _is_cc_proto_library(ctx.rule):
        # This is a cc_proto_library, we are interested in RustBindingsFromCcInfo provider of the
        # proto_library.
        return [ctx.rule.attr.deps[0][RustBindingsFromCcInfo]]

    if ctx.label in targets_to_remove:
        return []

    extra_cc_compilation_action_inputs = []
    extra_rule_specific_deps = []

    extra_rs_srcs = []
    extra_rs_compile_data = []
    extra_deps = []
    aliases = _get_additional_aliases(ctx)

    cpp_deps = _get_cpp_deps(ctx)

    # Headers for which we will produce bindings.
    public_hdrs = []

    # Additional paths under which `public_hdrs` may be included, e.g. `_virtual_includes` symlinks.
    # These are only used to map headers to `target`, not to produce bindings.
    public_hdr_aliases = []

    # OSS Abseil (`@abseil-cpp` / `@com_google_absl`) lacks Crubit's handwritten Abseil bridges
    # and triggers Crubit codegen/cc_std gaps across its transitive internals (e.g. `absl/numeric:bits`,
    # `absl/types:source_location`, `absl/synchronization`, `absl/log/internal`), so do not
    # default-enable Crubit on external Abseil targets unless explicitly opted in.
    crubit_features = find_crubit_features(
        target,
        ctx,
        default_features = [] if _is_excluded_external_absl(target.label) else DEFAULT_RS_BINDINGS_FROM_CC_FEATURES,
    )

    extra_cpp_srcs = _get_additional_cpp_srcs(ctx)

    if hasattr(ctx.rule.attr, "hdrs"):
        public_hdrs = _collect_hdrs(ctx, crubit_features)
        public_hdr_aliases = _collect_virtual_include_aliases(target, public_hdrs)

    elif ctx.rule.kind == "cc_embed_data":
        # Only add to the list of headers we need to generate bindings for if Crubit is enabled for
        # the target.
        if crubit_features:
            public_hdrs = target[CcInfo].compilation_context.direct_public_headers
    elif ctx.rule.kind == "upb_proto_library":
        public_hdrs = target[CcInfo].compilation_context.direct_public_headers

    has_public_headers = len(public_hdrs) > 0
    if not has_public_headers:
        # This target doesn't have public headers, so there are no bindings to generate. However we
        # still need to propagate dependencies since not every C++ target is layering check clean.
        # Since there is no existing API to merge Rust providers besides calling
        # `rustc_compile_action`, we decided to create an empty file and compile it.
        empty_header_file = ctx.actions.declare_file(ctx.label.name + ".empty_source_no_public_headers.h")
        ctx.actions.write(
            empty_header_file,
            "// File intentionally left empty, its purpose is to satisfy rules_rust APIs.",
        )
        public_hdrs = [empty_header_file]
        extra_cc_compilation_action_inputs = public_hdrs

    # At execution time we convert this depset to a json array that gets passed to our tool through
    # the --target_args flag.
    # We can improve upon this solution if:
    # 1. we use a library for parsing command line flags that allows repeated flags.
    # 2. instead of json string, we use a struct that will be expanded to flags at execution time.
    #    This requires changes to Bazel.
    direct_target_args = {}
    if public_hdrs:
        direct_target_args["h"] = [h.path for h in public_hdrs] + public_hdr_aliases
    if crubit_features:
        direct_target_args["f"] = crubit_features
    if use_label_encoded_names_for_deps:
        direct_target_args["c"] = crubit_encode_raw_string_as_crate_name(str(ctx.label))

    if direct_target_args:
        direct_target_args["t"] = str(ctx.label)
        direct = [json.encode(direct_target_args)]
    else:
        direct = []

    (all_deps, target_args) = _make_all_deps_and_target_args(ctx, extra_rule_specific_deps, direct)

    header_includes = []
    for hdr in public_hdrs + extra_cpp_srcs:
        # Use full `path`, instead of `short_path`, so that generated files (e.g.,
        # `empty_source_no_public_headers.h` or generated `extra_cpp_srcs`) can be found.
        header_includes.append("-include")
        header_includes.append(hdr.path)

    extra_rs_srcs = collections.uniq(extra_rs_srcs + _get_additional_rust_srcs(ctx))
    extra_rs_compile_data = collections.uniq(extra_rs_compile_data + _get_additional_rust_compile_data(ctx))
    unstable_rust_features = _get_unstable_rust_features(ctx)
    extra_deps = collections.uniq(extra_deps + _get_additional_rust_deps(ctx))
    cpp_deps_for_bindings = _get_cpp_deps_for_bindings(ctx)
    cpp_deps_binding_infos = [
        dep[RustBindingsFromCcInfo]
        for dep in cpp_deps_for_bindings
    ]

    extra_rs_bindings_from_cc_cli_flags = collect_rust_bindings_from_cc_cli_flags(target, ctx)
    root_namespaces = _get_root_namespaces(ctx)
    if root_namespaces:
        extra_rs_bindings_from_cc_cli_flags.append(
            "--reexported_namespaces=" + ",".join(root_namespaces),
        )
    if ctx.attr._is_golden_test[BuildSettingInfo].value:
        extra_rs_bindings_from_cc_cli_flags.append("--is_golden_test=True")

    binding_infos = [
        dep[RustBindingsFromCcInfo]
        for dep in all_deps
        if RustBindingsFromCcInfo in dep
    ]

    if use_label_encoded_names_for_deps:
        aliased_owners = {
            get_alias_owner_label(k): True
            for k in aliases
        }

        # Collect dependencies of manual bindings attached to this target.
        # The Rust sources of manual bindings expect their dependencies to be
        # available under their regular (non-mangled) names, e.g.,:
        #
        #   rust_api_from_cpp(srcs = ["bar.rs], deps = ["//rust/crate:foo"])
        #   # bar.rs
        #   use foo;
        #
        # If two such distinct dependencies share a name, there is an ambiguity
        # and we don't make that name available.
        #
        # Because `rules_rust` defaults any unaliased dependency to `crate_info.name`,
        # skipping label-encoded mangling for direct C++ dependencies that also appear
        # unambiguously in `extra_deps` exposes them under their regular non-mangled name
        # (while generated bindings still access them via `extra_named_deps`).
        name_counts = {}
        for dep in extra_deps:
            if dep.crate_info and dep.crate_info.owner not in aliased_owners:
                name = dep.crate_info.name
                name_counts[name] = name_counts.get(name, 0) + 1

        unmangled_extra_dep_owners = {
            dep.crate_info.owner: True
            for dep in extra_deps
            if (
                dep.crate_info and
                dep.crate_info.owner not in aliased_owners and
                name_counts[dep.crate_info.name] == 1
            )
        }

        deps_for_bindings_owners = {
            dep.crate_info.owner: True
            for dep in ctx.attr._deps_for_bindings[DepsForBindingsInfo].deps_for_rs_file
            if dep.crate_info
        }

        # Use label-encoded crate names for each direct dependency of the cc_library
        # (and Crubit-enabled `cpp_deps`), including underlying `proto_library` crates
        # forwarded through `cc_proto_library` and `pass_through_dep_variant_infos`.
        # These are already set up as `extra_named_deps` / `local_extra_named_deps` below,
        # but here we need to still alias by `crate_info.owner` to avoid crate naming
        # collisions (or shadowing stdlib `core`), since `rules_rust` looks up `aliases`
        # by `crate_info.owner` and falls back to `crate_info.name` otherwise.
        # Support crates from `_deps_for_bindings` (which may also be forwarded via
        # `pass_through_dep_variant_infos` of headerless deps) must remain unmangled.
        if has_public_headers or extra_rs_srcs:
            # Map direct dep labels to their `Target` objects so we pass real
            # `Target` keys into `aliases` whenever `owner == dep.label`
            # (upstream `rules_rust`'s `collect_deps` runs
            # `rust_common.crate_info in k`, which rejects `struct` keys).
            dep_targets_by_label = {
                dep.label: dep
                for dep in all_deps + cpp_deps_for_bindings
            }
            dep_variants_to_mangle = depset(
                direct = [
                    b.dep_variant_info
                    for b in binding_infos + cpp_deps_binding_infos
                    if b.dep_variant_info
                ],
                transitive = [
                    b.pass_through_dep_variant_infos
                    for b in binding_infos + cpp_deps_binding_infos
                    if b.pass_through_dep_variant_infos
                ],
            )
            for dep_variant in dep_variants_to_mangle.to_list():
                if dep_variant.crate_info:
                    owner = dep_variant.crate_info.owner
                    if (
                        owner not in aliased_owners and
                        owner not in unmangled_extra_dep_owners and
                        owner not in deps_for_bindings_owners
                    ):
                        alias_key = dep_targets_by_label.get(owner)

                        if alias_key != None:
                            aliases[alias_key] = crubit_encode_raw_string_as_crate_name(str(owner))
                            aliased_owners[owner] = True

    compilation_context = target[CcInfo].compilation_context
    if cpp_deps or extra_cpp_srcs:
        compilation_context = cc_common.merge_cc_infos(
            direct_cc_infos = [target[CcInfo]] + cpp_deps + [
                CcInfo(
                    compilation_context = cc_common.create_compilation_context(
                        headers = depset(extra_cpp_srcs),
                    ),
                ),
            ],
        ).compilation_context

    extra_named_deps = depset(
        transitive = [
            b.extra_named_deps
            for b in binding_infos
            if hasattr(b, "extra_named_deps")
        ],
    )
    active_cpp_deps_binding_infos = (
        cpp_deps_binding_infos if has_public_headers or extra_rs_srcs else []
    )
    local_target_args = depset(
        transitive = [b.target_args for b in cpp_deps_binding_infos],
    ) if cpp_deps_binding_infos else None
    local_extra_named_deps = depset(
        transitive = [
            b.extra_named_deps
            for b in active_cpp_deps_binding_infos
            if hasattr(b, "extra_named_deps") and b.extra_named_deps != None
        ],
    ) if active_cpp_deps_binding_infos else None

    return generate_and_compile_bindings(
        ctx,
        ctx.rule.attr,
        compilation_context = compilation_context,
        public_hdrs = public_hdrs,
        header_includes = header_includes,
        action_inputs = depset(
            direct = public_hdrs + (toolchain.builtin_headers if toolchain != None else []),
            transitive = [
                ctx.attr._std[RustToolchainHeadersInfo].headers,
            ],
        ),
        target_args = target_args,
        local_target_args = local_target_args,
        extra_rs_srcs = extra_rs_srcs,
        extra_rs_compile_data = extra_rs_compile_data,
        extra_rs_compile_data_targets = _get_additional_rust_compile_data_targets(ctx),
        crate_features = _get_crate_features(ctx),
        rustc_flags = _get_rustc_flags(ctx),
        rustc_env = _get_rustc_env(ctx, extra_rs_srcs),
        rustc_env_files = _get_rustc_env_files(ctx),
        unstable_rust_features = unstable_rust_features,
        deps_for_cc_file = [target[CcInfo]] + [
            d.cc_info
            for d in binding_infos + active_cpp_deps_binding_infos
            if d.cc_info
        ] + ctx.attr._deps_for_bindings[DepsForBindingsInfo].deps_for_cc_file + cpp_deps,
        deps_for_rs_file = depset(
            direct = collections.uniq([
                d.dep_variant_info
                for d in binding_infos + active_cpp_deps_binding_infos
                if d.dep_variant_info
            ] + extra_deps) + ctx.attr._deps_for_bindings[DepsForBindingsInfo].deps_for_rs_file,
            transitive = [
                d.pass_through_dep_variant_infos
                for d in binding_infos + active_cpp_deps_binding_infos
            ],
        ),
        extra_cc_compilation_action_inputs = extra_cc_compilation_action_inputs,
        # The synthetic empty header of a headerless target (if any) is included by the generated
        # `_rust_api_impl.cc` and isn't owned by any `CcInfo`, so the impl compile owns it.
        extra_hdrs = extra_cc_compilation_action_inputs,
        extra_rs_bindings_from_cc_cli_flags = extra_rs_bindings_from_cc_cli_flags,
        should_generate_bindings = (
            has_public_headers or extra_rs_srcs
        ) and not _is_cc_proto_library(ctx.rule),
        aliases = aliases,
        additional_rust_srcs = depset(
            transitive = [
                d.additional_rust_srcs
                for d in binding_infos
                if hasattr(d, "additional_rust_srcs")
            ],
        ),
        extra_cpp_srcs = extra_cpp_srcs,
        extra_named_deps = extra_named_deps,
        local_extra_named_deps = local_extra_named_deps,
        use_label_encoded_names_for_deps = use_label_encoded_names_for_deps,
        exported_cc_infos = [target[CcInfo]],
        support_cc_infos = cpp_deps + _get_support_cc_infos(binding_infos),
    )

def _propagation_predicate(ctx):
    # `rust_upb_proto_library` attaches `rust_upb_proto_library_aspect` to its `proto_library`
    # `deps`, which provides `RustProtoInfo`. Because `rust_bindings_from_cc_aspect` requires
    # `rust_cc_proto_library_aspect` (which also provides `RustProtoInfo`), propagating onto a
    # `rust_upb_proto_library` causes both aspects to run on the underlying `proto_library` and
    # fail with "Provider RustProtoInfo provided twice". Neither `rust_upb_proto_library` nor
    # `rust_cc_proto_library` is a C++ target, so skip `rust_bindings_from_cc_aspect` on both.
    return ctx.rule.qualified_kind.rule_name not in (
        "rust_upb_proto_library",
        "rust_cc_proto_library",
    )

_DISABLED_HINT_LABEL = Label("//features:disabled")

_EXTERNAL_ABSL_ALLOWLIST = {
    # Header-only alias for `std::string_view` in C++17+ OSS Abseil; keeping it
    # enabled allows downstream targets to bind APIs using `absl::string_view`.
    ("absl/strings", "string_view"): True,
}

def _is_excluded_external_absl(label):
    if not (label.repo_name.startswith("abseil-cpp") or label.repo_name == "com_google_absl"):
        return False
    return (label.package, label.name) not in _EXTERNAL_ABSL_ALLOWLIST

def _attr_predicate(ctx):
    if ctx.rule.qualified_kind.rule_name == "cc_library":
        # A non-Crubit cc_library (either explicitly opted out via `//features:disabled`,
        # an external Abseil target without hints, or a target without hints when default
        # features are empty) does not generate Crubit bindings. Only propagate through it
        # if it has no compiled source files in `srcs` (e.g. header-only forwarding/umbrella
        # targets) or if it delegates header ownership to a dependency via
        # `public_headers_to_remove`.
        has_disabled_hint = _DISABLED_HINT_LABEL in ctx.rule.attr.aspect_hints.value
        is_non_crubit = has_disabled_hint or (
            not ctx.rule.attr.aspect_hints.value and
            (not DEFAULT_RS_BINDINGS_FROM_CC_FEATURES or _is_excluded_external_absl(ctx.rule.label))
        )
        if (
            is_non_crubit and
            ctx.rule.label not in public_headers_to_remove and
            any([
                not src.name.endswith((".h", ".hh", ".hpp", ".hxx", ".inc"))
                for src in ctx.rule.attr.srcs.value
            ])
        ):
            return []
    return [
        "deps",
        "implicit_cc_deps",
        "implicit_rust_deps",
    ]

_ASPECT_PROPAGATION_KWARGS = (
    {
        "propagation_predicate": _propagation_predicate,
        "attr_aspects": _attr_predicate,
    } if bazel_features.aspect_propagation_predicate else {
        "attr_aspects": [
            "deps",
            "implicit_cc_deps",
            "implicit_rust_deps",
        ],
    }
)

rust_bindings_from_cc_aspect = aspect(
    implementation = _rust_bindings_from_cc_aspect_impl,
    required_aspect_providers = [CcInfo],
    attrs = bindings_attrs | {
        "_std": attr.label(
            default = Label("//support/cc_std"),
        ),
        # TODO: b/421934470 - Fix uses of exec groups and re-enable AEG
        "_use_auto_exec_groups": attr.bool(default = False),
    },
    toolchains = [
        Label("@rules_rust//rust:toolchain_type"),
        Label("@bazel_tools//tools/cpp:toolchain_type"),
        # "optional" dependency on the Crubit toolchain. We'll still fail, but fail during
        # execution, not toolchain resolution, so that additional_rust_srcs can depend on targets
        # that use Crubit and Nothing Bad Happens.
        config_common.toolchain_type(_RS_BINDINGS_FROM_CC_TOOLCHAIN_TYPE, mandatory = False),
    ],
    fragments = [
        "cpp",
    ],
    **_ASPECT_PROPAGATION_KWARGS,
)
