// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#![feature(cfg_accessible)]
#![feature(rustc_private)]
#![feature(stmt_expr_attributes)]
#![feature(proc_macro_hygiene)]

#[rustversion::since(2026-09-27)]
extern crate rustc_attr_ir;
extern crate rustc_hir;
extern crate rustc_middle;
extern crate rustc_span;
use arc_anyhow::{Context, Result};
use code_gen_utils::{expect_format_cc_ident, make_rs_ident, CcInclude};
use database::code_snippet::{ApiSnippets, CcPrerequisites, CcSnippet, CcSnippets, RsSnippet};
use database::{BindingsGenerator, GenericArgs, StaticMethodMode, TypeLocation};
use error_report::{anyhow, bail};
use format_type::{
    check_fn_sig, format_cc_ident, format_param_types_for_cc_api, format_region_as_cc_lifetime,
    format_top_level_ns_for_crate, has_elided_region, is_bridged_type, is_thunk_required,
    region_is_elided,
};
use generate_comment::{
    capture_for_kythe, generate_deprecated_tag, generate_doc_comment, must_use_attr_of,
};
use generate_function_thunk::{
    bool_constraint_template_prefix, dyn_erased_future_output_ty, fn_arg_idents,
    format_dyn_erased_future_ty, format_variant_ctor_cc_name, function_symbol_name,
    generate_thunk_call, generate_thunk_decl, generate_thunk_impl, make_thunk_name, Param,
    ThunkKind, ThunkSelfParameter,
};
use itertools::Itertools;
use proc_macro2::{Ident, TokenStream};
use query_compiler::{
    is_copy, liberate_and_deanonymize_late_bound_regions, normalize_ty, GenericClausesExt,
};
use quote::quote;
use rustc_hir::def::DefKind;
use rustc_middle::mir::{self, Mutability};
use rustc_middle::ty::{self, TraitRef, Ty, TyCtxt};
use rustc_span::def_id::DefId;
use rustc_span::symbol::{sym, Symbol};

rustversion::select! {
    before(2026-09-27) => {
        use rustc_hir::Attribute;
        use rustc_hir::attrs::AttributeKind;
    }
    _ => {
        use rustc_attr_ir::{Attribute, AttributeKind};
    }
}

#[derive(Debug, Eq, PartialEq)]
enum FunctionKind<'tcx> {
    /// Free function (i.e. not a method).
    Free,

    /// Non-method associated function (i.e. the first parameter is not named `self`).
    AssociatedFn { self_ty: Ty<'tcx> },

    /// Instance method taking `self` by value (i.e. `self: Self`).
    MethodTakingSelfByValue { self_ty: Ty<'tcx> },

    /// Instance method taking `self` by reference (i.e. `&self` or `&mut
    /// self`).
    ///
    /// This also covers methods from an `impl Trait for &T` block: their `Self` type *is* the
    /// reference, so a by-value `self` is still a by-reference receiver. In that case `self_ty`
    /// is the referent `T` (the ADT the C++ method is generated on), not `&T`.
    MethodTakingSelfByRef { self_ty: Ty<'tcx> },
}

impl<'tcx> FunctionKind<'tcx> {
    /// Whether the function takes `self` as a parameter.
    /// Note that this is distinct from whether `self_ty` is present.
    fn has_self_param(&self) -> bool {
        use FunctionKind::*;
        match self {
            MethodTakingSelfByValue { .. } | MethodTakingSelfByRef { .. } => true,
            Free | AssociatedFn { .. } => false,
        }
    }

    /// `Self` type (present both for static and instance methods).
    fn self_ty(&self) -> Option<Ty<'tcx>> {
        match self {
            FunctionKind::AssociatedFn { self_ty }
            | FunctionKind::MethodTakingSelfByValue { self_ty }
            | FunctionKind::MethodTakingSelfByRef { self_ty } => Some(*self_ty),
            FunctionKind::Free => None,
        }
    }
}

fn thunk_name<'tcx>(
    db: &BindingsGenerator<'tcx>,
    def_id: DefId,
    export_name: Option<Symbol>,
    needs_thunk: bool,
    generic_args: GenericArgs<'tcx>,
) -> String {
    if needs_thunk {
        make_thunk_name(db, ThunkKind::Function { def_id, export_name, substs: generic_args })
    } else {
        function_symbol_name(db, def_id, export_name, generic_args)
    }
}

