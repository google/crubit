// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

// Automatically @generated C++ bindings for the following Rust crate:
// tuple_structs_golden

// clang-format off
#ifndef CC_BINDINGS_FROM_RS_TEST_STRUCTS_TUPLE_STRUCTS_TUPLE_STRUCTS_GOLDEN
#define CC_BINDINGS_FROM_RS_TEST_STRUCTS_TUPLE_STRUCTS_TUPLE_STRUCTS_GOLDEN

#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Wreturn-type-c-linkage"
#pragma clang diagnostic ignored "-Wunused-private-field"
#pragma clang diagnostic ignored "-Wdeprecated-declarations"
#pragma clang diagnostic ignored "-Wignored-attributes"
#pragma clang diagnostic ignored "-Wshadow"
#include "support/annotations_internal.h"
#include "support/internal/slot.h"
#include "support/lifetime_annotations.h"
#include "support/movable.h"
#include "support/rs/box.h"
#include "support/rs/traits.h"
#include "support/rs/tuple.h"

#include <array>
#include <cstddef>
#include <cstdint>
#include <cstring>
#include <memory>
#include <tuple>
#include <type_traits>
#include <utility>

#include "support/rs_std/rs_core.h"

#pragma clang assume_nonnull begin

namespace tuple_structs {

struct CRUBIT_INTERNAL_RUST_TYPE(
    ":: tuple_structs_golden :: CloneNoDefault") alignas(8)
    [[clang::trivial_abi]] CloneNoDefault final {
 public:
  // Type is not a C++ aggregate: Field `value` requires drop glue but is not
  // C++-movable

  // `tuple_structs_golden::CloneNoDefault` doesn't implement the `Default`
  // trait
  CloneNoDefault() = delete;

  // Drop::drop
  ~CloneNoDefault();

  // Clone::clone
  CloneNoDefault(const CloneNoDefault&) noexcept;

  // Clone::clone_from
  ::tuple_structs::CloneNoDefault& operator=(const CloneNoDefault&) noexcept;

  CloneNoDefault(::crubit::UnsafeRelocateTag, CloneNoDefault&& value);

  union {
    ::rs::Box<::std::int32_t> value;
  };

 private:
  static void __crubit_field_offset_assertions();
};

// CRUBIT_ANNOTATE: must_bind=
struct CRUBIT_INTERNAL_RUST_TYPE(":: tuple_structs_golden :: CopyNoDefault")
    [[clang::trivial_abi]] CopyNoDefault final {
 public:
  // CRUBIT_ANNOTATE: must_bind=
  static ::tuple_structs::CopyNoDefault create(::std::int32_t value);

  ::std::int32_t value{};

 private:
  static void __crubit_field_offset_assertions();
};

// CRUBIT_ANNOTATE: must_bind=
struct CRUBIT_INTERNAL_RUST_TYPE(
    ":: tuple_structs_golden :: DefaultAndCloneNoUnpin") alignas(4)
    [[clang::trivial_abi]] DefaultAndCloneNoUnpin final {
 public:
  // Type is not a C++ aggregate: Field `_marker` has a type unsupported in C++

  // Default::default
  DefaultAndCloneNoUnpin();

  // No custom `Drop` impl and no custom "drop glue" required
  ~DefaultAndCloneNoUnpin() = default;
  DefaultAndCloneNoUnpin(DefaultAndCloneNoUnpin&&) = default;
  DefaultAndCloneNoUnpin& operator=(DefaultAndCloneNoUnpin&&) = default;

  // Clone::clone
  DefaultAndCloneNoUnpin(const DefaultAndCloneNoUnpin&) noexcept;

  // Clone::clone_from
  ::tuple_structs::DefaultAndCloneNoUnpin& operator=(
      const DefaultAndCloneNoUnpin&) noexcept;

  DefaultAndCloneNoUnpin(::crubit::UnsafeRelocateTag,
                         DefaultAndCloneNoUnpin&& value);

  union {
    ::std::int32_t value;
  };
  // Field `_marker` omitted: C++ does not support zero-sized types.
 private:
  static void __crubit_field_offset_assertions();
};

struct CRUBIT_INTERNAL_RUST_TYPE(
    ":: tuple_structs_golden :: DefaultNoCopyNoClone") [[clang::trivial_abi]]
DefaultNoCopyNoClone final {
 public:
  ::std::int32_t value{};

 private:
  static void __crubit_field_offset_assertions();
};

struct CRUBIT_INTERNAL_RUST_TYPE(
    ":: tuple_structs_golden :: DontMoveMe") alignas(8) DontMoveMe final {
 public:
  // Type is not a C++ aggregate: Field `value` requires drop glue but is not
  // C++-movable

  // `tuple_structs_golden::DontMoveMe` doesn't implement the `Default` trait
  DontMoveMe() = delete;

  // Drop::drop
  ~DontMoveMe();

  // C++ move operations are unavailable for this type. See
  // http://crubit.rs/rust/movable_types for an explanation of Rust types that
  // are C++ movable.
  DontMoveMe(DontMoveMe&&) = delete;
  ::tuple_structs::DontMoveMe& operator=(DontMoveMe&&) = delete;
  // `tuple_structs_golden::DontMoveMe` doesn't implement the `Clone` trait
  DontMoveMe(const DontMoveMe&) = delete;
  DontMoveMe& operator=(const DontMoveMe&) = delete;
  DontMoveMe(::crubit::UnsafeRelocateTag, DontMoveMe&& value);

  union {
    ::rs::Box<::std::int32_t> value;
  };

 private:
  static void __crubit_field_offset_assertions();
};

// CRUBIT_ANNOTATE: must_bind=
struct CRUBIT_INTERNAL_RUST_TYPE(
    ":: tuple_structs_golden :: "
    "InnerNestedTupleStructWithManualDefault") alignas(2) [[clang::trivial_abi]]
InnerNestedTupleStructWithManualDefault final {
 public:
  // Type is not a C++ aggregate: Type has a manual `Default` implementation

  // Default::default
  InnerNestedTupleStructWithManualDefault();

  // Synthesized tuple constructor
  constexpr explicit InnerNestedTupleStructWithManualDefault(
      ::std::uint16_t __field0)
      : __field0(::std::move(__field0)) {}

  // No custom `Drop` impl and no custom "drop glue" required
  ~InnerNestedTupleStructWithManualDefault() = default;
  InnerNestedTupleStructWithManualDefault(
      InnerNestedTupleStructWithManualDefault&&) = default;
  InnerNestedTupleStructWithManualDefault& operator=(
      InnerNestedTupleStructWithManualDefault&&) = default;

  // `tuple_structs_golden::InnerNestedTupleStructWithManualDefault` doesn't
  // implement the `Clone` trait
  InnerNestedTupleStructWithManualDefault(
      const InnerNestedTupleStructWithManualDefault&) = delete;
  InnerNestedTupleStructWithManualDefault& operator=(
      const InnerNestedTupleStructWithManualDefault&) = delete;
  InnerNestedTupleStructWithManualDefault(
      ::crubit::UnsafeRelocateTag,
      InnerNestedTupleStructWithManualDefault&& value);

  union {
    ::std::uint16_t __field0;
  };

 private:
  static void __crubit_field_offset_assertions();
};

// CRUBIT_ANNOTATE: must_bind=
struct CRUBIT_INTERNAL_RUST_TYPE(
    ":: tuple_structs_golden :: PaddedTupleStructWithManualDefault") alignas(4)
    [[clang::trivial_abi]] PaddedTupleStructWithManualDefault final {
 public:
  // Type is not a C++ aggregate: Type has a manual `Default` implementation

  // Default::default
  PaddedTupleStructWithManualDefault();

  // Synthesized tuple constructor
  constexpr PaddedTupleStructWithManualDefault(::std::uint8_t __field0,
                                               ::std::uint32_t __field1)
      : __field1(::std::move(__field1)),
        __field0(::std::move(__field0)),
        __padding0{} {}

  // No custom `Drop` impl and no custom "drop glue" required
  ~PaddedTupleStructWithManualDefault() = default;
  PaddedTupleStructWithManualDefault(PaddedTupleStructWithManualDefault&&) =
      default;
  PaddedTupleStructWithManualDefault& operator=(
      PaddedTupleStructWithManualDefault&&) = default;

  // `tuple_structs_golden::PaddedTupleStructWithManualDefault` doesn't
  // implement the `Clone` trait
  PaddedTupleStructWithManualDefault(
      const PaddedTupleStructWithManualDefault&) = delete;
  PaddedTupleStructWithManualDefault& operator=(
      const PaddedTupleStructWithManualDefault&) = delete;
  PaddedTupleStructWithManualDefault(
      ::crubit::UnsafeRelocateTag, PaddedTupleStructWithManualDefault&& value);

  union {
    ::std::uint32_t __field1;
  };
  union {
    ::std::uint8_t __field0;
  };

 private:
  unsigned char __padding0[3];

 private:
  static void __crubit_field_offset_assertions();
};

// CRUBIT_ANNOTATE: must_bind=
struct CRUBIT_INTERNAL_RUST_TYPE(
    ":: tuple_structs_golden :: "
    "ReprCPaddedTupleStructWithManualDefault") alignas(4) [[clang::trivial_abi]]
ReprCPaddedTupleStructWithManualDefault final {
 public:
  // Type is not a C++ aggregate: Type has a manual `Default` implementation

  // Default::default
  ReprCPaddedTupleStructWithManualDefault();

  // Synthesized tuple constructor
  constexpr ReprCPaddedTupleStructWithManualDefault(::std::uint8_t __field0,
                                                    ::std::uint32_t __field1)
      : __field0(::std::move(__field0)), __field1(::std::move(__field1)) {}

  // No custom `Drop` impl and no custom "drop glue" required
  ~ReprCPaddedTupleStructWithManualDefault() = default;
  ReprCPaddedTupleStructWithManualDefault(
      ReprCPaddedTupleStructWithManualDefault&&) = default;
  ReprCPaddedTupleStructWithManualDefault& operator=(
      ReprCPaddedTupleStructWithManualDefault&&) = default;

  // `tuple_structs_golden::ReprCPaddedTupleStructWithManualDefault` doesn't
  // implement the `Clone` trait
  ReprCPaddedTupleStructWithManualDefault(
      const ReprCPaddedTupleStructWithManualDefault&) = delete;
  ReprCPaddedTupleStructWithManualDefault& operator=(
      const ReprCPaddedTupleStructWithManualDefault&) = delete;
  ReprCPaddedTupleStructWithManualDefault(
      ::crubit::UnsafeRelocateTag,
      ReprCPaddedTupleStructWithManualDefault&& value);

  union {
    ::std::uint8_t __field0;
  };
  union {
    ::std::uint32_t __field1;
  };

 private:
  static void __crubit_field_offset_assertions();
};

// CRUBIT_ANNOTATE: must_bind=
struct CRUBIT_INTERNAL_RUST_TYPE(
    ":: tuple_structs_golden :: TupleStructOnePrivateArg") alignas(4)
    [[clang::trivial_abi]] TupleStructOnePrivateArg final {
 public:
  // `tuple_structs_golden::TupleStructOnePrivateArg` doesn't implement the
  // `Default` trait
  TupleStructOnePrivateArg() = delete;

  // No custom `Drop` impl and no custom "drop glue" required
  ~TupleStructOnePrivateArg() = default;
  TupleStructOnePrivateArg(TupleStructOnePrivateArg&&) = default;
  TupleStructOnePrivateArg& operator=(TupleStructOnePrivateArg&&) = default;

  // Rust types that are `Copy` get trivial, `default` C++ copy constructor and
  // assignment operator.
  TupleStructOnePrivateArg(const TupleStructOnePrivateArg&) = default;
  TupleStructOnePrivateArg& operator=(const TupleStructOnePrivateArg&) =
      default;
  TupleStructOnePrivateArg(::crubit::UnsafeRelocateTag,
                           TupleStructOnePrivateArg&& value);

  // CRUBIT_ANNOTATE: must_bind=
  static ::tuple_structs::TupleStructOnePrivateArg create(::std::int32_t arg);

  // CRUBIT_ANNOTATE: must_bind=
  ::std::int32_t get_arg() const;

 private:
  // Field type has been replaced with a blob of bytes: Field is private
  ::std::array<unsigned char, 4> __field0;

 private:
  static void __crubit_field_offset_assertions();
};

// CRUBIT_ANNOTATE: must_bind=
struct CRUBIT_INTERNAL_RUST_TYPE(
    ":: tuple_structs_golden :: TupleStructOnePublicArg") [[clang::trivial_abi]]
TupleStructOnePublicArg final {
 public:
  // CRUBIT_ANNOTATE: must_bind=
  static ::tuple_structs::TupleStructOnePublicArg create(::std::int32_t arg);

  // CRUBIT_ANNOTATE: must_bind=
  ::std::int32_t get_arg() const;

  ::std::int32_t __field0{};

 private:
  static void __crubit_field_offset_assertions();
};

// CRUBIT_ANNOTATE: must_bind=
struct
    CRUBIT_INTERNAL_RUST_TYPE(
        ":: tuple_structs_golden :: "
        "TupleStructOnePublicArgOnePrivateArg") alignas(4)
        [[clang::trivial_abi]] TupleStructOnePublicArgOnePrivateArg final {
 public:
  // Type is not a C++ aggregate: Field `1` is not public

  // `tuple_structs_golden::TupleStructOnePublicArgOnePrivateArg` doesn't
  // implement the `Default` trait
  TupleStructOnePublicArgOnePrivateArg() = delete;

  // No custom `Drop` impl and no custom "drop glue" required
  ~TupleStructOnePublicArgOnePrivateArg() = default;
  TupleStructOnePublicArgOnePrivateArg(TupleStructOnePublicArgOnePrivateArg&&) =
      default;
  TupleStructOnePublicArgOnePrivateArg& operator=(
      TupleStructOnePublicArgOnePrivateArg&&) = default;

  // Rust types that are `Copy` get trivial, `default` C++ copy constructor and
  // assignment operator.
  TupleStructOnePublicArgOnePrivateArg(
      const TupleStructOnePublicArgOnePrivateArg&) = default;
  TupleStructOnePublicArgOnePrivateArg& operator=(
      const TupleStructOnePublicArgOnePrivateArg&) = default;
  TupleStructOnePublicArgOnePrivateArg(
      ::crubit::UnsafeRelocateTag,
      TupleStructOnePublicArgOnePrivateArg&& value);

  // CRUBIT_ANNOTATE: must_bind=
  static ::tuple_structs::TupleStructOnePublicArgOnePrivateArg create(
      ::std::int32_t first_arg, ::std::int32_t second_arg);

  // CRUBIT_ANNOTATE: must_bind=
  ::std::int32_t get_second_arg() const;

  union {
    ::std::int32_t __field0;
  };

 private:
  // Field type has been replaced with a blob of bytes: Field is private
  ::std::array<unsigned char, 4> __field1;

 private:
  static void __crubit_field_offset_assertions();
};

// CRUBIT_ANNOTATE: must_bind=
struct CRUBIT_INTERNAL_RUST_TYPE(
    ":: tuple_structs_golden :: TupleStructTwoPrivateArgs") alignas(4)
    [[clang::trivial_abi]] TupleStructTwoPrivateArgs final {
 public:
  // `tuple_structs_golden::TupleStructTwoPrivateArgs` doesn't implement the
  // `Default` trait
  TupleStructTwoPrivateArgs() = delete;

  // No custom `Drop` impl and no custom "drop glue" required
  ~TupleStructTwoPrivateArgs() = default;
  TupleStructTwoPrivateArgs(TupleStructTwoPrivateArgs&&) = default;
  TupleStructTwoPrivateArgs& operator=(TupleStructTwoPrivateArgs&&) = default;

  // Rust types that are `Copy` get trivial, `default` C++ copy constructor and
  // assignment operator.
  TupleStructTwoPrivateArgs(const TupleStructTwoPrivateArgs&) = default;
  TupleStructTwoPrivateArgs& operator=(const TupleStructTwoPrivateArgs&) =
      default;
  TupleStructTwoPrivateArgs(::crubit::UnsafeRelocateTag,
                            TupleStructTwoPrivateArgs&& value);

  // CRUBIT_ANNOTATE: must_bind=
  static ::tuple_structs::TupleStructTwoPrivateArgs create(
      ::std::int32_t first_arg, ::std::int32_t second_arg);

  // CRUBIT_ANNOTATE: must_bind=
  ::std::int32_t get_first_arg() const;

  // CRUBIT_ANNOTATE: must_bind=
  ::std::int32_t get_second_arg() const;

 private:
  // Field type has been replaced with a blob of bytes: Field is private
  ::std::array<unsigned char, 4> __field0;
  // Field type has been replaced with a blob of bytes: Field is private
  ::std::array<unsigned char, 4> __field1;

 private:
  static void __crubit_field_offset_assertions();
};

// CRUBIT_ANNOTATE: must_bind=
struct CRUBIT_INTERNAL_RUST_TYPE(
    ":: tuple_structs_golden :: TupleStructTwoPublicArgs")
    [[clang::trivial_abi]] TupleStructTwoPublicArgs final {
 public:
  // CRUBIT_ANNOTATE: must_bind=
  static ::tuple_structs::TupleStructTwoPublicArgs create(
      ::std::int32_t first_arg, ::std::int32_t second_arg);

  // CRUBIT_ANNOTATE: must_bind=
  ::std::int32_t get_first_arg() const;

  // CRUBIT_ANNOTATE: must_bind=
  ::std::int32_t get_second_arg() const;

  ::std::int32_t __field0{};
  ::std::int32_t __field1{};

 private:
  static void __crubit_field_offset_assertions();
};

// CRUBIT_ANNOTATE: must_bind=
struct CRUBIT_INTERNAL_RUST_TYPE(
    ":: tuple_structs_golden :: TupleStructWithCloneNoDefault") alignas(8)
    TupleStructWithCloneNoDefault final {
 public:
  // Type is not a C++ aggregate: Field `0` is not default-constructible in C++

  // `tuple_structs_golden::TupleStructWithCloneNoDefault` doesn't implement the
  // `Default` trait
  TupleStructWithCloneNoDefault() = delete;

  // Synthesized tuple constructor
  explicit TupleStructWithCloneNoDefault(
      ::tuple_structs::CloneNoDefault __field0)
      : __field0(::std::move(__field0)) {}

  // Drop::drop
  ~TupleStructWithCloneNoDefault();

  // C++ move operations are unavailable for this type. See
  // http://crubit.rs/rust/movable_types for an explanation of Rust types that
  // are C++ movable.
  TupleStructWithCloneNoDefault(TupleStructWithCloneNoDefault&&) = delete;
  ::tuple_structs::TupleStructWithCloneNoDefault& operator=(
      TupleStructWithCloneNoDefault&&) = delete;
  // `tuple_structs_golden::TupleStructWithCloneNoDefault` doesn't implement the
  // `Clone` trait
  TupleStructWithCloneNoDefault(const TupleStructWithCloneNoDefault&) = delete;
  TupleStructWithCloneNoDefault& operator=(
      const TupleStructWithCloneNoDefault&) = delete;
  TupleStructWithCloneNoDefault(::crubit::UnsafeRelocateTag,
                                TupleStructWithCloneNoDefault&& value);

  // CRUBIT_ANNOTATE: must_bind=
  static ::rs::Movable<::tuple_structs::TupleStructWithCloneNoDefault> create(
      ::std::int32_t value);

  // CRUBIT_ANNOTATE: must_bind=
  ::std::int32_t const& $(__anon1)
      get_value() const& $(__anon1) CRUBIT_LIFETIME_BOUND;

  union {
    ::tuple_structs::CloneNoDefault __field0;
  };

 private:
  static void __crubit_field_offset_assertions();
};

// CRUBIT_ANNOTATE: must_bind=
struct CRUBIT_INTERNAL_RUST_TYPE(
    ":: tuple_structs_golden :: TupleStructWithCppImmovableType") alignas(8)
    TupleStructWithCppImmovableType final {
 public:
  // Type is not a C++ aggregate: Field `1` is not default-constructible in C++

  // `tuple_structs_golden::TupleStructWithCppImmovableType` doesn't implement
  // the `Default` trait
  TupleStructWithCppImmovableType() = delete;

  // Drop::drop
  ~TupleStructWithCppImmovableType();

  // C++ move operations are unavailable for this type. See
  // http://crubit.rs/rust/movable_types for an explanation of Rust types that
  // are C++ movable.
  TupleStructWithCppImmovableType(TupleStructWithCppImmovableType&&) = delete;
  ::tuple_structs::TupleStructWithCppImmovableType& operator=(
      TupleStructWithCppImmovableType&&) = delete;
  // `tuple_structs_golden::TupleStructWithCppImmovableType` doesn't implement
  // the `Clone` trait
  TupleStructWithCppImmovableType(const TupleStructWithCppImmovableType&) =
      delete;
  TupleStructWithCppImmovableType& operator=(
      const TupleStructWithCppImmovableType&) = delete;
  TupleStructWithCppImmovableType(::crubit::UnsafeRelocateTag,
                                  TupleStructWithCppImmovableType&& value);

  // CRUBIT_ANNOTATE: must_bind=
  static ::rs::Movable<::tuple_structs::TupleStructWithCppImmovableType> create(
      ::std::int32_t first_arg, ::std::int32_t second_arg);

  // CRUBIT_ANNOTATE: must_bind=
  ::std::int32_t get_first_arg() const;

  // CRUBIT_ANNOTATE: must_bind=
  ::std::int32_t const& $(__anon1)
      get_second_arg() const& $(__anon1) CRUBIT_LIFETIME_BOUND;

  union {
    ::tuple_structs::DontMoveMe __field1;
  };
  union {
    ::std::int32_t __field0;
  };

 private:
  unsigned char __padding0[4];

 private:
  static void __crubit_field_offset_assertions();
};

// CRUBIT_ANNOTATE: must_bind=
struct CRUBIT_INTERNAL_RUST_TYPE(
    ":: tuple_structs_golden :: TupleStructWithDefaultAndCloneNoUnpin")
    [[clang::trivial_abi]] TupleStructWithDefaultAndCloneNoUnpin final {
 public:
  // CRUBIT_ANNOTATE: must_bind=
  static ::tuple_structs::TupleStructWithDefaultAndCloneNoUnpin create();

  // CRUBIT_ANNOTATE: must_bind=
  ::std::int32_t get_arg() const;

  ::tuple_structs::DefaultAndCloneNoUnpin __field0{};

 private:
  static void __crubit_field_offset_assertions();
};

// CRUBIT_ANNOTATE: must_bind=
struct CRUBIT_INTERNAL_RUST_TYPE(
    ":: tuple_structs_golden :: TupleStructWithDefaultNoCopyNoClone")
    [[clang::trivial_abi]] TupleStructWithDefaultNoCopyNoClone final {
 public:
  ::tuple_structs::DefaultNoCopyNoClone __field0{};

 private:
  static void __crubit_field_offset_assertions();
};

// CRUBIT_ANNOTATE: must_bind=
struct CRUBIT_INTERNAL_RUST_TYPE(
    ":: tuple_structs_golden :: TupleStructWithDrop") alignas(4)
    TupleStructWithDrop final {
 public:
  // Type is not a C++ aggregate: Type implements `Drop`

  // `tuple_structs_golden::TupleStructWithDrop` doesn't implement the `Default`
  // trait
  TupleStructWithDrop() = delete;

  // Synthesized tuple constructor
  constexpr explicit TupleStructWithDrop(::std::int32_t __field0)
      : __field0(::std::move(__field0)) {}

  // Drop::drop
  ~TupleStructWithDrop();

  // C++ move operations are unavailable for this type. See
  // http://crubit.rs/rust/movable_types for an explanation of Rust types that
  // are C++ movable.
  TupleStructWithDrop(TupleStructWithDrop&&) = delete;
  ::tuple_structs::TupleStructWithDrop& operator=(TupleStructWithDrop&&) =
      delete;
  // `tuple_structs_golden::TupleStructWithDrop` doesn't implement the `Clone`
  // trait
  TupleStructWithDrop(const TupleStructWithDrop&) = delete;
  TupleStructWithDrop& operator=(const TupleStructWithDrop&) = delete;
  TupleStructWithDrop(::crubit::UnsafeRelocateTag, TupleStructWithDrop&& value);

  union {
    ::std::int32_t __field0;
  };

 private:
  static void __crubit_field_offset_assertions();
};

// CRUBIT_ANNOTATE: must_bind=
struct CRUBIT_INTERNAL_RUST_TYPE(
    ":: tuple_structs_golden :: TupleStructWithManualDefault") alignas(4)
    [[clang::trivial_abi]] TupleStructWithManualDefault final {
 public:
  // Type is not a C++ aggregate: Type has a manual `Default` implementation

  // Default::default
  TupleStructWithManualDefault();

  // Synthesized tuple constructor
  constexpr TupleStructWithManualDefault(::std::uint32_t __field0,
                                         ::std::uint32_t __field1,
                                         ::std::uint32_t __field2)
      : __field0(::std::move(__field0)),
        __field1(::std::move(__field1)),
        __field2(::std::move(__field2)) {}

  // No custom `Drop` impl and no custom "drop glue" required
  ~TupleStructWithManualDefault() = default;
  TupleStructWithManualDefault(TupleStructWithManualDefault&&) = default;
  TupleStructWithManualDefault& operator=(TupleStructWithManualDefault&&) =
      default;

  // `tuple_structs_golden::TupleStructWithManualDefault` doesn't implement the
  // `Clone` trait
  TupleStructWithManualDefault(const TupleStructWithManualDefault&) = delete;
  TupleStructWithManualDefault& operator=(const TupleStructWithManualDefault&) =
      delete;
  TupleStructWithManualDefault(::crubit::UnsafeRelocateTag,
                               TupleStructWithManualDefault&& value);

  union {
    ::std::uint32_t __field0;
  };
  union {
    ::std::uint32_t __field1;
  };
  union {
    ::std::uint32_t __field2;
  };

 private:
  static void __crubit_field_offset_assertions();
};

// CRUBIT_ANNOTATE: must_bind=
struct CRUBIT_INTERNAL_RUST_TYPE(
    ":: tuple_structs_golden :: NestedTupleStructWithManualDefault") alignas(4)
    [[clang::trivial_abi]] NestedTupleStructWithManualDefault final {
 public:
  // Type is not a C++ aggregate: Type has a manual `Default` implementation

  // Default::default
  NestedTupleStructWithManualDefault();

  // Synthesized tuple constructor
  constexpr NestedTupleStructWithManualDefault(
      ::tuple_structs::TupleStructWithManualDefault __field0,
      ::tuple_structs::InnerNestedTupleStructWithManualDefault __field1)
      : __field0(::std::move(__field0)),
        __field1(::std::move(__field1)),
        __padding1{} {}

  // No custom `Drop` impl and no custom "drop glue" required
  ~NestedTupleStructWithManualDefault() = default;
  NestedTupleStructWithManualDefault(NestedTupleStructWithManualDefault&&) =
      default;
  NestedTupleStructWithManualDefault& operator=(
      NestedTupleStructWithManualDefault&&) = default;

  // `tuple_structs_golden::NestedTupleStructWithManualDefault` doesn't
  // implement the `Clone` trait
  NestedTupleStructWithManualDefault(
      const NestedTupleStructWithManualDefault&) = delete;
  NestedTupleStructWithManualDefault& operator=(
      const NestedTupleStructWithManualDefault&) = delete;
  NestedTupleStructWithManualDefault(
      ::crubit::UnsafeRelocateTag, NestedTupleStructWithManualDefault&& value);

  union {
    ::tuple_structs::TupleStructWithManualDefault __field0;
  };
  union {
    ::tuple_structs::InnerNestedTupleStructWithManualDefault __field1;
  };

 private:
  unsigned char __padding1[2];

 private:
  static void __crubit_field_offset_assertions();
};

// CRUBIT_ANNOTATE: must_bind=
struct CRUBIT_INTERNAL_RUST_TYPE(
    ":: tuple_structs_golden :: TupleStructWithNoDefault")
    [[clang::trivial_abi]] TupleStructWithNoDefault final {
 public:
  ::tuple_structs::CopyNoDefault __field0{};

 private:
  static void __crubit_field_offset_assertions();
};

// CRUBIT_ANNOTATE: must_bind=
struct CRUBIT_INTERNAL_RUST_TYPE(
    ":: tuple_structs_golden :: TupleStructWithNonExhaustiveCtor") alignas(4)
    [[clang::trivial_abi]] TupleStructWithNonExhaustiveCtor final {
 public:
  // Type is not a C++ aggregate: Type is marked `#[non_exhaustive]`

  // Default::default
  TupleStructWithNonExhaustiveCtor();

  // No custom `Drop` impl and no custom "drop glue" required
  ~TupleStructWithNonExhaustiveCtor() = default;
  TupleStructWithNonExhaustiveCtor(TupleStructWithNonExhaustiveCtor&&) =
      default;
  TupleStructWithNonExhaustiveCtor& operator=(
      TupleStructWithNonExhaustiveCtor&&) = default;

  // Rust types that are `Copy` get trivial, `default` C++ copy constructor and
  // assignment operator.
  TupleStructWithNonExhaustiveCtor(const TupleStructWithNonExhaustiveCtor&) =
      default;
  TupleStructWithNonExhaustiveCtor& operator=(
      const TupleStructWithNonExhaustiveCtor&) = default;
  TupleStructWithNonExhaustiveCtor(::crubit::UnsafeRelocateTag,
                                   TupleStructWithNonExhaustiveCtor&& value);

  // CRUBIT_ANNOTATE: must_bind=
  static ::tuple_structs::TupleStructWithNonExhaustiveCtor create(
      ::std::int32_t first_arg, ::std::int32_t second_arg);

  union {
    ::std::int32_t __field0;
  };
  union {
    ::std::int32_t __field1;
  };

 private:
  static void __crubit_field_offset_assertions();
};

}

