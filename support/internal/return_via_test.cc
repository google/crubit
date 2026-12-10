// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#include <array>
#include <memory>
#include <new>
#include <type_traits>
#include <utility>
#include <vector>

#include "gmock/gmock.h"
#include "gtest/gtest.h"
#include "support/annotations_internal.h"
#include "support/internal/slot.h"
#include "support/movable.h"
#include "support/unsafe_relocate_tag.h"

namespace {

#if defined(__clang__) && __has_cpp_attribute(clang::noescape)
#define TEST_NOESCAPE [[clang::noescape]]
#else
#define TEST_NOESCAPE
#endif

using ::testing::ElementsAre;

struct CppMovableNonRelocatable {
  CppMovableNonRelocatable() = delete;
  CppMovableNonRelocatable(const CppMovableNonRelocatable&) = delete;
  CppMovableNonRelocatable& operator=(const CppMovableNonRelocatable&) = delete;

  explicit CppMovableNonRelocatable(int v, std::vector<int>* destroyed_values)
      : value(v), destroyed_values(destroyed_values) {}

  CppMovableNonRelocatable(CppMovableNonRelocatable&& other)
      : value(other.value), destroyed_values(other.destroyed_values) {
    other.value = -1;
  }

  CppMovableNonRelocatable& operator=(CppMovableNonRelocatable&&) = delete;

  ~CppMovableNonRelocatable() { destroyed_values->push_back(value); }

  int value;
  std::vector<int>* destroyed_values;
};

struct NonCppMovableRelocatable {
  int value;
  std::shared_ptr<int> tracker;

  explicit NonCppMovableRelocatable(int v, std::shared_ptr<int> t)
      : value(v), tracker(std::move(t)) {}
  NonCppMovableRelocatable(const NonCppMovableRelocatable&) = delete;
  NonCppMovableRelocatable& operator=(const NonCppMovableRelocatable&) = delete;
  NonCppMovableRelocatable(NonCppMovableRelocatable&&) = delete;
  NonCppMovableRelocatable& operator=(NonCppMovableRelocatable&&) = delete;

