// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

// Automatically @generated C++ bindings for the following Rust crate:
// into_golden

// clang-format off
#ifndef CC_BINDINGS_FROM_RS_TEST_KNOWN_TRAITS_INTO_INTO_GOLDEN
#define CC_BINDINGS_FROM_RS_TEST_KNOWN_TRAITS_INTO_INTO_GOLDEN

#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Wreturn-type-c-linkage"
#pragma clang diagnostic ignored "-Wunused-private-field"
#pragma clang diagnostic ignored "-Wdeprecated-declarations"
#pragma clang diagnostic ignored "-Wignored-attributes"
#pragma clang diagnostic ignored "-Wshadow"
#include "support/annotations_internal.h"
#include "support/internal/slot.h"
#include "support/lifetime_annotations.h"
#include "support/rs/slice_ref.h"
#include "support/rs/str_ref.h"

#include <array>
#include <cstddef>
#include <cstdint>
#include <cstring>
#include <span>
#include <string_view>
#include <type_traits>
#include <utility>

#include "support/rs_std/rs_alloc.h"

#pragma clang assume_nonnull begin

namespace into {
struct LoopB;
// CRUBIT_ANNOTATE: must_bind=
struct CRUBIT_INTERNAL_RUST_TYPE(":: into_golden :: CloneAllocTarget")
    [[clang::trivial_abi]] CloneAllocTarget final {
 public:
  // CRUBIT_ANNOTATE: must_bind=
  ::rs::StrRef get_value() const& $(__anon1) CRUBIT_LIFETIME_BOUND;

  // Constructor from `<into_golden::CloneAllocType as
  // std::convert::Into<into_golden::CloneAllocTarget>>` is suppressed because
  // `CloneAllocTarget` is a C++ aggregate.

  ::rs::alloc::string::String value{};

 private:
  static void __crubit_field_offset_assertions();
};

// CRUBIT_ANNOTATE: must_bind=
struct CRUBIT_INTERNAL_RUST_TYPE(":: into_golden :: CloneAllocType")
    [[clang::trivial_abi]] CloneAllocType final {
 public:
  // CRUBIT_ANNOTATE: must_bind=
  static ::into::CloneAllocType create(::rs::StrRef s);

  // CRUBIT_ANNOTATE: must_bind=
  ::rs::StrRef get_value() const& $(__anon1) CRUBIT_LIFETIME_BOUND;

  explicit operator ::into::CloneAllocTarget();

  ::rs::alloc::string::String value{};

 private:
  static void __crubit_field_offset_assertions();
};

// CRUBIT_ANNOTATE: must_bind=
struct CRUBIT_INTERNAL_RUST_TYPE(":: into_golden :: CloneCopyTarget")
    [[clang::trivial_abi]] CloneCopyTarget final {
 public:
  // Constructor from `<into_golden::CloneCopyType as
  // std::convert::Into<into_golden::CloneCopyTarget>>` is suppressed because
  // `CloneCopyTarget` is a C++ aggregate.

  ::std::int32_t __field0{};

 private:
  static void __crubit_field_offset_assertions();
};

// CRUBIT_ANNOTATE: must_bind=
struct CRUBIT_INTERNAL_RUST_TYPE(":: into_golden :: CloneCopyType")
    [[clang::trivial_abi]] CloneCopyType final {
 public:
  explicit operator ::into::CloneCopyTarget() const;

  ::std::int32_t __field0{};

 private:
  static void __crubit_field_offset_assertions();
};

// CRUBIT_ANNOTATE: must_bind=
struct CRUBIT_INTERNAL_RUST_TYPE(":: into_golden :: CollidingOperators")
    [[clang::trivial_abi]] CollidingOperators final {
 public:
  // Error generating bindings for implementation
  // `<into_golden::CollidingOperators as std::convert::Into<u64>>`: Conversion
  // to `u64` is not supported when conversion to `usize` is implemented as they
  // may overlap in C++.

  explicit operator ::std::uintptr_t();

  ::std::uint64_t __field0{};

 private:
  static void __crubit_field_offset_assertions();
};

// CRUBIT_ANNOTATE: must_bind=
struct CRUBIT_INTERNAL_RUST_TYPE(":: into_golden :: Convert")
    [[clang::trivial_abi]] Convert final {
 public:
  explicit operator ::std::int32_t();

  explicit operator ::std::int64_t();

  explicit operator ::rs::StrRef();

  explicit operator ::std::int16_t();

  // Constructor from `<into_golden::ConvertRef<'_> as
  // std::convert::Into<into_golden::Convert>>` is suppressed because `Convert`
  // is a C++ aggregate.

  ::std::int32_t __field0{};

 private:
  static void __crubit_field_offset_assertions();
};

// CRUBIT_ANNOTATE: must_bind=
struct CRUBIT_INTERNAL_RUST_TYPE(":: into_golden :: ConvertModule")
    [[clang::trivial_abi]] ConvertModule final {
 public:
  explicit operator ::std::int32_t();

  explicit operator ::std::int64_t();

  ::std::int32_t __field0{};

 private:
  static void __crubit_field_offset_assertions();
};

// CRUBIT_ANNOTATE: must_bind=
struct CRUBIT_INTERNAL_RUST_TYPE(":: into_golden :: ConvertRef < { 'a } >")
    $lifetime_params("a") alignas(8) [[clang::trivial_abi]] ConvertRef final {
 public:
  // `into_golden::ConvertRef` doesn't implement the `Default` trait
  ConvertRef() = delete;

  // No custom `Drop` impl and no custom "drop glue" required
  ~ConvertRef() = default;
  ConvertRef(ConvertRef&&) = default;
  ConvertRef& operator=(ConvertRef&&) = default;

  // `into_golden::ConvertRef` doesn't implement the `Clone` trait
  ConvertRef(const ConvertRef&) = delete;
  ConvertRef& operator=(const ConvertRef&) = delete;
  ConvertRef(::crubit::UnsafeRelocateTag, ConvertRef && value);

  // CRUBIT_ANNOTATE: must_bind=
  static ::into::ConvertRef create(::rs::StrRef s);

  // CRUBIT_ANNOTATE: must_bind=
  ::into::Convert transmigrate() &&;

  explicit operator ::rs::StrRef();

  explicit operator ::into::Convert();

 private:
  // Field type has been replaced with a blob of bytes: Field is private
  ::std::array<unsigned char, 16> __field0;

 private:
  static void __crubit_field_offset_assertions();
};

// CRUBIT_ANNOTATE: must_bind=
struct CRUBIT_INTERNAL_RUST_TYPE(":: into_golden :: LoopA")
    [[clang::trivial_abi]] LoopA final {
 public:
  explicit operator ::into::LoopB();

  // Constructor from `<into_golden::LoopB as
  // std::convert::Into<into_golden::LoopA>>` is suppressed because `LoopA` is a
  // C++ aggregate.

  ::std::int32_t __field0{};

 private:
  static void __crubit_field_offset_assertions();
};

// CRUBIT_ANNOTATE: must_bind=
struct CRUBIT_INTERNAL_RUST_TYPE(":: into_golden :: LoopB")
    [[clang::trivial_abi]] LoopB final {
 public:
  explicit operator ::into::LoopA();

  // Constructor from `<into_golden::LoopA as
  // std::convert::Into<into_golden::LoopB>>` is suppressed because `LoopB` is a
  // C++ aggregate.

  ::std::int32_t __field0{};

 private:
  static void __crubit_field_offset_assertions();
};

// CRUBIT_ANNOTATE: must_bind=
struct CRUBIT_INTERNAL_RUST_TYPE(":: into_golden :: NoCloneCopyDropTarget")
    [[clang::trivial_abi]] NoCloneCopyDropTarget final {
 public:
  // Constructor from `<into_golden::NoCloneCopyDropType as
  // std::convert::Into<into_golden::NoCloneCopyDropTarget>>` is suppressed
  // because `NoCloneCopyDropTarget` is a C++ aggregate.

  ::std::int32_t __field0{};

 private:
  static void __crubit_field_offset_assertions();
};

// CRUBIT_ANNOTATE: must_bind=
struct CRUBIT_INTERNAL_RUST_TYPE(":: into_golden :: NoCloneCopyDropType")
    [[clang::trivial_abi]] NoCloneCopyDropType final {
 public:
  explicit operator ::into::NoCloneCopyDropTarget();

  ::std::int32_t __field0{};

 private:
  static void __crubit_field_offset_assertions();
};

// CRUBIT_ANNOTATE: must_bind=
struct CRUBIT_INTERNAL_RUST_TYPE(":: into_golden :: NoCloneDefaultTarget")
    [[clang::trivial_abi]] NoCloneDefaultTarget final {
 public:
  // Constructor from `<into_golden::NoCloneDefaultType as
  // std::convert::Into<into_golden::NoCloneDefaultTarget>>` is suppressed
  // because `NoCloneDefaultTarget` is a C++ aggregate.

  ::std::int32_t __field0{};

 private:
  static void __crubit_field_offset_assertions();
};

// CRUBIT_ANNOTATE: must_bind=
struct CRUBIT_INTERNAL_RUST_TYPE(":: into_golden :: NoCloneDefaultType")
    [[clang::trivial_abi]] NoCloneDefaultType final {
 public:
  explicit operator ::into::NoCloneDefaultTarget();

  ::std::int32_t __field0{};

 private:
  static void __crubit_field_offset_assertions();
};

// CRUBIT_ANNOTATE: must_bind=
struct CRUBIT_INTERNAL_RUST_TYPE(":: into_golden :: NotFfiSafe") alignas(8)
    [[clang::trivial_abi]] NotFfiSafe final {
 public:
  // `into_golden::NotFfiSafe` doesn't implement the `Default` trait
  NotFfiSafe() = delete;

  // No custom `Drop` impl and no custom "drop glue" required
  ~NotFfiSafe() = default;
  NotFfiSafe(NotFfiSafe&&) = default;
  NotFfiSafe& operator=(NotFfiSafe&&) = default;

  // `into_golden::NotFfiSafe` doesn't implement the `Clone` trait
  NotFfiSafe(const NotFfiSafe&) = delete;
  NotFfiSafe& operator=(const NotFfiSafe&) = delete;
  NotFfiSafe(::crubit::UnsafeRelocateTag, NotFfiSafe&& value);

 private:
  // Field type has been replaced with a blob of bytes: Field is private
  ::std::array<unsigned char, 8> __field0;

 private:
  static void __crubit_field_offset_assertions();
};

// CRUBIT_ANNOTATE: must_bind=
struct CRUBIT_INTERNAL_RUST_TYPE(":: into_golden :: StrAndBytesInto") alignas(8)
    [[clang::trivial_abi]] StrAndBytesInto final {
 public:
  // `into_golden::StrAndBytesInto` doesn't implement the `Default` trait
  StrAndBytesInto() = delete;

  // No custom `Drop` impl and no custom "drop glue" required
  ~StrAndBytesInto() = default;
  StrAndBytesInto(StrAndBytesInto&&) = default;
  StrAndBytesInto& operator=(StrAndBytesInto&&) = default;

  // `into_golden::StrAndBytesInto` doesn't implement the `Clone` trait
  StrAndBytesInto(const StrAndBytesInto&) = delete;
  StrAndBytesInto& operator=(const StrAndBytesInto&) = delete;
  StrAndBytesInto(::crubit::UnsafeRelocateTag, StrAndBytesInto&& value);

  // CRUBIT_ANNOTATE: must_bind=
  bool is_str() const;

  // CRUBIT_ANNOTATE: must_bind=
  ::std::uintptr_t byte_len() const;

  explicit StrAndBytesInto(::rs::StrRef value);

  template <typename __CrubitParamT>
    requires(::std::is_convertible_v<__CrubitParamT&&,
                                     ::rs::SliceRef<const ::std::uint8_t>> &&
             (!::std::is_convertible_v<
                  const ::std::remove_reference_t<__CrubitParamT>&,
                  ::std::string_view> ||
              ::std::is_convertible_v<
                  const ::std::remove_reference_t<__CrubitParamT>&,
                  ::std::span<const ::std::uint8_t>>))
  explicit StrAndBytesInto(__CrubitParamT&& __crubit_arg);

 private:
  // Field type has been replaced with a blob of bytes: Field is private
  ::std::array<unsigned char, 8> byte_len_;
  // Field type has been replaced with a blob of bytes: Field is private
  ::std::array<unsigned char, 8> is_str_;

 private:
  static void __crubit_field_offset_assertions();
};

static_assert(
    sizeof(::into::CloneAllocTarget) == 24,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::into::CloneAllocTarget) == 8,
    "Verify that ADT layout didn't change since this header got generated");

