// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

// Declare `namespace rs::std` before the generated bindings headers (as
// `rs_std.h` does when Rust `std` types are bound) so `namespace rs`
// specializations and declarations are checked with `rs::std` in scope,
// ensuring C++ standard library types are root-qualified as `::std`.
namespace rs::std {}

#include "cc_bindings_from_rs/test/bridging/string/string.h"

#include <cstdint>
#include <optional>
#include <string>
#include <string_view>
#include <type_traits>
#include <vector>

#include "gtest/gtest.h"
#include "cc_bindings_from_rs/test/bridging/string/rs_namespace_string.h"
#include "support/rs_std/option.h"

namespace crubit {
namespace {

TEST(StdStringBridging, Basic) {
  std::string s = "hello world";
  auto expected = string::roundtrip_string(s);
  static_assert(std::is_same_v<std::string, decltype(expected)>);
  EXPECT_EQ(expected, s);

  EXPECT_EQ(string::create_from_rust(), std::string("hello world from Rust"));
  EXPECT_EQ(string::compute_string_length("hello world"), 11);
}

TEST(StdStringBridging, LayoutCompatStringInOptionalIsCppMovable) {
  std::optional<std::string> opt =
      string::roundtrip_optional_layout_compat_string("hello world");
  ASSERT_TRUE(opt.has_value());
  EXPECT_EQ(*opt, "hello world");
  EXPECT_EQ(string::compute_optional_layout_compat_string_length(opt), 11);
  EXPECT_EQ(string::compute_optional_layout_compat_string_length(std::nullopt),
            0);
}

TEST(StdStringBridging, OptionalStringViewCoexistsWithRsStdNamespace) {
  rs::Option<std::string_view> present =
      string::roundtrip_optional_string_view("hello view");
  ASSERT_TRUE(present.has_value());
  EXPECT_EQ(*present, "hello view");

  rs::Option<std::string_view> absent =
      string::roundtrip_optional_string_view(std::nullopt);
  EXPECT_FALSE(absent.has_value());
}

TEST(StdStringBridging, StringWrapperInRsNamespaceCoexistsWithRsStdNamespace) {
  std::string result =
      rs::string_bridging_test::roundtrip_string_in_rs_namespace(
          "hello from rs namespace");
  EXPECT_EQ(result, "hello from rs namespace");
}

TEST(StdStringBridging, PrioritySetAllFour) {
  // String literal -> &str (tag 1)
  string::AllFourPriority from_lit("hello");
  EXPECT_EQ(from_lit.tag(), 1);
  EXPECT_EQ(from_lit.byte_len(), 5u);

  // std::string_view -> cc_std::std::string_view (tag 2)
  std::string_view sv = "world!";
  string::AllFourPriority from_sv(sv);
  EXPECT_EQ(from_sv.tag(), 2);
  EXPECT_EQ(from_sv.byte_len(), 6u);

  // std::string -> cc_std::std::string_wrapper (tag 3)
  std::string owned = "owned_str";
  string::AllFourPriority from_owned(owned);
  EXPECT_EQ(from_owned.tag(), 3);
  EXPECT_EQ(from_owned.byte_len(), 9u);

  // Byte containers and Crubit byte-slice types -> &[u8] (tag 4)
  std::vector<uint8_t> bytes = {1, 2, 3, 4};
  string::AllFourPriority from_bytes(bytes);
  EXPECT_EQ(from_bytes.tag(), 4);
  EXPECT_EQ(from_bytes.byte_len(), 4u);

  rs::SliceRef<const uint8_t> slice_ref(bytes.data(), bytes.size());
  string::AllFourPriority from_slice_ref(slice_ref);
  EXPECT_EQ(from_slice_ref.tag(), 4);
  EXPECT_EQ(from_slice_ref.byte_len(), 4u);

  rs::SliceRef<uint8_t> mut_slice_ref(bytes.data(), bytes.size());
  string::AllFourPriority from_mut_slice_ref(mut_slice_ref);
  EXPECT_EQ(from_mut_slice_ref.tag(), 4);
  EXPECT_EQ(from_mut_slice_ref.byte_len(), 4u);

  rs::Vec<uint8_t> byte_vec = string::make_byte_vec();
  string::AllFourPriority from_rs_vec(byte_vec);
  EXPECT_EQ(from_rs_vec.tag(), 4);
  EXPECT_EQ(from_rs_vec.byte_len(), 5u);

  rs::SliceBox<uint8_t> byte_box = string::make_byte_box();
  string::AllFourPriority from_rs_box(byte_box);
  EXPECT_EQ(from_rs_box.tag(), 4);
  EXPECT_EQ(from_rs_box.byte_len(), 6u);
}

TEST(StdStringBridging, PrioritySetStrStringAndBytes) {
  // Without a separate string_view overload, both string literals and
  // std::string_view route to &str (tag 1), while std::string routes to
  // string_wrapper (tag 3) and byte containers/slices route to &[u8] (tag 4).
  string::StrStringAndBytes from_lit("hello");
  EXPECT_EQ(from_lit.tag(), 1);
  EXPECT_EQ(from_lit.byte_len(), 5u);

  constexpr std::string_view sv = "world!";
  string::StrStringAndBytes from_sv(sv);
  EXPECT_EQ(from_sv.tag(), 1);
  EXPECT_EQ(from_sv.byte_len(), 6u);

  std::string owned = "owned_str";
  string::StrStringAndBytes from_owned(owned);
  EXPECT_EQ(from_owned.tag(), 3);
  EXPECT_EQ(from_owned.byte_len(), 9u);

  std::vector<uint8_t> bytes = {1, 2, 3, 4};
  string::StrStringAndBytes from_bytes(bytes);
  EXPECT_EQ(from_bytes.tag(), 4);
  EXPECT_EQ(from_bytes.byte_len(), 4u);

  rs::SliceRef<const uint8_t> slice_ref(bytes.data(), bytes.size());
  string::StrStringAndBytes from_slice_ref(slice_ref);
  EXPECT_EQ(from_slice_ref.tag(), 4);
  EXPECT_EQ(from_slice_ref.byte_len(), 4u);

  rs::Vec<uint8_t> byte_vec = string::make_byte_vec();
  string::StrStringAndBytes from_rs_vec(byte_vec);
  EXPECT_EQ(from_rs_vec.tag(), 4);
  EXPECT_EQ(from_rs_vec.byte_len(), 5u);

  rs::SliceBox<uint8_t> byte_box = string::make_byte_box();
  string::StrStringAndBytes from_rs_box(byte_box);
  EXPECT_EQ(from_rs_box.tag(), 4);
  EXPECT_EQ(from_rs_box.byte_len(), 6u);
}

TEST(StdStringBridging, ExplicitLifetimeStringRefIsPointerNotConstrained) {
  string::StrAndExplicitStringPtr from_lit("hello");
  EXPECT_EQ(from_lit.tag(), 1);
  EXPECT_EQ(from_lit.byte_len(), 5u);

  std::string owned = "pointer_str";
  string::StrAndExplicitStringPtr from_ptr(&owned);
  EXPECT_EQ(from_ptr.tag(), 2);
  EXPECT_EQ(from_ptr.byte_len(), 11u);
}

}  // namespace
}  // namespace crubit
