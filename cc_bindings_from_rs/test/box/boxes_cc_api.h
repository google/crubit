// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

// Automatically @generated C++ bindings for the following Rust crate:
// boxes_golden

// clang-format off
#ifndef CC_BINDINGS_FROM_RS_TEST_BOX_BOXES_GOLDEN
#define CC_BINDINGS_FROM_RS_TEST_BOX_BOXES_GOLDEN

#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Wreturn-type-c-linkage"
#pragma clang diagnostic ignored "-Wunused-private-field"
#pragma clang diagnostic ignored "-Wdeprecated-declarations"
#pragma clang diagnostic ignored "-Wignored-attributes"
#pragma clang diagnostic ignored "-Wshadow"
#include "support/annotations_internal.h"
#include "support/internal/memswap.h"
#include "support/internal/slot.h"
#include "support/movable.h"
#include "support/rs/box.h"
#include "support/rs/traits.h"

#include <array>
#include <cstddef>
#include <cstdint>
#include <cstring>
#include <type_traits>
#include <utility>

#include "support/rs_std/rs_core.h"

#pragma clang assume_nonnull begin

namespace boxes {

struct CRUBIT_INTERNAL_RUST_TYPE(":: boxes_golden :: Holder") alignas(8)
    [[clang::trivial_abi]] Holder final {
 public:
  // Type is not a C++ aggregate: Type has a manual `Default` implementation

  // Default::default
  Holder();

  // Drop::drop
  ~Holder();

  Holder(Holder&&) noexcept;
  ::boxes::Holder& operator=(Holder&&) noexcept;

  // `boxes_golden::Holder` doesn't implement the `Clone` trait
  Holder(const Holder&) = delete;
  Holder& operator=(const Holder&) = delete;
  Holder(::crubit::UnsafeRelocateTag, Holder&& value);

  union {
    ::rs::Box<::std::int32_t> b;
  };

 private:
  static void __crubit_field_offset_assertions();
};

struct CRUBIT_INTERNAL_RUST_TYPE(":: boxes_golden :: NotUnpin") alignas(4)
    [[clang::trivial_abi]] NotUnpin final {
 public:
  // Type is not a C++ aggregate: Field `_pin` is not public

  // `boxes_golden::NotUnpin` doesn't implement the `Default` trait
  NotUnpin() = delete;

  // No custom `Drop` impl and no custom "drop glue" required
  ~NotUnpin() = default;
  NotUnpin(NotUnpin&&) = default;
  NotUnpin& operator=(NotUnpin&&) = default;

  // `boxes_golden::NotUnpin` doesn't implement the `Clone` trait
  NotUnpin(const NotUnpin&) = delete;
  NotUnpin& operator=(const NotUnpin&) = delete;
  NotUnpin(::crubit::UnsafeRelocateTag, NotUnpin&& value);

  union {
    ::std::int32_t val;
  };
  // Field `_pin` omitted: C++ does not support zero-sized types.
 private:
  static void __crubit_field_offset_assertions();
};

struct CRUBIT_INTERNAL_RUST_TYPE(":: boxes_golden :: OptHolder") alignas(8)
    OptHolder final {
 public:
  // Type is not a C++ aggregate: Field `o` has a type unsupported in C++

  // `boxes_golden::OptHolder` doesn't implement the `Default` trait
  OptHolder() = delete;

  // Drop::drop
  ~OptHolder();

  // C++ move operations are unavailable for this type. See
  // http://crubit.rs/rust/movable_types for an explanation of Rust types that
  // are C++ movable.
  OptHolder(OptHolder&&) = delete;
  ::boxes::OptHolder& operator=(OptHolder&&) = delete;
  // `boxes_golden::OptHolder` doesn't implement the `Clone` trait
  OptHolder(const OptHolder&) = delete;
  OptHolder& operator=(const OptHolder&) = delete;
  OptHolder(::crubit::UnsafeRelocateTag, OptHolder&& value);

 private:
  // Field type has been replaced with a blob of bytes: Failed to format type
  // for the definition of `std::alloc::Global`: Zero-sized types (ZSTs) are not
  // supported (b/258259459)
  ::std::array<unsigned char, 8> o;

 private:
  static void __crubit_field_offset_assertions();
};

struct CRUBIT_INTERNAL_RUST_TYPE(":: boxes_golden :: Point")
    [[clang::trivial_abi]] Point final {
 public:
  ::std::int32_t x{};
  ::std::int32_t y{};

 private:
  static void __crubit_field_offset_assertions();
};

struct CRUBIT_INTERNAL_RUST_TYPE(":: boxes_golden :: Tracked") alignas(8)
    [[clang::trivial_abi]] Tracked final {
 public:
  // `boxes_golden::Tracked` doesn't implement the `Default` trait
  Tracked() = delete;

  // Drop::drop
  ~Tracked();

  // Clone::clone
  Tracked(const Tracked&) noexcept;

  // Clone::clone_from
  ::boxes::Tracked& operator=(const Tracked&) noexcept;

  Tracked(::crubit::UnsafeRelocateTag, Tracked&& value);

 private:
  // Field type has been replaced with a blob of bytes: Field is private
  ::std::array<unsigned char, 8> __field0;

 private:
  static void __crubit_field_offset_assertions();
};

struct CRUBIT_INTERNAL_RUST_TYPE(":: boxes_golden :: UnmovableHolder") alignas(
    8) UnmovableHolder final {
 public:
  // Type is not a C++ aggregate: Field `b` requires drop glue but is not
  // C++-movable

  // `boxes_golden::UnmovableHolder` doesn't implement the `Default` trait
  UnmovableHolder() = delete;

  // Drop::drop
  ~UnmovableHolder();

  // C++ move operations are unavailable for this type. See
  // http://crubit.rs/rust/movable_types for an explanation of Rust types that
  // are C++ movable.
  UnmovableHolder(UnmovableHolder&&) = delete;
  ::boxes::UnmovableHolder& operator=(UnmovableHolder&&) = delete;
  // `boxes_golden::UnmovableHolder` doesn't implement the `Clone` trait
  UnmovableHolder(const UnmovableHolder&) = delete;
  UnmovableHolder& operator=(const UnmovableHolder&) = delete;
  UnmovableHolder(::crubit::UnsafeRelocateTag, UnmovableHolder&& value);

  union {
    ::rs::Box<::std::int32_t> b;
  };

 private:
  static void __crubit_field_offset_assertions();
};

::boxes::Tracked clone_handle(::boxes::Tracked const& t);

// Error generating bindings for function `boxes_golden::consume_box`: Error
// handling parameter `b`: Failed to format type for the definition of
// `std::alloc::Global`: Zero-sized types (ZSTs) are not supported (b/258259459)

// Error generating bindings for function `boxes_golden::consume_opt_box`: Error
// handling parameter #0 of type `std::option::Option<std::boxed::Box<i32>>`:
// Failed to format type for the definition of `std::alloc::Global`: Zero-sized
// types (ZSTs) are not supported (b/258259459)

// Error generating bindings for function `boxes_golden::consume_slice_box`:
// Error handling parameter `b`: The following Rust type is not supported yet:
// [i32]

// Error generating bindings for function `boxes_golden::consume_str_box`: Error
// handling parameter `s`: The following Rust type is not supported yet: str

// Error generating bindings for function `boxes_golden::consume_tracked`: Error
// handling parameter `_b`: Failed to format type for the definition of
// `std::alloc::Global`: Zero-sized types (ZSTs) are not supported (b/258259459)

::std::int32_t holder_value(::boxes::Holder const& h);

// Error generating bindings for function `boxes_golden::make_box`: Failed to
// format type for the definition of `std::alloc::Global`: Zero-sized types
// (ZSTs) are not supported (b/258259459)

// Error generating bindings for function `boxes_golden::make_box_not_unpin`:
// Failed to format type for the definition of `std::alloc::Global`: Zero-sized
// types (ZSTs) are not supported (b/258259459)

// Error generating bindings for function `boxes_golden::make_boxed_point`:
// Failed to format type for the definition of `std::alloc::Global`: Zero-sized
// types (ZSTs) are not supported (b/258259459)

::boxes::Holder make_holder();

// Error generating bindings for function `boxes_golden::make_opt_box`: Error
// formatting function return type `std::option::Option<std::boxed::Box<i32>>`:
// Failed to format type for the definition of `std::alloc::Global`: Zero-sized
// types (ZSTs) are not supported (b/258259459)

// Error generating bindings for function `boxes_golden::make_opt_box_slice`:
// Error formatting function return type
// `std::option::Option<std::boxed::Box<[i32]>>`: The following Rust type is not
// supported yet: [i32]

// Error generating bindings for function `boxes_golden::make_opt_box_str`:
// Error formatting function return type
// `std::option::Option<std::boxed::Box<str>>`: The following Rust type is not
// supported yet: str

// Error generating bindings for function `boxes_golden::make_opt_pin_box`:
// Error formatting function return type
// `std::option::Option<std::pin::Pin<std::boxed::Box<boxes_golden::NotUnpin>>>`:
// Failed to format type for the definition of `std::alloc::Global`: Zero-sized
// types (ZSTs) are not supported (b/258259459)

// Error generating bindings for function `boxes_golden::make_pin_box`: Failed
// to format type for the definition of `std::alloc::Global`: Zero-sized types
// (ZSTs) are not supported (b/258259459)

// Error generating bindings for function
// `boxes_golden::make_pin_box_not_unpin`: Failed to format type for the
// definition of `std::alloc::Global`: Zero-sized types (ZSTs) are not supported
// (b/258259459)

// Error generating bindings for function `boxes_golden::make_slice_box`: The
// following Rust type is not supported yet: [i32]

// Error generating bindings for function `boxes_golden::make_str_box`: The
// following Rust type is not supported yet: str

// Error generating bindings for function `boxes_golden::make_tracked_box`:
// Failed to format type for the definition of `std::alloc::Global`: Zero-sized
// types (ZSTs) are not supported (b/258259459)

::rs::Movable<::boxes::UnmovableHolder> make_unmovable_holder();

// Error generating bindings for function `boxes_golden::mutate_box`: Error
// handling parameter `b`: Failed to format the referent of the reference type
// `&'static mut std::boxed::Box<i32>`: Failed to format type for the definition
// of `std::alloc::Global`: Zero-sized types (ZSTs) are not supported
// (b/258259459)

// Error generating bindings for function `boxes_golden::opt_box_value`: Error
// handling parameter #0 of type `std::option::Option<&'__anon1
// std::boxed::Box<i32>>`: Failed to format the referent of the reference type
// `&'static std::boxed::Box<i32>`: Failed to format type for the definition of
// `std::alloc::Global`: Zero-sized types (ZSTs) are not supported (b/258259459)

// Error generating bindings for function `boxes_golden::point_x`: Error
// handling parameter `b`: Failed to format type for the definition of
// `std::alloc::Global`: Zero-sized types (ZSTs) are not supported (b/258259459)

// Error generating bindings for function `boxes_golden::read_box`: Error
// handling parameter `b`: Failed to format the referent of the reference type
// `&'static std::boxed::Box<i32>`: Failed to format type for the definition of
// `std::alloc::Global`: Zero-sized types (ZSTs) are not supported (b/258259459)

// Error generating bindings for function `boxes_golden::read_pin_box`: Error
// handling parameter `b`: Failed to format the referent of the reference type
// `&'static std::pin::Pin<std::boxed::Box<i32>>`: Failed to format type for the
// definition of `std::alloc::Global`: Zero-sized types (ZSTs) are not supported
// (b/258259459)

// Error generating bindings for function `boxes_golden::roundtrip_box`: Error
// handling parameter `b`: Failed to format type for the definition of
// `std::alloc::Global`: Zero-sized types (ZSTs) are not supported (b/258259459)

// Error generating bindings for function `boxes_golden::str_box_len`: Error
// handling parameter `s`: Failed to format the referent of the reference type
// `&'static std::boxed::Box<str>`: The following Rust type is not supported
// yet: str

// Error generating bindings for function `boxes_golden::sum_slice_box`: Error
// handling parameter `b`: Failed to format the referent of the reference type
// `&'static std::boxed::Box<[i32]>`: The following Rust type is not supported
// yet: [i32]

::std::uintptr_t tracked_strong_count(::boxes::Tracked const& t);

}

