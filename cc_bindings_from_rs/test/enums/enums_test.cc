// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#include "cc_bindings_from_rs/test/enums/enums.h"

#include <type_traits>

#include "gtest/gtest.h"
#include "support/rs/enum.h"

namespace {

using enums::qr_error::QrError;
using enums::repr_128::ReprI128;
using enums::repr_128::ReprU128;
using enums::repr_c::MyEnum;
using enums::repr_c::ReprCWithExtremeDiscriminants;
using enums::repr_c::ReprCWithSingleNoPayloadVariant;
using enums::repr_c_clone_active_variant::CloneActiveVariant;
using enums::repr_c_clone_active_variant::is_a;
using enums::repr_c_clone_active_variant::is_b;
using enums::repr_c_clone_active_variant::is_c;
using enums::repr_c_clone_counter::CloneCount;
using enums::repr_c_drop::DropMe;
using enums::repr_c_variant_alignment::OverAlignedNarrowPayload;
using enums::repr_c_variant_alignment::OverAlignedWidePayload;
using enums::repr_c_variant_alignment::UnbindableFieldPayload;
using enums::repr_c_variant_alignment::WideTagNarrowAlignment;
using enums::repr_int::IntReprEnumWithNoPayload;
using enums::repr_int::IntReprWithSingleNoPayloadVariant;
using enums::repr_int::NegReprIntEnum;
using enums::repr_rust::RustReprEnum;
using enums::repr_rust::RustReprWithNamingConflictBetweenCtorsAndMethods;
using enums::repr_rust::RustReprWithSingleTuplePayloadVariant;

TEST(EnumsTest, TestDefault) {
  MyEnum e;
  // The default value is `A(1, 2)`.

  EXPECT_EQ(e.tag, MyEnum::Tag::A);
  EXPECT_EQ(e.A.__field0, 1);
  EXPECT_EQ(e.A.__field1, 2);
}

TEST(EnumsTest, TestModification) {
  MyEnum e;
  // The default value is `A(1, 2)`.

  EXPECT_EQ(e.tag, MyEnum::Tag::A);
  EXPECT_EQ(e.A.__field0, 1);
  EXPECT_EQ(e.A.__field1, 2);

  e.tag = MyEnum::Tag::B;
  e.B.h = true;
  e.B.i = false;

  EXPECT_EQ(e.tag, MyEnum::Tag::B);
  EXPECT_EQ(e.B.h, true);
  EXPECT_EQ(e.B.i, false);
}

TEST(EnumsTest, TestConstruction) {
  // TODO(b/489085607): Make `e` `constexpr` once `constexpr` constructors are
  // supported even for types with drop glue.
  MyEnum e = MyEnum::MakeF();
  EXPECT_EQ(e.tag, MyEnum::Tag::F);
}

TEST(EnumsTest, TestDrop) {
  // See the drop implementation in the Rust file, basically, we increment
  // the value of C.p by 1 when the enum is dropped and C is the active
  // variant.
  int p = 1;
  {
    DropMe d = DropMe::C::Make(&p);
    (void)d;
  }
  EXPECT_EQ(p, 2);

  // Dropping a non-C variant does not touch anything.
  int q = 1;
  {
    DropMe d = DropMe::A::Make(0);
    (void)d;
  }
  EXPECT_EQ(q, 1);
}

TEST(EnumsTest, TestCloneCount) {
  int x = 1;
  CloneCount c = CloneCount::A::Make(&x);

  // Clone triggers the increment of x.
  CloneCount c2 = c;

  EXPECT_EQ(x, 2);
}

TEST(EnumsTest, TestCloneActiveVariant) {
  // A
  CloneActiveVariant a;
  EXPECT_TRUE(is_a(a));

  // B
  CloneActiveVariant b = a;
  EXPECT_TRUE(is_b(b));

  // C
  CloneActiveVariant c = b;
  EXPECT_TRUE(is_c(c));

  // And back to A
  CloneActiveVariant a2 = c;
  EXPECT_TRUE(is_a(a2));
}

TEST(EnumsTest, TestRustReprEnumNoPayloadCtor) {
  // `constexpr` below is load-bearing - it is used to verify that aspect of the
  // generated bindings.
  constexpr auto e1 = RustReprEnum::Variant1::Make();
  EXPECT_EQ(e1.get_variant_number(), 1);

  EXPECT_EQ(RustReprEnum::Variant2::Make().get_variant_number(), 2);
  EXPECT_EQ(RustReprEnum::Variant3::Make().get_variant_number(), 3);
}

TEST(EnumsTest, TestRustReprEnumTuplePayloadCtor) {
  // TODO(b/489085607): Make `e1` variable `constexpr` when possible.
  RustReprEnum e1 = RustReprEnum::TuplePayloadVariant::Make(123, 456);
  ASSERT_TRUE(e1.is_tuple_payload_variant());
  EXPECT_EQ(e1.get_first_item_from_tuple_payload(), 123);
}

TEST(EnumsTest, TestRustReprWithNamingConflictBetweenCtorsAndMethods) {
  using EnumType = RustReprWithNamingConflictBetweenCtorsAndMethods;
  auto e1 = EnumType::MakeNoPayloadVariant();
  EXPECT_EQ(e1.get_variant_number(), 1);

  auto e2 = EnumType::MakeTuplePayloadVariant(100);
  EXPECT_EQ(e2.get_variant_number(), 2);
  EXPECT_EQ(e2.get_value(), 200);

  auto e3 = EnumType::MakeStructPayloadVariant(200);
  EXPECT_EQ(e3.get_variant_number(), 3);
  EXPECT_EQ(e3.get_value(), 600);
}

TEST(EnumsTest, TestIntReprEnumNoPayloadCtor) {
  EXPECT_TRUE(IntReprEnumWithNoPayload::NoPayload1::Make().is_no_payload1());
  EXPECT_TRUE(IntReprEnumWithNoPayload::NoPayload2::Make().is_no_payload2());
}

TEST(EnumsTest, TestIntReprWithSingleNoPayloadVariant) {
  auto e = IntReprWithSingleNoPayloadVariant::SingleVariant::Make();
  EXPECT_TRUE(e.is_single_variant());
}

TEST(EnumsTest, TestReprCWithSingleNoPayloadVariant) {
  auto e = ReprCWithSingleNoPayloadVariant::SingleVariant::Make();
  EXPECT_TRUE(e.is_single_variant());
  EXPECT_TRUE(
      rs::holds_alternative<ReprCWithSingleNoPayloadVariant::SingleVariant>(e));
}

TEST(EnumsTest, TestRustReprWithSingleTuplePayloadVariant) {
  auto e = RustReprWithSingleTuplePayloadVariant::SingleVariant::Make(123);
  EXPECT_EQ(e.get_single_item_from_tuple_payload(), 123);
}

TEST(EnumsTest, TestQrError) {
  auto e = QrError::DataTooLong::Make();
  EXPECT_TRUE(e.is_data_too_long());
}

TEST(EnumsTest, TestReprCWithExtremeDiscriminants) {
  constexpr auto e_minus_one = ReprCWithExtremeDiscriminants::MinusOne::Make();
  constexpr auto e_minus_two = ReprCWithExtremeDiscriminants::MinusTwo::Make();
  EXPECT_TRUE(e_minus_one.is_minus_one());
  EXPECT_FALSE(e_minus_one.is_minus_two());
  EXPECT_TRUE(rs::holds_alternative<ReprCWithExtremeDiscriminants::MinusOne>(
      e_minus_one));

  EXPECT_TRUE(e_minus_two.is_minus_two());
  EXPECT_FALSE(e_minus_two.is_minus_one());
  EXPECT_TRUE(rs::holds_alternative<ReprCWithExtremeDiscriminants::MinusTwo>(
      e_minus_two));

  constexpr auto e_min = ReprCWithExtremeDiscriminants::MinI32::Make();
  constexpr auto e_max = ReprCWithExtremeDiscriminants::MaxI32::Make();
  EXPECT_TRUE(e_min.is_min_i32());
  EXPECT_TRUE(
      rs::holds_alternative<ReprCWithExtremeDiscriminants::MinI32>(e_min));
  EXPECT_TRUE(e_max.is_max_i32());
  EXPECT_TRUE(
      rs::holds_alternative<ReprCWithExtremeDiscriminants::MaxI32>(e_max));
}

TEST(EnumsTest, TestNegReprIntEnum) {
  auto e_minus_one = NegReprIntEnum::MinusOne::Make();
  auto e_minus_two = NegReprIntEnum::MinusTwo::Make();
  EXPECT_TRUE(e_minus_one.is_minus_one());
  EXPECT_FALSE(e_minus_one.is_minus_two());

  EXPECT_TRUE(e_minus_two.is_minus_two());
  EXPECT_FALSE(e_minus_two.is_minus_one());
}

TEST(EnumsTest, TestReprU128) {
  constexpr auto e_zero = ReprU128::MakeZero();
  constexpr auto e_max = ReprU128::MakeMaxU128();
  EXPECT_TRUE(e_max.is_max_u128());
  EXPECT_FALSE(e_zero.is_max_u128());
}

TEST(EnumsTest, TestReprI128) {
  constexpr auto e_zero = ReprI128::MakeZero();
  constexpr auto e_min = ReprI128::MakeMinI128();
  constexpr auto e_max = ReprI128::MakeMaxI128();
  EXPECT_TRUE(e_min.is_min_i128());
  EXPECT_TRUE(e_max.is_max_i128());
  EXPECT_FALSE(e_zero.is_min_i128());
  EXPECT_FALSE(e_zero.is_max_i128());
}

TEST(EnumsTest, TestParamNameCollisions) {
  using enums::param_name_collisions::check_both;
  using enums::param_name_collisions::FooBar;
  using enums::param_name_collisions::is_bar;
  using enums::param_name_collisions::is_foo;
  using enums::param_name_collisions::is_match;
  using enums::param_name_collisions::is_none;
  using enums::param_name_collisions::is_some;
  using enums::param_name_collisions::KeywordEnum;
  using enums::param_name_collisions::OptionLike;

  auto some = OptionLike::some::Make();
  auto none = OptionLike::none::Make();
  EXPECT_TRUE(is_some(some));
  EXPECT_FALSE(is_some(none));
  EXPECT_TRUE(is_none(none));
  EXPECT_FALSE(is_none(some));
  EXPECT_TRUE(check_both(some, none));
  EXPECT_FALSE(check_both(none, some));
  EXPECT_TRUE(some.matches_variant(some));
  EXPECT_FALSE(some.matches_variant(none));

  auto foo = FooBar::Foo::Make();
  auto bar = FooBar::Bar::Make();
  EXPECT_TRUE(is_foo(foo));
  EXPECT_FALSE(is_foo(bar));
  EXPECT_TRUE(is_bar(bar));
  EXPECT_FALSE(is_bar(foo));

  auto match = KeywordEnum::match::Make();
  auto other = KeywordEnum::other::Make();
  EXPECT_TRUE(is_match(match));
  EXPECT_FALSE(is_match(other));
}

// The `alignas` on the generated `__crubit_<Variant>_struct`s is what makes
// the payload union land at the offset Rust uses. The generated header already
// carries `static_assert(<offset> == offsetof(...))` plus `sizeof`/`alignof`
// assertions; the tests below additionally write through the union from C++ and
// read the value back from Rust, which fails at runtime if the union is
// misplaced.
TEST(EnumsVariantAlignmentTest, WideTagNarrowAlignment) {
  // `#[repr(C, i64)]`: on x86-32 the tag is 8 bytes but only 4-byte aligned, so
  // the payload offset (8) is larger than the enum's alignment (4).
  auto e = WideTagNarrowAlignment::A::Make(1, 2);
  auto* a = rs::get_if<WideTagNarrowAlignment::A>(&e);
  ASSERT_NE(a, nullptr);
  EXPECT_EQ(a->__field0, 1);
  EXPECT_EQ(a->__field1, 2);

  a->__field0 = 10;
  a->__field1 = 20;
  EXPECT_EQ(e.sum(), 30);

  e = WideTagNarrowAlignment::B::Make(7);
  EXPECT_EQ(e.sum(), 7);
}

TEST(EnumsVariantAlignmentTest, UnbindableFieldPayload) {
  // `A(AtomicU64)` has no C++ binding, so its field becomes an opaque byte
  // array of alignment 1. The payload struct's `alignas` is the only thing
  // keeping the union at Rust's offset of 8 rather than 4.
  auto e = UnbindableFieldPayload::make_a(42);
  EXPECT_EQ(e.value(), 42u);

  e.tag = UnbindableFieldPayload::Tag::B;
  e.B.__field0 = 200;
  EXPECT_EQ(e.value(), 200u);
}

TEST(EnumsVariantAlignmentTest, OverAlignedNarrowPayload) {
  // `#[repr(C, align(16))]` with a 4-byte payload offset. `alignas` must not
  // inherit the enum's alignment of 16, or the union is pushed to offset 16.
  auto e = OverAlignedNarrowPayload::A::Make(0);
  auto* a = rs::get_if<OverAlignedNarrowPayload::A>(&e);
  ASSERT_NE(a, nullptr);
  a->__field0 = 123;
  EXPECT_EQ(e.value(), 123);

  e = OverAlignedNarrowPayload::B::Make(45);
  EXPECT_EQ(e.value(), 45);

  e = OverAlignedNarrowPayload::C::Make();
  EXPECT_TRUE(rs::holds_alternative<OverAlignedNarrowPayload::C>(e));
  EXPECT_EQ(e.value(), -1);
}

TEST(EnumsVariantAlignmentTest, OverAlignedWidePayload) {
  // As above, but the payload offset is 8.
  auto e = OverAlignedWidePayload::A::Make(0);
  auto* a = rs::get_if<OverAlignedWidePayload::A>(&e);
  ASSERT_NE(a, nullptr);
  a->__field0 = 1234567890123;
  EXPECT_EQ(e.value(), 1234567890123u);

  e = OverAlignedWidePayload::B::Make(99);
  EXPECT_EQ(e.value(), 99u);

  e = OverAlignedWidePayload::C::Make();
  EXPECT_TRUE(rs::holds_alternative<OverAlignedWidePayload::C>(e));
  EXPECT_EQ(e.value(), 0u);
}

}  // namespace
