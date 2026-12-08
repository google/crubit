// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

// Automatically @generated C++ bindings for the following Rust crate:
// return_position_impl_trait_golden

// clang-format off
#ifndef CC_BINDINGS_FROM_RS_TEST_RETURN_POSITION_IMPL_TRAIT_RETURN_POSITION_IMPL_TRAIT_GOLDEN
#define CC_BINDINGS_FROM_RS_TEST_RETURN_POSITION_IMPL_TRAIT_RETURN_POSITION_IMPL_TRAIT_GOLDEN

#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Wreturn-type-c-linkage"
#pragma clang diagnostic ignored "-Wunused-private-field"
#pragma clang diagnostic ignored "-Wdeprecated-declarations"
#pragma clang diagnostic ignored "-Wignored-attributes"
#pragma clang diagnostic ignored "-Wshadow"
#include "support/annotations_internal.h"
#include "support/internal/memswap.h"
#include "support/internal/slot.h"
#include "support/lifetime_annotations.h"
#include "support/rs/dyn_erased_future.h"

#include <array>
#include <cstddef>
#include <cstdint>
#include <cstring>
#include <utility>

#pragma clang assume_nonnull begin

namespace return_position_impl_trait {

struct CRUBIT_INTERNAL_RUST_TYPE(
    ":: return_position_impl_trait_golden :: ArcWrapper") alignas(4)
    [[clang::trivial_abi]] ArcWrapper final {
 public:
  // Default::default
  ArcWrapper();

  // Drop::drop
  ~ArcWrapper();

  ArcWrapper(ArcWrapper&&) noexcept;
  ::return_position_impl_trait::ArcWrapper& operator=(ArcWrapper&&) noexcept;

  // Clone::clone
  ArcWrapper(const ArcWrapper&) noexcept;

  // Clone::clone_from
  ::return_position_impl_trait::ArcWrapper& operator=(
      const ArcWrapper&) noexcept;

  ArcWrapper(::crubit::UnsafeRelocateTag, ArcWrapper&& value);

  ::std::uintptr_t refcount() const;

 private:
  // Field type has been replaced with a blob of bytes: Field is private
  ::std::array<unsigned char, 4> arc;

 private:
  static void __crubit_field_offset_assertions();
};

// Error generating bindings for function
// `return_position_impl_trait_golden::return_impl_drop`: Error formatting
// function return type `impl std::ops::Drop + 'static`: The following Rust type
// is not supported yet: impl std::ops::Drop + 'static

::crubit::DynErasedFuture<::std::int32_t> return_impl_future_trivial(
    ::std::int32_t x);

::crubit::DynErasedFuture<void> return_impl_future_with_drop(
    ::return_position_impl_trait::ArcWrapper const* $(__anon1)
        crubit_nonnull wrapper CRUBIT_LIFETIME_BOUND);

// Error generating bindings for function
// `return_position_impl_trait_golden::return_impl_iterator_trivial`: Error
// formatting function return type `impl std::iter::Iterator<Item = i32> +
// 'static`: The following Rust type is not supported yet: impl
// std::iter::Iterator<Item = i32> + 'static

// Error generating bindings for function
// `return_position_impl_trait_golden::return_impl_iterator_with_drop`: Error
// formatting function return type `impl std::iter::Iterator<Item = ()> +
// 'static`: The following Rust type is not supported yet: impl
// std::iter::Iterator<Item = ()> + 'static

static_assert(
    sizeof(::return_position_impl_trait::ArcWrapper) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::return_position_impl_trait::ArcWrapper) == 4,
    "Verify that ADT layout didn't change since this header got generated");
