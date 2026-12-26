// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use core::marker::PhantomData;
use core::mem::{self, MaybeUninit};
use core::ptr;

/// A mutually understood ABI for sending bridge types between Rust and C++.
///
/// Bridging values between Rust and C++ is typically done by breaking down values into their
/// primitive, ABI-compatible parts like integers and pointers in the native language. Then, these
/// primitive parts are sent across the language boundary, where the target language can reconstruct
/// the semantically equivalent value. This typically happens by sending the parts as function
/// arguments on an extern C function, but this doesn't work for generic/templated types without
/// monomorphizing each instantiation since C doesn't have templates.
///
/// The solution to this is to transform the value into an ABI-compatible layout that both languages
/// understand, allowing for passing arbitrarily complex types through C as a char pointer to a
/// stack allocated buffer. The [`CrubitAbi`] trait is used to describe this mutually understood
/// ABI.
///
/// # Creating a bridge type
///
/// Let's walk through the example of how `Option<T>` is bridged. The first step is to define an ABI
/// for how it should be bridged, which is represented by a type that implements [`CrubitAbi`]:
///
/// ```rust
/// # use crubit_support::bridge::{Encoder, Decoder, transmute_abi, CrubitAbi};
/// pub struct OptionAbi<A>(pub A);
///
/// unsafe impl<A: CrubitAbi> CrubitAbi for OptionAbi<A> {
///     type Value = Option<A::Value>;
///
///     // todo
/// #    const SIZE: usize = core::mem::size_of::<bool>() + A::SIZE;
/// #   unsafe fn encode(self, value: Self::Value, encoder: &mut Encoder) {
/// #       unsafe {
/// #           if let Some(inner) = value {
/// #               transmute_abi().encode(true, encoder);
/// #               self.0.encode(inner, encoder);
/// #           } else {
/// #               transmute_abi().encode(false, encoder);
/// #           }
/// #       }
/// #   }
/// #   unsafe fn decode(self, decoder: &mut Decoder) -> Self::Value {
/// #       // SAFETY: the caller guarantees that the buffer contains a bool, and if the bool is true,
/// #       // that the buffer also contains the value.
/// #       unsafe {
/// #           if transmute_abi().decode(decoder) {
/// #               Some(self.0.decode(decoder))
/// #           } else {
/// #               None
/// #           }
/// #       }
/// #   }
/// }
/// ```
///
/// This is saying "`OptionAbi<A>` is a description of how to bridge an `Option<A::Value>`." We'll
/// get back to the unsafe part later. But before we proceed, we need to decide: what will the
/// Option ABI be? Rust allows for niche optimizations, but to keep things general we'll choose to
/// bridge `Option<T>` as a bool, followed by the value if the bool is true. To express this, we
/// need to implement the other items in the trait:
///
/// ```rust
/// # use crubit_support::bridge::{Encoder, Decoder, transmute_abi, CrubitAbi};
/// # pub struct OptionAbi<A>(pub A);
/// unsafe impl<A: CrubitAbi> CrubitAbi for OptionAbi<A> {
///     type Value = Option<A::Value>;
///
///     const SIZE: usize = core::mem::size_of::<bool>() + A::SIZE;
///
///     unsafe fn encode(self, value: Self::Value, encoder: &mut Encoder) {
///         // SAFETY: The caller guarantees that `encoder` has at least `Self::SIZE` bytes
///         // remaining, which is enough for a `bool` followed by `A::SIZE` bytes.
///         unsafe {
///             if let Some(inner) = value {
///                 transmute_abi().encode(true, encoder);
///                 self.0.encode(inner, encoder);
///             } else {
///                 transmute_abi().encode(false, encoder);
///             }
///         }
///     }
///
///     unsafe fn decode(self, decoder: &mut Decoder) -> Self::Value {
///         // SAFETY: the caller guarantees that the buffer contains a bool, and if the bool is true,
///         // that the buffer also contains the value.
///         unsafe {
///             if transmute_abi().decode(decoder) {
///                 Some(self.0.decode(decoder))
///             } else {
///                 None
///             }
///         }
///     }
/// }
/// ```
///
/// There are several things going on here. First, we need to define the `SIZE` constant. This
/// information is used to statically compute the size of the buffer required to encode/decode an
/// `Option<T>` with this ABI, allowing us to stack allocate the buffer. Importantly, the current
/// implementation packs all the data with unaligned writes/reads, so alignment information is not
/// needed. Second, we need to define the `encode` and `decode` functions. These functions implement
/// the agreed-upon ABI: bool, optionally followed by the value if the bool is true.
///
/// # Safety
///
/// It's safety critical that the C++ implementation matches the Rust implementation exactly, since
/// the ABI is supposed to be mutually understood.
pub unsafe trait CrubitAbi {
    /// The type that this CrubitAbi is encoding and decoding.
    type Value;

    /// The size in bytes of a `Value` when encoded with this ABI. This is used to statically
    /// compute the size of the buffer required to encode/decode a `Value` with this ABI.
    const SIZE: usize;

