// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use googletest::{expect_eq, gtest};

#[gtest]
fn test_globals_with_lifetimes_are_static_mut() {
    // Bound with `'static` lifetimes; every access requires `unsafe`, even for the `const` one.
    let s: span::absl::Span<'static, ffi_11::c_int> = unsafe { global_lifetimes::extern_span };
    expect_eq!(s.len(), 2);
    let c: span::absl::Span<'static, ffi_11::c_int> = unsafe { global_lifetimes::kExternConstSpan };
    expect_eq!(c.len(), 2);
    expect_eq!(global_lifetimes::GetExternSpanFront(), 21);
    let empty = unsafe { global_lifetimes::extern_string_view_span };
    expect_eq!(empty.len(), 0);
    // A span nested in a template argument is bound with `'static` too.
    let v = unsafe { &*core::ptr::addr_of!(global_lifetimes::extern_span_vector) };
    let first: span::absl::Span<'static, ffi_11::c_int> = v[0];
    expect_eq!(first.len(), 2);
    let r: global_lifetimes::IntRef<'static> = unsafe { global_lifetimes::kExternConstIntRef };
    expect_eq!(unsafe { *r.p }, 22);
}
