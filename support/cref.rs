// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#![no_std]
#![deny(missing_docs, warnings)]

//! This crate defines Rust types which correspond to C++ references:
//!
//! * `CRef<T>` <-> `const T&`
//! * `CMut<T>` <-> `T&`

extern crate alloc;

use core::marker::PhantomData;
use core::pin::Pin;
use core::ptr::NonNull;

/// A reference similar to `const T&` in C++.
///
/// During its lifetime, this reference is guaranteed to be non-null,
/// non-dangling, and point to a value of type `T`.
///
/// Unlike Rust's shared references, mutations to the pointed-to value may occur
/// while this reference is still in use.
///
/// Additionally, the target value does not move while this reference lives. For a target that
/// C++ owns, or one reached through `Pin`, it stays in place until it is dropped, as `Pin<&T>`
/// requires. A `CRef` made from a Rust borrow of a value that isn't pinned promises no more than
/// "doesn't move while the `CRef` lives": the value may move once the borrow ends. See
/// [`CRef::unchanging`].
///
/// # Layout
///
/// `CRef<'a, T>` is `#[repr(transparent)]` over `NonNull<T>`, and this is part
/// of its API: it has the same size, alignment, and function-call ABI as
/// `NonNull<T>`. When `T: Sized`, it can cross an `extern "C"` boundary as a
/// `const T*` or `const T&`, and by the `std::option` representation guarantee,
/// `Option<CRef<'a, T>>` has the same size, alignment, and ABI as `*const T`,
/// with `None` as null.
#[repr(transparent)]
pub struct CRef<'a, T: ?Sized> {
    // Invariant: `ptr` is non-null, non-dangling, and points to a valid value of type `T`, which
    // doesn't move during `'a`. (It need not stay in place after `'a`: see `unchanging`.)
    ptr: NonNull<T>,
    marker: PhantomData<&'a T>,
}

impl<'a, T: ?Sized> CRef<'a, T> {
    /// Creates a `CRef` from a Rust reference.
    ///
    /// This method is only usable if `T: Unpin`. For other types, use `Box::pin` or `std::pin::pin`
    /// to create a pinned reference, then pass it to `CRef::from_pin`.
    pub const fn from_ref(r: &'a T) -> Self
    where
        T: Unpin,
    {
        // Safety: `r` is a valid Rust reference, so it is non-null, non-dangling, and points to a
        // valid value of type `T`.
        unsafe { Self::from_ptr(r) }
    }

    /// Creates a `CRef` from a pinned Rust reference.
    pub const fn from_pin(r: Pin<&'a T>) -> Self {
        // Safety: `r` is a valid pinned Rust reference, so it is non-null, non-dangling, and points
        // to a valid value of type `T`.
        unsafe { Self::from_ptr(Pin::get_ref(r)) }
    }

    /// Creates a `CRef` from a raw pointer.
    ///
    /// # Safety
    ///
    /// `ptr` must be non-null, non-dangling, and point to a value of type `T` for the lifetime of
    /// the resulting `CRef`, and the value must not move during that lifetime.
    pub const unsafe fn from_ptr(ptr: *const T) -> Self {
        // Safety: `ptr` is a valid pointer to a `T`, so it is non-null, non-dangling, and points to
        // a valid value of type `T`.
        CRef { ptr: unsafe { NonNull::new_unchecked(ptr as *mut _) }, marker: PhantomData }
    }

    /// Returns a pinned reference to the target value. The target value *must* be unchanged
    /// for the lifetime of the returned reference.
    ///
    /// # Safety
    ///
    /// The target value of this reference must not be mutated during the lifetime of the returned
    /// reference.
    ///
    /// If `T` is not `Unpin`, the target must also stay where it is until it is dropped, as `Pin`
    /// requires. That holds if `T` is a C++ class or struct from Crubit bindings (not a union),
    /// since safe Rust only holds those pinned; otherwise (a union, or a Rust-defined `!Unpin` type
    /// borrowed as `&value`) you must know the target is pinned.
    pub const unsafe fn unchanging(this: Self) -> Pin<&'a T> {
        // Safety: the caller guarantees that the target isn't mutated, and, if `T` is not `Unpin`,
        // that it stays in place until dropped.
        unsafe { Pin::new_unchecked(&*this.ptr.as_ptr()) }
    }

    /// Converts this `CRef` to a `CMut` as if by C++'s `const_cast` conversion.
    ///
    /// # Safety
    ///
    /// The target value must be valid to mutate on the current thread. This is *not* valid to use
    /// with a `CRef` that was created via a Rust `&T` or `Pin<&T>`, e.g. via `CRef::from_ref` or
    /// `CRef::from_pin`, or from a Rust borrow passed for a C++ `const T&` parameter. The resulting
    /// `CMut` carries the same promise about where the target stays as this `CRef`: its
    /// `unchanging` and `unique` need the same condition for a `!Unpin` `T` (see
    /// [`CRef::unchanging`]).
    pub const unsafe fn const_cast(this: Self) -> CMut<'a, T> {
        CMut { ptr: this.ptr, marker: PhantomData }
    }

    /// Returns a raw pointer to the target value.
    pub const fn as_ptr(this: Self) -> *const T {
        this.ptr.as_ptr()
    }
}

