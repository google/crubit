// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

extern crate std;

use crate::lossy_utf8::{debug_bytes, LossyUtf8Display};
use crate::slice_ptr::get_raw_parts;
use crate::std::raw_string_view;
use core::fmt::Display;
use core::hash::{Hash, Hasher};
use core::ops::Deref;
use core::ptr;
use core::str::Utf8Chunks;

#[cfg(unix)]
use std::os::unix::ffi::{OsStrExt, OsStringExt};

/// A C++ `std::string_view` which is live and immutable for the lifetime `'a`.
///
/// This type is similar to `&str` or `&[u8]`. It refers to an immutable slice of bytes, and
/// commonly refers to text. Conceptually, this is quite similar to the `ByteStr` type, but is
/// guaranteed to have the same in-memory layout as C++'s `std::string_view`.
///
/// Unlike `&str`, `string_view` data may not be valid UTF-8.
/// For this reason, `string_view` does not implement `Display` directly, though it does provide a
/// `.display()` method which will replace invalid UTF-8 with the Unicode replacement character
/// U+FFFD (`�`).
///
/// This type is distinct from the `raw_string_view` type, which does not have a lifetime and
/// cannot be used directly in safe Rust code.
#[allow(non_camel_case_types)]
#[repr(transparent)]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=::std::string_view")]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: include_path=<string_view>")]
#[derive(Copy, Clone, Default)]
pub struct string_view<'a> {
    raw: raw_string_view,
    phantom_data: core::marker::PhantomData<&'a ()>,
}

// SAFETY: `string_view<'a>` is live and immutable for `'a` (semantically equivalent to `&'a [u8]`),
// so it is safe to send and share across threads.
unsafe impl Send for string_view<'_> {}
unsafe impl Sync for string_view<'_> {}

impl<'a> string_view<'a> {
    pub fn as_raw(&self) -> &raw_string_view {
        &self.raw
    }

    pub fn into_raw(self) -> raw_string_view {
        self.raw
    }

    pub fn as_ptr(&self) -> *const raw_string_view {
        &self.raw
    }

    ///  Returns a Rust byte slice referring to the string_view's data.
    pub fn as_bytes(&self) -> &'a [u8] {
        // SAFETY (internal dereference): The method's SAFETY contract (see above) ensures
        // `self.raw` points to memory that is valid and immutable for lifetime `'a`.
        // `self.raw.as_raw_bytes()` provides a `*const [u8]`, correctly handling
        // empty/null cases for dereferencing to an empty slice. Thus, `&*` is safe.
        unsafe { &*self.raw.as_raw_bytes() }
    }

    /// Returns a raw pointer for an equivalent Rust slice.
    #[inline(always)]
    pub unsafe fn as_raw_bytes(&self) -> *const [u8] {
        self.raw.as_raw_bytes()
    }

    ///  Returns a Rust byte slice referring to the string_view's data.
    #[inline]
    pub fn as_slice(&self) -> &'a [u8] {
        self.as_bytes()
    }

    /// Returns an [`Iterator`] over the utf-8 chunks.
    pub fn utf8_chunks(&self) -> Utf8Chunks<'a> {
        self.as_bytes().utf8_chunks()
    }

    /// Returns an owned `Vec<u8>` containing the same data as the string_view.
    pub fn to_vec(&self) -> std::vec::Vec<u8> {
        std::vec::Vec::from(self.as_bytes())
    }

    /// Returns an OsStr referring to the string_view's data.
    #[cfg(unix)]
    pub fn as_os_str(&self) -> &'a std::ffi::OsStr {
        std::ffi::OsStr::from_bytes(self.as_bytes())
    }

    /// Returns an owned Rust OsString containing the same data as the string_view.
    #[cfg(unix)]
    pub fn to_os_string(self) -> std::ffi::OsString {
        std::ffi::OsString::from_vec(self.to_vec())
    }

    pub fn len(&self) -> usize {
        self.raw.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Perform UTF-8 validation and returns a &str view of the underlying C++ string if validation
    /// succeeds. Returns an Utf8Error otherwise.
    pub fn to_str(&self) -> Result<&'a str, core::str::Utf8Error> {
        str::from_utf8(self.as_bytes())
    }

    /// Perform UTF-8 validation and returns an owned String. Returns an Utf8Error otherwise.
    pub fn to_string(&self) -> Result<std::string::String, core::str::Utf8Error> {
        self.to_str().map(std::string::String::from)
    }

    pub fn contains(&self, x: &u8) -> bool {
        self.as_bytes().contains(x)
    }

    /// Returns an object that implements `Display` for safely printing string views that may
    /// contain non-Unicode data. The Display implementation replaces invalid UTF-8 with the Unicode
    /// replacement character (�), and is potentially lossy.
    ///
    /// The caller should immediately use the returned value, and *must not* retain it further.
    pub fn display(&self) -> impl Display + use<'a> {
        LossyUtf8Display(self.as_bytes())
    }
}

