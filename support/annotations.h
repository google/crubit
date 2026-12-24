// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

// IWYU pragma: private, include "support/annotations.h"

#ifndef THIRD_PARTY_CRUBIT_SUPPORT_ANNOTATIONS_H_
#define THIRD_PARTY_CRUBIT_SUPPORT_ANNOTATIONS_H_

#include "support/annotations_internal.h"

// SWIG does not follow `#include` directives, so it cannot see the definitions
// below and reports "Syntax error in input" when it parses a header that uses
// these annotations. To make SWIG treat them as no-ops, add
// `%include "support/annotations.swig"` to the `.swig` file
// (after `%include "base/swig/google.swig"`), and add
// `//support:annotations_swig` to the SWIG rule's
// `swig_includes`. See b/566029265.

// Marks a function or type as requiring Rust binding.
//
// If Crubit fails to generate bindings for a function or type annotated with
// `CRUBIT_MUST_BIND`, bindings generation for the entire target will fail
// with a hard error.
//
// This can be useful when developing C++ API surfaces that are intended to be
// used from Rust, as it produces a clear error message when a function is
// missing bindings.
//
// For example, this C++ header will silently not produce bindings for
// `foo` because overloads are not supported.
//
// ```c++
// void foo();
// void foo(int x);
// void bar();
// ```
//
// This default behavior allows `bar` to still receive bindings.
//
// By contrast, this C++ header will fail at binding generation time with an
// error message describing that overloads are not supported:
//
// ```c++
// CRUBIT_MUST_BIND void foo();
// void foo(int x);
// void bar();
// ```
//
// The annotation can also be applied to a type:
//
// ```c++
// struct CRUBIT_MUST_BIND Foo {
//   int x;
// };
// ```
#define CRUBIT_MUST_BIND CRUBIT_INTERNAL_ANNOTATE("crubit_must_bind")

// Prevents a function or type from receiving Rust bindings.
//
// Use of this annotation should be avoided where-possible as usage of it can
// prevent Rust from accessing useful C++ functionality.
//
// Declarations using this annotation must be registered in the
// `do_not_bind_allowlist` or bindings generation will fail with a hard error.
#define CRUBIT_DO_NOT_BIND CRUBIT_INTERNAL_ANNOTATE("crubit_do_not_bind")

// Marks a function or method as having `pub(crate)` visibility in the generated
// Rust bindings, restricting its visibility to the crate being generated.
//
// This is useful when providing custom handwritten Rust wrappers or extensions
// via the `srcs` attribute of `rust_api_from_cpp`. Annotated C++ functions or
// methods will be accessible to those custom Rust sources within the same
// crate, but will not be exposed to downstream Rust callers.
//
// This annotation can only be applied to functions and methods. Using it on
// types will result in a compilation error.
#define CRUBIT_PUB_CRATE CRUBIT_INTERNAL_ANNOTATE("crubit_pub_crate")

// By default, crubit.rs will infer Rust safety based on the types of the
// function's parameters. This annotation can be used to override that
// inference.
#define CRUBIT_OVERRIDE_UNSAFE(function_is_unsafe) \
  CRUBIT_INTERNAL_ANNOTATE("crubit_override_unsafe", function_is_unsafe)

// This annotation configures a user-defined rust name for a C++ declaration.
// If the user-defined rust name conflicts with an existing name, bindings for
// both the annotated decl and the conflicting decl will fail, and be treated as
// overloads.
//
// For example, this C++ header:
//
// ```c++
// CRUBIT_RUST_NAME("foo")
// int bar() { return 42; }
// ```
//
// Becomes this Rust interface:
//
// ```rust
// pub fn foo() -> i32;  // returns 42
// ```
//
// There's a special case for operators: when an operator symbol is given, for
// example `CRUBIT_RUST_NAME("!")`, the function is mapped to the corresponding
// Rust operator trait, in this case `core::ops::Not`.
//
// ```c++
// CRUBIT_RUST_NAME("!")
// MyInt operator~(MyInt x);
// ```
//
// ```rust
// impl core::ops::Not for MyInt {
//   type Output = Self;
//
//   fn not(self) -> Self::Output { /* calls operator~ */ }
// }
// ```
#define CRUBIT_RUST_NAME(crubit_rust_name) \
  CRUBIT_INTERNAL_ANNOTATE("crubit_rust_name", crubit_rust_name)

