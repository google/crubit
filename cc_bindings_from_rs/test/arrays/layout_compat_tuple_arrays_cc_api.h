// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

// Automatically @generated C++ bindings for the following Rust crate:
// layout_compat_tuple_arrays_golden

// clang-format off
#ifndef CC_BINDINGS_FROM_RS_TEST_ARRAYS_LAYOUT_COMPAT_TUPLE_ARRAYS_GOLDEN
#define CC_BINDINGS_FROM_RS_TEST_ARRAYS_LAYOUT_COMPAT_TUPLE_ARRAYS_GOLDEN

#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Wreturn-type-c-linkage"
#pragma clang diagnostic ignored "-Wunused-private-field"
#pragma clang diagnostic ignored "-Wdeprecated-declarations"
#pragma clang diagnostic ignored "-Wignored-attributes"
#pragma clang diagnostic ignored "-Wshadow"
#include "support/annotations_internal.h"
#include "support/internal/slot.h"
#include "support/movable.h"
#include "support/rs/tuple.h"

#include <array>
#include <cstddef>
#include <cstdint>
#include <cstring>
#include <memory>
#include <tuple>
#include <utility>

#pragma clang assume_nonnull begin

namespace layout_compat_tuple_arrays {

//  A type that implements `Drop` but not `Default`, so it is not C++-movable.
struct CRUBIT_INTERNAL_RUST_TYPE(
    ":: layout_compat_tuple_arrays_golden :: HasDrop") alignas(4)
    [[clang::trivial_abi]] HasDrop final {
 public:
  // Type is not a C++ aggregate: Type implements `Drop`

  // `layout_compat_tuple_arrays_golden::HasDrop` doesn't implement the
  // `Default` trait
  HasDrop() = delete;

  // Drop::drop
  ~HasDrop();

  // C++ move operations are unavailable for this type. See
  // http://crubit.rs/rust/movable_types for an explanation of Rust types that
  // are C++ movable.
  HasDrop(HasDrop&&) = delete;
  ::layout_compat_tuple_arrays::HasDrop& operator=(HasDrop&&) = delete;
  // `layout_compat_tuple_arrays_golden::HasDrop` doesn't implement the `Clone`
  // trait
  HasDrop(const HasDrop&) = delete;
  HasDrop& operator=(const HasDrop&) = delete;
  HasDrop(::crubit::UnsafeRelocateTag, HasDrop&& value);

  static ::layout_compat_tuple_arrays::HasDrop new_(::std::int32_t x);

  union {
    ::std::int32_t x;
  };

 private:
  static void __crubit_field_offset_assertions();
};

// CRUBIT_ANNOTATE: must_bind=
::std::array<::rs::Tuple<::layout_compat_tuple_arrays::HasDrop, ::std::int32_t>,
             2>
array_of_tuples_id(
    ::rs::Movable<::std::array<
        ::rs::Tuple<::layout_compat_tuple_arrays::HasDrop, ::std::int32_t>, 2>>
        array);

// CRUBIT_ANNOTATE: must_bind=
//  Returns the number of times `HasDrop::drop` has run.
::std::uintptr_t has_drop_drop_count();

// CRUBIT_ANNOTATE: must_bind=
::std::array<::rs::Tuple<::layout_compat_tuple_arrays::HasDrop, ::std::int32_t>,
             2>
make_array_of_tuples(::std::int32_t first);

// CRUBIT_ANNOTATE: must_bind=
::rs::Tuple<::rs::Tuple<::layout_compat_tuple_arrays::HasDrop,
                        ::std::array<::layout_compat_tuple_arrays::HasDrop, 2>>,
            ::std::int32_t>
make_nested_tuple(::std::int32_t first);

// CRUBIT_ANNOTATE: must_bind=
::rs::Tuple<::layout_compat_tuple_arrays::HasDrop, ::std::int32_t> make_tuple(
    ::std::int32_t x);

// CRUBIT_ANNOTATE: must_bind=
::rs::Tuple<
    ::std::array<::layout_compat_tuple_arrays::HasDrop, 2>,
    ::std::array<::std::array<::layout_compat_tuple_arrays::HasDrop, 2>, 2>>
make_tuple_of_arrays(::std::int32_t first);

// CRUBIT_ANNOTATE: must_bind=
::rs::Tuple<::rs::Tuple<::layout_compat_tuple_arrays::HasDrop,
                        ::std::array<::layout_compat_tuple_arrays::HasDrop, 2>>,
            ::std::int32_t>
nested_tuple_id(
    ::rs::Movable<::rs::Tuple<
        ::rs::Tuple<::layout_compat_tuple_arrays::HasDrop,
                    ::std::array<::layout_compat_tuple_arrays::HasDrop, 2>>,
        ::std::int32_t>>
        tuple);

// CRUBIT_ANNOTATE: must_bind=
::rs::Tuple<::layout_compat_tuple_arrays::HasDrop, ::std::int32_t> tuple_id(
    ::rs::Movable<
        ::rs::Tuple<::layout_compat_tuple_arrays::HasDrop, ::std::int32_t>>
        tuple);

// CRUBIT_ANNOTATE: must_bind=
::rs::Tuple<
    ::std::array<::layout_compat_tuple_arrays::HasDrop, 2>,
    ::std::array<::std::array<::layout_compat_tuple_arrays::HasDrop, 2>, 2>>
tuple_of_arrays_id(
    ::rs::Movable<::rs::Tuple<
        ::std::array<::layout_compat_tuple_arrays::HasDrop, 2>,
        ::std::array<::std::array<::layout_compat_tuple_arrays::HasDrop, 2>,
                     2>>>
        tuple);

}

