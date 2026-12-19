// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use core::mem::offset_of;
use googletest::prelude::*;
use packed::{
    BarePacked1, BarePacked2, BarePacked4, PackedOuter, PackedStruct,
    PackedWithNonTriviallyCopyableField, PragmaPacked2, PragmaPacked4, PragmaPushPacked1,
};

#[gtest]
fn test_packed_struct_layout_and_size() {
    expect_eq!(size_of::<PackedStruct>(), packed::kPackedStructSize);
    expect_eq!(align_of::<PackedStruct>(), packed::kPackedStructAlignment);
    expect_eq!(offset_of!(PackedStruct, a), packed::kPackedStructOffsetA);
    expect_eq!(offset_of!(PackedStruct, b), packed::kPackedStructOffsetB);
    expect_eq!(offset_of!(PackedStruct, c), packed::kPackedStructOffsetC);
}

#[gtest]
fn test_packed_struct_array_stride() {
    expect_eq!(size_of::<[PackedStruct; 2]>(), packed::kPackedStructArray2Size);
    expect_eq!(size_of::<[PackedStruct; 3]>(), packed::kPackedStructArray3Size);
}

#[gtest]
fn test_packed_struct_pass_by_value() {
    let s = packed::MakePackedStruct(10, 200, 3000);
    expect_eq!({ s.a }, 10);
    expect_eq!({ s.b }, 200);
    expect_eq!({ s.c }, 3000);
    expect_eq!(packed::SumPackedStruct(s), 3210);
}

#[gtest]
fn test_packed_struct_array_interop_no_copy() {
    let mut arr = [
        packed::MakePackedStruct(1, 10, 100),
        packed::MakePackedStruct(2, 20, 200),
        packed::MakePackedStruct(3, 30, 300),
    ];

    // Pass slice pointer directly to C++
    let sum = unsafe { packed::SumPackedArray(arr.as_ptr(), arr.len()) };
    expect_eq!(sum, (1 + 10 + 100) + (2 + 20 + 200) + (3 + 30 + 300));

    // C++ modifies in place across FFI
    unsafe { packed::IncrementPackedArray(arr.as_mut_ptr(), arr.len()) };
    expect_eq!({ arr[0].a }, 2);
    expect_eq!({ arr[0].b }, 11);
    expect_eq!({ arr[0].c }, 101);
    expect_eq!({ arr[1].a }, 3);
    expect_eq!({ arr[1].b }, 21);
    expect_eq!({ arr[1].c }, 201);
    expect_eq!({ arr[2].a }, 4);
    expect_eq!({ arr[2].b }, 31);
    expect_eq!({ arr[2].c }, 301);
}

#[gtest]
fn test_pragma_push_pack_1_layout() {
    expect_eq!(size_of::<PragmaPushPacked1>(), packed::kPragmaPushPacked1Size);
    expect_eq!(align_of::<PragmaPushPacked1>(), packed::kPragmaPushPacked1Alignment);
    expect_eq!(offset_of!(PragmaPushPacked1, a), packed::kPragmaPushPacked1OffsetA);
    expect_eq!(offset_of!(PragmaPushPacked1, b), packed::kPragmaPushPacked1OffsetB);
    expect_eq!(offset_of!(PragmaPushPacked1, c), packed::kPragmaPushPacked1OffsetC);
}

#[gtest]
fn test_pragma_push_pack_1_array_stride() {
    expect_eq!(size_of::<[PragmaPushPacked1; 2]>(), packed::kPragmaPushPacked1Array2Size);
    expect_eq!(size_of::<[PragmaPushPacked1; 3]>(), packed::kPragmaPushPacked1Array3Size);
}

#[gtest]
fn test_bare_pack_1_layout() {
    expect_eq!(size_of::<BarePacked1>(), packed::kBarePacked1Size);
    expect_eq!(align_of::<BarePacked1>(), packed::kBarePacked1Alignment);
    expect_eq!(offset_of!(BarePacked1, a), packed::kBarePacked1OffsetA);
    expect_eq!(offset_of!(BarePacked1, b), packed::kBarePacked1OffsetB);
}

#[gtest]
fn test_bare_pack_1_array_stride() {
    expect_eq!(size_of::<[BarePacked1; 2]>(), packed::kBarePacked1Array2Size);
    expect_eq!(size_of::<[BarePacked1; 3]>(), packed::kBarePacked1Array3Size);
}

