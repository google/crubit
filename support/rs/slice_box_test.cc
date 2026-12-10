// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

// Ensure `::std` is root-qualified inside `namespace rs` when `rs::std` exists.
namespace rs::std {}

#include "support/rs/slice_box.h"

#include <cstdint>
#include <memory>
#include <span>
#include <string>
#include <string_view>
#include <type_traits>
#include <utility>

#include "support/unsafe_relocate_tag.h"
#include "gtest/gtest.h"
#include "support/rs/slice_ref.h"

namespace rs {
namespace {

struct Tracked {
  ::std::shared_ptr<int> tracker;
  Tracked() = default;
  explicit Tracked(::std::shared_ptr<int> t) : tracker(::std::move(t)) {}
};

TEST(SliceBoxTest, StaticAsserts) {
  static_assert(sizeof(::rs::SliceBox<int>) == 2 * sizeof(void*));
  static_assert(!::std::is_copy_constructible_v<SliceBox<int>>);
  static_assert(!::std::is_move_constructible_v<SliceBox<int>>);
  static_assert(!::std::is_copy_assignable_v<SliceBox<int>>);
  static_assert(!::std::is_move_assignable_v<SliceBox<int>>);
  static_assert(
      ::std::is_constructible_v<SliceBox<int>, ::crubit::UnsafeRelocateTag,
                                SliceBox<int>&&>);
}

TEST(SliceBoxTest, Empty) {
  SliceBox<int> b;
  EXPECT_TRUE(b.empty());
  EXPECT_EQ(b.size(), 0);
  EXPECT_EQ(b.data(), nullptr);
}

TEST(SliceBoxTest, FromSpan) {
  int arr[] = {1, 2, 3};
  SliceBox<int> b{::std::span<const int>(arr)};
  EXPECT_FALSE(b.empty());
  EXPECT_EQ(b.size(), 3);
  EXPECT_EQ(b[0], 1);
  EXPECT_EQ(b[1], 2);
  EXPECT_EQ(b[2], 3);
}

TEST(SliceBoxTest, FromInitializerList) {
  SliceBox<int> b{1, 2, 3};
  EXPECT_EQ(b.size(), 3);
  EXPECT_EQ(b[0], 1);
  EXPECT_EQ(b[1], 2);
  EXPECT_EQ(b[2], 3);
}

TEST(SliceBoxTest, FromSizeAndValue) {
  SliceBox<int> b(3, 42);
  EXPECT_EQ(b.size(), 3);
  EXPECT_EQ(b[0], 42);
  EXPECT_EQ(b[1], 42);
  EXPECT_EQ(b[2], 42);
}

TEST(SliceBoxTest, Destructor) {
  auto tracker = ::std::make_shared<int>(42);
  EXPECT_EQ(tracker.use_count(), 1);
  {
    SliceBox<Tracked> b(3, Tracked(tracker));
    EXPECT_EQ(tracker.use_count(), 4);
  }
  EXPECT_EQ(tracker.use_count(), 1);
}

TEST(SliceBoxTest, Relocation) {
  auto tracker = ::std::make_shared<int>(42);
  {
    alignas(SliceBox<Tracked>) char buf[sizeof(SliceBox<Tracked>)];
    SliceBox<Tracked>* b1 = new (buf) SliceBox<Tracked>(3, Tracked(tracker));
    EXPECT_EQ(tracker.use_count(), 4);
    SliceBox<Tracked> b2(::crubit::UnsafeRelocateTag{}, ::std::move(*b1));
    EXPECT_EQ(tracker.use_count(), 4);
  }
  EXPECT_EQ(tracker.use_count(), 1);
}

TEST(SliceBoxTest, AsSlice) {
  SliceBox<int> b{1, 2, 3};
  SliceRef<int> ref = b.as_slice();
  EXPECT_EQ(ref.size(), 3);
  EXPECT_EQ(ref.data()[0], 1);

  SliceRef<const int> const_ref = b;
  EXPECT_EQ(const_ref.size(), 3);
  EXPECT_EQ(const_ref.data()[0], 1);
}

template <typename S>
concept HasToStringView = requires(const S& s) { s.to_string_view(); };

TEST(SliceBoxTest, ByteSliceBoxToStringView) {
  static_assert(
      ::std::is_convertible_v<const SliceBox<uint8_t>&, ::std::string_view>);
  static_assert(
      ::std::is_convertible_v<const SliceBox<char>&, ::std::string_view>);
  static_assert(HasToStringView<SliceBox<uint8_t>>);
  static_assert(HasToStringView<SliceBox<char>>);
  static_assert(
      !::std::is_convertible_v<const SliceBox<int>&, ::std::string_view>);
  static_assert(!HasToStringView<SliceBox<int>>);

  SliceBox<uint8_t> empty_u8;
  EXPECT_EQ(empty_u8.data(), nullptr);
  EXPECT_EQ(empty_u8.to_string_view(), "");
  EXPECT_EQ(empty_u8.to_string_view().data(), nullptr);
  EXPECT_EQ(::std::string_view(empty_u8).data(), nullptr);

  SliceBox<uint8_t> u8_box{'h', 'e', 'l', 'l', 'o'};
  ::std::string_view sv = u8_box;
  EXPECT_EQ(sv, "hello");
  EXPECT_EQ(u8_box.to_string_view(), "hello");
  EXPECT_EQ(::std::string(u8_box), "hello");

  SliceRef<const uint8_t> slice = u8_box;
  EXPECT_EQ(slice.to_string_view(), "hello");
  const SliceBox<uint8_t>& const_u8_box = u8_box;
  SliceRef<const uint8_t> const_slice = const_u8_box;
  EXPECT_EQ(const_slice.to_string_view(), "hello");
  ::std::span<const uint8_t> sp = u8_box;
  EXPECT_EQ(sp.size(), 5);
  EXPECT_TRUE(u8_box == ::std::string_view("hello"));
  EXPECT_TRUE(::std::string_view("hello") == u8_box);
  EXPECT_TRUE(u8_box == slice);
  EXPECT_TRUE(slice == u8_box);
  EXPECT_FALSE(u8_box != slice);
  EXPECT_FALSE(slice != u8_box);

  SliceBox<char> char_box{'w', 'o', 'r', 'l', 'd'};
  EXPECT_EQ(::std::string_view(char_box), "world");
  EXPECT_EQ(char_box.to_string_view(), "world");
  EXPECT_EQ(::std::string(char_box), "world");
}

}  // namespace
}  // namespace rs

namespace {

TEST(SliceBoxDeathTest, FromSizeAndValueTooLarge) {
  // `n * sizeof(T)` wraps around to 8.
  EXPECT_DEATH(::rs::SliceBox<uint64_t>(SIZE_MAX / sizeof(uint64_t) + 2, 0),
               "Check failed");
  // `n * sizeof(T)` does not wrap, but exceeds `PTRDIFF_MAX`.
  EXPECT_DEATH(::rs::SliceBox<uint8_t>(size_t{PTRDIFF_MAX} + 1, 0),
               "Check failed");
}

}  // namespace