#ifndef _CRUBIT_BINDINGS_FOR__x0000003a_x0000003a_x00000020rs_x00000020_x0000003a_x0000003a_x00000020Tuple_x00000020_x0000003c_x00000020_x0000003a_x0000003a_x00000020std_x00000020_x0000003a_x0000003a_x00000020array_x00000020_x0000003c_x00000020_x0000003a_x0000003a_x00000020layout_ucompat_utuple_uarrays_x00000020_x0000003a_x0000003a_x00000020HasDrop_x00000020_x0000002c_x000000202_x00000020_x0000003e_x00000020_x0000002c_x00000020_x0000003a_x0000003a_x00000020std_x00000020_x0000003a_x0000003a_x00000020array_x00000020_x0000003c_x00000020_x0000003a_x0000003a_x00000020std_x00000020_x0000003a_x0000003a_x00000020array_x00000020_x0000003c_x00000020_x0000003a_x0000003a_x00000020layout_ucompat_utuple_uarrays_x00000020_x0000003a_x0000003a_x00000020HasDrop_x00000020_x0000002c_x000000202_x00000020_x0000003e_x00000020_x0000002c_x000000202_x00000020_x0000003e_x00000020_x0000003e
#define _CRUBIT_BINDINGS_FOR__x0000003a_x0000003a_x00000020rs_x00000020_x0000003a_x0000003a_x00000020Tuple_x00000020_x0000003c_x00000020_x0000003a_x0000003a_x00000020std_x00000020_x0000003a_x0000003a_x00000020array_x00000020_x0000003c_x00000020_x0000003a_x0000003a_x00000020layout_ucompat_utuple_uarrays_x00000020_x0000003a_x0000003a_x00000020HasDrop_x00000020_x0000002c_x000000202_x00000020_x0000003e_x00000020_x0000002c_x00000020_x0000003a_x0000003a_x00000020std_x00000020_x0000003a_x0000003a_x00000020array_x00000020_x0000003c_x00000020_x0000003a_x0000003a_x00000020std_x00000020_x0000003a_x0000003a_x00000020array_x00000020_x0000003c_x00000020_x0000003a_x0000003a_x00000020layout_ucompat_utuple_uarrays_x00000020_x0000003a_x0000003a_x00000020HasDrop_x00000020_x0000002c_x000000202_x00000020_x0000003e_x00000020_x0000002c_x000000202_x00000020_x0000003e_x00000020_x0000003e
template <>
struct alignas(4) CRUBIT_INTERNAL_RUST_TYPE(
    "([:: layout_compat_tuple_arrays_golden :: HasDrop ; 2] , [[:: "
    "layout_compat_tuple_arrays_golden :: HasDrop ; 2] ; 2] ,)")::rs::
    Tuple<::std::array<::layout_compat_tuple_arrays::HasDrop, 2>,
          ::std::array<::std::array<::layout_compat_tuple_arrays::HasDrop, 2>,
                       2>> {
 public:
  // `([layout_compat_tuple_arrays_golden::HasDrop; 2],
  // [[layout_compat_tuple_arrays_golden::HasDrop; 2]; 2])` doesn't implement
  // the `Default` trait
  Tuple() = delete;

  // `([layout_compat_tuple_arrays_golden::HasDrop; 2],
  // [[layout_compat_tuple_arrays_golden::HasDrop; 2]; 2])` doesn't implement
  // the `Clone` trait
  Tuple(const Tuple&) = delete;
  Tuple& operator=(const Tuple&) = delete;
  // C++ move operations are unavailable for this type. See
  // http://crubit.rs/rust/movable_types for an explanation of Rust types that
  // are C++ movable.
  Tuple(Tuple&&) = delete;
  ::rs::Tuple<
      ::std::array<::layout_compat_tuple_arrays::HasDrop, 2>,
      ::std::array<::std::array<::layout_compat_tuple_arrays::HasDrop, 2>, 2>>&
  operator=(Tuple&&) = delete;
  Tuple(::crubit::UnsafeRelocateTag, Tuple&& value);
  Tuple(::std::array<::layout_compat_tuple_arrays::HasDrop, 2> __field0,
        ::std::array<::std::array<::layout_compat_tuple_arrays::HasDrop, 2>, 2>
            __field1) = delete;
  Tuple(::std::tuple<
        ::std::array<::layout_compat_tuple_arrays::HasDrop, 2>,
        ::std::array<::std::array<::layout_compat_tuple_arrays::HasDrop, 2>,
                     2>>&& tuple) = delete;
  ~Tuple();
  operator ::std::tuple<
      ::std::array<::layout_compat_tuple_arrays::HasDrop, 2>,
      ::std::array<::std::array<::layout_compat_tuple_arrays::HasDrop, 2>,
                   2>>() && = delete;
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
    ::std::array<::layout_compat_tuple_arrays::HasDrop, 2> __field0;
  };
  union {
    ::std::array<::std::array<::layout_compat_tuple_arrays::HasDrop, 2>, 2>
        __field1;
  };

 private:
  static void __crubit_field_offset_assertions();
};
#endif

