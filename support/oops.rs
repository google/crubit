// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#![feature(negative_impls)]

//! # Object-Oriented Programming Support (OOPS).
//!
//! ## Upcasting
//!
//! To cast a reference to its base class type, use `.upcast()`. To cast a raw pointer, use
//! `.raw_upcast()` when the base class is not virtual, and `.virtual_upcast()` when it is.
//!
//! For example:
//!
//! ```ignore
//! let x : *mut Derived = ...;
//! let y : *mut Base = x.raw_upcast();
//! let z : *mut VirtualBase = x.virtual_upcast();
//!
//! // Upcasting a pinned mutable reference (only if `Base` is `!Unpin`):
//! let p_d: Pin<&mut Derived> = ...;
//! let p_b: Pin<&mut Base> = p_d.upcast();
//! ```
//!
//! To implement upcasting, implement the `Inherits` trait for non-virtual bases and
//! `InheritsVirtual` for virtual bases. To also allow upcasting `Pin<&mut Derived>`, implement
//! `InheritsPinned`, which is only sound if `Base` is `!Unpin`.
//!
//! ## Downcasting
//!
//! TODO(b/216195042): dynamic downcasting
//! TODO(b/216195042): static downcasting

use core::pin::Pin;

/// Trait for upcasting a reference to a Derived class to a reference to its non-virtual Base
/// class.
///
/// To upcast a raw pointer, use `RawUpcast`.
pub trait Upcast<Target> {
    /// Upcasts `self` to a reference to the `Base` subobject within `*self`.
    fn upcast(self) -> Target;
}

