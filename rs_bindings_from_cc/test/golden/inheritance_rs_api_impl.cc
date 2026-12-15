// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

// Automatically @generated Rust bindings for the following C++ target:
// //rs_bindings_from_cc/test/golden:inheritance_cc

#include "support/internal/cxx20_backports.h"
#include "support/internal/offsetof.h"
#include "support/internal/sizeof.h"

#include <cstddef>
#include <memory>

// Public headers of the C++ library being wrapped.
#include "rs_bindings_from_cc/test/golden/inheritance.h"

#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Wthread-safety-analysis"
#pragma clang diagnostic ignored "-Wdeprecated-declarations"

static_assert(sizeof(class Base0) == 1);
static_assert(alignof(class Base0) == 1);

extern "C" void __rust_thunk___ZN5Base0C1Ev(class Base0* __this) {
  crubit::construct_at(__this);
}

static_assert(CRUBIT_SIZEOF(class Base1) == 16);
static_assert(alignof(class Base1) == 8);

extern "C" void __rust_thunk___ZN5Base1C1Ev(class Base1* __this) {
  crubit::construct_at(__this);
}

static_assert(CRUBIT_SIZEOF(class Base2) == 2);
static_assert(alignof(class Base2) == 2);

extern "C" void __rust_thunk___ZN5Base2C1Ev(class Base2* __this) {
  crubit::construct_at(__this);
}

static_assert(CRUBIT_SIZEOF(struct Derived) == 16);
static_assert(alignof(struct Derived) == 8);
static_assert(CRUBIT_OFFSET_OF(derived_1, struct Derived) == 12);

extern "C" void __rust_thunk___ZN7DerivedC1Ev(struct Derived* __this) {
  crubit::construct_at(__this);
}

static_assert(CRUBIT_SIZEOF(class VirtualBase1) == 24);
static_assert(alignof(class VirtualBase1) == 8);

extern "C" void __rust_thunk___ZN12VirtualBase1C1Ev(
    class VirtualBase1* __this) {
  crubit::construct_at(__this);
}

extern "C" void __rust_thunk___ZN12VirtualBase1C1ERKS_(
    class VirtualBase1* __this, class VirtualBase1 const* __param_0) {
  crubit::construct_at(__this, *__param_0);
}

extern "C" void __rust_thunk___ZN12VirtualBase1C1EOS_(
    class VirtualBase1* __this, class VirtualBase1* __param_0) {
  crubit::construct_at(__this, std::move(*__param_0));
}

extern "C" class VirtualBase1* __rust_thunk___ZN12VirtualBase1aSERKS_(
    class VirtualBase1* __this, class VirtualBase1 const* __param_0) {
  return std::addressof(__this->operator=(*__param_0));
}

static_assert((class VirtualBase1 &
               (::VirtualBase1::*)(class VirtualBase1 const&)) &
              ::VirtualBase1::operator=);

extern "C" class VirtualBase1* __rust_thunk___ZN12VirtualBase1aSEOS_(
    class VirtualBase1* __this, class VirtualBase1* __param_0) {
  return std::addressof(__this->operator=(std::move(*__param_0)));
}

static_assert((class VirtualBase1 & (::VirtualBase1::*)(class VirtualBase1&&)) &
              ::VirtualBase1::operator=);

extern "C" const class Base1&
__crubit_dynamic_upcast__12VirtualBase1__to__5Base1___2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fgolden_3ainheritance_5fcc(
    const class VirtualBase1& from) {
  return from;
}

static_assert(CRUBIT_SIZEOF(class VirtualBase2) == 24);
static_assert(alignof(class VirtualBase2) == 8);

extern "C" void __rust_thunk___ZN12VirtualBase2C1Ev(
    class VirtualBase2* __this) {
  crubit::construct_at(__this);
}

