// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use ctor::{CtorNew, UnpinAssign};
use googletest::{expect_eq, expect_false, expect_ne, expect_true, gtest};
use uses_optional_ref::{
    AddToForwardDeclared, AddToOptionalNonUnpin, AddToOptionalTrivial, ForwardDeclaredOwner,
    IncrementOptionalInt, IncrementOptionalThreadSafe, NonUnpinFromOptionalInt, NonUnpinValue,
    OptionalRefOperators, OptionalStringSize, PickOrFallback, PrivateOptionalRefHolder,
    ReadForwardDeclared, ReadOptionalConstInt, ReadOptionalConstIntAlias,
    ReadOptionalConstThreadSafe, ReadOptionalNonUnpin, ReadOptionalTrivial,
    ReadTopLevelConstOptionalInt, StructWithOptionalRefField, ThreadSafeCounter, TimeNowOrZero,
    TrivialValue, UnpinFromOptionalInt, ValueOrStaticDefault,
};

#[gtest]
fn test_optional_const_int() {
    expect_eq!(ReadOptionalConstInt(None), -1);
    let x = 42;
    expect_eq!(ReadOptionalConstInt(Some(&x)), 42);
    expect_eq!(ReadTopLevelConstOptionalInt(None), -1);
    expect_eq!(ReadTopLevelConstOptionalInt(Some(&x)), 42);
    expect_eq!(ReadOptionalConstIntAlias(None), -1);
    expect_eq!(ReadOptionalConstIntAlias(Some(&x)), 42);
}

#[gtest]
fn test_optional_mut_int() {
    expect_false!(IncrementOptionalInt(None));
    let mut x = 10;
    expect_true!(IncrementOptionalInt(Some(&mut x)));
    expect_eq!(x, 11);
}

#[gtest]
fn test_optional_trivial_struct() {
    expect_eq!(ReadOptionalTrivial(None), -1);
    let mut v = TrivialValue { value: 7 };
    expect_eq!(ReadOptionalTrivial(Some(&v)), 7);
    expect_false!(AddToOptionalTrivial(None, 5));
    expect_true!(AddToOptionalTrivial(Some(&mut v), 5));
    expect_eq!(v.value, 12);

    let other = TrivialValue { value: 3 };
    expect_eq!(v.AddOptional(None), 12);
    expect_eq!(v.AddOptional(Some(&other)), 15);

    let mut target = TrivialValue { value: 100 };
    expect_false!(v.AddIntoOptional(None));
    expect_true!(v.AddIntoOptional(Some(&mut target)));
    expect_eq!(target.value, 112);
}

#[gtest]
fn test_optional_non_unpin_struct() {
    expect_eq!(ReadOptionalNonUnpin(None), -1);
    let mut v = ctor::emplace!(NonUnpinValue::ctor_new(20));
    expect_eq!(ReadOptionalNonUnpin(Some(v.as_ref().get_ref())), 20);
    expect_false!(AddToOptionalNonUnpin(None, 5));
    expect_true!(AddToOptionalNonUnpin(Some(v.as_mut()), 5));
    expect_eq!(v.value, 25);
}

#[gtest]
fn test_optional_thread_safe_non_unpin() {
    expect_eq!(IncrementOptionalThreadSafe(None, 5), -1);
    expect_eq!(ReadOptionalConstThreadSafe(None), -1);
    let counter = ctor::emplace!(ThreadSafeCounter::ctor_new(10));
    // CRUBIT_THREAD_SAFE allows passing a shared `&ThreadSafeCounter` for both
    // non-const `absl::optional_ref<ThreadSafeCounter>` and const.
    let prev = IncrementOptionalThreadSafe(Some(counter.as_ref().get_ref()), 5);
    expect_eq!(prev, 10);
    expect_eq!(ReadOptionalConstThreadSafe(Some(counter.as_ref().get_ref())), 15);
    expect_eq!(counter.Load(), 15);
}

#[gtest]
fn test_optional_absl_clock() {
    let zero = TimeNowOrZero(None);
    expect_eq!(zero, time::absl::UnixEpoch());

    let real_clock = clock_interface::Clock::GetRealClock();
    // SAFETY: `GetRealClock()` returns a non-null pointer to the process-global
    // real clock whose `Clock` object is never invalidated; `CRUBIT_THREAD_SAFE`
    // permits shared `&Clock` access.
    let clock_ref = unsafe { &*real_clock };
    let now = TimeNowOrZero(Some(clock_ref));
    expect_ne!(now, time::absl::UnixEpoch());
}

