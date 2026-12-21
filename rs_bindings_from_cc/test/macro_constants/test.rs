// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use googletest::{expect_eq, expect_true, gtest};

/// `expect_eq!` requires both sides to have the same type, so this checks that typed constants
/// have the same types as in C++, and that untyped constants fit in them.
#[gtest]
fn test_values_match_cc() {
    expect_eq!(macro_constants::INT_CONSTANT!(), macro_constants::IntConstant());
    expect_eq!(
        macro_constants::REFERS_TO_OTHER_CONSTANT!(),
        macro_constants::RefersToOtherConstant()
    );
    expect_eq!(
        macro_constants::REFERS_TO_DEPENDENCY_CONSTANT!(),
        macro_constants::RefersToDependencyConstant()
    );
    expect_eq!(macro_constants::REFERS_TO_UNEXPANDED_DEPENDENCY_CONSTANT!(), 101);
    expect_eq!(macro_constants::UNSIGNED_CONSTANT!(), macro_constants::UnsignedConstant());
    expect_eq!(
        macro_constants::REFERS_TO_UNSIGNED_CONSTANT!(),
        macro_constants::RefersToUnsignedConstant()
    );
    expect_eq!(macro_constants::LONG_LONG_CONSTANT!(), macro_constants::LongLongConstant());
    expect_eq!(macro_constants::HEX_CONSTANT!(), macro_constants::HexConstant());
    expect_eq!(macro_constants::SHIFTED_CONSTANT!(), macro_constants::ShiftedConstant());
    expect_eq!(macro_constants::BITWISE_CONSTANT!(), macro_constants::BitwiseConstant());
    expect_eq!(macro_constants::CONDITIONAL_CONSTANT!(), macro_constants::ConditionalConstant());
    expect_eq!(macro_constants::BOOL_CONSTANT!(), macro_constants::BoolConstant());
    // `ffi_11::c_char` isn't a primitive type, so an untyped literal can't have its type.
    expect_eq!(
        ffi_11::new_c_char(macro_constants::CHAR_CONSTANT!()),
        macro_constants::CharConstant()
    );
    expect_eq!(macro_constants::CAST_CONSTANT!(), macro_constants::CastConstant());
    expect_eq!(macro_constants::STATIC_CAST_CONSTANT!(), macro_constants::StaticCastConstant());
    expect_eq!(
        macro_constants::CAST_FROM_UNEXPANDED_DEP_MACRO!(),
        ::ffi_11::new_c_longlong(0x10000)
    );
    expect_eq!(
        macro_constants::STRING_CONSTANT!().len(),
        macro_constants::StringConstantLength() as usize
    );
    expect_eq!(
        macro_constants::LONG_STRING_CONSTANT!().len(),
        macro_constants::LongStringConstantLength() as usize
    );
    // The floating-point values must be bitwise identical. Untyped macros need a type to call
    // methods on them.
    expect_eq!(
        f64::to_bits(macro_constants::DOUBLE_CONSTANT!()),
        macro_constants::DoubleConstant().to_bits()
    );
    expect_eq!(
        macro_constants::FLOAT_CONSTANT!().to_bits(),
        macro_constants::FloatConstant().to_bits()
    );
    expect_eq!(
        macro_constants::INFINITE_CONSTANT!().to_bits(),
        macro_constants::InfiniteConstant().to_bits()
    );
    // Values in exponent notation must be exact, too.
    expect_eq!(
        f64::to_bits(macro_constants::LARGE_DOUBLE_CONSTANT!()),
        macro_constants::LargeDoubleConstant().to_bits()
    );
    expect_eq!(
        macro_constants::TINY_FLOAT_CONSTANT!().to_bits(),
        macro_constants::TinyFloatConstant().to_bits()
    );
}

#[gtest]
fn test_textual_header_constant() {
    expect_eq!(macro_constants::TEXTUAL_HEADER_CONSTANT!(), 5);
}

fn take_i64(value: i64) -> i64 {
    value
}

fn take_usize(value: usize) -> usize {
    value
}

/// Untyped constants can be used as any integer type that their value fits in.
#[gtest]
fn test_untyped_constants() {
    // `INT_CONSTANT` and `HEX_CONSTANT` are an `int` and an `unsigned int` in C++.
    expect_eq!(take_i64(macro_constants::INT_CONSTANT!()), 4);
    expect_eq!(take_usize(macro_constants::INT_CONSTANT!()), 4);
    expect_eq!(take_i64(macro_constants::HEX_CONSTANT!()), 0xFFFFFFFF);
    let array = [0u8; macro_constants::INT_CONSTANT!()];
    expect_eq!(array.len(), 4);
    expect_true!(matches!(4u8, macro_constants::INT_CONSTANT!()));
}

