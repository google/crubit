// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use cc_std::std::{pair, shared_ptr, string, unique_ptr, Nullable, OptionLike};
use core::ffi::{c_char, c_int};
use ctor::emplace;
use googletest::{expect_eq, expect_false, expect_true, gtest};
use pair_lib::{
    ConsumePairSharedPtrByValue, Empty, MakePair, MakePairSharedPayload, MakePairSharedPtr,
    MakePairString, MakePairUniquePtr, MakeStructWithPairField, NonPod, OverAligned16,
    OverAligned32, PairSharedPayload, PairStringLengthAndSecond, StructWithPairField, SumPairByRef,
    SumPairByValue,
};

macro_rules! assert_pair_layout {
    ($t1:ty, $t2:ty, $size:expr, $align:expr, $first_off:expr, $second_off:expr) => {
        const _: () = {
            assert!(core::mem::size_of::<pair<$t1, $t2>>() == $size);
            assert!(core::mem::align_of::<pair<$t1, $t2>>() == $align);
    assert!(core::mem::offset_of!(pair<$t1, $t2>, 0) == $first_off);
    assert!(core::mem::offset_of!(pair<$t1, $t2>, 1) == $second_off);
        };
    };
}

assert_pair_layout!(
    c_int,
    c_int,
    pair_lib::kIntIntSize,
    pair_lib::kIntIntAlign,
    pair_lib::kIntIntFirstOffset,
    pair_lib::kIntIntSecondOffset
);
assert_pair_layout!(
    c_char,
    i64,
    pair_lib::kCharInt64Size,
    pair_lib::kCharInt64Align,
    pair_lib::kCharInt64FirstOffset,
    pair_lib::kCharInt64SecondOffset
);
assert_pair_layout!(
    i64,
    c_char,
    pair_lib::kInt64CharSize,
    pair_lib::kInt64CharAlign,
    pair_lib::kInt64CharFirstOffset,
    pair_lib::kInt64CharSecondOffset
);
assert_pair_layout!(
    c_char,
    f64,
    pair_lib::kCharDoubleSize,
    pair_lib::kCharDoubleAlign,
    pair_lib::kCharDoubleFirstOffset,
    pair_lib::kCharDoubleSecondOffset
);
assert_pair_layout!(
    c_int,
    i64,
    pair_lib::kIntInt64Size,
    pair_lib::kIntInt64Align,
    pair_lib::kIntInt64FirstOffset,
    pair_lib::kIntInt64SecondOffset
);
assert_pair_layout!(
    c_char,
    OverAligned16,
    pair_lib::kCharOverAligned16Size,
    pair_lib::kCharOverAligned16Align,
    pair_lib::kCharOverAligned16FirstOffset,
    pair_lib::kCharOverAligned16SecondOffset
);
assert_pair_layout!(
    c_char,
    OverAligned32,
    pair_lib::kCharOverAligned32Size,
    pair_lib::kCharOverAligned32Align,
    pair_lib::kCharOverAligned32FirstOffset,
    pair_lib::kCharOverAligned32SecondOffset
);
assert_pair_layout!(
    Empty,
    c_int,
    pair_lib::kEmptyIntSize,
    pair_lib::kEmptyIntAlign,
    pair_lib::kEmptyIntFirstOffset,
    pair_lib::kEmptyIntSecondOffset
);
assert_pair_layout!(
    c_int,
    Empty,
    pair_lib::kIntEmptySize,
    pair_lib::kIntEmptyAlign,
    pair_lib::kIntEmptyFirstOffset,
    pair_lib::kIntEmptySecondOffset
);
assert_pair_layout!(
    NonPod,
    c_char,
    pair_lib::kNonPodCharSize,
    pair_lib::kNonPodCharAlign,
    pair_lib::kNonPodCharFirstOffset,
    pair_lib::kNonPodCharSecondOffset
);
assert_pair_layout!(
    *mut c_int,
    c_char,
    pair_lib::kPtrCharSize,
    pair_lib::kPtrCharAlign,
    pair_lib::kPtrCharFirstOffset,
    pair_lib::kPtrCharSecondOffset
);
assert_pair_layout!(
    pair<c_char, c_int>,
    c_char,
    pair_lib::kNestedPairSize,
    pair_lib::kNestedPairAlign,
    pair_lib::kNestedPairFirstOffset,
    pair_lib::kNestedPairSecondOffset
);

