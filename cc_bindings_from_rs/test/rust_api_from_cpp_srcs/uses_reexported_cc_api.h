// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

// Automatically @generated C++ bindings for the following Rust crate:
// uses_reexported_golden

// clang-format off
#ifndef CC_BINDINGS_FROM_RS_TEST_RUST_API_FROM_CPP_SRCS_USES_REEXPORTED_GOLDEN
#define CC_BINDINGS_FROM_RS_TEST_RUST_API_FROM_CPP_SRCS_USES_REEXPORTED_GOLDEN

#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Wreturn-type-c-linkage"
#pragma clang diagnostic ignored "-Wunused-private-field"
#pragma clang diagnostic ignored "-Wdeprecated-declarations"
#pragma clang diagnostic ignored "-Wignored-attributes"
#pragma clang diagnostic ignored "-Wshadow"
#include "support/annotations_internal.h"

#include <cstddef>
#include <cstdint>
#include <type_traits>

#pragma clang assume_nonnull begin

namespace uses_reexported {

struct CRUBIT_INTERNAL_RUST_TYPE(":: uses_reexported_golden :: Reexported")
    [[clang::trivial_abi]] Reexported final {
 public:
  ::std::int32_t value{};

 private:
  static void __crubit_field_offset_assertions();
};

//  Gets C++ bindings.
::std::int32_t reexported_value(::uses_reexported::Reexported reexported);

// Error generating bindings for function
// `uses_reexported_golden::takes_reexported`: Error handling parameter #0 of
// type `cc_type::__crubit_mod_0::RustOnly`: `cc_type::__crubit_mod_0::RustOnly`
// does not receive bindings because it is defined in an additional Rust source
// on a `rust_api_from_cpp` rule. See
// crubit.rs/cpp/best_practices#types-in-srcs-do-not-receive-cpp-bindings.

static_assert(
    sizeof(::uses_reexported::Reexported) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::uses_reexported::Reexported) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    ::std::is_trivially_destructible_v<::uses_reexported::Reexported>);
static_assert(
    ::std::is_trivially_move_constructible_v<::uses_reexported::Reexported>);
static_assert(
    ::std::is_trivially_move_assignable_v<::uses_reexported::Reexported>);
static_assert(
    ::std::is_trivially_copy_constructible_v<::uses_reexported::Reexported>);
static_assert(
    ::std::is_trivially_copy_assignable_v<::uses_reexported::Reexported>);
inline void ::uses_reexported::Reexported::__crubit_field_offset_assertions() {
  using __crubit_assert_type = ::uses_reexported::Reexported;
  static_assert(0 == offsetof(__crubit_assert_type, value));
}
namespace __crubit_internal {
extern "C" ::std::int32_t __crubit_thunk_reexported_uvalue(
    ::uses_reexported::Reexported*);
}
inline ::std::int32_t reexported_value(
    ::uses_reexported::Reexported reexported) {
  return __crubit_internal::__crubit_thunk_reexported_uvalue(&reexported);
}

}

#pragma clang assume_nonnull end

#pragma clang diagnostic pop
#endif  // CC_BINDINGS_FROM_RS_TEST_RUST_API_FROM_CPP_SRCS_USES_REEXPORTED_GOLDEN