#ifndef _CRUBIT_BINDINGS_FOR__x0000003a_x0000003a_x00000020rs_x00000020_x0000003a_x0000003a_x00000020Tuple_x00000020_x0000003c_x00000020_x0000003a_x0000003a_x00000020layout_ucompat_utuple_uarrays_x00000020_x0000003a_x0000003a_x00000020HasDrop_x00000020_x0000002c_x00000020_x0000003a_x0000003a_x00000020std_x00000020_x0000003a_x0000003a_x00000020array_x00000020_x0000003c_x00000020_x0000003a_x0000003a_x00000020layout_ucompat_utuple_uarrays_x00000020_x0000003a_x0000003a_x00000020HasDrop_x00000020_x0000002c_x000000202_x00000020_x0000003e_x00000020_x0000003e
#define _CRUBIT_BINDINGS_FOR__x0000003a_x0000003a_x00000020rs_x00000020_x0000003a_x0000003a_x00000020Tuple_x00000020_x0000003c_x00000020_x0000003a_x0000003a_x00000020layout_ucompat_utuple_uarrays_x00000020_x0000003a_x0000003a_x00000020HasDrop_x00000020_x0000002c_x00000020_x0000003a_x0000003a_x00000020std_x00000020_x0000003a_x0000003a_x00000020array_x00000020_x0000003c_x00000020_x0000003a_x0000003a_x00000020layout_ucompat_utuple_uarrays_x00000020_x0000003a_x0000003a_x00000020HasDrop_x00000020_x0000002c_x000000202_x00000020_x0000003e_x00000020_x0000003e
template <>
struct alignas(4) CRUBIT_INTERNAL_RUST_TYPE(
    "(:: layout_compat_tuple_arrays_golden :: HasDrop , [:: "
    "layout_compat_tuple_arrays_golden :: HasDrop ; 2] ,)")::rs::
    Tuple<::layout_compat_tuple_arrays::HasDrop,
          ::std::array<::layout_compat_tuple_arrays::HasDrop, 2>> {
 public:
  // `(layout_compat_tuple_arrays_golden::HasDrop,
  // [layout_compat_tuple_arrays_golden::HasDrop; 2])` doesn't implement the
  // `Default` trait
  Tuple() = delete;

  // `(layout_compat_tuple_arrays_golden::HasDrop,
  // [layout_compat_tuple_arrays_golden::HasDrop; 2])` doesn't implement the
  // `Clone` trait
  Tuple(const Tuple&) = delete;
  Tuple& operator=(const Tuple&) = delete;
  // C++ move operations are unavailable for this type. See
  // http://crubit.rs/rust/movable_types for an explanation of Rust types that
  // are C++ movable.
  Tuple(Tuple&&) = delete;
  ::rs::Tuple<::layout_compat_tuple_arrays::HasDrop,
              ::std::array<::layout_compat_tuple_arrays::HasDrop, 2>>&
  operator=(Tuple&&) = delete;
  Tuple(::crubit::UnsafeRelocateTag, Tuple&& value);
  Tuple(::layout_compat_tuple_arrays::HasDrop __field0,
        ::std::array<::layout_compat_tuple_arrays::HasDrop, 2> __field1) =
      delete;
  Tuple(::std::tuple<::layout_compat_tuple_arrays::HasDrop,
                     ::std::array<::layout_compat_tuple_arrays::HasDrop, 2>>&&
            tuple) = delete;
  ~Tuple();
  operator ::std::tuple<
      ::layout_compat_tuple_arrays::HasDrop,
      ::std::array<::layout_compat_tuple_arrays::HasDrop, 2>>() && = delete;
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
    ::layout_compat_tuple_arrays::HasDrop __field0;
  };
  union {
    ::std::array<::layout_compat_tuple_arrays::HasDrop, 2> __field1;
  };

 private:
  static void __crubit_field_offset_assertions();
};
#endif

#ifndef _CRUBIT_BINDINGS_FOR__x0000003a_x0000003a_x00000020rs_x00000020_x0000003a_x0000003a_x00000020Tuple_x00000020_x0000003c_x00000020_x0000003a_x0000003a_x00000020rs_x00000020_x0000003a_x0000003a_x00000020Tuple_x00000020_x0000003c_x00000020_x0000003a_x0000003a_x00000020layout_ucompat_utuple_uarrays_x00000020_x0000003a_x0000003a_x00000020HasDrop_x00000020_x0000002c_x00000020_x0000003a_x0000003a_x00000020std_x00000020_x0000003a_x0000003a_x00000020array_x00000020_x0000003c_x00000020_x0000003a_x0000003a_x00000020layout_ucompat_utuple_uarrays_x00000020_x0000003a_x0000003a_x00000020HasDrop_x00000020_x0000002c_x000000202_x00000020_x0000003e_x00000020_x0000003e_x00000020_x0000002c_x00000020_x0000003a_x0000003a_x00000020std_x00000020_x0000003a_x0000003a_x00000020int32_ut_x00000020_x0000003e
#define _CRUBIT_BINDINGS_FOR__x0000003a_x0000003a_x00000020rs_x00000020_x0000003a_x0000003a_x00000020Tuple_x00000020_x0000003c_x00000020_x0000003a_x0000003a_x00000020rs_x00000020_x0000003a_x0000003a_x00000020Tuple_x00000020_x0000003c_x00000020_x0000003a_x0000003a_x00000020layout_ucompat_utuple_uarrays_x00000020_x0000003a_x0000003a_x00000020HasDrop_x00000020_x0000002c_x00000020_x0000003a_x0000003a_x00000020std_x00000020_x0000003a_x0000003a_x00000020array_x00000020_x0000003c_x00000020_x0000003a_x0000003a_x00000020layout_ucompat_utuple_uarrays_x00000020_x0000003a_x0000003a_x00000020HasDrop_x00000020_x0000002c_x000000202_x00000020_x0000003e_x00000020_x0000003e_x00000020_x0000002c_x00000020_x0000003a_x0000003a_x00000020std_x00000020_x0000003a_x0000003a_x00000020int32_ut_x00000020_x0000003e
template <>
struct alignas(4) CRUBIT_INTERNAL_RUST_TYPE(
    "((:: layout_compat_tuple_arrays_golden :: HasDrop , [:: "
    "layout_compat_tuple_arrays_golden :: HasDrop ; 2] ,) , i32 ,)")::rs::
    Tuple<::rs::Tuple<::layout_compat_tuple_arrays::HasDrop,
                      ::std::array<::layout_compat_tuple_arrays::HasDrop, 2>>,
          ::std::int32_t> {
 public:
  // `((layout_compat_tuple_arrays_golden::HasDrop,
  // [layout_compat_tuple_arrays_golden::HasDrop; 2]), i32)` doesn't implement
  // the `Default` trait
  Tuple() = delete;

  // `((layout_compat_tuple_arrays_golden::HasDrop,
  // [layout_compat_tuple_arrays_golden::HasDrop; 2]), i32)` doesn't implement
  // the `Clone` trait
  Tuple(const Tuple&) = delete;
  Tuple& operator=(const Tuple&) = delete;
  // C++ move operations are unavailable for this type. See
  // http://crubit.rs/rust/movable_types for an explanation of Rust types that
  // are C++ movable.
  Tuple(Tuple&&) = delete;
  ::rs::Tuple<
      ::rs::Tuple<::layout_compat_tuple_arrays::HasDrop,
                  ::std::array<::layout_compat_tuple_arrays::HasDrop, 2>>,
      ::std::int32_t>&
  operator=(Tuple&&) = delete;
  Tuple(::crubit::UnsafeRelocateTag, Tuple&& value);
  Tuple(::rs::Tuple<::layout_compat_tuple_arrays::HasDrop,
                    ::std::array<::layout_compat_tuple_arrays::HasDrop, 2>>
            __field0,
        ::std::int32_t __field1) = delete;
  Tuple(::std::tuple<
        ::rs::Tuple<::layout_compat_tuple_arrays::HasDrop,
                    ::std::array<::layout_compat_tuple_arrays::HasDrop, 2>>,
        ::std::int32_t>&& tuple) = delete;
  ~Tuple();
  operator ::std::tuple<
      ::rs::Tuple<::layout_compat_tuple_arrays::HasDrop,
                  ::std::array<::layout_compat_tuple_arrays::HasDrop, 2>>,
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
    ::rs::Tuple<::layout_compat_tuple_arrays::HasDrop,
                ::std::array<::layout_compat_tuple_arrays::HasDrop, 2>>
        __field0;
  };
  union {
    ::std::int32_t __field1;
  };

 private:
  static void __crubit_field_offset_assertions();
};
#endif

