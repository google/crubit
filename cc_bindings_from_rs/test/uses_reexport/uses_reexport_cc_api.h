// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

// Automatically @generated C++ bindings for the following Rust crate:
// uses_reexport_golden

// clang-format off
#ifndef CC_BINDINGS_FROM_RS_TEST_USES_REEXPORT_USES_REEXPORT_GOLDEN
#define CC_BINDINGS_FROM_RS_TEST_USES_REEXPORT_USES_REEXPORT_GOLDEN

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
#include <type_traits>

#pragma clang assume_nonnull begin

namespace uses_reexport::const_src {
static constexpr ::std::int32_t C_CROSS = INT32_C(40);
}

namespace uses_reexport {

struct CRUBIT_INTERNAL_RUST_TYPE(":: uses_reexport_golden :: InnerX")
    [[clang::trivial_abi]] InnerX final {
 public:
  ::std::int32_t field{};

 private:
  static void __crubit_field_offset_assertions();
};

struct CRUBIT_INTERNAL_RUST_TYPE(":: uses_reexport_golden :: Bar") alignas(4)
    [[clang::trivial_abi]] Bar final {
 public:
  // `uses_reexport_golden::Bar` doesn't implement the `Default` trait
  Bar() = delete;

  // No custom `Drop` impl and no custom "drop glue" required
  ~Bar() = default;
  Bar(Bar&&) = default;
  Bar& operator=(Bar&&) = default;

  // `uses_reexport_golden::Bar` doesn't implement the `Clone` trait
  Bar(const Bar&) = delete;
  Bar& operator=(const Bar&) = delete;
  Bar(::crubit::UnsafeRelocateTag, Bar&& value);

 private:
  // Field type has been replaced with a blob of bytes: Field is private
  ::std::array<unsigned char, 4> i;

 private:
  static void __crubit_field_offset_assertions();
};
static constexpr ::std::int32_t C_PRIV = INT32_C(20);
struct CRUBIT_INTERNAL_RUST_TYPE(":: uses_reexport_golden :: Foo") alignas(4)
    [[clang::trivial_abi]] Foo final {
 public:
  // Type is not a C++ aggregate: Field `i` is not public

  // `uses_reexport_golden::Foo` doesn't implement the `Default` trait
  Foo() = delete;

  // No custom `Drop` impl and no custom "drop glue" required
  ~Foo() = default;
  Foo(Foo&&) = default;
  Foo& operator=(Foo&&) = default;

  // `uses_reexport_golden::Foo` doesn't implement the `Clone` trait
  Foo(const Foo&) = delete;
  Foo& operator=(const Foo&) = delete;
  Foo(::crubit::UnsafeRelocateTag, Foo&& value);

  static ::uses_reexport::Foo create();

  static ::uses_reexport::Bar bar();

 private:
  // Field type has been replaced with a blob of bytes: Field is private
  ::std::array<unsigned char, 4> i;

 public:
  union {
    ::uses_reexport::Bar bar_;
  };

 private:
  static void __crubit_field_offset_assertions();
};

::std::int32_t g1();

::std::int32_t g2();
static constexpr ::std::int32_t C_ALIAS = INT32_C(30);
struct CRUBIT_INTERNAL_RUST_TYPE(":: uses_reexport_golden :: G")
    [[clang::trivial_abi]] G final {
 public:
  ::std::int32_t field{};

 private:
  static void __crubit_field_offset_assertions();
};
static constexpr ::uses_reexport::G S_CONST_ALIAS =
    ::uses_reexport::G{.field = INT32_C(7)};
static constexpr ::std::int32_t C_PUB = INT32_C(10);
struct CRUBIT_INTERNAL_RUST_TYPE(":: uses_reexport_golden :: X1") alignas(4)
    [[clang::trivial_abi]] X1 final {
 public:
  // `uses_reexport_golden::X1` doesn't implement the `Default` trait
  X1() = delete;

  // No custom `Drop` impl and no custom "drop glue" required
  ~X1() = default;
  X1(X1&&) = default;
  X1& operator=(X1&&) = default;

  // `uses_reexport_golden::X1` doesn't implement the `Clone` trait
  X1(const X1&) = delete;
  X1& operator=(const X1&) = delete;
  X1(::crubit::UnsafeRelocateTag, X1&& value);

 private:
  // Field type has been replaced with a blob of bytes: Field is private
  ::std::array<unsigned char, 4> x;

 private:
  static void __crubit_field_offset_assertions();
};

::std::int32_t f1();

::std::int32_t f2();

}

namespace uses_reexport::const_reexport {

// Error generating bindings for constant
// `uses_reexport_golden::const_src::C_CROSS`: Unsupported use statement that
// refers to this type of the entity: uses_reexport_golden::const_src::C_CROSS
// of kind Const

}

