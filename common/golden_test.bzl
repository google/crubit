# Part of the Crubit project, under the Apache License v2.0 with LLVM
# Exceptions. See /LICENSE for license information.
# SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

"""Shared golden test macros wrapping `//common:golden_test.sh`."""

load("@rules_shell//shell:sh_test.bzl", "sh_test")

_GOLDEN_TEST_SH = Label("//common:golden_test.sh")
_LICENSE_HEADER = Label("//common:LICENSE_HEADER")

def golden_files_test(
        name,
        files,
        license_header = True,
        tags = None,
        extra_args = None,
        skip_when = None,
        build_cleaner_optout_name = None,
        testonly = True):
    """Creates a golden diff test comparing checked-in files against generated files.

    Args:
        name: The name of the test target.
        files: Dict mapping each checked-in golden file label to the generated file label it
            must match.
        license_header: Whether `golden_test.sh` prepends `common:LICENSE_HEADER` to each
            generated file before comparing.
        tags: Additional test tags. `crubit_golden_test` is added automatically.
        extra_args: Optional flags prepended to `golden_test.sh` args (e.g. `["--platform", dir]`).
        skip_when: Optional `config_setting` label. When active, the test passes empty args so
            `golden_test.sh` succeeds without comparing files (still building its inputs).
        build_cleaner_optout_name: Optional name for a private `filegroup` with `tags = ["ignore_srcs"]`
            owning the golden files so `build_cleaner` does not flag them.
        testonly: Forwarded to generated targets.
    """
    test_tags = list(tags) if tags else []
    if "crubit_golden_test" not in test_tags:
        test_tags.append("crubit_golden_test")

    sh_args = []
    data = []
    if license_header:
        data.append(_LICENSE_HEADER)
    else:
        sh_args.append("--no-license-header")
    if extra_args:
        sh_args.extend(extra_args)

    owned_files = []
    for golden_file, generated_file in files.items():
        sh_args.extend([
            "$(rootpath %s)" % golden_file,
            "$(rootpath %s)" % generated_file,
        ])
        data.extend([golden_file, generated_file])
        owned_files.append(golden_file)

    if skip_when:
        # With no files to compare, `golden_test.sh` passes.
        sh_args = select({
            str(skip_when): [],
            "//conditions:default": sh_args,
        })

    if not native.package_name().startswith("third_party/crosstool/"):
        sh_test(
            name = name,
            srcs = [_GOLDEN_TEST_SH],
            args = sh_args,
            data = data,
            tags = test_tags,
            testonly = testonly,
        )

    if build_cleaner_optout_name:
        native.filegroup(
            name = build_cleaner_optout_name,
            srcs = owned_files,
            tags = ["ignore_srcs"],
            visibility = ["//visibility:private"],
            testonly = testonly,
        )

def _resolve_golden_file(golden_file, golden_dir, abi_tier):
    """Resolves a golden file through the hierarchical multiplatform fallback order.

    Resolution order:
    1. Architecture-specific override (e.g. `goldens/android_x86/foo.h`)
    2. ABI-tier shared golden (e.g. `goldens/android_32/foo.h`)
    3. Default host golden (`foo.h`)
    """
    if golden_file.startswith(("//", ":", "@")):
        return golden_file
    candidates = []
    if golden_dir:
        candidates.append("goldens/%s/%s" % (golden_dir, golden_file))
    if abi_tier and abi_tier != golden_dir:
        candidates.append("goldens/%s/%s" % (abi_tier, golden_file))
    for cand in candidates:
        if native.glob([cand]):
            return cand
    return golden_file

def _generate_bindings_golden_subtest(
        name,
        basename,
        generate_bindings_rule,
        target_kwargs,
        tags,
        output_groups,
        target_platform = None,
        golden_dir = None,
        abi_tier = None,
        skip_when = None):
    """Instantiates binding generation, output filegroups, and golden_files_test for one config."""
    bindings_name = basename + ".generated_bindings"
    rule_kwargs = dict(target_kwargs)
    if target_platform:
        rule_kwargs["target_platform"] = target_platform
    generate_bindings_rule(
        name = bindings_name,
        testonly = True,
        **rule_kwargs
    )

    extra_args = ["--platform", golden_dir] if golden_dir else []
    files = {}
    for output_group, golden_file in output_groups.items():
        if not golden_file:
            continue
        new_file = "%s.%s" % (basename, output_group)
        native.filegroup(
            name = new_file,
            srcs = [bindings_name],
            output_group = output_group,
            testonly = True,
        )
        read_target = _resolve_golden_file(golden_file, golden_dir, abi_tier)
        files[read_target] = new_file

    golden_files_test(
        name = name,
        files = files,
        license_header = True,
        tags = tags,
        extra_args = extra_args,
        skip_when = skip_when,
        build_cleaner_optout_name = basename + ".build_cleaner_optout",
        testonly = True,
    )

def bindings_golden_test(
        name,
        generate_bindings_rule,
        target_kwargs,
        output_groups,
        basename = None,
        tags = None,
        multiplatform = False,
        skip_when = None):
    """Generates a golden test (and optional multiplatform subtests) for Crubit bindings.

    Args:
        name: The name of the host golden test target.
        generate_bindings_rule: Rule that accepts `name`, `testonly`, `visibility`, and
            `**target_kwargs`, and returns `OutputGroupInfo`. If `multiplatform` is set, it must
            also accept `target_platform`.
        target_kwargs: Dict of target-specific rule attributes (e.g. `{"cc_library": ...}` or
            `{"rust_library": ...}`).
        output_groups: Dict mapping `OutputGroupInfo` group names to checked-in golden file
            labels (entries with `None`/empty values are skipped).
        basename: Base name for generated intermediate targets. Defaults to `name`.
        tags: Optional test tags.
        multiplatform: If True, also generates Android, iOS, macOS, and Windows subtests
            (`<name>_<platform>_<arch>`) and `<name>_on_<platform>` test suites. Otherwise only
            the host test is generated. Only `cc_bindings_from_rs` sets this.
        skip_when: Optional `config_setting` label passed to `golden_files_test`.
    """
    if not basename:
        basename = name

    test_tags = list(tags) if tags else []
    if "crubit_golden_test" not in test_tags:
        test_tags.append("crubit_golden_test")

    # 1. Always generate the host test with the original name.
    _generate_bindings_golden_subtest(
        name = name,
        basename = basename,
        generate_bindings_rule = generate_bindings_rule,
        target_kwargs = target_kwargs,
        tags = test_tags,
        output_groups = output_groups,
        skip_when = skip_when,
    )

    if not multiplatform:
        return