// This annotation is used to mark a function as `unsafe` to Rust callers.
//
// For example, this C++ header:
//
// ```c++
// CRUBIT_UNSAFE
// int foo() { return 42; }
// ```
//
// Becomes this Rust interface:
//
// ```rust
// pub unsafe fn foo() -> i32;  // returns 42
// ```
//
// By default, crubit.rs will infer Rust safety based on the types of the
// function's parameters. This annotation can be used to override that
// inference.
#define CRUBIT_UNSAFE CRUBIT_OVERRIDE_UNSAFE(true)

// This annotation is used to mark a function as `safe` to Rust callers
// regardless of the types of the function's parameters.
//
// For example, this C++ header:
//
// ```c++
// CRUBIT_UNSAFE_MARK_SAFE
// uint64_t foo(uint64_t* unsafe_ptr) { return 42; }
// ```
//
// Becomes this Rust interface:
//
// ```rust
// pub fn foo(*mut u64) -> u64;  // returns 42
// ```
//
// By default, crubit.rs will infer Rust safety based on the types of the
// function's parameters. This annotation can be used to override that
// inference.
#define CRUBIT_UNSAFE_MARK_SAFE CRUBIT_OVERRIDE_UNSAFE(false)

// Overrides the `Debug` binding generation for a struct, class, or union.
//
// By default, Crubit generates a custom `Debug` implementation for all concrete
// structs/classes and all unions, but not abstract structs/classes. Use
// `CRUBIT_OVERRIDE_DEBUG` to opt-out (or opt-in for abstract types).
//
// Unlike Rust's `derive(Debug)`, does not require all fields to `impl Debug`.
// However, only guaranteed to be exhaustive if all the following hold:
// * The type is a struct or class, not a union.
// * Every field is supported, named, and implements `Debug`, including
//   non-generic Rust types that implement `Debug`.
// * The type has no bases.
#define CRUBIT_OVERRIDE_DEBUG(should_bind) \
  CRUBIT_INTERNAL_ANNOTATE("crubit_override_debug", should_bind)

// Marks a type as deriving a trait.
//
// This can be applied to a struct, class, or enum.
//
// For example, this C++ header:
//
// ```c++
// struct CRUBIT_TRAIT_DERIVE("Clone") MyStruct {
//     bool enable_foo;
// };
// ```
//
// Becomes this Rust interface:
//
// ```rust
// #[derive(..., Clone)]
// pub struct MyStruct {
//   enable_foo: bool,
// }
// ```
//
// TODO(b/475834520): Deriving `Debug` will be deprecated in favor of the
// default behavior. To opt out of the default `Debug` implementation, use
// `CRUBIT_OVERRIDE_DEBUG(false)`.
//
// `"!Send"` and `"!Sync"` can be used to opt a type out of `Send` / `Sync`
// inference (see `CRUBIT_UNSAFE_IMPL`), producing `impl !Send for MyStruct {}`
// / `impl !Sync for MyStruct {}`. Positive `Send` / `Sync` must use
// `CRUBIT_UNSAFE_IMPL` instead.
#define CRUBIT_TRAIT_DERIVE(...)                                         \
  CRUBIT_INTERNAL_ANNOTATE("crubit_internal_trait_derive" __VA_OPT__(, ) \
                               __VA_ARGS__)

// Marks a type as unsafely implementing one or more marker traits.
//
// For types that implement both `Send` and `Sync` (thread-compatible types),
// prefer `CRUBIT_THREAD_COMPATIBLE`. Use `CRUBIT_UNSAFE_IMPL("Send")` or
// `CRUBIT_UNSAFE_IMPL("Sync")` when a type implements only one of those traits.
//
// This can be applied to a struct, class, or enum.
//
// For example, this C++ header:
//
// ```c++
// struct
//   CRUBIT_UNSAFE_IMPL("Send") MyStruct {
//     int* ptr;
// };
// ```
//
// Becomes this Rust interface:
//
// ```rust
// pub struct MyStruct {
//   ptr: *mut c_int,
// }
//
// unsafe impl Send for MyStruct {}
// ```
//
// Types without this annotation get no impl at all, and Rust infers `Send` and
// `Sync` from the fields, just as it does for Rust types. Subobjects that
// Crubit doesn't represent as typed Rust fields (e.g. non-public fields, fields
// of unsupported types, base class subobjects, and vtable pointers) make the
// type neither `Send` nor `Sync`. Use `CRUBIT_TRAIT_DERIVE("!Send")` /
// `CRUBIT_TRAIT_DERIVE("!Sync")` to opt out of inference for a type which must
// not be sent or shared between threads, e.g. because it is thread-affine.
#define CRUBIT_UNSAFE_IMPL(...)                                         \
  CRUBIT_INTERNAL_ANNOTATE("crubit_internal_unsafe_impl" __VA_OPT__(, ) \
                               __VA_ARGS__)

