// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

// Automatically @generated C++ bindings for the following Rust crate:
// pair_golden

// clang-format off
#ifndef CC_BINDINGS_FROM_RS_TEST_BRIDGING_PAIR_PAIR_GOLDEN
#define CC_BINDINGS_FROM_RS_TEST_BRIDGING_PAIR_PAIR_GOLDEN

#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Wreturn-type-c-linkage"
#pragma clang diagnostic ignored "-Wunused-private-field"
#pragma clang diagnostic ignored "-Wdeprecated-declarations"
#pragma clang diagnostic ignored "-Wignored-attributes"
#pragma clang diagnostic ignored "-Wshadow"
#include "support/annotations_internal.h"
#include "support/internal/slot.h"

#include <array>
#include <cstddef>
#include <cstdint>
#include <cstring>
#include <memory>
#include <utility>

#pragma clang assume_nonnull begin

namespace pair {

struct CRUBIT_INTERNAL_RUST_TYPE(":: pair_golden :: NonMovable") alignas(4)
    NonMovable final {
 public:
  // `pair_golden::NonMovable` doesn't implement the `Default` trait
  NonMovable() = delete;

  // Drop::drop
  ~NonMovable();

  // C++ move operations are unavailable for this type. See
  // http://crubit.rs/rust/movable_types for an explanation of Rust types that
  // are C++ movable.
  NonMovable(NonMovable&&) = delete;
  ::pair::NonMovable& operator=(NonMovable&&) = delete;
  // `pair_golden::NonMovable` doesn't implement the `Clone` trait
  NonMovable(const NonMovable&) = delete;
  NonMovable& operator=(const NonMovable&) = delete;
  NonMovable(::crubit::UnsafeRelocateTag, NonMovable&& value);

 private:
  // Field type has been replaced with a blob of bytes: Field is private
  ::std::array<unsigned char, 4> _x;

 private:
  static void __crubit_field_offset_assertions();
};

// CRUBIT_ANNOTATE: must_bind=
::std::int32_t consume_pair_shared_ptr(
    ::std::pair<::std::shared_ptr<::std::int32_t> crubit_nonnull,
                ::std::int32_t>
        p);

// CRUBIT_ANNOTATE: must_bind=
::std::pair<::std::int32_t, ::std::int32_t> return_pair(::std::int32_t a,
                                                        ::std::int32_t b);

// CRUBIT_ANNOTATE: must_bind=
::std::pair<::std::shared_ptr<::std::int32_t> crubit_nonnull, ::std::int32_t>
return_pair_shared_ptr(
    ::std::shared_ptr<::std::int32_t> crubit_nonnull const& val,
    ::std::int32_t n);

// Error generating bindings for function
// `pair_golden::returns_non_movable_pair`: Error formatting function return
// type `cc_std::std::__crubit_mod_5::pair<pair_golden::NonMovable, i32>`:
// crubit.rs/errors/unsupported_type: Bridged type
// `cc_std::std::__crubit_mod_5::pair` cannot be passed by value because
// `pair_golden::NonMovable` is not C++ move-constructible. See
// crubit.rs/rust/movable_types for what types are C++ movable.

// CRUBIT_ANNOTATE: must_bind=
::std::pair<::std::int32_t, ::std::int32_t> roundtrip_pair(
    ::std::pair<::std::int32_t, ::std::int32_t> p);

// CRUBIT_ANNOTATE: must_bind=
::std::int32_t sum_pair_by_ref(
    ::std::pair<::std::int32_t, ::std::int32_t> const& p);

// CRUBIT_ANNOTATE: must_bind=
::std::int32_t take_pair_by_value(
    ::std::pair<::std::int32_t, ::std::int32_t> p);

// Error generating bindings for function `pair_golden::takes_non_movable_pair`:
// Error handling parameter #0 of type
// `cc_std::std::__crubit_mod_5::pair<pair_golden::NonMovable, i32>`:
// crubit.rs/errors/unsupported_type: Bridged type
// `cc_std::std::__crubit_mod_5::pair` cannot be passed by value because
// `pair_golden::NonMovable` is not C++ move-constructible. See
// crubit.rs/rust/movable_types for what types are C++ movable.

static_assert(
    sizeof(::pair::NonMovable) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::pair::NonMovable) == 4,
    "Verify that ADT layout didn't change since this header got generated");
namespace __crubit_internal {
extern "C" void
__crubit_thunk_Drop_udrop_upair_ugolden_x0000003a_x0000003aNonMovable(
    ::pair::NonMovable&);
}
inline ::pair::NonMovable::~NonMovable() {
  __crubit_internal::
      __crubit_thunk_Drop_udrop_upair_ugolden_x0000003a_x0000003aNonMovable(
          *this);
}
inline ::pair::NonMovable::NonMovable(::crubit::UnsafeRelocateTag,
                                      NonMovable&& value) {
  ::std::memcpy(this, &value, sizeof(value));
}
inline void ::pair::NonMovable::__crubit_field_offset_assertions() {
  using __crubit_assert_type = ::pair::NonMovable;
  static_assert(0 == offsetof(__crubit_assert_type, _x));
}
namespace __crubit_internal {
extern "C" ::std::int32_t __crubit_thunk_consume_upair_ushared_uptr(
    ::std::pair<::std::shared_ptr<::std::int32_t> crubit_nonnull,
                ::std::int32_t>*);
}
inline ::std::int32_t consume_pair_shared_ptr(
    ::std::pair<::std::shared_ptr<::std::int32_t> crubit_nonnull,
                ::std::int32_t>
        p) {
  static_assert(
      sizeof(::std::pair<::std::shared_ptr<::std::int32_t> crubit_nonnull,
                         ::std::int32_t>) == 24 &&
          alignof(::std::pair<::std::shared_ptr<::std::int32_t> crubit_nonnull,
                              ::std::int32_t>) == 8,
      "Verify that C++ layout-equivalent type has the same size and alignment "
      "as the Rust type");
  crubit::Slot p_slot((::std::move(p)));
  return __crubit_internal::__crubit_thunk_consume_upair_ushared_uptr(
      p_slot.Get());
}

