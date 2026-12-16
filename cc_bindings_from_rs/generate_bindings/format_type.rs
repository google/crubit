// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

//! Create the right string reprensentation of a type or an identifier.

#![feature(cfg_accessible)]
#![feature(rustc_private)]
#![feature(stmt_expr_attributes)]

extern crate rustc_abi;
#[rustversion::since(2026-09-27)]
extern crate rustc_attr_ir;
extern crate rustc_hir;
extern crate rustc_middle;
extern crate rustc_span;

use arc_anyhow::{Context, Result};
use code_gen_utils::{CcInclude, NamespaceQualifier};
use crubit_abi_type::CrubitAbiType;
use crubit_attr::{CppConvertibleAttrs, CppLayoutEquivalentAttrs};
use crubit_feature::CrubitFeature;
use database::code_snippet::{
    CcPrerequisites, CcSnippet, CcSnippets, CrubitAbiTypeWithCcPrereqs, FormattedCcType,
    TemplateSpecialization,
};
use database::{
    is_signed, rename_c_stdlib_functions, rename_clang_builtin_macros, to_signedness, ty_kind,
    AdtCategory, BoxKind, CtorWrapperKind, SpecializableKind, TyCategory, TypeLocation,
};
use database::{BindingsGenerator, GenericArgs};
use error_report::{anyhow, bail, ensure};
use itertools::Itertools;
use proc_macro2::{Ident, Literal, TokenStream};
use query_compiler::{
    as_ref_or_pinned_ref, get_layout, has_pointer_abi, is_c_abi_compatible_by_value,
    is_support_crate_item, matches_qualified_name, normalize_ty, should_receive_bindings,
    SUPPORT_CRATE_NAMES,
};
use quote::{format_ident, quote};
use rustc_abi::{AddressSpace, BackendRepr, HasDataLayout, Integer, Primitive, Scalar};
use rustc_middle::mir::Mutability;
use rustc_middle::ty::layout::IntegerExt;
use rustc_middle::ty::{self, AdtDef, GenericArg, Ty, TyCtxt, TypeSuperFoldable, TypeVisitableExt};
use rustc_span::def_id::{CrateNum, DefId};
use rustc_span::symbol::{sym, Symbol};
use std::borrow::Cow;
use std::collections::BTreeSet;
use std::rc::Rc;

rustversion::select! {
    before(2026-08-09) => {
        use rustc_hir::lang_items::LangItem;
    }
    before(2026-09-27) => {
        use rustc_hir::attrs::lang_items::LangItem;
    }
    _ => {
        use rustc_attr_ir::lang_items::LangItem;
    }
}

#[rustversion::since(2026-07-31)]
#[rustversion::before(2026-09-05)]
#[allow(unused_imports)]
use rustc_middle::ty::RegionExt as _;

#[cfg_accessible(rustc_middle::ty::RegionUtilitiesExt)]
use rustc_middle::ty::RegionUtilitiesExt as _;

/// Returns true if `did` is the `unique_ptr` struct (e.g. `cc_std::std::unique_ptr`).
fn is_unique_ptr(db: &BindingsGenerator<'_>, did: DefId) -> bool {
    let tcx = db.tcx();
    if tcx.item_name(did).as_str() != "unique_ptr" {
        return false;
    }
    matches_qualified_name(db, did, &["cc_std", "std", "unique_ptr"])
        || matches_qualified_name(db, did, &["cpp_std", "std", "unique_ptr"])
        || matches_qualified_name(db, did, &["cc_std_impl", "unique_ptr", "unique_ptr"])
        || matches_qualified_name(db, did, &["rust_out", "std", "unique_ptr"])
        || matches_qualified_name(db, did, &["rust_out", "unique_ptr"])
        || matches_qualified_name(db, did, &["unique_ptr", "unique_ptr"])
        || crubit_attr::get_attrs(tcx, did)
            .ok()
            .and_then(|attrs| attrs.cpp_type)
            .is_some_and(|cpp_type| cpp_type.as_str().contains("unique_ptr"))
}

/// Returns true if `did` is the Rust type for the C++ standard library's `std::vector`.
fn is_std_vector(db: &BindingsGenerator<'_>, did: DefId) -> bool {
    is_support_crate_item(db, did, "vector")
}

/// Implementation of `BindingsGenerator::supports_nullable_trait_id`.
///
/// Returns the `DefId` of the `cc_std::std::SupportsNullable` trait, or `None` if the support crate
/// is not loaded, in which case there are no smart pointers to format.
///
/// Returns an error if the support crate is loaded but does not define the trait: that means
/// Crubit and its support library are out of sync.
pub fn supports_nullable_trait_id(db: &BindingsGenerator<'_>) -> Result<Option<DefId>> {
    let tcx = db.tcx();
    if let Some(trait_id) = tcx
        .all_traits_including_private()
        .find(|&trait_id| is_support_crate_item(db, trait_id, "SupportsNullable"))
    {
        return Ok(Some(trait_id));
    }
    if let Some(&krate) = tcx
        .crates(())
        .iter()
        .find(|&&krate| SUPPORT_CRATE_NAMES.contains(&tcx.crate_name(krate).as_str()))
    {
        bail!(
            "crubit.rs-bug: the Crubit support crate `{}` is loaded but does not define the \
             `SupportsNullable` trait, this should never happen.",
            tcx.crate_name(krate)
        );
    }
    Ok(None)
}

/// Returns true if `ty` is a smart pointer that can be null, i.e. it implements
/// `cc_std::std::SupportsNullable` (`unique_ptr`, `virtual_unique_ptr`, and `shared_ptr`).
///
/// Such a pointer is non-null unless it is wrapped in `Nullable`.
fn is_smart_pointer<'tcx>(db: &BindingsGenerator<'tcx>, ty: Ty<'tcx>) -> Result<bool> {
    let Some(trait_id) = db.supports_nullable_trait_id()? else {
        return Ok(false);
    };
    Ok(db.does_type_implement_trait(ty, trait_id))
}

/// Returns true if `did` is `cc_std::std::Nullable`: a wrapper that supplies the nullability of
/// the smart pointer it wraps.
fn is_nullability_wrapper(db: &BindingsGenerator<'_>, did: DefId) -> bool {
    is_support_crate_item(db, did, "Nullable")
}

/// Implementation of `BindingsGenerator::delete_trait_id`.
///
/// Returns the `DefId` of the `operator::Delete` trait, if present in the crate graph.
pub fn delete_trait_id(db: &BindingsGenerator<'_>) -> Option<DefId> {
    let tcx = db.tcx();
    tcx.all_traits_including_private().find(|&trait_id| {
        if tcx.item_name(trait_id).as_str() != "Delete" {
            return false;
        }
        matches_qualified_name(db, trait_id, &["operator", "Delete"])
            || matches_qualified_name(db, trait_id, &["rust_out", "operator", "Delete"])
            || matches_qualified_name(db, trait_id, &["rust_out", "Delete"])
            || matches_qualified_name(db, trait_id, &["cc_std", "operator", "Delete"])
            || matches_qualified_name(db, trait_id, &["cc_std_impl", "operator", "Delete"])
    })
}

/// Returns true if `ty` implements the `Delete` trait (e.g., C++ types with virtual destructors or
/// overloaded operator delete).
fn does_type_implement_delete<'tcx>(db: &BindingsGenerator<'tcx>, ty: Ty<'tcx>) -> bool {
    let Some(delete_trait_id) = db.delete_trait_id() else {
        return false;
    };
    db.does_type_implement_trait(ty, delete_trait_id)
}

/// Implementation of `BindingsGenerator::proto_message_trait_id`.
///
/// Returns the `DefId` of the `::protobuf::Message` trait, if present in the crate graph.
pub fn proto_message_trait_id(db: &BindingsGenerator<'_>) -> Option<DefId> {
    let tcx = db.tcx();
    tcx.all_traits_including_private().find(|&trait_id| {
        // In Bazel and Cargo builds, the protobuf runtime crate name can vary
        // (e.g. `protobuf`, `protobuf_cpp`, `protobuf_upb`, or `protobuf_runtime`).
        // Matching `starts_with("protobuf")` ensures we match any of these variants.
        tcx.item_name(trait_id).as_str() == "Message"
            && tcx.crate_name(trait_id.krate).as_str().starts_with("protobuf")
    })
}

/// Implementation of `BindingsGenerator::is_proto_message`.
///
/// Returns true if `ty` implements the `::protobuf::Message` trait.
pub fn is_proto_message<'tcx>(db: &BindingsGenerator<'tcx>, ty: Ty<'tcx>) -> bool {
    let Some(message_trait_id) = db.proto_message_trait_id() else {
        return false;
    };
    db.does_type_implement_trait(ty, message_trait_id)
}

/// Returns true if `ty` is annotated with `cpp_thread_safe`.
fn is_cpp_thread_safe<'tcx>(db: &BindingsGenerator<'tcx>, ty: Ty<'tcx>) -> Result<bool> {
    let ty::TyKind::Adt(adt, _) = ty_kind(ty) else {
        return Ok(false);
    };
    Ok(crubit_attr::get_attrs(db.tcx(), adt.did())?.cpp_thread_safe)
}

fn format_non_owning_pointer_prefix<'tcx>(
    db: &BindingsGenerator<'tcx>,
    region: ty::Region<'tcx>,
    prereqs: &mut CcPrerequisites<'tcx>,
) -> TokenStream {
    let lifetime = format_region_as_cc_lifetime(db, region, prereqs);
    prereqs.includes.insert(db.support_header("annotations_internal.h"));
    quote! { * #lifetime crubit_nonnull }
}

/// Implementation of `BindingsGenerator::format_top_level_ns_for_crate`.
pub fn format_top_level_ns_for_crate(db: &BindingsGenerator<'_>, krate: CrateNum) -> Vec<Symbol> {
    let crate_name = db.tcx().crate_name(krate);
    if let Some(namespaces) = db.get_by_crate(&db.crate_name_to_namespace(), krate) {
        namespaces
            .split("::")
            .enumerate()
            .map(|(i, s)| {
                let s = rename_clang_builtin_macros(Rc::from(s));
                let s = if i == 0 { rename_c_stdlib_functions(s) } else { s };
                Symbol::intern(s.as_ref())
            })
            .collect()
    } else {
        let renamed = rename_clang_builtin_macros(Rc::from(crate_name.as_str()));
        let renamed = rename_c_stdlib_functions(renamed);
        vec![Symbol::intern(renamed.as_ref())]
    }
}

pub fn include_from_path(db: &BindingsGenerator<'_>, path: &str) -> CcInclude {
    code_gen_utils::include_from_path(db.crubit_support_path_format(), path)
}

/// Implementation of `BindingsGenerator::format_cc_ident`.
pub fn format_cc_ident_symbol(_db: &BindingsGenerator, ident: Symbol) -> Result<Ident> {
    format_cc_ident(ident.as_str())
}

/// Formats `ident` as a C++ identifier, appending `_` if it's reserved in C++.
pub fn format_cc_ident(ident: &str) -> Result<Ident> {
    code_gen_utils::format_cc_ident(code_gen_utils::unkeyword_cpp_ident(ident).as_ref())
}

pub fn get_cc_template_args(generics: &ty::Generics) -> Result<Vec<Ident>> {
    generics
        .own_params
        .iter()
        .enumerate()
        .filter_map(|(i, param)| match param.kind {
            ty::GenericParamDefKind::Type { .. } => {
                let param_name = format_cc_ident(param.name.as_str())
                    .unwrap_or_else(|_| format_ident!("T{}", i));
                Some(Ok(param_name))
            }
            ty::GenericParamDefKind::Const { .. } => {
                Some(Err(anyhow!("crubit.rs/errors/unsupported_type: `const`-generic ADTs are not supported yet (b/259749095)")))
            }
            ty::GenericParamDefKind::Lifetime => None,
        })
        .collect()
}

fn format_pointer_or_reference_ty_for_cc<'tcx>(
    db: &BindingsGenerator<'tcx>,
    pointee: Ty<'tcx>,
    mutability: Mutability,
    pointer_sigil: TokenStream,
) -> Result<CcSnippet<'tcx>> {
    let tcx = db.tcx();
    let const_qualifier = match mutability {
        Mutability::Mut => quote! {},
        Mutability::Not => quote! { const },
    };
    if pointee.is_c_void(tcx) {
        return Ok(CcSnippet {
            tokens: quote! { #const_qualifier void #pointer_sigil },
            ..Default::default()
        });
    }
    let mut snippet = db
        .format_ty_for_cc(pointee, TypeLocation::Other)?
        .map_snippets(|tokens| quote! { #tokens #const_qualifier #pointer_sigil });
    snippet.prereqs.move_defs_to_fwd_decls();
    Ok(snippet)
}

fn format_slice_ref_for_cc<'tcx>(
    db: &BindingsGenerator<'tcx>,
    element_ty: Ty<'tcx>,
    mutability: rustc_middle::mir::Mutability,
) -> Result<CcSnippet<'tcx>> {
    let mut snippet = db
        .format_ty_for_cc(element_ty, TypeLocation::Other)
        .with_context(|| {
            format!("Failed to format the element type of the slice type `{element_ty}`")
        })?
        .map_snippets(|tokens| {
            match mutability {
                Mutability::Mut => quote! { ::rs::SliceRef<#tokens> },
                Mutability::Not => {
                    // For immutable slices (`&[T]` or `*const [T]`), the elements of the slice
                    // must be const-qualified in C++.
                    match ty_kind(element_ty) {
                        ty::TyKind::RawPtr(..) | ty::TyKind::Ref(..) | ty::TyKind::FnPtr(..) => {
                            // For pointer/reference types (e.g., `*const c_void` formatted as
                            // `const void*`, or `*const i32` formatted
                            // as `::std::int32_t const *`), prepending
                            // `const` would result in invalid C++ with
                            // duplicate `const` declaration specifiers
                            // (e.g., `const const void*`) or incorrectly qualify the pointee
                            // instead of the pointer. Placing `const`
                            // after the pointer tokens (`#tokens const`)
                            // produces valid C++ types like `SliceRef<const void* const>` or
                            // `SliceRef<void* const>`.
                            quote! { ::rs::SliceRef<#tokens const> }
                        }
                        _ => {
                            // For non-pointer types, placing `const` before the type (`const
                            // #tokens`) produces the standard canonical
                            // formatting (e.g., `SliceRef<const
                            // uint8_t>`). Although we could always do east
                            // const, west const is considered better style so
                            // we prefer it when possible.
                            quote! { ::rs::SliceRef<const #tokens> }
                        }
                    }
                }
            }
        });
    snippet.prereqs.includes.insert(db.support_header("rs/slice_ref.h"));
    // Like a pointer, `rs::SliceRef<T>` only stores a `T*`, so `T` only needs to be
    // forward-declared. Requiring its definition can create a cycle when `T` refers back to the
    // type containing the slice, e.g. `enum Value { Dict(Dict) }` and
    // `struct Dict { values: &'static [(&'static str, Value)] }`.
    snippet.prereqs.forward_declare_type(element_ty);
    Ok(snippet)
}

/// Returns a CcSnippet referencing `::rs::StrRef` and its include path.
fn format_str_ref_for_cc<'tcx>(db: &BindingsGenerator<'tcx>) -> CcSnippet<'tcx> {
    CcSnippet::with_include(quote! { ::rs::StrRef }, db.support_header("rs/str_ref.h"))
}

fn format_transparent_pointee_or_reference_for_cc<'tcx>(
    db: &BindingsGenerator<'tcx>,
    referent_ty: Ty<'tcx>,
    mutability: rustc_middle::mir::Mutability,
    pointer_sigil: TokenStream,
) -> Option<CcSnippet<'tcx>> {
    let ty::TyKind::Adt(adt, substs) = ty_kind(referent_ty) else {
        return None;
    };

    if !matches_qualified_name(db, adt.did(), &["core", "mem", "maybe_uninit", "MaybeUninit"])
        || substs.len() != 1
    {
        return None;
    }

    let referent = substs[0].expect_ty();
    format_pointer_or_reference_ty_for_cc(db, referent, mutability, pointer_sigil).ok()
}

