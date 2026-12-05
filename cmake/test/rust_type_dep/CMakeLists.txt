# Part of the Crubit project, under the Apache License v2.0 with LLVM
# Exceptions. See /LICENSE for license information.
# SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

# The generated code itself uses an extra Rust dependency: C++ types annotated as
# being types of that crate.
cmake_minimum_required(VERSION 3.22)
project(rust_type_dep LANGUAGES CXX)
include(${CRUBIT_SOURCE_DIR}/cmake/test/fixture_preamble.cmake)

add_library(money INTERFACE)
target_include_directories(money INTERFACE ${CMAKE_CURRENT_SOURCE_DIR})
target_link_libraries(money INTERFACE crubit_support)
crubit_rust_bindings(money_rs CC_TARGET money HEADERS money.h
  CARGO_DEPS "money_types = { path = \"${CMAKE_CURRENT_SOURCE_DIR}/money_types\" }")

corrosion_import_crate(MANIFEST_PATH rust_test/Cargo.toml)
crubit_link_rust_bindings(rust_test money_rs)

add_executable(main main.cc)
target_link_libraries(main PRIVATE rust_test)
add_test(NAME main COMMAND main)
