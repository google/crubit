// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#include "cc_bindings_from_rs/test/known_traits/from/from.h"

#include <array>
#include <cstdint>
#include <string>
#include <string_view>
#include <type_traits>
#include <vector>

#include "gmock/gmock.h"
#include "gtest/gtest.h"

namespace crubit {
namespace {

TEST(FromTest, FromImplsBecomeConversionOperators) {
  from::Opaque opaque(123);
  EXPECT_EQ(static_cast<int32_t>(opaque), 123);
  EXPECT_EQ(static_cast<int64_t>(opaque), 123);
  EXPECT_EQ(static_cast<from::OpaqueRef>(std::move(opaque)).get_arg(),
            "Opaque");

  from::OpaqueRef opaque_ref = from::OpaqueRef::create(rs::StrRef("hello"));
  EXPECT_EQ(static_cast<rs::StrRef>(opaque_ref), "hello");

  from::NotFfiSafe not_ffi_safe = from::NotFfiSafe::create();
  EXPECT_EQ(static_cast<int32_t>(not_ffi_safe), 42);
}

TEST(FromTest, CloneCopyConstructorAndConversion) {
  from::CloneCopySource src(42);
  from::CloneCopyType dest(src);
  EXPECT_EQ(dest.__field0, 42);

  EXPECT_EQ(static_cast<from::CloneCopyType>(src).__field0, 42);
}

TEST(FromTest, CloneAllocConstructorAndConversion) {
  from::CloneAllocSource src =
      from::CloneAllocSource::create(rs::StrRef("hello alloc"));
  from::CloneAllocType dest(std::move(src));
  EXPECT_EQ(dest.get_value().to_string_view(), "hello alloc");

  from::CloneAllocSource src2 =
      from::CloneAllocSource::create(rs::StrRef("hello alloc 2"));
  EXPECT_EQ(static_cast<from::CloneAllocType>(std::move(src2))
                .get_value()
                .to_string_view(),
            "hello alloc 2");
}

TEST(FromTest, NoCloneDefaultConstructorAndConversion) {
  from::NoCloneDefaultSource src(100);

  from::NoCloneDefaultType dest(std::move(src));
  EXPECT_EQ(dest.__field0, 100);

  from::NoCloneDefaultSource src2(200);
  EXPECT_EQ(static_cast<from::NoCloneDefaultType>(std::move(src2)).__field0,
            200);
}

TEST(FromTest, NoCloneCopyDropConstructorAndConversion) {
  from::NoCloneCopyDropSource src(500);
  from::NoCloneCopyDropType dest(std::move(src));
  EXPECT_EQ(dest.__field0, 500);

  from::NoCloneCopyDropSource src2(600);
  EXPECT_EQ(static_cast<from::NoCloneCopyDropType>(std::move(src2)).__field0,
            600);
}

TEST(FromTest, FromLoop) {
  from::LoopA a(1);
  from::LoopB b(std::move(a));
  EXPECT_EQ(b.__field0, 1);

  from::LoopB b2(2);
  from::LoopA a2(std::move(b2));
  EXPECT_EQ(a2.__field0, 2);

  from::LoopA a3(3);
  EXPECT_EQ(static_cast<from::LoopB>(std::move(a3)).__field0, 3);

  from::LoopB b3(4);
  EXPECT_EQ(static_cast<from::LoopA>(std::move(b3)).__field0, 4);
}

TEST(FromTest, BoolAndStr) {
  from::BoolAndStr b(true);
  EXPECT_TRUE(b.is_bool());
  EXPECT_EQ(b.str_len(), 0u);
  EXPECT_EQ(b.int_val(), 0);

  from::BoolAndStr s("hello");
  EXPECT_FALSE(s.is_bool());
  EXPECT_EQ(s.str_len(), 5u);
  EXPECT_EQ(s.int_val(), 0);

  from::BoolAndStr i(42);
  EXPECT_FALSE(i.is_bool());
  EXPECT_EQ(i.str_len(), 0u);
  EXPECT_EQ(i.int_val(), 42);
}

TEST(FromTest, StrAndBytes) {
  from::StrAndBytes s("hello");
  EXPECT_TRUE(s.is_str());
  EXPECT_EQ(s.byte_len(), 5u);

  constexpr std::string_view sv = "world!";
  from::StrAndBytes from_sv(sv);
  EXPECT_TRUE(from_sv.is_str());
  EXPECT_EQ(from_sv.byte_len(), 6u);

  std::vector<uint8_t> bytes = {1, 2, 3, 4};
  from::StrAndBytes from_bytes(bytes);
  EXPECT_FALSE(from_bytes.is_str());
  EXPECT_EQ(from_bytes.byte_len(), 4u);

  std::array<uint8_t, 3> arr = {10, 20, 30};
  from::StrAndBytes from_arr(arr);
  EXPECT_FALSE(from_arr.is_str());
  EXPECT_EQ(from_arr.byte_len(), 3u);

  rs::SliceRef<const uint8_t> slice_ref(bytes.data(), bytes.size());
  from::StrAndBytes from_slice_ref(slice_ref);
  EXPECT_FALSE(from_slice_ref.is_str());
  EXPECT_EQ(from_slice_ref.byte_len(), 4u);

  rs::SliceRef<uint8_t> mut_slice_ref(bytes.data(), bytes.size());
  from::StrAndBytes from_mut_slice_ref(mut_slice_ref);
  EXPECT_FALSE(from_mut_slice_ref.is_str());
  EXPECT_EQ(from_mut_slice_ref.byte_len(), 4u);

  // `std::string` should not fall through to `From<&[u8]>` when `From<&str>`
  // is present.
  static_assert(!std::is_constructible_v<from::StrAndBytes, std::string>);
  static_assert(
      !std::is_constructible_v<from::StrAndBytes, const std::string&>);

  // When `From<&[u8]>` is the only overload, `ByteSliceTarget` still allows
  // `std::string` and `std::string_view`.
  std::string owned_str = "abc";
  from::BytesOnly bytes_only_from_str(owned_str);
  EXPECT_EQ(bytes_only_from_str.byte_len(), 3u);
  from::BytesOnly bytes_only_from_sv(sv);
  EXPECT_EQ(bytes_only_from_sv.byte_len(), 6u);
}

}  // namespace
}  // namespace crubit
