// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

// Automatically @generated Rust bindings for the following C++ target:
// //rs_bindings_from_cc/test/assume_lifetimes:crefs

#include "support/internal/cxx20_backports.h"
#include "support/internal/offsetof.h"
#include "support/internal/sizeof.h"

#include <cstddef>
#include <memory>

// Public headers of the C++ library being wrapped.
#include "rs_bindings_from_cc/test/assume_lifetimes/crefs.h"

#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Wthread-safety-analysis"
#pragma clang diagnostic ignored "-Wdeprecated-declarations"

static_assert((int& (*)(int&)) & ::id_cmut);

static_assert((int const& (*)(int const&)) & ::id_cref);

static_assert(CRUBIT_SIZEOF(struct RefOperator) == 4);
static_assert(alignof(struct RefOperator) == 4);
static_assert(CRUBIT_OFFSET_OF(value, struct RefOperator) == 0);

extern "C" void __rust_thunk___ZN11RefOperatorC1Ev(struct RefOperator* __this) {
  crubit::construct_at(__this);
}

static_assert((struct RefOperator & (::RefOperator::*)(int) const) &
              ::RefOperator::operator+);

static_assert((int const& (::RefOperator::*)(int) const) &
              ::RefOperator::operator-);

#pragma clang diagnostic pop
