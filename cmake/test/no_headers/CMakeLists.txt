# Part of the Crubit project, under the Apache License v2.0 with LLVM
# Exceptions. See /LICENSE for license information.
# SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

# Without HEADERS or a `HEADERS` file set there is nothing to bind: configuring
# should fail.
cmake_minimum_required(VERSION 3.22)
project(no_headers LANGUAGES CXX)
include(${CRUBIT_SOURCE_DIR}/cmake/test/fixture_preamble.cmake)

add_library(nothing STATIC nothing.cc)
crubit_rust_bindings(nothing_rs CC_TARGET nothing)
