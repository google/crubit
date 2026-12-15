// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

// Automatically @generated Rust bindings for the following C++ target:
// //rs_bindings_from_cc/test/golden:enums_cc

#![rustfmt::skip]
#![feature(cfi_encoding, custom_inner_attributes)]
#![allow(stable_features)]
#![allow(improper_ctypes)]
#![allow(nonstandard_style)]
#![allow(unused)]
#![allow(deprecated)]
#![allow(unknown_lints, suspicious_runtime_symbol_definitions)]
#![deny(warnings)]
#[repr(transparent)]
#[derive(Debug, PartialEq, Eq, Copy, Clone, Hash, PartialOrd, Ord)]
#[cfi_encoding = "5Color"]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=Color")]
pub struct Color(::ffi_11::c_uint);
impl Color {
    pub const kRed: Color = Color(::ffi_11::new_c_uint(0));
    pub const kBlue: Color = Color(::ffi_11::new_c_uint(1));
    pub const kGreen: Color = Color(::ffi_11::new_c_uint(2));
    pub const fn from_raw(value: ::ffi_11::c_uint) -> Self {
        Self(value)
    }
    pub const fn into_raw(self) -> ::ffi_11::c_uint {
        self.0
    }
}
impl From<::ffi_11::c_uint> for Color {
    fn from(value: ::ffi_11::c_uint) -> Color {
        Color(value)
    }
}
impl From<Color> for ::ffi_11::c_uint {
    fn from(value: Color) -> ::ffi_11::c_uint {
        value.0
    }
}

#[repr(transparent)]
#[derive(Debug, PartialEq, Eq, Copy, Clone, Hash, PartialOrd, Ord)]
#[cfi_encoding = "12EnumToRename"]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=EnumToRename")]
pub struct RenamedEnum(::ffi_11::c_uint);
impl RenamedEnum {
    pub const fn from_raw(value: ::ffi_11::c_uint) -> Self {
        Self(value)
    }
    pub const fn into_raw(self) -> ::ffi_11::c_uint {
        self.0
    }
}
impl From<::ffi_11::c_uint> for RenamedEnum {
    fn from(value: ::ffi_11::c_uint) -> RenamedEnum {
        RenamedEnum(value)
    }
}
impl From<RenamedEnum> for ::ffi_11::c_uint {
    fn from(value: RenamedEnum) -> ::ffi_11::c_uint {
        value.0
    }
}

#[inline(always)]
pub fn pass_renamed_enum(e: crate::RenamedEnum) -> crate::RenamedEnum {
    unsafe { crate::detail::__rust_thunk___Z17pass_renamed_enum12EnumToRename(e) }
}

#[repr(transparent)]
#[derive(Debug, PartialEq, Eq, Copy, Clone, Hash, PartialOrd, Ord)]
#[cfi_encoding = "23EnumWithRenamedVariants"]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=EnumWithRenamedVariants")]
pub struct EnumWithRenamedVariants(::ffi_11::c_uint);
impl EnumWithRenamedVariants {
    pub const FOO: EnumWithRenamedVariants = EnumWithRenamedVariants(::ffi_11::new_c_uint(0));
    pub const BAR: EnumWithRenamedVariants = EnumWithRenamedVariants(::ffi_11::new_c_uint(1));
    pub const fn from_raw(value: ::ffi_11::c_uint) -> Self {
        Self(value)
    }
    pub const fn into_raw(self) -> ::ffi_11::c_uint {
        self.0
    }
}
impl From<::ffi_11::c_uint> for EnumWithRenamedVariants {
    fn from(value: ::ffi_11::c_uint) -> EnumWithRenamedVariants {
        EnumWithRenamedVariants(value)
    }
}
impl From<EnumWithRenamedVariants> for ::ffi_11::c_uint {
    fn from(value: EnumWithRenamedVariants) -> ::ffi_11::c_uint {
        value.0
    }
}

