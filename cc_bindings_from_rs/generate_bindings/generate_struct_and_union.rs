// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
#![feature(cfg_accessible)]
#![feature(rustc_private)]
#![feature(stmt_expr_attributes)]
#![feature(proc_macro_hygiene)]

extern crate rustc_abi;
extern crate rustc_hir;
extern crate rustc_infer;
extern crate rustc_middle;
extern crate rustc_span;
extern crate rustc_trait_selection;

use avoid_colliding_types::{AvoidCollidingTypes, TypeCollisionRisk};
use format_type::{
    classify_ref_for_cc, format_cc_ident, get_cc_template_args, replace_all_regions_with_static,
    CcParamTy, CcRefKind,
};
use generate_comment::{
    capture_for_kythe, generate_deprecated_tag, generate_doc_comment, generate_must_use_tag,
};
use generate_ctor::{
    generate_copy_ctor_and_assignment_operator, generate_default_ctor,
    generate_move_ctor_and_assignment_operator,
};
use generate_enum::{
    anonymous_field_ident, int_literal_of_ty, scalar_value_to_string, scalar_value_to_tokens,
};
use generate_function::{
    bool_constraint_template_prefix, cc_param_to_c_abi, format_variant_ctor_cc_name,
    generate_thunk_call, Param, ThunkSelfParameter,
};
use generate_function_thunk::{
    generate_ctor_thunk_call, generate_trait_thunks, trait_method_thunk_name, TraitThunks,
};
use generate_unsupported::{generate_unsupported_def_with_args, report_must_bind_error};

use arc_anyhow::{Context, Result};
use code_gen_utils::{
    format_nonportable_cc_type_name, make_rs_ident, make_rs_lifetime_ident, CcInclude,
};
use database::code_snippet::{
    ApiSnippets, CcPrerequisites, CcSnippet, CcSnippets, RsSnippet, StdHashTemplateSpecialization,
    TemplateSpecialization, TraitImplTemplateSpecialization,
};
use database::{
    AdtCategory, AdtCoreBindings, BindingsGenerator, CoreBindingsCommon, GenericArgs,
    MoveCodegenStyle, SpecializableKind, StaticMethodMode, TyCategory, TypeLocation,
};
use error_report::{anyhow, bail, ensure};
use flagset::FlagSet;
use itertools::{Either, Itertools};
use proc_macro2::{Ident, Literal, TokenStream};
use query_compiler::{
    field_def_is_pub_and_stable, get_layout, get_tag_size_with_padding, get_validated_layout,
    is_copy, normalize_ty, should_receive_bindings, SortedByDef,
};
use quote::{format_ident, quote};
use rustc_abi::{Endian, FieldIdx, FieldsShape, LayoutData, VariantIdx, Variants};

use rustc_middle::mir::{ConstValue, Mutability};
use rustc_middle::ty::fast_reject::DeepRejectCtxt;
use rustc_middle::ty::layout::PrimitiveExt;
use rustc_middle::ty::{self, AssocKind, Flags, Ty, TyCtxt, TyKind, TypeFlags};
use rustc_span::def_id::{CrateNum, DefId, LOCAL_CRATE};
use rustc_span::symbol::{sym, Symbol};
use std::borrow::Cow;
use std::collections::{HashMap, HashSet};
use std::iter::once;
use std::rc::Rc;

pub fn has_type_or_const_vars() -> TypeFlags {
    TypeFlags::HAS_TY_PARAM
        | TypeFlags::HAS_CT_PARAM
        | TypeFlags::HAS_TY_INFER
        | TypeFlags::HAS_CT_INFER
        | TypeFlags::HAS_TY_PLACEHOLDER
        | TypeFlags::HAS_CT_PLACEHOLDER
        | TypeFlags::HAS_TY_BOUND
        | TypeFlags::HAS_CT_BOUND
}

pub fn adt_core_bindings_needs_drop<'tcx>(
    bindings: &AdtCoreBindings<'tcx>,
    tcx: TyCtxt<'tcx>,
) -> bool {
    bindings.common.self_ty.needs_drop(tcx, ty::TypingEnv::fully_monomorphized())
}

/// Similar to the method `TyCtxt::non_blanket_impls_for_ty` but checks for precise self_ty matching
/// of the impl rather than SimplifiedType. This is important for generics, so we don't return impls
/// from other instantiations when we query for something like `impl From<T> for NonZero<u32>`.
pub fn non_blanket_impls_for_ty<'tcx, 'a>(
    db: &'a BindingsGenerator<'tcx>,
    trait_def_id: DefId,
    self_ty: Ty<'tcx>,
) -> impl Iterator<Item = (DefId, GenericArgs<'tcx>)> + 'a {
    non_blanket_impls_for_ty_with_mode(db, trait_def_id, self_ty, ImplMatchMode::SelfTy)
}

fn non_blanket_impls_for_ty_with_mode<'tcx, 'a>(
    db: &'a BindingsGenerator<'tcx>,
    trait_def_id: DefId,
    self_ty: Ty<'tcx>,
    mode: ImplMatchMode,
) -> impl Iterator<Item = (DefId, GenericArgs<'tcx>)> + 'a {
    db.tcx().non_blanket_impls_for_ty(trait_def_id, self_ty).filter_map(move |impl_id| {
        let impl_args = does_impl_apply_with_mode(db, impl_id, self_ty, mode)?;
        Some((impl_id, impl_args))
    })
}
/// Returns the Rust underlying type of the `cpp_enum` struct specified by the given def id.
pub fn cpp_enum_rust_underlying_type(tcx: TyCtxt, def_id: DefId) -> Result<Ty> {
    let fields = tcx.adt_def(def_id).all_fields().collect::<Vec<_>>();
    if fields.len() != 1 {
        return Err(anyhow!(
            "Expected exactly one field in cpp_enum struct, got {:?}",
            fields.len()
        ));
    }

    let field_def_id = fields[0].did;
    let field_ty = normalize_ty(
        tcx,
        tcx.param_env(field_def_id),
        tcx.type_of(field_def_id).instantiate_identity(),
    );

    Ok(field_ty)
}

/// Returns the C++ underlying type of the `cpp_enum` struct specified by the given def id.
pub fn cpp_enum_cpp_underlying_type<'db, 'tcx>(
    db: &'db BindingsGenerator<'tcx>,
    def_id: DefId,
) -> Result<&'db CcSnippet<'tcx>> {
    let field_type = cpp_enum_rust_underlying_type(db.tcx(), def_id)?;
    db.format_ty_for_cc(field_type, TypeLocation::Field)
}

/// Formats a struct that is annotated with the `cpp_enum` attribute.
///
/// The Rust definition for an item annotation with `cpp_enum` is expected to be a repr-transparent
/// struct with a single field. Example:
///
/// ```rs
/// #[crubit_annotate::cpp_enum("enum class")]
/// #[repr(transparent)]
/// pub struct MyEnum(i32);
///
/// impl MyEnum {
///     pub const VARIANT_0: MyEnum = MyEnum(0);
///     pub const VARIANT_1: MyEnum = MyEnum(1);
///     // ...
/// }
/// ```
///
/// This will generate (approximately) the following C++ code:
///
/// ```c++
/// enum class MyEnum : ::std::int32_t {
///     VARIANT_0 = 0,
///     VARIANT_1 = 1,
///     // ...
/// };
/// ```
fn generate_cpp_enum<'tcx>(
    db: &BindingsGenerator<'tcx>,
    core: &AdtCoreBindings<'tcx>,
) -> ApiSnippets<'tcx> {
    let tcx = db.tcx();
    let enumeration_cc_name = &core.common.cc_short_name;

    // Generate relevant attributes.
    let rs_type = core.rs_fully_qualified_name.to_string();
    let mut attributes = vec![quote! {CRUBIT_INTERNAL_RUST_TYPE(#rs_type)}];
    let def_id = core.def_id.expect("cpp_enum requires a valid DefId");
    if let Some(tag) = generate_must_use_tag(tcx, def_id) {
        attributes.push(tag);
    }
    if let Some(tag) = generate_deprecated_tag(tcx, def_id) {
        attributes.push(tag);
    }

    // Generate the enumerator list.
    let enumerator_lines: Vec<TokenStream> = tcx
        .inherent_impls(def_id)
        .iter()
        .copied()
        .sorted_by_def(tcx)
        .flat_map(|impl_id| tcx.associated_items(impl_id).in_definition_order())
        .filter_map(|assoc_item| {
            if !is_supported_associated_item(tcx, assoc_item.def_id) {
                return None;
            }
            let ty::AssocKind::Const { .. } = assoc_item.kind else {
                db.fatal_errors().report(&format!(
                    "C++ enums can only have `const`s as public items, found: {:?}",
                    assoc_item.kind
                ));
                return None;
            };
            let Some(name) = assoc_item.opt_name() else {
                // Anonymous associated constants (`pub const _: ...`) do not define a named
                // enumerator.
                return None;
            };
            let enumerator_name = format_cc_ident(name.as_str()).unwrap();
            let opt_doc_comment = if db.kythe_annotations() {
                generate_doc_comment(db, assoc_item.def_id)
            } else {
                TokenStream::new()
            };
            let bracketed_enumerator_name = capture_for_kythe(db, &enumerator_name);
            let value_kind = *cpp_enum_rust_underlying_type(tcx, def_id).unwrap().kind();
            let scalar = match tcx.const_eval_poly(assoc_item.def_id).unwrap() {
                ConstValue::Scalar(scalar) => scalar,
                other => {
                    panic!("Unexpected non-scalar ConstValue type in cpp_enum: {other:?}")
                }
            };
            let enumerator_value = scalar_value_to_tokens(tcx, scalar, value_kind).unwrap();

            Some(quote! { #opt_doc_comment #bracketed_enumerator_name = #enumerator_value, })
        })
        .collect();

    let doc_comment = generate_doc_comment(db, def_id);
    let keyword = &core.common.keyword;
    let underlying_cc_type_snippet = cpp_enum_cpp_underlying_type(db, def_id).unwrap();
    let bracketed_enumeration_cc_name = capture_for_kythe(db, enumeration_cc_name);

    let mut main_api = underlying_cc_type_snippet.map_snippets(|underlying_cc_type| {
        quote! {
            __NEWLINE__ #doc_comment
            #keyword #(#attributes)* #bracketed_enumeration_cc_name : #underlying_cc_type {
                #( __NEWLINE__ #enumerator_lines)*
            };
            __NEWLINE__
        }
    });
    main_api.prereqs.includes.insert(db.support_header("annotations_internal.h"));

    let cc_details = CcSnippet::default();
    let rs_details = RsSnippet::new(quote! {});

    ApiSnippets { main_api, cc_details, rs_details }
}

/// Returns true if the associated item should generate bindings.
///
/// Associated items don't have a canonical name because they can be accessed through their parent
/// type even if they're not publicly exported from the crate. Because of this an associated item
/// should receive bindings if it's definition is marked public and it is not marked #[unstable].
///
/// We rely on callers to ensure that we only try to generate bindings for associated items of types
/// that are publicly reachable.
fn is_supported_associated_item<'tcx>(tcx: TyCtxt<'tcx>, def_id: DefId) -> bool {
    tcx.visibility(def_id).is_public()
        && tcx.lookup_stability(def_id).is_none_or(|stability| stability.is_stable())
        && is_trait_method_of_impl_lookup_stable(tcx, def_id)
}

fn is_trait_method_of_impl_lookup_stable<'tcx>(tcx: TyCtxt<'tcx>, impl_assoc_id: DefId) -> bool {
    let Some(impl_id) = tcx.trait_impl_of_assoc(impl_assoc_id) else {
        // For inherent impls, we don't need to perform this check because the associated item is
        // the only place an unstable attribute could live.
        return true;
    };
    let trait_to_impl_map = tcx.impl_item_implementor_ids(impl_id);
    trait_to_impl_map
        .items()
        .filter_map(
            |(trait_id, impl_id)| {
                if *impl_id == impl_assoc_id {
                    Some(trait_id)
                } else {
                    None
                }
            },
        )
        .get_only()
        .map(|trait_id| {
            tcx.lookup_stability(*trait_id).is_none_or(|stability| stability.is_stable())
        })
        .expect("Associated trait item should be defined on it's trait")
}

pub fn generate_associated_item<'db, 'tcx>(
    db: &'db BindingsGenerator<'tcx>,
    assoc_item: &ty::AssocItem,
    member_function_names: &mut HashSet<String>,
    generic_args: Option<GenericArgs<'tcx>>,
    method_name_override: Option<&'static str>,
    static_method_mode: StaticMethodMode,
) -> Option<Cow<'db, ApiSnippets<'tcx>>> {
    let tcx = db.tcx();
    let def_id = assoc_item.def_id;
    if !is_supported_associated_item(tcx, def_id) {
        return None;
    }
    // Associated items resolve names via `symbol_unqualified_name`, which - unlike
    // `symbol_canonical_name` - does not consult `should_receive_bindings`.
    if should_receive_bindings(db, def_id).is_err() {
        return None;
    }
    let args = generic_args.unwrap_or_else(database::empty_generic_args);
    generate_unsupported::error_scope!(db, def_id, args);
    let result = match assoc_item.kind {
        ty::AssocKind::Fn { .. } => {
            db.generate_function(def_id, generic_args, method_name_override, static_method_mode).map(Cow::Borrowed).inspect(|_binding| {
                // If `generate_function` succeeds, record the method in `member_function_names`.
                let Some(unqualified_name) = db.symbol_unqualified_name(def_id) else {
                    panic!("Associated item should have an unqualified name: {}", tcx.def_path_str(def_id));
                };
                let cpp_name = unqualified_name.cpp_name.to_string();
                let was_inserted = member_function_names.insert(cpp_name.clone());
                assert!(
                    was_inserted, // Bindings for Rust/user-named items are given priority.
                    "Unexpected (user-named 'members' are handled first) naming conflict: {cpp_name}",
            );
            })
        }
        ty::AssocKind::Const { .. } => {
            // Anonymous associated constants (`pub const _: ...`) cannot be named or referenced.
            let _ = assoc_item.opt_name()?;
            generate_const(db, def_id, generic_args).map(Cow::Owned)
        }
        // TODO: b/405132277 - Rust does not support inherent associated types, but should support
        // associated types when adding traits.
        ty::AssocKind::Type { .. } => {
            assoc_item
                .opt_name()
                .zip(tcx.trait_impl_of_assoc(def_id))
                .ok_or(anyhow!("Associated types with no name are not supported."))
                .and_then(|(name, impl_id)| {
                    let trait_ref = get_trait_ref_from_impl_id(tcx, impl_id);
                    let trait_rs_name = db
                        .symbol_canonical_name(trait_ref.def_id)
                        .expect("Trait impl should have a canonical name.")
                        .format_for_rs();
                    // The first argument of a trait ref is the self type.
                    let self_ty = trait_ref.args.type_at(0);
                    let alias_type = normalize_ty(
                        tcx,
                        tcx.param_env(def_id),
                        tcx.type_of(def_id).instantiate_identity(),
                    );
                    let rs_type_spelling = format!("<{} as {}>::{}", self_ty, trait_rs_name, name);
                    let is_iterator_item = name == sym::Item
                        && (Some(trait_ref.def_id) == tcx.get_diagnostic_item(sym::Iterator)
                            || Some(trait_ref.def_id)
                                == tcx.get_diagnostic_item(sym::IntoIterator));
                    let type_location = if is_iterator_item {
                        TypeLocation::IteratorItem
                    } else {
                        TypeLocation::Other
                    };
                    create_type_alias_with_rs_type(
                        db,
                        def_id,
                        &rs_type_spelling,
                        name.as_str(),
                        alias_type,
                        type_location,
                        &[],
                    )
                    .map(|snippet| Cow::Owned(snippet.into_main_api()))
                })
        }
    };
    match result {
        Err(err) => {
            if crubit_attr::get_attrs(tcx, def_id).unwrap().must_bind {
                report_must_bind_error(db, def_id, args, &err);
            }
            Some(Cow::Owned(
                generate_unsupported_def_with_args(db, def_id, args, err).into_main_api(),
            ))
        }
        Ok(result) => Some(result),
    }
}

fn erase_regions<'tcx>(tcx: TyCtxt<'tcx>, ty: Ty<'tcx>) -> Ty<'tcx> {
    tcx.erase_and_anonymize_regions(ty)
}

fn get_instantiated_trait_ref<'tcx>(
    tcx: TyCtxt<'tcx>,
    impl_id: DefId,
    impl_args: GenericArgs<'tcx>,
) -> ty::TraitRef<'tcx> {
    let middle_trait_header = tcx.impl_trait_header(impl_id);
    normalize_ty(
        tcx,
        tcx.param_env(impl_id),
        middle_trait_header.trait_ref.instantiate(tcx, impl_args),
    )
}

fn get_trait_ref_from_impl_id<'tcx>(tcx: TyCtxt<'tcx>, impl_id: DefId) -> ty::TraitRef<'tcx> {
    get_instantiated_trait_ref(tcx, impl_id, ty::GenericArgs::identity_for_item(tcx, impl_id))
}

/// Specifies how an uninstantiated impl is matched against a target type during fast-rejection.
#[derive(Clone, Copy)]
enum ImplMatchMode {
    /// Match the impl's `Self` type (`impl ... for SelfTy`).
    SelfTy,
    /// Match the impl's `Self` type, excluding blanket reference impls (`impl<T, ...> Trait for
    /// &T`) whose uninstantiated referent is a bare type parameter.
    NonBlanketRefSelfTy,
    /// Match the trait impl's first generic argument (`impl Trait<Arg, ...> for ...`).
    FirstTraitArg,
}

/// Fast-rejects impls that cannot match `target_ty` before memoizing or constructing a full
/// `InferCtxt` and `ObligationCtxt`.
fn may_impl_apply<'tcx>(
    tcx: TyCtxt<'tcx>,
    impl_id: DefId,
    target_ty: Ty<'tcx>,
    mode: ImplMatchMode,
) -> bool {
    let uninstantiated_ty = match mode {
        ImplMatchMode::SelfTy => tcx.type_of(impl_id).skip_binder(),
        ImplMatchMode::NonBlanketRefSelfTy => {
            let self_ty = tcx.type_of(impl_id).skip_binder();
            // A `SimplifiedType::Ref` bucket does not discriminate on the referent, so it also
            // holds blanket impls like `impl<A, B> PartialEq<&B> for &A`. Exclude impls whose
            // uninstantiated referent is a bare type parameter.
            if matches!(
                self_ty.kind(),
                ty::TyKind::Ref(_, referent_ty, _) if matches!(referent_ty.kind(), ty::TyKind::Param(_))
            ) {
                return false;
            }
            self_ty
        }
        ImplMatchMode::FirstTraitArg => {
            tcx.impl_trait_header(impl_id).trait_ref.skip_binder().args.type_at(1)
        }
    };
    DeepRejectCtxt::relate_rigid_infer(tcx).types_may_unify(target_ty, uninstantiated_ty)
}

fn does_impl_apply<'tcx>(
    db: &BindingsGenerator<'tcx>,
    impl_id: DefId,
    target_ty: Ty<'tcx>,
) -> Option<GenericArgs<'tcx>> {
    does_impl_apply_with_mode(db, impl_id, target_ty, ImplMatchMode::SelfTy)
}

fn does_impl_apply_with_mode<'tcx>(
    db: &BindingsGenerator<'tcx>,
    impl_id: DefId,
    target_ty: Ty<'tcx>,
    mode: ImplMatchMode,
) -> Option<GenericArgs<'tcx>> {
    if !may_impl_apply(db.tcx(), impl_id, target_ty, mode) {
        return None;
    }
    match mode {
        ImplMatchMode::SelfTy | ImplMatchMode::NonBlanketRefSelfTy => {
            db.does_impl_apply_memoized(impl_id, target_ty)
        }
        ImplMatchMode::FirstTraitArg => {
            db.does_trait_impl_apply_by_first_arg_memoized(impl_id, target_ty)
        }
    }
}

fn does_trait_impl_apply_by_first_arg<'tcx>(
    db: &BindingsGenerator<'tcx>,
    impl_id: DefId,
    target_ty: Ty<'tcx>,
) -> Option<GenericArgs<'tcx>> {
    does_impl_apply_with_mode(db, impl_id, target_ty, ImplMatchMode::FirstTraitArg)
}

pub fn does_impl_apply_memoized<'tcx>(
    db: &BindingsGenerator<'tcx>,
    impl_id: DefId,
    target_ty: Ty<'tcx>,
) -> Option<GenericArgs<'tcx>> {
    does_impl_apply_inner(db.tcx(), impl_id, target_ty, /* match_first_trait_arg= */ false)
}

pub fn does_trait_impl_apply_by_first_arg_memoized<'tcx>(
    db: &BindingsGenerator<'tcx>,
    impl_id: DefId,
    target_ty: Ty<'tcx>,
) -> Option<GenericArgs<'tcx>> {
    does_impl_apply_inner(db.tcx(), impl_id, target_ty, /* match_first_trait_arg= */ true)
}

fn does_impl_apply_inner<'tcx>(
    tcx: TyCtxt<'tcx>,
    impl_id: DefId,
    target_ty: Ty<'tcx>,
    match_first_trait_arg: bool,
) -> Option<GenericArgs<'tcx>> {
    use rustc_infer::infer::TyCtxtInferExt;
    use rustc_infer::traits::{Obligation, ObligationCause};
    use rustc_trait_selection::infer::canonical::ir::TypingMode;
    use rustc_trait_selection::traits::ObligationCtxt;

    let infcx = tcx.infer_ctxt().build(TypingMode::non_body_analysis());
    let ocxt = ObligationCtxt::new_with_diagnostics(&infcx);
    let cause = ObligationCause::dummy(); // RESPECTFUL_TERMS_EXCEPTION

    let impl_args = infcx.fresh_args_for_item(tcx.def_span(impl_id), impl_id);
    let param_env = tcx.param_env(impl_id);

    let instantiated_impl_ty = if match_first_trait_arg {
        let trait_ref = ocxt.normalize(
            &cause,
            param_env,
            tcx.impl_trait_header(impl_id).trait_ref.instantiate(tcx, impl_args),
        );
        trait_ref.args.type_at(1)
    } else {
        ocxt.normalize(&cause, param_env, tcx.type_of(impl_id).instantiate(tcx, impl_args))
    };

    if ocxt.eq(&cause, param_env, instantiated_impl_ty, target_ty).is_err() {
        return None;
    }

    #[cfg_accessible(rustc_middle::ty::GenericPredicates)]
    let predicates = tcx.predicates_of(impl_id);
    #[cfg_accessible(rustc_middle::ty::GenericClauses)]
    let predicates = tcx.clauses_of(impl_id);

    for (predicate, _span) in predicates.instantiate(tcx, impl_args) {
        let predicate = ocxt.normalize(&cause, param_env, predicate);
        ocxt.register_obligation(Obligation::new(tcx, cause.clone(), param_env, predicate));
    }

    use ty::TypeVisitableExt;

    ocxt.evaluate_obligations_error_on_ambiguity()
        .into_iter()
        .next()
        .is_none()
        .then(|| {
            // We need the `return` here so this is a statement we can apply our cfg_accessible
            // proc macro attributes to.
            #[cfg_accessible(rustc_infer::infer::resolve::OpportunisticVarResolver)]
            #[allow(clippy::needless_return)]
            return infcx.resolve_vars_if_possible(impl_args);
            #[cfg_accessible(rustc_infer::infer::resolve::DeepResolverIgnoringRegions)]
            #[allow(clippy::needless_return)]
            return infcx.deeply_resolve_ignoring_regions(impl_args);
        })
        .filter(|resolved| !resolved.has_non_region_infer())
        .map(|resolved| {
            ty::GenericArgs::for_item(tcx, impl_id, |param_def, _| {
                // This check preserves lifetimes in the generated bindings.
                if matches!(param_def.kind, ty::GenericParamDefKind::Lifetime) {
                    tcx.mk_param_from_def(param_def)
                } else {
                    tcx.erase_and_anonymize_regions(resolved[param_def.index as usize])
                }
            })
        })
}

