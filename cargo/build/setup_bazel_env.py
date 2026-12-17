#!/usr/bin/env python3
# Part of the Crubit project, under the Apache License v2.0 with LLVM
# Exceptions. See /LICENSE for license information.
# SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

"""Locates prebuilt Bazel build artifacts and generates Cargo or CMake LLVM setup."""

import argparse
from collections.abc import Mapping, Sequence
import contextlib
import functools
import json
import os
import pathlib
import re
import shlex
import shutil
import stat
import subprocess
import sys
import tempfile
from typing import NoReturn

import get_llvm_commit_date

Path = pathlib.Path

SCRIPT_DIR = Path(__file__).resolve().parent
REPO_ROOT = SCRIPT_DIR.parents[1]


def log(msg):
  print(f"--- {msg}", flush=True)


def warn(msg):
  print(f"Warning: {msg}", file=sys.stderr)


def fail(msg: str) -> NoReturn:
  print(f"Error: {msg}", file=sys.stderr)
  sys.exit(1)


@functools.cache
def get_bazel_info():
  """Returns Bazel info mapping for output_base and bazel-bin."""
  try:
    output = subprocess.check_output(
        ["bazelisk", "info", "output_base", "bazel-bin"], text=True
    )
    return dict(
        line.split(": ", 1) for line in output.splitlines() if ": " in line
    )
  except (subprocess.SubprocessError, OSError) as e:
    fail(f"Failed to get Bazel info: {e}")


def get_bazel_external_dir():
  return Path(get_bazel_info()["output_base"]) / "external"


def get_bazel_bin_external_dir():
  return Path(get_bazel_info()["bazel-bin"]) / "external"


@functools.cache
def get_bzlmod_repo_mapping():
  """Returns mapping from repo name to its external directory name using bazel mod dump_repo_mapping."""
  try:
    raw_json = subprocess.check_output(
        ["bazelisk", "mod", "dump_repo_mapping", ""], text=True
    )
    return json.loads(raw_json)
  except (subprocess.SubprocessError, OSError, json.JSONDecodeError) as e:
    warn(f"Failed to dump repo mapping: {e}")
    return {}


def query_repo_src_dir_fallback(target_label):
  """Fallback that resolves the external repo directory for a target label using bazelisk query."""
  try:
    output = subprocess.check_output(
        ["bazelisk", "query", target_label, "--output=location"],
        text=True,
    )
    match = re.search(r"[/\\]external[/\\]([^/\\]+)", output)
    if match:
      return get_bazel_external_dir() / match.group(1)
    return None
  except (subprocess.SubprocessError, OSError) as e:
    warn(f"Failed to resolve repo dir for {target_label}: {e}")
    return None


def resolve_external_repo(repo_name, query_target, prereq_hint):
  """Resolves source and bazel-bin directories for an external repository."""
  dir_name = get_bzlmod_repo_mapping().get(repo_name)
  src_dir = (
      get_bazel_external_dir() / dir_name
      if dir_name
      else query_repo_src_dir_fallback(query_target)
  )
  if not src_dir or not src_dir.is_dir():
    fail(
        f"Could not find {repo_name} directory. Did you run 'bazelisk build"
        f" {prereq_hint}' first?"
    )
  log(f"Found {repo_name} source at: {src_dir}")

  bin_dir = get_bazel_bin_external_dir() / src_dir.name
  if not bin_dir.is_dir():
    fail(
        f"{repo_name} build output not found at {bin_dir}. Did you run"
        f" 'bazelisk build {prereq_hint}' first?"
    )
  return src_dir.resolve(), bin_dir.resolve()


def get_llvm_dev_date(llvm_src_dir: Path | None = None) -> str:
  """Retrieves the LLVM dev date from the environment, extracted repo, or commit."""
  commit = get_llvm_commit_date.get_llvm_commit()
  dev_date = get_llvm_commit_date.get_commit_date(commit, llvm_src_dir)
  log(f"Computed LLVM dev date: {dev_date}")
  return dev_date


def find_hermetic_toolchain():
  """Finds hermetic Clang/LLVM toolchain binaries and library directories."""
  external_dir = get_bazel_external_dir()
  if not external_dir.is_dir():
    return None

  for d in sorted(external_dir.glob("*llvm_toolchain*")):
    clang = d / "bin" / "clang"
    clang_xx = d / "bin" / "clang++"
    llvm_ar = d / "bin" / "llvm-ar"
    if clang.is_file() and clang_xx.is_file() and llvm_ar.is_file():
      lib_base = d / "lib"
      if lib_base.is_dir():
        target_libs = [
            sub
            for sub in lib_base.iterdir()
            if sub.is_dir()
            and any(k in sub.name for k in ("linux", "darwin", "apple"))
        ]
      else:
        target_libs = []
      lib_dir = target_libs[0] if target_libs else lib_base

      return {
          "root": str(d.absolute()),
          "clang": str(clang.absolute()),
          "clang_xx": str(clang_xx.absolute()),
          "llvm_ar": str(llvm_ar.absolute()),
          "lib_dir": str(lib_dir.absolute()) if lib_dir.is_dir() else None,
      }
  return None


