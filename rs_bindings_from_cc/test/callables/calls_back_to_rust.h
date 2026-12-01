// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#ifndef THIRD_PARTY_CRUBIT_RS_BINDINGS_FROM_CC_TEST_CALLABLES_CALLS_BACK_TO_RUST_H_
#define THIRD_PARTY_CRUBIT_RS_BINDINGS_FROM_CC_TEST_CALLABLES_CALLS_BACK_TO_RUST_H_

#include <optional>

#include "support/annotations.h"
#include "support/rs_std/dyn_callable.h"

void invoke_once(rs::DynCallable<void() &&> f);

void invoke(rs::DynCallable<void()> f);

void invoke_const(rs::DynCallable<void() const> f);

int map_int(rs::DynCallable<int(int) const> f, int arg);

std::optional<int> map_optional_int(
    rs::DynCallable<std::optional<int>(std::optional<int>) const> f,
    std::optional<int> arg);

struct ABICompatible {
  int x;
};

ABICompatible map_abi_compatible(
    rs::DynCallable<ABICompatible(ABICompatible) const> f, ABICompatible arg);

class LayoutCompatible {
 private:
  explicit LayoutCompatible(int x) : private_(x) {}

 public:
  static LayoutCompatible Create(int x) { return LayoutCompatible(x); }

  CRUBIT_UNSAFE_MARK_SAFE
  int get() const { return private_; }

 private:
  int private_;
};

LayoutCompatible map_layout_compatible(
    rs::DynCallable<LayoutCompatible(LayoutCompatible) const> f,
    LayoutCompatible arg);

rs::DynCallable<void() &&> bridge_to_and_from_cpp(rs::DynCallable<void() &&> f);

void invoke_as_absl_anyinvocable(rs::DynCallable<void()> f);

void self_move_assign_and_invoke(rs::DynCallable<void()> f);

void self_swap_and_invoke(rs::DynCallable<void()> f);

void move_assign_overwrite_and_invoke(rs::DynCallable<void()> a,
                                      rs::DynCallable<void()> b);

void move_construct_and_invoke(rs::DynCallable<void()> f);

rs::DynCallable<void() &&> invoke_once_then_move_and_return(
    rs::DynCallable<void() &&> f);

bool invoke_once_then_is_empty(rs::DynCallable<void() &&> f);

bool invoke_once_then_convert_to_any_invocable_is_empty(
    rs::DynCallable<void() &&> f);

#endif  // THIRD_PARTY_CRUBIT_RS_BINDINGS_FROM_CC_TEST_CALLABLES_CALLS_BACK_TO_RUST_H_
