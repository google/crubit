// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#ifndef CRUBIT_RS_BINDINGS_FROM_CC_DECL_IMPORTER_H_
#define CRUBIT_RS_BINDINGS_FROM_CC_DECL_IMPORTER_H_

#include <cstdint>
#include <memory>
#include <optional>
#include <string>
#include <utility>
#include <vector>

#include "common/check.h"
#include "lifetime_annotations/lifetime_annotations.h"
#include "lifetime_annotations/type_lifetimes.h"
#include "nullability/pragma.h"
#include "rs_bindings_from_cc/bazel_types.h"
#include "rs_bindings_from_cc/cmdline.h"
#include "rs_bindings_from_cc/ir.h"
#include "rs_bindings_from_cc/ir_generated.h"
#include "clang/AST/Decl.h"
#include "clang/AST/DeclBase.h"
#include "clang/AST/DeclTemplate.h"
#include "clang/AST/DeclarationName.h"
#include "clang/AST/RawCommentList.h"
#include "clang/AST/Type.h"
#include "clang/Basic/FileEntry.h"
#include "clang/Basic/SourceLocation.h"
#include "clang/Basic/SourceManager.h"
#include "clang/Sema/Sema.h"
#include "llvm/ADT/DenseMap.h"
#include "llvm/ADT/STLExtras.h"
#include "llvm/ADT/SmallVector.h"
#include "llvm/ADT/StringMap.h"
#include "llvm/ADT/StringRef.h"
#include "llvm/ADT/StringSet.h"
#include "llvm/Support/Regex.h"

namespace crubit {

// Top-level parameters as well as return value of an importer invocation.
class Invocation {
 public:
  Invocation(BazelLabel target, llvm::ArrayRef<HeaderName> public_headers,
             const llvm::DenseMap<HeaderName, BazelLabel>& header_targets,
             std::optional<llvm::StringSet<>> do_not_bind_allowlist,
             llvm::DenseMap<BazelLabel, llvm::StringSet<>> crubit_features,
             llvm::DenseMap<BazelLabel, std::string> crate_names,
             bool kythe_annotations,
             std::shared_ptr<const llvm::Regex> template_blocklist_path_regex,
             CarcinizeMode carcinize_mode = CarcinizeMode::kOff,
             bool lazy_import_alien_decls = false,
             bool check_importer_invariants = false,
             bool skip_dependency_function_bodies = true)
      : target_(target),
        public_headers_(public_headers),
        lifetime_context_(std::make_shared<
                          clang::tidy::lifetimes::LifetimeAnnotationContext>()),
        do_not_bind_allowlist_(std::move(do_not_bind_allowlist)),
        header_targets_(header_targets),
        kythe_annotations_(kythe_annotations),
        template_blocklist_path_regex_(
            std::move(template_blocklist_path_regex)),
        carcinize_mode_(carcinize_mode),
        lazy_import_alien_decls_(lazy_import_alien_decls),
        check_importer_invariants_(check_importer_invariants),
        skip_dependency_function_bodies_(skip_dependency_function_bodies) {
    // Caller should verify that the inputs are non-empty.
    CRUBIT_CHECK(!public_headers_.empty());
    CRUBIT_CHECK(!header_targets_.empty());

    for (const auto& header : public_headers_) {
      *ir_.add_public_headers() = header;
    }
    ir_.set_current_target(target_);
    for (const auto& [target, features] : crubit_features) {
      auto& set = (*ir_.mutable_crubit_features())[target];
      std::vector<llvm::StringRef> sorted_features;
      for (const auto& f : features) sorted_features.push_back(f.getKey());
      llvm::sort(sorted_features);
      set = ffi::FfiVec<ffi::FfiString>(sorted_features.begin(),
                                        sorted_features.end());
    }
    for (const auto& [target, name] : crate_names) {
      (*ir_.mutable_crate_names())[target] = ffi::FfiString(name);
    }
  }

