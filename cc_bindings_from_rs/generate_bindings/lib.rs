// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
#![feature(cfg_accessible)]
#![feature(rustc_private)]
#![feature(stmt_expr_attributes)]

extern crate rustc_hir;
extern crate rustc_middle;
extern crate rustc_span;

use arc_anyhow::{Context, Result};
use code_gen_utils::{
    format_cc_includes, make_rs_ident, make_rs_lifetime_ident, CcInclude, CommonTokens,
    NamespaceQualifier,
};
use database::code_snippet::{
    AdtTemplateSpecialization, ApiSnippets, CcPrerequisites, CcSnippet, CcSnippets, ExternCDecl,
    RsSnippet, TemplateSpecialization,
};
use database::{
    cpp_ns_qualifier_for_mod_path, rename_clang_builtin_macros, ty_kind, CoreBindingsCommon,
    CrateOwnershipRank, CratePublicPaths, ExportedPath, FullyQualifiedName, MergedPublicPaths,
    StaticMethodMode, TypeLocation, UnqualifiedName,
};
pub use database::{
    BindingsGenerator, CopyCodegenStyle, CppTypeSpecialization, IncludeGuard, MoveCodegenStyle,
};
use error_report::{anyhow, bail, Category, ErrorReporting, ItemName, ReportFatalError};
use format_type::{
    crubit_abi_type_from_ty, format_cc_ident, format_cc_ident_symbol,
    format_top_level_ns_for_crate, format_with_cc_body,
};
pub use generate_comment::generate_source_location;
use generate_comment::{capture_for_kythe, generate_deprecated_tag, generate_doc_comment};
use generate_ctor::{
    copy_ctor_and_assignment_operator_codegen_style, has_default_ctor, is_bitwise_relocatable,
    is_cpp_move_constructible, move_ctor_and_assignment_operator_codegen_style,
};
use generate_function::generate_function;
use generate_struct_and_union::{
    cpp_enum_cpp_underlying_type, create_type_alias_with_rs_type, does_impl_apply_memoized,
    does_trait_impl_apply_by_first_arg_memoized, from_trait_impls_by_argument, generate_adt,
    generate_adt_core, generate_const, generate_generic_adt_declaration,
    generate_generic_adt_fwd_decl, get_generic_adt_header, into_trait_impls_by_destination,
    is_cpp_constexpr_move_constructible, lifetime_params_for_def, GenericAdtHeader,
};
use generate_template_specialization::append_trait_impls;
use generate_unsupported::generate_unsupported_def;
pub use generate_unsupported::{
    generate_unsupported_def_with_args, item_name_for_error_report, report_must_bind_error,
};
use itertools::Itertools;
use proc_macro2::{TokenStream, TokenTree};
use query_compiler::{
    is_in_ignore_symbols_from_files, stable_def_id_cmp, try_normalize_ty, SortedByDef,
};
pub use query_compiler::{normalize_ty, should_receive_bindings};
use quote::{format_ident, quote};
use rustc_hir::def::{DefKind, Res};
#[cfg_accessible(rustc_middle::metadata)] // Before nightly-2026-09-06
use rustc_middle::metadata::{ModChild, Reexport};
#[cfg_accessible(rustc_middle::middle::resolve)] // Since nightly-2026-09-06
use rustc_middle::middle::resolve::{ModChild, Reexport};
use rustc_middle::ty::{self, GenericParamDefKind, Ty, TyCtxt};
use rustc_span::def_id::{CrateNum, DefId, LOCAL_CRATE};
use rustc_span::symbol::{sym, Symbol};
use std::borrow::Cow;
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::rc::Rc;

fn check_unbindable_type(db: &BindingsGenerator, def_id: DefId) {
    let tcx = db.tcx();
    let def_kind = tcx.def_kind(def_id);
    if !matches!(def_kind, DefKind::Struct | DefKind::Enum | DefKind::Union) {
        return;
    }
    if is_in_ignore_symbols_from_files(db, def_id) {
        let attrs = crubit_attr::get_attrs(tcx, def_id).unwrap_or_default();
        if !attrs.allow_unbindable_type {
            let def_span = tcx.def_span(def_id);
            let type_name = tcx.def_path_str(def_id);
            let mut diag = tcx.dcx().struct_span_warn(
                def_span,
                format!("type `{type_name}` defined in the `srcs` of a `rust_api_from_cpp` target will not receive C++ bindings"),
            );
            diag.note(
                "types defined in the `srcs` files of `rust_api_from_cpp` targets won't receive C++ bindings; \
                consider defining types inside a separate target and adding it as a dep of the `rust_api_from_cpp` target. \
                See crubit.rs/cpp/best_practices#types-in-srcs-do-not-receive-cpp-bindings",
            );
            diag.emit();
        }
    }
}

fn warn_unbindable_types(db: &BindingsGenerator) {
    if db.ignore_symbols_from_files().is_empty() {
        return;
    }
    let tcx = db.tcx();
    let mut checked_def_ids = HashSet::new();

    // Check all public definitions across all reachable crates.
    for def_id in db.all_public_paths_by_def_id().def_ids() {
        checked_def_ids.insert(def_id);
        check_unbindable_type(db, def_id);
    }

    // Traverse all items in the source crate (including private ones) starting from the crate root.
    let root_def_id = db.source_crate_num().as_def_id();
    let mut modules_to_visit = vec![root_def_id];
    let mut visited_modules = HashSet::new();
    visited_modules.insert(root_def_id);

    while let Some(mod_def_id) = modules_to_visit.pop() {
        for child in module_children(tcx, mod_def_id) {
            if let Some(child_def_id) =
                child.res.opt_def_id().filter(|id| id.krate == db.source_crate_num())
            {
                if checked_def_ids.insert(child_def_id) {
                    check_unbindable_type(db, child_def_id);
                }
                if child.res.mod_def_id().is_some() && visited_modules.insert(child_def_id) {
                    modules_to_visit.push(child_def_id);
                }
            }
        }
    }
}

/// Source code for generated bindings, as tokens.
pub struct BindingsTokens {
    /// C++ source code.
    pub cc_api: TokenStream,
    /// Rust source code.
    pub cc_api_impl: TokenStream,
}

fn add_include_guard(db: &BindingsGenerator<'_>, cc_api: TokenStream) -> Result<TokenStream> {
    let metadata_block = if db.kythe_annotations() {
        quote! {
            __HASH_TOKEN__ ifdef KYTHE_IS_RUNNING __NEWLINE__
            __HASH_TOKEN__ pragma kythe_inline_metadata "This file contains Kythe metadata."
            __NEWLINE__
            __HASH_TOKEN__ endif __NEWLINE__
        }
    } else {
        TokenStream::new()
    };
    match db.h_out_include_guard() {
        IncludeGuard::PragmaOnce => Ok(quote! {
            __HASH_TOKEN__ pragma once __NEWLINE__
            __NEWLINE__
            #metadata_block

            #cc_api
        }),
        IncludeGuard::Guard(include_guard_str) => {
            let include_guard = format_cc_ident(include_guard_str.as_str())?;
            Ok(quote! {
                __HASH_TOKEN__ ifndef #include_guard __NEWLINE__
                __HASH_TOKEN__ define #include_guard __NEWLINE__
                __NEWLINE__
                #metadata_block

                #cc_api

                __HASH_TOKEN__ endif __COMMENT__ #include_guard_str __NEWLINE__
            })
        }
    }
}

fn source_crate_num(db: &BindingsGenerator<'_>) -> CrateNum {
    // This is a temporary workaround while migrating to the rmeta interface. Our old implementation
    // breaks with some rmeta files, notably proto files, due to crate renaming behavior. But our
    // new implementation relies on assuming our source is the placeholder file provided by
    // compilation.
    if db.enable_rmeta_interface() {
        let tcx = db.tcx();
        // We know statically this will be the fake input
        // ```
        // extern crate <source-crate-name>;
        // fn main() {}
        // ```
        // And we use that fact here to look up the def id of `extern crate <source-crate-name>`.
        let mod_children = tcx.module_children_local(LOCAL_CRATE.as_def_id().expect_local());
        mod_children
            .iter()
            .find_map(|mod_child| {
                if db.source_crate_name().is_some_and(|name| name == mod_child.ident.as_str()) {
                    mod_child.reexport_chain.first().and_then(|reexport| match reexport {
                        Reexport::ExternCrate(def_id) => def_id.as_local(),
                        _ => None,
                    })
                } else {
                    None
                }
            })
            .and_then(|def_id| tcx.resolutions(()).extern_crate_map.get(&def_id))
            .cloned()
            .unwrap_or(LOCAL_CRATE)
    } else {
        let Some(source_crate_name) = db.source_crate_name() else {
            return LOCAL_CRATE;
        };
        let source_crate_name = Symbol::intern(source_crate_name);
        let tcx = db.tcx();
        let used_crates = tcx.used_crates(());
        let Some(crate_num) = used_crates
            .iter()
            .copied()
            .find(|&crate_num| db.imported_crate_name(crate_num) == source_crate_name)
        else {
            db.fatal_errors()
                .report(&format!("Failed to resolve source crate name: `{source_crate_name}`"));
            return LOCAL_CRATE;
        };
        crate_num
    }
}

/// Implementation of `BindingsGenerator::imported_crate_name`.
fn imported_crate_name(db: &BindingsGenerator<'_>, krate: CrateNum) -> Symbol {
    let tcx = db.tcx();
    if krate != LOCAL_CRATE {
        let extern_crate_names = db.extern_crate_names();
        for path in tcx.crate_extern_paths(krate) {
            // `crate_extern_paths` returned `&Vec<PathBuf>` in Rust <1.100 and returns `&[&Path]`
            // starting in Rust 1.100.
            let path: &Path = path;
            if let Some(name) = extern_crate_names.get(path) {
                return Symbol::intern(name);
            }
        }
    }
    tcx.crate_name(krate)
}

fn specializations<'tcx>(db: &crate::BindingsGenerator<'tcx>) -> Vec<CppTypeSpecialization<'tcx>> {
    let tcx = db.tcx();
    // Visit candidate aliases in a stable order: `format_type` uses the first specialization that
    // matches a type, and `HashMap` iteration order changes from run to run. Sort by the alias
    // itself, not by the type it's an alias of, so that the order of aliases of the same type, and
    // of the errors reported below, is stable too.
    let public_paths = db.all_public_paths_by_def_id();
    let mut alias_def_ids: Vec<DefId> = public_paths
        .def_ids()
        .flat_map(|adt_or_alias_def_id| {
            std::iter::once(adt_or_alias_def_id).chain(
                public_paths
                    .canonical(adt_or_alias_def_id)
                    .into_iter()
                    .chain(public_paths.aliases(adt_or_alias_def_id))
                    .filter_map(|path| path.type_alias_def_id),
            )
        })
        .filter(|def_id| tcx.def_kind(*def_id) == DefKind::TyAlias)
        .collect();
    alias_def_ids.sort_by(|lhs, rhs| stable_def_id_cmp(tcx, *lhs, *rhs));
    alias_def_ids.dedup();

    alias_def_ids
        .into_iter()
        .filter_map(|def_id| {
            let attrs = crubit_attr::get_attrs(tcx, def_id)
                .map_err(|err| {
                    db.fatal_errors().report(&format!(
                        "Failed to parse Crubit attributes for `{}`: {err}",
                        tcx.def_path_str(def_id)
                    ));
                })
                .ok()?;
            if !attrs.specializes_cpp_type {
                return None;
            }
            let Some(cpp_type) = attrs.cpp_type else {
                let alias_name = tcx.def_path_str(def_id);
                db.fatal_errors().report(&format!(
                    "Type alias `{alias_name}` marked with `specializes_cpp_type` must have \
                        `cpp_type` attribute"
                ));
                return None;
            };
            let ty = crate::normalize_ty(
                tcx,
                tcx.param_env(def_id),
                tcx.type_of(def_id).instantiate_identity(),
            );
            let ty = tcx.erase_and_anonymize_regions(ty);
            Some(CppTypeSpecialization {
                def_id,
                ty,
                cpp_type: Rc::from(cpp_type.as_str()),
                include_paths: attrs.include_paths.iter().map(|s| Rc::from(s.as_str())).collect(),
            })
        })
        .collect()
}

pub fn new_database<'db>(
    tcx: TyCtxt<'db>,
    source_crate_name: Option<Rc<str>>,
    crubit_support_path_format: dyn_format::Format<1>,
    crubit_debug_path_format: Option<dyn_format::Format<2>>,
    default_features: flagset::FlagSet<crubit_feature::CrubitFeature>,
    kythe_annotations: bool,
    portable_abi_compatible: bool,
    enable_rmeta_interface: bool,
    crate_name_to_include_paths: HashMap<Rc<str>, Vec<CcInclude>>,
    crate_name_to_features: HashMap<Rc<str>, flagset::FlagSet<crubit_feature::CrubitFeature>>,
    crate_name_to_namespace: HashMap<Rc<str>, Rc<str>>,
    crate_renames: HashMap<Rc<str>, Rc<str>>,
    errors: Rc<dyn ErrorReporting>,
    fatal_errors: Rc<dyn ReportFatalError>,
    is_golden_test: bool,
    h_out_include_guard: IncludeGuard,
    ignore_symbols_from_files: HashSet<PathBuf>,
    extern_crate_names: HashMap<PathBuf, Rc<str>>,
) -> BindingsGenerator<'db> {
    new_database_impl(
        tcx,
        source_crate_name,
        crubit_support_path_format,
        crubit_debug_path_format,
        default_features,
        kythe_annotations,
        portable_abi_compatible,
        enable_rmeta_interface,
        crate_name_to_include_paths,
        crate_name_to_features,
        crate_name_to_namespace,
        crate_renames,
        errors,
        fatal_errors,
        is_golden_test,
        h_out_include_guard,
        ignore_symbols_from_files,
        extern_crate_names,
        /* rejected_template_specializations= */ HashMap::new(),
    )
}