/// A reference similar to `T&` in C++.
///
/// During its lifetime, this reference is guaranteed to be non-null,
/// non-dangling, and point to a value of type `T` which is valid to mutate on
/// the current thread.
///
/// Unlike Rust's mutable references, `CMut` is not guaranteed to be unique,
/// and other reads and writes to the pointed-to value may occur while this
/// reference is still in use. APIs which use `CMut` to mutate a value should
/// avoid mutations which may invalidate other existing references, such
/// as via iterator invalidation, setting an optional to "none" while a
/// reference to the innards persists, or any other invalidation of a
/// "child group" (see https://verdagon.dev/blog/group-borrowing#child-groups).
///
/// Additionally, the target value does not move while this reference lives. For a target that
/// C++ owns, or one reached through `Pin`, it stays in place until it is dropped, as
/// `Pin<&mut T>` requires. A `CMut` made from a Rust borrow of a value that isn't pinned promises
/// no more than "doesn't move while the `CMut` lives". See [`CMut::unique`].
///
/// # Layout
///
/// `CMut<'a, T>` is `#[repr(transparent)]` over `NonNull<T>`, and this is part
/// of its API: it has the same size, alignment, and function-call ABI as
/// `NonNull<T>`. When `T: Sized`, it can cross an `extern "C"` boundary as a
/// `T*` or `T&`, and by the `std::option` representation guarantee,
/// `Option<CMut<'a, T>>` has the same size, alignment, and ABI as `*mut T`,
/// with `None` as null.
#[repr(transparent)]
pub struct CMut<'a, T: ?Sized> {
    // Invariant: `ptr` is non-null, non-dangling, and points to a valid value of type `T`, which
    // doesn't move during `'a`. (It need not stay in place after `'a`: see `unique`.)
    ptr: NonNull<T>,
    marker: PhantomData<&'a mut T>,
}

impl<'a, T: ?Sized> CMut<'a, T> {
    /// Creates a `CMut` from a Rust reference.
    ///
    /// This method is only usable if `T: Unpin`. For other types, use `Box::pin` or `std::pin::pin`
    /// to create a pinned reference, then pass it to `CMut::from_pin`.
    pub const fn from_ref(r: &'a mut T) -> Self
    where
        T: Unpin,
    {
        // Safety: `r` is a valid Rust reference, so it is non-null, non-dangling, and points to a
        // valid value of type `T`.
        unsafe { Self::from_ptr(r as *mut T) }
    }

    /// Creates a `CMut` from a pinned Rust reference.
    pub const fn from_pin(r: Pin<&'a mut T>) -> Self {
        // Safety: `r` is a valid pinned Rust reference, so it is non-null, non-dangling, and points
        // to a valid value of type `T`.
        unsafe { Self::from_ptr(Pin::into_inner_unchecked(r) as *mut _) }
    }

    /// Creates a `CMut` from a raw pointer.
    ///
    /// # Safety
    ///
    /// For the remainder of the resulting `CMut`'s lifetime, `ptr` must be non-null, non-dangling,
    /// and point to a value of type `T` which is valid to mutate on the current thread, and the
    /// value must not move.
    pub const unsafe fn from_ptr(ptr: *mut T) -> Self {
        // Safety: `ptr` is a valid pointer to a `T`, so it is non-null, non-dangling, and points to
        // a valid value of type `T`.
        CMut { ptr: unsafe { NonNull::new_unchecked(ptr) }, marker: PhantomData }
    }

    /// Converts this `CMut` to a `CRef`.
    ///
    /// This conversion is "free" and does not impose any additional safety requirements.
    pub const fn into_const(this: Self) -> CRef<'a, T> {
        // Safety: `this` is a valid pointer to a `T`, so it is non-null, non-dangling, and points
        // to a valid value of type `T`.
        unsafe { CRef::from_ptr(this.ptr.as_ptr()) }
    }

    /// Returns a pinned reference to the target value. The target value *must* be unchanged
    /// for the lifetime of the returned reference.
    ///
    /// # Safety
    ///
    /// The target value of this reference must not be mutated during the lifetime of the returned
    /// reference.
    ///
    /// If `T` is not `Unpin`, the target must also stay where it is until it is dropped, as `Pin`
    /// requires. That holds if `T` is a C++ class or struct from Crubit bindings (not a union),
    /// since safe Rust only holds those pinned; otherwise (a union, or a Rust-defined `!Unpin` type
    /// borrowed as `&value`) you must know the target is pinned.
    pub const unsafe fn unchanging(this: Self) -> Pin<&'a T> {
        // Safety: the caller guarantees that the target isn't mutated, and, if `T` is not `Unpin`,
        // that it stays in place until dropped.
        unsafe { Pin::new_unchecked(&*this.ptr.as_ptr()) }
    }

    /// Returns a pinned mutable reference to the target value.
    ///
    /// # Safety
    ///
    /// For the lifetime of the returned reference, the target value of the reference must not be
    /// mutated or read via any other pointers or references.
    ///
    /// If `T` is not `Unpin`, the target must also stay where it is until it is dropped, as `Pin`
    /// requires. That holds if `T` is a C++ class or struct from Crubit bindings (not a union),
    /// since safe Rust only holds those pinned; otherwise (a union, or a Rust-defined `!Unpin` type
    /// borrowed as `&value`) you must know the target is pinned.
    pub const unsafe fn unique(this: Self) -> Pin<&'a mut T> {
        // Safety: the caller guarantees exclusive access, and, if `T` is not `Unpin`, that the
        // target stays in place until dropped.
        unsafe { Pin::new_unchecked(&mut *this.ptr.as_ptr()) }
    }

    /// Returns a regular (non-pinned) mutable reference to the target value.
    /// This method is only available if `T: Unpin`.
    ///
    /// This method is equivalent to `Pin::into_inner(CMut::unique(c_mut))`.
    ///
    /// # Safety
    ///
    /// For the lifetime of the returned reference, the target value of the reference must not be
    /// mutated or read via any other pointers or references.
    pub const unsafe fn unpin_unique(this: Self) -> &'a mut T
    where
        T: Unpin,
    {
        // Safety: this function has the same safety requirements as `CMut::unique`.
        Pin::into_inner(unsafe { CMut::unique(this) })
    }

    /// Returns a raw pointer to the target value.
    pub const fn as_ptr(this: Self) -> *const T {
        this.ptr.as_ptr()
    }

    /// Returns a raw mutable pointer to the target value.
    pub const fn as_mut_ptr(this: Self) -> *mut T {
        this.ptr.as_ptr()
    }
}

