// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

extern crate rustc_middle;
extern crate rustc_span;

use crate::GenericArgs;
use crubit_attr::CrubitAttrs;
use rustc_middle::mir::Mutability;
use rustc_middle::ty::{self, AdtDef, Ty};
use rustc_span::Symbol;

/// Classification of `::ctor` wrapper ADTs (`RvalueReference` / `ByValue`).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum CtorWrapperKind {
    /// `::ctor::RvalueReference<'a, T>`.
    RvalueReference,
    /// `::ctor::ByValue<'a, T>`.
    ByValue,
}

/// Classification of supported `Box<...>` and `Pin<Box<...>>` ADT instantiations.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum BoxKind<'tcx> {
    /// `Box<T>` for sized `T`, formatted as `::rs::Box<T>`.
    Box { pointee: Ty<'tcx> },
    /// `Pin<Box<T>>` for sized `T`, formatted as `::rs::PinBox<T>`.
    PinBox { pointee: Ty<'tcx> },
    /// `Box<[T]>`, formatted as `::rs::SliceBox<T>`.
    SliceBox { element_ty: Ty<'tcx> },
    /// `Box<str>`, formatted as `::rs::StrBox`.
    StrBox,
}

/// Kind of Rust type that receives a C++ template specialization (`AdtTemplateSpecialization`).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum SpecializableKind<'tcx> {
    /// `core::option::Option<T>`.
    Option { some_ty: Ty<'tcx> },
    /// `core::result::Result<T, E>`.
    Result { ok_ty: Ty<'tcx>, err_ty: Ty<'tcx> },
    /// `alloc::vec::Vec<T>`.
    Vec { element_ty: Ty<'tcx> },
    /// Non-empty tuple `(T1, ...)`.
    Tuple { types: &'tcx ty::List<Ty<'tcx>> },
    /// A user-defined generic ADT with non-lifetime generics, no `cpp_type` annotation, and
    /// `generics` enabled for its canonical crate.
    UserDefined { adt: AdtDef<'tcx>, substs: GenericArgs<'tcx> },
}

/// Classification of an ADT instantiation (`TyKind::Adt`) that does not receive a C++ template
/// specialization.
#[derive(Clone, Debug, PartialEq)]
pub enum AdtCategory<'tcx> {
    /// `::ctor::RvalueReference<'a, T>` or `::ctor::ByValue<'a, T>`.
    CtorWrapper { kind: CtorWrapperKind, region: ty::Region<'tcx>, referent: Ty<'tcx> },
    /// `core::ptr::NonNull<T>`.
    NonNull { pointee: Ty<'tcx> },
    /// `core::pin::Pin<&T>` or `core::pin::Pin<&mut T>`.
    PinRef { region: ty::Region<'tcx>, referent: Ty<'tcx>, mutability: Mutability, inner: Ty<'tcx> },
    /// `Box<T>`, `Pin<Box<T>>`, `Box<[T]>`, or `Box<str>`.
    Box(BoxKind<'tcx>),
    /// A `Box<U>` for unsized `U` other than `[T]` and `str`; it has no `rs::` template and gets
    /// no bindings.
    UnsizedBox { pointee: Ty<'tcx> },
    /// Any other `core::pin::Pin<P>` (for example `Pin<unique_ptr<T>>` or `Pin<Box<[T]>>`).
    OtherPin { inner: Ty<'tcx> },
    /// `cc_std::coproduct::Coproduct<H, T>`.
    Coproduct { head_and_tail: Option<(Ty<'tcx>, Ty<'tcx>)> },
    /// `cc_std::coproduct::CNil`.
    CNil,
    /// ADT annotated with `#[crubit_annotate::cpp_type = ...]` (layout-equivalent,
    /// convertible/bridged, or imported C++ type).
    CppType { cpp_type: Symbol, attrs: CrubitAttrs },
    /// Any other ADT (non-generic, lifetime-only generic, or generic with `generics` disabled).
    Other,
}

/// Top-level classification of a Rust `Ty`, independent of `TypeLocation`.
#[derive(Clone, Debug, PartialEq)]
pub enum TyCategory<'tcx> {
    /// Has (or tries to have) a C++ template specialization, e.g. `rs::Option<T>`.
    ///
    /// Use `BindingsGenerator::template_specialization` to parse the specialization when needed;
    /// classification itself does not trigger specialization parsing.
    Specialized { kind: SpecializableKind<'tcx> },
    /// Any other ADT; `adt`/`substs` held once for formatting by path.
    Adt { adt: AdtDef<'tcx>, substs: GenericArgs<'tcx>, category: AdtCategory<'tcx> },
    /// The empty tuple `()`, which has no template specialization.
    Unit,
    /// Primitives, references, raw and fn pointers, arrays, slices, `!`, ...
    Other,
}

impl<'tcx> TyCategory<'tcx> {
    /// The ADT category, for types classified as [`TyCategory::Adt`].
    pub fn adt_category(&self) -> Option<&AdtCategory<'tcx>> {
        match self {
            Self::Adt { category, .. } => Some(category),
            Self::Specialized { .. } | Self::Unit | Self::Other => None,
        }
    }

    /// The specializable kind, for types classified as [`TyCategory::Specialized`].
    pub fn specializable_kind(&self) -> Option<&SpecializableKind<'tcx>> {
        match self {
            Self::Specialized { kind } => Some(kind),
            Self::Adt { .. } | Self::Unit | Self::Other => None,
        }
    }

    pub fn is_tuple(&self) -> bool {
        matches!(self, Self::Unit | Self::Specialized { kind: SpecializableKind::Tuple { .. }, .. })
    }
}