#[repr(transparent)]
#[derive(Debug, PartialEq, Eq, Copy, Clone, Hash, PartialOrd, Ord)]
#[cfi_encoding = "5Empty"]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=Empty")]
pub struct Empty(::ffi_11::c_uint);
impl Empty {
    pub const fn from_raw(value: ::ffi_11::c_uint) -> Self {
        Self(value)
    }
    pub const fn into_raw(self) -> ::ffi_11::c_uint {
        self.0
    }
}
impl From<::ffi_11::c_uint> for Empty {
    fn from(value: ::ffi_11::c_uint) -> Empty {
        Empty(value)
    }
}
impl From<Empty> for ::ffi_11::c_uint {
    fn from(value: Empty) -> ::ffi_11::c_uint {
        value.0
    }
}

#[repr(transparent)]
#[derive(Debug, PartialEq, Eq, Copy, Clone, Hash, PartialOrd, Ord)]
#[cfi_encoding = "9EmptyBool"]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=EmptyBool")]
pub struct EmptyBool(bool);
impl EmptyBool {
    pub const fn from_raw(value: bool) -> Self {
        Self(value)
    }
    pub const fn into_raw(self) -> bool {
        self.0
    }
}
impl From<bool> for EmptyBool {
    fn from(value: bool) -> EmptyBool {
        EmptyBool(value)
    }
}
impl From<EmptyBool> for bool {
    fn from(value: EmptyBool) -> bool {
        value.0
    }
}

#[repr(transparent)]
#[derive(Debug, PartialEq, Eq, Copy, Clone, Hash, PartialOrd, Ord)]
#[cfi_encoding = "8EmptyInt"]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=EmptyInt")]
pub struct EmptyInt(::ffi_11::c_uint);
impl EmptyInt {
    pub const fn from_raw(value: ::ffi_11::c_uint) -> Self {
        Self(value)
    }
    pub const fn into_raw(self) -> ::ffi_11::c_uint {
        self.0
    }
}
impl From<::ffi_11::c_uint> for EmptyInt {
    fn from(value: ::ffi_11::c_uint) -> EmptyInt {
        EmptyInt(value)
    }
}
impl From<EmptyInt> for ::ffi_11::c_uint {
    fn from(value: EmptyInt) -> ::ffi_11::c_uint {
        value.0
    }
}

#[repr(transparent)]
#[derive(Debug, PartialEq, Eq, Copy, Clone, Hash, PartialOrd, Ord)]
#[cfi_encoding = "9EmptyChar"]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=EmptyChar")]
pub struct EmptyChar(::ffi_11::c_char);
impl EmptyChar {
    pub const fn from_raw(value: ::ffi_11::c_char) -> Self {
        Self(value)
    }
    pub const fn into_raw(self) -> ::ffi_11::c_char {
        self.0
    }
}
impl From<::ffi_11::c_char> for EmptyChar {
    fn from(value: ::ffi_11::c_char) -> EmptyChar {
        EmptyChar(value)
    }
}
impl From<EmptyChar> for ::ffi_11::c_char {
    fn from(value: EmptyChar) -> ::ffi_11::c_char {
        value.0
    }
}

#[repr(transparent)]
#[derive(Debug, PartialEq, Eq, Copy, Clone, Hash, PartialOrd, Ord)]
#[cfi_encoding = "12NonEmptyBool"]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=NonEmptyBool")]
pub struct NonEmptyBool(bool);
impl NonEmptyBool {
    pub const kBool1: NonEmptyBool = NonEmptyBool(false);
    pub const kBool2: NonEmptyBool = NonEmptyBool(true);
    pub const fn from_raw(value: bool) -> Self {
        Self(value)
    }
    pub const fn into_raw(self) -> bool {
        self.0
    }
}
impl From<bool> for NonEmptyBool {
    fn from(value: bool) -> NonEmptyBool {
        NonEmptyBool(value)
    }
}
impl From<NonEmptyBool> for bool {
    fn from(value: NonEmptyBool) -> bool {
        value.0
    }
}

