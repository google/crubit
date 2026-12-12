// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

// Automatically @generated Rust bindings for the following C++ target:
// //rs_bindings_from_cc/test/global:global_lifetimes

#include "support/internal/cxx20_backports.h"
#include "support/internal/offsetof.h"
#include "support/internal/sizeof.h"
#include "support/internal/slot.h"

#include <cstddef>
#include <memory>

// Public headers of the C++ library being wrapped.
#include "rs_bindings_from_cc/test/global/global_lifetimes.h"

#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Wthread-safety-analysis"
#pragma clang diagnostic ignored "-Wdeprecated-declarations"

static_assert(CRUBIT_SIZEOF(struct IntRef) == 8);
static_assert(alignof(struct IntRef) == 8);
static_assert(CRUBIT_OFFSET_OF(p, struct IntRef) == 0);

extern "C" void __rust_thunk___ZN6IntRefC1Ev(struct IntRef* __this) {
  crubit::construct_at(__this);
}

static_assert((int (*)()) & ::GetExternSpanFront);

static_assert(CRUBIT_SIZEOF(class std::initializer_list<struct IntRef>) == 16);
static_assert(alignof(class std::initializer_list<struct IntRef>) == 8);

extern "C" void __rust_thunk__aff38f45__ZNSt16initializer_listI6IntRefEC1Ev(
    class std::initializer_list<struct IntRef>* __this) {
  crubit::construct_at(__this);
}

extern "C" struct IntRef const*
__rust_thunk__672657b4__ZNKSt16initializer_listI6IntRefE4dataEv(
    class std::initializer_list<struct IntRef> const* __this) {
  return __this->data();
}

static_assert(
    (struct IntRef const* (::std::initializer_list<struct IntRef>::*)() const) &
    ::std::initializer_list<struct IntRef>::data);

extern "C" size_t
__rust_thunk__570e9137__ZNKSt16initializer_listI6IntRefE4sizeEv(
    class std::initializer_list<struct IntRef> const* __this) {
  return __this->size();
}

static_assert((size_t (::std::initializer_list<struct IntRef>::*)() const) &
              ::std::initializer_list<struct IntRef>::size);

extern "C" bool
__rust_thunk__dc370ba8__ZNKSt16initializer_listI6IntRefE5emptyEv(
    class std::initializer_list<struct IntRef> const* __this) {
  return __this->empty();
}

static_assert((bool (::std::initializer_list<struct IntRef>::*)() const) &
              ::std::initializer_list<struct IntRef>::empty);

extern "C" struct IntRef const*
__rust_thunk__b816fe76__ZNKSt16initializer_listI6IntRefE5beginEv(
    class std::initializer_list<struct IntRef> const* __this) {
  return __this->begin();
}

static_assert(
    (struct IntRef const* (::std::initializer_list<struct IntRef>::*)() const) &
    ::std::initializer_list<struct IntRef>::begin);

extern "C" struct IntRef const*
__rust_thunk__73d4e7ea__ZNKSt16initializer_listI6IntRefE3endEv(
    class std::initializer_list<struct IntRef> const* __this) {
  return __this->end();
}

static_assert(
    (struct IntRef const* (::std::initializer_list<struct IntRef>::*)() const) &
    ::std::initializer_list<struct IntRef>::end);

static_assert(
    CRUBIT_SIZEOF(class std::initializer_list<class absl::Span<const int>>) ==
    16);
static_assert(
    alignof(class std::initializer_list<class absl::Span<const int>>) == 8);

extern "C" void
__rust_thunk__aff38f45__ZNSt16initializer_listIN4absl4SpanIKiEEEC1Ev(
    class std::initializer_list<class absl::Span<const int>>* __this) {
  crubit::construct_at(__this);
}

extern "C" class absl::Span<const int> const*
__rust_thunk__672657b4__ZNKSt16initializer_listIN4absl4SpanIKiEEE4dataEv(
    class std::initializer_list<class absl::Span<const int>> const* __this) {
  return __this->data();
}