fn is_cpp_relocatable<'tcx>(db: &BindingsGenerator<'tcx>, ty: Ty<'tcx>) -> bool {
    if db.is_cpp_move_constructible(ty) || db.is_proto_message(ty) {
        return true;
    }
    if let TyCategory::Adt { substs, category: AdtCategory::CppType { attrs, .. }, .. } =
        db.classify_ty(ty)
    {
        return attrs.derive_rust_movable && substs.types().all(|t| is_cpp_relocatable(db, t));
    }
    db.is_bitwise_relocatable(ty)
}

fn requires_relocatable_in_cc(location: TypeLocation) -> bool {
    matches!(
        location,
        TypeLocation::FnParam { .. }
            | TypeLocation::FnReturn
            | TypeLocation::NestedBridgeable
            | TypeLocation::ClosureReturn
            | TypeLocation::IteratorItem
    )
}

fn ensure_cpp_relocatable_if_by_value<'tcx>(
    db: &BindingsGenerator<'tcx>,
    ty: Ty<'tcx>,
    location: TypeLocation,
) -> Result<()> {
    if requires_relocatable_in_cc(location)
        && !db.is_cpp_move_constructible(ty)
        && !db.is_bitwise_relocatable(ty)
        && !db.is_proto_message(ty)
    {
        bail!(
            "crubit.rs/errors/unsupported_type: Type `{ty}` cannot be passed or returned by value \
             because it is neither C++ move-constructible nor bitwise-relocatable"
        );
    }
    Ok(())
}

struct ExpandedCppType {
    tokens: TokenStream,
    /// Whether `adt` is a nullability wrapper (`Nullable<Ptr>`) whose inner `Ptr` formats as a
    /// top-level C++ pointer type.
    wrapper_inner_is_pointer: bool,
}

fn format_existing_cpp_type_with_placeholders<'tcx>(
    db: &BindingsGenerator<'tcx>,
    cpp_type_str: &str,
    adt: ty::AdtDef<'tcx>,
    substs: GenericArgs<'tcx>,
    prereqs: &mut CcPrerequisites<'tcx>,
    location: TypeLocation,
) -> Result<ExpandedCppType> {
    let tcx = db.tcx();
    let generics = tcx.generics_of(adt.did());
    let mut result_str = cpp_type_str.to_string();

    // Validate that all `{...}` placeholders match a generic parameter name.
    let mut start_idx = 0;
    while let Some(start) = cpp_type_str[start_idx..].find('{') {
        let absolute_start = start_idx + start;
        let Some(end) = cpp_type_str[absolute_start..].find('}') else {
            break;
        };
        let placeholder_name = &cpp_type_str[absolute_start + 1..absolute_start + end];
        let param_name = placeholder_name.strip_suffix("...").unwrap_or(placeholder_name);
        if !generics.own_params.iter().any(|p| p.name.as_str() == param_name) {
            db.fatal_errors().report(&format!(
                "`cpp_type` `{cpp_type_str}` is missing a generic parameter for `{{{placeholder_name}}}`",
            ));
            return Ok(ExpandedCppType { tokens: quote! {}, wrapper_inner_is_pointer: false });
        }
        start_idx = absolute_start + end + 1;
    }

    // If the bridged wrapper type itself is annotated with `cpp_move_constructible=`,
    // it means its C++ move constructor is unconditionally available (e.g. pointer/heap
    // wrappers like `std::unique_ptr<T>` and `std::vector<T>` only transfer internal
    // pointers upon move and never invoke `{T}`'s move constructor).
    let attrs = crubit_attr::get_attrs(tcx, adt.did()).ok();
    let is_unconditionally_cpp_movable =
        attrs.as_ref().is_some_and(|attrs| attrs.cpp_move_constructible);
    let is_derive_rust_movable = attrs.as_ref().is_some_and(|attrs| attrs.derive_rust_movable);
    let is_passed_by_value = matches!(
        location,
        TypeLocation::FnReturn | TypeLocation::FnParam { .. } | TypeLocation::NestedBridgeable
    );
    let is_wrapper = is_nullability_wrapper(db, adt.did());
    let mut wrapper_inner_is_pointer = false;

    for (param, subst) in generics.own_params.iter().zip(substs.iter()) {
        let ty::GenericArgKind::Type(ty) = subst.kind() else {
            continue;
        };
        let name = param.name.as_str();
        let splat_placeholder = format!("{{{name}...}}");
        let placeholder = format!("{{{name}}}");

        if result_str.contains(&splat_placeholder) {
            let elem_tys = unpack_variant_type_list(db, ty, &splat_placeholder)?;
            let mut formatted_elems = Vec::new();
            for elem_ty in elem_tys {
                let can_pass_type_arg = is_unconditionally_cpp_movable
                    || db.is_cpp_move_constructible(elem_ty)
                    || (is_derive_rust_movable && is_cpp_relocatable(db, elem_ty));
                if is_passed_by_value && !can_pass_type_arg {
                    bail!("crubit.rs/errors/unsupported_type: Bridged type `{}` cannot be passed by value because `{elem_ty}` is not C++ move-constructible.", tcx.def_path_str(adt.did()));
                }
                let formatted = format_ty_for_cc_impl(
                    db,
                    elem_ty,
                    TypeLocation::Other,
                    /* apply_default_nullability= */ true,
                )
                .map_err(|err| {
                    let err = err.to_string().replace('\n', "\n  ");
                    anyhow!("`{elem_ty}` has no layout-compatible C++ type, but is used as a generic parameter\n  {err}")
                })?;
                formatted_elems.push(formatted.into_tokens(prereqs).to_string());
            }
            result_str = result_str.replace(&splat_placeholder, &formatted_elems.join(", "));
            continue;
        }

        if !result_str.contains(&placeholder) {
            continue;
        }
        let can_pass_type_arg = is_unconditionally_cpp_movable
            || db.is_cpp_move_constructible(ty)
            || (is_derive_rust_movable && is_cpp_relocatable(db, ty));
        if is_passed_by_value && !can_pass_type_arg {
            bail!(
                "crubit.rs/errors/unsupported_type: Bridged type `{}` cannot be passed \
                 by value because `{ty}` is not C++ move-constructible. \
                 See crubit.rs/rust/movable_types for what types are C++ movable.",
                tcx.def_path_str(adt.did())
            );
        }
        // Inside `Nullable<Ptr>`, the wrapper's own `cpp_type` supplies the nullability
        // annotation, so `Ptr` must not get its default one.
        let formatted = format_ty_for_cc_impl(
            db,
            ty,
            TypeLocation::Other,
            /* apply_default_nullability= */ !is_wrapper,
        )
        .map_err(|err| {
            let err = err.to_string().replace('\n', "\n  ");
            anyhow!(
                "`{ty}` has no layout-compatible C++ type, but is used as a generic parameter\n  {err}"
            )
        })?;
        if is_wrapper {
            wrapper_inner_is_pointer = formatted.is_pointer;
        }
        let tokens = formatted.into_tokens(prereqs);
        result_str = result_str.replace(&placeholder, &tokens.to_string());
    }

    ensure!(
        !result_str.contains('{') && !result_str.contains('}'),
        "Failed to expand all placeholders in `cpp_type` `{cpp_type_str}`: `{result_str}`"
    );

    let tokens = result_str.parse::<TokenStream>().unwrap_or_else(|err| {
        db.fatal_errors().report(&format!(
            "Failed to parse `cpp_type` `{}` after placeholder expansion: {err}",
            result_str
        ));
        quote! {}
    });
    Ok(ExpandedCppType { tokens, wrapper_inner_is_pointer })
}

fn cstdint<'tcx>(tokens: TokenStream) -> CcSnippet<'tcx> {
    CcSnippet::with_include(tokens, CcInclude::cstdint())
}

fn format_int_ty_for_cc<'tcx>(
    tcx: TyCtxt<'tcx>,
    int_ty: ty::IntTy,
    location: TypeLocation,
) -> Result<CcSnippet<'tcx>> {
    match int_ty {
        ty::IntTy::I8 => Ok(cstdint(quote! { ::std::int8_t })),
        ty::IntTy::I16 => Ok(cstdint(quote! { ::std::int16_t })),
        ty::IntTy::I32 => Ok(cstdint(quote! { ::std::int32_t })),
        ty::IntTy::I64 => Ok(cstdint(quote! { ::std::int64_t })),
        ty::IntTy::Isize => {
            if matches!(location, TypeLocation::TemplateArg | TypeLocation::OptionArg) {
                let fixed_ty = tcx
                    .data_layout
                    .ptr_sized_integer()
                    .to_ty(tcx, to_signedness(/* signed= */ true));
                let ty::TyKind::Int(fixed_int) = ty_kind(fixed_ty) else { unreachable!() };
                format_int_ty_for_cc(tcx, fixed_int, location)
            } else {
                Ok(cstdint(quote! { ::std::intptr_t }))
            }
        }
        ty::IntTy::I128 => {
            // Note that "the alignment of Rust's {i,u}128 is unspecified and allowed to
            // change" according to
            // https://rust-lang.github.io/unsafe-code-guidelines/layout/scalars.html#fixed-width-integer-types
            //
            // TODO(b/254094650): Consider mapping this to Clang's (and GCC's) `__int128`
            // or to `absl::in128`.
            bail!("C++ doesn't have a standard equivalent of `i128` (b/254094650)")
        }
    }
}

fn format_uint_ty_for_cc<'tcx>(
    tcx: TyCtxt<'tcx>,
    uint_ty: ty::UintTy,
    location: TypeLocation,
) -> Result<CcSnippet<'tcx>> {
    match uint_ty {
        ty::UintTy::U8 => Ok(cstdint(quote! { ::std::uint8_t })),
        ty::UintTy::U16 => Ok(cstdint(quote! { ::std::uint16_t })),
        ty::UintTy::U32 => Ok(cstdint(quote! { ::std::uint32_t })),
        ty::UintTy::U64 => Ok(cstdint(quote! { ::std::uint64_t })),
        ty::UintTy::Usize => {
            if matches!(location, TypeLocation::TemplateArg | TypeLocation::OptionArg) {
                let fixed_ty = tcx
                    .data_layout
                    .ptr_sized_integer()
                    .to_ty(tcx, to_signedness(/* signed= */ false));
                let ty::TyKind::Uint(fixed_uint) = ty_kind(fixed_ty) else { unreachable!() };
                format_uint_ty_for_cc(tcx, fixed_uint, location)
            } else {
                Ok(cstdint(quote! { ::std::uintptr_t }))
            }
        }
        ty::UintTy::U128 => {
            // Note that "the alignment of Rust's {i,u}128 is unspecified and allowed to
            // change" according to
            // https://rust-lang.github.io/unsafe-code-guidelines/layout/scalars.html#fixed-width-integer-types
            //
            // TODO(b/254094650): Consider mapping this to Clang's (and GCC's) `__int128`
            // or to `absl::in128`.
            bail!("C++ doesn't have a standard equivalent of `u128` (b/254094650)")
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CallableKind {
    FnRef,
    FnMutRef,
    FnBox,
    FnMutBox,
    FnOnceBox,
}

impl CallableKind {
    pub fn is_owning(&self) -> bool {
        matches!(self, CallableKind::FnBox | CallableKind::FnMutBox | CallableKind::FnOnceBox)
    }
}

pub struct CallableInfo<'tcx> {
    pub kind: CallableKind,
    pub param_tys: Vec<Ty<'tcx>>,
    pub return_ty: Ty<'tcx>,
}

fn escaping_bound_vars_err<'tcx>(tcx: TyCtxt<'tcx>, kind_str: &str, ty: Ty<'tcx>) -> String {
    let vars: BTreeSet<String> = ty
        .walk()
        .filter_map(|arg| match arg.kind() {
            ty::GenericArgKind::Lifetime(r) if r.has_escaping_bound_vars() => {
                Some(r.get_name(tcx).map(|s| s.to_string()).unwrap_or_else(|| format!("{r}")))
            }
            ty::GenericArgKind::Type(t) if matches!(ty_kind(t), ty::TyKind::Bound(..)) => {
                Some(format!("{t}"))
            }
            _ => None,
        })
        .collect();
    let vars_desc = if vars.is_empty() {
        String::new()
    } else {
        format!(": {}", vars.iter().format_with(", ", |v, f| f(&format_args!("`{v}`"))))
    };
    format!(
        "Callable {kind_str} type `{ty}` references lifetimes or types that are bound at the function level{vars_desc}"
    )
}

enum DynReceiver {
    Bare,
    Ref(Mutability),
    Box,
}

fn extract_dyn_trait_preds<'tcx>(
    tcx: TyCtxt<'tcx>,
    ty: Ty<'tcx>,
) -> Option<(DynReceiver, &'tcx ty::List<ty::PolyExistentialPredicate<'tcx>>)> {
    match ty_kind(ty) {
        ty::TyKind::Dynamic(preds, _) => Some((DynReceiver::Bare, preds)),
        ty::TyKind::Ref(_, referent, mutability) => match ty_kind(referent) {
            ty::TyKind::Dynamic(preds, _) => Some((DynReceiver::Ref(mutability), preds)),
            _ => None,
        },
        ty::TyKind::Adt(adt, substs) if tcx.is_lang_item(adt.did(), LangItem::OwnedBox) => {
            substs.first().and_then(|a| a.as_type()).and_then(|referent| match ty_kind(referent) {
                ty::TyKind::Dynamic(preds, _) => Some((DynReceiver::Box, preds)),
                _ => None,
            })
        }
        _ => None,
    }
}

/// Returns the kind and the argument tuple type of `&dyn Fn*`, `&mut dyn FnMut`, or
/// `Box<dyn Fn*>`.
fn dyn_callable_kind_and_args<'tcx>(
    tcx: TyCtxt<'tcx>,
    ty: Ty<'tcx>,
) -> Option<(CallableKind, Ty<'tcx>)> {
    let (receiver, preds) = extract_dyn_trait_preds(tcx, ty)?;
    let principal = preds.principal()?;
    let closure_kind = tcx.fn_trait_kind_from_def_id(principal.skip_binder().def_id)?;
    let kind = match (receiver, closure_kind) {
        (DynReceiver::Ref(Mutability::Not), ty::ClosureKind::Fn) => CallableKind::FnRef,
        (DynReceiver::Ref(Mutability::Mut), ty::ClosureKind::FnMut) => CallableKind::FnMutRef,
        (DynReceiver::Box, ty::ClosureKind::Fn) => CallableKind::FnBox,
        (DynReceiver::Box, ty::ClosureKind::FnMut) => CallableKind::FnMutBox,
        (DynReceiver::Box, ty::ClosureKind::FnOnce) => CallableKind::FnOnceBox,
        _ => return None,
    };

    // Higher-ranked trait bounds (e.g. `for<'a> Fn(&'a str)`) have bound lifetime variables
    // attached to the trait binder (`principal.bound_vars()`). We instantiate any late-bound
    // regions with `'static` to inspect and format their types.
    let existential_trait_ref =
        tcx.instantiate_bound_regions_uncached(principal, |_| tcx.lifetimes.re_static);
    Some((kind, existential_trait_ref.args.type_at(0)))
}

/// Returns the kind and the argument tuple type of a return-position `impl Fn*(Args...) -> R`
/// or `Box<impl Fn*(Args...) -> R>`.
///
/// The caller owns the returned value, so it is treated like the corresponding `Box<dyn Fn*>`.
/// A `Box<F>` implements the same `Fn*` traits as `F`.
fn opaque_callable_kind_and_args<'tcx>(
    tcx: TyCtxt<'tcx>,
    ty: Ty<'tcx>,
) -> Option<(CallableKind, Ty<'tcx>)> {
    let alias_ty = ty_as_alias_ty(ty.boxed_ty().unwrap_or(ty))?;
    let alias_def_id = alias_ty_as_opaque_def_id(tcx, alias_ty)?;
    tcx.explicit_item_bounds(alias_def_id).iter_instantiated_copied(tcx, alias_ty.args).find_map(
        |unnorm| {
            let (predicate, _span) = normalize_ty(tcx, tcx.param_env(alias_def_id), unnorm);
            // As for `dyn Fn*`, instantiate higher-ranked lifetimes with `'static`.
            let ty::ClauseKind::Trait(trait_predicate) = tcx
                .instantiate_bound_regions_uncached(predicate.kind(), |_| tcx.lifetimes.re_static)
            else {
                return None;
            };
            let kind = match tcx.fn_trait_kind_from_def_id(trait_predicate.def_id())? {
                ty::ClosureKind::Fn => CallableKind::FnBox,
                ty::ClosureKind::FnMut => CallableKind::FnMutBox,
                ty::ClosureKind::FnOnce => CallableKind::FnOnceBox,
            };
            Some((kind, trait_predicate.trait_ref.args.type_at(1)))
        },
    )
}