#[repr(transparent)]
#[derive(Debug, PartialEq, Eq, Copy, Clone, Hash, PartialOrd, Ord)]
#[cfi_encoding = "11NonEmptyInt"]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=NonEmptyInt")]
pub struct NonEmptyInt(::ffi_11::c_uint);
impl NonEmptyInt {
    pub const kInt1: NonEmptyInt = NonEmptyInt(::ffi_11::new_c_uint(0));
    pub const kInt2: NonEmptyInt = NonEmptyInt(::ffi_11::new_c_uint(4294967295));
    pub const fn from_raw(value: ::ffi_11::c_uint) -> Self {
        Self(value)
    }
    pub const fn into_raw(self) -> ::ffi_11::c_uint {
        self.0
    }
}
impl From<::ffi_11::c_uint> for NonEmptyInt {
    fn from(value: ::ffi_11::c_uint) -> NonEmptyInt {
        NonEmptyInt(value)
    }
}
impl From<NonEmptyInt> for ::ffi_11::c_uint {
    fn from(value: NonEmptyInt) -> ::ffi_11::c_uint {
        value.0
    }
}

#[repr(transparent)]
#[derive(Debug, PartialEq, Eq, Copy, Clone, Hash, PartialOrd, Ord)]
#[cfi_encoding = "12NonEmptyChar"]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=NonEmptyChar")]
pub struct NonEmptyChar(::ffi_11::c_char);
impl NonEmptyChar {
    pub const kChar1: NonEmptyChar = NonEmptyChar(::ffi_11::new_c_char(0 as u8));
    pub const kChar2: NonEmptyChar = NonEmptyChar(::ffi_11::new_c_char(97 as u8));
    pub const fn from_raw(value: ::ffi_11::c_char) -> Self {
        Self(value)
    }
    pub const fn into_raw(self) -> ::ffi_11::c_char {
        self.0
    }
}
impl From<::ffi_11::c_char> for NonEmptyChar {
    fn from(value: ::ffi_11::c_char) -> NonEmptyChar {
        NonEmptyChar(value)
    }
}
impl From<NonEmptyChar> for ::ffi_11::c_char {
    fn from(value: NonEmptyChar) -> ::ffi_11::c_char {
        value.0
    }
}

#[repr(transparent)]
#[derive(Debug, PartialEq, Eq, Copy, Clone, Hash, PartialOrd, Ord)]
#[cfi_encoding = "10EmptyClass"]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=EmptyClass")]
pub struct EmptyClass(::ffi_11::c_int);
impl EmptyClass {
    pub const fn from_raw(value: ::ffi_11::c_int) -> Self {
        Self(value)
    }
    pub const fn into_raw(self) -> ::ffi_11::c_int {
        self.0
    }
}
impl From<::ffi_11::c_int> for EmptyClass {
    fn from(value: ::ffi_11::c_int) -> EmptyClass {
        EmptyClass(value)
    }
}
impl From<EmptyClass> for ::ffi_11::c_int {
    fn from(value: EmptyClass) -> ::ffi_11::c_int {
        value.0
    }
}

#[repr(transparent)]
#[derive(Debug, PartialEq, Eq, Copy, Clone, Hash, PartialOrd, Ord)]
#[cfi_encoding = "14EmptyBoolClass"]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=EmptyBoolClass")]
pub struct EmptyBoolClass(bool);
impl EmptyBoolClass {
    pub const fn from_raw(value: bool) -> Self {
        Self(value)
    }
    pub const fn into_raw(self) -> bool {
        self.0
    }
}
impl From<bool> for EmptyBoolClass {
    fn from(value: bool) -> EmptyBoolClass {
        EmptyBoolClass(value)
    }
}
impl From<EmptyBoolClass> for bool {
    fn from(value: EmptyBoolClass) -> bool {
        value.0
    }
}

#[repr(transparent)]
#[derive(Debug, PartialEq, Eq, Copy, Clone, Hash, PartialOrd, Ord)]
#[cfi_encoding = "13EmptyIntClass"]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=EmptyIntClass")]
pub struct EmptyIntClass(::ffi_11::c_int);
impl EmptyIntClass {
    pub const fn from_raw(value: ::ffi_11::c_int) -> Self {
        Self(value)
    }
    pub const fn into_raw(self) -> ::ffi_11::c_int {
        self.0
    }
}
impl From<::ffi_11::c_int> for EmptyIntClass {
    fn from(value: ::ffi_11::c_int) -> EmptyIntClass {
        EmptyIntClass(value)
    }
}
impl From<EmptyIntClass> for ::ffi_11::c_int {
    fn from(value: EmptyIntClass) -> ::ffi_11::c_int {
        value.0
    }
}