// Both `CRef` and `CMut` are unconditionally `Clone` and `Copy`, as both
// assume that shared mutable access may occur.
impl<'a, T: ?Sized> Copy for CRef<'a, T> {}
impl<'a, T: ?Sized> Clone for CRef<'a, T> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<'a, T: ?Sized> Copy for CMut<'a, T> {}
impl<'a, T: ?Sized> Clone for CMut<'a, T> {
    fn clone(&self) -> Self {
        *self
    }
}

// `CRef` and `CMut` are unconditionally `Unpin`, as they are just pointers.
//
// They do imply, however, that the pointed-to object doesn't move while they live (see the type
// documentation for how much longer), and `&mut T` may only be acquired from them if `T: Unpin`.
impl<'a, T: ?Sized> Unpin for CRef<'a, T> {}
impl<'a, T: ?Sized> Unpin for CMut<'a, T> {}

/// A trait corresponding to the common C++ notion of "thread-safe" types.
///
/// A type is `ThreadSafe` if its `const` and non-`const` methods and APIS are safe to access
/// concurrently via multiple threads.
///
/// `CRef<T>` and `CMut<T>` are only `Send` or `Sync` when `T: ThreadSafe`. Today that never
/// happens: `ThreadSafe` is private and nothing implements it, not even classes marked
/// `CRUBIT_THREAD_SAFE`, so the `Send` and `Sync` impls below never apply and no handle can be
/// sent or shared between threads.
///
/// When accessing only `const` methods across multiple threads concurrently,
/// prefer to share a `&T` or `Pin<&T>` between threads, and then downgrade to
/// a `CRef<T>` using `CRef::from_ref` or `CRef::from_pin`.
///
/// Other C++ threading concepts align with existing Rust traits:
/// * Thread-compatible types: `const` methods of these types may be accessed concurrently.
///   Thread-compatible types are `Sync` and `Send`, but not `ThreadSafe`.
/// * Thread-unsafe types: neither `const` nor non-`const` methods may be accessed concurrently.
///   Thread-unsafe types are not `Sync`. In some cases, they may additionally have affinity to a
///   particular thread, additionally making them not `Send`.
///
/// # Safety
///
/// This trait is only safe to implement if all functions which consume a `CRef<Self>` or
/// `CMut<Self>` can be invoked concurrently from any thread.
unsafe trait ThreadSafe {}
unsafe impl<'a, T: ThreadSafe + ?Sized> Send for CRef<'a, T> {}
unsafe impl<'a, T: ThreadSafe + ?Sized> Sync for CRef<'a, T> {}
unsafe impl<'a, T: ThreadSafe + ?Sized> Send for CMut<'a, T> {}
unsafe impl<'a, T: ThreadSafe + ?Sized> Sync for CMut<'a, T> {}

mod private {
    // https://rust-lang.github.io/api-guidelines/future-proofing.html#sealed-traits-protect-against-downstream-implementations-c-sealed
    pub trait Sealed {}
}

