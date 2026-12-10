// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

// Automatically @generated C++ bindings for the following Rust crate:
// never_golden

// clang-format off
#ifndef CC_BINDINGS_FROM_RS_TEST_NEVER_NEVER_GOLDEN
#define CC_BINDINGS_FROM_RS_TEST_NEVER_NEVER_GOLDEN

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
#include <cstring>
#include <type_traits>

#pragma clang assume_nonnull begin

namespace never {

struct CRUBIT_INTERNAL_RUST_TYPE(":: never_golden :: NeverStruct") alignas(4)
    [[clang::trivial_abi]] NeverStruct final {
 public:
  // Default::default
  NeverStruct();

  // No custom `Drop` impl and no custom "drop glue" required
  ~NeverStruct() = default;
  NeverStruct(NeverStruct&&) = default;
  NeverStruct& operator=(NeverStruct&&) = default;

  // `never_golden::NeverStruct` doesn't implement the `Clone` trait
  NeverStruct(const NeverStruct&) = delete;
  NeverStruct& operator=(const NeverStruct&) = delete;
  NeverStruct(::crubit::UnsafeRelocateTag, NeverStruct&& value);

  [[noreturn]] static void associated_fn_never_return();

  [[noreturn]] void method_never_return() const;

 private:
  // Field type has been replaced with a blob of bytes: Field is private
  ::std::array<unsigned char, 4> _non_zst_field;

 private:
  static void __crubit_field_offset_assertions();
};

extern "C" [[noreturn]] void extern_never_return();

[[noreturn]] void never_return();

static_assert(
    sizeof(::never::NeverStruct) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::never::NeverStruct) == 4,
    "Verify that ADT layout didn't change since this header got generated");
namespace __crubit_internal {
extern "C" void
__crubit_thunk_Default_udefault_unever_ugolden_x0000003a_x0000003aNeverStruct(
    CRUBIT_INTERNAL_NOESCAPE::never::NeverStruct* __ret_ptr);
}
inline ::never::NeverStruct::NeverStruct() {
  __crubit_internal::
      __crubit_thunk_Default_udefault_unever_ugolden_x0000003a_x0000003aNeverStruct(
          this);
}
static_assert(::std::is_trivially_destructible_v<::never::NeverStruct>);
static_assert(::std::is_trivially_move_constructible_v<::never::NeverStruct>);
static_assert(::std::is_trivially_move_assignable_v<::never::NeverStruct>);
inline ::never::NeverStruct::NeverStruct(::crubit::UnsafeRelocateTag,
                                         NeverStruct&& value) {
  ::std::memcpy(this, &value, sizeof(value));
}

namespace __crubit_internal {
extern "C" [[noreturn]] void __crubit_thunk_associated_ufn_unever_ureturn();
}
inline void(NeverStruct::associated_fn_never_return)() {
  __crubit_internal::__crubit_thunk_associated_ufn_unever_ureturn();
}

namespace __crubit_internal {
extern "C" [[noreturn]] void __crubit_thunk_method_unever_ureturn(
    ::never::NeverStruct const&);
}
inline void(NeverStruct::method_never_return)() const {
  auto&& self = *this;
  __crubit_internal::__crubit_thunk_method_unever_ureturn(self);
}
inline void ::never::NeverStruct::__crubit_field_offset_assertions() {
  using __crubit_assert_type = ::never::NeverStruct;
  static_assert(0 == offsetof(__crubit_assert_type, _non_zst_field));
}
namespace __crubit_internal {
extern "C" [[noreturn]] void __crubit_thunk_never_ureturn();
}
inline void never_return() {
  __crubit_internal::__crubit_thunk_never_ureturn();
}

}

#pragma clang assume_nonnull end

#pragma clang diagnostic pop
#endif  // CC_BINDINGS_FROM_RS_TEST_NEVER_NEVER_GOLDEN
