// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

//! Implementation details of the thunks that `cc_bindings_from_rs` generates. Not for use outside
//! of generated code.

use core::mem::{ManuallyDrop, MaybeUninit};

/// A by-value thunk parameter that C++ passes by pointer.
///
/// `#[repr(transparent)]` over `&'a mut ManuallyDrop<T>`, so it is ABI-compatible with `*mut T`
/// (a single thin pointer) and suppresses automatic dropping of `T`.
///
/// # Safety invariants upheld by FFI callers
///
/// There is deliberately no way to construct a `ByPtr` from Rust: values only enter Rust as
/// parameters of `unsafe extern "C"` thunks. For the duration of the thunk call (lifetime `'a`),
/// the foreign caller must pass a pointer to exclusive, mutable, wrapper-owned storage (for
/// example a by-value C++ parameter slot or a local `crubit::Slot`) that is:
/// - non-null, properly aligned for `T`, and dereferenceable for `size_of::<T>()` bytes within a
///   single live allocation;
/// - exclusively accessible (not immutable/`.rodata`, not shared concurrently across threads, and
///   not aliased by any other pointer or reference during the call);
/// - pointing to a valid, initialized `T` whose ownership is transferred to the callee: after
///   calling the thunk, the caller must never read, drop, or otherwise use that `T` again.
///
/// Call shapes where the C++ wrapper passes `this` directly without copying or moving into
/// wrapper-owned storage (`takes_self_by_copy()` `const_cast`, non-`Copy` `!needs_drop` by-value
/// `self`, and `into_iter() &&` for `!needs_drop` `Self`) do not satisfy the exclusivity and
/// mutability requirements above and therefore keep raw `*mut T` + `.read()` thunk parameters.
#[repr(transparent)]
pub struct ByPtr<'a, T>(
    // Safety invariant: `0` points to exclusive, mutable, initialized `T` storage whose
    // ownership was transferred to this `ByPtr` for `'a` and which has not yet been taken, read,
    // or dropped.
    &'a mut ManuallyDrop<T>,
);

impl<T> ByPtr<'_, T> {
    /// Moves the value out of the caller's storage.
    #[inline(always)]
    pub fn take(self) -> T {
        // SAFETY: by the invariant on `self.0`, it holds an initialized `T` whose ownership the
        // caller gave up, so nothing else will read or drop it. Consuming `self` means the value
        // cannot be taken twice.
        unsafe { ManuallyDrop::take(self.0) }
    }
}

/// The return slot of a thunk whose result C++ receives through an out-pointer.
///
/// `#[repr(transparent)]` over `&'a mut MaybeUninit<T>`, so it is ABI-compatible with `*mut T` (a
/// single thin pointer), permits uninitialized storage (reference validity for `MaybeUninit<T>` is
/// shallow), and has no drop glue.
///
/// # Safety invariants upheld by FFI callers
///
/// There is deliberately no way to construct a `Return` from Rust: values only enter Rust as
/// parameters of `unsafe extern "C"` thunks. For the duration of the thunk call (lifetime `'a`),
/// the foreign caller must pass a pointer that is:
/// - non-null, properly aligned for `T`, and dereferenceable for `size_of::<T>()` bytes within a
///   single live allocation;
/// - exclusively accessible (not aliased by any other pointer or reference during the call);
/// - pointing to storage for a `T` (which may be uninitialized and will not be read or dropped by
///   the thunk).
///
/// When the thunk returns normally after calling [`Return::write`], the storage is initialized with
/// a valid `T` whose ownership transfers to the caller.
#[repr(transparent)]
pub struct Return<'a, T>(&'a mut MaybeUninit<T>);

impl<T> Return<'_, T> {
    /// Initializes the caller's storage with `value`, transferring ownership to the caller without
    /// dropping any previous contents.
    #[inline(always)]
    pub fn write(self, value: T) {
        self.0.write(value);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::sync::Arc;
    use core::mem::{align_of, size_of};
    use googletest::{expect_eq, gtest};

    #[gtest]
    fn layout_matches_raw_pointer() {
        #[repr(align(64))]
        struct OverAligned;

        expect_eq!(size_of::<ByPtr<'_, ()>>(), size_of::<*mut ()>());
        expect_eq!(align_of::<ByPtr<'_, ()>>(), align_of::<*mut ()>());
        expect_eq!(size_of::<ByPtr<'_, i32>>(), size_of::<*mut i32>());
        expect_eq!(align_of::<ByPtr<'_, i32>>(), align_of::<*mut i32>());
        expect_eq!(size_of::<ByPtr<'_, OverAligned>>(), size_of::<*mut OverAligned>());
        expect_eq!(align_of::<ByPtr<'_, OverAligned>>(), align_of::<*mut OverAligned>());

        expect_eq!(size_of::<Return<'_, ()>>(), size_of::<*mut ()>());
        expect_eq!(align_of::<Return<'_, ()>>(), align_of::<*mut ()>());
        expect_eq!(size_of::<Return<'_, i32>>(), size_of::<*mut i32>());
        expect_eq!(align_of::<Return<'_, i32>>(), align_of::<*mut i32>());
        expect_eq!(size_of::<Return<'_, OverAligned>>(), size_of::<*mut OverAligned>());
        expect_eq!(align_of::<Return<'_, OverAligned>>(), align_of::<*mut OverAligned>());
    }

    #[gtest]
    fn by_ptr_take_moves_without_double_drop() {
        let token = Arc::new(());
        let mut slot = ManuallyDrop::new((token.clone(), 42));
        let taken = ByPtr(&mut slot).take();
        expect_eq!(taken.1, 42);
        // The value was moved, not copied: `slot` no longer owns a reference.
        expect_eq!(Arc::strong_count(&token), 2);
        drop(taken);
        expect_eq!(Arc::strong_count(&token), 1);
    }

    #[gtest]
    fn return_write_initializes_storage() {
        let token = Arc::new(());
        let mut slot = MaybeUninit::<(Arc<()>, i32)>::uninit();
        Return(&mut slot).write((token.clone(), 99));
        expect_eq!(Arc::strong_count(&token), 2);
        // SAFETY: `write` just initialized `slot`.
        let value = unsafe { slot.assume_init() };
        expect_eq!(value.1, 99);
        drop(value);
        expect_eq!(Arc::strong_count(&token), 1);
    }
}
