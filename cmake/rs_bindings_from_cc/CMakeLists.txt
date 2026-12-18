# Part of the Crubit project, under the Apache License v2.0 with LLVM
# Exceptions. See /LICENSE for license information.
# SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

# Builds `rs_bindings_from_cc` (rust_api_from_cpp) with CMake and Cargo.
#
# CMake provides the C++ dependencies needed by Cargo:
#   * LLVM/Clang:
#     - Uses `CRUBIT_LLVM_ROOT` if specified
#     - Otherwise finds an installed LLVM with `find_package(LLVM)`
#     - Otherwise downloads an official LLVM release at configure time.
#
# Static libraries are then merged into the layout expected by `cargo/build`,
# and `cargo build` is executed.
#
# The tool is available as the imported executable `crubit::rs_bindings_from_cc`,
# e.g. for `$<TARGET_FILE:crubit::rs_bindings_from_cc>` in custom commands.
#
# Usage, from the root of the Crubit checkout:
# ```
# cmake -S cmake/rs_bindings_from_cc -B cmake_build -G Ninja
# cmake --build cmake_build
# ./cmake_build/bin/rs_bindings_from_cc --help
# ```
#
# The build also writes `crubit-cargo-env.sh`. Source it to run Cargo directly:
# ```
# source cmake_build/crubit-cargo-env.sh
# cargo build --release -p rs_bindings_from_cc
# ```

cmake_minimum_required(VERSION 3.22...3.31)

project(crubit_rs_bindings_from_cc LANGUAGES C CXX)

include(FetchContent)

get_filename_component(CRUBIT_SOURCE_ROOT "${CMAKE_CURRENT_LIST_DIR}/../.." ABSOLUTE)

set(CRUBIT_LLVM_ROOT "" CACHE PATH
  "Root of an LLVM/Clang install with headers, llvm-config, and static libraries (or libclang-cpp when CRUBIT_LINK_CLANG_CPP_DYLIB is ON). If empty, find_package(LLVM) is tried, then an official LLVM release is downloaded unless CRUBIT_ALLOW_DOWNLOAD is OFF.")
set(CRUBIT_LLVM_VERSION "23.1.3" CACHE STRING
  "LLVM version to look for with find_package, or to download.")
set(CRUBIT_LLVM_URL "" CACHE STRING
  "Override the URL of the LLVM release archive to download.")
set(CRUBIT_LLVM_URL_HASH "" CACHE STRING
  "Hash of the LLVM archive, as ALGO=value (e.g. SHA256=...). Known for the default LLVM releases.")
set(CRUBIT_LLVM_DEV_DATE "" CACHE STRING
  "Date (YYYYMMDD) of the LLVM commit, used for Crubit's LLVM compatibility checks. Detected for known LLVM releases.")
option(CRUBIT_ALLOW_DOWNLOAD
  "Allow downloading an official LLVM release when no local LLVM install is found." ON)
option(CRUBIT_LINK_CLANG_CPP_DYLIB
  "Link rs_bindings_from_cc dynamically against libclang-cpp instead of static Clang/LLVM archives. Callers using a non-system prefix must pass an rpath in CRUBIT_RUSTFLAGS (e.g. -C;link-arg=-Wl,-rpath,$ORIGIN/../lib64) or set LD_LIBRARY_PATH at runtime; split LLVM_LINK_LLVM_DYLIB=ON installs must also add -l;dylib=LLVM to CRUBIT_RUSTFLAGS." OFF)
option(CRUBIT_USE_LLVM_TOOLCHAIN
  "Use clang/lld/llvm-ar from the LLVM install when available (required for LTO bitcode releases)." ON)
set(CRUBIT_CARGO "cargo" CACHE STRING "Cargo executable.")
set(CRUBIT_RUSTC "" CACHE FILEPATH
  "Rustc executable passed to Cargo via RUSTC (empty uses Cargo's default).")