/// A trait for types that can act like a `CRef<T>`.
///
/// # Safety
///
/// Types which implement this trait must be freely transmutable to a `CRef<Target>`.
pub unsafe trait CRefLike<'a>: private::Sealed {
    /// The type of the value being referenced.
    type Target;

    /// Converts `self` to a `CRef<'a, Self::Target>` as if by `transmute`.
    fn into_cref(self) -> CRef<'a, Self::Target>
    where
        Self: Sized,
    {
        // Safety: implementing this trait guarantees that transmuting `Self` to
        // `CRef<'a, Self::Target>` is valid.
        unsafe { *(&self as *const Self as *const CRef<'a, Self::Target>) }
    }
}

/// A trait for types that can act like a `CMut<T>`.
///
/// # Safety
///
/// Types which implement this trait must be freely transmutable to a `CMut<Target>`.
pub unsafe trait CMutLike<'a>: CRefLike<'a> {
    /// Converts `self` to a `CRef<'a, Self::Target>` as if by `transmute`.
    fn into_cmut(mut self) -> CMut<'a, Self::Target>
    where
        Self: Sized,
    {
        // Safety: implementing this trait guarantees that transmuting `Self` to
        // `CMut<'a, Self::Target>` is valid.
        unsafe { *(&mut self as *mut Self as *mut CMut<'a, Self::Target>) }
    }
}

/// A macro designed for use in autogenerated Rust bindings to C++ APIs.
///
/// When used in argument position, this will accept any type which acts like
/// a const reference to the target type.
///
/// Note that use of this macro in argument position will result in a function which is generic
/// over the argument type. As with other conversion-style generics, prefer to perform the
/// converison and then immediately delegate to a non-generic helper function in order to avoid
/// monomorphization-induced code bloat.
#[macro_export]
macro_rules! CRefTo {
    ($lt:lifetime, $target_type:ty) => {
        impl $crate::CRefLike<$lt, Target=$target_type>
    }
}

/// A macro designed for use in autogenerated Rust bindings to C++ APIs.
///
/// When used in argument position, this will accept any type which acts like
/// a const reference to the target type.
///
/// Note that use of this macro in argument position will result in a function which is generic
/// over the argument type. As with other conversion-style generics, prefer to perform the
/// converison and then immediately delegate to a non-generic helper function in order to avoid
/// monomorphization-induced code bloat.
#[macro_export]
macro_rules! CMutTo {
    ($lt:lifetime, $target_type:ty) => {
        impl $crate::CMutLike<$lt, Target=$target_type>
    }
}

impl<'a, T> private::Sealed for CRef<'a, T> {}
impl<'a, T> private::Sealed for CMut<'a, T> {}
impl<T> private::Sealed for &T {}
impl<T> private::Sealed for &mut T {}
impl<T> private::Sealed for Pin<&T> {}
impl<T> private::Sealed for Pin<&mut T> {}

unsafe impl<'a, T> CRefLike<'a> for CRef<'a, T> {
    type Target = T;
}
unsafe impl<'a, T> CRefLike<'a> for CMut<'a, T> {
    type Target = T;
}
unsafe impl<'a, T> CMutLike<'a> for CMut<'a, T> {}
unsafe impl<'a, T> CRefLike<'a> for &'a T
where
    T: Unpin,
{
    type Target = T;
}
unsafe impl<'a, T> CRefLike<'a> for &'a mut T
where
    T: Unpin,
{
    type Target = T;
}
unsafe impl<'a, T> CMutLike<'a> for &'a mut T where T: Unpin {}
unsafe impl<'a, T> CRefLike<'a> for Pin<&'a T> {
    type Target = T;
}
unsafe impl<'a, T> CRefLike<'a> for Pin<&'a mut T> {
    type Target = T;
}
unsafe impl<'a, T> CMutLike<'a> for Pin<&'a mut T> {}

mod private_arg {
    pub trait Sealed {}
}