impl<'a> AsRef<[u8]> for string_view<'a> {
    fn as_ref(&self) -> &[u8] {
        self.as_bytes()
    }
}

/// Presents the bytes as a normal string, with invalid UTF-8 presented as hex escape sequences.
impl<'a> core::fmt::Debug for string_view<'a> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        debug_bytes(self.as_bytes(), f)
    }
}

impl Deref for string_view<'_> {
    type Target = [u8];
    fn deref(&self) -> &Self::Target {
        self.as_bytes()
    }
}

// `string_view` is comparable to `&str` and `&[u8]`:

impl PartialEq for string_view<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.as_bytes() == other.as_bytes()
    }
}

impl Eq for string_view<'_> {}

impl PartialEq<str> for string_view<'_> {
    fn eq(&self, other: &str) -> bool {
        self.as_bytes() == other.as_bytes()
    }
}

impl PartialEq<string_view<'_>> for str {
    fn eq(&self, other: &string_view<'_>) -> bool {
        self.as_bytes() == other.as_bytes()
    }
}

impl PartialEq<[u8]> for string_view<'_> {
    fn eq(&self, other: &[u8]) -> bool {
        self.as_bytes() == other
    }
}

impl PartialEq<string_view<'_>> for [u8] {
    #[inline]
    fn eq(&self, other: &string_view<'_>) -> bool {
        self == other.as_bytes()
    }
}

impl PartialEq<&str> for string_view<'_> {
    #[inline]
    fn eq(&self, other: &&str) -> bool {
        self.as_bytes() == other.as_bytes()
    }
}

impl PartialEq<string_view<'_>> for &str {
    #[inline]
    fn eq(&self, other: &string_view<'_>) -> bool {
        self.as_bytes() == other.as_bytes()
    }
}

impl PartialEq<&[u8]> for string_view<'_> {
    #[inline]
    fn eq(&self, other: &&[u8]) -> bool {
        self.as_bytes() == *other
    }
}

impl PartialEq<string_view<'_>> for &[u8] {
    #[inline]
    fn eq(&self, other: &string_view<'_>) -> bool {
        *self == other.as_bytes()
    }
}

impl PartialOrd for string_view<'_> {
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for string_view<'_> {
    fn cmp(&self, other: &Self) -> core::cmp::Ordering {
        self.as_bytes().cmp(other.as_bytes())
    }
}

impl Hash for string_view<'_> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.as_bytes().hash(state);
    }
}

impl<'a> From<&'a [u8]> for string_view<'a> {
    fn from(s: &[u8]) -> Self {
        string_view {
            raw: raw_string_view::from(s as *const [u8]),
            phantom_data: core::marker::PhantomData,
        }
    }
}

impl<'a, const N: usize> From<&'a [u8; N]> for string_view<'a> {
    fn from(s: &[u8; N]) -> Self {
        string_view {
            raw: raw_string_view::from(s as *const [u8]),
            phantom_data: core::marker::PhantomData,
        }
    }
}

impl<'a> From<&'a str> for string_view<'a> {
    fn from(s: &str) -> Self {
        string_view {
            raw: raw_string_view::from(s.as_bytes()),
            phantom_data: core::marker::PhantomData,
        }
    }
}

impl<'a> From<&'a core::ffi::CStr> for string_view<'a> {
    fn from(cstr: &core::ffi::CStr) -> Self {
        string_view {
            raw: raw_string_view::from(cstr.to_bytes()),
            phantom_data: core::marker::PhantomData,
        }
    }
}

