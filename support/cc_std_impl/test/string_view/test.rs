// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use cc_std::std::raw_string_view;
use cc_std::std::string_view;
use googletest::matchers::{contains_substring, eq, ok, StrMatcherConfigurator};
use googletest::{expect_eq, expect_that, expect_true, gtest};
use string_view_cc_apis::crubit_string_view::GetDefault;
use string_view_cc_apis::crubit_string_view::GetHelloWorld;
use string_view_cc_apis::crubit_string_view::GetInvalidUTF;
use string_view_cc_apis::crubit_string_view::Identity;

const _: () = {
    const fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<string_view<'_>>();
    assert_send_sync::<raw_string_view>();
};

/// Converts a raw_string_view to a &'static str.
///
/// SAFETY: Behavior is undefined if the raw_string_view has an invalid pointer,
/// or points to data with non-static lifetime.
unsafe fn to_str(sv: raw_string_view) -> &'static str {
    let bytes: &'static [u8] = unsafe { &*<*const [u8]>::from(sv) };
    core::str::from_utf8(bytes).unwrap()
}

#[gtest]
fn test_len_and_empty() {
    let original: &'static str = "";
    let sv: string_view = original.into();
    expect_eq!(sv.len(), 0);
    expect_eq!(sv.as_raw().len(), 0);
    expect_true!(sv.is_empty());

    let original: &'static str = "12345";
    let sv: string_view = original.into();
    expect_eq!(sv.len(), 5);
    expect_eq!(sv.as_raw().len(), 5);
    expect_eq!(sv.is_empty(), false);
}

#[gtest]
fn test_contains() {
    let original: &'static str = "12345";
    let sv: string_view = original.into();
    expect_true!(sv.contains(&b'1'));
    expect_true!(sv.contains(&b'5'));
    expect_eq!(sv.contains(&b'0'), false);
}

/// An empty slice round trips, but the pointer value may change.
#[gtest]
fn test_round_trip_empty_slice() {
    // we need to create an empty slice somewhere specific in memory in order to
    // test the pointer-value-discarding behavior, so let's create an array on
    // the stack.
    let stack_array: [u8; 1] = [42];
    let original = &stack_array[0..0];
    let rsv: raw_string_view = original.into();
    let raw_round_tripped = <*const [u8]>::from(rsv);
    assert_ne!(raw_round_tripped, original as *const _); // dangling -> null -> new dangling
    expect_eq!(unsafe { &*raw_round_tripped }, original);
}

#[gtest]
fn test_round_trip_str() {
    let original: &'static str = "this is a string";
    let rsv: raw_string_view = original.into();
    expect_eq!(unsafe { to_str(rsv) }, original);
}

#[gtest]
fn test_round_trip_cstr() {
    let original: &'static str = "hello, world\0";
    let cstr = core::ffi::CStr::from_bytes_with_nul(original.as_bytes()).unwrap();
    let original = &original[..original.len() - 1]; // cut off nul for the comparison.
    let rsv: raw_string_view = cstr.into();
    expect_eq!(unsafe { to_str(rsv) }, original);
}

#[gtest]
fn test_ffi() {
    expect_eq!(unsafe { to_str(GetHelloWorld()) }, "Hello, world!");
}

#[gtest]
fn test_ffi_default_string_view_livetype() {
    let rsv = GetDefault();
    // SAFETY: `GetDefault()` returns an empty `raw_string_view` (null pointer, length 0).
    let sv = unsafe { rsv.with_lifetime() };
    expect_eq!(sv.len(), 0);
}

#[gtest]
fn test_ffi_livetype() {
    let rsv = GetHelloWorld();
    // SAFETY: `GetHelloWorld()` returns a `raw_string_view` pointing to static immutable bytes.
    let sv = unsafe { rsv.with_lifetime() };
    let msg = sv.to_str().unwrap_or("failed");
    expect_eq!(msg, "Hello, world!");
}

#[gtest]
fn test_ffi_identity() {
    let sv = GetInvalidUTF();
    let sv2 = Identity(sv);
    expect_eq!(sv.as_raw_bytes(), sv2.as_raw_bytes());
}

#[gtest]
fn test_roundtrip_livetype() {
    let original: &'static str = "this is a string";
    let sv: string_view = original.into();
    expect_eq!(sv.to_str().unwrap_or("failed"), original);
}

#[gtest]
fn test_len_livetype() {
    let original: &'static str = "this is a string";
    let sv: string_view = original.into();
    expect_eq!(sv.len(), original.len());
}

static TEST_LITERAL: &'static str = "static string";