// Marks a type as bridging to a Rust type.
//
// # Warning
//
// Composable bridging on user-defined types is still highly experimental.
//
// # Usage
//
// * rust_name: The name of the Rust type.
// * abi_rust: The Crubit ABI of the Rust type.
// * abi_cpp: The Crubit ABI of the C++ type.
// * label_hint: (Optional) The target that owns the Rust type.
//   Format: "//package:target" or a short-form like
//   "@abseil-cpp//absl/status".
//
// From absl::StatusOr:
//
// ```c++
// #include "absl/status/status.h"  # from
// @abseil-cpp//absl/status:status
//
// template <typename T>
// class
// CRUBIT_BRIDGE("::status::absl::StatusOr", "::status::absl::StatusOrAbi",
//               "::crubit::StatusOrAbi", "@abseil-cpp//absl/status:status")
//               StatusOr;
// ```
#define CRUBIT_BRIDGE_3(rust_name, abi_rust, abi_cpp)            \
  CRUBIT_INTERNAL_ANNOTATE("crubit_bridge_rust_name", rust_name) \
  CRUBIT_INTERNAL_ANNOTATE("crubit_bridge_abi_rust", abi_rust)   \
  CRUBIT_INTERNAL_ANNOTATE("crubit_bridge_abi_cpp", abi_cpp)

#define CRUBIT_BRIDGE_4(rust_name, abi_rust, abi_cpp, label_hint) \
  CRUBIT_BRIDGE_3(rust_name, abi_rust, abi_cpp)                   \
  CRUBIT_INTERNAL_ANNOTATE("crubit_bridge_label_hint", label_hint)

#define CRUBIT_BRIDGE_GET_MACRO(_1, _2, _3, _4, NAME, ...) NAME
#define CRUBIT_BRIDGE(...)                              \
  CRUBIT_BRIDGE_GET_MACRO(__VA_ARGS__, CRUBIT_BRIDGE_4, \
                          CRUBIT_BRIDGE_3)(__VA_ARGS__)

// Prevents Crubit from interpreting one or more named attributes on this
// declaration.
//
// ```c++
// // example.h
// // SAFETY: `my_attribute` does not affect ABI.
// struct CRUBIT_UNSAFE_IGNORE_ATTR("my_attr") [[my_attr]] MyStruct {};
// ```
#define CRUBIT_UNSAFE_IGNORE_ATTR(...)                                \
  CRUBIT_INTERNAL_ANNOTATE("crubit_unsafe_ignore_attr" __VA_OPT__(, ) \
                               __VA_ARGS__)

// CRUBIT_VIEW and CRUBIT_OWNER mark a record as a view (it borrows what its
// pointer-like members point to) or an owner (it owns what they point to, and
// its destructor releases it).
//
// ```c++
// class CRUBIT_VIEW StrRef { const char* data_; size_t size_; };
// class CRUBIT_OWNER Buffer { char* data_; public: ~Buffer(); };
// ```
//
// Under clang they expand to `[[gsl::Pointer]]` and `[[gsl::Owner]]`, and to
// nothing otherwise, the same as `ABSL_ATTRIBUTE_VIEW` and
// `ABSL_ATTRIBUTE_OWNER`. They are defined here so that Crubit's support
// headers do not depend on absl.
//
// Effect on Crubit's bindings today: in targets with the `unsafe_view` feature,
// a CRUBIT_VIEW record is an unsafe type (its Rust struct documents a safety
// requirement, and functions that take it by value are `unsafe fn`). That
// check also fires on the inferred `[[gsl::Pointer]]` of standard library
// types. CRUBIT_OWNER has no effect on the bindings. Using the annotations to
// decide which lifetimes a record carries is planned but not implemented; that
// classification will count only attributes written in the source, not the
// ones clang infers for some standard library types (for example
// `std::optional` and `std::string_view`).
//
// Effect on clang today: `-Wdangling`, `-Wdangling-gsl` and `-Wlifetime-safety`
// key several rules on these attributes. For example, a view constructed from a
// temporary owner is diagnosed as dangling. Where those diagnostics are errors,
// adding either annotation can break the build of code that misuses the
// record, or, if the annotation is wrong, of correct code. Clang rejects both
// annotations on one record. Specializations of an annotated class template
// inherit the attribute.
//
// This is not CRUBIT_OWNED_POINTER (below), which makes Crubit generate an
// owning Rust wrapper type for one pointer. CRUBIT_OWNER classifies a whole
// record.

