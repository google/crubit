# Part of the Crubit project, under the Apache License v2.0 with LLVM
# Exceptions. See /LICENSE for license information.
# SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

# Functions that prepare the files Cargo's build scripts (cargo/build) expect:
# merged static libraries. CMakeLists.txt calls them.

# _crubit_merge_archives(<name> INPUT_DIR <dir> DEPENDS <dep>...)
#
# Adds a build step that merges the Clang and LLVM static libraries in `<dir>`
# into the single library <cargo_lib_dir>/<name>, rerunning when any `<dep>`
# changes. Merging means that the order in which the libraries are linked
# doesn't matter (it does for linkers like GNU ld).
#
# Reads: cargo_lib_dir, llvm_ar.
function(_crubit_merge_archives name)
  cmake_parse_arguments(PARSE_ARGV 1 arg "" "INPUT_DIR" "DEPENDS")
  set(script "${CMAKE_CURRENT_FUNCTION_LIST_DIR}/merge_archives.cmake")
  set(output "${cargo_lib_dir}/${name}")

  add_custom_command(
    OUTPUT "${output}"
    COMMAND "${CMAKE_COMMAND}" -DLLVM_AR=${llvm_ar} -DINPUT_DIR=${arg_INPUT_DIR}
      -DOUTPUT=${output} -P "${script}"
    DEPENDS "${script}" ${arg_DEPENDS}
    COMMENT "Merging libraries into ${name}"
    VERBATIM
  )
endfunction()