/// The arguments that a generated binding accepts for a C++ `const T&` parameter.
///
/// It exists so that one parameter takes both Rust references and the C++ handles
/// ([`CRef`], [`CMut`]) that other C++ functions return. A plain `&T` parameter couldn't take a
/// handle: a handle can't become a `&T` without `unsafe`, because C++ may change the object while
/// the `&T` lives. A `const T&` parameter only reads the object during the call, so any of these
/// can be passed safely.
///
/// ```ignore
/// // C++: int Size(const Doc& d);
/// // Rust: pub fn Size<'a>(d: impl CRefArg<'a, Doc>) -> c_int;
/// Size(&doc);           // a Rust reference
/// Size(h);              // h: CRef<Doc> or CMut<Doc>, e.g. returned by C++
/// Size(&boxed_doc);     // boxed_doc: Box<Doc>, as deref coercion would allow
/// ```
///
/// What you can pass, for a parameter of type `const T&`:
///
/// * `&T`, `Pin<&T>` and `Pin<&mut T>`, for every `T` (including `!Unpin` ones), and `&mut T`
///   if `T: Unpin`;
/// * `CRef<T>` and `CMut<T>`;
/// * a reference to a smart pointer or reference to `T`, as deref coercion would accept: `&&T`,
///   `&Box<T>`, `&mut Box<T>`, `&Rc<T>`, `&Arc<T>`, `&Pin<&T>`, `&Pin<&mut T>` and
///   `&Pin<Box<T>>`, `&&mut T` if `T: Unpin`, and in `cc_std`, references to `unique_ptr<T>` and
///   `virtual_unique_ptr<T>`.
///
/// Things to watch for:
///
/// * The argument is taken by value, so a `&mut T` variable is moved into the call, not
///   reborrowed. To keep using it, reborrow: `Size(&*x)` or `Size(&mut *x)`.
/// * Other `Deref` types aren't accepted, such as `Ref<T>` from a `RefCell`, a `MutexGuard<T>`,
///   or your own smart pointer. Dereference them yourself: `Size(&*guard)` (or `&**x` through a
///   reference).
///
/// # Implementation notes
///
/// `T` is a type parameter rather than an associated type, so that one argument type can be a
/// `CRefArg` for several targets (`&Box<T>` is one for both `Box<T>` and `T`); the generated
/// signature picks the target.
///
/// Unlike [`CRefLike`], `&T` is accepted for every `T`, including `!Unpin` types (C++ classes
/// that can't be moved by `memcpy`): the Rust borrow keeps the referent in place for `'a`. A
/// `CRef` that the bindings make from the argument, including one they return with the
/// argument's lifetime, promises only that. A C++ class from Crubit bindings is always pinned, so
/// this only matters for a union or a Rust-defined `!Unpin` type: see the condition on
/// [`CRef::unchanging`].
///
/// `&mut T` is accepted only if `T: Unpin`. A C++ object whose type isn't `Unpin` is always
/// pinned, so safe Rust never holds a `&mut` to one; a `&mut` to such a value means a Rust value
/// that isn't pinned. Pass `&x` or `Pin<&mut T>` for those.
///
/// To accept another smart pointer `Ptr<T>`, implement this trait for `&'a Ptr<T>`, and for
/// `&'a mut Ptr<T>` if a mutable reference to it should be accepted too, as the Safety section
/// below requires. The `'a` bound on `Self` makes the compiler check that the argument is
/// borrowed for `'a`. Only references, `Pin`s and the handles can implement it (any crate may add
/// an impl for `&'a Ptr<T>`); a by-value `Ptr<T>` can't, since nothing would keep the referent
/// alive for `'a` after `into_ptr` consumes it.
///
/// # Safety
///
/// `into_ptr` must return a non-null pointer to a `T` that stays valid for `'a`, independently of
/// `self`, and that Rust doesn't mutate meanwhile, other than through `UnsafeCell`.
///
/// The callee may read through the pointer. It may write only bytes that `T` puts in an
/// `UnsafeCell` (Crubit binds C++ `mutable` fields as `Cell`), as through a `&T`, with one
/// exception: if the argument gives exclusive access to the `T` for `'a`, the callee may write any
/// byte of it during `'a`, as C++ may after a `const_cast` of a non-const object. In this crate,
/// those arguments are `&mut T`, `&mut Box<T>`, `&mut Pin<Box<T>>`, `&mut &mut T`, `Pin<&mut T>`
/// and `&mut Pin<&mut T>`; impls in other crates add more, e.g. `cc_std`'s `&mut unique_ptr<T>`.
/// Any impl for an argument that gives exclusive access, in this crate or another, must return a
/// pointer that keeps the argument's write permission: take it from the consumed `&mut` or the
/// pointer's own stored pointer (e.g. `ptr::from_mut(self)`, `&raw mut **self` via `DerefMut`, or
/// `unique_ptr::get`), never through a `&T` made on the way (such as `Deref`).
///
/// No other argument may be written through. In particular, `&Rc<T>`, `&mut Rc<T>`, `&Arc<T>`
/// and `&mut Arc<T>` give no exclusive access, since other clones may share the target, and an
/// impl for a shared owner must not claim it. A `CMut` argument may be written through only under
/// the promise of its own `unsafe` routes (see [`CMut`]): it is `Copy`, not an exclusive borrow.
#[diagnostic::on_unimplemented(
    message = "`{Self}` can't be passed for a C++ `const {T}&` parameter",
    label = "expected a reference to `{T}`, or a `CRef<{T}>`"
)]
pub unsafe trait CRefArg<'a, T: ?Sized>: private_arg::Sealed + Sized + 'a {
    /// Returns a pointer to the referent, valid for `'a`.
    #[track_caller]
    fn into_ptr(self) -> *const T;
}

impl<S: ?Sized> private_arg::Sealed for &S {}
impl<S: ?Sized> private_arg::Sealed for &mut S {}
impl<T: ?Sized> private_arg::Sealed for Pin<&T> {}
impl<T: ?Sized> private_arg::Sealed for Pin<&mut T> {}
impl<T: ?Sized> private_arg::Sealed for CRef<'_, T> {}
impl<T: ?Sized> private_arg::Sealed for CMut<'_, T> {}

/// Implements [`CRefArg<'a, T>`](CRefArg) for `&'a X` and `&'a mut X`, as deref coercion would
/// accept them for a `&T` parameter. `shared` and `exclusive` compute the pointer from `self`,
/// a `&'a X` and a `&'a mut X`. `exclusive` must not make a `&T` on the way, so that the pointer
/// keeps the write permission of the `&mut` (see the Safety section of [`CRefArg`]).
macro_rules! cref_arg_by_ref {
    (
        impl[$($generics:tt)*] for $X:ty => $T:ty, where_mut[$($mut_bounds:tt)*],
        shared: |$s:ident| $shared:expr,
        exclusive: |$m:ident| $exclusive:expr $(,)?
    ) => {
        unsafe impl<'a, $($generics)*> CRefArg<'a, $T> for &'a $X {
            #[inline(always)]
            #[track_caller]
            fn into_ptr(self) -> *const $T {
                let $s = self;
                $shared
            }
        }
        unsafe impl<'a, $($generics)*> CRefArg<'a, $T> for &'a mut $X
        where
            $($mut_bounds)*
        {
            #[inline(always)]
            #[track_caller]
            fn into_ptr(self) -> *const $T {
                let $m = self;
                $exclusive
            }
        }
    };
}

