// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use crate::std::Allocator;
use core::fmt::{Debug, Formatter, Result};
use core::mem::MaybeUninit;
use core::ops::{Deref, DerefMut};
use core::pin::Pin;
use core::ptr::null_mut;
use cref::{CMut, CMutArg, CRefArg};
use ctor::{Ctor, Infallible};

pub use operator::Delete;

/// A pointer type that uniquely owns a heap allocation of type `T`.
///
/// This type is analogous to a `Pin<Box<T, cc_std::Allocator>>` with an invalid moved-from state.
/// When working with an owned `unique_ptr` in Rust, prefer to convert it to a Rust type using
/// [`into_box`], [`into_pin_box`] or [`into_inner`].
///
/// ## Moved-from `unique_ptr`
///
/// Unlike `Box`, `unique_ptr` may hold a `nullptr` value when moved-from (via C++ move
/// semantics). This allows it to be ABI-compatible with C++'s `std::unique_ptr`. However,
/// `unique_ptr` is conventionally non-null, and some operations (e.g. [`Deref`], [`DerefMut`],
/// `as_pin`, `as_mut`, `into_box`, `into_pin_box`, `into_inner`) will panic if the pointer is
/// null. Use [`is_null`](Self::is_null) to check for null instead.
///
/// ## `unique_ptr` vs `virtual_unique_ptr`
///
/// For `T` types with virtual destructors or which overload `operator delete`, Crubit will
/// instead generate bindings to `virtual_unique_ptr`. It is UB to use `unique_ptr` in that case.
///
/// ## Shallow const vs Deep const
///
/// While C++ `unique_ptr` is only shallow-const (i.e. a `const unique_ptr<T>&` allows
/// mutating the underlying `T`), it is conventionally treated as deep-const. In order for
/// `&unique_ptr<T>` to be usable at all from Rust, we treat it as deep-const. C++ code which
/// mutates a value of type `T` while Rust has obtained a `&T` via `&unique_ptr<T>` -> `&T`
/// deref will result in undefined behavior.
#[crubit_annotate::cpp_layout_equivalent(
    cpp_type = "::std::unique_ptr<{T}>",
    include_path = "<memory>"
)]
#[crubit_annotate::cpp_move_constructible]
#[allow(non_snake_case)]
#[repr(C)]
pub struct unique_ptr<T: Sized> {
    // Invariants:
    // 1. `ptr` is either null, or allocated by C++ `new`.
    // 2. If `ptr` is not null, it is exclusively owned by this `unique_ptr`.
    // 3. the pointee is pinned.
    // Note: the pointer is mutable, but `const` for covariance.
    ptr: *const T,
}

// SAFETY: unique_ptr exclusively owns `T` and adds no additional constraints on sending the
// pointer.
unsafe impl<T: Sized + Send> Send for unique_ptr<T> {}

// SAFETY: unique_ptr has "shallow" semantics, and you cannot do anything with a `&unique_ptr`
// except pass it to C++, where the unsafe operation of internal mutability requires C++ programmers
// to prove safety.
unsafe impl<T: Sized + Sync> Sync for unique_ptr<T> {}

#[cold]
#[inline(never)]
#[track_caller]
fn into_box_null_failed() -> ! {
    panic!("attempted to convert null `unique_ptr` into `Box`");
}

#[cold]
#[inline(never)]
#[track_caller]
fn into_pin_box_null_failed() -> ! {
    panic!("attempted to convert null `unique_ptr` into `Pin<Box>`");
}

impl<T: Sized> unique_ptr<T> {
    /// Allocates a new `unique_ptr` that owns the given object.
    pub fn new(value: T) -> Self {
        Box::new_in(value, Allocator).into()
    }

    /// Allocates a new `unique_ptr` and initializes the owned object in place from `ctor`.
    ///
    /// Unlike [`unique_ptr::new`], this does not require `T` to be Rust-movable: the object is
    /// constructed directly in its final heap location.
    pub fn emplace(ctor: impl Ctor<Output = T, Error = Infallible>) -> Self {
        let Ok(this) = Self::try_emplace(ctor);
        this
    }