#ifndef _CRUBIT_BINDINGS_FOR__x0000003a_x0000003a_x00000020rs_x00000020_x0000003a_x0000003a_x00000020Tuple_x00000020_x0000003c_x00000020_x0000003a_x0000003a_x00000020std_x00000020_x0000003a_x0000003a_x00000020int32_ut_x00000020_x0000002c_x00000020_x0000003a_x0000003a_x00000020std_x00000020_x0000003a_x0000003a_x00000020int32_ut_x00000020_x0000003e
#define _CRUBIT_BINDINGS_FOR__x0000003a_x0000003a_x00000020rs_x00000020_x0000003a_x0000003a_x00000020Tuple_x00000020_x0000003c_x00000020_x0000003a_x0000003a_x00000020std_x00000020_x0000003a_x0000003a_x00000020int32_ut_x00000020_x0000002c_x00000020_x0000003a_x0000003a_x00000020std_x00000020_x0000003a_x0000003a_x00000020int32_ut_x00000020_x0000003e
template <>
struct alignas(4) CRUBIT_INTERNAL_RUST_TYPE(
    "(i32 , i32 ,)")::rs::Tuple<::std::int32_t, ::std::int32_t> {
 public:
  // Default::default
  Tuple();

  // Rust types that are `Copy` get trivial, `default` C++ copy constructor and
  // assignment operator.
  Tuple(const Tuple&) = default;
  Tuple& operator=(const Tuple&) = default;
  Tuple(Tuple&&) = default;
  Tuple& operator=(Tuple&&) = default;

  Tuple(::crubit::UnsafeRelocateTag, Tuple&& value);
  Tuple(::std::int32_t __field0, ::std::int32_t __field1) noexcept;
  Tuple(::std::tuple<::std::int32_t, ::std::int32_t>&& tuple) noexcept;
  ~Tuple() = default;
  operator ::std::tuple<::std::int32_t, ::std::int32_t>() && noexcept;
  template <::std::size_t I>
  constexpr decltype(auto) get() & noexcept {
    static_assert(I < 2, "Tuple index out of bounds");
    if constexpr (I == 0) {
      return (this->__field0);
    } else if constexpr (I == 1) {
      return (this->__field1);
    } else {
      CRUBIT_UNREACHABLE();
    }
  }
  template <::std::size_t I>
  constexpr decltype(auto) get() const& noexcept {
    static_assert(I < 2, "Tuple index out of bounds");
    if constexpr (I == 0) {
      return (this->__field0);
    } else if constexpr (I == 1) {
      return (this->__field1);
    } else {
      CRUBIT_UNREACHABLE();
    }
  }
  template <::std::size_t I>
  constexpr decltype(auto) get() && noexcept {
    static_assert(I < 2, "Tuple index out of bounds");
    if constexpr (I == 0) {
      return ::std::move(this->__field0);
    } else if constexpr (I == 1) {
      return ::std::move(this->__field1);
    } else {
      CRUBIT_UNREACHABLE();
    }
  }
  template <::std::size_t I>
  constexpr decltype(auto) get() const&& noexcept {
    static_assert(I < 2, "Tuple index out of bounds");
    if constexpr (I == 0) {
      return ::std::move(this->__field0);
    } else if constexpr (I == 1) {
      return ::std::move(this->__field1);
    } else {
      CRUBIT_UNREACHABLE();
    }
  }
  union {
    ::std::int32_t __field0;
  };
  union {
    ::std::int32_t __field1;
  };

 private:
  static void __crubit_field_offset_assertions();
};
#endif

