// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#include "rs_bindings_from_cc/test/assume_lifetimes/crefs.h"

int& id_cmut(int& x) { return x; }
const int& id_cref(const int& x) { return x; }

RefOperator& RefOperator::operator+(int) const {
  return const_cast<RefOperator&>(*this);
}

const int& RefOperator::operator-(int) const { return value; }