def merge_archives(llvm_ar_path, output_archive, input_dirs):
  """Merges all .a static library files in input_dirs into output_archive using llvm-ar MRI script."""
  input_archives = []
  for d in input_dirs:
    dir_path = Path(d)
    if dir_path.is_dir():
      for p in dir_path.rglob("*.a"):
        input_archives.append(str(p.resolve()))
  input_archives.sort()

  if not input_archives:
    fail(
        f"No static archives (.a) found in input directories: {input_dirs}. "
        "If using remote execution/caching, ensure Bazel was run with "
        "--remote_download_outputs=all or "
        "--remote_download_regex='.*\\.(a|h|inc|def)$'."
    )

  out_path = Path(output_archive)
  manifest_path = Path(f"{output_archive}.inputs")

  if out_path.is_file() and manifest_path.is_file():
    try:
      if (
          manifest_path.read_text(encoding="utf-8").splitlines()
          == input_archives
      ):
        out_mtime = out_path.stat().st_mtime
        if all(
            Path(inp).stat().st_mtime <= out_mtime for inp in input_archives
        ):
          log(f"{output_archive} is up-to-date; skipping merge.")
          return
    except OSError:
      pass

  out_path.unlink(missing_ok=True)

  mri_script = "\n".join(
      [f"CREATE {output_archive}"]
      + [f"ADDLIB {lib}" for lib in input_archives]
      + ["SAVE", "END", ""]
  )

  log(f"Merging {len(input_archives)} archives into {output_archive}...")
  try:
    res = subprocess.run(
        [llvm_ar_path, "-M"],
        input=mri_script,
        text=True,
        capture_output=True,
        check=False,
    )
    if res.returncode != 0:
      fail(
          f"llvm-ar failed with exit code {res.returncode}\nStderr:"
          f" {res.stderr}"
      )
    manifest_path.write_text("\n".join(input_archives) + "\n", encoding="utf-8")
    log("Merge successful!")
  except (subprocess.SubprocessError, OSError) as e:
    fail(f"Failed to run llvm-ar: {e}")


def get_llvm_ar_version(llvm_ar_path: str) -> str:
  """Extracts the LLVM version string reported by llvm-ar --version."""
  try:
    output = subprocess.check_output([llvm_ar_path, "--version"], text=True)
  except (subprocess.SubprocessError, OSError) as e:
    fail(f"Failed to run {llvm_ar_path} --version: {e}")
  match = re.search(r"LLVM version ([^ \t\r\n]+)", output)
  if not match:
    fail(
        f"Could not parse LLVM version from {llvm_ar_path} --version:\n{output}"
    )
  return match.group(1)


def get_hermetic_link_args(toolchain: dict[str, str | None]) -> list[str]:
  """Returns linker flags needed to link against Bazel's hermetic libc++ LLVM."""
  args = []
  lib_dir = toolchain["lib_dir"]
  if lib_dir:
    log(f"Found hermetic Lib dir: {lib_dir}")
    args.append(f"-L{lib_dir}")
  args.extend([
      "-stdlib=libc++",
      "-lc++",
      "-lc++abi",
      "-lunwind",
      "-lzstd",
  ])
  if lib_dir:
    args.append(f"-Wl,-rpath,{lib_dir}")
    if sys.platform != "darwin":
      args.append("-Wl,--disable-new-dtags")
  return args


_LLVM_CONFIG_SHIM_TEMPLATE = r"""#!/bin/sh
# Generated by cargo/build/setup_bazel_env.py for cmake/rs_bindings_from_cc.
set -eu

case "$*" in
  --version) printf '%s\n' {version} ;;
  --bindir) printf '%s\n' {bindir} ;;
  --includedir) printf '%s\n' {includedir} ;;
  --libdir) printf '%s\n' {libdir} ;;
  --has-rtti) printf '%s\n' 'NO' ;;
  --cxxflags) printf '%s\n' '-stdlib=libc++' ;;
  '--system-libs --link-static'|'--link-static --system-libs'|'--system-libs')
    printf '%s\n' {system_libs} ;;
  *)
    printf 'Unsupported llvm-config arguments: %s\n' "$*" >&2
    exit 1 ;;
esac
"""


