// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#ifndef THIRD_PARTY_CRUBIT_RS_BINDINGS_FROM_CC_TEST_MANUAL_BRIDGE_VOCABULARY_TYPES_PAIR_LIB_H_
#define THIRD_PARTY_CRUBIT_RS_BINDINGS_FROM_CC_TEST_MANUAL_BRIDGE_VOCABULARY_TYPES_PAIR_LIB_H_

#include <cstddef>
#include <cstdint>
#include <memory>
#include <string>
#include <utility>

#include "absl/base/nullability.h"
#include "support/annotations.h"

CRUBIT_MUST_BIND
inline std::pair<int, int> MakePair(int first, int second) {
  return {first, second};
}

CRUBIT_MUST_BIND
inline int SumPairByValue(std::pair<int, int> p) { return p.first + p.second; }

CRUBIT_MUST_BIND
inline int SumPairByRef(const std::pair<int, int>& p) {
  return p.first + p.second;
}

struct CRUBIT_MUST_BIND StructWithPairField {
  std::pair<int, int> pair_field;
};

CRUBIT_MUST_BIND
inline StructWithPairField MakeStructWithPairField(int first, int second) {
  return StructWithPairField{.pair_field = {first, second}};
}

CRUBIT_MUST_BIND
inline std::pair<std::unique_ptr<int>, int> MakePairUniquePtr(int first,
                                                              int second) {
  return {std::make_unique<int>(first), second};
}

CRUBIT_MUST_BIND
inline std::pair<std::shared_ptr<int>, int> MakePairSharedPtr(
    absl_nonnull std::shared_ptr<int> first, int second) {
  return {std::move(first), second};
}

CRUBIT_MUST_BIND
inline int ConsumePairSharedPtrByValue(std::pair<std::shared_ptr<int>, int> p) {
  return (p.first ? *p.first : -1) + p.second;
}

CRUBIT_MUST_BIND
inline std::pair<std::string, int> MakePairString(int second) {
  return {std::string("hello"), second};
}

CRUBIT_MUST_BIND
inline int PairStringLengthAndSecond(const std::pair<std::string, int>& p) {
  return static_cast<int>(p.first.size()) + p.second;
}

// A non-Rust-movable type holding a `std::shared_ptr<int>` so tests can verify
// in-place destruction via `use_count()` without global state.
class CRUBIT_MUST_BIND PairSharedPayload final {
 public:
  explicit PairSharedPayload(absl_nonnull std::shared_ptr<int> owned)
      : owned_(std::move(owned)) {}
  PairSharedPayload(PairSharedPayload&& other)
      : owned_(std::move(other.owned_)) {}

 private:
  std::shared_ptr<int> owned_;
};

CRUBIT_MUST_BIND
inline std::pair<PairSharedPayload, int> MakePairSharedPayload(
    absl_nonnull std::shared_ptr<int> owned, int second) {
  return {PairSharedPayload(std::move(owned)), second};
}

// Types and layout constants for compile-time layout verification across
// target platforms.
struct CRUBIT_MUST_BIND alignas(16) OverAligned16 {
  int x;
};

struct CRUBIT_MUST_BIND alignas(32) OverAligned32 {
  int x;
};

struct CRUBIT_MUST_BIND Empty {};

// Non-POD-for-layout under the Itanium ABI (user-provided constructor), so its
// tail padding would be reusable by a derived class or `[[no_unique_address]]`,
// but `std::pair<NonPod, char>` must not place `second` inside its tail
// padding.
struct CRUBIT_MUST_BIND NonPod {
  NonPod() : a(0), b(0) {}
  int64_t a;
  char b;
};

// Records which C++ standard library this target compiles against:
// 1 = libc++, 2 = MSVC STL, 3 = libstdc++, 0 = unknown.
#if defined(_LIBCPP_VERSION)
inline constexpr int kStdlibKind = 1;
#elif defined(_MSVC_STL_VERSION)
inline constexpr int kStdlibKind = 2;
#elif defined(__GLIBCXX__)
inline constexpr int kStdlibKind = 3;
#else
inline constexpr int kStdlibKind = 0;
#endif

#define DEFINE_PAIR_LAYOUT_CONSTANTS(Name, T1, T2)                            \
  using Name##Pair = std::pair<T1, T2>;                                       \
  inline constexpr size_t k##Name##Size = sizeof(Name##Pair);                 \
  inline constexpr size_t k##Name##Align = alignof(Name##Pair);               \
  inline constexpr size_t k##Name##FirstOffset = offsetof(Name##Pair, first); \
  inline constexpr size_t k##Name##SecondOffset = offsetof(Name##Pair, second);

DEFINE_PAIR_LAYOUT_CONSTANTS(IntInt, int, int)
DEFINE_PAIR_LAYOUT_CONSTANTS(CharInt64, char, int64_t)
DEFINE_PAIR_LAYOUT_CONSTANTS(Int64Char, int64_t, char)
DEFINE_PAIR_LAYOUT_CONSTANTS(CharDouble, char, double)
DEFINE_PAIR_LAYOUT_CONSTANTS(IntInt64, int, int64_t)
DEFINE_PAIR_LAYOUT_CONSTANTS(CharOverAligned16, char, OverAligned16)
DEFINE_PAIR_LAYOUT_CONSTANTS(CharOverAligned32, char, OverAligned32)
DEFINE_PAIR_LAYOUT_CONSTANTS(EmptyInt, Empty, int)
DEFINE_PAIR_LAYOUT_CONSTANTS(IntEmpty, int, Empty)
DEFINE_PAIR_LAYOUT_CONSTANTS(NonPodChar, NonPod, char)
DEFINE_PAIR_LAYOUT_CONSTANTS(PtrChar, int*, char)
using NestedPair = std::pair<std::pair<char, int>, char>;
inline constexpr size_t kNestedPairSize = sizeof(NestedPair);
inline constexpr size_t kNestedPairAlign = alignof(NestedPair);
inline constexpr size_t kNestedPairFirstOffset = offsetof(NestedPair, first);
inline constexpr size_t kNestedPairSecondOffset = offsetof(NestedPair, second);

#undef DEFINE_PAIR_LAYOUT_CONSTANTS

#endif  // THIRD_PARTY_CRUBIT_RS_BINDINGS_FROM_CC_TEST_MANUAL_BRIDGE_VOCABULARY_TYPES_PAIR_LIB_H_