    /// Allocates a new `unique_ptr` and initializes the owned object in place from `ctor`,
    /// returning an error if initialization fails.
    pub fn try_emplace<E>(ctor: impl Ctor<Output = T, Error = E>) -> core::result::Result<Self, E> {
        let mut uninit = Box::new_in(MaybeUninit::<T>::uninit(), Allocator);
        // SAFETY: `uninit.as_mut_ptr()` is valid for writes and uninitialized, and the allocation
        // is never moved, so it stays pinned. If `ctor` fails, `uninit` is left uninitialized and
        // is deallocated without running `T`'s destructor. Otherwise, it is initialized.
        unsafe {
            ctor.ctor(uninit.as_mut_ptr())?;
            Ok(uninit.assume_init().into())
        }
    }

    /// Takes ownership of the provided raw pointer.
    ///
    /// # Safety
    ///
    /// `ptr` must either be null, or allocated by C++ `new`.
    ///
    /// The object must not overload `operator delete`. If the destructor is
    /// virtual, `T` must be type of the most derived class.
    ///
    /// This pins `ptr`, and the same preconditions apply as for `Pin::new_unchecked`.
    pub unsafe fn from_raw(ptr: *mut T) -> Self {
        Self { ptr }
    }

    /// Returns `true` if `this` is a null pointer.
    pub fn is_null(this: &Self) -> bool {
        this.ptr.is_null()
    }

    /// Returns a raw pointer to the contents.
    ///
    /// Note that `unique_ptr` has "shallow const" semantics: see the [type
    /// documentation](Self#shallow-const) for details.
    pub fn as_ptr(this: &Self) -> *const T {
        this.ptr
    }

    /// Returns a mutable raw pointer to the contents.
    pub fn as_mut_ptr(this: &mut Self) -> *mut T {
        this.ptr as *mut T
    }

    /// Returns a copy of the held raw pointer to the owned object.
    ///
    /// This is an associated function rather than a method taking `&self` to avoid name collisions
    /// with methods on the pointee, which `Deref` exposes.
    ///
    /// Deprecated: prefer `as_ptr` or `as_mut_ptr` instead.
    pub fn get(this: &Self) -> *mut T {
        this.ptr as *mut T
    }

    /// Releases the ownership of the object pointed to by `this`, replacing this `unique_ptr` with
    /// a null pointer.
    ///
    /// Where possible, prefer `into_raw` in order to avoid null `unique_ptr`s.
    pub fn release(this: &mut Self) -> *mut T {
        core::mem::replace(&mut this.ptr, null_mut()).cast_mut()
    }

    /// Consumes the `unique_ptr`, returning the owned pointer.
    pub fn into_raw(this: Self) -> *mut T {
        let mut this = core::mem::ManuallyDrop::new(this);
        Self::release(&mut this)
    }

    /// Consumes the `unique_ptr`, returning the owned object.
    ///
    /// # Panics
    ///
    /// Panics if `this` is null.
    #[track_caller]
    pub fn into_box(this: Self) -> Box<T, Allocator>
    where
        T: Unpin,
    {
        if unique_ptr::is_null(&this) {
            into_box_null_failed();
        }
        // SAFETY: `value` is exclusively owned by this `unique_ptr`, and `Box::from_raw`
        // preserves the pointer's alignment and size. The pointee is not pinned.
        unsafe { Box::from_raw_in(unique_ptr::into_raw(this), Allocator) }
    }

    /// Consumes the `unique_ptr`, returning the owned, pinned object.
    ///
    /// If `T: Unpin`, prefer using [`unique_ptr::into_box`].
    ///
    /// # Panics
    ///
    /// Panics if `this` is null.
    #[track_caller]
    pub fn into_pin_box(this: Self) -> Pin<Box<T, Allocator>> {
        if unique_ptr::is_null(&this) {
            into_pin_box_null_failed();
        }
        // SAFETY: `value` is exclusively owned by this `unique_ptr`, and `Box::from_raw`
        // preserves the pointer's alignment and size.
        unsafe { Pin::new_unchecked(Box::from_raw_in(unique_ptr::into_raw(this), Allocator)) }
    }

    /// Consumes the `unique_ptr`, returning the owned object.
    ///
    /// # Panics
    ///
    /// Panics if `this` is null.
    #[track_caller]
    pub fn into_inner(this: Self) -> T
    where
        T: Unpin,
    {
        *unique_ptr::into_box(this)
    }

