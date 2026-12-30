// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

extern crate alloc;

use crate::crubit_cc_std_internal::std_allocator::{
    self, shared_weak_count, DynControlBlock, FunctionToCall,
};
use crate::std::{unique_ptr, virtual_unique_ptr, Delete};
use alloc::boxed::Box;
use alloc::sync::Arc;
use core::ffi::c_void;
use core::fmt::{Debug, Formatter, Result};
use core::mem::{DropGuard, ManuallyDrop, MaybeUninit};
use core::ops::Deref;
use core::pin::Pin;
use cref::CRefArg;
use ctor::{Ctor, Infallible};

/// A smart pointer that shares ownership of another object of type `T` via a pointer,
/// ABI-compatible with `std::shared_ptr<T>`.
///
/// # Thread Safety
///
/// Like `Arc<T>`, `shared_ptr<T>` implements [`Send`] and [`Sync`] only if `T` implements both
/// [`Send`] and [`Sync`], and only offers access to the underlying `T` via shared references.
///
/// # Mutation
///
/// `shared_ptr<T>` only hands out shared references (`&T`), which are only valid to mutate when the
/// mutated data is wrapped in [`UnsafeCell`](std::cell::UnsafeCell). This has two consequences for
/// users of `shared_ptr<T>` in Rust:
///
/// 1. Thread-safe C++ types `T` that manage their own internal synchronization should be marked
///    with `CRUBIT_THREAD_SAFE` so their methods can be called from Rust within `shared_ptr<T>`.
///    Internally, this annotation wraps all fields in `UnsafeCell`, making them not only safe to
///    mutate, but also safe to hold a shared reference to (`&T`) while being mutated by someone
///    else.
///
/// 2. Non-thread-safe C++ types `T` can still be mutated safely from C++ as long as synchronization
///    is handled externally, but due to Rust's aliasing rules, it is undefined behavior for a Rust
///    user to hold a `&T` during the mutation (modulo anything within `UnsafeCell`, of course). If
///    the Rust user expects externally synchronized mutation from C++, they must also participate
///    in the synchronization to ensure that they never hold an active `&T` during the C++ mutation
///    window, otherwise they are subject to undefined behavior.
///
/// See crubit.rs/cpp/cookbook#thread_safety for more details.
#[crubit_annotate::cpp_layout_equivalent(
    cpp_type = "::std::shared_ptr<{T}>",
    include_path = "<memory>"
)]
#[crubit_annotate::cpp_move_constructible]
#[allow(non_snake_case)]
#[repr(C)]
pub struct shared_ptr<T: Sized> {
    // Safety: `ptr` and `cntrl` come from a valid `std::shared_ptr<T>`
    ptr: *const T,
    // Safety: `cntrl` is a nullable pointer to a valid  `std::__shared_weak_count`
    cntrl: *mut shared_weak_count,
}

// SAFETY: shared_ptr is Send and Sync if T is Send and Sync. Anything less is too restrictive
// since a &shared_ptr<T> can be cloned by another thread, effectively moving the `T` to the
// other thread.
unsafe impl<T: Sized + Send + Sync> Send for shared_ptr<T> {}
unsafe impl<T: Sized + Send + Sync> Sync for shared_ptr<T> {}

impl<T: Sized> shared_ptr<T> {
    /// Creates a new `shared_ptr` managing `value`.
    ///
    /// This function performs a single heap allocation (similar to `std::make_shared`),
    /// co-allocating the control block and the `value`.
    pub fn new(value: T) -> Self {
        let inner: *mut SharedInner<T> = Box::into_raw(Box::new(SharedInner {
            cntrl: MaybeUninit::uninit(),
            value: ManuallyDrop::new(value),
        }));

        // SAFETY: `(*inner).cntrl` is a valid location to write a `DynControlBlock` to, and
        // `SharedInner::<T>::deleter` satisfies the C++ deleter callback preconditions, because
        // `value` is initialized and `inner` was leaked from a `Box` via `Box::into_raw`
        // (preserving provenance over the entire `SharedInner<T>` allocation).
        let cntrl = unsafe {
            DynControlBlock::Emplace(
                (&raw mut (*inner).cntrl).cast::<DynControlBlock>(),
                Some(SharedInner::<T>::deleter),
            )
        };

        // SAFETY: `inner` points to a live `SharedInner<T>`.
        let ptr = unsafe { (&raw const (*inner).value).cast::<T>() };
        shared_ptr { ptr, cntrl }
    }