static_assert((class absl::Span<const int> const* (
                  ::std::initializer_list<class absl::Span<const int>>::*)()
                   const) &
              ::std::initializer_list<class absl::Span<const int>>::data);

extern "C" size_t
__rust_thunk__570e9137__ZNKSt16initializer_listIN4absl4SpanIKiEEE4sizeEv(
    class std::initializer_list<class absl::Span<const int>> const* __this) {
  return __this->size();
}

static_assert(
    (size_t (::std::initializer_list<class absl::Span<const int>>::*)() const) &
    ::std::initializer_list<class absl::Span<const int>>::size);

extern "C" bool
__rust_thunk__dc370ba8__ZNKSt16initializer_listIN4absl4SpanIKiEEE5emptyEv(
    class std::initializer_list<class absl::Span<const int>> const* __this) {
  return __this->empty();
}

static_assert((bool (::std::initializer_list<class absl::Span<const int>>::*)()
                   const) &
              ::std::initializer_list<class absl::Span<const int>>::empty);

extern "C" class absl::Span<const int> const*
__rust_thunk__b816fe76__ZNKSt16initializer_listIN4absl4SpanIKiEEE5beginEv(
    class std::initializer_list<class absl::Span<const int>> const* __this) {
  return __this->begin();
}

static_assert((class absl::Span<const int> const* (
                  ::std::initializer_list<class absl::Span<const int>>::*)()
                   const) &
              ::std::initializer_list<class absl::Span<const int>>::begin);

extern "C" class absl::Span<const int> const*
__rust_thunk__73d4e7ea__ZNKSt16initializer_listIN4absl4SpanIKiEEE3endEv(
    class std::initializer_list<class absl::Span<const int>> const* __this) {
  return __this->end();
}

static_assert((class absl::Span<const int> const* (
                  ::std::initializer_list<class absl::Span<const int>>::*)()
                   const) &
              ::std::initializer_list<class absl::Span<const int>>::end);

static_assert(
    CRUBIT_SIZEOF(
        class std::reverse_iterator<class std::__wrap_iter<struct IntRef*>>) ==
    8);
static_assert(
    alignof(
        class std::reverse_iterator<class std::__wrap_iter<struct IntRef*>>) ==
    8);

extern "C" void
__rust_thunk__5ecfaf3d__ZNSt3__u16reverse_iteratorINS_11__wrap_iterIP6IntRefEEEC1Ev(
    class std::reverse_iterator<class std::__wrap_iter<struct IntRef*>>*
        __this) {
  crubit::construct_at(__this);
}

extern "C" void
__rust_thunk__41521ab8__ZNSt3__u16reverse_iteratorINS_11__wrap_iterIP6IntRefEEEC1ES4_(
    class std::reverse_iterator<class std::__wrap_iter<struct IntRef*>>* __this,
    class std::__wrap_iter<struct IntRef*>* __x) {
  crubit::construct_at(__this, crubit::UnsafeTakeValueOnConversion(__x));
}

extern "C" void
__rust_thunk__b71242d9__ZNKSt3__u16reverse_iteratorINS_11__wrap_iterIP6IntRefEEE4baseEv(
    class std::__wrap_iter<struct IntRef*>* __return,
    class std::reverse_iterator<class std::__wrap_iter<struct IntRef*>> const*
        __this) {
  new (__return) auto(__this->base());
}

static_assert(
    (class std::__wrap_iter<struct IntRef*> (
        ::std::reverse_iterator<class std::__wrap_iter<struct IntRef*>>::*)()
         const) &
    ::std::reverse_iterator<class std::__wrap_iter<struct IntRef*>>::base);

static_assert(CRUBIT_SIZEOF(class std::reverse_iterator<
                            class std::__wrap_iter<const struct IntRef*>>) ==
              8);
static_assert(alignof(class std::reverse_iterator<
                      class std::__wrap_iter<const struct IntRef*>>) == 8);