def write_cmake_llvm_root(
    cmake_llvm_root: Path,
    *,
    llvm_version: str,
    toolchain: dict[str, str | None],
    clang_include_paths: list[Path],
    lib_dir: Path,
    link_args: list[str],
    llvm_dev_date: str,
) -> None:
  """Stages a CRUBIT_LLVM_ROOT directory for cmake/rs_bindings_from_cc.

  cmake/rs_bindings_from_cc inspects prebuilt LLVM installs strictly through
  `<root>/bin/llvm-config`, whereas Bazel's `@llvm-project` build has no real
  `llvm-config` binary (its target is only a `testonly` `lit` stub) and splits
  its outputs across multiple directories (hermetic toolchain tools under
  `external/*llvm_toolchain*/bin`, headers across four source/generated trees,
  and the merged `libclang_monolithic.a` archive in `target/bazel_outputs`).

  Generates two files so CMake can exercise its normal `CRUBIT_LLVM_ROOT` path
  without Bazel-specific branches:
    * `bin/llvm-config`: a minimal `sh` shim reporting necessary flags.
    * `cmake-vars.sh`: exports crubit environment variables so callers can pass
    them to `cmake -D...` without leaking Cargo variables into `GITHUB_ENV`.

  Args:
    cmake_llvm_root: Target directory to stage `bin/llvm-config` and
      `cmake-vars.sh` into.
    llvm_version: LLVM version string reported by hermetic `llvm-ar --version`.
    toolchain: Hermetic toolchain paths dictionary from
      `find_hermetic_toolchain()`.
    clang_include_paths: List of LLVM/Clang source and generated header
      directories.
    lib_dir: Directory containing the merged `libclang_monolithic.a` archive.
    link_args: Linker flags for linking against Bazel's hermetic `libc++` LLVM.
    llvm_dev_date: LLVM commit date in `YYYYMMDD` format.
  """
  bin_dir = cmake_llvm_root / "bin"
  bin_dir.mkdir(parents=True, exist_ok=True)

  clang_path = toolchain["clang"]
  clang_xx_path = toolchain["clang_xx"]
  assert clang_path is not None and clang_xx_path is not None
  toolchain_bin_dir = str(Path(clang_path).parent)
  include_arg = ",".join(str(p) for p in clang_include_paths)
  system_libs = shlex.join(link_args)

  llvm_config_path = bin_dir / "llvm-config"
  llvm_config_script = _LLVM_CONFIG_SHIM_TEMPLATE.format(
      version=shlex.quote(llvm_version),
      bindir=shlex.quote(toolchain_bin_dir),
      includedir=shlex.quote(include_arg),
      libdir=shlex.quote(str(lib_dir)),
      system_libs=shlex.quote(system_libs),
  )
  llvm_config_path.write_text(llvm_config_script, encoding="utf-8")
  llvm_config_path.chmod(
      llvm_config_path.stat().st_mode
      | stat.S_IXUSR
      | stat.S_IXGRP
      | stat.S_IXOTH
  )
  log(f"Wrote CMake llvm-config shim to {llvm_config_path}")

  cmake_vars_path = cmake_llvm_root / "cmake-vars.sh"
  cmake_vars = {
      "CRUBIT_LLVM_ROOT": str(cmake_llvm_root),
      "CRUBIT_LLVM_DEV_DATE": llvm_dev_date,
      "CRUBIT_CMAKE_C_COMPILER": clang_path,
      "CRUBIT_CMAKE_CXX_COMPILER": clang_xx_path,
  }
  lines = ["# Generated by setup_bazel_env.py"] + [
      f"export {k}={shlex.quote(v)}" for k, v in cmake_vars.items()
  ]
  cmake_vars_path.write_text("\n".join(lines) + "\n", encoding="utf-8")
  log(f"Saved CMake variables to {cmake_vars_path}")


_RELOCATABLE_LLVM_CONFIG_SHIM_TEMPLATE = r"""#!/bin/sh
# Generated by cargo/build/setup_bazel_env.py for cmake/rs_bindings_from_cc.
set -eu
ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"

case "$*" in
  --version) printf '%s\n' {version} ;;
  --bindir) printf '%s\n' "${{ROOT}}/bin" ;;
  --includedir) printf '%s\n' "${{ROOT}}/include" ;;
  --libdir) printf '%s\n' "${{ROOT}}/lib" ;;
  --has-rtti) printf '%s\n' 'NO' ;;
  --cxxflags) printf '%s\n' '-stdlib=libc++' ;;
  '--system-libs --link-static'|'--link-static --system-libs'|'--system-libs')
    printf '%s\n' {system_libs_expr} ;;
  *)
    printf 'Unsupported llvm-config arguments: %s\n' "$*" >&2
    exit 1 ;;
esac
"""