/// Returns a new database with the same inputs as `db`, except for the given ones.
///
/// The new database doesn't share any memoized query results with `db`.
fn new_database_rejecting_template_specializations<'db>(
    db: &BindingsGenerator<'db>,
    rejected_template_specializations: HashMap<Ty<'db>, arc_anyhow::Error>,
    errors: Rc<dyn ErrorReporting>,
    fatal_errors: Rc<dyn ReportFatalError>,
) -> BindingsGenerator<'db> {
    new_database_impl(
        db.tcx(),
        db.source_crate_name().map(Rc::from),
        db.crubit_support_path_format().clone(),
        db.crubit_debug_path_format().cloned(),
        db.default_features(),
        db.kythe_annotations(),
        db.portable_abi_compatible(),
        db.enable_rmeta_interface(),
        db.crate_name_to_include_paths().clone(),
        db.crate_name_to_features().clone(),
        db.crate_name_to_namespace().clone(),
        db.crate_renames().clone(),
        errors,
        fatal_errors,
        db.is_golden_test(),
        db.h_out_include_guard().clone(),
        db.ignore_symbols_from_files().clone(),
        db.extern_crate_names().clone(),
        rejected_template_specializations,
    )
}

#[allow(clippy::too_many_arguments)]
fn new_database_impl<'db>(
    tcx: TyCtxt<'db>,
    source_crate_name: Option<Rc<str>>,
    crubit_support_path_format: dyn_format::Format<1>,
    crubit_debug_path_format: Option<dyn_format::Format<2>>,
    default_features: flagset::FlagSet<crubit_feature::CrubitFeature>,
    kythe_annotations: bool,
    portable_abi_compatible: bool,
    enable_rmeta_interface: bool,
    crate_name_to_include_paths: HashMap<Rc<str>, Vec<CcInclude>>,
    crate_name_to_features: HashMap<Rc<str>, flagset::FlagSet<crubit_feature::CrubitFeature>>,
    crate_name_to_namespace: HashMap<Rc<str>, Rc<str>>,
    crate_renames: HashMap<Rc<str>, Rc<str>>,
    errors: Rc<dyn ErrorReporting>,
    fatal_errors: Rc<dyn ReportFatalError>,
    is_golden_test: bool,
    h_out_include_guard: IncludeGuard,
    ignore_symbols_from_files: HashSet<PathBuf>,
    extern_crate_names: HashMap<PathBuf, Rc<str>>,
    rejected_template_specializations: HashMap<Ty<'db>, arc_anyhow::Error>,
) -> BindingsGenerator<'db> {
    BindingsGenerator::new(
        tcx,
        source_crate_name,
        crubit_support_path_format,
        crubit_debug_path_format,
        default_features,
        kythe_annotations,
        portable_abi_compatible,
        enable_rmeta_interface,
        crate_name_to_include_paths,
        crate_name_to_features,
        crate_name_to_namespace,
        crate_renames,
        errors,
        fatal_errors,
        is_golden_test,
        h_out_include_guard,
        ignore_symbols_from_files,
        rejected_template_specializations,
        CommonTokens::new(),
        extern_crate_names,
        imported_crate_name,
        specializations,
        generate_struct_and_union::ref_trait_impls_by_referent,
        source_crate_num,
        supported_traits,
        symbol_unqualified_name,
        symbol_canonical_name,
        public_paths_by_def_id,
        all_public_paths_by_def_id,
        cc_alias_names,
        renamed_mod_segments,
        def_id_by_symbol,
        format_cc_ident_symbol,
        format_top_level_ns_for_crate,
        format_type::format_cc_type,
        format_type::format_ty_for_rs,
        format_type::supports_nullable_trait_id,
        format_type::delete_trait_id,
        format_type::proto_message_trait_id,
        format_type::is_proto_message,
        has_default_ctor,
        copy_ctor_and_assignment_operator_codegen_style,
        move_ctor_and_assignment_operator_codegen_style,
        is_cpp_move_constructible,
        is_cpp_constexpr_move_constructible,
        is_bitwise_relocatable,
        generate_item,
        generate_function,
        generate_adt_core,
        crubit_abi_type_from_ty,
        from_trait_impls_by_argument,
        into_trait_impls_by_destination,
        get_generic_args::get_generic_args,
        query_compiler::classify_ty,
        generate_template_specialization::template_specialization,
        query_compiler::does_type_implement_trait,
        does_impl_apply_memoized,
        does_trait_impl_apply_by_first_arg_memoized,
        format_type::can_be_made_layout_compatible,
    )
}

