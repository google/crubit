// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

// Automatically @generated C++ bindings for the following Rust crate:
// arrays_golden

// clang-format off
#ifndef CC_BINDINGS_FROM_RS_TEST_ARRAYS_ARRAYS_GOLDEN
#define CC_BINDINGS_FROM_RS_TEST_ARRAYS_ARRAYS_GOLDEN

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
#include "support/rs/tuple.h"

#include <array>
#include <cstddef>
#include <cstdint>
#include <cstring>
#include <memory>
#include <tuple>
#include <type_traits>
#include <utility>

#pragma clang assume_nonnull begin

namespace arrays {

struct CRUBIT_INTERNAL_RUST_TYPE(":: arrays_golden :: ArrayStruct")
    [[clang::trivial_abi]] ArrayStruct final {
 public:
  ::std::array<::std::int32_t, 2> array{};

 private:
  static void __crubit_field_offset_assertions();
};

// CRUBIT_ANNOTATE: must_bind=
struct CRUBIT_INTERNAL_RUST_TYPE(
    ":: arrays_golden :: EmptyArrayDropStruct") alignas(4)
    [[clang::trivial_abi]] EmptyArrayDropStruct final {
 public:
  // Type is not a C++ aggregate: Type implements `Drop`

  // `arrays_golden::EmptyArrayDropStruct` doesn't implement the `Default` trait
  EmptyArrayDropStruct() = delete;

  // Drop::drop
  ~EmptyArrayDropStruct();

  // C++ move operations are unavailable for this type. See
  // http://crubit.rs/rust/movable_types for an explanation of Rust types that
  // are C++ movable.
  EmptyArrayDropStruct(EmptyArrayDropStruct&&) = delete;
  ::arrays::EmptyArrayDropStruct& operator=(EmptyArrayDropStruct&&) = delete;
  // `arrays_golden::EmptyArrayDropStruct` doesn't implement the `Clone` trait
  EmptyArrayDropStruct(const EmptyArrayDropStruct&) = delete;
  EmptyArrayDropStruct& operator=(const EmptyArrayDropStruct&) = delete;
  EmptyArrayDropStruct(::crubit::UnsafeRelocateTag,
                       EmptyArrayDropStruct&& value);

  union {
    ::std::uint32_t x;
  };
  union {
    ::std::uint16_t y;
  };

 private:
  // Zero-sized field has been replaced with padding: Zero-sized types (ZSTs)
  // are not supported (b/258259459)
  ::std::array<unsigned char, 2> empty;

 private:
  static void __crubit_field_offset_assertions();
};

// CRUBIT_ANNOTATE: must_bind=
struct CRUBIT_INTERNAL_RUST_TYPE(
    ":: arrays_golden :: EmptyArrayStruct") alignas(4) [[clang::trivial_abi]]
EmptyArrayStruct final {
 public:
  // Type is not a C++ aggregate: Field `empty` has a type unsupported in C++

  // `arrays_golden::EmptyArrayStruct` doesn't implement the `Default` trait
  EmptyArrayStruct() = delete;

  // No custom `Drop` impl and no custom "drop glue" required
  ~EmptyArrayStruct() = default;
  EmptyArrayStruct(EmptyArrayStruct&&) = default;
  EmptyArrayStruct& operator=(EmptyArrayStruct&&) = default;

  // `arrays_golden::EmptyArrayStruct` doesn't implement the `Clone` trait
  EmptyArrayStruct(const EmptyArrayStruct&) = delete;
  EmptyArrayStruct& operator=(const EmptyArrayStruct&) = delete;
  EmptyArrayStruct(::crubit::UnsafeRelocateTag, EmptyArrayStruct&& value);

  union {
    ::std::uint32_t x;
  };
  // Field `empty` omitted: C++ does not support zero-sized types.
 private:
  static void __crubit_field_offset_assertions();
};

struct CRUBIT_INTERNAL_RUST_TYPE(":: arrays_golden :: HasDrop") alignas(4)
    [[clang::trivial_abi]] HasDrop final {
 public:
  // Type is not a C++ aggregate: Type implements `Drop`

  // `arrays_golden::HasDrop` doesn't implement the `Default` trait
  HasDrop() = delete;

  // Drop::drop
  ~HasDrop();

  // C++ move operations are unavailable for this type. See
  // http://crubit.rs/rust/movable_types for an explanation of Rust types that
  // are C++ movable.
  HasDrop(HasDrop&&) = delete;
  ::arrays::HasDrop& operator=(HasDrop&&) = delete;
  // `arrays_golden::HasDrop` doesn't implement the `Clone` trait
  HasDrop(const HasDrop&) = delete;
  HasDrop& operator=(const HasDrop&) = delete;
  HasDrop(::crubit::UnsafeRelocateTag, HasDrop&& value);

  static ::rs::Movable<::arrays::HasDrop> new_(::std::int32_t x);

  union {
    ::std::int32_t x;
  };

 private:
  static void __crubit_field_offset_assertions();
};

struct CRUBIT_INTERNAL_RUST_TYPE(
    ":: arrays_golden :: HasDropAndDefault") alignas(4) [[clang::trivial_abi]]
HasDropAndDefault final {
 public:
  // Type is not a C++ aggregate: Type implements `Drop`

  // Default::default
  HasDropAndDefault();

  // Drop::drop
  ~HasDropAndDefault();

  HasDropAndDefault(HasDropAndDefault&&) noexcept;
  ::arrays::HasDropAndDefault& operator=(HasDropAndDefault&&) noexcept;

  // `arrays_golden::HasDropAndDefault` doesn't implement the `Clone` trait
  HasDropAndDefault(const HasDropAndDefault&) = delete;
  HasDropAndDefault& operator=(const HasDropAndDefault&) = delete;
  HasDropAndDefault(::crubit::UnsafeRelocateTag, HasDropAndDefault&& value);

  union {
    ::std::int32_t x;
  };

 private:
  static void __crubit_field_offset_assertions();
};

struct CRUBIT_INTERNAL_RUST_TYPE(
    ":: arrays_golden :: HasDropArrayStruct") alignas(4) [[clang::trivial_abi]]
HasDropArrayStruct final {
 public:
  // Type is not a C++ aggregate: Field `array` is not default-constructible in
  // C++

  // `arrays_golden::HasDropArrayStruct` doesn't implement the `Default` trait
  HasDropArrayStruct() = delete;

  // Drop::drop
  ~HasDropArrayStruct();

  // C++ move operations are unavailable for this type. See
  // http://crubit.rs/rust/movable_types for an explanation of Rust types that
  // are C++ movable.
  HasDropArrayStruct(HasDropArrayStruct&&) = delete;
  ::arrays::HasDropArrayStruct& operator=(HasDropArrayStruct&&) = delete;
  // `arrays_golden::HasDropArrayStruct` doesn't implement the `Clone` trait
  HasDropArrayStruct(const HasDropArrayStruct&) = delete;
  HasDropArrayStruct& operator=(const HasDropArrayStruct&) = delete;
  HasDropArrayStruct(::crubit::UnsafeRelocateTag, HasDropArrayStruct&& value);

  union {
    ::std::array<::arrays::HasDrop, 2> array;
  };

 private:
  static void __crubit_field_offset_assertions();
};

// CRUBIT_ANNOTATE: must_bind=
::rs::Movable<::arrays::EmptyArrayDropStruct> create_empty_array_drop_struct(
    ::std::uint32_t x, ::std::uint16_t y);

// CRUBIT_ANNOTATE: must_bind=
::std::array<::std::int32_t, 2> function_with_array_id(
    ::std::array<::std::int32_t, 2> array);

// CRUBIT_ANNOTATE: must_bind=
::arrays::ArrayStruct function_with_array_struct_id(
    ::arrays::ArrayStruct array_struct);

// CRUBIT_ANNOTATE: must_bind=
::std::tuple<::std::array<::std::int32_t, 2>, ::std::array<::std::int32_t, 2>>
function_with_array_tuple_id(::std::tuple<::std::array<::std::int32_t, 2>,
                                          ::std::array<::std::int32_t, 2>>
                                 array_tup);

// CRUBIT_ANNOTATE: must_bind=
::std::array<::std::int32_t, 2> const* crubit_nullable
function_with_const_array_ptr_id(
    ::std::array<::std::int32_t, 2> const* crubit_nullable array_ptr);

// CRUBIT_ANNOTATE: must_bind=
::std::array<::std::int32_t, 0> function_with_empty_array(
    ::std::array<::std::int32_t, 0> array);

// CRUBIT_ANNOTATE: must_bind=
::std::array<::arrays::HasDropAndDefault, 2>
function_with_has_drop_and_default_array_id(
    ::std::array<::arrays::HasDropAndDefault, 2> array);

// CRUBIT_ANNOTATE: must_bind=
::rs::Movable<::std::array<::arrays::HasDrop, 2>>
function_with_has_drop_array_id(
    ::rs::Movable<::std::array<::arrays::HasDrop, 2>> array);

// CRUBIT_ANNOTATE: must_bind=
::rs::Movable<::std::array<::arrays::HasDropArrayStruct, 2>>
function_with_has_drop_array_struct_array_id(
    ::rs::Movable<::std::array<::arrays::HasDropArrayStruct, 2>> array);

// CRUBIT_ANNOTATE: must_bind=
::rs::Movable<::std::array<
    ::rs::Tuple<::std::array<::arrays::HasDrop, 2>, ::std::int32_t>, 2>>
function_with_has_drop_array_tuple_array_id(
    ::rs::Movable<::std::array<
        ::rs::Tuple<::std::array<::arrays::HasDrop, 2>, ::std::int32_t>, 2>>
        array);

// CRUBIT_ANNOTATE: must_bind=
::std::tuple<::rs::Movable<::std::array<::arrays::HasDrop, 2>>,
             ::rs::Movable<::std::array<::std::array<::arrays::HasDrop, 2>, 2>>>
function_with_has_drop_array_tuple_id(
    ::std::tuple<
        ::rs::Movable<::std::array<::arrays::HasDrop, 2>>,
        ::rs::Movable<::std::array<::std::array<::arrays::HasDrop, 2>, 2>>>
        tuple);

// CRUBIT_ANNOTATE: must_bind=
::rs::Movable<::std::array<
    ::std::array<::rs::Tuple<::rs::Tuple<::arrays::HasDrop, ::std::int32_t>,
                             ::arrays::HasDrop>,
                 2>,
    2>>
function_with_has_drop_nested_tuple_nested_array_id(
    ::rs::Movable<::std::array<
        ::std::array<::rs::Tuple<::rs::Tuple<::arrays::HasDrop, ::std::int32_t>,
                                 ::arrays::HasDrop>,
                     2>,
        2>>
        array);

// CRUBIT_ANNOTATE: must_bind=
::rs::Movable<::std::array<::arrays::HasDrop, 2>>
function_with_has_drop_ret_only();

// CRUBIT_ANNOTATE: must_bind=
::rs::Movable<::std::array<::rs::Tuple<::arrays::HasDrop, ::std::int32_t>, 2>>
function_with_has_drop_tuple_array_id(
    ::rs::Movable<
        ::std::array<::rs::Tuple<::arrays::HasDrop, ::std::int32_t>, 2>>
        array);

// CRUBIT_ANNOTATE: must_bind=
::std::tuple<::rs::Movable<::std::array<
                 ::rs::Tuple<::arrays::HasDrop, ::std::int32_t>, 2>>,
             ::std::int32_t>
function_with_has_drop_tuple_array_tuple_id(
    ::std::tuple<::rs::Movable<::std::array<
                     ::rs::Tuple<::arrays::HasDrop, ::std::int32_t>, 2>>,
                 ::std::int32_t>
        tuple);

// CRUBIT_ANNOTATE: must_bind=
::std::array<::std::int32_t, 3> const* crubit_nullable
function_with_mut_array_named_size_ptr_id(
    ::std::array<::std::int32_t, 3> const* crubit_nullable array_ptr);

// CRUBIT_ANNOTATE: must_bind=
::std::array<::std::array<::std::int32_t, 2>, 2> function_with_nested_arrays(
    ::std::array<::std::array<::std::int32_t, 2>, 2> array);

// CRUBIT_ANNOTATE: must_bind=
::std::array<::std::array<::arrays::HasDropAndDefault, 2>, 2>
function_with_nested_drop_default_arrays(
    ::std::array<::std::array<::arrays::HasDropAndDefault, 2>, 2> array);

// CRUBIT_ANNOTATE: must_bind=
::rs::Movable<::std::array<::std::array<::arrays::HasDrop, 2>, 2>>
function_with_nested_droponly_arrays(
    ::rs::Movable<::std::array<::std::array<::arrays::HasDrop, 2>, 2>> array);

// CRUBIT_ANNOTATE: must_bind=
::rs::Movable<
    ::std::array<::std::array<::std::array<::arrays::HasDrop, 2>, 2>, 2>>
function_with_nested_nested_droponly_arrays(
    ::rs::Movable<
        ::std::array<::std::array<::std::array<::arrays::HasDrop, 2>, 2>, 2>>
        array);

::std::array<::rs::Tuple<::std::int32_t, ::std::int32_t>, 2>
function_with_tuple_array_id(
    ::std::array<::rs::Tuple<::std::int32_t, ::std::int32_t>, 2> tup_array);

// CRUBIT_ANNOTATE: must_bind=
//  Returns the number of times `HasDropAndDefault::drop` has run on a value
//  whose `x` is not 0 (i.e. not a default value).
::std::uintptr_t has_drop_and_default_nonzero_drop_count();

// CRUBIT_ANNOTATE: must_bind=
//  Returns the number of times `HasDrop::drop` has run.
::std::uintptr_t has_drop_drop_count();

// CRUBIT_ANNOTATE: must_bind=
::rs::Movable<::std::array<::arrays::HasDropArrayStruct, 2>>
make_has_drop_array_struct_array(::std::int32_t first);

// CRUBIT_ANNOTATE: must_bind=
::rs::Movable<::std::array<
    ::rs::Tuple<::std::array<::arrays::HasDrop, 2>, ::std::int32_t>, 2>>
make_has_drop_array_tuple_array(::std::int32_t first);

// CRUBIT_ANNOTATE: must_bind=
::rs::Movable<::std::array<
    ::std::array<::rs::Tuple<::rs::Tuple<::arrays::HasDrop, ::std::int32_t>,
                             ::arrays::HasDrop>,
                 2>,
    2>>
make_has_drop_nested_tuple_nested_array(::std::int32_t first);

// CRUBIT_ANNOTATE: must_bind=
::rs::Movable<::std::array<::rs::Tuple<::arrays::HasDrop, ::std::int32_t>, 2>>
make_has_drop_tuple_array(::std::int32_t first);

}