#[repr(transparent)]
#[derive(Debug, PartialEq, Eq, Copy, Clone, Hash, PartialOrd, Ord)]
#[cfi_encoding = "14EmptyCharClass"]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=EmptyCharClass")]
pub struct EmptyCharClass(::ffi_11::c_char);
impl EmptyCharClass {
    pub const fn from_raw(value: ::ffi_11::c_char) -> Self {
        Self(value)
    }
    pub const fn into_raw(self) -> ::ffi_11::c_char {
        self.0
    }
}
impl From<::ffi_11::c_char> for EmptyCharClass {
    fn from(value: ::ffi_11::c_char) -> EmptyCharClass {
        EmptyCharClass(value)
    }
}
impl From<EmptyCharClass> for ::ffi_11::c_char {
    fn from(value: EmptyCharClass) -> ::ffi_11::c_char {
        value.0
    }
}

#[repr(transparent)]
#[derive(Debug, PartialEq, Eq, Copy, Clone, Hash, PartialOrd, Ord)]
#[cfi_encoding = "17NonEmptyBoolClass"]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=NonEmptyBoolClass")]
pub struct NonEmptyBoolClass(bool);
impl NonEmptyBoolClass {
    pub const k1: NonEmptyBoolClass = NonEmptyBoolClass(false);
    pub const k2: NonEmptyBoolClass = NonEmptyBoolClass(true);
    pub const fn from_raw(value: bool) -> Self {
        Self(value)
    }
    pub const fn into_raw(self) -> bool {
        self.0
    }
}
impl From<bool> for NonEmptyBoolClass {
    fn from(value: bool) -> NonEmptyBoolClass {
        NonEmptyBoolClass(value)
    }
}
impl From<NonEmptyBoolClass> for bool {
    fn from(value: NonEmptyBoolClass) -> bool {
        value.0
    }
}

#[repr(transparent)]
#[derive(Debug, PartialEq, Eq, Copy, Clone, Hash, PartialOrd, Ord)]
#[cfi_encoding = "16NonEmptyIntClass"]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=NonEmptyIntClass")]
pub struct NonEmptyIntClass(::ffi_11::c_uint);
impl NonEmptyIntClass {
    pub const k1: NonEmptyIntClass = NonEmptyIntClass(::ffi_11::new_c_uint(0));
    pub const k2: NonEmptyIntClass = NonEmptyIntClass(::ffi_11::new_c_uint(4294967295));
    pub const fn from_raw(value: ::ffi_11::c_uint) -> Self {
        Self(value)
    }
    pub const fn into_raw(self) -> ::ffi_11::c_uint {
        self.0
    }
}
impl From<::ffi_11::c_uint> for NonEmptyIntClass {
    fn from(value: ::ffi_11::c_uint) -> NonEmptyIntClass {
        NonEmptyIntClass(value)
    }
}
impl From<NonEmptyIntClass> for ::ffi_11::c_uint {
    fn from(value: NonEmptyIntClass) -> ::ffi_11::c_uint {
        value.0
    }
}

#[repr(transparent)]
#[derive(Debug, PartialEq, Eq, Copy, Clone, Hash, PartialOrd, Ord)]
#[cfi_encoding = "17NonEmptyCharClass"]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=NonEmptyCharClass")]
pub struct NonEmptyCharClass(::ffi_11::c_char);
impl NonEmptyCharClass {
    pub const k1: NonEmptyCharClass = NonEmptyCharClass(::ffi_11::new_c_char(0 as u8));
    pub const k2: NonEmptyCharClass = NonEmptyCharClass(::ffi_11::new_c_char(97 as u8));
    pub const fn from_raw(value: ::ffi_11::c_char) -> Self {
        Self(value)
    }
    pub const fn into_raw(self) -> ::ffi_11::c_char {
        self.0
    }
}
impl From<::ffi_11::c_char> for NonEmptyCharClass {
    fn from(value: ::ffi_11::c_char) -> NonEmptyCharClass {
        NonEmptyCharClass(value)
    }
}
impl From<NonEmptyCharClass> for ::ffi_11::c_char {
    fn from(value: NonEmptyCharClass) -> ::ffi_11::c_char {
        value.0
    }
}

