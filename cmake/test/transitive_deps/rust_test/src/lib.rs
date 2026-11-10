// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#[unsafe(no_mangle)]
pub extern "C" fn rust_test_main() -> i32 {
    let mut b = c_rs::MakeB(7);
    assert_eq!(b.a.v, 7);
    // `A`'s `Default` calls its C++ constructor through `a_rs`'s thunk.
    b.a = Default::default();
    assert_eq!(b.a.v, 0);
    0
}