    /// Creates a new `shared_ptr` and initializes the managed object in place from `ctor`.
    ///
    /// Like [`shared_ptr::new`], this performs a single heap allocation for both the control block
    /// and the value. Unlike `shared_ptr::new`, it does not require `T` to be Rust-movable: the
    /// object is constructed directly in its final heap location.
    pub fn emplace(ctor: impl Ctor<Output = T, Error = Infallible>) -> Self {
        let Ok(this) = Self::try_emplace(ctor);
        this
    }

    /// Creates a new `shared_ptr` and initializes the managed object in place from `ctor`,
    /// returning an error if initialization fails.
    pub fn try_emplace<E>(ctor: impl Ctor<Output = T, Error = E>) -> core::result::Result<Self, E> {
        // Convert to a raw pointer before running `ctor.ctor` so the allocation is not retagged as
        // `Unique` after a potentially self-referential `!Unpin` value is constructed in place
        // (`MaybeUninit<SharedInner<T>>` is `Unpin` even when `T: !Unpin`).
        let uninit: *mut MaybeUninit<SharedInner<T>> =
            Box::into_raw(Box::new(MaybeUninit::<SharedInner<T>>::uninit()));
        // Free the uninitialized allocation if `ctor.ctor` returns `Err` or panics.
        let guard = DropGuard::new(uninit, |p| {
            // SAFETY: `p` came from `Box::into_raw` above, and `value` is uninitialized whenever
            // this guard runs (before `DropGuard::dismiss`).
            unsafe { drop(Box::from_raw(p)) };
        });
        let inner: *mut SharedInner<T> = uninit.cast();

        // SAFETY: `inner` points to an uninitialized `SharedInner<T>`, so its `value` field is
        // valid for writes and uninitialized. `ManuallyDrop<T>` is `repr(transparent)`, so the
        // cast is valid. The allocation is never moved or retagged after construction, so the
        // value stays pinned. If `ctor` returns `Err` or panics, `guard` frees the uninitialized
        // allocation without running `T`'s destructor.
        unsafe { ctor.ctor((&raw mut (*inner).value).cast::<T>())? };

        // `value` is now initialized; disarm `guard` because ownership transfers to the control
        // block below (`SharedInner::<T>::deleter` reconstructs the `Box<SharedInner<T>>`).
        let _ = DropGuard::dismiss(guard);

        // SAFETY: `(*inner).cntrl` is a valid location to write a `DynControlBlock` to, and
        // `SharedInner::<T>::deleter` satisfies the C++ deleter callback preconditions, because
        // `value` is initialized and `inner` was leaked from a `Box` via `Box::into_raw`
        // (preserving provenance over the entire `SharedInner<T>` allocation).
        let cntrl = unsafe {
            DynControlBlock::Emplace(
                (&raw mut (*inner).cntrl).cast::<DynControlBlock>(),
                Some(SharedInner::<T>::deleter),
            )
        };

        // SAFETY: `inner` points to a live `SharedInner<T>`.
        let ptr = unsafe { (&raw const (*inner).value).cast::<T>() };
        Ok(shared_ptr { ptr, cntrl })
    }

    /// Constructs a `shared_ptr<U>` by projecting the underlying `T` via `f`.
    ///
    /// This is functionally equivalent to C++'s `std::shared_ptr` aliasing constructor: the
    /// returned `shared_ptr<U>` points to the target `&U` returned by `f`, while sharing ownership
    /// of the original control block. This ensures that `T` (and any allocations it owns) remains
    /// alive in memory for as long as any reference to the projected `shared_ptr<U>` exists.
    ///
    /// Because `T` is erased from the return type, this function requires `T: 'static + Send +
    /// Sync` to ensure that holding onto, sending, or sharing the returned `shared_ptr<U>` across
    /// threads does not extend the lifetime of `T` past its validity or drop/share a `!Send` or
    /// `!Sync` `T` from another thread.
    pub fn project<U>(this: Self, f: impl for<'a> FnOnce(&'a T) -> &'a U) -> shared_ptr<U>
    where
        T: 'static + Send + Sync,
    {
        // SAFETY: `T: 'static` guarantees that `T` has no lifetimes for `f` to project away, and
        // `T: Send + Sync` guarantees that `T` can be safely shared and dropped on any thread
        // even if `U` makes the returned `shared_ptr<U>` `Send + Sync`.
        unsafe { shared_ptr::project_unchecked(this, f) }
    }