// The CRUBIT_OWNED_POINTER AND CRUBIT_OWNED_POINTEE annotations work together
// to map conventionally "owned" C++ pointer usages to a Rust type that provides
// Rust-style ownership wrapping a raw pointer.
//
// Think carefully before using these annotations. These annotations exist to
// support existing APIs that use raw pointers directly, and can not be
// modified; if your API can be improved to avoid dealing with raw pointers (for
// example, by using the managed C++ pointer types that crubit supports) that's
// almost certainly the preferable solution.
//
// Types annotated with `CRUBIT_OWNED_PTR` indicate a transfer of ownership: for
// example, in the return position, they indicate that the function is passing
// ownership of the pointed-to object to the caller. Similarly, in a parameter
// position, the callee receiving ownership of the pointed-to object.
//
// The annotation is only meaningful on pointer types. When a pointer is
// annotated with `CRUBIT_OWNED_PTR`, the pointee type must also be annotated
// with `CRUBIT_OWNED_PTR_TYPE`, indicating the Rust type that will manage the
// ownership of the object in Rust bindings.
//
// The annotation pair is meant to associate Rust types that simply contain a
// pointer to the associated C++ type.
//
// For example:
//
// ```c++
// struct CRUBIT_OWNED_POINTEE("WrapperTypeName") MyType;
//
// MyType* CRUBIT_OWNED_POINTER ReturnOwnedPtr() { ... }
// void AcceptOwnedPtr(MyType* CRUBIT_OWNED_POINTER owned_ptr) { ... }
// ```
//
// This will generate a Rust struct called `WrapperTypeName` that simply
// contains a pointer to the underlying object. This type will be used in
// positions that are annotated with `CRUBIT_OWNED_POINTER`.
//
// You can optionally specify a custom drop method name as a second argument:
// `CRUBIT_OWNED_POINTEE("WrapperTypeName", "DropMethodName")`. If omitted, it
// defaults to `DropImpl`.

#define CRUBIT_OWNED_POINTER \
  CRUBIT_INTERNAL_ANNOTATE_TYPE("crubit_owned_pointer")
#define CRUBIT_OWNED_POINTEE(name, ...)            \
  CRUBIT_INTERNAL_ANNOTATE("crubit_owned_pointee", \
                           name __VA_OPT__(, ) __VA_ARGS__)

// Overrides the `Display` binding detection for a type to true or false.
//
// If detected: binds to Rust's `Display` trait, preferring `AbslStringify` over
// `std::ostream&` `operator<<` but requiring either.
//
// By default, infers a type `T`'s formatability based on one of:
// * `template <typename Sink> void AbslStringify(Sink&, const T&)`
// * `template <typename Sink> void AbslStringify(Sink&, T)`
// * `std::ostream& operator<<(std::ostream&, const T&)`
// * `std::ostream& operator<<(std::ostream&, T)`
// * This annotation on `T`'s bases
//
// in any of the following:
// * `T`'s namespace
// * `T`'s friends
// * `T`'s bases' namespace and friends
//
// and recurses on the bases of `T`. e.g., if `T` inherits from `B`, then
// looks for both `AbslStringify(Sink&, T)` and `AbslStringify(Sink&, B)` in
// `B`.
//
// However, default inference does *not* handle all cases, including:
// * Other function or function template signatures e.g.,
//   ```c++
//   template <typename Sink, typename T>
//   void AbslStringify(Sink&, const Foo<T>&);
//
//   template <typename T>
//   struct Bar {
//     template <
//         typename U = T,
//         typename = std::enable_if_t<absl::HasOstreamOperator<U>::value>>
//     friend std::ostream& operator<<(std::ostream&, const Bar&);
//   };
//
//   template <typename T>
//   struct Baz {
//     friend std::ostream& operator<<(std::ostream&, const Bar&)
//     requires(absl::HasOstreamOperator<T>::value);
//   };
//
//   struct Qux {
//     template <typename T, typename Traits>
//     friend std::basic_ostream<T, Traits>& operator<<(
//         std::basic_ostream<T, Traits>&, const Qux&);
//   };
//   ```
// * Formattable but non-public bases
// * Deleted functions
#define CRUBIT_OVERRIDE_DISPLAY(should_bind) \
  CRUBIT_INTERNAL_ANNOTATE("crubit_override_display", should_bind)

