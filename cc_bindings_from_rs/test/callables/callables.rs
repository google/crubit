// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

//! Test crate for Rust functions taking callable parameters (`Fn`, `FnMut`, `FnOnce`).

use crubit_annotate::must_bind;
use std::ffi::c_void;
use std::marker::PhantomData;
use std::ptr::NonNull;

#[must_bind]
pub fn call_dyn_fn(f: &dyn Fn(i32) -> i32, x: i32) -> i32 {
    f(x)
}

#[must_bind]
pub fn call_dyn_fn_mut(f: &mut dyn FnMut(i32) -> i32, x: i32) -> i32 {
    f(x)
}

#[must_bind]
pub fn call_box_dyn_fn(f: Box<dyn Fn(i32) -> i32>, x: i32) -> i32 {
    f(x)
}

#[must_bind]
pub fn call_box_dyn_fn_mut(mut f: Box<dyn FnMut(i32) -> i32>, x: i32) -> i32 {
    f(x)
}

#[must_bind]
pub fn call_box_dyn_fn_once(f: Box<dyn FnOnce(i32) -> i32>, x: i32) -> i32 {
    f(x)
}

#[must_bind]
pub fn call_impl_fn(f: impl Fn(i32) -> i32, x: i32) -> i32 {
    f(x)
}

#[must_bind]
pub fn call_impl_fn_mut(mut f: impl FnMut(i32) -> i32, x: i32) -> i32 {
    f(x)
}

#[must_bind]
pub fn call_impl_fn_once(f: impl FnOnce(i32) -> i32, x: i32) -> i32 {
    f(x)
}

#[must_bind]
pub fn call_impl_fn_once_static(f: impl FnOnce(i32) -> i32 + 'static, x: i32) -> i32 {
    f(x)
}

#[must_bind]
pub fn call_two_args(f: impl Fn(i32, i32) -> i32, a: i32, b: i32) -> i32 {
    f(a, b)
}

#[must_bind]
pub fn call_void(f: impl Fn(i32), x: i32) {
    f(x);
}

#[must_bind]
pub fn call_void_mut(mut f: impl FnMut(i32), x: i32) {
    f(x);
}

#[must_bind]
pub fn call_void_once(f: impl FnOnce(i32), x: i32) {
    f(x);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

#[must_bind]
pub fn call_with_point(f: impl Fn(Point) -> Point, pt: Point) -> Point {
    f(pt)
}

#[must_bind]
pub fn call_point_to_int(f: impl Fn(Point) -> i32, pt: Point) -> i32 {
    f(pt)
}

#[must_bind]
pub fn call_int_to_point(f: impl Fn(i32) -> Point, x: i32) -> Point {
    f(x)
}

#[must_bind]
pub fn call_point_mut(mut f: impl FnMut(Point) -> Point, pt: Point) -> Point {
    f(pt)
}

#[must_bind]
pub fn call_point_once_static(f: impl FnOnce(Point) -> Point + 'static, pt: Point) -> Point {
    f(pt)
}

#[must_bind]
pub fn call_two_points(f: impl Fn(Point, Point) -> Point, a: Point, b: Point) -> Point {
    f(a, b)
}

#[must_bind]
pub fn call_point_void(f: impl Fn(Point), pt: Point) {
    f(pt);
}

#[must_bind]
pub fn call_with_str<'a>(f: impl Fn(&'a str) -> i32, s: &'a str) -> i32 {
    f(s)
}

#[must_bind]
#[allow(clippy::type_complexity)]
pub fn call_with_tuple_option(f: Box<dyn FnOnce((i32, Option<i32>)) -> (i32, Option<i32>)>) -> i32 {
    let (a, b) = f((42, Some(100)));
    a + b.unwrap_or(0)
}

#[must_bind]
#[allow(clippy::type_complexity)]
pub fn call_impl_with_tuple_option(
    f: impl FnOnce((i32, Option<i32>)) -> (i32, Option<i32>) + 'static,
) -> i32 {
    let (a, b) = f((10, Some(20)));
    a + b.unwrap_or(0)
}

#[must_bind]
pub fn call_with_hrtb_str(f: impl Fn(&str) -> i32, s: &str) -> i32 {
    f(s)
}

#[must_bind]
pub fn call_with_str_to_str<'a>(f: impl Fn(&'a str) -> &'a str, s: &'a str) -> &'a str {
    f(s)
}

#[must_bind]
pub fn call_with_hrtb_str_to_str(f: impl Fn(&str) -> &str, s: &str) -> usize {
    f(s).len()
}

#[must_bind]
#[derive(Default)]
pub struct CallbackHolder {
    cb: Option<Box<dyn Fn()>>,
}