/// `raw_string_view` is a special name for a struct generated by Crubit from an instantiation of
/// the `std::string_view` template in C++. Its struct definition isn't in this file, but we add
/// methods to it here. See http://b/482222550#comment6 for the current answer of how to see its
/// definition as of 2026-03.
///
/// Like `std::string_view` is is logically a reference to an array of bytes: a base pointer and a
/// length. This is isomorphic to `*const [u8] in Rust. Therefore it is in turn isomorphic to
/// `&[u8]`, but without an associated lifetime during which the array is guaranteed to exist and be
/// accessible for reads. Because of the lack of a Rust-visible lifetime, the bytes can only be
/// accessed through unsafe code.
impl raw_string_view {
    /// Returns a raw pointer for an equivalent Rust slice.
    ///
    /// The resulting slice is safe to use under the same conditions it would be safe to access the
    /// bytes referred to by the raw string view. In particular, the allocation backing the bytes
    /// must still exist, must not be concurrently modified within the range being accessed, and
    /// must not be referred to by an exclusive reference. These are exactly the rules for accessing
    /// `*const [u8]` in plain Rust code.
    ///
    /// Note: for empty strings, the address of the bytes in the slice may not be the same as the
    /// address of the array referenced by the `raw_string_view`. Null pointers within the string
    /// view are converted to valid, but dangling, pointers.
    #[inline(always)]
    pub fn as_raw_bytes(self) -> *const [u8] {
        self.into()
    }

    /// Converts a raw string view to a `&str`, failing if the bytes referenced by the raw string
    /// view are not valid UTF-8.
    ///
    /// # Safety
    ///
    /// The caller must ensure that for the duration of the call to `to_str`—and, if `Ok` is
    /// returned, for the entire lifetime `'a` of the returned `&'a str`—it is valid to form a
    /// shared byte slice `&[u8]` from `self.as_raw_bytes()` and read its contents. Specifically:
    ///
    /// - If `self.len() > 0`, the `raw_string_view`'s data pointer must be non-null, all
    ///   `self.len()` bytes must lie within a single live allocated object, and `self.len() <=
    ///   isize::MAX as usize`.
    /// - All `self.len()` bytes must be initialized `u8` values.
    /// - No byte in the viewed range may be mutated through any access path (including C++ code,
    ///   concurrent threads, or raw pointers), and no exclusive reference (`&mut`) may overlap any
    ///   part of the viewed range.
    pub unsafe fn to_str<'a>(self) -> Result<&'a str, core::str::Utf8Error> {
        // SAFETY:
        // - `self.as_raw_bytes()` produces `*const [u8]` of length `self.len()`, replacing a null
        //   data pointer with `ptr::NonNull::dangling()`.
        // - `u8` has alignment 1, so any non-null pointer is aligned.
        // - By the caller's `# Safety` preconditions, if `self.len() > 0` the data pointer is
        //   non-null, all `self.len()` bytes lie within a single live allocation with `self.len()
        //   <= isize::MAX as usize`, all bytes are initialized, and for the duration of this call
        //   no mutation or overlapping `&mut` reference occurs.
        // - Thus dereferencing `*const [u8]` to `&[u8]` satisfies `core::slice::from_raw_parts` and
        //   Rust reference validity/aliasing rules.
        let bytes: &[u8] = unsafe { &*self.as_raw_bytes() };
        let s: &str = core::str::from_utf8(bytes)?;
        // SAFETY:
        // - `core::str::from_utf8` guarantees `s` points to the same initialized, valid UTF-8 byte
        //   slice as `bytes`.
        // - By the caller's `# Safety` preconditions, since `Ok` is returned, the underlying
        //   allocation remains live and immutable with no overlapping `&mut` references for the
        //   entire lifetime `'a`.
        Ok(unsafe { &*(s as *const str) })
    }

    /// Returns the length of the underlying string.
    pub fn len(&self) -> usize {
        self.size()
    }

    /// Converts this `raw_string_view` into a `string_view<'a>` referencing the same underlying
    /// bytes with lifetime `'a`.
    ///
    /// # Safety
    ///
    /// The caller must ensure that for the entire lifetime `'a` of the returned
    /// `string_view<'a>`, it is valid to form a shared byte slice `&'a [u8]` from
    /// `self.as_raw_bytes()` and read its contents. Specifically:
    ///
    /// - If `self.len() > 0`, the `raw_string_view`'s data pointer must be non-null, all
    ///   `self.len()` bytes must lie within a single live allocated object, and `self.len() <=
    ///   isize::MAX as usize`.
    /// - All `self.len()` bytes must be initialized `u8` values.
    /// - For the entire lifetime `'a`, no byte in the viewed range may be mutated through any
    ///   access path (including C++ code, concurrent threads, or raw pointers), and no exclusive
    ///   reference (`&mut`) may overlap any part of the viewed range.
    #[inline]
    #[must_use]
    pub const unsafe fn with_lifetime<'a>(self) -> string_view<'a> {
        string_view { raw: self, phantom_data: core::marker::PhantomData }
    }