extern "C" void
__rust_thunk__5ecfaf3d__ZNSt3__u16reverse_iteratorINS_11__wrap_iterIPK6IntRefEEEC1Ev(
    class std::reverse_iterator<class std::__wrap_iter<const struct IntRef*>>*
        __this) {
  crubit::construct_at(__this);
}

extern "C" void
__rust_thunk__41521ab8__ZNSt3__u16reverse_iteratorINS_11__wrap_iterIPK6IntRefEEEC1ES5_(
    class std::reverse_iterator<class std::__wrap_iter<const struct IntRef*>>*
        __this,
    class std::__wrap_iter<const struct IntRef*>* __x) {
  crubit::construct_at(__this, crubit::UnsafeTakeValueOnConversion(__x));
}

extern "C" void
__rust_thunk__b71242d9__ZNKSt3__u16reverse_iteratorINS_11__wrap_iterIPK6IntRefEEE4baseEv(
    class std::__wrap_iter<const struct IntRef*>* __return,
    class std::reverse_iterator<
        class std::__wrap_iter<const struct IntRef*>> const* __this) {
  new (__return) auto(__this->base());
}

static_assert((class std::__wrap_iter<const struct IntRef*> (
                  ::std::reverse_iterator<
                      class std::__wrap_iter<const struct IntRef*>>::*)()
                   const) &
              ::std::reverse_iterator<
                  class std::__wrap_iter<const struct IntRef*>>::base);

static_assert(CRUBIT_SIZEOF(class std::reverse_iterator<class std::__wrap_iter<
                                const class absl::Span<const int>*>>) == 8);
static_assert(
    alignof(class std::reverse_iterator<
            class std::__wrap_iter<const class absl::Span<const int>*>>) == 8);

extern "C" void
__rust_thunk__5ecfaf3d__ZNSt3__u16reverse_iteratorINS_11__wrap_iterIPKN4absl4SpanIKiEEEEEC1Ev(
    class std::reverse_iterator<
        class std::__wrap_iter<const class absl::Span<const int>*>>* __this) {
  crubit::construct_at(__this);
}

extern "C" void
__rust_thunk__41521ab8__ZNSt3__u16reverse_iteratorINS_11__wrap_iterIPKN4absl4SpanIKiEEEEEC1ES8_(
    class std::reverse_iterator<
        class std::__wrap_iter<const class absl::Span<const int>*>>* __this,
    class std::__wrap_iter<const class absl::Span<const int>*>* __x) {
  crubit::construct_at(__this, crubit::UnsafeTakeValueOnConversion(__x));
}

extern "C" void
__rust_thunk__b71242d9__ZNKSt3__u16reverse_iteratorINS_11__wrap_iterIPKN4absl4SpanIKiEEEEE4baseEv(
    class std::__wrap_iter<const class absl::Span<const int>*>* __return,
    class std::reverse_iterator<
        class std::__wrap_iter<const class absl::Span<const int>*>> const*
        __this) {
  new (__return) auto(__this->base());
}

static_assert(
    (class std::__wrap_iter<const class absl::Span<const int>*> (
        ::std::reverse_iterator<
            class std::__wrap_iter<const class absl::Span<const int>*>>::*)()
         const) &
    ::std::reverse_iterator<
        class std::__wrap_iter<const class absl::Span<const int>*>>::base);

static_assert(
    CRUBIT_SIZEOF(class std::reverse_iterator<
                  class std::__wrap_iter<class absl::Span<const int>*>>) == 8);
static_assert(alignof(class std::reverse_iterator<
                      class std::__wrap_iter<class absl::Span<const int>*>>) ==
              8);

extern "C" void
__rust_thunk__5ecfaf3d__ZNSt3__u16reverse_iteratorINS_11__wrap_iterIPN4absl4SpanIKiEEEEEC1Ev(
    class std::reverse_iterator<
        class std::__wrap_iter<class absl::Span<const int>*>>* __this) {
  crubit::construct_at(__this);
}