    /// Encodes a `Value`, advancing the encoders's position by `SIZE` bytes.
    ///
    /// Aside from implementations for primitives, most implementations of this function will be
    /// composed of other calls to [`CrubitAbi::encode`], for some `A: CrubitAbi`,
    /// each one advancing the encoder's position by `A::SIZE` bytes. The
    /// implementation should ensure that these calls do not advance the encoder's position by
    /// more than `SIZE` bytes. This is because the `SIZE` constant is used to compute the buffer
    /// size statically, and if the encoder's position is advanced by more than `SIZE`, encoding
    /// will write out of bounds and cause undefined behavior.
    ///
    /// # Notes
    ///
    /// The value must be semantically moved into the encoder. This means that if you're
    /// transferring ownership of anything, you must ensure that the original owner leaks the
    /// resource so it can later be reclaimed by decoding. Prefer functions that explicitly leak,
    /// like [`Box::leak`], or defer to [`core::mem::ManuallyDrop`] and [`core::mem::forget`] if
    /// leaking APIs are unavailable.
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use crubit_support::bridge::{Encoder, Decoder, CrubitAbi};
    /// pub struct Pair<A1, A2>(A1, A2);
    ///
    /// unsafe impl<A1: CrubitAbi, A2: CrubitAbi> CrubitAbi for Pair<A1, A2> {
    ///     unsafe fn encode(self, (a, b): Self::Value, encoder: &mut Encoder) {
    ///         // SAFETY: The caller guarantees that the buffer has at least `Self::SIZE`
    ///         // (`A1::SIZE + A2::SIZE`) remaining bytes.
    ///         unsafe {
    ///             self.0.encode(a, encoder);
    ///             self.1.encode(b, encoder);
    ///         }
    ///     }
    ///     // other items omitted...
    /// #    type Value = (A1::Value, A2::Value);
    /// #    const SIZE: usize = A1::SIZE + A2::SIZE;
    /// #    unsafe fn decode(self, decoder: &mut Decoder) -> Self::Value {
    /// #        // SAFETY: The caller guarantees that the buffer contains an `A1::Value`, followed
    /// #        // by an `A2::Value`, which is the understood ABI for a `(A1, A2)`.
    /// #        unsafe {
    /// #            let a = self.0.decode(decoder);
    /// #            let b = self.1.decode(decoder);
    /// #            (a, b)
    /// #        }
    /// #    }
    /// }
    /// ```
    ///
    /// # Safety
    ///
    /// The caller guarantees that `encoder` points to a valid, writable buffer with at least
    /// `Self::SIZE` bytes remaining.
    unsafe fn encode(self, value: Self::Value, encoder: &mut Encoder);

    /// Decodes a [`Value`], advancing the decoder's position by `SIZE` bytes.
    ///
    /// Aside from implementations for primitives, most implementations of this function will be
    /// composed of other calls to [`Decoder::decode::<A>`], for some `A: CrubitAbi`,
    /// each one advancing the decoder's position by `A::SIZE` bytes. The
    /// implementation should ensure that the these calls do not advance the decoder's position by
    /// more than `SIZE` bytes. This is because the `SIZES` constant is used to compute the buffer
    /// size statically, and if the decoder's position is advanced by more than `SIZE`, the decoder
    /// may panic in debug builds, or cause undefined behavior in release builds.
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use crubit_support::bridge::{Decoder, Encoder, CrubitAbi};
    /// pub struct Pair<A1, A2>(A1, A2);
    ///
    /// unsafe impl<A1: CrubitAbi, A2: CrubitAbi> CrubitAbi for Pair<A1, A2> {
    ///     unsafe fn decode(self, decoder: &mut Decoder) -> Self::Value {
    ///         // SAFETY: The caller guarantees that the buffer contains an `A1::Value`, followed
    ///         // by an `A2::Value`, which is the understood ABI for a `(A1, A2)`.
    ///         unsafe {
    ///             let a = self.0.decode(decoder);
    ///             let b = self.1.decode(decoder);
    ///             (a, b)
    ///         }
    ///     }
    ///
    ///     // other items omitted...
    /// #    type Value = (A1::Value, A2::Value);
    /// #    const SIZE: usize = A1::SIZE + A2::SIZE;
    /// #    unsafe fn encode(self, (a, b): Self::Value, encoder: &mut Encoder) {
    /// #        unsafe {
    /// #            self.0.encode(a, encoder);
    /// #            self.1.encode(b, encoder);
    /// #        }
    /// #    }
    /// }
    /// ```
    ///
    /// # Safety
    ///
    /// The caller guarantees that the buffer's current position contains a `Value` that was
    /// encoded with this ABI from C++.
    unsafe fn decode(self, decoder: &mut Decoder) -> Self::Value;
}

/// A wrapper around a buffer that tracks which parts of a buffer have already been written to.
pub struct Encoder {
    // The number of bytes remaining in the buffer. We write backwards (counting down) from the end
    // of the buffer.
    remaining_bytes: usize,
    buf: *mut u8,
}

