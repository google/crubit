// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

// Automatically @generated C++ bindings for the following Rust crate:
// structs_golden

// clang-format off
#ifndef CC_BINDINGS_FROM_RS_TEST_STRUCTS_STRUCTS_GOLDEN
#define CC_BINDINGS_FROM_RS_TEST_STRUCTS_STRUCTS_GOLDEN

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
#include "support/rs/char.h"
#include "support/rs/traits.h"

#include <array>
#include <cstddef>
#include <cstdint>
#include <cstring>
#include <ostream>
#include <string_view>
#include <type_traits>
#include <utility>

#include "support/rs_std/rs_alloc.h"
#include "support/rs_std/rs_core.h"

#pragma clang assume_nonnull begin

namespace structs::interior_mutability {
struct SomeStruct;
}

namespace structs::abi_classification {

// CRUBIT_ANNOTATE: must_bind=
//  Expected ABI classification: SSE.  (For indirect confirmation, see the
//  disassembly at https://godbolt.org/z/b7eeGcrGn).
struct CRUBIT_INTERNAL_RUST_TYPE(
    ":: structs_golden :: abi_classification :: StructFloat") alignas(8)
    [[clang::trivial_abi]] StructFloat final {
 public:
  // `structs_golden::abi_classification::StructFloat` doesn't implement the
  // `Default` trait
  StructFloat() = delete;

  // No custom `Drop` impl and no custom "drop glue" required
  ~StructFloat() = default;
  StructFloat(StructFloat&&) = default;
  StructFloat& operator=(StructFloat&&) = default;

  // `structs_golden::abi_classification::StructFloat` doesn't implement the
  // `Clone` trait
  StructFloat(const StructFloat&) = delete;
  StructFloat& operator=(const StructFloat&) = delete;
  StructFloat(::crubit::UnsafeRelocateTag, StructFloat&& value);

  // CRUBIT_ANNOTATE: must_bind=
  static ::structs::abi_classification::StructFloat create(float f);

  // CRUBIT_ANNOTATE: must_bind=
  static ::structs::abi_classification::StructFloat multiply(
      ::structs::abi_classification::StructFloat x,
      ::structs::abi_classification::StructFloat y);

  // CRUBIT_ANNOTATE: must_bind=
  static float inspect(::structs::abi_classification::StructFloat s);

 private:
  // Field type has been replaced with a blob of bytes: Field is private
  ::std::array<unsigned char, 8> __field0;
  // Field type has been replaced with a blob of bytes: Field is private
  ::std::array<unsigned char, 8> __field1;

 private:
  static void __crubit_field_offset_assertions();
};

// CRUBIT_ANNOTATE: must_bind=
//  Expected ABI classification: integer.  (For indirect confirmation, see
//  the disassembly at https://godbolt.org/z/b7eeGcrGn).
struct CRUBIT_INTERNAL_RUST_TYPE(
    ":: structs_golden :: abi_classification :: StructInteger") alignas(4)
    [[clang::trivial_abi]] StructInteger final {
 public:
  // `structs_golden::abi_classification::StructInteger` doesn't implement the
  // `Default` trait
  StructInteger() = delete;

  // No custom `Drop` impl and no custom "drop glue" required
  ~StructInteger() = default;
  StructInteger(StructInteger&&) = default;
  StructInteger& operator=(StructInteger&&) = default;

  // `structs_golden::abi_classification::StructInteger` doesn't implement the
  // `Clone` trait
  StructInteger(const StructInteger&) = delete;
  StructInteger& operator=(const StructInteger&) = delete;
  StructInteger(::crubit::UnsafeRelocateTag, StructInteger&& value);

  // CRUBIT_ANNOTATE: must_bind=
  static ::structs::abi_classification::StructInteger create(::std::int32_t i);

  // CRUBIT_ANNOTATE: must_bind=
  static ::structs::abi_classification::StructInteger multiply(
      ::structs::abi_classification::StructInteger x,
      ::structs::abi_classification::StructInteger y);

  // CRUBIT_ANNOTATE: must_bind=
  static ::std::int32_t inspect(::structs::abi_classification::StructInteger s);

 private:
  // Field type has been replaced with a blob of bytes: Field is private
  ::std::array<unsigned char, 4> __field0;

 private:
  static void __crubit_field_offset_assertions();
};

// CRUBIT_ANNOTATE: must_bind=
//  Expected ABI classification: memory.  (For indirect confirmation, see
//  the disassembly at https://godbolt.org/z/b7eeGcrGn).
struct CRUBIT_INTERNAL_RUST_TYPE(
    ":: structs_golden :: abi_classification :: StructMemory") alignas(1)
    [[clang::trivial_abi]] __attribute__((packed)) StructMemory final {
 public:
  // `structs_golden::abi_classification::StructMemory` doesn't implement the
  // `Default` trait
  StructMemory() = delete;

  // No custom `Drop` impl and no custom "drop glue" required
  ~StructMemory() = default;
  StructMemory(StructMemory&&) = default;
  StructMemory& operator=(StructMemory&&) = default;

  // `structs_golden::abi_classification::StructMemory` doesn't implement the
  // `Clone` trait
  StructMemory(const StructMemory&) = delete;
  StructMemory& operator=(const StructMemory&) = delete;
  StructMemory(::crubit::UnsafeRelocateTag, StructMemory&& value);

  // CRUBIT_ANNOTATE: must_bind=
  static ::structs::abi_classification::StructMemory create(::std::int32_t i);

  // CRUBIT_ANNOTATE: must_bind=
  static ::structs::abi_classification::StructMemory multiply(
      ::structs::abi_classification::StructMemory x,
      ::structs::abi_classification::StructMemory y);

  // CRUBIT_ANNOTATE: must_bind=
  static ::std::int32_t inspect(::structs::abi_classification::StructMemory s);

 private:
  // Field type has been replaced with a blob of bytes: Field is private
  ::std::array<unsigned char, 1> _padding;
  // Field type has been replaced with a blob of bytes: Field is private
  ::std::array<unsigned char, 4> i;

 private:
  static void __crubit_field_offset_assertions();
};

}

namespace structs::aggregate_initialization {

// CRUBIT_ANNOTATE: field_drop_order_does_not_matter=
// CRUBIT_ANNOTATE: must_bind=
struct CRUBIT_INTERNAL_RUST_TYPE(
    ":: structs_golden :: aggregate_initialization :: AnnotatedTwoDrops")
    [[clang::trivial_abi]] AnnotatedTwoDrops final {
 public:
  ::rs::alloc::string::String __field0{};
  ::rs::alloc::string::String __field1{};

 private:
  static void __crubit_field_offset_assertions();
};

// CRUBIT_ANNOTATE: must_bind=
struct CRUBIT_INTERNAL_RUST_TYPE(
    ":: structs_golden :: aggregate_initialization :: BasicAggregate")
    [[clang::trivial_abi]] BasicAggregate final {
 public:
  ::std::int32_t x{};
  ::std::int32_t y{};

 private:
  static void __crubit_field_offset_assertions();
};

// CRUBIT_ANNOTATE: must_bind=
struct CRUBIT_INTERNAL_RUST_TYPE(
    ":: structs_golden :: aggregate_initialization :: "
    "CustomDropStruct") alignas(4) CustomDropStruct final {
 public:
  // Type is not a C++ aggregate: Type implements `Drop`

  // `structs_golden::aggregate_initialization::CustomDropStruct` doesn't
  // implement the `Default` trait
  CustomDropStruct() = delete;

  // Drop::drop
  ~CustomDropStruct();

  // C++ move operations are unavailable for this type. See
  // http://crubit.rs/rust/movable_types for an explanation of Rust types that
  // are C++ movable.
  CustomDropStruct(CustomDropStruct&&) = delete;
  ::structs::aggregate_initialization::CustomDropStruct& operator=(
      CustomDropStruct&&) = delete;
  // `structs_golden::aggregate_initialization::CustomDropStruct` doesn't
  // implement the `Clone` trait
  CustomDropStruct(const CustomDropStruct&) = delete;
  CustomDropStruct& operator=(const CustomDropStruct&) = delete;
  CustomDropStruct(::crubit::UnsafeRelocateTag, CustomDropStruct&& value);

  // CRUBIT_ANNOTATE: must_bind=
  static ::rs::Movable<::structs::aggregate_initialization::CustomDropStruct>
  create(::std::int32_t x);

  union {
    ::std::int32_t x;
  };

 private:
  static void __crubit_field_offset_assertions();
};

// CRUBIT_ANNOTATE: must_bind=
struct CRUBIT_INTERNAL_RUST_TYPE(
    ":: structs_golden :: aggregate_initialization :: "
    "NonExhaustiveStruct") alignas(4) [[clang::trivial_abi]]
NonExhaustiveStruct final {
 public:
  // Type is not a C++ aggregate: Type is marked `#[non_exhaustive]`

  // `structs_golden::aggregate_initialization::NonExhaustiveStruct` doesn't
  // implement the `Default` trait
  NonExhaustiveStruct() = delete;

  // No custom `Drop` impl and no custom "drop glue" required
  ~NonExhaustiveStruct() = default;
  NonExhaustiveStruct(NonExhaustiveStruct&&) = default;
  NonExhaustiveStruct& operator=(NonExhaustiveStruct&&) = default;

  // `structs_golden::aggregate_initialization::NonExhaustiveStruct` doesn't
  // implement the `Clone` trait
  NonExhaustiveStruct(const NonExhaustiveStruct&) = delete;
  NonExhaustiveStruct& operator=(const NonExhaustiveStruct&) = delete;
  NonExhaustiveStruct(::crubit::UnsafeRelocateTag, NonExhaustiveStruct&& value);

  // CRUBIT_ANNOTATE: must_bind=
  static ::structs::aggregate_initialization::NonExhaustiveStruct create(
      ::std::int32_t x, ::std::int32_t y);

  union {
    ::std::int32_t x;
  };
  union {
    ::std::int32_t y;
  };

 private:
  static void __crubit_field_offset_assertions();
};

// CRUBIT_ANNOTATE: must_bind=
struct CRUBIT_INTERNAL_RUST_TYPE(
    ":: structs_golden :: aggregate_initialization :: SingleDropField")
    [[clang::trivial_abi]] SingleDropField final {
 public:
  ::rs::alloc::string::String __field0{};

 private:
  static void __crubit_field_offset_assertions();
};

// CRUBIT_ANNOTATE: must_bind=
struct CRUBIT_INTERNAL_RUST_TYPE(
    ":: structs_golden :: aggregate_initialization :: "
    "StructWithPrivateField") alignas(4) [[clang::trivial_abi]]
StructWithPrivateField final {
 public:
  // Type is not a C++ aggregate: Field `y` is not public

  // `structs_golden::aggregate_initialization::StructWithPrivateField` doesn't
  // implement the `Default` trait
  StructWithPrivateField() = delete;

  // No custom `Drop` impl and no custom "drop glue" required
  ~StructWithPrivateField() = default;
  StructWithPrivateField(StructWithPrivateField&&) = default;
  StructWithPrivateField& operator=(StructWithPrivateField&&) = default;

  // `structs_golden::aggregate_initialization::StructWithPrivateField` doesn't
  // implement the `Clone` trait
  StructWithPrivateField(const StructWithPrivateField&) = delete;
  StructWithPrivateField& operator=(const StructWithPrivateField&) = delete;
  StructWithPrivateField(::crubit::UnsafeRelocateTag,
                         StructWithPrivateField&& value);

  // CRUBIT_ANNOTATE: must_bind=
  static ::structs::aggregate_initialization::StructWithPrivateField create(
      ::std::int32_t x, ::std::int32_t y);

  union {
    ::std::int32_t x;
  };

 private:
  // Field type has been replaced with a blob of bytes: Field is private
  ::std::array<unsigned char, 4> y;

 private:
  static void __crubit_field_offset_assertions();
};

// CRUBIT_ANNOTATE: must_bind=
struct CRUBIT_INTERNAL_RUST_TYPE(
    ":: structs_golden :: aggregate_initialization :: TupleAggregate")
    [[clang::trivial_abi]] TupleAggregate final {
 public:
  double __field1{};
  ::std::int32_t __field0{};

 private:
  static void __crubit_field_offset_assertions();
};

// CRUBIT_ANNOTATE: must_bind=
struct CRUBIT_INTERNAL_RUST_TYPE(
    ":: structs_golden :: aggregate_initialization :: "
    "UnannotatedTwoDrops") alignas(8) UnannotatedTwoDrops final {
 public:
  // Type is not a C++ aggregate: Multiple fields require drop glue (annotate
  // with `#[crubit_annotate::field_drop_order_does_not_matter]` if field drop
  // order does not matter)

  // `structs_golden::aggregate_initialization::UnannotatedTwoDrops` doesn't
  // implement the `Default` trait
  UnannotatedTwoDrops() = delete;

  // Synthesized tuple constructor
  UnannotatedTwoDrops(::rs::alloc::string::String __field0,
                      ::rs::alloc::string::String __field1)
      : __field0(::std::move(__field0)), __field1(::std::move(__field1)) {}

  // Drop::drop
  ~UnannotatedTwoDrops();

  // C++ move operations are unavailable for this type. See
  // http://crubit.rs/rust/movable_types for an explanation of Rust types that
  // are C++ movable.
  UnannotatedTwoDrops(UnannotatedTwoDrops&&) = delete;
  ::structs::aggregate_initialization::UnannotatedTwoDrops& operator=(
      UnannotatedTwoDrops&&) = delete;
  // `structs_golden::aggregate_initialization::UnannotatedTwoDrops` doesn't
  // implement the `Clone` trait
  UnannotatedTwoDrops(const UnannotatedTwoDrops&) = delete;
  UnannotatedTwoDrops& operator=(const UnannotatedTwoDrops&) = delete;
  UnannotatedTwoDrops(::crubit::UnsafeRelocateTag, UnannotatedTwoDrops&& value);

  union {
    ::rs::alloc::string::String __field0;
  };
  union {
    ::rs::alloc::string::String __field1;
  };

 private:
  static void __crubit_field_offset_assertions();
};

}