/// Returns the kind of a function (free, method, etc.) or an error if the self type is unsupported.
fn function_kind<'tcx>(
    tcx: TyCtxt<'tcx>,
    def_id: DefId,
    sig: &ty::FnSig<'tcx>,
    generic_args: GenericArgs<'tcx>,
) -> Result<FunctionKind<'tcx>> {
    match tcx.def_kind(def_id) {
        DefKind::Fn => Ok(FunctionKind::Free),
        DefKind::AssocFn => {
            // The type the enclosing `impl` block is for. For `impl Trait for &T` this is `&T`.
            let impl_self_ty = self_ty_of_method(tcx, def_id, generic_args);
            // There is no C++ class for `&T`, so bind such items to the referent `T` instead.
            let self_ty = match impl_self_ty.kind() {
                ty::TyKind::Ref(_, referent_ty, _) => *referent_ty,
                _ => impl_self_ty,
            };
            if !tcx.associated_item(def_id).is_method() {
                return Ok(FunctionKind::AssociatedFn { self_ty });
            }
            let param_types = sig.inputs();
            if param_types[0] == self_ty {
                return Ok(FunctionKind::MethodTakingSelfByValue { self_ty });
            }
            match param_types[0].kind() {
                ty::TyKind::Ref(_, referent_ty, _) if *referent_ty == self_ty => {
                    Ok(FunctionKind::MethodTakingSelfByRef { self_ty })
                }
                _ => bail!("Unsupported `self` type `{}`", param_types[0]),
            }
        }
        DefKind::Ctor { .. } => Ok(FunctionKind::AssociatedFn { self_ty: sig.output() }),
        other => panic!("Unexpected HIR node kind: {other:?}"),
    }
}

fn self_ty_of_method<'tcx>(
    tcx: TyCtxt<'tcx>,
    def_id: DefId,
    generic_args: GenericArgs<'tcx>,
) -> Ty<'tcx> {
    let impl_id = tcx.impl_of_assoc(def_id);

    let impl_id = impl_id.expect("`def_id` is not a method or an associated function");

    let impl_generics = tcx.generics_of(impl_id);
    let num_impl_params = impl_generics.count();
    let impl_args = tcx.mk_args(&generic_args.as_slice()[..num_impl_params]);

    normalize_ty(tcx, tcx.param_env(impl_id), tcx.type_of(impl_id).instantiate(tcx, impl_args))
}

fn export_name_and_no_mangle_attrs_of<'tcx>(
    tcx: TyCtxt<'tcx>,
    def_id: DefId,
) -> (Option<Symbol>, bool) {
    let mut export_name: Option<Symbol> = None;
    let mut no_mangle = false;
    #[allow(deprecated)]
    for attr in tcx.get_all_attrs(def_id) {
        match attr {
            Attribute::Parsed(AttributeKind::ExportName { name, .. }) => {
                export_name = Some(*name);
            }
            Attribute::Parsed(AttributeKind::NoMangle(..)) => {
                no_mangle = true;
            }
            _ => {}
        }
    }
    (export_name, no_mangle)
}

fn get_function_cc_name(db: &BindingsGenerator, def_id: DefId) -> Result<Ident> {
    let tcx = db.tcx();
    let Some(unqualified_fn_name) = db.symbol_unqualified_name(def_id) else {
        panic!("`generate_function` called on unnamed function {}", tcx.def_path_str(def_id));
    };
    let cc_name = unqualified_fn_name.cpp_name.as_str();
    match tcx.def_kind(def_id) {
        DefKind::Ctor { .. } => format_cc_ident(&format_variant_ctor_cc_name(cc_name)),
        _ => format_cc_ident(cc_name),
    }
    .context("Error formatting function name")
}