    /// Constructs a `shared_ptr<U>` by projecting the underlying `T` via `f`.
    ///
    /// This function is identical to `shared_ptr::project`, except it is unsafe because it does not
    /// require `T: 'static + Send + Sync`.
    ///
    /// # Safety
    ///
    /// - **Lifetime validity:** The returned `shared_ptr<U>` must ensure that the underlying `T` is
    ///   still valid by the time the `shared_ptr<U>` (and any clones of it) is dropped.
    ///   Specifically, this precondition holds if `U` contains all the lifetimes that appear in
    ///   `T`, or if `T: 'static`.
    /// - **Thread safety:** Because `shared_ptr<U>` implements `Send` and `Sync` whenever `U: Send
    ///   + Sync`, erasing `T` can expose a `!Send` or `!Sync` `T` to cross-thread access or
    ///   destruction when the last clone is dropped. The caller must ensure either that `T: Send +
    ///   Sync`, or that the returned `shared_ptr<U>` (and any clones of it) cannot be sent to or
    ///   shared with another thread in violation of `T`'s `Send`/`Sync` guarantees (for example,
    ///   when `U` is `!Send + !Sync`).
    ///
    /// Here's an example of how improper usage can lead to undefined behavior:
    ///
    /// ```rust
    /// struct MutateOnDrop<'a>(&'a mut i32);
    /// impl<'a> Drop for MutateOnDrop<'a> {
    ///     fn drop(&mut self) {
    ///         *self.0 += 1;
    ///     }
    /// }
    /// fn create_bad_ptr() -> shared_ptr<i32> {
    ///     let mut stack_var = 0;
    ///     let sp: shared_ptr<MutateOnDrop<'_>> = shared_ptr::new(MutateOnDrop(&mut stack_var));
    ///     // 💥 Erases the lifetime of `'_` by projecting to `i32`!
    ///     let projected: shared_ptr<i32> = unsafe { shared_ptr::project_unchecked(sp, |x| &*x.0) }
    ///     // `stack_var` is destroyed when this stack frame pops.
    ///     projected
    /// }
    /// fn main() {
    ///     let sp = create_bad_ptr();
    ///     // When `sp` is dropped, `MutateOnDrop::drop` runs and writes to `stack_var`
    ///     // on a popped stack frame -> 💥 STACK USE-AFTER-RETURN / MEMORY CORRUPTION!
    ///     drop(sp);
    /// }
    /// ```
    pub unsafe fn project_unchecked<U>(
        this: Self,
        f: impl for<'a> FnOnce(&'a T) -> &'a U,
    ) -> shared_ptr<U> {
        // Compute the projected pointer while `this` still owns the control block so that if `f`
        // panics, `this` is dropped normally instead of leaking `cntrl` and `T`.
        let ptr =
            shared_ptr::try_as_ref(&this).map_or(core::ptr::null(), |r| core::ptr::from_ref(f(r)));
        let (_, cntrl) = shared_ptr::into_raw_parts(this);
        shared_ptr { ptr, cntrl }
    }

    /// Creates a new `shared_ptr` taking ownership of an existing `Box<T>`.
    ///
    /// Note that this still requires an additional allocation for the control block, but reuses
    /// the existing `Box` allocation so the value does not have to be moved.
    pub fn from_box(b: Box<T>) -> Self {
        let ptr = Box::into_raw(b);
        // Manage deallocation via a `DropGuard` over the raw pointer instead of storing `Box<T>`
        // directly in `SharedInner` or routing through `project_unchecked` (`&T`). This preserves
        // full write provenance (`SharedReadWrite`) for C++ callers and avoids `Box`'s `Unique`
        // retag on move.
        let delete_on_drop = shared_ptr::new(DropGuard::new(ptr, |p| {
            // SAFETY: `p` came from `Box::into_raw` above, and `SharedInner::deleter` runs this
            // guard's destructor exactly once when the last strong reference is released.
            unsafe { drop(Box::from_raw(p)) };
        }));
        let (_, cntrl) = shared_ptr::into_raw_parts(delete_on_drop);
        shared_ptr { ptr, cntrl }
    }

    /// Creates a new `shared_ptr` taking ownership of an existing `Pin<Box<T>>`.
    ///
    /// Note that this still requires an additional allocation for the control block, but reuses
    /// the existing `Box` allocation so the value does not have to be moved.
    pub fn from_pinned_box(b: Pin<Box<T>>) -> Self {
        // SAFETY: `shared_ptr` never moves the pointee out of the `Box` allocation (it only hands
        // out `&T` in Rust, and `from_box`'s deleter drops `T` in place via `Box::from_raw` before
        // deallocating).
        Self::from_box(unsafe { Pin::into_inner_unchecked(b) })
    }

    /// Creates a new `shared_ptr` taking ownership of an existing `Arc<T>`.
    ///
    /// Note that this still requires an additional allocation for the control block, but reuses
    /// the existing `Arc` allocation so the value does not have to be moved.
    ///
    /// Also note that the returned `shared_ptr<T>` and all clones of it will only count towards
    /// one `Arc::strong_count`.
    pub fn from_arc(arc: Arc<T>) -> Self {
        // SAFETY: The projection `&Arc<T>` -> `&T` doesn't erase any lifetimes, meaning that
        // whenever the returned `shared_ptr<T>` is dropped, the underlying `Arc<T>` that it points
        // into will still be valid as well.
        unsafe { shared_ptr::project_unchecked(shared_ptr::new(arc), |a| &**a) }
    }

    /// Creates a new `shared_ptr` taking ownership of an existing `unique_ptr<T>`.
    ///
    /// If `u` is null, returns a null `shared_ptr` with no control block allocated.
    /// Otherwise, creates a control block that will drop `T` and deallocate its storage
    /// using C++ `delete` when the last reference is dropped.
    pub fn from_unique_ptr(u: unique_ptr<T>) -> Self {
        if unique_ptr::is_null(&u) {
            shared_ptr { ptr: core::ptr::null(), cntrl: core::ptr::null_mut() }
        } else {
            let ptr = unique_ptr::as_ptr(&u);
            let (_inner_ptr, cntrl) = shared_ptr::into_raw_parts(shared_ptr::new(u));
            shared_ptr { ptr, cntrl }
        }
    }

    /// Creates a new `shared_ptr` from a raw pointer and a custom deleter.
    ///
    /// When the number of strong owners reaches zero, the deleter will be called with the raw
    /// pointer.
    ///
    /// # Safety
    ///
    /// ## Preconditions
    /// - `ptr` must be a valid, aligned pointer to an initialized `T`, or null.
    /// - It must be safe to call `deleter` on `ptr` when the last strong owner is dropped.
    ///
    /// ## Postconditions
    /// - The caller can be assured that the deleter will be called exactly once when the last
    ///   strong owner is dropped.
    pub unsafe fn from_ptr_and_deleter(
        ptr: *mut T,
        deleter: impl FnOnce(*mut T) + Send + 'static,
    ) -> Self {
        let delete_on_drop = shared_ptr::new(DropGuard::new(ptr, deleter));

        // Don't use `project_unchecked` here: it would have to turn `ptr` into a `&T`, which is
        // undefined behavior when `ptr` is null. Like C++ `std::shared_ptr<T>(nullptr, deleter)`,
        // a null `ptr` still gets a control block that calls `deleter(ptr)`.
        let (_, cntrl) = shared_ptr::into_raw_parts(delete_on_drop);
        // SAFETY: `ptr` is valid or null per the caller's precondition, and `cntrl` holds one
        // strong reference to the `DropGuard` that calls `deleter(ptr)` when it is dropped. The
        // deleter is `'static`, so no lifetimes are erased.
        unsafe { shared_ptr::from_raw_parts(ptr, cntrl) }
    }

    /// Creates a `shared_ptr` from a raw pointer and a control block pointer.
    ///
    /// # Safety
    ///
    /// ## Preconditions
    /// - `ptr` must be a valid, aligned pointer to an initialized `T`, or null.
    /// - `cntrl` must be a valid, nullable pointer to a `std::__shared_weak_count` control block
    ///   managing `ptr` (or null if `ptr` is null).
    /// - `(ptr, cntrl)` must constitute a valid `std::shared_ptr<T>` state.
    /// - The strong reference count of `cntrl` must already account for the returned `shared_ptr`;
    ///   this function transfers ownership of an existing strong reference without incrementing it.
    ///
    /// ## Postconditions
    /// - Returns a `shared_ptr<T>` owning the transferred strong reference, which will decrement
    ///   the reference count when dropped.
    pub unsafe fn from_raw_parts(ptr: *const T, cntrl: *mut shared_weak_count) -> Self {
        shared_ptr { ptr, cntrl }
    }

    /// Returns `true` if `this` is a null pointer.
    pub fn is_null(this: &Self) -> bool {
        this.ptr.is_null()
    }

    /// Returns a raw pointer to the contents.
    pub fn as_ptr(this: &Self) -> *const T {
        this.ptr
    }

    /// Releases the ownership of the object and control block pointed to by `this` without
    /// decrementing the reference count, replacing this `shared_ptr` with a null pointer.
    ///
    /// Where possible, prefer `into_raw_parts` in order to avoid null `shared_ptr`s.
    pub fn release(this: &mut Self) -> (*const T, *mut shared_weak_count) {
        (
            core::mem::replace(&mut this.ptr, core::ptr::null()),
            core::mem::replace(&mut this.cntrl, core::ptr::null_mut()),
        )
    }

    /// Consumes the `shared_ptr` without decrementing the reference count, returning the
    /// owned raw pointer and control block pointer.
    pub fn into_raw_parts(mut this: Self) -> (*const T, *mut shared_weak_count) {
        Self::release(&mut this)
    }

    /// Returns a reference to the underlying object, if it exists.
    ///
    /// # Safety
    ///
    /// If the inner object not thread safe and is mutated by C++ in a nonlocally-synchronized way,
    /// it's unsafe to hold references to `&T` across the mutations (unless the mutated data is
    /// wrapped in `UnsafeCell`).
    pub fn try_as_ref(this: &Self) -> Option<&T> {
        // SAFETY: By `shared_ptr` invariants, `this.ptr` is either null or points to an
        // initialized `T` whose lifetime is managed by `this`.
        unsafe { this.ptr.as_ref() }
    }

    /// Returns the number of `shared_ptr` instances managing the current object.
    #[must_use]
    pub fn use_count(this: &Self) -> usize {
        // SAFETY: `this.cntrl` is a nullable pointer to a valid `std::__shared_weak_count`.
        unsafe { std_allocator::shared_ptr_use_count(this.cntrl) }
    }

    /// Returns `true` if the two `shared_ptr`s manage the same control block.
    ///
    /// Note that because of projection, it's possible for two `shared_ptr`s to point to different
    /// parts of the same underlying object, thus having different `T` types, but still share the
    /// same control block.
    #[must_use]
    pub fn owner_equal<U: Sized>(this: &Self, other: &shared_ptr<U>) -> bool {
        core::ptr::addr_eq(this.cntrl, other.cntrl)
    }
}