namespace structs::default_repr {

// CRUBIT_ANNOTATE: must_bind=
struct CRUBIT_INTERNAL_RUST_TYPE(":: structs_golden :: default_repr :: Point")
    [[clang::trivial_abi]] Point final {
 public:
  ::std::int32_t x{};
  ::std::int32_t y{};

 private:
  static void __crubit_field_offset_assertions();
};

// CRUBIT_ANNOTATE: must_bind=
::structs::default_repr::Point create(::std::int32_t x, ::std::int32_t y);

// CRUBIT_ANNOTATE: must_bind=
::std::int32_t get_x(::structs::default_repr::Point p);

}

namespace structs::display {

// CRUBIT_ANNOTATE: must_bind=
struct CRUBIT_INTERNAL_RUST_TYPE(
    ":: structs_golden :: display :: DisplayStruct") [[clang::trivial_abi]]
DisplayStruct final {
 public:
  // AbslStringify and std::ostream support via std::fmt::Display
  template <typename Sink, typename Str = ::rs::alloc::string::String>
  friend void AbslStringify(Sink& sink, const DisplayStruct& self) {
    crubit::Slot<Str> s;
    __crubit_thunk_ToString_uto_ustring_ustructs_ugolden_x0000003a_x0000003adisplay_x0000003a_x0000003aDisplayStruct(
        self, s.Get());
    AbslStringify(sink, ::std::move(s).AssumeInitAndTakeValue().as_str());
  }
  template <typename Str = ::rs::alloc::string::String>
  friend ::std::ostream& operator<<(::std::ostream& os,
                                    const DisplayStruct& self) {
    crubit::Slot<Str> s;
    __crubit_thunk_ToString_uto_ustring_ustructs_ugolden_x0000003a_x0000003adisplay_x0000003a_x0000003aDisplayStruct(
        self, s.Get());
    return os << ::std::string_view(
               ::std::move(s).AssumeInitAndTakeValue().as_str());
  }

  ::std::int32_t value{};

 private:
  static void __crubit_field_offset_assertions();
};

// CRUBIT_ANNOTATE: must_bind=
::structs::display::DisplayStruct create(::std::int32_t value);

}

namespace structs::dynamically_sized_type {

// Error generating bindings for struct
// `structs_golden::dynamically_sized_type::DynamicallySizedStruct`: Bindings
// for dynamically sized types are not supported.

}

namespace structs::keyword_named_fields_and_methods {

// CRUBIT_ANNOTATE: must_bind=
struct
    CRUBIT_INTERNAL_RUST_TYPE(
        ":: structs_golden :: keyword_named_fields_and_methods :: "
        "AField") alignas(4) [[clang::trivial_abi]] AField final {
 public:
  // `structs_golden::keyword_named_fields_and_methods::AField` doesn't
  // implement the `Default` trait
  AField() = delete;

  // No custom `Drop` impl and no custom "drop glue" required
  ~AField() = default;
  AField(AField&&) = default;
  AField& operator=(AField&&) = default;

  // `structs_golden::keyword_named_fields_and_methods::AField` doesn't
  // implement the `Clone` trait
  AField(const AField&) = delete;
  AField& operator=(const AField&) = delete;
  AField(::crubit::UnsafeRelocateTag, AField&& value);

  // CRUBIT_ANNOTATE: must_bind=
  ::std::int32_t operator_() const;

 private:
  // Field type has been replaced with a blob of bytes: Field is private
  ::std::array<unsigned char, 4> operator__;

 private:
  static void __crubit_field_offset_assertions();
};

}

namespace structs::nested_ptr_type_mutability_qualifiers {

// CRUBIT_ANNOTATE: must_bind=
struct CRUBIT_INTERNAL_RUST_TYPE(
    ":: structs_golden :: nested_ptr_type_mutability_qualifiers :: "
    "SomeStruct") alignas(8) [[clang::trivial_abi]] SomeStruct final {
 public:
  // Type is not a C++ aggregate: Type has a manual `Default` implementation

  // Default::default
  SomeStruct();

  // No custom `Drop` impl and no custom "drop glue" required
  ~SomeStruct() = default;
  SomeStruct(SomeStruct&&) = default;
  SomeStruct& operator=(SomeStruct&&) = default;

  // `structs_golden::nested_ptr_type_mutability_qualifiers::SomeStruct` doesn't
  // implement the `Clone` trait
  SomeStruct(const SomeStruct&) = delete;
  SomeStruct& operator=(const SomeStruct&) = delete;
  SomeStruct(::crubit::UnsafeRelocateTag, SomeStruct&& value);

  union {
    float const * crubit_nullable * crubit_nullable mut_const_ptr;
  };
  union {
    float* crubit_nullable const* crubit_nullable const_mut_ptr;
  };

 private:
  static void __crubit_field_offset_assertions();
};

}

namespace structs::non_cpp_movable {

// CRUBIT_ANNOTATE: must_bind=
struct CRUBIT_INTERNAL_RUST_TYPE(
    ":: structs_golden :: non_cpp_movable :: Point") alignas(4) Point final {
 public:
  // Type is not a C++ aggregate: Type implements `Drop`

  // `structs_golden::non_cpp_movable::Point` doesn't implement the `Default`
  // trait
  Point() = delete;

  // Drop::drop
  ~Point();

  // C++ move operations are unavailable for this type. See
  // http://crubit.rs/rust/movable_types for an explanation of Rust types that
  // are C++ movable.
  Point(Point&&) = delete;
  ::structs::non_cpp_movable::Point& operator=(Point&&) = delete;
  // `structs_golden::non_cpp_movable::Point` doesn't implement the `Clone`
  // trait
  Point(const Point&) = delete;
  Point& operator=(const Point&) = delete;
  Point(::crubit::UnsafeRelocateTag, Point&& value);

  union {
    ::std::int32_t x;
  };
  union {
    ::std::int32_t y;
  };

 private:
  static void __crubit_field_offset_assertions();
};

// CRUBIT_ANNOTATE: must_bind=
::rs::Movable<::structs::non_cpp_movable::Point> create(::std::int32_t x,
                                                        ::std::int32_t y);

// CRUBIT_ANNOTATE: must_bind=
::std::int32_t get_x(::structs::non_cpp_movable::Point const& p);

}

namespace structs::repr_c {

// CRUBIT_ANNOTATE: must_bind=
struct CRUBIT_INTERNAL_RUST_TYPE(":: structs_golden :: repr_c :: Point")
    [[clang::trivial_abi]] Point final {
 public:
  ::std::int32_t x{};
  ::std::int32_t y{};

 private:
  static void __crubit_field_offset_assertions();
};

// CRUBIT_ANNOTATE: must_bind=
::structs::repr_c::Point create(::std::int32_t x, ::std::int32_t y);

// CRUBIT_ANNOTATE: must_bind=
::std::int32_t get_x(::structs::repr_c::Point p);

}

namespace structs::requested_alignment_passing_with_no_thunk {

// CRUBIT_ANNOTATE: must_bind=
struct CRUBIT_INTERNAL_RUST_TYPE(
    ":: structs_golden :: requested_alignment_passing_with_no_thunk :: "
    "Aligned16") alignas(16) [[clang::trivial_abi]] Aligned16 final {
 public:
  double __field0{};
  double __field1{};

 private:
  static void __crubit_field_offset_assertions();
};

// CRUBIT_ANNOTATE: must_bind=
struct CRUBIT_INTERNAL_RUST_TYPE(
    ":: structs_golden :: requested_alignment_passing_with_no_thunk :: "
    "Packed") alignas(1) [[clang::trivial_abi]] __attribute__((packed))
Packed final {
 public:
  ::std::uint64_t __field0{};
  ::std::uint8_t __field1{};

 private:
  static void __crubit_field_offset_assertions();
};

// CRUBIT_ANNOTATE: must_bind=
::structs::requested_alignment_passing_with_no_thunk::Aligned16
aligned16_create(double f);

// CRUBIT_ANNOTATE: must_bind=
double aligned16_inspect(
    ::structs::requested_alignment_passing_with_no_thunk::Aligned16 s);

// CRUBIT_ANNOTATE: must_bind=
::structs::requested_alignment_passing_with_no_thunk::Aligned16
aligned16_multiply(
    ::structs::requested_alignment_passing_with_no_thunk::Aligned16 x,
    ::structs::requested_alignment_passing_with_no_thunk::Aligned16 y);

// CRUBIT_ANNOTATE: must_bind=
::structs::requested_alignment_passing_with_no_thunk::Packed packed_add(
    ::structs::requested_alignment_passing_with_no_thunk::Packed x,
    ::structs::requested_alignment_passing_with_no_thunk::Packed y);

// CRUBIT_ANNOTATE: must_bind=
::structs::requested_alignment_passing_with_no_thunk::Packed packed_create(
    ::std::uint8_t v);

// CRUBIT_ANNOTATE: must_bind=
::std::uint8_t packed_inspect(
    ::structs::requested_alignment_passing_with_no_thunk::Packed s);

}

namespace structs::struct_by_float_passing_with_no_cc_definition {

// CRUBIT_ANNOTATE: must_bind=
struct CRUBIT_INTERNAL_RUST_TYPE(
    ":: structs_golden :: struct_by_float_passing_with_no_cc_definition :: "
    "StructFloat") alignas(8) [[clang::trivial_abi]] StructFloat final {
 public:
  // `structs_golden::struct_by_float_passing_with_no_cc_definition::StructFloat`
  // doesn't implement the `Default` trait
  StructFloat() = delete;

  // No custom `Drop` impl and no custom "drop glue" required
  ~StructFloat() = default;
  StructFloat(StructFloat&&) = default;
  StructFloat& operator=(StructFloat&&) = default;

  // `structs_golden::struct_by_float_passing_with_no_cc_definition::StructFloat`
  // doesn't implement the `Clone` trait
  StructFloat(const StructFloat&) = delete;
  StructFloat& operator=(const StructFloat&) = delete;
  StructFloat(::crubit::UnsafeRelocateTag, StructFloat&& value);

 private:
  // Field type has been replaced with a blob of bytes: Field is private
  ::std::array<unsigned char, 8> __field0;
  // Field type has been replaced with a blob of bytes: Field is private
  ::std::array<unsigned char, 8> __field1;

 private:
  static void __crubit_field_offset_assertions();
};

// CRUBIT_ANNOTATE: must_bind=
::structs::struct_by_float_passing_with_no_cc_definition::StructFloat
no_mangle_create(float f);

// CRUBIT_ANNOTATE: must_bind=
float no_mangle_inspect(
    ::structs::struct_by_float_passing_with_no_cc_definition::StructFloat s);

// CRUBIT_ANNOTATE: must_bind=
::structs::struct_by_float_passing_with_no_cc_definition::StructFloat
no_mangle_multiply(
    ::structs::struct_by_float_passing_with_no_cc_definition::StructFloat x,
    ::structs::struct_by_float_passing_with_no_cc_definition::StructFloat y);

}