#[must_use]
pub fn is_recursive_specialization<'tcx>(
    tcx: TyCtxt<'tcx>,
    self_ty: Ty<'tcx>,
    target_ty: Ty<'tcx>,
) -> bool {
    // Coarse grain calculation of type depth for preventing infinite type expansion.
    fn type_depth<'tcx>(ty: Ty<'tcx>) -> usize {
        match ty.kind() {
            TyKind::Adt(_, args) => 1 + args.types().map(type_depth).max().unwrap_or(0),
            TyKind::Tuple(tys) => 1 + tys.iter().map(type_depth).max().unwrap_or(0),
            TyKind::Ref(_, referent, _) => 1 + type_depth(*referent),
            TyKind::RawPtr(pointee, _) => 1 + type_depth(*pointee),
            TyKind::Slice(elem) | ty::TyKind::Array(elem, _) => 1 + type_depth(*elem),
            _ => 1,
        }
    }
    let self_ty = erase_regions(tcx, self_ty);
    let target_ty = erase_regions(tcx, target_ty);

    // We don't want to exclude methods that list the self type as a parameter (such as inherent
    // methods).
    if self_ty == target_ty {
        return false;
    }

    // 1. Self-containment: if target_ty contains self_ty anywhere as a subterm (e.g. Self ->
    //    Wrapper<Self>)
    // 2. Same-template inductive growth: Foo<T> -> Foo<Ref<T>> if any nested ADT inside target_ty
    //    (or target_ty itself) has the same DefId as self_ty and is deeper (e.g.
    //    Result<Date<Ref<T>>, Error>)
    let self_adt = self_ty.ty_adt_def();
    let self_ty_depth = type_depth(self_ty);
    let is_recursive = target_ty.walk().filter_map(|arg| arg.as_type()).any(|sub_ty| {
        sub_ty == self_ty
            || matches!(
                (self_adt, sub_ty.ty_adt_def()),
                (Some(a), Some(b)) if a.did() == b.did() && type_depth(sub_ty) > self_ty_depth
            )
    });

    // 3. Arbitrary depth limit to avoid infinite recursion.
    is_recursive || type_depth(target_ty) >= 6
}

#[must_use]
fn snippets_introduce_recursive_specialization<'tcx>(
    tcx: TyCtxt<'tcx>,
    self_ty: Ty<'tcx>,
    snippets: &ApiSnippets<'tcx>,
) -> bool {
    snippets
        .main_api
        .prereqs
        .all_template_specializations()
        .chain(snippets.cc_details.prereqs.all_template_specializations())
        .any(|spec| match spec {
            TemplateSpecialization::Adt(adt) => {
                // Because we eagerly instantiate all template specializations, we need
                // to guard against infinite recursion. This can arise from inherent
                // methods or operator impls that use Self as a template argument of
                // another specialization, among other things.
                is_recursive_specialization(tcx, self_ty, adt.self_ty_rs)
            }
            _ => false,
        })
}

fn trait_impls_by_argument_adt<'tcx>(
    tcx: TyCtxt<'tcx>,
    crate_num: CrateNum,
    trait_id: DefId,
) -> HashMap<DefId, Vec<DefId>> {
    let impls_iter: Box<dyn Iterator<Item = DefId>> = if crate_num == LOCAL_CRATE {
        Box::new(tcx.local_trait_impls(trait_id).iter().map(|impl_id| impl_id.to_def_id()))
    } else {
        Box::new(
            tcx.implementations_of_trait((crate_num, trait_id)).iter().map(|(impl_id, _)| *impl_id),
        )
    };
    let mut map: HashMap<DefId, Vec<DefId>> = HashMap::new();
    for impl_id in impls_iter {
        let trait_ref = get_trait_ref_from_impl_id(tcx, impl_id);
        let ty::TyKind::Adt(adt_def, _) = trait_ref.args.type_at(1).kind() else {
            continue;
        };
        map.entry(adt_def.did()).or_default().push(impl_id);
    }
    map
}

pub fn from_trait_impls_by_argument<'tcx>(
    db: &BindingsGenerator<'tcx>,
    crate_num: CrateNum,
) -> HashMap<DefId, Vec<DefId>> {
    let tcx = db.tcx();
    let from_trait = tcx.get_diagnostic_item(sym::From).expect("Could not find From trait");
    trait_impls_by_argument_adt(tcx, crate_num, from_trait)
}

pub fn into_trait_impls_by_destination<'tcx>(
    db: &BindingsGenerator<'tcx>,
    crate_num: CrateNum,
) -> HashMap<DefId, Vec<DefId>> {
    let tcx = db.tcx();
    let into_trait = tcx.get_diagnostic_item(sym::Into).expect("Could not find Into trait");
    trait_impls_by_argument_adt(tcx, crate_num, into_trait)
}

enum ConversionSource<'db> {
    SelfTrait(DefId),
    TargetAdtMap(&'db HashMap<DefId, Vec<DefId>>),
}

struct ConversionImpl<'db, 'tcx> {
    ty: Ty<'tcx>,
    cc_ty: &'db CcSnippet<'tcx>,
    impl_id: DefId,
    impl_args: GenericArgs<'tcx>,
}

fn conversion_impls<'db, 'tcx>(
    db: &'db BindingsGenerator<'tcx>,
    self_ty: Ty<'tcx>,
    def_id: DefId,
    source: ConversionSource<'db>,
    cc_location: TypeLocation,
    extra_filter: impl Fn(Ty<'tcx>) -> bool + 'db,
) -> impl Iterator<Item = ConversionImpl<'db, 'tcx>> + 'db {
    let tcx = db.tcx();
    let has_non_lifetime_generics = query_compiler::has_non_lifetime_generics(tcx, def_id);
    let (ty_arg_index, candidates) = match source {
        ConversionSource::SelfTrait(trait_id) => {
            (1, Either::Left(non_blanket_impls_for_ty(db, trait_id, self_ty)))
        }
        ConversionSource::TargetAdtMap(map) => (
            0,
            Either::Right(map.get(&def_id).into_iter().flatten().filter_map(move |&impl_id| {
                let impl_args = does_trait_impl_apply_by_first_arg(db, impl_id, self_ty)?;
                Some((impl_id, impl_args))
            })),
        ),
    };
    candidates.filter_map(move |(impl_id, impl_args)| {
        let trait_ref = get_instantiated_trait_ref(tcx, impl_id, impl_args);
        let other_ty = trait_ref.args.type_at(ty_arg_index);
        if other_ty.flags().intersects(has_type_or_const_vars()) {
            return None;
        }
        if has_non_lifetime_generics && is_recursive_specialization(tcx, self_ty, other_ty) {
            return None;
        }
        if !extra_filter(other_ty) {
            return None;
        }
        let cc_ty = db.format_ty_for_cc(other_ty, cc_location).ok()?;
        Some(ConversionImpl { ty: other_ty, cc_ty, impl_id, impl_args })
    })
}

fn generate_into_impls<'tcx>(
    db: &BindingsGenerator<'tcx>,
    core: &AdtCoreBindings<'tcx>,
) -> ApiSnippets<'tcx> {
    let tcx = db.tcx();
    let cc_fully_qualified_name = &core.common.cc_fully_qualified_name;

    let into_trait = tcx.get_diagnostic_item(sym::Into).expect("Could not find Into trait");
    let Some(def_id) = core.def_id else {
        // If we don't have a def_id, we can't generate Into impls.
        return ApiSnippets::default();
    };
    let is_copy = is_copy(tcx, core.common.self_ty);
    if !is_copy && !db.is_cpp_move_constructible(core.common.self_ty) {
        return ApiSnippets::default();
    }

    let from_map = db.from_trait_impls_by_argument(def_id.krate);
    let from_impls = conversion_impls(
        db,
        core.common.self_ty,
        def_id,
        ConversionSource::TargetAdtMap(from_map),
        TypeLocation::FnReturn,
        |_| true,
    );
    let into_impls = conversion_impls(
        db,
        core.common.self_ty,
        def_id,
        ConversionSource::SelfTrait(into_trait),
        TypeLocation::FnReturn,
        |_| true,
    );

    from_impls
        .chain(into_impls)
        .avoid_colliding_types(tcx, |item| item.ty)
        .into_iter()
        .filter_map(|res| {
            let ConversionImpl { ty: middle_ty, cc_ty, impl_id, .. } = match res {
                Ok(item) => item,
                Err(TypeCollisionRisk {
                    item: ConversionImpl { impl_id, impl_args, .. },
                    key_type,
                    preferred_type,
                }) => {
                    generate_unsupported::error_scope!(db, impl_id, impl_args);
                    let err = anyhow!(
                        "Conversion to `{key_type}` is not supported when conversion to \
                         `{preferred_type}` is implemented as they may overlap in C++."
                    );
                    return Some(
                        generate_unsupported_def_with_args(db, impl_id, impl_args, err)
                            .into_main_api(),
                    );
                }
            };
            let mut prereqs = CcPrerequisites::default();
            let cc_ty = cc_ty.into_tokens(&mut prereqs);

            // Delay converting this type until we've successfully generated the thunks.
            // We generate thunks for `into` here. This relies on the blanket impls of for `Into` in
            // the stdlib to work.
            let (thunk_name, cc_thunk_decls, rs_details) = generate_into_trait_thunk(
                db,
                core.common.self_ty,
                middle_ty,
                /* is_constructor= */ false,
            )
            .ok()?;

            let cc_thunk_decls = cc_thunk_decls.into_tokens(&mut prereqs);
            let doc_comment = generate_doc_comment(db, impl_id);

            let self_cpp_ty = db
                .format_ty_for_cc(
                    core.common.self_ty,
                    TypeLocation::FnParam { is_self_param: true, elided_is_output: true },
                )
                .expect(
                    "ADT's self type should be C++-convertible after generate_adt_core succeeds",
                );
            prereqs += &self_cpp_ty.prereqs;
            let impl_body = generate_thunk_call(
                db,
                thunk_name.clone(),
                middle_ty,
                ThunkSelfParameter::new(
                    /* has_self= */ true, is_copy, /* is_trait_method = */ false,
                ),
                &[Param {
                    cc_name: format_ident!("self"),
                    cpp_type: CcParamTy {
                        snippet: Cow::Borrowed(self_cpp_ty),
                        is_lifetime_bound: false,
                    },
                    ty: core.common.self_ty,
                }],
                /* is_async= */ false,
            )
            .expect("Self type of `Into` impl should be bridgeable");

            let impl_body_tokens = impl_body.into_tokens(&mut prereqs);
            prereqs.move_defs_to_fwd_decls();
            let method_qualifiers = if is_copy {
                quote! { const }
            } else {
                quote! {}
            };

            Some(ApiSnippets {
                main_api: CcSnippet {
                    tokens: quote! {
                    __NEWLINE__ #doc_comment
                    explicit operator #cc_ty ( ) #method_qualifiers ; __NEWLINE__
                    __NEWLINE__
                    },
                    prereqs,
                },
                cc_details: CcSnippet::new(quote! {
                    #cc_thunk_decls

                    inline #cc_fully_qualified_name :: operator  #cc_ty ( ) #method_qualifiers {
                        #impl_body_tokens
                    }
                }),
                rs_details,
            })
        })
        .collect()
}

fn is_newtype_relationship<'tcx>(tcx: TyCtxt<'tcx>, tgt_ty: Ty<'tcx>, src_ty: Ty<'tcx>) -> bool {
    if let TyKind::Adt(adt_def, substs) = *tgt_ty.kind()
        && adt_def.is_struct()
        && let variants = adt_def.variants()
        && variants.len() == 1
        && let variant = &variants[VariantIdx::from_usize(0)]
        && variant.ctor_kind() == Some(rustc_hir::def::CtorKind::Fn)
        && variant.fields.len() == 1
        && let field = &variant.fields[FieldIdx::from_usize(0)]
        && field_def_is_pub_and_stable(tcx, field).is_ok()
    {
        let field_ty = field.ty(tcx, substs);
        let field_ty = normalize_ty(tcx, tcx.param_env(field.did), field_ty);
        let static_field_ty = replace_all_regions_with_static(tcx, field_ty);
        let static_src_ty = replace_all_regions_with_static(tcx, src_ty);
        static_field_ty == static_src_ty
    } else {
        false
    }
}

fn generate_into_trait_thunk<'tcx>(
    db: &BindingsGenerator<'tcx>,
    src_ty: Ty<'tcx>,
    dst_ty: Ty<'tcx>,
    is_constructor: bool,
) -> Result<(Ident, CcSnippet<'tcx>, RsSnippet)> {
    let tcx = db.tcx();
    let into_trait = tcx.get_diagnostic_item(sym::Into).expect("Could not find Into trait");
    let src_def_id = src_ty.ty_adt_def().map(|adt| adt.did());
    let (thunk_self_ty, src_rs_name) = match src_def_id {
        Some(def_id) if !query_compiler::has_non_lifetime_generics(tcx, def_id) => (
            erase_regions(tcx, src_ty),
            db.symbol_canonical_name(def_id).map(|name| name.format_for_rs()).or_else(|_| {
                db.format_ty_for_rs(replace_all_regions_with_static(tcx, src_ty)).cloned()
            })?,
        ),
        _ => (
            erase_regions(tcx, src_ty),
            db.format_ty_for_rs(replace_all_regions_with_static(tcx, src_ty))?.clone(),
        ),
    };
    let TraitThunks { method_name_to_cc_thunk_name, cc_thunk_decls, rs_thunk_impls } =
        generate_trait_thunks(
            db,
            into_trait,
            &[dst_ty],
            thunk_self_ty,
            src_def_id,
            &src_rs_name,
            is_constructor,
            /* within_template= */ false,
        )?;
    let thunk_name = method_name_to_cc_thunk_name
        .into_values()
        .exactly_one()
        .expect("Expecting a single `into` method");
    Ok((thunk_name, cc_thunk_decls, rs_thunk_impls))
}

/// C++ template `requires` constraint to apply to an overloaded constructor parameter
/// so C++ implicit conversions between string-like and byte-slice types do not cause ambiguity
/// or pick a lower-priority overload.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum ParamConstraint {
    /// Used on `StringView` (`std::string_view`) when `StrRef` (`&str`) and/or
    /// `StdString` (`std::string`) are in the same overload set.
    StringViewPriority { exclude_c_str: bool, exclude_owned_str: bool, exclude_byte_slice: bool },
    /// Used on `StdString` (`std::string`) when `StrRef` (`&str`) or `StringView`
    /// (`std::string_view`) is in the same overload set.
    /// Excludes trivially-copyable borrowed string types (such as string literals and
    /// `const char*`).
    ExcludeBorrowedStrings,
    /// Used on `ByteSlice` (`&[u8]`) when any of `StrRef`, `StringView`, or `StdString`
    /// is in the same overload set.
    /// Excludes string-like types (`std::string_view`-convertible) while still allowing
    /// byte-slice types (`std::span<const uint8_t>`-convertible, such as `rs::SliceRef`,
    /// `rs::Vec`, and `rs::SliceBox`, which also define `operator std::string_view()`).
    ExcludeAllStrings,
}

struct ConstrainedParamTokens<'tcx> {
    template_prefix: CcSnippet<'tcx>,
    decl_param: TokenStream,
    body_prologue: CcSnippet<'tcx>,
}

impl ParamConstraint {
    /// Formats the template `requires` prefix, parameter declaration, and body prologue for a
    /// constructor parameter subject to `self`.
    fn format<'tcx>(
        self,
        cc_ty: &TokenStream,
        param_ident: &Ident,
    ) -> ConstrainedParamTokens<'tcx> {
        let mut template_prereqs = CcPrerequisites::default();
        let reqs = match self {
            ParamConstraint::StringViewPriority {
                exclude_c_str,
                exclude_owned_str,
                exclude_byte_slice,
            } => {
                let mut reqs = quote! {};
                if exclude_c_str {
                    reqs = quote! {
                        && !::std::is_convertible_v<const ::std::remove_reference_t<__CrubitParamT>&, const char*>
                    };
                }
                if exclude_owned_str {
                    reqs = quote! {
                        #reqs
                        && ::std::is_trivially_copyable_v<::std::remove_cvref_t<__CrubitParamT>>
                    };
                }
                if exclude_byte_slice {
                    template_prereqs.includes.insert(CcInclude::cstdint());
                    template_prereqs.includes.insert(CcInclude::SystemHeader("span".into()));
                    reqs = quote! {
                        #reqs
                        && !::std::is_convertible_v<const ::std::remove_reference_t<__CrubitParamT>&, ::std::span<const ::std::uint8_t>>
                    };
                }
                reqs
            }
            ParamConstraint::ExcludeBorrowedStrings => quote! {
                && !::std::is_trivially_copyable_v<::std::remove_cvref_t<__CrubitParamT>>
            },
            ParamConstraint::ExcludeAllStrings => {
                template_prereqs.includes.insert(CcInclude::cstdint());
                template_prereqs.includes.insert(CcInclude::SystemHeader("span".into()));
                template_prereqs.includes.insert(CcInclude::SystemHeader("string_view".into()));
                quote! {
                    && (!::std::is_convertible_v<const ::std::remove_reference_t<__CrubitParamT>&, ::std::string_view>
                        || ::std::is_convertible_v<const ::std::remove_reference_t<__CrubitParamT>&, ::std::span<const ::std::uint8_t>>)
                }
            }
        };
        template_prereqs.includes.insert(CcInclude::type_traits());
        ConstrainedParamTokens {
            template_prefix: CcSnippet {
                tokens: quote! {
                    template <typename __CrubitParamT>
                      requires(::std::is_convertible_v<__CrubitParamT&&, #cc_ty> #reqs)
                },
                prereqs: template_prereqs,
            },
            decl_param: quote! { __CrubitParamT&& __crubit_arg },
            body_prologue: CcSnippet::with_include(
                quote! {
                    #cc_ty #param_ident(::std::forward<__CrubitParamT>(__crubit_arg));
                },
                CcInclude::utility(),
            ),
        }
    }
}

flagset::flags! {
    /// Priority ordering among string-like and byte-slice parameter types in C++ overload sets:
    /// `&str` > `std::string_view` > `std::string` > `&[u8]`.
    enum StringLikePriority: u8 {
        StrRef,
        StringView,
        StdString,
        ByteSlice,
    }
}

fn classify_string_like_ty<'tcx>(
    db: &BindingsGenerator<'tcx>,
    ty: Ty<'tcx>,
    location: TypeLocation,
) -> Option<StringLikePriority> {
    match classify_ref_for_cc(db, ty, location).ok()? {
        Some(CcRefKind::StrRef { mutability: Mutability::Not }) => Some(StringLikePriority::StrRef),
        Some(CcRefKind::SliceRef { element_ty, mutability: Mutability::Not })
            if matches!(
                element_ty.kind(),
                ty::TyKind::Uint(ty::UintTy::U8) | ty::TyKind::Int(ty::IntTy::I8)
            ) =>
        {
            Some(StringLikePriority::ByteSlice)
        }
        // A thin shared reference formatted as a C++ `const&` formats its referent in
        // `TypeLocation::Other` (matching `format_pointer_or_reference_ty_for_cc`), where nested
        // thin references become pointers while `&str` and `&[u8]` remain value types.
        Some(CcRefKind::CcRef { referent, mutability: Mutability::Not, .. }) => {
            classify_string_like_ty(db, referent, TypeLocation::Other)
        }
        Some(
            CcRefKind::StrRef { .. }
            | CcRefKind::SliceRef { .. }
            | CcRefKind::CcRef { .. }
            | CcRefKind::CcPtr { .. },
        ) => None,
        None => match ty.kind() {
            ty::TyKind::Adt(adt_def, _) => {
                let cpp_type_sym = crubit_attr::get_attrs(db.tcx(), adt_def.did()).ok()?.cpp_type?;
                match cpp_type_sym.as_str().trim().trim_start_matches("::") {
                    "std::string_view" | "absl::string_view" => {
                        Some(StringLikePriority::StringView)
                    }
                    "std::string" => Some(StringLikePriority::StdString),
                    _ => None,
                }
            }
            _ => None,
        },
    }
}

/// Tracks which string-like/byte-slice tiers are present among the surviving overloads
/// of a C++ constructor overload set so each surviving overload can query its [`ParamConstraint`].
#[derive(Clone, Copy, Debug, Default)]
struct OverloadSetConstraints {
    present_string_like: FlagSet<StringLikePriority>,
}

impl OverloadSetConstraints {
    /// Computes overload-set constraints from the surviving (`Ok`) entries returned by
    /// [`AvoidCollidingTypes::avoid_colliding_types`].
    fn from_non_colliding<'tcx, T>(
        db: &BindingsGenerator<'tcx>,
        location: TypeLocation,
        results: &[std::result::Result<T, TypeCollisionRisk<'tcx, T>>],
        key_getter: impl Fn(&T) -> Ty<'tcx>,
    ) -> Self {
        let present_string_like = results
            .iter()
            .filter_map(|res| res.as_ref().ok())
            .filter_map(|item| classify_string_like_ty(db, key_getter(item), location))
            .fold(FlagSet::default(), |acc, p| acc | p);
        Self { present_string_like }
    }

    /// Returns the C++ `requires` constraint needed for an overload whose key type is `ty`,
    /// or `None` if the overload can be emitted unconstrained.
    fn constraint_for<'tcx>(
        &self,
        db: &BindingsGenerator<'tcx>,
        location: TypeLocation,
        ty: Ty<'tcx>,
    ) -> Option<ParamConstraint> {
        if self.present_string_like.bits().count_ones() <= 1 {
            return None;
        }
        use StringLikePriority::*;
        match classify_string_like_ty(db, ty, location)? {
            StringView if !self.present_string_like.is_disjoint(StrRef | StdString) => {
                Some(ParamConstraint::StringViewPriority {
                    exclude_c_str: self.present_string_like.contains(StrRef),
                    exclude_owned_str: self.present_string_like.contains(StdString),
                    exclude_byte_slice: self.present_string_like.contains(ByteSlice),
                })
            }
            StdString if !self.present_string_like.is_disjoint(StrRef | StringView) => {
                Some(ParamConstraint::ExcludeBorrowedStrings)
            }
            ByteSlice if !self.present_string_like.is_disjoint(StrRef | StringView | StdString) => {
                Some(ParamConstraint::ExcludeAllStrings)
            }
            _ => None,
        }
    }
}

