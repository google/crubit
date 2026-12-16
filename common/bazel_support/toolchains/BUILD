# TOOLCHAINS
# ==========
#
# This BUILD file containts all of the toolchains we import into MODULE.bazel.
# See https://bazel.build/extending/toolchains
#
# Do not add anything to this file except additional toolchain() calls.

package(default_applicable_licenses = ["//:license"])

_PROD_PLATFORMS = {
    "linux": [
        "@platforms//os:linux",
    ],
}

_NON_PROD_PLATFORMS = {
    "ios_aarch64": [
        "@platforms//cpu:aarch64",
        "@platforms//os:ios",
        "@apple_support//constraints:device",
    ],
    "ios_aarch64_sim": [
        "@platforms//cpu:aarch64",
        "@platforms//os:ios",
        "@apple_support//constraints:simulator",
    ],
    "ios_x86_64": [
        "@platforms//cpu:x86_64",
        "@platforms//os:ios",
        "@apple_support//constraints:simulator",
    ],
    "android_x86_64": [
        "@platforms//cpu:x86_64",
        "@platforms//os:android",
    ],
    "android_arm64_v8a": [
        "@platforms//cpu:arm64",
        "@platforms//os:android",
    ],
    "android_armv7": [
        "@platforms//cpu:armv7",
        "@platforms//os:android",
    ],
    "android_x86": [
        "@platforms//cpu:x86_32",
        "@platforms//os:android",
    ],
    "android_riscv64": [
        "@platforms//cpu:riscv64",
        "@platforms//os:android",
    ],
    "windows_x86_64": [
        "@platforms//cpu:x86_64",
        "@platforms//os:windows",
    ],
    "windows_x86": [
        "@platforms//cpu:x86_32",
        "@platforms//os:windows",
    ],
    "windows_arm64": [
        "@platforms//cpu:arm64",
        "@platforms//os:windows",
    ],
    "macos_x86_64": [
        "@platforms//cpu:x86_64",
        "@platforms//os:macos",
    ],
    "macos_arm64": [
        "@platforms//cpu:arm64",
        "@platforms//os:macos",
    ],
    "chromeos_x86_64": [
        "@platforms//cpu:x86_64",
        "@platforms//os:chromiumos",
    ],
    "chromeos_aarch64": [
        "@platforms//cpu:aarch64",
        "@platforms//os:chromiumos",
    ],
    "chromeos_armv7a": [
        "@platforms//cpu:armv7",
        "@platforms//os:chromiumos",
    ],
    "none_armv7_m": [
        "@platforms//cpu:armv7-m",
        "@platforms//os:none",
    ],
    "none_armv7e_m": [
        "@platforms//cpu:armv7e-m",
        "@platforms//os:none",
    ],
}

# cc_bindings_from_rs
# ====================

[[
    toolchain(
        name = "cc_bindings_from_rs_on_demand_%s" % platform,
        target_compatible_with = _PROD_PLATFORMS[platform],
        target_settings = [
        ],
        toolchain = "//common/bazel_support:cc_bindings_from_rs_on_demand_impl",
        toolchain_type = "//cc_bindings_from_rs/bazel_support:toolchain_type",
    ),
] for platform in _PROD_PLATFORMS]

[[
    toolchain(
        name = "cc_bindings_from_rs_on_demand_%s" % platform,
        target_compatible_with = _NON_PROD_PLATFORMS[platform],
        target_settings = [
        ],
        toolchain = "//common/bazel_support:cc_bindings_from_rs_on_demand_impl",
        toolchain_type = "//cc_bindings_from_rs/bazel_support:toolchain_type",
    ),
] for platform in _NON_PROD_PLATFORMS]

# rs_bindings_from_cc
# ====================

[[
    toolchain(
        name = "rs_bindings_from_cc_on_demand_%s" % platform,
        target_compatible_with = _PROD_PLATFORMS[platform],
        target_settings = [
            "//common/bazel_support:use_actual_rs_bindings_from_cc_setting",
        ],
        toolchain = "//common/bazel_support:rs_bindings_from_cc_on_demand_impl",
        toolchain_type = "//rs_bindings_from_cc/bazel_support:toolchain_type",
    ),
] for platform in _PROD_PLATFORMS]

[[
    toolchain(
        name = "rs_bindings_from_cc_on_demand_%s" % platform,
        target_compatible_with = _NON_PROD_PLATFORMS[platform],
        target_settings = [
            "//common/bazel_support:use_actual_rs_bindings_from_cc_setting",
        ],
        toolchain = "//common/bazel_support:rs_bindings_from_cc_on_demand_impl",
        toolchain_type = "//rs_bindings_from_cc/bazel_support:toolchain_type",
    ),
] for platform in _NON_PROD_PLATFORMS]

toolchain(
    name = "rs_bindings_from_cc_fake",
    target_settings = [
        "//common/bazel_support:use_fake_rs_bindings_from_cc_setting",
    ],
    toolchain = "//common/bazel_support:rs_bindings_from_cc_fake_impl",
    toolchain_type = "//rs_bindings_from_cc/bazel_support:toolchain_type",
)
