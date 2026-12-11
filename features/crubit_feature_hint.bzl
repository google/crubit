# Part of the Crubit project, under the Apache License v2.0 with LLVM
# Exceptions. See /LICENSE for license information.
# SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

"""Implementation of `crubit_feature_hint`.

This is never used directly; only specific instances of the hint are used, and they are
visibility-restricted.
"""

load("@bazel_skylib//rules:common_settings.bzl", "BuildSettingInfo")

visibility(["//..."])

# Omitted from providers.bzl: this is used internally and in tests only.
# (The "public" interface is `crubit_feature_hint` and `additional_rust_srcs_for_crubit_bindings` to
# create it, and `find_crubit_features` to aggregate it for collection into RustBindingsFromCcInfo.)

CrubitFeatureDenylistsInfo = provider(
    doc = "Provider for denylists.",
    fields = {"denylists": "A dict[str, list[str]]"},
)

def _crubit_feature_denylists_impl(ctx):
    return [CrubitFeatureDenylistsInfo(denylists = ctx.attr.denylists)]

crubit_feature_denylists = rule(
    implementation = _crubit_feature_denylists_impl,
    attrs = {
        "denylists": attr.string_list_dict(
            doc = "A dict mapping a feature to a list of target patterns to be denied.",
        ),
    },
)

CrubitFeaturesInfo = provider(
    doc = "A set of enabled Crubit features.",
    fields = {"crubit_features": "List of features"},
)

def _crubit_feature_hint_impl(ctx):
    return [CrubitFeaturesInfo(
        crubit_features = ctx.attr.crubit_features,
    )]

crubit_feature_hint = rule(
    attrs = {
        "crubit_features": attr.string_list(doc = "Feature flags to enable. e.g. 'experimental'."),
    },
    implementation = _crubit_feature_hint_impl,
    provides = [CrubitFeaturesInfo],
)

def _add_features(features, target):
    # Starlark doesn't have sets, so the following is O(n^2) for convenience.
    if CrubitFeaturesInfo not in target:
        return
    for feature in target[CrubitFeaturesInfo].crubit_features:
        if feature not in features:
            features.append(feature)

# Allegedly there aren't any builtin functions that do this outside of the loading phase, nor do
# we have regular expressions available. We only support //..., //foo/bar, //foo/..., and //foo:bar
# (not //foo:* or //foo:all).
def _matches_pattern(label, pattern):
    if pattern == "//...":
        return True
    if pattern.endswith("/..."):
        prefix = pattern[:-4]
        if prefix.startswith("//"):
            pkg_prefix = prefix[2:]
            if label.package == pkg_prefix or label.package.startswith(pkg_prefix + "/"):
                return True
    elif pattern.startswith("//"):
        if ":" in pattern:
            pkg, name = pattern[2:].split(":", 1)
        else:
            pkg, name = pattern[2:], pattern[2:].split("/")[-1]
        if label.package == pkg and label.name == name:
            return True
    return False

matches_pattern_for_test = _matches_pattern

def _matches_any_pattern(label, patterns):
    for pattern in patterns:
        if _matches_pattern(label, pattern):
            return True
    return False

_FEATURES_PACKAGE = Label("//features:supported").package
_INTERNAL_FEATURES_PACKAGE = _FEATURES_PACKAGE + "/internal"

def _has_explicit_opt_in(aspect_hints, features):
    for hint in aspect_hints:
        if hint.label.package == _FEATURES_PACKAGE and hint.label.name in features:
            return True
        if hint.label.package == _INTERNAL_FEATURES_PACKAGE and hint.label.name in ["testonly_" + f for f in features]:
            return True
    return False

def _denied_features(label, aspect_hints, denylists):
    return set([
        feature
        for feature, patterns in denylists.items()
        if _matches_any_pattern(label, patterns) and not _has_explicit_opt_in(aspect_hints, (feature,))
    ])

denied_features_for_test = _denied_features

def find_denied_crubit_features(target, aspect_ctx):
    """Returns the features in the denylists which are denied for a target.

    A feature is denied if the target matches one of the feature's denylist patterns, and the
    target doesn't explicitly opt in to the feature with the feature's own aspect hint.

    Args:
        target: The target, as seen in aspect_hint.
        aspect_ctx: The ctx from an aspect_hint.

    Returns:
        A set of feature strings.
    """
    return _denied_features(target.label, aspect_ctx.rule.attr.aspect_hints, aspect_ctx.attr._crubit_feature_denylists[CrubitFeatureDenylistsInfo].denylists)

def _resolve_features(explicit_features, default_features, globally_enabled_features, denied_features):
    if explicit_features == None:
        features = []
        for feature in default_features:
            if feature not in features:
                features.append(feature)
    else:
        features = list(explicit_features)
    for feature in globally_enabled_features:
        if not feature.startswith("no_") and feature not in features:
            features.append(feature)
    features = [f for f in features if f not in denied_features]
    if features:
        # Negative (`no_*`) global features disable sub-features on targets that already enable
        # Crubit, rather than enabling Crubit on targets without Crubit hints.
        for feature in globally_enabled_features:
            if feature.startswith("no_") and feature not in denied_features and feature not in features:
                features.append(feature)
    return sorted(features)

resolve_features_for_test = _resolve_features

def find_crubit_features(target, aspect_ctx, default_features = []):
    """Returns the set of Crubit features enabled on a target.

    Args:
        target: The target, as seen in aspect_hint.
        aspect_ctx: The ctx from an aspect_hint.
        default_features: Features to enable when neither `target` nor its
            `aspect_hints` provide `CrubitFeaturesInfo`.

    Returns:
        A list of feature strings.
    """
    has_explicit_hint = CrubitFeaturesInfo in target
    explicit_features = []
    _add_features(explicit_features, target)
    for hint in aspect_ctx.rule.attr.aspect_hints:
        if CrubitFeaturesInfo in hint:
            has_explicit_hint = True
        _add_features(explicit_features, hint)
    return _resolve_features(
        explicit_features = explicit_features if has_explicit_hint else None,
        default_features = default_features,
        globally_enabled_features = aspect_ctx.attr._globally_enabled_features[BuildSettingInfo].value,
        denied_features = find_denied_crubit_features(target, aspect_ctx),
    )