namespace __crubit_internal {
extern "C" void __crubit_thunk_get_uvalue(::into::CloneAllocTarget const&,
                                          ::rs::StrRef* __ret_ptr);
}
inline ::rs::StrRef(CloneAllocTarget::get_value)() const& $(__anon1)
    CRUBIT_LIFETIME_BOUND {
  auto&& self = *this;
  crubit::Slot<::rs::StrRef> __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::__crubit_thunk_get_uvalue(self, __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}
inline void ::into::CloneAllocTarget::__crubit_field_offset_assertions() {
  using __crubit_assert_type = ::into::CloneAllocTarget;
  static_assert(0 == offsetof(__crubit_assert_type, value));
}
static_assert(
    sizeof(::into::CloneAllocType) == 24,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::into::CloneAllocType) == 8,
    "Verify that ADT layout didn't change since this header got generated");

namespace __crubit_internal {
extern "C" void __crubit_thunk_create(::rs::StrRef*,
                                      ::into::CloneAllocType* __ret_ptr);
}
inline ::into::CloneAllocType(CloneAllocType::create)(::rs::StrRef s) {
  crubit::Slot<::into::CloneAllocType> __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::__crubit_thunk_create(&s, __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}

namespace __crubit_internal {
extern "C" void __crubit_thunk_get_uvalue(::into::CloneAllocType const&,
                                          ::rs::StrRef* __ret_ptr);
}
inline ::rs::StrRef(CloneAllocType::get_value)() const& $(__anon1)
    CRUBIT_LIFETIME_BOUND {
  auto&& self = *this;
  crubit::Slot<::rs::StrRef> __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::__crubit_thunk_get_uvalue(self, __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}
namespace __crubit_internal {
extern "C" void
__crubit_thunk_Into_uinto_uinto_ugolden_x0000003a_x0000003aCloneAllocType_uinto_ugolden_x0000003a_x0000003aCloneAllocTarget(
    ::into::CloneAllocType*, ::into::CloneAllocTarget* __ret_ptr);
}
inline ::into::CloneAllocType::operator ::into::CloneAllocTarget() {
  auto&& self = *this;
  crubit::Slot self_slot((::std::move(self)));
  crubit::Slot<::into::CloneAllocTarget> __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::
      __crubit_thunk_Into_uinto_uinto_ugolden_x0000003a_x0000003aCloneAllocType_uinto_ugolden_x0000003a_x0000003aCloneAllocTarget(
          self_slot.Get(), __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}
inline void ::into::CloneAllocType::__crubit_field_offset_assertions() {
  using __crubit_assert_type = ::into::CloneAllocType;
  static_assert(0 == offsetof(__crubit_assert_type, value));
}
static_assert(
    sizeof(::into::CloneCopyTarget) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::into::CloneCopyTarget) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(::std::is_trivially_destructible_v<::into::CloneCopyTarget>);
static_assert(
    ::std::is_trivially_move_constructible_v<::into::CloneCopyTarget>);
static_assert(::std::is_trivially_move_assignable_v<::into::CloneCopyTarget>);
static_assert(
    ::std::is_trivially_copy_constructible_v<::into::CloneCopyTarget>);
static_assert(::std::is_trivially_copy_assignable_v<::into::CloneCopyTarget>);
inline void ::into::CloneCopyTarget::__crubit_field_offset_assertions() {
  using __crubit_assert_type = ::into::CloneCopyTarget;
  static_assert(0 == offsetof(__crubit_assert_type, __field0));
}
static_assert(
    sizeof(::into::CloneCopyType) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::into::CloneCopyType) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(::std::is_trivially_destructible_v<::into::CloneCopyType>);
static_assert(::std::is_trivially_move_constructible_v<::into::CloneCopyType>);
static_assert(::std::is_trivially_move_assignable_v<::into::CloneCopyType>);
static_assert(::std::is_trivially_copy_constructible_v<::into::CloneCopyType>);
static_assert(::std::is_trivially_copy_assignable_v<::into::CloneCopyType>);
namespace __crubit_internal {
extern "C" void
__crubit_thunk_Into_uinto_uinto_ugolden_x0000003a_x0000003aCloneCopyType_uinto_ugolden_x0000003a_x0000003aCloneCopyTarget(
    ::into::CloneCopyType*, ::into::CloneCopyTarget* __ret_ptr);
}
inline ::into::CloneCopyType::operator ::into::CloneCopyTarget() const {
  auto& self = const_cast<::std::remove_cvref_t<decltype(*this)>&>(*this);
  crubit::Slot<::into::CloneCopyTarget> __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::
      __crubit_thunk_Into_uinto_uinto_ugolden_x0000003a_x0000003aCloneCopyType_uinto_ugolden_x0000003a_x0000003aCloneCopyTarget(
          &self, __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}
inline void ::into::CloneCopyType::__crubit_field_offset_assertions() {
  using __crubit_assert_type = ::into::CloneCopyType;
  static_assert(0 == offsetof(__crubit_assert_type, __field0));
}
static_assert(
    sizeof(::into::CollidingOperators) == 8,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::into::CollidingOperators) == 8,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(::std::is_trivially_destructible_v<::into::CollidingOperators>);
static_assert(
    ::std::is_trivially_move_constructible_v<::into::CollidingOperators>);
static_assert(
    ::std::is_trivially_move_assignable_v<::into::CollidingOperators>);
namespace __crubit_internal {
extern "C" ::std::uintptr_t
__crubit_thunk_Into_uinto_uinto_ugolden_x0000003a_x0000003aCollidingOperators_uusize(
    ::into::CollidingOperators*);
}
inline ::into::CollidingOperators::operator ::std::uintptr_t() {
  auto&& self = *this;
  return __crubit_internal::
      __crubit_thunk_Into_uinto_uinto_ugolden_x0000003a_x0000003aCollidingOperators_uusize(
          &self);
}
inline void ::into::CollidingOperators::__crubit_field_offset_assertions() {
  using __crubit_assert_type = ::into::CollidingOperators;
  static_assert(0 == offsetof(__crubit_assert_type, __field0));
}
static_assert(
    sizeof(::into::Convert) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::into::Convert) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(::std::is_trivially_destructible_v<::into::Convert>);
static_assert(::std::is_trivially_move_constructible_v<::into::Convert>);
static_assert(::std::is_trivially_move_assignable_v<::into::Convert>);
namespace __crubit_internal {
extern "C" ::std::int32_t
__crubit_thunk_Into_uinto_uinto_ugolden_x0000003a_x0000003aConvert_ui32(
    ::into::Convert*);
}
inline ::into::Convert::operator ::std::int32_t() {
  auto&& self = *this;
  return __crubit_internal::
      __crubit_thunk_Into_uinto_uinto_ugolden_x0000003a_x0000003aConvert_ui32(
          &self);
}
namespace __crubit_internal {
extern "C" ::std::int64_t
__crubit_thunk_Into_uinto_uinto_ugolden_x0000003a_x0000003aConvert_ui64(
    ::into::Convert*);
}
inline ::into::Convert::operator ::std::int64_t() {
  auto&& self = *this;
  return __crubit_internal::
      __crubit_thunk_Into_uinto_uinto_ugolden_x0000003a_x0000003aConvert_ui64(
          &self);
}
namespace __crubit_internal {
extern "C" void
__crubit_thunk_Into_uinto_uinto_ugolden_x0000003a_x0000003aConvert_u_x00000026_x00000027static_x00000020str(
    ::into::Convert*, ::rs::StrRef* __ret_ptr);
}
inline ::into::Convert::operator ::rs::StrRef() {
  auto&& self = *this;
  crubit::Slot<::rs::StrRef> __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::
      __crubit_thunk_Into_uinto_uinto_ugolden_x0000003a_x0000003aConvert_u_x00000026_x00000027static_x00000020str(
          &self, __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}
namespace __crubit_internal {
extern "C" ::std::int16_t
__crubit_thunk_Into_uinto_uinto_ugolden_x0000003a_x0000003aConvert_ui16(
    ::into::Convert*);
}
inline ::into::Convert::operator ::std::int16_t() {
  auto&& self = *this;
  return __crubit_internal::
      __crubit_thunk_Into_uinto_uinto_ugolden_x0000003a_x0000003aConvert_ui16(
          &self);
}
inline void ::into::Convert::__crubit_field_offset_assertions() {
  using __crubit_assert_type = ::into::Convert;
  static_assert(0 == offsetof(__crubit_assert_type, __field0));
}
static_assert(
    sizeof(::into::ConvertModule) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::into::ConvertModule) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(::std::is_trivially_destructible_v<::into::ConvertModule>);
static_assert(::std::is_trivially_move_constructible_v<::into::ConvertModule>);
static_assert(::std::is_trivially_move_assignable_v<::into::ConvertModule>);
namespace __crubit_internal {
extern "C" ::std::int32_t
__crubit_thunk_Into_uinto_uinto_ugolden_x0000003a_x0000003aConvertModule_ui32(
    ::into::ConvertModule*);
}
inline ::into::ConvertModule::operator ::std::int32_t() {
  auto&& self = *this;
  return __crubit_internal::
      __crubit_thunk_Into_uinto_uinto_ugolden_x0000003a_x0000003aConvertModule_ui32(
          &self);
}
namespace __crubit_internal {
extern "C" ::std::int64_t
__crubit_thunk_Into_uinto_uinto_ugolden_x0000003a_x0000003aConvertModule_ui64(
    ::into::ConvertModule*);
}
inline ::into::ConvertModule::operator ::std::int64_t() {
  auto&& self = *this;
  return __crubit_internal::
      __crubit_thunk_Into_uinto_uinto_ugolden_x0000003a_x0000003aConvertModule_ui64(
          &self);
}
inline void ::into::ConvertModule::__crubit_field_offset_assertions() {
  using __crubit_assert_type = ::into::ConvertModule;
  static_assert(0 == offsetof(__crubit_assert_type, __field0));
}
static_assert(
    sizeof(::into::ConvertRef) == 16,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::into::ConvertRef) == 8,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(::std::is_trivially_destructible_v<::into::ConvertRef>);
static_assert(::std::is_trivially_move_constructible_v<::into::ConvertRef>);
static_assert(::std::is_trivially_move_assignable_v<::into::ConvertRef>);
inline ::into::ConvertRef::ConvertRef(::crubit::UnsafeRelocateTag,
                                      ConvertRef&& value) {
  ::std::memcpy(this, &value, sizeof(value));
}

namespace __crubit_internal {
extern "C" void __crubit_thunk_create_u_x00000027a(
    ::rs::StrRef*, ::into::ConvertRef* __ret_ptr);
}
inline ::into::ConvertRef(ConvertRef::create)(::rs::StrRef s) {
  crubit::Slot<::into::ConvertRef> __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::__crubit_thunk_create_u_x00000027a(&s,
                                                        __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}

namespace __crubit_internal {
extern "C" void __crubit_thunk_transmigrate_u_x00000027a(
    ::into::ConvertRef*, ::into::Convert* __ret_ptr);
}
inline ::into::Convert(ConvertRef::transmigrate)() && {
  auto&& self = *this;
  crubit::Slot<::into::Convert> __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::__crubit_thunk_transmigrate_u_x00000027a(
      &self, __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}
namespace __crubit_internal {
extern "C" void
__crubit_thunk_Into_uinto_uinto_ugolden_x0000003a_x0000003aConvertRef_x0000003c_x00000027_u_x0000003e_u_x00000026_x00000027a_x00000020str(
    ::into::ConvertRef*, ::rs::StrRef* __ret_ptr);
}
inline ::into::ConvertRef::operator ::rs::StrRef() {
  auto&& self = *this;
  crubit::Slot<::rs::StrRef> __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::
      __crubit_thunk_Into_uinto_uinto_ugolden_x0000003a_x0000003aConvertRef_x0000003c_x00000027_u_x0000003e_u_x00000026_x00000027a_x00000020str(
          &self, __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}
namespace __crubit_internal {
extern "C" void
__crubit_thunk_Into_uinto_uinto_ugolden_x0000003a_x0000003aConvertRef_x0000003c_x00000027_u_x0000003e_uinto_ugolden_x0000003a_x0000003aConvert(
    ::into::ConvertRef*, ::into::Convert* __ret_ptr);
}
inline ::into::ConvertRef::operator ::into::Convert() {
  auto&& self = *this;
  crubit::Slot<::into::Convert> __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::
      __crubit_thunk_Into_uinto_uinto_ugolden_x0000003a_x0000003aConvertRef_x0000003c_x00000027_u_x0000003e_uinto_ugolden_x0000003a_x0000003aConvert(
          &self, __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}
inline void ::into::ConvertRef::__crubit_field_offset_assertions() {
  using __crubit_assert_type = ::into::ConvertRef;
  static_assert(0 == offsetof(__crubit_assert_type, __field0));
}
static_assert(
    sizeof(::into::LoopA) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::into::LoopA) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(::std::is_trivially_destructible_v<::into::LoopA>);
static_assert(::std::is_trivially_move_constructible_v<::into::LoopA>);
static_assert(::std::is_trivially_move_assignable_v<::into::LoopA>);
namespace __crubit_internal {
extern "C" void
__crubit_thunk_Into_uinto_uinto_ugolden_x0000003a_x0000003aLoopA_uinto_ugolden_x0000003a_x0000003aLoopB(
    ::into::LoopA*, ::into::LoopB* __ret_ptr);
}
inline ::into::LoopA::operator ::into::LoopB() {
  auto&& self = *this;
  crubit::Slot<::into::LoopB> __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::
      __crubit_thunk_Into_uinto_uinto_ugolden_x0000003a_x0000003aLoopA_uinto_ugolden_x0000003a_x0000003aLoopB(
          &self, __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}
inline void ::into::LoopA::__crubit_field_offset_assertions() {
  using __crubit_assert_type = ::into::LoopA;
  static_assert(0 == offsetof(__crubit_assert_type, __field0));
}
static_assert(
    sizeof(::into::LoopB) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::into::LoopB) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(::std::is_trivially_destructible_v<::into::LoopB>);
static_assert(::std::is_trivially_move_constructible_v<::into::LoopB>);
static_assert(::std::is_trivially_move_assignable_v<::into::LoopB>);
namespace __crubit_internal {
extern "C" void
__crubit_thunk_Into_uinto_uinto_ugolden_x0000003a_x0000003aLoopB_uinto_ugolden_x0000003a_x0000003aLoopA(
    ::into::LoopB*, ::into::LoopA* __ret_ptr);
}
inline ::into::LoopB::operator ::into::LoopA() {
  auto&& self = *this;
  crubit::Slot<::into::LoopA> __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::
      __crubit_thunk_Into_uinto_uinto_ugolden_x0000003a_x0000003aLoopB_uinto_ugolden_x0000003a_x0000003aLoopA(
          &self, __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}
inline void ::into::LoopB::__crubit_field_offset_assertions() {
  using __crubit_assert_type = ::into::LoopB;
  static_assert(0 == offsetof(__crubit_assert_type, __field0));
}
static_assert(
    sizeof(::into::NoCloneCopyDropTarget) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::into::NoCloneCopyDropTarget) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    ::std::is_trivially_destructible_v<::into::NoCloneCopyDropTarget>);
static_assert(
    ::std::is_trivially_move_constructible_v<::into::NoCloneCopyDropTarget>);
static_assert(
    ::std::is_trivially_move_assignable_v<::into::NoCloneCopyDropTarget>);
inline void ::into::NoCloneCopyDropTarget::__crubit_field_offset_assertions() {
  using __crubit_assert_type = ::into::NoCloneCopyDropTarget;
  static_assert(0 == offsetof(__crubit_assert_type, __field0));
}
static_assert(
    sizeof(::into::NoCloneCopyDropType) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::into::NoCloneCopyDropType) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(::std::is_trivially_destructible_v<::into::NoCloneCopyDropType>);
static_assert(
    ::std::is_trivially_move_constructible_v<::into::NoCloneCopyDropType>);
static_assert(
    ::std::is_trivially_move_assignable_v<::into::NoCloneCopyDropType>);
namespace __crubit_internal {
extern "C" void
__crubit_thunk_Into_uinto_uinto_ugolden_x0000003a_x0000003aNoCloneCopyDropType_uinto_ugolden_x0000003a_x0000003aNoCloneCopyDropTarget(
    ::into::NoCloneCopyDropType*, ::into::NoCloneCopyDropTarget* __ret_ptr);
}
inline ::into::NoCloneCopyDropType::operator ::into::NoCloneCopyDropTarget() {
  auto&& self = *this;
  crubit::Slot<::into::NoCloneCopyDropTarget> __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::
      __crubit_thunk_Into_uinto_uinto_ugolden_x0000003a_x0000003aNoCloneCopyDropType_uinto_ugolden_x0000003a_x0000003aNoCloneCopyDropTarget(
          &self, __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}
inline void ::into::NoCloneCopyDropType::__crubit_field_offset_assertions() {
  using __crubit_assert_type = ::into::NoCloneCopyDropType;
  static_assert(0 == offsetof(__crubit_assert_type, __field0));
}
static_assert(
    sizeof(::into::NoCloneDefaultTarget) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::into::NoCloneDefaultTarget) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(::std::is_trivially_destructible_v<::into::NoCloneDefaultTarget>);
static_assert(
    ::std::is_trivially_move_constructible_v<::into::NoCloneDefaultTarget>);
static_assert(
    ::std::is_trivially_move_assignable_v<::into::NoCloneDefaultTarget>);
inline void ::into::NoCloneDefaultTarget::__crubit_field_offset_assertions() {
  using __crubit_assert_type = ::into::NoCloneDefaultTarget;
  static_assert(0 == offsetof(__crubit_assert_type, __field0));
}
static_assert(
    sizeof(::into::NoCloneDefaultType) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::into::NoCloneDefaultType) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(::std::is_trivially_destructible_v<::into::NoCloneDefaultType>);
static_assert(
    ::std::is_trivially_move_constructible_v<::into::NoCloneDefaultType>);
static_assert(
    ::std::is_trivially_move_assignable_v<::into::NoCloneDefaultType>);
namespace __crubit_internal {
extern "C" void
__crubit_thunk_Into_uinto_uinto_ugolden_x0000003a_x0000003aNoCloneDefaultType_uinto_ugolden_x0000003a_x0000003aNoCloneDefaultTarget(
    ::into::NoCloneDefaultType*, ::into::NoCloneDefaultTarget* __ret_ptr);
}
inline ::into::NoCloneDefaultType::operator ::into::NoCloneDefaultTarget() {
  auto&& self = *this;
  crubit::Slot<::into::NoCloneDefaultTarget> __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::
      __crubit_thunk_Into_uinto_uinto_ugolden_x0000003a_x0000003aNoCloneDefaultType_uinto_ugolden_x0000003a_x0000003aNoCloneDefaultTarget(
          &self, __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}
inline void ::into::NoCloneDefaultType::__crubit_field_offset_assertions() {
  using __crubit_assert_type = ::into::NoCloneDefaultType;
  static_assert(0 == offsetof(__crubit_assert_type, __field0));
}
static_assert(
    sizeof(::into::NotFfiSafe) == 8,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::into::NotFfiSafe) == 8,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(::std::is_trivially_destructible_v<::into::NotFfiSafe>);
static_assert(::std::is_trivially_move_constructible_v<::into::NotFfiSafe>);
static_assert(::std::is_trivially_move_assignable_v<::into::NotFfiSafe>);
inline ::into::NotFfiSafe::NotFfiSafe(::crubit::UnsafeRelocateTag,
                                      NotFfiSafe&& value) {
  ::std::memcpy(this, &value, sizeof(value));
}
inline void ::into::NotFfiSafe::__crubit_field_offset_assertions() {
  using __crubit_assert_type = ::into::NotFfiSafe;
  static_assert(0 == offsetof(__crubit_assert_type, __field0));
}
static_assert(
    sizeof(::into::StrAndBytesInto) == 16,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::into::StrAndBytesInto) == 8,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(::std::is_trivially_destructible_v<::into::StrAndBytesInto>);
static_assert(
    ::std::is_trivially_move_constructible_v<::into::StrAndBytesInto>);
static_assert(::std::is_trivially_move_assignable_v<::into::StrAndBytesInto>);
inline ::into::StrAndBytesInto::StrAndBytesInto(::crubit::UnsafeRelocateTag,
                                                StrAndBytesInto&& value) {
  ::std::memcpy(this, &value, sizeof(value));
}

namespace __crubit_internal {
extern "C" bool __crubit_thunk_is_ustr(::into::StrAndBytesInto const&);
}
inline bool(StrAndBytesInto::is_str)() const {
  auto&& self = *this;
  return __crubit_internal::__crubit_thunk_is_ustr(self);
}

namespace __crubit_internal {
extern "C" ::std::uintptr_t __crubit_thunk_byte_ulen(
    ::into::StrAndBytesInto const&);
}
inline ::std::uintptr_t(StrAndBytesInto::byte_len)() const {
  auto&& self = *this;
  return __crubit_internal::__crubit_thunk_byte_ulen(self);
}
namespace __crubit_internal {
extern "C" void
__crubit_thunk_Into_uinto_u_x00000026str_uinto_ugolden_x0000003a_x0000003aStrAndBytesInto(
    ::rs::StrRef*, ::into::StrAndBytesInto* __ret_ptr);
}
inline ::into::StrAndBytesInto::StrAndBytesInto(::rs::StrRef value) {
  __crubit_internal::
      __crubit_thunk_Into_uinto_u_x00000026str_uinto_ugolden_x0000003a_x0000003aStrAndBytesInto(
          &value, this);
}
namespace __crubit_internal {
extern "C" void
__crubit_thunk_Into_uinto_u_x00000026_x0000005bu8_x0000005d_uinto_ugolden_x0000003a_x0000003aStrAndBytesInto(
    ::rs::SliceRef<const ::std::uint8_t>*, ::into::StrAndBytesInto* __ret_ptr);
}
template <typename __CrubitParamT>
  requires(
      ::std::is_convertible_v<__CrubitParamT&&,
                              ::rs::SliceRef<const ::std::uint8_t>> &&
      (!::std::is_convertible_v<
           const ::std::remove_reference_t<__CrubitParamT>&,
           ::std::string_view> ||
       ::std::is_convertible_v<const ::std::remove_reference_t<__CrubitParamT>&,
                               ::std::span<const ::std::uint8_t>>))
inline ::into::StrAndBytesInto::StrAndBytesInto(__CrubitParamT&& __crubit_arg) {
  ::rs::SliceRef<const ::std::uint8_t> value(
      ::std::forward<__CrubitParamT>(__crubit_arg));
  __crubit_internal::
      __crubit_thunk_Into_uinto_u_x00000026_x0000005bu8_x0000005d_uinto_ugolden_x0000003a_x0000003aStrAndBytesInto(
          &value, this);
}
inline void ::into::StrAndBytesInto::__crubit_field_offset_assertions() {
  using __crubit_assert_type = ::into::StrAndBytesInto;
  static_assert(0 == offsetof(__crubit_assert_type, byte_len_));
  static_assert(8 == offsetof(__crubit_assert_type, is_str_));
}
}

#pragma clang assume_nonnull end

#pragma clang diagnostic pop
#endif  // CC_BINDINGS_FROM_RS_TEST_KNOWN_TRAITS_INTO_INTO_GOLDEN