/// A wrapper around a buffer that tracks which parts of a buffer have already been read from.
pub struct Decoder {
    // The number of bytes remaining in the buffer. We read backwards (counting down) from the end
    // of the buffer.
    remaining_bytes: usize,
    buf: *const u8,
}

/// A [`CrubitAbi`] for encoding a value by transmuting it into the buffer.
pub struct TransmuteAbi<T>(pub PhantomData<T>);

/// Shorthand for constructing a new [`TransmuteAbi<T>`].
pub fn transmute_abi<T>() -> TransmuteAbi<T> {
    Default::default()
}

impl<T> Default for TransmuteAbi<T> {
    fn default() -> Self {
        TransmuteAbi(PhantomData)
    }
}

impl<T> Clone for TransmuteAbi<T> {
    fn clone(&self) -> Self {
        TransmuteAbi(PhantomData)
    }
}

// Every T can be passed by value.
// SAFETY: The ABI contract for `TransmuteAbi<T>` is that the raw bytes of the value `T` are memcpyd
// into the buffer, padding and all. The idea is that this is only used on types that already have
// a shared ABI between Rust and C++, like primitives and opaque types.
unsafe impl<T> CrubitAbi for TransmuteAbi<T> {
    type Value = T;

    const SIZE: usize = mem::size_of::<Self::Value>();

    #[inline(always)]
    unsafe fn encode(self, value: Self::Value, encoder: &mut Encoder) {
        encoder.remaining_bytes = encoder.remaining_bytes.wrapping_sub(Self::SIZE);

        // SAFETY: The caller guarantees that `encoder` has at least `Self::SIZE` bytes remaining.
        unsafe {
            ptr::write_unaligned(encoder.buf.add(encoder.remaining_bytes).cast::<T>(), value);
        }
    }

    #[inline(always)]
    unsafe fn decode(self, decoder: &mut Decoder) -> Self::Value {
        decoder.remaining_bytes = decoder.remaining_bytes.wrapping_sub(Self::SIZE);

        // SAFETY: The caller guarantees that the buffer contains a T.
        unsafe { ptr::read_unaligned(decoder.buf.add(decoder.remaining_bytes).cast::<T>()) }
    }
}

/// A [`CrubitAbi`] for encoding a borrowed Rust callable reference (`&'a dyn Fn(...)`)
/// as its two-word fat pointer (`*const F`) in the bridge buffer.
pub struct FunctionRefAbi<'a, F: ?Sized + 'a>(core::marker::PhantomData<&'a F>);

impl<'a, F: ?Sized + 'a> FunctionRefAbi<'a, F> {
    /// Creates a new `FunctionRefAbi`.
    pub const fn new() -> Self {
        Self(core::marker::PhantomData)
    }
}

impl<'a, F: ?Sized + 'a> Default for FunctionRefAbi<'a, F> {
    fn default() -> Self {
        Self::new()
    }
}

// SAFETY: The ABI contract for `FunctionRefAbi<'a, F>` is that the raw 2-word fat pointer
// for the trait object `&'a F` is copied into the bridge buffer using the existing `TransmuteAbi`.
unsafe impl<'a, F: ?Sized + 'a> CrubitAbi for FunctionRefAbi<'a, F> {
    type Value = &'a F;
    const SIZE: usize = 2 * core::mem::size_of::<*const ()>();

    unsafe fn encode(self, value: Self::Value, encoder: &mut Encoder) {
        assert_eq!(core::mem::size_of::<*const F>(), Self::SIZE);
        let ptr = value as *const F;
        // SAFETY: We checked the size of `*const F` matches `Self::SIZE`.
        // The caller guarantees `encoder` has at least `Self::SIZE` bytes remaining.
        unsafe { TransmuteAbi::<*const F>::default().encode(ptr, encoder) };
    }

    unsafe fn decode(self, _decoder: &mut Decoder) -> Self::Value {
        unreachable!("C++ -> Rust callable bridging is unimplemented")
    }
}

macro_rules! unsafe_impl_crubit_abi_for_tuple {
    { $( unsafe impl CrubitAbi for ( $($a:ident : $A:ident,)*); )* } => {
        $(
            // SAFETY: The bridge schema for a tuple is the same in C++: each element of the tuple
            // is encoded in order with the corresponding schema.
            unsafe impl<$($A: CrubitAbi),*> CrubitAbi for ($($A,)*) {
                type Value = ( $($A::Value,)* );

                const SIZE: usize = 0 $( + $A::SIZE )*;

                #[inline(always)]
                unsafe fn encode(self, ( $($A,)* ): Self::Value, encoder: &mut Encoder) {
                    #![allow(non_snake_case)]
                    #![allow(unused_variables)] // for `encoder` in () case
                    let ($($a,)*) = self;
                    // SAFETY: The caller guarantees that `encoder` has at least `Self::SIZE` bytes
                    // remaining, which equals the sum of `$A::SIZE` for each element.
                    $(
                        unsafe { $a.encode($A, encoder); }
                    )*
                }

                #[inline(always)]
                unsafe fn decode(self, decoder: &mut Decoder) -> Self::Value {
                    #![allow(clippy::unused_unit)] // for () case
                    #![allow(unused_variables)] // for `decoder` in () case

                    let ($($a,)*) = self;

                    // SAFETY: the caller guarantees that the buffer contains each element of
                    // the tuple with the correct schema.
                    (
                        $(
                            unsafe { $a.decode(decoder) },
                        )*
                    )
                }
            }
        )*
    }
}