// Verify that all tested platform variants compile against libc++.
const _: () = assert!(pair_lib::kStdlibKind == 1);

#[gtest]
fn test_pair_by_value_and_conversions() {
    let p: pair<i32, i32> = MakePair(3, 4);
    expect_eq!(p.0, 3);
    expect_eq!(p.1, 4);
    let pair(a, b) = p;
    expect_eq!((a, b), (3, 4));
    expect_eq!(SumPairByValue(p), 7);
    // `pair<i32, i32>` is `Copy`, so `p` is still usable.
    expect_eq!(p, pair(3, 4));

    let from_tuple: pair<i32, i32> = (10, 20).into();
    expect_eq!(SumPairByValue(from_tuple), 30);

    let to_tuple: (i32, i32) = from_tuple.into();
    expect_eq!(to_tuple, (10, 20));
    expect_false!(core::mem::needs_drop::<pair<i32, i32>>());
}

#[gtest]
fn test_pair_by_ref() {
    let p = pair(5, 6);
    // SAFETY: `p` is live for the duration of the call.
    expect_eq!(unsafe { SumPairByRef(&p) }, 11);
}

#[gtest]
fn test_struct_with_pair_field() {
    static_assertions::assert_impl_all!(StructWithPairField: Copy);

    let s = MakeStructWithPairField(7, 8);
    expect_eq!(s.pair_field.0, 7);
    expect_eq!(s.pair_field.1, 8);

    let copied = s;
    expect_eq!(copied.pair_field, pair(7, 8));
    expect_eq!(s.pair_field, pair(7, 8));
}

#[gtest]
fn test_pair_with_unique_ptr() {
    expect_true!(core::mem::needs_drop::<pair<Nullable<unique_ptr<i32>>, i32>>());
    let p: pair<Nullable<unique_ptr<i32>>, i32> = MakePairUniquePtr(42, 9);
    expect_eq!(p.0.as_option().map(|u| **u), Some(42));
    expect_eq!(p.1, 9);
}

#[gtest]
fn test_pair_with_shared_ptr_destroyed_once() {
    let owner: shared_ptr<i32> = shared_ptr::new(123);
    expect_eq!(shared_ptr::use_count(&owner), 1);

    {
        let p: pair<Nullable<shared_ptr<i32>>, i32> = MakePairSharedPtr(owner.clone(), 5);
        expect_eq!(shared_ptr::use_count(&owner), 2);
        expect_eq!(p.1, 5);
    }
    expect_eq!(shared_ptr::use_count(&owner), 1);
}

#[gtest]
fn test_pass_pair_with_shared_ptr_by_value_destroyed_once() {
    let owner: shared_ptr<i32> = shared_ptr::new(100);
    expect_eq!(shared_ptr::use_count(&owner), 1);

    let p: pair<Nullable<shared_ptr<i32>>, i32> = pair(owner.clone().into(), 23);
    expect_eq!(shared_ptr::use_count(&owner), 2);
    expect_eq!(ConsumePairSharedPtrByValue(p), 123);
    expect_eq!(shared_ptr::use_count(&owner), 1);
}

#[gtest]
fn test_pair_with_layout_compat_string() {
    static_assertions::assert_not_impl_any!(pair<string, i32>: Unpin);

    let p = emplace!(MakePairString(10));
    let p: &pair<string, i32> = &p;
    expect_eq!(p.0.as_slice(), b"hello");
    expect_eq!(p.1, 10);
    // SAFETY: `p` is live for the duration of the call.
    expect_eq!(unsafe { PairStringLengthAndSecond(p) }, 15);
}

#[gtest]
fn test_pair_with_non_movable_payload_destroyed_once() {
    static_assertions::assert_not_impl_any!(pair<PairSharedPayload, i32>: Unpin);

    let owner: shared_ptr<i32> = shared_ptr::new(0);
    expect_eq!(shared_ptr::use_count(&owner), 1);

    {
        let p = emplace!(MakePairSharedPayload(owner.clone(), 99));
        expect_eq!(shared_ptr::use_count(&owner), 2);
        expect_eq!(p.1, 99);
    }
    expect_eq!(shared_ptr::use_count(&owner), 1);
}