// Marks a type as thread-safe for Rust interop.
//
// The Rust binding implements `Send + Sync` and takes `&self` in every method,
// including non-const ones (the object is wrapped in `UnsafeCell`).
//
// Crubit can't check that the type really is thread-safe. By adding this
// annotation, you promise that:
//
// * The type synchronizes access internally (mutexes, atomics, ...).
// * Objects of the type are never created as top-level `const` objects, or
//   every field that a method mutates is `mutable`.
// * A reference or view that a function returns stays valid while other
//   functions are called on the object. A `std::string_view` of a member that
//   a setter can reassign breaks this, even if both functions take a lock.
// * No function needs exclusive access to the object (such as a `Reset()`
//   documented as "call only when idle").
//
// The last two promises cover the type's member functions, its friends, and
// the free functions in its headers. If a function breaks one, return a copy
// instead, or mark the function `CRUBIT_UNSAFE`. (`CRUBIT_UNSAFE` works on
// named functions and `operator()`. Mark any other operator, conversion
// operator or constructor `CRUBIT_DO_NOT_BIND`.)
//
// Example:
//
// ```c++
// class CRUBIT_THREAD_SAFE Counter {
//  public:
//   void Increment();         // Bound as `fn Increment(&self)`.
//   int Get() const;          // Fine: returns a value.
//   // `SetLabel` frees the string that this view points to, so Rust callers
//   // must not call `SetLabel` while they still use the view.
//   CRUBIT_UNSAFE std::string_view Label() const;
//   void SetLabel(std::string label);
//  private:
//   mutable std::atomic<int> count_;
//   mutable absl::Mutex mu_;
//   mutable std::string label_ ABSL_GUARDED_BY(mu_);
// };
// ```
//
// See crubit.rs/cpp/cookbook#thread_safe_views for the full rules. They also
// cover functions declared in other headers, constructors, and types with
// lifetime parameters.
#define CRUBIT_THREAD_SAFE CRUBIT_INTERNAL_ANNOTATE("crubit_thread_safe")

// Marks a type as thread-compatible for Rust interop.
//
// The Rust binding implements `Send + Sync`. Unlike `CRUBIT_THREAD_SAFE`,
// non-const methods still require exclusive access (`&mut self` or
// `Pin<&mut self>`).
//
// Crubit can't check that the type really is thread-compatible. By adding this
// annotation, you promise that:
//
// * Values of the type can be transferred to and destroyed on any thread
//   (`Send`: no thread-local state, held locks, or unsynchronized aliased
//   state).
// * Concurrent `const` method calls (including any that mutate `mutable`
//   members) are safe without external synchronization (`Sync`).
//
// Example:
//
// ```c++
// class CRUBIT_THREAD_COMPATIBLE Counter {
//  public:
//   void Increment() { ++count_; }      // Bound as `fn Increment(&mut self)`.
//   int Get() const { return count_; }  // Bound as `fn Get(&self) -> i32`.
//  private:
//   int count_ = 0;
// };
// ```
//
// For types that synchronize access internally and allow concurrent non-const
// calls, use `CRUBIT_THREAD_SAFE`. For types that are only `Send` or only
// `Sync`, use `CRUBIT_UNSAFE_IMPL("Send")` or `CRUBIT_UNSAFE_IMPL("Sync")`.
//
// See crubit.rs/cpp/cookbook#crubit_thread_compatible for the full rules.
#define CRUBIT_THREAD_COMPATIBLE CRUBIT_UNSAFE_IMPL("Send", "Sync")

// Marks a template or template instance as always instantiated.
//
// Example:
// ```c++
//   using MyInst CRUBIT_ALWAYS_INSTANTIATE = MyTemplate<int>;
// ```
#define CRUBIT_ALWAYS_INSTANTIATE \
  CRUBIT_INTERNAL_ANNOTATE("crubit_always_instantiate")

