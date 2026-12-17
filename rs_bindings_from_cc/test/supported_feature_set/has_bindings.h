// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#ifndef THIRD_PARTY_CRUBIT_RS_BINDINGS_FROM_CC_TEST_EXTERN_C_ALLOWED_H_
#define THIRD_PARTY_CRUBIT_RS_BINDINGS_FROM_CC_TEST_EXTERN_C_ALLOWED_H_

#include <set>

#include "absl/base/attributes.h"
namespace crubit::has_bindings {

inline void crubit_void_function_non_extern_c() {}

struct Struct {
  int* x;
  char y;
  Struct* z;
};

using StructAlias = Struct;

struct [[clang::trivial_abi]] NontrivialStruct {
  int* x;
  ~NontrivialStruct() {
    // this can do anything, but we'll do something silly for the sake of
    // example.
    if (x != nullptr) {
      *x = 42;
    }
  }
};

enum Enum {
  kEnumerator = 0,
  // This doesn't receive bindings, because the enumerator has an unrecognized
  // attribute.
  kUnkownAttrEnumerator [[deprecated]] = 1,
};

union Union {
  int x;
  int y;
};

inline void crubit_void_function() {}
void crubit_non_inline_function();
inline const void* crubit_void_ptr_identity(const void* x) { return x; }
inline void crubit_nullability_annotated_function(const void* _Nullable x) {}
inline void* crubit_parameter_lifetimebound(void* x [[clang::lifetimebound]]) {
  return x;
}
inline int crubit_add(int x, char y) { return x + y; }
inline Struct crubit_anystruct(Struct x, const StructAlias*) { return x; }
inline Enum crubit_enum_function(Enum x) { return x; }
inline Union crubit_union_function(Union x) { return x; }

// Note the use of references, rather than pointers. A C++ function reference
// corresponds to a Rust function pointer, more or less.
typedef void (&Callback)(int* x);
void crubit_invoke_callback(void (&f)(int* x), int* x);

// Whereas a C++ function pointer, being nullable, corresponds to a Rust
// Option<function pointer>.
typedef void (*NullableCallback)(int* x);
void crubit_invoke_nullable_callback(void (*f)(int* x), int* x);

void crubit_extern_c_directly_function();

struct MyDerivedStruct : Struct {
  int derived_x;
};

struct Nontrivial {
  ~Nontrivial() {}  // NOLINT(modernize-use-equals-default)
};

struct NoreturnDestructor final {
  [[noreturn]] ~NoreturnDestructor() { __builtin_trap(); }
};

struct ColdDestructor final {
  [[gnu::cold]] ~ColdDestructor() {}
};

[[gnu::cold]] inline void crubit_cold() {}
[[gnu::hot]] inline void crubit_hot() {}

using NontrivialAlias = Nontrivial;

inline void crubit_accepts_nontrivial_ptr(Nontrivial*) {}
inline Nontrivial* crubit_returns_nontrivial_ptr() { return nullptr; }

// constexpr functions may or may not be evaluated at compile time.
constexpr int consteval_add(int a, int b) { return a + b; }

[[nodiscard]] inline void* crubit_nodiscard() { return nullptr; }

using DeprecatedAlias [[deprecated]] = int;

// Note to robots: please do not automatically delete the following
// function. We need to actually test deprecated functions!
// Note to humans: please figure out a good way to control the robots.
[[deprecated]] inline void crubit_deprecated() {}

// `no_sanitize` only changes how the function's own body is instrumented, so
// it doesn't affect the bindings.
ABSL_ATTRIBUTE_NO_SANITIZE_CFI inline void crubit_no_sanitize_cfi() {}

template <typename T>
struct TemplatedStruct {
  T x;
};

using InstantiatedTemplatedStruct = TemplatedStruct<int>;

using IntSet = std::set<int>;

inline void UseSetByReference(const std::set<int>& v) {}
inline void UseSetByPointer(std::set<int>* v) {}
inline void UseSetByValue(std::set<int> v) {}

}  // namespace crubit::has_bindings
#endif  // THIRD_PARTY_CRUBIT_RS_BINDINGS_FROM_CC_TEST_EXTERN_C_ALLOWED_H_