  NonCppMovableRelocatable(crubit::UnsafeRelocateTag,
                           NonCppMovableRelocatable&& other)
      : value(other.value), tracker(std::move(other.tracker)) {}
};

void WriteRelocatable(int value, std::shared_ptr<int> tracker,
                      NonCppMovableRelocatable* out) {
  new (out) NonCppMovableRelocatable(value, std::move(tracker));
}

struct NonCopyableInt {
  int value;
  explicit NonCopyableInt(int v) : value(v) {}
  NonCopyableInt(const NonCopyableInt&) = delete;
  NonCopyableInt& operator=(const NonCopyableInt&) = delete;
};

void WriteRelocatableWithRefs(int& mut_arg, const NonCopyableInt& const_arg,
                              std::unique_ptr<int> by_val_arg,
                              std::shared_ptr<int> tracker,
                              NonCppMovableRelocatable* out) {
  mut_arg += const_arg.value + *by_val_arg;
  new (out) NonCppMovableRelocatable(mut_arg, std::move(tracker));
}

void WriteRelocatableArray(int a, int b, std::shared_ptr<int> tracker,
                           void* out_void) {
  auto* out = static_cast<std::array<NonCppMovableRelocatable, 2>*>(out_void);
  new (&(*out)[0]) NonCppMovableRelocatable(a, tracker);
  new (&(*out)[1]) NonCppMovableRelocatable(b, std::move(tracker));
}

void WriteRelocatableNoexcept(int value, std::shared_ptr<int> tracker,
                              NonCppMovableRelocatable* out) noexcept {
  new (out) NonCppMovableRelocatable(value, std::move(tracker));
}

void WriteCppMovable(int value, std::vector<int>* destroyed_values,
                     CppMovableNonRelocatable* out) {
  new (out) CppMovableNonRelocatable(value, destroyed_values);
}

TEST(ReturnViaTest, RelocatableType) {
  static_assert(!std::is_move_constructible_v<NonCppMovableRelocatable>);
  auto tracker = std::make_shared<int>(0);
  {
    NonCppMovableRelocatable result =
        crubit::ReturnVia<NonCppMovableRelocatable>(&WriteRelocatable, 42,
                                                    tracker);
    EXPECT_EQ(result.value, 42);
    EXPECT_EQ(tracker.use_count(), 2);
  }
  EXPECT_EQ(tracker.use_count(), 1);
}

TEST(ReturnViaTest, CppMovableNonRelocatableType) {
  std::vector<int> destroyed_values;
  {
    CppMovableNonRelocatable result =
        crubit::ReturnVia<CppMovableNonRelocatable>(&WriteCppMovable, 7,
                                                    &destroyed_values);
    EXPECT_EQ(result.value, 7);
    // ReturnVia's temporary storage is moved-from and destroyed before
    // ReturnVia returns.
    EXPECT_THAT(destroyed_values, ElementsAre(-1));
  }
  EXPECT_THAT(destroyed_values, ElementsAre(-1, 7));
}

TEST(ReturnViaTest, ForwardsReferenceAndByValueArguments) {
  auto tracker = std::make_shared<int>(0);
  int mut_arg = 10;
  const NonCopyableInt const_arg(20);
  auto by_val_arg = std::make_unique<int>(5);
  {
    NonCppMovableRelocatable result =
        crubit::ReturnVia<NonCppMovableRelocatable>(
            &WriteRelocatableWithRefs, mut_arg, const_arg,
            std::move(by_val_arg), tracker);
    EXPECT_EQ(mut_arg, 35);
    EXPECT_EQ(result.value, 35);
    EXPECT_EQ(by_val_arg, nullptr);
    EXPECT_EQ(tracker.use_count(), 2);
  }
  EXPECT_EQ(tracker.use_count(), 1);
}

TEST(ReturnViaTest, RelocatableArray) {
  auto tracker = std::make_shared<int>(0);
  {
    std::array<NonCppMovableRelocatable, 2> result =
        crubit::ReturnVia<std::array<NonCppMovableRelocatable, 2>>(
            &WriteRelocatableArray, 3, 4, tracker);
    EXPECT_EQ(result[0].value, 3);
    EXPECT_EQ(result[1].value, 4);
    EXPECT_EQ(tracker.use_count(), 3);
  }
  EXPECT_EQ(tracker.use_count(), 1);
}

TEST(ReturnViaTest, DeducesReturnTypeFromThunk) {
  auto tracker = std::make_shared<int>(0);
  {
    NonCppMovableRelocatable result =
        crubit::ReturnVia(&WriteRelocatable, 11, tracker);
    EXPECT_EQ(result.value, 11);
    EXPECT_EQ(tracker.use_count(), 2);
  }
  {
    NonCppMovableRelocatable result =
        crubit::ReturnVia(&WriteRelocatableNoexcept, 22, tracker);
    EXPECT_EQ(result.value, 22);
    EXPECT_EQ(tracker.use_count(), 2);
  }
  EXPECT_EQ(tracker.use_count(), 1);
}

void WriteRelocatableNoescape(int value, std::shared_ptr<int> tracker,
                              TEST_NOESCAPE NonCppMovableRelocatable* out) {
  new (out) NonCppMovableRelocatable(value, std::move(tracker));
}

void WriteSingleArgNoescape(TEST_NOESCAPE NonCppMovableRelocatable* out) {
  new (out) NonCppMovableRelocatable(55, nullptr);
}

void WriteRelocatableNoescapeNoexcept(
    int value, std::shared_ptr<int> tracker,
    TEST_NOESCAPE NonCppMovableRelocatable* crubit_nonnull out) noexcept {
  new (out) NonCppMovableRelocatable(value, std::move(tracker));
}

void WriteRelocatableArrayNoescape(int a, int b, std::shared_ptr<int> tracker,
                                   TEST_NOESCAPE void* out_void) {
  auto* out = static_cast<std::array<NonCppMovableRelocatable, 2>*>(out_void);
  new (&(*out)[0]) NonCppMovableRelocatable(a, tracker);
  new (&(*out)[1]) NonCppMovableRelocatable(b, std::move(tracker));
}

TEST(ReturnViaTest, NoescapeOutPointer) {
  auto tracker = std::make_shared<int>(0);
  {
    NonCppMovableRelocatable result =
        crubit::ReturnVia(&WriteRelocatableNoescape, 11, tracker);
    EXPECT_EQ(result.value, 11);
    EXPECT_EQ(tracker.use_count(), 2);
  }
  {
    NonCppMovableRelocatable result =
        crubit::ReturnVia(&WriteSingleArgNoescape);
    EXPECT_EQ(result.value, 55);
  }
  {
    NonCppMovableRelocatable result =
        crubit::ReturnVia(&WriteRelocatableNoescapeNoexcept, 33, tracker);
    EXPECT_EQ(result.value, 33);
    EXPECT_EQ(tracker.use_count(), 2);
  }
  {
    std::array<NonCppMovableRelocatable, 2> result =
        crubit::ReturnVia<std::array<NonCppMovableRelocatable, 2>>(
            &WriteRelocatableArrayNoescape, 3, 4, tracker);
    EXPECT_EQ(result[0].value, 3);
    EXPECT_EQ(result[1].value, 4);
    EXPECT_EQ(tracker.use_count(), 3);
  }
  {
    auto m =
        crubit::ReturnVia<rs::Movable>(&WriteRelocatableNoescape, 77, tracker);
    EXPECT_EQ((*m).value, 77);
    EXPECT_EQ(tracker.use_count(), 2);
  }
  EXPECT_EQ(tracker.use_count(), 1);
}

}  // namespace
