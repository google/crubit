// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

extern crate rustc_middle;
extern crate rustc_span;

use crate::adt_core_bindings::{AdtCoreBindings, CopyCodegenStyle, MoveCodegenStyle};
use crate::code_snippet::{
    AdtTemplateSpecialization, ApiSnippets, CcSnippet, CrubitAbiTypeWithCcPrereqs, FormattedCcType,
};
use crate::fully_qualified_name::{
    CratePublicPaths, ExportedPath, FullyQualifiedName, MergedPublicPaths, UnqualifiedName,
};
use crate::include_guard::IncludeGuard;
use crate::ty_category::TyCategory;
use crate::type_location::TypeLocation;
use crate::{GenericArgs, StaticMethodMode};
use arc_anyhow::Result;
use code_gen_utils::{CcInclude, CommonTokens};
use dyn_format::Format;

pub struct RefTraitImpls {
    pub by_adt: HashMap<DefId, Vec<(usize, DefId)>>,
    pub by_tuple_arity: HashMap<usize, Vec<(usize, DefId)>>,
    pub alias_fallback: Vec<(usize, DefId)>,
    pub other: Vec<(usize, DefId)>,
}

use error_report::{ErrorReporting, ReportFatalError};
use proc_macro2::{Ident, TokenStream};
use rustc_middle::ty::{Ty, TyCtxt};
use rustc_span::def_id::{CrateNum, DefId};
use rustc_span::Symbol;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::rc::Rc;

/// A specialization of a C++ type.
///
/// For example, `std::vector<int>` and `std::vector<double>` are two different
/// specializations of the `std::vector` type.
pub struct CppTypeSpecialization<'tcx> {
    /// The `DefId` of the type alias that defines the specialization.
    pub def_id: DefId,
    /// The Rust type that the specialization is for.
    pub ty: Ty<'tcx>,
    /// The C++ spelling of the type.
    pub cpp_type: Rc<str>,
    /// The include paths of the type, if required.
    pub include_paths: Vec<Rc<str>>,
}

