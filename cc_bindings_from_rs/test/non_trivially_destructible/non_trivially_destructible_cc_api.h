// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

// Automatically @generated C++ bindings for the following Rust crate:
// non_trivially_destructible_golden

// clang-format off
#ifndef CC_BINDINGS_FROM_RS_TEST_NON_TRIVIALLY_DESTRUCTIBLE_NON_TRIVIALLY_DESTRUCTIBLE_GOLDEN
#define CC_BINDINGS_FROM_RS_TEST_NON_TRIVIALLY_DESTRUCTIBLE_NON_TRIVIALLY_DESTRUCTIBLE_GOLDEN

#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Wreturn-type-c-linkage"
#pragma clang diagnostic ignored "-Wunused-private-field"
#pragma clang diagnostic ignored "-Wdeprecated-declarations"
#pragma clang diagnostic ignored "-Wignored-attributes"
#pragma clang diagnostic ignored "-Wshadow"
#include "support/annotations_internal.h"
#include "support/internal/memswap.h"
#include "support/internal/slot.h"

#include <cstddef>
#include <cstdint>
#include <cstring>
#include <utility>

#pragma clang assume_nonnull begin

namespace non_trivially_destructible {

struct
    CRUBIT_INTERNAL_RUST_TYPE(
        ":: non_trivially_destructible_golden :: "
        "NonTriviallyDestructable") alignas(4) [[clang::trivial_abi]]
    NonTriviallyDestructable final {
 public:
  // Type is not a C++ aggregate: Type implements `Drop`

  // Default::default
  NonTriviallyDestructable();

  // Drop::drop
  ~NonTriviallyDestructable();

  NonTriviallyDestructable(NonTriviallyDestructable&&) noexcept;
  ::non_trivially_destructible::NonTriviallyDestructable& operator=(
      NonTriviallyDestructable&&) noexcept;

  // Clone::clone
  NonTriviallyDestructable(const NonTriviallyDestructable&) noexcept;

  // Clone::clone_from
  ::non_trivially_destructible::NonTriviallyDestructable& operator=(
      const NonTriviallyDestructable&) noexcept;

  NonTriviallyDestructable(::crubit::UnsafeRelocateTag,
                           NonTriviallyDestructable&& value);

  union {
    ::std::int32_t field;
  };

 private:
  static void __crubit_field_offset_assertions();
};

::non_trivially_destructible::NonTriviallyDestructable return_by_value();

void take_by_value(::non_trivially_destructible::NonTriviallyDestructable _x);

static_assert(
    sizeof(::non_trivially_destructible::NonTriviallyDestructable) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::non_trivially_destructible::NonTriviallyDestructable) == 4,
    "Verify that ADT layout didn't change since this header got generated");
namespace __crubit_internal {
extern "C" void
__crubit_thunk_Default_udefault_unon_utrivially_udestructible_ugolden_x0000003a_x0000003aNonTriviallyDestructable(
    CRUBIT_INTERNAL_NOESCAPE::non_trivially_destructible::
        NonTriviallyDestructable* __ret_ptr);
}
inline ::non_trivially_destructible::NonTriviallyDestructable::
    NonTriviallyDestructable() {
  __crubit_internal::
      __crubit_thunk_Default_udefault_unon_utrivially_udestructible_ugolden_x0000003a_x0000003aNonTriviallyDestructable(
          this);
}
namespace __crubit_internal {
extern "C" void
__crubit_thunk_Drop_udrop_unon_utrivially_udestructible_ugolden_x0000003a_x0000003aNonTriviallyDestructable(
    ::non_trivially_destructible::NonTriviallyDestructable&);
}
inline ::non_trivially_destructible::NonTriviallyDestructable::
    ~NonTriviallyDestructable() {
  __crubit_internal::
      __crubit_thunk_Drop_udrop_unon_utrivially_udestructible_ugolden_x0000003a_x0000003aNonTriviallyDestructable(
          *this);
}
inline ::non_trivially_destructible::NonTriviallyDestructable::
    NonTriviallyDestructable(NonTriviallyDestructable&& other) noexcept
    : NonTriviallyDestructable() {
  *this = ::std::move(other);
}
inline ::non_trivially_destructible::NonTriviallyDestructable& ::
non_trivially_destructible::NonTriviallyDestructable::operator=(
    NonTriviallyDestructable&& other) noexcept {
  crubit::MemSwap(*this, other);
  return *this;
}
namespace __crubit_internal {
extern "C" void
__crubit_thunk_Clone_uclone_unon_utrivially_udestructible_ugolden_x0000003a_x0000003aNonTriviallyDestructable(
    ::non_trivially_destructible::NonTriviallyDestructable const&,
    CRUBIT_INTERNAL_NOESCAPE::non_trivially_destructible::
        NonTriviallyDestructable* __ret_ptr);
}
namespace __crubit_internal {
extern "C" void
__crubit_thunk_Clone_uclone_ufrom_unon_utrivially_udestructible_ugolden_x0000003a_x0000003aNonTriviallyDestructable(
    ::non_trivially_destructible::NonTriviallyDestructable&,
    ::non_trivially_destructible::NonTriviallyDestructable const&);
}
inline ::non_trivially_destructible::NonTriviallyDestructable::
    NonTriviallyDestructable(const NonTriviallyDestructable& other) noexcept {
  __crubit_internal::
      __crubit_thunk_Clone_uclone_unon_utrivially_udestructible_ugolden_x0000003a_x0000003aNonTriviallyDestructable(
          other, this);
}
inline ::non_trivially_destructible::NonTriviallyDestructable& ::
non_trivially_destructible::NonTriviallyDestructable::operator=(
    const NonTriviallyDestructable& other) noexcept {
  if (this != &other) {
    __crubit_internal::
        __crubit_thunk_Clone_uclone_ufrom_unon_utrivially_udestructible_ugolden_x0000003a_x0000003aNonTriviallyDestructable(
            *this, other);
  }
  return *this;
}
inline ::non_trivially_destructible::NonTriviallyDestructable::
    NonTriviallyDestructable(::crubit::UnsafeRelocateTag,
                             NonTriviallyDestructable&& value) {
  ::std::memcpy(this, &value, sizeof(value));
}
inline void ::non_trivially_destructible::NonTriviallyDestructable::
    __crubit_field_offset_assertions() {
  using __crubit_assert_type =
      ::non_trivially_destructible::NonTriviallyDestructable;
  static_assert(0 == offsetof(__crubit_assert_type, field));
}
namespace __crubit_internal {
extern "C" void __crubit_thunk_return_uby_uvalue(
    CRUBIT_INTERNAL_NOESCAPE::non_trivially_destructible::
        NonTriviallyDestructable* __ret_ptr);
}
inline ::non_trivially_destructible::NonTriviallyDestructable
return_by_value() {
  crubit::Slot<::non_trivially_destructible::NonTriviallyDestructable>
      __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::__crubit_thunk_return_uby_uvalue(__return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}

namespace __crubit_internal {
extern "C" void __crubit_thunk_take_uby_uvalue(
    ::non_trivially_destructible::NonTriviallyDestructable*);
}
inline void take_by_value(
    ::non_trivially_destructible::NonTriviallyDestructable _x) {
  crubit::Slot _x_slot((::std::move(_x)));
  return __crubit_internal::__crubit_thunk_take_uby_uvalue(_x_slot.Get());
}

}

#pragma clang assume_nonnull end

#pragma clang diagnostic pop
#endif  // CC_BINDINGS_FROM_RS_TEST_NON_TRIVIALLY_DESTRUCTIBLE_NON_TRIVIALLY_DESTRUCTIBLE_GOLDEN
