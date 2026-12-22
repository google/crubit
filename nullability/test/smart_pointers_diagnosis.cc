// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

// Tests for diagnostics on smart pointers.

#include "nullability/test/check_diagnostics.h"
#include "gtest/gtest.h"

namespace clang::tidy::nullability {
namespace {

TEST(SmartPointerTest, Dereference) {
  EXPECT_TRUE(checkDiagnostics(R"cc(
#include <memory>
    void target() {
      *std::unique_ptr<int>();  // [[unsafe]]
      *std::make_unique<int>();
    }
  )cc"));
}

TEST(SmartPointerTest, ArrowOp) {
  EXPECT_TRUE(checkDiagnostics(R"cc(
#include <memory>
    struct S {
      int i = 0;
    };
    void target() {
      std::unique_ptr<S>()->i;  // [[unsafe]]
      std::make_unique<S>()->i;
    }
  )cc"));
}

TEST(SmartPointerTest, Subscript) {
  EXPECT_TRUE(checkDiagnostics(R"cc(
#include <memory>
    void target() {
      std::unique_ptr<int[]>()[0];  // [[unsafe]]
      std::make_unique<int[]>(1)[0];
    }
  )cc"));
}

TEST(SmartPointerTest, Assignment) {
  EXPECT_TRUE(checkDiagnostics(R"cc(
#include <memory>
    void target(_Nonnull std::unique_ptr<int> NonnullPtr,
                _Nullable std::unique_ptr<int> NullablePtr,
                std::unique_ptr<int> UnannotatedPtr) {
      NonnullPtr = std::make_unique<int>();
      NonnullPtr = nullptr;  // [[unsafe]]
      NullablePtr = nullptr;
      UnannotatedPtr = nullptr;
    }
  )cc"));
}

TEST(SmartPointerTest, ResetUniquePtr) {
  EXPECT_TRUE(checkDiagnostics(R"cc(
#include <memory>
    void target(_Nonnull std::unique_ptr<int> NonnullPtr,
                _Nullable std::unique_ptr<int> NullablePtr,
                std::unique_ptr<int> UnannotatedPtr) {
      NonnullPtr.reset();  // [[unsafe]]
      NullablePtr.reset();
      UnannotatedPtr.reset();

      (&NonnullPtr)->reset();  // [[unsafe]]
      (&NullablePtr)->reset();
      (&UnannotatedPtr)->reset();

      NonnullPtr.reset(nullptr);  // [[unsafe]]
      NullablePtr.reset(nullptr);
      UnannotatedPtr.reset(nullptr);

      NonnullPtr.reset(new int);
    }
  )cc"));
}

TEST(SmartPointerTest, ResetSharedPtr) {
  // `shared_ptr` has different `reset()` overloads than `unique_ptr`, so test
  // it too.
  EXPECT_TRUE(checkDiagnostics(R"cc(
#include <memory>
    void target(_Nonnull std::shared_ptr<int> NonnullPtr,
                _Nullable std::shared_ptr<int> NullablePtr,
                std::shared_ptr<int> UnannotatedPtr) {
      NonnullPtr.reset();  // [[unsafe]]
      NullablePtr.reset();
      UnannotatedPtr.reset();

      (&NonnullPtr)->reset();  // [[unsafe]]
      (&NullablePtr)->reset();
      (&UnannotatedPtr)->reset();

      // Cannot pass `nullptr` directly to `shared_ptr::reset()` because it is
      // not a pointer type.
      int *NullIntPtr = nullptr;
      NonnullPtr.reset(NullIntPtr);  // [[unsafe]]
      NullablePtr.reset(NullIntPtr);
      UnannotatedPtr.reset(NullIntPtr);

      NonnullPtr.reset(new int);
    }
  )cc"));
}

TEST(SmartPointerTest, FunctionParameters) {
  EXPECT_TRUE(checkDiagnostics(R"cc(
#include <memory>
    void TakeNonnull(_Nonnull std::shared_ptr<int>);
    void TakeNullable(_Nullable std::shared_ptr<int>);
    void TakeUnannotated(std::shared_ptr<int>);
    void target(_Nonnull std::shared_ptr<int> NonnullPtr,
                _Nullable std::shared_ptr<int> NullablePtr,
                std::shared_ptr<int> UnannotatedPtr) {
      TakeNonnull(std::shared_ptr<int>());  // [[unsafe]]
      TakeNonnull(NonnullPtr);
      TakeNonnull(NullablePtr);  // [[unsafe]]
      TakeNonnull(UnannotatedPtr);

      TakeNullable(std::shared_ptr<int>());
      TakeNullable(NonnullPtr);
      TakeNullable(NullablePtr);
      TakeNullable(UnannotatedPtr);

      TakeUnannotated(std::shared_ptr<int>());
      TakeUnannotated(NonnullPtr);
      TakeUnannotated(NullablePtr);
      TakeUnannotated(UnannotatedPtr);
    }
  )cc"));
}

TEST(SmartPointerTest, ConstructorParameters) {
  EXPECT_TRUE(checkDiagnostics(R"cc(
#include <memory>
    struct TakeNonnull {
      TakeNonnull(_Nonnull std::shared_ptr<int>);
    };
    struct TakeNullable {
      TakeNullable(_Nullable std::shared_ptr<int>);
    };
    struct TakeUnannotated {
      TakeUnannotated(std::shared_ptr<int>);
    };
    void target(_Nonnull std::shared_ptr<int> NonnullPtr,
                _Nullable std::shared_ptr<int> NullablePtr,
                std::shared_ptr<int> UnannotatedPtr) {
      TakeNonnull{std::shared_ptr<int>()};  // [[unsafe]]
      TakeNonnull{NonnullPtr};
      TakeNonnull{NullablePtr};  // [[unsafe]]
      TakeNonnull{UnannotatedPtr};

      TakeNullable{std::shared_ptr<int>()};
      TakeNullable{NonnullPtr};
      TakeNullable{NullablePtr};
      TakeNullable{UnannotatedPtr};

      TakeUnannotated{std::shared_ptr<int>()};
      TakeUnannotated{NonnullPtr};
      TakeUnannotated{NullablePtr};
      TakeUnannotated{UnannotatedPtr};
    }
  )cc"));
}

TEST(SmartPointerTest, ReturnValue_Nullable) {
  EXPECT_TRUE(checkDiagnostics(R"cc(
#include <memory>
    bool cond();
    _Nullable std::unique_ptr<int> target() {
      if (cond())
        return std::make_unique<int>(0);
      else
        return std::unique_ptr<int>();
    }
  )cc"));
}

TEST(SmartPointerTest, ReturnValue_Unknown) {
  EXPECT_TRUE(checkDiagnostics(R"cc(
#include <memory>
    bool cond();
    std::unique_ptr<int> target() {
      if (cond())
        return std::make_unique<int>(0);
      else
        return std::unique_ptr<int>();
    }
  )cc"));
}

TEST(SmartPointerTest, InitializeMemberWithNonnull) {
  EXPECT_TRUE(checkDiagnostics(R"cc(
#include <memory>
    struct target {
      target(_Nonnull std::shared_ptr<int> NonnullPtr)
          : NonnullMember(NonnullPtr),
            NullableMember(NonnullPtr),
            UnannotatedMember(NonnullPtr) {}
      _Nonnull std::shared_ptr<int> NonnullMember;
      _Nullable std::shared_ptr<int> NullableMember;
      std::shared_ptr<int> UnannotatedMember;
    };
  )cc"));
}

TEST(SmartPointerTest, InitializeMemberWithNullable) {
  EXPECT_TRUE(checkDiagnostics(R"cc(
#include <memory>
    struct target {
      target(_Nullable std::shared_ptr<int> NullablePtr)
          : NonnullMember(NullablePtr),  // [[unsafe]]
            NullableMember(NullablePtr),
            UnannotatedMember(NullablePtr) {
      // We get a warning on the following line because the constructor leaves
      // `NonnullMember` in a null state.
      /* [[unsafe]] */ }
      _Nonnull std::shared_ptr<int> NonnullMember;
      _Nullable std::shared_ptr<int> NullableMember;
      std::shared_ptr<int> UnannotatedMember;
    };
  )cc"));
}

TEST(SmartPointerTest, InitializeMemberWithUnannotated) {
  EXPECT_TRUE(checkDiagnostics(R"cc(
#include <memory>
    struct target {
      target(std::shared_ptr<int> UnannotatedPtr)
          : NonnullMember(UnannotatedPtr),
            NullableMember(UnannotatedPtr),
            UnannotatedMember(UnannotatedPtr) {}
      _Nonnull std::shared_ptr<int> NonnullMember;
      _Nullable std::shared_ptr<int> NullableMember;
      std::shared_ptr<int> UnannotatedMember;
    };
  )cc"));
}

TEST(SmartPointerTest, AccessSmartPointerReturnedByReference) {
  // This is a repro for an assertion failure.
  EXPECT_TRUE(checkDiagnostics(R"cc(
#include <memory>
    struct S {
      void f();
    };
    // The `const` is important for the repro (so that the AST at the callsite
    // below doesn't contain an `ImplicitCastExpr` to remove the const).
    const _Nonnull std::unique_ptr<S>& ReturnNonnull();
    const _Nullable std::unique_ptr<S>& ReturnNullable();
    const std::unique_ptr<S>& ReturnUnannotated();
    void target() {
      ReturnNonnull()->f();
      ReturnNullable()->f();  // [[unsafe]]
      ReturnUnannotated()->f();
    }
  )cc"));
}

TEST(SmartPointerTest, AccessSmartPointerReturnedByPointerAlias) {
  // This is a crash repro.
  EXPECT_TRUE(checkDiagnostics(R"cc(
#include <memory>

    // When checking whether the base of a `->` member expression is a
    // pointer-to-smart-pointer, it used to be that we didn't canonicalize the
    // type. This test wraps such a return type in a type alias, which used to
    // cause a crash. The `const` is important because, without it, the AST
    // contains an `ImplicitCastExpr` that adds a `const`, desugaring the type
    // in the process.
    template <typename T>
    using Alias = T;
    Alias<const std::unique_ptr<int> *> getPtr();
    void target() { *getPtr()->get(); }
  )cc"));
}

TEST(SmartPointerTest, SmartPointerFlowSensitive) {
  // Simple flow-sensitive test with a smart pointer.
  // This is a repro for a false positive that we used to encounter in C++20
  // mode.
  EXPECT_TRUE(checkDiagnostics(R"cc(
#include <memory>
    void target(_Nullable std::shared_ptr<int> NullablePtr) {
      *NullablePtr;  // [[unsafe]]
      if (NullablePtr != nullptr) *NullablePtr;
    }
  )cc"));
}

TEST(SmartPointerTest, SimpleIfFpRepro) {
  // This is a repro for a false positive.
  EXPECT_TRUE(checkDiagnostics(R"cc(
#include <memory>
    bool cond();

    void target() {
      std::shared_ptr<int> p;
      while (cond()) {
        if (p != nullptr) {
          *p;  // False positive here
        } else {
          p = std::make_shared<int>();
        }
        if (cond()) continue;
        p.reset();
      }
    }
  )cc"));
}

TEST(SmartPointerTest, NestedPointersArrowOperatorOnInner) {
  // This is a crash repro.
  EXPECT_TRUE(checkDiagnostics(R"cc(
#include <memory>

    struct S {
      int i;
    };

    void target() {
      // The `const` is important because, without it, the AST for the arrow
      // access contains an `ImplicitCastExpr` that adds a `const` and is seen
      // as a smart pointer expression that initializes null state for the inner
      // smart pointer.
      std::unique_ptr<const std::unique_ptr<S>> p = nullptr;

      (void)(*p)->i;  // [[unsafe]]
    }
  )cc"));
}

TEST(SmartPointerTest, ConstructSmartPointerFromTemporarySmartPointer) {
  // This is a crash repro.
  EXPECT_TRUE(checkDiagnostics(R"cc(
    struct _Nullable OtherS {
      using pointer = char *;
    };

    struct _Nullable S {
      using pointer = bool *;

      // S needs to be constructed by value from another smart pointer,
      // otherwise, didn't crash.
      explicit S(OtherS) {}
    };

    void target() { S{OtherS()}; }
  )cc"));
}

TEST(SmartPointerTest, ConditionalSmartPointer) {
  // This is a crash repro.
  EXPECT_TRUE(checkDiagnostics(R"cc(
#include <memory>

    void takesNonnull(_Nonnull std::unique_ptr<int> a);

    void target(bool b) {
      takesNonnull(b ? nullptr  // [[unsafe]]
                     : std::make_unique<int>());
    }
  )cc"));
}

TEST(SmartPointerTest, MovedFromNonnullSmartPointer) {
  EXPECT_TRUE(checkDiagnostics(R"cc(
#include <memory>
#include <utility>
    struct S {
      int i;
    };
    void target(_Nonnull std::unique_ptr<S> NonnullPtr) {
      // Moving from a nonnull smart pointer is legal.
      std::unique_ptr<S> Local = std::move(NonnullPtr);

      // Moving from a moved-from nonnull smart pointer is not legal.
      // This also serves as a more general test that passing a moved-from
      // nonnull smart pointer as an argument is always disallowed, even if
      // the parameter is not annotated nonnull.
      Local = std::move(NonnullPtr);  // [[unsafe]]

      // Calling any member function or operator on a moved-from nonnull
      // smart pointer is not legal, with two exceptions:
      // - operator=
      // - reset() (non-`nullptr_t` overload)
      // We don't test all member functions and operators exhaustively, but we
      // test a few to satisfy ourselves that we have the necessary generality.
      NonnullPtr.get();  // [[unsafe]]
      // Do a test with a pointer receiver.
      (&NonnullPtr)->get();       // [[unsafe]]
      NonnullPtr.release();       // [[unsafe]]
      NonnullPtr.reset(nullptr);  // [[unsafe]]
      *NonnullPtr;                // [[unsafe]]
      NonnullPtr->i;              // [[unsafe]]
      NonnullPtr == nullptr;      // [[unsafe]]
      nullptr == NonnullPtr;      // [[unsafe]]
      // Test `operator bool`.
      if (NonnullPtr)  // [[unsafe]]
        ;

      // Assigning to a moved-from nonnull smart pointer is legal.
      // Make sure that we also allow this if the left-hand side contains
      // additional nodes such as parentheses or casts.
      NonnullPtr = std::make_unique<S>();
      Local = std::move(NonnullPtr);
      (NonnullPtr) = std::make_unique<S>();
      Local = std::move(NonnullPtr);
      static_cast<std::unique_ptr<S> &>(NonnullPtr) = std::make_unique<S>();

      // Calling non-nullptr reset() on a moved-from nonnull smart pointer is
      // legal.
      Local = std::move(NonnullPtr);
      NonnullPtr.reset(new S());
      Local = std::move(NonnullPtr);
      (NonnullPtr).reset(new S());
      Local = std::move(NonnullPtr);
      static_cast<std::unique_ptr<S> &>(NonnullPtr).reset(new S());
    }
  )cc"));
}

TEST(SmartPointerTest, UserDefinedSmartPointer) {
  // This is a regression test for a false negative where we were not issuing
  // diagnostics on user-defined smart pointer types when the smart pointer type
  // did not have a `pointer` or `element_type` type alias.
  EXPECT_TRUE(checkDiagnostics(R"cc(
    template <class T>
    struct _Nullable MySmartPtr {
      // The false negative happens whether or not we have this deprecated
      // tag in place.
      using absl_nullability_compatible = void;
    };
    _Nonnull MySmartPtr<int> target(_Nullable MySmartPtr<int> p) {
      return p;  // [[unsafe]]
    }
  )cc"));
}

TEST(SmartPointerTest, UserDefinedSmartPointerComplexAssignmentOperator) {
  // This is a regression test for a crash involving an operator= where
  // - the LHS is a smart pointer without `pointer` or `element_type` type
  // aliases.
  // - the RHS is not a smart pointer
  EXPECT_TRUE(checkDiagnostics(R"cc(
    struct OtherType {};

    template <class T>
    struct _Nullable MySmartPtr {
      MySmartPtr& operator=(const OtherType& other);
    };

    void target(OtherType& other) {
      _Nonnull MySmartPtr<int> p;  // [[unsafe]]
      p = other;
    }
  )cc"));
}

TEST(SmartPointerTest, DereferenceViaNonMemberStar) {
  EXPECT_TRUE(checkDiagnostics(R"cc(
#include <memory>
#include <utility>
    template <class T>
    struct _Nullable MySmartPtr {
      using pointer = T*;
    };

    // A bit unusual, but one can define a non-member operator*.
    template <typename T>
    static T& operator*(MySmartPtr<T> P);

    void target() {
      MySmartPtr<int> Null;
      *Null;  // [[unsafe]]
    }
  )cc"));
}

TEST(SmartPointerTest, ArrowOperatorReturnsPointerThatNeedsNullState) {
  EXPECT_TRUE(checkDiagnostics(R"cc(
    // Take by reference to avoid an implicit cast of the argument to rvalue.
    void bar(int *_Nonnull &A) {}

    class _Nullable CustomSmartIntPtr {
      using pointer = int *;
      int *P;

     public:
      void target() {
        // We used to crash when requesting the null state for `P` here, which
        // is implicitly accessed via the arrow operator.
        bar(P);
      }
    };
  )cc"));
}

TEST(SmartPointerTest, UnusualSmartPointerTypes) {
  // This smart pointer type is unusual in that expects its template argument to
  // be the underlying pointer type, rather than the type that the underlying
  // smart pointer points to.
  // Smart pointers that are "unusual" in this way should define a `pointer`
  // type alias to make it clear what the underlying pointer type is, but if
  // they omit this, we shouldn't crash.
  EXPECT_TRUE(checkDiagnostics(R"cc(
#include <type_traits>

    template <class T>
    class _Nullable UnusualSmartPointer {
     public:
      T operator->() const;
      std::remove_pointer_t<T> operator*() const;
      T get() const;
      T release();
    };

    struct S {
      void nonConstMemberFunction();
    };

    void target() {
      // We'll interpret the default constructor as initializing the smart
      // pointer to nullptr.
      // So we know at least (*ptr) is dereferencing a nullptr.
      // For the other expressions, without the `pointer` type alias, our guess
      // for the underlying pointer type is incorrect, so we bail out.
      UnusualSmartPointer<S *> ptr;
      (*ptr).nonConstMemberFunction();  // [[unsafe]]
      ptr->nonConstMemberFunction();
      ptr.get()->nonConstMemberFunction();
      ptr.release()->nonConstMemberFunction();
    }
  )cc"));
}

TEST(SmartPointerTest, OperatorStarReturnsPointer) {
  // This smart pointer type is unusual in that `operator*` returns a pointer
  // (while standard smart pointers like `std::unique_ptr` return a reference to
  // the pointee)
  EXPECT_TRUE(checkDiagnostics(R"cc(
    template <class T>
    class _Nullable UnusualSmartPointer {
      using pointer = T*;

     public:
      T* operator*() const;
    };

    struct S {
      void nonConstMemberFunction();
    };

    void target(UnusualSmartPointer<S> ptr) { (*ptr)->nonConstMemberFunction(); }
  )cc"));
}

TEST(SmartPointerTest, DerivedFromSmartPointerTemplateInstantiation) {
  // This is a crash repro. We did not recognize `target` as a smart pointer
  // type because we did not check the template argument of the smart pointer
  // base class, and it had no other indication of the underlying raw pointer
  // type.
  EXPECT_TRUE(checkDiagnostics(R"cc(
    template <typename Handle>
    class _Nullable SmartPtr {
     public:
      SmartPtr(SmartPtr &&) noexcept;
    };

    // Public inheritance or private inheritance doesn't matter.
    struct target : SmartPtr<int *> {
      target(target &&Other)
          // The built-in transfer function running over the implicit
          // CXXConstructExpr in the initializer expression would crash when
          // trying to copy the synthetic smart pointer field from the source
          // RecordStorageLocation. The assignment of the result object location
          // for the derived class to be the result object location for the
          // base-class-typed initializer expression was removing the synthetic
          // field because the derived class was not seen as a smart pointer and
          // did not have the synthetic field.
          : target::SmartPtr(static_cast<target::SmartPtr &&>(Other)) {}
    };
  )cc"));
}

TEST(SmartPointerTest, NonnullSmartPointerFieldMovedFromAtExit) {
  EXPECT_TRUE(checkDiagnostics(R"cc(
#include <memory>
    struct SomeResource {};
    class A {
     public:
      void target() {
        std::unique_ptr<SomeResource> some_resource = std::move(some_resource_);
      /* [[unsafe]] */ }

     private:
      _Nonnull std::unique_ptr<SomeResource> some_resource_;
    };
  )cc"));
}

TEST(SmartPointerTest, NonnullSmartPointerFieldNotMovedFromAtExit) {
  EXPECT_TRUE(checkDiagnostics(R"cc(
#include <memory>
    struct SomeResource {};
    class A {
     public:
      void target() {
        // The function doesn't move from the nonnull smart pointer field (in
        // fact, it doesn't even access it), so this is fine.
        // This also tests that the analysis doesn't try to access the field
        // when it isn't modeled.
      }

     private:
      _Nonnull std::unique_ptr<SomeResource> some_resource_;
    };
  )cc"));
}

TEST(SmartPointerTest,
     NonnullSmartPointerFieldMovedFromThenResetToNonnullAtExit) {
  EXPECT_TRUE(checkDiagnostics(R"cc(
#include <memory>
    struct SomeResource {};
    class A {
     public:
      void target() {
        // It's permissible to move from the nonnull smart pointer field during
        // execution of the method, as long as it is reset to a nonnull state
        // before exiting the method.
        std::unique_ptr<SomeResource> some_resource = std::move(some_resource_);
        some_resource_ = std::make_unique<SomeResource>();
      }

     private:
      _Nonnull std::unique_ptr<SomeResource> some_resource_;
    };
  )cc"));
}

TEST(SmartPointerTest, NonnullSmartPointerFieldMovedFromAtDestructorExit) {
  EXPECT_TRUE(checkDiagnostics(R"cc(
#include <memory>
    struct SomeResource {};
    class target {
     public:
      ~target() {
        // Don't warn if the nonnull smart pointer field is moved from at
        // destructor exit, because it's not possible to access the field after
        // this point.
        std::unique_ptr<SomeResource> some_resource = std::move(some_resource_);
      }

     private:
      _Nonnull std::unique_ptr<SomeResource> some_resource_;
    };
  )cc"));
}

TEST(SmartPointerTest, NullableSmartPointerFieldMovedFromAtExit) {
  EXPECT_TRUE(checkDiagnostics(R"cc(
#include <memory>
    struct SomeResource {};
    class A {
     public:
      void target() {
        // `some_resource_` is nullable, so it's fine for it to be in the
        // moved-from state when this member function exits.
        std::unique_ptr<SomeResource> some_resource = std::move(some_resource_);
      }

     private:
      _Nullable std::unique_ptr<SomeResource> some_resource_;
    };
  )cc"));
}

TEST(SmartPointerTest, DerivedSmartPointerWithPointerTemplateArg) {
  // b/484337262
  EXPECT_TRUE(checkDiagnostics(R"cc(
#include <memory>
    template <typename T>
    class _Nullable UniqueHandle
        : public std::unique_ptr<std::remove_pointer_t<T>> {
      using std::unique_ptr<std::remove_pointer_t<T>>::unique_ptr;
    };

    struct FooBar {
      int x;
    };

    int target() {
      UniqueHandle<FooBar*> p;
      (void)p.get()->x;  // [[unsafe]]
      (void)p->x;        // [[unsafe]]
    }
  )cc"));
}

TEST(SmartPointerTest,
     NonnullSmartPointerFieldMovedFromInRValueRefQualifiedMethod) {
  EXPECT_TRUE(checkDiagnostics(R"cc(
#include <memory>
    struct SomeResource {};
    class A {
     public:
      void target() && {
        std::unique_ptr<SomeResource> some_resource = std::move(some_resource_);
      }

     private:
      _Nonnull std::unique_ptr<SomeResource> some_resource_;
    };
  )cc"));
}

TEST(SmartPointerTest,
     NonnullSmartPointerFieldNullableAtDestructorEntryViaRValueRefMethod) {
  EXPECT_TRUE(checkDiagnostics(R"cc(
#include <memory>
    struct SomeResource {};
    class target {
     public:
      void Finalize() && {
        std::unique_ptr<SomeResource> some_resource = std::move(some_resource_);
      }
      ~target() {
        // An `&&`-qualified method may have moved from `some_resource_`
        // (leaving it null) before destruction, so dereferencing it here is
        // unsafe.
        *some_resource_;  // [[unsafe]]
      }

     private:
      _Nonnull std::unique_ptr<SomeResource> some_resource_;
    };
  )cc"));
}

TEST(SmartPointerTest,
     NonnullSmartPointerFieldNullableAtDestructorEntryViaMoveConstructor) {
  EXPECT_TRUE(checkDiagnostics(R"cc(
#include <memory>
    struct SomeResource {};
    class target {
     public:
      target(target&&) = default;
      ~target() {
        // A move constructor may have moved from `some_resource_` (leaving it
        // null) before destruction, so dereferencing it here is unsafe.
        *some_resource_;  // [[unsafe]]
      }

     private:
      _Nonnull std::unique_ptr<SomeResource> some_resource_;
    };
  )cc"));
}

TEST(SmartPointerTest,
     NonnullSmartPointerFieldNullableAtDestructorEntryViaMoveAssignment) {
  EXPECT_TRUE(checkDiagnostics(R"cc(
#include <memory>
    struct SomeResource {};
    class target {
     public:
      target& operator=(target&&) = default;
      ~target() {
        // A move assignment operator may have moved from `some_resource_`
        // (leaving it null) before destruction, so dereferencing it here is
        // unsafe.
        *some_resource_;  // [[unsafe]]
      }

     private:
      _Nonnull std::unique_ptr<SomeResource> some_resource_;
    };
  )cc"));
}

TEST(SmartPointerTest,
     NonnullSmartPointerFieldNotNullableAtDtorEntryViaConstRValueRefMethod) {
  EXPECT_TRUE(checkDiagnostics(R"cc(
#include <memory>
    struct SomeResource {};
    class target {
     public:
      void Finalize() const&& {}
      ~target() {
        // const-&& qualified method does not make the class movable-from, so
        // `some_resource_` is still nonnull at destructor entry and
        // dereferencing it is safe.
        *some_resource_;
      }

     private:
      _Nonnull std::unique_ptr<SomeResource> some_resource_;
    };
  )cc"));
}

TEST(SmartPointerTest,
     NonnullSmartPointerFieldNonnullAtDestructorEntryWhenClassNotMovable) {
  EXPECT_TRUE(checkDiagnostics(R"cc(
#include <memory>
    struct SomeResource {};
    class target {
     public:
      ~target() {
        // This class is not movable: it declares no move operations, and its
        // user-declared destructor suppresses the implicit move constructor and
        // move assignment operator. So `some_resource_` cannot have been moved
        // from, is still nonnull at destructor entry, and dereferencing it is
        // safe.
        *some_resource_;
      }

     private:
      _Nonnull std::unique_ptr<SomeResource> some_resource_;
    };
  )cc"));
}

TEST(SmartPointerTest,
     NonnullSmartPointerFieldNonnullAtDestructorEntryWhenMoveOperatorsDeleted) {
  EXPECT_TRUE(checkDiagnostics(R"cc(
#include <memory>
    struct SomeResource {};
    class target {
     public:
      target(target&&) = delete;
      target& operator=(target&&) = delete;
      ~target() {
        // The move operations are explicitly deleted, so the object cannot be
        // moved from; `some_resource_` is still nonnull at destructor entry and
        // dereferencing it is safe.
        *some_resource_;
      }

     private:
      _Nonnull std::unique_ptr<SomeResource> some_resource_;
    };
  )cc"));
}

TEST(SmartPointerTest,
     NonnullSmartPointerFieldNullableAtDestructorEntryCanBeNullChecked) {
  EXPECT_TRUE(checkDiagnostics(R"cc(
#include <memory>
    struct SomeResource {};
    class target {
     public:
      target(target&&) = default;
      ~target() {
        // At destructor entry the field is modeled as an ordinary nullable
        // smart pointer (not "moved-from poisoned"), so it can be null-checked
        // and used defensively during cleanup.
        if (some_resource_) *some_resource_;  // Safe: narrowed to nonnull.
        // An unchecked dereference is still unsafe, because the field may have
        // been moved from before destruction.
        *some_resource_;  // [[unsafe]]
      }

     private:
      _Nonnull std::unique_ptr<SomeResource> some_resource_;
    };
  )cc"));
}

TEST(SmartPointerTest,
     NonnullSmartPointerFieldNullableAtDestructorEntryViaConsumingMethod) {
  EXPECT_TRUE(checkDiagnostics(R"cc(
#include <memory>
    struct SomeResource {};
    class target {
     public:
      // Consumes `src`, potentially moving out its members. Even though this
      // class declares no move constructor or move assignment operator (the
      // user-declared destructor suppresses the implicit ones), an object may
      // still be moved-from via this method, so `some_resource_` may be null at
      // destructor entry.
      void Append(target&& src);
      ~target() {
        *some_resource_;  // [[unsafe]]
      }

     private:
      _Nonnull std::unique_ptr<SomeResource> some_resource_;
    };
  )cc"));
}

TEST(SmartPointerTest,
     NonnullSmartPointerFieldNonnullAtDestructorEntryWithConstRefParamMethod) {
  EXPECT_TRUE(checkDiagnostics(R"cc(
#include <memory>
    struct SomeResource {};
    class target {
     public:
      // A method taking a const lvalue reference (not an rvalue reference) does
      // not consume its argument, so it does not make the class movable-from.
      void MergeFrom(const target& src);
      ~target() {
        *some_resource_;  // Safe: class is not movable-from.
      }

     private:
      _Nonnull std::unique_ptr<SomeResource> some_resource_;
    };
  )cc"));
}

TEST(
    SmartPointerTest,
    NonnullSmartPointerFieldNonnullAtDestructorEntryWithConstRValueRefParamMethod) {
  EXPECT_TRUE(checkDiagnostics(R"cc(
#include <memory>
    struct SomeResource {};
    class target {
     public:
      // A `const target&&` parameter cannot be moved from, so it does not make
      // the class movable-from.
      void Consume(const target&& src);
      ~target() {
        *some_resource_;  // Safe: class is not movable-from.
      }

     private:
      _Nonnull std::unique_ptr<SomeResource> some_resource_;
    };
  )cc"));
}

TEST(SmartPointerTest,
     NonnullSmartPointerFieldNullableAtDestructorEntryViaArrow) {
  EXPECT_TRUE(checkDiagnostics(R"cc(
#include <memory>
    struct SomeResource {
      int x;
    };
    class target {
     public:
      target(target&&) = default;
      ~target() {
        // Test that we handle more complex "->"" expressions that aren't just
        // MemberExpr: some_resource_->x lowers to
        // some_resource_.operator->()->x.
        some_resource_->x;  // [[unsafe]]
      }

     private:
      _Nonnull std::unique_ptr<SomeResource> some_resource_;
    };
  )cc"));
}

TEST(SmartPointerTest,
     NonnullConstSmartPointerFieldNonnullAtDestructorEntryInMovableClass) {
  EXPECT_TRUE(checkDiagnostics(R"cc(
#include <memory>
    struct SomeResource {};
    class target {
     public:
      void Finalize() && {}
      ~target() {
        // `const_resource_` is `const`, so it is never moved from (a defaulted
        // move copies it, and an `&&`-qualified method cannot reassign it); it
        // remains nonnull at destructor entry, so dereferencing it is safe.
        *const_resource_;
        // The non-const sibling may have been moved from, so dereferencing it
        // is unsafe.
        *movable_resource_;  // [[unsafe]]
      }

     private:
      _Nonnull const std::unique_ptr<SomeResource> const_resource_;
      _Nonnull std::unique_ptr<SomeResource> movable_resource_;
    };
  )cc"));
}

TEST(SmartPointerTest, NonnullSmartPointerFieldSetToNullInDestructor) {
  EXPECT_TRUE(checkDiagnostics(R"cc(
#include <memory>
#include <utility>
    struct SomeResource {};
    class target {
     public:
      ~target() {
        // Destructors may set nonnull fields to null, e.g. to control teardown
        // order: the fields can't be accessed after the destructor exits.
        unique_reset_.reset();
        unique_reset_nullptr_.reset(nullptr);
        this->unique_assign_nullptr_ = nullptr;
        unique_move_assign_ = std::move(nullable_);
        shared_reset_.reset();
        shared_assign_ = std::shared_ptr<SomeResource>();
      }

     private:
      _Nonnull std::unique_ptr<SomeResource> unique_reset_;
      _Nonnull std::unique_ptr<SomeResource> unique_reset_nullptr_;
      _Nonnull std::unique_ptr<SomeResource> unique_assign_nullptr_;
      _Nonnull std::unique_ptr<SomeResource> unique_move_assign_;
      _Nullable std::unique_ptr<SomeResource> nullable_;
      _Nonnull std::shared_ptr<SomeResource> shared_reset_;
      _Nonnull std::shared_ptr<SomeResource> shared_assign_;
    };
  )cc"));
}

TEST(SmartPointerTest,
     NonnullSmartPointerFieldDereferencedAfterResetInDestructor) {
  EXPECT_TRUE(checkDiagnostics(R"cc(
#include <memory>
    struct SomeResource {};
    class target {
     public:
      ~target() {
        some_resource_.reset();
        *some_resource_;  // [[unsafe]]
      }

     private:
      _Nonnull std::unique_ptr<SomeResource> some_resource_;
    };
  )cc"));
}

TEST(SmartPointerTest, NonnullSmartPointerSetToNullInDestructorNotFieldOfThis) {
  EXPECT_TRUE(checkDiagnostics(R"cc(
#include <memory>
    struct SomeResource {};
    struct Holder {
      _Nonnull std::unique_ptr<SomeResource> resource;
    };
    struct Base {
      _Nonnull std::unique_ptr<SomeResource> base_resource_;
    };
    class target : public Base {
     public:
      ~target() {
        // Fields of other objects, including member subobjects and base
        // classes (whose destructors still run after this one), and local
        // variables must still not be set to null.
        other_->some_resource_.reset();    // [[unsafe]]
        other_->some_resource_ = nullptr;  // [[unsafe]]
        holder_.resource.reset();          // [[unsafe]]
        base_resource_.reset();            // [[unsafe]]
        _Nonnull std::unique_ptr<SomeResource> local =
            std::make_unique<SomeResource>();
        local.reset();  // [[unsafe]]
      }

     private:
      target* _Nonnull other_;
      Holder holder_;
      _Nonnull std::unique_ptr<SomeResource> some_resource_;
    };
  )cc"));
}

TEST(SmartPointerTest, NonnullSmartPointerFieldSetToNullInRegularMethod) {
  EXPECT_TRUE(checkDiagnostics(R"cc(
#include <memory>
    struct SomeResource {};
    class A {
     public:
      void target() {
        reset_.reset();             // [[unsafe]]
        assign_nullptr_ = nullptr;  // [[unsafe]]
      /* [[unsafe]] */ }

     private:
      _Nonnull std::unique_ptr<SomeResource> reset_;
      _Nonnull std::unique_ptr<SomeResource> assign_nullptr_;
    };
  )cc"));
}

TEST(SmartPointerTest,
     NonnullSmartPointerFieldSetToNullInRValueRefQualifiedMethod) {
  EXPECT_TRUE(checkDiagnostics(R"cc(
#include <memory>
    struct SomeResource {};
    class A {
     public:
      void target() && {
        // An `&&`-qualified method consumes the object, so it may set nonnull
        // fields to null.
        reset_.reset();
        assign_nullptr_ = nullptr;
      }

     private:
      _Nonnull std::unique_ptr<SomeResource> reset_;
      _Nonnull std::unique_ptr<SomeResource> assign_nullptr_;
    };
  )cc"));
}

TEST(SmartPointerTest, SmartPointerToPointerDereferenceAndGet) {
  EXPECT_TRUE(checkDiagnostics(R"cc(
#include <memory>
    void ExpectNonnull(int* _Nonnull p);
    void ExpectNonnullRef(int* _Nonnull const& p);

    void target(_Nullable std::unique_ptr<int* _Nonnull> nullable_to_nonnull,
                _Nonnull std::unique_ptr<int* _Nullable> nonnull_to_nullable,
                _Nullable std::shared_ptr<int* _Nonnull> shared_to_nonnull,
                _Nonnull std::shared_ptr<int* _Nullable> shared_to_nullable) {
      if (nullable_to_nonnull) {
        ExpectNonnull(*nullable_to_nonnull);
        ExpectNonnullRef(*nullable_to_nonnull);
        ExpectNonnull(*nullable_to_nonnull.get());
        (void)**nullable_to_nonnull;
      }
      *nullable_to_nonnull;  // [[unsafe]]

      *nonnull_to_nullable;
      ExpectNonnull(*nonnull_to_nullable);        // [[unsafe]]
      ExpectNonnullRef(*nonnull_to_nullable);     // [[unsafe]]
      ExpectNonnull(*nonnull_to_nullable.get());  // [[unsafe]]
      (void)**nonnull_to_nullable;                // [[unsafe]]

      if (shared_to_nonnull != nullptr) {
        ExpectNonnull(*shared_to_nonnull);
        ExpectNonnull(*shared_to_nonnull.get());
        (void)**shared_to_nonnull;
      }

      *shared_to_nullable;
      ExpectNonnull(*shared_to_nullable);        // [[unsafe]]
      ExpectNonnull(*shared_to_nullable.get());  // [[unsafe]]
      (void)**shared_to_nullable;                // [[unsafe]]
    }
  )cc"));
}

TEST(SmartPointerTest, SmartPointerToPointerWriteThroughDereference) {
  EXPECT_TRUE(checkDiagnostics(R"cc(
#include <memory>
    void target(_Nullable std::unique_ptr<int* _Nonnull> nullable_to_nonnull,
                _Nonnull std::unique_ptr<int* _Nullable> nonnull_to_nullable,
                _Nullable std::shared_ptr<int* _Nonnull> shared_to_nonnull,
                _Nonnull std::shared_ptr<int* _Nullable> shared_to_nullable) {
      int x = 0;
      if (nullable_to_nonnull) {
        *nullable_to_nonnull = &x;
        *nullable_to_nonnull = nullptr;        // [[unsafe]]
        *nullable_to_nonnull.get() = nullptr;  // [[unsafe]]
      }

      *nonnull_to_nullable = &x;
      *nonnull_to_nullable = nullptr;
      *nonnull_to_nullable.get() = nullptr;

      if (shared_to_nonnull != nullptr) {
        *shared_to_nonnull = &x;
        *shared_to_nonnull = nullptr;        // [[unsafe]]
        *shared_to_nonnull.get() = nullptr;  // [[unsafe]]
      }

      *shared_to_nullable = &x;
      *shared_to_nullable = nullptr;
      *shared_to_nullable.get() = nullptr;
    }
  )cc"));
}

TEST(SmartPointerTest, SmartPointerToStructOrSmartPointer) {
  EXPECT_TRUE(checkDiagnostics(R"cc(
#include <memory>
    template <typename T>
    struct Wrapper {
      T val;
    };

    template <typename T>
    struct _Nullable CustomSmartPtr {
      using pointer = T*;
      using element_type = T;

      pointer get() const;
      pointer operator->() const;
      element_type& operator*() const;
      explicit operator bool() const;
    };

    void target(
        _Nullable std::unique_ptr<Wrapper<int* _Nonnull>> nullable_to_wrapper,
        _Nonnull std::unique_ptr<Wrapper<int* _Nullable>> nonnull_to_wrapper,
        _Nullable std::unique_ptr<_Nonnull std::unique_ptr<int>>
            nullable_to_smart,
        _Nonnull std::unique_ptr<_Nullable std::unique_ptr<int>>
            nonnull_to_smart,
        _Nullable CustomSmartPtr<int* _Nonnull> custom_to_nonnull,
        _Nonnull CustomSmartPtr<int* _Nullable> custom_to_nullable) {
      if (nullable_to_wrapper) {
        (void)*nullable_to_wrapper->val;
        (void)*(*nullable_to_wrapper).val;
      }
      (void)*nonnull_to_wrapper->val;    // [[unsafe]]
      (void)*(*nonnull_to_wrapper).val;  // [[unsafe]]

      if (nullable_to_smart) {
        (void)**nullable_to_smart;
        (void)*nullable_to_smart->get();
      }
      (void)**nonnull_to_smart;        // [[unsafe]]
      (void)*nonnull_to_smart->get();  // [[unsafe]]

      if (custom_to_nonnull) {
        (void)**custom_to_nonnull;
        (void)**custom_to_nonnull.get();
      }
      (void)**custom_to_nullable;        // [[unsafe]]
      (void)**custom_to_nullable.get();  // [[unsafe]]
    }
  )cc"));
}

}  // namespace
}  // namespace clang::tidy::nullability
