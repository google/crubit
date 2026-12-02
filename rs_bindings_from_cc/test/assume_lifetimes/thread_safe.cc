// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#include "rs_bindings_from_cc/test/assume_lifetimes/thread_safe.h"

#include "support/lifetime_annotations.h"

ThreadSafe& identity(ThreadSafe& s) { return s; }

const ThreadSafe& const_identity(const ThreadSafe& s) { return s; }

ThreadSafe& $static get_singleton() {
  static ThreadSafe* singleton = new ThreadSafe(42);
  return *singleton;
}

const ThreadSafe& $static get_const_singleton() {
  static const ThreadSafe* singleton = new ThreadSafe(99);
  return *singleton;
}
