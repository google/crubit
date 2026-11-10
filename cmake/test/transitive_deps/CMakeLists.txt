# Part of the Crubit project, under the Apache License v2.0 with LLVM
# Exceptions. See /LICENSE for license information.
# SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

# Bindings for c -> b -> a, where the Rust crate names only `c_rs`. The crates
# and thunk libraries of `b_rs` and `a_rs` come along: constructing an `A`
# calls `a_rs`'s thunk. Editing a.h regenerates `c_rs`, whose bindings depend
# on A's layout.
cmake_minimum_required(VERSION 3.22)
project(transitive_deps LANGUAGES CXX)
include(${CRUBIT_SOURCE_DIR}/cmake/test/fixture_preamble.cmake)

add_library(a STATIC a/a.cc)
target_include_directories(a PUBLIC $<BUILD_INTERFACE:${CMAKE_CURRENT_SOURCE_DIR}/a>)
crubit_rust_bindings(a_rs CC_TARGET a HEADERS a/a.h)

add_library(b STATIC b/b.cc)
target_include_directories(b PUBLIC $<BUILD_INTERFACE:${CMAKE_CURRENT_SOURCE_DIR}/b>)
target_link_libraries(b PUBLIC a)
crubit_rust_bindings(b_rs CC_TARGET b HEADERS b/b.h)

add_library(c STATIC c/c.cc)
target_include_directories(c PUBLIC $<BUILD_INTERFACE:${CMAKE_CURRENT_SOURCE_DIR}/c>)
target_link_libraries(c PUBLIC b)
crubit_rust_bindings(c_rs CC_TARGET c HEADERS c/c.h)

corrosion_import_crate(MANIFEST_PATH rust_test/Cargo.toml)
crubit_link_rust_bindings(rust_test c_rs)

add_executable(main main.cc)
target_link_libraries(main PRIVATE rust_test)
add_test(NAME main COMMAND main)

add_test(NAME regenerate COMMAND ${CMAKE_COMMAND}
  -DBINARY_DIR=${CMAKE_BINARY_DIR}
  -DCRATE=c_rs
  -DHEADER=${CMAKE_CURRENT_SOURCE_DIR}/a/a.h
  -DGENERATOR=${CMAKE_GENERATOR}
  -P ${CRUBIT_SOURCE_DIR}/cmake/test/check_regenerate.cmake)