  // Returns the target of a header, if any.
  std::optional<BazelLabel> header_target(const HeaderName header) const {
    auto it = header_targets_.find(header);
    return (it != header_targets_.end()) ? std::optional(it->second)
                                         : std::nullopt;
  }

  const llvm::DenseMap<HeaderName, BazelLabel>& header_targets() const {
    return header_targets_;
  }

  // The main target from which we are importing.
  const BazelLabel target_;

  // The headers from which the import starts.  See the doc comment of
  // `IR::public_headers` and `HeaderName` for more details.
  const llvm::ArrayRef<HeaderName> public_headers_;

  const std::shared_ptr<clang::tidy::lifetimes::LifetimeAnnotationContext>
      lifetime_context_;

  // File-level nullability defaults set by `#pragma nullability file_default`
  // (e.g. via `ABSL_POINTERS_DEFAULT_NONNULL`), keyed by the file containing
  // the pragma. Populated by the preprocessor during parsing.
  clang::tidy::nullability::NullabilityPragmas nullability_pragmas_;

  const std::optional<llvm::StringSet<>> do_not_bind_allowlist_;

  // The main output of the import process
  IR ir_;

  // Transient map of top level items used to build the tree.
  llvm::DenseMap<BazelLabel, std::vector<ItemId>> top_level_item_ids_;

  // Transient map of child items used to build the tree.
  llvm::DenseMap<ItemId, std::vector<ItemId>> child_item_ids_;

  // Returns whether to record extra location information for Kythe annotations.
  bool kythe_annotations() const { return kythe_annotations_; }

  // Returns whether declarations that are not from `target_` are only imported
  // when referenced (transitively) from `target_`.
  bool lazy_import_alien_decls() const { return lazy_import_alien_decls_; }

  // Returns whether to run (potentially expensive) consistency checks on the
  // importer's internal state, crashing if they fail.
  bool check_importer_invariants() const { return check_importer_invariants_; }

  // Returns whether Clang skips the bodies of the non-templated functions of
  // other targets that the importer doesn't need (see
  // `AstConsumer::shouldSkipFunctionBody`).
  bool skip_dependency_function_bodies() const {
    return skip_dependency_function_bodies_;
  }

  CarcinizeMode carcinize_mode() const { return carcinize_mode_; }
  bool is_carcinize() const { return carcinize_mode_ != CarcinizeMode::kOff; }
  bool allow_incomplete_migration() const {
    return carcinize_mode_ == CarcinizeMode::kIncomplete;
  }

  // Returns true if we should instantiate a template defined at `loc`.
  // (`loc` is the definition location of the primary or partial template,
  // *not* the location causing the instantiation to occur.) Fails open;
  // that is, we only will reject a location if we can get a positive match.
  // Assumes `source_manager` is the single `clang::SourceManager` associated
  // with this `Invocation`.
  bool should_instantiate_template_from_path(
      const clang::SourceManager& source_manager,
      clang::SourceLocation loc) const {
    if (template_blocklist_path_regex_ == nullptr || loc.isInvalid()) {
      return true;
    }
    loc = source_manager.getSpellingLoc(loc);
    if (loc.isInvalid()) {
      return true;
    }
    clang::FileID file_id = source_manager.getFileID(loc);
    if (file_id.isInvalid()) {
      return true;
    }
    auto [file_it, file_inserted] =
        template_blocklist_file_id_cache_.try_emplace(file_id, true);
    if (!file_inserted) {
      return file_it->second;
    }
    clang::OptionalFileEntryRef file =
        source_manager.getFileEntryRefForID(file_id);
    if (!file.has_value()) {
      return true;
    }
    llvm::StringRef path = file->getName();
    if (path.empty()) {
      return true;
    }
    auto [path_it, path_inserted] =
        template_blocklist_path_cache_.try_emplace(path, true);
    if (!path_inserted) {
      file_it->second = path_it->second;
      return path_it->second;
    }
    llvm::SmallVector<llvm::StringRef, 4> captures;
    bool allowed = !(template_blocklist_path_regex_->match(path, &captures)
                         ? captures[0].size() == path.size()
                         : false);
    path_it->second = allowed;
    file_it->second = allowed;
    return allowed;
  }

