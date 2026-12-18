# Part of the Crubit project, under the Apache License v2.0 with LLVM
# Exceptions. See /LICENSE for license information.
# SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

# Functions that work out the environment variables Cargo builds
# rs_bindings_from_cc with. CMakeLists.txt calls them.
#
# _crubit_cargo_env() is the entry point. The functions before it each work out
# one part of the environment.

# _crubit_system_library_flags(<out_flags>)
#
# Sets <out_flags> to rustc flags that link the system libraries that LLVM
# needs.
#
# Reads: llvm_system_libs.
function(_crubit_system_library_flags out_flags)
  set(flags "")
  foreach(lib IN LISTS llvm_system_libs)
    # LLVM releases may name libraries by their absolute paths on the machine
    # that built the release. Where that path doesn't exist here, link the
    # library by name instead.
    if(IS_ABSOLUTE "${lib}" AND NOT EXISTS "${lib}")
      get_filename_component(name "${lib}" NAME_WE)
      string(REGEX REPLACE "^lib" "" name "${name}")
      set(lib "-l${name}")
    endif()
    list(APPEND flags "-C" "link-arg=${lib}")
  endforeach()
  set(${out_flags} "${flags}" PARENT_SCOPE)
endfunction()

# _crubit_cargo_toolchain(<out_env> <out_flags>)
#
# Picks the C compiler, archiver and linker that Cargo uses. Sets <out_env> to
# environment variables (CC, and maybe AR and SDKROOT), and <out_flags> to
# rustc flags that choose the linker.
#
# LLVM releases ship their static libraries as LTO bitcode, which only tools
# from the same LLVM version can read. So when CRUBIT_USE_LLVM_TOOLCHAIN is ON
# (and CRUBIT_RUST_LINKER is unset) and the LLVM install has clang and lld,
# Cargo uses them:
#   * lld, through clang, to link rs_bindings_from_cc.
#   * clang (CC) and llvm-ar (AR) for any C compilation and static archiving
#     performed by Cargo build scripts, matching the linker's LLVM toolchain.
# Otherwise, Cargo uses this project's C compiler, archiver, and optional
# CRUBIT_RUST_LINKER.
#
# Reads: llvm_clang, llvm_lld, llvm_ar, CRUBIT_USE_LLVM_TOOLCHAIN,
#   CRUBIT_RUST_LINKER, CMAKE_C_COMPILER, CMAKE_AR, CMAKE_SYSROOT_LINK,
#   CMAKE_SYSROOT.
function(_crubit_cargo_toolchain out_env out_flags)
  if(NOT (CRUBIT_USE_LLVM_TOOLCHAIN AND llvm_clang AND llvm_lld) OR CRUBIT_RUST_LINKER)
    set(env "CC=${CMAKE_C_COMPILER}")
    if(CMAKE_AR)
      list(APPEND env "AR=${CMAKE_AR}")
    endif()
    set(flags "")
    if(CRUBIT_RUST_LINKER)
      set(flags "-C" "linker=${CRUBIT_RUST_LINKER}")
    endif()
    set(${out_env} "${env}" PARENT_SCOPE)
    set(${out_flags} "${flags}" PARENT_SCOPE)
    return()
  endif()

  set(env "CC=${llvm_clang}" "AR=${llvm_ar}")
  set(flags "-C" "linker=${llvm_clang}" "-C" "link-arg=-fuse-ld=lld")
  if(CMAKE_SYSROOT_LINK)
    list(APPEND flags "-C" "link-arg=--sysroot=${CMAKE_SYSROOT_LINK}")
  elseif(CMAKE_SYSROOT)
    list(APPEND flags "-C" "link-arg=--sysroot=${CMAKE_SYSROOT}")
  endif()
  if(CMAKE_HOST_APPLE)
    # The LLVM release's clang doesn't find the macOS SDK on its own.
    execute_process(
      COMMAND xcrun --show-sdk-path
      OUTPUT_VARIABLE sdk_path
      OUTPUT_STRIP_TRAILING_WHITESPACE
      COMMAND_ERROR_IS_FATAL ANY
    )
    list(APPEND env "SDKROOT=${sdk_path}")
  endif()
  set(${out_env} "${env}" PARENT_SCOPE)
  set(${out_flags} "${flags}" PARENT_SCOPE)