template <>
struct ::rs::impl<::boxes::NotUnpin, ::rs::core::marker::Unpin> {
  static constexpr bool kIsImplemented = false;
};

namespace boxes {

static_assert(
    sizeof(::boxes::Holder) == 8,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::boxes::Holder) == 8,
    "Verify that ADT layout didn't change since this header got generated");
namespace __crubit_internal {
extern "C" void
__crubit_thunk_Default_udefault_uboxes_ugolden_x0000003a_x0000003aHolder(
    ::boxes::Holder* __ret_ptr);
}
inline ::boxes::Holder::Holder() {
  __crubit_internal::
      __crubit_thunk_Default_udefault_uboxes_ugolden_x0000003a_x0000003aHolder(
          this);
}
namespace __crubit_internal {
extern "C" void
__crubit_thunk_Drop_udrop_uboxes_ugolden_x0000003a_x0000003aHolder(
    ::boxes::Holder&);
}
inline ::boxes::Holder::~Holder() {
  __crubit_internal::
      __crubit_thunk_Drop_udrop_uboxes_ugolden_x0000003a_x0000003aHolder(*this);
}
inline ::boxes::Holder::Holder(Holder&& other) noexcept : Holder() {
  *this = ::std::move(other);
}
inline ::boxes::Holder& ::boxes::Holder::operator=(Holder&& other) noexcept {
  crubit::MemSwap(*this, other);
  return *this;
}
inline ::boxes::Holder::Holder(::crubit::UnsafeRelocateTag, Holder&& value) {
  ::std::memcpy(this, &value, sizeof(value));
}
inline void ::boxes::Holder::__crubit_field_offset_assertions() {
  using __crubit_assert_type = ::boxes::Holder;
  static_assert(0 == offsetof(__crubit_assert_type, b));
}
static_assert(
    sizeof(::boxes::NotUnpin) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::boxes::NotUnpin) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(::std::is_trivially_destructible_v<::boxes::NotUnpin>);