 private:
  const llvm::DenseMap<HeaderName, BazelLabel>& header_targets_;

  // Whether to record extra location information for Kythe annotations.
  bool kythe_annotations_;

  // If non-null, a regex that matches the paths of definition files of
  // templates that should not be instantiated.
  std::shared_ptr<const llvm::Regex> template_blocklist_path_regex_;

  // Caches `should_instantiate_template_from_path` results per `FileID` and
  // per path (assuming one `SourceManager` per `Invocation`).
  mutable llvm::DenseMap<clang::FileID, bool> template_blocklist_file_id_cache_;
  mutable llvm::StringMap<bool> template_blocklist_path_cache_;

  CarcinizeMode carcinize_mode_;

  // Whether declarations that are not from `target_` are only imported when
  // referenced (transitively) from `target_`.
  bool lazy_import_alien_decls_;

  // Whether to run consistency checks on the importer's internal state.
  bool check_importer_invariants_;

  // Whether to skip unneeded function bodies of other targets.
  bool skip_dependency_function_bodies_;
};

// Explicitly defined interface that defines how `DeclImporter`s are allowed to
// interface with the global state of the importer.
class ImportContext {
 public:
  ImportContext(Invocation& invocation, clang::ASTContext& ctx,
                clang::Sema& sema)
      : invocation_(invocation), ctx_(ctx), sema_(sema) {}
  virtual ~ImportContext() = default;

  // Imports all decls contained in a `DeclContext`.
  virtual void ImportDeclsFromDeclContext(
      const clang::DeclContext& decl_context) = 0;

  // Returns an unsupported item that will result in a hard error at binding
  // generation time.
  virtual std::unique_ptr<crubit::ffi::Item> HardError(
      const clang::Decl& decl, FormattedError error) = 0;

  // Imports an unsupported item with a vector of formatted error messages.
  //
  // `is_hard_error` determines the effect of the error:
  // If true, a failure to bind this item is treated as a fatal error that fails
  // the entire binding generation process (e.g. due to
  // `[[crubit::must_bind]]`). If false, the error is instead emitted as a
  // comment in the generated Rust source, allowing the rest of the target's
  // bindings to be generated.
  virtual std::unique_ptr<crubit::ffi::Item> ImportUnsupportedItem(
      const clang::Decl& decl,
      std::optional<crubit::ffi::UnsupportedItem::Path> path,
      std::vector<FormattedError> errors, bool is_hard_error) = 0;

  // Convenience wrapper for `ImportUnsupportedItem` with `is_hard_error=false`.
  // This results in a diagnostic comment in the generated Rust code rather than
  // a build failure.
  std::unique_ptr<crubit::ffi::Item> ImportUnsupportedItem(
      const clang::Decl& decl,
      std::optional<crubit::ffi::UnsupportedItem::Path> path,
      std::vector<FormattedError> errors) {
    return ImportUnsupportedItem(decl, std::move(path), std::move(errors),
                                 /*is_hard_error=*/false);
  }

  // Convenience overload for `ImportUnsupportedItem` constructing a `Path`
  // directly from an unqualified enclosing item path.
  std::unique_ptr<crubit::ffi::Item> ImportUnsupportedItem(
      const clang::Decl& decl, UnqualifiedIdentifier ident,
      std::optional<ItemId> enclosing_item_id,
      std::vector<FormattedError> errors, bool is_hard_error = false) {
    crubit::ffi::UnsupportedItem::Path path;
    *path.mutable_ident() = std::move(ident);
    if (enclosing_item_id.has_value()) {
      path.set_enclosing_item_id(*enclosing_item_id);
    }
    return ImportUnsupportedItem(decl, std::move(path), std::move(errors),
                                 is_hard_error);
  }