#[gtest]
fn test_optional_std_string() {
    expect_eq!(OptionalStringSize(None), 0);
    let s = ctor::emplace!(cc_std::std::string::ctor_new("hello"));
    expect_eq!(OptionalStringSize(Some(s.as_ref().get_ref())), 5);
}

#[gtest]
fn test_lifetimebound_and_default_elision_optional_ref() {
    let primary = ctor::emplace!(NonUnpinValue::ctor_new(7));
    let fallback = ctor::emplace!(NonUnpinValue::ctor_new(99));
    let picked = PickOrFallback(Some(primary.as_ref().get_ref()), fallback.as_ref().get_ref());
    // SAFETY: `primary` is not mutated while `picked` is borrowed.
    expect_eq!(unsafe { cref::CRef::unchanging(picked) }.value, 7);

    let picked_fallback = PickOrFallback(None, fallback.as_ref().get_ref());
    // SAFETY: `fallback` is not mutated while `picked_fallback` is borrowed.
    expect_eq!(unsafe { cref::CRef::unchanging(picked_fallback) }.value, 99);

    let defaulted_some = ValueOrStaticDefault(Some(primary.as_ref().get_ref()));
    // SAFETY: `primary` is not mutated while `defaulted_some` is borrowed.
    expect_eq!(unsafe { cref::CRef::unchanging(defaulted_some) }.value, 7);

    let defaulted_none = ValueOrStaticDefault(None);
    // SAFETY: the static default is immutable.
    expect_eq!(unsafe { cref::CRef::unchanging(defaulted_none) }.value, -42);
}

#[gtest]
fn test_constructors_with_optional_ref() {
    let x = 33;
    expect_eq!(UnpinFromOptionalInt::from(None).value, -1);
    expect_eq!(UnpinFromOptionalInt::from(Some(&x)).value, 33);

    let pinned_none = ctor::emplace!(NonUnpinFromOptionalInt::ctor_new(None));
    expect_eq!(pinned_none.value, -1);
    let pinned_some = ctor::emplace!(NonUnpinFromOptionalInt::ctor_new(Some(&x)));
    expect_eq!(pinned_some.value, 33);
}

#[gtest]
fn test_optional_forward_declared() {
    expect_eq!(ReadForwardDeclared(None), -1);
    expect_false!(AddToForwardDeclared(None, 5));

    let mut owner = ctor::emplace!(ForwardDeclaredOwner::ctor_new(10));
    expect_eq!(ReadForwardDeclared(Some(owner.as_ref().GetConst())), 10);
    expect_true!(AddToForwardDeclared(Some(owner.as_mut().GetMut()), 5));
    expect_eq!(ReadForwardDeclared(Some(owner.as_ref().GetConst())), 15);
}

#[gtest]
fn test_operators_and_holder_with_optional_ref() {
    let mut ops = OptionalRefOperators { value: 10 };
    let delta = 5;
    expect_eq!(ops.call(None), 10);
    expect_eq!(ops.call(Some(&delta)), 15);
    ops.unpin_assign(Some(&delta));
    expect_eq!(ops.value, 5);
    ops.unpin_assign(None);
    expect_eq!(ops.value, -1);

    let with_field = StructWithOptionalRefField::from(77);
    expect_eq!(with_field.tag, 77);

    let x = 42;
    let holder_some = PrivateOptionalRefHolder::from(Some(&x));
    expect_eq!(holder_some.GetOr(-1), 42);
    let holder_none = PrivateOptionalRefHolder::from(None);
    expect_eq!(holder_none.GetOr(-1), -1);

    let adl_val = uses_optional_ref::HiddenFriendWithOptionalRef { value: 88 };
    expect_eq!(uses_optional_ref::ReadViaAdl(None), -1);
    expect_eq!(uses_optional_ref::ReadViaAdl(Some(&adl_val)), 88);

    let sv = cc_std::std::string_view::from("crubit");
    expect_eq!(uses_optional_ref::OptionalStringViewSize(None), 0);
    expect_eq!(uses_optional_ref::OptionalStringViewSize(Some(&sv)), 6);
    let mut sv_holder = uses_optional_ref::OptionalStringViewHolder::from(Some(&sv));
    expect_eq!(sv_holder.size, 6);
    sv_holder.unpin_assign(None);
    expect_eq!(sv_holder.size, 0);
}
