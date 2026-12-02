#!/bin/bash
# Part of the Crubit project, under the Apache License v2.0 with LLVM
# Exceptions. See /LICENSE for license information.
# SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

set -euo pipefail

if [ $# -ne 0 ]; then
  TESTS_TO_RUN=("$@")
else
  TESTS_TO_RUN=(//...)
fi

CRUBIT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
# The directory that the paths of the goldens and of the test logs are relative to.
WORKSPACE_DIR="${CRUBIT_DIR%/third_party/crubit}"

COMMON_FLAGS=(
  --test_tag_filters=crubit_golden_test,-manual
  --build_tag_filters=crubit_golden_test,-manual
  --config=crubit-unstable
  -k
)

if [ -t 1 ]; then
  COMMON_FLAGS+=(--color=yes)
fi

# Finds the tests whose goldens are out of date. These tests only read the
# workspace, so they can run remotely and reuse cached results. A failed test
# saves its new goldens as undeclared test outputs (see golden_test.sh).
CHECK_FLAGS=(
  --test_summary=terse
  --test_output=summary
)

# Makes the tests rewrite their goldens. These tests write to the workspace, so
# they must run locally, and their results must not be cached. This is only
# used for the tests that don't save their new goldens, because these flags
# make bazel discard its analysis cache.
WRITE_FLAGS=(
  --test_strategy=local
  --test_env=WRITE_GOLDENS=1
  --cache_test_results=no
  --test_summary=none
  --test_output=errors
)

TMP_DIR="$(mktemp -d)"
trap 'rm -rf "$TMP_DIR"' EXIT
STALE_TESTS="$TMP_DIR/stale_tests"
STALE_TEST_LOGS="$TMP_DIR/stale_test_logs"
SAVED_TESTS="$TMP_DIR/saved_tests"
UNSAVED_TESTS="$TMP_DIR/unsaved_tests"
NEW_GOLDENS="$TMP_DIR/new_goldens"
: > "$STALE_TESTS"
: > "$STALE_TEST_LOGS"
: > "$SAVED_TESTS"
mkdir "$NEW_GOLDENS"
# Test outputs older than this file are left over from an earlier run.
START_MARKER="$TMP_DIR/start"
touch "$START_MARKER"

# Filters out cascading "failed to build" output and redundant test summaries
# when targets fail to compile, leaving only the root compiler diagnostics.
#
# Also removes the summary lines of the failed tests, and writes the label of
# each of those tests to the file $1, and its label and the path of its
# test.log to the file $2.
filter_bazel_output() {
  awk -v failed_tests="$1" -v failed_test_logs="$2" '
    BEGIN {
      esc = sprintf("%c", 27)
      esc_pat = "(" esc "\\[[0-9;]*m)*"
    }
    /Target .* failed to build/ { next }
    /^[[:space:]]*due to action in / { next }
    /FAILED TO BUILD/ { next }
    /\(Skipping other failed to build tests\)/ { next }
    $0 ~ "^[[:space:]]*" esc_pat "FAILED:" esc_pat "[[:space:]]*$" { next }
    $0 ~ "^" esc_pat "//[^[:space:]]+[[:space:]].*FAILED" {
      label = $1
      gsub(esc "\\[[0-9;]*m", "", label)
      print label > failed_tests
      in_failed_test = 1
      next
    }
    # The paths of the logs of the failed test.
    in_failed_test && /^[[:space:]]+[^[:space:]]+[[:space:]]*$/ {
      log_path = $1
      gsub(esc "\\[[0-9;]*m", "", log_path)
      print label "\t" log_path > failed_test_logs
      next
    }
    { in_failed_test = 0 }
    /^[[:space:]]*$/ {
      if (blank) next
      blank = 1
      print
      fflush()
      next
    }
    {
      blank = 0
      print
      fflush()
    }
  '
}

# Copies the new goldens that a test saved to $NEW_GOLDENS, given the path $1
# of its test.log. Fails if the test didn't save any during this run.
collect_new_goldens() {
  local outputs
  outputs="$(dirname "$1")/test.outputs"
  if [ -f "$outputs/outputs.zip" ] && [ "$outputs/outputs.zip" -nt "$START_MARKER" ]; then
    unzip -q -o "$outputs/outputs.zip" 'crubit_goldens/*' -d "$NEW_GOLDENS" 2>/dev/null
  elif [ -d "$outputs/crubit_goldens" ] && [ "$outputs/crubit_goldens" -nt "$START_MARKER" ]; then
    cp -R "$outputs/crubit_goldens" "$NEW_GOLDENS/"
  else
    return 1
  fi
}

# bazel exits with 3 if everything built and some tests failed.
TESTS_FAILED_STATUS=3

CHECK_STATUS=0
bazel test "${COMMON_FLAGS[@]}" "${CHECK_FLAGS[@]}" "${TESTS_TO_RUN[@]}" 2>&1 \
  | filter_bazel_output "$STALE_TESTS" "$STALE_TEST_LOGS" || CHECK_STATUS="${PIPESTATUS[0]}"

while IFS=$'\t' read -r label log_path; do
  case "$log_path" in
    /*) ;;
    *) log_path="$WORKSPACE_DIR/$log_path" ;;
  esac
  if collect_new_goldens "$log_path"; then
    echo "$label" >> "$SAVED_TESTS"
  fi
done < "$STALE_TEST_LOGS"
comm -23 <(sort -u "$STALE_TESTS") <(sort -u "$SAVED_TESTS") > "$UNSAVED_TESTS"

if [ -d "$NEW_GOLDENS/crubit_goldens" ]; then
  (cd "$NEW_GOLDENS/crubit_goldens" && find . -type f) | while read -r golden; do
    golden="${golden#./}"
    mkdir -p "$(dirname "$WORKSPACE_DIR/$golden")"
    cat "$NEW_GOLDENS/crubit_goldens/$golden" > "$WORKSPACE_DIR/$golden"
    echo >&2 "Updated golden file: $golden"
  done
fi

WRITE_STATUS=0
if [ -s "$UNSAVED_TESTS" ]; then
  bazel test "${COMMON_FLAGS[@]}" "${WRITE_FLAGS[@]}" \
    --target_pattern_file="$UNSAVED_TESTS" 2>&1 \
    | filter_bazel_output /dev/null /dev/null || WRITE_STATUS="${PIPESTATUS[0]}"
elif [ "$CHECK_STATUS" -eq "$TESTS_FAILED_STATUS" ] && [ ! -s "$STALE_TESTS" ]; then
  # Tests failed, but none were found in the output: rerun all of them.
  bazel test "${COMMON_FLAGS[@]}" "${WRITE_FLAGS[@]}" "${TESTS_TO_RUN[@]}" 2>&1 \
    | filter_bazel_output /dev/null /dev/null || WRITE_STATUS="${PIPESTATUS[0]}"
fi

if [ "$WRITE_STATUS" -ne 0 ]; then
  exit "$WRITE_STATUS"
fi
if [ "$CHECK_STATUS" -ne 0 ] && [ "$CHECK_STATUS" -ne "$TESTS_FAILED_STATUS" ]; then
  exit "$CHECK_STATUS"
fi

# Helper function to remove files in src_dir that are byte-for-byte identical to files in base_dir.
prune_matching_files() {
  local src_dir="$1"
  local base_dir="$2"
  [ -d "$src_dir" ] && [ -d "$base_dir" ] || return 0

  for f in "$src_dir"/*; do
    [ -f "$f" ] || continue
    local fname
    fname="${f##*/}"
    if [ -f "$base_dir/$fname" ] && cmp -s "$f" "$base_dir/$fname"; then
      rm -f "$f"
    fi
  done
  rmdir "$src_dir" 2>/dev/null || true
}

