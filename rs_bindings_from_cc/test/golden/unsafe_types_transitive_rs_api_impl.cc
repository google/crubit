// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

// Automatically @generated Rust bindings for the following C++ target:
// //rs_bindings_from_cc/test/golden:unsafe_types_transitive_cc

#include "support/internal/cxx20_backports.h"
#include "support/internal/offsetof.h"
#include "support/internal/sizeof.h"
#include "support/internal/slot.h"

#include <cstddef>
#include <memory>

// Public headers of the C++ library being wrapped.
#include "rs_bindings_from_cc/test/golden/unsafe_types_transitive.h"

#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Wthread-safety-analysis"
#pragma clang diagnostic ignored "-Wdeprecated-declarations"

static_assert(CRUBIT_SIZEOF(struct PublicPointer) == 8);
static_assert(alignof(struct PublicPointer) == 8);
static_assert(CRUBIT_OFFSET_OF(p, struct PublicPointer) == 0);

extern "C" void __rust_thunk___ZN13PublicPointerC1Ev(
    struct PublicPointer* __this) {
  crubit::construct_at(__this);
}

static_assert(CRUBIT_SIZEOF(class PrivatePointer) == 8);
static_assert(alignof(class PrivatePointer) == 8);

extern "C" void __rust_thunk___ZN14PrivatePointerC1Ev(
    class PrivatePointer* __this) {
  crubit::construct_at(__this);
}

static_assert(CRUBIT_SIZEOF(struct TransitivePublicPointer) == 16);
static_assert(alignof(struct TransitivePublicPointer) == 8);
static_assert(CRUBIT_OFFSET_OF(pub, struct TransitivePublicPointer) == 0);
static_assert(CRUBIT_OFFSET_OF(priv, struct TransitivePublicPointer) == 8);

extern "C" void __rust_thunk___ZN23TransitivePublicPointerC1Ev(
    struct TransitivePublicPointer* __this) {
  crubit::construct_at(__this);
}

static_assert(CRUBIT_SIZEOF(struct DerivedFromPublicPointer) == 8);
static_assert(alignof(struct DerivedFromPublicPointer) == 8);

extern "C" void __rust_thunk___ZN24DerivedFromPublicPointerC1Ev(
    struct DerivedFromPublicPointer* __this) {
  crubit::construct_at(__this);
}

static_assert(CRUBIT_SIZEOF(struct IndirectlyDerivedFromPublicPointer) == 8);
static_assert(alignof(struct IndirectlyDerivedFromPublicPointer) == 8);

extern "C" void __rust_thunk___ZN34IndirectlyDerivedFromPublicPointerC1Ev(
    struct IndirectlyDerivedFromPublicPointer* __this) {
  crubit::construct_at(__this);
}

static_assert(CRUBIT_SIZEOF(struct NoPointer) == 4);
static_assert(alignof(struct NoPointer) == 4);
static_assert(CRUBIT_OFFSET_OF(i, struct NoPointer) == 0);

extern "C" void __rust_thunk___ZN9NoPointerC1Ev(struct NoPointer* __this) {
  crubit::construct_at(__this);
}

static_assert(CRUBIT_SIZEOF(struct DerivedFromNoPointer) == 4);
static_assert(alignof(struct DerivedFromNoPointer) == 4);

extern "C" void __rust_thunk___ZN20DerivedFromNoPointerC1Ev(
    struct DerivedFromNoPointer* __this) {
  crubit::construct_at(__this);
}

static_assert(CRUBIT_SIZEOF(union Union) == 4);
static_assert(alignof(union Union) == 4);
static_assert(CRUBIT_OFFSET_OF(i, union Union) == 0);
static_assert(CRUBIT_OFFSET_OF(f, union Union) == 0);

extern "C" void __rust_thunk___ZN5UnionC1Ev(union Union* __this) {
  crubit::construct_at(__this);
}

static_assert((int (*)(int*)) & ::DerefPointer);

extern "C" int __rust_thunk___Z18DerefPublicPointer13PublicPointer(
    struct PublicPointer* p) {
  return DerefPublicPointer(crubit::UnsafeTakeValue(p));
}

static_assert((int (*)(struct PublicPointer)) & ::DerefPublicPointer);

extern "C" int __rust_thunk___Z19DerefPrivatePointer14PrivatePointer(
    class PrivatePointer* p) {
  return DerefPrivatePointer(crubit::UnsafeTakeValue(p));
}

static_assert((int (*)(class PrivatePointer)) & ::DerefPrivatePointer);

extern "C" int
__rust_thunk___Z28DerefTransitivePublicPointer23TransitivePublicPointer(
    struct TransitivePublicPointer* p) {
  return DerefTransitivePublicPointer(crubit::UnsafeTakeValue(p));
}

static_assert((int (*)(struct TransitivePublicPointer)) &
              ::DerefTransitivePublicPointer);

extern "C" int
__rust_thunk___Z29DerefDerivedFromPublicPointer24DerivedFromPublicPointer(
    struct DerivedFromPublicPointer* p) {
  return DerefDerivedFromPublicPointer(crubit::UnsafeTakeValue(p));
}

static_assert((int (*)(struct DerivedFromPublicPointer)) &
              ::DerefDerivedFromPublicPointer);

extern "C" int
__rust_thunk___Z39DerefIndirectlyDerivedFromPublicPointer34IndirectlyDerivedFromPublicPointer(
    struct IndirectlyDerivedFromPublicPointer* p) {
  return DerefIndirectlyDerivedFromPublicPointer(crubit::UnsafeTakeValue(p));
}

static_assert((int (*)(struct IndirectlyDerivedFromPublicPointer)) &
              ::DerefIndirectlyDerivedFromPublicPointer);

extern "C" int __rust_thunk___Z24ReadDerivedFromNoPointer20DerivedFromNoPointer(
    struct DerivedFromNoPointer* p) {
  return ReadDerivedFromNoPointer(crubit::UnsafeTakeValue(p));
}

static_assert((int (*)(struct DerivedFromNoPointer)) &
              ::ReadDerivedFromNoPointer);

extern "C" int __rust_thunk___Z9ReadUnion5Union(union Union* u) {
  return ReadUnion(crubit::UnsafeTakeValue(u));
}

static_assert((int (*)(union Union)) & ::ReadUnion);

#pragma clang diagnostic pop