#ifndef _CRUBIT_BINDINGS_FOR__x0000003a_x0000003a_x00000020rs_x00000020_x0000003a_x0000003a_x00000020Tuple_x00000020_x0000003c_x00000020_x0000003a_x0000003a_x00000020layout_ucompat_utuple_uarrays_x00000020_x0000003a_x0000003a_x00000020HasDrop_x00000020_x0000002c_x00000020_x0000003a_x0000003a_x00000020std_x00000020_x0000003a_x0000003a_x00000020int32_ut_x00000020_x0000003e
#define _CRUBIT_BINDINGS_FOR__x0000003a_x0000003a_x00000020rs_x00000020_x0000003a_x0000003a_x00000020Tuple_x00000020_x0000003c_x00000020_x0000003a_x0000003a_x00000020layout_ucompat_utuple_uarrays_x00000020_x0000003a_x0000003a_x00000020HasDrop_x00000020_x0000002c_x00000020_x0000003a_x0000003a_x00000020std_x00000020_x0000003a_x0000003a_x00000020int32_ut_x00000020_x0000003e
template <>
struct alignas(4) CRUBIT_INTERNAL_RUST_TYPE(
    "(:: layout_compat_tuple_arrays_golden :: HasDrop , i32 ,)")::rs::
    Tuple<::layout_compat_tuple_arrays::HasDrop, ::std::int32_t> {
 public:
  // `(layout_compat_tuple_arrays_golden::HasDrop, i32)` doesn't implement the
  // `Default` trait
  Tuple() = delete;

  // `(layout_compat_tuple_arrays_golden::HasDrop, i32)` doesn't implement the
  // `Clone` trait
  Tuple(const Tuple&) = delete;
  Tuple& operator=(const Tuple&) = delete;
  // C++ move operations are unavailable for this type. See
  // http://crubit.rs/rust/movable_types for an explanation of Rust types that
  // are C++ movable.
  Tuple(Tuple&&) = delete;
  ::rs::Tuple<::layout_compat_tuple_arrays::HasDrop, ::std::int32_t>& operator=(
      Tuple&&) = delete;
  Tuple(::crubit::UnsafeRelocateTag, Tuple&& value);
  Tuple(::layout_compat_tuple_arrays::HasDrop __field0,
        ::std::int32_t __field1) = delete;
  Tuple(::std::tuple<::layout_compat_tuple_arrays::HasDrop, ::std::int32_t>&&
            tuple) = delete;
  ~Tuple();
  operator ::std::tuple<::layout_compat_tuple_arrays::HasDrop,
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
    ::layout_compat_tuple_arrays::HasDrop __field0;
  };
  union {
    ::std::int32_t __field1;
  };

 private:
  static void __crubit_field_offset_assertions();
};
#endif