_LLVM_HEADER_SUFFIXES = frozenset({".h", ".inc", ".def", ".modulemap"})
_BUNDLE_TOOL_NAMES = (
    "clang",
    "clang++",
    "llvm-ar",
    "lld",
    "ld.lld",
    "ld64.lld",
)
_RUNTIME_SHLIB_PREFIXES = ("libicu", "libc++", "libunwind", "libLLVM")
_TARGET_DIR_MARKERS = ("linux", "darwin", "apple")


def _remove_tree(path: Path) -> None:
  """Removes `path` recursively, making read-only entries writable first."""
  if not path.exists() and not path.is_symlink():
    return
  if path.is_symlink() or path.is_file():
    path.unlink()
    return
  for dirpath, dirnames, filenames in os.walk(path, topdown=True):
    dir_p = Path(dirpath)
    dir_p.chmod(dir_p.stat().st_mode | stat.S_IWUSR | stat.S_IXUSR)
    for name in dirnames:
      sub = dir_p / name
      if not sub.is_symlink():
        sub.chmod(sub.stat().st_mode | stat.S_IWUSR | stat.S_IXUSR)
    for name in filenames:
      item = dir_p / name
      if not item.is_symlink():
        item.chmod(item.stat().st_mode | stat.S_IWUSR)
  shutil.rmtree(path)


def _copy_file_writable(src: Path, dst: Path) -> None:
  """Copies a file (dereferencing symlinks) and ensures owner write access."""
  dst.parent.mkdir(parents=True, exist_ok=True)
  if dst.exists() or dst.is_symlink():
    dst.unlink()
  shutil.copy2(src, dst, follow_symlinks=True)
  dst.chmod(dst.stat().st_mode | stat.S_IWUSR)


def _copy_entry_preserving_internal_symlinks(
    src: Path, dst: Path, allowed_root: Path
) -> None:
  """Copies one file or symlink, preserving relative symlinks under `allowed_root`."""
  dst.parent.mkdir(parents=True, exist_ok=True)
  if dst.exists() or dst.is_symlink():
    dst.unlink()
  if src.is_symlink():
    link_target = os.readlink(src)
    resolved = src.resolve()
    if not os.path.isabs(link_target) and resolved.is_relative_to(allowed_root):
      dst.symlink_to(link_target)
      return
    _copy_file_writable(resolved, dst)
    return
  _copy_file_writable(src, dst)


def _copy_tree(
    src_dir: Path,
    dst_dir: Path,
    *,
    allowed_symlink_root: Path | None = None,
    suffixes: frozenset[str] | None = None,
) -> int:
  """Copies files from `src_dir` into `dst_dir`, returning the count copied."""
  if not src_dir.is_dir():
    return 0
  copied = 0
  for dirpath, _, filenames in os.walk(src_dir, followlinks=True):
    rel_dir = Path(dirpath).relative_to(src_dir)
    for filename in sorted(filenames):
      src_file = Path(dirpath) / filename
      if suffixes is not None and src_file.suffix not in suffixes:
        continue
      dst_file = dst_dir / rel_dir / filename
      if allowed_symlink_root is not None:
        _copy_entry_preserving_internal_symlinks(
            src_file, dst_file, allowed_symlink_root
        )
      else:
        _copy_file_writable(src_file, dst_file)
      copied += 1
  return copied


def _stage_bundle_binaries(toolchain_bin_dir: Path, dst_bin_dir: Path) -> None:
  """Copies compiler/linker/archiver binaries, deduplicating symlink aliases."""
  copied_by_target: dict[Path, str] = {}
  for tool_name in _BUNDLE_TOOL_NAMES:
    src_tool = toolchain_bin_dir / tool_name
    if not src_tool.exists():
      continue
    real_src = src_tool.resolve()
    dst_tool = dst_bin_dir / tool_name
    if real_src in copied_by_target:
      dst_tool.symlink_to(copied_by_target[real_src])
    else:
      _copy_file_writable(real_src, dst_tool)
      dst_tool.chmod(
          dst_tool.stat().st_mode | stat.S_IXUSR | stat.S_IXGRP | stat.S_IXOTH
      )
      copied_by_target[real_src] = tool_name