/// Upcast `&` -> `&`.
impl<'a, Derived, Base> Upcast<&'a Base> for &'a Derived
where
    Derived: Inherits<Base>,
{
    fn upcast(self: &'a Derived) -> &'a Base {
        // SAFETY: `self` is a valid reference to a `Derived` object, which satisfies the safety
        // contract of `Derived::upcast_ptr`. By its safety promises, the result is a valid pointer
        // to the initialized `Base` subobject within `*self`, which lives as long as `*self`. By
        // the safety contract of `Inherits`, any bytes of it that `Base` allows to be mutated
        // through a `&Base` are inside an `UnsafeCell` in `Derived`, so the shared borrow of
        // `*self` allows that too.
        unsafe { &*Derived::upcast_ptr(self as *const Derived) }
    }
}

/// Upcast `Pin<&mut>` -> `Pin<&mut>`.
///
/// Safe code cannot then overwrite the whole base subobject; see `InheritsPinned`.
impl<'a, Derived, Base> Upcast<Pin<&'a mut Base>> for Pin<&'a mut Derived>
where
    Derived: InheritsPinned<Base>,
{
    fn upcast(self: Pin<&'a mut Derived>) -> Pin<&'a mut Base> {
        // SAFETY: `get_unchecked_mut` is only used to compute the address of the `Base` subobject,
        // which is not moved. `self` is a valid reference to a `Derived` object, which satisfies
        // the safety contract of `Derived::upcast_ptr_mut`; by its safety promises, the result is a
        // valid pointer to the `Base` subobject within `*self`. By the safety contract of
        // `InheritsPinned`, `Derived` is `!Unpin` and keeps its `Base` subobject pinned until it is
        // destroyed, so the `Base` subobject stays pinned until it is dropped, not just for `'a`.
        unsafe {
            Pin::new_unchecked(&mut *Derived::upcast_ptr_mut(
                self.get_unchecked_mut() as *mut Derived
            ))
        }
    }
}

/// Trait for upcasting a raw pointer to a Derived class to a raw pointer to its non-virtual Base
/// class.
///
/// # Safety
///
/// Implementations of `RawUpcast` must guarantee that they fulfill the safety promises of
/// `raw_upcast`.
pub unsafe trait RawUpcast<Target> {
    /// Upcasts `self` to a pointer to the `Base` subobject.
    ///
    /// # Safety
    ///
    /// `self` must be a valid, dereferenceable pointer to an initialized object of the derived
    /// class.
    ///
    /// # Safety promises
    ///
    /// The returned pointer is a valid, properly aligned, and dereferenceable pointer to the
    /// `Base` subobject within `*self`.
    unsafe fn raw_upcast(self) -> Target;
}

/// Upcast `*const` -> `*const`.
unsafe impl<Derived, Base> RawUpcast<*const Base> for *const Derived
where
    Derived: Inherits<Base>,
{
    unsafe fn raw_upcast(self: *const Derived) -> *const Base {
        // SAFETY: By the safety contract of `RawUpcast::raw_upcast`, `self` is a valid,
        // dereferenceable pointer to a `Derived` object, which satisfies the safety contract of
        // `Derived::upcast_ptr`.
        unsafe { Derived::upcast_ptr(self) }
    }
}

/// Upcast `*mut` -> `*mut`.
unsafe impl<Derived, Base> RawUpcast<*mut Base> for *mut Derived
where
    Derived: Inherits<Base>,
{
    unsafe fn raw_upcast(self: *mut Derived) -> *mut Base {
        // SAFETY: By the safety contract of `RawUpcast::raw_upcast`, `self` is a valid,
        // dereferenceable pointer to a `Derived` object, which satisfies the safety contract of
        // `Derived::upcast_ptr_mut`.
        unsafe { Derived::upcast_ptr_mut(self) }
    }
}

/// `Derived: Inherits<Base>` means that `Base` is a non-virtual base class of `Derived`, so a
/// `Derived` can be upcast to `Base`.
///
/// This trait describes how to find the `Base` subobject. To upcast, use `Upcast` for references
/// and `RawUpcast` for raw pointers, which are implemented in terms of this trait.
///
/// # Safety
///
/// Implementations must uphold the safety contract and safety promises requirement mentioned
/// on associated methods of this trait. In addition, since `Upcast` safely turns a `&Self` into a
/// `&Base`:
///
/// * The `Base` subobject of a valid `Self` must be a valid, initialized `Base`.
/// * Every byte of the `Base` subobject that is inside an `UnsafeCell` in `Base` must also be
///   inside an `UnsafeCell` in `Self`. Otherwise, mutating it through a `&Base` created from a
///   `&Self` is UB.
pub unsafe trait Inherits<Base> {
    /// Upcast a `const` pointer.
    ///
    /// # Safety
    ///
    /// `derived` must be a valid, dereferenceable pointer to a `Self`.
    ///
    /// # Safety promises
    ///
    /// - If `derived` is a valid, dereferenceable pointer to a `Self`, this returns a valid,
    ///   properly aligned, and dereferenceable pointer to the initialized `Base` subobject within
    ///   `derived`.
    unsafe fn upcast_ptr(derived: *const Self) -> *const Base;

    /// Upcast a `mut` pointer.
    ///
    /// # Safety
    ///
    /// `derived` must be a valid, dereferenceable pointer to a `Self`.
    ///
    /// # Safety promises
    ///
    /// - If `derived` is a valid, dereferenceable pointer to a `Self`, this returns a valid,
    ///   properly aligned, and dereferenceable pointer to the `Base` subobject within `derived`.
    unsafe fn upcast_ptr_mut(derived: *mut Self) -> *mut Base {
        // SAFETY: This function has the same safety contract as `Self::upcast_ptr`.
        unsafe { Self::upcast_ptr(derived) as *mut _ }
    }
}

/// All classes are their own improper base.
unsafe impl<T> Inherits<T> for T {
    unsafe fn upcast_ptr(derived: *const Self) -> *const Self {
        derived
    }
}

/// Marker trait that allows upcasting `Pin<&mut Self>` to `Pin<&mut Base>`.
///
/// Safe code must never be able to overwrite a whole base subobject from Rust: that copies
/// `size_of::<Base>()` bytes, including tail padding where C++ may store fields of the derived
/// class (b/216195042#comment14). A `Pin<&mut Base>` allows three kinds of writes:
///
/// * Through `&mut Base` (`*b = x`, `mem::swap`): requires `Base: Unpin`.
/// * `Pin::set`: requires a by-value `Base`, which safe code cannot obtain for a non-Rust-movable
///   C++ type (`#[recursively_pinned]` adds a private field, and `ctor::construct` requires
///   `Unpin`).
/// * Calling C++ methods, including `operator=` via `ctor::Assign`: C++ only writes the base's own
///   fields. (The Rust-side `Assign` impls require `Unpin`.)
///
/// `Pin<&mut Base>` also promises that the `Base` subobject stays pinned until it is dropped, so
/// `Self` must not be movable either.
///
/// # Safety
///
/// * `Base` must not implement `Unpin`, and safe code must not be able to create a `Base` by value.
/// * `Self` must not implement `Unpin`, and must keep its `Base` subobject pinned until the `Base`
///   subobject is destroyed (as a C++ derived class does: its destructor destroys its bases).
pub unsafe trait InheritsPinned<Base>: Inherits<Base> {}

/// Trait for upcasting a Derived class pointer to its virtual Base class.
///
/// # Safety
///
/// Implementations of `VirtualUpcast` must guarantee that they fulfill the safety promises of
/// `virtual_upcast`.
pub unsafe trait VirtualUpcast<Target> {
    /// Upcasts `self` to the target virtual base pointer type.
    ///
    /// # Safety
    ///
    /// `self` must be either null or a valid, dereferenceable pointer to an initialized object of
    /// the derived class.
    ///
    /// # Safety promises
    ///
    /// - If `self` is null, this returns a null pointer.
    /// - If `self` is a valid pointer, the returned pointer is a valid, properly aligned, and
    ///   dereferenceable pointer to the virtual base subobject within `*self`.
    unsafe fn virtual_upcast(self) -> Target;
}

/// Upcast `*const` -> `*const` for virtual base class.
unsafe impl<Derived, Base> VirtualUpcast<*const Base> for *const Derived
where
    Derived: InheritsVirtual<Base>,
{
    unsafe fn virtual_upcast(self: *const Derived) -> *const Base {
        if self.is_null() {
            return core::ptr::null();
        }
        // SAFETY: `self` is non-null, so by the safety contract of `VirtualUpcast::virtual_upcast`,
        // `self` is a valid, dereferenceable pointer to a `Derived` object, which satisfies the
        // safety contract of `Derived::upcast_ptr_to_virtual_base`.
        unsafe { Derived::upcast_ptr_to_virtual_base(self) }
    }
}

/// Upcast `*mut` -> `*mut` for virtual base class.
unsafe impl<Derived, Base> VirtualUpcast<*mut Base> for *mut Derived
where
    Derived: InheritsVirtual<Base>,
{
    unsafe fn virtual_upcast(self: *mut Derived) -> *mut Base {
        if self.is_null() {
            return core::ptr::null_mut();
        }
        // SAFETY: `self` is non-null, so by the safety contract of `VirtualUpcast::virtual_upcast`,
        // `self` is a valid, dereferenceable pointer to a `Derived` object, which satisfies the
        // safety contract of `Derived::upcast_ptr_mut_to_virtual_base`.
        unsafe { Derived::upcast_ptr_mut_to_virtual_base(self) }
    }
}

/// `Derived: InheritsVirtual<Base>` means that `Base` is a virtual base class of `Derived`, so a
/// `Derived` can be upcast to `Base`.
///
/// This trait describes how to find the `Base` subobject. To upcast, use `VirtualUpcast`, which is
/// implemented in terms of this trait.
///
/// # Safety
///
/// Implementations must uphold the safety contract and safety promises of the
/// unsafe functions in this trait.
pub unsafe trait InheritsVirtual<Base> {
    /// Upcast a `const` pointer.
    ///
    /// # Safety
    ///
    /// `derived` must be a valid, dereferenceable pointer to a `Self`.
    ///
    /// # Safety promises
    ///
    /// - If `derived` is a valid, dereferenceable pointer to a `Self`, this returns a valid,
    ///   properly aligned, and dereferenceable pointer to the `Base` virtual base subobject within
    ///   `derived`, with the same lifetime as `derived`.
    unsafe fn upcast_ptr_to_virtual_base(derived: *const Self) -> *const Base;

    /// Upcast a `mut` pointer.
    ///
    /// # Safety
    ///
    /// `derived` must be a valid, dereferenceable pointer to a `Self`.
    ///
    /// # Safety promises
    ///
    /// - If `derived` is a valid, dereferenceable pointer to a `Self`, this returns a valid,
    ///   properly aligned, and dereferenceable pointer to the `Base` virtual base subobject within
    ///   `derived`, with the same lifetime as `derived`.
    unsafe fn upcast_ptr_mut_to_virtual_base(derived: *mut Self) -> *mut Base {
        // SAFETY: This function has the same safety contract as `Self::upcast_ptr_to_virtual_base`.
        unsafe { Self::upcast_ptr_to_virtual_base(derived) as *mut _ }
    }
}

/// All classes are their own improper base.
unsafe impl<T> InheritsVirtual<T> for T {
    unsafe fn upcast_ptr_to_virtual_base(derived: *const Self) -> *const Self {
        derived
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use googletest::prelude::expect_true;
    use googletest::{expect_eq, gtest};

    fn ptr_location<T: std::ops::Deref>(x: T) -> usize {
        &*x as *const _ as *const u8 as usize
    }

    #[gtest]
    fn test_unpin_upcast() {
        #[derive(Default)]
        struct Base(i32);

        #[derive(Default)]
        struct Derived {
            _other_field: u32,
            base: Base,
        }

        unsafe impl Inherits<Base> for Derived {
            unsafe fn upcast_ptr(derived: *const Self) -> *const Base {
                // SAFETY: `derived` is a valid pointer to a `Derived` value.
                unsafe { &(*derived).base }
            }
        }
        let mut derived = Derived::default();
        assert_eq!(ptr_location(&derived.base), ptr_location::<&Base>((&derived).upcast()));

        let _: *const Base = unsafe { Derived::upcast_ptr(&derived) };
        let _: *mut Base = unsafe { Derived::upcast_ptr_mut(&mut derived) };
        // SAFETY: `derived` is a valid pointer to a `Derived` value.
        unsafe {
            let _: *const Base = (&derived as *const Derived).raw_upcast();
            let _: *mut Base = (&mut derived as *mut Derived).raw_upcast();
            // let _: Pin<&mut Base> = Pin::new(&mut derived).upcast(); // does not compile
            // (`Base` is `Unpin`, so there is no `InheritsPinned` impl)
        }

        // This write must not be UB:
        // SAFETY: `derived` is a valid pointer to a `Derived` value. `base` is a
        // valid pointer to a `Base` value.
        unsafe {
            let base: *mut Base = (&mut derived as *mut Derived).raw_upcast();
            (*base).0 = 42;
        }
        expect_eq!(derived.base.0, 42);
    }

    #[gtest]
    fn test_nonunpin_upcast() {
        #[derive(Default)]
        struct Base(i32);
        impl !Unpin for Base {}

        // `Derived` is `!Unpin` because its `Base` field is.
        #[derive(Default)]
        struct Derived {
            _other_field: u32,
            base: Base,
        }

        unsafe impl Inherits<Base> for Derived {
            unsafe fn upcast_ptr(derived: *const Self) -> *const Base {
                // SAFETY: `derived` is a valid pointer to a `Derived` value.
                unsafe { &(*derived).base }
            }
        }
        // SAFETY: `Base` and `Derived` are `!Unpin`, `Base` can't be created by value outside this
        // test, and `Derived` structurally pins its `base` field.
        unsafe impl InheritsPinned<Base> for Derived {}
        let mut derived = core::pin::pin!(Derived::default());
        assert_eq!(ptr_location(&derived.base), ptr_location::<&Base>((&*derived).upcast()));

        let _: *const Base = unsafe { Derived::upcast_ptr(&*derived) };
        // let _: &mut Base = (&mut derived).upcast(); // does not compile (no `&mut` impl)
        let _: Pin<&mut Base> = derived.as_mut().upcast();

        // This write must not be UB:
        {
            // SAFETY: `get_unchecked_mut` is only used to compute the address of the `Base`
            // subobject, which is not moved.
            let derived_ptr: *mut Derived = unsafe { derived.as_mut().get_unchecked_mut() };
            let base: *mut Base = unsafe { Derived::upcast_ptr_mut(derived_ptr) };
            // SAFETY: `base` is a valid pointer to a `Base` value.
            unsafe { (*base).0 = 42 };
        }
        expect_eq!(derived.base.0, 42);
    }

    #[gtest]
    fn test_virtual_upcast_null() {
        struct Base;
        struct Derived;

        unsafe impl InheritsVirtual<Base> for Derived {
            unsafe fn upcast_ptr_to_virtual_base(_derived: *const Self) -> *const Base {
                panic!("upcast_ptr_to_virtual_base must not be called for null");
            }
        }

        // SAFETY: Null pointers are explicitly allowed by `VirtualUpcast::virtual_upcast`.
        unsafe {
            let null_const: *const Base = core::ptr::null::<Derived>().virtual_upcast();
            expect_true!(null_const.is_null());
            let null_mut: *mut Base = core::ptr::null_mut::<Derived>().virtual_upcast();
            expect_true!(null_mut.is_null());
        }
    }
}
