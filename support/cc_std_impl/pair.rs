// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

/// Rust layout-compatible implementation of C++ `std::pair<T1, T2>`.
#[crubit_annotate::cpp_layout_equivalent(
    cpp_type = "::std::pair<{T1}, {T2}>",
    include_path = "<utility>"
)]
#[repr(C)]
#[derive(Copy, Clone, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct pair<T1, T2>(pub T1, pub T2);

impl<T1, T2> From<(T1, T2)> for pair<T1, T2> {
    #[inline]
    fn from((first, second): (T1, T2)) -> Self {
        Self(first, second)
    }
}

impl<T1, T2> From<pair<T1, T2>> for (T1, T2) {
    #[inline]
    fn from(pair(first, second): pair<T1, T2>) -> Self {
        (first, second)
    }
}
