// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#include "rs_bindings_from_cc/test/callables/calls_back_to_rust.h"

#include <optional>
#include <utility>

#include "absl/functional/any_invocable.h"
#include "support/rs_std/dyn_callable.h"

void invoke_once(rs::DynCallable<void() &&> f) { std::move(f)(); }

void invoke(rs::DynCallable<void()> f) { f(); }

void invoke_const(rs::DynCallable<void() const> f) { f(); }

int map_int(rs::DynCallable<int(int) const> f, int arg) { return f(arg); }

std::optional<int> map_optional_int(
    rs::DynCallable<std::optional<int>(std::optional<int>) const> f,
    std::optional<int> arg) {
  return f(arg);
}

ABICompatible map_abi_compatible(
    rs::DynCallable<ABICompatible(ABICompatible) const> f, ABICompatible arg) {
  return f(arg);
}

LayoutCompatible map_layout_compatible(
    rs::DynCallable<LayoutCompatible(LayoutCompatible) const> f,
    LayoutCompatible arg) {
  return f(arg);
}

rs::DynCallable<void() &&> bridge_to_and_from_cpp(
    rs::DynCallable<void() &&> f) {
  return f;
}

void invoke_as_absl_anyinvocable(rs::DynCallable<void()> f) {
  absl::AnyInvocable<void()> any_invocable = std::move(f);
  any_invocable();
}

void invoke_fn_ref(rs::FnRef<void()> f) { f(); }
void invoke_fn_ref_const(rs::FnRef<void() const> f) { f(); }
int map_int_fn_ref(rs::FnRef<int(int) const> f, int arg) { return f(arg); }
std::optional<int> map_optional_int_fn_ref(
    rs::FnRef<std::optional<int>(std::optional<int>) const> f,
    std::optional<int> arg) {
  return f(arg);
}
ABICompatible map_abi_compatible_fn_ref(
    rs::FnRef<ABICompatible(ABICompatible) const> f, ABICompatible arg) {
  return f(arg);
}
LayoutCompatible map_layout_compatible_fn_ref(
    rs::FnRef<LayoutCompatible(LayoutCompatible) const> f,
    LayoutCompatible arg) {
  return f(arg);
}
void HasFnRefMethod::invoke(rs::FnRef<void()> f) { f(); }

void self_move_assign_and_invoke(rs::DynCallable<void()> f) {
  rs::DynCallable<void()>& alias = f;
  f = std::move(alias);
  f();
}

void self_swap_and_invoke(rs::DynCallable<void()> f) {
  f.swap(f);
  f();
}

void move_assign_overwrite_and_invoke(rs::DynCallable<void()> a,
                                      rs::DynCallable<void()> b) {
  a = std::move(b);
  a();
}

void move_construct_and_invoke(rs::DynCallable<void()> f) {
  rs::DynCallable<void()> moved(std::move(f));
  moved();
}

rs::DynCallable<void() &&> invoke_once_then_move_and_return(
    rs::DynCallable<void() &&> f) {
  std::move(f)();
  rs::DynCallable<void() &&> moved(std::move(f));
  return moved;
}

bool invoke_once_then_is_empty(rs::DynCallable<void() &&> f) {
  std::move(f)();
  return !f && f == nullptr;
}

bool invoke_once_then_convert_to_any_invocable_is_empty(
    rs::DynCallable<void() &&> f) {
  std::move(f)();
  absl::AnyInvocable<void() &&> any_invocable = std::move(f);
  return !any_invocable;
}