fn format_trait_ref_for_cc<'tcx>(
    db: &BindingsGenerator<'tcx>,
    trait_ref: &TraitRef<'tcx>,
) -> Result<CcSnippet<'tcx>> {
    let trait_name = db
        .symbol_canonical_name(trait_ref.def_id)
        .and_then(|fully_qualified_name| fully_qualified_name.format_for_cc(db))?;
    let mut trait_args =
        trait_ref.args.as_slice()[1..].iter().filter_map(|arg| arg.as_type()).peekable();
    let mut prereqs = CcPrerequisites::default();
    let tokens = if trait_args.peek().is_none() {
        quote! { #trait_name }
    } else {
        let arg_tokens = trait_args
            .map(|ty_arg| {
                Ok(db.format_ty_for_cc(ty_arg, TypeLocation::Other)?.into_tokens(&mut prereqs))
            })
            .collect::<Result<Vec<_>>>()?;
        quote! { #trait_name<#(#arg_tokens),*> }
    };
    Ok(CcSnippet { prereqs, tokens })
}

fn format_trait_ref_for_rs<'tcx>(
    db: &BindingsGenerator<'tcx>,
    trait_ref: &TraitRef<'tcx>,
) -> Result<TokenStream> {
    let trait_name = db
        .symbol_canonical_name(trait_ref.def_id)
        .map(|fully_qualified_name| fully_qualified_name.format_for_rs())?;
    let mut trait_args =
        trait_ref.args.as_slice()[1..].iter().filter_map(|arg| arg.as_type()).peekable();
    if trait_args.peek().is_none() {
        Ok(quote! { #trait_name })
    } else {
        let arg_tokens = trait_args
            .map(|ty_arg| {
                let static_ty_arg = format_type::replace_all_regions_with_static(db.tcx(), ty_arg);
                db.format_ty_for_rs(static_ty_arg)
            })
            .collect::<Result<Vec<_>>>()?;
        Ok(quote! { #trait_name<#(#arg_tokens),*> })
    }
}

/// Implementation of `BindingsGenerator::generate_function`.
pub fn generate_function<'tcx>(
    db: &BindingsGenerator<'tcx>,
    def_id: DefId,
    self_generic_args: Option<GenericArgs<'tcx>>,
    method_name_override: Option<&'static str>,
    static_method_mode: StaticMethodMode,
) -> Result<ApiSnippets<'tcx>> {
    let tcx = db.tcx();

    if fn_has_unreturnable_const(tcx, def_id) {
        bail!("Function contains a const block that cannot return");
    }

    let generic_args = match self_generic_args {
        Some(args) => {
            let generics = tcx.generics_of(def_id);
            if !matches!(tcx.def_kind(def_id), DefKind::Ctor(..)) && !generics.is_own_empty() {
                bail!("Generic methods are not supported");
            }
            // Suppress inherent methods on generic types that have their own predicates (e.g.,
            // `where` clause)
            if tcx.trait_impl_of_assoc(def_id).is_none() {
                #[cfg_accessible(rustc_middle::ty::GenericPredicates)]
                let explicit_predicates = tcx.explicit_predicates_of(def_id);
                #[cfg_accessible(rustc_middle::ty::GenericClauses)]
                let explicit_predicates = tcx.explicit_clauses_of(def_id);
                if !explicit_predicates.clauses().is_empty() {
                    bail!("Inherent methods with their own predicates are not supported");
                }
            }
            args
        }
        None => db.get_generic_args(def_id)?,
    };

    let sig_mid = {
        let sig_mid = liberate_and_deanonymize_late_bound_regions(
            tcx,
            tcx.fn_sig(def_id).instantiate(tcx, generic_args),
            def_id,
        );
        if tcx.trait_impl_of_assoc(def_id).is_some() || self_generic_args.is_some() {
            query_compiler::try_normalize(
                tcx,
                ty::TypingEnv::non_body_analysis(tcx, def_id),
                sig_mid,
            )
            .map_err(|_| anyhow!("Failed to normalize fn sig for {}", tcx.def_path_str(def_id)))?
        } else {
            sig_mid
        }
    };
    check_fn_sig(&sig_mid)?;

    // For `fn f() -> impl Future<Output = T>`, `async fn f() -> T`, or
    // `fn f() -> Pin<Box<dyn Future<Output = T>>>`:
    //   * `rs_return_type` is `impl Future<Output = T>` or `Pin<Box<dyn Future<Output = T>>>`
    //   * `future_output_ty` is `Some(T)`
    //   * `is_async` is true
    let rs_return_type = sig_mid.output();
    let future_output_ty = dyn_erased_future_output_ty(tcx, rs_return_type);
    let is_async = future_output_ty.is_some();

    // Unwrap `T` for `DynErasedFuture<T>` (or keep `R` for a synchronous `fn f() -> R`), after
    // checking `DynErasedFuture`'s two requirements:
    //   * the future must be `Send`, because `DynErasedFuture` wraps
    //     `Pin<Box<dyn ErasedFuture + Send>>` so C++ coroutines can poll it across threads (see
    //     http://b/453897096 and http://b/527855222);
    //   * `T` cannot be a bridged type (e.g. `#[crubit_annotate::cpp_convertible]`), because
    //     `ErasedFuture::poll_erased` writes `T` straight into a C++ `T*` slot without running a
    //     conversion thunk (see http://b/453897096#comment10 and http://b/523234159).
    let actual_rs_return_type = if let Some(future_output_ty) = future_output_ty {
        let send_trait_id = tcx
            .get_diagnostic_item(sym::Send)
            .ok_or_else(|| anyhow!("crubit.rs-bug: Send trait not found"))?;
        if !db.does_type_implement_trait(rs_return_type, send_trait_id) {
            bail!("Crubit currently only supports async functions that return a Send future.");
        }
        if is_bridged_type(db, future_output_ty)?.is_some() {
            bail!(
                "Crubit currently does not support async functions returning bridged types that require conversion thunks, found `{future_output_ty}`."
            );
        }
        future_output_ty
    } else {
        rs_return_type
    };
    check_callable_params_not_borrowed_in_return(tcx, &sig_mid, actual_rs_return_type)?;

    let trait_ref = tcx
        .impl_of_assoc(def_id)
        .and_then(|impl_id| tcx.impl_opt_trait_ref(impl_id))
        .map(|trait_ref| {
            normalize_ty(tcx, tcx.param_env(def_id), trait_ref.instantiate(tcx, generic_args))
        });
    let function_kind = function_kind(tcx, def_id, &sig_mid, generic_args)?;
    let self_ty = function_kind.self_ty();
    // TODO(b/262904507): Don't require thunks for mangled extern "C" functions.
    let (export_name, has_no_mangle) = export_name_and_no_mangle_attrs_of(tcx, def_id);
    let has_export_name = export_name.is_some();
    let needs_thunk =
        is_thunk_required(db, &sig_mid).is_err() || (!has_no_mangle && !has_export_name);
    let thunk_name = thunk_name(db, def_id, export_name, needs_thunk, generic_args);

    let Some(unqualified_fn_name) = db.symbol_unqualified_name(def_id) else {
        panic!("`generate_function` called on unnamed function {}", tcx.def_path_str(def_id));
    };
    let unqualified_rust_fn_name = unqualified_fn_name.rs_name;
    let main_api_fn_name = match method_name_override {
        Some(name) => name.parse().unwrap(),
        None => {
            let cc_name = get_function_cc_name(db, def_id)?;
            quote! { #cc_name }
        }
    };
    let bracketed_decl_name = capture_for_kythe(db, &main_api_fn_name);

    let mut main_api_prereqs = CcPrerequisites::default();
    let main_api_ret_type = if is_async {
        format_dyn_erased_future_ty(db, actual_rs_return_type, &mut main_api_prereqs)?
    } else {
        let output_ty = sig_mid.output();
        db.format_ty_for_cc(output_ty, TypeLocation::FnReturn)
            .with_context(|| format!("Error formatting function return type `{output_ty}`"))?
            .into_tokens(&mut main_api_prereqs)
            .clone()
    };

    let has_self_param = function_kind.has_self_param();

    let params = {
        let names = fn_arg_idents(tcx, def_id);
        let cpp_types = format_param_types_for_cc_api(db, &sig_mid, has_self_param)?;
        names
            .into_iter()
            .enumerate()
            .zip(sig_mid.inputs())
            .zip(cpp_types)
            .map(|(((i, name), ty), cpp_type)| {
                // TODO(jeanpierreda): deduplicate this with thunk_param_names.
                let mut cc_name = None;
                if let Some(ident) = name.as_ref()
                    && ident.name.as_str() != "_"
                    && let Ok(name) = format_cc_ident(ident.name.as_str())
                {
                    cc_name = Some(name);
                }
                let cc_name = if let Some(cc_name) = cc_name {
                    cc_name
                } else {
                    expect_format_cc_ident(&format!("__param_{i}"))
                };
                Param { cc_name, cpp_type, ty: *ty }
            })
            .collect_vec()
    };

    let takes_self_by_copy = matches!(function_kind, FunctionKind::MethodTakingSelfByValue { .. } if is_copy(tcx, params[0].ty));
    let mut method_qualifiers = quote! {};
    if static_method_mode != StaticMethodMode::ForceStaticMethod {
        match function_kind {
            FunctionKind::Free | FunctionKind::AssociatedFn { .. } => {}
            FunctionKind::MethodTakingSelfByValue { self_ty } => {
                assert_eq!(self_ty, params[0].ty);
                method_qualifiers = if is_copy(tcx, self_ty) {
                    quote! { const }
                } else {
                    quote! { && }
                };
            }
            FunctionKind::MethodTakingSelfByRef { .. } => {
                let ty::TyKind::Ref(region, _, mutability) = *params[0].ty.kind() else {
                    panic!("Expecting TyKind::Ref for MethodKind...Self...Ref")
                };
                let tcx = db.tcx();
                // Ref-qualify if the lifetime of `&self` is a named lifetime or if the elided
                // lifetime appears in the return type.
                // See crubit.rs-special-lifetimes for more details on the motivation.
                let ref_qualifier = if !region_is_elided(tcx, region) {
                    let lifetime_annotation =
                        format_region_as_cc_lifetime(db, region, &mut main_api_prereqs);
                    quote! { & #lifetime_annotation }
                } else if has_elided_region(tcx, sig_mid.output()) {
                    let lifetime_annotation =
                        format_region_as_cc_lifetime(db, region, &mut main_api_prereqs);
                    main_api_prereqs.includes.insert(db.support_header("annotations_internal.h"));
                    quote! { & #lifetime_annotation CRUBIT_LIFETIME_BOUND }
                } else {
                    quote! {}
                };
                let mutability = match mutability {
                    Mutability::Mut => quote! {},
                    Mutability::Not => quote! { const },
                };
                method_qualifiers = quote! { #mutability #ref_qualifier }
            }
        }
    }

    let thunk_self = ThunkSelfParameter::new(
        function_kind.has_self_param(),
        takes_self_by_copy,
        static_method_mode == StaticMethodMode::ForceStaticMethod,
    );

    let struct_name = self_ty
        .and_then(|ty| match ty.kind() {
            ty::TyKind::Adt(adt, _) => Some(adt.did()),
            _ => None,
        })
        .ok_or_else(|| anyhow!("Non-ADT `impl`s should be filtered by caller"))
        .and_then(|def_id| db.symbol_canonical_name(def_id));
    let needs_definition = unqualified_rust_fn_name.as_str() != thunk_name;
    let constrain_bool_param = method_name_override.is_some()
        && params.iter().skip(if thunk_self.is_inherent_self_method() { 1 } else { 0 }).any(
            |Param { ty, .. }| match ty.kind() {
                ty::TyKind::Bool => true,
                ty::TyKind::Ref(_, inner, Mutability::Not) => inner.is_bool(),
                _ => false,
            },
        );
    if constrain_bool_param {
        main_api_prereqs.includes.insert(CcInclude::type_traits());
    }
    let main_api_params = params
        .iter()
        // Include self param for a trait method.
        .skip(if thunk_self.is_inherent_self_method() { 1 } else { 0 })
        .map(|Param { cc_name, cpp_type, ty }| {
            let annotation = if cpp_type.is_lifetime_bound {
                main_api_prereqs.includes.insert(db.support_header("annotations_internal.h"));
                quote! { CRUBIT_LIFETIME_BOUND }
            } else {
                quote! {}
            };
            let cpp_type = if constrain_bool_param && ty.is_bool() {
                &db.tokens().crubit_bool_t
            } else if constrain_bool_param
                && matches!(ty.kind(), ty::TyKind::Ref(_, inner, Mutability::Not) if inner.is_bool())
            {
                &db.tokens().crubit_bool_t_const_ref
            } else {
                (&cpp_type.snippet).into_tokens(&mut main_api_prereqs)
            };
            quote! { #cpp_type #cc_name #annotation }
        })
        .collect_vec();
    let template_prefix = if constrain_bool_param {
        bool_constraint_template_prefix()
    } else {
        quote! {}
    };
    let thunk_name_cc = format_cc_ident(&thunk_name).context("Error formatting thunk name")?;
    let impl_body = generate_thunk_call(
        db,
        thunk_name_cc.clone(),
        actual_rs_return_type,
        thunk_self,
        &params,
        is_async,
    )?
    .into_tokens(&mut main_api_prereqs);

    let main_api = {
        let doc_comment = {
            let doc_comment = generate_doc_comment(db, def_id);
            quote! { __NEWLINE__ #doc_comment }
        };

        let mut prereqs = main_api_prereqs.clone();
        prereqs.move_defs_to_fwd_decls();

        let static_ = if matches!(function_kind, FunctionKind::AssociatedFn { .. })
            || thunk_self.is_trait_method
        {
            quote! { static }
        } else {
            quote! {}
        };
        let extern_c = if !needs_definition {
            quote! { extern "C" }
        } else {
            quote! {}
        };

        let mut attributes = vec![];
        // Attribute: must_use
        if let Some(must_use_attr) = must_use_attr_of(tcx, def_id) {
            match must_use_attr.reason {
                None => attributes.push(quote! {[[nodiscard]]}),
                Some(symbol) => {
                    let message = symbol.as_str();
                    attributes.push(quote! {[[nodiscard(#message)]]});
                }
            };
        }
        // Attribute: deprecated
        if let Some(cc_deprecated_tag) = generate_deprecated_tag(tcx, def_id) {
            attributes.push(cc_deprecated_tag);
        }
        // Also check the impl block to which this function belongs (if there is one).
        // Note: parent_def_id can be Some(...) even if the function is not inside an
        // impl block.
        if let Some(cc_deprecated_tag) = tcx
            .opt_parent(def_id)
            .and_then(|parent_def_id| generate_deprecated_tag(tcx, parent_def_id))
        {
            attributes.push(cc_deprecated_tag);
        }
        // Attribute: noreturn
        if rs_return_type.is_never() {
            attributes.push(quote! {[[noreturn]]});
        }

        CcSnippet {
            prereqs,
            tokens: quote! {
                __NEWLINE__
                #doc_comment
                #template_prefix
                #extern_c #(#attributes)* #static_
                    #main_api_ret_type #bracketed_decl_name (
                        #( #main_api_params ),*
                    ) #method_qualifiers ;
                __NEWLINE__
            },
        }
    };
    let cc_details = if !needs_definition {
        CcSnippet::default()
    } else {
        let mut prereqs = main_api_prereqs;
        let mut thunk_decl = generate_thunk_decl(
            db,
            &sig_mid,
            &thunk_name_cc,
            has_self_param,
            /* is_constructor= */ false,
            /* within_template= */ false,
            is_async,
        )?
        .into_tokens(&mut prereqs);
        if static_method_mode == StaticMethodMode::ForceStaticMethod {
            let cpp_top_level_ns = format_top_level_ns_for_crate(db, db.source_crate_num())
                .iter()
                .map(|ns| db.format_cc_ident(*ns))
                .collect::<Result<Vec<_>>>()?;
            thunk_decl = quote! {
                namespace #(#cpp_top_level_ns)::* {
                  #thunk_decl
                }
            };
        }

        let decl_name = match static_method_mode {
            StaticMethodMode::ForceStaticMethod => {
                let trait_ref = trait_ref
                    .as_ref()
                    .ok_or_else(|| anyhow!("ForceStaticMethod requires a trait method"))?;
                let struct_name = struct_name
                    .clone()
                    .and_then(|fully_qualified_name| fully_qualified_name.format_for_cc(db))?;
                let trait_name_with_args =
                    format_trait_ref_for_cc(db, trait_ref)?.into_tokens(&mut prereqs);
                quote! { ( ::rs::impl <#struct_name, #trait_name_with_args> :: #bracketed_decl_name ) }
            }
            StaticMethodMode::Infer => {
                if let Some(self_ty_val) = self_ty.filter(|ty| {
                    ty.ty_adt_def().is_some_and(|adt| {
                        query_compiler::has_non_lifetime_generics(db.tcx(), adt.did())
                    })
                }) {
                    let qualifier = db
                        .format_ty_for_cc(self_ty_val, TypeLocation::Other)?
                        .into_tokens(&mut prereqs);
                    quote! { (#qualifier :: #bracketed_decl_name) }
                } else if let Ok(fully_qualified_name) = struct_name.as_ref() {
                    let name = fully_qualified_name.unqualified.cpp_name;
                    let name = format_cc_ident(name.as_str())?;
                    quote! { (#name :: #bracketed_decl_name) }
                } else {
                    quote! { #bracketed_decl_name }
                }
            }
        };
        let tokens = quote! {
            __NEWLINE__
            #thunk_decl

            __NEWLINE__
            #template_prefix
            inline #main_api_ret_type #decl_name (
                    #( #main_api_params ),* ) #method_qualifiers {
                #impl_body
            }
            __NEWLINE__
        };

        CcSnippet { prereqs, tokens }
    };

    let rs_details = if !needs_thunk {
        RsSnippet::default()
    } else {
        // Trait method
        let struct_name_tokens = if let Some(self_ty) = self_ty {
            let static_self_ty = format_type::replace_all_regions_with_static(db.tcx(), self_ty);
            Some(db.format_ty_for_rs(static_self_ty)?)
        } else {
            None
        };

        let fully_qualified_fn_name = if let Some(trait_ref) = trait_ref.as_ref() {
            let struct_name_for_trait = if let Some(tokens) = struct_name_tokens {
                tokens.clone()
            } else {
                struct_name.as_ref().map_err(Clone::clone)?.format_for_rs()
            };
            // `struct_name` names the ADT, which is what the C++ class is generated for. But for
            // an `impl Trait for &T` block the trait is implemented on the reference type, so
            // that is what the qualified call has to name. Regions are `'static` here because
            // `generate_thunk_impl` erases all regions in the thunk signature to `'static`.
            let rs_self_ty = match trait_ref.self_ty().kind() {
                ty::TyKind::Ref(_, _, Mutability::Not) => {
                    quote! { & 'static #struct_name_for_trait }
                }
                ty::TyKind::Ref(_, _, Mutability::Mut) => {
                    quote! { & 'static mut #struct_name_for_trait }
                }
                _ => struct_name_for_trait,
            };
            let fn_name = make_rs_ident(unqualified_rust_fn_name.as_str());
            let trait_name_with_args = format_trait_ref_for_rs(db, trait_ref)?;
            quote! { <#rs_self_ty as #trait_name_with_args>::#fn_name }
        } else if let Ok(struct_name) = struct_name.as_ref() {
            let fn_name = make_rs_ident(unqualified_rust_fn_name.as_str());
            if self_ty.is_some_and(|ty| {
                ty.ty_adt_def().is_some_and(|adt| {
                    query_compiler::has_non_lifetime_generics(db.tcx(), adt.did())
                })
            }) && let Some(struct_name_tokens) = struct_name_tokens.as_ref()
            {
                quote! { <#struct_name_tokens>::#fn_name }
            } else {
                let struct_name = struct_name.format_for_rs();
                quote! { #struct_name :: #fn_name }
            }
        } else if let Ok(canonical) = db.symbol_canonical_name(def_id) {
            canonical.format_for_rs()
        } else {
            panic!(
                "`generate_function` called on unreachable top-level function {}",
                tcx.def_path_str(def_id)
            )
        };
        generate_thunk_impl(
            db,
            def_id,
            &sig_mid,
            &thunk_name,
            fully_qualified_fn_name,
            /* is_constructor= */ false,
            is_async,
        )?
    };

    Ok(ApiSnippets { main_api, cc_details, rs_details })
}

fn check_callable_params_not_borrowed_in_return<'tcx>(
    tcx: TyCtxt<'tcx>,
    sig_mid: &ty::FnSig<'tcx>,
    actual_return_ty: Ty<'tcx>,
) -> Result<()> {
    use rustc_middle::ty::TypeVisitor;
    use std::collections::HashSet;

    struct RegionCollector<'tcx> {
        regions: HashSet<ty::Region<'tcx>>,
    }

    impl<'tcx> TypeVisitor<TyCtxt<'tcx>> for RegionCollector<'tcx> {
        fn visit_region(&mut self, region: ty::Region<'tcx>) {
            self.regions.insert(region);
        }
    }

    let mut return_regions = RegionCollector { regions: HashSet::new() };
    return_regions.visit_ty(sig_mid.output());
    return_regions.visit_ty(actual_return_ty);

    if return_regions.regions.is_empty() {
        return Ok(());
    }

    for (i, &param_ty) in sig_mid.inputs().iter().enumerate() {
        if let ty::TyKind::Ref(region, _, _) = *param_ty.kind()
            && return_regions.regions.contains(&region)
            && let Ok(Some(info)) = format_type::get_callable_info(tcx, param_ty)
            && !info.kind.is_owning()
        {
            bail!(
                "Function parameter #{i} is a borrowed callable (`{param_ty}`), \
                whose lifetime is captured by the return type `{actual_return_ty}`. \
                This is not supported because callable trampoline closures are \
                temporary and cannot outlive the function call."
            );
        }
    }

    Ok(())
}

fn def_id_from_const_alias<'tcx>(_: TyCtxt<'tcx>, con: ty::Const<'tcx>) -> Option<DefId> {
    let ty::ConstKind::Alias(_, alias_const) = con.kind() else {
        return None;
    };
    rustversion::select! {
        before(2026-09-19) => alias_const.kind.opt_def_id(),
        _ => Some(match alias_const.kind {
            ty::AliasConstKind::Projection { def_id } => def_id,
            ty::AliasConstKind::InherentSelf { def_id } => def_id,
            ty::AliasConstKind::InherentImpl { def_id } => def_id,
            ty::AliasConstKind::Free { def_id } => def_id,
            ty::AliasConstKind::Anon { def_id } => def_id,
        }),
    }
}

fn fn_has_unreturnable_const<'tcx>(tcx: TyCtxt<'tcx>, def_id: DefId) -> bool {
    if !tcx.is_mir_available(def_id) {
        return false;
    }
    let body = tcx.optimized_mir(def_id);

    let Some(req_consts) = &body.required_consts else {
        return false;
    };
    rustversion::select! {
        before(2026-07-04) => {
            use ty::AnonConstKind::NonTypeSystem as NonTypeSystemInline;
        }
        _ => {
            use ty::AnonConstKind::NonTypeSystemInline;
        }
    }
    req_consts
        .iter()
        .filter_map(|req_const| match req_const.const_ {
            mir::Const::Unevaluated(uneval, _) => Some(uneval.def),
            mir::Const::Ty(_, ct) => def_id_from_const_alias(tcx, ct),
            _ => None,
        })
        .filter(|const_def_id| {
            matches!(tcx.def_kind(*const_def_id), DefKind::AnonConst)
                && tcx.anon_const_kind(*const_def_id) == NonTypeSystemInline
                && !tcx.is_trivial_const(*const_def_id)
        })
        .any(|const_def_id| {
            let const_mir = tcx.mir_for_ctfe(const_def_id);
            !const_mir.basic_blocks.iter().any(|bb| {
                let terminator = rustversion::select! {
                    before(2026-11-27) => bb.terminator(),
                    _ => &bb.terminator,
                };
                matches!(terminator.kind, mir::TerminatorKind::Return)
            })
        })
}
