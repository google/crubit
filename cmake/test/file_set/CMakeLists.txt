# Part of the Crubit project, under the Apache License v2.0 with LLVM
# Exceptions. See /LICENSE for license information.
# SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

# Without HEADERS, crubit_rust_bindings() binds the target's `HEADERS` file set.
cmake_minimum_required(VERSION 3.23)
project(file_set LANGUAGES CXX)
include(${CRUBIT_SOURCE_DIR}/cmake/test/fixture_preamble.cmake)

add_library(fs STATIC fs.cc)
target_sources(fs PUBLIC FILE_SET HEADERS BASE_DIRS inc FILES inc/fs.h)
crubit_rust_bindings(fs_rs CC_TARGET fs)

corrosion_import_crate(MANIFEST_PATH rust_test/Cargo.toml)
crubit_link_rust_bindings(rust_test fs_rs)

add_executable(main main.cc)
target_link_libraries(main PRIVATE rust_test)
add_test(NAME main COMMAND main)