pub fn generate_bindings<'tcx>(db: &BindingsGenerator<'tcx>) -> Result<BindingsTokens> {
    warn_unbindable_types(db);
    let tcx = db.tcx();

    let top_comment = {
        let source_crate_num = db.source_crate_num();
        let crate_name = tcx.crate_name(source_crate_num);
        let mut txt = format!(
            "Automatically @generated C++ bindings for the following Rust crate:\n\
             {crate_name}"
        );
        if !db.is_golden_test() {
            use std::fmt::Write as _;

            txt.push_str("\nFeatures: ");
            let mut crubit_features: Vec<&str> = db
                .crate_features(source_crate_num)
                .into_iter()
                .map(|feature| feature.short_name())
                .collect();
            crubit_features.sort();
            if let [first, rest @ ..] = crubit_features.as_slice() {
                txt.push_str(first);
                for feature in rest {
                    write!(&mut txt, ", {feature}").unwrap();
                }
            } else {
                txt.push_str("<none>");
            }
        }
        quote! { __COMMENT__ #txt __NEWLINE__ }
    };

    let BindingsTokens { cc_api, cc_api_impl } =
        generate_crate_without_colliding_specializations(db).unwrap_or_else(|err| {
            let txt = format!("Failed to generate bindings for the crate: {err}");
            let src = quote! { __COMMENT__ #txt };
            BindingsTokens { cc_api: src.clone(), cc_api_impl: src }
        });
    let cc_api = quote! {
        __HASH_TOKEN__ pragma clang diagnostic push __NEWLINE__
        __HASH_TOKEN__ pragma clang diagnostic ignored "-Wreturn-type-c-linkage" __NEWLINE__
        __HASH_TOKEN__ pragma clang diagnostic ignored "-Wunused-private-field" __NEWLINE__
        __HASH_TOKEN__ pragma clang diagnostic ignored "-Wdeprecated-declarations" __NEWLINE__
        __HASH_TOKEN__ pragma clang diagnostic ignored "-Wignored-attributes" __NEWLINE__
        __HASH_TOKEN__ pragma clang diagnostic ignored "-Wshadow" __NEWLINE__

        #cc_api

        __HASH_TOKEN__ pragma clang diagnostic pop __NEWLINE__
    };
    let cc_api = add_include_guard(db, cc_api)?;
    let cc_api = quote! {
        #top_comment

        #cc_api
    };

    let mut extern_crate_decls: Vec<TokenStream> = vec![];
    let (mut core_renamed, mut alloc_renamed) = (false, false);
    for (name, renamed) in db.crate_renames().iter().sorted() {
        if name.as_ref() == "core" {
            core_renamed = true;
        }
        if name.as_ref() == "alloc" {
            alloc_renamed = true;
        }
        let name = make_rs_ident(name);
        let renamed = make_rs_ident(renamed);

        extern_crate_decls.push(quote! {
            extern crate #name as #renamed;
        });
    }

    let tcx = db.tcx();
    let source_crate_num = db.source_crate_num();

    let has_std = tcx.crate_name(source_crate_num).as_str() == "std"
        || tcx.used_crates(()).iter().any(|&cnum| tcx.crate_name(cnum).as_str() == "std");
    let is_no_std = !has_std;
    let has_alloc = tcx.crate_name(source_crate_num).as_str() == "alloc"
        || tcx.used_crates(()).iter().any(|&cnum| tcx.crate_name(cnum).as_str() == "alloc");

    if !core_renamed {
        extern_crate_decls.push(quote! {
            extern crate core;
        });
    }
    if has_alloc && !alloc_renamed {
        extern_crate_decls.push(quote! {
            extern crate alloc;
        });
    }

    let no_std_attr = if is_no_std {
        quote! { #![no_std] __NEWLINE__ }
    } else {
        quote! {}
    };

    let cc_api_impl = quote! {
        #top_comment

        #no_std_attr

        #![allow(unused_unsafe, deprecated, non_snake_case, unreachable_code)] __NEWLINE__

        // `rust_builtin_type_abi_assumptions.md` documents why the generated
        // bindings need to relax the `improper_ctypes_definitions` warning
        // for `char` (and possibly for other built-in types in the future).
        #![allow(improper_ctypes_definitions)] __NEWLINE__
        #![deny(warnings)]  __NEWLINE__

        __NEWLINE__

        #(#extern_crate_decls)*

        // A short name for the types that thunk signatures are spelled with. Everything else in
        // this file is named by absolute path, so the alias cannot collide with user items.
        #[allow(unused_imports)]
        use ::crubit_support::internal as __crubit; __NEWLINE__

        __NEWLINE__

        #cc_api_impl
    };

    Ok(BindingsTokens { cc_api, cc_api_impl })
}

/// Implementation of `BindingsGenerator::public_paths_by_def_id`.
fn public_paths_by_def_id(db: &BindingsGenerator<'_>, crate_num: CrateNum) -> CratePublicPaths {
    /// This is retooled logic from rustc's `visible_parent_map` function. Except where that
    /// only selects the shortest visible path, we track all paths and defer selecting the
    /// correct one to callers.
    use rustc_span::kw;
    use std::collections::vec_deque::VecDeque;

    let tcx = db.tcx();
    let crate_name = tcx.crate_name(crate_num);
    let mut visible_parent_map = CratePublicPaths::default();

    let bfs_queue = &mut VecDeque::new();
    let mut module_seen_set = HashSet::new();

    struct ModLikeDef {
        path_so_far: Vec<Symbol>,
        is_doc_hidden: bool,
        def_id: DefId,
    }

    bfs_queue.push_back(ModLikeDef {
        path_so_far: vec![],
        is_doc_hidden: false,
        def_id: crate_num.as_def_id(),
    });

    let mut add_child = |bfs_queue: &mut VecDeque<_>,
                         child: &ModChild,
                         parent: &[Symbol],
                         module_def_id: DefId,
                         is_doc_hidden: bool| {
        // Underscores do not create paths that are valid to spell, so we can exclude them from our
        // traversal.
        if !child.vis.is_public() || child.ident.name == kw::Underscore {
            return;
        }

        let Res::Def(def_kind, mut def_id) = child.res else {
            return;
        };

        // Don't include definitions that are within an `extern` block. These are foreign symbols
        // getting linked into rust, so we do not want to emit bindings for them. Expectation is
        // downstream consumers can link in the C symbols themselves.
        use rustc_hir::definitions::DefPathData;
        if tcx.def_path(def_id).data.iter().any(|segment| segment.data == DefPathData::ForeignMod) {
            return;
        }

        if matches!(def_kind, DefKind::Ctor(_, _)) {
            // We don't need to track paths for constructors. They will get handled by their
            // enclosing parent type.
            return;
        }
        if let Some(stability) = tcx.lookup_stability(def_id)
            && (stability.is_unstable()
                // SIMD primitives often have name collisions with SIMD primitives in C++. The C++
                // primitives are macros, so namespacing does not prevent collision. We expect people
                // will not need bindings to these primitives, so we exclude them to prevent the
                // collision.
                || ["simd_arch", "simd_x86"].contains(&stability.feature.as_str()))
        {
            return;
        }

        // Map type aliases to their underlying type.
        let mut type_alias_def_id = None;
        if def_kind == DefKind::TyAlias {
            let normalize_result = try_normalize_ty(
                tcx,
                tcx.param_env(def_id),
                tcx.type_of(def_id).instantiate_identity(),
            );
            // If we can't normalize the underlying type of our alias, skip it.
            let Ok(underlying_type) = normalize_result else { return };
            if let crate::ty::TyKind::Adt(def, args) = ty_kind(underlying_type) {
                let alias_generics = tcx.generics_of(def_id);
                // Check if generics match.
                let generics_match = args.len() == alias_generics.own_params.len()
                    && args.iter().zip(alias_generics.own_params.iter()).all(|(arg, param)| {
                        // We want to explicitly check not only that our kind matches up but also
                        // that our underlying type is using the same parameter types in the same
                        // order. This prevents things like `type AtomicPtr<T> = Atomic<*mut T>`
                        // from being considered a public path for Atomic despite being semantically
                        // distinct.
                        match (arg.kind(), &param.kind) {
                            (ty::GenericArgKind::Type(ty), ty::GenericParamDefKind::Type { .. }) => {
                                matches!(ty_kind(ty), ty::TyKind::Param(param_ty) if param_ty.index == param.index)
                            }
                            (ty::GenericArgKind::Const(ct), ty::GenericParamDefKind::Const { .. }) => {
                                matches!(ct.kind(), ty::ConstKind::Param(param_ct) if param_ct.index == param.index)
                            }
                            (ty::GenericArgKind::Lifetime(r), ty::GenericParamDefKind::Lifetime) => {
                                matches!(r.kind(), ty::RegionKind::ReEarlyParam(early_r) if early_r.index == param.index)
                            }
                            _ => false,
                        }
                    });
                // If our generics do not match for our type alias, do not consider them a public
                // path for their underlying type.
                if generics_match {
                    type_alias_def_id = Some(def_id);
                    def_id = def.did();
                }
            }
        }

        // Don't include paths for definitions inside of `std::os`.
        // These collide with definitions in the C++ standard library that provide OS functionality.
        if crate_name.as_str() == "std"
            && tcx
                .def_path(def_id)
                .data
                .first()
                .is_some_and(|seg| seg.as_sym(/* verbose= */ false).as_str() == "os")
        {
            return;
        }

        visible_parent_map.insert(ExportedPath {
            def_id,
            path: parent.to_vec(),
            name: child.ident.name,
            type_alias_def_id,
            module_def_id,
            is_doc_hidden,
            is_reexport: !child.reexport_chain.is_empty(),
            krate: crate_num,
        });
        // TODO: b/459865403 - Support bindings for `pub extern crate core`.
        let is_extern_crate_core = |child: &ModChild| {
            child
                .reexport_chain
                .first()
                .is_some_and(|reexport| matches!(reexport, Reexport::ExternCrate(_)))
                && tcx.opt_item_name(def_id).is_some_and(|name| name.as_str() == "core")
        };
        if child.res.mod_def_id().is_some()
            && module_seen_set.insert(def_id)
            && !is_extern_crate_core(child)
        {
            let mut path_so_far = parent.to_vec();
            path_so_far.push(child.ident.name);
            bfs_queue.push_back(ModLikeDef { path_so_far, is_doc_hidden, def_id });
        }
    };

    while let Some(mod_like) = bfs_queue.pop_front() {
        let module_children = module_children(tcx, mod_like.def_id);
        let is_doc_hidden = mod_like.is_doc_hidden || tcx.is_doc_hidden(mod_like.def_id);
        for child in module_children.iter() {
            add_child(bfs_queue, child, &mod_like.path_so_far, mod_like.def_id, is_doc_hidden);
        }
    }

    visible_parent_map
}

fn all_public_paths_by_def_id(db: &BindingsGenerator<'_>) -> MergedPublicPaths {
    let tcx = db.tcx();
    let mut out = MergedPublicPaths::default();

    // TODO(b/458768435): LOCAL_CRATE is not included in list of `used_crates`, so while we still
    // have `--enable-rmeta-interface` (and some users that are not on the rmeta interface) we
    // need to manually add it to the list of considered crates.
    for krate in std::iter::once(LOCAL_CRATE).chain(tcx.used_crates(()).iter().cloned()) {
        // Check if our krate can be imported (and so should provide public paths for DefIds).
        let has_crate_header = krate == db.source_crate_num()
            || db.get_by_crate(db.crate_name_to_include_paths(), krate).is_some();
        let is_direct_extern = krate != LOCAL_CRATE
            && tcx
                .extern_crate(krate)
                .is_some_and(|ext| ext.dependency_of == db.source_crate_num());
        if !has_crate_header && !is_direct_extern {
            continue;
        }
        out.extend(tcx, db.public_paths_by_def_id(krate), |def_id| {
            has_crate_header
                || crubit_attr::get_attrs(tcx, def_id)
                    .is_ok_and(|attrs| attrs.cpp_type.is_some() || attrs.specializes_cpp_type)
        });
    }
    out
}

/// Implementation of `BindingsGenerator::renamed_mod_segments`.
///
/// In Rust, a module (`mod foo`, type namespace) and a value item (`fn foo` or `const foo`, value
/// namespace) can coexist in the same parent module, whereas in C++ emitting both `namespace foo`
/// and `void foo()` in the same enclosing namespace is an invalid redefinition (b/486962971). When
/// a module's C++ namespace name collides with a sibling declaration that `cc_alias_names` does not
/// rename (or another colliding sibling module) in the same scope, this renames the module's C++
/// namespace (`foo_`, `foo_1`, ...) while keeping `rs_mod_path` unchanged for Rust thunks and
/// `CRUBIT_INTERNAL_RUST_TYPE`.
fn renamed_mod_segments(
    db: &BindingsGenerator<'_>,
    krate: CrateNum,
) -> HashMap<Vec<Symbol>, Rc<str>> {
    let tcx = db.tcx();
    let krate_paths = db.public_paths_by_def_id(krate);
    let mut mods_by_parent: HashMap<Vec<Symbol>, BTreeMap<&str, Symbol>> = HashMap::new();
    for def_id in krate_paths.def_ids() {
        let is_mod = tcx.def_kind(def_id) == DefKind::Mod;
        for ep in krate_paths.canonical(def_id).into_iter().chain(krate_paths.aliases(def_id)) {
            if is_mod {
                mods_by_parent
                    .entry(ep.path.clone())
                    .or_default()
                    .insert(ep.name.as_str(), ep.name);
            }
            for i in 0..ep.path.len() {
                mods_by_parent
                    .entry(ep.path[..i].to_vec())
                    .or_default()
                    .insert(ep.path[i].as_str(), ep.path[i]);
            }
        }
    }
    if mods_by_parent.is_empty() {
        return HashMap::new();
    }

    let all_public_paths = db.all_public_paths_by_def_id();
    let mut item_cpp_names_by_parent: HashMap<&[Symbol], HashSet<Symbol>> = HashMap::new();
    for def_id in krate_paths.def_ids() {
        let def_kind = tcx.def_kind(def_id);
        // Only declarations that cannot be renamed as `using` aliases by `cc_alias_names` reserve
        // a C++ identifier here; `TyAlias` and non-canonical type/trait re-exports become C++
        // `using` aliases and yield to sibling modules instead.
        #[allow(clippy::unneeded_struct_pattern)]
        if !matches!(
            def_kind,
            DefKind::Struct
                | DefKind::Enum
                | DefKind::Union
                | DefKind::Fn
                | DefKind::Const { .. }
                | DefKind::Trait
        ) {
            continue;
        }
        if should_receive_bindings(db, def_id).is_err() {
            continue;
        }
        let def_attrs = crubit_attr::get_attrs(tcx, def_id).unwrap_or_default();
        if def_attrs.specializes_cpp_type {
            continue;
        }
        let global_canonical = all_public_paths.canonical(def_id);
        for ep in krate_paths.canonical(def_id).into_iter().chain(krate_paths.aliases(def_id)) {
            if !mods_by_parent.contains_key(ep.path.as_slice()) {
                continue;
            }
            if let Some(alias_def_id) = ep.type_alias_def_id
                && should_receive_bindings(db, alias_def_id).is_err()
            {
                continue;
            }
            let alias_attrs = ep
                .type_alias_def_id
                .map(|alias_def_id| crubit_attr::get_attrs(tcx, alias_def_id).unwrap_or_default());
            if alias_attrs.as_ref().is_some_and(|a| a.specializes_cpp_type) {
                continue;
            }
            let is_canonical = match global_canonical {
                Some(canon) => canon.krate == krate && canon == ep,
                None => def_id.krate == krate && krate_paths.canonical(def_id) == Some(ep),
            };
            let cpp_name = if is_canonical {
                if matches!(tcx.crate_name(def_id.krate).as_str(), "std" | "core" | "alloc")
                    && CrateOwnershipRank::new(tcx, def_id, krate)
                        == CrateOwnershipRank::TransitiveReexport
                {
                    continue;
                }
                let effective_attrs = match (&alias_attrs, ep.type_alias_def_id) {
                    (Some(attrs), Some(alias_def_id))
                        if *attrs != crubit_attr::CrubitAttrs::default()
                            || def_id.krate != alias_def_id.krate =>
                    {
                        attrs
                    }
                    _ => &def_attrs,
                };
                if matches!(def_kind, DefKind::Struct | DefKind::Enum | DefKind::Union)
                    && effective_attrs.cpp_type.is_some()
                {
                    continue;
                }
                if let Some(cpp_name) = effective_attrs.cpp_name {
                    cpp_name
                } else {
                    Symbol::intern(code_gen_utils::unkeyword_cpp_ident(ep.name.as_str()).as_ref())
                }
            } else {
                #[allow(clippy::unneeded_struct_pattern)]
                if !matches!(def_kind, DefKind::Fn | DefKind::Const { .. })
                    || ep.name.as_str().starts_with("__CrubitProject")
                {
                    continue;
                }
                Symbol::intern(code_gen_utils::unkeyword_cpp_ident(ep.name.as_str()).as_ref())
            };
            item_cpp_names_by_parent.entry(ep.path.as_slice()).or_default().insert(cpp_name);
        }
    }

    let mut renamed = HashMap::new();
    for (parent_path, child_mods) in mods_by_parent {
        let item_names =
            item_cpp_names_by_parent.remove(parent_path.as_slice()).unwrap_or_default();
        let mut claimed = item_names.clone();
        let mut pending_renames: Vec<(bool, Symbol, Symbol)> = Vec::new();
        for (&mod_str, &mod_sym) in &child_mods {
            let default_cpp_rc = cc_namespace_segment(mod_sym);
            let default_cpp = Symbol::intern(&default_cpp_rc);
            if item_names.contains(&default_cpp) {
                pending_renames.push((mod_str != default_cpp_rc.as_ref(), mod_sym, default_cpp));
            } else {
                claimed.insert(default_cpp);
            }
        }
        pending_renames.sort_by(|(lhs_tx, lhs, _), (rhs_tx, rhs, _)| {
            lhs_tx.cmp(rhs_tx).then_with(|| lhs.as_str().cmp(rhs.as_str()))
        });
        for (_is_transformed, mod_sym, default_cpp) in pending_renames {
            let new_name = next_available_cc_name(default_cpp, &claimed);
            let mut full_mod_path = parent_path.clone();
            full_mod_path.push(mod_sym);
            renamed.insert(full_mod_path, Rc::from(new_name.as_str()));
            claimed.insert(new_name);
        }
    }
    renamed
}

/// Implementation of `BindingsGenerator::def_id_by_symbol`.
fn def_id_by_symbol(
    db: &BindingsGenerator<'_>,
    crate_num: CrateNum,
    name: Symbol,
) -> Option<DefId> {
    let tcx = db.tcx();
    let public_paths = db.public_paths_by_def_id(crate_num);
    // Only structs are looked up by name (callers pass the result to `tcx.adt_def`). If several
    // share `name`, pick one in a stable order rather than in `HashMap` iteration order, which
    // changes from run to run.
    public_paths
        .def_ids()
        .filter(|&def_id| {
            public_paths.canonical(def_id).is_some_and(|path| path.name == name)
                && tcx.def_kind(def_id) == DefKind::Struct
        })
        .min_by(|lhs, rhs| stable_def_id_cmp(tcx, *lhs, *rhs))
}

fn module_children(tcx: TyCtxt<'_>, parent: DefId) -> &[ModChild] {
    match parent.as_local() {
        None => tcx.module_children(parent),
        // Local `module_children` does not use the query due to perf impacts.
        Some(local_def_id) => tcx.module_children_local(local_def_id),
    }
}

fn symbol_unqualified_name(db: &BindingsGenerator<'_>, def_id: DefId) -> Option<UnqualifiedName> {
    let tcx = db.tcx();
    let item_name = db
        .all_public_paths_by_def_id()
        .canonical(def_id)
        .map(|path| path.name)
        .or_else(|| tcx.opt_item_name(def_id))?;
    let rs_name = item_name;
    let attributes = crubit_attr::get_attrs(tcx, def_id)
        .unwrap_or_else(|e| panic!("Malformed crubit_attrs on {}: {e}", tcx.def_path_str(def_id)));
    let cpp_name = attributes.cpp_name.map(|s| Symbol::intern(s.as_str())).unwrap_or_else(|| {
        // If the rs_name is going to be used for the cpp_name, then we need to unkeyword it.
        // This prevents silly Rust names like "reinterpret_cast" from trying to be named
        // "reinterpret_cast" in C++, which would be an error.
        // If the user has opted in to one of these reserved names by setting cpp_name, however,
        // we should _not_ implicitly change it, and should instead given them an error.
        // Hence, this unkeywording behavior only happens in the case where we implicitly
        // delegate to the Rust name.
        Symbol::intern(code_gen_utils::unkeyword_cpp_ident(rs_name.as_str()).as_ref())
    });
    let cpp_type = attributes.cpp_type;
    Some(UnqualifiedName { cpp_name, rs_name, cpp_type })
}

/// Implementation of `BindingsGenerator::symbol_canonical_name`.
fn symbol_canonical_name(db: &BindingsGenerator<'_>, def_id: DefId) -> Result<FullyQualifiedName> {
    let tcx = db.tcx();
    assert!(!matches!(tcx.def_kind(def_id), DefKind::Use));

    // Symbols that should not receive bindings should not have a canonical name, so that we do not
    // attempt to bind other items that depend on them (functions that use them in their signature
    // etc.).
    should_receive_bindings(db, def_id)?;

    let (full_path_syms, type_alias_def_id, module_def_id, krate_num) = {
        // Select a canonical path for this symbol from available paths.
        let canonical_path = db
            .all_public_paths_by_def_id()
            .canonical(def_id)
            .ok_or_else(|| anyhow!("Not a public or a supported reexported type (b/262052635)."))?;

        // `DefiningCrate` outranks everything, so a `TransitiveReexport` winner proves the stdlib
        // withheld a path for this item on purpose: the walk above drops everything under
        // `std::os` (to avoid colliding with the C++ standard library) and everything unstable.
        // Letting an arbitrary re-exporter claim the vacated name instead is worse than having no
        // name, because each crate that re-exports the item defines its own incompatible C++ type
        // for it.
        //
        // Non-stdlib crates rely on re-exporter naming to surface types from dependencies that are
        // not directly visible here, so they are left alone.
        if matches!(tcx.crate_name(def_id.krate).as_str(), "std" | "core" | "alloc")
            && CrateOwnershipRank::new(tcx, def_id, canonical_path.krate)
                == CrateOwnershipRank::TransitiveReexport
        {
            bail!(
                "Only reachable through a transitive re-export of the standard library \
                 (b/262052635)."
            );
        }

        // If the use is in the same scope as the canonical path, we want to use the original
        // name of the symbol, not the alias.
        (
            &canonical_path.path,
            canonical_path.type_alias_def_id,
            canonical_path.module_def_id,
            canonical_path.krate,
        )
    };

    let unqualified = type_alias_def_id
        .and_then(|alias_def_id| {
            use crubit_attr::CrubitAttrs;
            let attrs = crubit_attr::get_attrs(tcx, alias_def_id).unwrap();
            if attrs == CrubitAttrs::default() && def_id.krate == alias_def_id.krate {
                None
            } else {
                db.symbol_unqualified_name(alias_def_id)
            }
        })
        .or_else(|| db.symbol_unqualified_name(def_id))
        .ok_or_else(|| {
            anyhow!("Failed to get unqualified name for `{}`", tcx.def_path_str(def_id))
        })?;

    // `crate_name` gets the crate name written out in the rmeta file, which is not always the name
    // we want to spell out in our generated bindings. Proto targets, for example, rename their
    // crate to include the `_rust_proto` suffix, but the rmeta file contains the unsuffixed
    // crate name. If we're naming a symbol from our source crate, use the source crate name as
    // the krate name to resolve any renaming issues.
    let krate = if krate_num == db.source_crate_num()
        && let Some(source_crate_name) = db.source_crate_name()
    {
        Symbol::intern(source_crate_name)
    } else {
        db.imported_crate_name(krate_num)
    };

    if tcx.crate_name(krate_num).as_str() == "polars_plan"
        && matches!(unqualified.rs_name.as_str(), "date_range" | "time_range")
    {
        // Short-circuit `polars_plan::dsl::{date_range, time_range}`.
        //
        // These two paths are the result of a pathological chain of ambiguous reexports that is
        // not supported by the compiler and must not be considered.
        //
        // See https://github.com/rust-lang/rust/issues/144333 for details.
        let path_strs: Vec<&str> = full_path_syms.iter().map(Symbol::as_str).collect();
        if matches!(&*path_strs, ["dsl"]) {
            bail!("Unsupported ambiguous re-export in polars_plan::dsl");
        }
    }

    let features = db.crate_features(krate_num);
    let use_leading_colons =
        features.contains(crubit_feature::CrubitFeature::LeadingColonsForCppType);

    let rs_mod_path = NamespaceQualifier::new(
        full_path_syms.iter().map(|s| Rc::<str>::from(s.as_str())),
        use_leading_colons,
    );
    let cpp_ns_path = cpp_ns_qualifier_for_mod_path(db, krate_num, full_path_syms);
    let cpp_top_level_ns = format_top_level_ns_for_crate(db, krate_num);
    Ok(FullyQualifiedName {
        krate,
        krate_num,
        cpp_top_level_ns: cpp_top_level_ns.into(),
        cpp_ns_path,
        rs_mod_path,
        module_def_id,
        unqualified: *unqualified,
    })
}

fn trait_has_generic_ty_args(tcx: TyCtxt<'_>, def_id: DefId) -> bool {
    let generics = tcx.generics_of(def_id);
    // Traits do not support const generics; skip the implicit `Self` type parameter when present.
    generics
        .own_params
        .iter()
        .filter(|param| matches!(param.kind, GenericParamDefKind::Type { .. }))
        .nth(usize::from(generics.has_self))
        .is_some()
}

fn generate_value_using<'tcx>(
    db: &BindingsGenerator<'tcx>,
    def_id: DefId,
    using_name: &str,
    kind_label: &str,
) -> Result<CcSnippet<'tcx>> {
    let fully_qualified_name = db.symbol_canonical_name(def_id)?;
    let formatted_fully_qualified_name = fully_qualified_name.format_for_cc(db)?;
    let main_api_name = format_cc_ident(fully_qualified_name.unqualified.cpp_name.as_str())
        .with_context(|| format!("Error formatting {kind_label} name"))?;
    let using_name_ident = format_cc_ident(using_name).context("Error formatting using name")?;

    let mut prereqs = CcPrerequisites::default();
    prereqs.depend_on_def(db, def_id)?;
    let tokens = if using_name_ident == main_api_name {
        quote! { using #formatted_fully_qualified_name; }
    } else {
        quote! { constexpr auto #using_name_ident = #formatted_fully_qualified_name; }
    };
    Ok(CcSnippet { prereqs, tokens })
}

/// Generates the C++ declaration that makes `def_id` available under another of its paths.
///
/// `using_name` is the Rust name of that path. `cc_alias_name` is the C++ name chosen for it; an
/// alias of a function is named after `using_name` instead.
fn generate_using<'tcx>(
    db: &BindingsGenerator<'tcx>,
    using_name: &Symbol,
    cc_alias_name: Symbol,
    def_id: DefId,
) -> Result<CcSnippet<'tcx>> {
    let tcx = db.tcx();

    // TODO(b/503008058): Clean this up.
    // Prevent binding to items generated by `::ctor::recursively_pinned(PinnedDrop)`
    // - `__CrubitProjectPin...`
    // - `__CrubitProjectRef...`
    if using_name.as_str().starts_with("__CrubitProject") {
        return Ok(CcSnippet { prereqs: CcPrerequisites::default(), tokens: quote! {} });
    }
    let mut fn_prereqs = None;
    let mut snippet = match tcx.def_kind(def_id) {
        DefKind::Fn => {
            match db.generate_function(def_id, None, None, StaticMethodMode::Infer) {
                Ok(snippet) => {
                    fn_prereqs = Some(&snippet.main_api.prereqs);
                }
                Err(err) => {
                    bail!("Unable to `use` function whose bindings failed: {err:?}");
                }
            }
            generate_value_using(db, def_id, using_name.as_str(), "function")?
        }
        #[allow(clippy::unneeded_struct_pattern)]
        DefKind::Const { .. } => {
            if let Err(err) = generate_const(db, def_id, None) {
                bail!("Unable to `use` constant whose bindings failed: {err:?}");
            }
            generate_value_using(db, def_id, cc_alias_name.as_str(), "constant")?
        }
        DefKind::Struct | DefKind::Enum | DefKind::Union => {
            if query_compiler::has_non_lifetime_generics(tcx, def_id) {
                let GenericAdtHeader {
                    fully_qualified_cc_name: formatted_cc_name,
                    template_args,
                    ..
                } = get_generic_adt_header(db, def_id)?;
                let doc_comment = generate_doc_comment(db, def_id);
                let using_name_ident = format_cc_ident(cc_alias_name.as_str())
                    .context("Error formatting using name")?;
                let deprecated_tag = generate_deprecated_tag(tcx, def_id);
                let bracketed_alias_name = capture_for_kythe(db, &using_name_ident);

                let mut prereqs = CcPrerequisites::default();
                prereqs.depend_on_def(db, def_id)?;

                let tokens = quote! {
                    __NEWLINE__ #doc_comment
                    template <#(typename #template_args),*>
                    using #bracketed_alias_name #deprecated_tag = #formatted_cc_name<#(#template_args),*>;
                };
                CcSnippet { prereqs, tokens }
            } else {
                let alias_type = normalize_ty(
                    tcx,
                    tcx.param_env(def_id),
                    tcx.type_of(def_id).instantiate_identity(),
                );
                create_type_alias(db, def_id, cc_alias_name.as_str(), alias_type)?
            }
        }
        DefKind::TyAlias => generate_type_alias(db, def_id, cc_alias_name.as_str())?,
        DefKind::Trait => {
            if !db.supported_traits().contains(&def_id) {
                bail!(
                    "Trait {} is not yet supported, so we're not generating a using for it.",
                    tcx.def_path_str(def_id)
                )
            }
            if trait_has_generic_ty_args(tcx, def_id) {
                bail!("Aliases to generic trait `{}` are not supported.", tcx.def_path_str(def_id))
            }
            let canonical_name = db.symbol_canonical_name(def_id).expect(
                "generate_trait was unexpectedly called on an item without a canonical name",
            );

            let trait_name = canonical_name.format_for_cc(db)?;
            let using_name_ident =
                format_cc_ident(cc_alias_name.as_str()).context("Error formatting using name")?;
            let mut prereqs = CcPrerequisites::default();
            prereqs.depend_on_def(db, def_id)?;
            let tokens = if using_name_ident == canonical_name.unqualified.cpp_name.as_str() {
                quote! { using #trait_name; }
            } else {
                quote! { using #using_name_ident = #trait_name; }
            };
            CcSnippet { prereqs, tokens }
        }
        kind => {
            bail!(
                "Unsupported use statement that refers to this type of the entity: {} of kind {:?}",
                tcx.def_path_str(def_id),
                kind
            )
        }
    };
    // Mark any user headers included by a using statement as exported.
    snippet.prereqs.includes = snippet
        .prereqs
        .includes
        .into_iter()
        .map(|include| match include {
            CcInclude::UserHeader(path) => CcInclude::ExportedUserHeader(path),
            other => other,
        })
        .collect();
    if let Some(fn_prereqs) = fn_prereqs {
        let mut fn_prereqs = fn_prereqs.clone();
        // A `using` declaration for a function doesn't need the template specializations in the
        // function's signature: the header that defines the function (see `depend_on_def` above)
        // already emits them. Emitting them again here can redefine them, because a type that is
        // only visible through a re-export is spelled differently, which gives the
        // specialization a different `#ifndef` guard name.
        fn_prereqs.template_specializations.clear();
        fn_prereqs.lazy_template_specializations.clear();
        snippet.prereqs += fn_prereqs;
    }
    Ok(snippet)
}

// Implementation of `BindingsGenerator::supported_traits`.
fn supported_traits(db: &BindingsGenerator<'_>) -> Vec<DefId> {
    let tcx = db.tcx();
    tcx.visible_traits()
        .filter(|trait_id| {
            // Does the trait get bindings?
            db.symbol_canonical_name(*trait_id).is_ok()
        })
        .filter(|trait_id| {
            // Traits do not support const generics.
            let has_const_generics = tcx
                .generics_of(*trait_id)
                .own_params
                .iter()
                .any(|param| matches!(param.kind, GenericParamDefKind::Const { .. }));
            !has_const_generics
        })
        .filter(|trait_id| {
            let trait_def = tcx.trait_def(*trait_id);
            // Filter out traits that don't have meaningful impls or exist to interact with the
            // compiler in ways we don't want to reflect in FFI bindings (Sized, etc).
            let has_meaningful_impl = !(trait_def.is_marker
                || trait_def.is_fundamental
                || trait_def.deny_explicit_impl
                || trait_def.has_auto_impl);
            // List of traits which we handle specially, usually in generate_struct_and_union, and
            // so do not want to bind here. Doing so causes duplicate thunks to be generated.
            let lang_items = tcx.lang_items();
            let excluded_traits = [
                lang_items.drop_trait(),
                lang_items.clone_trait(),
                lang_items.copy_trait(),
                tcx.get_diagnostic_item(sym::Into),
                tcx.get_diagnostic_item(sym::From),
                tcx.get_diagnostic_item(sym::PartialEq),
                tcx.get_diagnostic_item(sym::Default),
                tcx.get_diagnostic_item(sym::Hash),
                lang_items.partial_ord_trait(),
                // std::ops traits:
                lang_items.add_trait(),
                lang_items.add_assign_trait(),
                lang_items.sub_trait(),
                lang_items.sub_assign_trait(),
                lang_items.mul_trait(),
                lang_items.mul_assign_trait(),
                lang_items.div_trait(),
                lang_items.div_assign_trait(),
                lang_items.rem_trait(),
                lang_items.rem_assign_trait(),
                lang_items.neg_trait(),
                lang_items.not_trait(),
                lang_items.bitand_trait(),
                lang_items.bitand_assign_trait(),
                lang_items.bitor_trait(),
                lang_items.bitor_assign_trait(),
                lang_items.bitxor_trait(),
                lang_items.bitxor_assign_trait(),
                lang_items.shl_trait(),
                lang_items.shl_assign_trait(),
                lang_items.shr_trait(),
                lang_items.shr_assign_trait(),
                lang_items.index_trait(),
                lang_items.index_mut_trait(),
                lang_items.deref_trait(),
                lang_items.deref_mut_trait(),
                lang_items.deref_pure_trait(),
                lang_items.fn_trait(),
                lang_items.fn_mut_trait(),
                lang_items.fn_once_trait(),
                lang_items.async_fn_trait(),
                lang_items.async_fn_mut_trait(),
                lang_items.async_fn_once_trait(),
                lang_items.coroutine_trait(),
                lang_items.coerce_unsized_trait(),
                lang_items.dispatch_from_dyn_trait(),
                lang_items.receiver_trait(),
                lang_items.legacy_receiver_trait(),
                lang_items.try_trait(),
            ];
            let is_excluded_builtin = excluded_traits.iter().any(|id| id.eq(&Some(*trait_id)));

            let included_auto_traits = [lang_items.unpin_trait()];
            let is_included_auto_trait =
                included_auto_traits.iter().any(|id| id.eq(&Some(*trait_id)));

            (is_included_auto_trait || has_meaningful_impl) && !is_excluded_builtin
        })
        .collect::<Vec<DefId>>()
}

fn generate_trait<'tcx>(
    db: &BindingsGenerator<'tcx>,
    trait_id: DefId,
) -> arc_anyhow::Result<ApiSnippets<'tcx>> {
    if !db.supported_traits().contains(&trait_id) {
        bail!("Trait is not yet supported")
    }

    let canonical_name = db
        .symbol_canonical_name(trait_id)
        .expect("generate_trait was unexpectedly called on an item without a canonical name");

    let doc_comment = generate_doc_comment(db, trait_id);
    let trait_name = format_cc_ident(canonical_name.unqualified.cpp_name.as_str())?;
    let rs_type = canonical_name.format_for_rs().to_string();
    let attributes = vec![quote! {CRUBIT_INTERNAL_RUST_TYPE(#rs_type)}];

    let tcx = db.tcx();
    let generics = tcx.generics_of(trait_id);
    let own_params: Vec<_> = generics
        .own_params
        .iter()
        .filter(|param| matches!(param.kind, GenericParamDefKind::Type { .. }))
        .collect();
    let trait_params = if generics.has_self { &own_params[1..] } else { &own_params[..] };

    let (template_prefix, trait_name_with_args) = if trait_params.is_empty() {
        (quote! {}, quote! { #trait_name })
    } else {
        let template_params = trait_params.iter().enumerate().map(|(i, _)| {
            let param_name = format_ident!("T{}", i);
            quote! { typename #param_name }
        });
        let template_args = trait_params.iter().enumerate().map(|(i, _)| format_ident!("T{}", i));
        (quote! { template <#(#template_params),*> }, quote! { #trait_name<#(#template_args),*> })
    };

    let mut main_api = CcSnippet::with_include(
        quote! {
            __NEWLINE__ #doc_comment
            #template_prefix
            struct #(#attributes)* #trait_name {
                template <typename T>
                using impl = ::rs::impl<T, #trait_name_with_args>;
            };
            __NEWLINE__
        },
        db.support_header("rs/traits.h"),
    );
    main_api.prereqs.includes.insert(db.support_header("annotations_internal.h"));
    Ok(ApiSnippets { main_api, ..Default::default() })
}

/// Picks the first valid C++ identifier derived from `base` that is not in `taken_names` and does
/// not introduce a reserved double underscore (`__`, C++ `[lex.name]`).
///
/// Follows Crubit's C++ keyword-escaping convention (`Foo` -> `Foo_`) when `base` does not already
/// end with `_`, then falls back to numbered suffixes (`Foo_1`, `Foo_2`, ...; or `Foo_1` directly
/// when `base` already ends with `_`, avoiding `Foo__`).
fn next_available_cc_name(base: Symbol, taken_names: &HashSet<Symbol>) -> Symbol {
    let base = base.as_str();
    let (first, prefix) = if base.ends_with('_') {
        (None, Cow::Borrowed(base))
    } else {
        let with_underscore = format!("{base}_");
        (Some(with_underscore.clone()), Cow::Owned(with_underscore))
    };
    first
        .into_iter()
        .chain((1usize..).map(|index| format!("{prefix}{index}")))
        .map(|candidate| Symbol::intern(&candidate))
        .find(|candidate| {
            !taken_names.contains(candidate)
                && code_gen_utils::format_cc_ident(candidate.as_str()).is_ok()
        })
        .expect("usize space cannot be exhausted by items in a single module")
}

/// Whether `path` is the canonical path of its definition in the merged public paths table.
///
/// A path taken from a crate's own table compares equal to its merged copy, and paths of
/// different crates differ in `krate`.
fn is_canonical_path(db: &BindingsGenerator<'_>, path: &ExportedPath) -> bool {
    db.all_public_paths_by_def_id().canonical(path.def_id) == Some(path)
}

/// Normalizes a Rust module name into its C++ namespace segment by renaming known Clang builtin
/// macros (`unix` -> `rs_unix`, etc.) and escaping C++ reserved keywords (`int` -> `int_`).
fn cc_namespace_segment(segment: Symbol) -> Rc<str> {
    let renamed = rename_clang_builtin_macros(Rc::from(segment.as_str()));
    match code_gen_utils::unkeyword_cpp_ident(&renamed) {
        Cow::Borrowed(_) => renamed,
        Cow::Owned(unkeyworded) => Rc::from(unkeyworded),
    }
}

/// Returns `path`'s own C++ name and whether a `#[crubit_annotate::cpp_name]` attribute set it.
fn path_cc_name(db: &BindingsGenerator<'_>, path: &ExportedPath) -> Result<(Symbol, bool)> {
    let tcx = db.tcx();
    if is_canonical_path(db, path) {
        let cc_name = db.symbol_canonical_name(path.def_id)?.unqualified.cpp_name;
        let has_explicit_cpp_name =
            crubit_attr::get_attrs(tcx, path.def_id).unwrap().cpp_name.is_some();
        return Ok((cc_name, has_explicit_cpp_name));
    }
    if let Some(alias_def_id) = path.type_alias_def_id
        && let Some(cpp_name) = crubit_attr::get_attrs(tcx, alias_def_id).unwrap().cpp_name
    {
        return Ok((cpp_name, true));
    }
    let cc_name = Symbol::intern(code_gen_utils::unkeyword_cpp_ident(path.name.as_str()).as_ref());
    Ok((cc_name, false))
}

/// Implementation of `BindingsGenerator::cc_alias_names`.
///
/// Rust separates types and values into distinct namespaces (allowing e.g. `pub type Foo = i32;`
/// alongside `pub fn Foo()`), whereas C++ rejects a `using Foo = ...;` alias sharing a name with a
/// function, variable, or namespace in the same declarative region. Colliding aliases are
/// renamed (`Foo_`, `Foo_1`, ...). Only things that become C++ using aliases are renamed because
/// they are the only items that cause a hard compiler error. A C++ struct and function that share a
/// name do not cause a compilation error, instead shadowing each other.
fn cc_alias_names(db: &BindingsGenerator<'_>) -> HashMap<ExportedPath, Result<Symbol>> {
    let tcx = db.tcx();
    let source_crate_num = db.source_crate_num();
    let source_paths = db.public_paths_by_def_id(source_crate_num);
    let renamed_mods = db.renamed_mod_segments(source_crate_num);
    let mut paths_by_cc_namespace: BTreeMap<Vec<Rc<str>>, Vec<&ExportedPath>> = BTreeMap::new();
    for def_id in source_paths.def_ids() {
        for path in source_paths.canonical(def_id).into_iter().chain(source_paths.aliases(def_id)) {
            let cc_namespace = (0..path.path.len())
                .map(|i| {
                    renamed_mods
                        .get(&path.path[..=i])
                        .cloned()
                        .unwrap_or_else(|| cc_namespace_segment(path.path[i]))
                })
                .collect();
            paths_by_cc_namespace.entry(cc_namespace).or_default().push(path);
        }
    }
    let mut cc_alias_names = HashMap::new();

    for cc_namespace in paths_by_cc_namespace.into_values() {
        // The C++ names of the namespace's declarations that cannot be renamed.
        let mut taken_names = HashSet::new();
        // The namespace's paths that C++ spells as `using` aliases, each with the C++ name it
        // would like. Explicit aliases got that name from a `cpp_name` attribute.
        let mut explicit_aliases = Vec::new();
        let mut implicit_aliases = Vec::new();

        for path in cc_namespace {
            let (rs_name, def_id) = (path.name, path.def_id);
            let kind = tcx.def_kind(def_id);
            if kind == DefKind::Mod {
                let mut full_mod_path = Vec::with_capacity(path.path.len() + 1);
                full_mod_path.extend_from_slice(&path.path);
                full_mod_path.push(rs_name);
                let mod_cc_name = renamed_mods
                    .get(&full_mod_path)
                    .map(|s| Symbol::intern(s))
                    .unwrap_or_else(|| Symbol::intern(&cc_namespace_segment(rs_name)));
                taken_names.insert(mod_cc_name);
                continue;
            }
            #[allow(clippy::unneeded_struct_pattern)]
            if !matches!(
                kind,
                DefKind::Struct
                    | DefKind::Enum
                    | DefKind::Union
                    | DefKind::Fn
                    | DefKind::TyAlias
                    | DefKind::Const { .. }
                    | DefKind::Trait
            ) || crubit_attr::get_attrs(tcx, def_id).unwrap().specializes_cpp_type
                || (kind == DefKind::Trait && !db.supported_traits().contains(&def_id))
                || db.symbol_canonical_name(def_id).is_err()
            {
                continue;
            }

            // A definition keeps its name unless it is itself a type alias. Of the other paths,
            // those of types and traits become `using` aliases, and a re-exported function or
            // constant keeps its name.
            let is_alias = if is_canonical_path(db, path) {
                kind == DefKind::TyAlias
            } else {
                if rs_name.as_str().starts_with("__CrubitProject") {
                    continue;
                }
                #[allow(clippy::unneeded_struct_pattern)]
                match kind {
                    DefKind::Fn | DefKind::Const { .. } => false,
                    DefKind::Struct | DefKind::Enum | DefKind::Union | DefKind::TyAlias => true,
                    DefKind::Trait if !trait_has_generic_ty_args(tcx, def_id) => true,
                    _ => continue,
                }
            };
            let Ok((cc_name, has_explicit_cpp_name)) = path_cc_name(db, path) else {
                continue;
            };
            if !is_alias {
                taken_names.insert(cc_name);
                continue;
            }

            if let Err(err) = code_gen_utils::format_cc_ident(cc_name.as_str())
                .with_context(|| format!("Error formatting type alias name `{cc_name}`"))
            {
                cc_alias_names.insert(path.clone(), Err(err));
            } else if has_explicit_cpp_name {
                explicit_aliases.push((path, cc_name));
            } else {
                implicit_aliases.push((path, cc_name));
            }
        }

        // `source_paths.def_ids()` iterates a `HashMap`, so the order inside each C++ namespace
        // group is arbitrary; sorting both alias lists here makes the chosen names independent of
        // that iteration order.
        //
        // An alias whose Rust spelling already equals its C++ name goes first, so that it keeps
        // the name (a literal `int_` stays `int_` while the escaped `r#int` moves on to `int_1`).
        // The aliases of one Rust module have distinct Rust names, and the aliases of the Rust
        // modules that share the namespace are told apart by the module, which settles the rest
        // of the order. Names are compared as strings: `Symbol`'s `Ord` follows the interner.
        let by_name = |(lhs, lhs_cc): &(&ExportedPath, Symbol),
                       (rhs, rhs_cc): &(&ExportedPath, Symbol)| {
            (lhs.name != *lhs_cc)
                .cmp(&(rhs.name != *rhs_cc))
                .then_with(|| lhs.name.as_str().cmp(rhs.name.as_str()))
                .then_with(|| {
                    lhs.path.iter().map(Symbol::as_str).cmp(rhs.path.iter().map(Symbol::as_str))
                })
        };
        implicit_aliases.sort_by(by_name);
        explicit_aliases.sort_by(by_name);

        // Pass 1: Every implicit alias whose preferred C++ name does not collide reserves its own
        // name first, so neither explicit `cpp_name` errors nor renamed sibling aliases steal it.
        let mut deferred_implicit = Vec::new();
        for (path, cc_name) in implicit_aliases {
            if !taken_names.insert(cc_name) {
                deferred_implicit.push((path, cc_name));
            }
        }

        // Pass 2: Explicit `cpp_name` aliases claim their requested names verbatim or error on
        // collision; failed explicit aliases emit only a comment so they do not reserve a symbol.
        for (path, cc_name) in explicit_aliases {
            if !taken_names.insert(cc_name) {
                let err = anyhow!(
                    "Type alias `{}` has explicit `cpp_name` `{cc_name}` that collides \
                     with another item in the same scope",
                    path.name
                );
                cc_alias_names.insert(path.clone(), Err(err));
            }
        }

        // Pass 3: Assign remaining colliding implicit aliases their next available C++ name.
        for (path, cc_name) in deferred_implicit {
            let cc_name = next_available_cc_name(cc_name, &taken_names);
            cc_alias_names.insert(path.clone(), Ok(cc_name));
            taken_names.insert(cc_name);
        }
    }
    cc_alias_names
}

/// The C++ name under which the bindings of the source crate declare `alias` as a `using` alias,
/// or the reason they do not declare it.
fn alias_cc_name(db: &BindingsGenerator<'_>, alias: &ExportedPath) -> Result<Symbol> {
    match db.cc_alias_names().get(alias) {
        Some(cc_alias_name) => cc_alias_name.clone(),
        None => path_cc_name(db, alias).map(|(cc_name, _)| cc_name),
    }
}

fn generate_type_alias<'tcx>(
    db: &BindingsGenerator<'tcx>,
    def_id: DefId,
    using_name: &str,
) -> Result<CcSnippet<'tcx>> {
    let tcx = db.tcx();
    let unnorm_ty = tcx.type_of(def_id).instantiate_identity();
    let norm_result = try_normalize_ty(tcx, tcx.param_env(def_id), unnorm_ty);
    let Ok(alias_type) = norm_result else {
        bail!("Generic type aliases of {} not supported", unnorm_ty.skip_normalization());
    };
    create_type_alias(db, def_id, using_name, alias_type)
}

fn create_type_alias<'tcx>(
    db: &BindingsGenerator<'tcx>,
    def_id: DefId,
    alias_name: &str,
    alias_type: Ty<'tcx>,
) -> Result<CcSnippet<'tcx>> {
    let fully_qualified_name = db.symbol_canonical_name(def_id)?;
    let rs_path = fully_qualified_name.format_for_rs();
    let lifetime_params = lifetime_params_for_def(db.tcx(), def_id);
    let rs_type = if lifetime_params.is_empty() {
        format!("{rs_path}")
    } else {
        let lt_placeholders = lifetime_params.iter().map(|name| {
            let lt = make_rs_lifetime_ident(name);
            quote! { { #lt } }
        });
        quote! { #rs_path < #(#lt_placeholders),* > }.to_string()
    };
    create_type_alias_with_rs_type(
        db,
        def_id,
        &rs_type,
        alias_name,
        alias_type,
        TypeLocation::Other,
        &lifetime_params,
    )
}

/// Formats the forward declaration of an algebraic data type (an ADT - a
/// struct, an enum, or a union), returning something like
/// `quote!{ struct SomeStruct; }`.
///
/// Will panic if `def_id` doesn't identify an ADT that can be successfully
/// handled by `generate_adt_core`.
fn generate_fwd_decl<'tcx>(db: &BindingsGenerator<'tcx>, def_id: DefId) -> TokenStream {
    let tcx = db.tcx();
    let def_kind = tcx.def_kind(def_id);
    if matches!(def_kind, DefKind::Struct | DefKind::Enum | DefKind::Union)
        && query_compiler::has_non_lifetime_generics(tcx, def_id)
    {
        return generate_generic_adt_fwd_decl(db, def_id).expect(
            "`generate_fwd_decl` should only be called if `get_generic_adt_header` succeeded",
        );
    }
    // `generate_fwd_decl` should only be called for items from
    // `CcPrerequisites::fwd_decls` and `fwd_decls` should only contain ADTs
    // that `generate_adt_core` succeeds for.
    let core_bindings = db
        .generate_adt_core(def_id)
        .expect("`generate_fwd_decl` should only be called if `generate_adt_core` succeeded");
    let CoreBindingsCommon { keyword, cc_short_name, .. } = &*core_bindings.common;

    // If we're forward declaring a C++ enum, we need to include the underlying type in the forward
    // declaration. Otherwise, it will default to `int` and cause a compilation error.
    let tcx = db.tcx();
    let crubit_attrs = crubit_attr::get_attrs(tcx, def_id).unwrap_or_default();
    if crubit_attrs.cpp_enum.is_some() {
        let cpp_enum_cpp_underlying_type_snippet = cpp_enum_cpp_underlying_type(db, def_id)
            .expect("`generate_fwd_decl` should only be called if we successfully generated an enum for this type");
        let cpp_enum_cpp_underlying_type = &cpp_enum_cpp_underlying_type_snippet.tokens;
        return quote! { #keyword #cc_short_name : #cpp_enum_cpp_underlying_type; };
    }

    quote! { #keyword #cc_short_name; }
}

/// Implementation of `BindingsGenerator::generate_item`.
fn generate_item<'tcx>(
    db: &BindingsGenerator<'tcx>,
    def_id: DefId,
) -> Result<Option<ApiSnippets<'tcx>>> {
    let tcx = db.tcx();
    let generated = generate_item_impl(db, def_id);
    let attributes = crubit_attr::get_attrs(tcx, def_id).unwrap();
    if attributes.must_bind
        && let Err(e) = &generated
    {
        report_must_bind_error(db, def_id, database::empty_generic_args(), e);
    }
    generated
}

// A helper for `generate_item`.
// The wrapper is used to ensure that the `must_bind` annotation is enforced.
fn generate_item_impl<'tcx>(
    db: &BindingsGenerator<'tcx>,
    def_id: DefId,
) -> Result<Option<ApiSnippets<'tcx>>> {
    let tcx = db.tcx();
    let Ok(canonical_name) = db.symbol_canonical_name(def_id) else {
        return Ok(None);
    };
    match tcx.def_kind(def_id) {
        DefKind::Struct | DefKind::Enum | DefKind::Union => {
            if canonical_name.unqualified.cpp_type.is_some() {
                // The Rust type is mapped to an existing C++ type, so there is nothing to generate.
                Ok(None)
            } else if query_compiler::has_non_lifetime_generics(tcx, def_id) {
                generate_generic_adt_declaration(db, def_id).map(|tokens| {
                    let snippet = CcSnippet::new(tokens);
                    Some(snippet.into_main_api())
                })
            } else {
                db.generate_adt_core(def_id).map(|core| Some(generate_adt(db, core)))
            }
        }
        DefKind::Fn => {
            db.generate_function(def_id, None, None, StaticMethodMode::Infer).cloned().map(Some)
        }
        DefKind::TyAlias => {
            let canonical_path = db
                .all_public_paths_by_def_id()
                .canonical(def_id)
                .expect("a definition that has a canonical name has a canonical path");
            let cc_alias_name = alias_cc_name(db, canonical_path)?;
            generate_type_alias(db, def_id, cc_alias_name.as_str())
                .map(|snippets| Some(snippets.into_main_api()))
        }
        #[allow(clippy::unneeded_struct_pattern)]
        DefKind::Const { .. } => generate_const(db, def_id, None).map(Some),
        DefKind::Trait => generate_trait(db, def_id).map(Some),
        DefKind::Impl { .. } => Ok(None), // Handled by `generate_adt`
        DefKind::Mod => Ok(None),         // Handled by `generate_crate`
        kind => bail!("Unsupported rustc_hir::hir::DefKind: {kind:?}"),
    }
}

/// Formats namespace-bound snippets, given an iterator over (namespace_def_id,
/// namespace_qualifier, tokens) and the TyCtxt.
///
/// (The namespace_def_id is optional, where None corresponds to the top-level
/// namespace.)
///
/// For example, `[(id, ns, tokens)]` will be formatted as:
///
///     ```
///     namespace ns {
///     #tokens
///     }
///     ```
///
/// `format_namespace_bound_cc_tokens` tries to give a nice-looking output - for
/// example it combines consecutive items that belong to the same namespace,
/// when given `[(id, ns, tokens1), (id, ns, tokens2)]` as input:
///
///     ```
///     namespace ns {
///     #tokens1
///     #tokens2
///     }
///     ```
///
/// `format_namespace_bound_cc_tokens` also knows that top-level items (e.g.
/// ones where `NamespaceQualifier` doesn't contain any namespace names) should
/// be emitted at the top-level (not nesting them under a `namespace` keyword).
/// For example, `[(None, toplevel_ns, tokens)]` will be formatted as just:
///
///     ```
///     #tokens
///     ```
pub fn format_namespace_bound_cc_tokens(
    iter: impl IntoIterator<Item = (Option<DefId>, NamespaceQualifier, TokenStream)>,
    tcx: TyCtxt,
) -> TokenStream {
    let iter = iter
        .into_iter()
        .coalesce(|(id1, ns1, mut tokens1), (id2, ns2, tokens2)| {
            // Coalesce tokens if consecutive items belong to the same namespace.
            if (id1 == id2) && (ns1 == ns2) {
                tokens1.extend(tokens2);
                Ok((id1, ns1, tokens1))
            } else {
                Err(((id1, ns1, tokens1), (id2, ns2, tokens2)))
            }
        })
        .map(|(ns_def_id_opt, ns, tokens)| {
            let mut ns_attributes = vec![];
            if !ns.is_empty()
                && let Some(ns_def_id) = ns_def_id_opt
                && let Some(cc_deprecated_tag) = generate_deprecated_tag(tcx, ns_def_id)
            {
                ns_attributes.push(cc_deprecated_tag);
            }
            format_with_cc_body(&ns, tokens, ns_attributes).unwrap_or_else(|err| {
                let name = ns.parts().join("::");
                let err = format!("Failed to format namespace name `{name}`: {err}");
                quote! { __COMMENT__ #err }
            })
        });

    // Using fully-qualified syntax to avoid the warning that `intersperse`
    // may be added to the standard library in the future.
    //
    // TODO(https://github.com/rust-lang/rust/issues/79524): Use `.intersperse(...)` syntax once
    // 1) this stdlib feature gets stabilized and
    // 2) the method with conflicting name gets removed from `itertools`.
    let iter = itertools::Itertools::intersperse(iter, quote! { __NEWLINE__ __NEWLINE__ });

    iter.collect()
}

struct FormattedItem<'db, 'tcx> {
    def_id: DefId,
    module_def_id: DefId,
    cpp_ns_path: &'db NamespaceQualifier,
    snippets: Option<ApiSnippets<'tcx>>,
    aliases: Vec<&'db ExportedPath>,
}

/// Items from the Rust prelude that, in addition to their canonical C++ spelling (e.g.
/// `rs::alloc::string::String`), are also exposed directly under the parent of the crate's
/// top-level C++ namespace (e.g. `rs::String`).
///
/// Each entry is `(crate name, path within the crate)`. The alias uses the item's own name.
///
/// Generic prelude types that are rendered as `rs_std` templates (`Option`, `Result`, `Vec`) are
/// aliased in their support headers (`support/rs_std/{option,result,vec}.h`) instead.
const PRELUDE_PARENT_NS_ALIASES: &[(&str, &[&str])] = &[("alloc", &["string", "String"])];

/// Returns the name of a shorthand alias that should be emitted for `def_id` in the *parent* of
/// the crate's top-level C++ namespace, if `def_id` is one of `PRELUDE_PARENT_NS_ALIASES`.
fn prelude_parent_ns_alias(db: &BindingsGenerator<'_>, def_id: DefId) -> Option<Symbol> {
    let tcx = db.tcx();
    let crate_name = tcx.crate_name(def_id.krate);
    let def_path = tcx.def_path(def_id);
    let segments: Vec<Symbol> =
        def_path.data.iter().map(|seg| seg.as_sym(/* verbose= */ false)).collect();
    PRELUDE_PARENT_NS_ALIASES
        .iter()
        .find(|(krate, path)| {
            crate_name.as_str() == *krate
                && segments.len() == path.len()
                && segments.iter().zip(path.iter()).all(|(seg, s)| seg.as_str() == *s)
        })
        .map(|_| *segments.last().expect("prelude alias paths are non-empty"))
}

struct GeneratedSpecializations<'tcx> {
    specializations: HashMap<TemplateSpecialization<'tcx>, CcSnippet<'tcx>>,
    impls_cc_details: Vec<TokenStream>,
}

/// Generates template specializations for a given worklist, and transitively discovers
/// any specializations required by the generated specializations.
fn generate_specializations_fixpoint<'tcx>(
    db: &BindingsGenerator<'tcx>,
    mut worklist: Vec<TemplateSpecialization<'tcx>>,
    cc_details_prereqs: &mut CcPrerequisites<'tcx>,
    rs_details: &mut RsSnippet,
) -> GeneratedSpecializations<'tcx> {
    let mut seen = HashSet::new();
    let mut specializations = HashMap::new();
    let mut impls_cc_details = Vec::new();

    while !worklist.is_empty() {
        // Sort to ensure deterministic processing.
        worklist.sort_by_cached_key(|spec| NodeSortKey::new(db.tcx(), spec));

        let mut next_worklist = Vec::new();
        for spec in worklist {
            if !seen.insert(spec.clone()) {
                continue;
            }

            let snippets = generate_template_specialization::generate_template_specialization(
                db,
                spec.clone(),
            );

            // Collect specializations required by the main_api.
            for new_spec in snippets.main_api.prereqs.all_template_specializations() {
                if !seen.contains(new_spec) {
                    next_worklist.push(new_spec.clone());
                }
            }

            impls_cc_details.push(snippets.cc_details.into_tokens(cc_details_prereqs));
            // Collect any transitive specializations discovered in cc_details.
            for new_spec in cc_details_prereqs.take_all_template_specializations() {
                if !seen.contains(&new_spec) {
                    next_worklist.push(new_spec);
                }
            }

            *rs_details += snippets.rs_details;
            specializations.insert(spec, snippets.main_api);
        }
        worklist = next_worklist;
    }

    GeneratedSpecializations { specializations, impls_cc_details }
}

fn formatted_items_in_crate<'db, 'tcx>(
    db: &'db BindingsGenerator<'tcx>,
) -> impl Iterator<Item = FormattedItem<'db, 'tcx>> {
    let tcx = db.tcx();
    let defs_in_crate = db.public_paths_by_def_id(db.source_crate_num());
    defs_in_crate
        .def_ids()
        .filter_map(|def_id| {
            if crubit_attr::get_attrs(tcx, def_id).unwrap().specializes_cpp_type {
                return None;
            }
            let mut snippets = None;
            let canonical_name = db.symbol_canonical_name(def_id).ok()?;
            let aliases = if canonical_name.krate_num == db.source_crate_num() {
                // We only want to call `generate_item` on DefIds from our source crate. External
                // crate DefIds might appear in this map if our crate re-exports them, but we don't
                // want to regenerate those definitions.
                generate_unsupported::error_scope!(db, def_id);
                let (api_snippets, aliases) = match db.generate_item(def_id) {
                    Ok(None) => return None,
                    Ok(Some(api_snippets)) => {
                        // Only generate aliases if we generate a definition.
                        (api_snippets.clone(), defs_in_crate.aliases(def_id).collect())
                    }
                    Err(err) => (
                        generate_unsupported_def(db, def_id, err.clone()).into_main_api(),
                        Vec::new(),
                    ),
                };
                snippets = Some(api_snippets);
                aliases
            } else {
                // An external crate's definition is only aliased, by each of our paths for it.
                defs_in_crate
                    .canonical(def_id)
                    .into_iter()
                    .chain(defs_in_crate.aliases(def_id))
                    .collect()
            };
            Some(FormattedItem {
                def_id,
                module_def_id: canonical_name.module_def_id,
                cpp_ns_path: &canonical_name.cpp_ns_path,
                snippets,
                aliases,
            })
        })
        .sorted_by_def_with(tcx, |item| item.def_id)
}

/// Key used to sort template specializations.
#[derive(Clone)]
struct NodeSortKey<'tcx> {
    tcx: TyCtxt<'tcx>,
    path_str: String,
    def_id: Option<DefId>,
}
impl<'tcx> NodeSortKey<'tcx> {
    fn from_def_id(tcx: TyCtxt<'tcx>, def_id: DefId) -> Self {
        NodeSortKey { tcx, path_str: tcx.def_path_str(def_id), def_id: Some(def_id) }
    }

    fn from_adt(tcx: TyCtxt<'tcx>, spec: &AdtTemplateSpecialization<'tcx>) -> Self {
        let ty = spec.self_ty_rs;
        Self {
            tcx,
            // Ty's Display implementation uses FmtPrinter to pretty print the type, so this will be
            // a reasonable representation of the underlying tree structure.
            path_str: ty.to_string(),
            def_id: ty.ty_adt_def().map(|adt| adt.did()),
        }
    }

    fn new(tcx: TyCtxt<'tcx>, spec: &TemplateSpecialization<'tcx>) -> Self {
        match spec {
            TemplateSpecialization::Adt(e) => Self::from_adt(tcx, e),
            TemplateSpecialization::TraitImpl(t) => Self::from_def_id(tcx, t.trait_impl),
            TemplateSpecialization::NegativeAutoTraitImpl(u) => {
                let trait_name = tcx.item_name(u.trait_id);
                // While other trait impls have a single `DefId` representing the particular
                // type-trait impl combination, auto trait impls do not have this, so we construct
                // a path string manually.
                let path_str = format!("{} as !{trait_name}", tcx.def_path_str(u.self_def_id));
                NodeSortKey { tcx, path_str, def_id: Some(u.self_def_id) }
            }
            TemplateSpecialization::StdHash(h) => {
                let path_str = format!("{} as std::hash::Hash", h.self_ty);
                let def_id = h.self_ty.ty_adt_def().map(|adt| adt.did());
                NodeSortKey { tcx, path_str, def_id }
            }
        }
    }
}
impl<'tcx> PartialEq for NodeSortKey<'tcx> {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}
impl<'tcx> Eq for NodeSortKey<'tcx> {}
impl<'tcx> PartialOrd for NodeSortKey<'tcx> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl<'tcx> Ord for NodeSortKey<'tcx> {
    fn cmp(&self, other: &Self) -> Ordering {
        self.path_str.cmp(&other.path_str).then_with(|| match (self.def_id, other.def_id) {
            (Some(lhs), Some(rhs)) => stable_def_id_cmp(self.tcx, lhs, rhs),
            (None, Some(_)) => Ordering::Less,
            (Some(_), None) => Ordering::Greater,
            (None, None) => Ordering::Equal,
        })
    }
}

/// The result of `generate_crate`.
enum GeneratedCrate<'tcx> {
    Bindings(BindingsTokens),
    /// The template specializations that need to be rejected, mapped to the reason why, because
    /// they would define the same C++ type as another specialization (see
    /// `find_colliding_specializations`).
    SpecializationCollisions(HashMap<Ty<'tcx>, arc_anyhow::Error>),
}

/// Formats all public items from the Rust crate being compiled, refusing to bind template
/// specializations that would define the same C++ type as another specialization used by the
/// crate (see `find_colliding_specializations`).
///
/// The collisions are all found at once, among the specializations used by the whole crate. If
/// there are any, the bindings are generated a second time, with a new database in which the
/// rejected specializations fail to format. That way, only the APIs that use them (e.g. a single
/// method, rather than the whole struct) are unsupported, and so are the specializations that
/// depend on them.
fn generate_crate_without_colliding_specializations(
    db: &BindingsGenerator,
) -> Result<BindingsTokens> {
    let collisions = match generate_crate(db)? {
        GeneratedCrate::Bindings(bindings) => return Ok(bindings),
        GeneratedCrate::SpecializationCollisions(collisions) => collisions,
    };
    let new_errors = collisions.values().map(|err| err.to_string()).collect();
    let db = new_database_rejecting_template_specializations(
        db,
        collisions,
        Rc::new(ReportOnlyNewErrors { errors: db.errors(), new_errors }),
        // Fatal errors don't depend on the rejected specializations, so they have all been
        // reported already.
        Rc::new(IgnoreFatalErrors),
    );
    match generate_crate(&db)? {
        GeneratedCrate::Bindings(bindings) => Ok(bindings),
        // Rejecting specializations only makes formatting fail, so the second generation only uses
        // specializations that the first one used, minus the rejected ones, and none of those
        // collide. So this can't happen, but if it did, fail rather than emit the collisions.
        GeneratedCrate::SpecializationCollisions(collisions) => {
            let mut messages: Vec<String> =
                collisions.values().map(|err| err.to_string()).collect();
            messages.sort();
            bail!(
                "Template specializations still collide after rejecting the colliding ones: {}",
                messages.join("; ")
            )
        }
    }
}

/// Reports only the errors caused by the rejected template specializations, when the bindings
/// are generated a second time by `generate_crate_without_colliding_specializations`. (All other
/// errors were already reported by the first generation.)
struct ReportOnlyNewErrors {
    errors: Rc<dyn ErrorReporting>,
    /// The messages of the new errors.
    new_errors: HashSet<String>,
}

impl ErrorReporting for ReportOnlyNewErrors {
    fn report(&self, error: &arc_anyhow::Error) {
        let root_cause = error.root_cause().to_string();
        if self.new_errors.iter().any(|new_error| root_cause.contains(new_error.as_str())) {
            self.errors.report(error);
        }
    }
    fn enter_item(&self, item: ItemName) -> Option<ItemName> {
        self.errors.enter_item(item)
    }
    fn assert_in_item(&self, item: ItemName) {
        self.errors.assert_in_item(item)
    }
    fn exit_item(&self, item: ItemName, replace_with: Option<ItemName>) {
        self.errors.exit_item(item, replace_with)
    }
    fn add_category(&self, category: Category) {
        self.errors.add_category(category)
    }
}

struct IgnoreFatalErrors;

impl ReportFatalError for IgnoreFatalErrors {
    fn report(&self, _msg: &str) {}
}

/// Finds the template specializations that would define the same C++ type as another
/// specialization used by the crate, but with a different spelling or layout (b/575916406).
///
/// For example, without the `option_references` feature, both `Option<&i32>` and
/// `Option<*const i32>` are `rs::Option<std::int32_t const*>` in C++ (the former is annotated as
/// `_Nonnull`, but that doesn't make it a different type), even though they have different
/// layouts. Their specializations have different include guards, so the generated header would
/// define the same specialization twice, and fail to compile. (And if their include guards were
/// the same, one of them would silently get the layout of the other.)
///
/// Of each group of colliding specializations, the first one (in `NodeSortKey` order) is kept,
/// and the others are returned, mapped to the reason why they're rejected. The keys are
/// `AdtTemplateSpecialization::self_ty_rs`.
fn find_colliding_specializations<'a, 'tcx: 'a>(
    db: &BindingsGenerator<'tcx>,
    specializations: impl IntoIterator<Item = &'a TemplateSpecialization<'tcx>>,
) -> HashMap<Ty<'tcx>, arc_anyhow::Error> {
    let tcx = db.tcx();
    let mut specializations_by_cc_type =
        BTreeMap::<String, Vec<&AdtTemplateSpecialization<'tcx>>>::new();
    for spec in specializations {
        if let TemplateSpecialization::Adt(adt_spec) = spec {
            let cc_type = cc_type_spelling(adt_spec.self_ty_cc.tokens.clone(), false);
            specializations_by_cc_type.entry(cc_type).or_default().push(adt_spec);
        }
    }

    let mut collisions = HashMap::new();
    for mut specs in specializations_by_cc_type.into_values() {
        if specs.len() < 2 {
            continue;
        }
        // Keep the first specialization in `NodeSortKey` order, and reject the others that would
        // define the same C++ type differently. Choosing by this order, rather than by the order
        // in which the specializations were found, keeps the choice deterministic. It's the order
        // of the Rust types' names, so e.g. `Option<&T>` is kept rather than `Option<*const T>`.
        specs.sort_by_cached_key(|spec| NodeSortKey::from_adt(tcx, spec));
        let (kept, others) = specs.split_first().expect("specs.len() >= 2");
        let kept_spelling = cc_type_spelling(kept.self_ty_cc.tokens.clone(), true);
        for spec in others {
            let is_same_layout = spec.layout.size() == kept.layout.size()
                && spec.layout.align().bytes() == kept.layout.align().bytes();
            if is_same_layout
                && cc_type_spelling(spec.self_ty_cc.tokens.clone(), true) == kept_spelling
            {
                // The specializations have the same include guard, so only one of them is defined,
                // and that is fine, because they have the same layout. (E.g. `Option<usize>` and
                // `Option<u64>`.)
                continue;
            }
            collisions.insert(spec.self_ty_rs, specialization_collision_error(db, spec, kept));
        }
    }
    collisions
}

