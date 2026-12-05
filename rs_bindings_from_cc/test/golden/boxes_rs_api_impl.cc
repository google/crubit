// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

// Automatically @generated Rust bindings for the following C++ target:
// //rs_bindings_from_cc/test/golden:boxes_cc

#include "support/internal/cxx20_backports.h"
#include "support/internal/offsetof.h"
#include "support/internal/sizeof.h"
#include "support/internal/slot.h"

#include <cstddef>
#include <memory>

// Public headers of the C++ library being wrapped.
#include "rs_bindings_from_cc/test/golden/boxes.h"

#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Wthread-safety-analysis"
#pragma clang diagnostic ignored "-Wdeprecated-declarations"

extern "C" void __rust_thunk___ZN4test7MakeBoxEi(rs::Box<int>* __return,
                                                 int v) {
  new (__return) auto(test::MakeBox(v));
}

static_assert((rs::Box<int> (*)(int)) & ::test::MakeBox);

static_assert((int (*)(rs::Box<int> const&)) & ::test::ReadBox);

static_assert((void (*)(rs::Box<int>&)) & ::test::MutateBox);

extern "C" int __rust_thunk___ZN4test10ConsumeBoxEN2rs3BoxIiEE(
    rs::Box<int>* b) {
  return test::ConsumeBox(crubit::UnsafeTakeValue(b));
}

static_assert((int (*)(rs::Box<int>)) & ::test::ConsumeBox);

extern "C" void __rust_thunk___ZN4test12RoundtripBoxEN2rs3BoxIiEE(
    rs::Box<int>* __return, rs::Box<int>* b) {
  new (__return) auto(test::RoundtripBox(crubit::UnsafeTakeValue(b)));
}

static_assert((rs::Box<int> (*)(rs::Box<int>)) & ::test::RoundtripBox);

static_assert((int (*)(rs::Box<int> const*)) & ::test::ReadBoxPtr);

static_assert(CRUBIT_SIZEOF(struct test::Point) == 8);
static_assert(alignof(struct test::Point) == 4);
static_assert(CRUBIT_OFFSET_OF(x, struct test::Point) == 0);
static_assert(CRUBIT_OFFSET_OF(y, struct test::Point) == 4);

extern "C" void __rust_thunk___ZN4test5PointC1Ev(struct test::Point* __this) {
  crubit::construct_at(__this);
}

extern "C" void __rust_thunk___ZN4test14MakeBoxedPointEv(
    rs::Box<test::Point>* __return) {
  new (__return) auto(test::MakeBoxedPoint());
}

static_assert((rs::Box<test::Point> (*)()) & ::test::MakeBoxedPoint);

extern "C" int __rust_thunk___ZN4test6PointXEN2rs3BoxINS_5PointEEE(
    rs::Box<test::Point>* b) {
  return test::PointX(crubit::UnsafeTakeValue(b));
}

static_assert((int (*)(rs::Box<test::Point>)) & ::test::PointX);

static_assert(CRUBIT_SIZEOF(struct test::Holder) == 8);
static_assert(alignof(struct test::Holder) == 8);
static_assert(CRUBIT_OFFSET_OF(b, struct test::Holder) == 0);

extern "C" void __rust_thunk___ZN4test6HolderD1Ev(struct test::Holder* __this) {
  std::destroy_at(__this);
}

extern "C" void __rust_thunk___ZN4test10MakeHolderEi(
    struct test::Holder* __return, int v) {
  new (__return) auto(test::MakeHolder(v));
}

static_assert((struct test::Holder (*)(int)) & ::test::MakeHolder);

static_assert((int (*)(struct test::Holder const&)) & ::test::HolderValue);

static_assert((void (*)(struct test::Holder&, int)) & ::test::SetHolderValue);

static_assert(CRUBIT_SIZEOF(struct test::Outer) == 16);
static_assert(alignof(struct test::Outer) == 8);
static_assert(CRUBIT_OFFSET_OF(h, struct test::Outer) == 0);
static_assert(CRUBIT_OFFSET_OF(tag, struct test::Outer) == 8);

extern "C" void __rust_thunk___ZN4test9MakeOuterEi(struct test::Outer* __return,
                                                   int v) {
  new (__return) auto(test::MakeOuter(v));
}

static_assert((struct test::Outer (*)(int)) & ::test::MakeOuter);

static_assert(CRUBIT_SIZEOF(struct test::ArrayHolder) == 16);
static_assert(alignof(struct test::ArrayHolder) == 8);
static_assert(CRUBIT_OFFSET_OF(boxes, struct test::ArrayHolder) == 0);

extern "C" void __rust_thunk___ZN4test11ArrayHolderD1Ev(
    struct test::ArrayHolder* __this) {
  std::destroy_at(__this);
}

