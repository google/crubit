// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#ifndef THIRD_PARTY_CRUBIT_RS_BINDINGS_FROM_CC_TEST_ASSUME_LIFETIMES_THREAD_SAFE_H_
#define THIRD_PARTY_CRUBIT_RS_BINDINGS_FROM_CC_TEST_ASSUME_LIFETIMES_THREAD_SAFE_H_

#include "support/annotations.h"
#include "support/lifetime_annotations.h"

class CRUBIT_THREAD_SAFE ThreadSafe final {
 public:
  explicit ThreadSafe(int value) : value_(value) {}
  ThreadSafe(const ThreadSafe&) = delete;
  ThreadSafe& operator=(const ThreadSafe&) = delete;

  int get() const { return value_; }
  int non_const_get() { return value_; }
  ThreadSafe& self_ref() { return *this; }
  const ThreadSafe& const_self_ref() const { return *this; }

 private:
  int value_;
};

class Holder final {
 public:
  explicit Holder(int value) : ts_(value) {}
  Holder(const Holder&) = delete;
  Holder& operator=(const Holder&) = delete;

  ThreadSafe& thread_safe() { return ts_; }
  const ThreadSafe& const_thread_safe() const { return ts_; }

 private:
  ThreadSafe ts_;
};

ThreadSafe& identity(ThreadSafe& s);
const ThreadSafe& const_identity(const ThreadSafe& s);
ThreadSafe& $static get_singleton();
const ThreadSafe& $static get_const_singleton();

#endif  // THIRD_PARTY_CRUBIT_RS_BINDINGS_FROM_CC_TEST_ASSUME_LIFETIMES_THREAD_SAFE_H_