pub fn get_callable_info<'tcx>(
    tcx: TyCtxt<'tcx>,
    ty: Ty<'tcx>,
) -> Result<Option<CallableInfo<'tcx>>> {
    let Some((kind, args_tuple)) =
        dyn_callable_kind_and_args(tcx, ty).or_else(|| opaque_callable_kind_and_args(tcx, ty))
    else {
        return Ok(None);
    };
    if args_tuple.has_escaping_bound_vars() {
        bail!("{}", escaping_bound_vars_err(tcx, "argument", args_tuple));
    }
    let ty::TyKind::Tuple(param_tys) = ty_kind(args_tuple) else {
        panic!("Fn trait argument type must be a tuple, but found `{args_tuple}`");
    };

    // For `Box<impl Fn*>`, the `Output` is that of the `impl Fn*`.
    let fn_once_output = tcx.lang_items().fn_once_output();
    let return_ty = fn_once_output
        .and_then(|output_def_id| {
            get_associated_type_matching(tcx, ty, |def_id| def_id == output_def_id).or_else(|| {
                get_associated_type_matching(tcx, ty.boxed_ty()?, |def_id| def_id == output_def_id)
            })
        })
        .unwrap_or_else(|| Ty::new_tup(tcx, &[]));

    if return_ty.has_escaping_bound_vars() {
        bail!("{}", escaping_bound_vars_err(tcx, "return", return_ty));
    }

    Ok(Some(CallableInfo { kind, param_tys: param_tys.to_vec(), return_ty }))
}

/// Returns the non-`'static` lifetimes captured by a returned owned callable (`Box<dyn Fn* + 'a>`,
/// `impl Fn*`, or `Box<impl Fn*>`), deduplicated in source order.
pub fn returned_callable_captured_regions<'tcx>(
    tcx: TyCtxt<'tcx>,
    ty: Ty<'tcx>,
) -> Vec<ty::Region<'tcx>> {
    let inner = ty.boxed_ty().unwrap_or(ty);
    if let ty::TyKind::Dynamic(_, region) = ty_kind(inner) {
        return if !region.is_static() && !region.is_bound() { vec![region] } else { vec![] };
    }
    if let Some(alias_ty) = ty_as_alias_ty(inner)
        && alias_ty_as_opaque_def_id(tcx, alias_ty).is_some()
    {
        let mut regions = Vec::new();
        for region in alias_ty.args.regions() {
            if !region.is_static() && !region.is_bound() && !regions.contains(&region) {
                regions.push(region);
            }
        }
        return regions;
    }
    vec![]
}

fn format_ref_for_cc<'tcx>(
    db: &BindingsGenerator<'tcx>,
    ty: Ty<'tcx>,
    region: ty::Region<'tcx>,
    referent: Ty<'tcx>,
    mutability: Mutability,
    location: TypeLocation,
) -> Result<FormattedCcType<'tcx>> {
    if let ty::TyKind::Slice(element_ty) = ty_kind(referent) {
        check_slice_layout(db.tcx(), ty);
        return format_slice_ref_for_cc(db, element_ty, mutability)
            .map(FormattedCcType::non_pointer);
    }

    if matches!(ty_kind(referent), ty::TyKind::Str) {
        check_slice_layout(db.tcx(), ty);
        if mutability.is_mut() {
            bail!("Mutable references to `str` are not yet supported.")
        }
        return Ok(FormattedCcType::non_pointer(format_str_ref_for_cc(db)));
    }

    let mutability = if mutability.is_mut() || is_cpp_thread_safe(db, referent)? {
        Mutability::Mut
    } else {
        mutability
    };

    let treat_ref_as_ptr = treat_ref_as_ptr(db, ty, location);
    let is_pointer = matches!(treat_ref_as_ptr, RefConvert::ToPtr { .. });

    let mut prereqs = CcPrerequisites::default();
    let ptr_or_ref_prefix = if is_pointer {
        format_non_owning_pointer_prefix(db, region, &mut prereqs)
    } else if matches!(location, TypeLocation::FnParam { .. }) {
        // Omit the lifetime of parameter-location references whose lifetime is trivial.
        // References with non-trivial lifetimes will be converted to pointers above.
        quote! { & }
    } else {
        let lifetime = format_region_as_cc_lifetime(db, region, &mut prereqs);
        quote! { & #lifetime }
    };

    // Early return in case we handle a transparent reference type, except for `self` receiver
    // parameters where the C++ method body passes `*this` (the enclosing ADT specialization, e.g.
    // `::rs::core::mem::MaybeUninit<T>&`) directly to the thunk.
    if !matches!(location, TypeLocation::FnParam { is_self_param: true, .. })
        && let Some(mut snippet) = format_transparent_pointee_or_reference_for_cc(
            db,
            referent,
            mutability,
            ptr_or_ref_prefix.clone(),
        )
    {
        snippet.prereqs += prereqs;
        return Ok(FormattedCcType { snippet, is_pointer });
    }

    let tokens = format_pointer_or_reference_ty_for_cc(db, referent, mutability, ptr_or_ref_prefix)
        .with_context(|| format!("Failed to format the referent of the reference type `{ty}`"))?
        .into_tokens(&mut prereqs);
    Ok(FormattedCcType { snippet: CcSnippet { tokens, prereqs }, is_pointer })
}

/// Implementation of `BindingsGenerator::format_cc_type`.
pub fn format_cc_type<'tcx>(
    db: &BindingsGenerator<'tcx>,
    ty: Ty<'tcx>,
    location: TypeLocation,
) -> Result<FormattedCcType<'tcx>> {
    let snippet =
        format_ty_for_cc_impl(db, ty, location, /* apply_default_nullability= */ true)?;
    if matches!(location, TypeLocation::Field)
        && get_layout(db.tcx(), ty).is_ok_and(|layout| layout.size().bytes() == 0)
    {
        bail!("Zero-sized types (ZSTs) are not supported (b/258259459)");
    }
    Ok(snippet)
}

/// Formats a Rust owning box type `ty` as the corresponding `rs` box template.
/// See crubit.rs/types/box.
///
/// Boxes are layout-compatible with their C++ counterparts but not C++-movable, so in locations
/// that admit it the result is wrapped in `rs::Movable`.
fn format_box_for_cc<'tcx>(
    db: &BindingsGenerator<'tcx>,
    ty: Ty<'tcx>,
    kind: BoxKind<'tcx>,
    location: TypeLocation,
) -> Result<FormattedCcType<'tcx>> {
    let tcx = db.tcx();
    let mut prereqs = CcPrerequisites::default();
    let header_name = match kind {
        BoxKind::Box { .. } => "rs/box.h",
        BoxKind::PinBox { .. } => "rs/pin_box.h",
        BoxKind::SliceBox { .. } => "rs/slice_box.h",
        BoxKind::StrBox => "rs/str_box.h",
    };
    prereqs.includes.insert(db.support_header(header_name));

    let template_name = match kind {
        BoxKind::Box { .. } => quote! { ::rs::Box },
        BoxKind::PinBox { .. } => quote! { ::rs::PinBox },
        BoxKind::SliceBox { .. } => quote! { ::rs::SliceBox },
        BoxKind::StrBox => quote! { ::rs::StrBox },
    };

    let snippet = match kind {
        BoxKind::StrBox => {
            check_slice_layout(tcx, ty);
            CcSnippet { tokens: template_name, prereqs }
        }
        BoxKind::SliceBox { element_ty: pointee } => {
            check_slice_layout(tcx, ty);
            let inner_snippet = db.format_ty_for_cc(pointee, TypeLocation::TemplateArg)?;
            let element_tokens = inner_snippet.into_tokens(&mut prereqs);
            // A forward declaration of `T` suffices to declare `rs::SliceBox<T>` as a function
            // parameter or struct field. The definition of `T` must be available where the box is
            // destroyed, so that its destructor can be instantiated. This must come after
            // `into_tokens` above, which is what adds `T`'s definition to `prereqs`.
            prereqs.forward_declare_type(pointee);
            CcSnippet { tokens: quote! { #template_name<#element_tokens> }, prereqs }
        }
        BoxKind::Box { pointee } | BoxKind::PinBox { pointee } => {
            let layout =
                tcx.layout_of(ty::TypingEnv::fully_monomorphized().as_query_input(pointee));
            if layout.is_ok_and(|layout| layout.size.bytes() == 0) {
                bail!("Box with a zero-sized pointee (ZST) is not supported.");
            }
            let inner_snippet = db.format_ty_for_cc(pointee, TypeLocation::TemplateArg)?;
            let element_tokens = inner_snippet.into_tokens(&mut prereqs);
            // A forward declaration of `T` suffices to declare `rs::Box<T>` as a function
            // parameter or struct field. The definition of `T` must be available where the box is
            // destroyed, so that its destructor can be instantiated. This must come after
            // `into_tokens` above, which is what adds `T`'s definition to `prereqs`.
            prereqs.forward_declare_type(pointee);
            CcSnippet { tokens: quote! { #template_name<#element_tokens> }, prereqs }
        }
    };

    Ok(maybe_wrap_in_movable(db, ty, location, FormattedCcType::non_pointer(snippet)))
}

/// Returns whether an unbridged value of type `ty` at `location` should be wrapped in
/// `::rs::Movable`.
pub fn should_wrap_in_movable<'tcx>(
    db: &BindingsGenerator<'tcx>,
    ty: Ty<'tcx>,
    location: TypeLocation,
) -> bool {
    let crate_features = db.crate_features(db.source_crate_num());
    let is_wrappable = match ty_kind(ty) {
        ty::TyKind::Adt(..) | ty::TyKind::Array(..) => true,
        ty::TyKind::Tuple(types) => {
            !types.is_empty()
                && crate_features.contains(crubit_feature::CrubitFeature::LayoutCompatTuple)
        }
        _ => false,
    };
    is_wrappable && !db.is_cpp_move_constructible(ty) && location.admits_movable(crate_features)
}

fn maybe_wrap_in_movable<'tcx>(
    db: &BindingsGenerator<'tcx>,
    ty: Ty<'tcx>,
    location: TypeLocation,
    formatted: FormattedCcType<'tcx>,
) -> FormattedCcType<'tcx> {
    if !should_wrap_in_movable(db, ty, location) {
        return formatted;
    }
    let mut snippet = formatted.snippet;
    snippet.prereqs.includes.insert(db.support_header("movable.h"));
    snippet = snippet.map_snippets(|tokens| quote! { ::rs::Movable< #tokens > });
    FormattedCcType::non_pointer(snippet)
}

fn format_unbridged_adt_for_cc<'tcx>(
    db: &BindingsGenerator<'tcx>,
    ty: Ty<'tcx>,
    def_id: DefId,
    location: TypeLocation,
    mut prereqs: CcPrerequisites<'tcx>,
) -> Result<FormattedCcType<'tcx>> {
    should_receive_bindings(db, def_id)?;
    let canonical_name = db.symbol_canonical_name(def_id)?;
    prereqs.depend_on_def(db, def_id)?;
    // Verify if definition of `ty` can be successfully imported and bail otherwise.
    db.generate_adt_core(def_id)
        .with_context(|| format!("Failed to format type for the definition of `{ty}`"))?;
    let tokens = canonical_name.format_for_cc(db)?;
    ensure_cpp_relocatable_if_by_value(db, ty, location)?;
    Ok(maybe_wrap_in_movable(
        db,
        ty,
        location,
        FormattedCcType::non_pointer(CcSnippet { tokens, prereqs }),
    ))
}

fn ensure_c_abi_by_value_is_movable<'tcx>(
    db: &BindingsGenerator<'tcx>,
    ty: Ty<'tcx>,
    location: TypeLocation,
) -> Result<()> {
    if location.is_bridgeable() && is_c_abi_compatible_by_value(db, ty) {
        ensure!(
            db.is_cpp_move_constructible(ty),
            "Can't pass a type by value without a move constructor. See crubit.rs/rust/movable_types for what types are C++ movable."
        );
    }
    Ok(())
}