// SAFETY: a `&'a T` borrows the `T` for `'a`, and a `&'a mut T` borrows it exclusively. `T: Unpin`
// for `&mut T`: a `&mut` to a `!Unpin` value means a Rust value that isn't pinned (see above).
cref_arg_by_ref! {
    impl[T: ?Sized] for T => T, where_mut[T: Unpin],
    shared: |r| r,
    exclusive: |r| core::ptr::from_mut(r),
}
// SAFETY: as for `T`, through the `Box`, which owns its value.
cref_arg_by_ref! {
    impl[T: ?Sized] for alloc::boxed::Box<T> => T, where_mut[],
    shared: |r| &raw const **r,
    exclusive: |r| &raw mut **r,
}
// SAFETY: an `Rc`'s value is on the heap, at an address that doesn't change, and it can't be
// mutated through Rust (`Rc::get_mut` needs `&mut Rc`, which is borrowed here) or freed while
// this `Rc` is borrowed. Other clones may share it, so this gives no exclusive access.
cref_arg_by_ref! {
    impl[T: ?Sized] for alloc::rc::Rc<T> => T, where_mut[],
    shared: |r| alloc::rc::Rc::as_ptr(r),
    exclusive: |r| alloc::rc::Rc::as_ptr(r),
}
// SAFETY: as for `Rc`.
cref_arg_by_ref! {
    impl[T: ?Sized] for alloc::sync::Arc<T> => T, where_mut[],
    shared: |r| alloc::sync::Arc::as_ptr(r),
    exclusive: |r| alloc::sync::Arc::as_ptr(r),
}
// SAFETY: as for `Box<T>`: the `Pin` only adds the promise that the value doesn't move. `Pin<P>`
// has the same layout as `P`, and only the address is taken: nothing is moved, and no `&T` is
// made on the way.
cref_arg_by_ref! {
    impl[T: ?Sized] for Pin<alloc::boxed::Box<T>> => T, where_mut[],
    shared: |r| unsafe {
        &raw const **(r as *const Pin<alloc::boxed::Box<T>> as *const alloc::boxed::Box<T>)
    },
    exclusive: |r| unsafe {
        &raw mut **(r as *mut Pin<alloc::boxed::Box<T>> as *mut alloc::boxed::Box<T>)
    },
}
// SAFETY: as for `&mut T`: a borrow of the `Pin<&mut T>` keeps the `T` borrowed for as long as
// `self` is. `Pin<P>` has the same layout as `P`, and only the address is taken.
cref_arg_by_ref! {
    impl['p, T: ?Sized] for Pin<&'p mut T> => T, where_mut[],
    shared: |r| unsafe { &raw const **(r as *const Pin<&'p mut T> as *const &'p mut T) },
    exclusive: |r| unsafe { &raw mut **(r as *mut Pin<&'p mut T> as *mut &'p mut T) },
}
// SAFETY: as for `&T`.
cref_arg_by_ref! {
    impl['p, T: ?Sized] for Pin<&'p T> => T, where_mut[],
    shared: |r| Pin::get_ref(*r),
    exclusive: |r| Pin::get_ref(*r),
}
// SAFETY: as for `T`, through one more reference, which keeps the `T` borrowed for as long as
// `self` is.
cref_arg_by_ref! {
    impl['r, T: ?Sized] for &'r T => T, where_mut[],
    shared: |r| *r,
    exclusive: |r| *r,
}
// SAFETY: as for `&mut T`, through one more reference, which keeps the `T` (exclusively) borrowed
// for as long as `self` is. `T: Unpin`, as for a `&mut T` argument.
cref_arg_by_ref! {
    impl['r, T: ?Sized + Unpin] for &'r mut T => T, where_mut[],
    shared: |r| &raw const **r,
    exclusive: |r| &raw mut **r,
}

// SAFETY: a `Pin<&'a T>` borrows its referent for `'a`.
unsafe impl<'a, T: ?Sized> CRefArg<'a, T> for Pin<&'a T> {
    #[inline(always)]
    fn into_ptr(self) -> *const T {
        Pin::get_ref(self)
    }
}
// SAFETY: a `Pin<&'a mut T>` borrows its referent for `'a`, and is consumed here.
unsafe impl<'a, T: ?Sized> CRefArg<'a, T> for Pin<&'a mut T> {
    #[inline(always)]
    fn into_ptr(self) -> *const T {
        // SAFETY: only the address is taken; nothing is moved. Taking the `&mut T` out, rather
        // than reborrowing it as a `&T`, keeps the pointer as usable as the `&mut` was.
        core::ptr::from_mut(unsafe { Pin::into_inner_unchecked(self) })
    }
}
// SAFETY: by `CRef`'s invariant.
unsafe impl<'a, T: ?Sized> CRefArg<'a, T> for CRef<'a, T> {
    #[inline(always)]
    fn into_ptr(self) -> *const T {
        CRef::as_ptr(self)
    }
}
// SAFETY: by `CMut`'s invariant.
unsafe impl<'a, T: ?Sized> CRefArg<'a, T> for CMut<'a, T> {
    #[inline(always)]
    fn into_ptr(self) -> *const T {
        CMut::as_ptr(self)
    }
}