namespace __crubit_internal {
extern "C" void __crubit_thunk_return_upair(
    ::std::int32_t, ::std::int32_t,
    ::std::pair<::std::int32_t, ::std::int32_t>* __ret_ptr);
}
inline ::std::pair<::std::int32_t, ::std::int32_t> return_pair(
    ::std::int32_t a, ::std::int32_t b) {
  static_assert(sizeof(::std::pair<::std::int32_t, ::std::int32_t>) == 8 &&
                    alignof(::std::pair<::std::int32_t, ::std::int32_t>) == 4,
                "Verify that C++ layout-equivalent type has the same size and "
                "alignment as the Rust type");
  crubit::Slot<::std::pair<::std::int32_t, ::std::int32_t>>
      __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::__crubit_thunk_return_upair(a, b, __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}

namespace __crubit_internal {
extern "C" void __crubit_thunk_return_upair_ushared_uptr(
    ::std::shared_ptr<::std::int32_t> crubit_nonnull const&, ::std::int32_t,
    ::std::pair<::std::shared_ptr<::std::int32_t> crubit_nonnull,
                ::std::int32_t>* __ret_ptr);
}
inline ::std::pair<::std::shared_ptr<::std::int32_t> crubit_nonnull,
                   ::std::int32_t>
return_pair_shared_ptr(
    ::std::shared_ptr<::std::int32_t> crubit_nonnull const& val,
    ::std::int32_t n) {
  static_assert(
      sizeof(::std::pair<::std::shared_ptr<::std::int32_t> crubit_nonnull,
                         ::std::int32_t>) == 24 &&
          alignof(::std::pair<::std::shared_ptr<::std::int32_t> crubit_nonnull,
                              ::std::int32_t>) == 8,
      "Verify that C++ layout-equivalent type has the same size and alignment "
      "as the Rust type");
  crubit::Slot<::std::pair<::std::shared_ptr<::std::int32_t> crubit_nonnull,
                           ::std::int32_t>>
      __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::__crubit_thunk_return_upair_ushared_uptr(
      val, n, __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}

namespace __crubit_internal {
extern "C" void __crubit_thunk_roundtrip_upair(
    ::std::pair<::std::int32_t, ::std::int32_t>*,
    ::std::pair<::std::int32_t, ::std::int32_t>* __ret_ptr);
}
inline ::std::pair<::std::int32_t, ::std::int32_t> roundtrip_pair(
    ::std::pair<::std::int32_t, ::std::int32_t> p) {
  static_assert(sizeof(::std::pair<::std::int32_t, ::std::int32_t>) == 8 &&
                    alignof(::std::pair<::std::int32_t, ::std::int32_t>) == 4,
                "Verify that C++ layout-equivalent type has the same size and "
                "alignment as the Rust type");
  static_assert(sizeof(::std::pair<::std::int32_t, ::std::int32_t>) == 8 &&
                    alignof(::std::pair<::std::int32_t, ::std::int32_t>) == 4,
                "Verify that C++ layout-equivalent type has the same size and "
                "alignment as the Rust type");
  crubit::Slot<::std::pair<::std::int32_t, ::std::int32_t>>
      __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::__crubit_thunk_roundtrip_upair(&p, __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}

namespace __crubit_internal {
extern "C" ::std::int32_t __crubit_thunk_sum_upair_uby_uref(
    ::std::pair<::std::int32_t, ::std::int32_t> const&);
}
inline ::std::int32_t sum_pair_by_ref(
    ::std::pair<::std::int32_t, ::std::int32_t> const& p) {
  return __crubit_internal::__crubit_thunk_sum_upair_uby_uref(p);
}

namespace __crubit_internal {
extern "C" ::std::int32_t __crubit_thunk_take_upair_uby_uvalue(
    ::std::pair<::std::int32_t, ::std::int32_t>*);
}
inline ::std::int32_t take_pair_by_value(
    ::std::pair<::std::int32_t, ::std::int32_t> p) {
  static_assert(sizeof(::std::pair<::std::int32_t, ::std::int32_t>) == 8 &&
                    alignof(::std::pair<::std::int32_t, ::std::int32_t>) == 4,
                "Verify that C++ layout-equivalent type has the same size and "
                "alignment as the Rust type");
  return __crubit_internal::__crubit_thunk_take_upair_uby_uvalue(&p);
}

}

#pragma clang assume_nonnull end

#pragma clang diagnostic pop
#endif  // CC_BINDINGS_FROM_RS_TEST_BRIDGING_PAIR_PAIR_GOLDEN
