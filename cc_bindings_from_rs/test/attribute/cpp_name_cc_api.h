// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

// Automatically @generated C++ bindings for the following Rust crate:
// cpp_name_golden

// clang-format off
#ifndef CC_BINDINGS_FROM_RS_TEST_ATTRIBUTE_CPP_NAME_GOLDEN
#define CC_BINDINGS_FROM_RS_TEST_ATTRIBUTE_CPP_NAME_GOLDEN

#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Wreturn-type-c-linkage"
#pragma clang diagnostic ignored "-Wunused-private-field"
#pragma clang diagnostic ignored "-Wdeprecated-declarations"
#pragma clang diagnostic ignored "-Wignored-attributes"
#pragma clang diagnostic ignored "-Wshadow"
#include "support/annotations_internal.h"
#include "support/internal/slot.h"

#include <cstddef>
#include <cstdint>
#include <type_traits>
#include <utility>

#pragma clang assume_nonnull begin

namespace cpp_name {

// CRUBIT_ANNOTATE: cpp_enum=enum class
enum class CRUBIT_INTERNAL_RUST_TYPE(
    ":: cpp_name_golden :: Color") Color : ::std::int32_t {
  kRed = INT32_C(1),
};

// CRUBIT_ANNOTATE: cpp_name=Replaced
struct CRUBIT_INTERNAL_RUST_TYPE(":: cpp_name_golden :: Original")
    [[clang::trivial_abi]] Replaced final {
 public:
  static constexpr ::std::int32_t kAssoc = INT32_C(7);
  static const ::cpp_name::Replaced kDefault;

  // CRUBIT_ANNOTATE: cpp_name=create
  static ::cpp_name::Replaced create();

  ::std::int32_t x{};

 private:
  static void __crubit_field_offset_assertions();
};
static constexpr ::std::int32_t kTopLevel = INT32_C(42);
static_assert(
    sizeof(::cpp_name::Replaced) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::cpp_name::Replaced) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(::std::is_trivially_destructible_v<::cpp_name::Replaced>);
static_assert(::std::is_trivially_move_constructible_v<::cpp_name::Replaced>);
static_assert(::std::is_trivially_move_assignable_v<::cpp_name::Replaced>);
constexpr ::cpp_name::Replaced(::cpp_name::Replaced::kDefault) =
    ::cpp_name::Replaced{.x = INT32_C(42)};
namespace __crubit_internal {
extern "C" void __crubit_thunk_new(::cpp_name::Replaced* __ret_ptr);
}
inline ::cpp_name::Replaced(Replaced::create)() {
  crubit::Slot<::cpp_name::Replaced> __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::__crubit_thunk_new(__return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}
inline void ::cpp_name::Replaced::__crubit_field_offset_assertions() {
  using __crubit_assert_type = ::cpp_name::Replaced;
  static_assert(0 == offsetof(__crubit_assert_type, x));
}
}

#pragma clang assume_nonnull end

#pragma clang diagnostic pop
#endif  // CC_BINDINGS_FROM_RS_TEST_ATTRIBUTE_CPP_NAME_GOLDEN