fn specialization_collision_error<'tcx>(
    db: &BindingsGenerator<'tcx>,
    rejected: &AdtTemplateSpecialization<'tcx>,
    kept: &AdtTemplateSpecialization<'tcx>,
) -> arc_anyhow::Error {
    let tcx = db.tcx();
    let is_option_of_reference = |spec: &AdtTemplateSpecialization<'tcx>| {
        spec.is_option()
            && matches!(ty_kind(spec.self_ty_rs), ty::TyKind::Adt(_, args)
                if args.types().next().is_some_and(|some_ty| some_ty.is_ref()))
    };
    let hint = if (is_option_of_reference(rejected) || is_option_of_reference(kept))
        && !db
            .crate_features(db.source_crate_num())
            .contains(crubit_feature::CrubitFeature::OptionReferences)
    {
        ". Enabling the `option_references` Crubit feature makes `Option<&T>` a distinct C++ type, \
         `rs::Option<T const&>`"
    } else {
        ""
    };
    anyhow!(
        "`{}` can't be bound because it would have the same C++ type as `{}`, which is also used \
         by this crate (b/575916406){hint}",
        format_type::erase_all_regions(tcx, rejected.self_ty_rs),
        format_type::erase_all_regions(tcx, kept.self_ty_rs),
    )
}