extern "C" void
__rust_thunk__41521ab8__ZNSt3__u16reverse_iteratorINS_11__wrap_iterIPN4absl4SpanIKiEEEEEC1ES7_(
    class std::reverse_iterator<
        class std::__wrap_iter<class absl::Span<const int>*>>* __this,
    class std::__wrap_iter<class absl::Span<const int>*>* __x) {
  crubit::construct_at(__this, crubit::UnsafeTakeValueOnConversion(__x));
}

extern "C" void
__rust_thunk__b71242d9__ZNKSt3__u16reverse_iteratorINS_11__wrap_iterIPN4absl4SpanIKiEEEEE4baseEv(
    class std::__wrap_iter<class absl::Span<const int>*>* __return,
    class std::reverse_iterator<
        class std::__wrap_iter<class absl::Span<const int>*>> const* __this) {
  new (__return) auto(__this->base());
}

static_assert(
    (class std::__wrap_iter<class absl::Span<const int>*> (
        ::std::reverse_iterator<
            class std::__wrap_iter<class absl::Span<const int>*>>::*)() const) &
    ::std::reverse_iterator<
        class std::__wrap_iter<class absl::Span<const int>*>>::base);

static_assert(CRUBIT_SIZEOF(class std::reverse_iterator<const char*>) == 8);
static_assert(alignof(class std::reverse_iterator<const char*>) == 8);

extern "C" void __rust_thunk__5ecfaf3d__ZNSt3__u16reverse_iteratorIPKcEC1Ev(
    class std::reverse_iterator<const char*>* __this) {
  crubit::construct_at(__this);
}

extern "C" void __rust_thunk__41521ab8__ZNSt3__u16reverse_iteratorIPKcEC1ES2_(
    class std::reverse_iterator<const char*>* __this, char const* __x) {
  crubit::construct_at(__this, __x);
}

extern "C" char const*
__rust_thunk__b71242d9__ZNKSt3__u16reverse_iteratorIPKcE4baseEv(
    class std::reverse_iterator<const char*> const* __this) {
  return __this->base();
}

static_assert((char const* (::std::reverse_iterator<const char*>::*)() const) &
              ::std::reverse_iterator<const char*>::base);

static_assert(CRUBIT_SIZEOF(class std::reverse_iterator<const wchar_t*>) == 8);
static_assert(alignof(class std::reverse_iterator<const wchar_t*>) == 8);

extern "C" void __rust_thunk__5ecfaf3d__ZNSt3__u16reverse_iteratorIPKwEC1Ev(
    class std::reverse_iterator<const wchar_t*>* __this) {
  crubit::construct_at(__this);
}

static_assert(sizeof(class std::allocator<struct IntRef>) == 1);
static_assert(alignof(class std::allocator<struct IntRef>) == 1);

extern "C" void __rust_thunk__1bab353b__ZNSt3__u9allocatorI6IntRefEC1Ev(
    class std::allocator<struct IntRef>* __this) {
  crubit::construct_at(__this);
}

extern "C" struct IntRef*
__rust_thunk__7558e3ce__ZNSt3__u9allocatorI6IntRefE8allocateEm(
    class std::allocator<struct IntRef>* __this, size_t __n) {
  return __this->allocate(__n);
}

static_assert((struct IntRef * (::std::allocator<struct IntRef>::*)(size_t)) &
              ::std::allocator<struct IntRef>::allocate);

static_assert(sizeof(class std::allocator<class absl::Span<const int>>) == 1);
static_assert(alignof(class std::allocator<class absl::Span<const int>>) == 1);

extern "C" void
__rust_thunk__1bab353b__ZNSt3__u9allocatorIN4absl4SpanIKiEEEC1Ev(
    class std::allocator<class absl::Span<const int>>* __this) {
  crubit::construct_at(__this);
}

extern "C" class absl::Span<const int>*
__rust_thunk__7558e3ce__ZNSt3__u9allocatorIN4absl4SpanIKiEEE8allocateEm(
    class std::allocator<class absl::Span<const int>>* __this, size_t __n) {
  return __this->allocate(__n);
}