#ifndef _CRUBIT_BINDINGS_FOR__x0000003a_x0000003a_x00000020rs_x00000020_x0000003a_x0000003a_x00000020Tuple_x00000020_x0000003c_x00000020_x0000003a_x0000003a_x00000020std_x00000020_x0000003a_x0000003a_x00000020array_x00000020_x0000003c_x00000020_x0000003a_x0000003a_x00000020arrays_x00000020_x0000003a_x0000003a_x00000020HasDrop_x00000020_x0000002c_x000000202_x00000020_x0000003e_x00000020_x0000002c_x00000020_x0000003a_x0000003a_x00000020std_x00000020_x0000003a_x0000003a_x00000020int32_ut_x00000020_x0000003e
#define _CRUBIT_BINDINGS_FOR__x0000003a_x0000003a_x00000020rs_x00000020_x0000003a_x0000003a_x00000020Tuple_x00000020_x0000003c_x00000020_x0000003a_x0000003a_x00000020std_x00000020_x0000003a_x0000003a_x00000020array_x00000020_x0000003c_x00000020_x0000003a_x0000003a_x00000020arrays_x00000020_x0000003a_x0000003a_x00000020HasDrop_x00000020_x0000002c_x000000202_x00000020_x0000003e_x00000020_x0000002c_x00000020_x0000003a_x0000003a_x00000020std_x00000020_x0000003a_x0000003a_x00000020int32_ut_x00000020_x0000003e
template <>
struct alignas(4)
    CRUBIT_INTERNAL_RUST_TYPE("([:: arrays_golden :: HasDrop ; 2] , i32 ,)")::
        rs::Tuple<::std::array<::arrays::HasDrop, 2>, ::std::int32_t> {
 public:
  // `([arrays_golden::HasDrop; 2], i32)` doesn't implement the `Default` trait
  Tuple() = delete;

  // `([arrays_golden::HasDrop; 2], i32)` doesn't implement the `Clone` trait
  Tuple(const Tuple&) = delete;
  Tuple& operator=(const Tuple&) = delete;
  // C++ move operations are unavailable for this type. See
  // http://crubit.rs/rust/movable_types for an explanation of Rust types that
  // are C++ movable.
  Tuple(Tuple&&) = delete;
  ::rs::Tuple<::std::array<::arrays::HasDrop, 2>, ::std::int32_t>& operator=(
      Tuple&&) = delete;
  Tuple(::crubit::UnsafeRelocateTag, Tuple&& value);
  Tuple(::std::array<::arrays::HasDrop, 2> __field0,
        ::std::int32_t __field1) = delete;
  Tuple(::std::tuple<::std::array<::arrays::HasDrop, 2>, ::std::int32_t>&&
            tuple) = delete;
  ~Tuple();
  operator ::std::tuple<::std::array<::arrays::HasDrop, 2>,
                        ::std::int32_t>() && = delete;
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
    ::std::array<::arrays::HasDrop, 2> __field0;
  };
  union {
    ::std::int32_t __field1;
  };

 private:
  static void __crubit_field_offset_assertions();
};
#endif

