// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use cref::{CMut, CRef};
use googletest::prelude::*;

#[gtest]
fn int_test() {
    let x = 1;
    let _xref: CRef<'_, i32> = crefs::id_cref(&x);

    let mut y = 2;
    let _ymut: CMut<'_, i32> = crefs::id_cmut(&mut y);
}

#[gtest]
fn const_operator_returning_ref_uses_cref_and_cmut() {
    let op = crefs::RefOperator { value: 42 };
    let self_mut: CMut<'_, crefs::RefOperator> = &op + 0;
    let value_ref: CRef<'_, i32> = &op - 0;
    // SAFETY: `op` is alive and not mutated while dereferencing the returned reference.
    expect_eq!(unsafe { CMut::unchanging(self_mut) }.value, 42);
    // SAFETY: `op` is alive and not mutated while dereferencing the returned reference.
    expect_eq!(*unsafe { CRef::unchanging(value_ref) }, 42);
}