impl<T: Sized + Delete> shared_ptr<T> {
    /// Creates a new `shared_ptr` taking ownership of an existing `virtual_unique_ptr<T>`.
    ///
    /// If `u` is null, returns a null `shared_ptr` with no control block allocated.
    /// Otherwise, creates a control block that will destroy `T` using `T::delete`
    /// when the last reference is dropped.
    pub fn from_virtual_unique_ptr(u: virtual_unique_ptr<T>) -> Self {
        if virtual_unique_ptr::is_null(&u) {
            shared_ptr { ptr: core::ptr::null(), cntrl: core::ptr::null_mut() }
        } else {
            let ptr = virtual_unique_ptr::as_ptr(&u);
            let (_inner_ptr, cntrl) = shared_ptr::into_raw_parts(shared_ptr::new(u));
            shared_ptr { ptr, cntrl }
        }
    }
}

// --- Conversions to `shared_ptr` ---

impl<T> From<T> for shared_ptr<T> {
    fn from(value: T) -> Self {
        shared_ptr::new(value)
    }
}

impl<T> From<Box<T>> for shared_ptr<T> {
    fn from(value: Box<T>) -> Self {
        shared_ptr::from_box(value)
    }
}

impl<T> From<Pin<Box<T>>> for shared_ptr<T> {
    fn from(value: Pin<Box<T>>) -> Self {
        shared_ptr::from_pinned_box(value)
    }
}