namespace tuple_structs {

// CRUBIT_ANNOTATE: must_bind=
struct CRUBIT_INTERNAL_RUST_TYPE(
    ":: tuple_structs_golden :: TupleStructWithTupleFieldType")
    [[clang::trivial_abi]] TupleStructWithTupleFieldType final {
 public:
  // CRUBIT_ANNOTATE: must_bind=
  static ::tuple_structs::TupleStructWithTupleFieldType create(
      ::std::tuple<::std::int32_t, ::std::int32_t> __param_0);

  // CRUBIT_ANNOTATE: must_bind=
  ::std::tuple<::std::int32_t, ::std::int32_t> get_arg() const;

  ::rs::Tuple<::std::int32_t, ::std::int32_t> __field0{};

 private:
  static void __crubit_field_offset_assertions();
};

}

template <>
struct ::rs::impl<::tuple_structs::DefaultAndCloneNoUnpin,
                  ::rs::core::marker::Unpin> {
  static constexpr bool kIsImplemented = false;
};

template <>
struct ::rs::impl<::tuple_structs::TupleStructWithDefaultAndCloneNoUnpin,
                  ::rs::core::marker::Unpin> {
  static constexpr bool kIsImplemented = false;
};

namespace tuple_structs {

static_assert(
    sizeof(::tuple_structs::CloneNoDefault) == 8,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::tuple_structs::CloneNoDefault) == 8,
    "Verify that ADT layout didn't change since this header got generated");