#ifndef _CRUBIT_BINDINGS_FOR__x0000003a_x0000003a_x00000020rs_x00000020_x0000003a_x0000003a_x00000020Tuple_x00000020_x0000003c_x00000020_x0000003a_x0000003a_x00000020arrays_x00000020_x0000003a_x0000003a_x00000020HasDrop_x00000020_x0000002c_x00000020_x0000003a_x0000003a_x00000020std_x00000020_x0000003a_x0000003a_x00000020int32_ut_x00000020_x0000003e
#define _CRUBIT_BINDINGS_FOR__x0000003a_x0000003a_x00000020rs_x00000020_x0000003a_x0000003a_x00000020Tuple_x00000020_x0000003c_x00000020_x0000003a_x0000003a_x00000020arrays_x00000020_x0000003a_x0000003a_x00000020HasDrop_x00000020_x0000002c_x00000020_x0000003a_x0000003a_x00000020std_x00000020_x0000003a_x0000003a_x00000020int32_ut_x00000020_x0000003e
template <>
struct alignas(4) CRUBIT_INTERNAL_RUST_TYPE(
    "(:: arrays_golden :: HasDrop , i32 ,)")::rs::Tuple<::arrays::HasDrop,
                                                        ::std::int32_t> {
 public:
  // `(arrays_golden::HasDrop, i32)` doesn't implement the `Default` trait
  Tuple() = delete;

  // `(arrays_golden::HasDrop, i32)` doesn't implement the `Clone` trait
  Tuple(const Tuple&) = delete;
  Tuple& operator=(const Tuple&) = delete;
  // C++ move operations are unavailable for this type. See
  // http://crubit.rs/rust/movable_types for an explanation of Rust types that
  // are C++ movable.
  Tuple(Tuple&&) = delete;
  ::rs::Tuple<::arrays::HasDrop, ::std::int32_t>& operator=(Tuple&&) = delete;
  Tuple(::crubit::UnsafeRelocateTag, Tuple&& value);
  Tuple(::arrays::HasDrop __field0, ::std::int32_t __field1) = delete;
  Tuple(::std::tuple<::arrays::HasDrop, ::std::int32_t>&& tuple) = delete;
  ~Tuple();
  operator ::std::tuple<::arrays::HasDrop, ::std::int32_t>() && = delete;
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
    ::arrays::HasDrop __field0;
  };
  union {
    ::std::int32_t __field1;
  };

 private:
  static void __crubit_field_offset_assertions();
};
#endif

#ifndef _CRUBIT_BINDINGS_FOR__x0000003a_x0000003a_x00000020rs_x00000020_x0000003a_x0000003a_x00000020Tuple_x00000020_x0000003c_x00000020_x0000003a_x0000003a_x00000020rs_x00000020_x0000003a_x0000003a_x00000020Tuple_x00000020_x0000003c_x00000020_x0000003a_x0000003a_x00000020arrays_x00000020_x0000003a_x0000003a_x00000020HasDrop_x00000020_x0000002c_x00000020_x0000003a_x0000003a_x00000020std_x00000020_x0000003a_x0000003a_x00000020int32_ut_x00000020_x0000003e_x00000020_x0000002c_x00000020_x0000003a_x0000003a_x00000020arrays_x00000020_x0000003a_x0000003a_x00000020HasDrop_x00000020_x0000003e
#define _CRUBIT_BINDINGS_FOR__x0000003a_x0000003a_x00000020rs_x00000020_x0000003a_x0000003a_x00000020Tuple_x00000020_x0000003c_x00000020_x0000003a_x0000003a_x00000020rs_x00000020_x0000003a_x0000003a_x00000020Tuple_x00000020_x0000003c_x00000020_x0000003a_x0000003a_x00000020arrays_x00000020_x0000003a_x0000003a_x00000020HasDrop_x00000020_x0000002c_x00000020_x0000003a_x0000003a_x00000020std_x00000020_x0000003a_x0000003a_x00000020int32_ut_x00000020_x0000003e_x00000020_x0000002c_x00000020_x0000003a_x0000003a_x00000020arrays_x00000020_x0000003a_x0000003a_x00000020HasDrop_x00000020_x0000003e
template <>
struct alignas(4) CRUBIT_INTERNAL_RUST_TYPE(
    "((:: arrays_golden :: HasDrop , i32 ,) , :: arrays_golden :: HasDrop ,)")::
    rs::Tuple<::rs::Tuple<::arrays::HasDrop, ::std::int32_t>,
              ::arrays::HasDrop> {
 public:
  // `((arrays_golden::HasDrop, i32), arrays_golden::HasDrop)` doesn't implement
  // the `Default` trait
  Tuple() = delete;

  // `((arrays_golden::HasDrop, i32), arrays_golden::HasDrop)` doesn't implement
  // the `Clone` trait
  Tuple(const Tuple&) = delete;
  Tuple& operator=(const Tuple&) = delete;
  // C++ move operations are unavailable for this type. See
  // http://crubit.rs/rust/movable_types for an explanation of Rust types that
  // are C++ movable.
  Tuple(Tuple&&) = delete;
  ::rs::Tuple<::rs::Tuple<::arrays::HasDrop, ::std::int32_t>,
              ::arrays::HasDrop>&
  operator=(Tuple&&) = delete;
  Tuple(::crubit::UnsafeRelocateTag, Tuple&& value);
  Tuple(::rs::Tuple<::arrays::HasDrop, ::std::int32_t> __field0,
        ::arrays::HasDrop __field1) = delete;
  Tuple(::std::tuple<::rs::Tuple<::arrays::HasDrop, ::std::int32_t>,
                     ::arrays::HasDrop>&& tuple) = delete;
  ~Tuple();
  operator ::std::tuple<::rs::Tuple<::arrays::HasDrop, ::std::int32_t>,
                        ::arrays::HasDrop>() && = delete;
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
    ::rs::Tuple<::arrays::HasDrop, ::std::int32_t> __field0;
  };
  union {
    ::arrays::HasDrop __field1;
  };

 private:
  static void __crubit_field_offset_assertions();
};
#endif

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

namespace arrays {

static_assert(
    sizeof(::arrays::ArrayStruct) == 8,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::arrays::ArrayStruct) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(::std::is_trivially_destructible_v<::arrays::ArrayStruct>);
static_assert(::std::is_trivially_move_constructible_v<::arrays::ArrayStruct>);
static_assert(::std::is_trivially_move_assignable_v<::arrays::ArrayStruct>);
static_assert(::std::is_trivially_copy_constructible_v<::arrays::ArrayStruct>);
static_assert(::std::is_trivially_copy_assignable_v<::arrays::ArrayStruct>);
inline void ::arrays::ArrayStruct::__crubit_field_offset_assertions() {
  using __crubit_assert_type = ::arrays::ArrayStruct;
  static_assert(0 == offsetof(__crubit_assert_type, array));
}
static_assert(
    sizeof(::arrays::EmptyArrayDropStruct) == 8,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::arrays::EmptyArrayDropStruct) == 4,
    "Verify that ADT layout didn't change since this header got generated");