set(CRUBIT_CARGO_PROFILE "release" CACHE STRING "Cargo profile used to build rs_bindings_from_cc.")
set(CRUBIT_CARGO_FLAGS "" CACHE STRING
  "Extra semicolon-separated flags passed to `cargo build` (e.g. --offline;--config;/path/to/config.toml). Do not pass target-changing flags such as --target or build.target; the binary is copied from the host target directory.")
set(CRUBIT_RUST_LINKER "" CACHE FILEPATH
  "Explicit linker passed to rustc via `-C linker=...` (overrides toolchain auto-detection).")
set(CRUBIT_RUSTFLAGS "" CACHE STRING
  "Extra semicolon-separated rustc flags appended to CARGO_ENCODED_RUSTFLAGS.")
set(CRUBIT_CFLAGS "" CACHE STRING
  "Extra C compiler flags passed to Cargo build scripts via CFLAGS.")
set(CRUBIT_CXXFLAGS "" CACHE STRING
  "Extra C++ compiler flags passed to Cargo build scripts via CXXFLAGS.")
set(CRUBIT_CXXSTDLIB "" CACHE STRING
  "Explicit C++ standard library passed to the cc crate via CXXSTDLIB (empty uses the cc crate's default).")

if(NOT CMAKE_BUILD_TYPE AND NOT CMAKE_CONFIGURATION_TYPES)
  set(CMAKE_BUILD_TYPE Release)
endif()

include("${CMAKE_CURRENT_LIST_DIR}/hashes.cmake")
include("${CMAKE_CURRENT_LIST_DIR}/llvm.cmake")
include("${CMAKE_CURRENT_LIST_DIR}/cargo_inputs.cmake")
include("${CMAKE_CURRENT_LIST_DIR}/cargo_env.cmake")

# Directories in the build directory.
#   cargo_lib_dir: the static libraries that Cargo links, all in one
#     directory, mirroring `cargo/build/setup_bazel_env.py`.
#   cargo_target_dir: Cargo's own output.
set(cargo_lib_dir "${CMAKE_CURRENT_BINARY_DIR}/cargo_deps/lib")
set(cargo_target_dir "${CMAKE_CURRENT_BINARY_DIR}/cargo_target")

# ===== Step 1: LLVM and Clang =====
# Use CRUBIT_LLVM_ROOT or an installed LLVM, or else download a release (when
# downloading is allowed).

_crubit_find_llvm(llvm_root)
if(NOT llvm_root)
  if(NOT CRUBIT_ALLOW_DOWNLOAD OR FETCHCONTENT_FULLY_DISCONNECTED)
    message(FATAL_ERROR
      "No usable LLVM install found and downloading is disabled "
      "(CRUBIT_ALLOW_DOWNLOAD=${CRUBIT_ALLOW_DOWNLOAD}). Set CRUBIT_LLVM_ROOT.")
  endif()
  _crubit_download_llvm(llvm_root)
endif()
_crubit_describe_llvm("${llvm_root}")

# rs_bindings_from_cc should parse with the builtin headers of the Clang it's
# built from. _crubit_init_toolchain reads this as the default
# CRUBIT_CLANG_RESOURCE_DIR.
if(llvm_clang)
  execute_process(
    COMMAND "${llvm_clang}" -print-resource-dir
    OUTPUT_VARIABLE llvm_resource_dir
    OUTPUT_STRIP_TRAILING_WHITESPACE
    COMMAND_ERROR_IS_FATAL ANY)
else()
  string(REGEX MATCH "^[0-9]+" llvm_major "${llvm_version}")
  set(llvm_resource_dir "${llvm_lib_dir}/clang/${llvm_major}")
endif()
if(IS_DIRECTORY "${llvm_resource_dir}/include")
  set_property(GLOBAL PROPERTY _CRUBIT_LLVM_RESOURCE_DIR "${llvm_resource_dir}")
endif()