// Every tuple can be passed by bridge. Add more impls here if needed.
// SAFETY: The ABI contract for `(A1, A2, ..., An)` is that the elements of the tuple are encoded in
// order with the corresponding `CrubitAbi`s.
unsafe_impl_crubit_abi_for_tuple! {
    unsafe impl CrubitAbi for ();
    unsafe impl CrubitAbi for (a1: A1,);
    unsafe impl CrubitAbi for (a1: A1, a2: A2,);
    unsafe impl CrubitAbi for (a1: A1, a2: A2, a3: A3,);
    unsafe impl CrubitAbi for (a1: A1, a2: A2, a3: A3, a4: A4,);
    unsafe impl CrubitAbi for (a1: A1, a2: A2, a3: A3, a4: A4, a5: A5,);
    unsafe impl CrubitAbi for (a1: A1, a2: A2, a3: A3, a4: A4, a5: A5, a6: A6,);
    unsafe impl CrubitAbi for (a1: A1, a2: A2, a3: A3, a4: A4, a5: A5, a6: A6, a7: A7,);
    unsafe impl CrubitAbi for (a1: A1, a2: A2, a3: A3, a4: A4, a5: A5, a6: A6, a7: A7, a8: A8,);
    unsafe impl CrubitAbi for (a1: A1, a2: A2, a3: A3, a4: A4, a5: A5, a6: A6, a7: A7, a8: A8, a9: A9,);
    unsafe impl CrubitAbi for (a1: A1, a2: A2, a3: A3, a4: A4, a5: A5, a6: A6, a7: A7, a8: A8, a9: A9, a10: A10,);
    unsafe impl CrubitAbi for (a1: A1, a2: A2, a3: A3, a4: A4, a5: A5, a6: A6, a7: A7, a8: A8, a9: A9, a10: A10, a11: A11,);
    unsafe impl CrubitAbi for (a1: A1, a2: A2, a3: A3, a4: A4, a5: A5, a6: A6, a7: A7, a8: A8, a9: A9, a10: A10, a11: A11, a12: A12,);
}

/// A [`CrubitAbi`] for encoding an `Option` by encoding a bool followed by the value if the bool
/// is true.
#[derive(Clone, Default)]
pub struct OptionAbi<A>(pub A);

// SAFETY: The ABI contract for `OptionAbi<T>` is that the value is encoded as follows:
// bool, optionally followed by the value if the bool is true.
unsafe impl<A: CrubitAbi> CrubitAbi for OptionAbi<A> {
    type Value = Option<A::Value>;

    const SIZE: usize = mem::size_of::<bool>() + A::SIZE;

    #[inline(always)]
    unsafe fn encode(self, value: Self::Value, encoder: &mut Encoder) {
        // SAFETY: The caller guarantees that `encoder` has at least `Self::SIZE` bytes remaining,
        // which is enough for a `bool` followed by `A::SIZE` bytes.
        unsafe {
            if let Some(inner) = value {
                transmute_abi().encode(true, encoder);
                self.0.encode(inner, encoder);
            } else {
                transmute_abi().encode(false, encoder);
            }
        }
    }

    #[inline(always)]
    unsafe fn decode(self, decoder: &mut Decoder) -> Self::Value {
        // SAFETY: the caller guarantees that the buffer contains a bool, and if the bool is true,
        // that the buffer also contains the value.
        unsafe {
            if transmute_abi().decode(decoder) {
                Some(self.0.decode(decoder))
            } else {
                None
            }
        }
    }
}

/// Internal functions and types for Crubit generated code.
#[doc(hidden)]
pub mod internal {
    use super::*;

    /// Encodes a value into a buffer.
    ///
    /// This function is only intended to be called by Crubit generated code.
    ///
    /// # Safety
    ///
    /// `buf` must point to a buffer that is large enough to hold the encoded value. The exact size
    /// written can be determined by `<T as CrubitAbi<S>>::SIZE`.
    #[inline(always)]
    pub unsafe fn encode<A: CrubitAbi>(crubit_abi: A, buf: *mut u8, value: A::Value) {
        // SAFETY: The caller guarantees that `buf` is at least `A::SIZE` bytes large.
        unsafe {
            crubit_abi.encode(value, &mut Encoder { remaining_bytes: A::SIZE, buf });
        }
    }

    /// Decodes a value from a buffer.
    ///
    /// This function is only intended to be called by Crubit generated code.
    ///
    /// # Safety
    ///
    /// `buf` must point to a buffer that is at least `<T as CrubitAbi<S>>::SIZE` bytes large, and
    /// must contain a `T` that was encoded with the same schema `S`.
    #[inline(always)]
    pub unsafe fn decode<A: CrubitAbi>(crubit_abi: A, buf: *const u8) -> A::Value {
        // SAFETY: The caller guarantees that the buffer contains a `T` that was encoded with schema
        // `S`.
        unsafe { crubit_abi.decode(&mut Decoder { remaining_bytes: A::SIZE, buf }) }
    }