endfunction()

# _crubit_encode_rustflags(<out> <flag>...)
#
# Sets <out> to the flags in the format of CARGO_ENCODED_RUSTFLAGS, which
# separates flags with the ASCII "unit separator" character instead of spaces,
# so that a flag can contain spaces.
function(_crubit_encode_rustflags out)
  string(ASCII 31 unit_separator)
  list(JOIN ARGN "${unit_separator}" encoded)
  set(${out} "${encoded}" PARENT_SCOPE)
endfunction()

# _crubit_cargo_lockfile(<out_path>)
#
# Copies the repository's `Cargo.lock` into the build directory, and sets
# `<out_path>` to the copy. `_crubit_cargo_env()` passes the copy to Cargo as
# `CARGO_RESOLVER_LOCKFILE_PATH`, which tells Cargo to read and write its
# lockfile there instead of next to `Cargo.toml`. (The copy must be named
# exactly `Cargo.lock`.)
#
# `Cargo.lock` serves both Cargo and Bazel. Bazel's Rust rules read it to pin
# the crates in the `crate.spec` entries of `MODULE.bazel`, so it also lists
# crates that are not used by any Cargo package. Cargo notices those unused
# entries and wants to delete them, so:
#   * `cargo build` would quietly rewrite the repository's `Cargo.lock`, leaving
#     a change in the checkout that would break Bazel if committed.
#   * `cargo build --locked` refuses to change the file, and fails.
# With the copy, Cargo starts from the same pinned versions and prunes the
# Bazel-only entries on the copy rather than the repository's file.
#
# The build depends on the repository's `Cargo.lock`, so editing it reruns CMake
# and copies it again. Once Cargo has pruned the copy, the two differ, so every
# rerun of CMake will repeatedly (but harmlessly) copy and prune it again.
#
# Reads: CRUBIT_SOURCE_ROOT.
function(_crubit_cargo_lockfile out_path)
  set(source "${CRUBIT_SOURCE_ROOT}/Cargo.lock")
  set(copy "${CMAKE_CURRENT_BINARY_DIR}/cargo_lock/Cargo.lock")
  file(MAKE_DIRECTORY "${CMAKE_CURRENT_BINARY_DIR}/cargo_lock")
  file(COPY_FILE "${source}" "${copy}" ONLY_IF_DIFFERENT)
  set_property(DIRECTORY APPEND PROPERTY CMAKE_CONFIGURE_DEPENDS "${source}")
  set(${out_path} "${copy}" PARENT_SCOPE)
endfunction()

