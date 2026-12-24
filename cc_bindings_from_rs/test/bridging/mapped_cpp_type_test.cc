// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#include "gtest/gtest.h"
// We explicitly do not include mapped_cpp_type_def.h here because we expect
// that Crubit will have included it in mapped_cpp_type.h.
#include "cc_bindings_from_rs/test/bridging/mapped_cpp_type.h"

namespace mapped_cpp_type {
namespace {

TEST(MappedCppTypeTest, EqTraitGenerated) {
  // Verify that rs::impl<MappedCppType, Eq> is successfully generated and
  // compiled!
  EXPECT_TRUE((rs::impl<MappedCppType, rs::core::cmp::Eq>::kIsImplemented));
}

TEST(MappedCppTypeTest, GenericMappedCppType) {
  GenericMappedCppType<int32_t> val = create_generic_mapped_cpp_type(42);
  EXPECT_EQ(val.value, 42);
}

TEST(MappedCppTypeTest, UnmovableMappedCppType) {
  crubit::Slot<UnmovableMappedCppType> slot;
  new (slot.Get()) UnmovableMappedCppType(create_unmovable_mapped_cpp_type(42));
  EXPECT_EQ(
      take_unmovable_mapped_cpp_type(
          rs::Movable<UnmovableMappedCppType>::TakeFromSlot(std::move(slot))),
      42);
}

TEST(MappedCppTypeTest, TransparentScalarWrapperConsts) {
  static_assert(TRANSPARENT_U8_CONST.value() == 127);
  static_assert(TRANSPARENT_I32_CONST.value() == -42);
  static_assert(TRANSPARENT_BOOL_CONST.value());
  static_assert(TRANSPARENT_F32_CONST.value() == 1.5f);
  static_assert(TRANSPARENT_F64_CONST.value() == -2.5);
  static_assert(TRANSPARENT_AGGREGATE_CONST.wrapper.value() == -42);
  static_assert(TRANSPARENT_AGGREGATE_CONST.other == 7);
  static_assert(TRANSPARENT_ARRAY_CONST[0].value() == 127);
  static_assert(TRANSPARENT_ARRAY_CONST[1].value() == 3);
  EXPECT_EQ(TRANSPARENT_U8_CONST,
            (TransparentScalarWrapper<ScalarTag, uint8_t>(127)));
  EXPECT_EQ(TRANSPARENT_I32_CONST,
            (TransparentScalarWrapper<ScalarTag, int32_t>(-42)));
}

}  // namespace
}  // namespace mapped_cpp_type