  std::unique_ptr<crubit::ffi::Item> ImportUnsupportedItem(
      const clang::Decl& decl, const Identifier& ident,
      std::optional<ItemId> enclosing_item_id,
      std::vector<FormattedError> errors, bool is_hard_error = false) {
    return ImportUnsupportedItem(decl, UnqualifiedIdentifier(ident),
                                 enclosing_item_id, std::move(errors),
                                 is_hard_error);
  }

  // Imports a decl and creates an IR item (or error messages). This allows
  // importers to recursively delegate to other importers.
  // Does not use or update the cache.
  virtual _Nullable std::unique_ptr<crubit::ffi::Item> ImportDecl(
      clang::Decl* _Nonnull decl) = 0;

  // Returns the Item of a Decl, importing it first if necessary.
  // Updates the cache.
  virtual const crubit::ffi::Item* _Nullable GetDeclItem(
      clang::Decl* _Nonnull decl) = 0;

  virtual const crubit::ffi::Item* _Nullable GetImportedItem(
      const clang::Decl& decl) const = 0;

  virtual ItemId GenerateItemId(const clang::Decl& decl) const = 0;
  virtual ItemId GenerateItemId(const clang::RawComment& comment) const = 0;
  // Checks if the given item is unsupported and not from the current target.
  virtual bool IsUnsupportedAndAlien(ItemId item_id) const = 0;
  // Returns the ID of the parent record or namespace, if it exists, and
  // `std::nullopt` for top level decls. We use this function to assign a parent
  // item to all the IR items.
  //
  // Imports the parent decl if it is not already imported, and returns a bad
  // status if the parent cannot be imported.
  virtual llvm::Expected<std::optional<ItemId>> GetEnclosingItemId(
      clang::Decl* _Nonnull decl) = 0;

  // Returns a map of top level item ids in source order for each target.
  virtual llvm::DenseMap<BazelLabel, std::vector<ItemId>>
  GetTopLevelItemIdsInSourceOrder(const clang::TranslationUnitDecl& decl) = 0;

  // Imports children of `decl`.
  //
  // Returns item ids of the children. This includes ids of comments within
  // `decl`.  The returned ids are ordered by their source order.
  virtual std::vector<ItemId> GetItemIdsInSourceOrder(
      clang::Decl* _Nonnull decl) = 0;

  // Imports the hidden friend operators that `record_decl` inherits from its
  // (direct or indirect) base classes, and returns their item ids.
  //
  // Argument-dependent lookup finds the hidden friends of base classes, too.
  // This is commonly relied upon by CRTP mixins, which define operators such as
  // `friend bool operator==(const T&, const T&)` for the derived class `T`.
  // Only operators whose first parameter is (a reference to) `record_decl` are
  // imported, so that each operator is imported for at most one record. They
  // are imported as if they were hidden friends of `record_decl`, even if the
  // base class belongs to another target.
  //
  // Returns no ids unless the `inherited_friend_operators` feature is enabled
  // for the current target.
  //
  // `record_decl` must be a complete record from the current target that has
  // already been marked as successfully imported. The returned ids should be
  // added to the children of `record_decl`.
  virtual std::vector<ItemId> ImportInheritedFriendOperators(
      clang::CXXRecordDecl* _Nonnull record_decl) = 0;

  // Mangles the name of a named decl.
  virtual std::string GetMangledName(
      const clang::NamedDecl& named_decl) const = 0;

  // Gets the path of an unsupported item by mangling its name and importing
  // its enclosing item. Returns `std::nullopt` if the enclosing item cannot be
  // imported.
  virtual std::optional<crubit::ffi::UnsupportedItem::Path>
  GetUnsupportedItemPathForTemplateDecl(
      clang::RedeclarableTemplateDecl* _Nonnull template_decl) = 0;