/// Returns the spelling of the C++ type `tokens`, ignoring lifetime annotations, and also
/// ignoring nullability annotations unless `keep_nullability` is true.
///
/// Nullability annotations don't make two C++ types distinct, but they are part of the include
/// guards of template specializations.
fn cc_type_spelling(tokens: TokenStream, keep_nullability: bool) -> String {
    fn strip(tokens: TokenStream, keep_nullability: bool) -> TokenStream {
        let mut result = TokenStream::new();
        let mut tokens = tokens.into_iter().peekable();
        while let Some(token) = tokens.next() {
            match token {
                // Lifetime annotations: `$a`, `$static`, or `$(name)`.
                TokenTree::Punct(punct) if punct.as_char() == '$' => {
                    if matches!(tokens.peek(), Some(TokenTree::Ident(_) | TokenTree::Group(_))) {
                        tokens.next();
                    }
                }
                TokenTree::Ident(ident)
                    if !keep_nullability
                        && [
                            "crubit_nonnull",
                            "crubit_nullable",
                            "_Nonnull",
                            "_Nullable",
                            "_Null_unspecified",
                        ]
                        .iter()
                        .any(|annotation| ident == annotation) => {}
                TokenTree::Group(group) => {
                    let mut new_group = proc_macro2::Group::new(
                        group.delimiter(),
                        strip(group.stream(), keep_nullability),
                    );
                    new_group.set_span(group.span());
                    result.extend([TokenTree::Group(new_group)]);
                }
                token => result.extend([token]),
            }
        }
        result
    }
    strip(tokens, keep_nullability).to_string()
}