static_assert(::std::is_trivially_move_constructible_v<::boxes::NotUnpin>);
static_assert(::std::is_trivially_move_assignable_v<::boxes::NotUnpin>);
inline ::boxes::NotUnpin::NotUnpin(::crubit::UnsafeRelocateTag,
                                   NotUnpin&& value) {
  ::std::memcpy(this, &value, sizeof(value));
}
inline void ::boxes::NotUnpin::__crubit_field_offset_assertions() {
  using __crubit_assert_type = ::boxes::NotUnpin;
  static_assert(0 == offsetof(__crubit_assert_type, val));
}
static_assert(
    sizeof(::boxes::OptHolder) == 8,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::boxes::OptHolder) == 8,
    "Verify that ADT layout didn't change since this header got generated");
namespace __crubit_internal {
extern "C" void
__crubit_thunk_Drop_udrop_uboxes_ugolden_x0000003a_x0000003aOptHolder(
    ::boxes::OptHolder&);
}
inline ::boxes::OptHolder::~OptHolder() {
  __crubit_internal::
      __crubit_thunk_Drop_udrop_uboxes_ugolden_x0000003a_x0000003aOptHolder(
          *this);
}
inline ::boxes::OptHolder::OptHolder(::crubit::UnsafeRelocateTag,
                                     OptHolder&& value) {
  ::std::memcpy(this, &value, sizeof(value));
}
inline void ::boxes::OptHolder::__crubit_field_offset_assertions() {
  using __crubit_assert_type = ::boxes::OptHolder;
  static_assert(0 == offsetof(__crubit_assert_type, o));
}
static_assert(
    sizeof(::boxes::Point) == 8,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::boxes::Point) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(::std::is_trivially_destructible_v<::boxes::Point>);