/// The arguments that a generated binding accepts for a C++ non-const `T&` parameter: the ones
/// that give the call exclusive access to the object.
///
/// It exists because a C++ function that takes a `T&` may change or invalidate what it is given
/// (as `std::vector::push_back` does), so the caller must hold the only way to reach it, as for a
/// Rust `&mut T`. A plain `&mut T` parameter would not do: it can't take a `!Unpin` C++ object
/// (those are reached through `Pin<&mut T>`), and it wouldn't accept smart pointers the way deref
/// coercion does. A [`CMut`] handle is not accepted, because C++ may hold other references to
/// its object; see "What you can pass" below.
///
/// ```ignore
/// // C++: void Reset(Doc& d);
/// // Rust: pub fn Reset<'a>(d: impl CMutArg<'a, Doc>);
/// Reset(&mut doc);                  // Doc: Unpin
/// Reset(doc.as_mut());              // doc: Pin<&mut Doc> or Pin<Box<Doc>>
/// Reset(&mut boxed_doc);            // boxed_doc: Box<Doc>, Doc: Unpin
/// Reset(unsafe { h.unchecked() });  // h: CMut<Doc>; see CMut::unchecked for the promise
/// ```
///
/// What you can pass, for a parameter of type `T&`:
///
/// * `&mut T` (if `T: Unpin`) and `Pin<&mut T>`;
/// * a mutable reference to an owning smart pointer to `T`, as deref coercion would accept:
///   `&mut Box<T>` (if `T: Unpin`), `&mut Pin<Box<T>>`, and in `cc_std`, `&mut unique_ptr<T>`
///   (if `T: Unpin`) and `&mut virtual_unique_ptr<T>` (if `T: Unpin`);
/// * an [`Unchecked<T>`](Unchecked), made from a handle by `unsafe { h.unchecked() }`
///   ([`CMut::unchecked`]); or, if you need a Rust reference anyway, [`CMut::unique`].
///
/// Not accepted: `&T`, `CRef<T>`, `CMut<T>`, and shared owners (`Rc`, `Arc`, `shared_ptr`). None
/// of them gives exclusive access.
///
/// Things to watch for:
///
/// * The argument is taken by value, so a `&mut T` variable is moved into the call, not
///   reborrowed. To keep using it, reborrow: `Reset(&mut *x)`.
/// * Other `DerefMut` types aren't accepted, such as `RefMut<T>` from a `RefCell`, a
///   `MutexGuard<T>`, or your own smart pointer. Dereference them yourself:
///   `Reset(&mut *guard)`.
/// * Constructors and operators are different. Crubit binds them as trait impls (`CtorNew`,
///   `From`, `Assign`, ...), where a generic argument would conflict with the other impls of the
///   same trait, so a `T&` argument there is a concrete `&mut T` / `Pin<&mut T>`. For a
///   forward-declared `T`, it is a `Pin<&mut T>` of the forward-declared type: convert into a
///   named type, e.g. `let p: Pin<&mut fwd::T> = x.as_mut().cpp_cast();`, or, from a handle,
///   `unsafe { CMut::unique(h) }.cpp_cast()`.
///
/// # Implementation notes
///
/// Like [`CRefArg`], `T` is a type parameter rather than an associated type, so that one argument
/// type can be a `CMutArg` for several targets (`&mut Box<T>` is one for both `Box<T>` and `T`);
/// the generated signature picks the target.
///
/// `T: Unpin` is required except through `Pin`, so that a safe caller can't move a `!Unpin`
/// pointee.
///
/// To accept another uniquely owning smart pointer `Ptr<T>`, implement this trait for
/// `&'a mut Ptr<T>`, as the Safety section below requires. The `'a` bound on `Self` makes the
/// compiler check that the argument is borrowed for `'a`. Only references, `Pin`s and
/// [`Unchecked`] can implement it (any crate may add an impl for `&'a mut Ptr<T>`); a by-value
/// `Ptr<T>` can't, since nothing would keep the referent alive for `'a` after `into_cmut`
/// consumes it.
///
/// # Safety
///
/// `into_cmut` must return a `CMut` to a `T` that stays valid for `'a`, independently of `self`,
/// and that the argument gives exclusive access to for `'a`: nothing else reaches it meanwhile.
/// The only exception is an argument whose caller vouched for it with [`CMut::unchecked`]. If `T`
/// isn't `Unpin`, the `T` must be pinned. The `CMut`'s pointer must keep the argument's write
/// permission: take it from the consumed `&mut` (e.g. `ptr::from_mut(self)`, `&raw mut **self`),
/// never through a `&T`. Shared owners (`Rc`, `Arc`, `shared_ptr`) must not implement this trait.
#[diagnostic::on_unimplemented(
    message = "`{Self}` can't be passed for a C++ non-const `{T}&` parameter",
    label = "expected exclusive access to `{T}`: a `&mut {T}` or a `Pin<&mut {T}>`",
    note = "a `CMut<{T}>` isn't accepted: C++ may hold other references to the object. If you can \
            make the promise in the Safety section of `CMut::unchecked`, pass \
            `unsafe {{ handle.unchecked() }}`; if you need a Rust reference, use `CMut::unique`",
    note = "for another `DerefMut` type `x` whose target is `{T}`, pass `&mut *x`"
)]
pub unsafe trait CMutArg<'a, T: ?Sized>: private_arg::Sealed + Sized + 'a {
    /// Returns a `CMut` to the referent, valid for `'a`.
    #[track_caller]
    fn into_cmut(self) -> CMut<'a, T>;
}

/// Implements [`CMutArg<'a, T>`](CMutArg) for `&'a mut X`, as deref coercion would accept it for
/// a `&mut T` parameter. `exclusive` computes the pointer from `self`, a `&'a mut X`, without
/// making a `&T` on the way, so that it keeps the write permission of the `&mut`.
macro_rules! cmut_arg_by_mut {
    (impl[$($generics:tt)*] for $X:ty => $T:ty, exclusive: |$m:ident| $exclusive:expr $(,)?) => {
        unsafe impl<'a, $($generics)*> CMutArg<'a, $T> for &'a mut $X {
            #[inline(always)]
            #[track_caller]
            fn into_cmut(self) -> CMut<'a, $T> {
                let $m = self;
                let ptr: *mut $T = $exclusive;
                // SAFETY: `ptr` is non-null, and points to a `T` that `self` gives exclusive
                // access to for `'a`, and that is pinned if `T` isn't `Unpin` (see each use).
                unsafe { CMut::from_ptr(ptr) }
            }
        }
    };
}

