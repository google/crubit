// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#include "rs_bindings_from_cc/test/bazel_unit_tests/static_thunk_linking/cpp_lib.h"

#include "support/rs_std/dyn_callable.h"

int AddOutOfLine(int a, int b) { return a + b; }

int MapIntCallback(rs::DynCallable<int(int) const> f, int x) { return f(x); }
