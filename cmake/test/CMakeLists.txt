# Part of the Crubit project, under the Apache License v2.0 with LLVM
# Exceptions. See /LICENSE for license information.
# SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

# Driver for the Crubit CMake module tests. Each fixture under this directory is
# a standalone CMake project, configured, built and tested with
# `ctest --build-and-test`.
#
#   cmake -S cmake/test -B build-cmake-test \
#     -DCRUBIT_RS_BINDINGS_FROM_CC=$PWD/bazel-bin/rs_bindings_from_cc/rs_bindings_from_cc \
#     -DCRUBIT_CLANG_RESOURCE_DIR=<resource dir of the LLVM it was built with>
#   ctest --test-dir build-cmake-test --output-on-failure

cmake_minimum_required(VERSION 3.22)
project(crubit_cmake_tests LANGUAGES NONE)
enable_testing()

get_filename_component(CRUBIT_SOURCE_DIR "${CMAKE_CURRENT_SOURCE_DIR}/../.." ABSOLUTE)

# Fetch Corrosion once and share its sources with every fixture.
include(FetchContent)
FetchContent_Declare(
  Corrosion
  GIT_REPOSITORY https://github.com/corrosion-rs/corrosion
  GIT_TAG v0.6.1
  GIT_SHALLOW TRUE
)
FetchContent_GetProperties(Corrosion)
if(NOT corrosion_POPULATED)
  FetchContent_Populate(Corrosion)
endif()

set(_crubit_fixture_options
  -DCRUBIT_SOURCE_DIR=${CRUBIT_SOURCE_DIR}
  -DFETCHCONTENT_SOURCE_DIR_CORROSION=${corrosion_SOURCE_DIR}
)
# Pass CRUBIT_RS_BINDINGS_FROM_CC through only if given: Crubit builds the tool
# from source when it is unset, but searches the PATH when it is empty.
if(DEFINED CRUBIT_RS_BINDINGS_FROM_CC)
  list(APPEND _crubit_fixture_options
    "-DCRUBIT_RS_BINDINGS_FROM_CC=${CRUBIT_RS_BINDINGS_FROM_CC}")
endif()
if(CRUBIT_CLANG_RESOURCE_DIR)
  list(APPEND _crubit_fixture_options
    "-DCRUBIT_CLANG_RESOURCE_DIR=${CRUBIT_CLANG_RESOURCE_DIR}")
endif()
foreach(var CMAKE_CXX_COMPILER CMAKE_CXX_FLAGS CMAKE_BUILD_TYPE)
  if(DEFINED ${var})
    list(APPEND _crubit_fixture_options "-D${var}=${${var}}")
  endif()
endforeach()

# crubit_add_fixture(<name> [FAIL_REGEX <regex>] [LINUX_ONLY] [SOURCE_DIR <dir>])
#
# Registers the fixture project in `<SOURCE_DIR>` (default: `./<name>`) as a
# test. With FAIL_REGEX, the test passes iff the output matches the regex
# (used for fixtures that must fail to configure).
function(crubit_add_fixture name)
  cmake_parse_arguments(PARSE_ARGV 1 ARG "LINUX_ONLY" "FAIL_REGEX;SOURCE_DIR" "")
  if(ARG_LINUX_ONLY AND NOT CMAKE_HOST_SYSTEM_NAME STREQUAL "Linux")
    return()
  endif()
  if(NOT ARG_SOURCE_DIR)
    set(ARG_SOURCE_DIR "${CMAKE_CURRENT_SOURCE_DIR}/${name}")
  endif()
  add_test(
    NAME ${name}
    COMMAND ${CMAKE_CTEST_COMMAND}
      --build-and-test "${ARG_SOURCE_DIR}" "${CMAKE_CURRENT_BINARY_DIR}/${name}"
      --build-generator "${CMAKE_GENERATOR}"
      --build-options ${_crubit_fixture_options}
      --test-command ${CMAKE_CTEST_COMMAND} --output-on-failure
  )
  if(ARG_FAIL_REGEX)
    set_tests_properties(${name} PROPERTIES PASS_REGULAR_EXPRESSION "${ARG_FAIL_REGEX}")
  endif()
endfunction()

crubit_add_fixture(configure_ok)
crubit_add_fixture(not_libcxx LINUX_ONLY FAIL_REGEX "Crubit requires libc\\+\\+")
crubit_add_fixture(clang_args)
crubit_add_fixture(std_only)
crubit_add_fixture(basic)
crubit_add_fixture(bound_deps)
crubit_add_fixture(unbound_dep)
crubit_add_fixture(cmake_cc_to_rust
  SOURCE_DIR ${CRUBIT_SOURCE_DIR}/examples/build_systems/cmake/cc_to_rust)
crubit_add_fixture(std_target)
crubit_add_fixture(std_target_and_arch)
crubit_add_fixture(std_mismatch FAIL_REGEX "Only the build reads:.*i386/_types\\.h.*Only rs_bindings_from_cc would read:.*arm/_types\\.h")
crubit_add_fixture(old_cxx_standard FAIL_REGEX "Crubit requires C\\+\\+20 or later")
crubit_add_fixture(rust_deps)
crubit_add_fixture(rust_type_dep)
crubit_add_fixture(cargo_dep_relative_path FAIL_REGEX "must[ \n]+be[ \n]+an[ \n]+absolute[ \n]+path")
crubit_add_fixture(cargo_dep_conflict FAIL_REGEX "already[ \n]+depends[ \n]+on[ \n]+a[ \n]+crate[ \n]+named[ \n]+ctor")
crubit_add_fixture(cargo_dep_invalid FAIL_REGEX "is[ \n]+not[ \n]+a[ \n]+Cargo[ \n]+dependency")