namespace structs::struct_by_float_passing_with_no_thunk {

// CRUBIT_ANNOTATE: must_bind=
struct CRUBIT_INTERNAL_RUST_TYPE(
    ":: structs_golden :: struct_by_float_passing_with_no_thunk :: StructFloat")
    [[clang::trivial_abi]] StructFloat final {
 public:
  double __field0{};
  float __field1{};

 private:
  static void __crubit_field_offset_assertions();
};

// CRUBIT_ANNOTATE: must_bind=
::structs::struct_by_float_passing_with_no_thunk::StructFloat thunkless_create(
    float f);

// CRUBIT_ANNOTATE: must_bind=
float thunkless_inspect(
    ::structs::struct_by_float_passing_with_no_thunk::StructFloat s);

// CRUBIT_ANNOTATE: must_bind=
::structs::struct_by_float_passing_with_no_thunk::StructFloat
thunkless_multiply(
    ::structs::struct_by_float_passing_with_no_thunk::StructFloat x,
    ::structs::struct_by_float_passing_with_no_thunk::StructFloat y);

}

namespace structs::unsupported_types {

// CRUBIT_ANNOTATE: must_bind=
struct CRUBIT_INTERNAL_RUST_TYPE(
    ":: structs_golden :: unsupported_types :: SomeStruct")
    [[clang::trivial_abi]] SomeStruct final {
 public:
  // CRUBIT_ANNOTATE: must_bind=
  static ::structs::unsupported_types::SomeStruct create(::rs::char_ x);

  ::rs::char_ unsupported_field{};

 private:
  static void __crubit_field_offset_assertions();
};

}

namespace structs::zst_fields {

// Error generating bindings for struct `structs_golden::zst_fields::Zst1`:
// Zero-sized types (ZSTs) are not supported (b/258259459)

// Error generating bindings for struct `structs_golden::zst_fields::Zst2`:
// Zero-sized types (ZSTs) are not supported (b/258259459)

// Error generating bindings for struct `structs_golden::zst_fields::Zst3`:
// Zero-sized types (ZSTs) are not supported (b/258259459)

// CRUBIT_ANNOTATE: must_bind=
struct CRUBIT_INTERNAL_RUST_TYPE(
    ":: structs_golden :: zst_fields :: ZstFields") alignas(4)
    [[clang::trivial_abi]] ZstFields final {
 public:
  // Type is not a C++ aggregate: Field `zst1` has a type unsupported in C++

  // `structs_golden::zst_fields::ZstFields` doesn't implement the `Default`
  // trait
  ZstFields() = delete;

  // No custom `Drop` impl and no custom "drop glue" required
  ~ZstFields() = default;
  ZstFields(ZstFields&&) = default;
  ZstFields& operator=(ZstFields&&) = default;

  // `structs_golden::zst_fields::ZstFields` doesn't implement the `Clone` trait
  ZstFields(const ZstFields&) = delete;
  ZstFields& operator=(const ZstFields&) = delete;
  ZstFields(::crubit::UnsafeRelocateTag, ZstFields&& value);

  union {
    ::std::int32_t value;
  };
  // Field `zst1` omitted: C++ does not support zero-sized types.

  // Field `zst2` omitted: C++ does not support zero-sized types.

  // Field `zst3` omitted: C++ does not support zero-sized types.
 private:
  static void __crubit_field_offset_assertions();
};

// CRUBIT_ANNOTATE: must_bind=
::structs::zst_fields::ZstFields create(::std::int32_t value);

// CRUBIT_ANNOTATE: must_bind=
::std::int32_t get_value(::structs::zst_fields::ZstFields x);

}

template <>
struct ::rs::impl<::structs::display::DisplayStruct, ::rs::core::fmt::Display> {
  static constexpr bool kIsImplemented = true;

  // Error generating bindings for associated function
  // `<structs_golden::display::DisplayStruct as std::fmt::Display>::fmt`: Error
  // formatting function return type `std::result::Result<(), std::fmt::Error>`:
  // Failed to format type for the definition of `std::fmt::Error`: Zero-sized
  // types (ZSTs) are not supported (b/258259459)
};

template <>
struct ::rs::impl<::structs::interior_mutability::SomeStruct,
                  ::rs::core::fmt::Debug> {
  static constexpr bool kIsImplemented = true;

  // Error generating bindings for associated function
  // `<structs_golden::interior_mutability::SomeStruct as
  // std::fmt::Debug>::fmt`: Error formatting function return type
  // `std::result::Result<(), std::fmt::Error>`: Failed to format type for the
  // definition of `std::fmt::Error`: Zero-sized types (ZSTs) are not supported
  // (b/258259459)
};
#ifndef _CRUBIT_BINDINGS_FOR__x0000003a_x0000003a_x00000020rs_x00000020_x0000003a_x0000003a_x00000020core_x00000020_x0000003a_x0000003a_x00000020cell_x00000020_x0000003a_x0000003a_x00000020UnsafeCell_x00000020_x0000003c_x00000020_x0000003a_x0000003a_x00000020std_x00000020_x0000003a_x0000003a_x00000020int32_ut_x00000020_x0000003e
#define _CRUBIT_BINDINGS_FOR__x0000003a_x0000003a_x00000020rs_x00000020_x0000003a_x0000003a_x00000020core_x00000020_x0000003a_x0000003a_x00000020cell_x00000020_x0000003a_x0000003a_x00000020UnsafeCell_x00000020_x0000003c_x00000020_x0000003a_x0000003a_x00000020std_x00000020_x0000003a_x0000003a_x00000020int32_ut_x00000020_x0000003e

//  The core primitive for interior mutability in Rust.
//
//  If you have a reference `&T`, then normally in Rust the compiler performs
//  optimizations based on the knowledge that `&T` points to immutable data.
//  Mutating that data, for example through an alias or by transmuting a `&T`
//  into a `&mut T`, is considered undefined behavior. `UnsafeCell<T>` opts-out
//  of the immutability guarantee for `&T`: a shared reference
//  `&UnsafeCell<T>` may point to data that is being mutated. This is called
//  "interior mutability".
//
//  All other types that allow internal mutability, such as [`Cell<T>`] and
//  [`RefCell<T>`], internally use `UnsafeCell` to wrap their data.
//
//  Note that only the immutability guarantee for shared references is affected
//  by `UnsafeCell`. The uniqueness guarantee for mutable references is
//  unaffected. As explained below, for the duration of the lifetime of an
//  `&mut`, no other reference may exist and no pointer may be used to access
//  that memory; this applies even with `UnsafeCell<T>`.
//
//  `UnsafeCell` does nothing to avoid data races; they are still undefined
//  behavior. If multiple threads have access to the same `UnsafeCell`, they
//  must follow the usual rules of the [concurrent memory model]: conflicting
//  non-synchronized accesses must be done via the APIs in
//  [`core::sync::atomic`].
//
//  The `UnsafeCell` API itself is technically very simple: [`.get()`] gives you
//  a raw pointer
//  `*mut T` to its contents. It is up to _you_ as the abstraction designer to
//  use that raw pointer correctly.
//
//  [`.get()`]: `UnsafeCell::get`
//  [concurrent memory model]:
//  ../sync/atomic/index.html#memory-model-for-atomic-accesses
//
//  # Aliasing rules
//
//  The precise Rust aliasing rules are somewhat in flux, but the main points
//  are not contentious:
//
//  - If you create a safe reference with lifetime `'a` (either a `&T` or `&mut
//  T` reference), then
//    you must not access the data in any way that contradicts that reference
//    for the remainder of
//    `'a`, and you must not create any contradicting references. For example,
//    this means that if you take the `*mut T` from an `UnsafeCell<T>` and cast
//    it to a `&T`, then the data in `T` must remain immutable (modulo any
//    `UnsafeCell` data found within `T`, of course) until that reference's
//    lifetime expires, and no `&mut` reference to this data may be created.
//    Similarly, if you create a `&mut T` reference, then you must not access
//    the data within the `UnsafeCell` with any other pointer/reference until
//    that reference expires, and no reference of any kind may be created.
//
//  - For both `&T` without `UnsafeCell<_>` and `&mut T`, you must also not
//  deallocate the data
//    until the reference expires. As a special exception, given a `&T`, any
//    part of it that is inside an `UnsafeCell<_>` may be deallocated during the
//    lifetime of the reference, after the last time the reference is used
//    (dereferenced or reborrowed). Since you cannot deallocate a part of what a
//    reference points to, this means the memory a `&T` points to can be
//    deallocated only if *every part of it* (including padding) is inside an
//    `UnsafeCell`.
//
//  However, whenever a `&UnsafeCell<T>` is constructed or dereferenced, it must
//  still point to live memory and the compiler is allowed to insert spurious
//  reads if it can prove that this memory has not yet been deallocated.
//
//  To assist with proper design, the following scenarios are explicitly
//  declared legal for single-threaded code:
//
//  1. A `&T` reference can be released to safe code and there it can co-exist
//  with other `&T`
//     references, but not with a `&mut T`
//
//  2. A `&mut T` reference may be released to safe code provided neither other
//  `&mut T` nor `&T`
//     co-exist with it. A `&mut T` must always be unique.
//
//  Note that whilst mutating the contents of a `&UnsafeCell<T>` (even while
//  other
//  `&UnsafeCell<T>` references alias the cell) is
//  ok (provided you enforce the above invariants some other way), it is still
//  undefined behavior to have aliasing `&mut UnsafeCell<T>` (or aliasing `&mut`
//  of *any* type). That is, `UnsafeCell` is a wrapper designed to have a
//  special interaction with _shared_ accesses (_i.e._, through an
//  `&UnsafeCell<_>` reference); there is no magic whatsoever when dealing with
//  _exclusive_ accesses (_e.g._, through a `&mut UnsafeCell<_>`): neither the
//  cell nor the wrapped value may be aliased for the duration of that `&mut`
//  borrow. This is showcased by the [`.get_mut()`] accessor, which is a _safe_
//  getter that yields a `&mut T`.
//
//  [`.get_mut()`]: `UnsafeCell::get_mut`
//
//  # Memory layout
//
//  `UnsafeCell<T>` has the same in-memory representation as its inner type `T`.
//  A consequence of this guarantee is that it is possible to convert between
//  `T` and `UnsafeCell<T>`. Special care has to be taken when converting a
//  nested `T` inside of an `Outer<T>` type to an `Outer<UnsafeCell<T>>` type:
//  this is not sound when the `Outer<T>` type enables [niche] optimizations.
//  For example, the type `Option<NonNull<u8>>` is typically 8 bytes large on
//  64-bit platforms, but the type `Option<UnsafeCell<NonNull<u8>>>` takes up 16
//  bytes of space. Therefore this is not a valid conversion, despite
//  `NonNull<u8>` and `UnsafeCell<NonNull<u8>>>` having the same memory layout.
//  This is because `UnsafeCell` disables niche optimizations in order to avoid
//  its interior mutability property from spreading from `T` into the `Outer`
//  type, thus this can cause distortions in the type size in these cases.
//
//  The following examples make use of this guarantee:
//
//  ```rust
//  # use std::cell::UnsafeCell;
//  /// # Safety
//  /// The caller must not call `get_mut_unchecked` again (on any alias of
//  `ptr`) for the duration
//  /// of the lifetime of the returned reference.
//  unsafe fn get_mut_unchecked<T>(ptr: &UnsafeCell<T>) -> &mut T {
//    let t = ptr as *const UnsafeCell<T> as *mut T;
//    unsafe { &mut *t }
//  }
//  ```
//
//  ```rust
//  # use std::cell::UnsafeCell;
//  fn get_shared<T>(ptr: &mut T) -> &UnsafeCell<T> {
//    let t = ptr as *mut T as *const UnsafeCell<T>;
//    // SAFETY: `T` and `UnsafeCell<T>` have the same memory layout
//    unsafe { &*t }
//  }
//  ```
//
//  [niche]:
//  https://rust-lang.github.io/unsafe-code-guidelines/glossary.html#niche
//
//  # Examples
//
//  Here is an example showcasing how to soundly mutate the contents of an
//  `UnsafeCell<_>` despite there being multiple references aliasing the cell:
//
//  ```
//  use std::cell::UnsafeCell;
//
//  let x: UnsafeCell<i32> = 42.into();
//  // Get multiple / concurrent / shared references to the same `x`.
//  let (p1, p2): (&UnsafeCell<i32>, &UnsafeCell<i32>) = (&x, &x);
//
//  unsafe {
//      // SAFETY: within this scope there are no other references to `x`'s
//      contents,
//      // so ours is effectively unique.
//      let p1_exclusive: &mut i32 = &mut *p1.get(); // -- borrow --+
//      *p1_exclusive += 27; //                                     |
//  } // <---------- cannot go beyond this point -------------------+
//
//  unsafe {
//      // SAFETY: within this scope nobody expects to have exclusive access to
//      `x`'s contents,
//      // so we can have multiple shared accesses concurrently.
//      let p2_shared: &i32 = &*p2.get();
//      assert_eq!(*p2_shared, 42 + 27);
//      let p1_shared: &i32 = &*p1.get();
//      assert_eq!(*p1_shared, *p2_shared);
//  }
//  ```
//
//  The following example showcases the fact that exclusive access to an
//  `UnsafeCell<T>` implies exclusive access to its `T`:
//
//  ```rust
//  #![forbid(unsafe_code)]
//  // with exclusive accesses, `UnsafeCell` is a transparent no-op wrapper, so
//  no need for
//  // `unsafe` here.
//  use std::cell::UnsafeCell;
//
//  let mut x: UnsafeCell<i32> = 42.into();
//
//  // Get a compile-time-checked unique reference to `x`.
//  let p_unique: &mut UnsafeCell<i32> = &mut x;
//  // With an exclusive reference, we can mutate the contents for free.
//  *p_unique.get_mut() = 0;
//  // Or, equivalently:
//  x = UnsafeCell::new(0);
//
//  // When we own the value, we can extract the contents for free.
//  let contents: i32 = x.into_inner();
//  assert_eq!(contents, 0);
//  ```