impl<T> From<Arc<T>> for shared_ptr<T> {
    fn from(value: Arc<T>) -> Self {
        shared_ptr::from_arc(value)
    }
}

impl<T> From<unique_ptr<T>> for shared_ptr<T> {
    fn from(value: unique_ptr<T>) -> Self {
        shared_ptr::from_unique_ptr(value)
    }
}

impl<T: Delete> From<virtual_unique_ptr<T>> for shared_ptr<T> {
    fn from(value: virtual_unique_ptr<T>) -> Self {
        shared_ptr::from_virtual_unique_ptr(value)
    }
}

// SAFETY: `self.ptr` is a plain pointer field with no interior mutability, so it can only change
// through a `&mut shared_ptr<T>` or a C++ move. Sharing ownership with other `shared_ptr`s cannot
// null it out, because each `shared_ptr` holds its own pointer and a strong reference count.
/// Dereferences the `shared_ptr`.
///
/// See the [type documentation](shared_ptr#mutation) for when it is valid to hold the returned
/// reference while C++ mutates the pointee.
///
/// # Panics
///
/// Panics if `self` is null. Use [`shared_ptr::try_as_ref`] to check for null instead.
impl<T: Sized> Deref for shared_ptr<T> {
    type Target = T;

    #[track_caller]
    fn deref(&self) -> &T {
        shared_ptr::try_as_ref(self).expect("dereferencing a null shared_ptr")
    }
}