static_assert(::std::is_trivially_move_constructible_v<::boxes::Point>);
static_assert(::std::is_trivially_move_assignable_v<::boxes::Point>);
inline void ::boxes::Point::__crubit_field_offset_assertions() {
  using __crubit_assert_type = ::boxes::Point;
  static_assert(0 == offsetof(__crubit_assert_type, x));
  static_assert(4 == offsetof(__crubit_assert_type, y));
}
static_assert(
    sizeof(::boxes::Tracked) == 8,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::boxes::Tracked) == 8,
    "Verify that ADT layout didn't change since this header got generated");
namespace __crubit_internal {
extern "C" void
__crubit_thunk_Drop_udrop_uboxes_ugolden_x0000003a_x0000003aTracked(
    ::boxes::Tracked&);
}
inline ::boxes::Tracked::~Tracked() {
  __crubit_internal::
      __crubit_thunk_Drop_udrop_uboxes_ugolden_x0000003a_x0000003aTracked(
          *this);
}
namespace __crubit_internal {
extern "C" void
__crubit_thunk_Clone_uclone_uboxes_ugolden_x0000003a_x0000003aTracked(
    ::boxes::Tracked const&, ::boxes::Tracked* __ret_ptr);
}
namespace __crubit_internal {
extern "C" void
__crubit_thunk_Clone_uclone_ufrom_uboxes_ugolden_x0000003a_x0000003aTracked(
    ::boxes::Tracked&, ::boxes::Tracked const&);
}
inline ::boxes::Tracked::Tracked(const Tracked& other) noexcept {
  __crubit_internal::
      __crubit_thunk_Clone_uclone_uboxes_ugolden_x0000003a_x0000003aTracked(
          other, this);
}
inline ::boxes::Tracked& ::boxes::Tracked::operator=(
    const Tracked& other) noexcept {
  if (this != &other) {
    __crubit_internal::
        __crubit_thunk_Clone_uclone_ufrom_uboxes_ugolden_x0000003a_x0000003aTracked(
            *this, other);
  }
  return *this;
}
inline ::boxes::Tracked::Tracked(::crubit::UnsafeRelocateTag, Tracked&& value) {
  ::std::memcpy(this, &value, sizeof(value));
}
inline void ::boxes::Tracked::__crubit_field_offset_assertions() {
  using __crubit_assert_type = ::boxes::Tracked;
  static_assert(0 == offsetof(__crubit_assert_type, __field0));
}
static_assert(
    sizeof(::boxes::UnmovableHolder) == 8,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::boxes::UnmovableHolder) == 8,
    "Verify that ADT layout didn't change since this header got generated");
