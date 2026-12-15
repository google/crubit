// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

// Tests for recovery of nullability type information that is lost in the AST.

#include <memory>

#include "nullability_test.h"

template <typename T>
T Instance = {};
template <typename T>
struct StaticWrapper {
  constexpr static T Value = {};
};
template <typename T>
struct Wrapper {
  T Value = {};
  T get() { return Value; }
};

TEST void testDeclRefExpr() {
  nonnull(Instance<int *_Nonnull>);
  nonnull(StaticWrapper<int *_Nonnull>::Value);
}

TEST void testMemberExpr(Wrapper<int *_Nonnull> &W) {
  nonnull(W.Value);
  nonnull(W.get());

  struct Derived : Wrapper<char>, Wrapper<int *> {
  } D;
  unknown(D.Wrapper<int *_Nonnull>::Value);  // TODO(b/332558689): nonnull
}

TEST void testCXXTemporaryExpr() {
  type<Wrapper<int *_Null_unspecified>>(  // TODO(b/332562229): nonnull
      Wrapper<int *_Nonnull>{});
}

struct TemplateWrapper {
  template <typename T>
  T get();
};
TEST void testMemberTemplate(TemplateWrapper &s) {
  unknown(s.get<int *>());
  nonnull(s.get<int *_Nonnull>());
  nullable(s.get<int *_Nullable>());
}

namespace template_already_has_nullability {

template <typename T>
struct StaticWrapperAnnotated {
  constexpr static _Nonnull T Value = {};
};

struct Annotated {
  template <typename T>
  _Nonnull T get_nonnull();
  template <typename T>
  _Nullable T get_nullable();
};

TEST void testDeclRefExprAlreadyAnnotated() {
  nonnull(StaticWrapperAnnotated<int *>::Value);
  nonnull(StaticWrapperAnnotated<int *_Nonnull>::Value);
}

TEST void testMemberExprAlreadyAnnotated(Annotated &s) {
  nonnull(s.get_nonnull<int *>());
  nonnull(s.get_nonnull<int *_Nonnull>());
}

TEST void testMemberExprAlreadyAnnotatedConflict(Annotated &s) {
  // We may want to warn about such conflicts, but for now we pick the
  // annotation from the type (the outermost annotation).
  nullable(s.get_nullable<int *_Nonnull>());
}

TEST void testMemberExprAlreadyAnnotatedMultipleStars(Annotated &s) {
  nonnull(s.get_nonnull<int *_Nullable *_Nullable *_Nonnull>());
}

}  // namespace template_already_has_nullability

namespace variable_template {

template <class T>
T VarTempl = {};
TEST void testVariableTemplate() {
  type<int *_Nullable>(VarTempl<int *_Nullable>);
}

}  // namespace variable_template

namespace variable_template_explicit_specialization {

template <class T>
bool VarTempl = true;
template <>
int *VarTempl<int *> = nullptr;
TEST void testVariableTemplateExplicitSpecialization() {
  // The type of the specialized variable is unrelated to the template argument
  // type, so the type of the expression has unknown nullability.
  type<int *_Null_unspecified>(VarTempl<int *_Nullable>);
}

}  // namespace variable_template_explicit_specialization

namespace smart_pointer_resugaring {

TEST void testUniquePtrToRawPointer(
    _Nullable std::unique_ptr<int* _Nonnull> NullableOuterNonnullInner,
    _Nonnull std::unique_ptr<int* _Nullable> NonnullOuterNullableInner) {
  type<int* _Nonnull>(*NullableOuterNonnullInner);
  type<int* _Nonnull*>(NullableOuterNonnullInner.get());
  type<int* _Nonnull>(*NullableOuterNonnullInner.get());
  type<int* _Nonnull>(*(&NullableOuterNonnullInner)->get());
  type<int* _Nonnull>(*NullableOuterNonnullInner.release());

  type<int* _Nullable>(*NonnullOuterNullableInner);
  type<int* _Nullable*>(NonnullOuterNullableInner.get());
  type<int* _Nullable>(*NonnullOuterNullableInner.get());
  type<int* _Nullable>(*(&NonnullOuterNullableInner)->get());
  type<int* _Nullable>(*NonnullOuterNullableInner.release());
}

TEST void testSharedPtrToRawPointer(
    _Nullable std::shared_ptr<int* _Nonnull> NullableOuterNonnullInner,
    _Nonnull std::shared_ptr<int* _Nullable> NonnullOuterNullableInner) {
  type<int* _Nonnull>(*NullableOuterNonnullInner);
  type<int* _Nonnull*>(NullableOuterNonnullInner.get());
  type<int* _Nonnull>(*NullableOuterNonnullInner.get());

  type<int* _Nullable>(*NonnullOuterNullableInner);
  type<int* _Nullable*>(NonnullOuterNullableInner.get());
  type<int* _Nullable>(*NonnullOuterNullableInner.get());
}

TEST void testUniquePtrToMultiLevelPointer(
    _Nullable std::unique_ptr<int* _Nullable* _Nonnull> P1,
    _Nonnull std::unique_ptr<int* _Nonnull* _Nullable> P2) {
  type<int* _Nullable* _Nonnull>(*P1);
  type<int* _Nullable>(**P1);
  type<int* _Nonnull* _Nullable>(*P2);
  type<int* _Nonnull>(**P2);
}

TEST void testUniquePtrToWrapper(
    _Nullable std::unique_ptr<Wrapper<int* _Nonnull>> P1,
    _Nonnull std::unique_ptr<Wrapper<int* _Nullable>> P2) {
  type<int* _Nonnull>(P1->Value);
  type<int* _Nonnull>(P1->get());
  type<int* _Nonnull>((*P1).Value);

  type<int* _Nullable>(P2->Value);
  type<int* _Nullable>(P2->get());
  type<int* _Nullable>((*P2).Value);
}

TEST void testSmartPointerToSmartPointer(
    _Nullable std::unique_ptr<_Nonnull std::shared_ptr<int* _Nullable>> P1,
    _Nonnull std::unique_ptr<_Nullable std::shared_ptr<int* _Nonnull>> P2) {
  type<_Nonnull std::shared_ptr<int* _Nullable>>(*P1);
  type<int* _Nullable>(**P1);
  type<int* _Nullable>(*P1->get());

  type<_Nullable std::shared_ptr<int* _Nonnull>>(*P2);
  type<int* _Nonnull>(**P2);
  type<int* _Nonnull>(*P2->get());
}

template <typename T, typename U = int>
struct _Nullable CustomSmartPtr {
  using pointer = T*;
  static constexpr T StaticT = {};
  static constexpr U StaticU = {};