// error: enum `ForwardDeclared` could not be bound
//   b/322391132: Forward-declared (opaque) enums are not implemented yet

// error: function `do_not_generate_bindings_for_me` could not be bound
//   Cannot use an error type `ForwardDeclared` by value:
//     b/322391132: Forward-declared (opaque) enums are not implemented yet

pub const kAnonRed: ::ffi_11::c_uint = ::ffi_11::new_c_uint(0);

pub const kAnonBlue: ::ffi_11::c_uint = ::ffi_11::new_c_uint(1);

pub const kAnonGreen: ::ffi_11::c_uint = ::ffi_11::new_c_uint(2);

#[repr(transparent)]
#[derive(Debug, PartialEq, Eq, Copy, Clone, Hash, PartialOrd, Ord)]
#[cfi_encoding = "28EnumWithUnbindableEnumerator"]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=EnumWithUnbindableEnumerator")]
pub struct EnumWithUnbindableEnumerator(::ffi_11::c_uint);
impl EnumWithUnbindableEnumerator {
    pub const kBindable: EnumWithUnbindableEnumerator =
        EnumWithUnbindableEnumerator(::ffi_11::new_c_uint(0)); // Omitting bindings for kUnbindable
                                                               // reason: unknown attribute(s): maybe_unused
    pub const fn from_raw(value: ::ffi_11::c_uint) -> Self {
        Self(value)
    }
    pub const fn into_raw(self) -> ::ffi_11::c_uint {
        self.0
    }
}
impl From<::ffi_11::c_uint> for EnumWithUnbindableEnumerator {
    fn from(value: ::ffi_11::c_uint) -> EnumWithUnbindableEnumerator {
        EnumWithUnbindableEnumerator(value)
    }
}
impl From<EnumWithUnbindableEnumerator> for ::ffi_11::c_uint {
    fn from(value: EnumWithUnbindableEnumerator) -> ::ffi_11::c_uint {
        value.0
    }
}

#[repr(transparent)]
#[derive(Debug, PartialEq, Eq, Copy, Clone, Hash, PartialOrd, Ord)]
#[cfi_encoding = "15TypedefAnonEnum"]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=TypedefAnonEnum")]
pub struct TypedefAnonEnum(::ffi_11::c_uint);
impl TypedefAnonEnum {
    pub const kTypedefAnonRed: TypedefAnonEnum = TypedefAnonEnum(::ffi_11::new_c_uint(0));
    pub const kTypedefAnonBlue: TypedefAnonEnum = TypedefAnonEnum(::ffi_11::new_c_uint(1));
    pub const kTypedefAnonGreen: TypedefAnonEnum = TypedefAnonEnum(::ffi_11::new_c_uint(2));
    pub const fn from_raw(value: ::ffi_11::c_uint) -> Self {
        Self(value)
    }
    pub const fn into_raw(self) -> ::ffi_11::c_uint {
        self.0
    }
}
impl From<::ffi_11::c_uint> for TypedefAnonEnum {
    fn from(value: ::ffi_11::c_uint) -> TypedefAnonEnum {
        TypedefAnonEnum(value)
    }
}
impl From<TypedefAnonEnum> for ::ffi_11::c_uint {
    fn from(value: TypedefAnonEnum) -> ::ffi_11::c_uint {
        value.0
    }
}

pub const kTypedefAnonRed: ::ffi_11::c_uint = ::ffi_11::new_c_uint(0);

pub const kTypedefAnonBlue: ::ffi_11::c_uint = ::ffi_11::new_c_uint(1);