namespace __crubit_internal {
extern "C" void
__crubit_thunk_Drop_udrop_utuple_ustructs_ugolden_x0000003a_x0000003aCloneNoDefault(
    ::tuple_structs::CloneNoDefault&);
}
inline ::tuple_structs::CloneNoDefault::~CloneNoDefault() {
  __crubit_internal::
      __crubit_thunk_Drop_udrop_utuple_ustructs_ugolden_x0000003a_x0000003aCloneNoDefault(
          *this);
}
namespace __crubit_internal {
extern "C" void
__crubit_thunk_Clone_uclone_utuple_ustructs_ugolden_x0000003a_x0000003aCloneNoDefault(
    ::tuple_structs::CloneNoDefault const&,
    CRUBIT_INTERNAL_NOESCAPE::tuple_structs::CloneNoDefault* __ret_ptr);
}
namespace __crubit_internal {
extern "C" void
__crubit_thunk_Clone_uclone_ufrom_utuple_ustructs_ugolden_x0000003a_x0000003aCloneNoDefault(
    ::tuple_structs::CloneNoDefault&, ::tuple_structs::CloneNoDefault const&);
}
inline ::tuple_structs::CloneNoDefault::CloneNoDefault(
    const CloneNoDefault& other) noexcept {
  __crubit_internal::
      __crubit_thunk_Clone_uclone_utuple_ustructs_ugolden_x0000003a_x0000003aCloneNoDefault(
          other, this);
}
inline ::tuple_structs::CloneNoDefault& ::tuple_structs::CloneNoDefault::
operator=(const CloneNoDefault& other) noexcept {
  if (this != &other) {
    __crubit_internal::
        __crubit_thunk_Clone_uclone_ufrom_utuple_ustructs_ugolden_x0000003a_x0000003aCloneNoDefault(
            *this, other);
  }
  return *this;
}
inline ::tuple_structs::CloneNoDefault::CloneNoDefault(
    ::crubit::UnsafeRelocateTag, CloneNoDefault&& value) {
  ::std::memcpy(this, &value, sizeof(value));
}
inline void ::tuple_structs::CloneNoDefault::
    __crubit_field_offset_assertions() {
  using __crubit_assert_type = ::tuple_structs::CloneNoDefault;
  static_assert(0 == offsetof(__crubit_assert_type, value));
}
static_assert(
    sizeof(::tuple_structs::CopyNoDefault) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::tuple_structs::CopyNoDefault) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    ::std::is_trivially_destructible_v<::tuple_structs::CopyNoDefault>);
static_assert(
    ::std::is_trivially_move_constructible_v<::tuple_structs::CopyNoDefault>);
static_assert(
    ::std::is_trivially_move_assignable_v<::tuple_structs::CopyNoDefault>);
static_assert(
    ::std::is_trivially_copy_constructible_v<::tuple_structs::CopyNoDefault>);
static_assert(
    ::std::is_trivially_copy_assignable_v<::tuple_structs::CopyNoDefault>);
namespace __crubit_internal {
extern "C" void __crubit_thunk_create(
    ::std::int32_t,
    CRUBIT_INTERNAL_NOESCAPE::tuple_structs::CopyNoDefault* __ret_ptr);
}
inline ::tuple_structs::CopyNoDefault(CopyNoDefault::create)(
    ::std::int32_t value) {
  crubit::Slot<::tuple_structs::CopyNoDefault> __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::__crubit_thunk_create(value, __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}
inline void ::tuple_structs::CopyNoDefault::__crubit_field_offset_assertions() {
  using __crubit_assert_type = ::tuple_structs::CopyNoDefault;
  static_assert(0 == offsetof(__crubit_assert_type, value));
}
static_assert(
    sizeof(::tuple_structs::DefaultAndCloneNoUnpin) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::tuple_structs::DefaultAndCloneNoUnpin) == 4,
    "Verify that ADT layout didn't change since this header got generated");
namespace __crubit_internal {
extern "C" void
__crubit_thunk_Default_udefault_utuple_ustructs_ugolden_x0000003a_x0000003aDefaultAndCloneNoUnpin(
    CRUBIT_INTERNAL_NOESCAPE::tuple_structs::DefaultAndCloneNoUnpin* __ret_ptr);
}
inline ::tuple_structs::DefaultAndCloneNoUnpin::DefaultAndCloneNoUnpin() {
  __crubit_internal::
      __crubit_thunk_Default_udefault_utuple_ustructs_ugolden_x0000003a_x0000003aDefaultAndCloneNoUnpin(
          this);
}
static_assert(::std::is_trivially_destructible_v<
              ::tuple_structs::DefaultAndCloneNoUnpin>);
static_assert(::std::is_trivially_move_constructible_v<
              ::tuple_structs::DefaultAndCloneNoUnpin>);
static_assert(::std::is_trivially_move_assignable_v<
              ::tuple_structs::DefaultAndCloneNoUnpin>);
namespace __crubit_internal {
extern "C" void
__crubit_thunk_Clone_uclone_utuple_ustructs_ugolden_x0000003a_x0000003aDefaultAndCloneNoUnpin(
    ::tuple_structs::DefaultAndCloneNoUnpin const&,
    CRUBIT_INTERNAL_NOESCAPE::tuple_structs::DefaultAndCloneNoUnpin* __ret_ptr);
}
namespace __crubit_internal {
extern "C" void
__crubit_thunk_Clone_uclone_ufrom_utuple_ustructs_ugolden_x0000003a_x0000003aDefaultAndCloneNoUnpin(
    ::tuple_structs::DefaultAndCloneNoUnpin&,
    ::tuple_structs::DefaultAndCloneNoUnpin const&);
}
inline ::tuple_structs::DefaultAndCloneNoUnpin::DefaultAndCloneNoUnpin(
    const DefaultAndCloneNoUnpin& other) noexcept {
  __crubit_internal::
      __crubit_thunk_Clone_uclone_utuple_ustructs_ugolden_x0000003a_x0000003aDefaultAndCloneNoUnpin(
          other, this);
}
inline ::tuple_structs::DefaultAndCloneNoUnpin& ::tuple_structs::
    DefaultAndCloneNoUnpin::operator=(
        const DefaultAndCloneNoUnpin& other) noexcept {
  if (this != &other) {
    __crubit_internal::
        __crubit_thunk_Clone_uclone_ufrom_utuple_ustructs_ugolden_x0000003a_x0000003aDefaultAndCloneNoUnpin(
            *this, other);
  }
  return *this;
}
inline ::tuple_structs::DefaultAndCloneNoUnpin::DefaultAndCloneNoUnpin(
    ::crubit::UnsafeRelocateTag, DefaultAndCloneNoUnpin&& value) {
  ::std::memcpy(this, &value, sizeof(value));
}
inline void ::tuple_structs::DefaultAndCloneNoUnpin::
    __crubit_field_offset_assertions() {
  using __crubit_assert_type = ::tuple_structs::DefaultAndCloneNoUnpin;
  static_assert(0 == offsetof(__crubit_assert_type, value));
}
static_assert(
    sizeof(::tuple_structs::DefaultNoCopyNoClone) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::tuple_structs::DefaultNoCopyNoClone) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    ::std::is_trivially_destructible_v<::tuple_structs::DefaultNoCopyNoClone>);
static_assert(::std::is_trivially_move_constructible_v<
              ::tuple_structs::DefaultNoCopyNoClone>);
static_assert(::std::is_trivially_move_assignable_v<
              ::tuple_structs::DefaultNoCopyNoClone>);
inline void ::tuple_structs::DefaultNoCopyNoClone::
    __crubit_field_offset_assertions() {
  using __crubit_assert_type = ::tuple_structs::DefaultNoCopyNoClone;
  static_assert(0 == offsetof(__crubit_assert_type, value));
}
static_assert(
    sizeof(::tuple_structs::DontMoveMe) == 8,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::tuple_structs::DontMoveMe) == 8,
    "Verify that ADT layout didn't change since this header got generated");