memoized::query_group! {
  pub struct BindingsGenerator<'tcx> {
      #[input]
      /// Compilation context for the crate that the bindings should be generated
      /// for.
      fn tcx(&self) -> TyCtxt<'tcx>;

      #[input]
      #[return_ref]
      /// Name of the `extern` crate that bindings should be generated for.
      /// If `None`, bindings will be generated for the crate currently being compiled.
      fn source_crate_name(&self) -> Option<&str>;

      #[input]
      #[return_ref]
      /// Format specifier for `#include` Crubit C++ support library headers,
      /// using `{header}` as the place holder.  Example:
      /// `<crubit/support/{header}>` results in `#include
      /// <crubit/support/hdr.h>`.
      fn crubit_support_path_format(&self) -> &Format<1>;

      #[input]
      #[return_ref]
      /// Format specifier for path cross-references in "Generated from" comments.
      ///
      /// Inputs are `{path}` and `{line}` respectively.
      fn crubit_debug_path_format(&self) -> Option<&Format<2>>;

      #[input]
      /// The default features enabled on all crates, if not present in `crate_name_to_features`.
      fn default_features(&self) -> flagset::FlagSet<crubit_feature::CrubitFeature>;

      #[input]
      /// Feature flag enabling Kythe annotations
      fn kythe_annotations(&self) -> bool;

      #[input]
      /// Rollout flag: more correct definition of ABI compatibility. See b/539569491.
      fn portable_abi_compatible(&self) -> bool;

      #[input]
      /// Feature flag for rmeta commandline interface.
      fn enable_rmeta_interface(&self) -> bool;

      #[input]
      #[return_ref]
      /// A map from a crate name to the include paths of the corresponding C++
      /// headers This is used when formatting a type exported from another
      /// crate.
      // TODO(b/271857814): A crate name might not be globally unique - the key needs to also cover
      // a "hash" of the crate version and compilation flags.
      fn crate_name_to_include_paths(&self) -> &HashMap<Rc<str>, Vec<CcInclude>>;

      #[input]
      #[return_ref]
      /// A map from a crate name to the features enabled on that crate. The special name `self`
      /// refers to the current crate.
      // TODO(b/271857814): A crate name might not be globally unique - the key needs to also cover
      // a "hash" of the crate version and compilation flags.
      fn crate_name_to_features(&self) -> &HashMap<Rc<str>, flagset::FlagSet<crubit_feature::CrubitFeature>>;

      #[input]
      #[return_ref]
      /// A map from a crate name to the top-level namespace of the C++ bindings. The special name
      /// `self` refers to the current crate.
      fn crate_name_to_namespace(&self) -> &HashMap<Rc<str>, Rc<str>>;

      #[input]
      #[return_ref]
      fn crate_renames(&self) -> &HashMap<Rc<str>, Rc<str>>;

      #[input]
      /// Error collector for generating reports of errors encountered during the generation of bindings.
      fn errors(&self) -> Rc<dyn ErrorReporting>;

      #[input]
      /// A collection of errors that should cause bindings generation to fail.
      ///
      /// These errors should be issued only in response to misusage of Crubit itself, such as
      /// incorrect use of Crubit-specific annotations.
      fn fatal_errors(&self) -> Rc<dyn ReportFatalError>;

      #[input]
      fn is_golden_test(&self) -> bool;

      #[input]
      #[return_ref]
      fn h_out_include_guard(&self) -> &IncludeGuard;

      #[input]
      #[return_ref]
      fn ignore_symbols_from_files(&self) -> &HashSet<PathBuf>;

      #[input]
      #[return_ref]
      /// Template specializations that must not receive bindings, mapped to the reason why.
      ///
      /// The keys are `AdtTemplateSpecialization::self_ty_rs`. This is used to avoid emitting two
      /// specializations that define the same C++ type (b/575916406).
      fn rejected_template_specializations(&self) -> &HashMap<Ty<'tcx>, arc_anyhow::Error>;

      #[input]
      #[return_ref]
      /// Returns the set of common tokens.
      ///
      /// Implementation: common/code_gen_utils.rs?q=function:new+class:CommonTokens
      fn tokens(&self) -> &CommonTokens;

      #[input]
      #[return_ref]
      /// A map from the path of each `--extern` rmeta/rlib to the crate name it was passed under.
      /// With label-encoded dependency names, this name differs from the crate's own
      /// `#![crate_name]` and is the key used in `crate_name_to_*` maps.
      fn extern_crate_names(&self) -> &HashMap<PathBuf, Rc<str>>;

      /// The name `krate` was imported under on the command line (see `extern_crate_names`),
      /// falling back to the crate's own name.
      ///
      /// Implementation: cc_bindings_from_rs/generate_bindings/lib.rs?q=function:imported_crate_name
      fn imported_crate_name(&self, krate: CrateNum) -> rustc_span::Symbol;

      #[return_ref]
      /// Computes all specializations specified in the crate.
      ///
      /// Implementation: cc_bindings_from_rs/generate_bindings/lib.rs?q=function:specializations
      fn specializations(&self) -> &[CppTypeSpecialization<'tcx>];

      #[return_ref]
      /// Pre-index `&T` operator trait impls by referent type to avoid iterating over all blanket impls.
      fn ref_trait_impls_by_referent(&self, trait_def_id: DefId) -> &RefTraitImpls;

      /// The `CrateNum` of the crate that the bindings should be generated for.
      /// This will be `LOCAL_CRATE` if no `source_crate_name` was provided.
      fn source_crate_num(&self) -> CrateNum;

#[return_ref]
      /// Returns the list of traits that should appear in the generated bindings.
      ///
      /// Implementation: cc_bindings_from_rs/generate_bindings/lib.rs?q=function:supported_traits
      fn supported_traits(&self) -> &[DefId];

      #[return_ref]
      /// Computes the unqualified name of the symbol identified by `def_id`.
      ///
      /// Implementation: cc_bindings_from_rs/generate_bindings/lib.rs?q=function:symbol_unqualified_name
      fn symbol_unqualified_name(&self, def_id: DefId) -> Option<&UnqualifiedName>;

      #[return_ref]
      /// Computes the canonical name of the symbol identified by `def_id`. For most cases, this
      /// will be the fully qualified path to the definition `def_id` references. However, some
      /// definitions are private and may not be referenced by the path they are defined at. This
      /// will pick a path that can be referenced publicly and treat it as the canonical name for
      /// that definition. For example, if we have a rust module:
      /// ```
      /// pub mod foo {
      ///   mod private {
      ///     pub struct Bar {
      ///       pub x: i32,
      ///     }
      ///   }
      ///   pub use private::Bar;
      /// }
      /// pub use foo::*;
      /// ```
      /// Bar's defining path `foo::private::Bar` is not publicly visible, but it can be referenced
      /// at either `Bar` or `foo::Bar` due to our `use` statements. This method would give `Bar`
      /// the canonical name `foo::Bar`, preferring the more specific of our two available paths.
      ///
      /// If no canonical name can be determined, an error is returned. This will occur when our
      /// `def_id` has no publicly visible paths, for example.
      ///
      /// Implementation: cc_bindings_from_rs/generate_bindings/lib.rs?q=function:symbol_canonical_name
      fn symbol_canonical_name(&self, def_id: DefId) -> Result<&FullyQualifiedName>;

      #[return_ref]
      /// Computes a mapping from a `DefId` to a list of public paths that reference it in a given
      /// crate. This accounts for `use` statements that reexport, and optionally alias, the same
      /// DefId. This will not account for paths available in the entire forest of crates, unlike
      /// visible_parent_map(), strictly those within the provided crate.
      ///
      /// Implementation: cc_bindings_from_rs/generate_bindings/lib.rs?q=function:public_paths_by_def_id
      fn public_paths_by_def_id(&self, crate_num: CrateNum) -> &CratePublicPaths;

      #[return_ref]
      /// Computes a mapping from a `DefId` to a list of public paths that reference it in the
      /// crate graph. Paths are only considered if they are from the source crate or they have a
      /// `--crate-header` specifying their bindings. Usually, this will mean the current crate and
      /// direct dependencies.
      ///
      /// Paths from the crate that defines a definition are preferred for the canonical path. A
      /// re-export of a definition will only be used if the defining crate has no paths.
      ///
      /// Implementation: cc_bindings_from_rs/generate_bindings/lib.rs?q=function:all_public_paths_by_def_id
      fn all_public_paths_by_def_id(&self) -> &MergedPublicPaths;

      #[return_ref]
      /// The C++ names of the `using` aliases of the source crate that cannot be declared under
      /// their own C++ name, or the reason such an alias has no name.
      ///
      /// Rust lets a type share its name with a function, constant or module of the same module,
      /// and C++ does not, so an alias whose name is taken in its C++ namespace gets another name
      /// here. A path that is not in the map keeps the C++ name it has on its own.
      ///
      /// Implementation: cc_bindings_from_rs/generate_bindings/lib.rs?q=function:cc_alias_names
      fn cc_alias_names(&self) -> &HashMap<ExportedPath, Result<Symbol>>;

      #[return_ref]
      /// Maps a module path within `krate` (e.g. `["outer", "naming_conflict"]`) to the C++
      /// namespace identifier for its final segment when it must be renamed to avoid colliding
      /// with a sibling item or module in the same C++ namespace (b/486962971).
      ///
      /// Modules without a conflict are omitted from the map and use their default C++ namespace
      /// name (`rename_clang_builtin_macros` followed by `unkeyword_cpp_ident`).
      ///
      /// Implementation: cc_bindings_from_rs/generate_bindings/lib.rs?q=function:renamed_mod_segments
      fn renamed_mod_segments(&self, krate: CrateNum) -> &HashMap<Vec<Symbol>, Rc<str>>;
      /// Finds the `DefId` of a public item by its name in the given crate.
      ///
      /// Implementation: cc_bindings_from_rs/generate_bindings/lib.rs?q=function:def_id_by_symbol
      fn def_id_by_symbol(&self, crate_num: CrateNum, name: Symbol) -> Option<DefId>;

      #[return_ref]
      /// Formats a C++ identifier, if possible.
      ///
      /// Implementation: cc_bindings_from_rs/generate_bindings/format_type.rs?q=function:format_cc_ident_symbol
      fn format_cc_ident(&self, ident: Symbol) -> Result<&Ident>;

      #[return_ref]
      /// Formats the top-level namespace for the given crate, e.g. as `self::foo`, or
      /// `somecrate::foo`.
      ///
      /// Implementation: cc_bindings_from_rs/generate_bindings/format_type.rs?q=function:format_top_level_ns_for_crate
      fn format_top_level_ns_for_crate(&self, krate: CrateNum) -> &[Symbol];

      #[return_ref]
      /// Formats `ty` into a `FormattedCcType` carrying its C++ `CcSnippet` and whether the
      /// resulting C++ type is a top-level pointer.
      ///
      /// Implementation: cc_bindings_from_rs/generate_bindings/format_type.rs?q=function:format_cc_type
      fn format_cc_type(
          &self,
          ty: Ty<'tcx>,
          location: TypeLocation,
      ) -> Result<&FormattedCcType<'tcx>>;

      #[return_ref]
      /// Formats `ty` into a `CcSnippet` that represents how the type should be
      /// spelled in a C++ declaration of a function parameter or field.
      ///
      /// Implementation: cc_bindings_from_rs/generate_bindings/format_type.rs?q=function:format_ty_for_rs
      fn format_ty_for_rs(
          &self,
          ty: Ty<'tcx>
      ) -> Result<&TokenStream>;

      /// Returns the `DefId` of the `cc_std::std::SupportsNullable` trait, or `None` if the
      /// support crate is not loaded.
      ///
      /// Implementation: cc_bindings_from_rs/generate_bindings/format_type.rs?q=function:supports_nullable_trait_id
      fn supports_nullable_trait_id(&self) -> Result<Option<DefId>>;

      /// Returns the `DefId` of the `operator::Delete` trait, if present in the crate graph.
      ///
      /// Implementation: cc_bindings_from_rs/generate_bindings/format_type.rs?q=function:delete_trait_id
      fn delete_trait_id(&self) -> Option<DefId>;

      /// Returns the `DefId` of the `::protobuf::Message` trait, if present in the crate graph.
      ///
      /// Implementation: cc_bindings_from_rs/generate_bindings/format_type.rs?q=function:proto_message_trait_id
      fn proto_message_trait_id(&self) -> Option<DefId>;

      /// Returns true if the type implements the `::protobuf::Message` trait.
      ///
      /// Implementation: cc_bindings_from_rs/generate_bindings/format_type.rs?q=function:is_proto_message
      fn is_proto_message(&self, ty: Ty<'tcx>) -> bool;

      /// Returns true if the type has a default constructor.
      ///
      /// Implementation: cc_bindings_from_rs/generate_bindings/lib.rs?q=function:has_default_ctor
      fn has_default_ctor(&self, self_ty: Ty<'tcx>) -> bool;

      /// If we were to generate a C++ copy constructor and assignment operator for a Rust-originating
      /// type, how would we do it?
      ///
      /// Implementation: cc_bindings_from_rs/generate_bindings/lib.rs?q=function:copy_ctor_and_assignment_operator_codegen_style
      fn copy_ctor_and_assignment_operator_codegen_style(
          &self,
          self_ty: Ty<'tcx>,
      ) -> Option<CopyCodegenStyle>;

      /// If we were to generate a C++ move constructor and assignment operator for a Rust-originating
      /// type, how would we do it?
      ///
      /// Implementation: cc_bindings_from_rs/generate_bindings/lib.rs?q=function:move_ctor_and_assignment_operator_codegen_style
      fn move_ctor_and_assignment_operator_codegen_style(
          &self,
          self_ty: Ty<'tcx>,
      ) -> Option<MoveCodegenStyle>;

      /// Returns true if the type is move-constructible in C++.
      ///
      /// For imported C++ types (types annotated with `CRUBIT_ANNOTATE: cpp_type=...`),
      /// this inspects `CRUBIT_ANNOTATE: cpp_move_constructible=` emitted by `rs_bindings_from_cc`.
      ///
      /// For Rust types, this checks if Crubit can generate move operations for it via
      /// `move_ctor_and_assignment_operator_codegen_style`.
      ///
      /// Implementation: cc_bindings_from_rs/generate_bindings/lib.rs?q=function:is_cpp_move_constructible
      fn is_cpp_move_constructible(&self, ty: Ty<'tcx>) -> bool;

      /// Returns true if the type is a C++20 literal type with a `constexpr` move constructor, so
      /// a `constexpr` C++ constructor can take it by value and move-initialize a member with it.
      ///
      /// Implementation: cc_bindings_from_rs/generate_bindings/lib.rs?q=function:is_cpp_constexpr_move_constructible
      fn is_cpp_constexpr_move_constructible(&self, ty: Ty<'tcx>) -> bool;

      /// Returns true if `ty` can be safely relocated in memory via bitwise `memcpy` in C++
      /// (i.e. it does not contain inline any C++ type that is `!Unpin` and not
      /// `derive_rust_movable`, such as polymorphic dynamic classes or `std::string`).
      ///
      /// Implementation: cc_bindings_from_rs/generate_bindings/lib.rs?q=function:is_bitwise_relocatable
      fn is_bitwise_relocatable(&self, ty: Ty<'tcx>) -> bool;

      #[return_ref]
      /// Generates bindings for a HIR item idenfied by `def_id`.  Returns `None` if
      /// the item can be ignored. Returns an `Err` if the bindings could not be
      /// generated.
      ///
      /// Will panic if `def_id` is invalid (i.e. doesn't identify a HIR item).
      ///
      /// Implementation: cc_bindings_from_rs/generate_bindings/lib.rs?q=function:generate_item
      fn generate_item(&self, def_id: DefId) -> Result<Option<&ApiSnippets<'tcx>>>;

      #[return_ref]
      /// Generates bindings for a function with the given `local_def_id`.
      ///
      /// Will panic if `local_def_id`
      /// - is invalid
      /// - doesn't identify a function
      ///
      /// Implementation: cc_bindings_from_rs/generate_bindings/generate_function.rs?q=function:generate_function
      fn generate_function(&self, def_id: DefId, generic_args: Option<GenericArgs<'tcx>>, method_name_override: Option<&'static str>, static_method_mode: StaticMethodMode) -> Result<&ApiSnippets<'tcx>>;

      #[return_ref]
      /// Generates the bindings for the core of an algebraic data type (an ADT - a
      /// struct, an enum, or a union) represented by `def_id`.
      ///
      /// The "core" means things that are necessary for a successful binding (e.g.
      /// inability to generate a correct C++ destructor means that the ADT cannot
      /// have any bindings).  "core" excludes things that are A) infallible (e.g.
      /// struct or union fields which can always be translated into private, opaque
      /// blobs of bytes) or B) optional (e.g. a problematic instance method
      /// can just be ignored, unlike a problematic destructor).  The split between
      /// fallible "core" and non-fallible "rest" is motivated by the need to avoid
      /// cycles / infinite recursion (e.g. when processing fields that refer back to
      /// the struct type, possible with an indirection of a pointer).
      ///
      /// `generate_adt_core` is used both to 1) generate bindings for the core of an
      /// ADT, and 2) check if formatting would have succeeded (e.g. when called from
      /// `format_ty`).  The 2nd case is needed for ADTs defined in any crate.
      fn generate_adt_core(&self, def_id: DefId) -> Result<&AdtCoreBindings<'tcx>>;

      #[return_ref]
      fn crubit_abi_type_from_ty(&self, ty: Ty<'tcx>) -> Result<&CrubitAbiTypeWithCcPrereqs<'tcx>>;

      #[return_ref]
      /// Gathers all  `From` trait impls for the current crate and provides a mapping from the
      /// argument type to the impl. This is useful for determining `From` impls of ADTs where the
      /// ADT appears as an argument rather than a self type (i.e. `impl From<Adt> for i32`).
      ///
      /// It could make sense to expand this functionality to other single argument traits, but
      /// there are open design questions if we want to support _any_ trait. How do we map from a
      /// list of arguments to an implementation? For more complicated use cases it's probably
      /// better to evoke the trait solver directly rather than going through this mapping. For that
      /// reason, this function is currently limited to `From` specifically.
      ///
      /// Implementation: cc_bindings_from_rs/generate_bindings/generate_struct_and_union.rs?q=function:from_trait_impls_by_argument
      fn from_trait_impls_by_argument(&self, crate_num: CrateNum) -> &HashMap<DefId, Vec<DefId>>;


      #[return_ref]
      /// Gathers all `Into` trail impls for the current crate and provides a mapping from
      /// the destination type to the impl.
      /// This is useful for discovering impls that convert from a given type.
      ///
      /// Implementation: cc_bindings_from_rs/generate_bindings/generate_struct_and_union.rs?q=function:into_trait_impls_by_destination
      fn into_trait_impls_by_destination(&self, crate_num: CrateNum) -> &HashMap<DefId, Vec<DefId>>;

      /// Given a function identified by `fn_def_id` (generic or non-generic) tries to return
      /// the generic arguments that should be used in the generated Crubit bindings.
      /// Fails if any of the generic parameters cannot be replaced with a concrete type.
      fn get_generic_args(&self, fn_def_id: DefId) -> Result<GenericArgs<'tcx>>;

      #[return_ref]
      /// Single location-independent classification of a Rust `Ty` (without parsing C++ template
      /// specializations).
      ///
      /// Implementation: cc_bindings_from_rs/generate_bindings/query_compiler.rs?q=function:classify_ty
      fn classify_ty(&self, ty: Ty<'tcx>) -> &TyCategory<'tcx>;

      #[return_ref]
      /// Returns the C++ [`AdtTemplateSpecialization`] for `ty`, parsing it once per normalized
      /// `'static`-region type. This is the only way to obtain a template specialization; it
      /// succeeds only for types whose [`classify_ty`] result is [`TyCategory::Specialized`] and
      /// whose specialization parsing succeeds.
      ///
      /// Implementation: cc_bindings_from_rs/generate_bindings/generate_template_specialization.rs?q=function:template_specialization
      fn template_specialization(&self, ty: Ty<'tcx>) -> Result<&AdtTemplateSpecialization<'tcx>>;

      /// Checks if `self_ty` implements `trait_id` with empty generic arguments.
      fn does_type_implement_trait(&self, self_ty: Ty<'tcx>, trait_id: DefId) -> bool;

      /// Memoized backing query for `does_impl_apply`; callers should use the fast-rejecting
      /// wrapper in `generate_struct_and_union` so non-unifying impls do not populate the
      /// memoization table.
      fn does_impl_apply_memoized(&self, impl_id: DefId, target_ty: Ty<'tcx>) -> Option<GenericArgs<'tcx>>;

      /// Memoized backing query for `does_trait_impl_apply_by_first_arg`; callers should use the
      /// fast-rejecting wrapper in `generate_struct_and_union` so non-unifying impls do not
      /// populate the memoization table.
      fn does_trait_impl_apply_by_first_arg_memoized(&self, impl_id: DefId, target_ty: Ty<'tcx>) -> Option<GenericArgs<'tcx>>;

      /// Returns whether `ty` can be made layout-compatible in C++ bindings.
      ///
      /// Implementation: cc_bindings_from_rs/generate_bindings/format_type.rs?q=function:can_be_made_layout_compatible
      fn can_be_made_layout_compatible(&self, ty: Ty<'tcx>) -> Result<bool>;

  }
}

impl<'tcx> BindingsGenerator<'tcx> {
    /// Formats `ty` into a `CcSnippet` representing how the type is spelled in a C++ declaration.
    pub fn format_ty_for_cc(
        &self,
        ty: Ty<'tcx>,
        location: TypeLocation,
    ) -> Result<&CcSnippet<'tcx>> {
        Ok(&self.format_cc_type(ty, location)?.snippet)
    }

    /// Returns the include for the given Crubit runtime support header.
    pub fn support_header(&self, suffix: &str) -> CcInclude {
        CcInclude::support_lib_header(self.crubit_support_path_format().clone(), suffix.into())
    }

    /// Looks up `krate` in a map keyed by crate name, as populated from `--crate-header`,
    /// `--crate-feature`, `--crate-namespace`, etc.
    ///
    /// The source crate is keyed as `"self"`. Other crates are keyed by the name they were
    /// imported under (see `imported_crate_name`, which is the crate's own name unless it was
    /// passed under a different `--extern` name).
    pub fn get_by_crate<'a, V>(
        &self,
        map: &'a HashMap<Rc<str>, V>,
        krate: CrateNum,
    ) -> Option<&'a V> {
        if krate == self.source_crate_num() {
            return map.get("self");
        }
        map.get(self.imported_crate_name(krate).as_str())
    }

    pub fn crate_features(
        &self,
        krate: CrateNum,
    ) -> flagset::FlagSet<crubit_feature::CrubitFeature> {
        self.get_by_crate(&self.crate_name_to_features(), krate)
            .copied()
            .unwrap_or_else(|| self.default_features())
    }

    pub fn are_generics_enabled(&self, krate: CrateNum) -> bool {
        self.crate_features(self.source_crate_num())
            .contains(crubit_feature::CrubitFeature::Generics)
            && self.crate_features(krate).contains(crubit_feature::CrubitFeature::Generics)
    }
}