# Removes the per-arch goldens in src_dir that the test doesn't need.
#
# golden_test.bzl reads a golden from these directories: src_dir, then
# tier_dir, then host_dir. So a file in src_dir is redundant if it is identical
# to the files in the other directories.
prune_against_fallback() {
  local src_dir="$1"
  local tier_dir="$2"
  local host_dir="$3"
  [ -d "$src_dir" ] || return 0

  for f in "$src_dir"/*; do
    [ -f "$f" ] || continue
    local fname fallback
    fname="${f##*/}"
    if [ -f "$tier_dir/$fname" ]; then
      fallback="$tier_dir/$fname"
    else
      fallback="$host_dir/$fname"
    fi
    if [ -f "$fallback" ] && cmp -s "$f" "$fallback"; then
      rm -f "$f"
    fi
  done
  rmdir "$src_dir" 2>/dev/null || true
}

# Moves per-arch goldens in src_dir into tier_dir when the tier already exists
# or peer_dir also has a non-host override for the same file. Files that only
# differ on src_dir (while peer_dir matches host) stay in src_dir so promoting
# them does not shadow the host golden for peer_dir.
promote_shared_to_tier() {
  local src_dir="$1"
  local peer_dir="$2"
  local tier_dir="$3"
  local host_dir="$4"
  [[ -d "${src_dir}" ]] || return 0

  local f fname peer_differs_from_host
  for f in "${src_dir}"/*; do
    [[ -f "${f}" ]] || continue
    fname="$(basename "${f}")"
    peer_differs_from_host=0
    if [[ -f "${peer_dir}/${fname}" ]]; then
      if [[ ! -f "${host_dir}/${fname}" ]] || ! cmp -s "${peer_dir}/${fname}" "${host_dir}/${fname}"; then
        peer_differs_from_host=1
      fi
    fi
    if [[ -f "${tier_dir}/${fname}" || "${peer_differs_from_host}" -eq 1 ]]; then
      mkdir -p "${tier_dir}"
      mv -f "${f}" "${tier_dir}/"
    fi
  done
  rmdir "${src_dir}" 2>/dev/null || true
}

# Moves every golden in src_dir into tier_dir (overwriting) and removes src_dir.
promote_to_tier() {
  local src_dir="$1"
  local tier_dir="$2"
  [ -d "$src_dir" ] || return 0

  mkdir -p "$tier_dir"
  for f in "$src_dir"/*; do
    [ -f "$f" ] || continue
    mv -f "$f" "$tier_dir/"
  done
  rm -rf "$src_dir"
}

# Automatically consolidate multiplatform golden files into tiered shared directories
# (e.g. goldens/android_32/, goldens/android_64/) and prune redundant overrides.
consolidate_goldens() {
  find "$CRUBIT_DIR" -type d -name "goldens" | while read -r goldens_dir; do
    [ -d "$goldens_dir" ] || continue
    local pkg_dir
    pkg_dir="$(dirname "$goldens_dir")"

    local x86_32_dir="$goldens_dir/android_x86"
    local arm_32_dir="$goldens_dir/android_armeabi-v7a"
    local tier32_dir="$goldens_dir/android_32"

    local x86_64_dir="$goldens_dir/android_x86_64"
    local arm_64_dir="$goldens_dir/android_arm64-v8a"
    local tier64_dir="$goldens_dir/android_64"

    local ios_sim_arm64_dir="$goldens_dir/ios_sim_arm64"
    local ios_arm64_dir="$goldens_dir/ios_arm64"
    local ios_tier_dir="$goldens_dir/ios"

    # 64-bit Windows is LLP64 on both x86_64 and arm64.
    # 32-bit x86 Windows (ILP32) has its own windows_32 tier.
    # The directory names match the Windows arch names and
    # ABI tiers used by golden_test.bzl.
    local windows_x86_dir="$goldens_dir/windows_x86"
    local windows_tier32_dir="$goldens_dir/windows_32"

    local windows_x86_64_dir="$goldens_dir/windows_x86_64"
    local windows_arm64_dir="$goldens_dir/windows_arm64"
    local windows_tier64_dir="$goldens_dir/windows_64"
    # macOS golden tests are written directly to the shared tier by both archs given that arm64 and
    # x86_64 must produce identical bindings. So there are no per-architecture directories.
    local macos_tier_dir="$goldens_dir/macos"


    # Step 1: Promote x86 baselines to shared Android ABI tiers when shared
    promote_shared_to_tier "${x86_32_dir}" "${arm_32_dir}" "${tier32_dir}" "${pkg_dir}"
    promote_shared_to_tier "${x86_64_dir}" "${arm_64_dir}" "${tier64_dir}" "${pkg_dir}"

    # Step 1b: Promote ios_sim_arm64 / ios_arm64 -> ios (shared baseline)
    promote_to_tier "$ios_sim_arm64_dir" "$ios_tier_dir"
    promote_to_tier "$ios_arm64_dir" "$ios_tier_dir"

    # Step 1c: Promote windows_x86 -> windows_32 and windows_x86_64 -> windows_64
    promote_to_tier "$windows_x86_dir" "$windows_tier32_dir"
    promote_to_tier "$windows_x86_64_dir" "$windows_tier64_dir"

    # Step 2: Prune redundant files in shared Android ABI tiers against host
    # before pruning per-arch overrides so fallback resolution sees the final
    # tier contents.
    prune_matching_files "${tier32_dir}" "${pkg_dir}"
    prune_matching_files "${tier64_dir}" "${pkg_dir}"

    # Step 3: Prune redundant files in Android per-arch overrides against the
    # golden each arch would fall back to (shared tier if present, else host).
    prune_against_fallback "${arm_32_dir}" "${tier32_dir}" "${pkg_dir}"
    prune_against_fallback "${x86_32_dir}" "${tier32_dir}" "${pkg_dir}"
    prune_against_fallback "${arm_64_dir}" "${tier64_dir}" "${pkg_dir}"
    prune_against_fallback "${x86_64_dir}" "${tier64_dir}" "${pkg_dir}"

    # Step 3b: Prune redundant files in iOS overrides (against ios tier and host)
    for arch in ios_sim_arm64 ios_arm64; do
      prune_matching_files "$goldens_dir/$arch" "$ios_tier_dir"
      prune_matching_files "$goldens_dir/$arch" "$pkg_dir"
    done

    # Step 3c: Prune redundant files in the Windows arm64 override (against the
    # golden it would read otherwise: windows_64 if present, else host)
    prune_against_fallback "$windows_arm64_dir" "$windows_tier64_dir" "$pkg_dir"

    # Step 4b: Prune redundant files in ios and macos tiers (against host)
    prune_matching_files "$ios_tier_dir" "$pkg_dir"
    prune_matching_files "$macos_tier_dir" "$pkg_dir"

    # Step 4c: Prune redundant files in Windows tiers (against host)
    prune_matching_files "$windows_tier32_dir" "$pkg_dir"
    prune_matching_files "$windows_tier64_dir" "$pkg_dir"

    # Step 5: Remove empty goldens directory if everything fell back to host
    rmdir "$goldens_dir" 2>/dev/null || true
  done
}

consolidate_goldens

# Check that the goldens are now up to date. This only reruns the tests whose
# goldens changed.
if [ "$CHECK_STATUS" -eq "$TESTS_FAILED_STATUS" ]; then
  STILL_STALE_TESTS="$TMP_DIR/still_stale_tests"
  : > "$STILL_STALE_TESTS"
  if ! bazel test "${COMMON_FLAGS[@]}" "${CHECK_FLAGS[@]}" "${TESTS_TO_RUN[@]}" 2>&1 \
    | filter_bazel_output "$STILL_STALE_TESTS" /dev/null; then
    echo >&2 "ERROR: the golden tests still fail after updating the goldens:"
    cat >&2 "$STILL_STALE_TESTS"
    exit 1
  fi
fi