    /// Returns a `string_view` with a lifetime linked to the lifetime of a reference to a raw
    /// string view.
    ///
    /// Prefer [`raw_string_view::with_lifetime`], which takes `self` by value and lets the
    /// caller specify the underlying data's lifetime directly.
    ///
    /// # Safety
    ///
    /// The caller must uphold all safety preconditions of
    /// [`with_lifetime::<'s>`](Self::with_lifetime) for the lifetime `'s`.
    ///
    /// Note that despite `&'s self`, it is not sufficient for the `raw_string_view` itself to
    /// exist for `'s`, nor does `&self` prevent concurrent mutation of the underlying bytes.
    #[deprecated(note = "use `raw_string_view::with_lifetime` instead")]
    pub unsafe fn as_live<'s>(&'s self) -> string_view<'s> {
        // SAFETY: The caller upholds all safety preconditions of `with_lifetime::<'s>`.
        unsafe { (*self).with_lifetime() }
    }
}

/// Equivalent to `as_raw_bytes()`.
#[allow(unused_unsafe)] // raw_string_view::data(&sv)
impl From<raw_string_view> for *const [u8] {
    fn from(sv: raw_string_view) -> Self {
        // SAFETY: `&sv` is a valid pointer. `data()` does not dereference the
        // raw_string_view.
        let mut data = unsafe { raw_string_view::data(&sv) } as *const u8;
        let size = sv.len();
        // Unlike C++, Rust does not allow for null data pointers in slices.
        if data.is_null() {
            data = ptr::NonNull::dangling().as_ptr();
            debug_assert_eq!(size, 0);
        }
        ptr::slice_from_raw_parts(data, size)
    }
}
impl From<&[u8]> for raw_string_view {
    fn from(s: &[u8]) -> Self {
        raw_string_view::from(s as *const [u8])
    }
}

impl<const N: usize> From<&[u8; N]> for raw_string_view {
    fn from(s: &[u8; N]) -> Self {
        raw_string_view::from(s as *const [u8])
    }
}

impl<const N: usize> From<*const [u8; N]> for raw_string_view {
    fn from(s: *const [u8; N]) -> Self {
        raw_string_view::from(s as *const [u8])
    }
}

impl From<&str> for raw_string_view {
    fn from(s: &str) -> Self {
        raw_string_view::from(s.as_bytes())
    }
}

impl From<&core::ffi::CStr> for raw_string_view {
    fn from(cstr: &core::ffi::CStr) -> Self {
        raw_string_view::from(cstr.to_bytes())
    }
}

impl From<*const [u8]> for raw_string_view {
    fn from(slice: *const [u8]) -> Self {
        // TODO(jeanpierreda): We can't access the constructors at the moment.
        // This little maneuver's gonna cost us 51 years of annoying build breakages
        // later, so really we should try to get the constructors callable.

        // SAFETY: raw_string_view (in Rust) is a `repr(C)` struct entirely composed of
        // arrays of MaybeUninit<u8>, so this would be safe even without the
        // zeroed(). With the zeroed, it's also safe even if we accidentally use
        // the type without further initialization. (In C++, the fields are a
        // pointer and an integer).
        let mut sv = unsafe { <core::mem::MaybeUninit<raw_string_view>>::zeroed().assume_init() };
        // We could also use the (unstable) to_raw_parts, but that feature may change
        // over time. It's also difficult, for idiosyncratic reasons, to pipe in
        // the feature flag to the automatically generated bindings for
        // `raw_string_view` that this file attaches onto, or to inject a dependency
        // on a crate to put this logic into. (The crate this file is a part of is
        // automatically generated by Crubit, and so we would need to tell
        // Crubit to add these to the generated bindings for `std`.) So for now,
        // the most expedient thing, and the thing least likely to break in a
        // future version of Rust, to roll our own version of to_raw_parts, which uses
        // transmute under the hood.
        let (ptr, size) = get_raw_parts::<u8>(slice);
        // SAFETY: there is no immediate UB, because we are converting to an array of
        // MaybeUninit. There is also no later UB when read by C++, where it is
        // interpreted as a pointer: any non-dangling valid Rust pointer is also
        // a valid C++ pointer. The only time a dangling pointer exists is if
        // size == 0, in which case we replace it with null, which is
        // also a valid C++ pointer.
        sv.__data_ = unsafe { core::mem::transmute(if size == 0 { 0 as *const _ } else { ptr }) };
        // SAFETY: there is no immediate UB, because we are converting to an array of
        // MaybeUninit. There is also no later UB when read by C++, where it is
        // interpreted as a `size_t`, which has the same set of object
        // representations as `size : usize`.
        sv.__size_ = unsafe { core::mem::transmute(size) };
        sv
    }
}

impl core::fmt::Debug for raw_string_view {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "<raw_string_view>")
    }
}
