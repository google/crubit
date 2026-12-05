# Part of the Crubit project, under the Apache License v2.0 with LLVM
# Exceptions. See /LICENSE for license information.
# SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

# Bindings are generated with the flags of the configuration being built:
# CMAKE_CXX_FLAGS_RELEASE defines NDEBUG, which changes the layout of `Layout`.
cmake_minimum_required(VERSION 3.22)
project(config_flags LANGUAGES CXX)
include(${CRUBIT_SOURCE_DIR}/cmake/test/fixture_preamble.cmake)

set(CMAKE_BUILD_TYPE Release)

add_library(layout STATIC layout.cc)
target_include_directories(layout PUBLIC $<BUILD_INTERFACE:${CMAKE_CURRENT_SOURCE_DIR}>)
crubit_rust_bindings(layout_rs CC_TARGET layout HEADERS layout.h)

corrosion_import_crate(MANIFEST_PATH rust_test/Cargo.toml)
crubit_link_rust_bindings(rust_test layout_rs)

add_executable(main main.cc)
target_link_libraries(main PRIVATE rust_test)
add_test(NAME main COMMAND main)
