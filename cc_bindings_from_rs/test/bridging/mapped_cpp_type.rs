// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use crubit_annotate::{cpp_layout_equivalent, must_bind};

#[cpp_layout_equivalent(
    cpp_type = "mapped_cpp_type::MappedCppType",
    include_path = "cc_bindings_from_rs/test/bridging/mapped_cpp_type_def.h"
)]
#[repr(C)]
pub struct MappedCppType(pub i32);

impl core::cmp::PartialEq for MappedCppType {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}

impl core::cmp::Eq for MappedCppType {}

impl core::fmt::Debug for MappedCppType {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "MappedCppType({})", self.0)
    }
}

#[cpp_layout_equivalent(
    cpp_type = "mapped_cpp_type::GenericMappedCppType<{T}>",
    include_path = "cc_bindings_from_rs/test/bridging/mapped_cpp_type_def.h"
)]
#[repr(C)]
pub struct GenericMappedCppType<T>(pub T);

impl<T: PartialEq> core::cmp::PartialEq for GenericMappedCppType<T> {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}

impl<T: Eq> core::cmp::Eq for GenericMappedCppType<T> {}

pub fn create_generic_mapped_cpp_type(x: i32) -> GenericMappedCppType<i32> {
    GenericMappedCppType(x)
}

#[cpp_layout_equivalent(
    cpp_type = "mapped_cpp_type::UnmovableMappedCppType",
    include_path = "cc_bindings_from_rs/test/bridging/mapped_cpp_type_def.h"
)]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: derive_rust_movable=")]
#[repr(C)]
pub struct UnmovableMappedCppType(pub i32);

impl Drop for UnmovableMappedCppType {
    fn drop(&mut self) {}
}

#[must_bind]
pub fn create_unmovable_mapped_cpp_type(x: i32) -> UnmovableMappedCppType {
    UnmovableMappedCppType(x)
}

#[must_bind]
pub fn take_unmovable_mapped_cpp_type(x: UnmovableMappedCppType) -> i32 {
    x.0
}

#[derive(Clone, Copy)]
pub struct ScalarTag {
    _unused: u8,
}

#[cpp_layout_equivalent(
    cpp_type = "mapped_cpp_type::TransparentScalarWrapper<{Tag}, {T}>",
    include_path = "cc_bindings_from_rs/test/bridging/mapped_cpp_type_def.h"
)]
#[repr(transparent)]
pub struct TransparentScalarWrapper<Tag, T>(pub T, core::marker::PhantomData<Tag>);

impl<Tag, T: Copy> Copy for TransparentScalarWrapper<Tag, T> {}

impl<Tag, T: Copy> Clone for TransparentScalarWrapper<Tag, T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<Tag, T: Default> Default for TransparentScalarWrapper<Tag, T> {
    fn default() -> Self {
        Self(T::default(), core::marker::PhantomData)
    }
}

#[must_bind]
pub const TRANSPARENT_U8_CONST: TransparentScalarWrapper<ScalarTag, u8> =
    TransparentScalarWrapper(127, core::marker::PhantomData);

#[must_bind]
pub const TRANSPARENT_I32_CONST: TransparentScalarWrapper<ScalarTag, i32> =
    TransparentScalarWrapper(-42, core::marker::PhantomData);

#[must_bind]
pub const TRANSPARENT_BOOL_CONST: TransparentScalarWrapper<ScalarTag, bool> =
    TransparentScalarWrapper(true, core::marker::PhantomData);

#[must_bind]
pub const TRANSPARENT_F32_CONST: TransparentScalarWrapper<ScalarTag, f32> =
    TransparentScalarWrapper(1.5, core::marker::PhantomData);

#[must_bind]
pub const TRANSPARENT_F64_CONST: TransparentScalarWrapper<ScalarTag, f64> =
    TransparentScalarWrapper(-2.5, core::marker::PhantomData);

pub struct TransparentAggregate {
    pub wrapper: TransparentScalarWrapper<ScalarTag, i32>,
    pub other: i32,
}

#[must_bind]
pub const TRANSPARENT_AGGREGATE_CONST: TransparentAggregate =
    TransparentAggregate { wrapper: TRANSPARENT_I32_CONST, other: 7 };

#[must_bind]
pub const TRANSPARENT_ARRAY_CONST: [TransparentScalarWrapper<ScalarTag, u8>; 2] =
    [TRANSPARENT_U8_CONST, TransparentScalarWrapper(3, core::marker::PhantomData)];

/// Not bound, because the C++ type's field is not named `__field0`. If it were, the generated
/// header would not compile.
pub const REPR_C_CONST: MappedCppType = MappedCppType(1);
