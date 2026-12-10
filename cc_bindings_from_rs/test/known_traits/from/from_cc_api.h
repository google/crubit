// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

// Automatically @generated C++ bindings for the following Rust crate:
// from_golden

// clang-format off
#ifndef CC_BINDINGS_FROM_RS_TEST_KNOWN_TRAITS_FROM_FROM_GOLDEN
#define CC_BINDINGS_FROM_RS_TEST_KNOWN_TRAITS_FROM_FROM_GOLDEN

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

namespace from {
struct CloneAllocType;
struct CloneCopyType;
struct LoopB;
struct NoCloneCopyDropType;
struct NoCloneDefaultType;
struct OpaqueRef;
// CRUBIT_ANNOTATE: must_bind=
struct CRUBIT_INTERNAL_RUST_TYPE(":: from_golden :: BoolAndStr") alignas(8)
    [[clang::trivial_abi]] BoolAndStr final {
 public:
  // `from_golden::BoolAndStr` doesn't implement the `Default` trait
  BoolAndStr() = delete;

  // No custom `Drop` impl and no custom "drop glue" required
  ~BoolAndStr() = default;
  BoolAndStr(BoolAndStr&&) = default;
  BoolAndStr& operator=(BoolAndStr&&) = default;

  // `from_golden::BoolAndStr` doesn't implement the `Clone` trait
  BoolAndStr(const BoolAndStr&) = delete;
  BoolAndStr& operator=(const BoolAndStr&) = delete;
  BoolAndStr(::crubit::UnsafeRelocateTag, BoolAndStr&& value);

  // CRUBIT_ANNOTATE: must_bind=
  bool is_bool() const;

  // CRUBIT_ANNOTATE: must_bind=
  ::std::uintptr_t str_len() const;

  // CRUBIT_ANNOTATE: must_bind=
  ::std::intptr_t int_val() const;

  template <typename __CrubitBoolT>
    requires(::std::is_same_v<__CrubitBoolT, bool>)
  explicit BoolAndStr(__CrubitBoolT value);

  explicit BoolAndStr(::rs::StrRef value);

  explicit BoolAndStr(::std::intptr_t value);

 private:
  // Field type has been replaced with a blob of bytes: Field is private
  ::std::array<unsigned char, 8> str_len_;
  // Field type has been replaced with a blob of bytes: Field is private
  ::std::array<unsigned char, 8> int_val_;
  // Field type has been replaced with a blob of bytes: Field is private
  ::std::array<unsigned char, 8> is_bool_;

 private:
  static void __crubit_field_offset_assertions();
};

// CRUBIT_ANNOTATE: must_bind=
struct CRUBIT_INTERNAL_RUST_TYPE(":: from_golden :: BytesOnly") alignas(8)
    [[clang::trivial_abi]] BytesOnly final {
 public:
  // `from_golden::BytesOnly` doesn't implement the `Default` trait
  BytesOnly() = delete;

  // No custom `Drop` impl and no custom "drop glue" required
  ~BytesOnly() = default;
  BytesOnly(BytesOnly&&) = default;
  BytesOnly& operator=(BytesOnly&&) = default;

  // `from_golden::BytesOnly` doesn't implement the `Clone` trait
  BytesOnly(const BytesOnly&) = delete;
  BytesOnly& operator=(const BytesOnly&) = delete;
  BytesOnly(::crubit::UnsafeRelocateTag, BytesOnly&& value);

  // CRUBIT_ANNOTATE: must_bind=
  ::std::uintptr_t byte_len() const;

  explicit BytesOnly(::rs::SliceRef<const ::std::uint8_t> value);

 private:
  // Field type has been replaced with a blob of bytes: Field is private
  ::std::array<unsigned char, 8> byte_len_;

 private:
  static void __crubit_field_offset_assertions();
};

// CRUBIT_ANNOTATE: must_bind=
struct CRUBIT_INTERNAL_RUST_TYPE(":: from_golden :: CloneAllocSource")
    [[clang::trivial_abi]] CloneAllocSource final {
 public:
  // CRUBIT_ANNOTATE: must_bind=
  static ::from::CloneAllocSource create(::rs::StrRef s);

  // CRUBIT_ANNOTATE: must_bind=
  ::rs::StrRef get_value() const& $(__anon1) CRUBIT_LIFETIME_BOUND;

  explicit operator ::from::CloneAllocType();

  ::rs::alloc::string::String value{};

 private:
  static void __crubit_field_offset_assertions();
};

// CRUBIT_ANNOTATE: must_bind=
struct CRUBIT_INTERNAL_RUST_TYPE(":: from_golden :: CloneAllocType")
    [[clang::trivial_abi]] CloneAllocType final {
 public:
  // CRUBIT_ANNOTATE: must_bind=
  ::rs::StrRef get_value() const& $(__anon1) CRUBIT_LIFETIME_BOUND;

  // Constructor from `<from_golden::CloneAllocType as
  // std::convert::From<from_golden::CloneAllocSource>>` is suppressed because
  // `CloneAllocType` is a C++ aggregate.

  ::rs::alloc::string::String value{};

 private:
  static void __crubit_field_offset_assertions();
};

// CRUBIT_ANNOTATE: must_bind=
struct CRUBIT_INTERNAL_RUST_TYPE(":: from_golden :: CloneCopySource")
    [[clang::trivial_abi]] CloneCopySource final {
 public:
  explicit operator ::from::CloneCopyType() const;

  ::std::int32_t __field0{};

 private:
  static void __crubit_field_offset_assertions();
};

// CRUBIT_ANNOTATE: must_bind=
struct CRUBIT_INTERNAL_RUST_TYPE(":: from_golden :: CloneCopyType")
    [[clang::trivial_abi]] CloneCopyType final {
 public:
  // Constructor from `<from_golden::CloneCopyType as
  // std::convert::From<from_golden::CloneCopySource>>` is suppressed because
  // `CloneCopyType` is a C++ aggregate.

  ::std::int32_t __field0{};

 private:
  static void __crubit_field_offset_assertions();
};

// CRUBIT_ANNOTATE: must_bind=
struct CRUBIT_INTERNAL_RUST_TYPE(
    ":: from_golden :: CollidingConstructor") alignas(8) [[clang::trivial_abi]]
CollidingConstructor final {
 public:
  // `from_golden::CollidingConstructor` doesn't implement the `Default` trait
  CollidingConstructor() = delete;

  // No custom `Drop` impl and no custom "drop glue" required
  ~CollidingConstructor() = default;
  CollidingConstructor(CollidingConstructor&&) = default;
  CollidingConstructor& operator=(CollidingConstructor&&) = default;

  // `from_golden::CollidingConstructor` doesn't implement the `Clone` trait
  CollidingConstructor(const CollidingConstructor&) = delete;
  CollidingConstructor& operator=(const CollidingConstructor&) = delete;
  CollidingConstructor(::crubit::UnsafeRelocateTag,
                       CollidingConstructor&& value);

  // Error generating bindings for implementation
  // `<from_golden::CollidingConstructor as std::convert::From<u64>>`: From
  // implementation for `u64` is not supported when `From<usize>` is implemented
  // as it may overlap.

  explicit CollidingConstructor(::std::uintptr_t value);

 private:
  // Field type has been replaced with a blob of bytes: Field is private
  ::std::array<unsigned char, 8> value;

 private:
  static void __crubit_field_offset_assertions();
};

// CRUBIT_ANNOTATE: must_bind=
struct CRUBIT_INTERNAL_RUST_TYPE(":: from_golden :: LoopA")
    [[clang::trivial_abi]] LoopA final {
 public:
  explicit operator ::from::LoopB();

  // Constructor from `<from_golden::LoopA as
  // std::convert::From<from_golden::LoopB>>` is suppressed because `LoopA` is a
  // C++ aggregate.

  ::std::int32_t __field0{};

 private:
  static void __crubit_field_offset_assertions();
};

// CRUBIT_ANNOTATE: must_bind=
struct CRUBIT_INTERNAL_RUST_TYPE(":: from_golden :: LoopB")
    [[clang::trivial_abi]] LoopB final {
 public:
  explicit operator ::from::LoopA();

  // Constructor from `<from_golden::LoopB as
  // std::convert::From<from_golden::LoopA>>` is suppressed because `LoopB` is a
  // C++ aggregate.

  ::std::int32_t __field0{};

 private:
  static void __crubit_field_offset_assertions();
};

// CRUBIT_ANNOTATE: must_bind=
struct CRUBIT_INTERNAL_RUST_TYPE(":: from_golden :: NoCloneCopyDropSource")
    [[clang::trivial_abi]] NoCloneCopyDropSource final {
 public:
  explicit operator ::from::NoCloneCopyDropType();

  ::std::int32_t __field0{};

 private:
  static void __crubit_field_offset_assertions();
};

// CRUBIT_ANNOTATE: must_bind=
struct CRUBIT_INTERNAL_RUST_TYPE(":: from_golden :: NoCloneCopyDropType")
    [[clang::trivial_abi]] NoCloneCopyDropType final {
 public:
  // Constructor from `<from_golden::NoCloneCopyDropType as
  // std::convert::From<from_golden::NoCloneCopyDropSource>>` is suppressed
  // because `NoCloneCopyDropType` is a C++ aggregate.

  ::std::int32_t __field0{};

 private:
  static void __crubit_field_offset_assertions();
};

// CRUBIT_ANNOTATE: must_bind=
struct CRUBIT_INTERNAL_RUST_TYPE(":: from_golden :: NoCloneDefaultSource")
    [[clang::trivial_abi]] NoCloneDefaultSource final {
 public:
  explicit operator ::from::NoCloneDefaultType();

  ::std::int32_t __field0{};

 private:
  static void __crubit_field_offset_assertions();
};

// CRUBIT_ANNOTATE: must_bind=
struct CRUBIT_INTERNAL_RUST_TYPE(":: from_golden :: NoCloneDefaultType")
    [[clang::trivial_abi]] NoCloneDefaultType final {
 public:
  // Constructor from `<from_golden::NoCloneDefaultType as
  // std::convert::From<from_golden::NoCloneDefaultSource>>` is suppressed
  // because `NoCloneDefaultType` is a C++ aggregate.

  ::std::int32_t __field0{};

 private:
  static void __crubit_field_offset_assertions();
};

// CRUBIT_ANNOTATE: must_bind=
struct CRUBIT_INTERNAL_RUST_TYPE(":: from_golden :: NotFfiSafe") alignas(8)
    [[clang::trivial_abi]] NotFfiSafe final {
 public:
  // `from_golden::NotFfiSafe` doesn't implement the `Default` trait
  NotFfiSafe() = delete;

  // No custom `Drop` impl and no custom "drop glue" required
  ~NotFfiSafe() = default;
  NotFfiSafe(NotFfiSafe&&) = default;
  NotFfiSafe& operator=(NotFfiSafe&&) = default;

  // `from_golden::NotFfiSafe` doesn't implement the `Clone` trait
  NotFfiSafe(const NotFfiSafe&) = delete;
  NotFfiSafe& operator=(const NotFfiSafe&) = delete;
  NotFfiSafe(::crubit::UnsafeRelocateTag, NotFfiSafe&& value);

  // CRUBIT_ANNOTATE: must_bind=
  static ::from::NotFfiSafe create();

  explicit operator ::std::int32_t();

 private:
  // Field type has been replaced with a blob of bytes: Field is private
  ::std::array<unsigned char, 8> __field0;

 private:
  static void __crubit_field_offset_assertions();
};

// CRUBIT_ANNOTATE: must_bind=
struct CRUBIT_INTERNAL_RUST_TYPE(":: from_golden :: Opaque")
    [[clang::trivial_abi]] Opaque final {
 public:
  explicit operator ::std::int32_t();

  explicit operator ::std::int64_t();

  explicit operator ::rs::StrRef();

  explicit operator ::std::int16_t();

  explicit operator ::from::OpaqueRef();

  ::std::int32_t __field0{};

 private:
  static void __crubit_field_offset_assertions();
};

// CRUBIT_ANNOTATE: must_bind=
struct CRUBIT_INTERNAL_RUST_TYPE(":: from_golden :: OpaqueRef < { 'a } >")
    $lifetime_params("a") alignas(8) [[clang::trivial_abi]] OpaqueRef final {
 public:
  // `from_golden::OpaqueRef` doesn't implement the `Default` trait
  OpaqueRef() = delete;

  // No custom `Drop` impl and no custom "drop glue" required
  ~OpaqueRef() = default;
  OpaqueRef(OpaqueRef&&) = default;
  OpaqueRef& operator=(OpaqueRef&&) = default;

  // `from_golden::OpaqueRef` doesn't implement the `Clone` trait
  OpaqueRef(const OpaqueRef&) = delete;
  OpaqueRef& operator=(const OpaqueRef&) = delete;
  OpaqueRef(::crubit::UnsafeRelocateTag, OpaqueRef && value);

  // CRUBIT_ANNOTATE: must_bind=
  static ::from::OpaqueRef create(::rs::StrRef s);

  // CRUBIT_ANNOTATE: must_bind=
  ::rs::StrRef get_arg() const;

  explicit operator ::rs::StrRef();

  explicit OpaqueRef(::from::Opaque value);

 private:
  // Field type has been replaced with a blob of bytes: Field is private
  ::std::array<unsigned char, 16> __field0;

 private:
  static void __crubit_field_offset_assertions();
};

// CRUBIT_ANNOTATE: must_bind=
struct CRUBIT_INTERNAL_RUST_TYPE(":: from_golden :: StrAndBytes") alignas(8)
    [[clang::trivial_abi]] StrAndBytes final {
 public:
  // `from_golden::StrAndBytes` doesn't implement the `Default` trait
  StrAndBytes() = delete;

  // No custom `Drop` impl and no custom "drop glue" required
  ~StrAndBytes() = default;
  StrAndBytes(StrAndBytes&&) = default;
  StrAndBytes& operator=(StrAndBytes&&) = default;

  // `from_golden::StrAndBytes` doesn't implement the `Clone` trait
  StrAndBytes(const StrAndBytes&) = delete;
  StrAndBytes& operator=(const StrAndBytes&) = delete;
  StrAndBytes(::crubit::UnsafeRelocateTag, StrAndBytes&& value);

  // CRUBIT_ANNOTATE: must_bind=
  bool is_str() const;

  // CRUBIT_ANNOTATE: must_bind=
  ::std::uintptr_t byte_len() const;

  explicit StrAndBytes(::rs::StrRef value);

  template <typename __CrubitParamT>
    requires(::std::is_convertible_v<__CrubitParamT&&,
                                     ::rs::SliceRef<const ::std::uint8_t>> &&
             (!::std::is_convertible_v<
                  const ::std::remove_reference_t<__CrubitParamT>&,
                  ::std::string_view> ||
              ::std::is_convertible_v<
                  const ::std::remove_reference_t<__CrubitParamT>&,
                  ::std::span<const ::std::uint8_t>>))
  explicit StrAndBytes(__CrubitParamT&& __crubit_arg);

 private:
  // Field type has been replaced with a blob of bytes: Field is private
  ::std::array<unsigned char, 8> byte_len_;
  // Field type has been replaced with a blob of bytes: Field is private
  ::std::array<unsigned char, 8> is_str_;

 private:
  static void __crubit_field_offset_assertions();
};

static_assert(
    sizeof(::from::BoolAndStr) == 24,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::from::BoolAndStr) == 8,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(::std::is_trivially_destructible_v<::from::BoolAndStr>);
static_assert(::std::is_trivially_move_constructible_v<::from::BoolAndStr>);
static_assert(::std::is_trivially_move_assignable_v<::from::BoolAndStr>);
inline ::from::BoolAndStr::BoolAndStr(::crubit::UnsafeRelocateTag,
                                      BoolAndStr&& value) {
  ::std::memcpy(this, &value, sizeof(value));
}

namespace __crubit_internal {
extern "C" bool __crubit_thunk_is_ubool(::from::BoolAndStr const&);
}
inline bool(BoolAndStr::is_bool)() const {
  auto&& self = *this;
  return __crubit_internal::__crubit_thunk_is_ubool(self);
}

namespace __crubit_internal {
extern "C" ::std::uintptr_t __crubit_thunk_str_ulen(::from::BoolAndStr const&);
}
inline ::std::uintptr_t(BoolAndStr::str_len)() const {
  auto&& self = *this;
  return __crubit_internal::__crubit_thunk_str_ulen(self);
}

namespace __crubit_internal {
extern "C" ::std::intptr_t __crubit_thunk_int_uval(::from::BoolAndStr const&);
}
inline ::std::intptr_t(BoolAndStr::int_val)() const {
  auto&& self = *this;
  return __crubit_internal::__crubit_thunk_int_uval(self);
}
namespace __crubit_internal {
extern "C" void
__crubit_thunk_From_ufrom_ufrom_ugolden_x0000003a_x0000003aBoolAndStr_ubool(
    bool, ::from::BoolAndStr* __ret_ptr);
}
template <typename __CrubitBoolT>
  requires(::std::is_same_v<__CrubitBoolT, bool>)
inline ::from::BoolAndStr::BoolAndStr(__CrubitBoolT value) {
  __crubit_internal::
      __crubit_thunk_From_ufrom_ufrom_ugolden_x0000003a_x0000003aBoolAndStr_ubool(
          value, this);
}
namespace __crubit_internal {
extern "C" void
__crubit_thunk_From_ufrom_ufrom_ugolden_x0000003a_x0000003aBoolAndStr_u_x00000026str(
    ::rs::StrRef*, ::from::BoolAndStr* __ret_ptr);
}
inline ::from::BoolAndStr::BoolAndStr(::rs::StrRef value) {
  __crubit_internal::
      __crubit_thunk_From_ufrom_ufrom_ugolden_x0000003a_x0000003aBoolAndStr_u_x00000026str(
          &value, this);
}
namespace __crubit_internal {
extern "C" void
__crubit_thunk_From_ufrom_ufrom_ugolden_x0000003a_x0000003aBoolAndStr_uisize(
    ::std::intptr_t, ::from::BoolAndStr* __ret_ptr);
}
inline ::from::BoolAndStr::BoolAndStr(::std::intptr_t value) {
  __crubit_internal::
      __crubit_thunk_From_ufrom_ufrom_ugolden_x0000003a_x0000003aBoolAndStr_uisize(
          value, this);
}
inline void ::from::BoolAndStr::__crubit_field_offset_assertions() {
  using __crubit_assert_type = ::from::BoolAndStr;
  static_assert(0 == offsetof(__crubit_assert_type, str_len_));
  static_assert(8 == offsetof(__crubit_assert_type, int_val_));
  static_assert(16 == offsetof(__crubit_assert_type, is_bool_));
}
static_assert(
    sizeof(::from::BytesOnly) == 8,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::from::BytesOnly) == 8,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(::std::is_trivially_destructible_v<::from::BytesOnly>);
static_assert(::std::is_trivially_move_constructible_v<::from::BytesOnly>);
static_assert(::std::is_trivially_move_assignable_v<::from::BytesOnly>);
inline ::from::BytesOnly::BytesOnly(::crubit::UnsafeRelocateTag,
                                    BytesOnly&& value) {
  ::std::memcpy(this, &value, sizeof(value));
}

namespace __crubit_internal {
extern "C" ::std::uintptr_t __crubit_thunk_byte_ulen(::from::BytesOnly const&);
}
inline ::std::uintptr_t(BytesOnly::byte_len)() const {
  auto&& self = *this;
  return __crubit_internal::__crubit_thunk_byte_ulen(self);
}
namespace __crubit_internal {
extern "C" void
__crubit_thunk_From_ufrom_ufrom_ugolden_x0000003a_x0000003aBytesOnly_u_x00000026_x0000005bu8_x0000005d(
    ::rs::SliceRef<const ::std::uint8_t>*, ::from::BytesOnly* __ret_ptr);
}
inline ::from::BytesOnly::BytesOnly(
    ::rs::SliceRef<const ::std::uint8_t> value) {
  __crubit_internal::
      __crubit_thunk_From_ufrom_ufrom_ugolden_x0000003a_x0000003aBytesOnly_u_x00000026_x0000005bu8_x0000005d(
          &value, this);
}
inline void ::from::BytesOnly::__crubit_field_offset_assertions() {
  using __crubit_assert_type = ::from::BytesOnly;
  static_assert(0 == offsetof(__crubit_assert_type, byte_len_));
}
static_assert(
    sizeof(::from::CloneAllocSource) == 24,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::from::CloneAllocSource) == 8,
    "Verify that ADT layout didn't change since this header got generated");