# _crubit_cargo_env(<out_env>)
#
# Sets <out_env> to the environment variables that Cargo builds
# rs_bindings_from_cc with, as a list of NAME=value entries. The values may
# contain $<...> generator expressions.
#
# CLANG_INCLUDE_PATH and either CLANG_LIB_STATIC_PATH or CLANG_LIB_DYLIB_PATH
# tell cargo/build where the LLVM/Clang headers and libraries are (see
# cargo/build/paths.rs). Include paths are comma-separated lists.
#
# Reads: the variables set by _crubit_describe_llvm(),
#   clang_lib_dylib_path, cargo_lib_dir, cargo_target_dir, and CRUBIT_* /
#   CMAKE_* toolchain settings.
function(_crubit_cargo_env out_env)
  _crubit_system_library_flags(system_library_flags)
  _crubit_cargo_toolchain(toolchain_env toolchain_flags)
  set(all_rustflags ${toolchain_flags} ${CRUBIT_RUSTFLAGS} ${system_library_flags})
  _crubit_encode_rustflags(rustflags ${all_rustflags})
  _crubit_cargo_lockfile(lockfile)

  if(CMAKE_SYSROOT_COMPILE)
    set(sysroot "${CMAKE_SYSROOT_COMPILE}")
  else()
    set(sysroot "${CMAKE_SYSROOT}")
  endif()

  # Prepend CMAKE_SYSROOT and llvm_stdlib_flag before CRUBIT_CFLAGS /
  # CRUBIT_CXXFLAGS so explicit caller flags override them last-flag-wins.
  # Do not forward CMAKE_C_FLAGS / CMAKE_CXX_FLAGS: a parent project building
  # its own C++ against libc++ (-stdlib=libc++) may still build
  # rs_bindings_from_cc against a libstdc++ LLVM install.
  set(cflags "")
  if(sysroot)
    string(APPEND cflags "--sysroot=${sysroot} ")
  endif()
  if(CRUBIT_CFLAGS)
    string(APPEND cflags "${CRUBIT_CFLAGS}")
  endif()
  string(STRIP "${cflags}" cflags)

  set(cxxflags "")
  if(sysroot)
    string(APPEND cxxflags "--sysroot=${sysroot} ")
  endif()
  if(llvm_stdlib_flag)
    string(APPEND cxxflags "${llvm_stdlib_flag} ")
  endif()
  if(CRUBIT_CXXFLAGS)
    string(APPEND cxxflags "${CRUBIT_CXXFLAGS} ")
  endif()
  string(APPEND cxxflags "-DCRUBIT_LLVM_DEV_DATE=${llvm_dev_date}")
  string(STRIP "${cxxflags}" cxxflags)

  set(env
    ${toolchain_env}
    "CXX=${CMAKE_CXX_COMPILER}"
    "CXXFLAGS=${cxxflags}"
    "CARGO_ENCODED_RUSTFLAGS=${rustflags}"
    "CLANG_INCLUDE_PATH=${llvm_include_dir}"
    "CARGO_TARGET_DIR=${cargo_target_dir}"
    "CARGO_RESOLVER_LOCKFILE_PATH=${lockfile}"
  )
  if(clang_lib_dylib_path)
    list(APPEND env "CLANG_LIB_DYLIB_PATH=${clang_lib_dylib_path}")
  else()
    list(APPEND env "CLANG_LIB_STATIC_PATH=${cargo_lib_dir}")
  endif()
  if(cflags)
    list(APPEND env "CFLAGS=${cflags}")
  endif()
  if(NOT CRUBIT_CXXSTDLIB STREQUAL "")
    list(APPEND env "CXXSTDLIB=${CRUBIT_CXXSTDLIB}")
  endif()
  if(CRUBIT_RUSTC)
    list(APPEND env "RUSTC=${CRUBIT_RUSTC}")
  endif()
  set(${out_env} "${env}" PARENT_SCOPE)
endfunction()

# _crubit_write_env_script(<path> <NAME=value>...)
#
# Writes a shell script to <path> that exports the given environment
# variables. Sourcing it lets you run Cargo directly, with the same
# environment as the CMake build.
#
# The file is written when CMake generates the build files, which replaces any
# $<...> generator expressions in the values. It's only rewritten when its
# contents change.
function(_crubit_write_env_script path)
  set(script "# Generated by cmake/rs_bindings_from_cc.\n")
  foreach(entry IN LISTS ARGN)
    string(FIND "${entry}" "=" equals)
    string(SUBSTRING "${entry}" 0 ${equals} name)
    math(EXPR equals "${equals} + 1")
    string(SUBSTRING "${entry}" ${equals} -1 value)
    # Single-quote the value for the shell; a ' inside it becomes '\''.
    string(REPLACE "'" "'\\''" value "${value}")
    string(APPEND script "export ${name}='${value}'\n")
  endforeach()
  file(GENERATE OUTPUT "${path}" CONTENT "${script}")
endfunction()
