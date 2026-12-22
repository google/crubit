// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use leaf_cc_lib::crubit::{self, LeafCcEnum, LeafCcType, LeafCcTypeAlias, MoveOnlyCcType};

pub fn wrap(x: u8) -> LeafCcType {
    crubit::Wrap(x)
}
pub fn unwrap(x: LeafCcType) -> u8 {
    crubit::Unwrap(x)
}

pub fn wrap_enum(x: u8) -> LeafCcEnum {
    crubit::WrapEnum(x)
}
pub fn unwrap_enum(x: LeafCcEnum) -> u8 {
    crubit::UnwrapEnum(x)
}

pub use leaf_cc_lib::crubit::LeafCcTypeAlias as LeafCcTypeAlias2;
pub type LeafCcTypeAlias3 = LeafCcTypeAlias;

pub fn unwrap_move_only(x: MoveOnlyCcType) -> i32 {
    crubit::InspectMoveOnly(&x)
}

pub fn round_trip_move_only(x: MoveOnlyCcType) -> MoveOnlyCcType {
    x
}