# ===== Step 2: Files for Cargo =====
# Either link against libclang-cpp dynamically or merge LLVM's and Clang's
# static libraries into one archive. Dynamic mode intentionally does not embed
# an absolute RPATH (so packaged binaries remain relocatable) and links only
# libclang-cpp (so builds that embed LLVM inside libclang-cpp do not pull in a
# second libLLVM); callers supply rpath flags and, for split
# LLVM_LINK_LLVM_DYLIB=ON installs, -l;dylib=LLVM via CRUBIT_RUSTFLAGS.

if(CRUBIT_LINK_CLANG_CPP_DYLIB)
  set(clang_cpp_dylib "")
  foreach(candidate IN ITEMS
    "${llvm_lib_dir}/libclang-cpp.so"
    "${llvm_lib_dir}/libclang-cpp.dylib")
    if(EXISTS "${candidate}")
      set(clang_cpp_dylib "${candidate}")
      break()
    endif()
  endforeach()
  if(NOT clang_cpp_dylib)
    message(FATAL_ERROR
      "CRUBIT_LINK_CLANG_CPP_DYLIB=ON requires libclang-cpp.so or "
      "libclang-cpp.dylib in ${llvm_lib_dir}.")
  endif()
  set(clang_lib_dylib_path "${llvm_lib_dir}")
  set(cargo_depends "${clang_cpp_dylib}")
else()
  file(MAKE_DIRECTORY "${cargo_lib_dir}")
  _crubit_merge_archives(libclang_monolithic.a
    INPUT_DIR "${llvm_lib_dir}" DEPENDS ${llvm_libraries})
  set(clang_lib_dylib_path "")
  set(cargo_depends "${cargo_lib_dir}/libclang_monolithic.a")
endif()

# ===== Step 3: Cargo's environment =====
# Also write it to crubit-cargo-env.sh, for running Cargo by hand.

_crubit_cargo_env(cargo_env)
_crubit_write_env_script("${CMAKE_CURRENT_BINARY_DIR}/crubit-cargo-env.sh" ${cargo_env})

# ===== Step 4: Build rs_bindings_from_cc with Cargo =====

if(CRUBIT_CARGO_PROFILE STREQUAL "dev")
  set(cargo_profile_dir "debug")
else()
  set(cargo_profile_dir "${CRUBIT_CARGO_PROFILE}")
endif()
set(cargo_cmd "${CRUBIT_CARGO}" build --profile "${CRUBIT_CARGO_PROFILE}" -p rs_bindings_from_cc)
if(CRUBIT_CARGO_FLAGS)
  list(APPEND cargo_cmd ${CRUBIT_CARGO_FLAGS})
endif()
set(cargo_binary
  "${cargo_target_dir}/${cargo_profile_dir}/rs_bindings_from_cc${CMAKE_EXECUTABLE_SUFFIX}")
set(binary "${CMAKE_CURRENT_BINARY_DIR}/bin/rs_bindings_from_cc${CMAKE_EXECUTABLE_SUFFIX}")

add_custom_target(rs_bindings_from_cc ALL
  COMMAND "${CMAKE_COMMAND}" -E env ${cargo_env} ${cargo_cmd}
  COMMAND "${CMAKE_COMMAND}" -E copy_if_different "${cargo_binary}" "${binary}"
  WORKING_DIRECTORY "${CRUBIT_SOURCE_ROOT}"
  DEPENDS
    ${cargo_depends}
  BYPRODUCTS "${binary}"
  COMMENT "Building rs_bindings_from_cc with Cargo"
  USES_TERMINAL
  VERBATIM
)

# The tool as an executable target. Targets that use it, e.g. in custom
# commands via `$<TARGET_FILE:crubit::rs_bindings_from_cc>` build it first.
add_executable(crubit_rs_bindings_from_cc IMPORTED GLOBAL)
set_target_properties(crubit_rs_bindings_from_cc PROPERTIES IMPORTED_LOCATION "${binary}")
add_dependencies(crubit_rs_bindings_from_cc rs_bindings_from_cc)
add_executable(crubit::rs_bindings_from_cc ALIAS crubit_rs_bindings_from_cc)

install(IMPORTED_RUNTIME_ARTIFACTS crubit_rs_bindings_from_cc)