  // Returns the label of the target that contains a decl.
  virtual BazelLabel GetOwningTarget(const clang::Decl& decl) const = 0;

  // Checks if the given decl belongs to the current target. Does not look into
  // other redeclarations of the decl.
  virtual bool IsFromCurrentTarget(const clang::Decl& decl) const = 0;

  // Checks if the alien `decl` (!IsFromCurrentTarget(decl)) depends on any
  // CXXRecordDecl definition owned by the current target.
  virtual bool RefersToOwnedDefinition(
      const clang::CXXRecordDecl& decl) const = 0;

  // Returns true iff the `decl` is from a proto target. Does not look into
  // other redeclarations of the decl.
  virtual bool IsFromProtoTarget(const clang::Decl& decl) const = 0;

  // Like `clang::SourceManager::isInSystemHeader`, but also correct for files
  // loaded from precompiled header modules. (Clang only applies
  // `--system-header-prefix` when it looks up an `#include`, which doesn't
  // happen for the headers of a module when it is built, so these are
  // otherwise classified differently than when they are parsed textually.)
  virtual bool IsInSystemHeader(clang::SourceLocation location) const = 0;

  // Returns true iff `label` has opted in to crubit support.
  virtual bool IsCrubitEnabledForTarget(const BazelLabel& label) const = 0;

  // Returns true iff lifetime annotations in `label` should be recorded as
  // raw in the IR for later processing.
  virtual bool AreAssumedLifetimesEnabledForTarget(
      const BazelLabel& label) const = 0;

  // Returns the name of the lifetime parameter that `specialization_decl` takes
  // on behalf of its template argument, or `std::nullopt` if it takes none.
  //
  // A specialization is shared by every use with the same canonical template
  // arguments, so `View<int& $a>` and `View<int& $b>` are both `View<int&>`.
  // To keep the lifetime that each use writes on the argument, a
  // specialization whose only template argument has one lifetime (a reference,
  // a pointer, or a record with one lifetime parameter) is given one lifetime
  // parameter of its own. Each use binds it to the lifetime written on its
  // argument, and members of the specialization whose type is the template
  // parameter use it.
  virtual std::optional<std::string> GetTemplateArgumentLifetimeParam(
      const clang::ClassTemplateSpecializationDecl& specialization_decl)
      const = 0;

  // Returns true iff `label` has opted in to marking classes with
  // `[[gsl::Pointer]]` as unsafe.
  virtual bool IsUnsafeViewEnabledForTarget(const BazelLabel& label) const = 0;

  // Returns true iff `label` has opted in to generate `impl Debug` bindings for
  // records.
  virtual bool IsRecordImplDebugEnabledForTarget(
      const BazelLabel& label) const = 0;

  virtual bool IsFeatureEnabledForTarget(const BazelLabel& label,
                                         llvm::StringRef feature) const = 0;

  bool IsFeatureEnabledForCurrentTarget(llvm::StringRef feature) const {
    return IsFeatureEnabledForTarget(invocation_.target_, feature);
  }

  // Returns whether to import the template base classes (e.g. CRTP bases) of
  // the structs of the current target, so that the structs can inherit from
  // them.
  bool IsOoCastingTemplateBaseEnabledForCurrentTarget() const {
    return IsFeatureEnabledForCurrentTarget("oo_casting") &&
           IsFeatureEnabledForCurrentTarget(
               "oo_casting_crtp_or_other_template");
  }

  // Returns whether the given `decl`'s type has a detectable formatter.
  //
  // Either finds the `CRUBIT_OVERRIDE_DISPLAY` annotation or attempts to infer
  // formatability, per the documentation of `CRUBIT_OVERRIDE_DISPLAY`.
  //
  // Fails if `CRUBIT_OVERRIDE_DISPLAY` is:
  // * declared inconsistently.
  // * declared with no or more than one argument.
  // * declared with a non-bool value.
  virtual llvm::Expected<bool> DetectFormatter(
      const clang::TypeDecl& decl) const = 0;

