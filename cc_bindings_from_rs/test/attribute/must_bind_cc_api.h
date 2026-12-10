// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

// Automatically @generated C++ bindings for the following Rust crate:
// must_bind_golden

// clang-format off
#ifndef CC_BINDINGS_FROM_RS_TEST_ATTRIBUTE_MUST_BIND_GOLDEN
#define CC_BINDINGS_FROM_RS_TEST_ATTRIBUTE_MUST_BIND_GOLDEN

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

namespace must_bind {

// CRUBIT_ANNOTATE: must_bind=
struct CRUBIT_INTERNAL_RUST_TYPE(":: must_bind_golden :: Original")
    [[clang::trivial_abi]] Original final {
 public:
  // CRUBIT_ANNOTATE: must_bind=
  static ::must_bind::Original new_();

  ::std::int32_t x{};

 private:
  static void __crubit_field_offset_assertions();
};

// CRUBIT_ANNOTATE: must_bind=
void bar();

static_assert(
    sizeof(::must_bind::Original) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::must_bind::Original) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(::std::is_trivially_destructible_v<::must_bind::Original>);
static_assert(::std::is_trivially_move_constructible_v<::must_bind::Original>);
static_assert(::std::is_trivially_move_assignable_v<::must_bind::Original>);
namespace __crubit_internal {
extern "C" void __crubit_thunk_new(
    CRUBIT_INTERNAL_NOESCAPE::must_bind::Original* __ret_ptr);
}
inline ::must_bind::Original(Original::new_)() {
  crubit::Slot<::must_bind::Original> __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::__crubit_thunk_new(__return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}
inline void ::must_bind::Original::__crubit_field_offset_assertions() {
  using __crubit_assert_type = ::must_bind::Original;
  static_assert(0 == offsetof(__crubit_assert_type, x));
}
namespace __crubit_internal {
extern "C" void __crubit_thunk_bar();
}
inline void bar() { return __crubit_internal::__crubit_thunk_bar(); }

}

#pragma clang assume_nonnull end

#pragma clang diagnostic pop
#endif  // CC_BINDINGS_FROM_RS_TEST_ATTRIBUTE_MUST_BIND_GOLDEN