fn generate_constructor_impls<'tcx>(
    db: &BindingsGenerator<'tcx>,
    core: &AdtCoreBindings<'tcx>,
    is_aggregate: bool,
) -> ApiSnippets<'tcx> {
    let tcx = db.tcx();
    let cc_struct_name = &core.common.cc_short_name;
    let cc_fully_qualified_name = &core.common.cc_fully_qualified_name;

    // We need there to be a `def_id` to generate a constructor from.
    let def_id = core.def_id.expect("ADT must have a def_id");

    let self_ty = core.common.self_ty;
    let fn_param_location = TypeLocation::FnParam { is_self_param: false, elided_is_output: false };
    let is_not_self = move |src_ty: Ty<'tcx>| {
        // Skip if source type is Self or a reference to Self (e.g. &Self)
        let src_referent_ty = match src_ty.kind() {
            ty::TyKind::Ref(_, referent_ty, _) => *referent_ty,
            _ => src_ty,
        };
        erase_regions(tcx, src_referent_ty) != self_ty
    };

    // Find From impls from the selected ADT
    let from_trait = tcx.get_diagnostic_item(sym::From).expect("Could not find From trait");
    let from_impls = conversion_impls(
        db,
        self_ty,
        def_id,
        ConversionSource::SelfTrait(from_trait),
        fn_param_location,
        move |src_ty| {
            // Skip generating a constructor for the `From` impl if the target type is a
            // newtype with a public field of the same type. In this case, we already
            // synthesize a tuple constructor with the same signature, and generating
            // another one would cause duplicate definition conflicts in C++.
            (is_aggregate || !is_newtype_relationship(tcx, self_ty, src_ty)) && is_not_self(src_ty)
        },
    )
    .map(|item| (item, /* is_from= */ true));

    // Find Into impls to the selected ADT
    let into_map = db.into_trait_impls_by_destination(def_id.krate);
    let into_impls = conversion_impls(
        db,
        self_ty,
        def_id,
        ConversionSource::TargetAdtMap(into_map),
        fn_param_location,
        is_not_self,
    )
    .map(|item| (item, /* is_from= */ false));

    // Avoid collisions in cases where types may map to the same underlying C++ type.
    let conversion_impls =
        from_impls.chain(into_impls).avoid_colliding_types(tcx, |(item, _)| item.ty);
    let constraints = OverloadSetConstraints::from_non_colliding(
        db,
        fn_param_location,
        &conversion_impls,
        |(item, _)| item.ty,
    );

    conversion_impls
        .into_iter()
        .filter_map(|res| {
            let (ConversionImpl { ty: src_ty, cc_ty, impl_id, .. }, is_from) = match res {
                Ok(item) => item,
                Err(TypeCollisionRisk { item, .. }) if is_aggregate => item,
                Err(TypeCollisionRisk {
                    item: (ConversionImpl { impl_id, impl_args, .. }, is_from),
                    key_type,
                    preferred_type,
                }) => {
                    let trait_name = if is_from { "From" } else { "Into" };
                    return Some(generate_trait_collision_error(
                        db,
                        trait_name,
                        impl_id,
                        impl_args,
                        key_type,
                        preferred_type,
                    ));
                }
            };
            let mut prereqs = CcPrerequisites::default();
            let mut statements = quote! {};
            let c_abi_expression = cc_param_to_c_abi(
                db,
                format_ident!("value"),
                src_ty,
                &mut prereqs.includes,
                &mut statements,
            )
            .ok()?;

            if is_aggregate {
                let _ = db.format_ty_for_rs(replace_all_regions_with_static(tcx, src_ty)).ok()?;
                let impl_name = tcx.def_path_str(impl_id);
                let msg = format!(
                    "Constructor from `{impl_name}` is suppressed because `{cc_struct_name}` is a C++ aggregate."
                );
                return Some(ApiSnippets {
                    main_api: CcSnippet::new(quote! {
                        __NEWLINE__ __COMMENT__ #msg __NEWLINE__
                    }),
                    ..Default::default()
                });
            }

            let cc_ty = cc_ty.into_tokens(&mut prereqs);
            // Generate thunk names, declarations, and implementations.
            // `From` and `Into` are handled differently Self is different for both
            let (thunk_name, cc_thunk_decls, rs_details) = if is_from {
                // The ADT is the Self in the From impl case so we just use generate_trait_thunks
                let TraitThunks {
                    method_name_to_cc_thunk_name,
                    cc_thunk_decls,
                    rs_thunk_impls: rs_details,
                } = generate_trait_thunks(
                    db,
                    from_trait,
                    &[src_ty],
                    core.common.self_ty,
                    core.def_id,
                    &core.rs_fully_qualified_name,
                    /*is_constructor=*/ true,
                    /*within_template=*/ false,
                )
                .ok()?;
                let thunk_name = method_name_to_cc_thunk_name
                    .into_values()
                    .exactly_one()
                    .expect("Expecting a single `from` method");
                (thunk_name, cc_thunk_decls, rs_details)
            } else {
                generate_into_trait_thunk(
                    db,
                    src_ty,
                    core.common.self_ty,
                    /*is_constructor=*/ true,
                )
                .ok()?
            };
            let cc_thunk_decls = cc_thunk_decls.into_tokens(&mut prereqs);
            let doc_comment = generate_doc_comment(db, impl_id);

            let ctor_call =
                generate_ctor_thunk_call(db, core, &thunk_name, &[c_abi_expression]).ok()?;
            let impl_body_tokens = quote! {
                #statements
                #ctor_call
            };
            prereqs.move_defs_to_fwd_decls();
            let (template_prefix, decl_param, body_prologue) = if src_ty.is_bool() {
                let bool_ty = &db.tokens().crubit_bool_t;
                (
                    CcSnippet::with_include(
                        bool_constraint_template_prefix(),
                        CcInclude::type_traits(),
                    ),
                    quote! { #bool_ty value },
                    CcSnippet::default(),
                )
            } else if let Some(constraint) = constraints.constraint_for(db, fn_param_location, src_ty) {
                let ConstrainedParamTokens { template_prefix, decl_param, body_prologue } =
                    constraint.format(cc_ty, &format_ident!("value"));
                (template_prefix, decl_param, body_prologue)
            } else {
                (CcSnippet::default(), quote! { #cc_ty value }, CcSnippet::default())
            };
            let main_api_template_prefix = (&template_prefix).into_tokens(&mut prereqs);
            let main_api = CcSnippet {
                tokens: quote! {
                    __NEWLINE__ #doc_comment
                    #main_api_template_prefix
                    explicit #cc_struct_name ( #decl_param ) ; __NEWLINE__
                    __NEWLINE__
                },
                prereqs,
            };
            let cc_details = [template_prefix, body_prologue].map_snippets(
                |[template_prefix, body_prologue]| {
                    quote! {
                        #cc_thunk_decls
                        #template_prefix
                        inline #cc_fully_qualified_name :: #cc_struct_name ( #decl_param ) {
                            #body_prologue
                            #impl_body_tokens
                        }
                    }
                },
            );
            Some(ApiSnippets { main_api, cc_details, rs_details })
        })
        .collect()
}

fn generate_trait_collision_error<'tcx>(
    db: &BindingsGenerator<'tcx>,
    trait_name: &str,
    impl_id: DefId,
    impl_args: GenericArgs<'tcx>,
    key_type: Ty<'tcx>,
    preferred_type: Ty<'tcx>,
) -> ApiSnippets<'tcx> {
    generate_unsupported::error_scope!(db, impl_id, impl_args);
    let err = anyhow!(
        "{trait_name} implementation for `{key_type}` is not supported when \
         `{trait_name}<{preferred_type}>` is implemented as it may overlap."
    );
    generate_unsupported_def_with_args(db, impl_id, impl_args, err).into_main_api()
}

/// Returns the `impl`s of `trait_def_id` whose operator should become a C++ operator on the C++
/// class generated for `self_ty`.
///
/// This covers both `impl Trait for T` and `impl Trait for &T`. The latter is the idiomatic Rust
/// spelling for an operator that borrows rather than consumes its left operand, and it maps to a
/// `const`-qualified C++ member operator on `T`, so it belongs on the same C++ class.
///
/// `impl Trait for &mut T` is deliberately not covered: the only operator traits that make sense
/// on a `&mut` self type are the compound-assignment ones, and those take `&mut self`, giving a
/// `&mut &mut T` receiver that has no C++ equivalent.
fn operator_impls_for_ty<'tcx>(
    db: &BindingsGenerator<'tcx>,
    trait_def_id: DefId,
    self_ty: Ty<'tcx>,
) -> Vec<(DefId, GenericArgs<'tcx>)> {
    let tcx = db.tcx();
    let mut impls: Vec<_> = non_blanket_impls_for_ty(db, trait_def_id, self_ty).collect();

    // The self type of an impl only decides how the C++ receiver is qualified, so an
    // `impl Trait<Rhs> for &T` and an `impl Trait<Rhs> for T` produce the same C++ overload.
    // Since `forward_ref_binop!`/`forward_ref_unop!` usually create both, we dedup them.
    let overloads_covered_by_adt_impls: HashSet<Option<Ty<'tcx>>> = impls
        .iter()
        .map(|&(impl_id, impl_args)| {
            operator_rhs_ty(get_instantiated_trait_ref(tcx, impl_id, impl_args))
                .map(|ty| erase_regions(tcx, ty))
        })
        .collect();

    let ref_impls = db.ref_trait_impls_by_referent(trait_def_id);
    let mut candidates = Vec::new();
    match self_ty.kind() {
        ty::TyKind::Adt(adt_def, _) => {
            if let Some(list) = ref_impls.by_adt.get(&adt_def.did()) {
                candidates.extend_from_slice(list);
            }
            candidates.extend_from_slice(&ref_impls.alias_fallback);
        }
        ty::TyKind::Tuple(tys) => {
            if let Some(list) = ref_impls.by_tuple_arity.get(&tys.len()) {
                candidates.extend_from_slice(list);
            }
            candidates.extend_from_slice(&ref_impls.alias_fallback);
        }
        _ => {
            candidates.extend_from_slice(&ref_impls.alias_fallback);
            candidates.extend_from_slice(&ref_impls.other);
        }
    }
    if candidates.len() > 1
        && (!ref_impls.alias_fallback.is_empty()
            || (!ref_impls.other.is_empty()
                && !matches!(self_ty.kind(), ty::TyKind::Adt(..) | ty::TyKind::Tuple(..))))
    {
        candidates.sort_by_key(|(ord, _)| *ord);
    }

    let ref_to_self_ty = Ty::new_ref(tcx, tcx.lifetimes.re_erased, self_ty, ty::Mutability::Not);
    for (_, impl_id) in candidates {
        if let Some(impl_args) = does_impl_apply_with_mode(
            db,
            impl_id,
            ref_to_self_ty,
            ImplMatchMode::NonBlanketRefSelfTy,
        ) {
            let trait_ref = get_instantiated_trait_ref(tcx, impl_id, impl_args);
            if !overloads_covered_by_adt_impls
                .contains(&operator_rhs_ty(trait_ref).map(|ty| erase_regions(tcx, ty)))
            {
                impls.push((impl_id, impl_args));
            }
        }
    }
    impls
}

/// Returns the type of an operator's right-hand operand, or `None` for a unary operator.
fn operator_rhs_ty<'tcx>(trait_ref: ty::TraitRef<'tcx>) -> Option<Ty<'tcx>> {
    let trait_args = trait_ref.args;
    (trait_args.len() > 1).then(|| trait_args.type_at(1))
}

fn generate_trait_operator_impls<'tcx>(
    db: &BindingsGenerator<'tcx>,
    core: &AdtCoreBindings<'tcx>,
) -> ApiSnippets<'tcx> {
    let tcx = db.tcx();
    let self_is_generic =
        core.def_id.is_some_and(|id| query_compiler::has_non_lifetime_generics(tcx, id));

    let query_trait_impls = |trait_def_id: DefId,
                             method_name: &str,
                             operator_name: &'static str|
     -> ApiSnippets<'tcx> {
        let trait_name = tcx.item_name(trait_def_id).to_string();

        operator_impls_for_ty(db, trait_def_id, core.common.self_ty)
            .into_iter()
            .filter_map(|(impl_id, impl_args)| {
                let trait_ref = get_instantiated_trait_ref(tcx, impl_id, impl_args);
                // For a unary operator (e.g. `Neg` or `Not`) there is no right-hand operand, so
                // fall back to index 0 of the trait ref - the self type - as a placeholder.
                let trait_arg_ty =
                    operator_rhs_ty(trait_ref).unwrap_or_else(|| trait_ref.args.type_at(0));
                if self_is_generic
                    && is_recursive_specialization(tcx, core.common.self_ty, trait_arg_ty)
                {
                    return None;
                }
                Some((impl_id, impl_args, trait_arg_ty))
            })
            .avoid_colliding_types(tcx, |(_, _, trait_arg_ty)| *trait_arg_ty)
            .into_iter()
            .filter_map(|res| {
                let (impl_id, impl_args, trait_arg_ty) = match res {
                    Ok(item) => item,
                    Err(TypeCollisionRisk {
                        item: (impl_id, impl_args, _),
                        key_type,
                        preferred_type,
                    }) => {
                        return Some(Cow::Owned(generate_trait_collision_error(
                            db,
                            &trait_name,
                            impl_id,
                            impl_args,
                            key_type,
                            preferred_type,
                        )));
                    }
                };
                if trait_arg_ty.flags().intersects(has_type_or_const_vars()) {
                    generate_unsupported::error_scope!(db, impl_id, impl_args);
                    let err = anyhow!(
                        "{trait_name} impl has uninstantiated generic parameters, \
                                   which is not yet supported {trait_arg_ty}"
                    );
                    return Some(Cow::Owned(
                        generate_unsupported_def_with_args(db, impl_id, impl_args, err)
                            .into_main_api(),
                    ));
                }

                let assoc_fn_id = tcx
                    .associated_items(impl_id)
                    .in_definition_order()
                    .find(|item| {
                        item.name().as_str() == method_name
                            && matches!(item.kind, AssocKind::Fn { .. })
                    })
                    .unwrap_or_else(|| {
                        panic!("Caller should ensure {trait_name} has method {method_name}");
                    })
                    .def_id;
                match db.generate_function(
                    assoc_fn_id,
                    Some(impl_args),
                    Some(operator_name),
                    StaticMethodMode::Infer,
                ) {
                    Ok(snippets) => (!self_is_generic
                        || !snippets_introduce_recursive_specialization(
                            tcx,
                            core.common.self_ty,
                            snippets,
                        ))
                    .then_some(Cow::Borrowed(snippets)),
                    Err(err) => {
                        generate_unsupported::error_scope!(db, assoc_fn_id, impl_args);
                        Some(Cow::Owned(
                            generate_unsupported_def_with_args(db, assoc_fn_id, impl_args, err)
                                .into_main_api(),
                        ))
                    }
                }
            })
            .collect()
    };

    [
        query_trait_impls(
            tcx.lang_items().index_trait().expect("Could not find Index trait"),
            "index",
            "operator[]",
        ),
        query_trait_impls(
            tcx.lang_items().index_mut_trait().expect("Could not find IndexMut trait"),
            "index_mut",
            "operator[]",
        ),
        query_trait_impls(
            tcx.get_diagnostic_item(sym::PartialEq).expect("Could not find PartialEq trait"),
            "eq",
            "operator==",
        ),
        query_trait_impls(
            tcx.lang_items().add_trait().expect("Could not find Add trait"),
            "add",
            "operator+",
        ),
        query_trait_impls(
            tcx.lang_items().add_assign_trait().expect("Could not find AddAssign trait"),
            "add_assign",
            "operator+=",
        ),
        query_trait_impls(
            tcx.lang_items().bitand_trait().expect("Could not find BitAnd trait"),
            "bitand",
            "operator&",
        ),
        query_trait_impls(
            tcx.lang_items().bitand_assign_trait().expect("Could not find BitAndAssign trait"),
            "bitand_assign",
            "operator&=",
        ),
        query_trait_impls(
            tcx.lang_items().bitor_trait().expect("Could not find BitOr trait"),
            "bitor",
            "operator|",
        ),
        query_trait_impls(
            tcx.lang_items().bitor_assign_trait().expect("Could not find BitOrAssign trait"),
            "bitor_assign",
            "operator|=",
        ),
        query_trait_impls(
            tcx.lang_items().bitxor_trait().expect("Could not find BitXor trait"),
            "bitxor",
            "operator^",
        ),
        query_trait_impls(
            tcx.lang_items().bitxor_assign_trait().expect("Could not find BitXorAssign trait"),
            "bitxor_assign",
            "operator^=",
        ),
        query_trait_impls(
            tcx.lang_items().div_trait().expect("Could not find Div trait"),
            "div",
            "operator/",
        ),
        query_trait_impls(
            tcx.lang_items().div_assign_trait().expect("Could not find DivAssign trait"),
            "div_assign",
            "operator/=",
        ),
        query_trait_impls(
            tcx.lang_items().mul_trait().expect("Could not find Mul trait"),
            "mul",
            "operator*",
        ),
        query_trait_impls(
            tcx.lang_items().mul_assign_trait().expect("Could not find MulAssign trait"),
            "mul_assign",
            "operator*=",
        ),
        query_trait_impls(
            tcx.lang_items().neg_trait().expect("Could not find Neg trait"),
            "neg",
            "operator-",
        ),
        query_trait_impls(
            tcx.lang_items().not_trait().expect("Could not find Not trait"),
            "not",
            "operator!",
        ),
        query_trait_impls(
            tcx.lang_items().rem_trait().expect("Could not find Rem trait"),
            "rem",
            "operator%",
        ),
        query_trait_impls(
            tcx.lang_items().rem_assign_trait().expect("Could not find RemAssign trait"),
            "rem_assign",
            "operator%=",
        ),
        query_trait_impls(
            tcx.lang_items().shl_trait().expect("Could not find Shl trait"),
            "shl",
            "operator<<",
        ),
        query_trait_impls(
            tcx.lang_items().shl_assign_trait().expect("Could not find ShlAssign trait"),
            "shl_assign",
            "operator<<=",
        ),
        query_trait_impls(
            tcx.lang_items().shr_trait().expect("Could not find Shr trait"),
            "shr",
            "operator>>",
        ),
        query_trait_impls(
            tcx.lang_items().shr_assign_trait().expect("Could not find ShrAssign trait"),
            "shr_assign",
            "operator>>=",
        ),
        query_trait_impls(
            tcx.lang_items().sub_trait().expect("Could not find Sub trait"),
            "sub",
            "operator-",
        ),
        query_trait_impls(
            tcx.lang_items().sub_assign_trait().expect("Could not find SubAssign trait"),
            "sub_assign",
            "operator-=",
        ),
    ]
    .into_iter()
    .collect()
}

fn generate_ord_and_partialord_impls<'tcx>(
    db: &BindingsGenerator<'tcx>,
    core: &AdtCoreBindings<'tcx>,
) -> ApiSnippets<'tcx> {
    let tcx = db.tcx();
    let ord_trait_id = tcx.get_diagnostic_item(sym::Ord).expect("Could not find Ord trait");
    let partial_ord_trait_id =
        tcx.get_diagnostic_item(sym::PartialOrd).expect("Could not find PartialOrd trait");

    let mut snippets = ApiSnippets::default();

    // Handle Ord impls (Rhs is always Self)
    for (impl_id, impl_args) in non_blanket_impls_for_ty(db, ord_trait_id, core.common.self_ty) {
        generate_unsupported::error_scope!(db, impl_id, impl_args);
        snippets += generate_ord_impls(db, core).unwrap_or_else(|err| {
            generate_unsupported_def_with_args(db, impl_id, impl_args, err).into_main_api()
        });
    }

    // Handle PartialOrd impls
    let mut ord_rhs_types = HashSet::new();
    let implements_ord =
        non_blanket_impls_for_ty(db, ord_trait_id, core.common.self_ty).next().is_some();
    if implements_ord {
        ord_rhs_types.insert(erase_regions(tcx, core.common.self_ty));
    }

    let self_is_generic =
        core.def_id.is_some_and(|id| query_compiler::has_non_lifetime_generics(tcx, id));
    let partial_ord_impls = non_blanket_impls_for_ty(db, partial_ord_trait_id, core.common.self_ty)
        .filter_map(|(impl_id, impl_args)| {
            let trait_ref = get_instantiated_trait_ref(tcx, impl_id, impl_args);
            let rhs_ty = trait_ref.args.type_at(1);
            let erased_rhs_ty = erase_regions(tcx, rhs_ty);
            if ord_rhs_types.contains(&erased_rhs_ty) {
                return None;
            }
            if self_is_generic && is_recursive_specialization(tcx, core.common.self_ty, rhs_ty) {
                return None;
            }
            Some((impl_id, impl_args, rhs_ty))
        })
        .avoid_colliding_types(tcx, |(_, _, rhs_ty)| *rhs_ty);

    for res in partial_ord_impls {
        match res {
            Ok((impl_id, impl_args, rhs_ty)) => {
                generate_unsupported::error_scope!(db, impl_id, impl_args);
                snippets += generate_partial_ord_impls(db, core, rhs_ty).unwrap_or_else(|err| {
                    generate_unsupported_def_with_args(db, impl_id, impl_args, err).into_main_api()
                });
            }
            Err(TypeCollisionRisk { item: (impl_id, impl_args, _), key_type, preferred_type }) => {
                snippets += generate_trait_collision_error(
                    db,
                    "PartialOrd",
                    impl_id,
                    impl_args,
                    key_type,
                    preferred_type,
                );
            }
        }
    }

    snippets
}

fn generate_ord_impls<'tcx>(
    db: &BindingsGenerator<'tcx>,
    core: &AdtCoreBindings<'tcx>,
) -> Result<ApiSnippets<'tcx>> {
    let tcx = db.tcx();
    let adt_cc_short_name = &core.common.cc_short_name;
    let cc_fully_qualified_name = &core.common.cc_fully_qualified_name;

    let static_self_ty = replace_all_regions_with_static(tcx, core.common.self_ty);
    let self_rs_ty = db.format_ty_for_rs(static_self_ty)?;

    let ord_trait_id =
        tcx.get_diagnostic_item(sym::Ord).ok_or_else(|| anyhow!("Could not find Ord trait"))?;
    let thunk_name_str =
        trait_method_thunk_name(db, ord_trait_id, "cmp", core.common.self_ty, &[])?;
    let thunk_name = format_ident!("{}", thunk_name_str);

    let main_api = CcSnippet::new(quote! {
        __NEWLINE__
        ::std::strong_ordering operator<=>(const #adt_cc_short_name& other) const;
        __NEWLINE__
    });

    let ref_self_ty = Ty::new_imm_ref(tcx, tcx.lifetimes.re_erased, core.common.self_ty);
    let ref_self_cc_ty = db.format_ty_for_cc(
        ref_self_ty,
        TypeLocation::FnParam { is_self_param: true, elided_is_output: true },
    )?;

    let mut cc_details = ref_self_cc_ty.map_snippets(|ref_self_cc_tokens| {
        quote! {
            namespace __crubit_internal {
                extern "C" ::std::int8_t #thunk_name(#ref_self_cc_tokens, #ref_self_cc_tokens);
            }
            inline ::std::strong_ordering (#cc_fully_qualified_name::operator<=>)(const #adt_cc_short_name& other) const {
                auto val = __crubit_internal::#thunk_name(*this, other);
                switch (val) {
                    case -1: return ::std::strong_ordering::less;
                    case 0: return ::std::strong_ordering::equal;
                    case 1: return ::std::strong_ordering::greater;
                    default: CRUBIT_UNREACHABLE();
                }
            }
        }
    });
    cc_details.prereqs.includes.insert(CcInclude::compare());

    let rs_details = RsSnippet::new(quote! {
        #[unsafe(no_mangle)]
        extern "C" fn #thunk_name(
            lhs: &#self_rs_ty,
            rhs: &#self_rs_ty,
        ) -> i8 {
            <#self_rs_ty as ::core::cmp::Ord>::cmp(lhs, rhs) as i8
        }
    });

    Ok(ApiSnippets { main_api, cc_details, rs_details })
}