namespace __crubit_internal {
extern "C" void
__crubit_thunk_Drop_udrop_uarrays_ugolden_x0000003a_x0000003aEmptyArrayDropStruct(
    ::arrays::EmptyArrayDropStruct&);
}
inline ::arrays::EmptyArrayDropStruct::~EmptyArrayDropStruct() {
  __crubit_internal::
      __crubit_thunk_Drop_udrop_uarrays_ugolden_x0000003a_x0000003aEmptyArrayDropStruct(
          *this);
}
inline ::arrays::EmptyArrayDropStruct::EmptyArrayDropStruct(
    ::crubit::UnsafeRelocateTag, EmptyArrayDropStruct&& value) {
  ::std::memcpy(this, &value, sizeof(value));
}
inline void ::arrays::EmptyArrayDropStruct::__crubit_field_offset_assertions() {
  using __crubit_assert_type = ::arrays::EmptyArrayDropStruct;
  static_assert(0 == offsetof(__crubit_assert_type, x));
  static_assert(4 == offsetof(__crubit_assert_type, y));
  static_assert(6 == offsetof(__crubit_assert_type, empty));
}
static_assert(
    sizeof(::arrays::EmptyArrayStruct) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::arrays::EmptyArrayStruct) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(::std::is_trivially_destructible_v<::arrays::EmptyArrayStruct>);
static_assert(
    ::std::is_trivially_move_constructible_v<::arrays::EmptyArrayStruct>);
static_assert(
    ::std::is_trivially_move_assignable_v<::arrays::EmptyArrayStruct>);
inline ::arrays::EmptyArrayStruct::EmptyArrayStruct(::crubit::UnsafeRelocateTag,
                                                    EmptyArrayStruct&& value) {
  ::std::memcpy(this, &value, sizeof(value));
}
inline void ::arrays::EmptyArrayStruct::__crubit_field_offset_assertions() {
  using __crubit_assert_type = ::arrays::EmptyArrayStruct;
  static_assert(0 == offsetof(__crubit_assert_type, x));
}
static_assert(
    sizeof(::arrays::HasDrop) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::arrays::HasDrop) == 4,
    "Verify that ADT layout didn't change since this header got generated");
namespace __crubit_internal {
extern "C" void
__crubit_thunk_Drop_udrop_uarrays_ugolden_x0000003a_x0000003aHasDrop(
    ::arrays::HasDrop&);
}
inline ::arrays::HasDrop::~HasDrop() {
  __crubit_internal::
      __crubit_thunk_Drop_udrop_uarrays_ugolden_x0000003a_x0000003aHasDrop(
          *this);
}
inline ::arrays::HasDrop::HasDrop(::crubit::UnsafeRelocateTag,
                                  HasDrop&& value) {
  ::std::memcpy(this, &value, sizeof(value));
}

namespace __crubit_internal {
extern "C" void __crubit_thunk_new(::std::int32_t,
                                   ::arrays::HasDrop* __ret_ptr);
}
inline ::rs::Movable<::arrays::HasDrop>(HasDrop::new_)(::std::int32_t x) {
  crubit::Slot<::arrays::HasDrop> __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::__crubit_thunk_new(x, __return_value_storage);
  return ::rs::Movable<::arrays::HasDrop>::TakeFromSlot(
      ::std::move(__return_value_ret_val_holder));
}
inline void ::arrays::HasDrop::__crubit_field_offset_assertions() {
  using __crubit_assert_type = ::arrays::HasDrop;
  static_assert(0 == offsetof(__crubit_assert_type, x));
}
static_assert(
    sizeof(::arrays::HasDropAndDefault) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::arrays::HasDropAndDefault) == 4,
    "Verify that ADT layout didn't change since this header got generated");
namespace __crubit_internal {
extern "C" void
__crubit_thunk_Default_udefault_uarrays_ugolden_x0000003a_x0000003aHasDropAndDefault(
    ::arrays::HasDropAndDefault* __ret_ptr);
}
inline ::arrays::HasDropAndDefault::HasDropAndDefault() {
  __crubit_internal::
      __crubit_thunk_Default_udefault_uarrays_ugolden_x0000003a_x0000003aHasDropAndDefault(
          this);
}
namespace __crubit_internal {
extern "C" void
__crubit_thunk_Drop_udrop_uarrays_ugolden_x0000003a_x0000003aHasDropAndDefault(
    ::arrays::HasDropAndDefault&);
}
inline ::arrays::HasDropAndDefault::~HasDropAndDefault() {
  __crubit_internal::
      __crubit_thunk_Drop_udrop_uarrays_ugolden_x0000003a_x0000003aHasDropAndDefault(
          *this);
}
inline ::arrays::HasDropAndDefault::HasDropAndDefault(
    HasDropAndDefault&& other) noexcept
    : HasDropAndDefault() {
  *this = ::std::move(other);
}
inline ::arrays::HasDropAndDefault& ::arrays::HasDropAndDefault::operator=(
    HasDropAndDefault&& other) noexcept {
  crubit::MemSwap(*this, other);
  return *this;
}
inline ::arrays::HasDropAndDefault::HasDropAndDefault(
    ::crubit::UnsafeRelocateTag, HasDropAndDefault&& value) {
  ::std::memcpy(this, &value, sizeof(value));
}
inline void ::arrays::HasDropAndDefault::__crubit_field_offset_assertions() {
  using __crubit_assert_type = ::arrays::HasDropAndDefault;
  static_assert(0 == offsetof(__crubit_assert_type, x));
}
static_assert(
    sizeof(::arrays::HasDropArrayStruct) == 8,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::arrays::HasDropArrayStruct) == 4,
    "Verify that ADT layout didn't change since this header got generated");
namespace __crubit_internal {
extern "C" void
__crubit_thunk_Drop_udrop_uarrays_ugolden_x0000003a_x0000003aHasDropArrayStruct(
    ::arrays::HasDropArrayStruct&);
}
inline ::arrays::HasDropArrayStruct::~HasDropArrayStruct() {
  __crubit_internal::
      __crubit_thunk_Drop_udrop_uarrays_ugolden_x0000003a_x0000003aHasDropArrayStruct(
          *this);
}
inline ::arrays::HasDropArrayStruct::HasDropArrayStruct(
    ::crubit::UnsafeRelocateTag, HasDropArrayStruct&& value) {
  ::std::memcpy(this, &value, sizeof(value));
}
inline void ::arrays::HasDropArrayStruct::__crubit_field_offset_assertions() {
  using __crubit_assert_type = ::arrays::HasDropArrayStruct;
  static_assert(0 == offsetof(__crubit_assert_type, array));
}
namespace __crubit_internal {
extern "C" void __crubit_thunk_create_uempty_uarray_udrop_ustruct(
    ::std::uint32_t, ::std::uint16_t,
    ::arrays::EmptyArrayDropStruct* __ret_ptr);
}
inline ::rs::Movable<::arrays::EmptyArrayDropStruct>
create_empty_array_drop_struct(::std::uint32_t x, ::std::uint16_t y) {
  crubit::Slot<::arrays::EmptyArrayDropStruct> __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::__crubit_thunk_create_uempty_uarray_udrop_ustruct(
      x, y, __return_value_storage);
  return ::rs::Movable<::arrays::EmptyArrayDropStruct>::TakeFromSlot(
      ::std::move(__return_value_ret_val_holder));
}