pub const kTypedefAnonGreen: ::ffi_11::c_uint = ::ffi_11::new_c_uint(2);

#[inline(always)]
pub fn consume_typedef_anon_enum(e: crate::TypedefAnonEnum) {
    unsafe { crate::detail::__rust_thunk___Z25consume_typedef_anon_enum15TypedefAnonEnum(e) }
}

#[repr(transparent)]
#[derive(Debug, PartialEq, Eq, Copy, Clone, Hash, PartialOrd, Ord)]
#[cfi_encoding = "13TypedefAnonE8"]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=TypedefAnonE8")]
pub struct TypedefAnonE8(::ffi_11::c_uchar);
impl TypedefAnonE8 {
    pub const kTypedefAnonE8: TypedefAnonE8 = TypedefAnonE8(::ffi_11::new_c_uchar(0));
    pub const fn from_raw(value: ::ffi_11::c_uchar) -> Self {
        Self(value)
    }
    pub const fn into_raw(self) -> ::ffi_11::c_uchar {
        self.0
    }
}
impl From<::ffi_11::c_uchar> for TypedefAnonE8 {
    fn from(value: ::ffi_11::c_uchar) -> TypedefAnonE8 {
        TypedefAnonE8(value)
    }
}
impl From<TypedefAnonE8> for ::ffi_11::c_uchar {
    fn from(value: TypedefAnonE8) -> ::ffi_11::c_uchar {
        value.0
    }
}

pub const kTypedefAnonE8: ::ffi_11::c_uchar = ::ffi_11::new_c_uchar(0);

pub mod my_ns {
    #[repr(transparent)]
    #[derive(Debug, PartialEq, Eq, Copy, Clone, Hash, PartialOrd, Ord)]
    #[cfi_encoding = "N5my_ns13TypedefAnonNsE"]
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=my_ns :: TypedefAnonNs")]
    pub struct TypedefAnonNs(::ffi_11::c_uint);
    impl TypedefAnonNs {
        pub const kTypedefAnonNs: TypedefAnonNs = TypedefAnonNs(::ffi_11::new_c_uint(0));
        pub const fn from_raw(value: ::ffi_11::c_uint) -> Self {
            Self(value)
        }
        pub const fn into_raw(self) -> ::ffi_11::c_uint {
            self.0
        }
    }
    impl From<::ffi_11::c_uint> for TypedefAnonNs {
        fn from(value: ::ffi_11::c_uint) -> TypedefAnonNs {
            TypedefAnonNs(value)
        }
    }
    impl From<TypedefAnonNs> for ::ffi_11::c_uint {
        fn from(value: TypedefAnonNs) -> ::ffi_11::c_uint {
            value.0
        }
    }

    pub const kTypedefAnonNs: ::ffi_11::c_uint = ::ffi_11::new_c_uint(0);
}

pub type TypedefAnonEnumAlias = crate::TypedefAnonEnum;

#[inline(always)]
pub fn consume_typedef_anon_enum_alias(e: crate::TypedefAnonEnumAlias) {
    unsafe { crate::detail::__rust_thunk___Z31consume_typedef_anon_enum_alias15TypedefAnonEnum(e) }
}

mod detail {
    #[allow(unused_imports)]
    use super::*;
    unsafe extern "C" {
        pub(crate) unsafe fn __rust_thunk___Z17pass_renamed_enum12EnumToRename(
            e: crate::RenamedEnum,
        ) -> crate::RenamedEnum;
        #[link_name = "_Z25consume_typedef_anon_enum15TypedefAnonEnum"]
        pub(crate) unsafe fn __rust_thunk___Z25consume_typedef_anon_enum15TypedefAnonEnum(
            e: crate::TypedefAnonEnum,
        );
        #[link_name = "_Z31consume_typedef_anon_enum_alias15TypedefAnonEnum"]
        pub(crate) unsafe fn __rust_thunk___Z31consume_typedef_anon_enum_alias15TypedefAnonEnum(
            e: crate::TypedefAnonEnumAlias,
        );
    }
}