template <>
struct CRUBIT_INTERNAL_RUST_TYPE(
    ":: core :: cell :: UnsafeCell < i32 >") alignas(4)
    [[clang::trivial_abi]] ::rs::core::cell::UnsafeCell<::std::int32_t> final {
 public:
  // Default::default
  UnsafeCell();

  // No custom `Drop` impl and no custom "drop glue" required
  ~UnsafeCell() = default;
  UnsafeCell(UnsafeCell&&) = default;
  UnsafeCell& operator=(UnsafeCell&&) = default;

  // `core::cell::UnsafeCell` doesn't implement the `Clone` trait
  UnsafeCell(const UnsafeCell&) = delete;
  UnsafeCell& operator=(const UnsafeCell&) = delete;
  UnsafeCell(::crubit::UnsafeRelocateTag, UnsafeCell&& value);

  //  Constructs a new instance of `UnsafeCell` which will wrap the specified
  //  value.
  //
  //  All access to the inner value through `&UnsafeCell<T>` requires `unsafe`
  //  code.
  //
  //  # Examples
  //
  //  ```
  //  use std::cell::UnsafeCell;
  //
  //  let uc = UnsafeCell::new(5);
  //  ```
  static ::rs::core::cell::UnsafeCell<::std::int32_t> new_(
      ::std::int32_t value);

  //  Unwraps the value, consuming the cell.
  //
  //  # Examples
  //
  //  ```
  //  use std::cell::UnsafeCell;
  //
  //  let uc = UnsafeCell::new(5);
  //
  //  let five = uc.into_inner();
  //  ```
  ::std::int32_t into_inner() &&;

  //  Replace the value in this `UnsafeCell` and return the old value.
  //
  //  # Safety
  //
  //  The caller must take care to avoid aliasing and data races.
  //
  //  - It is Undefined Behavior to allow calls to race with
  //    any other access to the wrapped value.
  //  - It is Undefined Behavior to call this while any other
  //    reference(s) to the wrapped value are alive.
  //
  //  # Examples
  //
  //  ```
  //  use std::cell::UnsafeCell;
  //
  //  let uc = UnsafeCell::new(5);
  //
  //  let old = unsafe { uc.replace(10) };
  //  assert_eq!(old, 5);
  //  ```
  ::std::int32_t replace(::std::int32_t value) const;

  //  Converts from `&mut T` to `&mut UnsafeCell<T>`.
  //
  //  # Examples
  //
  //  ```
  //  use std::cell::UnsafeCell;
  //
  //  let mut val = 42;
  //  let uc = UnsafeCell::from_mut(&mut val);
  //
  //  *uc.get_mut() -= 1;
  //  assert_eq!(*uc.get_mut(), 41);
  //  ```
  static ::rs::core::cell::UnsafeCell<::std::int32_t>& $(__anon1)
      from_mut(::std::int32_t* $(__anon1)
                   crubit_nonnull value CRUBIT_LIFETIME_BOUND);

  //  Gets a mutable pointer to the wrapped value.
  //
  //  This can be cast to a pointer of any kind. When creating (shared or
  //  mutable) references, you must uphold the aliasing rules; see [the
  //  type-level docs][UnsafeCell#aliasing-rules] for more discussion and
  //  caveats.
  //
  //  This is equivalent to casting `self` to a raw pointer and then casting
  //  that raw pointer to `*mut T`.
  //
  //  # Examples
  //
  //  ```
  //  use std::cell::UnsafeCell;
  //
  //  let uc = UnsafeCell::new(5);
  //
  //  let five = uc.get();
  //  ```
  ::std::int32_t* crubit_nullable get() const;

  //  Returns a mutable reference to the underlying data.
  //
  //  This call borrows the `UnsafeCell` mutably (at compile-time) which
  //  guarantees that we possess the only reference.
  //
  //  # Examples
  //
  //  ```
  //  use std::cell::UnsafeCell;
  //
  //  let mut c = UnsafeCell::new(5);
  //  *c.get_mut() += 1;
  //
  //  assert_eq!(*c.get_mut(), 6);
  //  ```
  ::std::int32_t& $(__anon1) get_mut() & $(__anon1) CRUBIT_LIFETIME_BOUND;

  //  Gets a mutable pointer to the wrapped value.
  //  The difference from [`get`] is that this function accepts a raw pointer,
  //  which is useful to avoid the creation of temporary references.
  //
  //  This can be cast to a pointer of any kind. When creating (shared or
  //  mutable) references, you must uphold the aliasing rules; see [the
  //  type-level docs][UnsafeCell#aliasing-rules] for more discussion and
  //  caveats.
  //
  //  This is equivalent to casting `this` to `*mut T`.
  //
  //  [`get`]: UnsafeCell::get()
  //
  //  # Examples
  //
  //  Gradual initialization of an `UnsafeCell` requires `raw_get`, as
  //  calling `get` would require creating a reference to uninitialized data:
  //
  //  ```
  //  use std::cell::UnsafeCell;
  //  use std::mem::MaybeUninit;
  //
  //  let m = MaybeUninit::<UnsafeCell<i32>>::uninit();
  //  unsafe { UnsafeCell::raw_get(m.as_ptr()).write(5); }
  //  // avoid below which references to uninitialized data
  //  // unsafe { UnsafeCell::get(&*m.as_ptr()).write(5); }
  //  let uc = unsafe { m.assume_init() };
  //
  //  assert_eq!(uc.into_inner(), 5);
  //  ```
  static ::std::int32_t* crubit_nullable raw_get(
      ::rs::core::cell::UnsafeCell<::std::int32_t> const* crubit_nullable
          this_);

  //  Get a shared reference to the value within the `UnsafeCell`.
  //
  //  # Safety
  //
  //  - It is Undefined Behavior to call this while any mutable
  //    reference to the wrapped value is alive.
  //  - Mutating the wrapped value while the returned
  //    reference is alive is Undefined Behavior.
  //
  //  # Examples
  //
  //  ```
  //  use std::cell::UnsafeCell;
  //
  //  let uc = UnsafeCell::new(5);
  //
  //  let val = unsafe { uc.as_ref_unchecked() };
  //  assert_eq!(val, &5);
  //  ```
  ::std::int32_t const& $(__anon1)
      as_ref_unchecked() const& $(__anon1) CRUBIT_LIFETIME_BOUND;

  //  Get an exclusive reference to the value within the `UnsafeCell`.
  //
  //  # Safety
  //
  //  - It is Undefined Behavior to call this while any other
  //    reference(s) to the wrapped value are alive.
  //  - Mutating the wrapped value through other means while the
  //    returned reference is alive is Undefined Behavior.
  //
  //  # Examples
  //
  //  ```
  //  use std::cell::UnsafeCell;
  //
  //  let uc = UnsafeCell::new(5);
  //
  //  unsafe { *uc.as_mut_unchecked() += 1; }
  //  assert_eq!(uc.into_inner(), 6);
  //  ```
  ::std::int32_t& $(__anon1)
      as_mut_unchecked() const& $(__anon1) CRUBIT_LIFETIME_BOUND;

  explicit UnsafeCell(::std::int32_t value);

 private:
  // Field type has been replaced with a blob of bytes: Field is private
  ::std::array<unsigned char, 4> value;

 private:
  static void __crubit_field_offset_assertions();
};

#endif

namespace structs::interior_mutability {

// CRUBIT_ANNOTATE: must_bind=
struct CRUBIT_INTERNAL_RUST_TYPE(
    ":: structs_golden :: interior_mutability :: SomeStruct")
    [[clang::trivial_abi]] SomeStruct final {
 public:
  //  `pub` to make sure that `assert!(::core::mem::offset_of!(...) ==
  //  ...)` is generated. (Such assertions are skipped for private
  //  fields.)
  ::rs::core::cell::UnsafeCell<::std::int32_t> field{};

 private:
  static void __crubit_field_offset_assertions();
};

}

