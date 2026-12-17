// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
#![feature(rustc_private)]

extern crate rustc_abi;
extern crate rustc_driver;
extern crate rustc_middle;

pub mod code_snippet;

mod adt_core_bindings;
pub use adt_core_bindings::{
    AdtCoreBindings, CopyCodegenStyle, CoreBindingsCommon, MoveCodegenStyle,
};
mod db;
pub use code_gen_utils::is_cpp_pointer_type;
pub use db::{BindingsGenerator, CppTypeSpecialization, RefTraitImpls};
mod fully_qualified_name;
pub use fully_qualified_name::{
    cpp_ns_qualifier_for_mod_path, rename_c_stdlib_functions, rename_clang_builtin_macros,
    CrateOwnershipRank, CratePublicPaths, ExportedPath, FullyQualifiedName, MergedPublicPaths,
    UnqualifiedName,
};
mod include_guard;
pub use include_guard::IncludeGuard;
mod static_method_mode;
pub use static_method_mode::StaticMethodMode;
mod ty_category;
pub use ty_category::{AdtCategory, BoxKind, CtorWrapperKind, SpecializableKind, TyCategory};
mod type_location;
pub use type_location::TypeLocation;

rustversion::select! {
    before(2026-10-31) => {
        pub type GenericArgs<'tcx> = rustc_middle::ty::GenericArgsRef<'tcx>;
    }
    _ => {
        pub type GenericArgs<'tcx> = rustc_middle::ty::GenericArgs<'tcx>;
    }
}

pub fn empty_generic_args<'tcx>() -> GenericArgs<'tcx> {
    rustversion::select! {
        before(2026-10-31) => rustc_middle::ty::List::empty(),
        _ => rustc_middle::ty::GenericArgs::empty(),
    }
}

/// Returns `ty.kind()` by value across Rust toolchains before and since 2026-12-09
/// (rust-lang/rust#165845 changed `Ty::kind` from `&'tcx TyKind<'tcx>` to `TyKind<'tcx>`).
pub fn ty_kind<'tcx>(ty: rustc_middle::ty::Ty<'tcx>) -> rustc_middle::ty::TyKind<'tcx> {
    rustversion::select! {
        before(2026-12-09) => *ty.kind(),
        _ => ty.kind(),
    }
}

// rust-lang/rust#167137 changed how `rustc_abi` represents the signedness of an integer (in
// `Primitive::Int`, `IntegerType`, and `IntegerExt::to_ty`) from `bool` (`true` for signed) to
// `rustc_abi::Signedness`.
rustversion::select! {
    before(2026-12-11) => {
        pub type Signedness = bool;
    }
    _ => {
        pub type Signedness = rustc_abi::Signedness;
    }
}

/// Converts `signed` to the [`Signedness`] of the current Rust toolchain.
pub fn to_signedness(signed: bool) -> Signedness {
    rustversion::select! {
        before(2026-12-11) => signed,
        _ => match signed {
            true => rustc_abi::Signedness::Signed,
            false => rustc_abi::Signedness::Unsigned,
        },
    }
}

/// Returns whether `signedness` is signed. This is the inverse of [`to_signedness`].
pub fn is_signed(signedness: Signedness) -> bool {
    rustversion::select! {
        before(2026-12-11) => signedness,
        _ => signedness.is_signed(),
    }
}
