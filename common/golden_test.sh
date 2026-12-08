#!/bin/bash
# Part of the Crubit project, under the Apache License v2.0 with LLVM
# Exceptions. See /LICENSE for license information.
# SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

# Usage: golden_test.sh [--no-license-header] [--platform DIR]
#            (GOLDEN_FILE GENERATED_FILE)...
#
# Checks that each golden file has the contents of the generated file, with
# the license header prepended unless --no-license-header is passed.

# Prints the contents that the golden file of the generated file $1 should have.
prepend_license() {
  if [[ -n "${NO_LICENSE_HEADER}" ]]; then
    cat "$1"
  else
    cat common/LICENSE_HEADER "$1"
  fi
}

# Prints the destination golden path for $1, redirecting into
# goldens/${PLATFORM_DIR}/ when PLATFORM_DIR is set.
resolve_write_target() {
  local target="$1"
  if [[ -z "${PLATFORM_DIR}" ]]; then
    echo "${target}"
    return
  fi
  local target_dir golden_filename
  target_dir="$(dirname "${target}")"
  golden_filename="$(basename "${target}")"
  if [[ "${target_dir}" == */goldens/* ]]; then
    echo "${target_dir%/goldens/*}/goldens/${PLATFORM_DIR}/${golden_filename}"
  else
    echo "${target_dir}/goldens/${PLATFORM_DIR}/${golden_filename}"
  fi
}

NO_LICENSE_HEADER=""
# Optional platform directory (e.g. android_arm64-v8a) for multi-platform tests.
PLATFORM_DIR=""
while [[ "$#" -gt 0 ]]; do
  case "$1" in
    --no-license-header)
      NO_LICENSE_HEADER=1
      shift 1
      ;;
    --platform)
      [[ "$#" -ge 2 ]] && PLATFORM_DIR="$2" && shift 2 || shift 1
      ;;
    *)
      break
      ;;
  esac
done

# Saves the golden file that WRITE_GOLDENS would have written as an undeclared
# test output, in crubit_goldens/<path of the golden in the workspace>.
# golden_update.sh copies these files into the workspace. This way it doesn't
# need to rerun the test locally to update the goldens.
save_new_golden() {
  [[ -n "${TEST_UNDECLARED_OUTPUTS_DIR}" ]] || return 0
  local write_target saved
  write_target="$(resolve_write_target "${READ_TARGET}")"
  saved="${TEST_UNDECLARED_OUTPUTS_DIR}/crubit_goldens/${write_target}"
  mkdir -p "$(dirname "${saved}")"
  prepend_license "${GEN_FILE}" > "${saved}"
}

STATUS=0
while (( $# > 0 )); do
  if (( $# < 2 )); then
    echo >&2 "INTERNAL ERROR: golden_test.sh requires pairs of (read_target, gen_file) arguments."
    exit 1
  fi
  READ_TARGET="$1"
  GEN_FILE="$2"
  shift 2

  if ! diff -u "${READ_TARGET}" <(prepend_license "${GEN_FILE}"); then
    if [[ -n "${WRITE_GOLDENS}" ]]; then
      # Resolve symlink to the real workspace file.
      TARGET_RESOLVED="$(readlink -e "${READ_TARGET}" 2>/dev/null || echo "${READ_TARGET}")"
      REAL_WRITE_TARGET="$(resolve_write_target "${TARGET_RESOLVED}")"
      mkdir -p "$(dirname "${REAL_WRITE_TARGET}")"
      prepend_license "${GEN_FILE}" > "${REAL_WRITE_TARGET}"
      echo >&2 "Updated golden file: ${REAL_WRITE_TARGET}"
    else
      STATUS=1
      save_new_golden
    fi
  fi
done

if [[ "${STATUS}" -ne 0 ]]; then
  echo >&2 "To regenerate the goldens, run common/golden_update.sh"
  exit 1
fi