extern "C" void __rust_thunk___ZN12VirtualBase2C1ERKS_(
    class VirtualBase2* __this, class VirtualBase2 const* __param_0) {
  crubit::construct_at(__this, *__param_0);
}

extern "C" void __rust_thunk___ZN12VirtualBase2C1EOS_(
    class VirtualBase2* __this, class VirtualBase2* __param_0) {
  crubit::construct_at(__this, std::move(*__param_0));
}

extern "C" class VirtualBase2* __rust_thunk___ZN12VirtualBase2aSERKS_(
    class VirtualBase2* __this, class VirtualBase2 const* __param_0) {
  return std::addressof(__this->operator=(*__param_0));
}

static_assert((class VirtualBase2 &
               (::VirtualBase2::*)(class VirtualBase2 const&)) &
              ::VirtualBase2::operator=);

extern "C" class VirtualBase2* __rust_thunk___ZN12VirtualBase2aSEOS_(
    class VirtualBase2* __this, class VirtualBase2* __param_0) {
  return std::addressof(__this->operator=(std::move(*__param_0)));
}

static_assert((class VirtualBase2 & (::VirtualBase2::*)(class VirtualBase2&&)) &
              ::VirtualBase2::operator=);

extern "C" const class Base1&
__crubit_dynamic_upcast__12VirtualBase2__to__5Base1___2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fgolden_3ainheritance_5fcc(
    const class VirtualBase2& from) {
  return from;
}

static_assert(CRUBIT_SIZEOF(class VirtualDerived) == 32);
static_assert(alignof(class VirtualDerived) == 8);

extern "C" void __rust_thunk___ZN14VirtualDerivedC1Ev(
    class VirtualDerived* __this) {
  crubit::construct_at(__this);
}

extern "C" void __rust_thunk___ZN14VirtualDerivedC1ERKS_(
    class VirtualDerived* __this, class VirtualDerived const* __param_0) {
  crubit::construct_at(__this, *__param_0);
}

extern "C" void __rust_thunk___ZN14VirtualDerivedC1EOS_(
    class VirtualDerived* __this, class VirtualDerived* __param_0) {
  crubit::construct_at(__this, std::move(*__param_0));
}

extern "C" class VirtualDerived* __rust_thunk___ZN14VirtualDerivedaSERKS_(
    class VirtualDerived* __this, class VirtualDerived const* __param_0) {
  return std::addressof(__this->operator=(*__param_0));
}

static_assert((class VirtualDerived &
               (::VirtualDerived::*)(class VirtualDerived const&)) &
              ::VirtualDerived::operator=);

extern "C" class VirtualDerived* __rust_thunk___ZN14VirtualDerivedaSEOS_(
    class VirtualDerived* __this, class VirtualDerived* __param_0) {
  return std::addressof(__this->operator=(std::move(*__param_0)));
}

static_assert((class VirtualDerived &
               (::VirtualDerived::*)(class VirtualDerived&&)) &
              ::VirtualDerived::operator=);

extern "C" const class VirtualBase1&
__crubit_dynamic_upcast__14VirtualDerived__to__12VirtualBase1___2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fgolden_3ainheritance_5fcc(
    const class VirtualDerived& from) {
  return from;
}

extern "C" const class Base1&
__crubit_dynamic_upcast__14VirtualDerived__to__5Base1___2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fgolden_3ainheritance_5fcc(
    const class VirtualDerived& from) {
  return from;
}

extern "C" const class VirtualBase2&
__crubit_dynamic_upcast__14VirtualDerived__to__12VirtualBase2___2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fgolden_3ainheritance_5fcc(
    const class VirtualDerived& from) {
  return from;
}

static_assert(CRUBIT_SIZEOF(struct VirtualDerivedWithField) == 32);
static_assert(alignof(struct VirtualDerivedWithField) == 8);
static_assert(CRUBIT_OFFSET_OF(derived_1, struct VirtualDerivedWithField) == 8);