    /// Returns an shared reference to the owned object, if-non-null, or None otherwise.
    ///
    /// Note that it is not safe to obtain a `&T` from a `&unique_ptr`, because the pointed-to `T`
    /// may be mutated when a `&unique_ptr` is shared between C++ and Rust.
    #[deprecated = "`as_ref` on `unique_ptr` has no valid use cases-- prefer `as_pin` or `as_mut`"]
    pub fn as_ref(this: &mut Self) -> Option<&T> {
        // SAFETY: `self.ptr` is either null or points to a valid, exclusively owned, `T`.
        unsafe { this.ptr.as_ref() }
    }

    /// Returns a pinned exclusive reference to the owned object.
    ///
    /// # Panics
    ///
    /// Panics if `this` is null. Use [`unique_ptr::is_null`] to check for null instead.
    #[track_caller]
    pub fn as_pin(this: &mut Self) -> Pin<&mut T> {
        // SAFETY: By `unique_ptr` invariants, `this.ptr` is either null or points to a valid,
        // exclusively owned `T`.
        let r = unsafe { (this.ptr as *mut T).as_mut() }.expect("dereferencing a null unique_ptr");
        // SAFETY: By `unique_ptr` invariants, the pointee is pinned.
        unsafe { Pin::new_unchecked(r) }
    }
}

impl<T: Unpin> unique_ptr<T> {
    /// Returns an exclusive reference to the owned object.
    ///
    /// This is an associated function rather than a method taking `&mut self` to avoid name
    /// collisions with methods on the pointee, which `DerefMut` exposes. Prefer `&mut *ptr`.
    ///
    /// # Panics
    ///
    /// Panics if `this` is null.
    #[track_caller]
    pub fn as_mut(this: &mut Self) -> &mut T {
        Pin::into_inner(unique_ptr::as_pin(this))
    }
}

/// Dereferences the `unique_ptr`.
///
/// # Panics
///
/// Panics if `self` is null. Use [`unique_ptr::is_null`] to check for null instead.
impl<T: Sized> Deref for unique_ptr<T> {
    type Target = T;

    #[track_caller]
    fn deref(&self) -> &T {
        // SAFETY: By `unique_ptr` invariants, `self.ptr` is either null or points to a valid,
        // exclusively owned `T`.
        unsafe { self.ptr.as_ref() }.expect("dereferencing a null unique_ptr")
    }
}

// SAFETY: the pointer is the stored pointer to the exclusively owned pointee (this panics on
// null), which stays valid while `*self` remains borrowed, and can't be mutated through Rust
// meanwhile, since `DerefMut` needs `&mut self`. Lets a `&unique_ptr<T>` argument be passed for a
// C++ `const T&` parameter, as deref coercion would.
unsafe impl<'a, T: Sized> CRefArg<'a, T> for &'a unique_ptr<T> {
    #[inline(always)]
    #[track_caller]
    fn into_ptr(self) -> *const T {
        if unique_ptr::is_null(self) {
            panic!("dereferencing a null unique_ptr");
        }
        unique_ptr::as_ptr(self)
    }
}
// SAFETY: as above, for an exclusively borrowed `unique_ptr`. The stored pointer is taken from
// the `&mut`, with no `&T` made on the way, so it keeps the write permission of the `&mut`.
unsafe impl<'a, T: Sized> CRefArg<'a, T> for &'a mut unique_ptr<T> {
    #[inline(always)]
    #[track_caller]
    fn into_ptr(self) -> *const T {
        if unique_ptr::is_null(self) {
            panic!("dereferencing a null unique_ptr");
        }
        unique_ptr::as_mut_ptr(self)
    }
}

// SAFETY: the pointer is the stored pointer to the exclusively owned pointee (this panics on
// null, as `DerefMut` does), which stays valid, and is reachable only through `*self`, while
// `*self` remains mutably borrowed. `T: Unpin`, as for `DerefMut`. Lets a `&mut unique_ptr<T>`
// argument be passed for a C++ `T&` parameter, as deref coercion would.
unsafe impl<'a, T: Unpin> CMutArg<'a, T> for &'a mut unique_ptr<T> {
    #[inline(always)]
    #[track_caller]
    fn into_cmut(self) -> CMut<'a, T> {
        if unique_ptr::is_null(self) {
            panic!("dereferencing a null unique_ptr");
        }
        // SAFETY: see above; the pointer is non-null.
        unsafe { CMut::from_ptr(unique_ptr::as_mut_ptr(self)) }
    }
}

