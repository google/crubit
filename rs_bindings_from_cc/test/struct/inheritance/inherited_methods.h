// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#ifndef THIRD_PARTY_CRUBIT_RS_BINDINGS_FROM_CC_TEST_STRUCT_INHERITANCE_INHERITED_METHODS_H_
#define THIRD_PARTY_CRUBIT_RS_BINDINGS_FROM_CC_TEST_STRUCT_INHERITANCE_INHERITED_METHODS_H_

#include "rs_bindings_from_cc/test/struct/inheritance/not_crubit_enabled.h"

struct Nonmovable {
  Nonmovable() = default;
  Nonmovable(Nonmovable&&) = delete;
  Nonmovable& operator=(Nonmovable&&) = delete;
};

struct Base {
  bool has_bindings() const { return true; }
  void no_bindings(Nonmovable) const {}

  // Methods using a type from a target without Crubit don't get bindings on
  // `Base` (no thunk is generated), so they must not be forwarded from
  // `Derived` either (b/565343531).
  void takes_not_crubit_enabled(NotCrubitEnabled* p) {}
  NotCrubitEnabled* returns_not_crubit_enabled() { return nullptr; }
  // `Base::overloaded` gets no bindings because it is overloaded, even though
  // only one of the overloads could be bound on its own.
  void overloaded(int i) {}
  void overloaded(int i, NotCrubitEnabled* p) {}

  // Static member functions are inherited by `Derived`, but unlike instance
  // methods they have no implicit `this` parameter. Parameters naming the
  // enclosing class must therefore keep their declared type in the bindings
  // generated for `Derived`, rather than being rewritten to `Self`.
  static void static_no_params() {}
  static void static_ptr_param(Base* a) {}
  static void static_two_ptr_params(Base* a, Base* b) {}
  static void static_ref_param(const Base& a) {}
  static void static_value_param(Base a) {}
  static Base* static_ptr_return(Base* a) { return a; }

  // Hidden friends are not members, so `Derived` doesn't inherit them.
  friend int hidden_friend(const Base& a) { return 42; }

  int same_name_as_friend_of_derived() const { return 1; }
};

struct Derived : Base {
  // A hidden friend is not a member, so it doesn't hide the inherited method
  // with the same name.
  friend int same_name_as_friend_of_derived(const Derived& a) { return 2; }
};

// Base class methods hidden by a derived or intermediate class (b/600186948).
struct HiddenBase {
  static int Value() { return 1; }
  static int Unhidden() { return 10; }
};

struct HidingMiddle : public HiddenBase {
  static int Value() { return 2; }
};

// `HidingLeaf` inherits `HidingMiddle::Value`, which hides `HiddenBase::Value`.
struct HidingLeaf : public HidingMiddle {};

// `BlockedMiddle` is not `Copy` (protected destructor), so `BlockedLeaf`
// (which is `Copy`) cannot upcast to it; `HiddenBase::Value` must still stay
// hidden on `BlockedLeaf`.
struct BlockedMiddle : public HiddenBase {
  static int Value() { return 3; }

 protected:
  ~BlockedMiddle() = default;
};

struct BlockedLeaf : public BlockedMiddle {};

// Own methods of a template specialization without `CRUBIT_ALWAYS_INSTANTIATE`
// have no bindings, but still hide `HiddenBase::Value`.
template <typename T>
struct TemplateHidingMiddle : public HiddenBase {
  static int Value() { return 4; }
};

struct TemplateHidingLeaf : public TemplateHidingMiddle<int> {};

#endif  // THIRD_PARTY_CRUBIT_RS_BINDINGS_FROM_CC_TEST_STRUCT_INHERITANCE_INHERITED_METHODS_H_
