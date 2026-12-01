// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

//! This crate is used as a test input for `cc_bindings_from_rs` with the `repr_c_enum_api_v2`
//! feature, and the generated C++ bindings are then tested via `repr_c_enum_api_v2_test.cc`.

/// Unit, tuple, and struct-like variants.
#[derive(Clone, Copy)]
#[repr(C)]
pub enum Shape {
    Point,
    Circle(i32),
    Rect { w: i32, h: i32 },
}

pub fn make_circle(r: i32) -> Shape {
    Shape::Circle(r)
}

pub fn make_rect(w: i32, h: i32) -> Shape {
    Shape::Rect { w, h }
}

pub fn area(shape: Shape) -> i32 {
    match shape {
        Shape::Point => 0,
        Shape::Circle(r) => 3 * r * r,
        Shape::Rect { w, h } => w * h,
    }
}

/// Fieldless, with explicit discriminants.
#[derive(Clone, Copy)]
#[repr(C)]
pub enum Color {
    Red = 1,
    Green = 5,
    Blue,
}

pub fn make_blue() -> Color {
    Color::Blue
}

pub fn color_value(color: Color) -> i32 {
    color as i32
}

/// An explicit tag type, with negative discriminants.
#[derive(Clone, Copy)]
#[repr(C, i8)]
pub enum Signed {
    Negative(i16) = -1,
    Zero = 0,
    Positive(i64) = 1,
}

pub fn make_negative(value: i16) -> Signed {
    Signed::Negative(value)
}

pub fn signed_value(signed: Signed) -> i64 {
    match signed {
        Signed::Negative(value) => -i64::from(value),
        Signed::Zero => 0,
        Signed::Positive(value) => value,
    }
}

/// A single variant. Unlike other enums, a `#[repr(C)]` enum keeps its tag.
#[derive(Clone, Copy)]
#[repr(C)]
pub enum Wrapper {
    Only(i64),
}

pub fn unwrap(wrapper: Wrapper) -> i64 {
    let Wrapper::Only(value) = wrapper;
    value
}

/// On 32-bit x86, the 8-byte tag is only 4-byte aligned, so the payload is at offset 8 but the
/// enum is 4-byte aligned.
#[derive(Clone, Copy)]
#[repr(C, i64)]
pub enum WideTag {
    A(i32),
    B,
}

pub fn make_wide_tag_a(value: i32) -> WideTag {
    WideTag::A(value)
}

pub fn wide_tag_value(wide_tag: WideTag) -> i32 {
    match wide_tag {
        WideTag::A(value) => value,
        WideTag::B => -1,
    }
}

/// `align(16)` raises the alignment of the enum without moving the payload, which stays at
/// offset 4.
#[derive(Clone, Copy)]
#[repr(C, align(16))]
pub enum OverAligned {
    A(i32),
    B(u8),
}

pub fn make_over_aligned_b(value: u8) -> OverAligned {
    OverAligned::B(value)
}

pub fn over_aligned_value(over_aligned: OverAligned) -> i32 {
    match over_aligned {
        OverAligned::A(value) => value,
        OverAligned::B(value) => i32::from(value) + 1000,
    }
}

/// A payload with drop glue.
#[derive(Clone)]
#[repr(C)]
pub enum Owned {
    Empty,
    Text(String),
}

pub fn make_text(len: usize) -> Owned {
    Owned::Text("x".repeat(len))
}

pub fn text_len(owned: &Owned) -> usize {
    match owned {
        Owned::Empty => 0,
        Owned::Text(text) => text.len(),
    }
}

/// `Box<i32>` isn't movable in C++, so this enum can't get per-variant bindings and keeps the
/// `#[repr(C)]` enum API.
#[derive(Clone, Default)]
#[repr(C)]
pub enum Unmovable {
    #[default]
    Empty,
    Boxed(Box<i32>),
}