extern "C" void __rust_thunk___ZN23VirtualDerivedWithFieldC1Ev(
    struct VirtualDerivedWithField* __this) {
  crubit::construct_at(__this);
}

extern "C" void __rust_thunk___ZN23VirtualDerivedWithFieldC1ERKS_(
    struct VirtualDerivedWithField* __this,
    struct VirtualDerivedWithField const* __param_0) {
  crubit::construct_at(__this, *__param_0);
}

extern "C" void __rust_thunk___ZN23VirtualDerivedWithFieldC1EOS_(
    struct VirtualDerivedWithField* __this,
    struct VirtualDerivedWithField* __param_0) {
  crubit::construct_at(__this, std::move(*__param_0));
}

extern "C" struct VirtualDerivedWithField*
__rust_thunk___ZN23VirtualDerivedWithFieldaSERKS_(
    struct VirtualDerivedWithField* __this,
    struct VirtualDerivedWithField const* __param_0) {
  return std::addressof(__this->operator=(*__param_0));
}

static_assert(
    (struct VirtualDerivedWithField &
     (::VirtualDerivedWithField::*)(struct VirtualDerivedWithField const&)) &
    ::VirtualDerivedWithField::operator=);

extern "C" struct VirtualDerivedWithField*
__rust_thunk___ZN23VirtualDerivedWithFieldaSEOS_(
    struct VirtualDerivedWithField* __this,
    struct VirtualDerivedWithField* __param_0) {
  return std::addressof(__this->operator=(std::move(*__param_0)));
}

static_assert(
    (struct VirtualDerivedWithField &
     (::VirtualDerivedWithField::*)(struct VirtualDerivedWithField&&)) &
    ::VirtualDerivedWithField::operator=);

extern "C" const class Base1&
__crubit_dynamic_upcast__23VirtualDerivedWithField__to__5Base1___2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fgolden_3ainheritance_5fcc(
    const struct VirtualDerivedWithField& from) {
  return from;
}

static_assert(CRUBIT_SIZEOF(class MyAbstractClass) == 8);
static_assert(alignof(class MyAbstractClass) == 8);

extern "C" class MyAbstractClass* __rust_thunk___ZN15MyAbstractClassaSERKS_(
    class MyAbstractClass* __this, class MyAbstractClass const* __param_0) {
  return std::addressof(__this->operator=(*__param_0));
}

static_assert((class MyAbstractClass &
               (::MyAbstractClass::*)(class MyAbstractClass const&)) &
              ::MyAbstractClass::operator=);

static_assert(sizeof(class MethodBase1) == 1);
static_assert(alignof(class MethodBase1) == 1);

extern "C" void __rust_thunk___ZN11MethodBase1C1Ev(class MethodBase1* __this) {
  crubit::construct_at(__this);
}

static_assert((void (::MethodBase1::*)()) & ::MethodBase1::Public);

static_assert((void (::MethodBase1::*)(class MethodBase1 const*)) &
              ::MethodBase1::Equals);

static_assert((void (::MethodBase1::*)()) & ::MethodBase1::Colliding1);

static_assert((void (::MethodBase1::*)()) & ::MethodBase1::Colliding2);

static_assert(sizeof(class MethodBase2) == 1);
static_assert(alignof(class MethodBase2) == 1);

extern "C" void __rust_thunk___ZN11MethodBase2C1Ev(class MethodBase2* __this) {
  crubit::construct_at(__this);
}

static_assert((void (::MethodBase2::*)()) & ::MethodBase2::Colliding1);

static_assert((void (::MethodBase2::*)()) & ::MethodBase2::Colliding2);

static_assert(sizeof(class MethodDerived) == 1);
static_assert(alignof(class MethodDerived) == 1);

extern "C" void __rust_thunk___ZN13MethodDerivedC1Ev(
    class MethodDerived* __this) {
  crubit::construct_at(__this);
}

#pragma clang diagnostic pop
