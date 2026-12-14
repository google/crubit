// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#include "cc_bindings_from_rs/test/arrays/layout_compat_tuple_arrays.h"

#include <array>
#include <cstddef>
#include <cstdint>
#include <new>
#include <utility>

#include "gtest/gtest.h"
#include "support/internal/slot.h"
#include "support/movable.h"

namespace {

namespace lct = ::layout_compat_tuple_arrays;

using HasDropArray = std::array<lct::HasDrop, 2>;
using NestedHasDropArray = std::array<HasDropArray, 2>;

// Wraps the (non-C++-movable) value returned by `make` in an `rs::Movable`,
// which is how by-value parameters of such types are passed.
template <typename T, typename F>
rs::Movable<T> MakeMovable(F make) {
  crubit::Slot<T> slot;
  new (slot.Get()) T(make());
  return rs::Movable<T>::TakeFromSlot(std::move(slot));
}

TEST(LayoutCompatTupleArraysTest, TupleInOut) {
  using T = rs::Tuple<lct::HasDrop, int32_t>;
  size_t initial_drop_count = lct::has_drop_drop_count();
  {
    auto out = lct::tuple_id(MakeMovable<T>([] { return lct::make_tuple(1); }));
    EXPECT_EQ(out.get<0>().x, 1);
    EXPECT_EQ(out.get<1>(), 1);
    EXPECT_EQ(lct::has_drop_drop_count(), initial_drop_count);
  }
  EXPECT_EQ(lct::has_drop_drop_count() - initial_drop_count, 1);
}

TEST(LayoutCompatTupleArraysTest, TupleOfArraysInOut) {
  using T = rs::Tuple<HasDropArray, NestedHasDropArray>;
  size_t initial_drop_count = lct::has_drop_drop_count();
  {
    auto out = lct::tuple_of_arrays_id(
        MakeMovable<T>([] { return lct::make_tuple_of_arrays(1); }));
    EXPECT_EQ(out.get<0>()[0].x, 1);
    EXPECT_EQ(out.get<0>()[1].x, 2);
    EXPECT_EQ(out.get<1>()[0][0].x, 3);
    EXPECT_EQ(out.get<1>()[1][1].x, 6);
    EXPECT_EQ(lct::has_drop_drop_count(), initial_drop_count);
  }
  EXPECT_EQ(lct::has_drop_drop_count() - initial_drop_count, 6);
}

TEST(LayoutCompatTupleArraysTest, ArrayOfTuplesInOut) {
  using T = std::array<rs::Tuple<lct::HasDrop, int32_t>, 2>;
  size_t initial_drop_count = lct::has_drop_drop_count();
  {
    auto out = lct::array_of_tuples_id(
        MakeMovable<T>([] { return lct::make_array_of_tuples(1); }));
    EXPECT_EQ(out[0].get<0>().x, 1);
    EXPECT_EQ(out[1].get<0>().x, 2);
    EXPECT_EQ(out[1].get<1>(), 2);
    EXPECT_EQ(lct::has_drop_drop_count(), initial_drop_count);
  }
  EXPECT_EQ(lct::has_drop_drop_count() - initial_drop_count, 2);
}

TEST(LayoutCompatTupleArraysTest, NestedTupleInOut) {
  using T = rs::Tuple<rs::Tuple<lct::HasDrop, HasDropArray>, int32_t>;
  size_t initial_drop_count = lct::has_drop_drop_count();
  {
    auto out = lct::nested_tuple_id(
        MakeMovable<T>([] { return lct::make_nested_tuple(1); }));
    EXPECT_EQ(out.get<0>().get<0>().x, 1);
    EXPECT_EQ(out.get<0>().get<1>()[0].x, 2);
    EXPECT_EQ(out.get<0>().get<1>()[1].x, 3);
    EXPECT_EQ(out.get<1>(), 1);
    EXPECT_EQ(lct::has_drop_drop_count(), initial_drop_count);
  }
  EXPECT_EQ(lct::has_drop_drop_count() - initial_drop_count, 3);
}

}  // namespace