    /// Helper function that returns an empty buffer to reduce noise in the generated code.
    ///
    /// This function is intended to be used by Crubit generated code.
    #[inline(always)]
    pub const fn empty_buffer<const BYTES: usize>() -> [MaybeUninit<u8>; BYTES] {
        [const { MaybeUninit::uninit() }; BYTES]
    }

    /// Encodes a value into a fixed-size stack buffer, checking at compile time that
    /// `A::SIZE == N`.
    #[inline(always)]
    pub unsafe fn encode_buffer<A: CrubitAbi, const N: usize>(
        crubit_abi: A,
        buf: &mut [MaybeUninit<u8>; N],
        value: A::Value,
    ) {
        const {
            assert!(A::SIZE == N, "CrubitAbi::SIZE of expression does not match buffer size type",);
        }
        // SAFETY: `buf` is a valid writable buffer of `N == A::SIZE` bytes.
        unsafe {
            encode(crubit_abi, buf.as_mut_ptr().cast::<u8>(), value);
        }
    }

    /// Decodes a value from a fixed-size stack buffer, checking at compile time that
    /// `A::SIZE == N`.
    ///
    /// # Safety
    ///
    /// `buf` must have been populated with a valid `A::Value` encoded with schema `A`.
    #[inline(always)]
    pub unsafe fn decode_buffer<A: CrubitAbi, const N: usize>(
        crubit_abi: A,
        buf: &[MaybeUninit<u8>; N],
    ) -> A::Value {
        const {
            assert!(A::SIZE == N, "CrubitAbi::SIZE of expression does not match buffer size type",);
        }
        // SAFETY: `N == A::SIZE`, and the caller guarantees `buf` contains a value encoded with
        // schema `A`.
        unsafe { decode(crubit_abi, buf.as_ptr().cast::<u8>()) }
    }
}

// This cannot be a function because it errors with "constant expression depends on a generic
// parameter" when constructing the buffer.
// This macro is unstable, and may be changed. Do not use this unless you have been approved by the
// Crubit team.
#[macro_export]
macro_rules! unstable_encode {
    {@ $crubit_abi_expr:expr, $crubit_abi:ty, $expr:expr} => {{
        // `encode_buffer` omits a `::<$crubit_abi, _>` turbofish because `$crubit_abi` substitutes
        // `'static` for non-`'static` lifetimes (e.g. in `FunctionRefAbi`), which cannot be named
        // inside the constant array length `<$crubit_abi as CrubitAbi>::SIZE`; `encode_buffer`
        // instead const-asserts that `$crubit_abi_expr`'s `SIZE` equals the array length.
        let mut __crubit_tmp_buffer = [const { ::core::mem::MaybeUninit::<u8>::uninit() }; <$crubit_abi as $crate::bridge::CrubitAbi>::SIZE];
        let __crubit_tmp_value = $expr;
        #[allow(unused_unsafe)]
        unsafe {
            $crate::bridge::internal::encode_buffer(
                $crubit_abi_expr,
                &mut __crubit_tmp_buffer,
                __crubit_tmp_value,
            );
        }
        __crubit_tmp_buffer
    }};
}

// This cannot be a function because it errors with "constant expression depends on a generic
// parameter" when constructing the buffer.
// This macro is unstable, and may be changed. Do not use this unless you have been approved by the
// Crubit team.
#[macro_export]
macro_rules! unstable_return {
    {@ $crubit_abi_expr:expr, $crubit_abi:ty, $cb:expr} => {{
        // `decode_buffer` omits a `::<$crubit_abi, _>` turbofish for the same lifetime-erasure
        // reason as `unstable_encode!`, const-asserting that `$crubit_abi_expr`'s `SIZE` matches
        // the stack buffer length.
        let mut __crubit_tmp_buffer = [const { ::core::mem::MaybeUninit::<u8>::uninit() }; <$crubit_abi as $crate::bridge::CrubitAbi>::SIZE];
        ($cb)(__crubit_tmp_buffer.as_mut_ptr() as *mut u8);
        #[allow(unused_unsafe)]
        unsafe {
            $crate::bridge::internal::decode_buffer($crubit_abi_expr, &__crubit_tmp_buffer)
        }
    }};
}

pub use crate::{unstable_encode, unstable_return};

/// FFI payload for non-owning callable references (`rs::FnRef`).
///
/// This struct has a C-compatible representation matching the layout passed across
/// the C ABI boundary by Crubit's C++ `rs::FnRef`.
///
/// The fields are private to prevent unintended modification. The closure is invoked
/// across FFI by calling `invoker(data, args...)` where `data` is the raw pointer to the
/// C++ callable (or its state) and `invoker` is a trampoline function with the C ABI
/// matching the callable's signature.
#[repr(C)]
#[derive(Copy, Clone, Debug)]
pub struct FnRefPayload {
    data: *mut core::ffi::c_void,
    invoker: *mut core::ffi::c_void,
}

