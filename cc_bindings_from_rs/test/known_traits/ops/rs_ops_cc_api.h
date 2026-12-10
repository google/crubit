// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

// Automatically @generated C++ bindings for the following Rust crate:
// rs_ops_golden

// clang-format off
#ifndef CC_BINDINGS_FROM_RS_TEST_KNOWN_TRAITS_OPS_RS_OPS_GOLDEN
#define CC_BINDINGS_FROM_RS_TEST_KNOWN_TRAITS_OPS_RS_OPS_GOLDEN

#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Wreturn-type-c-linkage"
#pragma clang diagnostic ignored "-Wunused-private-field"
#pragma clang diagnostic ignored "-Wdeprecated-declarations"
#pragma clang diagnostic ignored "-Wignored-attributes"
#pragma clang diagnostic ignored "-Wshadow"
#include "support/annotations_internal.h"
#include "support/internal/slot.h"
#include "support/rs/traits.h"

#include <cstddef>
#include <cstdint>
#include <type_traits>
#include <utility>

#include "support/rs_std/rs_core.h"

#pragma clang assume_nonnull begin

namespace rs_ops {

//  Exercises operator impls whose `Self` type is a *reference* to the ADT.
//
//  `MyBorrowedInt` does intentially no derive `Copy`.
struct CRUBIT_INTERNAL_RUST_TYPE(":: rs_ops_golden :: MyBorrowedInt")
    [[clang::trivial_abi]] MyBorrowedInt final {
 public:
  static ::rs_ops::MyBorrowedInt new_(::std::int32_t value);

  bool operator==(::rs_ops::MyBorrowedInt const& other) const;

  ::rs_ops::MyBorrowedInt operator+(::rs_ops::MyBorrowedInt const& rhs) const;

  ::rs_ops::MyBorrowedInt operator-() const;

  ::rs_ops::MyBorrowedInt operator<<(::std::int32_t rhs) const;

  ::std::int32_t value{};

 private:
  static void __crubit_field_offset_assertions();
};

struct CRUBIT_INTERNAL_RUST_TYPE(":: rs_ops_golden :: MyInt")
    [[clang::trivial_abi]] MyInt final {
 public:
  static ::rs_ops::MyInt new_(::std::int32_t value);

  bool operator==(::rs_ops::MyInt const& other) const;

  ::rs_ops::MyInt operator+(::rs_ops::MyInt rhs) const;

  void operator+=(::rs_ops::MyInt rhs);

  ::rs_ops::MyInt operator&(::rs_ops::MyInt rhs) const;

  void operator&=(::rs_ops::MyInt rhs);

  ::rs_ops::MyInt operator|(::rs_ops::MyInt rhs) const;

  void operator|=(::rs_ops::MyInt rhs);

  ::rs_ops::MyInt operator^(::rs_ops::MyInt rhs) const;

  void operator^=(::rs_ops::MyInt rhs);

  ::rs_ops::MyInt operator/(::rs_ops::MyInt rhs) const;

  void operator/=(::rs_ops::MyInt rhs);

  ::rs_ops::MyInt operator*(::rs_ops::MyInt rhs) const;

  void operator*=(::rs_ops::MyInt rhs);

  ::rs_ops::MyInt operator-() const;

  ::rs_ops::MyInt operator!() const;

  ::rs_ops::MyInt operator%(::rs_ops::MyInt rhs) const;

  void operator%=(::rs_ops::MyInt rhs);

  ::rs_ops::MyInt operator<<(::std::int32_t rhs) const;

  void operator<<=(::std::int32_t rhs);

  ::rs_ops::MyInt operator>>(::std::int32_t rhs) const;

  void operator>>=(::std::int32_t rhs);

  ::rs_ops::MyInt operator-(::rs_ops::MyInt rhs) const;

  void operator-=(::rs_ops::MyInt rhs);

  ::std::int32_t value{};

 private:
  static void __crubit_field_offset_assertions();
};

}

template <>
struct ::rs::impl<::rs_ops::MyBorrowedInt, ::rs::core::cmp::Eq> {
  static constexpr bool kIsImplemented = true;
};