namespace structs::abi_classification {

static_assert(
    sizeof(::structs::abi_classification::StructFloat) == 16,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::structs::abi_classification::StructFloat) == 8,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(::std::is_trivially_destructible_v<
              ::structs::abi_classification::StructFloat>);
static_assert(::std::is_trivially_move_constructible_v<
              ::structs::abi_classification::StructFloat>);
static_assert(::std::is_trivially_move_assignable_v<
              ::structs::abi_classification::StructFloat>);
inline ::structs::abi_classification::StructFloat::StructFloat(
    ::crubit::UnsafeRelocateTag, StructFloat&& value) {
  ::std::memcpy(this, &value, sizeof(value));
}

namespace __crubit_internal {
extern "C" void __crubit_thunk_create(
    float, ::structs::abi_classification::StructFloat* __ret_ptr);
}
inline ::structs::abi_classification::StructFloat(StructFloat::create)(
    float f) {
  crubit::Slot<::structs::abi_classification::StructFloat>
      __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::__crubit_thunk_create(f, __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}

namespace __crubit_internal {
extern "C" void __crubit_thunk_multiply(
    ::structs::abi_classification::StructFloat*,
    ::structs::abi_classification::StructFloat*,
    ::structs::abi_classification::StructFloat* __ret_ptr);
}
inline ::structs::abi_classification::StructFloat(StructFloat::multiply)(
    ::structs::abi_classification::StructFloat x,
    ::structs::abi_classification::StructFloat y) {
  crubit::Slot<::structs::abi_classification::StructFloat>
      __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::__crubit_thunk_multiply(&x, &y, __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}

namespace __crubit_internal {
extern "C" float __crubit_thunk_inspect(
    ::structs::abi_classification::StructFloat*);
}
inline float(StructFloat::inspect)(
    ::structs::abi_classification::StructFloat s) {
  return __crubit_internal::__crubit_thunk_inspect(&s);
}
inline void ::structs::abi_classification::StructFloat::
    __crubit_field_offset_assertions() {
  using __crubit_assert_type = ::structs::abi_classification::StructFloat;
  static_assert(0 == offsetof(__crubit_assert_type, __field0));
  static_assert(8 == offsetof(__crubit_assert_type, __field1));
}
static_assert(
    sizeof(::structs::abi_classification::StructInteger) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::structs::abi_classification::StructInteger) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(::std::is_trivially_destructible_v<
              ::structs::abi_classification::StructInteger>);
static_assert(::std::is_trivially_move_constructible_v<
              ::structs::abi_classification::StructInteger>);
static_assert(::std::is_trivially_move_assignable_v<
              ::structs::abi_classification::StructInteger>);
inline ::structs::abi_classification::StructInteger::StructInteger(
    ::crubit::UnsafeRelocateTag, StructInteger&& value) {
  ::std::memcpy(this, &value, sizeof(value));
}

namespace __crubit_internal {
extern "C" void __crubit_thunk_create(
    ::std::int32_t, ::structs::abi_classification::StructInteger* __ret_ptr);
}
inline ::structs::abi_classification::StructInteger(StructInteger::create)(
    ::std::int32_t i) {
  crubit::Slot<::structs::abi_classification::StructInteger>
      __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::__crubit_thunk_create(i, __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}

namespace __crubit_internal {
extern "C" void __crubit_thunk_multiply(
    ::structs::abi_classification::StructInteger*,
    ::structs::abi_classification::StructInteger*,
    ::structs::abi_classification::StructInteger* __ret_ptr);
}
inline ::structs::abi_classification::StructInteger(StructInteger::multiply)(
    ::structs::abi_classification::StructInteger x,
    ::structs::abi_classification::StructInteger y) {
  crubit::Slot<::structs::abi_classification::StructInteger>
      __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::__crubit_thunk_multiply(&x, &y, __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}

namespace __crubit_internal {
extern "C" ::std::int32_t __crubit_thunk_inspect(
    ::structs::abi_classification::StructInteger*);
}
inline ::std::int32_t(StructInteger::inspect)(
    ::structs::abi_classification::StructInteger s) {
  return __crubit_internal::__crubit_thunk_inspect(&s);
}
inline void ::structs::abi_classification::StructInteger::
    __crubit_field_offset_assertions() {
  using __crubit_assert_type = ::structs::abi_classification::StructInteger;
  static_assert(0 == offsetof(__crubit_assert_type, __field0));
}
static_assert(
    sizeof(::structs::abi_classification::StructMemory) == 5,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::structs::abi_classification::StructMemory) == 1,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(::std::is_trivially_destructible_v<
              ::structs::abi_classification::StructMemory>);
static_assert(::std::is_trivially_move_constructible_v<
              ::structs::abi_classification::StructMemory>);
static_assert(::std::is_trivially_move_assignable_v<
              ::structs::abi_classification::StructMemory>);
inline ::structs::abi_classification::StructMemory::StructMemory(
    ::crubit::UnsafeRelocateTag, StructMemory&& value) {
  ::std::memcpy(this, &value, sizeof(value));
}

namespace __crubit_internal {
extern "C" void __crubit_thunk_create(
    ::std::int32_t, ::structs::abi_classification::StructMemory* __ret_ptr);
}
inline ::structs::abi_classification::StructMemory(StructMemory::create)(
    ::std::int32_t i) {
  crubit::Slot<::structs::abi_classification::StructMemory>
      __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::__crubit_thunk_create(i, __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}

namespace __crubit_internal {
extern "C" void __crubit_thunk_multiply(
    ::structs::abi_classification::StructMemory*,
    ::structs::abi_classification::StructMemory*,
    ::structs::abi_classification::StructMemory* __ret_ptr);
}
inline ::structs::abi_classification::StructMemory(StructMemory::multiply)(
    ::structs::abi_classification::StructMemory x,
    ::structs::abi_classification::StructMemory y) {
  crubit::Slot<::structs::abi_classification::StructMemory>
      __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::__crubit_thunk_multiply(&x, &y, __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}

namespace __crubit_internal {
extern "C" ::std::int32_t __crubit_thunk_inspect(
    ::structs::abi_classification::StructMemory*);
}
inline ::std::int32_t(StructMemory::inspect)(
    ::structs::abi_classification::StructMemory s) {
  return __crubit_internal::__crubit_thunk_inspect(&s);
}
inline void ::structs::abi_classification::StructMemory::
    __crubit_field_offset_assertions() {
  using __crubit_assert_type = ::structs::abi_classification::StructMemory;
  static_assert(0 == offsetof(__crubit_assert_type, _padding));
  static_assert(1 == offsetof(__crubit_assert_type, i));
}
}

namespace structs::aggregate_initialization {

static_assert(
    sizeof(::structs::aggregate_initialization::AnnotatedTwoDrops) == 48,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::structs::aggregate_initialization::AnnotatedTwoDrops) == 8,
    "Verify that ADT layout didn't change since this header got generated");
inline void ::structs::aggregate_initialization::AnnotatedTwoDrops::
    __crubit_field_offset_assertions() {
  using __crubit_assert_type =
      ::structs::aggregate_initialization::AnnotatedTwoDrops;
  static_assert(0 == offsetof(__crubit_assert_type, __field0));
  static_assert(24 == offsetof(__crubit_assert_type, __field1));
}
static_assert(
    sizeof(::structs::aggregate_initialization::BasicAggregate) == 8,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::structs::aggregate_initialization::BasicAggregate) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(::std::is_trivially_destructible_v<
              ::structs::aggregate_initialization::BasicAggregate>);
static_assert(::std::is_trivially_move_constructible_v<
              ::structs::aggregate_initialization::BasicAggregate>);
static_assert(::std::is_trivially_move_assignable_v<
              ::structs::aggregate_initialization::BasicAggregate>);
inline void ::structs::aggregate_initialization::BasicAggregate::
    __crubit_field_offset_assertions() {
  using __crubit_assert_type =
      ::structs::aggregate_initialization::BasicAggregate;
  static_assert(0 == offsetof(__crubit_assert_type, x));
  static_assert(4 == offsetof(__crubit_assert_type, y));
}
static_assert(
    sizeof(::structs::aggregate_initialization::CustomDropStruct) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::structs::aggregate_initialization::CustomDropStruct) == 4,
    "Verify that ADT layout didn't change since this header got generated");
namespace __crubit_internal {
extern "C" void
__crubit_thunk_Drop_udrop_ustructs_ugolden_x0000003a_x0000003aaggregate_uinitialization_x0000003a_x0000003aCustomDropStruct(
    ::structs::aggregate_initialization::CustomDropStruct&);
}
inline ::structs::aggregate_initialization::CustomDropStruct::
    ~CustomDropStruct() {
  __crubit_internal::
      __crubit_thunk_Drop_udrop_ustructs_ugolden_x0000003a_x0000003aaggregate_uinitialization_x0000003a_x0000003aCustomDropStruct(
          *this);
}
inline ::structs::aggregate_initialization::CustomDropStruct::CustomDropStruct(
    ::crubit::UnsafeRelocateTag, CustomDropStruct&& value) {
  ::std::memcpy(this, &value, sizeof(value));
}

namespace __crubit_internal {
extern "C" void __crubit_thunk_create(
    ::std::int32_t,
    ::structs::aggregate_initialization::CustomDropStruct* __ret_ptr);
}
inline ::rs::Movable<::structs::aggregate_initialization::CustomDropStruct>(
    CustomDropStruct::create)(::std::int32_t x) {
  crubit::Slot<::structs::aggregate_initialization::CustomDropStruct>
      __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::__crubit_thunk_create(x, __return_value_storage);
  return ::rs::Movable<::structs::aggregate_initialization::CustomDropStruct>::
      TakeFromSlot(::std::move(__return_value_ret_val_holder));
}
inline void ::structs::aggregate_initialization::CustomDropStruct::
    __crubit_field_offset_assertions() {
  using __crubit_assert_type =
      ::structs::aggregate_initialization::CustomDropStruct;
  static_assert(0 == offsetof(__crubit_assert_type, x));
}
static_assert(
    sizeof(::structs::aggregate_initialization::NonExhaustiveStruct) == 8,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::structs::aggregate_initialization::NonExhaustiveStruct) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(::std::is_trivially_destructible_v<
              ::structs::aggregate_initialization::NonExhaustiveStruct>);
static_assert(::std::is_trivially_move_constructible_v<
              ::structs::aggregate_initialization::NonExhaustiveStruct>);
static_assert(::std::is_trivially_move_assignable_v<
              ::structs::aggregate_initialization::NonExhaustiveStruct>);
inline ::structs::aggregate_initialization::NonExhaustiveStruct::
    NonExhaustiveStruct(::crubit::UnsafeRelocateTag,
                        NonExhaustiveStruct&& value) {
  ::std::memcpy(this, &value, sizeof(value));
}

namespace __crubit_internal {
extern "C" void __crubit_thunk_create(
    ::std::int32_t, ::std::int32_t,
    ::structs::aggregate_initialization::NonExhaustiveStruct* __ret_ptr);
}
inline ::structs::aggregate_initialization::NonExhaustiveStruct(
    NonExhaustiveStruct::create)(::std::int32_t x, ::std::int32_t y) {
  crubit::Slot<::structs::aggregate_initialization::NonExhaustiveStruct>
      __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::__crubit_thunk_create(x, y, __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}
inline void ::structs::aggregate_initialization::NonExhaustiveStruct::
    __crubit_field_offset_assertions() {
  using __crubit_assert_type =
      ::structs::aggregate_initialization::NonExhaustiveStruct;
  static_assert(0 == offsetof(__crubit_assert_type, x));
  static_assert(4 == offsetof(__crubit_assert_type, y));
}
static_assert(
    sizeof(::structs::aggregate_initialization::SingleDropField) == 24,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::structs::aggregate_initialization::SingleDropField) == 8,
    "Verify that ADT layout didn't change since this header got generated");
inline void ::structs::aggregate_initialization::SingleDropField::
    __crubit_field_offset_assertions() {
  using __crubit_assert_type =
      ::structs::aggregate_initialization::SingleDropField;
  static_assert(0 == offsetof(__crubit_assert_type, __field0));
}
static_assert(
    sizeof(::structs::aggregate_initialization::StructWithPrivateField) == 8,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::structs::aggregate_initialization::StructWithPrivateField) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(::std::is_trivially_destructible_v<
              ::structs::aggregate_initialization::StructWithPrivateField>);
static_assert(::std::is_trivially_move_constructible_v<
              ::structs::aggregate_initialization::StructWithPrivateField>);
static_assert(::std::is_trivially_move_assignable_v<
              ::structs::aggregate_initialization::StructWithPrivateField>);
inline ::structs::aggregate_initialization::StructWithPrivateField::
    StructWithPrivateField(::crubit::UnsafeRelocateTag,
                           StructWithPrivateField&& value) {
  ::std::memcpy(this, &value, sizeof(value));
}

namespace __crubit_internal {
extern "C" void __crubit_thunk_create(
    ::std::int32_t, ::std::int32_t,
    ::structs::aggregate_initialization::StructWithPrivateField* __ret_ptr);
}
inline ::structs::aggregate_initialization::StructWithPrivateField(
    StructWithPrivateField::create)(::std::int32_t x, ::std::int32_t y) {
  crubit::Slot<::structs::aggregate_initialization::StructWithPrivateField>
      __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::__crubit_thunk_create(x, y, __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}
inline void ::structs::aggregate_initialization::StructWithPrivateField::
    __crubit_field_offset_assertions() {
  using __crubit_assert_type =
      ::structs::aggregate_initialization::StructWithPrivateField;
  static_assert(0 == offsetof(__crubit_assert_type, x));
  static_assert(4 == offsetof(__crubit_assert_type, y));
}
static_assert(
    sizeof(::structs::aggregate_initialization::TupleAggregate) == 16,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::structs::aggregate_initialization::TupleAggregate) == 8,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(::std::is_trivially_destructible_v<
              ::structs::aggregate_initialization::TupleAggregate>);
static_assert(::std::is_trivially_move_constructible_v<
              ::structs::aggregate_initialization::TupleAggregate>);
static_assert(::std::is_trivially_move_assignable_v<
              ::structs::aggregate_initialization::TupleAggregate>);
inline void ::structs::aggregate_initialization::TupleAggregate::
    __crubit_field_offset_assertions() {
  using __crubit_assert_type =
      ::structs::aggregate_initialization::TupleAggregate;
  static_assert(0 == offsetof(__crubit_assert_type, __field1));
  static_assert(8 == offsetof(__crubit_assert_type, __field0));
}
static_assert(
    sizeof(::structs::aggregate_initialization::UnannotatedTwoDrops) == 48,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::structs::aggregate_initialization::UnannotatedTwoDrops) == 8,
    "Verify that ADT layout didn't change since this header got generated");
namespace __crubit_internal {
extern "C" void
__crubit_thunk_Drop_udrop_ustructs_ugolden_x0000003a_x0000003aaggregate_uinitialization_x0000003a_x0000003aUnannotatedTwoDrops(
    ::structs::aggregate_initialization::UnannotatedTwoDrops&);
}
inline ::structs::aggregate_initialization::UnannotatedTwoDrops::
    ~UnannotatedTwoDrops() {
  __crubit_internal::
      __crubit_thunk_Drop_udrop_ustructs_ugolden_x0000003a_x0000003aaggregate_uinitialization_x0000003a_x0000003aUnannotatedTwoDrops(
          *this);
}
inline ::structs::aggregate_initialization::UnannotatedTwoDrops::
    UnannotatedTwoDrops(::crubit::UnsafeRelocateTag,
                        UnannotatedTwoDrops&& value) {
  ::std::memcpy(this, &value, sizeof(value));
}
inline void ::structs::aggregate_initialization::UnannotatedTwoDrops::
    __crubit_field_offset_assertions() {
  using __crubit_assert_type =
      ::structs::aggregate_initialization::UnannotatedTwoDrops;
  static_assert(0 == offsetof(__crubit_assert_type, __field0));
  static_assert(24 == offsetof(__crubit_assert_type, __field1));
}
}

namespace structs::default_repr {

static_assert(
    sizeof(::structs::default_repr::Point) == 8,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::structs::default_repr::Point) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    ::std::is_trivially_destructible_v<::structs::default_repr::Point>);
static_assert(
    ::std::is_trivially_move_constructible_v<::structs::default_repr::Point>);
static_assert(
    ::std::is_trivially_move_assignable_v<::structs::default_repr::Point>);
inline void ::structs::default_repr::Point::__crubit_field_offset_assertions() {
  using __crubit_assert_type = ::structs::default_repr::Point;
  static_assert(0 == offsetof(__crubit_assert_type, x));
  static_assert(4 == offsetof(__crubit_assert_type, y));
}
namespace __crubit_internal {
extern "C" void __crubit_thunk_create(
    ::std::int32_t, ::std::int32_t, ::structs::default_repr::Point* __ret_ptr);
}
inline ::structs::default_repr::Point create(::std::int32_t x,
                                             ::std::int32_t y) {
  crubit::Slot<::structs::default_repr::Point> __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::__crubit_thunk_create(x, y, __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}

namespace __crubit_internal {
extern "C" ::std::int32_t __crubit_thunk_get_ux(
    ::structs::default_repr::Point*);
}
inline ::std::int32_t get_x(::structs::default_repr::Point p) {
  return __crubit_internal::__crubit_thunk_get_ux(&p);
}

}

namespace structs::display {

static_assert(
    sizeof(::structs::display::DisplayStruct) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::structs::display::DisplayStruct) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    ::std::is_trivially_destructible_v<::structs::display::DisplayStruct>);
static_assert(::std::is_trivially_move_constructible_v<
              ::structs::display::DisplayStruct>);
static_assert(
    ::std::is_trivially_move_assignable_v<::structs::display::DisplayStruct>);
extern "C" void
__crubit_thunk_ToString_uto_ustring_ustructs_ugolden_x0000003a_x0000003adisplay_x0000003a_x0000003aDisplayStruct(
    ::structs::display::DisplayStruct const&,
    ::rs::alloc::string::String* __ret_ptr);
inline void ::structs::display::DisplayStruct::
    __crubit_field_offset_assertions() {
  using __crubit_assert_type = ::structs::display::DisplayStruct;
  static_assert(0 == offsetof(__crubit_assert_type, value));
}
namespace __crubit_internal {
extern "C" void __crubit_thunk_create(
    ::std::int32_t, ::structs::display::DisplayStruct* __ret_ptr);
}
inline ::structs::display::DisplayStruct create(::std::int32_t value) {
  crubit::Slot<::structs::display::DisplayStruct> __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::__crubit_thunk_create(value, __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}

}

namespace structs::interior_mutability {

static_assert(
    sizeof(::structs::interior_mutability::SomeStruct) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::structs::interior_mutability::SomeStruct) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(::std::is_trivially_destructible_v<
              ::structs::interior_mutability::SomeStruct>);
static_assert(::std::is_trivially_move_constructible_v<
              ::structs::interior_mutability::SomeStruct>);
static_assert(::std::is_trivially_move_assignable_v<
              ::structs::interior_mutability::SomeStruct>);
inline void ::structs::interior_mutability::SomeStruct::
    __crubit_field_offset_assertions() {
  using __crubit_assert_type = ::structs::interior_mutability::SomeStruct;
  static_assert(0 == offsetof(__crubit_assert_type, field));
}
}

namespace structs::keyword_named_fields_and_methods {

static_assert(
    sizeof(::structs::keyword_named_fields_and_methods::AField) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::structs::keyword_named_fields_and_methods::AField) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(::std::is_trivially_destructible_v<
              ::structs::keyword_named_fields_and_methods::AField>);
static_assert(::std::is_trivially_move_constructible_v<
              ::structs::keyword_named_fields_and_methods::AField>);
static_assert(::std::is_trivially_move_assignable_v<
              ::structs::keyword_named_fields_and_methods::AField>);
inline ::structs::keyword_named_fields_and_methods::AField::AField(
    ::crubit::UnsafeRelocateTag, AField&& value) {
  ::std::memcpy(this, &value, sizeof(value));
}

namespace __crubit_internal {
extern "C" ::std::int32_t __crubit_thunk_operator(
    ::structs::keyword_named_fields_and_methods::AField const&);
}
inline ::std::int32_t(AField::operator_)() const {
  auto&& self = *this;
  return __crubit_internal::__crubit_thunk_operator(self);
}
inline void ::structs::keyword_named_fields_and_methods::AField::
    __crubit_field_offset_assertions() {
  using __crubit_assert_type =
      ::structs::keyword_named_fields_and_methods::AField;
  static_assert(0 == offsetof(__crubit_assert_type, operator__));
}
}

namespace structs::nested_ptr_type_mutability_qualifiers {

static_assert(
    sizeof(::structs::nested_ptr_type_mutability_qualifiers::SomeStruct) == 16,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::structs::nested_ptr_type_mutability_qualifiers::SomeStruct) == 8,
    "Verify that ADT layout didn't change since this header got generated");
namespace __crubit_internal {
extern "C" void
__crubit_thunk_Default_udefault_ustructs_ugolden_x0000003a_x0000003anested_uptr_utype_umutability_uqualifiers_x0000003a_x0000003aSomeStruct(
    ::structs::nested_ptr_type_mutability_qualifiers::SomeStruct* __ret_ptr);
}
inline ::structs::nested_ptr_type_mutability_qualifiers::SomeStruct::
    SomeStruct() {
  __crubit_internal::
      __crubit_thunk_Default_udefault_ustructs_ugolden_x0000003a_x0000003anested_uptr_utype_umutability_uqualifiers_x0000003a_x0000003aSomeStruct(
          this);
}
static_assert(::std::is_trivially_destructible_v<
              ::structs::nested_ptr_type_mutability_qualifiers::SomeStruct>);
static_assert(::std::is_trivially_move_constructible_v<
              ::structs::nested_ptr_type_mutability_qualifiers::SomeStruct>);
static_assert(::std::is_trivially_move_assignable_v<
              ::structs::nested_ptr_type_mutability_qualifiers::SomeStruct>);
inline ::structs::nested_ptr_type_mutability_qualifiers::SomeStruct::SomeStruct(
    ::crubit::UnsafeRelocateTag, SomeStruct&& value) {
  ::std::memcpy(this, &value, sizeof(value));
}
inline void ::structs::nested_ptr_type_mutability_qualifiers::SomeStruct::
    __crubit_field_offset_assertions() {
  using __crubit_assert_type =
      ::structs::nested_ptr_type_mutability_qualifiers::SomeStruct;
  static_assert(0 == offsetof(__crubit_assert_type, mut_const_ptr));
  static_assert(8 == offsetof(__crubit_assert_type, const_mut_ptr));
}
}

namespace structs::non_cpp_movable {

static_assert(
    sizeof(::structs::non_cpp_movable::Point) == 8,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::structs::non_cpp_movable::Point) == 4,
    "Verify that ADT layout didn't change since this header got generated");
namespace __crubit_internal {
extern "C" void
__crubit_thunk_Drop_udrop_ustructs_ugolden_x0000003a_x0000003anon_ucpp_umovable_x0000003a_x0000003aPoint(
    ::structs::non_cpp_movable::Point&);
}
inline ::structs::non_cpp_movable::Point::~Point() {
  __crubit_internal::
      __crubit_thunk_Drop_udrop_ustructs_ugolden_x0000003a_x0000003anon_ucpp_umovable_x0000003a_x0000003aPoint(
          *this);
}
inline ::structs::non_cpp_movable::Point::Point(::crubit::UnsafeRelocateTag,
                                                Point&& value) {
  ::std::memcpy(this, &value, sizeof(value));
}
inline void ::structs::non_cpp_movable::Point::
    __crubit_field_offset_assertions() {
  using __crubit_assert_type = ::structs::non_cpp_movable::Point;
  static_assert(0 == offsetof(__crubit_assert_type, x));
  static_assert(4 == offsetof(__crubit_assert_type, y));
}
namespace __crubit_internal {
extern "C" void __crubit_thunk_create(
    ::std::int32_t, ::std::int32_t,
    ::structs::non_cpp_movable::Point* __ret_ptr);
}
inline ::rs::Movable<::structs::non_cpp_movable::Point> create(
    ::std::int32_t x, ::std::int32_t y) {
  crubit::Slot<::structs::non_cpp_movable::Point> __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::__crubit_thunk_create(x, y, __return_value_storage);
  return ::rs::Movable<::structs::non_cpp_movable::Point>::TakeFromSlot(
      ::std::move(__return_value_ret_val_holder));
}

namespace __crubit_internal {
extern "C" ::std::int32_t __crubit_thunk_get_ux(
    ::structs::non_cpp_movable::Point const&);
}
inline ::std::int32_t get_x(::structs::non_cpp_movable::Point const& p) {
  return __crubit_internal::__crubit_thunk_get_ux(p);
}

}

namespace structs::repr_c {

static_assert(
    sizeof(::structs::repr_c::Point) == 8,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::structs::repr_c::Point) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(::std::is_trivially_destructible_v<::structs::repr_c::Point>);
static_assert(
    ::std::is_trivially_move_constructible_v<::structs::repr_c::Point>);
static_assert(::std::is_trivially_move_assignable_v<::structs::repr_c::Point>);
inline void ::structs::repr_c::Point::__crubit_field_offset_assertions() {
  using __crubit_assert_type = ::structs::repr_c::Point;
  static_assert(0 == offsetof(__crubit_assert_type, x));
  static_assert(4 == offsetof(__crubit_assert_type, y));
}
namespace __crubit_internal {
extern "C" void __crubit_thunk_create(::std::int32_t, ::std::int32_t,
                                      ::structs::repr_c::Point* __ret_ptr);
}
inline ::structs::repr_c::Point create(::std::int32_t x, ::std::int32_t y) {
  crubit::Slot<::structs::repr_c::Point> __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::__crubit_thunk_create(x, y, __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}

namespace __crubit_internal {
extern "C" ::std::int32_t __crubit_thunk_get_ux(::structs::repr_c::Point*);
}
inline ::std::int32_t get_x(::structs::repr_c::Point p) {
  return __crubit_internal::__crubit_thunk_get_ux(&p);
}

}

namespace structs::requested_alignment_passing_with_no_thunk {

static_assert(
    sizeof(::structs::requested_alignment_passing_with_no_thunk::Aligned16) ==
        16,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::structs::requested_alignment_passing_with_no_thunk::Aligned16) ==
        16,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(::std::is_trivially_destructible_v<
              ::structs::requested_alignment_passing_with_no_thunk::Aligned16>);
static_assert(::std::is_trivially_move_constructible_v<
              ::structs::requested_alignment_passing_with_no_thunk::Aligned16>);
static_assert(::std::is_trivially_move_assignable_v<
              ::structs::requested_alignment_passing_with_no_thunk::Aligned16>);
inline void ::structs::requested_alignment_passing_with_no_thunk::Aligned16::
    __crubit_field_offset_assertions() {
  using __crubit_assert_type =
      ::structs::requested_alignment_passing_with_no_thunk::Aligned16;
  static_assert(0 == offsetof(__crubit_assert_type, __field0));
  static_assert(8 == offsetof(__crubit_assert_type, __field1));
}
static_assert(
    sizeof(::structs::requested_alignment_passing_with_no_thunk::Packed) == 9,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::structs::requested_alignment_passing_with_no_thunk::Packed) == 1,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(::std::is_trivially_destructible_v<
              ::structs::requested_alignment_passing_with_no_thunk::Packed>);
static_assert(::std::is_trivially_move_constructible_v<
              ::structs::requested_alignment_passing_with_no_thunk::Packed>);
static_assert(::std::is_trivially_move_assignable_v<
              ::structs::requested_alignment_passing_with_no_thunk::Packed>);
inline void ::structs::requested_alignment_passing_with_no_thunk::Packed::
    __crubit_field_offset_assertions() {
  using __crubit_assert_type =
      ::structs::requested_alignment_passing_with_no_thunk::Packed;
  static_assert(0 == offsetof(__crubit_assert_type, __field0));
  static_assert(8 == offsetof(__crubit_assert_type, __field1));
}
namespace __crubit_internal {
extern "C" void
__crubit_thunk_requested_ualignment_upassing_uwith_uno_uthunk_u_ualigned16_ucreate(
    double,
    ::structs::requested_alignment_passing_with_no_thunk::Aligned16* __ret_ptr);
}
inline ::structs::requested_alignment_passing_with_no_thunk::Aligned16
aligned16_create(double f) {
  crubit::Slot<::structs::requested_alignment_passing_with_no_thunk::Aligned16>
      __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::
      __crubit_thunk_requested_ualignment_upassing_uwith_uno_uthunk_u_ualigned16_ucreate(
          f, __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}

namespace __crubit_internal {
extern "C" double
__crubit_thunk_requested_ualignment_upassing_uwith_uno_uthunk_u_ualigned16_uinspect(
    ::structs::requested_alignment_passing_with_no_thunk::Aligned16*);
}
inline double aligned16_inspect(
    ::structs::requested_alignment_passing_with_no_thunk::Aligned16 s) {
  return __crubit_internal::
      __crubit_thunk_requested_ualignment_upassing_uwith_uno_uthunk_u_ualigned16_uinspect(
          &s);
}

namespace __crubit_internal {
extern "C" void
__crubit_thunk_requested_ualignment_upassing_uwith_uno_uthunk_u_ualigned16_umultiply(
    ::structs::requested_alignment_passing_with_no_thunk::Aligned16*,
    ::structs::requested_alignment_passing_with_no_thunk::Aligned16*,
    ::structs::requested_alignment_passing_with_no_thunk::Aligned16* __ret_ptr);
}
inline ::structs::requested_alignment_passing_with_no_thunk::Aligned16
aligned16_multiply(
    ::structs::requested_alignment_passing_with_no_thunk::Aligned16 x,
    ::structs::requested_alignment_passing_with_no_thunk::Aligned16 y) {
  crubit::Slot<::structs::requested_alignment_passing_with_no_thunk::Aligned16>
      __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::
      __crubit_thunk_requested_ualignment_upassing_uwith_uno_uthunk_u_ualigned16_umultiply(
          &x, &y, __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}

namespace __crubit_internal {
extern "C" void
__crubit_thunk_requested_ualignment_upassing_uwith_uno_uthunk_u_upacked_uadd(
    ::structs::requested_alignment_passing_with_no_thunk::Packed*,
    ::structs::requested_alignment_passing_with_no_thunk::Packed*,
    ::structs::requested_alignment_passing_with_no_thunk::Packed* __ret_ptr);
}
inline ::structs::requested_alignment_passing_with_no_thunk::Packed packed_add(
    ::structs::requested_alignment_passing_with_no_thunk::Packed x,
    ::structs::requested_alignment_passing_with_no_thunk::Packed y) {
  crubit::Slot<::structs::requested_alignment_passing_with_no_thunk::Packed>
      __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::
      __crubit_thunk_requested_ualignment_upassing_uwith_uno_uthunk_u_upacked_uadd(
          &x, &y, __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}

namespace __crubit_internal {
extern "C" void
__crubit_thunk_requested_ualignment_upassing_uwith_uno_uthunk_u_upacked_ucreate(
    ::std::uint8_t,
    ::structs::requested_alignment_passing_with_no_thunk::Packed* __ret_ptr);
}
inline ::structs::requested_alignment_passing_with_no_thunk::Packed
packed_create(::std::uint8_t v) {
  crubit::Slot<::structs::requested_alignment_passing_with_no_thunk::Packed>
      __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::
      __crubit_thunk_requested_ualignment_upassing_uwith_uno_uthunk_u_upacked_ucreate(
          v, __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}

namespace __crubit_internal {
extern "C" ::std::uint8_t
__crubit_thunk_requested_ualignment_upassing_uwith_uno_uthunk_u_upacked_uinspect(
    ::structs::requested_alignment_passing_with_no_thunk::Packed*);
}
inline ::std::uint8_t packed_inspect(
    ::structs::requested_alignment_passing_with_no_thunk::Packed s) {
  return __crubit_internal::
      __crubit_thunk_requested_ualignment_upassing_uwith_uno_uthunk_u_upacked_uinspect(
          &s);
}

}

namespace structs::struct_by_float_passing_with_no_cc_definition {

static_assert(
    sizeof(::structs::struct_by_float_passing_with_no_cc_definition::
               StructFloat) == 16,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::structs::struct_by_float_passing_with_no_cc_definition::
                StructFloat) == 8,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    ::std::is_trivially_destructible_v<
        ::structs::struct_by_float_passing_with_no_cc_definition::StructFloat>);
static_assert(
    ::std::is_trivially_move_constructible_v<
        ::structs::struct_by_float_passing_with_no_cc_definition::StructFloat>);
static_assert(
    ::std::is_trivially_move_assignable_v<
        ::structs::struct_by_float_passing_with_no_cc_definition::StructFloat>);
inline ::structs::struct_by_float_passing_with_no_cc_definition::StructFloat::
    StructFloat(::crubit::UnsafeRelocateTag, StructFloat&& value) {
  ::std::memcpy(this, &value, sizeof(value));
}
inline void ::structs::struct_by_float_passing_with_no_cc_definition::
    StructFloat::__crubit_field_offset_assertions() {
  using __crubit_assert_type =
      ::structs::struct_by_float_passing_with_no_cc_definition::StructFloat;
  static_assert(0 == offsetof(__crubit_assert_type, __field0));
  static_assert(8 == offsetof(__crubit_assert_type, __field1));
}
namespace __crubit_internal {
extern "C" void __crubit_thunk_no_umangle_ucreate(
    float,
    ::structs::struct_by_float_passing_with_no_cc_definition::StructFloat*
        __ret_ptr);
}
inline ::structs::struct_by_float_passing_with_no_cc_definition::StructFloat
no_mangle_create(float f) {
  crubit::Slot<
      ::structs::struct_by_float_passing_with_no_cc_definition::StructFloat>
      __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::__crubit_thunk_no_umangle_ucreate(f,
                                                       __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}

namespace __crubit_internal {
extern "C" float __crubit_thunk_no_umangle_uinspect(
    ::structs::struct_by_float_passing_with_no_cc_definition::StructFloat*);
}
inline float no_mangle_inspect(
    ::structs::struct_by_float_passing_with_no_cc_definition::StructFloat s) {
  return __crubit_internal::__crubit_thunk_no_umangle_uinspect(&s);
}

namespace __crubit_internal {
extern "C" void __crubit_thunk_no_umangle_umultiply(
    ::structs::struct_by_float_passing_with_no_cc_definition::StructFloat*,
    ::structs::struct_by_float_passing_with_no_cc_definition::StructFloat*,
    ::structs::struct_by_float_passing_with_no_cc_definition::StructFloat*
        __ret_ptr);
}
inline ::structs::struct_by_float_passing_with_no_cc_definition::StructFloat
no_mangle_multiply(
    ::structs::struct_by_float_passing_with_no_cc_definition::StructFloat x,
    ::structs::struct_by_float_passing_with_no_cc_definition::StructFloat y) {
  crubit::Slot<
      ::structs::struct_by_float_passing_with_no_cc_definition::StructFloat>
      __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::__crubit_thunk_no_umangle_umultiply(
      &x, &y, __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}

}

namespace structs::struct_by_float_passing_with_no_thunk {

static_assert(
    sizeof(::structs::struct_by_float_passing_with_no_thunk::StructFloat) == 16,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::structs::struct_by_float_passing_with_no_thunk::StructFloat) == 8,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(::std::is_trivially_destructible_v<
              ::structs::struct_by_float_passing_with_no_thunk::StructFloat>);
static_assert(::std::is_trivially_move_constructible_v<
              ::structs::struct_by_float_passing_with_no_thunk::StructFloat>);
static_assert(::std::is_trivially_move_assignable_v<
              ::structs::struct_by_float_passing_with_no_thunk::StructFloat>);
inline void ::structs::struct_by_float_passing_with_no_thunk::StructFloat::
    __crubit_field_offset_assertions() {
  using __crubit_assert_type =
      ::structs::struct_by_float_passing_with_no_thunk::StructFloat;
  static_assert(0 == offsetof(__crubit_assert_type, __field0));
  static_assert(8 == offsetof(__crubit_assert_type, __field1));
}
namespace __crubit_internal {
extern "C" void
__crubit_thunk_struct_uby_ufloat_upassing_uwith_uno_uthunk_u_uthunkless_ucreate(
    float,
    ::structs::struct_by_float_passing_with_no_thunk::StructFloat* __ret_ptr);
}
inline ::structs::struct_by_float_passing_with_no_thunk::StructFloat
thunkless_create(float f) {
  crubit::Slot<::structs::struct_by_float_passing_with_no_thunk::StructFloat>
      __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::
      __crubit_thunk_struct_uby_ufloat_upassing_uwith_uno_uthunk_u_uthunkless_ucreate(
          f, __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}

namespace __crubit_internal {
extern "C" float
__crubit_thunk_struct_uby_ufloat_upassing_uwith_uno_uthunk_u_uthunkless_uinspect(
    ::structs::struct_by_float_passing_with_no_thunk::StructFloat*);
}
inline float thunkless_inspect(
    ::structs::struct_by_float_passing_with_no_thunk::StructFloat s) {
  return __crubit_internal::
      __crubit_thunk_struct_uby_ufloat_upassing_uwith_uno_uthunk_u_uthunkless_uinspect(
          &s);
}

namespace __crubit_internal {
extern "C" void
__crubit_thunk_struct_uby_ufloat_upassing_uwith_uno_uthunk_u_uthunkless_umultiply(
    ::structs::struct_by_float_passing_with_no_thunk::StructFloat*,
    ::structs::struct_by_float_passing_with_no_thunk::StructFloat*,
    ::structs::struct_by_float_passing_with_no_thunk::StructFloat* __ret_ptr);
}
inline ::structs::struct_by_float_passing_with_no_thunk::StructFloat
thunkless_multiply(
    ::structs::struct_by_float_passing_with_no_thunk::StructFloat x,
    ::structs::struct_by_float_passing_with_no_thunk::StructFloat y) {
  crubit::Slot<::structs::struct_by_float_passing_with_no_thunk::StructFloat>
      __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::
      __crubit_thunk_struct_uby_ufloat_upassing_uwith_uno_uthunk_u_uthunkless_umultiply(
          &x, &y, __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}

}

namespace structs::unsupported_types {

static_assert(
    sizeof(::structs::unsupported_types::SomeStruct) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::structs::unsupported_types::SomeStruct) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(::std::is_trivially_destructible_v<
              ::structs::unsupported_types::SomeStruct>);
static_assert(::std::is_trivially_move_constructible_v<
              ::structs::unsupported_types::SomeStruct>);
static_assert(::std::is_trivially_move_assignable_v<
              ::structs::unsupported_types::SomeStruct>);
namespace __crubit_internal {
extern "C" void __crubit_thunk_create(
    ::rs::char_*, ::structs::unsupported_types::SomeStruct* __ret_ptr);
}
inline ::structs::unsupported_types::SomeStruct(SomeStruct::create)(
    ::rs::char_ x) {
  crubit::Slot<::structs::unsupported_types::SomeStruct>
      __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::__crubit_thunk_create(&x, __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}
inline void ::structs::unsupported_types::SomeStruct::
    __crubit_field_offset_assertions() {
  using __crubit_assert_type = ::structs::unsupported_types::SomeStruct;
  static_assert(0 == offsetof(__crubit_assert_type, unsupported_field));
}
}

namespace structs::zst_fields {

static_assert(
    sizeof(::structs::zst_fields::ZstFields) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::structs::zst_fields::ZstFields) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    ::std::is_trivially_destructible_v<::structs::zst_fields::ZstFields>);
static_assert(
    ::std::is_trivially_move_constructible_v<::structs::zst_fields::ZstFields>);
static_assert(
    ::std::is_trivially_move_assignable_v<::structs::zst_fields::ZstFields>);
inline ::structs::zst_fields::ZstFields::ZstFields(::crubit::UnsafeRelocateTag,
                                                   ZstFields&& value) {
  ::std::memcpy(this, &value, sizeof(value));
}
inline void ::structs::zst_fields::ZstFields::
    __crubit_field_offset_assertions() {
  using __crubit_assert_type = ::structs::zst_fields::ZstFields;
  static_assert(0 == offsetof(__crubit_assert_type, value));
}
namespace __crubit_internal {
extern "C" void __crubit_thunk_create(
    ::std::int32_t, ::structs::zst_fields::ZstFields* __ret_ptr);
}
inline ::structs::zst_fields::ZstFields create(::std::int32_t value) {
  crubit::Slot<::structs::zst_fields::ZstFields> __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::__crubit_thunk_create(value, __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}

namespace __crubit_internal {
extern "C" ::std::int32_t __crubit_thunk_get_uvalue(
    ::structs::zst_fields::ZstFields*);
}
inline ::std::int32_t get_value(::structs::zst_fields::ZstFields x) {
  return __crubit_internal::__crubit_thunk_get_uvalue(&x);
}

}

#ifndef _CRUBIT_BINDINGS_FOR_IMPL__x0000003a_x0000003a_x00000020rs_x00000020_x0000003a_x0000003a_x00000020core_x00000020_x0000003a_x0000003a_x00000020cell_x00000020_x0000003a_x0000003a_x00000020UnsafeCell_x00000020_x0000003c_x00000020_x0000003a_x0000003a_x00000020std_x00000020_x0000003a_x0000003a_x00000020int32_ut_x00000020_x0000003e
#define _CRUBIT_BINDINGS_FOR_IMPL__x0000003a_x0000003a_x00000020rs_x00000020_x0000003a_x0000003a_x00000020core_x00000020_x0000003a_x0000003a_x00000020cell_x00000020_x0000003a_x0000003a_x00000020UnsafeCell_x00000020_x0000003c_x00000020_x0000003a_x0000003a_x00000020std_x00000020_x0000003a_x0000003a_x00000020int32_ut_x00000020_x0000003e

namespace rs::core::cell {

static_assert(
    sizeof(::rs::core::cell::UnsafeCell<::std::int32_t>) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::rs::core::cell::UnsafeCell<::std::int32_t>) == 4,
    "Verify that ADT layout didn't change since this header got generated");
namespace __crubit_internal {
extern "C" void
__crubit_thunk_Default_udefault_ustd_x0000003a_x0000003acell_x0000003a_x0000003aUnsafeCell_x0000003ci32_x0000003e(
    ::rs::core::cell::UnsafeCell<::std::int32_t>* __ret_ptr);
}
inline ::rs::core::cell::UnsafeCell<::std::int32_t>::UnsafeCell() {
  __crubit_internal::
      __crubit_thunk_Default_udefault_ustd_x0000003a_x0000003acell_x0000003a_x0000003aUnsafeCell_x0000003ci32_x0000003e(
          this);
}
static_assert(::std::is_trivially_destructible_v<
              ::rs::core::cell::UnsafeCell<::std::int32_t>>);
static_assert(::std::is_trivially_move_constructible_v<
              ::rs::core::cell::UnsafeCell<::std::int32_t>>);
static_assert(::std::is_trivially_move_assignable_v<
              ::rs::core::cell::UnsafeCell<::std::int32_t>>);
inline ::rs::core::cell::UnsafeCell<::std::int32_t>::UnsafeCell(
    ::crubit::UnsafeRelocateTag, UnsafeCell&& value) {
  ::std::memcpy(this, &value, sizeof(value));
}

namespace __crubit_internal {
extern "C" void __crubit_thunk_new_ui32(
    ::std::int32_t, ::rs::core::cell::UnsafeCell<::std::int32_t>* __ret_ptr);
}
inline ::rs::core::cell::UnsafeCell<::std::int32_t>(
    ::rs::core::cell::UnsafeCell<::std::int32_t>::new_)(::std::int32_t value) {
  crubit::Slot<::rs::core::cell::UnsafeCell<::std::int32_t>>
      __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::__crubit_thunk_new_ui32(value, __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}

namespace __crubit_internal {
extern "C" ::std::int32_t __crubit_thunk_into_uinner_ui32(
    ::rs::core::cell::UnsafeCell<::std::int32_t>*);
}
inline ::std::int32_t(
    ::rs::core::cell::UnsafeCell<::std::int32_t>::into_inner)() && {
  auto&& self = *this;
  return __crubit_internal::__crubit_thunk_into_uinner_ui32(&self);
}

namespace __crubit_internal {
extern "C" ::std::int32_t __crubit_thunk_replace_ui32(
    ::rs::core::cell::UnsafeCell<::std::int32_t> const&, ::std::int32_t);
}
inline ::std::int32_t(::rs::core::cell::UnsafeCell<::std::int32_t>::replace)(
    ::std::int32_t value) const {
  auto&& self = *this;
  return __crubit_internal::__crubit_thunk_replace_ui32(self, value);
}

namespace __crubit_internal {
extern "C" ::rs::core::cell::UnsafeCell<::std::int32_t>& $(__anon1)
    __crubit_thunk_from_umut_ui32(::std::int32_t* $(__anon1) crubit_nonnull);
}
inline ::rs::core::cell::UnsafeCell<::std::int32_t>& $(__anon1)(
    ::rs::core::cell::UnsafeCell<::std::int32_t>::from_mut)(
    ::std::int32_t* $(__anon1) crubit_nonnull value CRUBIT_LIFETIME_BOUND) {
  return __crubit_internal::__crubit_thunk_from_umut_ui32(value);
}

namespace __crubit_internal {
extern "C" ::std::int32_t* crubit_nullable
__crubit_thunk_get_ui32(::rs::core::cell::UnsafeCell<::std::int32_t> const&);
}
inline ::std::int32_t* crubit_nullable(
    ::rs::core::cell::UnsafeCell<::std::int32_t>::get)() const {
  auto&& self = *this;
  return __crubit_internal::__crubit_thunk_get_ui32(self);
}

namespace __crubit_internal {
extern "C" ::std::int32_t& $(__anon1)
    __crubit_thunk_get_umut_ui32(::rs::core::cell::UnsafeCell<::std::int32_t>&);
}
inline ::std::int32_t& $(__anon1)(
    ::rs::core::cell::UnsafeCell<::std::int32_t>::get_mut)() &
    $(__anon1) CRUBIT_LIFETIME_BOUND {
  auto&& self = *this;
  return __crubit_internal::__crubit_thunk_get_umut_ui32(self);
}

namespace __crubit_internal {
extern "C" ::std::int32_t* crubit_nullable __crubit_thunk_raw_uget_ui32(
    ::rs::core::cell::UnsafeCell<::std::int32_t> const* crubit_nullable);
}
inline ::std::int32_t* crubit_nullable(
    ::rs::core::cell::UnsafeCell<::std::int32_t>::raw_get)(
    ::rs::core::cell::UnsafeCell<::std::int32_t> const* crubit_nullable this_) {
  return __crubit_internal::__crubit_thunk_raw_uget_ui32(this_);
}

namespace __crubit_internal {
extern "C" ::std::int32_t const& $(__anon1)
    __crubit_thunk_as_uref_uunchecked_ui32(
        ::rs::core::cell::UnsafeCell<::std::int32_t> const&);
}
inline ::std::int32_t const& $(__anon1)(
    ::rs::core::cell::UnsafeCell<::std::int32_t>::as_ref_unchecked)()
    const& $(__anon1) CRUBIT_LIFETIME_BOUND {
  auto&& self = *this;
  return __crubit_internal::__crubit_thunk_as_uref_uunchecked_ui32(self);
}

namespace __crubit_internal {
extern "C" ::std::int32_t& $(__anon1) __crubit_thunk_as_umut_uunchecked_ui32(
    ::rs::core::cell::UnsafeCell<::std::int32_t> const&);
}
inline ::std::int32_t& $(__anon1)(
    ::rs::core::cell::UnsafeCell<::std::int32_t>::as_mut_unchecked)()
    const& $(__anon1) CRUBIT_LIFETIME_BOUND {
  auto&& self = *this;
  return __crubit_internal::__crubit_thunk_as_umut_uunchecked_ui32(self);
}
namespace __crubit_internal {
extern "C" void
__crubit_thunk_From_ufrom_ustd_x0000003a_x0000003acell_x0000003a_x0000003aUnsafeCell_x0000003ci32_x0000003e_ui32(
    ::std::int32_t, ::rs::core::cell::UnsafeCell<::std::int32_t>* __ret_ptr);
}
inline ::rs::core::cell::UnsafeCell<::std::int32_t>::UnsafeCell(
    ::std::int32_t value) {
  __crubit_internal::
      __crubit_thunk_From_ufrom_ustd_x0000003a_x0000003acell_x0000003a_x0000003aUnsafeCell_x0000003ci32_x0000003e_ui32(
          value, this);
}
inline void ::rs::core::cell::UnsafeCell<
    ::std::int32_t>::__crubit_field_offset_assertions() {
  using __crubit_assert_type = ::rs::core::cell::UnsafeCell<::std::int32_t>;
  static_assert(0 == offsetof(__crubit_assert_type, value));
}
}

#endif

#pragma clang assume_nonnull end

#pragma clang diagnostic pop
#endif  // CC_BINDINGS_FROM_RS_TEST_STRUCTS_STRUCTS_GOLDEN