// SAFETY: `FnRefPayload` represents a borrowed C++ callable reference passed across
// the FFI boundary. The raw pointers (`data` and `invoker`) cannot implement `Send`
// automatically, but implementing `Send` is required to allow Rust closures wrapping
// `FnRefPayload` to satisfy trait bounds like `Send` when passed to APIs such as
// multi-threaded task runners or callbacks. The caller creating the `FnRefPayload`
// is responsible for ensuring the underlying C++ callable is safe to transfer across
// threads. [ai_genererated_and_unmodified]
unsafe impl Send for FnRefPayload {}

// SAFETY: `FnRefPayload` represents a borrowed C++ callable reference passed across
// the FFI boundary. The raw pointers (`data` and `invoker`) cannot implement `Sync`
// automatically, but implementing `Sync` is required to allow Rust closures wrapping
// `FnRefPayload` to satisfy trait bounds like `Sync` when shared across threads. The
// caller creating the `FnRefPayload` is responsible for ensuring the underlying C++
// callable is safe to access concurrently. [ai_genererated_and_unmodified]
unsafe impl Sync for FnRefPayload {}

impl FnRefPayload {
    /// Constructs a new `FnRefPayload`.
    ///
    /// # Safety
    ///
    /// The caller must ensure that `data` and `invoker` are valid for invocations
    /// throughout the lifetime of this reference payload. [ai_genererated_and_unmodified]
    pub const unsafe fn new(data: *mut core::ffi::c_void, invoker: *mut core::ffi::c_void) -> Self {
        Self { data, invoker }
    }

    /// Returns the raw user data pointer for the closure invoker.
    pub fn data(&self) -> *mut core::ffi::c_void {
        self.data
    }

    /// Returns the raw function pointer to invoke the closure.
    pub fn invoker(&self) -> *mut core::ffi::c_void {
        self.invoker
    }
}

/// FFI payload for owning callables (`rs::Fn`).
///
/// This struct has a C-compatible representation matching the layout passed across
/// the C ABI boundary by Crubit's C++ `rs::Fn`.
///
/// The fields are private to ensure safety: `FnPayload` implements [`Drop`], which calls
/// `destroyer(data)`. If `data` or `destroyer` could be modified by safe code, dropping
/// `FnPayload` would result in undefined behavior (e.g. calling arbitrary addresses or
/// freeing invalid memory).
///
/// # Invocation Protocol
///
/// 1. C++ passes `FnPayload` across the `extern "C"` thunk boundary by value.
/// 2. The generated Rust thunk wraps `FnPayload` in a Rust closure.
/// 3. When called, the closure invokes `invoker(data, args...)`, where `invoker` is a trampoline
///    with the C ABI matching the closure's signature.
/// 4. When the Rust closure is eventually dropped, `FnPayload::drop` is invoked, which calls
///    `destroyer(data)` to clean up the C++ callable stored on the C++ side.
#[repr(C)]
#[derive(Debug)]
pub struct FnPayload {
    data: *mut core::ffi::c_void,
    invoker: *mut core::ffi::c_void,
    destroyer: unsafe extern "C" fn(*mut core::ffi::c_void),
}

// SAFETY: `FnPayload` represents an owned C++ callable passed across the FFI boundary.
// The raw pointers (`data`, `invoker`, `destroyer`) cannot implement `Send` automatically,
// but implementing `Send` is required to allow Rust closures wrapping `FnPayload` to satisfy
// trait bounds like `Send` (e.g. in `std::panic::set_hook`). The caller creating the
// `FnPayload` is responsible for ensuring the underlying C++ callable is safe to transfer
// across threads. [ai_genererated_and_unmodified]
unsafe impl Send for FnPayload {}

// SAFETY: `FnPayload` represents an owned C++ callable passed across the FFI boundary.
// The raw pointers (`data`, `invoker`, `destroyer`) cannot implement `Sync` automatically,
// but implementing `Sync` is required to allow Rust closures wrapping `FnPayload` to satisfy
// trait bounds like `Sync` (e.g. in `std::panic::set_hook`). The caller creating the
// `FnPayload` is responsible for ensuring the underlying C++ callable is safe to access
// concurrently. [ai_genererated_and_unmodified]
unsafe impl Sync for FnPayload {}

impl FnPayload {
    /// Constructs a new `FnPayload`.
    ///
    /// # Safety
    ///
    /// The caller must ensure that `data` and `invoker` are valid, and that `destroyer`,
    /// when called with `data`, safely cleans up the underlying callable.
    /// [ai_genererated_and_unmodified]
    pub const unsafe fn new(
        data: *mut core::ffi::c_void,
        invoker: *mut core::ffi::c_void,
        destroyer: unsafe extern "C" fn(*mut core::ffi::c_void),
    ) -> Self {
        Self { data, invoker, destroyer }
    }

    /// Returns the raw user data pointer for the closure invoker.
    pub fn data(&self) -> *mut core::ffi::c_void {
        self.data
    }