namespace __crubit_internal {
extern "C" void
__crubit_thunk_Drop_udrop_uboxes_ugolden_x0000003a_x0000003aUnmovableHolder(
    ::boxes::UnmovableHolder&);
}
inline ::boxes::UnmovableHolder::~UnmovableHolder() {
  __crubit_internal::
      __crubit_thunk_Drop_udrop_uboxes_ugolden_x0000003a_x0000003aUnmovableHolder(
          *this);
}
inline ::boxes::UnmovableHolder::UnmovableHolder(::crubit::UnsafeRelocateTag,
                                                 UnmovableHolder&& value) {
  ::std::memcpy(this, &value, sizeof(value));
}
inline void ::boxes::UnmovableHolder::__crubit_field_offset_assertions() {
  using __crubit_assert_type = ::boxes::UnmovableHolder;
  static_assert(0 == offsetof(__crubit_assert_type, b));
}
namespace __crubit_internal {
extern "C" void __crubit_thunk_clone_uhandle(::boxes::Tracked const&,
                                             ::boxes::Tracked* __ret_ptr);
}
inline ::boxes::Tracked clone_handle(::boxes::Tracked const& t) {
  crubit::Slot<::boxes::Tracked> __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::__crubit_thunk_clone_uhandle(t, __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}

namespace __crubit_internal {
extern "C" ::std::int32_t __crubit_thunk_holder_uvalue(::boxes::Holder const&);
}
inline ::std::int32_t holder_value(::boxes::Holder const& h) {
  return __crubit_internal::__crubit_thunk_holder_uvalue(h);
}

namespace __crubit_internal {
extern "C" void __crubit_thunk_make_uholder(::boxes::Holder* __ret_ptr);
}
inline ::boxes::Holder make_holder() {
  crubit::Slot<::boxes::Holder> __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::__crubit_thunk_make_uholder(__return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}

namespace __crubit_internal {
extern "C" void __crubit_thunk_make_uunmovable_uholder(
    ::boxes::UnmovableHolder* __ret_ptr);
}
inline ::rs::Movable<::boxes::UnmovableHolder> make_unmovable_holder() {
  crubit::Slot<::boxes::UnmovableHolder> __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::__crubit_thunk_make_uunmovable_uholder(
      __return_value_storage);
  return ::rs::Movable<::boxes::UnmovableHolder>::TakeFromSlot(
      ::std::move(__return_value_ret_val_holder));
}

namespace __crubit_internal {
extern "C" ::std::uintptr_t __crubit_thunk_tracked_ustrong_ucount(
    ::boxes::Tracked const&);
}
inline ::std::uintptr_t tracked_strong_count(::boxes::Tracked const& t) {
  return __crubit_internal::__crubit_thunk_tracked_ustrong_ucount(t);
}

}

#pragma clang assume_nonnull end

#pragma clang diagnostic pop
#endif  // CC_BINDINGS_FROM_RS_TEST_BOX_BOXES_GOLDEN