def _stage_bundle_headers(
    clang_include_paths: Sequence[Path],
    toolchain_root: Path,
    dst_include_dir: Path,
) -> None:
  """Stages `@llvm-project` headers and hermetic `libc++` headers."""
  header_count = 0
  for inc_dir in clang_include_paths:
    header_count += _copy_tree(
        inc_dir, dst_include_dir, suffixes=_LLVM_HEADER_SUFFIXES
    )
  if header_count == 0:
    fail(f"No LLVM/Clang headers copied from: {clang_include_paths}")

  toolchain_include_dir = toolchain_root / "include"
  if not toolchain_include_dir.is_dir():
    return
  for sub in sorted(toolchain_include_dir.iterdir()):
    if not sub.is_dir():
      continue
    if sub.name == "c++" or any(k in sub.name for k in _TARGET_DIR_MARKERS):
      _copy_tree(
          sub,
          dst_include_dir / sub.name,
          allowed_symlink_root=toolchain_root,
      )


def _stage_bundle_runtime_libs(
    merged_archive: Path,
    toolchain: Mapping[str, str | None],
    toolchain_root: Path,
    bundle_dir: Path,
) -> str | None:
  """Stages LLVM archive and runtimes; returns relative `lib_dir` or None."""
  dst_lib_dir = bundle_dir / "lib"
  _copy_file_writable(merged_archive, dst_lib_dir / "libclang_monolithic.a")

  toolchain_lib_dir = toolchain_root / "lib"
  if toolchain_lib_dir.is_dir():
    for entry in sorted(toolchain_lib_dir.iterdir()):
      if entry.is_dir():
        continue
      if entry.name.startswith(_RUNTIME_SHLIB_PREFIXES) and (
          ".so" in entry.name or entry.name.endswith(".dylib")
      ):
        _copy_entry_preserving_internal_symlinks(
            entry, dst_lib_dir / entry.name, toolchain_root
        )
    clang_rt_dir = toolchain_lib_dir / "clang"
    if clang_rt_dir.is_dir():
      _copy_tree(
          clang_rt_dir,
          dst_lib_dir / "clang",
          allowed_symlink_root=toolchain_root,
      )

  lib_dir_str = toolchain.get("lib_dir")
  if not lib_dir_str:
    return None
  runtime_lib_dir = Path(lib_dir_str).resolve()
  rel_path = runtime_lib_dir.relative_to(toolchain_root)
  if runtime_lib_dir != toolchain_lib_dir:
    _copy_tree(
        runtime_lib_dir,
        bundle_dir / rel_path,
        allowed_symlink_root=toolchain_root,
    )
  return rel_path.as_posix()


def _stage_bundle_builtin_headers(
    builtin_headers_dir: Path | None, bundle_dir: Path
) -> bool:
  """Stages `@llvm-project` Clang builtin headers if materialized."""
  if builtin_headers_dir is not None and builtin_headers_dir.is_dir():
    staged_builtins = _copy_tree(
        builtin_headers_dir, bundle_dir / "crubit-resource-dir" / "include"
    )
    if staged_builtins > 0:
      return True
  warn(
      f"Clang builtin headers not found at {builtin_headers_dir};"
      " cmake-vars.sh will fall back to `clang -print-resource-dir`."
  )
  return False


def _write_relocatable_llvm_config(
    dst_bin_dir: Path,
    *,
    llvm_version: str,
    rel_runtime_lib_dir: str | None,
    dtags_flag: str,
) -> None:
  """Writes a relocatable `bin/llvm-config` shim script."""
  if rel_runtime_lib_dir:
    system_libs_expr = (
        f'"\\"-L${{ROOT}}/{rel_runtime_lib_dir}\\"'
        " -stdlib=libc++ -lc++ -lc++abi -lunwind -lzstd"
        f' \\"-Wl,-rpath,${{ROOT}}/{rel_runtime_lib_dir}\\"'
        f'{dtags_flag}"'
    )
  else:
    system_libs_expr = "'-stdlib=libc++ -lc++ -lc++abi -lunwind -lzstd'"

  llvm_config_path = dst_bin_dir / "llvm-config"
  llvm_config_path.write_text(
      _RELOCATABLE_LLVM_CONFIG_SHIM_TEMPLATE.format(
          version=shlex.quote(llvm_version),
          system_libs_expr=system_libs_expr,
      ),
      encoding="utf-8",
  )
  llvm_config_path.chmod(
      llvm_config_path.stat().st_mode
      | stat.S_IXUSR
      | stat.S_IXGRP
      | stat.S_IXOTH
  )


