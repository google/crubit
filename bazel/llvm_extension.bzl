# Part of the Crubit project, under the Apache License v2.0 with LLVM
# Exceptions. See /LICENSE for license information.
# SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

"""Module extension for downloading and configuring LLVM source."""

_GCS_LLVM_URL = "https://storage.googleapis.com/crubit-ci-bazel/llvm-project/v2/{commit}.tar.zst"
_GITHUB_LLVM_URL = "https://github.com/llvm/llvm-project/archive/{commit}.tar.gz"

def _disable_llvm_optional_third_party_deps(repository_ctx):
    """Disable optional third-party deps in LLVM.

       We know rust_api_from_cpp does not need these LLVM deps, so we remove them to speed up builds
       and reduce how much llvm we have to cache. rust_api_from_cpp builds againt it's own LLVM, so
       this won't impact a user's LLVM toolchain."""
    build_path = "utils/bazel/llvm-project-overlay/third-party/BUILD.bazel"
    content = repository_ctx.read(build_path)
    required_replacements = [
        (
            '    name = "llvm_enable_zstd",\n    build_setting_default = True,',
            '    name = "llvm_enable_zstd",\n    build_setting_default = False,',
        ),
        (
            '    name = "llvm_enable_zlib",\n    build_setting_default = True,',
            '    name = "llvm_enable_zlib",\n    build_setting_default = False,',
        ),
        (
            '    name = "llvm_enable_lzma",\n    build_setting_default = True,',
            '    name = "llvm_enable_lzma",\n    build_setting_default = False,',
        ),
    ]
    for before, after in required_replacements:
        if before not in content:
            fail(
                "Failed to patch %s: expected snippet not found:\n%s" % (
                    build_path,
                    before,
                ),
            )
        content = content.replace(before, after, 1)

    libxml2_before = '    name = "llvm_enable_libxml2",\n    build_setting_default = "auto",'
    libxml2_after = '    name = "llvm_enable_libxml2",\n    build_setting_default = "disable",'
    if libxml2_before in content:
        content = content.replace(libxml2_before, libxml2_after, 1)

    repository_ctx.file(build_path, content, executable = False)

def _llvm_source_fetch_impl(repository_ctx):
    commit = repository_ctx.os.environ.get("CRUBIT_LLVM_COMMIT") or repository_ctx.attr.commit

    gcs_archive = "llvm-project.tar.zst"
    gcs_res = repository_ctx.download(
        url = _GCS_LLVM_URL.format(commit = commit),
        output = gcs_archive,
        allow_fail = True,
    )
    if gcs_res.success:
        repository_ctx.extract(
            archive = gcs_archive,
            stripPrefix = "llvm-project-" + commit,
        )
        repository_ctx.delete(gcs_archive)
    else:
        repository_ctx.download_and_extract(
            url = _GITHUB_LLVM_URL.format(commit = commit),
            stripPrefix = "llvm-project-" + commit,
        )

    _disable_llvm_optional_third_party_deps(repository_ctx)

    # Extract the LLVM commit date (YYYYmmDD UTC) from the archive's mtime (or Gitiles fallback).
    python = repository_ctx.which("python3")
    if not python:
        python = repository_ctx.which("python")
    if not python:
        fail("Neither python3 nor python found in PATH")

    script = repository_ctx.path(repository_ctx.attr._get_llvm_commit_date)
    res = repository_ctx.execute([python, str(script), commit])
    if res.return_code != 0:
        fail("Failed to get LLVM commit date for commit %s: %s" % (commit, res.stderr))
    dev_date = res.stdout.strip()

    # Create a `BUILD` to expose the date of the LLVM/Clang commit.
    repository_ctx.file("BUILD.bazel", """load("@rules_cc//cc:cc_library.bzl", "cc_library")

cc_library(
    name = "llvm_dev_date",
    defines = ["CRUBIT_LLVM_DEV_DATE={dev_date}"],
    visibility = ["//visibility:public"],
)
""".format(dev_date = dev_date))

llvm_source_fetch = repository_rule(
    implementation = _llvm_source_fetch_impl,
    attrs = {
        "commit": attr.string(mandatory = True),
        "_get_llvm_commit_date": attr.label(
            default = Label("//cargo/build:get_llvm_commit_date.py"),
            allow_single_file = True,
        ),
    },
    environ = [
        "CRUBIT_LLVM_COMMIT",
        "CRUBIT_LLVM_DEV_DATE",
    ],
)

def _stub_llvm_raw_impl(repository_ctx):
    repository_ctx.file("BUILD.bazel")
    repository_ctx.file("utils/bazel/BUILD.bazel")
    repository_ctx.file("utils/bazel/configure.bzl", """
def _stub_llvm_configure_impl(repository_ctx):
    repository_ctx.file("BUILD.bazel")

llvm_configure = repository_rule(
    implementation = _stub_llvm_configure_impl,
    attrs = {"targets": attr.string_list(default = [])},
)
""")

stub_llvm_raw = repository_rule(implementation = _stub_llvm_raw_impl)

llvm_commit_tag = tag_class(
    attrs = {
        "commit": attr.string(default = "", doc = "LLVM commit to fetch if building from source."),
        "use_crubit_llvm": attr.bool(default = True, doc = "Whether to use Crubit's LLVM source build."),
    },
)

def _llvm_extension_impl(module_ctx):
    root_cfg = None
    crubit_commit = None

    for mod in module_ctx.modules:
        for cfg in mod.tags.configure:
            if mod.is_root:
                root_cfg = cfg
            elif mod.name == "rules_crubit":
                crubit_commit = cfg.commit

    if not root_cfg or not root_cfg.use_crubit_llvm:
        # Stub out LLVM so downstream projects avoid downloading the
        # full source archive unnecessarily.
        stub_llvm_raw(name = "llvm-raw")
    else:
        commit = root_cfg.commit or crubit_commit
        if not commit:
            fail("Please configure LLVM commit via llvm_ext.configure(commit = ...)")

        # Fetch LLVM source
        llvm_source_fetch(name = "llvm-raw", commit = commit)

llvm_extension = module_extension(
    implementation = _llvm_extension_impl,
    tag_classes = {
        "configure": llvm_commit_tag,
    },
)