  // Returns true if the given C++ type decl implements `rs::core::fmt::Debug`.
  virtual bool ImplementsCoreFmtDebug(const clang::TypeDecl& type) const = 0;

  // Returns the sole bool argument of the `crubit_override_debug` annotation on
  // `decl`.
  //
  // Returns `std::nullopt` if the annotation is absent.
  //
  // Fails if `crubit_override_debug` is:
  // * declared inconsistently.
  // * declared with no or more than one argument.
  // * declared with a non-bool value.
  virtual llvm::Expected<std::optional<bool>> GetCrubitOverrideDebugAnnotation(
      const clang::TypeDecl& type) const = 0;

  // Gets an IR UnqualifiedIdentifier for the named decl.
  //
  // If the decl's name is an identifier, this returns that identifier as-is.
  //
  // If the decl is a special member function or operator overload, this returns
  // a SpecialName.
  //
  // If the name can't be translated (or is empty), this returns an error.
  virtual llvm::Expected<TranslatedUnqualifiedIdentifier> GetTranslatedName(
      const clang::NamedDecl& named_decl) const = 0;

  // GetTranslatedName, but only for identifier names. This is the common case.
  // If the name can't be translated (or is empty), this returns an error.
  virtual llvm::Expected<TranslatedIdentifier> GetTranslatedIdentifier(
      const clang::NamedDecl& named_decl) const = 0;

  // Gets the doc comment of the declaration.
  virtual std::optional<std::string> GetComment(
      const clang::Decl& decl) const = 0;

  // If `var_decl` was synthesized from an object-like macro (see
  // `SynthesizeMacroConstant`), returns whether the macro is typed (see
  // `MacroConstant::is_typed`). Otherwise, returns `std::nullopt`.
  virtual std::optional<bool> IsTypedMacroConstant(
      const clang::VarDecl& var_decl) const = 0;

  // If `var_decl` is a placeholder for a macro that has no bindings (see
  // `CreateUnsupportedMacroPlaceholder`), returns the reason. Otherwise,
  // returns null.
  virtual const FormattedError* _Nullable GetUnsupportedMacroError(
      const clang::VarDecl& var_decl) const = 0;

  // Converts a Clang source location to a structured `DeclLocation`.
  // `name_info` may be null.
  virtual crubit::ffi::DeclLocation ConvertDeclLocation(
      clang::SourceLocation loc,
      clang::DeclarationNameInfo* _Nullable name_info) const = 0;

  // Converts the Clang type `qual_type` into an equivalent `CcType`.
  // Lifetimes for the type can optionally be specified using `lifetimes` (pass
  // null otherwise).
  // If `qual_type` is a pointer type, `nullable` specifies whether the
  // pointer can be null.
  // TODO(b/209390498): Currently, we're able to specify nullability only for
  // top-level pointers. Extend this so that we can specify nullability for
  // all pointers contained in `qual_type`, in the same way that `lifetimes`
  // specifies lifetimes for all these pointers. Once this is done, make sure
  // that all callers pass in the appropriate information, derived from
  // nullability annotations. Today, the only caller that passes in
  // `nullable=false` is the code that handles the `this` parameter type for
  // methods, which is always a pointer that cannot be null.
  // If `assume_lifetimes` is true, then any explicit lifetime variables
  // (as arguments or parameters) will be recorded.
  virtual CcType ConvertQualType(
      clang::QualType qual_type,
      const clang::tidy::lifetimes::ValueLifetimes* _Nullable lifetimes,
      bool nullable, bool assume_lifetimes) = 0;

  // Returns a unique name for the given decl. (Probably the USR.)
  //
  // This should be unique for all items declared by a given Bazel target.
  virtual std::string GetUniqueName(const clang::Decl& decl) const = 0;