fn generate_partial_ord_impls<'tcx>(
    db: &BindingsGenerator<'tcx>,
    core: &AdtCoreBindings<'tcx>,
    rhs_ty: Ty<'tcx>,
) -> Result<ApiSnippets<'tcx>> {
    let tcx = db.tcx();
    let cc_fully_qualified_name = &core.common.cc_fully_qualified_name;

    let static_self_ty = replace_all_regions_with_static(tcx, core.common.self_ty);
    let self_rs_ty = db.format_ty_for_rs(static_self_ty)?;

    if rhs_ty.flags().intersects(has_type_or_const_vars()) {
        bail!(
            "PartialOrd impl has uninstantiated generic parameters, which is not yet supported {rhs_ty}"
        );
    }

    let ref_rhs_ty = Ty::new_imm_ref(tcx, tcx.lifetimes.re_erased, rhs_ty);

    let ref_rhs_cc_ty = db.format_ty_for_cc(
        ref_rhs_ty,
        TypeLocation::FnParam { is_self_param: false, elided_is_output: false },
    )?;

    let static_rhs_ty = replace_all_regions_with_static(tcx, rhs_ty);
    let rhs_rs_ty = db.format_ty_for_rs(static_rhs_ty)?;

    let partial_ord_trait_id = tcx
        .get_diagnostic_item(sym::PartialOrd)
        .ok_or_else(|| anyhow!("Could not find PartialOrd trait"))?;
    let thunk_name_str = trait_method_thunk_name(
        db,
        partial_ord_trait_id,
        "partial_cmp",
        core.common.self_ty,
        &[rhs_ty],
    )?;
    let thunk_name = format_ident!("{}", thunk_name_str);

    let ref_self_ty = Ty::new_imm_ref(tcx, tcx.lifetimes.re_erased, core.common.self_ty);
    let ref_self_cc_ty = db.format_ty_for_cc(
        ref_self_ty,
        TypeLocation::FnParam { is_self_param: true, elided_is_output: true },
    )?;

    let template_prefix = if rhs_ty.is_bool() {
        bool_constraint_template_prefix()
    } else {
        quote! {}
    };

    let mut main_api = ref_rhs_cc_ty.map_snippets(|rhs_cc_tokens_for_main| {
        let rhs_cc_tokens_for_main = if rhs_ty.is_bool() {
            &db.tokens().crubit_bool_t_const_ref
        } else {
            rhs_cc_tokens_for_main
        };
        quote! {
            __NEWLINE__
            #template_prefix
            ::std::partial_ordering operator<=>(#rhs_cc_tokens_for_main other) const;
            __NEWLINE__
        }
    });
    main_api.prereqs.includes.insert(CcInclude::compare());
    if rhs_ty.is_bool() {
        main_api.prereqs.includes.insert(CcInclude::type_traits());
    }

    let rhs_is_unsized = !rhs_ty.is_sized(tcx, ty::TypingEnv::fully_monomorphized());
    let mut cc_details = [ref_self_cc_ty, ref_rhs_cc_ty].map_snippets(
        |[ref_self_cc_tokens, ref_rhs_cc_tokens]| {
            let rhs_cc_tokens_for_impl = if rhs_ty.is_bool() {
                &db.tokens().crubit_bool_t_const_ref
            } else {
                ref_rhs_cc_tokens
            };
            let (thunk_rhs_param, thunk_rhs_arg) = if rhs_is_unsized {
                (Cow::Owned(quote! { #ref_rhs_cc_tokens const* }), quote! { &other })
            } else {
                (Cow::Borrowed(ref_rhs_cc_tokens), quote! { other })
            };
            quote! {
                namespace __crubit_internal {
                    extern "C" ::std::int8_t #thunk_name(#ref_self_cc_tokens, #thunk_rhs_param);
                }
                #template_prefix
                inline ::std::partial_ordering (#cc_fully_qualified_name::operator<=>)(#rhs_cc_tokens_for_impl other) const {
                    auto val = __crubit_internal::#thunk_name(*this, #thunk_rhs_arg);
                    switch (val) {
                        case -1: return ::std::partial_ordering::less;
                        case 0: return ::std::partial_ordering::equivalent;
                        case 1: return ::std::partial_ordering::greater;
                        case 2: return ::std::partial_ordering::unordered;
                        default: CRUBIT_UNREACHABLE();
                    }
                }
            }
        },
    );
    if rhs_ty.is_bool() {
        cc_details.prereqs.includes.insert(CcInclude::type_traits());
    }

    let (unsafe_kw, rhs_param_ty, deref_rhs) = if rhs_is_unsized {
        (quote! { unsafe }, quote! { *const &#rhs_rs_ty }, quote! { let rhs = unsafe { *rhs }; })
    } else {
        (quote! {}, quote! { &#rhs_rs_ty }, quote! {})
    };
    let rs_details = RsSnippet::new(quote! {
        #[unsafe(no_mangle)]
        #unsafe_kw extern "C" fn #thunk_name(
            lhs: &#self_rs_ty,
            rhs: #rhs_param_ty,
        ) -> i8 {
            #deref_rhs
            match <#self_rs_ty as ::core::cmp::PartialOrd<#rhs_rs_ty>>::partial_cmp(lhs, rhs) {
                ::core::option::Option::Some(ordering) => ordering as i8,
                ::core::option::Option::None => 2,
            }
        }
    });

    Ok(ApiSnippets { main_api, cc_details, rs_details })
}

fn generate_display_impl<'tcx>(
    db: &BindingsGenerator<'tcx>,
    core: &AdtCoreBindings<'tcx>,
) -> ApiSnippets<'tcx> {
    let tcx = db.tcx();
    let Some(def_id) = core.def_id else {
        return ApiSnippets::default();
    };
    let err_snippets =
        |err| generate_unsupported_def_with_args(db, def_id, core.substs(), err).into_main_api();
    let Some(display_trait_id) = tcx.get_diagnostic_item(sym::Display) else {
        return err_snippets(anyhow!(
            "Internal Crubit Error: `std::fmt::Display` trait not found."
        ));
    };

    if !db.does_type_implement_trait(core.common.self_ty, display_trait_id) {
        // This isn't an error, our type doesn't implement `Display` and so we don't generate
        // any bindings.
        return ApiSnippets::default();
    }

    let crate_name = tcx.crate_name(db.source_crate_num());
    // Omit Display implementations for the `core` crate, as formatting via
    // `Display` delegates to `ToString` which requires `alloc::string::String`
    // (which is not available in `core` as it doesn't support heap allocation).
    if crate_name.as_str() == "core" {
        return err_snippets(anyhow!("`core` crate does not support `std::fmt::Display` because it requires `alloc::string::String` which is not available in `core`"));
    }

    let Some(to_string_trait_id) = tcx.get_diagnostic_item(Symbol::intern("ToString")) else {
        return err_snippets(anyhow!("Internal Crubit Error: `ToString` trait not found."));
    };

    let TraitThunks {
        method_name_to_cc_thunk_name,
        mut cc_thunk_decls,
        rs_thunk_impls: rs_details,
    } = match generate_trait_thunks(
        db,
        to_string_trait_id,
        &[],
        core.common.self_ty,
        core.def_id,
        &core.rs_fully_qualified_name,
        /* is_constructor= */ false,
        /* within_template= */ true,
    ) {
        Ok(thunks) => thunks,
        Err(err) => return err_snippets(err),
    };

    let to_string_thunk_name = method_name_to_cc_thunk_name
        .into_values()
        .exactly_one()
        .expect("Expecting a single `to_string` method");
    let adt_cc_short_name = &core.common.cc_short_name;

    let main_api = CcSnippet::new(quote! {
        __NEWLINE__ __COMMENT__ "AbslStringify and std::ostream support via std::fmt::Display"
        template <typename Sink, typename Str = ::rs::alloc::string::String>
        friend void AbslStringify(Sink& sink, const #adt_cc_short_name& self) {
            crubit::Slot<Str> s;
            #to_string_thunk_name(self, s.Get());
            AbslStringify(sink, ::std::move(s).AssumeInitAndTakeValue().as_str());
        }
        __NEWLINE__
        template <typename Str = ::rs::alloc::string::String>
        friend ::std::ostream& operator<<(::std::ostream& os, const #adt_cc_short_name& self) {
            crubit::Slot<Str> s;
            #to_string_thunk_name(self, s.Get());
            return os << ::std::string_view(::std::move(s).AssumeInitAndTakeValue().as_str());
        }
        __NEWLINE__
    });

    if let Some(includes) = db.crate_name_to_include_paths().get("alloc") {
        cc_thunk_decls.prereqs.includes.extend(includes.iter().cloned());
    }
    cc_thunk_decls.prereqs.includes.insert(CcInclude::SystemHeader("string_view".into()));
    cc_thunk_decls.prereqs.includes.insert(db.support_header("internal/slot.h"));
    cc_thunk_decls.prereqs.includes.insert(CcInclude::SystemHeader("utility".into()));
    cc_thunk_decls.prereqs.includes.insert(CcInclude::SystemHeader("ostream".into()));

    ApiSnippets { main_api, cc_details: cc_thunk_decls, rs_details }
}

/// Returns whether the given type has a manual `Default` implementation.
///
/// Arguments:
/// * `tcx`: The type context.
/// * `def_id`: The `DefId` of the type.
/// * `self_ty`: The type of the type.
fn has_manual_default_impl<'tcx>(
    db: &BindingsGenerator<'tcx>,
    def_id: DefId,
    self_ty: Ty<'tcx>,
) -> bool {
    let tcx = db.tcx();
    let Some(default_trait_id) = tcx.get_diagnostic_item(sym::Default) else {
        return false;
    };
    if !db.does_type_implement_trait(self_ty, default_trait_id) {
        return false;
    }
    let trait_impls = tcx.trait_impls_of(default_trait_id);
    for (simplified_type, impl_def_ids) in trait_impls.non_blanket_impls() {
        if simplified_type.def() == Some(def_id) {
            for &impl_def_id in impl_def_ids {
                if !tcx.is_automatically_derived(impl_def_id) {
                    return true;
                }
            }
        }
    }
    false
}

#[derive(Debug, PartialEq, Eq, Clone)]
pub enum NotAggregateReason {
    NotAStruct,
    ImplementsDrop,
    NonExhaustive,
    ManualDefault,
    CppEnum,
    NonPublicField(Symbol),
    FieldNotDefaultConstructible(Symbol),
    FieldLayoutError(Symbol),
    IncompatibleBridgedField(Symbol),
    UnsupportedFieldType(Symbol),
    FieldWithDropNotMovable(Symbol),
    FieldNotBitwiseRelocatable(Symbol),
    MultipleDropFields,
}

impl std::fmt::Display for NotAggregateReason {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotAStruct => write!(f, "Type is not a struct"),
            Self::ImplementsDrop => write!(f, "Type implements `Drop`"),
            Self::NonExhaustive => write!(f, "Type is marked `#[non_exhaustive]`"),
            Self::ManualDefault => write!(f, "Type has a manual `Default` implementation"),
            Self::CppEnum => write!(f, "Type is annotated with `#[cpp_enum]`"),
            Self::NonPublicField(field) => write!(f, "Field `{field}` is not public"),
            Self::FieldNotDefaultConstructible(field) => {
                write!(f, "Field `{field}` is not default-constructible in C++")
            }
            Self::FieldLayoutError(field) => write!(f, "Field `{field}` has unknown layout"),
            Self::IncompatibleBridgedField(field) => {
                write!(f, "Field `{field}` is an incompatible bridged type")
            }
            Self::UnsupportedFieldType(field) => {
                write!(f, "Field `{field}` has a type unsupported in C++")
            }
            Self::FieldWithDropNotMovable(field) => {
                write!(f, "Field `{field}` requires drop glue but is not C++-movable")
            }
            Self::FieldNotBitwiseRelocatable(field) => {
                write!(f, "Field `{field}` is not bitwise-relocatable in C++")
            }
            Self::MultipleDropFields => write!(
                f,
                "Multiple fields require drop glue (annotate with `#[crubit_annotate::field_drop_order_does_not_matter]` if field drop order does not matter)"
            ),
        }
    }
}

fn is_ref_default_constructible_in_cpp<'tcx>(
    referent: Ty<'tcx>,
    mutability: ty::Mutability,
) -> bool {
    match *referent.kind() {
        // `&str` references are formatted as `::rs::StrRef`, which is default-constructible
        // in C++ (representing an empty string with a non-null dangling pointer).
        // Mutable references to `str` are unsupported.
        TyKind::Str => mutability.is_not(),
        // `&[T]` and `&mut [T]` slice references are formatted as `::rs::SliceRef`, which is
        // default-constructible in C++ (representing an empty slice with a non-null
        // dangling pointer).
        TyKind::Slice(..) => true,
        // Sized references have no "empty" default in C++, and default-initializing them
        // to nullptr would cause undefined behavior.
        _ => false,
    }
}

fn is_adt_default_constructible_in_cpp<'tcx>(
    db: &BindingsGenerator<'tcx>,
    adt_def: ty::AdtDef<'tcx>,
    ty: Ty<'tcx>,
) -> bool {
    let tcx = db.tcx();
    // Errors are treated as layout-compatible here; they will be reported when the
    // type is actually formatted.
    if !db.can_be_made_layout_compatible(ty).unwrap_or(true) {
        return false;
    }
    if let Some(default_trait_id) = tcx.get_diagnostic_item(sym::Default)
        && db.does_type_implement_trait(ty, default_trait_id)
    {
        return true;
    }
    adt_def.is_struct() && is_struct_aggregate(db, Some(adt_def.did()), ty).is_ok()
}

fn is_type_default_constructible_in_cpp<'tcx>(db: &BindingsGenerator<'tcx>, ty: Ty<'tcx>) -> bool {
    let tcx = db.tcx();
    let implements_default = || {
        tcx.get_diagnostic_item(sym::Default)
            .is_some_and(|default_trait_id| db.does_type_implement_trait(ty, default_trait_id))
    };
    match db.classify_ty(ty) {
        TyCategory::Unit => implements_default(),
        TyCategory::Specialized { kind } => match kind {
            SpecializableKind::Option { .. } | SpecializableKind::Vec { .. } => true,
            SpecializableKind::Result { .. } => false,
            SpecializableKind::Tuple { .. } => implements_default(),
            SpecializableKind::UserDefined { adt, .. } => {
                is_adt_default_constructible_in_cpp(db, *adt, ty)
            }
        },
        TyCategory::Adt { adt, category, .. } => match category {
            AdtCategory::PinRef { referent, mutability, .. } => {
                is_ref_default_constructible_in_cpp(*referent, *mutability)
            }
            AdtCategory::NonNull { .. } => false,
            AdtCategory::Box(_)
            | AdtCategory::UnsizedBox { .. }
            | AdtCategory::CtorWrapper { .. }
            | AdtCategory::OtherPin { .. }
            | AdtCategory::Coproduct { .. }
            | AdtCategory::CNil
            | AdtCategory::CppType { .. }
            | AdtCategory::Other => is_adt_default_constructible_in_cpp(db, *adt, ty),
        },
        TyCategory::Other => match *ty.kind() {
            TyKind::Bool
            | TyKind::Char
            | TyKind::Int(_)
            | TyKind::Uint(_)
            | TyKind::Float(_)
            | TyKind::RawPtr(..) => true,
            TyKind::Ref(_, referent, mutability) => {
                is_ref_default_constructible_in_cpp(referent, mutability)
            }
            TyKind::Array(..) => implements_default(),
            _ => false,
        },
    }
}

/// Returns whether the given ADT should be generated as a C++ aggregate, or the reason why not.
///
/// Arguments:
/// * `db`: The bindings generator.
/// * `def_id`: The `DefId` of the ADT.
/// * `self_ty`: The `Ty` of the ADT.
pub fn is_struct_aggregate<'tcx>(
    db: &BindingsGenerator<'tcx>,
    def_id: Option<DefId>,
    self_ty: Ty<'tcx>,
) -> Result<(), NotAggregateReason> {
    let Some(def_id) = def_id else {
        return Err(NotAggregateReason::NotAStruct);
    };
    let tcx = db.tcx();
    let TyKind::Adt(adt_def, adt_generic_args) = *self_ty.kind() else {
        return Err(NotAggregateReason::NotAStruct);
    };
    if !adt_def.is_struct() {
        return Err(NotAggregateReason::NotAStruct);
    }
    if adt_def.destructor(tcx).is_some() {
        return Err(NotAggregateReason::ImplementsDrop);
    }
    let variant = adt_def.non_enum_variant();
    if variant.is_field_list_non_exhaustive() {
        return Err(NotAggregateReason::NonExhaustive);
    }
    if has_manual_default_impl(db, def_id, self_ty) {
        return Err(NotAggregateReason::ManualDefault);
    }
    let crubit_attrs = crubit_attr::get_attrs(tcx, def_id).unwrap_or_default();
    if crubit_attrs.cpp_enum.is_some() {
        return Err(NotAggregateReason::CppEnum);
    }
    let typing_env = ty::TypingEnv::fully_monomorphized();
    let mut drop_glue_count = 0;
    for field_def in &variant.fields {
        if field_def_is_pub_and_stable(tcx, field_def).is_err() {
            return Err(NotAggregateReason::NonPublicField(field_def.name));
        }
        let ty = field_def.ty(tcx, adt_generic_args);
        let ty = normalize_ty(tcx, tcx.param_env(field_def.did), ty);
        if get_layout(tcx, ty).is_err() {
            return Err(NotAggregateReason::FieldLayoutError(field_def.name));
        }
        if !db.can_be_made_layout_compatible(ty).unwrap_or(true) {
            return Err(NotAggregateReason::IncompatibleBridgedField(field_def.name));
        }
        if db.format_ty_for_cc(ty, TypeLocation::Field).is_err() {
            return Err(NotAggregateReason::UnsupportedFieldType(field_def.name));
        }
        if !is_type_default_constructible_in_cpp(db, ty) {
            return Err(NotAggregateReason::FieldNotDefaultConstructible(field_def.name));
        }
        if !db.is_bitwise_relocatable(ty) {
            return Err(NotAggregateReason::FieldNotBitwiseRelocatable(field_def.name));
        }
        if ty.needs_drop(tcx, typing_env) {
            // In C++, an aggregate's move constructor is implicitly deleted if any
            // member's move constructor is deleted. If a field requires drop glue
            // but is not C++-movable (e.g. it doesn't implement `Default` or `Clone`),
            // the aggregate would not be movable in C++ and could not be passed or
            // returned by value over FFI. Disqualifying such structs from aggregate
            // generation lets Crubit emit an `UnsafeRelocateTag` constructor instead.
            if !db.is_cpp_move_constructible(ty) {
                return Err(NotAggregateReason::FieldWithDropNotMovable(field_def.name));
            }
            if !crubit_attrs.field_drop_order_does_not_matter {
                drop_glue_count += 1;
                if drop_glue_count > 1 {
                    return Err(NotAggregateReason::MultipleDropFields);
                }
            }
        }
    }

    Ok(())
}

/// Returns whether the C++ constructor generated for a tuple struct, taking `field_tys` (as
/// returned by `variant_ctor_param_tys`), is `constexpr`.
fn is_tuple_struct_ctor_constexpr<'tcx>(
    db: &BindingsGenerator<'tcx>,
    field_tys: &[Ty<'tcx>],
) -> bool {
    field_tys.iter().all(|&ty| db.is_cpp_constexpr_move_constructible(ty))
}

/// Returns true if a non-aggregate struct `ty` receives a `constexpr` tuple struct constructor
/// (see `variant_ctor_param_tys`) and a trivial move constructor, making it a C++20 literal type
/// with a `constexpr` move constructor.
fn has_constexpr_tuple_struct_ctor<'tcx>(
    db: &BindingsGenerator<'tcx>,
    adt_def: ty::AdtDef<'tcx>,
    substs: GenericArgs<'tcx>,
    ty: Ty<'tcx>,
) -> bool {
    // The move constructor must be the trivial `= default` one to be `constexpr`.
    if !matches!(
        db.move_ctor_and_assignment_operator_codegen_style(ty),
        Some(MoveCodegenStyle::Default)
    ) {
        return false;
    }
    let variant = adt_def.non_enum_variant();
    // Structs with named fields (`struct S { x: i32 }`) have no tuple struct constructor.
    variant.ctor_def_id().is_some()
        && variant_ctor_param_tys(db, variant, substs)
            .is_ok_and(|field_tys| is_tuple_struct_ctor_constexpr(db, &field_tys))
}

fn is_unbridged_adt_cpp_constexpr_move_constructible<'tcx>(
    db: &BindingsGenerator<'tcx>,
    ty: Ty<'tcx>,
    adt_def: ty::AdtDef<'tcx>,
    substs: GenericArgs<'tcx>,
) -> bool {
    let tcx = db.tcx();
    let attrs = crubit_attr::get_attrs(tcx, adt_def.did()).unwrap_or_default();
    if attrs.cpp_enum.is_some() {
        return true;
    }
    match adt_def.adt_kind() {
        ty::AdtKind::Struct => {
            if is_struct_aggregate(db, Some(adt_def.did()), ty).is_ok() {
                adt_def.non_enum_variant().fields.iter().all(|f| {
                    let field_ty = f.ty(tcx, substs);
                    let field_ty = normalize_ty(tcx, tcx.param_env(f.did), field_ty);
                    db.is_cpp_constexpr_move_constructible(field_ty)
                })
            } else {
                has_constexpr_tuple_struct_ctor(db, adt_def, substs, ty)
            }
        }
        ty::AdtKind::Enum => {
            !adt_def.repr().c()
                && adt_def.variants().iter().any(|variant| {
                    variant.fields.iter().all(|f| {
                        let field_ty = f.ty(tcx, substs);
                        let field_ty = normalize_ty(tcx, tcx.param_env(f.did), field_ty);
                        db.is_cpp_constexpr_move_constructible(field_ty)
                    })
                })
        }
        ty::AdtKind::Union => false,
    }
}

/// Returns true if the type is a C++20 literal type with a `constexpr` move constructor, so
/// a `constexpr` C++ constructor can take it by value and move-initialize a member with it.
///
/// A non-template constructor declared `constexpr` in C++20 requires every parameter type to be a
/// literal type (`[dcl.constexpr]/3`) and every member initializer to call a `constexpr`
/// constructor (`-Winvalid-constexpr`).
pub fn is_cpp_constexpr_move_constructible<'tcx>(
    db: &BindingsGenerator<'tcx>,
    ty: Ty<'tcx>,
) -> bool {
    let tcx = db.tcx();
    let typing_env = ty::TypingEnv::fully_monomorphized();
    if ty.needs_drop(tcx, typing_env) {
        return false;
    }
    match db.classify_ty(ty) {
        TyCategory::Unit => false,
        TyCategory::Specialized { kind } => match kind {
            // `Option::None` has no fields, and `!ty.needs_drop()` is already verified above.
            SpecializableKind::Option { .. } => true,
            SpecializableKind::Result { ok_ty, err_ty } => {
                db.is_cpp_constexpr_move_constructible(*ok_ty)
                    || db.is_cpp_constexpr_move_constructible(*err_ty)
            }
            SpecializableKind::Vec { .. } | SpecializableKind::Tuple { .. } => false,
            SpecializableKind::UserDefined { adt, substs } => {
                is_unbridged_adt_cpp_constexpr_move_constructible(db, ty, *adt, *substs)
            }
        },
        TyCategory::Adt { adt, substs, category } => match category {
            AdtCategory::NonNull { .. }
            | AdtCategory::PinRef { .. }
            | AdtCategory::OtherPin { .. } => true,
            AdtCategory::Box(_) | AdtCategory::UnsizedBox { .. } | AdtCategory::CppType { .. } => {
                false
            }
            AdtCategory::CtorWrapper { .. }
            | AdtCategory::Coproduct { .. }
            | AdtCategory::CNil
            | AdtCategory::Other => {
                is_unbridged_adt_cpp_constexpr_move_constructible(db, ty, *adt, *substs)
            }
        },
        TyCategory::Other => match *ty.kind() {
            ty::Bool
            | ty::Char
            | ty::Int(_)
            | ty::Uint(_)
            | ty::Float(_)
            | ty::RawPtr(..)
            | ty::FnPtr(..)
            | ty::Ref(..) => true,
            ty::Array(elem_ty, _) => db.is_cpp_constexpr_move_constructible(elem_ty),
            _ => false,
        },
    }
}