/// Returns the pointer for a `CRefArg` (it panics on null).
#[inline(always)]
#[track_caller]
fn cref_arg_ptr<T: Sized>(this: &shared_ptr<T>) -> *const T {
    // Not `&**this`: making a `&T` on the way would tell Rust that the pointee is immutable for
    // that borrow, while C++ may change it through another `shared_ptr` to the same object. The
    // raw pointer carries no such promise.
    if shared_ptr::is_null(this) {
        panic!("dereferencing a null shared_ptr");
    }
    shared_ptr::as_ptr(this)
}

// SAFETY: `cref_arg_ptr` returns a pointer to the pointee (it panics on null), which this
// `shared_ptr`'s strong reference keeps alive while `*self` remains borrowed. `shared_ptr` gives
// no `&mut T`, so Rust can't mutate the pointee meanwhile (C++ may, as for any `&T` from a
// `shared_ptr`; see the type documentation). Lets a `&shared_ptr<T>` argument be passed for a C++
// `const T&` parameter, as deref coercion would.
unsafe impl<'a, T: Sized> CRefArg<'a, T> for &'a shared_ptr<T> {
    #[inline(always)]
    #[track_caller]
    fn into_ptr(self) -> *const T {
        cref_arg_ptr(self)
    }
}
// SAFETY: as above. Other `shared_ptr`s may share the pointee, so this gives no exclusive access.
unsafe impl<'a, T: Sized> CRefArg<'a, T> for &'a mut shared_ptr<T> {
    #[inline(always)]
    #[track_caller]
    fn into_ptr(self) -> *const T {
        cref_arg_ptr(self)
    }
}

impl<T: Debug> Debug for shared_ptr<T> {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        if let Some(r) = Self::try_as_ref(self) {
            Debug::fmt(r, f)
        } else {
            f.pad("null")
        }
    }
}

