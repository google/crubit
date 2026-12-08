// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#include "cc_bindings_from_rs/test/bridging/pair/pair.h"

#include <cstdint>
#include <memory>
#include <type_traits>
#include <utility>

#include "gtest/gtest.h"

namespace {

static_assert(std::is_same_v<decltype(pair::return_pair(1, 2)),
                             std::pair<int32_t, int32_t>>);
static_assert(std::is_same_v<
              decltype(pair::roundtrip_pair(std::pair<int32_t, int32_t>{1, 2})),
              std::pair<int32_t, int32_t>>);

TEST(PairBridging, ReturnAndStructuredBindings) {
  auto p = pair::return_pair(3, 4);
  EXPECT_EQ(p.first, 3);
  EXPECT_EQ(p.second, 4);

  auto [a, b] = pair::return_pair(10, 20);
  EXPECT_EQ(a, 10);
  EXPECT_EQ(b, 20);
}

TEST(PairBridging, TakeByValueAndRoundtrip) {
  std::pair<int32_t, int32_t> input{7, 8};
  EXPECT_EQ(pair::take_pair_by_value(input), 15);

  auto swapped = pair::roundtrip_pair(input);
  EXPECT_EQ(swapped.first, 8);
  EXPECT_EQ(swapped.second, 7);
}

TEST(PairBridging, TakeByRef) {
  std::pair<int32_t, int32_t> input{11, 12};
  EXPECT_EQ(pair::sum_pair_by_ref(input), 23);
}

TEST(PairBridging, SharedPtrElementDestroyedOnce) {
  auto ptr = std::make_shared<int32_t>(42);
  EXPECT_EQ(ptr.use_count(), 1);

  {
    auto [p_ptr, n] = pair::return_pair_shared_ptr(ptr, 7);
    static_assert(std::is_same_v<decltype(p_ptr), std::shared_ptr<int32_t>>);
    EXPECT_EQ(ptr.use_count(), 2);
    EXPECT_EQ(*p_ptr, 42);
    EXPECT_EQ(n, 7);
  }
  EXPECT_EQ(ptr.use_count(), 1);

  std::pair<std::shared_ptr<int32_t>, int32_t> to_consume{ptr, 9};
  EXPECT_EQ(ptr.use_count(), 2);
  EXPECT_EQ(pair::consume_pair_shared_ptr(std::move(to_consume)), 9);
  EXPECT_EQ(ptr.use_count(), 1);
}

}  // namespace