/// Formats `ty` as a C++ type.
///
/// A bare smart pointer (see [`is_smart_pointer`]) is non-null, so it is spelled
/// `Ptr crubit_nonnull`. `apply_default_nullability` is false only when formatting the `Ptr`
/// inside `Nullable<Ptr>`, whose own `cpp_type` supplies the annotation instead: a C++ type has at
/// most one nullability annotation.
fn format_ty_for_cc_impl<'tcx>(
    db: &BindingsGenerator<'tcx>,
    ty: Ty<'tcx>,
    location: TypeLocation,
    apply_default_nullability: bool,
) -> Result<FormattedCcType<'tcx>> {
    let tcx = db.tcx();

    // Normalize the type to resolve projections (associated types).
    let ty = query_compiler::try_normalize(
        tcx,
        ty::TypingEnv::new(ty::ParamEnv::empty(), ty::TypingMode::non_body_analysis()),
        ty,
    )
    .map_err(|_| anyhow!("Failed to normalize type: {ty}"))?;
    fn keyword<'tcx>(tokens: TokenStream) -> FormattedCcType<'tcx> {
        FormattedCcType::non_pointer(CcSnippet::new(tokens))
    }

    let needle_ty = tcx.erase_and_anonymize_regions(ty);
    if let Some(specialization) = db.specializations().iter().find(|s| s.ty == needle_ty) {
        let tokens =
            specialization.cpp_type.as_ref().parse::<TokenStream>().unwrap_or_else(|err| {
                db.fatal_errors().report(&format!(
                    "Failed to parse `cpp_type` attribute `{}`: {err}",
                    specialization.cpp_type
                ));
                quote! {}
            });
        let is_pointer = code_gen_utils::is_cpp_pointer_type(tokens.clone()).is_some();
        let mut prereqs = CcPrerequisites::default();
        for include_path in &specialization.include_paths {
            prereqs.includes.insert(include_from_path(db, include_path.as_ref()));
        }
        return Ok(FormattedCcType { snippet: CcSnippet { tokens, prereqs }, is_pointer });
    }

    if let Some(info) = get_callable_info(tcx, ty)? {
        match location {
            TypeLocation::FnParam { .. } => {}
            // An owned callable can be handed to C++ as an `rs::Fn`. A borrowed one cannot: the
            // C++ type for it (`rs::FnRef`) only views C++ callables.
            TypeLocation::FnReturn if info.kind.is_owning() => {
                let send_trait_id = tcx
                    .get_diagnostic_item(sym::Send)
                    .ok_or_else(|| anyhow!("crubit.rs-bug: Send trait not found"))?;
                ensure!(
                    db.does_type_implement_trait(ty, send_trait_id),
                    "Returned callable type `{ty}` must implement `Send` because `rs::Fn` may be \
                     transferred across threads or passed back to Rust as `Send`"
                );
                if matches!(info.kind, CallableKind::FnBox) {
                    let sync_trait_id = tcx
                        .get_diagnostic_item(sym::Sync)
                        .ok_or_else(|| anyhow!("crubit.rs-bug: Sync trait not found"))?;
                    ensure!(
                        db.does_type_implement_trait(ty, sync_trait_id),
                        "Returned `Fn` callable type `{ty}` must implement `Sync` because \
                         `rs::Fn<Sig const>` can be called concurrently through `const operator()`"
                    );
                }
            }
            TypeLocation::FnReturn => bail!(
                "Borrowed callable type `{ty}` is only supported as a function parameter. \
                 Return an owned callable (`Box<dyn Fn*>` or `impl Fn*`) instead"
            ),
            _ => bail!(
                "Callable type `{ty}` is only supported as a function parameter or return type, \
                 not as a field or nested inside another type"
            ),
        }
        let mut prereqs = CcPrerequisites::default();
        // Use `TypeLocation::ClosureReturn` so that `()` is formatted as `void`, while types like
        // tuples and `Option` are formatted as their layout-compatible representations (e.g.
        // `::rs::Tuple`, `::rs::Option`) rather than bridged C++ types (`std::tuple`,
        // `std::optional`), since the FFI trampoline invokes the callback directly without
        // inserting bridging conversion logic.
        let ret_snippet = db
            .format_ty_for_cc(info.return_ty, TypeLocation::ClosureReturn)?
            .into_tokens(&mut prereqs);
        let param_snippets = info
            .param_tys
            .iter()
            .map(|&param_ty| -> Result<&TokenStream> {
                ensure!(
                    db.is_cpp_move_constructible(param_ty),
                    "Callable parameter type `{param_ty}` is not C++-movable. Types without C++ move constructors cannot be passed by value to a callable. See crubit.rs/rust/movable_types for what types are C++ movable."
                );
                Ok(db
                    .format_ty_for_cc(param_ty, TypeLocation::Other)?
                    .into_tokens(&mut prereqs))
            })
            .collect::<Result<Vec<_>>>()?;

        let tokens = match info.kind {
            CallableKind::FnRef => {
                prereqs.includes.insert(db.support_header("rs/fn_ref.h"));
                quote! { ::rs::FnRef<#ret_snippet(#(#param_snippets),*) const> }
            }
            CallableKind::FnMutRef => {
                prereqs.includes.insert(db.support_header("rs/fn_ref.h"));
                quote! { ::rs::FnRef<#ret_snippet(#(#param_snippets),*)> }
            }
            CallableKind::FnBox => {
                prereqs.includes.insert(db.support_header("rs/fn.h"));
                quote! { ::rs::Fn<#ret_snippet(#(#param_snippets),*) const> }
            }
            CallableKind::FnMutBox => {
                prereqs.includes.insert(db.support_header("rs/fn.h"));
                quote! { ::rs::Fn<#ret_snippet(#(#param_snippets),*)> }
            }
            CallableKind::FnOnceBox => {
                prereqs.includes.insert(db.support_header("rs/fn.h"));
                quote! { ::rs::Fn<#ret_snippet(#(#param_snippets),*) &&> }
            }
        };
        return Ok(FormattedCcType::non_pointer(CcSnippet { tokens, prereqs }));
    }

    Ok(match db.classify_ty(ty) {
        TyCategory::Specialized { kind: SpecializableKind::Option { some_ty } }
            if location.is_bridgeable()
                && !db
                    .crate_features(db.source_crate_num())
                    .contains(CrubitFeature::AlwaysSpecializeGenericsInCppApiFromRust)
                && db.is_cpp_move_constructible(*some_ty) =>
        {
            let some_ty = *some_ty;
            ensure_c_abi_by_value_is_movable(db, ty, location)?;
            // `Option<T>` is bridged by value to `std::optional<T>` unless the payload is not
            // C++-movable (e.g. `Box<T>`, see crubit.rs/types/box): such payloads can only be
            // relocated, which `rs::Option<T>` supports via `crubit::UnsafeRelocateTag`, so they
            // fall through to the layout-compatible template specialization below.
            let mut prereqs = db
                .crubit_abi_type_from_ty(replace_all_regions_with_static(db.tcx(), some_ty))?
                .prereqs
                .clone();
            prereqs.includes.insert(CcInclude::optional());
            let inner_tokens = db
                .format_ty_for_cc(some_ty, TypeLocation::NestedBridgeable)?
                .into_tokens(&mut prereqs);
            FormattedCcType::non_pointer(CcSnippet {
                tokens: quote! { ::std::optional<#inner_tokens> },
                prereqs,
            })
        }
        TyCategory::Specialized { kind: SpecializableKind::Tuple { types } }
            if location.is_bridgeable()
                && !db
                    .crate_features(db.source_crate_num())
                    .contains(crubit_feature::CrubitFeature::LayoutCompatTuple) =>
        {
            let mut prereqs = CcPrerequisites::default();
            prereqs.includes.insert(CcInclude::tuple());

            let mut cc_types = Vec::with_capacity(types.len());
            for element_type in types.iter() {
                if matches!(is_bridged_type(db, element_type)?, Some(BridgedType::Option(_))) {
                    bail!(
                        "crubit.rs/errors/bridge_compound_type: Tuples containing bridged type \
                         `{element_type}` are not supported. Pass `{element_type}` directly as \
                         a parameter or return value instead of inside a tuple."
                    );
                }
                cc_types.push(
                    db.format_ty_for_cc(element_type, TypeLocation::NestedBridgeable)?
                        .into_tokens(&mut prereqs),
                );
            }
            FormattedCcType::non_pointer(CcSnippet {
                prereqs,
                tokens: quote! { ::std::tuple<#(#cc_types),*> },
            })
        }
        TyCategory::Specialized { kind } => {
            if matches!(kind, SpecializableKind::Tuple { .. }) {
                if requires_relocatable_in_cc(location)
                    && !db.is_bitwise_relocatable(ty)
                    && db.move_ctor_and_assignment_operator_codegen_style(ty).is_none()
                {
                    bail!(
                        "crubit.rs/errors/unsupported_type: Type `{ty}` cannot be passed or \
                         returned by value because it is neither C++ move-constructible nor \
                         bitwise-relocatable"
                    );
                }
            } else {
                ensure_c_abi_by_value_is_movable(db, ty, location)?;
            }
            let adt_spec = db.template_specialization(ty)?;
            if !matches!(kind, SpecializableKind::Tuple { .. }) {
                ensure_cpp_relocatable_if_by_value(db, ty, location)?;
            }
            let mut snippet = adt_spec.self_ty_cc.clone();
            snippet.prereqs.depend_on_spec(db, location, adt_spec);
            maybe_wrap_in_movable(db, ty, location, FormattedCcType::non_pointer(snippet))
        }
        TyCategory::Unit if matches!(location, TypeLocation::FnReturn | TypeLocation::ClosureReturn) => {
            keyword(db.tokens().void.clone())
        }
        TyCategory::Unit if !location.is_bridgeable() => {
            bail!("Tuple type `{ty}` is not supported in this context");
        }
        TyCategory::Unit => {
            let mut prereqs = CcPrerequisites::default();
            prereqs.includes.insert(CcInclude::tuple());
            FormattedCcType::non_pointer(CcSnippet {
                prereqs,
                tokens: quote! { ::std::tuple<> },
            })
        }
        TyCategory::Adt { adt, substs, category } => {
            let (adt, substs) = (*adt, *substs);
            match category {
                AdtCategory::CtorWrapper { region, referent, .. } => {
                    // TODO(jeanpierreda): We need to support const rvalue references and CRef/CMut.
                    // (Likely this should be merged with the handling for actual Rust references.)
                    let mut prereqs = CcPrerequisites::default();
                    let is_ref =
                        matches!(location, TypeLocation::FnParam { .. } | TypeLocation::FnReturn);
                    let sigil = if is_ref {
                        quote! { && }
                    } else {
                        format_non_owning_pointer_prefix(db, *region, &mut prereqs)
                    };

                    let mut snippet = format_pointer_or_reference_ty_for_cc(
                        db,
                        *referent,
                        Mutability::Mut,
                        sigil,
                    )?;
                    snippet.prereqs += prereqs;
                    FormattedCcType { snippet, is_pointer: !is_ref }
                }
                AdtCategory::NonNull { pointee } => {
                    let pointee = *pointee;
                    if !pointee.is_sized(tcx, ty::TypingEnv::fully_monomorphized())
                        && !pointee.is_c_void(tcx)
                    {
                        bail!("NonNull with unsized pointee `{pointee}` is not supported");
                    }
                    let mut snippet = if let Some(snippet) =
                        format_transparent_pointee_or_reference_for_cc(
                            db,
                            pointee,
                            Mutability::Mut,
                            quote! { * crubit_nonnull },
                        ) {
                        snippet
                    } else {
                        format_pointer_or_reference_ty_for_cc(
                            db,
                            pointee,
                            Mutability::Mut,
                            quote! { * crubit_nonnull },
                        )
                        .with_context(|| {
                            format!("Failed to format the pointee of the pointer type `{ty}`")
                        })?
                    };
                    snippet.prereqs.includes.insert(db.support_header("annotations_internal.h"));
                    FormattedCcType::pointer(snippet)
                }
                AdtCategory::PinRef { region, referent, mutability, .. } => {
                    return format_ref_for_cc(db, ty, *region, *referent, *mutability, location);
                }
                AdtCategory::Box(box_kind) => {
                    return format_box_for_cc(db, ty, *box_kind, location);
                }
                AdtCategory::UnsizedBox { pointee } => {
                    if let ty::TyKind::Dynamic(..) = ty_kind(*pointee) {
                        bail!(
                            "Box<dyn Trait> is not supported for traits other than Fn/FnMut/FnOnce. \
                             See crubit.rs/types/box"
                        );
                    }
                    bail!("Box with unsized pointee `{pointee}` is not supported.");
                }
                AdtCategory::CppType { .. } | AdtCategory::OtherPin { .. } => {
                    ensure_c_abi_by_value_is_movable(db, ty, location)?;
                    let mut prereqs = CcPrerequisites::default();
                    if let Some((cpp_type, include_paths)) = cpp_layout_equivalent_type(db, ty)? {
                        prereqs.includes.extend(include_paths.iter().cloned());

                        let cpp_type_str = cpp_type.as_ref();

                        let mut is_pointer = matches!(cpp_type, CcType::Pointer(_));
                        let mut tokens = if cpp_type_str.contains('{') {
                            let ExpandedCppType { tokens, wrapper_inner_is_pointer } =
                                format_existing_cpp_type_with_placeholders(
                                    db,
                                    cpp_type_str,
                                    adt,
                                    substs,
                                    &mut prereqs,
                                    location,
                                )?;
                            is_pointer |= wrapper_inner_is_pointer;
                            tokens
                        } else {
                            match cpp_type_str.parse::<TokenStream>() {
                                Ok(tokens) => tokens,
                                Err(err) => {
                                    db.fatal_errors().report(&format!(
                                        "Failed to parse `cpp_type` `{}`: {err}",
                                        cpp_type_str
                                    ));
                                    quote! {}
                                }
                            }
                        };

                        // A bare smart pointer is non-null, and `Nullable<Ptr>` is the spelling
                        // for one that may be null. Bridged raw C++ pointers
                        // (`CcType::Pointer`) may be null unless explicitly wrapped.
                        if apply_default_nullability {
                            if is_smart_pointer(db, ty)? {
                                prereqs.includes.insert(db.support_header("annotations_internal.h"));
                                tokens = quote! { #tokens crubit_nonnull };
                            } else if matches!(cpp_type, CcType::Pointer(_)) {
                                prereqs.includes.insert(db.support_header("annotations_internal.h"));
                                tokens = quote! { #tokens crubit_nullable };
                            }
                        }

                        ensure_cpp_relocatable_if_by_value(db, ty, location)?;
                        maybe_wrap_in_movable(
                            db,
                            ty,
                            location,
                            FormattedCcType { snippet: CcSnippet { tokens, prereqs }, is_pointer },
                        )
                    } else if let Some(bridged_type) = is_bridged_type(db, ty)? {
                        match bridged_type {
                            BridgedType::ExternCFuncConverters { include_paths, cpp_type, .. } => {
                                if db.is_proto_message(ty) && !location.is_bridgeable() {
                                    return Ok(FormattedCcType::non_pointer(
                                        format_layout_compatible_cpp_type_for_rust_proto_msg(
                                            db,
                                            &include_paths,
                                            &cpp_type,
                                        ),
                                    ));
                                }
                                location.check_bridgeable()?;
                                prereqs.includes.extend(include_paths.iter().cloned());

                                let is_pointer = matches!(cpp_type, CcType::Pointer(_));
                                let cpp_type_str = cpp_type.as_ref();
                                let mut tokens = match cpp_type_str.parse::<TokenStream>() {
                                    Ok(tokens) => tokens,
                                    Err(err) => {
                                        db.fatal_errors().report(&format!(
                                            "Failed to parse `cpp_type` `{}`: {err}",
                                            cpp_type_str
                                        ));
                                        quote! {}
                                    }
                                };
                                if apply_default_nullability && is_pointer {
                                    prereqs
                                        .includes
                                        .insert(db.support_header("annotations_internal.h"));
                                    tokens = quote! { #tokens crubit_nullable };
                                }
                                FormattedCcType {
                                    snippet: CcSnippet { tokens, prereqs },
                                    is_pointer,
                                }
                            }
                            BridgedType::Option(_) => {
                                unreachable!("Option is handled in the Specialized(Option) arm")
                            }
                        }
                    } else {
                        let has_cpp_type = matches!(category, AdtCategory::CppType { .. });
                        ensure!(
                            has_cpp_type || !has_non_lifetime_substs(substs),
                            "Generic types are not supported yet (b/259749095)"
                        );
                        format_unbridged_adt_for_cc(db, ty, adt.did(), location, prereqs)?
                    }
                }
                AdtCategory::Coproduct { .. } | AdtCategory::CNil | AdtCategory::Other => {
                    ensure_c_abi_by_value_is_movable(db, ty, location)?;
                    crubit_attr::get_attrs(db.tcx(), adt.did())?;
                    ensure!(
                        !has_non_lifetime_substs(substs),
                        "Generic types are not supported yet (b/259749095)"
                    );
                    format_unbridged_adt_for_cc(
                        db,
                        ty,
                        adt.did(),
                        location,
                        CcPrerequisites::default(),
                    )?
                }
            }
        }
        TyCategory::Other => match ty_kind(ty) {
            ty::TyKind::Never => match location {
                TypeLocation::FnReturn | TypeLocation::ClosureReturn => {
                    keyword(db.tokens().void.clone())
                }
                _ => {
                    // TODO(b/254507801): Maybe translate into `crubit::Never`?
                    bail!("The never type `!` is only supported as a return type (b/254507801)");
                }
            },
            ty::TyKind::Array(element_type, length) => {
                ensure_cpp_relocatable_if_by_value(db, ty, location)?;
                // We need to be able to handle expressions at the type level that are not simple
                // numeric literals.
                let target_size = evaluate_const_as_u64(db.tcx(), length)?;
                let c_int = Literal::u64_unsuffixed(target_size);
                let mut snippet = db
                    .format_ty_for_cc(element_type, TypeLocation::Other)?
                    .map_snippets(|cc_element_ty| quote! { ::std::array<#cc_element_ty, #c_int> });
                snippet.prereqs.includes.insert(CcInclude::array());
                // An array of non-C++-movable elements is not C++-movable either. Like ADTs and
                // tuples, wrap it in `rs::Movable`, so that it can be moved into Rust without
                // leaving behind a value that C++ would destroy again.
                maybe_wrap_in_movable(db, ty, location, FormattedCcType::non_pointer(snippet))
            }

            // https://rust-lang.github.io/unsafe-code-guidelines/layout/scalars.html#bool documents
            // that "Rust's bool has the same layout as C17's _Bool".  The details (e.g. size, valid
            // bit patterns) are implementation-defined, but this is okay, because `bool` in the
            // `extern "C"` functions in the generated `..._cc_api.h` will also be the C17's _Bool.
            ty::TyKind::Bool => keyword(db.tokens().bool_.clone()),

            // https://rust-lang.github.io/unsafe-code-guidelines/layout/scalars.html#fixed-width-floating-point-types
            // documents that "When the platforms' "math.h" header defines the __STDC_IEC_559__ macro,
            // Rust's floating-point types are safe to use directly in C FFI where the appropriate C
            // types are expected (f32 for float, f64 for double)."
            //
            // TODO(b/255768062): Generated bindings should explicitly check `__STDC_IEC_559__`
            ty::TyKind::Float(ty::FloatTy::F32) => keyword(db.tokens().float.clone()),
            ty::TyKind::Float(ty::FloatTy::F64) => keyword(db.tokens().double.clone()),

            // https://doc.rust-lang.org/std/primitive.char.html#validity-and-layout guarantees that
            // `char` has the same size, alignment, and function call ABI as `u32` on all platforms.
            // Layout compatibility with `rs::char_` is described in `crubit/support/rs_std/char.h`
            // and verified in `crubit/support/rs_std/char_test.cc`.
            ty::TyKind::Char => FormattedCcType::non_pointer(CcSnippet::with_include(
                quote! { ::rs::char_ },
                db.support_header("rs/char.h"),
            )),

            // https://rust-lang.github.io/unsafe-code-guidelines/layout/scalars.html#isize-and-usize
            // documents that "Rust's signed and unsigned fixed-width integer types {i,u}{8,16,32,64}
            // have the same layout the C fixed-width integer types from the <stdint.h> header
            // {u,}int{8,16,32,64}_t. These fixed-width integer types are therefore safe to use
            // directly in C FFI where the corresponding C fixed-width integer types are expected.
            //
            // https://rust-lang.github.io/unsafe-code-guidelines/layout/scalars.html#layout-compatibility-with-c-native-integer-types
            // documents that "Rust does not support C platforms on which the C native integer type are
            // not compatible with any of Rust's fixed-width integer type (e.g. because of
            // padding-bits, lack of 2's complement, etc.)."
            ty::TyKind::Int(int_ty) => {
                FormattedCcType::non_pointer(format_int_ty_for_cc(tcx, int_ty, location)?)
            }
            ty::TyKind::Uint(uint_ty) => {
                FormattedCcType::non_pointer(format_uint_ty_for_cc(tcx, uint_ty, location)?)
            }

            ty::TyKind::RawPtr(pointee_ty, mutbl) => {
                if let ty::TyKind::Slice(slice_ty) = ty_kind(pointee_ty) {
                    check_slice_layout(db.tcx(), ty);
                    return format_slice_ref_for_cc(db, slice_ty, mutbl)
                        .map(FormattedCcType::non_pointer);
                }
                // Early return in case we handle a transparent pointer type.
                let mut snippet = if let Some(snippet) =
                    format_transparent_pointee_or_reference_for_cc(
                        db,
                        pointee_ty,
                        mutbl,
                        quote! { * crubit_nullable },
                    ) {
                    snippet
                } else {
                    format_pointer_or_reference_ty_for_cc(
                        db,
                        pointee_ty,
                        mutbl,
                        quote! { * crubit_nullable },
                    )
                    .with_context(|| {
                        format!("Failed to format the pointee of the pointer type `{ty}`")
                    })?
                };
                snippet.prereqs.includes.insert(db.support_header("annotations_internal.h"));
                FormattedCcType::pointer(snippet)
            }

            ty::TyKind::Ref(region, referent, mutability) => {
                format_ref_for_cc(db, ty, region, referent, mutability, location)?
            }
            ty::TyKind::FnPtr(sig_tys, fn_header) => {
                let sig = {
                    let sig_tys = match sig_tys.no_bound_vars() {
                        None => {
                            bail!("Generic function pointers are not supported yet (b/259749023)")
                        }
                        Some(sig_tys) => sig_tys,
                    };
                    rustc_middle::ty::FnSig {
                        inputs_and_output: sig_tys.inputs_and_output,
                        // We do not support #[splat], so we do not set it here.
                        fn_sig_kind: ty::FnSigKind::default()
                            .set_abi(fn_header.abi())
                            .set_safety(fn_header.safety())
                            .set_c_variadic(fn_header.c_variadic()),
                    }
                };

                check_fn_sig(&sig)?;
                is_thunk_required(db, &sig).context("Function pointers can't have a thunk")?;

                // `is_thunk_required` check above implies `extern "C"` (or `"C-unwind"`).
                // This assertion reinforces that the generated C++ code doesn't need
                // to use calling convention attributes like `_stdcall`, etc.
                assert!(matches!(sig.abi(), rustc_abi::ExternAbi::C { .. }));

                let mut prereqs = CcPrerequisites::default();
                prereqs
                    .includes
                    .insert(db.support_header("internal/cxx20_backports.h"));

                // C++ references are not rebindable and therefore can't be used to replicate
                // semantics of Rust field types (or, say, element types of Rust
                // arrays).  Because of this, C++ references are only used for
                // top-level return types and parameter types (and pointers are used
                // in other locations).
                let (ptr_or_ref_sigil, is_pointer) = match location {
                    TypeLocation::FnReturn
                    | TypeLocation::FnParam { .. }
                    | TypeLocation::Const => (quote! { & }, false),
                    TypeLocation::NestedBridgeable
                    | TypeLocation::Other
                    | TypeLocation::IteratorItem
                    | TypeLocation::ClosureReturn
                    | TypeLocation::Field
                    | TypeLocation::TemplateArg
                    | TypeLocation::OptionArg => {
                        prereqs.includes.insert(db.support_header("annotations_internal.h"));
                        (quote! { * crubit_nonnull }, true)
                    }
                };

                let output_ty = sig.output();
                let ret_type = db
                    .format_ty_for_cc(output_ty, TypeLocation::FnReturn)
                    .with_context(|| format!("Error formatting function return type `{output_ty}`"))?
                    .into_tokens(&mut prereqs);
                let param_types =
                    format_param_types_for_cc_api(db, &sig, /*has_self_param=*/ false)?
                        .into_iter()
                        .map(|cc_param| cc_param.snippet.into_tokens(&mut prereqs));
                let tokens = quote! {
                    crubit::type_identity_t<
                        #ret_type( #( #param_types ),* )
                    > #ptr_or_ref_sigil
                };

                FormattedCcType { snippet: CcSnippet { tokens, prereqs }, is_pointer }
            }
            ty::TyKind::Param(_) => bail!(
                "crubit.rs/errors/unsupported_type: Generic type parameter `{ty}` is not supported without monomorphization"
            ),
            _ => bail!("The following Rust type is not supported yet: {ty}"),
        },
    })
}

/// Returns the `AliasTy` if `ty` is a type alias, or `None` otherwise.
pub fn ty_as_alias_ty<'tcx>(ty: Ty<'tcx>) -> Option<ty::AliasTy<'tcx>> {
    let ty::TyKind::Alias(_, alias_ty) = ty_kind(ty) else {
        return None;
    };

    Some(alias_ty)
}

/// Formats a Protobuf message as `::proto::Rust<CppType>` for layout-compatible locations.
///
/// This representation is specific to Protobuf messages. Unlike general non-layout-compatible
/// bridged types, a Rust Protobuf message (using the C++ kernel) is internally an owned pointer to
/// a heap-allocated C++ Protobuf object, making its memory layout compatible with
/// `proto::Rust<CppType>`. In C++ struct fields, pointers, references, and container types, it is
/// represented via `::proto::Rust<CppType>`.
fn format_layout_compatible_cpp_type_for_rust_proto_msg<'tcx>(
    db: &BindingsGenerator<'tcx>,
    include_paths: &[CcInclude],
    cpp_type: &CcType,
) -> CcSnippet<'tcx> {
    let mut prereqs = CcPrerequisites::default();
    prereqs.includes.extend(include_paths.iter().cloned());
    prereqs.includes.insert(CcInclude::from_path("support/protobuf/rust.h"));
    let cpp_type_str = cpp_type.as_ref();
    let inner_tokens = match cpp_type_str.parse::<TokenStream>() {
        Ok(tokens) => tokens,
        Err(err) => {
            db.fatal_errors()
                .report(&format!("Failed to parse `cpp_type` `{}`: {err}", cpp_type_str));
            quote! {}
        }
    };
    CcSnippet { tokens: quote! { ::proto::Rust< #inner_tokens > }, prereqs }
}

/// Returns `Some(def_id)` if `alias_ty` represents an `Opaque` alias
/// (`-> impl Trait` / `async fn`).
pub fn alias_ty_as_opaque_def_id<'tcx>(
    tcx: TyCtxt<'tcx>,
    alias_ty: ty::AliasTy<'tcx>,
) -> Option<DefId> {
    let def_id: DefId = alias_ty.kind.try_to_opaque()?;

    (tcx.def_kind(def_id) == rustc_hir::def::DefKind::OpaqueTy).then_some(def_id)
}

fn get_associated_type_matching<'tcx>(
    tcx: TyCtxt<'tcx>,
    ty: Ty<'tcx>,
    matches_def_id: impl Fn(DefId) -> bool,
) -> Option<Ty<'tcx>> {
    if let Some(alias_ty) = ty_as_alias_ty(ty)
        && let Some(alias_def_id) = alias_ty_as_opaque_def_id(tcx, alias_ty)
    {
        return tcx
            .explicit_item_bounds(alias_def_id)
            .iter_instantiated_copied(tcx, alias_ty.args)
            .find_map(|unnorm| {
                let (predicate, _span) = normalize_ty(tcx, tcx.param_env(alias_def_id), unnorm);
                if let ty::ClauseKind::Projection(projection_predicate) = tcx
                    .instantiate_bound_regions_uncached(predicate.kind(), |_| {
                        tcx.lifetimes.re_static
                    })
                    && matches_def_id(projection_predicate.def_id())
                {
                    return projection_predicate.term.as_type();
                }
                None
            });
    }

    extract_dyn_trait_preds(tcx, ty).and_then(|(_, preds)| {
        preds.projection_bounds().find_map(|proj| {
            let proj = tcx.instantiate_bound_regions_uncached(proj, |_| tcx.lifetimes.re_static);
            if matches_def_id(proj.def_id) {
                proj.term.as_type()
            } else {
                None
            }
        })
    })
}

/// Finds the associated type `assoc_name` (e.g. `Output`) for a given type `ty`.
///
/// Supports opaque types (`impl Trait`, including `async fn` desugared futures) and
/// dynamic types (`dyn Trait`, `&dyn Trait`, `Box<dyn Trait>`).
pub fn get_associated_type<'tcx>(
    tcx: TyCtxt<'tcx>,
    ty: Ty<'tcx>,
    assoc_name: Symbol,
) -> Option<Ty<'tcx>> {
    get_associated_type_matching(tcx, ty, |def_id| tcx.item_name(def_id) == assoc_name)
}

enum RefConvert {
    ToPtr { is_lifetime_bound: bool },
    ToRef,
}

fn treat_ref_as_ptr<'tcx>(
    db: &BindingsGenerator<'tcx>,
    ty: ty::Ty<'tcx>,
    location: TypeLocation,
) -> RefConvert {
    let tcx = db.tcx();
    match location {
        // Parameter type references are only converted to C++ references if they are
        // valid exclusively for the lifetime of the function.
        //
        // References with a more complex lifetime are converted to pointers.
        // See crubit.rs-special-lifetimes for more details on the motivation.
        TypeLocation::FnParam { is_self_param, elided_is_output, .. } => {
            // `self` parameters are always passed by-ref, never by pointer.
            if is_self_param {
                return RefConvert::ToRef;
            }
            // If this is not a reference don't convert to a pointer.
            let Some((region, _, _)) = as_ref_or_pinned_ref(db, ty) else {
                return RefConvert::ToRef;
            };
            // Explicit lifetimes are always converted to pointers.
            if !region_is_elided(tcx, region) {
                return RefConvert::ToPtr { is_lifetime_bound: false };
            }
            // Elided lifetimes are converted to pointers if the elided lifetime is captured by
            // the output of the function.
            if elided_is_output {
                return RefConvert::ToPtr { is_lifetime_bound: true };
            }
            RefConvert::ToRef
        }
        TypeLocation::FnReturn | TypeLocation::Const => RefConvert::ToRef,

        TypeLocation::IteratorItem => {
            if db
                .crate_features(db.source_crate_num())
                .contains(CrubitFeature::IteratorItemReferences)
            {
                RefConvert::ToRef
            } else {
                RefConvert::ToPtr { is_lifetime_bound: false }
            }
        }

        TypeLocation::OptionArg => {
            if is_option_arg_formatted_as_cc_ref(db, ty) {
                RefConvert::ToRef
            } else {
                RefConvert::ToPtr { is_lifetime_bound: false }
            }
        }

        // References in other locations are always converted to pointers, as references are often
        // not allowed in these locations (e.g. the target of another reference, the element type
        // of an array, etc.).
        TypeLocation::NestedBridgeable
        | TypeLocation::Other
        | TypeLocation::ClosureReturn
        | TypeLocation::Field
        | TypeLocation::TemplateArg => RefConvert::ToPtr { is_lifetime_bound: false },
    }
}

/// Returns whether `ty`, as the template argument of an `rs::Option<T>` specialization (see
/// `TypeLocation::OptionArg`), is formatted as a C++ reference, giving `rs::Option<T const&>` or
/// `rs::Option<T&>`.
///
/// This requires the `option_references` feature, and only applies to references to sized types
/// (other than `c_void`): those are thin, non-null pointers, so `Option<&T>` has the same layout as
/// a nullable `T*`. References to slices and `str` are formatted as `rs::SliceRef<T>` and
/// `rs::StrRef` instead.
pub fn is_option_arg_formatted_as_cc_ref<'tcx>(db: &BindingsGenerator<'tcx>, ty: Ty<'tcx>) -> bool {
    let ty::TyKind::Ref(_, referent, _) = ty_kind(ty) else {
        return false;
    };
    let tcx = db.tcx();
    db.crate_features(db.source_crate_num()).contains(CrubitFeature::OptionReferences)
        && referent.is_sized(tcx, ty::TypingEnv::fully_monomorphized())
        && !referent.is_c_void(tcx)
}

pub fn has_elided_region<'tcx>(tcx: TyCtxt<'tcx>, search_ty: ty::Ty<'tcx>) -> bool {
    use core::ops::ControlFlow;
    use rustc_middle::ty::{Region, TyCtxt, TypeVisitor};

    struct HasUnnamedRegion;
    struct Searcher<'tcx> {
        tcx: TyCtxt<'tcx>,
    }
    impl<'tcx> TypeVisitor<TyCtxt<'tcx>> for Searcher<'tcx> {
        type Result = ControlFlow<HasUnnamedRegion>;
        fn visit_region(&mut self, region: Region<'tcx>) -> ControlFlow<HasUnnamedRegion> {
            if region_is_elided(self.tcx, region) {
                ControlFlow::Break(HasUnnamedRegion)
            } else {
                ControlFlow::Continue(())
            }
        }
    }
    match (Searcher { tcx }).visit_ty(search_ty) {
        ControlFlow::Break(HasUnnamedRegion) => true,
        ControlFlow::Continue(()) => false,
    }
}