/// Mutably dereferences the `unique_ptr`.
///
/// This requires `T: Unpin`, because the pointee is pinned. For other `T`, use
/// [`unique_ptr::as_pin`].
///
/// # Panics
///
/// Panics if `self` is null. Use [`unique_ptr::is_null`] to check for null instead.
impl<T: Unpin> DerefMut for unique_ptr<T> {
    #[track_caller]
    fn deref_mut(&mut self) -> &mut T {
        // SAFETY: By `unique_ptr` invariants, `self.ptr` is either null or points to a valid,
        // exclusively owned `T`. The pointee is pinned, but `T: Unpin`, so it may be moved.
        unsafe { self.ptr.cast_mut().as_mut() }.expect("dereferencing a null unique_ptr")
    }
}

// Creates a `unique_ptr` from a `T`.
impl<T> From<T> for unique_ptr<T> {
    fn from(value: T) -> Self {
        Self::new(value)
    }
}

// --- Conversions from `Box` and `Pin<Box>` to `unique_ptr` ---

impl<T> From<Box<T, Allocator>> for unique_ptr<T> {
    fn from(value: Box<T, Allocator>) -> Self {
        Self { ptr: Box::into_raw_with_allocator(value).0 }
    }
}

impl<T> From<Pin<Box<T, Allocator>>> for unique_ptr<T> {
    fn from(value: Pin<Box<T, Allocator>>) -> Self {
        Self {
            // Safety: `unique_ptr` continues to treat the pointee as pinned.
            ptr: Box::into_raw_with_allocator(unsafe { Pin::into_inner_unchecked(value) }).0,
        }
    }
}

impl<T> Drop for unique_ptr<T> {
    fn drop(&mut self) {
        if self.ptr.is_null() {
            return;
        };
        // Safety: `self.ptr` is nonnull and exclusively owned by this `unique_ptr`.
        drop(unsafe { Box::<T, Allocator>::from_raw_in(self.ptr as *mut T, Allocator) });
    }
}

impl<T: Debug> Debug for unique_ptr<T> {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        // SAFETY: By `unique_ptr` invariants, `self.ptr` is either null or points to an
        // initialized `T` whose lifetime is managed by `self`.
        if let Some(r) = unsafe { self.ptr.as_ref() } {
            Debug::fmt(r, f)
        } else {
            f.pad("null")
        }
    }
}

/// A smart pointer that owns and manages a polymorphic object with base class `T`.
///
/// This type is ABI-compatible with C++'s `std::unique_ptr<T>`, where `T` is a base class with a
/// virtual destructor.
///
/// ## Moved-from `virtual_unique_ptr`
///
/// Unlike `Box`, `virtual_unique_ptr` may hold a `nullptr` value when moved-from (via C++ move
/// semantics). This allows it to be ABI-compatible with C++'s `std::unique_ptr`. However,
/// `virtual_unique_ptr` is conventionally non-null.
///
/// ## Shallow const vs Deep const
///
/// While C++ `unique_ptr` is only shallow-const (i.e. a `const unique_ptr<T>&` allows
/// mutating the underlying `T`), it is conventionally treated as deep-const. In order for
/// `&virtual_unique_ptr<T>` to be usable at all from Rust, we treat it as deep-const. C++ code
/// which mutates a value of type `T` while Rust has obtained a `&T` via `&virtual_unique_ptr<T>` ->
/// `&T` deref will result in undefined behavior.
#[crubit_annotate::cpp_layout_equivalent(
    cpp_type = "::std::unique_ptr<{T}>",
    include_path = "<memory>"
)]
#[crubit_annotate::cpp_move_constructible]
#[allow(non_snake_case)]
#[repr(C)]
pub struct virtual_unique_ptr<T: Sized + Delete> {
    // Invariants:
    // 1. `ptr` is either null, or allocated by C++ `new`.
    // 2. If `ptr` is not null, it is exclusively owned by this `virtual_unique_ptr`.
    // 3. the pointee is pinned.
    // Note: the pointer is mutable, but `const` for covariance.
    ptr: *const T,
}

// SAFETY: Same as for `unique_ptr`
unsafe impl<T: Sized + Delete + Send> Send for virtual_unique_ptr<T> {}