/// Fails to compile unless `value` has type `T`.
fn assert_type<T>(_value: T) {}

/// Checks the value of each kind of literal, and the type of the typed ones. See
/// `macro_constants.h`.
#[gtest]
fn test_literal_types() {
    use ffi_11::{c_long, c_longlong, c_uint, c_ulong, c_ulonglong, new_c_char};

    // `expect_eq!` checks that the value matches C++ on every platform, and that the type matches
    // (for typed constants) or that the value fits in the C++ type (for untyped constants).
    expect_eq!(macro_constants::DECIMAL_INT_MAX!(), macro_constants::DECIMAL_INT_MAX_value());
    expect_eq!(
        macro_constants::DECIMAL_INT_MAX_PLUS_1!(),
        macro_constants::DECIMAL_INT_MAX_PLUS_1_value()
    );
    expect_eq!(macro_constants::DECIMAL_LLONG_MAX!(), macro_constants::DECIMAL_LLONG_MAX_value());
    expect_eq!(macro_constants::HEX_INT_MAX!(), macro_constants::HEX_INT_MAX_value());
    expect_eq!(macro_constants::HEX_UINT_MAX!(), macro_constants::HEX_UINT_MAX_value());
    expect_eq!(
        macro_constants::HEX_UINT_MAX_PLUS_1!(),
        macro_constants::HEX_UINT_MAX_PLUS_1_value()
    );
    expect_eq!(macro_constants::HEX_LLONG_MAX!(), macro_constants::HEX_LLONG_MAX_value());
    expect_eq!(macro_constants::HEX_ULLONG_MAX!(), macro_constants::HEX_ULLONG_MAX_value());
    expect_eq!(macro_constants::OCTAL_INT_MAX!(), macro_constants::OCTAL_INT_MAX_value());
    expect_eq!(macro_constants::OCTAL_UINT_MAX!(), macro_constants::OCTAL_UINT_MAX_value());
    expect_eq!(macro_constants::OCTAL_ULLONG_MAX!(), macro_constants::OCTAL_ULLONG_MAX_value());
    expect_eq!(macro_constants::BINARY_INT_MAX!(), macro_constants::BINARY_INT_MAX_value());
    expect_eq!(macro_constants::BINARY_UINT_MAX!(), macro_constants::BINARY_UINT_MAX_value());
    expect_eq!(macro_constants::DECIMAL_U!(), macro_constants::DECIMAL_U_value());
    expect_eq!(
        macro_constants::DECIMAL_U_UINT_MAX_PLUS_1!(),
        macro_constants::DECIMAL_U_UINT_MAX_PLUS_1_value()
    );
    expect_eq!(macro_constants::HEX_U!(), macro_constants::HEX_U_value());
    expect_eq!(macro_constants::DECIMAL_L!(), macro_constants::DECIMAL_L_value());
    expect_eq!(
        macro_constants::DECIMAL_L_INT_MAX_PLUS_1!(),
        macro_constants::DECIMAL_L_INT_MAX_PLUS_1_value()
    );
    expect_eq!(macro_constants::HEX_L_UINT_MAX!(), macro_constants::HEX_L_UINT_MAX_value());
    expect_eq!(macro_constants::HEX_L_ULLONG_MAX!(), macro_constants::HEX_L_ULLONG_MAX_value());
    expect_eq!(macro_constants::DECIMAL_UL!(), macro_constants::DECIMAL_UL_value());
    expect_eq!(macro_constants::DECIMAL_LU!(), macro_constants::DECIMAL_LU_value());
    expect_eq!(
        macro_constants::DECIMAL_UL_UINT_MAX_PLUS_1!(),
        macro_constants::DECIMAL_UL_UINT_MAX_PLUS_1_value()
    );
    expect_eq!(macro_constants::DECIMAL_LL!(), macro_constants::DECIMAL_LL_value());
    expect_eq!(
        macro_constants::DECIMAL_LL_LLONG_MAX!(),
        macro_constants::DECIMAL_LL_LLONG_MAX_value()
    );
    expect_eq!(macro_constants::HEX_LL_ULLONG_MAX!(), macro_constants::HEX_LL_ULLONG_MAX_value());
    expect_eq!(macro_constants::DECIMAL_ULL!(), macro_constants::DECIMAL_ULL_value());
    expect_eq!(macro_constants::DECIMAL_LLU!(), macro_constants::DECIMAL_LLU_value());
    expect_eq!(new_c_char(macro_constants::CHAR_LITERAL!()), macro_constants::CHAR_LITERAL_value());
    expect_eq!(macro_constants::CHAR16_LITERAL!(), macro_constants::CHAR16_LITERAL_value());
    expect_eq!(macro_constants::CHAR32_LITERAL!(), macro_constants::CHAR32_LITERAL_value());
    expect_eq!(macro_constants::TRUE_LITERAL!(), macro_constants::TRUE_LITERAL_value());
    expect_eq!(macro_constants::FALSE_LITERAL!(), macro_constants::FALSE_LITERAL_value());

    // The types of the typed constants: those with a suffix, prefixed character literals, and
    // booleans.
    assert_type::<c_uint>(macro_constants::DECIMAL_U!());
    // The suffix is in a nested macro.
    assert_type::<c_uint>(macro_constants::REFERS_TO_UNSIGNED_CONSTANT!());
    assert_type::<c_uint>(macro_constants::HEX_U!());
    assert_type::<c_long>(macro_constants::DECIMAL_L!());
    assert_type::<c_ulong>(macro_constants::DECIMAL_UL!());
    assert_type::<c_ulong>(macro_constants::DECIMAL_LU!());
    assert_type::<c_longlong>(macro_constants::DECIMAL_LL!());
    assert_type::<c_longlong>(macro_constants::DECIMAL_LL_LLONG_MAX!());
    // To be compatible with MSVC, Clang makes hexadecimal `ll` literals signed on
    // Windows, even if they don't fit.
    #[cfg(not(windows))]
    assert_type::<c_ulonglong>(macro_constants::HEX_LL_ULLONG_MAX!());
    #[cfg(windows)]
    assert_type::<c_longlong>(macro_constants::HEX_LL_ULLONG_MAX!());
    assert_type::<c_ulonglong>(macro_constants::DECIMAL_ULL!());
    assert_type::<c_ulonglong>(macro_constants::DECIMAL_LLU!());
    assert_type::<u16>(macro_constants::CHAR16_LITERAL!());
    assert_type::<u32>(macro_constants::CHAR32_LITERAL!());
    assert_type::<bool>(macro_constants::TRUE_LITERAL!());
    assert_type::<bool>(macro_constants::FALSE_LITERAL!());
    // An `f` suffix makes a floating-point macro typed, and infinities are always typed.
    assert_type::<f32>(macro_constants::FLOAT_CONSTANT!());
    assert_type::<f32>(macro_constants::TINY_FLOAT_CONSTANT!());
    assert_type::<f64>(macro_constants::INFINITE_CONSTANT!());
    // Untyped floating-point macros can be used as either type.
    let _: f32 = macro_constants::DOUBLE_CONSTANT!();
    let _: f64 = macro_constants::DOUBLE_CONSTANT!();
    #[cfg(all(target_pointer_width = "64", not(windows)))]
    {
        // `long` is 64 bits.
        assert_type::<c_ulong>(macro_constants::DECIMAL_U_UINT_MAX_PLUS_1!());
        assert_type::<c_long>(macro_constants::DECIMAL_L_INT_MAX_PLUS_1!());
        assert_type::<c_long>(macro_constants::HEX_L_UINT_MAX!());
        assert_type::<c_ulong>(macro_constants::HEX_L_ULLONG_MAX!());
        assert_type::<c_ulong>(macro_constants::DECIMAL_UL_UINT_MAX_PLUS_1!());
    }
    #[cfg(not(all(target_pointer_width = "64", not(windows))))]
    {
        // `long` is 32 bits.
        assert_type::<c_ulonglong>(macro_constants::DECIMAL_U_UINT_MAX_PLUS_1!());
        assert_type::<c_longlong>(macro_constants::DECIMAL_L_INT_MAX_PLUS_1!());
        assert_type::<c_ulong>(macro_constants::HEX_L_UINT_MAX!());
        assert_type::<c_ulonglong>(macro_constants::HEX_L_ULLONG_MAX!());
        assert_type::<c_ulonglong>(macro_constants::DECIMAL_UL_UINT_MAX_PLUS_1!());
    }
}

#[gtest]
fn test_strings() {
    let string: &'static str = macro_constants::STRING_CONSTANT!();
    expect_eq!(string, "hello, world");
    expect_eq!(macro_constants::LONG_STRING_CONSTANT!(), "0123456789abcdef".repeat(80));
}