namespace __crubit_internal {
extern "C" void __crubit_thunk_create(::rs::StrRef*,
                                      ::from::CloneAllocSource* __ret_ptr);
}
inline ::from::CloneAllocSource(CloneAllocSource::create)(::rs::StrRef s) {
  crubit::Slot<::from::CloneAllocSource> __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::__crubit_thunk_create(&s, __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}

namespace __crubit_internal {
extern "C" void __crubit_thunk_get_uvalue(::from::CloneAllocSource const&,
                                          ::rs::StrRef* __ret_ptr);
}
inline ::rs::StrRef(CloneAllocSource::get_value)() const& $(__anon1)
    CRUBIT_LIFETIME_BOUND {
  auto&& self = *this;
  crubit::Slot<::rs::StrRef> __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::__crubit_thunk_get_uvalue(self, __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}
namespace __crubit_internal {
extern "C" void
__crubit_thunk_Into_uinto_ufrom_ugolden_x0000003a_x0000003aCloneAllocSource_ufrom_ugolden_x0000003a_x0000003aCloneAllocType(
    ::from::CloneAllocSource*, ::from::CloneAllocType* __ret_ptr);
}
inline ::from::CloneAllocSource::operator ::from::CloneAllocType() {
  auto&& self = *this;
  crubit::Slot self_slot((::std::move(self)));
  crubit::Slot<::from::CloneAllocType> __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::
      __crubit_thunk_Into_uinto_ufrom_ugolden_x0000003a_x0000003aCloneAllocSource_ufrom_ugolden_x0000003a_x0000003aCloneAllocType(
          self_slot.Get(), __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}
inline void ::from::CloneAllocSource::__crubit_field_offset_assertions() {
  using __crubit_assert_type = ::from::CloneAllocSource;
  static_assert(0 == offsetof(__crubit_assert_type, value));
}
static_assert(
    sizeof(::from::CloneAllocType) == 24,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::from::CloneAllocType) == 8,
    "Verify that ADT layout didn't change since this header got generated");

namespace __crubit_internal {
extern "C" void __crubit_thunk_get_uvalue(::from::CloneAllocType const&,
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
inline void ::from::CloneAllocType::__crubit_field_offset_assertions() {
  using __crubit_assert_type = ::from::CloneAllocType;
  static_assert(0 == offsetof(__crubit_assert_type, value));
}
static_assert(
    sizeof(::from::CloneCopySource) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::from::CloneCopySource) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(::std::is_trivially_destructible_v<::from::CloneCopySource>);
static_assert(
    ::std::is_trivially_move_constructible_v<::from::CloneCopySource>);
static_assert(::std::is_trivially_move_assignable_v<::from::CloneCopySource>);
static_assert(
    ::std::is_trivially_copy_constructible_v<::from::CloneCopySource>);
static_assert(::std::is_trivially_copy_assignable_v<::from::CloneCopySource>);
namespace __crubit_internal {
extern "C" void
__crubit_thunk_Into_uinto_ufrom_ugolden_x0000003a_x0000003aCloneCopySource_ufrom_ugolden_x0000003a_x0000003aCloneCopyType(
    ::from::CloneCopySource*, ::from::CloneCopyType* __ret_ptr);
}
inline ::from::CloneCopySource::operator ::from::CloneCopyType() const {
  auto& self = const_cast<::std::remove_cvref_t<decltype(*this)>&>(*this);
  crubit::Slot<::from::CloneCopyType> __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::
      __crubit_thunk_Into_uinto_ufrom_ugolden_x0000003a_x0000003aCloneCopySource_ufrom_ugolden_x0000003a_x0000003aCloneCopyType(
          &self, __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}
inline void ::from::CloneCopySource::__crubit_field_offset_assertions() {
  using __crubit_assert_type = ::from::CloneCopySource;
  static_assert(0 == offsetof(__crubit_assert_type, __field0));
}
static_assert(
    sizeof(::from::CloneCopyType) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::from::CloneCopyType) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(::std::is_trivially_destructible_v<::from::CloneCopyType>);
static_assert(::std::is_trivially_move_constructible_v<::from::CloneCopyType>);
static_assert(::std::is_trivially_move_assignable_v<::from::CloneCopyType>);
static_assert(::std::is_trivially_copy_constructible_v<::from::CloneCopyType>);
static_assert(::std::is_trivially_copy_assignable_v<::from::CloneCopyType>);
inline void ::from::CloneCopyType::__crubit_field_offset_assertions() {
  using __crubit_assert_type = ::from::CloneCopyType;
  static_assert(0 == offsetof(__crubit_assert_type, __field0));
}
static_assert(
    sizeof(::from::CollidingConstructor) == 8,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::from::CollidingConstructor) == 8,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(::std::is_trivially_destructible_v<::from::CollidingConstructor>);
static_assert(
    ::std::is_trivially_move_constructible_v<::from::CollidingConstructor>);
static_assert(
    ::std::is_trivially_move_assignable_v<::from::CollidingConstructor>);
inline ::from::CollidingConstructor::CollidingConstructor(
    ::crubit::UnsafeRelocateTag, CollidingConstructor&& value) {
  ::std::memcpy(this, &value, sizeof(value));
}
namespace __crubit_internal {
extern "C" void
__crubit_thunk_From_ufrom_ufrom_ugolden_x0000003a_x0000003aCollidingConstructor_uusize(
    ::std::uintptr_t, ::from::CollidingConstructor* __ret_ptr);
}
inline ::from::CollidingConstructor::CollidingConstructor(
    ::std::uintptr_t value) {
  __crubit_internal::
      __crubit_thunk_From_ufrom_ufrom_ugolden_x0000003a_x0000003aCollidingConstructor_uusize(
          value, this);
}
inline void ::from::CollidingConstructor::__crubit_field_offset_assertions() {
  using __crubit_assert_type = ::from::CollidingConstructor;
  static_assert(0 == offsetof(__crubit_assert_type, value));
}
static_assert(
    sizeof(::from::LoopA) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::from::LoopA) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(::std::is_trivially_destructible_v<::from::LoopA>);
static_assert(::std::is_trivially_move_constructible_v<::from::LoopA>);
static_assert(::std::is_trivially_move_assignable_v<::from::LoopA>);
namespace __crubit_internal {
extern "C" void
__crubit_thunk_Into_uinto_ufrom_ugolden_x0000003a_x0000003aLoopA_ufrom_ugolden_x0000003a_x0000003aLoopB(
    ::from::LoopA*, ::from::LoopB* __ret_ptr);
}
inline ::from::LoopA::operator ::from::LoopB() {
  auto&& self = *this;
  crubit::Slot<::from::LoopB> __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::
      __crubit_thunk_Into_uinto_ufrom_ugolden_x0000003a_x0000003aLoopA_ufrom_ugolden_x0000003a_x0000003aLoopB(
          &self, __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}
inline void ::from::LoopA::__crubit_field_offset_assertions() {
  using __crubit_assert_type = ::from::LoopA;
  static_assert(0 == offsetof(__crubit_assert_type, __field0));
}
static_assert(
    sizeof(::from::LoopB) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::from::LoopB) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(::std::is_trivially_destructible_v<::from::LoopB>);
static_assert(::std::is_trivially_move_constructible_v<::from::LoopB>);
static_assert(::std::is_trivially_move_assignable_v<::from::LoopB>);
namespace __crubit_internal {
extern "C" void
__crubit_thunk_Into_uinto_ufrom_ugolden_x0000003a_x0000003aLoopB_ufrom_ugolden_x0000003a_x0000003aLoopA(
    ::from::LoopB*, ::from::LoopA* __ret_ptr);
}
inline ::from::LoopB::operator ::from::LoopA() {
  auto&& self = *this;
  crubit::Slot<::from::LoopA> __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::
      __crubit_thunk_Into_uinto_ufrom_ugolden_x0000003a_x0000003aLoopB_ufrom_ugolden_x0000003a_x0000003aLoopA(
          &self, __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}
inline void ::from::LoopB::__crubit_field_offset_assertions() {
  using __crubit_assert_type = ::from::LoopB;
  static_assert(0 == offsetof(__crubit_assert_type, __field0));
}
static_assert(
    sizeof(::from::NoCloneCopyDropSource) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::from::NoCloneCopyDropSource) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    ::std::is_trivially_destructible_v<::from::NoCloneCopyDropSource>);
static_assert(
    ::std::is_trivially_move_constructible_v<::from::NoCloneCopyDropSource>);
static_assert(
    ::std::is_trivially_move_assignable_v<::from::NoCloneCopyDropSource>);
namespace __crubit_internal {
extern "C" void
__crubit_thunk_Into_uinto_ufrom_ugolden_x0000003a_x0000003aNoCloneCopyDropSource_ufrom_ugolden_x0000003a_x0000003aNoCloneCopyDropType(
    ::from::NoCloneCopyDropSource*, ::from::NoCloneCopyDropType* __ret_ptr);
}
inline ::from::NoCloneCopyDropSource::operator ::from::NoCloneCopyDropType() {
  auto&& self = *this;
  crubit::Slot<::from::NoCloneCopyDropType> __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::
      __crubit_thunk_Into_uinto_ufrom_ugolden_x0000003a_x0000003aNoCloneCopyDropSource_ufrom_ugolden_x0000003a_x0000003aNoCloneCopyDropType(
          &self, __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}
inline void ::from::NoCloneCopyDropSource::__crubit_field_offset_assertions() {
  using __crubit_assert_type = ::from::NoCloneCopyDropSource;
  static_assert(0 == offsetof(__crubit_assert_type, __field0));
}
static_assert(
    sizeof(::from::NoCloneCopyDropType) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::from::NoCloneCopyDropType) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(::std::is_trivially_destructible_v<::from::NoCloneCopyDropType>);
static_assert(
    ::std::is_trivially_move_constructible_v<::from::NoCloneCopyDropType>);
static_assert(
    ::std::is_trivially_move_assignable_v<::from::NoCloneCopyDropType>);
inline void ::from::NoCloneCopyDropType::__crubit_field_offset_assertions() {
  using __crubit_assert_type = ::from::NoCloneCopyDropType;
  static_assert(0 == offsetof(__crubit_assert_type, __field0));
}
static_assert(
    sizeof(::from::NoCloneDefaultSource) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::from::NoCloneDefaultSource) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(::std::is_trivially_destructible_v<::from::NoCloneDefaultSource>);
static_assert(
    ::std::is_trivially_move_constructible_v<::from::NoCloneDefaultSource>);
static_assert(
    ::std::is_trivially_move_assignable_v<::from::NoCloneDefaultSource>);
namespace __crubit_internal {
extern "C" void
__crubit_thunk_Into_uinto_ufrom_ugolden_x0000003a_x0000003aNoCloneDefaultSource_ufrom_ugolden_x0000003a_x0000003aNoCloneDefaultType(
    ::from::NoCloneDefaultSource*, ::from::NoCloneDefaultType* __ret_ptr);
}
inline ::from::NoCloneDefaultSource::operator ::from::NoCloneDefaultType() {
  auto&& self = *this;
  crubit::Slot<::from::NoCloneDefaultType> __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::
      __crubit_thunk_Into_uinto_ufrom_ugolden_x0000003a_x0000003aNoCloneDefaultSource_ufrom_ugolden_x0000003a_x0000003aNoCloneDefaultType(
          &self, __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}
inline void ::from::NoCloneDefaultSource::__crubit_field_offset_assertions() {
  using __crubit_assert_type = ::from::NoCloneDefaultSource;
  static_assert(0 == offsetof(__crubit_assert_type, __field0));
}
static_assert(
    sizeof(::from::NoCloneDefaultType) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::from::NoCloneDefaultType) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(::std::is_trivially_destructible_v<::from::NoCloneDefaultType>);
static_assert(
    ::std::is_trivially_move_constructible_v<::from::NoCloneDefaultType>);
static_assert(
    ::std::is_trivially_move_assignable_v<::from::NoCloneDefaultType>);
inline void ::from::NoCloneDefaultType::__crubit_field_offset_assertions() {
  using __crubit_assert_type = ::from::NoCloneDefaultType;
  static_assert(0 == offsetof(__crubit_assert_type, __field0));
}
static_assert(
    sizeof(::from::NotFfiSafe) == 8,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::from::NotFfiSafe) == 8,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(::std::is_trivially_destructible_v<::from::NotFfiSafe>);
static_assert(::std::is_trivially_move_constructible_v<::from::NotFfiSafe>);
static_assert(::std::is_trivially_move_assignable_v<::from::NotFfiSafe>);
inline ::from::NotFfiSafe::NotFfiSafe(::crubit::UnsafeRelocateTag,
                                      NotFfiSafe&& value) {
  ::std::memcpy(this, &value, sizeof(value));
}

namespace __crubit_internal {
extern "C" void __crubit_thunk_create(::from::NotFfiSafe* __ret_ptr);
}
inline ::from::NotFfiSafe(NotFfiSafe::create)() {
  crubit::Slot<::from::NotFfiSafe> __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::__crubit_thunk_create(__return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}
namespace __crubit_internal {
extern "C" ::std::int32_t
__crubit_thunk_Into_uinto_ufrom_ugolden_x0000003a_x0000003aNotFfiSafe_ui32(
    ::from::NotFfiSafe*);
}
inline ::from::NotFfiSafe::operator ::std::int32_t() {
  auto&& self = *this;
  return __crubit_internal::
      __crubit_thunk_Into_uinto_ufrom_ugolden_x0000003a_x0000003aNotFfiSafe_ui32(
          &self);
}
inline void ::from::NotFfiSafe::__crubit_field_offset_assertions() {
  using __crubit_assert_type = ::from::NotFfiSafe;
  static_assert(0 == offsetof(__crubit_assert_type, __field0));
}
static_assert(
    sizeof(::from::Opaque) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::from::Opaque) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(::std::is_trivially_destructible_v<::from::Opaque>);
static_assert(::std::is_trivially_move_constructible_v<::from::Opaque>);
static_assert(::std::is_trivially_move_assignable_v<::from::Opaque>);
namespace __crubit_internal {
extern "C" ::std::int32_t
__crubit_thunk_Into_uinto_ufrom_ugolden_x0000003a_x0000003aOpaque_ui32(
    ::from::Opaque*);
}
inline ::from::Opaque::operator ::std::int32_t() {
  auto&& self = *this;
  return __crubit_internal::
      __crubit_thunk_Into_uinto_ufrom_ugolden_x0000003a_x0000003aOpaque_ui32(
          &self);
}
namespace __crubit_internal {
extern "C" ::std::int64_t
__crubit_thunk_Into_uinto_ufrom_ugolden_x0000003a_x0000003aOpaque_ui64(
    ::from::Opaque*);
}
inline ::from::Opaque::operator ::std::int64_t() {
  auto&& self = *this;
  return __crubit_internal::
      __crubit_thunk_Into_uinto_ufrom_ugolden_x0000003a_x0000003aOpaque_ui64(
          &self);
}
namespace __crubit_internal {
extern "C" void
__crubit_thunk_Into_uinto_ufrom_ugolden_x0000003a_x0000003aOpaque_u_x00000026_x00000027static_x00000020str(
    ::from::Opaque*, ::rs::StrRef* __ret_ptr);
}
inline ::from::Opaque::operator ::rs::StrRef() {
  auto&& self = *this;
  crubit::Slot<::rs::StrRef> __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::
      __crubit_thunk_Into_uinto_ufrom_ugolden_x0000003a_x0000003aOpaque_u_x00000026_x00000027static_x00000020str(
          &self, __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}
namespace __crubit_internal {
extern "C" ::std::int16_t
__crubit_thunk_Into_uinto_ufrom_ugolden_x0000003a_x0000003aOpaque_ui16(
    ::from::Opaque*);
}
inline ::from::Opaque::operator ::std::int16_t() {
  auto&& self = *this;
  return __crubit_internal::
      __crubit_thunk_Into_uinto_ufrom_ugolden_x0000003a_x0000003aOpaque_ui16(
          &self);
}
namespace __crubit_internal {
extern "C" void
__crubit_thunk_Into_uinto_ufrom_ugolden_x0000003a_x0000003aOpaque_ufrom_ugolden_x0000003a_x0000003aOpaqueRef_x0000003c_x00000027static_x0000003e(
    ::from::Opaque*, ::from::OpaqueRef* __ret_ptr);
}
inline ::from::Opaque::operator ::from::OpaqueRef() {
  auto&& self = *this;
  crubit::Slot<::from::OpaqueRef> __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::
      __crubit_thunk_Into_uinto_ufrom_ugolden_x0000003a_x0000003aOpaque_ufrom_ugolden_x0000003a_x0000003aOpaqueRef_x0000003c_x00000027static_x0000003e(
          &self, __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}
inline void ::from::Opaque::__crubit_field_offset_assertions() {
  using __crubit_assert_type = ::from::Opaque;
  static_assert(0 == offsetof(__crubit_assert_type, __field0));
}
static_assert(
    sizeof(::from::OpaqueRef) == 16,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::from::OpaqueRef) == 8,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(::std::is_trivially_destructible_v<::from::OpaqueRef>);
static_assert(::std::is_trivially_move_constructible_v<::from::OpaqueRef>);
static_assert(::std::is_trivially_move_assignable_v<::from::OpaqueRef>);
inline ::from::OpaqueRef::OpaqueRef(::crubit::UnsafeRelocateTag,
                                    OpaqueRef&& value) {
  ::std::memcpy(this, &value, sizeof(value));
}

namespace __crubit_internal {
extern "C" void __crubit_thunk_create_u_x00000027a(
    ::rs::StrRef*, ::from::OpaqueRef* __ret_ptr);
}
inline ::from::OpaqueRef(OpaqueRef::create)(::rs::StrRef s) {
  crubit::Slot<::from::OpaqueRef> __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::__crubit_thunk_create_u_x00000027a(&s,
                                                        __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}

namespace __crubit_internal {
extern "C" void __crubit_thunk_get_uarg_u_x00000027a(::from::OpaqueRef const&,
                                                     ::rs::StrRef* __ret_ptr);
}
inline ::rs::StrRef(OpaqueRef::get_arg)() const {
  auto&& self = *this;
  crubit::Slot<::rs::StrRef> __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::__crubit_thunk_get_uarg_u_x00000027a(
      self, __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}
namespace __crubit_internal {
extern "C" void
__crubit_thunk_Into_uinto_ufrom_ugolden_x0000003a_x0000003aOpaqueRef_x0000003c_x00000027_u_x0000003e_u_x00000026_x00000027a_x00000020str(
    ::from::OpaqueRef*, ::rs::StrRef* __ret_ptr);
}
inline ::from::OpaqueRef::operator ::rs::StrRef() {
  auto&& self = *this;
  crubit::Slot<::rs::StrRef> __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::
      __crubit_thunk_Into_uinto_ufrom_ugolden_x0000003a_x0000003aOpaqueRef_x0000003c_x00000027_u_x0000003e_u_x00000026_x00000027a_x00000020str(
          &self, __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}
namespace __crubit_internal {
extern "C" void
__crubit_thunk_From_ufrom_ufrom_ugolden_x0000003a_x0000003aOpaqueRef_x0000003c_x00000027_u_x0000003e_ufrom_ugolden_x0000003a_x0000003aOpaque(
    ::from::Opaque*, ::from::OpaqueRef* __ret_ptr);
}
inline ::from::OpaqueRef::OpaqueRef(::from::Opaque value) {
  __crubit_internal::
      __crubit_thunk_From_ufrom_ufrom_ugolden_x0000003a_x0000003aOpaqueRef_x0000003c_x00000027_u_x0000003e_ufrom_ugolden_x0000003a_x0000003aOpaque(
          &value, this);
}
inline void ::from::OpaqueRef::__crubit_field_offset_assertions() {
  using __crubit_assert_type = ::from::OpaqueRef;
  static_assert(0 == offsetof(__crubit_assert_type, __field0));
}
static_assert(
    sizeof(::from::StrAndBytes) == 16,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::from::StrAndBytes) == 8,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(::std::is_trivially_destructible_v<::from::StrAndBytes>);
static_assert(::std::is_trivially_move_constructible_v<::from::StrAndBytes>);
static_assert(::std::is_trivially_move_assignable_v<::from::StrAndBytes>);
inline ::from::StrAndBytes::StrAndBytes(::crubit::UnsafeRelocateTag,
                                        StrAndBytes&& value) {
  ::std::memcpy(this, &value, sizeof(value));
}

namespace __crubit_internal {
extern "C" bool __crubit_thunk_is_ustr(::from::StrAndBytes const&);
}
inline bool(StrAndBytes::is_str)() const {
  auto&& self = *this;
  return __crubit_internal::__crubit_thunk_is_ustr(self);
}

namespace __crubit_internal {
extern "C" ::std::uintptr_t __crubit_thunk_byte_ulen(
    ::from::StrAndBytes const&);
}
inline ::std::uintptr_t(StrAndBytes::byte_len)() const {
  auto&& self = *this;
  return __crubit_internal::__crubit_thunk_byte_ulen(self);
}
namespace __crubit_internal {
extern "C" void
__crubit_thunk_From_ufrom_ufrom_ugolden_x0000003a_x0000003aStrAndBytes_u_x00000026str(
    ::rs::StrRef*, ::from::StrAndBytes* __ret_ptr);
}
inline ::from::StrAndBytes::StrAndBytes(::rs::StrRef value) {
  __crubit_internal::
      __crubit_thunk_From_ufrom_ufrom_ugolden_x0000003a_x0000003aStrAndBytes_u_x00000026str(
          &value, this);
}
namespace __crubit_internal {
extern "C" void
__crubit_thunk_From_ufrom_ufrom_ugolden_x0000003a_x0000003aStrAndBytes_u_x00000026_x0000005bu8_x0000005d(
    ::rs::SliceRef<const ::std::uint8_t>*, ::from::StrAndBytes* __ret_ptr);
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
inline ::from::StrAndBytes::StrAndBytes(__CrubitParamT&& __crubit_arg) {
  ::rs::SliceRef<const ::std::uint8_t> value(
      ::std::forward<__CrubitParamT>(__crubit_arg));
  __crubit_internal::
      __crubit_thunk_From_ufrom_ufrom_ugolden_x0000003a_x0000003aStrAndBytes_u_x00000026_x0000005bu8_x0000005d(
          &value, this);
}
inline void ::from::StrAndBytes::__crubit_field_offset_assertions() {
  using __crubit_assert_type = ::from::StrAndBytes;
  static_assert(0 == offsetof(__crubit_assert_type, byte_len_));
  static_assert(8 == offsetof(__crubit_assert_type, is_str_));
}
}

#pragma clang assume_nonnull end

#pragma clang diagnostic pop
#endif  // CC_BINDINGS_FROM_RS_TEST_KNOWN_TRAITS_FROM_FROM_GOLDEN