impl CallbackHolder {
    #[must_bind]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_bind]
    pub fn set_callback(&mut self, f: Box<dyn Fn()>) {
        self.cb = Some(f);
    }

    #[must_bind]
    pub fn call(&self) {
        if let Some(ref f) = self.cb {
            f();
        }
    }

    #[must_bind]
    pub fn drop_callback(&mut self) {
        self.cb = None;
    }
}

#[must_bind]
pub struct NonCppMovable(pub i32);

impl Drop for NonCppMovable {
    fn drop(&mut self) {}
}

#[must_bind]
pub fn call_and_return_non_movable(f: impl Fn() -> NonCppMovable) -> NonCppMovable {
    f()
}

#[must_bind]
pub fn call_and_return_non_movable_boxed(f: Box<dyn FnOnce() -> NonCppMovable>) -> NonCppMovable {
    f()
}

#[must_bind]
pub fn call_and_return_non_movable_box_fn(f: Box<dyn Fn() -> NonCppMovable>) -> NonCppMovable {
    f()
}

#[must_bind]
pub fn call_with_non_movable_ref(f: impl Fn(&NonCppMovable), x: &NonCppMovable) -> i32 {
    f(x);
    x.0
}

/// Regression test for cross-language CFI.
///
/// The generated `__invoker` is an `extern "C"` function pointer shared with C++, so a
/// Rust reference in its signature has to be spelled as a raw pointer: rustc encodes
/// references with a Rust-specific vendor extension (`u3refI..E`) whereas Clang encodes
/// the equivalent C++ pointer as `P..`, and the mismatch makes the CFI check on the
/// indirect call fail. This covers a reference in *return* position, which also exercises
/// lifetime elision in the generated fn-pointer type.
#[must_bind]
pub fn call_with_ref_to_ref(
    f: impl Fn(&NonCppMovable) -> &NonCppMovable,
    x: &NonCppMovable,
) -> i32 {
    f(x).0
}

/// Same as [`call_with_ref_to_ref`], but for `&mut`.
#[must_bind]
pub fn call_with_mut_ref_to_mut_ref(
    f: impl Fn(&mut NonCppMovable) -> &mut NonCppMovable,
    x: &mut NonCppMovable,
) -> i32 {
    f(x).0
}

/// A `const int*`, viewed from Rust.
///
/// Like a proto view, this is a `repr(transparent)` wrapper around a `NonNull`, which rustc
/// encodes in the CFI type id as a pattern type rather than as a C++ pointer.
#[crubit_annotate::cpp_layout_equivalent(cpp_type = "const int*", include_path = "<cstdint>")]
#[repr(transparent)]
#[derive(Clone, Copy)]
pub struct IntView<'a> {
    pub ptr: NonNull<c_void>,
    _phantom: PhantomData<&'a ()>,
}

/// Same as [`IntView`], but for a mutable `int*`.
#[crubit_annotate::cpp_layout_equivalent(cpp_type = "int*", include_path = "<cstdint>")]
#[repr(transparent)]
pub struct IntMut<'a> {
    pub ptr: NonNull<c_void>,
    _phantom: PhantomData<&'a mut ()>,
}

/// Regression test for cross-language CFI (b/592824352), like [`call_with_ref_to_ref`], but
/// for `repr(transparent)` pointer wrappers with a `const` and a non-`const` C++ pointer
/// `cpp_type`.
#[must_bind]
pub fn call_with_view_and_mut<'a>(
    f: impl Fn(IntView<'a>, IntMut<'a>) -> IntView<'a>,
    view: IntView<'a>,
    m: IntMut<'a>,
) -> IntView<'a> {
    f(view, m)
}

/// Same as [`call_with_view_and_mut`], but for an owning `FnMut` callable with a
/// higher-ranked lifetime (as used by b/592824352), and for `NonNull`.
#[must_bind]
pub fn call_box_fn_mut_with_view_and_non_null(
    mut f: Box<dyn FnMut(IntView<'_>, NonNull<i32>) -> NonNull<i32>>,
    view: IntView<'_>,
    p: NonNull<i32>,
) -> NonNull<i32> {
    f(view, p)
}

/// Regression test for returned references whose referent has a lifetime, with no input
/// lifetimes in the `__invoker` signature (which used to fail with E0106).
#[must_bind]
pub fn call_returning_ref_to_ref(f: impl Fn() -> &'static &'static i32) -> i32 {
    **f()
}

/// Same as [`call_returning_ref_to_ref`], but with two input lifetimes.
#[must_bind]
pub fn call_returning_ref_to_view<'a, 'b: 'a>(
    f: impl Fn(&'a i32, &'b i32) -> &'a IntView<'b>,
    x: &'a i32,
    y: &'b i32,
) -> *const c_void {
    f(x, y).ptr.as_ptr()
}