/// Generates C++ hashing support (`AbslHashValue` and a `std::hash` template
/// specialization) for ADTs that implement `core::hash::Hash`.
///
/// Hashing is bridged across FFI via a single `extern "C"` Rust thunk that computes
/// a 64-bit hash using `crubit_support::hash::hash_u64` (Rapidhash).
/// - `AbslHashValue`: calls `H::combine(std::move(h), thunk(self))`, integrating with Abseil's
///   per-process randomized seed for hash flooding protection.
/// - `std::hash<T>`: returns `static_cast<std::size_t>(thunk(self))`.
fn generate_hash_impl<'tcx>(
    db: &BindingsGenerator<'tcx>,
    core: &AdtCoreBindings<'tcx>,
) -> ApiSnippets<'tcx> {
    let tcx = db.tcx();
    let Some(def_id) = core.def_id else {
        return ApiSnippets::default();
    };
    let err_snippets =
        |err| generate_unsupported_def_with_args(db, def_id, core.substs(), err).into_main_api();
    let Some(hash_trait_id) = tcx.get_diagnostic_item(sym::Hash) else {
        return err_snippets(anyhow!("Internal Crubit Error: `core::hash::Hash` trait not found."));
    };

    if !db.does_type_implement_trait(core.common.self_ty, hash_trait_id) {
        // This isn't an error, our type doesn't implement `Hash` and so we don't generate
        // any bindings.
        return ApiSnippets::default();
    }

    let static_self_ty = replace_all_regions_with_static(tcx, core.common.self_ty);
    let self_rs_ty = match db.format_ty_for_rs(static_self_ty) {
        Ok(ty) => ty,
        Err(err) => return err_snippets(err),
    };

    let thunk_name_str =
        match trait_method_thunk_name(db, hash_trait_id, "hash", core.common.self_ty, &[]) {
            Ok(name) => name,
            Err(err) => return err_snippets(err),
        };
    let thunk_name = format_ident!("{}", thunk_name_str);

    let adt_cc_fully_qualified_name = &core.common.cc_fully_qualified_name;

    let mut main_api_prereqs = CcPrerequisites::default();
    main_api_prereqs.includes.insert(CcInclude::utility());
    main_api_prereqs.lazy_template_specializations.insert(TemplateSpecialization::StdHash(
        StdHashTemplateSpecialization {
            self_ty: core.common.self_ty,
            self_ty_cc_name: adt_cc_fully_qualified_name.clone(),
            thunk_name: thunk_name.clone(),
        },
    ));

    let main_api = CcSnippet {
        tokens: quote! {
            __NEWLINE__ __COMMENT__ "AbslHashValue and std::hash support via core::hash::Hash"
            template <typename H>
            friend H AbslHashValue(H h, const #adt_cc_fully_qualified_name& self);
            __NEWLINE__
        },
        prereqs: main_api_prereqs,
    };

    let ref_self_ty = Ty::new_imm_ref(tcx, tcx.lifetimes.re_erased, core.common.self_ty);
    let ref_self_cc_ty = match db.format_ty_for_cc(
        ref_self_ty,
        TypeLocation::FnParam { is_self_param: true, elided_is_output: true },
    ) {
        Ok(ty) => ty,
        Err(err) => return err_snippets(err),
    };

    let mut cc_details = ref_self_cc_ty.map_snippets(|ref_self_cc_tokens| {
        quote! {
            namespace __crubit_internal {
                extern "C" ::std::uint64_t #thunk_name(#ref_self_cc_tokens);
            }
            template <typename H>
            inline H AbslHashValue(H h, const #adt_cc_fully_qualified_name& self) {
                return H::combine(::std::move(h), __crubit_internal::#thunk_name(self));
            }
        }
    });
    cc_details.prereqs.includes.insert(CcInclude::cstdint());
    cc_details.prereqs.includes.insert(CcInclude::utility());

    let rs_details = RsSnippet::new(quote! {
        #[unsafe(no_mangle)]
        extern "C" fn #thunk_name(self_: &#self_rs_ty) -> u64 {
            ::crubit_support::hash::hash_u64(self_)
        }
    });

    ApiSnippets { main_api, cc_details, rs_details }
}
/// Formats an algebraic data type (an ADT - a struct, an enum, or a union)
/// represented by `core`.  This function is infallible - after
/// `generate_adt_core` returns success we have committed to emitting C++
/// bindings for the ADT.
pub fn generate_adt<'tcx>(
    db: &BindingsGenerator<'tcx>,
    core: &AdtCoreBindings<'tcx>,
) -> ApiSnippets<'tcx> {
    let tcx = db.tcx();
    let adt_cc_name = &core.common.cc_short_name;
    let cc_fully_qualified_name = &core.common.cc_fully_qualified_name;
    let is_specialization =
        core.def_id.is_none_or(|id| query_compiler::has_non_lifetime_generics(tcx, id));

    // Handle `cpp_enum` structs.
    let crubit_attrs =
        core.def_id.and_then(|id| crubit_attr::get_attrs(tcx, id).ok()).unwrap_or_default();
    if crubit_attrs.cpp_enum.is_some() {
        return generate_cpp_enum(db, core);
    }

    let aggregate_result = is_struct_aggregate(db, core.def_id, core.common.self_ty);
    let is_aggregate = aggregate_result.is_ok();

    let default_ctor_snippets =
        if is_aggregate { ApiSnippets::default() } else { generate_default_ctor(db, core) };

    let copy_ctor_and_assignment_snippets = if is_aggregate {
        if is_copy(tcx, core.common.self_ty) {
            let qualified_adt_name = &core.common.cc_fully_qualified_name;
            let cc_details = CcSnippet::with_include(
                quote! {
                    static_assert(::std::is_trivially_copy_constructible_v<#qualified_adt_name>);
                    static_assert(::std::is_trivially_copy_assignable_v<#qualified_adt_name>);
                },
                CcInclude::type_traits(),
            );
            ApiSnippets { cc_details, ..Default::default() }
        } else {
            ApiSnippets::default()
        }
    } else {
        generate_copy_ctor_and_assignment_operator(db, core)
    };

    let move_ctor_and_assignment_snippets = if is_aggregate {
        if !adt_core_bindings_needs_drop(core, tcx) {
            let qualified_adt_name = &core.common.cc_fully_qualified_name;
            let cc_details = CcSnippet::with_include(
                quote! {
                    static_assert(::std::is_trivially_move_constructible_v<#qualified_adt_name>);
                    static_assert(::std::is_trivially_move_assignable_v<#qualified_adt_name>);
                },
                CcInclude::type_traits(),
            );
            ApiSnippets { cc_details, ..Default::default() }
        } else {
            ApiSnippets::default()
        }
    } else {
        generate_move_ctor_and_assignment_operator(db, core)
    };

    let relocating_ctor_snippets =
        if is_aggregate { ApiSnippets::default() } else { generate_relocating_ctor(db, core) };

    let mut member_function_names = HashSet::<String>::new();
    let self_is_not_generic =
        core.def_id.is_some_and(|id| !query_compiler::has_non_lifetime_generics(tcx, id));

    match core.common.self_ty.kind() {
        TyKind::Adt(..) | TyKind::Tuple(..) => {}
        _ => panic!("generate_adt called with an unexpected self type: {}", core.common.self_ty),
    }
    let impl_items_snippets = core
        .def_id
        .map(|id| tcx.inherent_impls(id))
        .unwrap_or_default()
        .iter()
        .copied()
        .filter_map(|impl_id| {
            if self_is_not_generic {
                Some((impl_id, None))
            } else {
                let impl_args = does_impl_apply(db, impl_id, core.common.self_ty)?;
                Some((impl_id, Some(impl_args)))
            }
        })
        .sorted_by_def_with(tcx, |(impl_id, _)| *impl_id)
        .flat_map(|(impl_id, impl_args)| {
            tcx.associated_items(impl_id).in_definition_order().map(move |item| (item, impl_args))
        })
        .filter_map(|(assoc_item, impl_args)| {
            let snippets = generate_associated_item(
                db,
                assoc_item,
                &mut member_function_names,
                impl_args,
                None,
                StaticMethodMode::Infer,
            )?;

            if !self_is_not_generic
                && snippets_introduce_recursive_specialization(tcx, core.common.self_ty, &snippets)
            {
                if let Some(unqualified_name) = db.symbol_unqualified_name(assoc_item.def_id) {
                    member_function_names.remove(unqualified_name.cpp_name.as_str());
                }
                return None;
            }

            Some(snippets)
        })
        .collect();

    // Enums with per-variant bindings construct variants with `V::Make` instead of `MakeV`.
    // `#[repr(C)]` enums keep their public `tag` and union of per-variant structs unless their
    // defining crate enables `repr_c_enum_api_v2` (b/489126000).
    let repr_c_enum_crate = core
        .common
        .self_ty
        .ty_adt_def()
        .filter(|adt_def| adt_def.is_enum() && adt_def.repr().c())
        .map(|adt_def| {
            db.symbol_canonical_name(adt_def.did())
                .map_or(adt_def.did().krate, |name| name.krate_num)
        });
    let enum_layout = if let Some(krate) = repr_c_enum_crate
        && !db.crate_features(krate).contains(crubit_feature::CrubitFeature::ReprCEnumApiV2)
    {
        Ok(None)
    } else {
        generate_enum::analyze_enum(db, core, &member_function_names)
    };
    let is_enum_api_v2 = matches!(enum_layout, Ok(Some(_)));
    let adt_based_ctors = if is_aggregate || is_enum_api_v2 {
        ApiSnippets::default()
    } else {
        generate_adt_based_ctors(db, core, &mut member_function_names)
    };

    let destructor_snippets = if is_aggregate {
        if !adt_core_bindings_needs_drop(core, tcx) {
            let cc_details = CcSnippet::with_include(
                quote! { static_assert(::std::is_trivially_destructible_v<#cc_fully_qualified_name>); },
                CcInclude::type_traits(),
            );
            ApiSnippets { cc_details, ..Default::default() }
        } else {
            ApiSnippets::default()
        }
    } else if adt_core_bindings_needs_drop(core, tcx) {
        let drop_trait_id =
            tcx.lang_items().drop_trait().expect("`Drop` trait should be present if `needs_drop");
        let TraitThunks {
            method_name_to_cc_thunk_name,
            cc_thunk_decls,
            rs_thunk_impls: rs_details,
        } = generate_trait_thunks(
            db,
            drop_trait_id,
            &[],
            core.common.self_ty,
            core.def_id,
            &core.rs_fully_qualified_name,
            /* is_constructor= */ false,
            /* within_template= */ false,
        )
        .expect("`generate_adt_core` should have already validated `Drop` support");
        let drop_thunk_name = method_name_to_cc_thunk_name
            .into_values()
            .exactly_one()
            .expect("Expecting a single `drop` method");
        // An enum with per-variant bindings and drop glue (but no `Drop` impl of its own) gets a
        // `constexpr` destructor that skips the Rust drop during constant evaluation:
        // `VariadicUnionStorage` only lets trivially destructible variants be constructed at
        // compile time, so the skipped drop never skips anything. See `VariadicUnionStorage` in
        // `support/rs_std/internal/enum.h`.
        let is_constexpr_enum_dtor = is_enum_api_v2
            && core
                .common
                .self_ty
                .ty_adt_def()
                .is_some_and(|adt_def| adt_def.destructor(tcx).is_none());
        if is_constexpr_enum_dtor {
            let main_api = CcSnippet::new(quote! {
                __NEWLINE__ __COMMENT__ "Drop::drop"
                constexpr ~#adt_cc_name(); __NEWLINE__
                __NEWLINE__
            });
            let mut cc_details = cc_thunk_decls.map_snippets(|cc_thunk_decls| {
                quote! {
                    #cc_thunk_decls
                    constexpr #cc_fully_qualified_name::~#adt_cc_name() {
                        if (!::std::is_constant_evaluated()) {
                            __crubit_internal::#drop_thunk_name(*this);
                        }
                    }
                }
            });
            cc_details.prereqs.includes.insert(CcInclude::type_traits());
            ApiSnippets { main_api, cc_details, rs_details }
        } else {
            let main_api = CcSnippet::new(quote! {
                __NEWLINE__ __COMMENT__ "Drop::drop"
                ~#adt_cc_name(); __NEWLINE__
                __NEWLINE__
            });
            let cc_details = cc_thunk_decls.map_snippets(|cc_thunk_decls| {
                quote! {
                    #cc_thunk_decls
                    inline #cc_fully_qualified_name::~#adt_cc_name() {
                        __crubit_internal::#drop_thunk_name(*this);
                    }
                }
            });
            ApiSnippets { main_api, cc_details, rs_details }
        }
    } else {
        let main_api = CcSnippet::new(quote! {
            __NEWLINE__ __COMMENT__ "No custom `Drop` impl and no custom \"drop glue\" required"
            ~#adt_cc_name() = default; __NEWLINE__
        });
        let cc_details = CcSnippet::with_include(
            quote! { static_assert(::std::is_trivially_destructible_v<#cc_fully_qualified_name>); },
            CcInclude::type_traits(),
        );
        ApiSnippets { main_api, cc_details, ..Default::default() }
    };
    let into_operator_snippets = generate_into_impls(db, core);
    let trait_operator_snippets = generate_trait_operator_impls(db, core);
    let constructor_operator_snippets = generate_constructor_impls(db, core, is_aggregate);
    let compare_snippets = generate_ord_and_partialord_impls(db, core);
    let display_snippets = generate_display_impl(db, core);
    let hash_snippets = generate_hash_impl(db, core);
    let into_iterator_snippets = generate_into_iterator_impls(db, core, &mut member_function_names)
        .unwrap_or_else(|err| {
            generate_unsupported_def_with_args(
                db,
                core.def_id.expect("DefId should be present for an ADT"),
                core.substs(),
                err,
            )
            .into_main_api()
        });

    let ApiSnippets {
        main_api: public_functions_main_api,
        cc_details: public_functions_cc_details,
        rs_details: public_functions_rs_details,
    } = [
        default_ctor_snippets,
        adt_based_ctors,
        destructor_snippets,
        move_ctor_and_assignment_snippets,
        copy_ctor_and_assignment_snippets,
        relocating_ctor_snippets,
        impl_items_snippets,
        into_operator_snippets,
        trait_operator_snippets,
        constructor_operator_snippets,
        display_snippets,
        hash_snippets,
        into_iterator_snippets,
        compare_snippets,
    ]
    .into_iter()
    .collect();

    let ApiSnippets {
        main_api: mut fields_main_api,
        cc_details: fields_cc_details,
        rs_details: fields_rs_details,
    } = match enum_layout {
        Ok(Some(enum_layout)) => generate_enum::generate_enum(db, core, enum_layout),
        enum_layout => {
            let fields = generate_fields(
                db,
                core.common.self_ty,
                &core.common.cc_short_name,
                &core.common.cc_fully_qualified_name,
                &core.rs_fully_qualified_name,
                &member_function_names,
                is_aggregate,
            );
            match enum_layout {
                Err(err) => {
                    let msg =
                        format!("Not using the `enum_api_v2` bindings for this enum: {err:#}");
                    fields.prepend_main_api(CcSnippet::new(quote! { __NEWLINE__ __COMMENT__ #msg }))
                }
                _ => fields,
            }
        }
    };

    if let Some(def_id) = core.def_id
        && fields_main_api.prereqs.defs.contains(&def_id)
    {
        fields_main_api.prereqs.fwd_decls.insert(def_id);
        fields_main_api.prereqs.defs.remove(&def_id);
    }

    let alignment = Literal::u64_unsuffixed(core.common.alignment_in_bytes);
    let size = Literal::u64_unsuffixed(core.common.size_in_bytes);
    let main_api = {
        let lifetime_params: Vec<String> =
            core.def_id.map(|def_id| lifetime_params_for_def(tcx, def_id)).unwrap_or_default();
        let rs_type = format_adt_rs_type_for_annotation(db, core, &lifetime_params)
            .unwrap_or_else(|_| core.rs_fully_qualified_name.to_string());
        let repr = core.def_id.map(|id| tcx.adt_def(id).repr());
        let is_packed = repr.is_some_and(|r| r.packed());

        // Only emit `alignas` when the C++ compiler cannot derive the alignment from the
        // fields itself: `#[repr(align)]`, `#[repr(packed)]`, or opaque byte-array fields.
        // For a plain aggregate it is redundant (`cc_details` asserts `alignof` anyway) and
        // harmful on 32-bit Windows: an explicit `alignas(8)` makes clang pass the struct by
        // pointer, while rustc passes it by value, so direct by-value calls mismatch.
        let needs_explicit_alignas =
            !is_aggregate || is_packed || repr.is_some_and(|r| r.align.is_some());

        let mut attributes = vec![quote! {CRUBIT_INTERNAL_RUST_TYPE(#rs_type)}];
        let lifetime_params_include =
            push_lifetime_params_attribute(db, &lifetime_params, &mut attributes);
        if needs_explicit_alignas {
            attributes.push(quote! {alignas(#alignment)});
        }
        if db.is_bitwise_relocatable(core.common.self_ty)
            && (is_aggregate
                || db
                    .move_ctor_and_assignment_operator_codegen_style(core.common.self_ty)
                    .is_some())
        {
            attributes.push(quote! {[[clang::trivial_abi]]});
        }
        if is_packed {
            attributes.push(quote! { __attribute__((packed)) })
        }

        // Additional attributes
        if let Some(def_id) = core.def_id {
            if let Some(tag) = generate_must_use_tag(tcx, def_id) {
                attributes.push(tag);
            }
            if let Some(tag) = generate_deprecated_tag(tcx, def_id) {
                attributes.push(tag);
            }
        }

        let not_aggregate_comment = match aggregate_result {
            Ok(()) => quote! {},
            Err(ref reason) => {
                let has_any_public_field = match core.common.self_ty.kind() {
                    TyKind::Adt(adt_def, _) if adt_def.is_struct() => adt_def
                        .non_enum_variant()
                        .fields
                        .iter()
                        .any(|f| field_def_is_pub_and_stable(tcx, f).is_ok()),
                    _ => false,
                };
                if has_any_public_field {
                    let msg = format!("Type is not a C++ aggregate: {reason}");
                    quote! { __NEWLINE__ __COMMENT__ #msg }
                } else {
                    quote! {}
                }
            }
        };

        let doc_comment = core.def_id.map(|id| generate_doc_comment(db, id)).unwrap_or_default();
        let keyword = &core.common.keyword;

        let (full_cc_name, template) = if is_specialization {
            (&core.common.cc_fully_qualified_name, quote! { __NEWLINE__ template <> })
        } else {
            (&core.common.cc_short_name, quote! {})
        };
        let bracketed_adt_cc_name = capture_for_kythe(db, full_cc_name);

        let mut snippet = [public_functions_main_api, fields_main_api].map_snippets(
            |[public_functions_main_api, fields_main_api]| {
                quote! {
                    __NEWLINE__ #doc_comment
                    #template
                    #keyword #(#attributes)* #bracketed_adt_cc_name final {
                        public: __NEWLINE__
                            #not_aggregate_comment
                            #public_functions_main_api
                        #fields_main_api
                    };
                    __NEWLINE__
                }
            },
        );
        snippet.prereqs.includes.insert(db.support_header("annotations_internal.h"));
        snippet.prereqs.includes.extend(lifetime_params_include);
        if let Some(def_id) = core.def_id {
            snippet.prereqs.fwd_decls.remove(&def_id);
        }
        snippet
    };
    let cc_details = {
        let full_cc_name = &core.common.cc_fully_qualified_name;
        let mut snippet = [public_functions_cc_details, fields_cc_details].map_snippets(
            |[public_functions_cc_details, fields_cc_details]| {
                quote! {
                    __NEWLINE__
                    static_assert(
                        sizeof(#full_cc_name) == #size,
                        "Verify that ADT layout didn't change since this header got generated");
                    static_assert(
                        alignof(#full_cc_name) == #alignment,
                        "Verify that ADT layout didn't change since this header got generated");
                    __NEWLINE__
                    #public_functions_cc_details
                    #fields_cc_details
                }
            },
        );
        if let Some(def_id) = core.def_id {
            snippet.prereqs.defs.insert(def_id);
        }
        snippet
    };
    let rs_details = {
        let adt_rs_name = &core.rs_fully_qualified_name;
        RsSnippet::new(quote! {
            const _: () = assert!(::core::mem::size_of::<#adt_rs_name>() == #size);
            const _: () = assert!(::core::mem::align_of::<#adt_rs_name>() == #alignment);
        }) + public_functions_rs_details
            + fields_rs_details
    };
    ApiSnippets { main_api, cc_details, rs_details }
}

fn adt_cc_keyword(adt_def: ty::AdtDef<'_>, crubit_attrs: &crubit_attr::CrubitAttrs) -> TokenStream {
    match adt_def.adt_kind() {
        ty::AdtKind::Struct => match crubit_attrs.cpp_enum {
            Some(cpp_enum_symbol) => {
                let s = cpp_enum_symbol.as_str();
                match s {
                    "enum" => quote! { enum },
                    "enum class" => quote! { enum class },
                    _ => panic!("Unsupported `cpp_enum` tag: {s}"),
                }
            }
            None => quote! { struct },
        },
        ty::AdtKind::Enum => quote! { struct },
        ty::AdtKind::Union => quote! { union },
    }
}

pub struct GenericAdtHeader {
    pub canonical_name: database::FullyQualifiedName,
    pub keyword: TokenStream,
    pub cpp_name: Ident,
    pub fully_qualified_cc_name: TokenStream,
    pub template_args: Vec<Ident>,
}

pub fn get_generic_adt_header<'tcx>(
    db: &BindingsGenerator<'tcx>,
    def_id: DefId,
) -> Result<GenericAdtHeader> {
    let tcx = db.tcx();
    let canonical_name = db.symbol_canonical_name(def_id)?;

    let attributes = crubit_attr::get_attrs(tcx, def_id).unwrap_or_default();
    if let Some(cpp_type) = canonical_name.unqualified.cpp_type {
        let item_name = tcx.def_path_str(def_id);
        bail!(
            "Type bindings for {item_name} suppressed due to being mapped to \
                    an existing C++ type ({cpp_type})"
        );
    }

    let is_stdlib_stable_reexport =
        matches!(tcx.crate_name(def_id.krate).as_str(), "core" | "alloc")
            && matches!(tcx.crate_name(canonical_name.krate_num).as_str(), "std" | "alloc");
    ensure!(
        canonical_name.krate_num == def_id.krate || is_stdlib_stable_reexport,
        "Transitively re-exported generic types are not supported yet (b/259749095)"
    );

    ensure!(
        db.are_generics_enabled(def_id.krate),
        "crubit.rs/errors/unsupported_type: Generic types are not supported yet (b/259749095)"
    );

    ensure!(attributes.cpp_enum.is_none(), "`cpp_enum` structs cannot be generic");

    let adt_def = tcx.adt_def(def_id);
    let keyword = adt_cc_keyword(adt_def, &attributes);

    let cpp_name = format_cc_ident(canonical_name.unqualified.cpp_name.as_str())
        .context("Error formatting item name")?;
    let fully_qualified_cc_name = canonical_name.format_for_cc(db)?;

    let generics = tcx.generics_of(def_id);
    let template_args = get_cc_template_args(generics)?;

    ensure!(!template_args.is_empty(), "Generic ADT must have at least one type parameter");

    Ok(GenericAdtHeader {
        canonical_name: canonical_name.clone(),
        keyword,
        cpp_name,
        fully_qualified_cc_name,
        template_args,
    })
}

/// Formats a forward declaration for a generic ADT.
pub fn generate_generic_adt_fwd_decl<'tcx>(
    db: &BindingsGenerator<'tcx>,
    def_id: DefId,
) -> Result<TokenStream> {
    let GenericAdtHeader { keyword, cpp_name, template_args, .. } =
        get_generic_adt_header(db, def_id)?;

    let template_params = template_args.iter().map(|arg| quote! { typename #arg });
    Ok(quote! {
        template <#(#template_params),*>
        #keyword #cpp_name;
    })
}

/// Formats a primary C++ class template declaration for a generic ADT.
pub fn generate_generic_adt_declaration<'tcx>(
    db: &BindingsGenerator<'tcx>,
    def_id: DefId,
) -> Result<TokenStream> {
    let GenericAdtHeader { keyword, cpp_name, template_args, .. } =
        get_generic_adt_header(db, def_id)?;

    let doc_comment = generate_doc_comment(db, def_id);
    let bracketed_cpp_name = capture_for_kythe(db, &cpp_name);

    Ok(quote! {
        __NEWLINE__ #doc_comment
        template <#(typename #template_args),*>
        #keyword #bracketed_cpp_name {
            static_assert(false, "This template can only be used via a specialization");
        };
        __NEWLINE__
    })
}

/// Formats the Rust type path for `CRUBIT_INTERNAL_RUST_TYPE(...)`, preserving lifetime
/// parameters as `{'a}` interpolation placeholders so `rs_bindings_from_cc` can substitute
/// use-site lifetimes from C++ back into Rust.
fn format_adt_rs_type_for_annotation<'tcx>(
    db: &BindingsGenerator<'tcx>,
    core: &AdtCoreBindings<'tcx>,
    lifetime_params: &[String],
) -> Result<String> {
    let Some(def_id) = core.def_id else {
        return Ok(core.rs_fully_qualified_name.to_string());
    };
    if lifetime_params.is_empty() {
        return Ok(core.rs_fully_qualified_name.to_string());
    }
    let tcx = db.tcx();
    let generics = tcx.generics_of(def_id);
    let type_name = db.symbol_canonical_name(def_id)?.format_for_rs();
    let TyKind::Adt(_, substs) = core.common.self_ty.kind() else {
        return Ok(core.rs_fully_qualified_name.to_string());
    };
    let generic_args = generics
        .own_params
        .iter()
        .zip(substs.iter())
        .map(|(param, subst)| match subst.kind() {
            ty::GenericArgKind::Lifetime(_) => {
                let lt_name = param
                    .name
                    .as_str()
                    .strip_prefix('\'')
                    .expect("Rust lifetime parameters should start with `'`");
                let lt = make_rs_lifetime_ident(lt_name);
                Ok(quote! { { #lt } })
            }
            ty::GenericArgKind::Type(arg_ty) => {
                let static_arg_ty = replace_all_regions_with_static(tcx, arg_ty);
                Ok(db.format_ty_for_rs(static_arg_ty)?.clone())
            }
            ty::GenericArgKind::Const(_) => {
                bail!("`const`-generic ADTs are not supported yet (b/259749095)")
            }
        })
        .collect::<Result<Vec<_>>>()?;
    Ok(quote! { #type_name < #(#generic_args),* > }.to_string())
}

/// Implementation of `BindingsGenerator::generate_adt_core`.
pub fn generate_adt_core<'tcx>(
    db: &BindingsGenerator<'tcx>,
    def_id: DefId,
) -> Result<AdtCoreBindings<'tcx>> {
    let tcx = db.tcx();
    // Note: we erase regions in order to get bindings regardless of what lifetime parameters are
    // present. We want to generate bindings for functions regardless of their lifetime bounds, as
    // C++ cannot special-case the availability of a function based on lifetimes.
    let self_ty = erase_regions(
        tcx,
        normalize_ty(tcx, tcx.param_env(def_id), tcx.type_of(def_id).instantiate_identity()),
    );
    assert!(self_ty.is_adt());
    let fully_qualified_name = db.symbol_canonical_name(def_id)?;
    let self_ty_cc = CcSnippet::new(fully_qualified_name.format_for_cc(db)?);
    generate_adt_core_for_ty(db, self_ty, &self_ty_cc)
}

pub fn generate_adt_core_for_ty<'tcx>(
    db: &BindingsGenerator<'tcx>,
    self_ty: Ty<'tcx>,
    self_ty_cc: &CcSnippet<'tcx>,
) -> Result<AdtCoreBindings<'tcx>> {
    let tcx = db.tcx();
    let adt_def = self_ty.ty_adt_def().ok_or_else(|| anyhow!("`self_ty` must be an ADT"))?;
    let def_id = adt_def.did();

    let fully_qualified_name = db.symbol_canonical_name(def_id)?;

    let rs_fully_qualified_name = if query_compiler::has_non_lifetime_generics(tcx, def_id) {
        let static_self_ty = replace_all_regions_with_static(tcx, self_ty);
        db.format_ty_for_rs(static_self_ty)?.clone()
    } else {
        fully_qualified_name.format_for_rs()
    };
    let cpp_name = format_cc_ident(fully_qualified_name.unqualified.cpp_name.as_str())
        .context("Error formatting item name")?;
    let crubit_attrs = crubit_attr::get_attrs(tcx, def_id).unwrap_or_default();

    let keyword = adt_cc_keyword(adt_def, &crubit_attrs);

    if crubit_attrs.cpp_enum.is_some() {
        ensure!(
            adt_def.repr().transparent(),
            "`cpp_enum` struct must be annotated with `#[repr(transparent)]`"
        );
    }

    let layout = get_validated_layout(tcx, self_ty)?;
    let alignment_in_bytes = layout.align().bytes();
    let size_in_bytes = layout.size().bytes();

    let cc_short_name = quote! { #cpp_name };
    let cc_fully_qualified_name = self_ty_cc.tokens.clone();

    Ok(AdtCoreBindings {
        common: Rc::new(CoreBindingsCommon {
            keyword,
            cc_short_name,
            cc_fully_qualified_name,
            self_ty,
            alignment_in_bytes,
            size_in_bytes,
        }),
        def_id: Some(def_id),
        rs_fully_qualified_name,
    })
}

/// Generates C++ bindings that are equivalent to using Rust constructors.
///
/// For example:
/// * `MyTupleStruct(1,2,3)` is exposed as a C++ constructor that takes field values as arguments.
/// * crubit.rs-enum-ctor-name-and-shape discusses provoding bindings for `MyEnum::NoPayloadVariant`
///   (b/487399481) and `MyEnum::TuplePayloadVariant(1, 2, 3)` (b/487356976)
fn generate_adt_based_ctors<'tcx>(
    db: &BindingsGenerator<'tcx>,
    core: &AdtCoreBindings<'tcx>,
    member_function_names: &mut HashSet<String>,
) -> ApiSnippets<'tcx> {
    let TyKind::Adt(adt_def, _) = core.common.self_ty.kind() else {
        panic!("Attempted to generate constructor for a non-ADT type: {:?}", core.common.self_ty)
    };

    // Silently suppress errors for synthesized constructors (e.g. a tuple struct constructor
    // doesn't really correspond to an explicit Rust API, so we don't report errors about
    // generating bindings for such "API").
    let should_suppress_errors =
        matches!(adt_def.adt_kind(), ty::AdtKind::Struct | ty::AdtKind::Union);

    adt_def
        .variants()
        .iter_enumerated()
        .filter_map(|(variant_index, variant)| {
            generate_unsupported::error_scope!(db, variant.def_id, core.substs());
            match generate_variant_ctor(db, core, member_function_names, variant_index, variant) {
                Ok(snippets) => Some(snippets),
                Err(_) if should_suppress_errors => None,
                Err(err) => Some(Cow::Owned(
                    generate_unsupported_def_with_args(db, variant.def_id, core.substs(), err)
                        .into_main_api(),
                )),
            }
        })
        .collect()
}

#[derive(Debug, PartialEq, Eq, Copy, Clone)]
enum EnumKind {
    /// Enum with `#[repr(C)]` where bindings get `tag` and "payload" fields.
    ReprC,
    /// Enums (e.g. `#[repr(Rust)]` and `#[repr(u32)]`) that are represented as a blob of bytes
    /// (i.e. bindings only have a single, private `__opaque_blob_of_bytes` field).
    OpaqueBlobOfBytes,
}
fn get_enum_kind<'tcx>(adt_def: ty::AdtDef<'tcx>) -> Option<EnumKind> {
    if !adt_def.is_enum() {
        return None;
    }
    if adt_def.repr().c() {
        Some(EnumKind::ReprC)
    } else {
        Some(EnumKind::OpaqueBlobOfBytes)
    }
}

/// Returns the C++ parameter types for binding `variant`'s Rust tuple-like constructor (the
/// constructor function rustc implicitly defines for a tuple struct or a tuple/unit enum variant),
/// or the reason why it can't be bound.
///
/// Tuple structs are included because rustc models a struct as an ADT with a single variant
/// (`AdtDef::non_enum_variant`).
///
/// Doesn't check that `variant` has such a constructor (`variant.ctor_def_id()`) (callers can
/// if needed).
fn variant_ctor_param_tys<'tcx>(
    db: &BindingsGenerator<'tcx>,
    variant: &ty::VariantDef,
    generic_args: GenericArgs<'tcx>,
) -> Result<Vec<Ty<'tcx>>> {
    let tcx = db.tcx();

    if variant.is_field_list_non_exhaustive() {
        // The constructor of a `#[non_exhaustive]` struct or variant isn't public outside its
        // crate.
        bail!("`#[non_exhaustive]` structs don't get public constructors");
    }

    let field_tys = variant
        .fields
        .iter()
        .map(|field_def| {
            if let Err(private_or_unstable) = field_def_is_pub_and_stable(tcx, field_def) {
                // The Rust constructor is only as visible as its least visible field, and C++
                // can't mirror that restricted visibility.
                bail!("Field `{}` is {private_or_unstable}", field_def.name)
            }
            let ty = field_def.ty(tcx, generic_args);
            let ty = normalize_ty(tcx, tcx.param_env(field_def.did), ty);

            if !db.is_cpp_move_constructible(ty) {
                // Each field is passed to the binding by value, so it must be movable in C++.
                bail!("Field `{}` is not movable in C++", field_def.name)
            }

            Ok(ty)
        })
        .collect::<Result<Vec<Ty<'tcx>>>>()?;

    // A field type that can't be expressed in C++ is replaced by a blob of bytes in the struct
    // layout, which shouldn't appear in the binding's signature. Zero-sized fields can't be
    // expressed in C++ either.
    for (i, &field_ty) in field_tys.iter().enumerate() {
        db.format_ty_for_cc(field_ty, TypeLocation::Other)?;
        if get_layout(tcx, field_ty)?.size().bytes() == 0 {
            bail!("Field `{i}` is zero-sized");
        }
    }

    Ok(field_tys)
}

fn generate_variant_ctor<'db, 'tcx>(
    db: &'db BindingsGenerator<'tcx>,
    core: &AdtCoreBindings<'tcx>,
    member_function_names: &mut HashSet<String>,
    variant_index: VariantIdx,
    variant: &'tcx ty::VariantDef,
) -> Result<Cow<'db, ApiSnippets<'tcx>>> {
    let tcx = db.tcx();

    let TyKind::Adt(adt_def, adt_generic_args) = *core.common.self_ty.kind() else {
        panic!("Attempted to generate constructor for a non-ADT type: {:?}", core.common.self_ty)
    };

    let field_tys = variant_ctor_param_tys(db, variant, adt_generic_args)?;

    let mut main_api_prereqs = CcPrerequisites::default();
    let main_api_params = field_tys
        .iter()
        .enumerate()
        .map(|(i, &field_ty)| {
            let cpp_type = db.format_ty_for_cc(field_ty, TypeLocation::Other)?;
            let cc_name = anonymous_field_ident(i);
            let cpp_type = cpp_type.into_tokens(&mut main_api_prereqs);
            Ok(quote! { #cpp_type #cc_name })
        })
        .collect::<Result<Vec<TokenStream>>>()?;

    let mut prereqs = main_api_prereqs.clone();
    prereqs.move_defs_to_fwd_decls();

    let Some(ctor_def_id) = variant.ctor_def_id() else {
        bail!("Constructing non-tuple, struct-like enum variants is not supported: b/487357254");
    };

    let adt_cc_name = &core.common.cc_short_name;
    let cc_fully_qualified_name = &core.common.cc_fully_qualified_name;
    match adt_def.adt_kind() {
        ty::AdtKind::Struct => {
            let constexpr =
                is_tuple_struct_ctor_constexpr(db, &field_tys).then_some(quote! { constexpr });
            let explicit = (main_api_params.len() == 1).then_some(quote! { explicit });
            // Initialize fields (and, when `constexpr`, any emitted padding members) in memory
            // order so they match the class member declaration order from `emit_struct_field`.
            // C++ initializes members in declaration order regardless, but a mismatch would
            // trigger a warning from `-Wreorder-ctor`.
            // Padding members are only value-initialized for a `constexpr` constructor, because
            // constant evaluation requires every subobject to be initialized.
            let layout = get_layout(tcx, core.common.self_ty)?;
            let always_omit_padding = adt_def.repr().c();
            let mut initializers = Vec::with_capacity(field_tys.len());
            for (index, offset, offset_of_next_field) in
                CppFieldGenerator::field_offsets(&layout.fields, 0, layout.size.bytes())
            {
                let cc_name = anonymous_field_ident(index);
                initializers.push(quote! { #cc_name ( ::std::move ( #cc_name ) ) });
                if constexpr.is_some() && !always_omit_padding {
                    let field_size = get_layout(tcx, field_tys[index])?.size().bytes();
                    let padding = offset_of_next_field - offset - field_size;
                    if padding > 0 {
                        let padding_ident = format_ident!("__padding{index}");
                        initializers.push(quote! { #padding_ident {} });
                    }
                }
            }
            let initializer_list = if initializers.is_empty() {
                quote! {}
            } else {
                quote! { : #( #initializers ),* }
            };
            prereqs.includes.insert(CcInclude::utility());
            Ok(Cow::Owned(ApiSnippets {
                main_api: CcSnippet {
                    prereqs,
                    tokens: quote! {
                    __NEWLINE__ __COMMENT__ "Synthesized tuple constructor"
                    #constexpr #explicit #adt_cc_name (
                        #( #main_api_params ),*
                    ) #initializer_list { }
                    __NEWLINE__
                    },
                },
                ..Default::default()
            }))
        }
        ty::AdtKind::Enum => {
            let method_name = format_variant_ctor_cc_name(variant.name.as_str());
            if member_function_names.contains(&method_name) {
                bail!("Conflicting member function name: {method_name}");
            }
            let mut mark_method_name_as_used = || {
                let was_inserted = member_function_names.insert(method_name.clone());
                assert!(was_inserted, "Conflicting names rejected earlier (above)");
            };
            if !main_api_params.is_empty() {
                let result = db.generate_function(
                    ctor_def_id,
                    Some(adt_generic_args),
                    None,
                    StaticMethodMode::Infer,
                );
                if result.is_ok() {
                    mark_method_name_as_used();
                }
                return result.map(Cow::Borrowed);
            }
            let enum_kind = get_enum_kind(adt_def).expect("AtdKindEnum implied EnumKind");
            let body = match enum_kind {
                EnumKind::ReprC => {
                    let discr = core
                        .common
                        .self_ty
                        .discriminant_for_variant(tcx, variant_index)
                        .expect("Invalid VariantIdx");
                    let tag_literal = int_literal_of_ty(tcx, discr.val, discr.ty)
                        .expect("tag to be a valid scalar constant");
                    quote! {
                        return #adt_cc_name(PrivateTagCtorTag{}, Tag { #tag_literal });
                    }
                }
                EnumKind::OpaqueBlobOfBytes => {
                    let (tag_val, tag_size, tag_offset) = {
                        let layout = get_layout(tcx, core.common.self_ty)
                            .expect("Should verify layout earlier");
                        match layout.variants() {
                            rustc_abi::Variants::Empty => {
                                unreachable!("Uninhabited types should be rejected earlier")
                            }
                            rustc_abi::Variants::Single { .. } => (0, rustc_abi::Size::ZERO, 0),
                            rustc_abi::Variants::Multiple { tag_field, .. } => {
                                let typing_env = ty::TypingEnv::fully_monomorphized();
                                let tag = tcx.tag_for_variant(typing_env.as_query_input((
                                    tcx.erase_and_anonymize_regions(core.common.self_ty),
                                    variant_index,
                                )));
                                let (val, size) = match tag {
                                    Some(tag) => (tag.to_bits(tag.size()), tag.size()),
                                    None => unreachable!("Multiple variants must have a tag"),
                                };
                                let offset =
                                    layout.fields().offset(tag_field.as_usize()).bytes() as usize;
                                (val, size, offset)
                            }
                        }
                    };
                    let adt_size = core.common.size_in_bytes as usize;
                    let discr_bytesize = (adt_size - tag_offset).min(tag_size.bytes() as usize);
                    let tag_bytes = match tcx.sess.target.endian {
                        Endian::Little => &tag_val.to_le_bytes()[..discr_bytesize],
                        Endian::Big => {
                            &tag_val.to_be_bytes()[std::mem::size_of::<u128>() - discr_bytesize..]
                        }
                    };
                    let bytes = {
                        let mut bytes = vec![0; adt_size];
                        bytes[tag_offset..tag_offset + tag_bytes.len()].copy_from_slice(tag_bytes);
                        bytes.into_iter().map(Literal::u8_unsuffixed).collect_vec()
                    };
                    quote! {
                        return #adt_cc_name(PrivateBytesTag{}, { #( #bytes ),* });
                    }
                }
            };
            let constexpr = if adt_core_bindings_needs_drop(core, tcx) {
                // TODO(b/489085607): If we can make destructor `constexpr` (see bug for ideas)
                // then `constexpr` *here* can be used unconditionally.
                quote! {}
            } else {
                quote! { constexpr }
            };
            let doc_comment = generate_doc_comment(db, variant.def_id);
            let method_name = format_cc_ident(&method_name)?;
            mark_method_name_as_used();
            Ok(Cow::Owned(ApiSnippets {
                main_api: CcSnippet {
                    prereqs,
                    tokens: quote! {
                        __NEWLINE__ #doc_comment
                        static #constexpr #adt_cc_name #method_name();
                        __NEWLINE__
                    },
                },
                cc_details: CcSnippet::new(quote! {
                    __NEWLINE__
                    __COMMENT__ "`static` constructor"
                    inline #constexpr #cc_fully_qualified_name (#cc_fully_qualified_name::#method_name)() { #body }
                    __NEWLINE__
                }),
                ..Default::default()
            }))
        }
        ty::AdtKind::Union => bail!("Crubit doesn't provide bindings for constructing unions"),
    }
}

#[derive(Copy, Clone)]
enum FieldSize {
    /// Rust field is 0 bytes; in C++ it is omitted when `padding == 0`, or replaced with
    /// `padding` bytes of trailing/alignment padding.
    ZeroSized { padding: u64 },
    /// Rust field is non-zero-sized (or layout failed) and occupies `bytes` in C++.
    NonZeroSized { bytes: u64 },
}

impl FieldSize {
    /// Number of bytes the emitted C++ member occupies (or `0` if omitted).
    fn bytes(self) -> u64 {
        match self {
            FieldSize::ZeroSized { padding } => padding,
            FieldSize::NonZeroSized { bytes } => bytes,
        }
    }
}

struct Field<'db, 'tcx> {
    cpp_type: Result<&'db CcSnippet<'tcx>>,
    size: FieldSize,
    cc_name: Ident,
    rs_name: TokenStream,
    is_public: bool,
    index: usize,
    offset: u64,
    offset_of_next_field: u64,
    doc_comment: TokenStream,
    attributes: Vec<TokenStream>,
    /// `align_of::<T>()` if the field is a reference or pointer to a slice `[T]` (formatted as
    /// `rs::SliceRef<T>`). See `emit_struct_field`.
    slice_element_align: Option<u64>,
}

/// If `ty` is formatted as `rs::SliceRef<T>` (a reference or raw pointer to a slice `[T]`),
/// returns `align_of::<T>()`.
fn slice_element_align<'tcx>(tcx: TyCtxt<'tcx>, ty: Ty<'tcx>) -> Option<u64> {
    let pointee = match ty.kind() {
        ty::TyKind::Ref(_, pointee, _) | ty::TyKind::RawPtr(pointee, _) => *pointee,
        _ => return None,
    };
    let ty::TyKind::Slice(element_ty) = pointee.kind() else {
        return None;
    };
    get_layout(tcx, *element_ty).ok().map(|layout| layout.align().bytes())
}

#[derive(Debug, Default)]
struct CcFieldVisState {
    is_public: Option<bool>,
}

impl CcFieldVisState {
    fn public() -> Self {
        Self { is_public: Some(true) }
    }
    /// Ensures the current field visibility matches `is_public` by returning tokens to
    /// switch from `private:` to `public:` or vice versa. If the current access specifier
    /// already matches the requested one, no specifier is returned.
    fn set_is_public(&mut self, is_public: bool) -> TokenStream {
        if self.is_public == Some(is_public) {
            quote! {}
        } else {
            self.is_public = Some(is_public);
            if is_public {
                quote! { public: }
            } else {
                quote! { private: }
            }
        }
    }
}

struct CppVariantLayout<'db, 'tcx> {
    fields: Vec<Field<'db, 'tcx>>,
    size: u64,
}

enum CppLayout<'db, 'tcx> {
    Struct {
        fields: Vec<Field<'db, 'tcx>>,
        always_omit_padding: bool,
    },
    Union {
        fields: Vec<Field<'db, 'tcx>>,
    },
    Enum {
        enum_kind: EnumKind,
        tag_size_with_padding: u64,
        variants: Vec<CppVariantLayout<'db, 'tcx>>,
    },
}

struct CppFieldGenerator<'a, 'tcx> {
    db: &'a BindingsGenerator<'tcx>,
    layout: rustc_abi::Layout<'tcx>,
    self_ty: Ty<'tcx>,
    adt_def: Option<ty::AdtDef<'tcx>>,
    adt_generic_args: Option<GenericArgs<'tcx>>,
    cc_short_name: &'a TokenStream,
    cc_fully_qualified_name: &'a TokenStream,
    rs_fully_qualified_name: &'a TokenStream,
    member_function_names: &'a HashSet<String>,
}

impl<'a, 'tcx> CppFieldGenerator<'a, 'tcx> {
    /// Returns the fields of each variant of an ADT or tuple. For structs and tuples, there will be
    /// only one variant.
    ///
    /// If a valid C++ representation is not possible, returns a single error field for the ADT.
    fn variant_fields(
        &self,
        enum_kind: Option<EnumKind>,
        tag_size_with_padding: u64,
    ) -> Vec<CppVariantLayout<'a, 'tcx>> {
        if let Some(adt_def) = self.adt_def {
            if let ty::AdtKind::Enum = adt_def.adt_kind()
                && enum_kind != Some(EnumKind::ReprC)
            {
                return vec![CppVariantLayout {
                    fields: vec![Field {
                        cpp_type: Err(anyhow!(
                            "No support for bindings of individual non-repr(C) `enum`s"
                        )),
                        size: FieldSize::NonZeroSized { bytes: self.layout.size.bytes() },
                        cc_name: format_ident!("__opaque_blob_of_bytes"),
                        rs_name: quote! { __opaque_blob_of_bytes },
                        is_public: false,
                        index: 0,
                        offset: 0,
                        offset_of_next_field: self.layout.size.bytes(),
                        doc_comment: quote! {},
                        attributes: vec![],
                        slice_element_align: None,
                    }],
                    size: self.layout.size.bytes(),
                }];
            };

            let layout = &self.layout;
            let layout_variants = layout.variants();

            let variant_layout_field_sizes = match layout_variants {
                Variants::Single { .. } | Variants::Empty => {
                    vec![(layout.fields.clone(), layout.size.bytes())]
                }
                Variants::Multiple { tag: _, tag_encoding: _, tag_field: _, variants } => variants
                    .iter_enumerated()
                    .map(|(variant_index, variant)| {
                        let size =
                            if self.variant_has_non_zst_fields(adt_def.variant(variant_index)) {
                                variant.size.bytes() - tag_size_with_padding
                            } else {
                                0
                            };
                        (LayoutData::for_variant(layout, variant_index).fields, size)
                    })
                    .collect_vec(),
            };

            adt_def
                .variants()
                .iter()
                .zip(variant_layout_field_sizes)
                .map(|(variant, (field_shape, size))| {
                    let enum_adjustment =
                        if enum_kind == Some(EnumKind::ReprC) { tag_size_with_padding } else { 0 };

                    let fields = Self::field_offsets(&field_shape, enum_adjustment, size)
                        .map(|(index, offset, offset_of_next_field)| {
                            let field_def = &variant.fields[FieldIdx::from_usize(index)];
                            self.analyze_field(index, field_def, offset, offset_of_next_field)
                        })
                        .collect_vec();
                    CppVariantLayout { fields, size }
                })
                .collect_vec()
        } else if let ty::TyKind::Tuple(types) = self.self_ty.kind() {
            let layout = &self.layout;
            let size = layout.size.bytes();
            let fields = Self::field_offsets(layout.fields(), 0, size)
                .map(|(index, offset, offset_of_next_field)| {
                    self.analyze_tuple_field(index, types[index], offset, offset_of_next_field)
                })
                .collect_vec();

            vec![CppVariantLayout { fields, size }]
        } else {
            panic!("Expected ADT or Tuple type: {:?}", self.self_ty);
        }
    }

    fn variant_has_non_zst_fields(&self, variant_def: &ty::VariantDef) -> bool {
        let tcx = self.db.tcx();
        let generic_args = self.adt_generic_args.expect("generic args present for ADT field");
        variant_def.fields.iter().any(|field_def| {
            let ty = field_def.ty(tcx, generic_args);
            let ty = normalize_ty(tcx, tcx.param_env(field_def.did), ty);
            get_layout(tcx, ty).is_ok_and(|layout| layout.size().bytes() > 0)
        })
    }

    /// Returns `(index, offset, offset_of_next_field)` for each field in memory order.
    fn field_offsets(
        field_shape: &FieldsShape<FieldIdx>,
        enum_adjustment: u64,
        total_size: u64,
    ) -> impl Iterator<Item = (usize, u64, u64)> + '_ {
        field_shape
            .index_by_increasing_offset()
            .map(move |index| field_shape.offset(index).bytes() - enum_adjustment)
            .chain(once(total_size))
            .tuple_windows()
            .zip(field_shape.index_by_increasing_offset())
            .map(|((offset, offset_of_next_field), index)| (index, offset, offset_of_next_field))
    }

    fn analyze_layout(&self) -> Result<CppLayout<'a, 'tcx>> {
        let layout = &self.layout;

        let enum_kind = self.adt_def.and_then(get_enum_kind);
        let tag_size_with_padding = match enum_kind {
            Some(EnumKind::ReprC) => get_tag_size_with_padding(*layout),
            None | Some(EnumKind::OpaqueBlobOfBytes) => 0,
        };

        let variants = self.variant_fields(enum_kind, tag_size_with_padding);

        let adt_kind = self.adt_def.map(|d| d.adt_kind()).unwrap_or(ty::AdtKind::Struct);
        match adt_kind {
            ty::AdtKind::Struct => {
                let fields = variants.into_iter().next().map(|v| v.fields).unwrap_or_default();
                let always_omit_padding = self.adt_def.is_some_and(|adt| adt.repr().c())
                    && fields.iter().all(|field| field.cpp_type.is_ok());
                Ok(CppLayout::Struct { fields, always_omit_padding })
            }
            ty::AdtKind::Union => {
                let fields = variants.into_iter().next().map(|v| v.fields).unwrap_or_default();
                Ok(CppLayout::Union { fields })
            }
            ty::AdtKind::Enum => {
                let enum_kind = enum_kind.expect("Enum kind should be set for enums");
                Ok(CppLayout::Enum { enum_kind, tag_size_with_padding, variants })
            }
        }
    }

    /// Ensures that a field of type `ty` has a valid C++ type and returns it, if so.
    fn prepare_field_type(&self, ty: Ty<'tcx>) -> Result<&'a CcSnippet<'tcx>> {
        get_layout(self.db.tcx(), ty)?;
        if !self.db.can_be_made_layout_compatible(ty).unwrap_or(true) {
            bail!(
                "Field is a bridged type and might not be layout-compatible
                with the C++ type (b/400633609)"
            );
        }

        self.db.format_ty_for_cc(ty, TypeLocation::Field)
    }

    fn field_size(
        &self,
        ty: Ty<'tcx>,
        has_cpp_type: bool,
        offset: u64,
        offset_of_next_field: u64,
    ) -> FieldSize {
        let rs_size = get_layout(self.db.tcx(), ty).ok().map(|layout| layout.size().bytes());
        let cc_size = if !has_cpp_type && !self.adt_def.is_some_and(|adt| adt.is_union()) {
            offset_of_next_field - offset
        } else {
            rs_size.unwrap_or(0)
        };
        if rs_size == Some(0) {
            FieldSize::ZeroSized { padding: cc_size }
        } else {
            FieldSize::NonZeroSized { bytes: cc_size }
        }
    }

    fn analyze_tuple_field(
        &self,
        index: usize,
        ty: Ty<'tcx>,
        offset: u64,
        offset_of_next_field: u64,
    ) -> Field<'a, 'tcx> {
        let cpp_type = self.prepare_field_type(ty);
        let size = self.field_size(ty, cpp_type.is_ok(), offset, offset_of_next_field);
        let cc_name = anonymous_field_ident(index);
        let cc_name = if self.member_function_names.contains(&cc_name.to_string()) {
            format_ident!("{cc_name}_")
        } else {
            cc_name
        };
        let rs_index = Literal::usize_unsuffixed(index);
        let rs_name = quote! { #rs_index };

        Field {
            cpp_type,
            size,
            cc_name,
            rs_name,
            is_public: true,
            index,
            offset,
            offset_of_next_field,
            doc_comment: quote! {},
            attributes: vec![],
            slice_element_align: slice_element_align(self.db.tcx(), ty),
        }
    }

    fn analyze_field(
        &self,
        index: usize,
        field_def: &ty::FieldDef,
        offset: u64,
        offset_of_next_field: u64,
    ) -> Field<'a, 'tcx> {
        let tcx = self.db.tcx();
        let ty =
            field_def.ty(tcx, self.adt_generic_args.expect("generic args present for ADT field"));
        let ty = normalize_ty(tcx, tcx.param_env(field_def.did), ty);
        let pub_and_stable = field_def_is_pub_and_stable(tcx, field_def);
        // Without `--portable-abi-compatible`, `#[repr(transparent)]` types may be passed by
        // value across `extern "C"` thunks, where replacing e.g. `double` with a byte array
        // changes register classification.
        let is_legacy_transparent_abi = !self.db.portable_abi_compatible()
            && self.adt_def.is_some_and(|adt| adt.repr().transparent());
        let cpp_type = match &pub_and_stable {
            Err(private_or_unstable) if !is_legacy_transparent_abi => {
                Err(anyhow!("Field is {private_or_unstable}"))
            }
            _ => self.prepare_field_type(ty),
        };
        let size = self.field_size(ty, cpp_type.is_ok(), offset, offset_of_next_field);
        let name = field_def.ident(tcx).to_string();
        let cc_name = code_gen_utils::unkeyword_cpp_ident(&name).to_string();
        let cc_name = if self.member_function_names.contains(&cc_name) {
            format!("{cc_name}_")
        } else {
            cc_name
        };
        let cc_name =
            format_cc_ident(cc_name.as_str()).unwrap_or_else(|_err| anonymous_field_ident(index));
        let rs_name = {
            let name_starts_with_digit = name
                .as_str()
                .chars()
                .next()
                .expect("Empty names are unexpected (here and in general)")
                .is_ascii_digit();
            if name_starts_with_digit {
                let index = Literal::usize_unsuffixed(index);
                quote! { #index }
            } else {
                let name = make_rs_ident(name.as_str());
                quote! { #name }
            }
        };

        let mut attributes = vec![];
        if let Some(cc_deprecated_tag) = generate_deprecated_tag(tcx, field_def.did) {
            attributes.push(cc_deprecated_tag);
        }

        Field {
            cpp_type,
            size,
            cc_name,
            rs_name,
            is_public: pub_and_stable.is_ok(),
            index,
            offset,
            offset_of_next_field,
            doc_comment: generate_doc_comment(self.db, field_def.did),
            attributes,
            slice_element_align: slice_element_align(tcx, ty),
        }
    }

    fn generate_common_assertions(&self, fields: &[Field<'a, 'tcx>]) -> ApiSnippets<'tcx> {
        let adt_cc_fully_qualified_name = self.cc_fully_qualified_name;
        let adt_rs_name = self.rs_fully_qualified_name;

        let cc_details = if fields.is_empty() {
            CcSnippet::default()
        } else {
            let cc_assertions: TokenStream = fields
                .iter()
                .filter(|field| field.size.bytes() != 0)
                .map(|Field { cc_name, offset, .. }| {
                    let offset = Literal::u64_unsuffixed(*offset);
                    quote! { static_assert(#offset == offsetof(__crubit_assert_type, #cc_name)); }
                })
                .chain(fields.iter().filter(|field| field.cpp_type.is_ok()).filter_map(
                    |Field { cc_name, slice_element_align, .. }| {
                        // Checks the alignment that `emit_struct_field` passed to
                        // the `SliceRefDanglingTag` constructor, now that the element type is
                        // complete.
                        let align = Literal::u64_unsuffixed((*slice_element_align)?);
                        Some(quote! {
                            static_assert(#align == alignof(
                                decltype(__crubit_assert_type::#cc_name)::element_type));
                        })
                    },
                ))
                .collect();

            CcSnippet::with_include(
                quote! {
                    inline void #adt_cc_fully_qualified_name::__crubit_field_offset_assertions() {
                        using __crubit_assert_type = #adt_cc_fully_qualified_name;
                        #cc_assertions
                    }
                },
                CcInclude::cstddef(),
            )
        };

        let rs_details: RsSnippet = fields
            .iter()
            .filter(|field| field.is_public)
            .map(|Field { rs_name, offset, .. }| {
                let expected_offset = Literal::u64_unsuffixed(*offset);
                let actual_offset = quote! { ::core::mem::offset_of!(#adt_rs_name, #rs_name) };
                RsSnippet::new(
                    quote! { const _: () = assert!(#actual_offset == #expected_offset); },
                )
            })
            .collect();

        let method_decl = if fields.is_empty() {
            quote! {}
        } else {
            quote! { private: static void __crubit_field_offset_assertions(); }
        };

        ApiSnippets { main_api: CcSnippet::new(method_decl), cc_details, rs_details }
    }

    fn emit_field_err(
        &self,
        field: &Field<'a, 'tcx>,
        err: &arc_anyhow::Error,
        current_visibility: &mut CcFieldVisState,
    ) -> CcSnippet<'tcx> {
        let cc_name = &field.cc_name;
        let size = field.size.bytes();

        if size == 0 {
            let msg = format!("Field `{cc_name}` omitted: C++ does not support zero-sized types.");
            return CcSnippet::new(quote! {__NEWLINE__ __COMMENT__ #msg});
        }
        let msg = match field.size {
            FieldSize::ZeroSized { .. } => {
                format!("Zero-sized field has been replaced with padding: {err:#}")
            }
            FieldSize::NonZeroSized { .. } => {
                format!("Field type has been replaced with a blob of bytes: {err:#}")
            }
        };
        let visibility = current_visibility.set_is_public(false);
        let size = Literal::u64_unsuffixed(size);
        let tokens = quote! {
            #visibility __NEWLINE__
                __COMMENT__ #msg
                ::std::array<unsigned char, #size> #cc_name;
        };
        CcSnippet::with_include(tokens, CcInclude::array())
    }

    fn emit_struct_field(
        &self,
        field: Field<'a, 'tcx>,
        current_visibility: &mut CcFieldVisState,
        always_omit_padding: bool,
        is_aggregate: bool,
    ) -> CcSnippet<'tcx> {
        let cc_name = &field.cc_name;
        let bracketed_cc_name = capture_for_kythe(self.db, cc_name);

        let size = field.size.bytes();
        let cpp_type = match field.cpp_type {
            Err(ref err) => return self.emit_field_err(&field, err, current_visibility),
            Ok(cpp_type) => cpp_type,
        };

        assert!((field.offset + size) <= field.offset_of_next_field);
        let padding = field.offset_of_next_field - field.offset - size;

        let visibility = current_visibility.set_is_public(field.is_public);
        let doc_comment = field.doc_comment;
        let attributes = field.attributes;

        if is_aggregate {
            cpp_type.map_snippets(|cpp_type| {
                // `rs::SliceRef<T>{}` needs `alignof(T)`, so `T` would have to be defined before
                // this struct. That's impossible if `T` refers back to this struct, so pass the
                // alignment instead. `generate_common_assertions` checks it.
                let initializer = match field.slice_element_align {
                    Some(align) => {
                        let align = Literal::u64_unsuffixed(align);
                        quote! { ::crubit::internal::SliceRefDanglingTag{}, #align }
                    }
                    None => quote! {},
                };
                quote! {
                    #visibility __NEWLINE__
                    #doc_comment
                    #(#attributes)*
                    #cpp_type #bracketed_cc_name { #initializer };
                }
            })
        } else {
            let padding = if always_omit_padding || padding == 0 {
                quote! {}
            } else {
                let padding = Literal::u64_unsuffixed(padding);
                let ident = format_ident!("__padding{}", field.index);
                let padding_visibility = current_visibility.set_is_public(false);
                quote! { #padding_visibility unsigned char #ident[#padding]; }
            };
            cpp_type.map_snippets(|cpp_type| {
                quote! {
                    #visibility __NEWLINE__
                        // The anonymous union gives more control over when exactly
                        // the field constructors and destructors run. For example,
                        // this lets us initialize the fields for the first time via
                        // memcpy, in the move or UnsafeRelocateTag constructor, and lets
                        // us destroy them only by calling into Rust.
                        // See also b/288138612.
                        union { __NEWLINE__
                            #doc_comment
                            #(#attributes)*
                            #cpp_type #bracketed_cc_name;
                        };
                    #padding
                }
            })
        }
    }

    fn emit_union_field(
        &self,
        field: Field<'a, 'tcx>,
        current_visibility: &mut CcFieldVisState,
        is_repr_c: bool,
    ) -> CcSnippet<'tcx> {
        let cc_name = &field.cc_name;
        let bracketed_cc_name = capture_for_kythe(self.db, cc_name);

        let cpp_type = match field.cpp_type {
            Err(ref err) => return self.emit_field_err(&field, err, current_visibility),
            Ok(cpp_type) => cpp_type,
        };

        let visibility = current_visibility.set_is_public(field.is_public);
        let doc_comment = field.doc_comment;

        cpp_type.map_snippets(|cpp_type| {
            if is_repr_c {
                quote! {
                    #visibility __NEWLINE__
                    #doc_comment
                    #cpp_type #bracketed_cc_name;
                }
            } else {
                let internal_padding = if field.offset == 0 {
                    quote! {}
                } else {
                    let internal_padding_size = Literal::u64_unsuffixed(field.offset);
                    quote! {char __crubit_internal_padding[#internal_padding_size]}
                };
                quote! {
                    #visibility __NEWLINE__
                    #doc_comment
                    struct {
                        #internal_padding
                        #cpp_type value;
                    } #bracketed_cc_name;
                }
            }
        })
    }

    fn emit_enum_field(
        &self,
        field: &Field<'a, 'tcx>,
        current_visibility: &mut CcFieldVisState,
    ) -> CcSnippet<'tcx> {
        let cc_name = &field.cc_name;

        let cpp_type = match &field.cpp_type {
            Err(err) => return self.emit_field_err(field, err, current_visibility),
            Ok(cpp_type) => *cpp_type,
        };

        let visibility = current_visibility.set_is_public(field.is_public);
        cpp_type.map_snippets(|cpp_type| {
            quote! {
                #visibility __NEWLINE__ #cpp_type #cc_name;
            }
        })
    }

    fn generate_struct(
        &self,
        fields: Vec<Field<'a, 'tcx>>,
        always_omit_padding: bool,
        is_aggregate: bool,
    ) -> ApiSnippets<'tcx> {
        let assertions = self.generate_common_assertions(&fields);

        let mut current_visibility = CcFieldVisState::public();
        let fields: CcSnippet<'tcx> = fields
            .into_iter()
            .map(|field| {
                self.emit_struct_field(
                    field,
                    &mut current_visibility,
                    always_omit_padding,
                    is_aggregate,
                )
            })
            .collect();

        assertions.prepend_main_api(fields)
    }

    fn generate_union(&self, fields: Vec<Field<'a, 'tcx>>) -> ApiSnippets<'tcx> {
        let assertions = self.generate_common_assertions(&fields);

        let is_repr_c = self.adt_def.is_some_and(|adt| adt.repr().c());
        let mut current_visibility = CcFieldVisState::public();
        let fields: CcSnippet<'tcx> = fields
            .into_iter()
            .map(|field| self.emit_union_field(field, &mut current_visibility, is_repr_c))
            .collect();

        assertions.prepend_main_api(fields)
    }

    fn generate_enum(
        &self,
        enum_kind: EnumKind,
        tag_size_with_padding: u64,
        variants: Vec<CppVariantLayout<'a, 'tcx>>,
    ) -> ApiSnippets<'tcx> {
        let adt_def = self.adt_def.expect("Enum should have adt_def");
        let tcx = self.db.tcx();
        let adt_cc_fully_qualified_name = self.cc_fully_qualified_name;
        let layout_variants = &self.layout.variants;

        let cc_details = if variants.is_empty() {
            CcSnippet::default()
        } else {
            let cc_assertions: TokenStream = match enum_kind {
                EnumKind::OpaqueBlobOfBytes => variants
                    .iter()
                    .flat_map(|v| &v.fields)
                    .filter(|field| field.size.bytes() != 0)
                    .map(|Field { cc_name, offset, .. }| {
                        let offset = Literal::u64_unsuffixed(*offset);
                        quote! {
                            {
                                using __crubit_assert_type = #adt_cc_fully_qualified_name;
                                static_assert(#offset == offsetof(__crubit_assert_type, #cc_name));
                            }
                        }
                    })
                    .collect(),
                EnumKind::ReprC => {
                    let variant_offset_assertions: TokenStream = adt_def.variants().iter().zip(variants.iter())
                        .map(|(variant_def, variant)| {
                            if variant.size == 0 {
                                quote! {}
                            } else {
                                let cc_variant_struct_name = format_cc_ident(variant_def.ident(tcx).as_str())
                                    .unwrap_or_else(|_err| format_ident!("err_field"));
                                let tag_unsuffixed = Literal::u64_unsuffixed(tag_size_with_padding);
                                quote! {
                                    {
                                        using __crubit_assert_type = #adt_cc_fully_qualified_name;
                                        static_assert(#tag_unsuffixed == offsetof(__crubit_assert_type, #cc_variant_struct_name));
                                    }
                                }
                            }
                        }).collect();
                    let variant_field_assertions: TokenStream = variants
                        .iter()
                        .enumerate()
                        .flat_map(|(variant_index, variant_layout)| {
                            let variant_def = adt_def.variant(VariantIdx::from_usize(variant_index));
                            let cc_variant = variant_def.ident(tcx);
                            let qualified_struct_name =
                                format_nonportable_cc_type_name(&format!("{}::__crubit_{}_struct", adt_cc_fully_qualified_name, cc_variant)).expect("generated invalid C++ identifier");
                            if variant_def.fields.is_empty() {
                                quote! {}
                            } else {
                                variant_layout.fields.iter().filter(|field| field.cpp_type.is_ok() && field.size.bytes() != 0 ).flat_map(move |Field { cc_name, offset, .. }| {
                                    let offset = Literal::u64_unsuffixed(*offset);
                                    quote! {
                                        {
                                            using __crubit_assert_variant_type = #qualified_struct_name;
                                            static_assert(#offset == offsetof(__crubit_assert_variant_type, #cc_name));
                                        }
                                    }
                                }).collect()
                            }
                    }).collect();
                    quote! {#variant_offset_assertions #variant_field_assertions }
                }
            };

            CcSnippet::with_include(
                quote! {
                    inline void #adt_cc_fully_qualified_name::__crubit_field_offset_assertions() {
                        #cc_assertions
                    }
                },
                CcInclude::cstddef(),
            )
        };

        let rs_details = RsSnippet::default();

        let assertions_method_decl = if variants.is_empty() {
            quote! {}
        } else {
            quote! { private: static void __crubit_field_offset_assertions(); }
        };

        let adt_size = Literal::u64_unsuffixed(self.layout.size.bytes());

        let fields = if enum_kind != EnumKind::ReprC {
            variants
                .iter()
                .flat_map(|v| &v.fields)
                .map(|field| self.emit_enum_field(field, &mut Default::default()))
                .collect::<CcSnippet<'tcx>>()
        } else {
            let tag_enum = match layout_variants {
                Variants::Single { .. } | Variants::Empty => CcSnippet::default(),
                Variants::Multiple { tag, .. } => {
                    let tag_ty = tag.primitive().to_int_ty(self.db.tcx());

                    let tag_snippet = self
                        .db
                        .format_ty_for_cc(tag_ty, TypeLocation::Other)
                        .expect("discriminant should be a integer type.");

                    let variant_enum_fields: TokenStream = adt_def
                        .variants()
                        .iter_enumerated()
                        .map(|(variant_index, variant_def)| {
                            let cc_variant_name = format_cc_ident(variant_def.name.as_str())
                                .unwrap_or_else(|_err| format_ident!("err_field"));
                            let tag_value = int_literal_of_ty(
                                tcx,
                                adt_def.discriminant_for_variant(tcx, variant_index).val,
                                tag_ty,
                            )
                            .expect("tag to be a valid scalar constant");
                            quote! {
                                __NEWLINE__ #cc_variant_name = #tag_value,
                            }
                        })
                        .collect();
                    tag_snippet.map_snippets(|tag_tokens| {
                        quote! {
                            __NEWLINE__ enum class Tag : #tag_tokens {
                                #variant_enum_fields
                            }; __NEWLINE__
                        }
                    })
                }
            };

            let mut current_visibility = CcFieldVisState::default();
            let snippets_per_variant: Vec<CcSnippet<'tcx>> = variants
                .iter()
                .map(|variant_layout| {
                    variant_layout
                        .fields
                        .iter()
                        .map(|field| self.emit_enum_field(field, &mut current_visibility))
                        .collect()
                })
                .collect();

            let layout = &self.layout;
            let variant_alignments = match layout_variants {
                Variants::Multiple { variants: layout_vars, .. } => {
                    // The alignment of a variant struct decides where the union of the
                    // variants lands inside the generated C++ struct, because the union
                    // follows the tag at `round_up(sizeof(tag), alignof(union))`. It must
                    // therefore never exceed the largest power of two that divides the Rust
                    // payload offset (`tag_size_with_padding`), or else the payload would be
                    // pushed past the offset that Rust uses.
                    //
                    // The alignment of the *variant layout* can be larger than that, because
                    // it also accounts for the tag and for an enum-wide `repr(align(N))`
                    // (which raises the alignment of the enum as a whole without moving any
                    // of its fields). Using it unmodified would e.g. place the payload of
                    // `#[repr(C, align(16))] enum E { A(i32) }` at offset 16 instead of 4.
                    //
                    // Capping it, rather than using the alignment of the payload fields,
                    // keeps the payload correctly aligned even when a field type had to be
                    // replaced with a less-aligned blob of bytes.
                    let max_alignment = if tag_size_with_padding == 0 {
                        // We use a value that is guaranteed to be larger than any possible
                        // alignment value in the min below.
                        u64::MAX
                    } else {
                        1u64 << tag_size_with_padding.trailing_zeros()
                    };
                    layout_vars
                        .iter_enumerated()
                        .map(|(i, _)| {
                            LayoutData::for_variant(layout, i).align.bytes().min(max_alignment)
                        })
                        .collect_vec()
                }
                Variants::Single { .. } | Variants::Empty => {
                    vec![self.layout.align.bytes()]
                }
            };

            let variant_structs: CcSnippet<'tcx> = adt_def
                .variants()
                .iter_enumerated()
                .zip(snippets_per_variant)
                .map(|((variant_index, variant_def), fields_for_variant)| {
                    let cc_variant_struct_name = format_cc_ident(
                        format!("__crubit_{}_struct", variant_def.ident(tcx).as_str()).as_ref(),
                    )
                    .unwrap_or_else(|_err| format_ident!("err_struct"));

                    let variant_alignment =
                        Literal::u64_unsuffixed(variant_alignments[variant_index.index()]);

                    if variants[variant_index.index()].size == 0 {
                        let cc_variant_name = format_cc_ident(variant_def.name.as_str())
                            .unwrap_or_else(|_err| format_ident!("err_field"));
                        let msg = format!(
                            "Variant {} has no size, so no struct is generated.",
                            cc_variant_name
                        );
                        CcSnippet::new(quote! {__NEWLINE__
                        __COMMENT__ #msg})
                    } else {
                        fields_for_variant.map_snippets(|fields_for_variant| {
                            quote! {
                                __NEWLINE__
                                struct alignas(#variant_alignment) #cc_variant_struct_name {
                                    #fields_for_variant
                                };
                            }
                        })
                    }
                })
                .collect();

            let variants_union_fields: TokenStream = adt_def
                .variants()
                .iter_enumerated()
                .map(|(variant_index, variant_def)| {
                    let cc_variant_name = format_cc_ident(variant_def.name.as_str())
                        .unwrap_or_else(|_err| format_ident!("err_field"));
                    let cc_variant_struct_type = format_cc_ident(
                        format!("__crubit_{}_struct", variant_def.ident(tcx).as_str()).as_ref(),
                    )
                    .unwrap_or_else(|_err| format_ident!("err_struct"));

                    if variants[variant_index.index()].size == 0 {
                        quote! {}
                    } else {
                        quote! {
                            #cc_variant_struct_type #cc_variant_name; __NEWLINE__
                        }
                    }
                })
                .collect();

            let variants_union: TokenStream = {
                let has_no_fields = variants.iter().all(|v| v.size == 0);

                if has_no_fields {
                    quote! {}
                } else {
                    quote! {
                        public: union {
                            #variants_union_fields
                        };
                    }
                }
            };

            [variant_structs, tag_enum].map_snippets(|[variant_structs, tag_enum]| {
                quote! {
                    #variant_structs __NEWLINE__
                    #tag_enum __NEWLINE__
                    public: Tag tag; __NEWLINE__
                    #variants_union
                }
            })
        };

        let cc_short_name = self.cc_short_name;
        let enum_opaque_bytes_ctor = match enum_kind {
            EnumKind::OpaqueBlobOfBytes => quote! {
                private:
                    struct PrivateBytesTag {};
                    constexpr #cc_short_name(PrivateBytesTag,
                                             ::std::array<unsigned char, #adt_size> bytes)
                        : __opaque_blob_of_bytes(bytes) {}
            },
            EnumKind::ReprC => quote! {
                private:
                    struct PrivateTagCtorTag {};
                    constexpr #cc_short_name(PrivateTagCtorTag, Tag tag)
                        : tag(tag) {}
            },
        };

        let main_api = fields.map_snippets(|fields| {
            quote! {
                #fields
                #enum_opaque_bytes_ctor
                #assertions_method_decl
            }
        });

        ApiSnippets { main_api, cc_details, rs_details }
    }
}

/// Returns the body of the C++ struct that represents the given ADT or tuple.
pub fn generate_fields<'tcx>(
    db: &BindingsGenerator<'tcx>,
    self_ty: Ty<'tcx>,
    cc_short_name: &TokenStream,
    cc_fully_qualified_name: &TokenStream,
    rs_fully_qualified_name: &TokenStream,
    member_function_names: &HashSet<String>,
    is_aggregate: bool,
) -> ApiSnippets<'tcx> {
    let (adt_def, adt_generic_args) = match self_ty.kind() {
        TyKind::Adt(adt_def, adt_generic_args) => (Some(*adt_def), Some(*adt_generic_args)),
        TyKind::Tuple(_) => (None, None),
        _ => panic!("Attempted to generate fields for a non-composite type: {:?}", self_ty),
    };

    let layout =
        get_layout(db.tcx(), self_ty).expect("Layout should be already verified by caller");

    let generator = CppFieldGenerator {
        db,
        layout,
        self_ty,
        adt_def,
        adt_generic_args,
        cc_short_name,
        cc_fully_qualified_name,
        rs_fully_qualified_name,
        member_function_names,
    };

    let layout_data = generator
        .analyze_layout()
        .expect("Layout analysis should succeed if caller verified layout");

    match layout_data {
        CppLayout::Struct { fields, always_omit_padding } => {
            generator.generate_struct(fields, always_omit_padding || is_aggregate, is_aggregate)
        }
        CppLayout::Union { fields } => generator.generate_union(fields),
        CppLayout::Enum { enum_kind, tag_size_with_padding, variants } => {
            generator.generate_enum(enum_kind, tag_size_with_padding, variants)
        }
    }
}

/// Generates the `(UnsafeRelocateTag, T&&)` constructor for the given ADT if it is
/// bitwise-relocatable (`is_bitwise_relocatable`).
pub fn generate_relocating_ctor<'tcx>(
    db: &BindingsGenerator<'tcx>,
    core: &AdtCoreBindings<'tcx>,
) -> ApiSnippets<'tcx> {
    if !db.is_bitwise_relocatable(core.common.self_ty) {
        return ApiSnippets::default();
    }
    let adt_cc_name = &core.common.cc_short_name;
    let cc_fully_qualified_name = &core.common.cc_fully_qualified_name;
    let main_api = CcSnippet::with_include(
        quote! {
            #adt_cc_name(::crubit::UnsafeRelocateTag, #adt_cc_name&& value); __NEWLINE__
        },
        // For `::crubit::UnsafeRelocateTag`
        db.support_header("internal/slot.h"),
    );
    let cc_details = CcSnippet::with_include(
        quote! {
            inline #cc_fully_qualified_name::#adt_cc_name(::crubit::UnsafeRelocateTag, #adt_cc_name&& value) {
                // This is a bit tricky. Note that the lifetime of `this` has already begun,
                // so memcpy is only being used to copy the object representation.
                //
                // Second, note that the current type is trivially relocatable
                // (because it came from Rust).
                //
                // Finally, note that none of the fields are initialized yet. (Each is in a
                // union.)
                //
                // So while `memcpy` doesn't usually work, it does here.
                ::std::memcpy(this, &value, sizeof(value));
            } __NEWLINE__
        },
        // For `std::memcpy`
        CcInclude::cstring(),
    );
    ApiSnippets { main_api, cc_details, ..Default::default() }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum PassingMode {
    Value,
    SharedRef,
    MutRef,
}

fn get_into_iterator_assoc_ty<'tcx>(
    tcx: TyCtxt<'tcx>,
    self_ty: Ty<'tcx>,
    into_iterator_trait_id: DefId,
    assoc_name: &str,
) -> Result<Ty<'tcx>> {
    let assoc_sym = Symbol::intern(assoc_name);
    let assoc_item = tcx
        .associated_items(into_iterator_trait_id)
        .in_definition_order()
        .find(|item| item.name() == assoc_sym && matches!(item.kind, ty::AssocKind::Type { .. }))
        .unwrap_or_else(|| panic!("{assoc_name} to be a required associated item of IntoIterator"));

    let projection_ty = Ty::new_projection(tcx, ty::IsRigid::No, assoc_item.def_id, [self_ty]);

    query_compiler::try_normalize(
        tcx,
        rustc_middle::ty::TypingEnv::fully_monomorphized(),
        projection_ty,
    )
    .map_err(|_| anyhow!("Failed to normalize `<{self_ty} as IntoIterator>::{assoc_name}`"))
}

fn generate_begin_and_end_for_type<'tcx>(
    db: &BindingsGenerator<'tcx>,
    core: &AdtCoreBindings<'tcx>,
    into_iterator_trait_id: DefId,
    passing_mode: PassingMode,
) -> Result<Option<ApiSnippets<'tcx>>> {
    let tcx = db.tcx();
    let self_ty = core.common.self_ty;
    let cc_fully_qualified_name = &core.common.cc_fully_qualified_name;

    let check_ty = match passing_mode {
        PassingMode::Value => self_ty,
        PassingMode::SharedRef => Ty::new_imm_ref(tcx, tcx.lifetimes.re_erased, self_ty),
        PassingMode::MutRef => Ty::new_mut_ref(tcx, tcx.lifetimes.re_erased, self_ty),
    };

    if let Some(iterator_trait_id) = tcx.get_diagnostic_item(sym::Iterator)
        && db.does_type_implement_trait(self_ty, iterator_trait_id)
    {
        let PassingMode::MutRef = passing_mode else {
            return Ok(None);
        };

        let adt_cc_name = &core.common.cc_short_name;
        let main_api = CcSnippet::with_include(
            quote! {
                template <typename TAdaptedSelf_ = #adt_cc_name>
                inline ::rs::IteratorAdapter<TAdaptedSelf_*> begin() & {
                    return ::rs::IteratorAdapter<TAdaptedSelf_*>(this);
                }
                inline ::rs::IteratorEnd end() & {
                    return ::rs::IteratorEnd();
                }
            },
            db.support_header("rs/iterator_adapter.h"),
        );

        return Ok(Some(ApiSnippets { main_api, ..Default::default() }));
    }

    if !db.does_type_implement_trait(check_ty, into_iterator_trait_id) {
        return Ok(None);
    }

    let into_iter_ty =
        get_into_iterator_assoc_ty(tcx, check_ty, into_iterator_trait_id, "IntoIter")?;

    let item_ty = get_into_iterator_assoc_ty(tcx, check_ty, into_iterator_trait_id, "Item")?;

    let _ = db
        .format_ty_for_cc(item_ty, TypeLocation::IteratorItem)
        .context("Failed to format IntoIterator::Item")?;

    let into_iter_cc_ty = db
        .format_ty_for_cc(into_iter_ty, TypeLocation::Other)
        .context("Failed to format IntoIterator::IntoIter")?;

    let static_check_ty = replace_all_regions_with_static(tcx, check_ty);
    let rs_fully_qualified_name = db.format_ty_for_rs(static_check_ty)?;

    let TraitThunks { method_name_to_cc_thunk_name, cc_thunk_decls, rs_thunk_impls } =
        generate_trait_thunks(
            db,
            into_iterator_trait_id,
            &[],
            check_ty,
            core.def_id,
            rs_fully_qualified_name,
            /* is_constructor= */ false,
            /* within_template= */ false,
        )?;

    let into_iter_thunk_name = method_name_to_cc_thunk_name
        .get(&sym::into_iter)
        .expect("IntoIterator trait missing into_iter method");

    let adt_cc_name = &core.common.cc_short_name;
    let param_cc_type_tokens = match passing_mode {
        PassingMode::Value => quote! { #adt_cc_name && },
        PassingMode::SharedRef => quote! { const #adt_cc_name & },
        PassingMode::MutRef => quote! { #adt_cc_name & },
    };

    let param = Param {
        cc_name: format_ident!("self_"),
        cpp_type: CcParamTy {
            snippet: Cow::Owned(CcSnippet::new(param_cc_type_tokens)),
            is_lifetime_bound: false,
        },
        ty: check_ty,
    };

    let impl_body = generate_thunk_call(
        db,
        into_iter_thunk_name.clone(),
        into_iter_ty,
        ThunkSelfParameter::new(
            /* has_self= */ false, /* by_copy= */ false,
            /* is_trait_method= */ false,
        ),
        &[param],
        /* is_async= */ false,
    )?;

    let iterator_trait_id = tcx
        .get_diagnostic_item(sym::Iterator)
        .ok_or_else(|| anyhow!("Iterator trait not found"))?;
    let mut impls = non_blanket_impls_for_ty(db, iterator_trait_id, into_iter_ty);
    let Some((trait_impl_def_id, _)) = impls.next() else {
        return Ok(None);
    };
    let has_type_or_const_params =
        query_compiler::has_non_lifetime_generics(tcx, trait_impl_def_id)
            || into_iter_ty
                .ty_adt_def()
                .is_some_and(|adt| query_compiler::has_non_lifetime_generics(tcx, adt.did()));
    if has_type_or_const_params {
        bail!("IntoIterator/Iterator impls with generic type or const parameters are not supported yet.");
    }
    let specialization = TemplateSpecialization::TraitImpl(TraitImplTemplateSpecialization {
        self_ty_cc_name: into_iter_cc_ty.tokens.clone(),
        trait_impl: trait_impl_def_id,
    });

    let call_expr = if matches!(into_iter_ty.kind(), ty::Ref(..)) {
        quote! { &call_into_iter() }
    } else {
        quote! { call_into_iter() }
    };

    let mut main_api =
        into_iter_cc_ty.map_snippets(|into_iter_cc_ty_tokens_main| match passing_mode {
            PassingMode::Value => quote! {
                template <typename TAdaptedSelf_ = #adt_cc_name>
                inline #into_iter_cc_ty_tokens_main into_iter() &&;
            },
            PassingMode::SharedRef | PassingMode::MutRef => {
                let ref_qualifiers = match passing_mode {
                    PassingMode::SharedRef => quote! { const & },
                    PassingMode::MutRef => quote! { & },
                    PassingMode::Value => unreachable!(),
                };
                quote! {
                    template <typename TAdaptedSelf_ = #adt_cc_name>
                    ::rs::IteratorAdapter< #into_iter_cc_ty_tokens_main > begin() #ref_qualifiers;
                    template <typename TAdaptedSelf_ = #adt_cc_name>
                    ::rs::IteratorEnd end() #ref_qualifiers;
                }
            }
        });
    main_api.prereqs.includes.insert(db.support_header("rs/iterator_adapter.h"));
    main_api.prereqs.move_defs_to_fwd_decls();
    main_api.prereqs.template_specializations.insert(specialization);

    let mut cc_details = [into_iter_cc_ty, &cc_thunk_decls, &impl_body].map_snippets(
        |[into_iter_cc_ty_tokens_details, cc_thunk_decls_tokens, impl_body_tokens]| {
            match passing_mode {
                PassingMode::Value => {
                    let self_binding = quote! { #adt_cc_name&& self_ = ::std::move(*this); };
                    quote! {
                        #cc_thunk_decls_tokens

                        template <typename TAdaptedSelf_>
                        inline #into_iter_cc_ty_tokens_details (#cc_fully_qualified_name :: into_iter) () && {
                            #self_binding
                            auto call_into_iter = [&]() -> decltype(auto) {
                                #impl_body_tokens
                            };
                            return #call_expr;
                        }
                    }
                }
                PassingMode::SharedRef | PassingMode::MutRef => {
                    let (ref_qualifiers, self_binding) = match passing_mode {
                        PassingMode::SharedRef => {
                            (quote! { const & }, quote! { const #adt_cc_name& self_ = *this; })
                        }
                        PassingMode::MutRef => {
                            (quote! { & }, quote! { #adt_cc_name& self_ = *this; })
                        }
                        PassingMode::Value => unreachable!(),
                    };
                    quote! {
                        #cc_thunk_decls_tokens

                        template <typename TAdaptedSelf_>
                        inline ::rs::IteratorAdapter< #into_iter_cc_ty_tokens_details > (#cc_fully_qualified_name :: begin) () #ref_qualifiers {
                            #self_binding
                            auto call_into_iter = [&]() -> decltype(auto) {
                                #impl_body_tokens
                            };
                            return ::rs::IteratorAdapter< #into_iter_cc_ty_tokens_details >(#call_expr);
                        }
                        template <typename TAdaptedSelf_>
                        inline ::rs::IteratorEnd (#cc_fully_qualified_name :: end) () #ref_qualifiers {
                            return ::rs::IteratorEnd();
                        }
                    }
                }
            }
        },
    );
    cc_details.prereqs.includes.insert(db.support_header("rs/iterator_adapter.h"));
    cc_details.prereqs.move_defs_to_fwd_decls();

    Ok(Some(ApiSnippets { main_api, cc_details, rs_details: rs_thunk_impls }))
}

fn generate_into_iterator_impls<'tcx>(
    db: &BindingsGenerator<'tcx>,
    core: &AdtCoreBindings<'tcx>,
    member_function_names: &mut HashSet<String>,
) -> Result<ApiSnippets<'tcx>> {
    let tcx = db.tcx();

    if member_function_names.contains("begin")
        || member_function_names.contains("end")
        || member_function_names.contains("into_iter")
    {
        bail!("{} has a method named `begin`, `end`, or `into_iter`, which prevents binding methods for IntoIterator.", core.common.self_ty);
    }

    let adt_def = core
        .common
        .self_ty
        .ty_adt_def()
        .expect("generate_adt_core should have confirmed this was an ADT");
    let has_conflicting_field = adt_def
        .all_fields()
        .any(|field| matches!(field.name.as_str(), "begin" | "end" | "into_iter"));
    if has_conflicting_field {
        bail!("{} has a field named `begin`, `end`, or `into_iter`, which prevents binding methods for IntoIterator.", core.common.self_ty);
    }

    let into_iterator_trait_id = tcx
        .get_diagnostic_item(sym::IntoIterator)
        .expect("Could not find IntoIterator trait. Please file a crubit bug.");

    Ok([PassingMode::Value, PassingMode::SharedRef, PassingMode::MutRef]
        .into_iter()
        .map(|mode| generate_begin_and_end_for_type(db, core, into_iterator_trait_id, mode))
        .filter_map(|result| {
            result.unwrap_or_else(|err| {
                core.def_id.map(|def_id| {
                    generate_unsupported_def_with_args(db, def_id, core.substs(), err)
                        .into_main_api()
                })
            })
        })
        .collect())
}

fn format_const_value<'tcx>(
    db: &BindingsGenerator<'tcx>,
    const_value: ConstValue,
    ty: Ty<'tcx>,
) -> Result<CcSnippet<'tcx>> {
    let tcx = db.tcx();
    if const_value == ConstValue::ZeroSized {
        bail!("const of type `{ty}` cannot be generated as zero-sized consts are not supported in C++.");
    }

    match *ty.kind() {
        ty::TyKind::Bool | ty::TyKind::Int(_) | ty::TyKind::Uint(_) | ty::TyKind::Float(_) => {
            let ConstValue::Scalar(scalar) = const_value else {
                bail!("Expected scalar value for const of type `{ty}`, but found: {const_value:?}");
            };
            let val_str = scalar_value_to_string(tcx, scalar, *ty.kind())?;
            let tokens = val_str
                .parse::<TokenStream>()
                .map_err(|e| anyhow!("Failed to parse scalar tokens: {e}"))?;
            Ok(CcSnippet::new(tokens))
        }
        ty::TyKind::Ref(_region, referent_ty, mutability)
            if matches!(referent_ty.kind(), ty::TyKind::Str) =>
        {
            if mutability.is_mut() {
                bail!("const of type `{ty}` cannot be generated as mutable references are not supported.");
            }
            let Some(slice) = const_value.try_get_slice_bytes_for_diagnostics(tcx) else {
                bail!("Failed to read &str slice bytes for constant of type `{ty}`");
            };
            let str_data = std::str::from_utf8(slice)
                .map_err(|e| anyhow!("Invalid UTF-8 in &str constant: {e}"))?;
            let tokens = quote! { ::rs::StrRef(#str_data) };
            Ok(CcSnippet::with_include(tokens, db.support_header("rs/str_ref.h")))
        }
        ty::TyKind::Adt(adt_def, _) if adt_def.is_struct() => {
            if tcx.crate_name(adt_def.did().krate).as_str() == "ffi_11"
                && let ConstValue::Scalar(scalar) = const_value
            {
                let val_str = scalar_value_to_string(tcx, scalar, *ty.kind())?;
                let tokens = val_str
                    .parse::<TokenStream>()
                    .map_err(|e| anyhow!("Failed to parse scalar tokens: {e}"))?;
                return Ok(CcSnippet::new(tokens));
            }

            if let Err(reason) = is_struct_aggregate(db, Some(adt_def.did()), ty) {
                bail!("const of type `{ty}` cannot be generated as it is not a C++ aggregate: {reason}");
            }

            let destructured = tcx
                .try_destructure_mir_constant_for_user_output(const_value, ty)
                .ok_or_else(|| anyhow!("Failed to destructure constant of type `{ty}`"))?;

            if destructured.fields.is_empty() {
                bail!("const of type `{ty}` cannot be generated as zero-sized consts are not supported in C++.");
            }

            let mut prereqs = CcPrerequisites::default();
            let mut field_tokens = Vec::with_capacity(destructured.fields.len());
            let variant = adt_def.non_enum_variant();
            for (index, (field_def, &(field_const_val, field_ty))) in
                variant.fields.iter().zip(destructured.fields.iter()).enumerate()
            {
                let field_snippet = format_const_value(db, field_const_val, field_ty)?;
                let field_value = field_snippet.into_tokens(&mut prereqs);
                let name = field_def.ident(tcx).to_string();
                let field_ident =
                    format_cc_ident(&name).unwrap_or_else(|_err| format_ident!("__field{index}"));
                field_tokens.push(quote! { .#field_ident = #field_value });
            }

            let type_snippet = db.format_ty_for_cc(ty, TypeLocation::Const)?;
            let cc_type = type_snippet.into_tokens(&mut prereqs);

            let tokens = quote! { #cc_type { #(#field_tokens),* } };
            Ok(CcSnippet { tokens, prereqs })
        }
        ty::TyKind::Array(_element_ty, _len) => {
            let destructured = tcx
                .try_destructure_mir_constant_for_user_output(const_value, ty)
                .ok_or_else(|| anyhow!("Failed to destructure constant of type `{ty}`"))?;

            let mut prereqs = CcPrerequisites::default();
            let mut elem_tokens = Vec::with_capacity(destructured.fields.len());
            for &(elem_const_val, elem_ty) in destructured.fields {
                let elem_snippet = format_const_value(db, elem_const_val, elem_ty)?;
                elem_tokens.push(elem_snippet.into_tokens(&mut prereqs));
            }

            let type_snippet = db.format_ty_for_cc(ty, TypeLocation::Const)?;
            let cc_type = type_snippet.into_tokens(&mut prereqs);

            let tokens = quote! { #cc_type { #(#elem_tokens),* } };
            Ok(CcSnippet { tokens, prereqs })
        }
        _ => {
            // TODO: b/552616991 - Support more constant types.
            bail!("const of type `{ty}` cannot be generated as only scalars, string references, and simple aggregate types are supported.");
        }
    }
}

pub fn generate_const<'tcx>(
    db: &BindingsGenerator<'tcx>,
    def_id: DefId,
    generic_args: Option<GenericArgs<'tcx>>,
) -> Result<ApiSnippets<'tcx>> {
    use get_generic_args::GenericClausesExt;
    let tcx = db.tcx();
    if !tcx.generics_of(def_id).is_own_empty() {
        bail!("Generic constants are not supported");
    }
    if generic_args.is_some() && tcx.trait_impl_of_assoc(def_id).is_none() {
        #[cfg_accessible(rustc_middle::ty::GenericPredicates)]
        let explicit_predicates = tcx.explicit_predicates_of(def_id);
        #[cfg_accessible(rustc_middle::ty::GenericClauses)]
        let explicit_predicates = tcx.explicit_clauses_of(def_id);
        if !explicit_predicates.clauses().is_empty() {
            bail!("Associated constants with their own predicates are not supported");
        }
    }
    let (ty, const_value) = match generic_args {
        Some(args) => {
            let typing_env = ty::TypingEnv::fully_monomorphized();
            let raw_ty = tcx.type_of(def_id).instantiate(tcx, args).skip_normalization();
            let ty = query_compiler::try_normalize(tcx, typing_env, raw_ty).map_err(|_| {
                anyhow!("Failed to normalize const type for {}", tcx.def_path_str(def_id))
            })?;
            let const_value = tcx
                .const_eval_resolve(
                    typing_env,
                    rustc_middle::mir::UnevaluatedConst::new(def_id, args),
                    tcx.def_span(def_id),
                )
                .map_err(|err| {
                    anyhow!("Failed to evaluate constant `{}`: {err:?}", tcx.def_path_str(def_id))
                })?;
            (ty, const_value)
        }
        None => {
            let ty = normalize_ty(
                tcx,
                tcx.param_env(def_id),
                tcx.type_of(def_id).instantiate_identity(),
            );
            let const_value = tcx.const_eval_poly(def_id).map_err(|err| {
                anyhow!("Failed to evaluate constant `{}`: {err:?}", tcx.def_path_str(def_id))
            })?;
            (ty, const_value)
        }
    };
    let rust_type = ty;
    let cc_type = db.format_ty_for_cc(rust_type, TypeLocation::Const)?;
    let Some(unqualified_const_name) = db.symbol_unqualified_name(def_id) else {
        panic!("`generate_const` called on unnamed constant {}", tcx.def_path_str(def_id));
    };
    let cc_name = format_cc_ident(unqualified_const_name.cpp_name.as_str())?;

    let cc_value = format_const_value(db, const_value, ty)?;

    let is_self_referential = tcx.inherent_impl_of_assoc(def_id).is_some_and(|impl_id| {
        let impl_ty = match generic_args {
            Some(args) => {
                let raw_impl_ty = tcx.type_of(impl_id).instantiate(tcx, args).skip_normalization();
                query_compiler::try_normalize(
                    tcx,
                    ty::TypingEnv::fully_monomorphized(),
                    raw_impl_ty,
                )
                .ok()
            }
            None => Some(normalize_ty(
                tcx,
                tcx.param_env(impl_id),
                tcx.type_of(impl_id).instantiate_identity(),
            )),
        };
        impl_ty.is_some_and(|impl_ty| {
            tcx.erase_and_anonymize_regions(impl_ty) == tcx.erase_and_anonymize_regions(ty)
        })
    });

    let cc_type_tokens = cc_type.tokens.clone();
    let cc_value_tokens = cc_value.tokens.clone();
    let main_api = [cc_type, &cc_value].map_snippets(|[cc_type, cc_value]| {
        if is_self_referential {
            quote! {
                static const #cc_type #cc_name;
            }
        } else {
            quote! {
                static constexpr #cc_type #cc_name = #cc_value;
            }
        }
    });

    Ok(if is_self_referential {
        ApiSnippets {
            main_api,
            // We know this works because cc_type is Self when is_self_referential is true.
            cc_details: CcSnippet::new(quote! {
                constexpr #cc_type_tokens (#cc_type_tokens :: #cc_name) = #cc_value_tokens;
            }),
            rs_details: RsSnippet::default(),
        }
    } else {
        main_api.into_main_api()
    })
}

/// Returns the bare lifetime parameter names (without leading `'`) declared directly on `def_id`.
pub fn lifetime_params_for_def<'tcx>(tcx: TyCtxt<'tcx>, def_id: DefId) -> Vec<String> {
    tcx.generics_of(def_id)
        .own_params
        .iter()
        .filter(|p| matches!(p.kind, ty::GenericParamDefKind::Lifetime))
        .map(|p| {
            p.name
                .as_str()
                .strip_prefix('\'')
                .expect("Rust lifetime parameters should start with `'`")
                .to_string()
        })
        .collect()
}

/// Adds the `$lifetime_params(...)` attribute, which declares a Rust type's lifetime parameters on
/// its C++ declaration, to `attributes`. Returns the support header that defines the attribute, or
/// `None` if the type has no lifetime parameters.
fn push_lifetime_params_attribute(
    db: &BindingsGenerator<'_>,
    lifetime_params: &[String],
    attributes: &mut Vec<TokenStream>,
) -> Option<CcInclude> {
    if lifetime_params.is_empty() {
        return None;
    }
    attributes.push(quote! {$lifetime_params(#(#lifetime_params),*)});
    Some(db.support_header("lifetime_annotations.h"))
}

pub fn create_type_alias_with_rs_type<'tcx>(
    db: &BindingsGenerator<'tcx>,
    def_id: DefId,
    rs_type: &str,
    alias_name: &str,
    alias_type: Ty<'tcx>,
    type_location: TypeLocation,
    lifetime_params: &[String],
) -> Result<CcSnippet<'tcx>> {
    let doc_comment = generate_doc_comment(db, def_id);
    let cc_bindings = db.format_ty_for_cc(alias_type, type_location)?;
    let alias_name = format_cc_ident(alias_name).context("Error formatting type alias name")?;

    let mut attributes = vec![quote! {CRUBIT_INTERNAL_RUST_TYPE(#rs_type)}];
    let lifetime_params_include =
        push_lifetime_params_attribute(db, lifetime_params, &mut attributes);
    if let Some(cc_deprecated_tag) = generate_deprecated_tag(db.tcx(), def_id) {
        attributes.push(cc_deprecated_tag);
    }

    let bracketed_alias_name = capture_for_kythe(db, &alias_name);

    let mut snippet = cc_bindings.map_snippets(|actual_type_name| {
        quote! { __NEWLINE__ #doc_comment using #bracketed_alias_name #(#attributes)* = #actual_type_name; }
    });
    snippet.prereqs.move_defs_to_fwd_decls();
    snippet.prereqs.includes.insert(db.support_header("annotations_internal.h"));
    snippet.prereqs.includes.extend(lifetime_params_include);

    Ok(snippet)
}

pub fn ref_trait_impls_by_referent<'tcx>(
    db: &BindingsGenerator<'tcx>,
    trait_def_id: DefId,
) -> database::RefTraitImpls {
    let tcx = db.tcx();
    let mut by_adt: HashMap<DefId, Vec<(usize, DefId)>> = HashMap::new();
    let mut by_tuple_arity: HashMap<usize, Vec<(usize, DefId)>> = HashMap::new();
    let mut alias_fallback: Vec<(usize, DefId)> = Vec::new();
    let mut other: Vec<(usize, DefId)> = Vec::new();

    let placeholder_ref = Ty::new_imm_ref(tcx, tcx.lifetimes.re_erased, tcx.types.unit);
    for (ord_idx, impl_id) in
        tcx.non_blanket_impls_for_ty(trait_def_id, placeholder_ref).enumerate()
    {
        // A `SimplifiedType::Ref` bucket does not discriminate on the referent, so it also
        // holds blanket impls like `impl<A, B> PartialEq<&B> for &A`. Exclude impls whose
        // uninstantiated referent is a bare type parameter.
        let uninstantiated_self_ty = tcx.type_of(impl_id).skip_binder();
        if let ty::TyKind::Ref(_, referent_ty, mutability) = uninstantiated_self_ty.kind() {
            if *mutability == ty::Mutability::Not {
                if matches!(referent_ty.kind(), ty::TyKind::Param(_)) {
                    continue; // Skip blanket refs
                }
                match referent_ty.kind() {
                    ty::TyKind::Adt(adt_def, _) => {
                        by_adt.entry(adt_def.did()).or_default().push((ord_idx, impl_id));
                    }
                    ty::TyKind::Tuple(tys) => {
                        by_tuple_arity.entry(tys.len()).or_default().push((ord_idx, impl_id));
                    }
                    ty::TyKind::Alias(..) => {
                        alias_fallback.push((ord_idx, impl_id));
                    }
                    _ => {
                        other.push((ord_idx, impl_id));
                    }
                }
            } else {
                other.push((ord_idx, impl_id));
            }
        } else {
            other.push((ord_idx, impl_id));
        }
    }
    database::RefTraitImpls { by_adt, by_tuple_arity, alias_fallback, other }
}