// SAFETY: Same as for `unique_ptr`.
unsafe impl<T: Sized + Delete + Sync> Sync for virtual_unique_ptr<T> {}

impl<T: Sized + Delete> virtual_unique_ptr<T> {
    /// Takes ownership of the provided raw pointer to a polymorphic type.
    ///
    /// If `T` doesn't implement `Delete`, use [`unique_ptr`] instead.
    ///
    /// Deprecated: prefer `from_raw`.
    ///
    /// # Safety
    ///
    /// `ptr` must either be null, or allocated by C++ `new`.
    ///
    /// This pins `ptr`, and the same preconditions apply as for `Pin::new_unchecked`.
    pub unsafe fn new(ptr: *mut T) -> Self {
        // SAFETY: Forwarding to `from_raw` which has identical preconditions.
        unsafe { Self::from_raw(ptr) }
    }

    /// Takes ownership of the provided raw pointer to a polymorphic type.
    ///
    /// If `T` doesn't implement `Delete`, use [`unique_ptr`] instead.
    ///
    /// # Safety
    ///
    /// `ptr` must either be null, or allocated by C++ `new`.
    ///
    /// This pins `ptr`, and the same preconditions apply as for `Pin::new_unchecked`.
    pub unsafe fn from_raw(ptr: *mut T) -> Self {
        Self { ptr }
    }

    /// Returns a raw pointer to the contents.
    ///
    /// Note that `virtual_unique_ptr` has "shallow const" semantics: see the
    /// [type documentation](Self#shallow-const) for details.
    pub fn as_ptr(this: &Self) -> *const T {
        this.ptr
    }

    /// Returns a mutable raw pointer to the contents.
    pub fn as_mut_ptr(this: &mut Self) -> *mut T {
        this.ptr as *mut T
    }

    /// Returns a copy of the held raw pointer to the owned object.
    ///
    /// This is an associated function rather than a method taking `&self` to avoid name collisions
    /// with methods on the pointee, which `Deref` exposes.
    ///
    /// Deprecated: prefer `as_ptr` or `as_mut_ptr` instead.
    pub fn get(this: &Self) -> *mut T {
        this.ptr as *mut T
    }

    /// Returns `true` if `this` is a null pointer.
    pub fn is_null(this: &Self) -> bool {
        this.ptr.is_null()
    }

    /// Releases the ownership of the object pointed to by `this`, replacing this `unique_ptr` with
    /// a null pointer.
    ///
    /// Where possible, prefer `into_raw` in order to avoid null `unique_ptr`s.
    pub fn release(this: &mut Self) -> *mut T {
        core::mem::replace(&mut this.ptr, null_mut()).cast_mut()
    }

    /// Consumes the `unique_ptr`, returning the owned pointer.
    pub fn into_raw(this: Self) -> *mut T {
        let mut this = core::mem::ManuallyDrop::new(this);
        Self::release(&mut this)
    }

    /// Returns an shared reference to the owned object, if-non-null, or None otherwise.
    ///
    /// Note that it is not safe to obtain a `&T` from a `&unique_ptr`, because the pointed-to `T`
    /// may be mutated when a `&unique_ptr` is shared between C++ and Rust.
    #[deprecated = "`as_ref` on `virtual_unique_ptr` has no valid use cases-- prefer `as_pin`"]
    pub fn as_ref(this: &mut Self) -> Option<&T> {
        // SAFETY: `this.ptr` is either null or points to a valid, exclusively owned, `T`.
        unsafe { this.ptr.as_ref() }
    }

    /// Returns a pinned exclusive reference to the owned object.
    ///
    /// # Panics
    ///
    /// Panics if `this` is null. Use [`virtual_unique_ptr::is_null`] to check for null instead.
    #[track_caller]
    pub fn as_pin(this: &mut Self) -> Pin<&mut T> {
        // SAFETY: By `virtual_unique_ptr` invariants, `this.ptr` is either null or points to a
        // valid, exclusively owned `T`.
        let r = unsafe { (this.ptr as *mut T).as_mut() }
            .expect("dereferencing a null virtual_unique_ptr");
        // SAFETY: By `virtual_unique_ptr` invariants, the pointee is pinned.
        unsafe { Pin::new_unchecked(r) }
    }
}

impl<T: Delete> From<T> for virtual_unique_ptr<T> {
    fn from(value: T) -> Self {
        unique_ptr::new(value).into()
    }
}