/// Formats all public items from the Rust crate being compiled.
fn generate_crate<'tcx>(db: &BindingsGenerator<'tcx>) -> Result<GeneratedCrate<'tcx>> {
    struct CcDetails<'db> {
        namespace_def_id: Option<DefId>,
        namespace: Cow<'db, NamespaceQualifier>,
        tokens: TokenStream,
    }
    impl<'db> CcDetails<'db> {
        fn new(
            namespace_def_id: Option<DefId>,
            namespace: Cow<'db, NamespaceQualifier>,
            tokens: TokenStream,
        ) -> Self {
            Self { namespace_def_id, namespace, tokens }
        }
    }
    let mut cc_details_prereqs = CcPrerequisites::default();
    let mut cc_details: Vec<CcDetails<'_>> = vec![];
    // Shorthand aliases for prelude items (e.g. `rs::String`) emitted in the parent of the
    // crate's top-level namespace. Only emitted when that parent is not the global namespace.
    let mut parent_ns_aliases: Vec<CcDetails<'_>> = vec![];
    let cpp_top_level_ns: Vec<Rc<str>> = format_top_level_ns_for_crate(db, db.source_crate_num())
        .iter()
        .map(|sym| Rc::from(sym.as_str()))
        .collect();
    let mut rs_details = RsSnippet::default();
    let mut main_apis = HashMap::<DefId, CcSnippet<'tcx>>::new();
    for item in formatted_items_in_crate(db) {
        let def_id = item.def_id;
        generate_unsupported::error_scope!(db, def_id);
        // We delay handling aliases until after sorting by def id to ensure they are emitted in a
        // deterministic order, same as the main api definitions. This is important for caching and
        // testing.
        item.aliases.into_iter().for_each(|alias| {
            let using_snippets = alias_cc_name(db, alias)
                .and_then(|cc_alias_name| generate_using(db, &alias.name, cc_alias_name, def_id))
                .unwrap_or_else(|err| generate_unsupported_def(db, def_id, err));
            cc_details.push(CcDetails::new(
                Some(alias.module_def_id),
                Cow::Owned(alias.to_namespace_qualifier(db)),
                using_snippets.into_tokens(&mut cc_details_prereqs),
            ));
        });
        let Some(api_snippets) = item.snippets else {
            continue;
        };
        let old_item = main_apis.insert(def_id, api_snippets.main_api);
        assert!(old_item.is_none(), "Duplicated key: {}", db.tcx().def_path_str(def_id));

        if cpp_top_level_ns.len() >= 2
            && let Some(alias_name) = prelude_parent_ns_alias(db, def_id)
        {
            let using_snippets = generate_using(db, &alias_name, alias_name, def_id)
                .unwrap_or_else(|err| generate_unsupported_def(db, def_id, err));
            let use_leading_colons = db
                .crate_features(def_id.krate)
                .contains(crubit_feature::CrubitFeature::LeadingColonsForCppType);
            parent_ns_aliases.push(CcDetails::new(
                None,
                std::borrow::Cow::Owned(NamespaceQualifier::new(
                    cpp_top_level_ns[..cpp_top_level_ns.len() - 1].iter().cloned(),
                    use_leading_colons,
                )),
                using_snippets.into_tokens(&mut cc_details_prereqs),
            ));
        }

        // `cc_details` don't participate in the toposort, because
        // `CcPrerequisites::defs` always use `main_api` as the predecessor
        // - `chain`ing `cc_details` after `ordered_main_apis` trivially
        // meets the prerequisites.
        cc_details.push(CcDetails::new(
            Some(item.module_def_id),
            Cow::Borrowed(item.cpp_ns_path),
            api_snippets.cc_details.into_tokens(&mut cc_details_prereqs),
        ));
        rs_details += api_snippets.rs_details;
    }

    let mut worklist: Vec<_> = cc_details_prereqs
        .take_all_template_specializations()
        .chain(
            main_apis.values().flat_map(|api| api.prereqs.all_template_specializations().cloned()),
        )
        .collect();
    append_trait_impls(db, &mut worklist);

    let GeneratedSpecializations { mut specializations, impls_cc_details } =
        generate_specializations_fixpoint(db, worklist, &mut cc_details_prereqs, &mut rs_details);

    let collisions = find_colliding_specializations(db, specializations.keys());
    if !collisions.is_empty() {
        return Ok(GeneratedCrate::SpecializationCollisions(collisions));
    }

    // Find the order of `main_apis` that 1) meets the requirements of
    // `CcPrerequisites::defs` and 2) makes a best effort attempt to keep the
    // `main_apis` in the same order as the source order of the Rust APIs.
    let tcx = db.tcx();

    #[derive(Debug, Clone, PartialEq, Eq, Hash)]
    enum Node<'tcx> {
        Def(DefId),
        Specialization(TemplateSpecialization<'tcx>),
    }
    let ordered_ids = {
        let toposort::TopoSortResult { ordered: ordered_ids, failed: failed_ids } = {
            let nodes = main_apis
                .keys()
                .copied()
                .map(Node::Def)
                .chain(specializations.keys().cloned().map(Node::Specialization));
            let deps = main_apis
                .iter()
                .map(|(successor, main_api)| (Node::Def(*successor), main_api))
                .chain(
                    specializations
                        .iter()
                        .map(|(spec, main_api)| (Node::Specialization(spec.clone()), main_api)),
                )
                .flat_map(|(successor, main_api)| {
                    let successor_clone = successor.clone();
                    let predecessors = main_api
                        .prereqs
                        .defs
                        .iter()
                        .copied()
                        // Only consider `pre`s that we're currently generating APIs for.
                        .filter(|pre| main_apis.contains_key(pre))
                        .map(Node::Def)
                        .chain(
                            main_api
                                .prereqs
                                .template_specializations
                                .iter()
                                .cloned()
                                .map(Node::Specialization),
                        )
                        .filter(move |pre| pre != &successor_clone);
                    predecessors.map(move |predecessor| toposort::Dependency {
                        predecessor,
                        successor: successor.clone(),
                    })
                })
                .collect::<Vec<_>>();

            let spec_keys: HashMap<&TemplateSpecialization<'_>, NodeSortKey<'_>> =
                specializations.keys().map(|spec| (spec, NodeSortKey::new(tcx, spec))).collect();

            toposort::toposort(nodes, deps, move |lhs_id, rhs_id| {
                match (lhs_id, rhs_id) {
                    (Node::Def(lhs_id), Node::Def(rhs_id)) => {
                        stable_def_id_cmp(tcx, *lhs_id, *rhs_id)
                    }
                    // Prefer to emit specializations after defs.
                    (Node::Specialization(left), Node::Specialization(right)) => {
                        spec_keys[left].cmp(&spec_keys[right])
                    }
                    (Node::Def(_), Node::Specialization(_)) => Ordering::Less,
                    (Node::Specialization(_), Node::Def(_)) => Ordering::Greater,
                }
            })
        };
        assert_eq!(
            0,
            failed_ids.len(),
            "There are no known scenarios where CcPrerequisites::defs can form \
                    a dependency cycle. These `Node`s form an unexpected cycle: {}",
            failed_ids.into_iter().map(|id| format!("{:?}", id)).join(",")
        );
        ordered_ids
    };

    // Destructure/rebuild `main_apis` (in the same order as `ordered_ids`) into
    // `includes`, and `ordered_cc` (mixing in `fwd_decls` and `cc_details`).
    let (includes, ordered_cc) = {
        let mut already_declared: HashSet<DefId> = HashSet::new();
        let mut fwd_decls: HashSet<DefId> = HashSet::new();
        let mut includes = cc_details_prereqs.includes;
        let mut ordered_main_apis: Vec<(Node, TokenStream)> = Vec::new();
        for node in ordered_ids.into_iter() {
            let CcSnippet {
                tokens: cc_tokens,
                prereqs:
                    CcPrerequisites {
                        includes: mut inner_includes,
                        fwd_decls: inner_fwd_decls,
                        .. // `defs` and `specializations` have already been utilized by `toposort` above
                    },
            } = match &node {
                Node::Def(def_id) => main_apis.remove(def_id).unwrap(),
                Node::Specialization(spec) => specializations.remove(spec).unwrap(),
            };
            fwd_decls.extend(inner_fwd_decls.difference(&already_declared).copied());
            already_declared.extend(inner_fwd_decls);
            if let Node::Def(def_id) = &node {
                already_declared.insert(*def_id);
            }
            includes.append(&mut inner_includes);
            ordered_main_apis.push((node, cc_tokens));
        }

        let fwd_decls = fwd_decls
            .into_iter()
            .sorted_by_def(tcx)
            .map(|def_id| (Node::Def(def_id), generate_fwd_decl(db, def_id)));

        // The first item of the tuple here is the DefId of the namespace.
        let ordered_cc: Vec<(Option<DefId>, NamespaceQualifier, TokenStream)> = fwd_decls
            .into_iter()
            .chain(ordered_main_apis)
            .map(|(node, tokens)| match node {
                Node::Def(def_id) => {
                    let canonical_name = db.symbol_canonical_name(def_id).unwrap_or_else(|err| {
                        panic!(
                            "Exported item {} should have a canonical name: {err}",
                            tcx.def_path_str(def_id),
                        )
                    });
                    (
                        Some(canonical_name.module_def_id),
                        canonical_name.cpp_ns_qualifier(db),
                        tokens,
                    )
                }
                // Place specializations in their enclosing namespace so consecutive ones coalesce.
                Node::Specialization(spec) => {
                    let use_leading_colons = db
                        .crate_features(db.source_crate_num())
                        .contains(crubit_feature::CrubitFeature::LeadingColonsForCppType);
                    let ns = generate_template_specialization::specialization_namespace(&spec)
                        .map(Rc::<str>::from);
                    (None, NamespaceQualifier::new(ns, use_leading_colons), tokens)
                }
            })
            .chain(cc_details.into_iter().map(|details| {
                let use_leading_colons = db
                    .crate_features(db.source_crate_num())
                    .contains(crubit_feature::CrubitFeature::LeadingColonsForCppType);
                let mut namespaces =
                    Vec::with_capacity(cpp_top_level_ns.len() + details.namespace.namespaces.len());
                namespaces.extend_from_slice(&cpp_top_level_ns);
                match details.namespace {
                    Cow::Borrowed(ns) => namespaces.extend_from_slice(&ns.namespaces),
                    Cow::Owned(ns) => namespaces.extend(ns.namespaces),
                }
                (
                    details.namespace_def_id,
                    NamespaceQualifier::new(namespaces, use_leading_colons),
                    details.tokens,
                )
            }))
            // `parent_ns_aliases` already carry their absolute namespace, so they are not
            // prefixed with `cpp_top_level_ns`.
            .chain(parent_ns_aliases.into_iter().map(|details| {
                (details.namespace_def_id, details.namespace.into_owned(), details.tokens)
            }))
            .collect_vec();

        (includes, ordered_cc)
    };

    // Generate top-level elements of the C++ header file.
    let cc_api = {
        let includes = format_cc_includes(&includes);
        let ordered_cc = format_namespace_bound_cc_tokens(ordered_cc, tcx);
        quote! {
            #includes
            __NEWLINE__ __NEWLINE__
            __HASH_TOKEN__ pragma clang assume_nonnull begin __NEWLINE__ __NEWLINE__
            #ordered_cc
            __NEWLINE__
            #(#impls_cc_details)__NEWLINE__*
            __NEWLINE__
            __HASH_TOKEN__ pragma clang assume_nonnull end __NEWLINE__ __NEWLINE__
        }
    };

    let mut extern_c_decls = BTreeSet::new();
    let mut cc_api_impl = rs_details.into_tokens(&mut extern_c_decls);
    let mut decls = quote! {};
    for ExternCDecl { decl, .. } in extern_c_decls.into_iter() {
        decls.extend(decl);
    }

    if !decls.is_empty() {
        cc_api_impl = quote! {
            #cc_api_impl

           unsafe extern "C" {
               #decls
           }
        };
    }

    Ok(GeneratedCrate::Bindings(BindingsTokens { cc_api, cc_api_impl }))
}

pub use generate_unsupported::error_scope;