def _write_relocatable_cmake_vars(
    bundle_dir: Path,
    *,
    llvm_dev_date: str,
    rel_runtime_lib_dir: str | None,
    has_crubit_resource_dir: bool,
    dtags_flag: str,
) -> None:
  """Writes a relocatable `cmake-vars.sh` script to source in bash."""
  cmake_vars_lines = [
      "# Generated by setup_bazel_env.py (relocatable bundle; source in bash)",
      (
          '_crubit_llvm_root="$(CDPATH= cd --'
          ' "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"'
      ),
      'export CRUBIT_LLVM_ROOT="${_crubit_llvm_root}"',
      f"export CRUBIT_LLVM_DEV_DATE={shlex.quote(llvm_dev_date)}",
      'export CRUBIT_CMAKE_C_COMPILER="${_crubit_llvm_root}/bin/clang"',
      'export CRUBIT_CMAKE_CXX_COMPILER="${_crubit_llvm_root}/bin/clang++"',
      "export CRUBIT_CMAKE_CXX_FLAGS='-stdlib=libc++'",
  ]
  if rel_runtime_lib_dir:
    rpath_flags = (
        f"-L${{_crubit_llvm_root}}/{rel_runtime_lib_dir}"
        f" -Wl,-rpath,${{_crubit_llvm_root}}/{rel_runtime_lib_dir}"
        f"{dtags_flag}"
    )
    cmake_vars_lines.extend([
        f'export CRUBIT_CMAKE_EXE_LINKER_FLAGS="{rpath_flags}"',
        f'export CRUBIT_CMAKE_SHARED_LINKER_FLAGS="{rpath_flags}"',
    ])
  else:
    cmake_vars_lines.extend([
        "export CRUBIT_CMAKE_EXE_LINKER_FLAGS=''",
        "export CRUBIT_CMAKE_SHARED_LINKER_FLAGS=''",
    ])
  if has_crubit_resource_dir:
    cmake_vars_lines.append(
        'export CRUBIT_CLANG_RESOURCE_DIR='
        '"${_crubit_llvm_root}/crubit-resource-dir"'
    )
  else:
    cmake_vars_lines.append(
        'export CRUBIT_CLANG_RESOURCE_DIR="$("${CRUBIT_CMAKE_C_COMPILER}"'
        ' -print-resource-dir)"'
    )
  cmake_vars_lines.append("unset _crubit_llvm_root")

  cmake_vars_path = bundle_dir / "cmake-vars.sh"
  cmake_vars_path.write_text(
      "\n".join(cmake_vars_lines) + "\n", encoding="utf-8"
  )


def stage_relocatable_cmake_llvm_root(
    bundle_dir: Path,
    *,
    llvm_version: str,
    toolchain: Mapping[str, str | None],
    clang_include_paths: Sequence[Path],
    merged_archive: Path,
    llvm_dev_date: str,
    builtin_headers_dir: Path | None = None,
) -> None:
  """Stages a self-contained, relocatable `CRUBIT_LLVM_ROOT` directory.

  Unlike `write_cmake_llvm_root()`, which writes absolute paths pointing into
  Bazel's `output_base`, this creates a standalone directory tree that can be
  archived, uploaded to GCS, and unpacked on another machine without Bazel.

  Args:
    bundle_dir: Destination directory for the relocatable LLVM root.
    llvm_version: LLVM version string reported by `llvm-ar --version`.
    toolchain: Hermetic toolchain paths dict from `find_hermetic_toolchain()`.
    clang_include_paths: `@llvm-project` source and generated header roots.
    merged_archive: Path to the merged `libclang_monolithic.a` archive.
    llvm_dev_date: LLVM commit date in `YYYYMMDD` format.
    builtin_headers_dir: Optional `@llvm-project//clang:builtin_headers_gen`
      directory (`clang/staging/include`) to stage as `crubit-resource-dir`.
  """
  toolchain_root_str = toolchain.get("root")
  if not toolchain_root_str:
    fail("Hermetic toolchain dict is missing 'root'.")
  toolchain_root = Path(toolchain_root_str).resolve()
  clang_path = toolchain["clang"]
  if not clang_path:
    fail("Hermetic toolchain dict is missing 'clang'.")
  toolchain_bin_dir = Path(clang_path).parent

  _remove_tree(bundle_dir)
  dst_bin_dir = bundle_dir / "bin"
  dst_include_dir = bundle_dir / "include"
  dst_lib_dir = bundle_dir / "lib"
  dst_bin_dir.mkdir(parents=True, exist_ok=True)
  dst_include_dir.mkdir(parents=True, exist_ok=True)
  dst_lib_dir.mkdir(parents=True, exist_ok=True)

  _stage_bundle_binaries(toolchain_bin_dir, dst_bin_dir)
  _stage_bundle_headers(clang_include_paths, toolchain_root, dst_include_dir)
  rel_runtime_lib_dir = _stage_bundle_runtime_libs(
      merged_archive, toolchain, toolchain_root, bundle_dir
  )
  has_crubit_resource_dir = _stage_bundle_builtin_headers(
      builtin_headers_dir, bundle_dir
  )
  dtags_flag = "" if sys.platform == "darwin" else " -Wl,--disable-new-dtags"
  _write_relocatable_llvm_config(
      dst_bin_dir,
      llvm_version=llvm_version,
      rel_runtime_lib_dir=rel_runtime_lib_dir,
      dtags_flag=dtags_flag,
  )
  _write_relocatable_cmake_vars(
      bundle_dir,
      llvm_dev_date=llvm_dev_date,
      rel_runtime_lib_dir=rel_runtime_lib_dir,
      has_crubit_resource_dir=has_crubit_resource_dir,
      dtags_flag=dtags_flag,
  )
  log(f"Staged relocatable CMake LLVM bundle at {bundle_dir}")