    /// Returns the raw function pointer to invoke the closure.
    pub fn invoker(&self) -> *mut core::ffi::c_void {
        self.invoker
    }
}

impl Drop for FnPayload {
    fn drop(&mut self) {
        if !self.data.is_null() {
            // SAFETY: `data` was passed across FFI along with `destroyer` from C++
            // `rs::Fn`, which guarantees that `destroyer(data)` is valid to call once
            // upon destruction of the payload. [ai_genererated_and_unmodified]
            unsafe { (self.destroyer)(self.data) };
            self.data = core::ptr::null_mut();
        }
    }
}

/// The heap state of an owned Rust callable that is handed to C++, where an `rs::Fn` takes
/// ownership of it.
///
/// The fields before `callable` are layout-compatible with `rs::internal::RustCallableHeader`,
/// through which the `rs::Fn` invokes and destroys the callable.
#[cfg(feature = "alloc")]
#[repr(C)]
pub struct RustCallable<T> {
    invoker: *const core::ffi::c_void,
    destroyer: unsafe extern "C" fn(*mut core::ffi::c_void),
    callable: T,
}

#[cfg(feature = "alloc")]
impl<T> RustCallable<T> {
    /// Moves `callable` to the heap, and returns the pointer that owns it.
    ///
    /// `invoker` must be an `unsafe extern "C" fn(data, args...)`, where `data` is the returned
    /// pointer. Integers, floats, `bool` and thin pointers and references are passed and
    /// returned by value (see `rs::internal::kPassedToRustByValue`). Any other argument is
    /// passed as a pointer that the invoker takes the value out of, and any other return value
    /// is written to a pointer that is passed as the last argument.
    pub fn into_raw(callable: T, invoker: *const core::ffi::c_void) -> *mut core::ffi::c_void {
        let state = Self { invoker, destroyer: Self::destroy, callable };
        ::alloc::boxed::Box::into_raw(::alloc::boxed::Box::new(state)) as *mut core::ffi::c_void
    }

    /// Returns a pointer to the callable that `data` owns.
    ///
    /// # Safety
    ///
    /// `data` must have been returned by `RustCallable::<T>::into_raw`, and not destroyed yet.
    pub unsafe fn callable(data: *mut core::ffi::c_void) -> *mut T {
        // SAFETY: The caller guarantees that `data` points to a live `Self`.
        unsafe { &raw mut (*(data as *mut Self)).callable }
    }

    /// # Safety
    ///
    /// `data` must have been returned by `RustCallable::<T>::into_raw`, and not destroyed yet.
    unsafe extern "C" fn destroy(data: *mut core::ffi::c_void) {
        // SAFETY: The caller guarantees that `data` came from `Box::into_raw` in `into_raw`.
        drop(unsafe { ::alloc::boxed::Box::from_raw(data as *mut Self) });
    }
}

/// Allocates memory with the global allocator.
///
/// # Safety
///
/// - `size` must be non-zero.
/// - `align` must be a power of two.
#[cfg(feature = "alloc")]
#[cfg_attr(not(test), unsafe(no_mangle))]
pub unsafe extern "C" fn crubit_alloc(size: usize, align: usize) -> *mut u8 {
    let layout = match ::core::alloc::Layout::from_size_align(size, align) {
        Ok(l) => l,
        Err(_) => return ::core::ptr::null_mut(),
    };
    // SAFETY: `layout` has non-zero size as required by the precondition that `size` is non-zero.
    let ptr = unsafe { ::alloc::alloc::alloc(layout) };
    if ptr.is_null() {
        ::alloc::alloc::handle_alloc_error(layout);
    }
    ptr
}

/// Deallocates memory previously allocated by `crubit_alloc`.
///
/// # Safety
///
/// - `ptr` must denote a block of memory currently allocated via `crubit_alloc` (or
///   `crubit_realloc`).
/// - `size` and `align` must match the size and alignment used to allocate `ptr`.
#[cfg(feature = "alloc")]
#[cfg_attr(not(test), unsafe(no_mangle))]
pub unsafe extern "C" fn crubit_dealloc(ptr: *mut u8, size: usize, align: usize) {
    if let Ok(layout) = ::core::alloc::Layout::from_size_align(size, align) {
        // SAFETY: `ptr` was allocated with layout matching `layout`, and is not used after this
        // call.
        unsafe { ::alloc::alloc::dealloc(ptr, layout) };
    }
}

/// Reallocates memory previously allocated by `crubit_alloc`.
///
/// # Safety
///
/// - `ptr` must denote a block of memory currently allocated via `crubit_alloc` (or
///   `crubit_realloc`).
/// - `old_size` and `old_align` must match the size and alignment used to allocate `ptr`.
/// - `new_size` must be non-zero.
#[cfg(feature = "alloc")]
#[cfg_attr(not(test), unsafe(no_mangle))]
pub unsafe extern "C" fn crubit_realloc(
    ptr: *mut u8,
    old_size: usize,
    old_align: usize,
    new_size: usize,
) -> *mut u8 {
    let old_layout = match ::core::alloc::Layout::from_size_align(old_size, old_align) {
        Ok(l) => l,
        Err(_) => return ::core::ptr::null_mut(),
    };
    // SAFETY: `ptr` was allocated with `old_layout`, and `new_size` is non-zero as guaranteed by
    // preconditions.
    let new_ptr = unsafe { ::alloc::alloc::realloc(ptr, old_layout, new_size) };
    if new_ptr.is_null() {
        let new_layout = ::core::alloc::Layout::from_size_align(new_size, old_align).unwrap();
        ::alloc::alloc::handle_alloc_error(new_layout);
    }
    new_ptr
}