namespace uses_reexport {

static_assert(
    sizeof(::uses_reexport::InnerX) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::uses_reexport::InnerX) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(::std::is_trivially_destructible_v<::uses_reexport::InnerX>);
static_assert(
    ::std::is_trivially_move_constructible_v<::uses_reexport::InnerX>);
static_assert(::std::is_trivially_move_assignable_v<::uses_reexport::InnerX>);
inline void ::uses_reexport::InnerX::__crubit_field_offset_assertions() {
  using __crubit_assert_type = ::uses_reexport::InnerX;
  static_assert(0 == offsetof(__crubit_assert_type, field));
}
static_assert(
    sizeof(::uses_reexport::Bar) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::uses_reexport::Bar) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(::std::is_trivially_destructible_v<::uses_reexport::Bar>);
static_assert(::std::is_trivially_move_constructible_v<::uses_reexport::Bar>);
static_assert(::std::is_trivially_move_assignable_v<::uses_reexport::Bar>);
inline ::uses_reexport::Bar::Bar(::crubit::UnsafeRelocateTag, Bar&& value) {
  ::std::memcpy(this, &value, sizeof(value));
}
inline void ::uses_reexport::Bar::__crubit_field_offset_assertions() {
  using __crubit_assert_type = ::uses_reexport::Bar;
  static_assert(0 == offsetof(__crubit_assert_type, i));
}
static_assert(
    sizeof(::uses_reexport::Foo) == 8,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::uses_reexport::Foo) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(::std::is_trivially_destructible_v<::uses_reexport::Foo>);
static_assert(::std::is_trivially_move_constructible_v<::uses_reexport::Foo>);
static_assert(::std::is_trivially_move_assignable_v<::uses_reexport::Foo>);
inline ::uses_reexport::Foo::Foo(::crubit::UnsafeRelocateTag, Foo&& value) {
  ::std::memcpy(this, &value, sizeof(value));
}

namespace __crubit_internal {
extern "C" void __crubit_thunk_create(::uses_reexport::Foo* __ret_ptr);
}
inline ::uses_reexport::Foo(Foo::create)() {
  return ::crubit::ReturnVia<__crubit_internal::__crubit_thunk_create>();
}

namespace __crubit_internal {
extern "C" void __crubit_thunk_bar(::uses_reexport::Bar* __ret_ptr);
}
inline ::uses_reexport::Bar(Foo::bar)() {
  return ::crubit::ReturnVia<__crubit_internal::__crubit_thunk_bar>();
}
inline void ::uses_reexport::Foo::__crubit_field_offset_assertions() {
  using __crubit_assert_type = ::uses_reexport::Foo;
  static_assert(0 == offsetof(__crubit_assert_type, i));
  static_assert(4 == offsetof(__crubit_assert_type, bar_));
}
namespace __crubit_internal {
extern "C" ::std::int32_t __crubit_thunk_g1();
}
inline ::std::int32_t g1() { return __crubit_internal::__crubit_thunk_g1(); }

namespace __crubit_internal {
extern "C" ::std::int32_t __crubit_thunk_g2();
}
inline ::std::int32_t g2() { return __crubit_internal::__crubit_thunk_g2(); }

}

namespace uses_reexport::test_mod {

// Error generating bindings for constant `uses_reexport_golden::C_RENAMED`:
// Unsupported use statement that refers to this type of the entity:
// uses_reexport_golden::C_RENAMED of kind Const

}

namespace uses_reexport::test_mod {

using S CRUBIT_INTERNAL_RUST_TYPE(":: uses_reexport_golden :: G") =
    ::uses_reexport::G;
}

namespace uses_reexport {

static_assert(
    sizeof(::uses_reexport::G) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::uses_reexport::G) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(::std::is_trivially_destructible_v<::uses_reexport::G>);
static_assert(::std::is_trivially_move_constructible_v<::uses_reexport::G>);
static_assert(::std::is_trivially_move_assignable_v<::uses_reexport::G>);
inline void ::uses_reexport::G::__crubit_field_offset_assertions() {
  using __crubit_assert_type = ::uses_reexport::G;
  static_assert(0 == offsetof(__crubit_assert_type, field));
}
}

namespace uses_reexport::test_mod {

// Error generating bindings for constant `uses_reexport_golden::S_CONST`:
// Unsupported use statement that refers to this type of the entity:
// uses_reexport_golden::S_CONST of kind Const

}

namespace uses_reexport::test_use_glob {

// Error generating bindings for constant `uses_reexport_golden::C_PUB`:
// Unsupported use statement that refers to this type of the entity:
// uses_reexport_golden::C_PUB of kind Const

}

namespace uses_reexport::test_use_glob {

using X1 CRUBIT_INTERNAL_RUST_TYPE(":: uses_reexport_golden :: X1") =
    ::uses_reexport::X1;
}

namespace uses_reexport {

static_assert(
    sizeof(::uses_reexport::X1) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::uses_reexport::X1) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(::std::is_trivially_destructible_v<::uses_reexport::X1>);
static_assert(::std::is_trivially_move_constructible_v<::uses_reexport::X1>);
static_assert(::std::is_trivially_move_assignable_v<::uses_reexport::X1>);
inline ::uses_reexport::X1::X1(::crubit::UnsafeRelocateTag, X1&& value) {
  ::std::memcpy(this, &value, sizeof(value));
}
inline void ::uses_reexport::X1::__crubit_field_offset_assertions() {
  using __crubit_assert_type = ::uses_reexport::X1;
  static_assert(0 == offsetof(__crubit_assert_type, x));
}
}

namespace uses_reexport::test_use_glob {
using ::uses_reexport::f1;
}

namespace uses_reexport {

namespace __crubit_internal {
extern "C" ::std::int32_t __crubit_thunk_f1();
}
inline ::std::int32_t f1() { return __crubit_internal::__crubit_thunk_f1(); }

}

namespace uses_reexport::test_use_glob {
using ::uses_reexport::f2;
}

namespace uses_reexport {

namespace __crubit_internal {
extern "C" ::std::int32_t __crubit_thunk_f2();
}
inline ::std::int32_t f2() { return __crubit_internal::__crubit_thunk_f2(); }

}

#pragma clang assume_nonnull end

#pragma clang diagnostic pop
#endif  // CC_BINDINGS_FROM_RS_TEST_USES_REEXPORT_USES_REEXPORT_GOLDEN