def package_cmake_llvm_bundle(stage_dir: Path, archive_path: Path) -> None:
  """Archives a staged relocatable LLVM root into a `.tar.zst` file."""
  archive_path.parent.mkdir(parents=True, exist_ok=True)
  tmp_archive = archive_path.with_name(f"{archive_path.name}.tmp")
  tmp_archive.unlink(missing_ok=True)
  log(f"Packaging relocatable LLVM bundle {stage_dir} -> {archive_path}...")
  try:
    with (
        subprocess.Popen(
            ["tar", "-cf", "-", "-C", str(stage_dir), "."],
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
        ) as tar_proc,
        subprocess.Popen(
            ["zstd", "-T0", "-3", "-f", "-o", str(tmp_archive)],
            stdin=tar_proc.stdout,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
        ) as zstd_proc,
    ):
      assert tar_proc.stdout is not None
      tar_proc.stdout.close()
      _, zstd_stderr = zstd_proc.communicate()
      tar_stderr = tar_proc.stderr.read() if tar_proc.stderr else b""
      tar_rc = tar_proc.wait()
      if tar_rc != 0:
        fail(
            f"tar failed with exit code {tar_rc}:\n"
            f"{tar_stderr.decode('utf-8', errors='replace')}"
        )
      if zstd_proc.returncode != 0:
        fail(
            f"zstd failed with exit code {zstd_proc.returncode}:\n"
            f"{zstd_stderr.decode('utf-8', errors='replace')}"
        )
    tmp_archive.replace(archive_path)
  finally:
    tmp_archive.unlink(missing_ok=True)
  log(f"Packaged relocatable LLVM bundle at {archive_path}")


def write_env_config(bazel_outputs_dir, env_vars):
  """Writes bazel-env.sh for sourcing in Cargo build steps."""
  env_sh_path = Path(bazel_outputs_dir) / "bazel-env.sh"
  lines = ["# Generated by setup_bazel_env.py"] + [
      f"export {k}={shlex.quote(v)}" for k, v in env_vars.items()
  ]
  env_sh_path.write_text("\n".join(lines) + "\n", encoding="utf-8")

  log(f"Saved Bazel environment setup to {env_sh_path}")


def parse_args():
  """Parses command-line arguments."""
  parser = argparse.ArgumentParser(
      description=(
          "Locates prebuilt Bazel build artifacts and generates environment"
          " scripts for Cargo (bazel-env.sh) and optionally CMake"
          " (bin/llvm-config and cmake-vars.sh)."
      )
  )
  parser.add_argument(
      "--cmake-llvm-root",
      type=Path,
      default=None,
      help=(
          "If set, also stage a CRUBIT_LLVM_ROOT directory (bin/llvm-config and"
          " cmake-vars.sh) reusing Bazel's LLVM outputs alongside bazel-env.sh."
      ),
  )
  parser.add_argument(
      "--cmake-llvm-bundle",
      type=Path,
      default=None,
      help=(
          "If set, stage a self-contained, relocatable CRUBIT_LLVM_ROOT"
          " directory (bin/, include/, lib/, crubit-resource-dir/, and"
          " cmake-vars.sh) suitable for unpacking on another machine."
      ),
  )
  parser.add_argument(
      "--package-cmake-llvm",
      type=Path,
      default=None,
      help=(
          "If set, package a self-contained, relocatable CRUBIT_LLVM_ROOT"
          " directory into a .tar.zst archive at this path."
      ),
  )
  return parser.parse_args()