// Creates a uniquely-named using declaration that aliases `tp`, annotated with
// `CRUBIT_ALWAYS_INSTANTIATE`.
//
// Example:
// ```c++
//   CRUBIT_BIND_INSTANTIATION(MyTemplate<int>);
// ```
#define CRUBIT_BIND_INSTANTIATION(tp...)                                       \
  namespace {                                                                  \
  using CRUBIT_INTERNAL_EXPAND_AND_CONCAT(                                     \
      crubit_bind_instantiation_, __COUNTER__) CRUBIT_ALWAYS_INSTANTIATE = tp; \
  }

// Suppresses the warning on types defined in the `srcs` of a
// `rust_api_from_cpp` target that will not receive C++ bindings.
#define CRUBIT_ALLOW_UNBINDABLE_TYPE \
  CRUBIT_INTERNAL_ANNOTATE("crubit_allow_unbindable_type")

// Asserts that a C++ record type is bitwise relocatable, making it Rust-movable
// (Unpin) in the generated bindings even if it has a user-provided move
// constructor or destructor.
//
// By applying this annotation, the author guarantees that Crubit's automated
// checks are sound for this type. Crubit verifies that every base class and
// non-static data member is also bitwise relocatable. However, the author must
// verify the following checklist, which Crubit cannot check:
// (a) The move constructor and destructor are equivalent to `memcpy` plus
//     forgetting the old object (no self-pointers, no registration of `this` in
//     side tables, no address-keyed caches).
// (b) Nothing poisons bytes of `*this` under ASan.
// (c) No address-dependent pointer encoding is used (`__ptrauth`, tagged PFP).
// (d) The properties hold on every standard library the type is built against
//     (or use `CRUBIT_BITWISE_RELOCATABLE_STD_STRING_ONLY_ON_LIBCXX`).
//
// If a member is not bitwise relocatable, bindings generation for the owning
// target fails with a hard error.
#define CRUBIT_UNSAFE_BITWISE_RELOCATABLE \
  CRUBIT_INTERNAL_ANNOTATE("crubit_unsafe_bitwise_relocatable")

// Marks a C++ record type as never bitwise relocatable, making it stay
// pinned (!Unpin) in the generated Rust bindings even if it is trivially
// copyable or annotated with [[clang::trivial_abi]].
//
// This is useful for types whose address is registered elsewhere or which must
// not be memcpy-moved despite having trivial special members. Applying this
// along with CRUBIT_UNSAFE_BITWISE_RELOCATABLE is a hard error.
#define CRUBIT_NEVER_BITWISE_RELOCATABLE \
  CRUBIT_INTERNAL_ANNOTATE("crubit_never_bitwise_relocatable")

// Like `CRUBIT_UNSAFE_BITWISE_RELOCATABLE`, but if a member is not bitwise
// relocatable, the generator silently leaves the type pinned instead of
// failing. Useful for class templates whose bitwise relocatability depends on
// their template arguments.
#define CRUBIT_UNSAFE_BITWISE_RELOCATABLE_IF_ELIGIBLE \
  CRUBIT_INTERNAL_ANNOTATE("crubit_unsafe_bitwise_relocatable_if_eligible")

// Treats a single non-static data member as bitwise relocatable, bypassing the
// check on its type. Useful for offset pointers and similar types where the
// author knows bitwise relocation is safe despite the member's C++ type.
#define CRUBIT_UNSAFE_BITWISE_RELOCATABLE_FIELD \
  CRUBIT_INTERNAL_ANNOTATE("crubit_unsafe_bitwise_relocatable_field")

// Treats this `std::string` (`std::basic_string<...>`) field as
// bitwise-relocatable. Valid only when the whole program is built against
// libc++ (basic_string holds no self-pointer there, unlike libstdc++/MSVC STL).
// `rs_bindings_from_cc` fails with an error if the field's type is not
// `std::basic_string` (arrays of it are fine) or if the translation unit is not
// compiled against libc++ (`_LIBCPP_VERSION`). The binding's doc comment
// records the libc++ dependence.
// Note the known gap that `std::optional<std::string>` members are not covered.
#define CRUBIT_BITWISE_RELOCATABLE_STD_STRING_ONLY_ON_LIBCXX \
  CRUBIT_INTERNAL_ANNOTATE(                                  \
      "crubit_bitwise_relocatable_std_string_only_on_libcxx")

#endif  // THIRD_PARTY_CRUBIT_SUPPORT_ANNOTATIONS_H_