namespace __crubit_internal {
extern "C" void
__crubit_thunk_Default_udefault_ureturn_uposition_uimpl_utrait_ugolden_x0000003a_x0000003aArcWrapper(
    CRUBIT_INTERNAL_NOESCAPE::return_position_impl_trait::ArcWrapper*
        __ret_ptr);
}
inline ::return_position_impl_trait::ArcWrapper::ArcWrapper() {
  __crubit_internal::
      __crubit_thunk_Default_udefault_ureturn_uposition_uimpl_utrait_ugolden_x0000003a_x0000003aArcWrapper(
          this);
}
namespace __crubit_internal {
extern "C" void
__crubit_thunk_Drop_udrop_ureturn_uposition_uimpl_utrait_ugolden_x0000003a_x0000003aArcWrapper(
    ::return_position_impl_trait::ArcWrapper&);
}
inline ::return_position_impl_trait::ArcWrapper::~ArcWrapper() {
  __crubit_internal::
      __crubit_thunk_Drop_udrop_ureturn_uposition_uimpl_utrait_ugolden_x0000003a_x0000003aArcWrapper(
          *this);
}
inline ::return_position_impl_trait::ArcWrapper::ArcWrapper(
    ArcWrapper&& other) noexcept
    : ArcWrapper() {
  *this = ::std::move(other);
}
inline ::return_position_impl_trait::ArcWrapper& ::return_position_impl_trait::
    ArcWrapper::operator=(ArcWrapper&& other) noexcept {
  crubit::MemSwap(*this, other);
  return *this;
}
namespace __crubit_internal {
extern "C" void
__crubit_thunk_Clone_uclone_ureturn_uposition_uimpl_utrait_ugolden_x0000003a_x0000003aArcWrapper(
    ::return_position_impl_trait::ArcWrapper const&,
    CRUBIT_INTERNAL_NOESCAPE::return_position_impl_trait::ArcWrapper*
        __ret_ptr);
}
namespace __crubit_internal {
extern "C" void
__crubit_thunk_Clone_uclone_ufrom_ureturn_uposition_uimpl_utrait_ugolden_x0000003a_x0000003aArcWrapper(
    ::return_position_impl_trait::ArcWrapper&,
    ::return_position_impl_trait::ArcWrapper const&);
}
inline ::return_position_impl_trait::ArcWrapper::ArcWrapper(
    const ArcWrapper& other) noexcept {
  __crubit_internal::
      __crubit_thunk_Clone_uclone_ureturn_uposition_uimpl_utrait_ugolden_x0000003a_x0000003aArcWrapper(
          other, this);
}
inline ::return_position_impl_trait::ArcWrapper& ::return_position_impl_trait::
    ArcWrapper::operator=(const ArcWrapper& other) noexcept {
  if (this != &other) {
    __crubit_internal::
        __crubit_thunk_Clone_uclone_ufrom_ureturn_uposition_uimpl_utrait_ugolden_x0000003a_x0000003aArcWrapper(
            *this, other);
  }
  return *this;
}
inline ::return_position_impl_trait::ArcWrapper::ArcWrapper(
    ::crubit::UnsafeRelocateTag, ArcWrapper&& value) {
  ::std::memcpy(this, &value, sizeof(value));
}

namespace __crubit_internal {
extern "C" ::std::uintptr_t __crubit_thunk_refcount(
    ::return_position_impl_trait::ArcWrapper const&);
}
inline ::std::uintptr_t(ArcWrapper::refcount)() const {
  auto&& self = *this;
  return __crubit_internal::__crubit_thunk_refcount(self);
}
inline void ::return_position_impl_trait::ArcWrapper::
    __crubit_field_offset_assertions() {
  using __crubit_assert_type = ::return_position_impl_trait::ArcWrapper;
  static_assert(0 == offsetof(__crubit_assert_type, arc));
}
namespace __crubit_internal {
extern "C" void __crubit_thunk_return_uimpl_ufuture_utrivial(
    ::std::int32_t,
    CRUBIT_INTERNAL_NOESCAPE::crubit::DynErasedFuture<::std::int32_t>*
        __ret_ptr);
}
inline ::crubit::DynErasedFuture<::std::int32_t> return_impl_future_trivial(
    ::std::int32_t x) {
  ::crubit::Slot<::crubit::DynErasedFuture<::std::int32_t>>
      __return_value_ret_val_holder;
  __crubit_internal::__crubit_thunk_return_uimpl_ufuture_utrivial(
      x, __return_value_ret_val_holder.Get());
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}

namespace __crubit_internal {
extern "C" void __crubit_thunk_return_uimpl_ufuture_uwith_udrop(
    ::return_position_impl_trait::ArcWrapper const* $(__anon1) crubit_nonnull,
    CRUBIT_INTERNAL_NOESCAPE::crubit::DynErasedFuture<void>* __ret_ptr);
}
inline ::crubit::DynErasedFuture<void> return_impl_future_with_drop(
    ::return_position_impl_trait::ArcWrapper const* $(__anon1)
        crubit_nonnull wrapper CRUBIT_LIFETIME_BOUND) {
  ::crubit::Slot<::crubit::DynErasedFuture<void>> __return_value_ret_val_holder;
  __crubit_internal::__crubit_thunk_return_uimpl_ufuture_uwith_udrop(
      wrapper, __return_value_ret_val_holder.Get());
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}

}

#pragma clang assume_nonnull end

#pragma clang diagnostic pop
#endif  // CC_BINDINGS_FROM_RS_TEST_RETURN_POSITION_IMPL_TRAIT_RETURN_POSITION_IMPL_TRAIT_GOLDEN