impl<T: Sized> Clone for shared_ptr<T> {
    fn clone(&self) -> Self {
        // SAFETY: `self.cntrl` is a nullable pointer to a valid `std::__shared_weak_count`.
        // Incrementing the strong reference count via `shared_ptr_ref` keeps the object alive
        // for the new clone.
        unsafe {
            std_allocator::shared_ptr_ref(self.cntrl);
        }
        shared_ptr { ptr: self.ptr, cntrl: self.cntrl }
    }
}

impl<T: Sized> Drop for shared_ptr<T> {
    fn drop(&mut self) {
        // SAFETY: `self.cntrl` is a nullable pointer to a valid `std::__shared_weak_count`.
        // Decrementing the strong reference count via `shared_ptr_unref` releases this instance's
        // ownership and triggers destruction if the strong count reaches zero.
        unsafe {
            std_allocator::shared_ptr_unref(self.cntrl);
        }
    }
}

/// A control block for `shared_ptr` that embeds a `DynControlBlock` and a `T` value.
///
/// # Layout
///
/// `SharedInner<T>` is `#[repr(C)]` with `MaybeUninit<DynControlBlock>` as its
/// first field. This means that pointers to this type can be freely upcasted to
/// `*mut DynControlBlock`, and (when safe to do so) downcasted back to
/// `*mut SharedInner<T>`.
#[repr(C)]
struct SharedInner<T> {
    /// The C++ control block.
    ///
    /// It is safety critical that this remains the first field, and that this type is repr(C).
    cntrl: MaybeUninit<DynControlBlock>,

    /// The value.
    ///
    /// The value is dropped in place when the strong refcount hits 0, which may happen before this
    /// object is deallocated (due to lingering weak pointers).
    value: ManuallyDrop<T>,
}

impl<T> SharedInner<T> {
    /// Deletes the `value` or destructs and deallocates the entire `SharedInner<T>`.
    ///
    /// This function is only intended to be used by `DynControlBlock`s embedded in
    /// `SharedInner<T>`.
    ///
    /// # Safety
    ///
    /// ## Preconditions
    /// - `cntrl` must point to a live `DynControlBlock` embedded as the first field of an active
    ///   `SharedInner<T>` allocated via `SharedInner::new`.
    /// - `function_to_call` must correspond to the exact lifecycle transition:
    ///   - `FunctionToCall::kDestroyValue`: called exactly once when the strong reference count
    ///     reaches 0, while `value` is still initialized and live.
    ///   - `FunctionToCall::kDeleteControlBlock`: called exactly once when all strong and weak
    ///     reference counts reach 0, after `kDestroyValue` has already run.
    ///
    /// ## Postconditions
    /// - If `kDestroyValue`: `value` is dropped in place; the control block and containing
    ///   allocation remain live.
    /// - If `kDeleteControlBlock`: `cntrl` is dropped in place and the entire `SharedInner<T>`
    ///   allocation is freed via `Box::from_raw`.
    unsafe extern "C" fn deleter(function_to_call: FunctionToCall, cntrl: *mut DynControlBlock) {
        // `SharedInner<T>` is `#[repr(C)]` with `MaybeUninit<DynControlBlock>` as
        // its first field at byte offset 0. Since `cntrl` was allocated as part of a
        // `SharedInner<T>`, upcasting `cntrl as *mut Self` safely recovers the
        // pointer to the containing `SharedInner<T>`.
        let this = cntrl as *mut Self;

        match function_to_call {
            FunctionToCall::kDestroyValue => {
                // SAFETY: Preconditions guarantee this is called exactly once when the strong
                // reference count is zero, and that `value` contains a live, undropped `T`.
                unsafe { core::ptr::drop_in_place(&raw mut (*this).value as *mut T) };
            }
            FunctionToCall::kDeleteControlBlock => {
                // SAFETY: Preconditions guarantee this is called exactly once when the weak
                // reference count hits zero, and that `this` points to a valid
                // `SharedInner<T>` that was previously leaked from a `Box`.
                let mut this = unsafe { Box::from_raw(this) };

                // SAFETY: Preconditions guarantee `cntrl` was initialized with placement-new in
                // `DynControlBlock::Emplace` and is valid to drop in place.
                unsafe { this.cntrl.assume_init_drop() };

                // `this` is dropped here, deallocating the `SharedInner<T>`.
            }
        }
    }
}