template <>
struct ::rs::impl<::rs_ops::MyBorrowedInt, ::rs::core::fmt::Debug> {
  static constexpr bool kIsImplemented = true;

  // Error generating bindings for associated function
  // `<rs_ops_golden::MyBorrowedInt as std::fmt::Debug>::fmt`: Error formatting
  // function return type `std::result::Result<(), std::fmt::Error>`: Failed to
  // format type for the definition of `std::fmt::Error`: Zero-sized types
  // (ZSTs) are not supported (b/258259459)
};

template <>
struct ::rs::impl<::rs_ops::MyInt, ::rs::core::cmp::Eq> {
  static constexpr bool kIsImplemented = true;
};

template <>
struct ::rs::impl<::rs_ops::MyInt, ::rs::core::fmt::Debug> {
  static constexpr bool kIsImplemented = true;

  // Error generating bindings for associated function `<rs_ops_golden::MyInt as
  // std::fmt::Debug>::fmt`: Error formatting function return type
  // `std::result::Result<(), std::fmt::Error>`: Failed to format type for the
  // definition of `std::fmt::Error`: Zero-sized types (ZSTs) are not supported
  // (b/258259459)
};

namespace rs_ops {

static_assert(
    sizeof(::rs_ops::MyBorrowedInt) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::rs_ops::MyBorrowedInt) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(::std::is_trivially_destructible_v<::rs_ops::MyBorrowedInt>);
static_assert(
    ::std::is_trivially_move_constructible_v<::rs_ops::MyBorrowedInt>);
static_assert(::std::is_trivially_move_assignable_v<::rs_ops::MyBorrowedInt>);
namespace __crubit_internal {
extern "C" void __crubit_thunk_new(
    ::std::int32_t, CRUBIT_INTERNAL_NOESCAPE::rs_ops::MyBorrowedInt* __ret_ptr);
}
inline ::rs_ops::MyBorrowedInt(MyBorrowedInt::new_)(::std::int32_t value) {
  crubit::Slot<::rs_ops::MyBorrowedInt> __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::__crubit_thunk_new(value, __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}

namespace __crubit_internal {
extern "C" bool
__crubit_thunk_PartialEq_ueq_urs_uops_ugolden_x0000003a_x0000003aMyBorrowedInt_urs_uops_ugolden_x0000003a_x0000003aMyBorrowedInt(
    ::rs_ops::MyBorrowedInt const&, ::rs_ops::MyBorrowedInt const&);
}
inline bool(MyBorrowedInt::operator==)(
    ::rs_ops::MyBorrowedInt const& other) const {
  auto&& self = *this;
  return __crubit_internal::
      __crubit_thunk_PartialEq_ueq_urs_uops_ugolden_x0000003a_x0000003aMyBorrowedInt_urs_uops_ugolden_x0000003a_x0000003aMyBorrowedInt(
          self, other);
}

namespace __crubit_internal {
extern "C" void
__crubit_thunk_Add_uadd_u_x00000026rs_uops_ugolden_x0000003a_x0000003aMyBorrowedInt_u_x00000026rs_uops_ugolden_x0000003a_x0000003aMyBorrowedInt_u_x00000027_u_u_x00000027_u(
    ::rs_ops::MyBorrowedInt const&, ::rs_ops::MyBorrowedInt const&,
    CRUBIT_INTERNAL_NOESCAPE::rs_ops::MyBorrowedInt* __ret_ptr);
}
inline ::rs_ops::MyBorrowedInt(MyBorrowedInt::operator+)(
    ::rs_ops::MyBorrowedInt const& rhs) const {
  auto&& self = *this;
  crubit::Slot<::rs_ops::MyBorrowedInt> __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::
      __crubit_thunk_Add_uadd_u_x00000026rs_uops_ugolden_x0000003a_x0000003aMyBorrowedInt_u_x00000026rs_uops_ugolden_x0000003a_x0000003aMyBorrowedInt_u_x00000027_u_u_x00000027_u(
          self, rhs, __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}

namespace __crubit_internal {
extern "C" void
__crubit_thunk_Neg_uneg_u_x00000026rs_uops_ugolden_x0000003a_x0000003aMyBorrowedInt_u_x00000027_u(
    ::rs_ops::MyBorrowedInt const&,
    CRUBIT_INTERNAL_NOESCAPE::rs_ops::MyBorrowedInt* __ret_ptr);
}
inline ::rs_ops::MyBorrowedInt(MyBorrowedInt::operator-)() const {
  auto&& self = *this;
  crubit::Slot<::rs_ops::MyBorrowedInt> __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::
      __crubit_thunk_Neg_uneg_u_x00000026rs_uops_ugolden_x0000003a_x0000003aMyBorrowedInt_u_x00000027_u(
          self, __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}

namespace __crubit_internal {
extern "C" void
__crubit_thunk_Shl_ushl_u_x00000026rs_uops_ugolden_x0000003a_x0000003aMyBorrowedInt_ui32_u_x00000027_u(
    ::rs_ops::MyBorrowedInt const&, ::std::int32_t,
    CRUBIT_INTERNAL_NOESCAPE::rs_ops::MyBorrowedInt* __ret_ptr);
}
inline ::rs_ops::MyBorrowedInt(MyBorrowedInt::operator<<)(
    ::std::int32_t rhs) const {
  auto&& self = *this;
  crubit::Slot<::rs_ops::MyBorrowedInt> __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::
      __crubit_thunk_Shl_ushl_u_x00000026rs_uops_ugolden_x0000003a_x0000003aMyBorrowedInt_ui32_u_x00000027_u(
          self, rhs, __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}
inline void ::rs_ops::MyBorrowedInt::__crubit_field_offset_assertions() {
  using __crubit_assert_type = ::rs_ops::MyBorrowedInt;
  static_assert(0 == offsetof(__crubit_assert_type, value));
}
static_assert(
    sizeof(::rs_ops::MyInt) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::rs_ops::MyInt) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(::std::is_trivially_destructible_v<::rs_ops::MyInt>);
static_assert(::std::is_trivially_move_constructible_v<::rs_ops::MyInt>);
static_assert(::std::is_trivially_move_assignable_v<::rs_ops::MyInt>);
static_assert(::std::is_trivially_copy_constructible_v<::rs_ops::MyInt>);
static_assert(::std::is_trivially_copy_assignable_v<::rs_ops::MyInt>);
namespace __crubit_internal {
extern "C" void __crubit_thunk_new(
    ::std::int32_t, CRUBIT_INTERNAL_NOESCAPE::rs_ops::MyInt* __ret_ptr);
}
inline ::rs_ops::MyInt(MyInt::new_)(::std::int32_t value) {
  crubit::Slot<::rs_ops::MyInt> __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::__crubit_thunk_new(value, __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}

namespace __crubit_internal {
extern "C" bool
__crubit_thunk_PartialEq_ueq_urs_uops_ugolden_x0000003a_x0000003aMyInt_urs_uops_ugolden_x0000003a_x0000003aMyInt(
    ::rs_ops::MyInt const&, ::rs_ops::MyInt const&);
}
inline bool(MyInt::operator==)(::rs_ops::MyInt const& other) const {
  auto&& self = *this;
  return __crubit_internal::
      __crubit_thunk_PartialEq_ueq_urs_uops_ugolden_x0000003a_x0000003aMyInt_urs_uops_ugolden_x0000003a_x0000003aMyInt(
          self, other);
}

namespace __crubit_internal {
extern "C" void
__crubit_thunk_Add_uadd_urs_uops_ugolden_x0000003a_x0000003aMyInt_urs_uops_ugolden_x0000003a_x0000003aMyInt(
    ::rs_ops::MyInt*, ::rs_ops::MyInt*,
    CRUBIT_INTERNAL_NOESCAPE::rs_ops::MyInt* __ret_ptr);
}
inline ::rs_ops::MyInt(MyInt::operator+)(::rs_ops::MyInt rhs) const {
  auto& self = const_cast<::std::remove_cvref_t<decltype(*this)>&>(*this);
  crubit::Slot<::rs_ops::MyInt> __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::
      __crubit_thunk_Add_uadd_urs_uops_ugolden_x0000003a_x0000003aMyInt_urs_uops_ugolden_x0000003a_x0000003aMyInt(
          &self, &rhs, __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}

namespace __crubit_internal {
extern "C" void
__crubit_thunk_AddAssign_uadd_uassign_urs_uops_ugolden_x0000003a_x0000003aMyInt_urs_uops_ugolden_x0000003a_x0000003aMyInt(
    ::rs_ops::MyInt&, ::rs_ops::MyInt*);
}
inline void(MyInt::operator+=)(::rs_ops::MyInt rhs) {
  auto&& self = *this;
  return __crubit_internal::
      __crubit_thunk_AddAssign_uadd_uassign_urs_uops_ugolden_x0000003a_x0000003aMyInt_urs_uops_ugolden_x0000003a_x0000003aMyInt(
          self, &rhs);
}

namespace __crubit_internal {
extern "C" void
__crubit_thunk_BitAnd_ubitand_urs_uops_ugolden_x0000003a_x0000003aMyInt_urs_uops_ugolden_x0000003a_x0000003aMyInt(
    ::rs_ops::MyInt*, ::rs_ops::MyInt*,
    CRUBIT_INTERNAL_NOESCAPE::rs_ops::MyInt* __ret_ptr);
}
inline ::rs_ops::MyInt(MyInt::operator&)(::rs_ops::MyInt rhs) const {
  auto& self = const_cast<::std::remove_cvref_t<decltype(*this)>&>(*this);
  crubit::Slot<::rs_ops::MyInt> __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::
      __crubit_thunk_BitAnd_ubitand_urs_uops_ugolden_x0000003a_x0000003aMyInt_urs_uops_ugolden_x0000003a_x0000003aMyInt(
          &self, &rhs, __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}

namespace __crubit_internal {
extern "C" void
__crubit_thunk_BitAndAssign_ubitand_uassign_urs_uops_ugolden_x0000003a_x0000003aMyInt_urs_uops_ugolden_x0000003a_x0000003aMyInt(
    ::rs_ops::MyInt&, ::rs_ops::MyInt*);
}
inline void(MyInt::operator&=)(::rs_ops::MyInt rhs) {
  auto&& self = *this;
  return __crubit_internal::
      __crubit_thunk_BitAndAssign_ubitand_uassign_urs_uops_ugolden_x0000003a_x0000003aMyInt_urs_uops_ugolden_x0000003a_x0000003aMyInt(
          self, &rhs);
}

namespace __crubit_internal {
extern "C" void
__crubit_thunk_BitOr_ubitor_urs_uops_ugolden_x0000003a_x0000003aMyInt_urs_uops_ugolden_x0000003a_x0000003aMyInt(
    ::rs_ops::MyInt*, ::rs_ops::MyInt*,
    CRUBIT_INTERNAL_NOESCAPE::rs_ops::MyInt* __ret_ptr);
}
inline ::rs_ops::MyInt(MyInt::operator|)(::rs_ops::MyInt rhs) const {
  auto& self = const_cast<::std::remove_cvref_t<decltype(*this)>&>(*this);
  crubit::Slot<::rs_ops::MyInt> __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::
      __crubit_thunk_BitOr_ubitor_urs_uops_ugolden_x0000003a_x0000003aMyInt_urs_uops_ugolden_x0000003a_x0000003aMyInt(
          &self, &rhs, __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}

namespace __crubit_internal {
extern "C" void
__crubit_thunk_BitOrAssign_ubitor_uassign_urs_uops_ugolden_x0000003a_x0000003aMyInt_urs_uops_ugolden_x0000003a_x0000003aMyInt(
    ::rs_ops::MyInt&, ::rs_ops::MyInt*);
}
inline void(MyInt::operator|=)(::rs_ops::MyInt rhs) {
  auto&& self = *this;
  return __crubit_internal::
      __crubit_thunk_BitOrAssign_ubitor_uassign_urs_uops_ugolden_x0000003a_x0000003aMyInt_urs_uops_ugolden_x0000003a_x0000003aMyInt(
          self, &rhs);
}

namespace __crubit_internal {
extern "C" void
__crubit_thunk_BitXor_ubitxor_urs_uops_ugolden_x0000003a_x0000003aMyInt_urs_uops_ugolden_x0000003a_x0000003aMyInt(
    ::rs_ops::MyInt*, ::rs_ops::MyInt*,
    CRUBIT_INTERNAL_NOESCAPE::rs_ops::MyInt* __ret_ptr);
}
inline ::rs_ops::MyInt(MyInt::operator^)(::rs_ops::MyInt rhs) const {
  auto& self = const_cast<::std::remove_cvref_t<decltype(*this)>&>(*this);
  crubit::Slot<::rs_ops::MyInt> __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::
      __crubit_thunk_BitXor_ubitxor_urs_uops_ugolden_x0000003a_x0000003aMyInt_urs_uops_ugolden_x0000003a_x0000003aMyInt(
          &self, &rhs, __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}

namespace __crubit_internal {
extern "C" void
__crubit_thunk_BitXorAssign_ubitxor_uassign_urs_uops_ugolden_x0000003a_x0000003aMyInt_urs_uops_ugolden_x0000003a_x0000003aMyInt(
    ::rs_ops::MyInt&, ::rs_ops::MyInt*);
}
inline void(MyInt::operator^=)(::rs_ops::MyInt rhs) {
  auto&& self = *this;
  return __crubit_internal::
      __crubit_thunk_BitXorAssign_ubitxor_uassign_urs_uops_ugolden_x0000003a_x0000003aMyInt_urs_uops_ugolden_x0000003a_x0000003aMyInt(
          self, &rhs);
}

namespace __crubit_internal {
extern "C" void
__crubit_thunk_Div_udiv_urs_uops_ugolden_x0000003a_x0000003aMyInt_urs_uops_ugolden_x0000003a_x0000003aMyInt(
    ::rs_ops::MyInt*, ::rs_ops::MyInt*,
    CRUBIT_INTERNAL_NOESCAPE::rs_ops::MyInt* __ret_ptr);
}
inline ::rs_ops::MyInt(MyInt::operator/)(::rs_ops::MyInt rhs) const {
  auto& self = const_cast<::std::remove_cvref_t<decltype(*this)>&>(*this);
  crubit::Slot<::rs_ops::MyInt> __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::
      __crubit_thunk_Div_udiv_urs_uops_ugolden_x0000003a_x0000003aMyInt_urs_uops_ugolden_x0000003a_x0000003aMyInt(
          &self, &rhs, __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}

namespace __crubit_internal {
extern "C" void
__crubit_thunk_DivAssign_udiv_uassign_urs_uops_ugolden_x0000003a_x0000003aMyInt_urs_uops_ugolden_x0000003a_x0000003aMyInt(
    ::rs_ops::MyInt&, ::rs_ops::MyInt*);
}
inline void(MyInt::operator/=)(::rs_ops::MyInt rhs) {
  auto&& self = *this;
  return __crubit_internal::
      __crubit_thunk_DivAssign_udiv_uassign_urs_uops_ugolden_x0000003a_x0000003aMyInt_urs_uops_ugolden_x0000003a_x0000003aMyInt(
          self, &rhs);
}

namespace __crubit_internal {
extern "C" void
__crubit_thunk_Mul_umul_urs_uops_ugolden_x0000003a_x0000003aMyInt_urs_uops_ugolden_x0000003a_x0000003aMyInt(
    ::rs_ops::MyInt*, ::rs_ops::MyInt*,
    CRUBIT_INTERNAL_NOESCAPE::rs_ops::MyInt* __ret_ptr);
}
inline ::rs_ops::MyInt(MyInt::operator*)(::rs_ops::MyInt rhs) const {
  auto& self = const_cast<::std::remove_cvref_t<decltype(*this)>&>(*this);
  crubit::Slot<::rs_ops::MyInt> __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::
      __crubit_thunk_Mul_umul_urs_uops_ugolden_x0000003a_x0000003aMyInt_urs_uops_ugolden_x0000003a_x0000003aMyInt(
          &self, &rhs, __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}

namespace __crubit_internal {
extern "C" void
__crubit_thunk_MulAssign_umul_uassign_urs_uops_ugolden_x0000003a_x0000003aMyInt_urs_uops_ugolden_x0000003a_x0000003aMyInt(
    ::rs_ops::MyInt&, ::rs_ops::MyInt*);
}
inline void(MyInt::operator*=)(::rs_ops::MyInt rhs) {
  auto&& self = *this;
  return __crubit_internal::
      __crubit_thunk_MulAssign_umul_uassign_urs_uops_ugolden_x0000003a_x0000003aMyInt_urs_uops_ugolden_x0000003a_x0000003aMyInt(
          self, &rhs);
}

namespace __crubit_internal {
extern "C" void
__crubit_thunk_Neg_uneg_urs_uops_ugolden_x0000003a_x0000003aMyInt(
    ::rs_ops::MyInt*, CRUBIT_INTERNAL_NOESCAPE::rs_ops::MyInt* __ret_ptr);
}
inline ::rs_ops::MyInt(MyInt::operator-)() const {
  auto& self = const_cast<::std::remove_cvref_t<decltype(*this)>&>(*this);
  crubit::Slot<::rs_ops::MyInt> __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::
      __crubit_thunk_Neg_uneg_urs_uops_ugolden_x0000003a_x0000003aMyInt(
          &self, __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}

namespace __crubit_internal {
extern "C" void
__crubit_thunk_Not_unot_urs_uops_ugolden_x0000003a_x0000003aMyInt(
    ::rs_ops::MyInt*, CRUBIT_INTERNAL_NOESCAPE::rs_ops::MyInt* __ret_ptr);
}
inline ::rs_ops::MyInt(MyInt::operator!)() const {
  auto& self = const_cast<::std::remove_cvref_t<decltype(*this)>&>(*this);
  crubit::Slot<::rs_ops::MyInt> __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::
      __crubit_thunk_Not_unot_urs_uops_ugolden_x0000003a_x0000003aMyInt(
          &self, __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}

namespace __crubit_internal {
extern "C" void
__crubit_thunk_Rem_urem_urs_uops_ugolden_x0000003a_x0000003aMyInt_urs_uops_ugolden_x0000003a_x0000003aMyInt(
    ::rs_ops::MyInt*, ::rs_ops::MyInt*,
    CRUBIT_INTERNAL_NOESCAPE::rs_ops::MyInt* __ret_ptr);
}
inline ::rs_ops::MyInt(MyInt::operator%)(::rs_ops::MyInt rhs) const {
  auto& self = const_cast<::std::remove_cvref_t<decltype(*this)>&>(*this);
  crubit::Slot<::rs_ops::MyInt> __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::
      __crubit_thunk_Rem_urem_urs_uops_ugolden_x0000003a_x0000003aMyInt_urs_uops_ugolden_x0000003a_x0000003aMyInt(
          &self, &rhs, __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}

namespace __crubit_internal {
extern "C" void
__crubit_thunk_RemAssign_urem_uassign_urs_uops_ugolden_x0000003a_x0000003aMyInt_urs_uops_ugolden_x0000003a_x0000003aMyInt(
    ::rs_ops::MyInt&, ::rs_ops::MyInt*);
}
inline void(MyInt::operator%=)(::rs_ops::MyInt rhs) {
  auto&& self = *this;
  return __crubit_internal::
      __crubit_thunk_RemAssign_urem_uassign_urs_uops_ugolden_x0000003a_x0000003aMyInt_urs_uops_ugolden_x0000003a_x0000003aMyInt(
          self, &rhs);
}

namespace __crubit_internal {
extern "C" void
__crubit_thunk_Shl_ushl_urs_uops_ugolden_x0000003a_x0000003aMyInt_ui32(
    ::rs_ops::MyInt*, ::std::int32_t,
    CRUBIT_INTERNAL_NOESCAPE::rs_ops::MyInt* __ret_ptr);
}
inline ::rs_ops::MyInt(MyInt::operator<<)(::std::int32_t rhs) const {
  auto& self = const_cast<::std::remove_cvref_t<decltype(*this)>&>(*this);
  crubit::Slot<::rs_ops::MyInt> __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::
      __crubit_thunk_Shl_ushl_urs_uops_ugolden_x0000003a_x0000003aMyInt_ui32(
          &self, rhs, __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}

namespace __crubit_internal {
extern "C" void
__crubit_thunk_ShlAssign_ushl_uassign_urs_uops_ugolden_x0000003a_x0000003aMyInt_ui32(
    ::rs_ops::MyInt&, ::std::int32_t);
}
inline void(MyInt::operator<<=)(::std::int32_t rhs) {
  auto&& self = *this;
  return __crubit_internal::
      __crubit_thunk_ShlAssign_ushl_uassign_urs_uops_ugolden_x0000003a_x0000003aMyInt_ui32(
          self, rhs);
}

namespace __crubit_internal {
extern "C" void
__crubit_thunk_Shr_ushr_urs_uops_ugolden_x0000003a_x0000003aMyInt_ui32(
    ::rs_ops::MyInt*, ::std::int32_t,
    CRUBIT_INTERNAL_NOESCAPE::rs_ops::MyInt* __ret_ptr);
}
inline ::rs_ops::MyInt(MyInt::operator>>)(::std::int32_t rhs) const {
  auto& self = const_cast<::std::remove_cvref_t<decltype(*this)>&>(*this);
  crubit::Slot<::rs_ops::MyInt> __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::
      __crubit_thunk_Shr_ushr_urs_uops_ugolden_x0000003a_x0000003aMyInt_ui32(
          &self, rhs, __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}

namespace __crubit_internal {
extern "C" void
__crubit_thunk_ShrAssign_ushr_uassign_urs_uops_ugolden_x0000003a_x0000003aMyInt_ui32(
    ::rs_ops::MyInt&, ::std::int32_t);
}
inline void(MyInt::operator>>=)(::std::int32_t rhs) {
  auto&& self = *this;
  return __crubit_internal::
      __crubit_thunk_ShrAssign_ushr_uassign_urs_uops_ugolden_x0000003a_x0000003aMyInt_ui32(
          self, rhs);
}

namespace __crubit_internal {
extern "C" void
__crubit_thunk_Sub_usub_urs_uops_ugolden_x0000003a_x0000003aMyInt_urs_uops_ugolden_x0000003a_x0000003aMyInt(
    ::rs_ops::MyInt*, ::rs_ops::MyInt*,
    CRUBIT_INTERNAL_NOESCAPE::rs_ops::MyInt* __ret_ptr);
}
inline ::rs_ops::MyInt(MyInt::operator-)(::rs_ops::MyInt rhs) const {
  auto& self = const_cast<::std::remove_cvref_t<decltype(*this)>&>(*this);
  crubit::Slot<::rs_ops::MyInt> __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::
      __crubit_thunk_Sub_usub_urs_uops_ugolden_x0000003a_x0000003aMyInt_urs_uops_ugolden_x0000003a_x0000003aMyInt(
          &self, &rhs, __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}

namespace __crubit_internal {
extern "C" void
__crubit_thunk_SubAssign_usub_uassign_urs_uops_ugolden_x0000003a_x0000003aMyInt_urs_uops_ugolden_x0000003a_x0000003aMyInt(
    ::rs_ops::MyInt&, ::rs_ops::MyInt*);
}
inline void(MyInt::operator-=)(::rs_ops::MyInt rhs) {
  auto&& self = *this;
  return __crubit_internal::
      __crubit_thunk_SubAssign_usub_uassign_urs_uops_ugolden_x0000003a_x0000003aMyInt_urs_uops_ugolden_x0000003a_x0000003aMyInt(
          self, &rhs);
}
inline void ::rs_ops::MyInt::__crubit_field_offset_assertions() {
  using __crubit_assert_type = ::rs_ops::MyInt;
  static_assert(0 == offsetof(__crubit_assert_type, value));
}
}

#pragma clang assume_nonnull end

#pragma clang diagnostic pop
#endif  // CC_BINDINGS_FROM_RS_TEST_KNOWN_TRAITS_OPS_RS_OPS_GOLDEN
