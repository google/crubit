// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#include "cc_bindings_from_rs/test/structs/tuple_structs/tuple_structs.h"

#include <cstdint>
#include <type_traits>

#include "gtest/gtest.h"

namespace crubit {
namespace {

using ::tuple_structs::CloneNoDefault;
using ::tuple_structs::CopyNoDefault;
using ::tuple_structs::DefaultAndCloneNoUnpin;
using ::tuple_structs::DefaultNoCopyNoClone;
using ::tuple_structs::InnerNestedTupleStructWithManualDefault;
using ::tuple_structs::NestedTupleStructWithManualDefault;
using ::tuple_structs::PaddedTupleStructWithManualDefault;
using ::tuple_structs::ReprCPaddedTupleStructWithManualDefault;
using ::tuple_structs::TupleStructOnePrivateArg;
using ::tuple_structs::TupleStructOnePublicArg;
using ::tuple_structs::TupleStructOnePublicArgOnePrivateArg;
using ::tuple_structs::TupleStructTwoPrivateArgs;
using ::tuple_structs::TupleStructTwoPublicArgs;
using ::tuple_structs::TupleStructWithCloneNoDefault;
using ::tuple_structs::TupleStructWithCppImmovableType;
using ::tuple_structs::TupleStructWithDefaultAndCloneNoUnpin;
using ::tuple_structs::TupleStructWithDefaultNoCopyNoClone;
using ::tuple_structs::TupleStructWithDrop;
using ::tuple_structs::TupleStructWithManualDefault;
using ::tuple_structs::TupleStructWithNoDefault;
using ::tuple_structs::TupleStructWithNonExhaustiveCtor;
using ::tuple_structs::TupleStructWithTupleFieldType;

template <typename T>
concept HasFieldZero = requires(T t) { t.__field0; };

template <typename T>
concept HasFieldOne = requires(T t) { t.__field1; };

TEST(TupleStructsTest, TupleStructOnePublicArgIsConstructibleFromArg) {
  TupleStructOnePublicArg arg(5);
  EXPECT_EQ(arg.__field0, 5);
  static_assert(HasFieldZero<TupleStructOnePublicArg>);
}

TEST(TupleStructsTest, TupleStructOnePrivateArg) {
  static_assert(!std::is_constructible_v<TupleStructOnePrivateArg, int32_t>);
  TupleStructOnePrivateArg arg = TupleStructOnePrivateArg::create(5);
  EXPECT_EQ(arg.get_arg(), 5);
  static_assert(!HasFieldZero<TupleStructOnePrivateArg>);
}

TEST(TupleStructsTest, TupleStructTwoPublicArgsIsConstructibleFromArgs) {
  TupleStructTwoPublicArgs arg(5, 7);
  EXPECT_EQ(arg.__field0, 5);
  EXPECT_EQ(arg.__field1, 7);
  static_assert(HasFieldZero<TupleStructTwoPublicArgs>);
  static_assert(HasFieldOne<TupleStructTwoPublicArgs>);
}

TEST(TupleStructsTest, TupleStructTwoPrivateArgs) {
  static_assert(
      !std::is_constructible_v<TupleStructTwoPrivateArgs, int32_t, int32_t>);
  TupleStructTwoPrivateArgs arg = TupleStructTwoPrivateArgs::create(5, 7);
  EXPECT_EQ(arg.get_first_arg(), 5);
  EXPECT_EQ(arg.get_second_arg(), 7);
  static_assert(!HasFieldZero<TupleStructTwoPrivateArgs>);
  static_assert(!HasFieldOne<TupleStructTwoPrivateArgs>);
}

TEST(TupleStructsTest, TupleStructWithFieldTupleTypeIsNotConstructableFromArg) {
  static_assert(std::is_constructible_v<TupleStructWithTupleFieldType,
                                        std::tuple<int32_t, int32_t>>);
  std::tuple<int32_t, int32_t> tuple(49, 144);
  auto arg = TupleStructWithTupleFieldType::create(tuple);
  std::tuple<int32_t, int32_t> tuple_from_arg = arg.get_arg();
  EXPECT_EQ(std::get<0>(tuple_from_arg), 49);
  EXPECT_EQ(std::get<1>(tuple_from_arg), 144);
}

TEST(TupleStructsTest, TupleStructWithNonExhaustiveCtorIsNotConstructible) {
  static_assert(!std::is_constructible_v<TupleStructWithNonExhaustiveCtor,
                                         int32_t, int32_t>);
  TupleStructWithNonExhaustiveCtor arg =
      TupleStructWithNonExhaustiveCtor::create(5, 7);
  EXPECT_EQ(arg.__field0, 5);
  EXPECT_EQ(arg.__field1, 7);
}

TEST(TupleStructsTest, TupleStructOnePublicArgOnePrivateArgIsNotConstructible) {
  static_assert(!std::is_constructible_v<TupleStructOnePublicArgOnePrivateArg,
                                         int32_t, int32_t>);
  TupleStructOnePublicArgOnePrivateArg arg =
      TupleStructOnePublicArgOnePrivateArg::create(5, 7);
  EXPECT_EQ(arg.__field0, 5);
  EXPECT_EQ(arg.get_second_arg(), 7);
  static_assert(!HasFieldOne<TupleStructOnePublicArgOnePrivateArg>);
}

TEST(TupleStructsTest, TupleStructWithCppImmovableTypeIsNotConstructible) {
  static_assert(!std::is_constructible_v<TupleStructWithCppImmovableType,
                                         int32_t, int32_t>);
  TupleStructWithCppImmovableType arg =
      TupleStructWithCppImmovableType::create(5, 7);
  EXPECT_EQ(arg.get_first_arg(), 5);
  EXPECT_EQ(arg.get_second_arg(), 7);
}

TEST(TupleStructsTest, TupleStructWithNoDefaultIsConstructible) {
  CopyNoDefault copy_no_default = CopyNoDefault::create(732);
  TupleStructWithNoDefault arg(copy_no_default);
  EXPECT_EQ(arg.__field0.value, 732);
}

TEST(TupleStructsTest, TupleStructWithDefaultNoCopyNoCloneIsConstructible) {
  DefaultNoCopyNoClone default_no_copy_no_clone{};
  TupleStructWithDefaultNoCopyNoClone arg(default_no_copy_no_clone);
  EXPECT_EQ(arg.__field0.value, 0);
}

TEST(TupleStructsTest, TupleStructWithCloneNoDefaultIsConstructible) {
  static_assert(
      std::is_constructible_v<TupleStructWithCloneNoDefault, CloneNoDefault>);
  TupleStructWithCloneNoDefault created =
      TupleStructWithCloneNoDefault::create(891);
  TupleStructWithCloneNoDefault arg(created.__field0);
  EXPECT_EQ(arg.get_value(), 891);
}

TEST(TupleStructsTest, TupleStructWithDefaultAndCloneNoUnpinIsConstructible) {
  static_assert(std::is_constructible_v<TupleStructWithDefaultAndCloneNoUnpin,
                                        DefaultAndCloneNoUnpin>);
  TupleStructWithDefaultAndCloneNoUnpin arg =
      TupleStructWithDefaultAndCloneNoUnpin::create();
  EXPECT_EQ(arg.__field0.value, 0);
}

TEST(TupleStructsTest, TupleStructWithManualDefaultIsConstexpr) {
  constexpr TupleStructWithManualDefault kVal(0, 4, 5);
  static_assert(kVal.__field0 == 0);
  static_assert(kVal.__field1 == 4);
  static_assert(kVal.__field2 == 5);
}

TEST(TupleStructsTest, PaddedTupleStructWithManualDefaultIsConstexpr) {
  constexpr PaddedTupleStructWithManualDefault kVal(7, 42);
  static_assert(kVal.__field0 == 7);
  static_assert(kVal.__field1 == 42);
}

TEST(TupleStructsTest, ReprCPaddedTupleStructWithManualDefaultIsConstexpr) {
  constexpr ReprCPaddedTupleStructWithManualDefault kVal(9, 99);
  static_assert(kVal.__field0 == 9);
  static_assert(kVal.__field1 == 99);
}

TEST(TupleStructsTest, NestedTupleStructWithManualDefaultIsConstexpr) {
  constexpr NestedTupleStructWithManualDefault kVal(
      TupleStructWithManualDefault(1, 2, 3),
      InnerNestedTupleStructWithManualDefault(4));
  static_assert(kVal.__field0.__field0 == 1);
  static_assert(kVal.__field0.__field1 == 2);
  static_assert(kVal.__field0.__field2 == 3);
  static_assert(kVal.__field1.__field0 == 4);
}

TEST(TupleStructsTest, TupleStructWithDropHasConstexprCtor) {
  // Types implementing `Drop` have a non-constexpr destructor so they cannot be
  // `constexpr` variables, but their synthesized tuple constructor is still
  // `constexpr` (enabling `constinit` and constant initialization in unions).
  union ConstexprDropHolder {
    constexpr explicit ConstexprDropHolder(int32_t x) : value(x) {}
    constexpr ~ConstexprDropHolder() {}
    char empty;
    TupleStructWithDrop value;
  };
  constexpr ConstexprDropHolder kHolder(123);
  static_assert(kHolder.value.__field0 == 123);
}

}  // namespace
}  // namespace crubit