static_assert(CRUBIT_SIZEOF(struct test::NonTrivial) == 4);
static_assert(alignof(struct test::NonTrivial) == 4);
static_assert(CRUBIT_OFFSET_OF(val, struct test::NonTrivial) == 0);

extern "C" void __rust_thunk___ZN4test10NonTrivialC1Ei(
    struct test::NonTrivial* __this, int v) {
  crubit::construct_at(__this, v);
}

extern "C" void __rust_thunk___ZN4test10NonTrivialC1EOS0_(
    struct test::NonTrivial* __this, struct test::NonTrivial* other) {
  crubit::construct_at(__this, std::move(*other));
}

extern "C" struct test::NonTrivial* __rust_thunk___ZN4test10NonTrivialaSEOS0_(
    struct test::NonTrivial* __this, struct test::NonTrivial* other) {
  return std::addressof(__this->operator=(std::move(*other)));
}

static_assert((struct test::NonTrivial &
               (::test::NonTrivial::*)(struct test::NonTrivial&&)) &
              ::test::NonTrivial::operator=);

extern "C" void __rust_thunk___ZN4test10NonTrivialD1Ev(
    struct test::NonTrivial* __this) {
  std::destroy_at(__this);
}

static_assert(CRUBIT_SIZEOF(struct test::PinHolder) == 8);
static_assert(alignof(struct test::PinHolder) == 8);
static_assert(CRUBIT_OFFSET_OF(p, struct test::PinHolder) == 0);

extern "C" void __rust_thunk___ZN4test9PinHolderD1Ev(
    struct test::PinHolder* __this) {
  std::destroy_at(__this);
}

extern "C" void __rust_thunk___ZN4test20MakePinBoxNonTrivialEi(
    rs::PinBox<test::NonTrivial>* __return, int val) {
  new (__return) auto(test::MakePinBoxNonTrivial(val));
}

static_assert((rs::PinBox<test::NonTrivial> (*)(int)) &
              ::test::MakePinBoxNonTrivial);

extern "C" void
__rust_thunk___ZN4test21SharePinBoxNonTrivialERKN2rs6PinBoxINS_10NonTrivialEEE(
    rs::PinBox<test::NonTrivial>* __return,
    rs::PinBox<test::NonTrivial> const* b) {
  new (__return) auto(test::SharePinBoxNonTrivial(*b));
}

static_assert(
    (rs::PinBox<test::NonTrivial> (*)(rs::PinBox<test::NonTrivial> const&)) &
    ::test::SharePinBoxNonTrivial);

static_assert((long (*)(rs::PinBox<test::NonTrivial> const&)) &
              ::test::NonTrivialUseCount);

extern "C" void
__rust_thunk___ZN4test13ConsumePinBoxEN2rs6PinBoxINS_10NonTrivialEEE(
    rs::PinBox<test::NonTrivial>* b) {
  test::ConsumePinBox(crubit::UnsafeTakeValue(b));
}

static_assert((void (*)(rs::PinBox<test::NonTrivial>)) & ::test::ConsumePinBox);

static_assert((int (*)(rs::PinBox<test::NonTrivial> const&)) &
              ::test::ReadPinBoxNonTrivial);

extern "C" void __rust_thunk___ZN4test15MakePinBoxUnpinEv(
    rs::PinBox<int>* __return) {
  new (__return) auto(test::MakePinBoxUnpin());
}

static_assert((rs::PinBox<int> (*)()) & ::test::MakePinBoxUnpin);

extern "C" void __rust_thunk___ZN4test12MakeSliceBoxEm(
    rs::SliceBox<int>* __return, unsigned long n) {
  new (__return) auto(test::MakeSliceBox(n));
}

static_assert((rs::SliceBox<int> (*)(unsigned long)) & ::test::MakeSliceBox);

static_assert((int (*)(rs::SliceBox<int> const&)) & ::test::SumSliceBox);

extern "C" unsigned long
__rust_thunk___ZN4test15ConsumeSliceBoxEN2rs8SliceBoxIiEE(
    rs::SliceBox<int>* b) {
  return test::ConsumeSliceBox(crubit::UnsafeTakeValue(b));
}

static_assert((unsigned long (*)(rs::SliceBox<int>)) & ::test::ConsumeSliceBox);

extern "C" void __rust_thunk___ZN4test10MakeStrBoxEv(rs::StrBox* __return) {
  new (__return) auto(test::MakeStrBox());
}

static_assert((rs::StrBox (*)()) & ::test::MakeStrBox);

static_assert((unsigned long (*)(rs::StrBox const&)) & ::test::StrBoxLen);

extern "C" unsigned long __rust_thunk___ZN4test13ConsumeStrBoxEN2rs6StrBoxE(
    rs::StrBox* b) {
  return test::ConsumeStrBox(crubit::UnsafeTakeValue(b));
}

static_assert((unsigned long (*)(rs::StrBox)) & ::test::ConsumeStrBox);

#pragma clang diagnostic pop