// SAFETY: a `&'a mut T` gives exclusive access to the `T` for `'a`, and `T: Unpin`.
cmut_arg_by_mut! {
    impl[T: ?Sized + Unpin] for T => T,
    exclusive: |r| core::ptr::from_mut(r),
}
// SAFETY: as for `T`, through the `Box`, which uniquely owns its value.
cmut_arg_by_mut! {
    impl[T: ?Sized + Unpin] for alloc::boxed::Box<T> => T,
    exclusive: |r| &raw mut **r,
}
// SAFETY: the `Box` uniquely owns its value, which is pinned. `Pin<P>` has the same layout as
// `P`, and only the address is taken: the value isn't moved. The pointer is only used to make a
// `CMut`, which doesn't give out a `&mut T` for a `!Unpin` `T`.
cmut_arg_by_mut! {
    impl[T: ?Sized] for Pin<alloc::boxed::Box<T>> => T,
    exclusive: |r| unsafe {
        &raw mut **(r as *mut Pin<alloc::boxed::Box<T>> as *mut alloc::boxed::Box<T>)
    },
}

// SAFETY: a `Pin<&'a mut T>` gives exclusive access to its referent for `'a`.
unsafe impl<'a, T: ?Sized> CMutArg<'a, T> for Pin<&'a mut T> {
    #[inline(always)]
    fn into_cmut(self) -> CMut<'a, T> {
        CMut::from_pin(self)
    }
}

/// A [`CMut`] handle, wrapped so that it can be passed for a C++ `T&` parameter. Made by
/// [`CMut::unchecked`].
///
/// It exists because a `T&` parameter needs exclusive access ([`CMutArg`]), and a handle doesn't
/// give that: C++ may hold other references to the object. When you know the call is fine, wrap
/// the handle with `unsafe { h.unchecked() }` and make the promise in [`CMut::unchecked`]'s Safety
/// section. Do it in the argument position of the call that uses it, since the promise is about
/// that call.
///
/// ```ignore
/// // C++: void Reset(Doc& d);
/// // SAFETY: see CMut::unchecked; here, nothing else uses the Doc during the call.
/// Reset(unsafe { h.unchecked() });
/// ```
///
/// It passes its pointer to C++ without making a `&mut T` or a `Pin<&mut T>`, so, unlike
/// [`CMut::unique`], it doesn't claim that nothing else reaches the object.
///
/// Things to watch for:
///
/// * It isn't `Copy`: each call needs its own `unsafe { h.unchecked() }` (the handle `h` itself
///   is `Copy`).
/// * A C++ `const T&` parameter doesn't accept it; pass the handle itself there.
/// * A `&mut` to it isn't accepted either: pass it by value.
///
#[repr(transparent)]
#[must_use = "an `Unchecked` is only useful as the argument of a C++ `T&` parameter"]
pub struct Unchecked<'a, T: ?Sized>(CMut<'a, T>);

impl<T: ?Sized> private_arg::Sealed for Unchecked<'_, T> {}

// SAFETY: the caller of `CMut::unchecked` vouched for the `CMut`.
unsafe impl<'a, T: ?Sized> CMutArg<'a, T> for Unchecked<'a, T> {
    #[inline(always)]
    fn into_cmut(self) -> CMut<'a, T> {
        self.0
    }
}

impl<'a, T: ?Sized> CMut<'a, T> {
    /// Wraps this handle so that it can be passed for a C++ `T&` parameter, whose bindings
    /// otherwise require exclusive access (see [`CMutArg`]).
    ///
    /// Use it when you hold a `CMut` (for example one that C++ returned) and need to pass it to a
    /// function that takes a non-const `T&`. Safe code can't do that, because the handle may not
    /// be the only way to reach the object; with this, you take on the promise below for that one
    /// call. Create it in the argument position of the call that consumes it:
    ///
    /// ```ignore
    /// // C++: void Rename(Doc& d, std::string name);
    /// // SAFETY: (1) nothing obtained earlier from the Doc is used after the call; (2) no Rust
    /// // reference to the Doc is live during it; (3) the call returns nothing borrowed from it.
    /// Rename(unsafe { m.unchecked() }, name);
    /// ```
    ///
    /// If you need an actual `Pin<&mut T>`, use [`CMut::unique`], which asks for more: Rust's
    /// full exclusivity while the reference lives. For example, `Swap(a, a)` on one object can be
    /// written with `unchecked()` but not soundly with `unique`.
    ///
    /// # Safety
    ///
    /// For the call that consumes the result:
    ///
    /// 1. Nothing obtained earlier that points into storage this call frees or reallocates is used
    ///    afterwards.
    /// 2. While the call runs, no Rust reference to memory it writes is live, and no `&mut` or
    ///    `Pin<&mut>` to memory it reads or writes is live. This includes the call's own
    ///    arguments.
    /// 3. If the result, or anything the call stores, borrows from this object, (1) and (2) keep
    ///    holding for as long as that result is used.
    #[inline(always)]
    pub unsafe fn unchecked(self) -> Unchecked<'a, T> {
        Unchecked(self)
    }
}