#[gtest]
fn test_with_lifetime() {
    // Temporary by-value `raw_string_view` returned from C++ converted directly to `'static`.
    // SAFETY: `GetHelloWorld()` returns a `raw_string_view` pointing to static immutable bytes.
    let sv_ffi_static: string_view<'static> = unsafe { GetHelloWorld().with_lifetime() };
    expect_eq!(sv_ffi_static.as_bytes(), b"Hello, world!");
    let s_ffi_static: &'static str = sv_ffi_static.to_str().unwrap();
    expect_eq!(s_ffi_static, "Hello, world!");

    // Default (empty, null-pointer) temporary `raw_string_view` converted to `'static`.
    // SAFETY: An empty `raw_string_view` has length 0 and valid null-to-dangling conversion.
    let sv_empty_static: string_view<'static> = unsafe { GetDefault().with_lifetime() };
    expect_true!(sv_empty_static.is_empty());
    expect_eq!(sv_empty_static.as_bytes(), b"");

    // Non-`'static` local `raw_string_view` pointing to `'static` data outlives the local variable.
    let sv_static: string_view<'static> = {
        let local_rsv: raw_string_view = TEST_LITERAL.into();
        // SAFETY: `local_rsv` points to `TEST_LITERAL`, which is valid and immutable for `'static`.
        unsafe { local_rsv.with_lifetime() }
    };
    expect_eq!(sv_static.len(), TEST_LITERAL.len());
    expect_eq!(sv_static.as_bytes(), TEST_LITERAL.as_bytes());
    let s_static: &'static str = sv_static.to_str().unwrap();
    expect_eq!(s_static, TEST_LITERAL);

    // Local buffer borrowed for a non-`'static` lifetime `'a`.
    let local_buf = String::from("local buffer");
    let sv_local: string_view<'_> = {
        let local_rsv = raw_string_view::from(local_buf.as_str());
        // SAFETY: `local_buf` remains live and unmutated for the lifetime of `sv_local`.
        unsafe { local_rsv.with_lifetime() }
    };
    expect_that!(sv_local.to_str(), ok(eq("local buffer")));
}

static TEST_BYTES: [u8; 5] = *b"bytes";

/// Converts a by-value `raw_string_view` into a `string_view<'static>`.
///
/// The returned `string_view` outlives the `raw_string_view` it was created from: its lifetime is
/// tied to the underlying bytes, not to a borrow of `raw`.
fn static_string_view_from_local(raw: raw_string_view) -> string_view<'static> {
    // SAFETY: Every caller passes a `raw_string_view` pointing to immutable `'static` data.
    unsafe { raw.with_lifetime::<'static>() }
}

#[gtest]
fn test_with_lifetime_static_outlives_local_raw() {
    // From a `&'static str`.
    let sv_str: string_view<'static> = {
        let raw: raw_string_view = TEST_LITERAL.into();
        // SAFETY: `raw` points to `TEST_LITERAL`, which is valid and immutable for `'static`.
        unsafe { raw.with_lifetime::<'static>() }
    };
    expect_eq!(sv_str.as_bytes(), TEST_LITERAL.as_bytes());
    let s: &'static str = sv_str.to_str().unwrap();
    expect_eq!(s, TEST_LITERAL);

    // From a static byte array.
    let sv_bytes: string_view<'static> = {
        let raw: raw_string_view = TEST_BYTES.as_slice().into();
        // SAFETY: `raw` points to `TEST_BYTES`, which is valid and immutable for `'static`.
        unsafe { raw.with_lifetime::<'static>() }
    };
    let bytes: &'static [u8] = sv_bytes.as_bytes();
    expect_eq!(bytes, b"bytes");

    // Through a function that takes the `raw_string_view` by value.
    let sv_fn = static_string_view_from_local(TEST_LITERAL.into());
    expect_that!(sv_fn.to_str(), ok(eq(TEST_LITERAL)));
}

#[gtest]
fn test_with_lifetime_empty_and_null() {
    // Null (default) `raw_string_view`.
    let null_raw: raw_string_view = GetDefault();
    // SAFETY: An empty `raw_string_view` has length 0, so no bytes are read.
    let sv_null: string_view<'static> = unsafe { null_raw.with_lifetime::<'static>() };
    expect_true!(sv_null.is_empty());
    expect_eq!(sv_null.len(), 0);
    expect_eq!(sv_null.as_bytes(), b"");
    expect_that!(sv_null.to_str(), ok(eq("")));

    // Non-null, zero-length `raw_string_view`.
    let empty_raw: raw_string_view = "".into();
    // SAFETY: An empty `raw_string_view` has length 0, so no bytes are read.
    let sv_empty: string_view<'static> = unsafe { empty_raw.with_lifetime::<'static>() };
    expect_true!(sv_empty.is_empty());
    expect_eq!(sv_empty.as_bytes(), b"");
    expect_that!(sv_empty.to_str(), ok(eq("")));
}

