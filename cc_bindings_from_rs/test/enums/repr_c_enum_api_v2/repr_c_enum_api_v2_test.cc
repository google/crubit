// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#include "cc_bindings_from_rs/test/enums/repr_c_enum_api_v2/repr_c_enum_api_v2.h"

#include <type_traits>
#include <utility>

#include "gmock/gmock.h"
#include "gtest/gtest.h"
#include "support/rs_std/enum.h"

namespace {

using ::repr_c_enum_api_v2::Color;
using ::repr_c_enum_api_v2::OverAligned;
using ::repr_c_enum_api_v2::Owned;
using ::repr_c_enum_api_v2::Shape;
using ::repr_c_enum_api_v2::Signed;
using ::repr_c_enum_api_v2::Unmovable;
using ::repr_c_enum_api_v2::WideTag;
using ::repr_c_enum_api_v2::Wrapper;
using ::testing::AllOf;
using ::testing::Field;
using ::testing::Pointee;

// The `#[repr(C)]` enum API (a public `tag`, a `Tag` enum, and `MakeV`
// factories) is gone.
template <typename T>
concept HasTag = requires(T t) {
  typename T::Tag;
  t.tag;
};
template <typename T>
concept HasMakeCircle = requires { T::MakeCircle(1); };
static_assert(!HasTag<Shape>);
static_assert(!HasTag<Color>);
static_assert(!HasMakeCircle<Shape>);
// Enums that can't get per-variant bindings keep the `#[repr(C)]` enum API.
static_assert(HasTag<Unmovable>);

static_assert(std::is_trivially_copyable_v<Shape>);
static_assert(std::is_trivially_copyable_v<Color>);
static_assert(std::is_trivially_copyable_v<WideTag>);
static_assert(alignof(OverAligned) == 16);
static_assert(!std::is_trivially_destructible_v<Owned>);

TEST(ReprCEnumApiV2Test, ConstructInCppReadInRust) {
  EXPECT_EQ(repr_c_enum_api_v2::area(Shape::Point::Make()), 0);
  EXPECT_EQ(repr_c_enum_api_v2::area(Shape::Circle::Make(2)), 12);
  EXPECT_EQ(repr_c_enum_api_v2::area(Shape::Rect::Make(3, 4)), 12);
}

TEST(ReprCEnumApiV2Test, ConstructInRustReadInCpp) {
  Shape rect = repr_c_enum_api_v2::make_rect(3, 4);
  EXPECT_TRUE(rs::holds_alternative<Shape::Rect>(rect));
  EXPECT_EQ(rs::get_if<Shape::Circle>(&rect), nullptr);
  EXPECT_THAT(
      rs::get_if<Shape::Rect>(&rect),
      Pointee(AllOf(Field(&Shape::Rect::w, 3), Field(&Shape::Rect::h, 4))));

  Shape circle = repr_c_enum_api_v2::make_circle(5);
  EXPECT_EQ(rs::get_unchecked<Shape::Circle>(&circle)->__field0, 5);
}

TEST(ReprCEnumApiV2Test, Constexpr) {
  constexpr Shape kCircle = Shape::Circle::Make(7);
  static_assert(rs::get_unchecked<Shape::Circle>(&kCircle)->__field0 == 7);
  EXPECT_EQ(repr_c_enum_api_v2::area(kCircle), 147);
}

TEST(ReprCEnumApiV2Test, Fieldless) {
  EXPECT_EQ(repr_c_enum_api_v2::color_value(Color::Red::Make()), 1);
  EXPECT_EQ(repr_c_enum_api_v2::color_value(Color::Green::Make()), 5);
  EXPECT_EQ(repr_c_enum_api_v2::color_value(Color::Blue::Make()), 6);
  EXPECT_TRUE(
      rs::holds_alternative<Color::Blue>(repr_c_enum_api_v2::make_blue()));
}

TEST(ReprCEnumApiV2Test, ExplicitTagType) {
  EXPECT_EQ(repr_c_enum_api_v2::signed_value(Signed::Negative::Make(3)), -3);
  EXPECT_EQ(repr_c_enum_api_v2::signed_value(Signed::Zero::Make()), 0);
  EXPECT_EQ(repr_c_enum_api_v2::signed_value(Signed::Positive::Make(1LL << 40)),
            1LL << 40);
  Signed negative = repr_c_enum_api_v2::make_negative(9);
  EXPECT_THAT(rs::get_if<Signed::Negative>(&negative),
              Pointee(Field(&Signed::Negative::__field0, 9)));
}

TEST(ReprCEnumApiV2Test, SingleVariant) {
  EXPECT_EQ(repr_c_enum_api_v2::unwrap(Wrapper::Only::Make(42)), 42);
  Wrapper wrapper = Wrapper::Only::Make(1);
  EXPECT_TRUE(rs::holds_alternative<Wrapper::Only>(wrapper));
}

TEST(ReprCEnumApiV2Test, WideTag) {
  EXPECT_EQ(repr_c_enum_api_v2::wide_tag_value(WideTag::A::Make(7)), 7);
  EXPECT_EQ(repr_c_enum_api_v2::wide_tag_value(WideTag::B::Make()), -1);
  WideTag a = repr_c_enum_api_v2::make_wide_tag_a(8);
  EXPECT_THAT(rs::get_if<WideTag::A>(&a),
              Pointee(Field(&WideTag::A::__field0, 8)));
}

TEST(ReprCEnumApiV2Test, OverAligned) {
  EXPECT_EQ(repr_c_enum_api_v2::over_aligned_value(OverAligned::A::Make(7)), 7);
  OverAligned b = repr_c_enum_api_v2::make_over_aligned_b(3);
  EXPECT_THAT(rs::get_if<OverAligned::B>(&b),
              Pointee(Field(&OverAligned::B::__field0, 3)));
  EXPECT_EQ(repr_c_enum_api_v2::over_aligned_value(std::move(b)), 1003);
}

TEST(ReprCEnumApiV2Test, DropGlue) {
  Owned text = repr_c_enum_api_v2::make_text(5);
  EXPECT_TRUE(rs::holds_alternative<Owned::Text>(text));
  EXPECT_EQ(repr_c_enum_api_v2::text_len(text), 5);
  Owned copy = text;
  EXPECT_EQ(repr_c_enum_api_v2::text_len(copy), 5);
  EXPECT_EQ(repr_c_enum_api_v2::text_len(Owned::Empty::Make()), 0);
}

}  // namespace