pub fn region_is_elided<'tcx>(tcx: TyCtxt<'tcx>, region: ty::Region<'tcx>) -> bool {
    match region.get_name(tcx) {
        Some(name) => name.as_str().starts_with(query_compiler::ANON_REGION_PREFIX),
        None => true,
    }
}

#[derive(Debug, Clone)]
pub struct CcParamTy<'db, 'tcx> {
    pub snippet: Cow<'db, CcSnippet<'tcx>>,
    pub is_lifetime_bound: bool,
}

/// Returns the C++ parameter types for the C++ API.
pub fn format_param_types_for_cc_api<'db, 'tcx>(
    db: &'db BindingsGenerator<'tcx>,
    sig_mid: &ty::FnSig<'tcx>,
    has_self_param: bool,
) -> Result<Vec<CcParamTy<'db, 'tcx>>> {
    let elided_is_output = has_elided_region(db.tcx(), sig_mid.output());
    let param_types = sig_mid.inputs();
    let mut snippets = Vec::with_capacity(param_types.len());
    let ctor_plain_values = db
        .crate_features(db.source_crate_num())
        .contains(crubit_feature::CrubitFeature::CtorPlainValues);

    for (i, mut param_type) in param_types.iter().copied().enumerate() {
        let is_self_param = i == 0 && has_self_param;
        let location = TypeLocation::FnParam { elided_is_output, is_self_param };

        if ctor_plain_values
            && let Some(AdtCategory::CtorWrapper {
                kind: CtorWrapperKind::ByValue, referent, ..
            }) = db.classify_ty(param_type).adt_category()
        {
            param_type = *referent;
        }

        let cc_type = db
            .format_ty_for_cc(param_type, location)
            .with_context(|| format!("Error handling parameter #{i} of type `{param_type}`"))?;
        snippets.push(CcParamTy {
            snippet: Cow::Borrowed(cc_type),
            is_lifetime_bound: matches!(
                treat_ref_as_ptr(db, param_type, location),
                RefConvert::ToPtr { is_lifetime_bound: true }
            ),
        });
    }
    Ok(snippets)
}