#[gtest]
fn test_bare_pack_2_layout() {
    expect_eq!(size_of::<BarePacked2>(), packed::kBarePacked2Size);
    expect_eq!(align_of::<BarePacked2>(), packed::kBarePacked2Alignment);
    expect_eq!(offset_of!(BarePacked2, a), packed::kBarePacked2OffsetA);
    expect_eq!(offset_of!(BarePacked2, b), packed::kBarePacked2OffsetB);
}

#[gtest]
fn test_bare_pack_2_array_stride() {
    expect_eq!(size_of::<[BarePacked2; 2]>(), packed::kBarePacked2Array2Size);
    expect_eq!(size_of::<[BarePacked2; 3]>(), packed::kBarePacked2Array3Size);
}

#[gtest]
fn test_bare_pack_4_layout() {
    expect_eq!(size_of::<BarePacked4>(), packed::kBarePacked4Size);
    expect_eq!(align_of::<BarePacked4>(), packed::kBarePacked4Alignment);
    expect_eq!(offset_of!(BarePacked4, a), packed::kBarePacked4OffsetA);
    expect_eq!(offset_of!(BarePacked4, b), packed::kBarePacked4OffsetB);
}

#[gtest]
fn test_bare_pack_4_array_stride() {
    expect_eq!(size_of::<[BarePacked4; 2]>(), packed::kBarePacked4Array2Size);
    expect_eq!(size_of::<[BarePacked4; 3]>(), packed::kBarePacked4Array3Size);
}

#[gtest]
fn test_pragma_pack_2_layout() {
    expect_eq!(size_of::<PragmaPacked2>(), packed::kPragmaPacked2Size);
    expect_eq!(align_of::<PragmaPacked2>(), packed::kPragmaPacked2Alignment);
    expect_eq!(offset_of!(PragmaPacked2, a), packed::kPragmaPacked2OffsetA);
    expect_eq!(offset_of!(PragmaPacked2, b), packed::kPragmaPacked2OffsetB);
}

#[gtest]
fn test_pragma_pack_2_array_stride() {
    expect_eq!(size_of::<[PragmaPacked2; 2]>(), packed::kPragmaPacked2Array2Size);
    expect_eq!(size_of::<[PragmaPacked2; 3]>(), packed::kPragmaPacked2Array3Size);
}

#[gtest]
fn test_pragma_pack_4_layout() {
    expect_eq!(size_of::<PragmaPacked4>(), packed::kPragmaPacked4Size);
    expect_eq!(align_of::<PragmaPacked4>(), packed::kPragmaPacked4Alignment);
    expect_eq!(offset_of!(PragmaPacked4, a), packed::kPragmaPacked4OffsetA);
    expect_eq!(offset_of!(PragmaPacked4, b), packed::kPragmaPacked4OffsetB);
}

#[gtest]
fn test_pragma_pack_4_array_stride() {
    expect_eq!(size_of::<[PragmaPacked4; 2]>(), packed::kPragmaPacked4Array2Size);
    expect_eq!(size_of::<[PragmaPacked4; 3]>(), packed::kPragmaPacked4Array3Size);
}

#[gtest]
fn test_packed_struct_debug() {
    expect_eq!(
        format!("{:?}", packed::MakePackedStruct(10, 200, 3000)),
        "PackedStruct { a: 10, b: 200, c: 3000 }"
    );
}

#[gtest]
fn test_pragma_pack_2_debug() {
    let s = PragmaPacked2 { a: 1, b: 2 };
    expect_eq!(format!("{s:?}"), "PragmaPacked2 { a: 1, b: 2 }");
}

#[gtest]
fn test_bare_pack_4_debug() {
    let s = BarePacked4 { a: 1, b: 2 };
    expect_eq!(format!("{s:?}"), "BarePacked4 { a: 1, b: 2 }");
}

#[gtest]
fn test_nested_packed_struct_debug() {
    let s = PackedOuter { x: 1, inner: packed::MakePackedStruct(10, 200, 3000) };
    expect_eq!(
        format!("{s:?}"),
        "PackedOuter { x: 1, inner: PackedStruct { a: 10, b: 200, c: 3000 } }"
    );
}

#[gtest]
fn test_packed_struct_with_non_trivially_copyable_field_debug() {
    // `NonTriviallyCopyable` isn't `Copy`, so it can't be copied out of the (possibly unaligned)
    // field to be printed. Instead, no fields are printed.
    let s = PackedWithNonTriviallyCopyableField::default();
    expect_eq!(format!("{s:?}"), "PackedWithNonTriviallyCopyableField { .. }");
}