#[cfg(test)]
mod tests {
    use super::*;
    use googletest::expect_eq;
    use googletest::gtest;

    #[gtest]
    fn test_encode_decode_u8_pair() {
        type Abi = (TransmuteAbi<u8>, TransmuteAbi<u8>);

        let original = (1, 2);

        // SAFETY: the buffer contains a T encoded as Abi.
        let value = unsafe {
            internal::decode::<Abi>(
                Abi::default(),
                unstable_encode!(@ (transmute_abi(), transmute_abi()), Abi, original).as_ptr()
                    as *const u8,
            )
        };
        expect_eq!(value, original);
    }

    #[gtest]
    fn test_encode_decode_stuff() {
        type Abi = (
            OptionAbi<(TransmuteAbi<i64>, TransmuteAbi<bool>)>,
            (TransmuteAbi<u8>, TransmuteAbi<f32>),
        );

        let original = (Some((-8, true)), (1, 2.0));

        // SAFETY: the buffer contains a T encoded as Abi.
        let value = unsafe {
            internal::decode::<Abi>(
                Abi::default(),
                unstable_encode!(@
                    (
                        OptionAbi((transmute_abi(), transmute_abi())),
                        (transmute_abi(), transmute_abi())
                    ),
                    Abi,
                    original
                )
                .as_ptr() as *const u8,
            )
        };
        expect_eq!(value, original);
    }

    #[gtest]
    fn test_function_ref_abi() {
        let f = |x: i32| x * 2;
        let dyn_f: &dyn Fn(i32) -> i32 = &f;
        let mut buffer = [0u8; 16];
        let mut encoder = Encoder { remaining_bytes: 16, buf: buffer.as_mut_ptr() };
        let abi = FunctionRefAbi::<'_, dyn Fn(i32) -> i32>::new();
        // SAFETY: buffer is valid for 16 bytes (size of fat pointer).
        unsafe { abi.encode(dyn_f, &mut encoder) };

        // Read it back
        let ptr: *const dyn Fn(i32) -> i32 =
            unsafe { core::ptr::read_unaligned(buffer.as_ptr().cast()) };
        let decoded_f: &dyn Fn(i32) -> i32 = unsafe { &*ptr };
        expect_eq!(decoded_f(5), 10);
    }

    #[gtest]
    fn test_function_ref_abi_nested() {
        type DynFn = dyn Fn(i32) -> i32;
        type Abi<'a> = (OptionAbi<FunctionRefAbi<'a, DynFn>>, TransmuteAbi<u8>);

        let f = |x: i32| x + 5;
        let dyn_f: &DynFn = &f;
        let original: (Option<&DynFn>, u8) = (Some(dyn_f), 42);

        let buf = unstable_encode!(@
            (
                OptionAbi(FunctionRefAbi::new()),
                transmute_abi()
            ),
            Abi<'static>,
            original
        );

        expect_eq!(buf.len(), 18);

        let u8_val: u8 = unsafe { core::ptr::read_unaligned(buf[0..1].as_ptr().cast()) };
        expect_eq!(u8_val, 42);

        let ptr: *const DynFn = unsafe { core::ptr::read_unaligned(buf[1..17].as_ptr().cast()) };
        let decoded_f: &DynFn = unsafe { &*ptr };
        expect_eq!(decoded_f(10), 15);

        let bool_val: bool = unsafe { core::ptr::read_unaligned(buf[17..18].as_ptr().cast()) };
        expect_eq!(bool_val, true);
    }

    #[gtest]
    fn test_function_ref_abi_with_generic_lifetime() {
        fn call_with_encoded<'a>(f: &'a (dyn Fn(i32) -> i32 + Sync + 'a), arg: i32) -> i32 {
            let buf = unstable_encode!(@
                FunctionRefAbi::<'a, dyn Fn(i32) -> i32 + Sync + 'a>::new(),
                FunctionRefAbi<'static, dyn Fn(i32) -> i32 + Sync + 'static>,
                f
            );
            let ptr: *const (dyn Fn(i32) -> i32 + Sync + 'a) =
                unsafe { core::ptr::read_unaligned(buf.as_ptr().cast()) };
            let decoded: &'a (dyn Fn(i32) -> i32 + Sync + 'a) = unsafe { &*ptr };
            decoded(arg)
        }

        let offset = 7;
        let closure = |x: i32| x + offset;
        expect_eq!(call_with_encoded(&closure, 35), 42);
    }
}