  T& operator*() const;
  pointer get() const;
  U getSecondArg() const;
};

TEST void testCustomSmartPtrDeclRefAndSecondArg(
    _Nullable CustomSmartPtr<int, int* _Nonnull> NonPointerFirstArg,
    _Nullable CustomSmartPtr<int* _Nonnull, int* _Nullable> TwoPointerArgs1,
    _Nonnull CustomSmartPtr<int* _Nullable, int* _Nonnull> TwoPointerArgs2) {
  using NonnullCustomSmartPtr = _Nonnull CustomSmartPtr<int* _Nullable>;
  type<int* _Nonnull>(CustomSmartPtr<int* _Nonnull>::StaticT);
  type<int* _Nullable>(NonnullCustomSmartPtr::StaticT);
  type<int* _Nonnull>(CustomSmartPtr<int, int* _Nonnull>::StaticU);
  type<int* _Nullable>(CustomSmartPtr<int* _Nonnull, int* _Nullable>::StaticU);

  type<int* _Nonnull>(NonPointerFirstArg.getSecondArg());
  type<int* _Nonnull>(*TwoPointerArgs1);
  type<int* _Nullable>(TwoPointerArgs1.getSecondArg());
  type<int* _Nullable>(*TwoPointerArgs2);
  type<int* _Nonnull>(TwoPointerArgs2.getSecondArg());
}

template <typename OuterT>
struct EnclosingTemplate {
  template <typename InnerT>
  struct NestedSmartPtr : public std::unique_ptr<InnerT> {
    InnerT getInner() const;
  };
};

TEST void testSmartPtrNestedInClassTemplate(
    EnclosingTemplate<int* _Nullable>::NestedSmartPtr<int* _Nonnull> P1,
    EnclosingTemplate<int* _Nonnull>::NestedSmartPtr<int* _Nullable> P2) {
  type<int* _Nonnull>(P1.getInner());
  type<int* _Nonnull>(*P1);
  type<int* _Nonnull>(*P1.get());

  type<int* _Nullable>(P2.getInner());
  type<int* _Nullable>(*P2);
  type<int* _Nullable>(*P2.get());
}

template <typename T>
struct _Nullable DerivedFromUniquePtr : public std::unique_ptr<T>{};

template <typename T>
struct NonSmartBase {
  T getT() const;
};

template <typename T>
struct _Nullable SmartDerivedFromNonSmartBase : public NonSmartBase<T> {
  using pointer = T*;
};

TEST void testDerivedSmartPointer(
    _Nullable DerivedFromUniquePtr<int* _Nonnull> P1,
    _Nonnull DerivedFromUniquePtr<int* _Nullable> P2,
    _Nullable SmartDerivedFromNonSmartBase<int* _Nonnull> P3,
    _Nonnull SmartDerivedFromNonSmartBase<int* _Nullable> P4) {
  type<int* _Nonnull>(*P1);
  type<int* _Nonnull>(*P1.get());

  type<int* _Nullable>(*P2);
  type<int* _Nullable>(*P2.get());

  type<int* _Nonnull>(P3.getT());
  type<int* _Nullable>(P4.getT());
}

template <typename T>
struct PrivatelyDerivedFromUniquePtr : private std::unique_ptr<T> {
  T getT() const;
};

struct NonRawPointerDeleter {
  struct pointer {};
};

TEST void testUnsupportedSmartPointerLikeTypes(
    PrivatelyDerivedFromUniquePtr<int* _Nonnull> PrivateNonnull,
    PrivatelyDerivedFromUniquePtr<int* _Nullable> PrivateNullable,
    std::unique_ptr<int* _Nonnull, NonRawPointerDeleter> NonRawDeleterNonnull,
    std::unique_ptr<int* _Nullable, NonRawPointerDeleter>
        NonRawDeleterNullable) {
  // Neither type is a supported smart pointer (`isSupportedSmartPointerType` is
  // false), so its specialization nullability vector has no leading
  // smart-pointer slot and resugaring starts at slot 0.
  type<int* _Nonnull>(PrivateNonnull.getT());
  type<int* _Nullable>(PrivateNullable.getT());
  type<int* _Nonnull>(*NonRawDeleterNonnull);
  type<int* _Nullable>(*NonRawDeleterNullable);
}

}  // namespace smart_pointer_resugaring
