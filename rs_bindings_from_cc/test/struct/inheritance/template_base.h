// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#ifndef THIRD_PARTY_CRUBIT_RS_BINDINGS_FROM_CC_TEST_STRUCT_INHERITANCE_TEMPLATE_BASE_H_
#define THIRD_PARTY_CRUBIT_RS_BINDINGS_FROM_CC_TEST_STRUCT_INHERITANCE_TEMPLATE_BASE_H_

#include <type_traits>
#include <utility>
#include <vector>

#include "support/annotations.h"

template <typename T>
struct HasSpecialTag {
  static constexpr bool value = false;
};

template <typename Derived>
class Base {
 public:
  int InheritedMethod() const { return value_; }
  void AddValue(int delta) { value_ += delta; }
  static Derived Make(int value) {
    Derived d;
    d.value_ = value;
    return d;
  }

  // Uninstantiable for Foo (Foo has no `nonexistent_field`): must be skipped
  // cleanly without failing the build.
  int UninstantiableMethod() const {
    return static_cast<const Derived*>(this)->nonexistent_field;
  }

  // C++20 constrained-out method: must be skipped without instantiating body.
  int ConstrainedUnsatisfied() const
    requires(HasSpecialTag<Derived>::value)
  {
    return static_cast<const Derived*>(this)->nonexistent_field;
  }

  // C++20 satisfied constrained method: must be bound and callable.
  int ConstrainedSatisfied() const
    requires(!HasSpecialTag<Derived>::value)
  {
    return value_ + 1;
  }

  // Classic SFINAE member function template: skipped safely without failing
  // instantiation.
  template <typename U = Derived,
            std::enable_if_t<HasSpecialTag<U>::value, int> = 0>
  int SfinaeMethod() const {
    return static_cast<const U*>(this)->nonexistent_field;
  }

  // Hidden friends are not members, so derived classes don't inherit them.
  friend int HiddenFriend(const Base& base) { return base.value_; }

 private:
  int PrivateUninstantiable() const {
    return static_cast<const Derived*>(this)->nonexistent_field;
  }

  int value_ = 42;
};

class Foo : public Base<Foo> {};

template <typename T>
class GenericBase {
 public:
  T GetDefault() const { return T{}; }
  int DoubleValue(int x) const { return x * 2; }
};

class Bar : public GenericBase<int> {};

class ConcreteGrandBase {
 public:
  int GrandMethod() const { return 100; }
};

template <typename T>
class OuterBase : public ConcreteGrandBase {
 public:
  int OuterMethod() const { return 200; }
};

template <typename T>
class MiddleBase : public OuterBase<T> {
 public:
  int MiddleMethod() const { return 300; }
};

class Leaf : public MiddleBase<Leaf> {};

namespace base {
namespace time_internal {

template <typename TimeType>
class TimeBase {
 public:
  bool is_null() const { return us_ == 0; }
  static TimeType FromInternalValue(int us) { return TimeType(us); }

 protected:
  explicit TimeBase(int us) : us_(us) {}
  int us_ = 0;
};

}  // namespace time_internal

class TimeTicks : public time_internal::TimeBase<TimeTicks> {
 public:
  TimeTicks() : TimeBase(0) {}
  explicit TimeTicks(int us) : TimeBase(us) {}
};

}  // namespace base

template <typename T>
class EarlyAliasedBase {
 public:
  int EarlyMethod() const { return 77; }
};

class EarlyDerived;
using EarlyBaseAlias = EarlyAliasedBase<EarlyDerived>;

class EarlyDerived : public EarlyAliasedBase<EarlyDerived> {};

template <typename T>
class AnnotatedDerived;

// Because of the constructor, Crubit imports `AnnotatedDerived<int>` while the
// import of its base class `BaseOfAnnotated<int>` is still in progress.
template <typename T>
class BaseOfAnnotated {
 public:
  BaseOfAnnotated() = default;
  explicit BaseOfAnnotated(const AnnotatedDerived<T>&) {}
  int BaseMethod() const { return 123; }
};

inline void UseBaseOfAnnotated(BaseOfAnnotated<int>) {}

// A derived class that is a template itself needs the annotation to inherit
// methods.
template <typename T>
class CRUBIT_ALWAYS_INSTANTIATE AnnotatedDerived : public BaseOfAnnotated<T> {
 public:
  int DerivedMethod() const { return 456; }
};

using AnnotatedDerivedInt = AnnotatedDerived<int>;

template <typename T>
struct FwdSpecBase;
template <>
struct FwdSpecBase<int>;
template <>
struct FwdSpecBase<int> {
  int GetFwdValue() const { return 9; }
};
struct FwdSpecDerived : public FwdSpecBase<int> {};

struct DerivedFromPair : public std::pair<int, int> {};
struct DerivedFromVector : public std::vector<int> {};

#endif  // THIRD_PARTY_CRUBIT_RS_BINDINGS_FROM_CC_TEST_STRUCT_INHERITANCE_TEMPLATE_BASE_H_