#[gtest]
#[allow(deprecated)]
fn test_deprecated_as_live() {
    let rsv = GetHelloWorld();
    // SAFETY: `GetHelloWorld()` points to static immutable bytes, which outlive `&rsv`.
    let sv = unsafe { rsv.as_live() };
    expect_eq!(sv.as_bytes(), b"Hello, world!");
}

#[gtest]
fn test_invalid_utf8() {
    let rsv = GetInvalidUTF();
    // SAFETY: `GetInvalidUTF()` returns a `raw_string_view` pointing to static data.
    let sv: Result<&str, _> = unsafe { rsv.to_str() };
    assert_eq!(sv.is_err(), true);
    expect_that!(
        sv.err().unwrap().to_string(),
        contains_substring("utf-8").ignoring_unicode_case()
    );
}

#[gtest]
fn test_raw_string_view_to_str() {
    // Valid static UTF-8 returned directly as `&'static str` from a temporary `raw_string_view`.
    // SAFETY: `GetHelloWorld()` returns a `raw_string_view` pointing to static immutable bytes.
    let s: &'static str = unsafe { GetHelloWorld().to_str() }.unwrap();
    assert_eq!(s, "Hello, world!");

    // Default (empty, null-pointer) `raw_string_view`.
    // SAFETY: An empty `raw_string_view` has length 0 and valid null-to-dangling conversion.
    let empty: &'static str = unsafe { GetDefault().to_str() }.unwrap();
    assert_eq!(empty, "");

    // Local buffer borrowed for a local lifetime.
    let local = String::from("local utf-8");
    let rsv = raw_string_view::from(local.as_str());
    // SAFETY: `local` is live, initialized, and not mutated while `s` is used.
    let s: &str = unsafe { rsv.to_str() }.unwrap();
    expect_eq!(s, "local utf-8");
}

#[gtest]
fn test_debug_impl() {
    // Empty string.
    let s = "";
    let sv = string_view::from(s);
    expect_eq!(format!("{sv:?}"), r#""""#);

    // Null-terminated string.
    let s = "Hello World\0";
    let sv = string_view::from(s.as_bytes());
    expect_eq!(format!("{sv:?}"), r#""Hello World\0""#);

    // String with a double quote and a backslash.
    let s: &[u8] = &[b'{', b'"', b',', b'\\', b'}'];
    let sv = string_view::from(s);
    expect_eq!(format!("{sv:?}"), r#""{\",\\}""#);

    // String with mixed valid and invalid UTF-8.
    let s: &[u8] = &[b'A', 0xf1, b'B', 0xf2, b'C', 0xf3];
    let sv = string_view::from(s);
    expect_eq!(format!("{sv:?}"), r#""A\xf1B\xf2C\xf3""#);

    // Note: the byte 0 is a special case and is printed as "\0". All other values are formatted as
    // "\x##".
    let s: &[u8] = &[0, 1, 2, 3];
    let sv = string_view::from(s);
    expect_eq!(format!("{sv:?}"), r#""\0\x01\x02\x03""#);
}

#[gtest]
fn test_display_impl() {
    // Empty string.
    let s = "";
    let sv = string_view::from(s);
    expect_eq!(sv.display().to_string(), "");

    // Valid UTF-8.
    let s = "Hello World";
    let sv = string_view::from(s);
    expect_eq!(sv.display().to_string(), "Hello World");

    // Invalid UTF-8.
    let s: &[u8] = &[b'A', 0xf1, b'B', 0xf2, b'C'];
    let sv = string_view::from(s);
    expect_eq!(sv.display().to_string(), "A�B�C");
}

#[gtest]
fn test_default() {
    let sv: string_view = Default::default();
    expect_eq!(sv.len(), 0);
    expect_true!(sv.is_empty());
    expect_eq!(sv.as_bytes(), b"");
}

#[gtest]
fn test_partial_eq_with_str_and_byte_slice_references() {
    let sv = string_view::from("foo");
    expect_that!(sv == "foo", eq(true));
    expect_that!("foo" == sv, eq(true));
    expect_that!(sv == b"foo".as_slice(), eq(true));
    expect_that!(b"foo".as_slice() == sv, eq(true));
    expect_that!(sv == "bar", eq(false));
    expect_that!(sv == b"bar".as_slice(), eq(false));
}