  // Marks `decl` as successfully imported.  Other pieces of code can check
  // HasBeenAlreadySuccessfullyImported to avoid introducing dangling ItemIds
  // that refer to an unimportable `decl`.
  virtual void MarkAsSuccessfullyImported(const clang::NamedDecl& decl) = 0;

  // Returns whether the `decl` has been already successfully imported (maybe
  // partially - e.g. CXXRecordDeclImporter::Import marks the import as success
  // before importing the fields, because the latter cannot fail).  See also
  // MarkAsSuccessfullyImported.
  virtual bool HasBeenAlreadySuccessfullyImported(
      const clang::NamedDecl& decl) const = 0;

  // Records that `decl` failed to instantiate, with `reason` describing why.
  // Subsequent attempts to use `decl`, or any specialization that names it as
  // a template argument, are rejected.
  //
  // This exists because Clang reports the errors of a failed instantiation only
  // once, and afterwards leaves `decl` complete, and usually not marked
  // invalid. Whoever observes the failure must therefore record it here.
  virtual void MarkAsInvalidTemplateSpecialization(
      const clang::ClassTemplateSpecializationDecl& decl,
      std::string reason) = 0;

  // Returns whether `decl` is invalid: either marked invalid by Clang, or
  // recorded as having failed to instantiate. See
  // MarkAsInvalidTemplateSpecialization.
  virtual bool IsInvalidTemplateSpecialization(
      const clang::CXXRecordDecl& decl) const = 0;

  // Returns whether the `decl` will be successfully imported. If it hasn't been
  // imported yet, attempts to import it now, calling
  // MarkAsSuccessfullyImported.
  virtual bool EnsureSuccessfullyImported(clang::NamedDecl* _Nonnull decl) = 0;

  // Returns the canonical typedef for this template specialziation, or nullptr
  // if there is not one (or if this is not a template specialization).
  virtual clang::TypedefNameDecl* _Nullable GetTemplateSpecializationAlias(
      const clang::Decl* _Nonnull decl) const = 0;

  Invocation& invocation_;
  clang::ASTContext& ctx_;
  clang::Sema& sema_;
};

// Interface for components that can import decls of a certain category.
class DeclImporter {
 public:
  explicit DeclImporter(ImportContext& ictx) : ictx_(ictx) {}
  virtual ~DeclImporter() = default;

  // Returns an IR item for a decl, or `nullptr` if it could not be
  // imported.
  // If it can't be imported, other DeclImporters may be attempted.
  // To indicate that an item can't be imported, and no other importers should
  // be attempted, return UnsupportedItem.
  virtual _Nullable std::unique_ptr<crubit::ffi::Item> ImportDecl(
      clang::Decl* _Nullable decl, bool must_bind) = 0;

 protected:
  ImportContext& ictx_;
};

// Common implementation for defining `DeclImporter`s that determine their
// applicability by the dynamic type of the decl.
template <typename D>
class DeclImporterBase : public DeclImporter {
 public:
  explicit DeclImporterBase(ImportContext& context) : DeclImporter(context) {}

 protected:
  _Nullable std::unique_ptr<crubit::ffi::Item> ImportDecl(
      clang::Decl* _Nullable decl, bool must_bind) override {
    auto* _Nullable typed_decl = clang::dyn_cast_or_null<D>(decl);
    if (typed_decl == nullptr) return nullptr;
    must_bind_ = must_bind;
    return Import(typed_decl);
  }
  virtual _Nullable std::unique_ptr<crubit::ffi::Item> Import(
      D* _Nonnull typed_decl) = 0;

  // A property of the current decl being imported.
  // This is used to avoid re-parsing the annotation.
  bool must_bind_ = false;
};

}  // namespace crubit

#endif  // CRUBIT_RS_BINDINGS_FROM_CC_DECL_IMPORTER_H_