namespace layout_compat_tuple_arrays {

static_assert(
    sizeof(::layout_compat_tuple_arrays::HasDrop) == 4,
    "Verify that ADT layout didn't change since this header got generated");
static_assert(
    alignof(::layout_compat_tuple_arrays::HasDrop) == 4,
    "Verify that ADT layout didn't change since this header got generated");
namespace __crubit_internal {
extern "C" void
__crubit_thunk_Drop_udrop_ulayout_ucompat_utuple_uarrays_ugolden_x0000003a_x0000003aHasDrop(
    ::layout_compat_tuple_arrays::HasDrop&);
}
inline ::layout_compat_tuple_arrays::HasDrop::~HasDrop() {
  __crubit_internal::
      __crubit_thunk_Drop_udrop_ulayout_ucompat_utuple_uarrays_ugolden_x0000003a_x0000003aHasDrop(
          *this);
}
inline ::layout_compat_tuple_arrays::HasDrop::HasDrop(
    ::crubit::UnsafeRelocateTag, HasDrop&& value) {
  ::std::memcpy(this, &value, sizeof(value));
}

namespace __crubit_internal {
extern "C" void __crubit_thunk_new(
    ::std::int32_t, ::layout_compat_tuple_arrays::HasDrop* __ret_ptr);
}
inline ::layout_compat_tuple_arrays::HasDrop(HasDrop::new_)(::std::int32_t x) {
  crubit::Slot<::layout_compat_tuple_arrays::HasDrop>
      __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::__crubit_thunk_new(x, __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}
inline void ::layout_compat_tuple_arrays::HasDrop::
    __crubit_field_offset_assertions() {
  using __crubit_assert_type = ::layout_compat_tuple_arrays::HasDrop;
  static_assert(0 == offsetof(__crubit_assert_type, x));
}
namespace __crubit_internal {
extern "C" void __crubit_thunk_array_uof_utuples_uid(void*, void* __ret_ptr);
}
inline ::std::array<
    ::rs::Tuple<::layout_compat_tuple_arrays::HasDrop, ::std::int32_t>, 2>
array_of_tuples_id(
    ::rs::Movable<::std::array<
        ::rs::Tuple<::layout_compat_tuple_arrays::HasDrop, ::std::int32_t>, 2>>
        array) {
  crubit::Slot<::std::array<
      ::rs::Tuple<::layout_compat_tuple_arrays::HasDrop, ::std::int32_t>, 2>>
      array_slot;
  ::std::move(array).MoveToSlot(array_slot);
  crubit::Slot<::std::array<
      ::rs::Tuple<::layout_compat_tuple_arrays::HasDrop, ::std::int32_t>, 2>>
      __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::__crubit_thunk_array_uof_utuples_uid(
      array_slot.Get(), __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}

namespace __crubit_internal {
extern "C" ::std::uintptr_t __crubit_thunk_has_udrop_udrop_ucount();
}
inline ::std::uintptr_t has_drop_drop_count() {
  return __crubit_internal::__crubit_thunk_has_udrop_udrop_ucount();
}

namespace __crubit_internal {
extern "C" void __crubit_thunk_make_uarray_uof_utuples(::std::int32_t,
                                                       void* __ret_ptr);
}
inline ::std::array<
    ::rs::Tuple<::layout_compat_tuple_arrays::HasDrop, ::std::int32_t>, 2>
make_array_of_tuples(::std::int32_t first) {
  crubit::Slot<::std::array<
      ::rs::Tuple<::layout_compat_tuple_arrays::HasDrop, ::std::int32_t>, 2>>
      __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::__crubit_thunk_make_uarray_uof_utuples(
      first, __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}

namespace __crubit_internal {
extern "C" void __crubit_thunk_make_unested_utuple(
    ::std::int32_t,
    ::rs::Tuple<
        ::rs::Tuple<::layout_compat_tuple_arrays::HasDrop,
                    ::std::array<::layout_compat_tuple_arrays::HasDrop, 2>>,
        ::std::int32_t>* __ret_ptr);
}
inline ::rs::Tuple<
    ::rs::Tuple<::layout_compat_tuple_arrays::HasDrop,
                ::std::array<::layout_compat_tuple_arrays::HasDrop, 2>>,
    ::std::int32_t>
make_nested_tuple(::std::int32_t first) {
  crubit::Slot<::rs::Tuple<
      ::rs::Tuple<::layout_compat_tuple_arrays::HasDrop,
                  ::std::array<::layout_compat_tuple_arrays::HasDrop, 2>>,
      ::std::int32_t>>
      __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::__crubit_thunk_make_unested_utuple(first,
                                                        __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}

namespace __crubit_internal {
extern "C" void __crubit_thunk_make_utuple(
    ::std::int32_t,
    ::rs::Tuple<::layout_compat_tuple_arrays::HasDrop, ::std::int32_t>*
        __ret_ptr);
}
inline ::rs::Tuple<::layout_compat_tuple_arrays::HasDrop, ::std::int32_t>
make_tuple(::std::int32_t x) {
  crubit::Slot<
      ::rs::Tuple<::layout_compat_tuple_arrays::HasDrop, ::std::int32_t>>
      __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::__crubit_thunk_make_utuple(x, __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}

namespace __crubit_internal {
extern "C" void __crubit_thunk_make_utuple_uof_uarrays(
    ::std::int32_t,
    ::rs::Tuple<::std::array<::layout_compat_tuple_arrays::HasDrop, 2>,
                ::std::array<
                    ::std::array<::layout_compat_tuple_arrays::HasDrop, 2>, 2>>*
        __ret_ptr);
}
inline ::rs::Tuple<
    ::std::array<::layout_compat_tuple_arrays::HasDrop, 2>,
    ::std::array<::std::array<::layout_compat_tuple_arrays::HasDrop, 2>, 2>>
make_tuple_of_arrays(::std::int32_t first) {
  crubit::Slot<::rs::Tuple<
      ::std::array<::layout_compat_tuple_arrays::HasDrop, 2>,
      ::std::array<::std::array<::layout_compat_tuple_arrays::HasDrop, 2>, 2>>>
      __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::__crubit_thunk_make_utuple_uof_uarrays(
      first, __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}

namespace __crubit_internal {
extern "C" void __crubit_thunk_nested_utuple_uid(
    ::rs::Tuple<
        ::rs::Tuple<::layout_compat_tuple_arrays::HasDrop,
                    ::std::array<::layout_compat_tuple_arrays::HasDrop, 2>>,
        ::std::int32_t>*,
    ::rs::Tuple<
        ::rs::Tuple<::layout_compat_tuple_arrays::HasDrop,
                    ::std::array<::layout_compat_tuple_arrays::HasDrop, 2>>,
        ::std::int32_t>* __ret_ptr);
}
inline ::rs::Tuple<
    ::rs::Tuple<::layout_compat_tuple_arrays::HasDrop,
                ::std::array<::layout_compat_tuple_arrays::HasDrop, 2>>,
    ::std::int32_t>
nested_tuple_id(
    ::rs::Movable<::rs::Tuple<
        ::rs::Tuple<::layout_compat_tuple_arrays::HasDrop,
                    ::std::array<::layout_compat_tuple_arrays::HasDrop, 2>>,
        ::std::int32_t>>
        tuple) {
  crubit::Slot<::rs::Tuple<
      ::rs::Tuple<::layout_compat_tuple_arrays::HasDrop,
                  ::std::array<::layout_compat_tuple_arrays::HasDrop, 2>>,
      ::std::int32_t>>
      tuple_slot;
  ::std::move(tuple).MoveToSlot(tuple_slot);
  crubit::Slot<::rs::Tuple<
      ::rs::Tuple<::layout_compat_tuple_arrays::HasDrop,
                  ::std::array<::layout_compat_tuple_arrays::HasDrop, 2>>,
      ::std::int32_t>>
      __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::__crubit_thunk_nested_utuple_uid(tuple_slot.Get(),
                                                      __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}

namespace __crubit_internal {
extern "C" void __crubit_thunk_tuple_uid(
    ::rs::Tuple<::layout_compat_tuple_arrays::HasDrop, ::std::int32_t>*,
    ::rs::Tuple<::layout_compat_tuple_arrays::HasDrop, ::std::int32_t>*
        __ret_ptr);
}
inline ::rs::Tuple<::layout_compat_tuple_arrays::HasDrop, ::std::int32_t>
tuple_id(::rs::Movable<
         ::rs::Tuple<::layout_compat_tuple_arrays::HasDrop, ::std::int32_t>>
             tuple) {
  crubit::Slot<
      ::rs::Tuple<::layout_compat_tuple_arrays::HasDrop, ::std::int32_t>>
      tuple_slot;
  ::std::move(tuple).MoveToSlot(tuple_slot);
  crubit::Slot<
      ::rs::Tuple<::layout_compat_tuple_arrays::HasDrop, ::std::int32_t>>
      __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::__crubit_thunk_tuple_uid(tuple_slot.Get(),
                                              __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}

namespace __crubit_internal {
extern "C" void __crubit_thunk_tuple_uof_uarrays_uid(
    ::rs::Tuple<
        ::std::array<::layout_compat_tuple_arrays::HasDrop, 2>,
        ::std::array<::std::array<::layout_compat_tuple_arrays::HasDrop, 2>,
                     2>>*,
    ::rs::Tuple<::std::array<::layout_compat_tuple_arrays::HasDrop, 2>,
                ::std::array<
                    ::std::array<::layout_compat_tuple_arrays::HasDrop, 2>, 2>>*
        __ret_ptr);
}
inline ::rs::Tuple<
    ::std::array<::layout_compat_tuple_arrays::HasDrop, 2>,
    ::std::array<::std::array<::layout_compat_tuple_arrays::HasDrop, 2>, 2>>
tuple_of_arrays_id(
    ::rs::Movable<::rs::Tuple<
        ::std::array<::layout_compat_tuple_arrays::HasDrop, 2>,
        ::std::array<::std::array<::layout_compat_tuple_arrays::HasDrop, 2>,
                     2>>>
        tuple) {
  crubit::Slot<::rs::Tuple<
      ::std::array<::layout_compat_tuple_arrays::HasDrop, 2>,
      ::std::array<::std::array<::layout_compat_tuple_arrays::HasDrop, 2>, 2>>>
      tuple_slot;
  ::std::move(tuple).MoveToSlot(tuple_slot);
  crubit::Slot<::rs::Tuple<
      ::std::array<::layout_compat_tuple_arrays::HasDrop, 2>,
      ::std::array<::std::array<::layout_compat_tuple_arrays::HasDrop, 2>, 2>>>
      __return_value_ret_val_holder;
  auto* __return_value_storage = __return_value_ret_val_holder.Get();
  __crubit_internal::__crubit_thunk_tuple_uof_uarrays_uid(
      tuple_slot.Get(), __return_value_storage);
  return ::std::move(__return_value_ret_val_holder).AssumeInitAndTakeValue();
}

}

#ifndef _CRUBIT_BINDINGS_FOR_IMPL__x0000003a_x0000003a_x00000020rs_x00000020_x0000003a_x0000003a_x00000020Tuple_x00000020_x0000003c_x00000020_x0000003a_x0000003a_x00000020rs_x00000020_x0000003a_x0000003a_x00000020Tuple_x00000020_x0000003c_x00000020_x0000003a_x0000003a_x00000020layout_ucompat_utuple_uarrays_x00000020_x0000003a_x0000003a_x00000020HasDrop_x00000020_x0000002c_x00000020_x0000003a_x0000003a_x00000020std_x00000020_x0000003a_x0000003a_x00000020array_x00000020_x0000003c_x00000020_x0000003a_x0000003a_x00000020layout_ucompat_utuple_uarrays_x00000020_x0000003a_x0000003a_x00000020HasDrop_x00000020_x0000002c_x000000202_x00000020_x0000003e_x00000020_x0000003e_x00000020_x0000002c_x00000020_x0000003a_x0000003a_x00000020std_x00000020_x0000003a_x0000003a_x00000020int32_ut_x00000020_x0000003e
#define _CRUBIT_BINDINGS_FOR_IMPL__x0000003a_x0000003a_x00000020rs_x00000020_x0000003a_x0000003a_x00000020Tuple_x00000020_x0000003c_x00000020_x0000003a_x0000003a_x00000020rs_x00000020_x0000003a_x0000003a_x00000020Tuple_x00000020_x0000003c_x00000020_x0000003a_x0000003a_x00000020layout_ucompat_utuple_uarrays_x00000020_x0000003a_x0000003a_x00000020HasDrop_x00000020_x0000002c_x00000020_x0000003a_x0000003a_x00000020std_x00000020_x0000003a_x0000003a_x00000020array_x00000020_x0000003c_x00000020_x0000003a_x0000003a_x00000020layout_ucompat_utuple_uarrays_x00000020_x0000003a_x0000003a_x00000020HasDrop_x00000020_x0000002c_x000000202_x00000020_x0000003e_x00000020_x0000003e_x00000020_x0000002c_x00000020_x0000003a_x0000003a_x00000020std_x00000020_x0000003a_x0000003a_x00000020int32_ut_x00000020_x0000003e
inline ::rs::Tuple<
    ::rs::Tuple<::layout_compat_tuple_arrays::HasDrop,
                ::std::array<::layout_compat_tuple_arrays::HasDrop, 2>>,
    ::std::int32_t>::Tuple(::crubit::UnsafeRelocateTag, Tuple&& value) {
  ::std::memcpy(this, &value, sizeof(value));
}

inline ::rs::Tuple<
    ::rs::Tuple<::layout_compat_tuple_arrays::HasDrop,
                ::std::array<::layout_compat_tuple_arrays::HasDrop, 2>>,
    ::std::int32_t>::~Tuple() {
  ::std::destroy_at(&this->__field0);
}
inline void ::rs::Tuple<
    ::rs::Tuple<::layout_compat_tuple_arrays::HasDrop,
                ::std::array<::layout_compat_tuple_arrays::HasDrop, 2>>,
    ::std::int32_t>::__crubit_field_offset_assertions() {
  using __crubit_assert_type = ::rs::Tuple<
      ::rs::Tuple<::layout_compat_tuple_arrays::HasDrop,
                  ::std::array<::layout_compat_tuple_arrays::HasDrop, 2>>,
      ::std::int32_t>;
  static_assert(0 == offsetof(__crubit_assert_type, __field0));
  static_assert(12 == offsetof(__crubit_assert_type, __field1));
}
#endif

#ifndef _CRUBIT_BINDINGS_FOR_IMPL__x0000003a_x0000003a_x00000020rs_x00000020_x0000003a_x0000003a_x00000020Tuple_x00000020_x0000003c_x00000020_x0000003a_x0000003a_x00000020std_x00000020_x0000003a_x0000003a_x00000020array_x00000020_x0000003c_x00000020_x0000003a_x0000003a_x00000020layout_ucompat_utuple_uarrays_x00000020_x0000003a_x0000003a_x00000020HasDrop_x00000020_x0000002c_x000000202_x00000020_x0000003e_x00000020_x0000002c_x00000020_x0000003a_x0000003a_x00000020std_x00000020_x0000003a_x0000003a_x00000020array_x00000020_x0000003c_x00000020_x0000003a_x0000003a_x00000020std_x00000020_x0000003a_x0000003a_x00000020array_x00000020_x0000003c_x00000020_x0000003a_x0000003a_x00000020layout_ucompat_utuple_uarrays_x00000020_x0000003a_x0000003a_x00000020HasDrop_x00000020_x0000002c_x000000202_x00000020_x0000003e_x00000020_x0000002c_x000000202_x00000020_x0000003e_x00000020_x0000003e
#define _CRUBIT_BINDINGS_FOR_IMPL__x0000003a_x0000003a_x00000020rs_x00000020_x0000003a_x0000003a_x00000020Tuple_x00000020_x0000003c_x00000020_x0000003a_x0000003a_x00000020std_x00000020_x0000003a_x0000003a_x00000020array_x00000020_x0000003c_x00000020_x0000003a_x0000003a_x00000020layout_ucompat_utuple_uarrays_x00000020_x0000003a_x0000003a_x00000020HasDrop_x00000020_x0000002c_x000000202_x00000020_x0000003e_x00000020_x0000002c_x00000020_x0000003a_x0000003a_x00000020std_x00000020_x0000003a_x0000003a_x00000020array_x00000020_x0000003c_x00000020_x0000003a_x0000003a_x00000020std_x00000020_x0000003a_x0000003a_x00000020array_x00000020_x0000003c_x00000020_x0000003a_x0000003a_x00000020layout_ucompat_utuple_uarrays_x00000020_x0000003a_x0000003a_x00000020HasDrop_x00000020_x0000002c_x000000202_x00000020_x0000003e_x00000020_x0000002c_x000000202_x00000020_x0000003e_x00000020_x0000003e
inline ::rs::Tuple<
    ::std::array<::layout_compat_tuple_arrays::HasDrop, 2>,
    ::std::array<::std::array<::layout_compat_tuple_arrays::HasDrop, 2>,
                 2>>::Tuple(::crubit::UnsafeRelocateTag, Tuple&& value) {
  ::std::memcpy(this, &value, sizeof(value));
}

inline ::rs::Tuple<
    ::std::array<::layout_compat_tuple_arrays::HasDrop, 2>,
    ::std::array<::std::array<::layout_compat_tuple_arrays::HasDrop, 2>,
                 2>>::~Tuple() {
  ::std::destroy_at(&this->__field0);
  ::std::destroy_at(&this->__field1);
}
inline void ::rs::Tuple<
    ::std::array<::layout_compat_tuple_arrays::HasDrop, 2>,
    ::std::array<::std::array<::layout_compat_tuple_arrays::HasDrop, 2>,
                 2>>::__crubit_field_offset_assertions() {
  using __crubit_assert_type = ::rs::Tuple<
      ::std::array<::layout_compat_tuple_arrays::HasDrop, 2>,
      ::std::array<::std::array<::layout_compat_tuple_arrays::HasDrop, 2>, 2>>;
  static_assert(0 == offsetof(__crubit_assert_type, __field0));
  static_assert(8 == offsetof(__crubit_assert_type, __field1));
}
#endif

#ifndef _CRUBIT_BINDINGS_FOR_IMPL__x0000003a_x0000003a_x00000020rs_x00000020_x0000003a_x0000003a_x00000020Tuple_x00000020_x0000003c_x00000020_x0000003a_x0000003a_x00000020layout_ucompat_utuple_uarrays_x00000020_x0000003a_x0000003a_x00000020HasDrop_x00000020_x0000002c_x00000020_x0000003a_x0000003a_x00000020std_x00000020_x0000003a_x0000003a_x00000020array_x00000020_x0000003c_x00000020_x0000003a_x0000003a_x00000020layout_ucompat_utuple_uarrays_x00000020_x0000003a_x0000003a_x00000020HasDrop_x00000020_x0000002c_x000000202_x00000020_x0000003e_x00000020_x0000003e
#define _CRUBIT_BINDINGS_FOR_IMPL__x0000003a_x0000003a_x00000020rs_x00000020_x0000003a_x0000003a_x00000020Tuple_x00000020_x0000003c_x00000020_x0000003a_x0000003a_x00000020layout_ucompat_utuple_uarrays_x00000020_x0000003a_x0000003a_x00000020HasDrop_x00000020_x0000002c_x00000020_x0000003a_x0000003a_x00000020std_x00000020_x0000003a_x0000003a_x00000020array_x00000020_x0000003c_x00000020_x0000003a_x0000003a_x00000020layout_ucompat_utuple_uarrays_x00000020_x0000003a_x0000003a_x00000020HasDrop_x00000020_x0000002c_x000000202_x00000020_x0000003e_x00000020_x0000003e
inline ::rs::Tuple<::layout_compat_tuple_arrays::HasDrop,
                   ::std::array<::layout_compat_tuple_arrays::HasDrop, 2>>::
    Tuple(::crubit::UnsafeRelocateTag, Tuple&& value) {
  ::std::memcpy(this, &value, sizeof(value));
}

inline ::rs::Tuple<
    ::layout_compat_tuple_arrays::HasDrop,
    ::std::array<::layout_compat_tuple_arrays::HasDrop, 2>>::~Tuple() {
  ::std::destroy_at(&this->__field0);
  ::std::destroy_at(&this->__field1);
}
inline void ::rs::Tuple<::layout_compat_tuple_arrays::HasDrop,
                        ::std::array<::layout_compat_tuple_arrays::HasDrop,
                                     2>>::__crubit_field_offset_assertions() {
  using __crubit_assert_type =
      ::rs::Tuple<::layout_compat_tuple_arrays::HasDrop,
                  ::std::array<::layout_compat_tuple_arrays::HasDrop, 2>>;
  static_assert(0 == offsetof(__crubit_assert_type, __field0));
  static_assert(4 == offsetof(__crubit_assert_type, __field1));
}
#endif

#ifndef _CRUBIT_BINDINGS_FOR_IMPL__x0000003a_x0000003a_x00000020rs_x00000020_x0000003a_x0000003a_x00000020Tuple_x00000020_x0000003c_x00000020_x0000003a_x0000003a_x00000020layout_ucompat_utuple_uarrays_x00000020_x0000003a_x0000003a_x00000020HasDrop_x00000020_x0000002c_x00000020_x0000003a_x0000003a_x00000020std_x00000020_x0000003a_x0000003a_x00000020int32_ut_x00000020_x0000003e
#define _CRUBIT_BINDINGS_FOR_IMPL__x0000003a_x0000003a_x00000020rs_x00000020_x0000003a_x0000003a_x00000020Tuple_x00000020_x0000003c_x00000020_x0000003a_x0000003a_x00000020layout_ucompat_utuple_uarrays_x00000020_x0000003a_x0000003a_x00000020HasDrop_x00000020_x0000002c_x00000020_x0000003a_x0000003a_x00000020std_x00000020_x0000003a_x0000003a_x00000020int32_ut_x00000020_x0000003e
inline ::rs::Tuple<::layout_compat_tuple_arrays::HasDrop,
                   ::std::int32_t>::Tuple(::crubit::UnsafeRelocateTag,
                                          Tuple&& value) {
  ::std::memcpy(this, &value, sizeof(value));
}

inline ::rs::Tuple<::layout_compat_tuple_arrays::HasDrop,
                   ::std::int32_t>::~Tuple() {
  ::std::destroy_at(&this->__field0);
}
inline void ::rs::Tuple<::layout_compat_tuple_arrays::HasDrop,
                        ::std::int32_t>::__crubit_field_offset_assertions() {
  using __crubit_assert_type =
      ::rs::Tuple<::layout_compat_tuple_arrays::HasDrop, ::std::int32_t>;
  static_assert(0 == offsetof(__crubit_assert_type, __field0));
  static_assert(4 == offsetof(__crubit_assert_type, __field1));
}
#endif

#pragma clang assume_nonnull end

#pragma clang diagnostic pop
#endif  // CC_BINDINGS_FROM_RS_TEST_ARRAYS_LAYOUT_COMPAT_TUPLE_ARRAYS_GOLDEN
