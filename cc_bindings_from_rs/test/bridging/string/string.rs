// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

pub fn roundtrip_string(val: cc_std::std::string_wrapper) -> cc_std::std::string_wrapper {
    val
}

pub fn create_from_rust() -> cc_std::std::string_wrapper {
    cc_std::std::string_wrapper::from("hello world from Rust")
}

pub fn compute_string_length(val: cc_std::std::string_wrapper) -> usize {
    val.len()
}

pub fn roundtrip_optional_layout_compat_string(
    val: cc_std::std::optional<cc_std::std::string>,
) -> cc_std::std::optional<cc_std::std::string> {
    val
}

pub fn compute_optional_layout_compat_string_length(
    val: cc_std::std::optional<cc_std::std::string>,
) -> usize {
    val.as_ref().map_or(0, |s| s.len())
}

pub fn roundtrip_optional_string_view(
    val: Option<cc_std::std::string_view>,
) -> Option<cc_std::std::string_view> {
    val
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct AllFourPriority {
    tag: i32,
    byte_len: usize,
}

impl AllFourPriority {
    pub fn tag(&self) -> i32 {
        self.tag
    }
    pub fn byte_len(&self) -> usize {
        self.byte_len
    }
}

impl From<&str> for AllFourPriority {
    fn from(s: &str) -> Self {
        Self { tag: 1, byte_len: s.len() }
    }
}

impl From<cc_std::std::string_view<'_>> for AllFourPriority {
    fn from(s: cc_std::std::string_view<'_>) -> Self {
        Self { tag: 2, byte_len: s.len() }
    }
}

impl From<cc_std::std::string_wrapper> for AllFourPriority {
    fn from(s: cc_std::std::string_wrapper) -> Self {
        Self { tag: 3, byte_len: s.len() }
    }
}

impl From<&[u8]> for AllFourPriority {
    fn from(b: &[u8]) -> Self {
        Self { tag: 4, byte_len: b.len() }
    }
}

pub struct StrStringAndBytes {
    tag: i32,
    byte_len: usize,
}

impl StrStringAndBytes {
    pub fn tag(&self) -> i32 {
        self.tag
    }
    pub fn byte_len(&self) -> usize {
        self.byte_len
    }
}

impl From<&str> for StrStringAndBytes {
    fn from(s: &str) -> Self {
        Self { tag: 1, byte_len: s.len() }
    }
}

impl From<cc_std::std::string_wrapper> for StrStringAndBytes {
    fn from(s: cc_std::std::string_wrapper) -> Self {
        Self { tag: 3, byte_len: s.len() }
    }
}

impl From<&[u8]> for StrStringAndBytes {
    fn from(b: &[u8]) -> Self {
        Self { tag: 4, byte_len: b.len() }
    }
}

pub fn make_byte_vec() -> Vec<u8> {
    vec![10, 20, 30, 40, 50]
}

pub fn make_byte_box() -> Box<[u8]> {
    vec![1, 2, 3, 4, 5, 6].into_boxed_slice()
}

pub struct StrAndExplicitStringPtr {
    tag: i32,
    byte_len: usize,
}

impl StrAndExplicitStringPtr {
    pub fn tag(&self) -> i32 {
        self.tag
    }
    pub fn byte_len(&self) -> usize {
        self.byte_len
    }
}

impl From<&str> for StrAndExplicitStringPtr {
    fn from(s: &str) -> Self {
        Self { tag: 1, byte_len: s.len() }
    }
}

impl<'a> From<&'a cc_std::std::string> for StrAndExplicitStringPtr {
    fn from(s: &'a cc_std::std::string) -> Self {
        Self { tag: 2, byte_len: s.len() }
    }
}