#[must_bind]
#[derive(Default)]
pub struct CppMovableDrop(pub i32);

impl Drop for CppMovableDrop {
    fn drop(&mut self) {}
}

#[must_bind]
pub fn call_with_movable_drop(f: impl Fn(CppMovableDrop), x: i32) {
    f(CppMovableDrop(x));
}

/// Functions whose return type captures the lifetime of a borrowed callable parameter
/// cannot have bindings generated.
pub fn call_and_return_borrowed_callable<'a>(f: &'a dyn Fn(i32) -> i32, x: &'a i32) -> &'a i32 {
    let _y = f(*x);
    x
}

#[must_bind]
pub fn return_box_dyn_fn(x: i32) -> Box<dyn Fn(i32) -> i32 + Send + Sync> {
    Box::new(move |y| x + y)
}

#[must_bind]
pub fn return_box_dyn_fn_mut() -> Box<dyn FnMut(i32) -> i32 + Send> {
    let mut total = 0;
    Box::new(move |x| {
        total += x;
        total
    })
}

#[must_bind]
pub fn return_box_dyn_fn_once(x: i32) -> Box<dyn FnOnce(i32) -> i32 + Send> {
    Box::new(move |y| x + y)
}

#[must_bind]
pub fn return_impl_fn(x: i32) -> impl Fn(i32) -> i32 {
    move |y| x + y
}

#[must_bind]
pub fn return_impl_fn_mut() -> impl FnMut(i32) -> i32 {
    let mut total = 0;
    move |x| {
        total += x;
        total
    }
}

#[must_bind]
pub fn return_impl_fn_once(x: i32) -> impl FnOnce(i32) -> i32 {
    move |y| x + y
}

#[must_bind]
pub fn return_box_impl_fn(x: i32) -> Box<impl Fn(i32) -> i32> {
    Box::new(move |y| x + y)
}

#[must_bind]
pub fn return_box_impl_fn_mut() -> Box<impl FnMut(i32) -> i32> {
    let mut total = 0;
    Box::new(move |x| {
        total += x;
        total
    })
}

#[must_bind]
pub fn return_box_impl_fn_once(x: i32) -> Box<impl FnOnce(i32) -> i32> {
    Box::new(move |y| x + y)
}

#[must_bind]
pub fn return_fn_with_ref_param() -> Box<dyn Fn(&NonCppMovable) -> i32 + Send + Sync> {
    Box::new(|x| x.0)
}

#[must_bind]
pub fn return_fn_with_struct_types() -> impl Fn(Point, i32) -> Point {
    |pt, dx| Point { x: pt.x + dx, y: pt.y }
}

type TupleOption = (i32, Option<i32>);

#[must_bind]
pub fn return_fn_with_tuple_option() -> Box<dyn Fn(TupleOption) -> TupleOption + Send + Sync> {
    Box::new(|(a, b)| (a + 1, b.map(|b| b + 1)))
}

#[must_bind]
pub fn return_fn_with_str_types() -> Box<dyn Fn(&str) -> &str + Send + Sync> {
    Box::new(|s| &s[1..])
}

#[must_bind]
pub fn return_fn_returning_non_movable() -> Box<dyn FnOnce(i32) -> NonCppMovable + Send> {
    Box::new(NonCppMovable)
}

#[must_bind]
pub fn return_fn_taking_movable_drop() -> impl FnMut(CppMovableDrop) -> i32 {
    let mut total = 0;
    move |x| {
        total += x.0;
        total
    }
}

/// Hands out callables that share ownership of `self.token`, so that tests can observe when
/// a returned callable is dropped.
#[must_bind]
#[derive(Default)]
pub struct CallableSource {
    token: std::sync::Arc<()>,
}

impl CallableSource {
    #[must_bind]
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns the number of callables returned by `self` that have not been dropped yet.
    #[must_bind]
    pub fn live_callables(&self) -> usize {
        std::sync::Arc::strong_count(&self.token) - 1
    }

    #[must_bind]
    pub fn make_fn(&self) -> Box<dyn Fn() + Send + Sync> {
        let token = self.token.clone();
        Box::new(move || {
            let _ = &token;
        })
    }

    #[must_bind]
    pub fn make_fn_once(&self) -> Box<dyn FnOnce() + Send> {
        let token = self.token.clone();
        Box::new(move || drop(token))
    }

    #[must_bind]
    pub fn make_impl_fn_once(&self) -> impl FnOnce() + 'static {
        let token = self.token.clone();
        move || drop(token)
    }
}