static_assert((class absl::Span<const int> *
               (::std::allocator<class absl::Span<const int>>::*)(size_t)) &
              ::std::allocator<class absl::Span<const int>>::allocate);

static_assert(CRUBIT_SIZEOF(class std::__wrap_iter<struct IntRef*>) == 8);
static_assert(alignof(class std::__wrap_iter<struct IntRef*>) == 8);

extern "C" void __rust_thunk__169210b5__ZNSt3__u11__wrap_iterIP6IntRefEC1Ev(
    class std::__wrap_iter<struct IntRef*>* __this) {
  crubit::construct_at(__this);
}

extern "C" void __rust_thunk__feb19302__ZNKSt3__u11__wrap_iterIP6IntRefEplEl(
    class std::__wrap_iter<struct IntRef*>* __return,
    class std::__wrap_iter<struct IntRef*> const* __this, ptrdiff_t __n) {
  new (__return) auto(__this->operator+(__n));
}

static_assert((class std::__wrap_iter<struct IntRef*> (
                  ::std::__wrap_iter<struct IntRef*>::*)(ptrdiff_t) const) &
              ::std::__wrap_iter<struct IntRef*>::operator+);

extern "C" class std::__wrap_iter<struct IntRef*>*
__rust_thunk__db52d2a4__ZNSt3__u11__wrap_iterIP6IntRefEpLEl(
    class std::__wrap_iter<struct IntRef*>* __this, ptrdiff_t __n) {
  return std::addressof(__this->operator+=(__n));
}

static_assert((class std::__wrap_iter<struct IntRef*> &
               (::std::__wrap_iter<struct IntRef*>::*)(ptrdiff_t)) &
              ::std::__wrap_iter<struct IntRef*>::operator+=);

extern "C" void __rust_thunk__f47f58b6__ZNKSt3__u11__wrap_iterIP6IntRefEmiEl(
    class std::__wrap_iter<struct IntRef*>* __return,
    class std::__wrap_iter<struct IntRef*> const* __this, ptrdiff_t __n) {
  new (__return) auto(__this->operator-(__n));
}

static_assert((class std::__wrap_iter<struct IntRef*> (
                  ::std::__wrap_iter<struct IntRef*>::*)(ptrdiff_t) const) &
              ::std::__wrap_iter<struct IntRef*>::operator-);

extern "C" class std::__wrap_iter<struct IntRef*>*
__rust_thunk__c8353da9__ZNSt3__u11__wrap_iterIP6IntRefEmIEl(
    class std::__wrap_iter<struct IntRef*>* __this, ptrdiff_t __n) {
  return std::addressof(__this->operator-=(__n));
}

static_assert((class std::__wrap_iter<struct IntRef*> &
               (::std::__wrap_iter<struct IntRef*>::*)(ptrdiff_t)) &
              ::std::__wrap_iter<struct IntRef*>::operator-=);

static_assert(CRUBIT_SIZEOF(class std::__wrap_iter<const struct IntRef*>) == 8);
static_assert(alignof(class std::__wrap_iter<const struct IntRef*>) == 8);

extern "C" void __rust_thunk__169210b5__ZNSt3__u11__wrap_iterIPK6IntRefEC1Ev(
    class std::__wrap_iter<const struct IntRef*>* __this) {
  crubit::construct_at(__this);
}

extern "C" void __rust_thunk__feb19302__ZNKSt3__u11__wrap_iterIPK6IntRefEplEl(
    class std::__wrap_iter<const struct IntRef*>* __return,
    class std::__wrap_iter<const struct IntRef*> const* __this, ptrdiff_t __n) {
  new (__return) auto(__this->operator+(__n));
}

static_assert((class std::__wrap_iter<const struct IntRef*> (
                  ::std::__wrap_iter<const struct IntRef*>::*)(ptrdiff_t)
                   const) &
              ::std::__wrap_iter<const struct IntRef*>::operator+);

