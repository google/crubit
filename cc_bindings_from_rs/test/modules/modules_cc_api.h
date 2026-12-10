// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

// Automatically @generated C++ bindings for the following Rust crate:
// modules_golden

// clang-format off
#ifndef CC_BINDINGS_FROM_RS_TEST_MODULES_MODULES_GOLDEN
#define CC_BINDINGS_FROM_RS_TEST_MODULES_MODULES_GOLDEN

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

namespace modules::basic_module {

::std::int32_t add_i32(::std::int32_t x, ::std::int32_t y);

}

namespace modules::conflicting_names_in_different_rust_namespaces::
    naming_conflict_ {

::std::int32_t foo();

}

namespace modules::conflicting_names_in_different_rust_namespaces {

::std::int32_t naming_conflict();

using naming_conflict_1 CRUBIT_INTERNAL_RUST_TYPE(
    ":: modules_golden :: conflicting_names_in_different_rust_namespaces :: "
    "naming_conflict_") = ::std::int32_t;
}

namespace modules {

namespace [[deprecated]] deprecated_module {

[[deprecated]] ::std::int32_t add_i32(::std::int32_t x, ::std::int32_t y);

}

}

namespace modules::impl_in_separate_private_module {

struct CRUBIT_INTERNAL_RUST_TYPE(
    ":: modules_golden :: impl_in_separate_private_module :: Foo")
    [[clang::trivial_abi]] Foo final {
 public:
  static ::modules::impl_in_separate_private_module::Foo create(
      ::std::int32_t i);

  static ::std::int32_t into_i32(
      ::modules::impl_in_separate_private_module::Foo s);

  ::std::int32_t __field0{};

 private:
  static void __crubit_field_offset_assertions();
};

}

namespace modules::outer {

namespace [[deprecated]] inner_deprecated {

// Error generating bindings for struct
// `modules_golden::outer::inner_deprecated::SomeType`: Zero-sized types (ZSTs)
// are not supported (b/258259459)

}

}

namespace modules::outer::middle {

namespace [[deprecated]] innermost_deprecated {

// Error generating bindings for struct
// `modules_golden::outer::middle::innermost_deprecated::SomeType`: Zero-sized
// types (ZSTs) are not supported (b/258259459)

}

}

namespace modules::basic_module {

namespace __crubit_internal {
extern "C" ::std::int32_t __crubit_thunk_add_ui32(::std::int32_t,
                                                  ::std::int32_t);
}
inline ::std::int32_t add_i32(::std::int32_t x, ::std::int32_t y) {
  return __crubit_internal::__crubit_thunk_add_ui32(x, y);
}

}

namespace modules::conflicting_names_in_different_rust_namespaces::
    naming_conflict_ {

namespace __crubit_internal {
extern "C" ::std::int32_t __crubit_thunk_foo();
}
inline ::std::int32_t foo() { return __crubit_internal::__crubit_thunk_foo(); }

}

namespace modules::conflicting_names_in_different_rust_namespaces {

namespace __crubit_internal {
extern "C" ::std::int32_t __crubit_thunk_naming_uconflict();
}
inline ::std::int32_t naming_conflict() {
  return __crubit_internal::__crubit_thunk_naming_uconflict();
}

}

namespace modules {

namespace [[deprecated]] deprecated_module {

namespace __crubit_internal {
extern "C" ::std::int32_t __crubit_thunk_add_ui32(::std::int32_t,
                                                  ::std::int32_t);
}
inline ::std::int32_t add_i32(::std::int32_t x, ::std::int32_t y) {
  return __crubit_internal::__crubit_thunk_add_ui32(x, y);
}

}

}

namespace modules::impl_in_separate_private_module {

static_assert(
    sizeof(::modules::impl_in_separate_private_module::Foo) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::modules::impl_in_separate_private_module::Foo) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(::std::is_trivially_destructible_v<
              ::modules::impl_in_separate_private_module::Foo>);
static_assert(::std::is_trivially_move_constructible_v<
              ::modules::impl_in_separate_private_module::Foo>);
static_assert(::std::is_trivially_move_assignable_v<
              ::modules::impl_in_separate_private_module::Foo>);
namespace __crubit_internal {
extern "C" void __crubit_thunk_create(
    ::std::int32_t, ::modules::impl_in_separate_private_module::Foo* __ret_ptr);
}
inline ::modules::impl_in_separate_private_module::Foo(Foo::create)(
    ::std::int32_t i) {
  crubit::Slot<::modules::impl_in_separate_private_module::Foo>
      __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::__crubit_thunk_create(i, __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}

namespace __crubit_internal {
extern "C" ::std::int32_t __crubit_thunk_into_ui32(
    ::modules::impl_in_separate_private_module::Foo*);
}
inline ::std::int32_t(Foo::into_i32)(
    ::modules::impl_in_separate_private_module::Foo s) {
  return __crubit_internal::__crubit_thunk_into_ui32(&s);
}
inline void ::modules::impl_in_separate_private_module::Foo::
    __crubit_field_offset_assertions() {
  using __crubit_assert_type = ::modules::impl_in_separate_private_module::Foo;
  static_assert(0 == offsetof(__crubit_assert_type, __field0));
}
}

#pragma clang assume_nonnull end

#pragma clang diagnostic pop
#endif  // CC_BINDINGS_FROM_RS_TEST_MODULES_MODULES_GOLDEN