namespace __crubit_internal {
extern "C" void
__crubit_thunk_Drop_udrop_utuple_ustructs_ugolden_x0000003a_x0000003aDontMoveMe(
    ::tuple_structs::DontMoveMe&);
}
inline ::tuple_structs::DontMoveMe::~DontMoveMe() {
  __crubit_internal::
      __crubit_thunk_Drop_udrop_utuple_ustructs_ugolden_x0000003a_x0000003aDontMoveMe(
          *this);
}
inline ::tuple_structs::DontMoveMe::DontMoveMe(::crubit::UnsafeRelocateTag,
                                               DontMoveMe&& value) {
  ::std::memcpy(this, &value, sizeof(value));
}
inline void ::tuple_structs::DontMoveMe::__crubit_field_offset_assertions() {
  using __crubit_assert_type = ::tuple_structs::DontMoveMe;
  static_assert(0 == offsetof(__crubit_assert_type, value));
}
static_assert(
    sizeof(::tuple_structs::InnerNestedTupleStructWithManualDefault) == 2,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::tuple_structs::InnerNestedTupleStructWithManualDefault) == 2,
    "Verify that ADT layout didn't change since this header got generated");
namespace __crubit_internal {
extern "C" void
__crubit_thunk_Default_udefault_utuple_ustructs_ugolden_x0000003a_x0000003aInnerNestedTupleStructWithManualDefault(
    CRUBIT_INTERNAL_NOESCAPE::tuple_structs::
        InnerNestedTupleStructWithManualDefault* __ret_ptr);
}
inline ::tuple_structs::InnerNestedTupleStructWithManualDefault::
    InnerNestedTupleStructWithManualDefault() {
  __crubit_internal::
      __crubit_thunk_Default_udefault_utuple_ustructs_ugolden_x0000003a_x0000003aInnerNestedTupleStructWithManualDefault(
          this);
}
static_assert(::std::is_trivially_destructible_v<
              ::tuple_structs::InnerNestedTupleStructWithManualDefault>);
static_assert(::std::is_trivially_move_constructible_v<
              ::tuple_structs::InnerNestedTupleStructWithManualDefault>);
static_assert(::std::is_trivially_move_assignable_v<
              ::tuple_structs::InnerNestedTupleStructWithManualDefault>);
inline ::tuple_structs::InnerNestedTupleStructWithManualDefault::
    InnerNestedTupleStructWithManualDefault(
        ::crubit::UnsafeRelocateTag,
        InnerNestedTupleStructWithManualDefault&& value) {
  ::std::memcpy(this, &value, sizeof(value));
}
inline void ::tuple_structs::InnerNestedTupleStructWithManualDefault::
    __crubit_field_offset_assertions() {
  using __crubit_assert_type =
      ::tuple_structs::InnerNestedTupleStructWithManualDefault;
  static_assert(0 == offsetof(__crubit_assert_type, __field0));
}
static_assert(
    sizeof(::tuple_structs::NestedTupleStructWithManualDefault) == 16,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::tuple_structs::NestedTupleStructWithManualDefault) == 4,
    "Verify that ADT layout didn't change since this header got generated");
namespace __crubit_internal {
extern "C" void
__crubit_thunk_Default_udefault_utuple_ustructs_ugolden_x0000003a_x0000003aNestedTupleStructWithManualDefault(
    CRUBIT_INTERNAL_NOESCAPE::tuple_structs::NestedTupleStructWithManualDefault*
        __ret_ptr);
}
inline ::tuple_structs::NestedTupleStructWithManualDefault::
    NestedTupleStructWithManualDefault() {
  __crubit_internal::
      __crubit_thunk_Default_udefault_utuple_ustructs_ugolden_x0000003a_x0000003aNestedTupleStructWithManualDefault(
          this);
}
static_assert(::std::is_trivially_destructible_v<
              ::tuple_structs::NestedTupleStructWithManualDefault>);
static_assert(::std::is_trivially_move_constructible_v<
              ::tuple_structs::NestedTupleStructWithManualDefault>);
static_assert(::std::is_trivially_move_assignable_v<
              ::tuple_structs::NestedTupleStructWithManualDefault>);
inline ::tuple_structs::NestedTupleStructWithManualDefault::
    NestedTupleStructWithManualDefault(
        ::crubit::UnsafeRelocateTag,
        NestedTupleStructWithManualDefault&& value) {
  ::std::memcpy(this, &value, sizeof(value));
}
inline void ::tuple_structs::NestedTupleStructWithManualDefault::
    __crubit_field_offset_assertions() {
  using __crubit_assert_type =
      ::tuple_structs::NestedTupleStructWithManualDefault;
  static_assert(0 == offsetof(__crubit_assert_type, __field0));
  static_assert(12 == offsetof(__crubit_assert_type, __field1));
}
static_assert(
    sizeof(::tuple_structs::PaddedTupleStructWithManualDefault) == 8,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::tuple_structs::PaddedTupleStructWithManualDefault) == 4,
    "Verify that ADT layout didn't change since this header got generated");
namespace __crubit_internal {
extern "C" void
__crubit_thunk_Default_udefault_utuple_ustructs_ugolden_x0000003a_x0000003aPaddedTupleStructWithManualDefault(
    CRUBIT_INTERNAL_NOESCAPE::tuple_structs::PaddedTupleStructWithManualDefault*
        __ret_ptr);
}
inline ::tuple_structs::PaddedTupleStructWithManualDefault::
    PaddedTupleStructWithManualDefault() {
  __crubit_internal::
      __crubit_thunk_Default_udefault_utuple_ustructs_ugolden_x0000003a_x0000003aPaddedTupleStructWithManualDefault(
          this);
}
static_assert(::std::is_trivially_destructible_v<
              ::tuple_structs::PaddedTupleStructWithManualDefault>);
static_assert(::std::is_trivially_move_constructible_v<
              ::tuple_structs::PaddedTupleStructWithManualDefault>);
static_assert(::std::is_trivially_move_assignable_v<
              ::tuple_structs::PaddedTupleStructWithManualDefault>);
inline ::tuple_structs::PaddedTupleStructWithManualDefault::
    PaddedTupleStructWithManualDefault(
        ::crubit::UnsafeRelocateTag,
        PaddedTupleStructWithManualDefault&& value) {
  ::std::memcpy(this, &value, sizeof(value));
}
inline void ::tuple_structs::PaddedTupleStructWithManualDefault::
    __crubit_field_offset_assertions() {
  using __crubit_assert_type =
      ::tuple_structs::PaddedTupleStructWithManualDefault;
  static_assert(0 == offsetof(__crubit_assert_type, __field1));
  static_assert(4 == offsetof(__crubit_assert_type, __field0));
}
static_assert(
    sizeof(::tuple_structs::ReprCPaddedTupleStructWithManualDefault) == 8,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::tuple_structs::ReprCPaddedTupleStructWithManualDefault) == 4,
    "Verify that ADT layout didn't change since this header got generated");
namespace __crubit_internal {
extern "C" void
__crubit_thunk_Default_udefault_utuple_ustructs_ugolden_x0000003a_x0000003aReprCPaddedTupleStructWithManualDefault(
    CRUBIT_INTERNAL_NOESCAPE::tuple_structs::
        ReprCPaddedTupleStructWithManualDefault* __ret_ptr);
}
inline ::tuple_structs::ReprCPaddedTupleStructWithManualDefault::
    ReprCPaddedTupleStructWithManualDefault() {
  __crubit_internal::
      __crubit_thunk_Default_udefault_utuple_ustructs_ugolden_x0000003a_x0000003aReprCPaddedTupleStructWithManualDefault(
          this);
}
static_assert(::std::is_trivially_destructible_v<
              ::tuple_structs::ReprCPaddedTupleStructWithManualDefault>);
static_assert(::std::is_trivially_move_constructible_v<
              ::tuple_structs::ReprCPaddedTupleStructWithManualDefault>);
static_assert(::std::is_trivially_move_assignable_v<
              ::tuple_structs::ReprCPaddedTupleStructWithManualDefault>);
inline ::tuple_structs::ReprCPaddedTupleStructWithManualDefault::
    ReprCPaddedTupleStructWithManualDefault(
        ::crubit::UnsafeRelocateTag,
        ReprCPaddedTupleStructWithManualDefault&& value) {
  ::std::memcpy(this, &value, sizeof(value));
}
inline void ::tuple_structs::ReprCPaddedTupleStructWithManualDefault::
    __crubit_field_offset_assertions() {
  using __crubit_assert_type =
      ::tuple_structs::ReprCPaddedTupleStructWithManualDefault;
  static_assert(0 == offsetof(__crubit_assert_type, __field0));
  static_assert(4 == offsetof(__crubit_assert_type, __field1));
}
static_assert(
    sizeof(::tuple_structs::TupleStructOnePrivateArg) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::tuple_structs::TupleStructOnePrivateArg) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(::std::is_trivially_destructible_v<
              ::tuple_structs::TupleStructOnePrivateArg>);
static_assert(::std::is_trivially_move_constructible_v<
              ::tuple_structs::TupleStructOnePrivateArg>);
static_assert(::std::is_trivially_move_assignable_v<
              ::tuple_structs::TupleStructOnePrivateArg>);
static_assert(::std::is_trivially_copy_constructible_v<
              ::tuple_structs::TupleStructOnePrivateArg>);
static_assert(::std::is_trivially_copy_assignable_v<
              ::tuple_structs::TupleStructOnePrivateArg>);
inline ::tuple_structs::TupleStructOnePrivateArg::TupleStructOnePrivateArg(
    ::crubit::UnsafeRelocateTag, TupleStructOnePrivateArg&& value) {
  ::std::memcpy(this, &value, sizeof(value));
}