extern "C" class std::__wrap_iter<const struct IntRef*>*
__rust_thunk__db52d2a4__ZNSt3__u11__wrap_iterIPK6IntRefEpLEl(
    class std::__wrap_iter<const struct IntRef*>* __this, ptrdiff_t __n) {
  return std::addressof(__this->operator+=(__n));
}

static_assert((class std::__wrap_iter<const struct IntRef*> &
               (::std::__wrap_iter<const struct IntRef*>::*)(ptrdiff_t)) &
              ::std::__wrap_iter<const struct IntRef*>::operator+=);

extern "C" void __rust_thunk__f47f58b6__ZNKSt3__u11__wrap_iterIPK6IntRefEmiEl(
    class std::__wrap_iter<const struct IntRef*>* __return,
    class std::__wrap_iter<const struct IntRef*> const* __this, ptrdiff_t __n) {
  new (__return) auto(__this->operator-(__n));
}

static_assert((class std::__wrap_iter<const struct IntRef*> (
                  ::std::__wrap_iter<const struct IntRef*>::*)(ptrdiff_t)
                   const) &
              ::std::__wrap_iter<const struct IntRef*>::operator-);

extern "C" class std::__wrap_iter<const struct IntRef*>*
__rust_thunk__c8353da9__ZNSt3__u11__wrap_iterIPK6IntRefEmIEl(
    class std::__wrap_iter<const struct IntRef*>* __this, ptrdiff_t __n) {
  return std::addressof(__this->operator-=(__n));
}

static_assert((class std::__wrap_iter<const struct IntRef*> &
               (::std::__wrap_iter<const struct IntRef*>::*)(ptrdiff_t)) &
              ::std::__wrap_iter<const struct IntRef*>::operator-=);

static_assert(
    CRUBIT_SIZEOF(class std::__wrap_iter<const class absl::Span<const int>*>) ==
    8);
static_assert(
    alignof(class std::__wrap_iter<const class absl::Span<const int>*>) == 8);

extern "C" void
__rust_thunk__169210b5__ZNSt3__u11__wrap_iterIPKN4absl4SpanIKiEEEC1Ev(
    class std::__wrap_iter<const class absl::Span<const int>*>* __this) {
  crubit::construct_at(__this);
}

extern "C" void
__rust_thunk__feb19302__ZNKSt3__u11__wrap_iterIPKN4absl4SpanIKiEEEplEl(
    class std::__wrap_iter<const class absl::Span<const int>*>* __return,
    class std::__wrap_iter<const class absl::Span<const int>*> const* __this,
    ptrdiff_t __n) {
  new (__return) auto(__this->operator+(__n));
}

static_assert(
    (class std::__wrap_iter<const class absl::Span<const int>*> (
        ::std::__wrap_iter<const class absl::Span<const int>*>::*)(ptrdiff_t)
         const) &
    ::std::__wrap_iter<const class absl::Span<const int>*>::operator+);

extern "C" class std::__wrap_iter<const class absl::Span<const int>*>*
__rust_thunk__db52d2a4__ZNSt3__u11__wrap_iterIPKN4absl4SpanIKiEEEpLEl(
    class std::__wrap_iter<const class absl::Span<const int>*>* __this,
    ptrdiff_t __n) {
  return std::addressof(__this->operator+=(__n));
}

static_assert(
    (class std::__wrap_iter<const class absl::Span<const int>*> &
     (::std::__wrap_iter<const class absl::Span<const int>*>::*)(ptrdiff_t)) &
    ::std::__wrap_iter<const class absl::Span<const int>*>::operator+=);

extern "C" void
__rust_thunk__f47f58b6__ZNKSt3__u11__wrap_iterIPKN4absl4SpanIKiEEEmiEl(
    class std::__wrap_iter<const class absl::Span<const int>*>* __return,
    class std::__wrap_iter<const class absl::Span<const int>*> const* __this,
    ptrdiff_t __n) {
  new (__return) auto(__this->operator-(__n));
}