impl<T: Delete> From<unique_ptr<T>> for virtual_unique_ptr<T> {
    fn from(value: unique_ptr<T>) -> Self {
        Self { ptr: unique_ptr::into_raw(value) }
    }
}

/// Dereferences the `virtual_unique_ptr`.
///
/// # Panics
///
/// Panics if `self` is null. Use [`virtual_unique_ptr::is_null`] to check for null instead.
impl<T: Delete> Deref for virtual_unique_ptr<T> {
    type Target = T;

    #[track_caller]
    fn deref(&self) -> &T {
        // SAFETY: By `virtual_unique_ptr` invariants, `self.ptr` is either null or points to a
        // valid, exclusively owned `T`.
        unsafe { self.ptr.as_ref() }.expect("dereferencing a null virtual_unique_ptr")
    }
}

// SAFETY: as for `unique_ptr`: the pointer is the stored pointer to the exclusively owned pointee
// (this panics on null), which stays valid while `*self` remains borrowed, and can't be mutated
// through Rust meanwhile, since `DerefMut` needs `&mut self`.
unsafe impl<'a, T: Delete> CRefArg<'a, T> for &'a virtual_unique_ptr<T> {
    #[inline(always)]
    #[track_caller]
    fn into_ptr(self) -> *const T {
        if virtual_unique_ptr::is_null(self) {
            panic!("dereferencing a null virtual_unique_ptr");
        }
        virtual_unique_ptr::as_ptr(self)
    }
}
// SAFETY: as for `&mut unique_ptr<T>`.
unsafe impl<'a, T: Delete> CRefArg<'a, T> for &'a mut virtual_unique_ptr<T> {
    #[inline(always)]
    #[track_caller]
    fn into_ptr(self) -> *const T {
        if virtual_unique_ptr::is_null(self) {
            panic!("dereferencing a null virtual_unique_ptr");
        }
        virtual_unique_ptr::as_mut_ptr(self)
    }
}

/// Mutably dereferences the `virtual_unique_ptr`.
///
/// This requires `T: Unpin`, because the pointee is pinned. For other `T`, use
/// [`virtual_unique_ptr::as_pin`].
///
/// # Panics
///
/// Panics if `self` is null. Use [`virtual_unique_ptr::is_null`] to check for null instead.
impl<T: Delete + Unpin> DerefMut for virtual_unique_ptr<T> {
    #[track_caller]
    fn deref_mut(&mut self) -> &mut T {
        // SAFETY: By `virtual_unique_ptr` invariants, `self.ptr` is either null or points to a
        // valid, exclusively owned `T`. The pointee is pinned, but `T: Unpin`, so it may be
        // moved.
        unsafe { self.ptr.cast_mut().as_mut() }.expect("dereferencing a null virtual_unique_ptr")
    }
}

// SAFETY: as for `unique_ptr`: the pointer is the stored pointer to the exclusively owned pointee
// (this panics on null), which stays valid, and is reachable only through `*self`, while `*self`
// remains mutably borrowed.
unsafe impl<'a, T: Delete + Unpin> CMutArg<'a, T> for &'a mut virtual_unique_ptr<T> {
    #[inline(always)]
    #[track_caller]
    fn into_cmut(self) -> CMut<'a, T> {
        if virtual_unique_ptr::is_null(self) {
            panic!("dereferencing a null virtual_unique_ptr");
        }
        // SAFETY: see above; the pointer is non-null.
        unsafe { CMut::from_ptr(virtual_unique_ptr::as_mut_ptr(self)) }
    }
}

impl<T: Delete> Drop for virtual_unique_ptr<T> {
    fn drop(&mut self) {
        if self.ptr.is_null() {
            return;
        };
        unsafe {
            // SAFETY: valid and allocated with `new` per type invariants.
            T::delete(self.ptr as *mut T);
        }
    }
}

impl<T: Delete + Debug> Debug for virtual_unique_ptr<T> {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        // SAFETY: By `virtual_unique_ptr` invariants, `self.ptr` is either null or points to an
        // initialized `T` whose lifetime is managed by `self`.
        if let Some(r) = unsafe { self.ptr.as_ref() } {
            Debug::fmt(r, f)
        } else {
            f.pad("null")
        }
    }
}