/// Returns the C++ parameter types for the thunks.
pub fn format_param_types_for_cc_thunk<'db, 'tcx>(
    db: &'db BindingsGenerator<'tcx>,
    sig_mid: &ty::FnSig<'tcx>,
    has_self_param: bool,
) -> Result<Vec<&'db FormattedCcType<'tcx>>> {
    let elided_is_output = has_elided_region(db.tcx(), sig_mid.output());
    sig_mid
        .inputs()
        .iter()
        .copied()
        .enumerate()
        .map(|(i, param_type)| {
            let is_self_param = i == 0 && has_self_param;
            let location = TypeLocation::FnParam { elided_is_output, is_self_param };
            db.format_cc_type(param_type, location)
                .with_context(|| format!("Error handling parameter #{i} of type `{param_type}`"))
        })
        .collect()
}

fn try_ty_as_maybe_uninit<'tcx>(
    db: &BindingsGenerator<'_>,
    ty: Ty<'tcx>,
) -> Option<GenericArg<'tcx>> {
    if let ty::TyKind::Adt(adt, substs) = ty_kind(ty)
        && matches_qualified_name(db, adt.did(), &["core", "mem", "maybe_uninit", "MaybeUninit"])
    {
        return Some(substs[0]);
    }
    None
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum RsLifetimeMode {
    /// Formats reference regions explicitly (e.g., `&'static T`) and generic lifetime arguments as
    /// `'static`.
    Default,
    /// Omits lifetimes on references (`&T`) and formats generic lifetime arguments as `'_`.
    ClosureParam,
}

impl RsLifetimeMode {
    fn format_ty<'tcx>(self, db: &BindingsGenerator<'tcx>, ty: Ty<'tcx>) -> Result<TokenStream> {
        match self {
            Self::Default => db.format_ty_for_rs(ty).cloned(),
            Self::ClosureParam => format_ty_for_rs_with_lifetime_mode(db, ty, self),
        }
    }
}