namespace __crubit_internal {
extern "C" void __crubit_thunk_create(
    ::std::int32_t,
    CRUBIT_INTERNAL_NOESCAPE::tuple_structs::TupleStructOnePrivateArg*
        __ret_ptr);
}
inline ::tuple_structs::TupleStructOnePrivateArg(
    TupleStructOnePrivateArg::create)(::std::int32_t arg) {
  crubit::Slot<::tuple_structs::TupleStructOnePrivateArg>
      __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::__crubit_thunk_create(arg, __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}

namespace __crubit_internal {
extern "C" ::std::int32_t __crubit_thunk_get_uarg(
    ::tuple_structs::TupleStructOnePrivateArg*);
}
inline ::std::int32_t(TupleStructOnePrivateArg::get_arg)() const {
  auto& self = const_cast<::std::remove_cvref_t<decltype(*this)>&>(*this);
  return __crubit_internal::__crubit_thunk_get_uarg(&self);
}
inline void ::tuple_structs::TupleStructOnePrivateArg::
    __crubit_field_offset_assertions() {
  using __crubit_assert_type = ::tuple_structs::TupleStructOnePrivateArg;
  static_assert(0 == offsetof(__crubit_assert_type, __field0));
}
static_assert(
    sizeof(::tuple_structs::TupleStructOnePublicArg) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::tuple_structs::TupleStructOnePublicArg) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(::std::is_trivially_destructible_v<
              ::tuple_structs::TupleStructOnePublicArg>);
static_assert(::std::is_trivially_move_constructible_v<
              ::tuple_structs::TupleStructOnePublicArg>);
static_assert(::std::is_trivially_move_assignable_v<
              ::tuple_structs::TupleStructOnePublicArg>);
static_assert(::std::is_trivially_copy_constructible_v<
              ::tuple_structs::TupleStructOnePublicArg>);
static_assert(::std::is_trivially_copy_assignable_v<
              ::tuple_structs::TupleStructOnePublicArg>);
namespace __crubit_internal {
extern "C" void __crubit_thunk_create(
    ::std::int32_t,
    CRUBIT_INTERNAL_NOESCAPE::tuple_structs::TupleStructOnePublicArg*
        __ret_ptr);
}
inline ::tuple_structs::TupleStructOnePublicArg(
    TupleStructOnePublicArg::create)(::std::int32_t arg) {
  crubit::Slot<::tuple_structs::TupleStructOnePublicArg>
      __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::__crubit_thunk_create(arg, __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}

namespace __crubit_internal {
extern "C" ::std::int32_t __crubit_thunk_get_uarg(
    ::tuple_structs::TupleStructOnePublicArg*);
}
inline ::std::int32_t(TupleStructOnePublicArg::get_arg)() const {
  auto& self = const_cast<::std::remove_cvref_t<decltype(*this)>&>(*this);
  return __crubit_internal::__crubit_thunk_get_uarg(&self);
}
inline void ::tuple_structs::TupleStructOnePublicArg::
    __crubit_field_offset_assertions() {
  using __crubit_assert_type = ::tuple_structs::TupleStructOnePublicArg;
  static_assert(0 == offsetof(__crubit_assert_type, __field0));
}
static_assert(
    sizeof(::tuple_structs::TupleStructOnePublicArgOnePrivateArg) == 8,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::tuple_structs::TupleStructOnePublicArgOnePrivateArg) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(::std::is_trivially_destructible_v<
              ::tuple_structs::TupleStructOnePublicArgOnePrivateArg>);
static_assert(::std::is_trivially_move_constructible_v<
              ::tuple_structs::TupleStructOnePublicArgOnePrivateArg>);
static_assert(::std::is_trivially_move_assignable_v<
              ::tuple_structs::TupleStructOnePublicArgOnePrivateArg>);
static_assert(::std::is_trivially_copy_constructible_v<
              ::tuple_structs::TupleStructOnePublicArgOnePrivateArg>);
static_assert(::std::is_trivially_copy_assignable_v<
              ::tuple_structs::TupleStructOnePublicArgOnePrivateArg>);
inline ::tuple_structs::TupleStructOnePublicArgOnePrivateArg::
    TupleStructOnePublicArgOnePrivateArg(
        ::crubit::UnsafeRelocateTag,
        TupleStructOnePublicArgOnePrivateArg&& value) {
  ::std::memcpy(this, &value, sizeof(value));
}

namespace __crubit_internal {
extern "C" void __crubit_thunk_create(
    ::std::int32_t, ::std::int32_t,
    CRUBIT_INTERNAL_NOESCAPE::tuple_structs::
        TupleStructOnePublicArgOnePrivateArg* __ret_ptr);
}
inline ::tuple_structs::TupleStructOnePublicArgOnePrivateArg(
    TupleStructOnePublicArgOnePrivateArg::create)(::std::int32_t first_arg,
                                                  ::std::int32_t second_arg) {
  crubit::Slot<::tuple_structs::TupleStructOnePublicArgOnePrivateArg>
      __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::__crubit_thunk_create(first_arg, second_arg,
                                           __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}

namespace __crubit_internal {
extern "C" ::std::int32_t __crubit_thunk_get_usecond_uarg(
    ::tuple_structs::TupleStructOnePublicArgOnePrivateArg*);
}
inline ::std::int32_t(
    TupleStructOnePublicArgOnePrivateArg::get_second_arg)() const {
  auto& self = const_cast<::std::remove_cvref_t<decltype(*this)>&>(*this);
  return __crubit_internal::__crubit_thunk_get_usecond_uarg(&self);
}
inline void ::tuple_structs::TupleStructOnePublicArgOnePrivateArg::
    __crubit_field_offset_assertions() {
  using __crubit_assert_type =
      ::tuple_structs::TupleStructOnePublicArgOnePrivateArg;
  static_assert(0 == offsetof(__crubit_assert_type, __field0));
  static_assert(4 == offsetof(__crubit_assert_type, __field1));
}
static_assert(
    sizeof(::tuple_structs::TupleStructTwoPrivateArgs) == 8,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::tuple_structs::TupleStructTwoPrivateArgs) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(::std::is_trivially_destructible_v<
              ::tuple_structs::TupleStructTwoPrivateArgs>);
static_assert(::std::is_trivially_move_constructible_v<
              ::tuple_structs::TupleStructTwoPrivateArgs>);
static_assert(::std::is_trivially_move_assignable_v<
              ::tuple_structs::TupleStructTwoPrivateArgs>);
static_assert(::std::is_trivially_copy_constructible_v<
              ::tuple_structs::TupleStructTwoPrivateArgs>);
static_assert(::std::is_trivially_copy_assignable_v<
              ::tuple_structs::TupleStructTwoPrivateArgs>);
inline ::tuple_structs::TupleStructTwoPrivateArgs::TupleStructTwoPrivateArgs(
    ::crubit::UnsafeRelocateTag, TupleStructTwoPrivateArgs&& value) {
  ::std::memcpy(this, &value, sizeof(value));
}

namespace __crubit_internal {
extern "C" void __crubit_thunk_create(
    ::std::int32_t, ::std::int32_t,
    CRUBIT_INTERNAL_NOESCAPE::tuple_structs::TupleStructTwoPrivateArgs*
        __ret_ptr);
}
inline ::tuple_structs::TupleStructTwoPrivateArgs(
    TupleStructTwoPrivateArgs::create)(::std::int32_t first_arg,
                                       ::std::int32_t second_arg) {
  crubit::Slot<::tuple_structs::TupleStructTwoPrivateArgs>
      __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::__crubit_thunk_create(first_arg, second_arg,
                                           __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}

namespace __crubit_internal {
extern "C" ::std::int32_t __crubit_thunk_get_ufirst_uarg(
    ::tuple_structs::TupleStructTwoPrivateArgs*);
}
inline ::std::int32_t(TupleStructTwoPrivateArgs::get_first_arg)() const {
  auto& self = const_cast<::std::remove_cvref_t<decltype(*this)>&>(*this);
  return __crubit_internal::__crubit_thunk_get_ufirst_uarg(&self);
}

namespace __crubit_internal {
extern "C" ::std::int32_t __crubit_thunk_get_usecond_uarg(
    ::tuple_structs::TupleStructTwoPrivateArgs*);
}
inline ::std::int32_t(TupleStructTwoPrivateArgs::get_second_arg)() const {
  auto& self = const_cast<::std::remove_cvref_t<decltype(*this)>&>(*this);
  return __crubit_internal::__crubit_thunk_get_usecond_uarg(&self);
}
inline void ::tuple_structs::TupleStructTwoPrivateArgs::
    __crubit_field_offset_assertions() {
  using __crubit_assert_type = ::tuple_structs::TupleStructTwoPrivateArgs;
  static_assert(0 == offsetof(__crubit_assert_type, __field0));
  static_assert(4 == offsetof(__crubit_assert_type, __field1));
}
static_assert(
    sizeof(::tuple_structs::TupleStructTwoPublicArgs) == 8,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::tuple_structs::TupleStructTwoPublicArgs) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(::std::is_trivially_destructible_v<
              ::tuple_structs::TupleStructTwoPublicArgs>);
static_assert(::std::is_trivially_move_constructible_v<
              ::tuple_structs::TupleStructTwoPublicArgs>);
static_assert(::std::is_trivially_move_assignable_v<
              ::tuple_structs::TupleStructTwoPublicArgs>);
static_assert(::std::is_trivially_copy_constructible_v<
              ::tuple_structs::TupleStructTwoPublicArgs>);
static_assert(::std::is_trivially_copy_assignable_v<
              ::tuple_structs::TupleStructTwoPublicArgs>);
namespace __crubit_internal {
extern "C" void __crubit_thunk_create(
    ::std::int32_t, ::std::int32_t,
    CRUBIT_INTERNAL_NOESCAPE::tuple_structs::TupleStructTwoPublicArgs*
        __ret_ptr);
}
inline ::tuple_structs::TupleStructTwoPublicArgs(
    TupleStructTwoPublicArgs::create)(::std::int32_t first_arg,
                                      ::std::int32_t second_arg) {
  crubit::Slot<::tuple_structs::TupleStructTwoPublicArgs>
      __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::__crubit_thunk_create(first_arg, second_arg,
                                           __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}

namespace __crubit_internal {
extern "C" ::std::int32_t __crubit_thunk_get_ufirst_uarg(
    ::tuple_structs::TupleStructTwoPublicArgs*);
}
inline ::std::int32_t(TupleStructTwoPublicArgs::get_first_arg)() const {
  auto& self = const_cast<::std::remove_cvref_t<decltype(*this)>&>(*this);
  return __crubit_internal::__crubit_thunk_get_ufirst_uarg(&self);
}

namespace __crubit_internal {
extern "C" ::std::int32_t __crubit_thunk_get_usecond_uarg(
    ::tuple_structs::TupleStructTwoPublicArgs*);
}
inline ::std::int32_t(TupleStructTwoPublicArgs::get_second_arg)() const {
  auto& self = const_cast<::std::remove_cvref_t<decltype(*this)>&>(*this);
  return __crubit_internal::__crubit_thunk_get_usecond_uarg(&self);
}
inline void ::tuple_structs::TupleStructTwoPublicArgs::
    __crubit_field_offset_assertions() {
  using __crubit_assert_type = ::tuple_structs::TupleStructTwoPublicArgs;
  static_assert(0 == offsetof(__crubit_assert_type, __field0));
  static_assert(4 == offsetof(__crubit_assert_type, __field1));
}
static_assert(
    sizeof(::tuple_structs::TupleStructWithCloneNoDefault) == 8,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::tuple_structs::TupleStructWithCloneNoDefault) == 8,
    "Verify that ADT layout didn't change since this header got generated");
namespace __crubit_internal {
extern "C" void
__crubit_thunk_Drop_udrop_utuple_ustructs_ugolden_x0000003a_x0000003aTupleStructWithCloneNoDefault(
    ::tuple_structs::TupleStructWithCloneNoDefault&);
}
inline ::tuple_structs::TupleStructWithCloneNoDefault::
    ~TupleStructWithCloneNoDefault() {
  __crubit_internal::
      __crubit_thunk_Drop_udrop_utuple_ustructs_ugolden_x0000003a_x0000003aTupleStructWithCloneNoDefault(
          *this);
}
inline ::tuple_structs::TupleStructWithCloneNoDefault::
    TupleStructWithCloneNoDefault(::crubit::UnsafeRelocateTag,
                                  TupleStructWithCloneNoDefault&& value) {
  ::std::memcpy(this, &value, sizeof(value));
}

namespace __crubit_internal {
extern "C" void __crubit_thunk_create(
    ::std::int32_t,
    CRUBIT_INTERNAL_NOESCAPE::tuple_structs::TupleStructWithCloneNoDefault*
        __ret_ptr);
}
inline ::rs::Movable<::tuple_structs::TupleStructWithCloneNoDefault>(
    TupleStructWithCloneNoDefault::create)(::std::int32_t value) {
  crubit::Slot<::tuple_structs::TupleStructWithCloneNoDefault>
      __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::__crubit_thunk_create(value, __return_value_storage);
  return ::rs::Movable<::tuple_structs::TupleStructWithCloneNoDefault>::
      TakeFromSlot(::std::move(__return_value_ret_val_holder));
}

namespace __crubit_internal {
extern "C" ::std::int32_t const& $(__anon1) __crubit_thunk_get_uvalue(
    ::tuple_structs::TupleStructWithCloneNoDefault const&);
}
inline ::std::int32_t const& $(__anon1)(
    TupleStructWithCloneNoDefault::get_value)() const& $(__anon1)
    CRUBIT_LIFETIME_BOUND {
  auto&& self = *this;
  return __crubit_internal::__crubit_thunk_get_uvalue(self);
}
inline void ::tuple_structs::TupleStructWithCloneNoDefault::
    __crubit_field_offset_assertions() {
  using __crubit_assert_type = ::tuple_structs::TupleStructWithCloneNoDefault;
  static_assert(0 == offsetof(__crubit_assert_type, __field0));
}
static_assert(
    sizeof(::tuple_structs::TupleStructWithCppImmovableType) == 16,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::tuple_structs::TupleStructWithCppImmovableType) == 8,
    "Verify that ADT layout didn't change since this header got generated");
namespace __crubit_internal {
extern "C" void
__crubit_thunk_Drop_udrop_utuple_ustructs_ugolden_x0000003a_x0000003aTupleStructWithCppImmovableType(
    ::tuple_structs::TupleStructWithCppImmovableType&);
}
inline ::tuple_structs::TupleStructWithCppImmovableType::
    ~TupleStructWithCppImmovableType() {
  __crubit_internal::
      __crubit_thunk_Drop_udrop_utuple_ustructs_ugolden_x0000003a_x0000003aTupleStructWithCppImmovableType(
          *this);
}
inline ::tuple_structs::TupleStructWithCppImmovableType::
    TupleStructWithCppImmovableType(::crubit::UnsafeRelocateTag,
                                    TupleStructWithCppImmovableType&& value) {
  ::std::memcpy(this, &value, sizeof(value));
}

namespace __crubit_internal {
extern "C" void __crubit_thunk_create(
    ::std::int32_t, ::std::int32_t,
    CRUBIT_INTERNAL_NOESCAPE::tuple_structs::TupleStructWithCppImmovableType*
        __ret_ptr);
}
inline ::rs::Movable<::tuple_structs::TupleStructWithCppImmovableType>(
    TupleStructWithCppImmovableType::create)(::std::int32_t first_arg,
                                             ::std::int32_t second_arg) {
  crubit::Slot<::tuple_structs::TupleStructWithCppImmovableType>
      __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::__crubit_thunk_create(first_arg, second_arg,
                                           __return_value_storage);
  return ::rs::Movable<::tuple_structs::TupleStructWithCppImmovableType>::
      TakeFromSlot(::std::move(__return_value_ret_val_holder));
}

namespace __crubit_internal {
extern "C" ::std::int32_t __crubit_thunk_get_ufirst_uarg(
    ::tuple_structs::TupleStructWithCppImmovableType const&);
}
inline ::std::int32_t(TupleStructWithCppImmovableType::get_first_arg)() const {
  auto&& self = *this;
  return __crubit_internal::__crubit_thunk_get_ufirst_uarg(self);
}

namespace __crubit_internal {
extern "C" ::std::int32_t const& $(__anon1) __crubit_thunk_get_usecond_uarg(
    ::tuple_structs::TupleStructWithCppImmovableType const&);
}
inline ::std::int32_t const& $(__anon1)(
    TupleStructWithCppImmovableType::get_second_arg)() const& $(__anon1)
    CRUBIT_LIFETIME_BOUND {
  auto&& self = *this;
  return __crubit_internal::__crubit_thunk_get_usecond_uarg(self);
}
inline void ::tuple_structs::TupleStructWithCppImmovableType::
    __crubit_field_offset_assertions() {
  using __crubit_assert_type = ::tuple_structs::TupleStructWithCppImmovableType;
  static_assert(0 == offsetof(__crubit_assert_type, __field1));
  static_assert(8 == offsetof(__crubit_assert_type, __field0));
}
static_assert(
    sizeof(::tuple_structs::TupleStructWithDefaultAndCloneNoUnpin) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::tuple_structs::TupleStructWithDefaultAndCloneNoUnpin) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(::std::is_trivially_destructible_v<
              ::tuple_structs::TupleStructWithDefaultAndCloneNoUnpin>);
static_assert(::std::is_trivially_move_constructible_v<
              ::tuple_structs::TupleStructWithDefaultAndCloneNoUnpin>);
static_assert(::std::is_trivially_move_assignable_v<
              ::tuple_structs::TupleStructWithDefaultAndCloneNoUnpin>);
namespace __crubit_internal {
extern "C" void __crubit_thunk_create(
    CRUBIT_INTERNAL_NOESCAPE::tuple_structs::
        TupleStructWithDefaultAndCloneNoUnpin* __ret_ptr);
}
inline ::tuple_structs::TupleStructWithDefaultAndCloneNoUnpin(
    TupleStructWithDefaultAndCloneNoUnpin::create)() {
  crubit::Slot<::tuple_structs::TupleStructWithDefaultAndCloneNoUnpin>
      __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::__crubit_thunk_create(__return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}

namespace __crubit_internal {
extern "C" ::std::int32_t __crubit_thunk_get_uarg(
    ::tuple_structs::TupleStructWithDefaultAndCloneNoUnpin const&);
}
inline ::std::int32_t(TupleStructWithDefaultAndCloneNoUnpin::get_arg)() const {
  auto&& self = *this;
  return __crubit_internal::__crubit_thunk_get_uarg(self);
}
inline void ::tuple_structs::TupleStructWithDefaultAndCloneNoUnpin::
    __crubit_field_offset_assertions() {
  using __crubit_assert_type =
      ::tuple_structs::TupleStructWithDefaultAndCloneNoUnpin;
  static_assert(0 == offsetof(__crubit_assert_type, __field0));
}
static_assert(
    sizeof(::tuple_structs::TupleStructWithDefaultNoCopyNoClone) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::tuple_structs::TupleStructWithDefaultNoCopyNoClone) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(::std::is_trivially_destructible_v<
              ::tuple_structs::TupleStructWithDefaultNoCopyNoClone>);
static_assert(::std::is_trivially_move_constructible_v<
              ::tuple_structs::TupleStructWithDefaultNoCopyNoClone>);
static_assert(::std::is_trivially_move_assignable_v<
              ::tuple_structs::TupleStructWithDefaultNoCopyNoClone>);
inline void ::tuple_structs::TupleStructWithDefaultNoCopyNoClone::
    __crubit_field_offset_assertions() {
  using __crubit_assert_type =
      ::tuple_structs::TupleStructWithDefaultNoCopyNoClone;
  static_assert(0 == offsetof(__crubit_assert_type, __field0));
}
static_assert(
    sizeof(::tuple_structs::TupleStructWithDrop) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::tuple_structs::TupleStructWithDrop) == 4,
    "Verify that ADT layout didn't change since this header got generated");
namespace __crubit_internal {
extern "C" void
__crubit_thunk_Drop_udrop_utuple_ustructs_ugolden_x0000003a_x0000003aTupleStructWithDrop(
    ::tuple_structs::TupleStructWithDrop&);
}
inline ::tuple_structs::TupleStructWithDrop::~TupleStructWithDrop() {
  __crubit_internal::
      __crubit_thunk_Drop_udrop_utuple_ustructs_ugolden_x0000003a_x0000003aTupleStructWithDrop(
          *this);
}
inline ::tuple_structs::TupleStructWithDrop::TupleStructWithDrop(
    ::crubit::UnsafeRelocateTag, TupleStructWithDrop&& value) {
  ::std::memcpy(this, &value, sizeof(value));
}
inline void ::tuple_structs::TupleStructWithDrop::
    __crubit_field_offset_assertions() {
  using __crubit_assert_type = ::tuple_structs::TupleStructWithDrop;
  static_assert(0 == offsetof(__crubit_assert_type, __field0));
}
static_assert(
    sizeof(::tuple_structs::TupleStructWithManualDefault) == 12,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::tuple_structs::TupleStructWithManualDefault) == 4,
    "Verify that ADT layout didn't change since this header got generated");
namespace __crubit_internal {
extern "C" void
__crubit_thunk_Default_udefault_utuple_ustructs_ugolden_x0000003a_x0000003aTupleStructWithManualDefault(
    CRUBIT_INTERNAL_NOESCAPE::tuple_structs::TupleStructWithManualDefault*
        __ret_ptr);
}
inline ::tuple_structs::TupleStructWithManualDefault::
    TupleStructWithManualDefault() {
  __crubit_internal::
      __crubit_thunk_Default_udefault_utuple_ustructs_ugolden_x0000003a_x0000003aTupleStructWithManualDefault(
          this);
}
static_assert(::std::is_trivially_destructible_v<
              ::tuple_structs::TupleStructWithManualDefault>);
static_assert(::std::is_trivially_move_constructible_v<
              ::tuple_structs::TupleStructWithManualDefault>);
static_assert(::std::is_trivially_move_assignable_v<
              ::tuple_structs::TupleStructWithManualDefault>);
inline ::tuple_structs::TupleStructWithManualDefault::
    TupleStructWithManualDefault(::crubit::UnsafeRelocateTag,
                                 TupleStructWithManualDefault&& value) {
  ::std::memcpy(this, &value, sizeof(value));
}
inline void ::tuple_structs::TupleStructWithManualDefault::
    __crubit_field_offset_assertions() {
  using __crubit_assert_type = ::tuple_structs::TupleStructWithManualDefault;
  static_assert(0 == offsetof(__crubit_assert_type, __field0));
  static_assert(4 == offsetof(__crubit_assert_type, __field1));
  static_assert(8 == offsetof(__crubit_assert_type, __field2));
}
static_assert(
    sizeof(::tuple_structs::TupleStructWithNoDefault) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::tuple_structs::TupleStructWithNoDefault) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(::std::is_trivially_destructible_v<
              ::tuple_structs::TupleStructWithNoDefault>);
static_assert(::std::is_trivially_move_constructible_v<
              ::tuple_structs::TupleStructWithNoDefault>);
static_assert(::std::is_trivially_move_assignable_v<
              ::tuple_structs::TupleStructWithNoDefault>);
inline void ::tuple_structs::TupleStructWithNoDefault::
    __crubit_field_offset_assertions() {
  using __crubit_assert_type = ::tuple_structs::TupleStructWithNoDefault;
  static_assert(0 == offsetof(__crubit_assert_type, __field0));
}
static_assert(
    sizeof(::tuple_structs::TupleStructWithNonExhaustiveCtor) == 8,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::tuple_structs::TupleStructWithNonExhaustiveCtor) == 4,
    "Verify that ADT layout didn't change since this header got generated");
namespace __crubit_internal {
extern "C" void
__crubit_thunk_Default_udefault_utuple_ustructs_ugolden_x0000003a_x0000003aTupleStructWithNonExhaustiveCtor(
    CRUBIT_INTERNAL_NOESCAPE::tuple_structs::TupleStructWithNonExhaustiveCtor*
        __ret_ptr);
}
inline ::tuple_structs::TupleStructWithNonExhaustiveCtor::
    TupleStructWithNonExhaustiveCtor() {
  __crubit_internal::
      __crubit_thunk_Default_udefault_utuple_ustructs_ugolden_x0000003a_x0000003aTupleStructWithNonExhaustiveCtor(
          this);
}
static_assert(::std::is_trivially_destructible_v<
              ::tuple_structs::TupleStructWithNonExhaustiveCtor>);
static_assert(::std::is_trivially_move_constructible_v<
              ::tuple_structs::TupleStructWithNonExhaustiveCtor>);
static_assert(::std::is_trivially_move_assignable_v<
              ::tuple_structs::TupleStructWithNonExhaustiveCtor>);
static_assert(::std::is_trivially_copy_constructible_v<
              ::tuple_structs::TupleStructWithNonExhaustiveCtor>);
static_assert(::std::is_trivially_copy_assignable_v<
              ::tuple_structs::TupleStructWithNonExhaustiveCtor>);
inline ::tuple_structs::TupleStructWithNonExhaustiveCtor::
    TupleStructWithNonExhaustiveCtor(::crubit::UnsafeRelocateTag,
                                     TupleStructWithNonExhaustiveCtor&& value) {
  ::std::memcpy(this, &value, sizeof(value));
}

namespace __crubit_internal {
extern "C" void __crubit_thunk_create(
    ::std::int32_t, ::std::int32_t,
    CRUBIT_INTERNAL_NOESCAPE::tuple_structs::TupleStructWithNonExhaustiveCtor*
        __ret_ptr);
}
inline ::tuple_structs::TupleStructWithNonExhaustiveCtor(
    TupleStructWithNonExhaustiveCtor::create)(::std::int32_t first_arg,
                                              ::std::int32_t second_arg) {
  crubit::Slot<::tuple_structs::TupleStructWithNonExhaustiveCtor>
      __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::__crubit_thunk_create(first_arg, second_arg,
                                           __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}
inline void ::tuple_structs::TupleStructWithNonExhaustiveCtor::
    __crubit_field_offset_assertions() {
  using __crubit_assert_type =
      ::tuple_structs::TupleStructWithNonExhaustiveCtor;
  static_assert(0 == offsetof(__crubit_assert_type, __field0));
  static_assert(4 == offsetof(__crubit_assert_type, __field1));
}
static_assert(
    sizeof(::tuple_structs::TupleStructWithTupleFieldType) == 8,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::tuple_structs::TupleStructWithTupleFieldType) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(::std::is_trivially_destructible_v<
              ::tuple_structs::TupleStructWithTupleFieldType>);
static_assert(::std::is_trivially_move_constructible_v<
              ::tuple_structs::TupleStructWithTupleFieldType>);
static_assert(::std::is_trivially_move_assignable_v<
              ::tuple_structs::TupleStructWithTupleFieldType>);
static_assert(::std::is_trivially_copy_constructible_v<
              ::tuple_structs::TupleStructWithTupleFieldType>);
static_assert(::std::is_trivially_copy_assignable_v<
              ::tuple_structs::TupleStructWithTupleFieldType>);
namespace __crubit_internal {
extern "C" void __crubit_thunk_create(
    void* crubit_nonnull* crubit_nonnull,
    CRUBIT_INTERNAL_NOESCAPE::tuple_structs::TupleStructWithTupleFieldType*
        __ret_ptr);
}
inline ::tuple_structs::TupleStructWithTupleFieldType(
    TupleStructWithTupleFieldType::create)(
    ::std::tuple<::std::int32_t, ::std::int32_t> __param_0) {
  auto&& __param_0_0 = ::std::get<0>(__param_0);
  auto&& __param_0_cabi_0 = __param_0_0;
  auto&& __param_0_1 = ::std::get<1>(__param_0);
  auto&& __param_0_cabi_1 = __param_0_1;
  void* __param_0_cabi[] = {&__param_0_cabi_0, &__param_0_cabi_1};
  crubit::Slot<::tuple_structs::TupleStructWithTupleFieldType>
      __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::__crubit_thunk_create(__param_0_cabi,
                                           __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}

namespace __crubit_internal {
extern "C" void __crubit_thunk_get_uarg(
    ::tuple_structs::TupleStructWithTupleFieldType*,
    CRUBIT_INTERNAL_NOESCAPE void* crubit_nonnull* crubit_nonnull __ret_ptr);
}
inline ::std::tuple<::std::int32_t, ::std::int32_t>(
    TupleStructWithTupleFieldType::get_arg)() const {
  auto& self = const_cast<::std::remove_cvref_t<decltype(*this)>&>(*this);
  ::std::int32_t __return_value_0_ret_val_holder;
  ::std::int32_t* __return_value_0_storage = &__return_value_0_ret_val_holder;
  ::std::int32_t __return_value_1_ret_val_holder;
  ::std::int32_t* __return_value_1_storage = &__return_value_1_ret_val_holder;
  void* __return_value_storage[] = {__return_value_0_storage,
                                    __return_value_1_storage};
  __crubit_internal::__crubit_thunk_get_uarg(&self, __return_value_storage);
  return ::std::make_tuple(*__return_value_0_storage,
                           *__return_value_1_storage);
}
inline void ::tuple_structs::TupleStructWithTupleFieldType::
    __crubit_field_offset_assertions() {
  using __crubit_assert_type = ::tuple_structs::TupleStructWithTupleFieldType;
  static_assert(0 == offsetof(__crubit_assert_type, __field0));
}
}

#ifndef _CRUBIT_BINDINGS_FOR_IMPL__x0000003a_x0000003a_x00000020rs_x00000020_x0000003a_x0000003a_x00000020Tuple_x00000020_x0000003c_x00000020_x0000003a_x0000003a_x00000020std_x00000020_x0000003a_x0000003a_x00000020int32_ut_x00000020_x0000002c_x00000020_x0000003a_x0000003a_x00000020std_x00000020_x0000003a_x0000003a_x00000020int32_ut_x00000020_x0000003e
#define _CRUBIT_BINDINGS_FOR_IMPL__x0000003a_x0000003a_x00000020rs_x00000020_x0000003a_x0000003a_x00000020Tuple_x00000020_x0000003c_x00000020_x0000003a_x0000003a_x00000020std_x00000020_x0000003a_x0000003a_x00000020int32_ut_x00000020_x0000002c_x00000020_x0000003a_x0000003a_x00000020std_x00000020_x0000003a_x0000003a_x00000020int32_ut_x00000020_x0000003e
namespace __crubit_internal {
extern "C" void
__crubit_thunk_Default_udefault_u_x00000028i32_x0000002c_x00000020i32_x00000029(
    CRUBIT_INTERNAL_NOESCAPE::rs::Tuple<::std::int32_t, ::std::int32_t>*
        __ret_ptr);
}
inline ::rs::Tuple<::std::int32_t, ::std::int32_t>::Tuple() {
  ::__crubit_internal::
      __crubit_thunk_Default_udefault_u_x00000028i32_x0000002c_x00000020i32_x00000029(
          this);
}
static_assert(::std::is_trivially_copy_constructible_v<
              ::rs::Tuple<::std::int32_t, ::std::int32_t>>);
static_assert(::std::is_trivially_copy_assignable_v<
              ::rs::Tuple<::std::int32_t, ::std::int32_t>>);
static_assert(::std::is_trivially_move_constructible_v<
              ::rs::Tuple<::std::int32_t, ::std::int32_t>>);
static_assert(::std::is_trivially_move_assignable_v<
              ::rs::Tuple<::std::int32_t, ::std::int32_t>>);
inline ::rs::Tuple<::std::int32_t, ::std::int32_t>::Tuple(
    ::crubit::UnsafeRelocateTag, Tuple&& value) {
  ::std::memcpy(this, &value, sizeof(value));
}
inline ::rs::Tuple<::std::int32_t, ::std::int32_t>::Tuple(
    ::std::int32_t __field0, ::std::int32_t __field1) noexcept {
  ::std::construct_at(&this->__field0, ::std::move(__field0));
  ::std::construct_at(&this->__field1, ::std::move(__field1));
}
inline ::rs::Tuple<::std::int32_t, ::std::int32_t>::Tuple(
    ::std::tuple<::std::int32_t, ::std::int32_t>&& tuple) noexcept {
  ::std::construct_at(&this->__field0, ::std::move(::std::get<0>(tuple)));
  ::std::construct_at(&this->__field1, ::std::move(::std::get<1>(tuple)));
}
inline ::rs::Tuple<::std::int32_t, ::std::int32_t>::operator ::std::tuple<
    ::std::int32_t, ::std::int32_t>() && noexcept {
  return ::std::tuple<::std::int32_t, ::std::int32_t>(
      ::std::move(this->__field0), ::std::move(this->__field1));
}

inline void ::rs::Tuple<::std::int32_t,
                        ::std::int32_t>::__crubit_field_offset_assertions() {
  using __crubit_assert_type = ::rs::Tuple<::std::int32_t, ::std::int32_t>;
  static_assert(0 == offsetof(__crubit_assert_type, __field0));
  static_assert(4 == offsetof(__crubit_assert_type, __field1));
}
#endif

#pragma clang assume_nonnull end

#pragma clang diagnostic pop
#endif  // CC_BINDINGS_FROM_RS_TEST_STRUCTS_TUPLE_STRUCTS_TUPLE_STRUCTS_GOLDEN