def main():
  args = parse_args()
  cmake_llvm_root = (
      args.cmake_llvm_root.resolve() if args.cmake_llvm_root else None
  )
  cmake_llvm_bundle = (
      args.cmake_llvm_bundle.resolve() if args.cmake_llvm_bundle else None
  )
  package_cmake_llvm = (
      args.package_cmake_llvm.resolve() if args.package_cmake_llvm else None
  )

  os.chdir(REPO_ROOT)

  # 1. Discover Bazel output directories
  external_dir = get_bazel_external_dir()
  bin_external_base = get_bazel_bin_external_dir()
  log(f"Using Bazel external dir: {external_dir}")
  log(f"Using Bazel bin external dir: {bin_external_base}")

  bazel_outputs_dir = (REPO_ROOT / "target" / "bazel_outputs").resolve()
  bazel_outputs_dir.mkdir(parents=True, exist_ok=True)

  # 2. LLVM/Clang paths
  llvm_src_dir, llvm_bin_dir = resolve_external_repo(
      "llvm-project",
      "@llvm-project//llvm:Support",
      "rs_bindings_from_cc:rs_bindings_from_cc_main",
  )
  clang_include_paths = [
      llvm_src_dir / "clang" / "include",
      llvm_src_dir / "llvm" / "include",
      llvm_bin_dir / "clang" / "include",
      llvm_bin_dir / "llvm" / "include",
  ]
  clang_lib_paths = [
      llvm_bin_dir / "clang",
      llvm_bin_dir / "llvm",
  ]

  # 3. Hermetic Toolchain
  toolchain = find_hermetic_toolchain()
  if not toolchain:
    fail("Hermetic toolchain or llvm-ar not found in toolchains_llvm.")

  # 4. Merge static libraries into monolithic archives
  archives_to_merge = [
      ("libclang_monolithic.a", clang_lib_paths),
  ]
  for name, input_dirs in archives_to_merge:
    merge_archives(
        toolchain["llvm_ar"],
        bazel_outputs_dir / name,
        input_dirs,
    )

  log(f"Found hermetic Clang: {toolchain['clang']}")
  llvm_dev_date = get_llvm_dev_date(llvm_src_dir)
  link_args = get_hermetic_link_args(toolchain)

  llvm_ar_version = None
  if (
      cmake_llvm_root is not None
      or cmake_llvm_bundle is not None
      or package_cmake_llvm is not None
  ):
    llvm_ar_version = get_llvm_ar_version(toolchain["llvm_ar"])

  if cmake_llvm_root is not None:
    assert llvm_ar_version is not None
    write_cmake_llvm_root(
        cmake_llvm_root,
        llvm_version=llvm_ar_version,
        toolchain=toolchain,
        clang_include_paths=clang_include_paths,
        lib_dir=bazel_outputs_dir,
        link_args=link_args,
        llvm_dev_date=llvm_dev_date,
    )

  if cmake_llvm_bundle is not None or package_cmake_llvm is not None:
    assert llvm_ar_version is not None
    builtin_headers_dir = llvm_bin_dir / "clang" / "staging" / "include"
    if cmake_llvm_bundle is not None:
      stage_ctx = contextlib.nullcontext(str(cmake_llvm_bundle))
    else:
      assert package_cmake_llvm is not None
      package_cmake_llvm.parent.mkdir(parents=True, exist_ok=True)
      stage_ctx = tempfile.TemporaryDirectory(
          dir=package_cmake_llvm.parent, prefix="crubit_llvm_stage_"
      )
    with stage_ctx as stage_dir_raw:
      stage_dir = Path(stage_dir_raw)
      stage_relocatable_cmake_llvm_root(
          stage_dir,
          llvm_version=llvm_ar_version,
          toolchain=toolchain,
          clang_include_paths=clang_include_paths,
          merged_archive=bazel_outputs_dir / "libclang_monolithic.a",
          llvm_dev_date=llvm_dev_date,
          builtin_headers_dir=builtin_headers_dir,
      )
      if package_cmake_llvm is not None:
        package_cmake_llvm_bundle(stage_dir, package_cmake_llvm)

  # 5. Environment variables
  env_vars = {
      "CLANG_INCLUDE_PATH": ",".join(str(p) for p in clang_include_paths),
      "CLANG_LIB_STATIC_PATH": str(bazel_outputs_dir),
      "CC": toolchain["clang"],
      "CXX": toolchain["clang_xx"],
      "CXXFLAGS": f"-stdlib=libc++ -DCRUBIT_LLVM_DEV_DATE={llvm_dev_date}",
  }

  hermetic_clang_dir = Path(toolchain["clang"]).parent
  rustflags = [
      f"-C linker={toolchain['clang']}",
      f"-C link-arg=-fuse-ld={hermetic_clang_dir / 'ld.lld'}",
      *(f"-C link-arg={arg}" for arg in link_args),
  ]

  env_vars["RUSTFLAGS"] = " ".join(rustflags)

  write_env_config(bazel_outputs_dir, env_vars)

  env_sh_rel = (bazel_outputs_dir / "bazel-env.sh").relative_to(REPO_ROOT)
  print(f"\nTo configure your environment, run:\nsource {env_sh_rel}")


if __name__ == "__main__":
  main()