/// Formats a supported `repr(transparent)` pointee type (`MaybeUninit<T>`), or returns `None`.
fn format_transparent_pointee<'tcx>(
    db: &BindingsGenerator<'tcx>,
    ty: Ty<'tcx>,
    lifetime_mode: RsLifetimeMode,
) -> Option<TokenStream> {
    let generic_arg = try_ty_as_maybe_uninit(db, ty)?;
    let generic_ty = lifetime_mode.format_ty(db, generic_arg.expect_ty()).ok()?;
    Some(quote! { ::core::mem::MaybeUninit<#generic_ty> })
}

fn has_non_lifetime_substs(substs: GenericArgs<'_>) -> bool {
    substs.iter().any(|subst| subst.as_region().is_none())
}
type BinderWithFnSigTys<'tcx> = ty::Binder<'tcx, ty::FnSigTys<TyCtxt<'tcx>>>;

fn format_fn_ptr_for_rs<'tcx>(
    db: &BindingsGenerator<'tcx>,
    binder_with_fn_sig_tys: BinderWithFnSigTys<'tcx>,
    fn_header: ty::FnHeader<TyCtxt<'tcx>>,
    lifetime_mode: RsLifetimeMode,
) -> Result<TokenStream> {
    let tcx = db.tcx();
    if fn_header.c_variadic() {
        bail!("Variadic functions are not yet supported.");
    }
    let maybe_unsafe = if fn_header.safety().is_unsafe() {
        quote! { unsafe }
    } else {
        TokenStream::new()
    };
    let maybe_extern = if matches!(fn_header.abi(), rustc_abi::ExternAbi::Rust) {
        TokenStream::new()
    } else {
        let abi_string = fn_header.abi().as_str();
        quote! { extern #abi_string }
    };
    let fn_sig_tys = binder_with_fn_sig_tys.skip_binder();
    let bound_vars = binder_with_fn_sig_tys.bound_vars();
    for bound_var in bound_vars {
        let bound_region_kind = match bound_var {
            ty::BoundVariableKind::Ty(_) | ty::BoundVariableKind::Const => {
                bail!("Expected fn pointer bound variable to be a region, but was: {bound_var:?}")
            }
            ty::BoundVariableKind::Region(bound_region_kind) => bound_region_kind,
        };
        if let Some(name) = bound_region_kind.get_name(tcx) {
            bail!(
                "Function pointers with explicit HRTBs are not yet supported, found bound var: {name}"
            )
        }
    }
    let inputs = fn_sig_tys
        .inputs()
        .iter()
        .map(|&ty| lifetime_mode.format_ty(db, ty))
        .collect::<Result<Vec<_>>>()?;
    let maybe_output = if fn_sig_tys.output().is_unit() {
        TokenStream::new()
    } else {
        let output_ty = lifetime_mode.format_ty(db, fn_sig_tys.output())?;
        quote! { -> #output_ty }
    };
    Ok(quote! {
        #maybe_unsafe #maybe_extern fn(#(#inputs),*) #maybe_output
    })
}

/// Formats `ty` for Rust - to be used in `..._cc_api_impl.rs` (e.g. as a type
/// of a parameter in a Rust thunk).  Because `..._cc_api_impl.rs` is a
/// distinct, separate crate, the returned `TokenStream` uses crate-qualified
/// names whenever necessary - for example: `target_crate::SomeStruct` rather
/// than just `SomeStruct`.
pub fn format_ty_for_rs<'tcx>(db: &BindingsGenerator<'tcx>, ty: Ty<'tcx>) -> Result<TokenStream> {
    format_ty_for_rs_with_lifetime_mode(db, ty, RsLifetimeMode::Default)
}

/// Formats a closure parameter type `ty` for Rust in `..._cc_api_impl.rs`.
///
/// Unlike [`format_ty_for_rs`], this omits explicit lifetimes on references (`&T` instead of
/// `&'static T`) and formats generic lifetime arguments as `'_` so Rust can infer higher-ranked
/// lifetimes on closure parameters.
pub fn format_ty_for_closure_param_rs<'tcx>(
    db: &BindingsGenerator<'tcx>,
    ty: Ty<'tcx>,
) -> Result<TokenStream> {
    format_ty_for_rs_with_lifetime_mode(db, ty, RsLifetimeMode::ClosureParam)
}

fn format_adt_for_rs<'tcx>(
    db: &BindingsGenerator<'tcx>,
    ty: Ty<'tcx>,
    adt: AdtDef<'tcx>,
    substs: GenericArgs<'tcx>,
    lifetime_mode: RsLifetimeMode,
) -> Result<TokenStream> {
    let format_adt = || -> Result<TokenStream> {
        let canonical_name = db.symbol_canonical_name(adt.did())?;
        let type_name = canonical_name.format_for_rs();
        let generic_params = if substs.is_empty() {
            quote! {}
        } else {
            let generic_params = substs
                .iter()
                .map(|subst| match subst.kind() {
                    ty::GenericArgKind::Type(ty) => lifetime_mode.format_ty(db, ty),
                    ty::GenericArgKind::Lifetime(_) => match lifetime_mode {
                        RsLifetimeMode::Default => Ok(db.tokens().lifetime_static.clone()),
                        RsLifetimeMode::ClosureParam => Ok(db.tokens().lifetime_wildcard.clone()),
                    },
                    ty::GenericArgKind::Const(_) => {
                        bail!("crubit.rs/errors/unsupported_type: `const`-generic ADTs are not supported yet (b/259749095)")
                    }
                })
                .collect::<Result<Vec<_>>>()?;
            quote! { < #(#generic_params),* > }
        };
        Ok(quote! { #type_name #generic_params })
    };
    match format_adt() {
        Ok(tokens) => Ok(tokens),
        Err(err) => {
            let erased_ty = db.tcx().erase_and_anonymize_regions(ty);
            if let Some(specialization) = db.specializations().iter().find(|s| s.ty == erased_ty)
                && let Ok(canonical_name) = db.symbol_canonical_name(specialization.def_id)
            {
                Ok(canonical_name.format_for_rs())
            } else {
                Err(err)
            }
        }
    }
}

fn format_ty_for_rs_with_lifetime_mode<'tcx>(
    db: &BindingsGenerator<'tcx>,
    ty: Ty<'tcx>,
    lifetime_mode: RsLifetimeMode,
) -> Result<TokenStream> {
    if let Some(info) = get_callable_info(db.tcx(), ty)? {
        let rs_ret_ty = lifetime_mode.format_ty(db, info.return_ty)?;
        let rs_param_tys = info
            .param_tys
            .iter()
            .map(|&t| lifetime_mode.format_ty(db, t))
            .collect::<Result<Vec<_>>>()?;
        return Ok(match info.kind {
            CallableKind::FnRef => {
                quote! { &'static (dyn ::core::ops::Fn(#(#rs_param_tys),*) -> #rs_ret_ty + 'static) }
            }
            CallableKind::FnMutRef => {
                quote! { &'static mut (dyn ::core::ops::FnMut(#(#rs_param_tys),*) -> #rs_ret_ty + 'static) }
            }
            CallableKind::FnBox => {
                quote! { ::alloc::boxed::Box<dyn (::core::ops::Fn(#(#rs_param_tys),*) -> #rs_ret_ty) + 'static> }
            }
            CallableKind::FnMutBox => {
                quote! { ::alloc::boxed::Box<dyn (::core::ops::FnMut(#(#rs_param_tys),*) -> #rs_ret_ty) + 'static> }
            }
            CallableKind::FnOnceBox => {
                quote! { ::alloc::boxed::Box<dyn (::core::ops::FnOnce(#(#rs_param_tys),*) -> #rs_ret_ty) + 'static> }
            }
        });
    }

    Ok(match db.classify_ty(ty) {
        TyCategory::Specialized { kind } => match kind {
            SpecializableKind::Option { some_ty } => {
                let some_rs = lifetime_mode.format_ty(db, *some_ty)?;
                quote! { ::core::option::Option<#some_rs> }
            }
            SpecializableKind::Result { ok_ty, err_ty } => {
                let ok_rs = lifetime_mode.format_ty(db, *ok_ty)?;
                let err_rs = lifetime_mode.format_ty(db, *err_ty)?;
                quote! { ::core::result::Result<#ok_rs, #err_rs> }
            }
            SpecializableKind::Vec { element_ty } => {
                let elem_rs = lifetime_mode.format_ty(db, *element_ty)?;
                quote! { ::alloc::vec::Vec<#elem_rs> }
            }
            SpecializableKind::Tuple { types } => {
                let rs_types = types
                    .iter()
                    .map(|ty| lifetime_mode.format_ty(db, ty))
                    .collect::<Result<Vec<_>>>()?;
                quote! { (#(#rs_types,)*) }
            }
            SpecializableKind::UserDefined { adt, substs } => {
                let _ = db.template_specialization(ty)?;
                format_adt_for_rs(db, ty, *adt, *substs, lifetime_mode)?
            }
        },
        TyCategory::Adt { adt, substs, category } => {
            let (adt, substs) = (*adt, *substs);
            match category {
                AdtCategory::NonNull { pointee } => {
                    let pointee = *pointee;
                    let t_param = match format_transparent_pointee(db, pointee, lifetime_mode) {
                        Some(generic_ty) => generic_ty,
                        None => lifetime_mode.format_ty(db, pointee).with_context(|| {
                            format!("Failed to format the pointee of the NonNull type `{ty}`")
                        })?,
                    };
                    quote! { ::core::ptr::NonNull<#t_param> }
                }
                AdtCategory::PinRef { .. }
                | AdtCategory::Box(BoxKind::PinBox { .. })
                | AdtCategory::OtherPin { .. } => {
                    let inner_rs = lifetime_mode.format_ty(db, substs.type_at(0))?;
                    quote! { ::core::pin::Pin<#inner_rs> }
                }
                AdtCategory::Box(
                    BoxKind::Box { .. } | BoxKind::SliceBox { .. } | BoxKind::StrBox,
                )
                | AdtCategory::UnsizedBox { .. }
                | AdtCategory::CtorWrapper { .. }
                | AdtCategory::Coproduct { .. }
                | AdtCategory::CNil
                | AdtCategory::CppType { .. } => {
                    format_adt_for_rs(db, ty, adt, substs, lifetime_mode)?
                }
                AdtCategory::Other => {
                    crubit_attr::get_attrs(db.tcx(), adt.did())?;
                    ensure!(
                        !has_non_lifetime_substs(substs),
                        "Generic types without composable bridging are not supported yet (b/259749095)"
                    );
                    format_adt_for_rs(db, ty, adt, substs, lifetime_mode)?
                }
            }
        }
        TyCategory::Unit => quote! { () },
        TyCategory::Other => match ty_kind(ty) {
            ty::TyKind::Bool
            | ty::TyKind::Float(_)
            | ty::TyKind::Char
            | ty::TyKind::Int(_)
            | ty::TyKind::Uint(_)
            | ty::TyKind::Str
            | ty::TyKind::Never => ty
                .to_string()
                .parse()
                .expect("rustc_middle::ty::Ty::to_string() should produce no parsing errors"),
            ty::TyKind::FnPtr(binder_with_fn_sig_tys, fn_header) => {
                format_fn_ptr_for_rs(db, binder_with_fn_sig_tys, fn_header, lifetime_mode)?
            }
            ty::TyKind::Array(element_type, length) => {
                let rs_element_type = lifetime_mode.format_ty(db, element_type)?;
                let target_size = evaluate_const_as_u64(db.tcx(), length)?;
                let unsuffixed_length = Literal::u64_unsuffixed(target_size);
                quote! { [ #rs_element_type; #unsuffixed_length ] }
            }
            ty::TyKind::RawPtr(pointee_ty, mutbl) => {
                let qualifier = match mutbl {
                    Mutability::Mut => quote! { mut },
                    Mutability::Not => quote! { const },
                };
                let ty = match format_transparent_pointee(db, pointee_ty, lifetime_mode) {
                    Some(generic_ty) => generic_ty,
                    None => lifetime_mode.format_ty(db, pointee_ty).with_context(|| {
                        format!("Failed to format the pointee of the pointer type `{ty}`")
                    })?,
                };
                quote! { * #qualifier #ty }
            }
            ty::TyKind::Ref(region, referent_ty, mutability) => {
                let lifetime = match lifetime_mode {
                    RsLifetimeMode::Default => format_region_as_rs_lifetime(db.tcx(), region),
                    RsLifetimeMode::ClosureParam => quote! {},
                };
                let mutability = match mutability {
                    Mutability::Mut => quote! { mut },
                    Mutability::Not => quote! {},
                };
                let ty = match format_transparent_pointee(db, referent_ty, lifetime_mode) {
                    Some(generic_ty) => generic_ty,
                    None => lifetime_mode.format_ty(db, referent_ty).with_context(|| {
                        format!("Failed to format the referent of the reference type `{ty}`")
                    })?,
                };
                quote! { & #lifetime #mutability #ty }
            }
            ty::TyKind::Slice(slice_ty) => {
                let ty = lifetime_mode.format_ty(db, slice_ty).with_context(|| {
                    format!("Failed to format the element type of the slice type `{ty}`")
                })?;
                quote! { [#ty] }
            }
            ty::TyKind::Param(_) => bail!(
                "crubit.rs/errors/unsupported_type: Generic type parameter `{ty}` is not supported without monomorphization"
            ),
            _ => bail!("The following Rust type is not supported yet: {ty}"),
        },
    })
}

pub fn format_region_as_cc_lifetime<'tcx>(
    db: &BindingsGenerator<'tcx>,
    region: ty::Region<'tcx>,
    prereqs: &mut CcPrerequisites,
) -> TokenStream {
    let Some(name) = region.get_name(db.tcx()) else {
        // Unnamed regions in function signatures should be de-anonymized by
        // `liberate_and_deanonymize_late_bound_regions`.
        //
        // This code path should only be reached for regions outside of function signatures
        // (fields, consts, etc.).
        return TokenStream::new();
    };
    let name = name
        .as_str()
        .strip_prefix('\'')
        .expect("All Rust lifetimes are expected to begin with the \"'\" character");

    // Needed for the definitions of the `$static` / `$a` / `$(my_lt)` macros.
    prereqs.includes.insert(db.support_header("lifetime_annotations.h"));
    if name == "static" {
        quote! { $static }
    } else if let [b'a'..=b'z'] = name.as_bytes() {
        let name_ident = Ident::new(name, proc_macro2::Span::call_site());
        quote! { $#name_ident }
    } else {
        let name_ident = Ident::new(name, proc_macro2::Span::call_site());
        quote! { $(#name_ident) }
    }
}

#[track_caller]
pub fn format_region_as_rs_lifetime<'tcx>(
    tcx: TyCtxt<'tcx>,
    region: ty::Region<'tcx>,
) -> TokenStream {
    let name = region
        .get_name(tcx)
        .expect("Caller should use `liberate_and_deanonymize_late_bound_regions`");
    let lifetime = syn::Lifetime::new(name.as_str(), proc_macro2::Span::call_site());
    quote! { #lifetime }
}

/// A Rust type that is bridged to a pre-existing C++ type via conversion (not layout-compatible).
///
/// Bridged types require conversion functions (`#[crubit_annotate::cpp_convertible]`) or
/// `CrubitAbi` encoding (`Option`) and can only be passed by value in bridgeable locations.
/// For layout-compatible C++ type mappings (`#[crubit_annotate::cpp_layout_equivalent]`), see
/// [`cpp_layout_equivalent_type`].
pub enum BridgedType<'db> {
    ExternCFuncConverters {
        /// The spelling of the C++ type of the item.
        cpp_type: CcType,
        /// Paths to the header files that declare the type specified in `cpp_type`.
        include_paths: Vec<CcInclude>,
        cpp_to_rust_converter: Symbol,
        rust_to_cpp_converter: Symbol,
    },
    Option(&'db CrubitAbiType),
}

/// Returns an error if `ty` is not pointer-like.
pub fn ensure_ty_is_pointer_like<'tcx>(db: &BindingsGenerator<'tcx>, ty: Ty<'tcx>) -> Result<()> {
    if let ty::TyKind::Adt(adt, _) = ty_kind(ty) {
        if !adt.repr().transparent() {
            bail!("Can't convert {ty} to a C++ pointer as it's not `repr(transparent)`");
        }

        if !has_pointer_abi(get_layout(db.tcx(), ty)?, db.tcx().data_layout()) {
            bail!(
                "Can't convert {ty} to a C++ pointer as its layout is not pointer-like. \
                To be considered pointer-like it may only have one non-ZST field that needs \
                to be a C ABI compatible pointer."
            );
        }
        Ok(())
    } else {
        bail!("Can't convert {ty} to a C++ pointer because it's not an ADT");
    }
}

pub fn crubit_abi_type_from_ty<'tcx>(
    db: &BindingsGenerator<'tcx>,
    ty: Ty<'tcx>,
) -> Result<CrubitAbiTypeWithCcPrereqs<'tcx>> {
    Ok(CrubitAbiTypeWithCcPrereqs::from(match db.classify_ty(ty) {
        TyCategory::Specialized { kind } => match kind {
            SpecializableKind::Option { some_ty } => {
                let inner = db.crubit_abi_type_from_ty(*some_ty)?.clone();
                return Ok(CrubitAbiTypeWithCcPrereqs {
                    crubit_abi_type: CrubitAbiType::option(inner.crubit_abi_type),
                    prereqs: inner.prereqs,
                });
            }
            SpecializableKind::Result { .. }
            | SpecializableKind::Vec { .. }
            | SpecializableKind::UserDefined { .. } => {
                // Specifically when embedding a template specialization within an Option, we
                // need it to be movable.
                if !db.is_cpp_move_constructible(ty) {
                    bail!("Failed to construct CrubitAbiType for {ty} because it is not movable.");
                }
                let spec = db.template_specialization(ty)?;
                let mut prereqs = CcPrerequisites::default();
                let rust_type = db.format_ty_for_rs(spec.self_ty_rs)?.clone();
                let cpp_type = (&spec.self_ty_cc).into_tokens(&mut prereqs).clone();
                prereqs.template_specializations.insert(TemplateSpecialization::Adt(spec.clone()));
                let crubit_abi_type = CrubitAbiType::Transmute { rust_type, cpp_type };
                return Ok(CrubitAbiTypeWithCcPrereqs { crubit_abi_type, prereqs });
            }
            SpecializableKind::Tuple { .. } => {
                bail!("composably bridging tuples is not yet supported.")
            }
        },
        TyCategory::Unit => bail!("composably bridging tuples is not yet supported."),
        TyCategory::Adt { adt, substs, category } => {
            let (adt, substs) = (*adt, *substs);
            match category {
                AdtCategory::CppType { cpp_type, attrs } => {
                    if let Some(convertible_attrs) =
                        attrs.get_cpp_convertible_attrs(db.crubit_support_path_format())?
                    {
                        bail!(
                            "Failed to construct the CrubitAbiType for {ty} because it has bridging attrs for a different kind of bridging: {convertible_attrs:?}"
                        );
                    }
                    let fully_qualified_name = db.symbol_canonical_name(adt.did())?;
                    let mut prereqs = CcPrerequisites::default();
                    for path in &attrs.include_paths {
                        prereqs.includes.insert(include_from_path(db, path.as_str()));
                    }
                    return Ok(CrubitAbiTypeWithCcPrereqs {
                        crubit_abi_type: CrubitAbiType::Transmute {
                            rust_type: fully_qualified_name.format_for_rs(),
                            cpp_type: cpp_type
                                .as_str()
                                .parse()
                                .expect("Malformed cpp_type annotation"),
                        },
                        prereqs,
                    });
                }
                AdtCategory::NonNull { .. } => {
                    let rust_type = db.format_ty_for_rs(ty)?.clone();
                    let CcSnippet { tokens: cpp_type, prereqs } =
                        db.format_ty_for_cc(ty, TypeLocation::Other)?.clone();
                    return Ok(CrubitAbiTypeWithCcPrereqs {
                        crubit_abi_type: CrubitAbiType::Transmute { rust_type, cpp_type },
                        prereqs,
                    });
                }
                AdtCategory::Box(_) | AdtCategory::UnsizedBox { .. } => {
                    bail!(
                        "Type `{ty}` is not C++-movable. Box is layout-compatible but not C++-movable, see crubit.rs/types/box."
                    );
                }
                AdtCategory::CtorWrapper { .. }
                | AdtCategory::PinRef { .. }
                | AdtCategory::OtherPin { .. }
                | AdtCategory::Coproduct { .. }
                | AdtCategory::CNil
                | AdtCategory::Other => {
                    let attrs = crubit_attr::get_attrs(db.tcx(), adt.did())
                        .unwrap_or_else(|e| panic!("Invalid attrs for {ty}: {e}"));
                    let _ = attrs.get_cpp_convertible_attrs(db.crubit_support_path_format())?;
                    let fully_qualified_name = db.symbol_canonical_name(adt.did())?;
                    let tcx = db.tcx();
                    let normalized_ty = normalize_ty(
                        tcx,
                        tcx.param_env(adt.did()),
                        tcx.type_of(adt.did()).instantiate(tcx, substs),
                    );
                    if !db.is_cpp_move_constructible(normalized_ty) {
                        bail!(
                            "Failed to construct CrubitAbiType for {ty} because it does not have a move ctor or assignment operator."
                        );
                    }
                    CrubitAbiType::Transmute {
                        rust_type: fully_qualified_name.format_for_rs(),
                        cpp_type: fully_qualified_name.format_for_cc(db)?,
                    }
                }
            }
        }
        TyCategory::Other => match ty_kind(ty) {
            ty::TyKind::Bool => CrubitAbiType::transmute("bool", "bool"),
            ty::TyKind::Char => CrubitAbiType::transmute("char", "::rs::char_"),
            ty::TyKind::Int(int_ty) => match int_ty {
                ty::IntTy::Isize => CrubitAbiType::transmute("isize", "::std::intptr_t"),
                ty::IntTy::I8 => CrubitAbiType::transmute("i8", "::std::int8_t"),
                ty::IntTy::I16 => CrubitAbiType::transmute("i16", "::std::int16_t"),
                ty::IntTy::I32 => CrubitAbiType::transmute("i32", "::std::int32_t"),
                ty::IntTy::I64 => CrubitAbiType::transmute("i64", "::std::int64_t"),
                _ => bail!("Unsupported bridge type: {int_ty:?}"),
            },
            ty::TyKind::Uint(uint_ty) => match uint_ty {
                ty::UintTy::Usize => CrubitAbiType::transmute("usize", "::std::uintptr_t"),
                ty::UintTy::U8 => CrubitAbiType::transmute("u8", "::std::uint8_t"),
                ty::UintTy::U16 => CrubitAbiType::transmute("u16", "::std::uint16_t"),
                ty::UintTy::U32 => CrubitAbiType::transmute("u32", "::std::uint32_t"),
                ty::UintTy::U64 => CrubitAbiType::transmute("u64", "::std::uint64_t"),
                _ => bail!("Unsupported bridge type: {uint_ty:?}"),
            },
            ty::TyKind::Float(float_ty) => match float_ty {
                ty::FloatTy::F32 => CrubitAbiType::transmute("f32", "float"),
                ty::FloatTy::F64 => CrubitAbiType::transmute("f64", "double"),
                _ => bail!("Unsupported bridge type: {float_ty:?}"),
            },
            ty::TyKind::Never => bail!("Never type is unsupported in bridging"),
            ty::TyKind::RawPtr(mut pointee, mutability) => {
                let mut is_rust_slice = false;
                if let ty::TyKind::Slice(slice_ty) = ty_kind(pointee) {
                    pointee = slice_ty;
                    is_rust_slice = true;
                }
                // Do we need to confirm that pointee is layout compatible?
                let rust_type = db.format_ty_for_rs(pointee)?.clone();
                let CcSnippet { tokens: cpp_type, prereqs } =
                    db.format_ty_for_cc(pointee, TypeLocation::Other)?.clone();

                return Ok(CrubitAbiTypeWithCcPrereqs {
                    crubit_abi_type: CrubitAbiType::Ptr {
                        is_const: mutability.is_not(),
                        is_rust_slice,
                        rust_type,
                        cpp_type,
                        is_cref: false,
                        is_cpp_ref: false,
                    },
                    prereqs,
                });
            }
            ty::TyKind::Ref(_, _, _) => {
                let rust_type = db.format_ty_for_rs(ty)?.clone();
                let CcSnippet { tokens: cpp_type, prereqs } =
                    db.format_ty_for_cc(ty, TypeLocation::Other)?.clone();
                return Ok(CrubitAbiTypeWithCcPrereqs {
                    crubit_abi_type: CrubitAbiType::Transmute { rust_type, cpp_type },
                    prereqs,
                });
            }
            _ => bail!("Unsupported bridge type: {ty}"),
        },
    }))
}

/// Returns `Some((CcType, Vec<CcInclude>))` if `ty` is an ADT (or `Pin` wrapping an ADT) annotated
/// with `#[crubit_annotate::cpp_layout_equivalent]`.
///
/// Returns `Ok(None)` if `ty` is not a `cpp_layout_equivalent` type (including imported C++ types
/// without `include_path` and bridged types that require conversion).
/// Returns an error if the type or its attributes are invalid.
pub fn cpp_layout_equivalent_type<'tcx>(
    db: &BindingsGenerator<'tcx>,
    ty: Ty<'tcx>,
) -> Result<Option<(CcType, Vec<CcInclude>)>> {
    let ty = replace_all_regions_with_static(db.tcx(), ty);
    let (adt, substs, attrs) = match db.classify_ty(ty) {
        // `Pin` is a `repr(transparent)` wrapper around its inner pointer, so we check the inner
        // type instead.
        TyCategory::Adt { category: AdtCategory::OtherPin { inner }, .. } => {
            return cpp_layout_equivalent_type(db, *inner);
        }
        TyCategory::Adt { adt, substs, category: AdtCategory::CppType { attrs, .. } } => {
            (*adt, *substs, attrs)
        }
        TyCategory::Adt { .. }
        | TyCategory::Specialized { .. }
        | TyCategory::Unit
        | TyCategory::Other => {
            return Ok(None);
        }
    };

    let Some(CppLayoutEquivalentAttrs { include_paths, cpp_type }) =
        attrs.get_cpp_layout_equivalent_attrs(db.crubit_support_path_format())?
    else {
        return Ok(None);
    };

    if is_unique_ptr(db, adt.did())
        && let Some(element_subst) = substs.first()
        && let Some(element_ty) = element_subst.as_type()
        && does_type_implement_delete(db, element_ty)
    {
        bail!(
            "crubit.rs/errors/delete: `{element_ty}` implements the `Delete` trait and cannot be used in a `unique_ptr`. Use `virtual_unique_ptr` instead."
        );
    }

    if is_std_vector(db, adt.did())
        && let Some(element_subst) = substs.first()
        && let Some(element_ty) = element_subst.as_type()
        && element_ty.is_bool()
    {
        bail!(
            "crubit.rs/errors/unsupported_type: `{ty}` is not layout-compatible with C++'s \
             bit-packed `std::vector<bool>` specialization."
        );
    }

    let Ok(ts) = cpp_type.as_str().parse::<TokenStream>() else {
        bail!("Failed to parse CrubitAttrs.cpp_type for {ty} = {cpp_type}");
    };

    let cpp_type = match code_gen_utils::is_cpp_pointer_type(ts) {
        Some(_) => {
            ensure_ty_is_pointer_like(db, ty)?;
            CcType::Pointer(cpp_type)
        }
        None => CcType::Other(cpp_type),
    };

    Ok(Some((cpp_type, include_paths)))
}

/// Returns a `BridgedType` for an ADT manually annotated with
/// `#[crubit_annotate::cpp_convertible]`. Returns `None` if the type is not annotated with
/// `cpp_convertible`. Returns an error if getting the attributes fails.
fn is_bridged_adt_from_attrs<'tcx>(
    db: &BindingsGenerator<'tcx>,
    ty: Ty<'tcx>,
    attrs: &crubit_attr::CrubitAttrs,
) -> Result<Option<BridgedType<'static>>> {
    let Some(CppConvertibleAttrs {
        include_paths,
        cpp_type,
        cpp_to_rust_converter,
        rust_to_cpp_converter,
    }) = attrs.get_cpp_convertible_attrs(db.crubit_support_path_format())?
    else {
        return Ok(None);
    };

    if include_paths.is_empty() {
        panic!(
            "Failed to parse CrubitAttrs.include_paths for {ty} = {cpp_type}: missing include_path"
        )
    }

    let Ok(ts) = cpp_type.as_str().parse::<TokenStream>() else {
        bail!("Failed to parse CrubitAttrs.cpp_type for {ty} = {cpp_type}");
    };

    Ok(Some(BridgedType::ExternCFuncConverters {
        cpp_type: match code_gen_utils::is_cpp_pointer_type(ts) {
            Some(_) => CcType::Pointer(cpp_type),
            None => CcType::Other(cpp_type),
        },
        include_paths,
        cpp_to_rust_converter,
        rust_to_cpp_converter,
    }))
}

/// Returns whether a type can be made layout-compatible.
///
/// Layout-compatible types include:
/// - Non-bridged types (including `#[crubit_annotate::cpp_layout_equivalent]` types).
/// - Bridged types with layout-compatible alternatives (e.g. `::rs::Option<T>`).
/// - Proto messages.
///
/// Types that are not layout-compatible can only be passed by value (via conversion) in bridgeable
/// locations such as function parameters and return values. They cannot be used behind references
/// or pointers, as struct fields (b/400633609), or as generic arguments of non-bridged types.
pub fn can_be_made_layout_compatible<'tcx>(
    db: &BindingsGenerator<'tcx>,
    ty: Ty<'tcx>,
) -> Result<bool> {
    if is_bridged_type(db, ty)?.is_none() {
        return Ok(true);
    }
    if db.is_proto_message(ty) {
        return Ok(true);
    }
    if let Some(SpecializableKind::Option { some_ty }) = db.classify_ty(ty).specializable_kind() {
        // Option can be made layout-compatible if its only type parameter is.
        return db.can_be_made_layout_compatible(*some_ty);
    }
    Ok(false)
}

fn ensure_layout_compatible_pointee<'tcx>(
    db: &BindingsGenerator<'tcx>,
    pointee: Ty<'tcx>,
) -> Result<()> {
    if !db.can_be_made_layout_compatible(pointee)? {
        bail!(
            "crubit.rs/errors/unsupported_type: `{pointee}` cannot be passed by-pointer because it is not layout-compatible"
        )
    }
    Ok(())
}

/// Returns `Some(BridgedType)` if `ty` is a bridged type that requires conversion across FFI
/// (`#[crubit_annotate::cpp_convertible]` or composable `Option` bridging).
///
/// Layout-compatible C++ type mappings (`#[crubit_annotate::cpp_layout_equivalent]`) are NOT
/// bridged types and return `Ok(None)` here; see [`cpp_layout_equivalent_type`] for those.
///
/// Returns `Ok(None)` if `ty` is not a bridged type, or an error if `ty` is a pointer/reference or
/// generic instantiation containing a non-layout-compatible type, or if its attributes are invalid.
pub fn is_bridged_type<'db, 'tcx>(
    db: &'db BindingsGenerator<'tcx>,
    ty: Ty<'tcx>,
) -> Result<Option<BridgedType<'db>>> {
    // The ABI of bridged types is lifetime-independent, and the Crubit thunks replace all
    // lifetimes with static.
    let ty = replace_all_regions_with_static(db.tcx(), ty);

    let substs_to_check = match db.classify_ty(ty) {
        TyCategory::Adt { substs, category, .. } => match category {
            AdtCategory::NonNull { pointee } => {
                ensure_layout_compatible_pointee(db, *pointee)?;
                return Ok(None);
            }
            AdtCategory::PinRef { inner, .. } | AdtCategory::OtherPin { inner } => {
                // Unlike the other pointer or reference-like types, `Pin` is a `repr(transparent)`
                // wrapper around its inner pointer, so we check the inner type instead.
                return is_bridged_type(db, *inner);
            }
            AdtCategory::Box(BoxKind::PinBox { .. }) => {
                return is_bridged_type(db, substs.type_at(0));
            }
            AdtCategory::CppType { attrs, .. } => {
                if let Some(bridged_type) = is_bridged_adt_from_attrs(db, ty, attrs)? {
                    return Ok(Some(bridged_type));
                }
                *substs
            }
            AdtCategory::Box(BoxKind::Box { .. } | BoxKind::SliceBox { .. } | BoxKind::StrBox)
            | AdtCategory::UnsizedBox { .. } => *substs,
            // Only `cpp_type` ADTs and `Box` spell out their generic type arguments in C++, so
            // only their type arguments are checked below. Other generic ADTs are not supported
            // as generics (b/259749095).
            AdtCategory::CtorWrapper { .. }
            | AdtCategory::Coproduct { .. }
            | AdtCategory::CNil
            | AdtCategory::Other => return Ok(None),
        },
        TyCategory::Specialized { kind } => match kind {
            SpecializableKind::Result { .. } | SpecializableKind::Vec { .. } => {
                // We can't ask for the CrubitAbiType of a Result/Vec, because it will return an
                // Err, so we check for it here and return Ok.
                //
                // This is deliberately checked regardless of `always_specialize_generics`:
                // `Result`/`Vec` are never composable bridged types, they are rendered as
                // `rs_std` template specializations instead. Checking their type arguments
                // would incorrectly reject types such as `Vec<SomeProto>`, whose element type is
                // a (non-layout-compatible) bridged type but is still representable inside the
                // specialization.
                return Ok(None);
            }
            SpecializableKind::Option { .. }
                if !db
                    .crate_features(db.source_crate_num())
                    .contains(CrubitFeature::AlwaysSpecializeGenericsInCppApiFromRust) =>
            {
                // The ADT is an Option, which is a composable bridged type.
                return Ok(Some(BridgedType::Option(
                    &db.crubit_abi_type_from_ty(ty)?.crubit_abi_type,
                )));
            }
            SpecializableKind::Option { .. }
            | SpecializableKind::UserDefined { .. }
            | SpecializableKind::Tuple { .. } => return Ok(None),
        },
        TyCategory::Unit => return Ok(None),
        TyCategory::Other => match ty_kind(ty) {
            ty::TyKind::Ref(_, referent, _) => {
                ensure_layout_compatible_pointee(db, referent)?;
                return Ok(None);
            }
            ty::TyKind::RawPtr(pointee, _) => {
                ensure_layout_compatible_pointee(db, pointee)?;
                return Ok(None);
            }
            _ => return Ok(None),
        },
    };

    for subst in substs_to_check {
        if let Some(ty) = subst.as_type()
            && !db.can_be_made_layout_compatible(ty)?
        {
            bail!(
                "crubit.rs/errors/unsupported_type: non-layout-compatible type `{ty}` cannot be used as a generic parameter."
            );
        }
    }
    Ok(None)
}

// Evaluates a constant (such as the length of an array type).
pub fn evaluate_const_as_u64<'tcx>(tcx: ty::TyCtxt<'tcx>, cst: ty::Const<'tcx>) -> Result<u64> {
    // It would be nice if we knew that these types were already fully normalized.
    let normalized = tcx
        .try_normalize_erasing_regions(
            ty::TypingEnv::fully_monomorphized(),
            ty::Unnormalized::new_wip(cst),
        )
        .unwrap_or_else(|_| panic!("Unable to normalize type constant {{cst}}."));
    #[rustversion::since(2026-09-22)]
    #[rustversion::before(2026-10-13)]
    use ty::consts::ConstExt;
    let Some(target_u64) = normalized.try_to_target_usize(tcx) else {
        bail!("Unable to get size from normalized type constant ({cst} => {normalized}).")
    };
    Ok(target_u64)
}

pub fn check_fn_sig(sig: &ty::FnSig) -> Result<()> {
    if sig.c_variadic() {
        // TODO(b/254097940): Add support for variadic functions.
        bail!("C variadic functions are not supported (b/254097940)");
    }

    Ok(())
}

/// Returns `Ok(())` if no thunk is required.
/// Otherwise returns an error the describes why the thunk is needed.
pub fn is_thunk_required<'tcx>(db: &BindingsGenerator<'tcx>, sig: &ty::FnSig<'tcx>) -> Result<()> {
    match sig.abi() {
        // "C" ABI is okay: since https://rust-lang.github.io/rfcs/2945-c-unwind-abi.html has been
        // accepted, a Rust panic that "escapes" a "C" ABI function is a defined crash. See
        // https://doc.rust-lang.org/nomicon/ffi.html#ffi-and-unwinding.
        rustc_abi::ExternAbi::C { unwind: false } => (),

        // This requires a thunk if the calling C++ frames use `-fno-exceptions`, as it is
        // UB. However, we leave this to the caller: if you use `extern "C-unwind"`, we assume you
        // know what you are doing and do not block you from integrating with exception-enabled C++.
        rustc_abi::ExternAbi::C { unwind: true } => (),

        // All other ABIs trigger thunk generation.  This covers Rust ABI functions, but also
        // ABIs that theoretically are understood both by C++ and Rust (e.g. see
        // `format_cc_call_conv_as_clang_attribute` in `rs_bindings_from_cc/src_code_gen.rs`).
        _ => bail!("Any calling convention other than `extern \"C\"` requires a thunk"),
    };

    ensure!(
        is_c_abi_compatible_by_value(db, sig.output())
            && !matches!(get_callable_info(db.tcx(), sig.output()), Ok(Some(_))),
        "Return type requires a thunk"
    );
    for (i, param_ty) in sig.inputs().iter().enumerate() {
        ensure!(
            is_c_abi_compatible_by_value(db, *param_ty),
            "Type of parameter #{i} requires a thunk"
        );
    }

    Ok(())
}

pub fn replace_all_regions_with_static<'tcx, T>(tcx: TyCtxt<'tcx>, value: T) -> T
where
    T: ty::TypeFoldable<TyCtxt<'tcx>>,
{
    replace_all_regions(
        tcx,
        value,
        ty::TypeFlags::HAS_FREE_LOCAL_REGIONS
            | ty::TypeFlags::HAS_RE_ERASED
            | ty::TypeFlags::HAS_RE_ERROR,
        tcx.lifetimes.re_static,
    )
}

/// Erases all non-bound regions in `value`, so that they are not printed (e.g. in error messages).
pub fn erase_all_regions<'tcx, T>(tcx: TyCtxt<'tcx>, value: T) -> T
where
    T: ty::TypeFoldable<TyCtxt<'tcx>>,
{
    replace_all_regions(tcx, value, ty::TypeFlags::HAS_FREE_REGIONS, tcx.lifetimes.re_erased)
}

/// Replaces all non-bound regions in `value` with `region`.
fn replace_all_regions<'tcx, T>(
    tcx: TyCtxt<'tcx>,
    value: T,
    flags: ty::TypeFlags,
    region: ty::Region<'tcx>,
) -> T
where
    T: ty::TypeFoldable<TyCtxt<'tcx>>,
{
    if !value.has_type_flags(flags) {
        return value;
    }

    struct RegionReplacer<'tcx> {
        tcx: TyCtxt<'tcx>,
        flags: ty::TypeFlags,
        region: ty::Region<'tcx>,
    }

    impl<'tcx> ty::TypeFolder<TyCtxt<'tcx>> for RegionReplacer<'tcx> {
        fn cx(&self) -> TyCtxt<'tcx> {
            self.tcx
        }
        fn fold_region(&mut self, r: ty::Region<'tcx>) -> ty::Region<'tcx> {
            if matches!(r.kind(), ty::RegionKind::ReBound(..)) {
                r
            } else {
                self.region
            }
        }
        fn fold_ty(&mut self, t: Ty<'tcx>) -> Ty<'tcx> {
            if !t.has_type_flags(self.flags) {
                return t;
            }
            t.super_fold_with(self)
        }
        fn fold_const(&mut self, c: ty::Const<'tcx>) -> ty::Const<'tcx> {
            if !c.has_type_flags(self.flags) {
                return c;
            }
            c.super_fold_with(self)
        }
    }

    value.fold_with(&mut RegionReplacer { tcx, flags, region })
}

pub fn check_feature_enabled_on_self_and_all_deps(
    db: &BindingsGenerator,
    feature: crubit_feature::CrubitFeature,
) -> bool {
    db.crate_name_to_features().values().all(|crate_features| crate_features.contains(feature))
}

fn has_slice_layout_representation(backend_repr: BackendRepr) -> bool {
    rustversion::select! {
        before(2026-07-09) => matches!(
            backend_repr,
            BackendRepr::ScalarPair(
                Scalar::Initialized { value: Primitive::Pointer(AddressSpace(_)), .. },
                Scalar::Initialized {
                    value: Primitive::Int(Integer::I32 | Integer::I64, signedness),
                    ..
                }
            ) if !is_signed(signedness)
        ),
        _ => matches!(
            backend_repr,
            BackendRepr::ScalarPair {
                a: Scalar::Initialized { value: Primitive::Pointer(AddressSpace(_)), .. },
                b: Scalar::Initialized {
                    value: Primitive::Int(Integer::I32 | Integer::I64, signedness),
                    ..
                },
                ..
            } if !is_signed(signedness)
        ),
    }
}

/// Checks that `ty` has the same ABI as `::rs::SliceRef`.
pub fn check_slice_layout<'tcx>(tcx: TyCtxt<'tcx>, ty: Ty<'tcx>) {
    // Check the assumption from `rust_builtin_type_abi_assumptions.md` that Rust's
    // slice has the same ABI as `::rs::SliceRef`.
    let layout = tcx
        .layout_of(ty::TypingEnv::fully_monomorphized().as_query_input(ty))
        .expect("`layout_of` is expected to succeed for `{ty}` type")
        .layout;

    let data_layout = tcx.data_layout();
    let ptr_size = data_layout.pointer_size().bytes();
    let ptr_align = data_layout.pointer_align().bytes();

    assert_eq!(ptr_align, layout.align().bytes());
    assert_eq!(2 * ptr_size, layout.size().bytes());
    assert!(has_slice_layout_representation(layout.backend_repr()));
}

#[derive(Debug, Clone, PartialEq)]
pub enum CcType {
    Pointer(Symbol),
    Other(Symbol),
}

impl AsRef<str> for CcType {
    fn as_ref(&self) -> &str {
        match self {
            CcType::Other(cpp_type) | CcType::Pointer(cpp_type) => cpp_type.as_str(),
        }
    }
}

pub fn format_with_cc_body(
    ns: &NamespaceQualifier,
    mut tokens: TokenStream,
    attributes: Vec<TokenStream>,
) -> Result<TokenStream> {
    if tokens.is_empty() {
        return Ok(quote! {});
    }
    let mut namespaces = ns.parts().map(|s| format_cc_ident(s)).collect::<Result<Vec<_>>>()?;

    // Nested namespace syntax does not accept attributes (see b/445613694), so we have to split out
    // the with-attribute decl to contain only the trailing namespace.
    if !attributes.is_empty() {
        let innermost_namespace = namespaces
            .pop()
            .expect("there should be at least one namespace if there are attributes");
        tokens = quote! {
            __NEWLINE__
            namespace #(#attributes)* #innermost_namespace { __NEWLINE__
                #tokens __NEWLINE__
            } __NEWLINE__
        };
    }

    if !namespaces.is_empty() {
        tokens = quote! {
            __NEWLINE__
            namespace #(#namespaces)::* { __NEWLINE__
                #tokens __NEWLINE__
            } __NEWLINE__
        };
    }
    Ok(tokens)
}

/// Unpacks a `{Param...}` splat type argument into its constituent element types.
///
/// Accepts either a flat tuple `(T0, ..., TN)` or a right-nested
/// `Coproduct<T0, Coproduct<..., CNil>>` type list with between 1 and 254 elements,
/// and returns an error otherwise.
fn unpack_variant_type_list<'tcx>(
    db: &BindingsGenerator<'tcx>,
    ty: ty::Ty<'tcx>,
    splat_placeholder: &str,
) -> Result<Vec<ty::Ty<'tcx>>> {
    let elements: Vec<ty::Ty<'tcx>> = match db.classify_ty(ty) {
        TyCategory::Specialized { kind: SpecializableKind::Tuple { types } } => {
            types.iter().collect()
        }
        TyCategory::Unit => Vec::new(),
        TyCategory::Adt { .. } | TyCategory::Specialized { .. } | TyCategory::Other => {
            let mut elements = Vec::new();
            let mut cur = ty;
            let mut terminated = false;
            loop {
                match db.classify_ty(cur) {
                    TyCategory::Adt {
                        category: AdtCategory::Coproduct { head_and_tail: Some((head, tail)) },
                        ..
                    } => {
                        elements.push(*head);
                        cur = *tail;
                    }
                    TyCategory::Adt { substs, category: AdtCategory::CNil, .. }
                        if substs.is_empty() =>
                    {
                        terminated = true;
                        break;
                    }
                    _ => break,
                }
            }
            if !terminated {
                if cur == ty {
                    bail!(
                        "Unable to splat `{splat_placeholder}`: expected a tuple or `Coproduct<..., CNil>` type list, got `{ty}`"
                    );
                }
                bail!(
                    "Unable to splat `{splat_placeholder}` in `{ty}`: expected `Coproduct<..., CNil>` tail, got `{cur}`"
                );
            }
            elements
        }
    };
    if elements.is_empty() || elements.len() >= 255 {
        bail!(
            "Unable to splat `{splat_placeholder}` in `{ty}`: std::variant must have between 1 and 254 types, got {}",
            elements.len()
        );
    }
    Ok(elements)
}