static_assert(
    (class std::__wrap_iter<const class absl::Span<const int>*> (
        ::std::__wrap_iter<const class absl::Span<const int>*>::*)(ptrdiff_t)
         const) &
    ::std::__wrap_iter<const class absl::Span<const int>*>::operator-);

extern "C" class std::__wrap_iter<const class absl::Span<const int>*>*
__rust_thunk__c8353da9__ZNSt3__u11__wrap_iterIPKN4absl4SpanIKiEEEmIEl(
    class std::__wrap_iter<const class absl::Span<const int>*>* __this,
    ptrdiff_t __n) {
  return std::addressof(__this->operator-=(__n));
}

static_assert(
    (class std::__wrap_iter<const class absl::Span<const int>*> &
     (::std::__wrap_iter<const class absl::Span<const int>*>::*)(ptrdiff_t)) &
    ::std::__wrap_iter<const class absl::Span<const int>*>::operator-=);

static_assert(
    CRUBIT_SIZEOF(class std::__wrap_iter<class absl::Span<const int>*>) == 8);
static_assert(alignof(class std::__wrap_iter<class absl::Span<const int>*>) ==
              8);

extern "C" void
__rust_thunk__169210b5__ZNSt3__u11__wrap_iterIPN4absl4SpanIKiEEEC1Ev(
    class std::__wrap_iter<class absl::Span<const int>*>* __this) {
  crubit::construct_at(__this);
}

extern "C" void
__rust_thunk__feb19302__ZNKSt3__u11__wrap_iterIPN4absl4SpanIKiEEEplEl(
    class std::__wrap_iter<class absl::Span<const int>*>* __return,
    class std::__wrap_iter<class absl::Span<const int>*> const* __this,
    ptrdiff_t __n) {
  new (__return) auto(__this->operator+(__n));
}

static_assert(
    (class std::__wrap_iter<class absl::Span<const int>*> (
        ::std::__wrap_iter<class absl::Span<const int>*>::*)(ptrdiff_t) const) &
    ::std::__wrap_iter<class absl::Span<const int>*>::operator+);

extern "C" class std::__wrap_iter<class absl::Span<const int>*>*
__rust_thunk__db52d2a4__ZNSt3__u11__wrap_iterIPN4absl4SpanIKiEEEpLEl(
    class std::__wrap_iter<class absl::Span<const int>*>* __this,
    ptrdiff_t __n) {
  return std::addressof(__this->operator+=(__n));
}

static_assert(
    (class std::__wrap_iter<class absl::Span<const int>*> &
     (::std::__wrap_iter<class absl::Span<const int>*>::*)(ptrdiff_t)) &
    ::std::__wrap_iter<class absl::Span<const int>*>::operator+=);

extern "C" void
__rust_thunk__f47f58b6__ZNKSt3__u11__wrap_iterIPN4absl4SpanIKiEEEmiEl(
    class std::__wrap_iter<class absl::Span<const int>*>* __return,
    class std::__wrap_iter<class absl::Span<const int>*> const* __this,
    ptrdiff_t __n) {
  new (__return) auto(__this->operator-(__n));
}

static_assert(
    (class std::__wrap_iter<class absl::Span<const int>*> (
        ::std::__wrap_iter<class absl::Span<const int>*>::*)(ptrdiff_t) const) &
    ::std::__wrap_iter<class absl::Span<const int>*>::operator-);

extern "C" class std::__wrap_iter<class absl::Span<const int>*>*
__rust_thunk__c8353da9__ZNSt3__u11__wrap_iterIPN4absl4SpanIKiEEEmIEl(
    class std::__wrap_iter<class absl::Span<const int>*>* __this,
    ptrdiff_t __n) {
  return std::addressof(__this->operator-=(__n));
}

static_assert(
    (class std::__wrap_iter<class absl::Span<const int>*> &
     (::std::__wrap_iter<class absl::Span<const int>*>::*)(ptrdiff_t)) &
    ::std::__wrap_iter<class absl::Span<const int>*>::operator-=);

#pragma clang diagnostic pop