namespace __crubit_internal {
extern "C" void __crubit_thunk_function_uwith_uarray_uid(void*,
                                                         void* __ret_ptr);
}
inline ::std::array<::std::int32_t, 2> function_with_array_id(
    ::std::array<::std::int32_t, 2> array) {
  crubit::Slot<::std::array<::std::int32_t, 2>> __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::__crubit_thunk_function_uwith_uarray_uid(
      &array, __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}

namespace __crubit_internal {
extern "C" void __crubit_thunk_function_uwith_uarray_ustruct_uid(
    ::arrays::ArrayStruct*, ::arrays::ArrayStruct* __ret_ptr);
}
inline ::arrays::ArrayStruct function_with_array_struct_id(
    ::arrays::ArrayStruct array_struct) {
  crubit::Slot<::arrays::ArrayStruct> __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::__crubit_thunk_function_uwith_uarray_ustruct_uid(
      &array_struct, __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}

namespace __crubit_internal {
extern "C" void __crubit_thunk_function_uwith_uarray_utuple_uid(
    void* crubit_nonnull* crubit_nonnull,
    void* crubit_nonnull* crubit_nonnull __ret_ptr);
}
inline ::std::tuple<::std::array<::std::int32_t, 2>,
                    ::std::array<::std::int32_t, 2>>
function_with_array_tuple_id(::std::tuple<::std::array<::std::int32_t, 2>,
                                          ::std::array<::std::int32_t, 2>>
                                 array_tup) {
  auto&& array_tup_0 = ::std::get<0>(array_tup);
  auto&& array_tup_cabi_0 = &array_tup_0;
  auto&& array_tup_1 = ::std::get<1>(array_tup);
  auto&& array_tup_cabi_1 = &array_tup_1;
  void* array_tup_cabi[] = {&array_tup_cabi_0, &array_tup_cabi_1};
  crubit::Slot<::std::array<::std::int32_t, 2>> __return_value_0_ret_val_holder;
  auto* __return_value_0_storage = __return_value_0_ret_val_holder.Get();
  crubit::Slot<::std::array<::std::int32_t, 2>> __return_value_1_ret_val_holder;
  auto* __return_value_1_storage = __return_value_1_ret_val_holder.Get();
  void* __return_value_storage[] = {__return_value_0_storage,
                                    __return_value_1_storage};
  __crubit_internal::__crubit_thunk_function_uwith_uarray_utuple_uid(
      array_tup_cabi, __return_value_storage);
  return ::std::make_tuple(
      ::std::move(__return_value_0_ret_val_holder).AssumeInitAndTakeValue(),
      ::std::move(__return_value_1_ret_val_holder).AssumeInitAndTakeValue());
}

namespace __crubit_internal {
extern "C" ::std::array<::std::int32_t, 2> const* crubit_nullable
__crubit_thunk_function_uwith_uconst_uarray_uptr_uid(
    ::std::array<::std::int32_t, 2> const* crubit_nullable);
}
inline ::std::array<::std::int32_t, 2> const* crubit_nullable
function_with_const_array_ptr_id(
    ::std::array<::std::int32_t, 2> const* crubit_nullable array_ptr) {
  return __crubit_internal::
      __crubit_thunk_function_uwith_uconst_uarray_uptr_uid(array_ptr);
}

namespace __crubit_internal {
extern "C" void __crubit_thunk_function_uwith_uempty_uarray(void*,
                                                            void* __ret_ptr);
}
inline ::std::array<::std::int32_t, 0> function_with_empty_array(
    ::std::array<::std::int32_t, 0> array) {
  crubit::Slot<::std::array<::std::int32_t, 0>> __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::__crubit_thunk_function_uwith_uempty_uarray(
      &array, __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}

namespace __crubit_internal {
extern "C" void
__crubit_thunk_function_uwith_uhas_udrop_uand_udefault_uarray_uid(
    void*, void* __ret_ptr);
}
inline ::std::array<::arrays::HasDropAndDefault, 2>
function_with_has_drop_and_default_array_id(
    ::std::array<::arrays::HasDropAndDefault, 2> array) {
  crubit::Slot array_slot((::std::move(array)));
  crubit::Slot<::std::array<::arrays::HasDropAndDefault, 2>>
      __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::
      __crubit_thunk_function_uwith_uhas_udrop_uand_udefault_uarray_uid(
          array_slot.Get(), __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}

namespace __crubit_internal {
extern "C" void __crubit_thunk_function_uwith_uhas_udrop_uarray_uid(
    void*, void* __ret_ptr);
}
inline ::rs::Movable<::std::array<::arrays::HasDrop, 2>>
function_with_has_drop_array_id(
    ::rs::Movable<::std::array<::arrays::HasDrop, 2>> array) {
  crubit::Slot<::std::array<::arrays::HasDrop, 2>> array_slot;
  ::std::move(array).MoveToSlot(array_slot);
  crubit::Slot<::std::array<::arrays::HasDrop, 2>>
      __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::__crubit_thunk_function_uwith_uhas_udrop_uarray_uid(
      array_slot.Get(), __return_value_storage);
  return ::rs::Movable<::std::array<::arrays::HasDrop, 2>>::TakeFromSlot(
      ::std::move(__return_value_ret_val_holder));
}

namespace __crubit_internal {
extern "C" void
__crubit_thunk_function_uwith_uhas_udrop_uarray_ustruct_uarray_uid(
    void*, void* __ret_ptr);
}
inline ::rs::Movable<::std::array<::arrays::HasDropArrayStruct, 2>>
function_with_has_drop_array_struct_array_id(
    ::rs::Movable<::std::array<::arrays::HasDropArrayStruct, 2>> array) {
  crubit::Slot<::std::array<::arrays::HasDropArrayStruct, 2>> array_slot;
  ::std::move(array).MoveToSlot(array_slot);
  crubit::Slot<::std::array<::arrays::HasDropArrayStruct, 2>>
      __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::
      __crubit_thunk_function_uwith_uhas_udrop_uarray_ustruct_uarray_uid(
          array_slot.Get(), __return_value_storage);
  return ::rs::Movable<::std::array<::arrays::HasDropArrayStruct, 2>>::
      TakeFromSlot(::std::move(__return_value_ret_val_holder));
}

namespace __crubit_internal {
extern "C" void
__crubit_thunk_function_uwith_uhas_udrop_uarray_utuple_uarray_uid(
    void*, void* __ret_ptr);
}
inline ::rs::Movable<::std::array<
    ::rs::Tuple<::std::array<::arrays::HasDrop, 2>, ::std::int32_t>, 2>>
function_with_has_drop_array_tuple_array_id(
    ::rs::Movable<::std::array<
        ::rs::Tuple<::std::array<::arrays::HasDrop, 2>, ::std::int32_t>, 2>>
        array) {
  crubit::Slot<::std::array<
      ::rs::Tuple<::std::array<::arrays::HasDrop, 2>, ::std::int32_t>, 2>>
      array_slot;
  ::std::move(array).MoveToSlot(array_slot);
  crubit::Slot<::std::array<
      ::rs::Tuple<::std::array<::arrays::HasDrop, 2>, ::std::int32_t>, 2>>
      __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::
      __crubit_thunk_function_uwith_uhas_udrop_uarray_utuple_uarray_uid(
          array_slot.Get(), __return_value_storage);
  return ::rs::Movable<::std::array<
      ::rs::Tuple<::std::array<::arrays::HasDrop, 2>, ::std::int32_t>,
      2>>::TakeFromSlot(::std::move(__return_value_ret_val_holder));
}

namespace __crubit_internal {
extern "C" void __crubit_thunk_function_uwith_uhas_udrop_uarray_utuple_uid(
    void* crubit_nonnull* crubit_nonnull,
    void* crubit_nonnull* crubit_nonnull __ret_ptr);
}
inline ::std::tuple<
    ::rs::Movable<::std::array<::arrays::HasDrop, 2>>,
    ::rs::Movable<::std::array<::std::array<::arrays::HasDrop, 2>, 2>>>
function_with_has_drop_array_tuple_id(
    ::std::tuple<
        ::rs::Movable<::std::array<::arrays::HasDrop, 2>>,
        ::rs::Movable<::std::array<::std::array<::arrays::HasDrop, 2>, 2>>>
        tuple) {
  auto&& tuple_0 = ::std::get<0>(tuple);
  crubit::Slot<::std::array<::arrays::HasDrop, 2>> tuple_0_slot;
  ::std::move(tuple_0).MoveToSlot(tuple_0_slot);
  auto&& tuple_cabi_0 = tuple_0_slot.Get();
  auto&& tuple_1 = ::std::get<1>(tuple);
  crubit::Slot<::std::array<::std::array<::arrays::HasDrop, 2>, 2>>
      tuple_1_slot;
  ::std::move(tuple_1).MoveToSlot(tuple_1_slot);
  auto&& tuple_cabi_1 = tuple_1_slot.Get();
  void* tuple_cabi[] = {&tuple_cabi_0, &tuple_cabi_1};
  crubit::Slot<::std::array<::arrays::HasDrop, 2>>
      __return_value_0_ret_val_holder;
  auto* __return_value_0_storage = __return_value_0_ret_val_holder.Get();
  crubit::Slot<::std::array<::std::array<::arrays::HasDrop, 2>, 2>>
      __return_value_1_ret_val_holder;
  auto* __return_value_1_storage = __return_value_1_ret_val_holder.Get();
  void* __return_value_storage[] = {__return_value_0_storage,
                                    __return_value_1_storage};
  __crubit_internal::__crubit_thunk_function_uwith_uhas_udrop_uarray_utuple_uid(
      tuple_cabi, __return_value_storage);
  return ::std::make_tuple(
      ::rs::Movable<::std::array<::arrays::HasDrop, 2>>::TakeFromSlot(
          ::std::move(__return_value_0_ret_val_holder)),
      ::rs::Movable<::std::array<::std::array<::arrays::HasDrop, 2>, 2>>::
          TakeFromSlot(::std::move(__return_value_1_ret_val_holder)));
}

namespace __crubit_internal {
extern "C" void
__crubit_thunk_function_uwith_uhas_udrop_unested_utuple_unested_uarray_uid(
    void*, void* __ret_ptr);
}
inline ::rs::Movable<::std::array<
    ::std::array<::rs::Tuple<::rs::Tuple<::arrays::HasDrop, ::std::int32_t>,
                             ::arrays::HasDrop>,
                 2>,
    2>>
function_with_has_drop_nested_tuple_nested_array_id(
    ::rs::Movable<::std::array<
        ::std::array<::rs::Tuple<::rs::Tuple<::arrays::HasDrop, ::std::int32_t>,
                                 ::arrays::HasDrop>,
                     2>,
        2>>
        array) {
  crubit::Slot<::std::array<
      ::std::array<::rs::Tuple<::rs::Tuple<::arrays::HasDrop, ::std::int32_t>,
                               ::arrays::HasDrop>,
                   2>,
      2>>
      array_slot;
  ::std::move(array).MoveToSlot(array_slot);
  crubit::Slot<::std::array<
      ::std::array<::rs::Tuple<::rs::Tuple<::arrays::HasDrop, ::std::int32_t>,
                               ::arrays::HasDrop>,
                   2>,
      2>>
      __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::
      __crubit_thunk_function_uwith_uhas_udrop_unested_utuple_unested_uarray_uid(
          array_slot.Get(), __return_value_storage);
  return ::rs::Movable<::std::array<
      ::std::array<::rs::Tuple<::rs::Tuple<::arrays::HasDrop, ::std::int32_t>,
                               ::arrays::HasDrop>,
                   2>,
      2>>::TakeFromSlot(::std::move(__return_value_ret_val_holder));
}

namespace __crubit_internal {
extern "C" void __crubit_thunk_function_uwith_uhas_udrop_uret_uonly(
    void* __ret_ptr);
}
inline ::rs::Movable<::std::array<::arrays::HasDrop, 2>>
function_with_has_drop_ret_only() {
  crubit::Slot<::std::array<::arrays::HasDrop, 2>>
      __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::__crubit_thunk_function_uwith_uhas_udrop_uret_uonly(
      __return_value_storage);
  return ::rs::Movable<::std::array<::arrays::HasDrop, 2>>::TakeFromSlot(
      ::std::move(__return_value_ret_val_holder));
}

namespace __crubit_internal {
extern "C" void __crubit_thunk_function_uwith_uhas_udrop_utuple_uarray_uid(
    void*, void* __ret_ptr);
}
inline ::rs::Movable<
    ::std::array<::rs::Tuple<::arrays::HasDrop, ::std::int32_t>, 2>>
function_with_has_drop_tuple_array_id(
    ::rs::Movable<
        ::std::array<::rs::Tuple<::arrays::HasDrop, ::std::int32_t>, 2>>
        array) {
  crubit::Slot<::std::array<::rs::Tuple<::arrays::HasDrop, ::std::int32_t>, 2>>
      array_slot;
  ::std::move(array).MoveToSlot(array_slot);
  crubit::Slot<::std::array<::rs::Tuple<::arrays::HasDrop, ::std::int32_t>, 2>>
      __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::__crubit_thunk_function_uwith_uhas_udrop_utuple_uarray_uid(
      array_slot.Get(), __return_value_storage);
  return ::rs::Movable<
      ::std::array<::rs::Tuple<::arrays::HasDrop, ::std::int32_t>, 2>>::
      TakeFromSlot(::std::move(__return_value_ret_val_holder));
}

namespace __crubit_internal {
extern "C" void
__crubit_thunk_function_uwith_uhas_udrop_utuple_uarray_utuple_uid(
    void* crubit_nonnull* crubit_nonnull,
    void* crubit_nonnull* crubit_nonnull __ret_ptr);
}
inline ::std::tuple<::rs::Movable<::std::array<
                        ::rs::Tuple<::arrays::HasDrop, ::std::int32_t>, 2>>,
                    ::std::int32_t>
function_with_has_drop_tuple_array_tuple_id(
    ::std::tuple<::rs::Movable<::std::array<
                     ::rs::Tuple<::arrays::HasDrop, ::std::int32_t>, 2>>,
                 ::std::int32_t>
        tuple) {
  auto&& tuple_0 = ::std::get<0>(tuple);
  crubit::Slot<::std::array<::rs::Tuple<::arrays::HasDrop, ::std::int32_t>, 2>>
      tuple_0_slot;
  ::std::move(tuple_0).MoveToSlot(tuple_0_slot);
  auto&& tuple_cabi_0 = tuple_0_slot.Get();
  auto&& tuple_1 = ::std::get<1>(tuple);
  auto&& tuple_cabi_1 = tuple_1;
  void* tuple_cabi[] = {&tuple_cabi_0, &tuple_cabi_1};
  crubit::Slot<::std::array<::rs::Tuple<::arrays::HasDrop, ::std::int32_t>, 2>>
      __return_value_0_ret_val_holder;
  auto* __return_value_0_storage = __return_value_0_ret_val_holder.Get();
  ::std::int32_t __return_value_1_ret_val_holder;
  ::std::int32_t* __return_value_1_storage = &__return_value_1_ret_val_holder;
  void* __return_value_storage[] = {__return_value_0_storage,
                                    __return_value_1_storage};
  __crubit_internal::
      __crubit_thunk_function_uwith_uhas_udrop_utuple_uarray_utuple_uid(
          tuple_cabi, __return_value_storage);
  return ::std::make_tuple(
      ::rs::Movable<
          ::std::array<::rs::Tuple<::arrays::HasDrop, ::std::int32_t>, 2>>::
          TakeFromSlot(::std::move(__return_value_0_ret_val_holder)),
      *__return_value_1_storage);
}

namespace __crubit_internal {
extern "C" ::std::array<::std::int32_t, 3> const* crubit_nullable
__crubit_thunk_function_uwith_umut_uarray_unamed_usize_uptr_uid(
    ::std::array<::std::int32_t, 3> const* crubit_nullable);
}
inline ::std::array<::std::int32_t, 3> const* crubit_nullable
function_with_mut_array_named_size_ptr_id(
    ::std::array<::std::int32_t, 3> const* crubit_nullable array_ptr) {
  return __crubit_internal::
      __crubit_thunk_function_uwith_umut_uarray_unamed_usize_uptr_uid(
          array_ptr);
}

namespace __crubit_internal {
extern "C" void __crubit_thunk_function_uwith_unested_uarrays(void*,
                                                              void* __ret_ptr);
}
inline ::std::array<::std::array<::std::int32_t, 2>, 2>
function_with_nested_arrays(
    ::std::array<::std::array<::std::int32_t, 2>, 2> array) {
  crubit::Slot<::std::array<::std::array<::std::int32_t, 2>, 2>>
      __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::__crubit_thunk_function_uwith_unested_uarrays(
      &array, __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}

namespace __crubit_internal {
extern "C" void __crubit_thunk_function_uwith_unested_udrop_udefault_uarrays(
    void*, void* __ret_ptr);
}
inline ::std::array<::std::array<::arrays::HasDropAndDefault, 2>, 2>
function_with_nested_drop_default_arrays(
    ::std::array<::std::array<::arrays::HasDropAndDefault, 2>, 2> array) {
  crubit::Slot array_slot((::std::move(array)));
  crubit::Slot<::std::array<::std::array<::arrays::HasDropAndDefault, 2>, 2>>
      __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::
      __crubit_thunk_function_uwith_unested_udrop_udefault_uarrays(
          array_slot.Get(), __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}

namespace __crubit_internal {
extern "C" void __crubit_thunk_function_uwith_unested_udroponly_uarrays(
    void*, void* __ret_ptr);
}
inline ::rs::Movable<::std::array<::std::array<::arrays::HasDrop, 2>, 2>>
function_with_nested_droponly_arrays(
    ::rs::Movable<::std::array<::std::array<::arrays::HasDrop, 2>, 2>> array) {
  crubit::Slot<::std::array<::std::array<::arrays::HasDrop, 2>, 2>> array_slot;
  ::std::move(array).MoveToSlot(array_slot);
  crubit::Slot<::std::array<::std::array<::arrays::HasDrop, 2>, 2>>
      __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::__crubit_thunk_function_uwith_unested_udroponly_uarrays(
      array_slot.Get(), __return_value_storage);
  return ::rs::Movable<::std::array<::std::array<::arrays::HasDrop, 2>, 2>>::
      TakeFromSlot(::std::move(__return_value_ret_val_holder));
}

namespace __crubit_internal {
extern "C" void __crubit_thunk_function_uwith_unested_unested_udroponly_uarrays(
    void*, void* __ret_ptr);
}
inline ::rs::Movable<
    ::std::array<::std::array<::std::array<::arrays::HasDrop, 2>, 2>, 2>>
function_with_nested_nested_droponly_arrays(
    ::rs::Movable<
        ::std::array<::std::array<::std::array<::arrays::HasDrop, 2>, 2>, 2>>
        array) {
  crubit::Slot<
      ::std::array<::std::array<::std::array<::arrays::HasDrop, 2>, 2>, 2>>
      array_slot;
  ::std::move(array).MoveToSlot(array_slot);
  crubit::Slot<
      ::std::array<::std::array<::std::array<::arrays::HasDrop, 2>, 2>, 2>>
      __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::
      __crubit_thunk_function_uwith_unested_unested_udroponly_uarrays(
          array_slot.Get(), __return_value_storage);
  return ::rs::Movable<
      ::std::array<::std::array<::std::array<::arrays::HasDrop, 2>, 2>, 2>>::
      TakeFromSlot(::std::move(__return_value_ret_val_holder));
}

namespace __crubit_internal {
extern "C" void __crubit_thunk_function_uwith_utuple_uarray_uid(
    void*, void* __ret_ptr);
}
inline ::std::array<::rs::Tuple<::std::int32_t, ::std::int32_t>, 2>
function_with_tuple_array_id(
    ::std::array<::rs::Tuple<::std::int32_t, ::std::int32_t>, 2> tup_array) {
  crubit::Slot<::std::array<::rs::Tuple<::std::int32_t, ::std::int32_t>, 2>>
      __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::__crubit_thunk_function_uwith_utuple_uarray_uid(
      &tup_array, __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}

namespace __crubit_internal {
extern "C" ::std::uintptr_t
__crubit_thunk_has_udrop_uand_udefault_unonzero_udrop_ucount();
}
inline ::std::uintptr_t has_drop_and_default_nonzero_drop_count() {
  return __crubit_internal::
      __crubit_thunk_has_udrop_uand_udefault_unonzero_udrop_ucount();
}

namespace __crubit_internal {
extern "C" ::std::uintptr_t __crubit_thunk_has_udrop_udrop_ucount();
}
inline ::std::uintptr_t has_drop_drop_count() {
  return __crubit_internal::__crubit_thunk_has_udrop_udrop_ucount();
}

namespace __crubit_internal {
extern "C" void __crubit_thunk_make_uhas_udrop_uarray_ustruct_uarray(
    ::std::int32_t, void* __ret_ptr);
}
inline ::rs::Movable<::std::array<::arrays::HasDropArrayStruct, 2>>
make_has_drop_array_struct_array(::std::int32_t first) {
  crubit::Slot<::std::array<::arrays::HasDropArrayStruct, 2>>
      __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::__crubit_thunk_make_uhas_udrop_uarray_ustruct_uarray(
      first, __return_value_storage);
  return ::rs::Movable<::std::array<::arrays::HasDropArrayStruct, 2>>::
      TakeFromSlot(::std::move(__return_value_ret_val_holder));
}

namespace __crubit_internal {
extern "C" void __crubit_thunk_make_uhas_udrop_uarray_utuple_uarray(
    ::std::int32_t, void* __ret_ptr);
}
inline ::rs::Movable<::std::array<
    ::rs::Tuple<::std::array<::arrays::HasDrop, 2>, ::std::int32_t>, 2>>
make_has_drop_array_tuple_array(::std::int32_t first) {
  crubit::Slot<::std::array<
      ::rs::Tuple<::std::array<::arrays::HasDrop, 2>, ::std::int32_t>, 2>>
      __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::__crubit_thunk_make_uhas_udrop_uarray_utuple_uarray(
      first, __return_value_storage);
  return ::rs::Movable<::std::array<
      ::rs::Tuple<::std::array<::arrays::HasDrop, 2>, ::std::int32_t>,
      2>>::TakeFromSlot(::std::move(__return_value_ret_val_holder));
}

namespace __crubit_internal {
extern "C" void __crubit_thunk_make_uhas_udrop_unested_utuple_unested_uarray(
    ::std::int32_t, void* __ret_ptr);
}
inline ::rs::Movable<::std::array<
    ::std::array<::rs::Tuple<::rs::Tuple<::arrays::HasDrop, ::std::int32_t>,
                             ::arrays::HasDrop>,
                 2>,
    2>>
make_has_drop_nested_tuple_nested_array(::std::int32_t first) {
  crubit::Slot<::std::array<
      ::std::array<::rs::Tuple<::rs::Tuple<::arrays::HasDrop, ::std::int32_t>,
                               ::arrays::HasDrop>,
                   2>,
      2>>
      __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::
      __crubit_thunk_make_uhas_udrop_unested_utuple_unested_uarray(
          first, __return_value_storage);
  return ::rs::Movable<::std::array<
      ::std::array<::rs::Tuple<::rs::Tuple<::arrays::HasDrop, ::std::int32_t>,
                               ::arrays::HasDrop>,
                   2>,
      2>>::TakeFromSlot(::std::move(__return_value_ret_val_holder));
}

namespace __crubit_internal {
extern "C" void __crubit_thunk_make_uhas_udrop_utuple_uarray(::std::int32_t,
                                                             void* __ret_ptr);
}
inline ::rs::Movable<
    ::std::array<::rs::Tuple<::arrays::HasDrop, ::std::int32_t>, 2>>
make_has_drop_tuple_array(::std::int32_t first) {
  crubit::Slot<::std::array<::rs::Tuple<::arrays::HasDrop, ::std::int32_t>, 2>>
      __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::__crubit_thunk_make_uhas_udrop_utuple_uarray(
      first, __return_value_storage);
  return ::rs::Movable<
      ::std::array<::rs::Tuple<::arrays::HasDrop, ::std::int32_t>, 2>>::
      TakeFromSlot(::std::move(__return_value_ret_val_holder));
}

}

#ifndef _CRUBIT_BINDINGS_FOR_IMPL__x0000003a_x0000003a_x00000020rs_x00000020_x0000003a_x0000003a_x00000020Tuple_x00000020_x0000003c_x00000020_x0000003a_x0000003a_x00000020rs_x00000020_x0000003a_x0000003a_x00000020Tuple_x00000020_x0000003c_x00000020_x0000003a_x0000003a_x00000020arrays_x00000020_x0000003a_x0000003a_x00000020HasDrop_x00000020_x0000002c_x00000020_x0000003a_x0000003a_x00000020std_x00000020_x0000003a_x0000003a_x00000020int32_ut_x00000020_x0000003e_x00000020_x0000002c_x00000020_x0000003a_x0000003a_x00000020arrays_x00000020_x0000003a_x0000003a_x00000020HasDrop_x00000020_x0000003e
#define _CRUBIT_BINDINGS_FOR_IMPL__x0000003a_x0000003a_x00000020rs_x00000020_x0000003a_x0000003a_x00000020Tuple_x00000020_x0000003c_x00000020_x0000003a_x0000003a_x00000020rs_x00000020_x0000003a_x0000003a_x00000020Tuple_x00000020_x0000003c_x00000020_x0000003a_x0000003a_x00000020arrays_x00000020_x0000003a_x0000003a_x00000020HasDrop_x00000020_x0000002c_x00000020_x0000003a_x0000003a_x00000020std_x00000020_x0000003a_x0000003a_x00000020int32_ut_x00000020_x0000003e_x00000020_x0000002c_x00000020_x0000003a_x0000003a_x00000020arrays_x00000020_x0000003a_x0000003a_x00000020HasDrop_x00000020_x0000003e
inline ::rs::Tuple<::rs::Tuple<::arrays::HasDrop, ::std::int32_t>,
                   ::arrays::HasDrop>::Tuple(::crubit::UnsafeRelocateTag,
                                             Tuple&& value) {
  ::std::memcpy(this, &value, sizeof(value));
}

inline ::rs::Tuple<::rs::Tuple<::arrays::HasDrop, ::std::int32_t>,
                   ::arrays::HasDrop>::~Tuple() {
  ::std::destroy_at(&this->__field0);
  ::std::destroy_at(&this->__field1);
}
inline void ::rs::Tuple<::rs::Tuple<::arrays::HasDrop, ::std::int32_t>,
                        ::arrays::HasDrop>::__crubit_field_offset_assertions() {
  using __crubit_assert_type =
      ::rs::Tuple<::rs::Tuple<::arrays::HasDrop, ::std::int32_t>,
                  ::arrays::HasDrop>;
  static_assert(0 == offsetof(__crubit_assert_type, __field0));
  static_assert(8 == offsetof(__crubit_assert_type, __field1));
}
#endif

#ifndef _CRUBIT_BINDINGS_FOR_IMPL__x0000003a_x0000003a_x00000020rs_x00000020_x0000003a_x0000003a_x00000020Tuple_x00000020_x0000003c_x00000020_x0000003a_x0000003a_x00000020std_x00000020_x0000003a_x0000003a_x00000020array_x00000020_x0000003c_x00000020_x0000003a_x0000003a_x00000020arrays_x00000020_x0000003a_x0000003a_x00000020HasDrop_x00000020_x0000002c_x000000202_x00000020_x0000003e_x00000020_x0000002c_x00000020_x0000003a_x0000003a_x00000020std_x00000020_x0000003a_x0000003a_x00000020int32_ut_x00000020_x0000003e
#define _CRUBIT_BINDINGS_FOR_IMPL__x0000003a_x0000003a_x00000020rs_x00000020_x0000003a_x0000003a_x00000020Tuple_x00000020_x0000003c_x00000020_x0000003a_x0000003a_x00000020std_x00000020_x0000003a_x0000003a_x00000020array_x00000020_x0000003c_x00000020_x0000003a_x0000003a_x00000020arrays_x00000020_x0000003a_x0000003a_x00000020HasDrop_x00000020_x0000002c_x000000202_x00000020_x0000003e_x00000020_x0000002c_x00000020_x0000003a_x0000003a_x00000020std_x00000020_x0000003a_x0000003a_x00000020int32_ut_x00000020_x0000003e
inline ::rs::Tuple<::std::array<::arrays::HasDrop, 2>, ::std::int32_t>::Tuple(
    ::crubit::UnsafeRelocateTag, Tuple&& value) {
  ::std::memcpy(this, &value, sizeof(value));
}

inline ::rs::Tuple<::std::array<::arrays::HasDrop, 2>,
                   ::std::int32_t>::~Tuple() {
  ::std::destroy_at(&this->__field0);
}
inline void ::rs::Tuple<::std::array<::arrays::HasDrop, 2>,
                        ::std::int32_t>::__crubit_field_offset_assertions() {
  using __crubit_assert_type =
      ::rs::Tuple<::std::array<::arrays::HasDrop, 2>, ::std::int32_t>;
  static_assert(0 == offsetof(__crubit_assert_type, __field0));
  static_assert(8 == offsetof(__crubit_assert_type, __field1));
}
#endif

#ifndef _CRUBIT_BINDINGS_FOR_IMPL__x0000003a_x0000003a_x00000020rs_x00000020_x0000003a_x0000003a_x00000020Tuple_x00000020_x0000003c_x00000020_x0000003a_x0000003a_x00000020arrays_x00000020_x0000003a_x0000003a_x00000020HasDrop_x00000020_x0000002c_x00000020_x0000003a_x0000003a_x00000020std_x00000020_x0000003a_x0000003a_x00000020int32_ut_x00000020_x0000003e
#define _CRUBIT_BINDINGS_FOR_IMPL__x0000003a_x0000003a_x00000020rs_x00000020_x0000003a_x0000003a_x00000020Tuple_x00000020_x0000003c_x00000020_x0000003a_x0000003a_x00000020arrays_x00000020_x0000003a_x0000003a_x00000020HasDrop_x00000020_x0000002c_x00000020_x0000003a_x0000003a_x00000020std_x00000020_x0000003a_x0000003a_x00000020int32_ut_x00000020_x0000003e
inline ::rs::Tuple<::arrays::HasDrop, ::std::int32_t>::Tuple(
    ::crubit::UnsafeRelocateTag, Tuple&& value) {
  ::std::memcpy(this, &value, sizeof(value));
}

inline ::rs::Tuple<::arrays::HasDrop, ::std::int32_t>::~Tuple() {
  ::std::destroy_at(&this->__field0);
}
inline void ::rs::Tuple<::arrays::HasDrop,
                        ::std::int32_t>::__crubit_field_offset_assertions() {
  using __crubit_assert_type = ::rs::Tuple<::arrays::HasDrop, ::std::int32_t>;
  static_assert(0 == offsetof(__crubit_assert_type, __field0));
  static_assert(4 == offsetof(__crubit_assert_type, __field1));
}
#endif

#ifndef _CRUBIT_BINDINGS_FOR_IMPL__x0000003a_x0000003a_x00000020rs_x00000020_x0000003a_x0000003a_x00000020Tuple_x00000020_x0000003c_x00000020_x0000003a_x0000003a_x00000020std_x00000020_x0000003a_x0000003a_x00000020int32_ut_x00000020_x0000002c_x00000020_x0000003a_x0000003a_x00000020std_x00000020_x0000003a_x0000003a_x00000020int32_ut_x00000020_x0000003e
#define _CRUBIT_BINDINGS_FOR_IMPL__x0000003a_x0000003a_x00000020rs_x00000020_x0000003a_x0000003a_x00000020Tuple_x00000020_x0000003c_x00000020_x0000003a_x0000003a_x00000020std_x00000020_x0000003a_x0000003a_x00000020int32_ut_x00000020_x0000002c_x00000020_x0000003a_x0000003a_x00000020std_x00000020_x0000003a_x0000003a_x00000020int32_ut_x00000020_x0000003e
namespace __crubit_internal {
extern "C" void
__crubit_thunk_Default_udefault_u_x00000028i32_x0000002c_x00000020i32_x00000029(
    ::rs::Tuple<::std::int32_t, ::std::int32_t>* __ret_ptr);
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
#endif  // CC_BINDINGS_FROM_RS_TEST_ARRAYS_ARRAYS_GOLDEN
