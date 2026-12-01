# Part of the Crubit project, under the Apache License v2.0 with LLVM
# Exceptions. See /LICENSE for license information.
# SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

# Handwritten Rust sources in a bindings crate, using extra Rust dependencies: a
# registry crate, a renamed path crate, and the bindings of a library that the
# C++ target does not depend on.
cmake_minimum_required(VERSION 3.22)
project(rust_deps LANGUAGES CXX)
include(${CRUBIT_SOURCE_DIR}/cmake/test/fixture_preamble.cmake)

add_library(other INTERFACE)
target_include_directories(other INTERFACE ${CMAKE_CURRENT_SOURCE_DIR}/other)

add_library(shapes INTERFACE)
target_include_directories(shapes INTERFACE ${CMAKE_CURRENT_SOURCE_DIR}/shapes)
# The bindings of a Cargo dependency may be declared later.
crubit_rust_bindings(shapes_rs CC_TARGET shapes HEADERS shapes/shapes.h
  RUST_SRCS
    shapes/shapes_ext.rs
    shapes/detail_ext.rs
  RUST_SRCS_MOD shapes::detail
  CARGO_DEPS
    "itoa = { version = \"1\", default-features = false, features = [] }"
    "renamed_helper = { package = \"helper\", path = \"${CMAKE_CURRENT_SOURCE_DIR}/helper\" }"
    "renamed_other = { package = \"other_rs\", version = \"0.0.0\" }"
    # Already a dependency of every bindings crate.
    "cc_std = \"0.0.0\"")
crubit_rust_bindings(other_rs CC_TARGET other HEADERS other/other.h
  RUST_SRCS other/other_ext.rs)

# other_rs is only an indirect dependency.
corrosion_import_crate(MANIFEST_PATH rust_test/Cargo.toml)
crubit_link_rust_bindings(rust_test shapes_rs)

add_executable(main main.cc)
target_link_libraries(main PRIVATE rust_test)
add_test(NAME main COMMAND main)
