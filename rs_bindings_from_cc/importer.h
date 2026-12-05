// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#ifndef CRUBIT_RS_BINDINGS_FROM_CC_IMPORTER_H_
#define CRUBIT_RS_BINDINGS_FROM_CC_IMPORTER_H_

#include <map>
#include <memory>
#include <optional>
#include <string>
#include <utility>
#include <vector>

#include "common/check.h"
#include "lifetime_annotations/type_lifetimes.h"
#include "rs_bindings_from_cc/bazel_types.h"
#include "rs_bindings_from_cc/decl_importer.h"
#include "rs_bindings_from_cc/ir.h"
#include "clang/AST/Decl.h"
#include "clang/AST/DeclCXX.h"
#include "clang/AST/DeclTemplate.h"
#include "clang/AST/Mangle.h"
#include "clang/AST/RawCommentList.h"
#include "clang/AST/Type.h"
#include "clang/Basic/FileEntry.h"
#include "clang/Basic/SourceLocation.h"
#include "clang/Parse/Parser.h"
#include "clang/Sema/Sema.h"
#include "llvm/ADT/DenseMap.h"
#include "llvm/ADT/DenseSet.h"
#include "llvm/ADT/StringRef.h"
#include "llvm/Support/Allocator.h"

namespace crubit {

// Stateful entry to prevent re-entrant imports, and to track the underlying
// proto item we should store the AST node in.
struct ItemCacheEntry {
  enum class Status { kInProgress, kCompleted, kFailed, kUnsupported };
  Status status = Status::kCompleted;
  ItemId id = ItemId(0);
  std::unique_ptr<crubit::ffi::Item> proto_item;
};

// Iterates over the AST created from the invocation's entry headers and
// creates an intermediate representation of the import (`IR`) into the
// invocation object.
class Importer final : public ImportContext {
 public:
  // Memoized data for ordering declarations by source location. See
  // `source_order_cache_`.
  struct SourceOrderCache {
    // The representative copy of each declaration. See `GetRepresentativeCopy`
    // in importer.cc.
    llvm::DenseMap<const clang::Decl*, const clang::Decl*>
        representative_copies;
    // The include stack part of the position key of the locations in each
    // file loaded from a precompiled header module. See
    // `GetLoadedPositionKey` in importer.cc.
    llvm::DenseMap<clang::FileID,
                   std::vector<std::pair<llvm::StringRef, unsigned>>>
        loaded_include_stacks;
  };

  // `parser` is the parser that parsed the translation unit, which is used to
  // parse macro constants (see `ImportMacroConstants`).
  explicit Importer(Invocation& invocation, clang::ASTContext& ctx,
                    clang::Sema& sema, clang::Parser& parser);

  // Import all visible declarations from a translation unit.
  void Import(clang::TranslationUnitDecl* _Nonnull decl);

 protected:
  // Implementation of `ImportContext`
  void ImportDeclsFromDeclContext(
      const clang::DeclContext& decl_context) override;
  std::unique_ptr<crubit::ffi::Item> HardError(const clang::Decl& decl,
                                               FormattedError error) override;
  std::unique_ptr<crubit::ffi::Item> ImportUnsupportedItem(
      const clang::Decl& decl,
      std::optional<crubit::ffi::UnsupportedItem::Path> path,
      std::vector<FormattedError> errors, bool is_hard_error) override;
  _Nullable std::unique_ptr<crubit::ffi::Item> ImportDecl(
      clang::Decl* _Nonnull decl) override;
  const crubit::ffi::Item* _Nullable GetImportedItem(
      const clang::Decl& decl) const override;

  ItemId GenerateItemId(const clang::Decl& decl) const override;
  ItemId GenerateItemId(const clang::RawComment& comment) const override;
  bool IsUnsupportedAndAlien(ItemId item_id) const override;
  llvm::Expected<std::optional<ItemId>> GetEnclosingItemId(
      clang::Decl* _Nonnull decl) override;

  // The canonical children and comments that are within a decl.
  // This is the return type of `GetDeclItems`, and is intended to only be used
  // to abstract shared behavior between GetTopLevelItemIdsInSourceOrder and
  // GetItemIdsInSourceOrder.
  struct DeclItems {
    std::vector<const clang::RawComment*> comments = {};
    std::vector<std::pair<clang::Decl*, ItemId>> canonical_children = {};
  };

  // This is intended to only be used to abstract shared behavior between
  // GetTopLevelItemIdsInSourceOrder and GetItemIdsInSourceOrder.
  DeclItems GetDeclItems(const clang::Decl& decl);

  llvm::DenseMap<BazelLabel, std::vector<ItemId>>
  GetTopLevelItemIdsInSourceOrder(
      const clang::TranslationUnitDecl& decl) override;
  std::vector<ItemId> GetItemIdsInSourceOrder(
      clang::Decl* _Nonnull decl) override;
  std::vector<ItemId> ImportInheritedFriendOperators(
      clang::CXXRecordDecl* _Nonnull record_decl) override;
  std::string GetMangledName(const clang::NamedDecl& named_decl) const override;
  std::optional<crubit::ffi::UnsupportedItem::Path>
  GetUnsupportedItemPathForTemplateDecl(
      clang::RedeclarableTemplateDecl* _Nonnull template_decl) override;
  BazelLabel GetOwningTarget(const clang::Decl& decl) const override;
  bool IsFromCurrentTarget(const clang::Decl& decl) const override;
  bool RefersToOwnedDefinition(const clang::CXXRecordDecl& decl) const override;
  bool IsFromCurrentTargetAndNotUnderSpecialization(
      const clang::Decl& decl) const;
  bool IsFromProtoTarget(const clang::Decl& decl) const override;
  bool IsInSystemHeader(clang::SourceLocation location) const override;
  bool IsCrubitEnabledForTarget(const BazelLabel& label) const override;
  bool AreAssumedLifetimesEnabledForTarget(
      const BazelLabel& label) const override;
  std::optional<std::string> GetTemplateArgumentLifetimeParam(
      const clang::ClassTemplateSpecializationDecl& specialization_decl)
      const override;
  bool IsUnsafeViewEnabledForTarget(const BazelLabel& label) const override;
  bool IsRecordImplDebugEnabledForTarget(
      const BazelLabel& label) const override;
  llvm::Expected<bool> DetectFormatter(
      const clang::TypeDecl& decl) const override;
  bool ImplementsCoreFmtDebug(const clang::TypeDecl& type) const override;
  llvm::Expected<std::optional<bool>> GetCrubitOverrideDebugAnnotation(
      const clang::TypeDecl& type) const override;
  llvm::Expected<TranslatedUnqualifiedIdentifier> GetTranslatedName(
      const clang::NamedDecl& named_decl) const override;
  llvm::Expected<TranslatedIdentifier> GetTranslatedIdentifier(
      const clang::NamedDecl& named_decl) const override;
  std::optional<std::string> GetComment(const clang::Decl& decl) const override;
  std::optional<bool> IsTypedMacroConstant(
      const clang::VarDecl& var_decl) const override;
  const FormattedError* _Nullable GetUnsupportedMacroError(
      const clang::VarDecl& var_decl) const override;
  crubit::ffi::DeclLocation ConvertDeclLocation(
      clang::SourceLocation loc,
      clang::DeclarationNameInfo* _Nullable name_info) const override;
  CcType ConvertQualType(
      clang::QualType qual_type,
      const clang::tidy::lifetimes::ValueLifetimes* _Nullable lifetimes,
      bool nullable, bool assume_lifetimes) override;

  std::string GetUniqueName(const clang::Decl& decl) const override;

  void MarkAsSuccessfullyImported(const clang::NamedDecl& decl) override;
  bool HasBeenAlreadySuccessfullyImported(
      const clang::NamedDecl& decl) const override;
  void MarkAsInvalidTemplateSpecialization(
      const clang::ClassTemplateSpecializationDecl& decl,
      std::string reason) override;
  bool IsInvalidTemplateSpecialization(
      const clang::CXXRecordDecl& decl) const override;
  bool EnsureSuccessfullyImported(clang::NamedDecl* _Nonnull decl) override {
    // First, return early so that we avoid re-entrant imports.
    if (HasBeenAlreadySuccessfullyImported(*decl)) return true;
    clang::Decl* canonical = CanonicalizeDecl(decl);
    CRUBIT_CHECK(canonical != nullptr);
    (void)GetDeclItem(canonical);
    return HasBeenAlreadySuccessfullyImported(*decl);
  }

  clang::TypedefNameDecl* _Nullable GetTemplateSpecializationAlias(
      clang::Decl* _Nonnull decl) const override;

 private:
  class SourceOrderKey;
  class SourceLocationComparator;

  // Returns the owning target of the file containing `source_location`. See
  // `GetOwningTarget`.
  BazelLabel GetOwningTargetOfLocation(
      clang::SourceLocation source_location) const;

  // Returns a SourceOrderKey for the given `decl` that should be used for
  // ordering Items.
  SourceOrderKey GetSourceOrderKey(const clang::Decl& decl) const;
  // Returns a SourceOrderKey for the given `comment` that should be used for
  // ordering Items.
  SourceOrderKey GetSourceOrderKey(const clang::RawComment& comment) const;

  // Returns a name for `decl` that should be used for ordering declarations.
  std::string GetNameForSourceOrder(const clang::Decl& decl) const;

  // Returns the item ids of template instantiations that have been triggered
  // from the current target.  The returned items are in an arbitrary,
  // deterministic/reproducible order.
  std::vector<ItemId> GetOrderedItemIdsOfTemplateInstantiations() const;

  // Checks the invariants relied upon by `Import` in lazy alien-import mode:
  // every imported decl has all of its enclosing namespaces in the cache, and
  // every imported namespace has its canonical namespace in the cache (the Rust
  // side looks up `canonical_namespace_id`). This is expensive, so it is only
  // called when `--check_importer_invariants` is set.
  void CheckLazyImportInvariants() const;

  // Renames the class template instantiations in `instantiation_ids`, which
  // would otherwise get a mangled `__CcTemplateInst...` name, after the first
  // namespace-scope type alias for them (in source order) in the current
  // target. Each renamed instantiation is moved into the alias's namespace and
  // removed from `instantiation_ids`.
  //
  // The alias is kept in the IR (other items may refer to it), but is marked
  // with `names_template_instantiation`, so that no Rust type alias is
  // generated for it. The mangled name is kept in `Record::mangled_rs_name`, so
  // that it can still be generated as a hidden alias of the renamed struct.
  void NameTemplateInstantiationsAfterTypeAliases(
      const llvm::DenseMap<ItemId, Item* _Nonnull>& id_to_item,
      std::vector<ItemId>& instantiation_ids);

  void FindAlwaysInstantiateSpecs(const clang::DeclContext& decl_context);
  bool IsAlwaysInstantiate(
      const clang::ClassTemplateSpecializationDecl& spec_decl) const;

  // Returns the number of lifetimes that `type` carries: one for each pointer
  // or reference (other than to a function), plus those of the pointee, and
  // the lifetime parameters of a record. Returns `std::nullopt` if a record's
  // lifetime parameters are malformed.
  //
  // Lifetime parameters that the bindings generator infers for a record (e.g.
  // from a `[[clang::lifetimebound]]` constructor parameter) are not counted.
  std::optional<size_t> CountLifetimes(clang::QualType type) const;

  llvm::DenseSet<const clang::ClassTemplateSpecializationDecl*>
      always_instantiate_specs_;

  // Returns true if `decl` is nested inside an enclosing `CXXRecordDecl`
  // whose members never get bindings (`HasMembersWithoutBindings`). When
  // `import_parent` is true, imports uncached enclosing records first; when
  // false, inspects only already-cached enclosing records.
  bool EnclosingRecordHasMembersWithoutBindings(clang::Decl& decl,
                                                bool import_parent);

  // Returns true if `decl` (a canonical child of a record if `is_record`)
  // should be eagerly imported during AST traversal.
  bool ShouldImportEagerlyDecl(clang::Decl& decl, bool is_record);

  const crubit::ffi::Item* _Nullable GetDeclItem(
      clang::Decl* _Nonnull decl) override;
  // Stores the comments of this target in source order.
  void ImportFreeComments();

  // Returns the comment attached to `decl` (or to the copy of `decl` whose
  // source locations are used for comments, see `GetDeclForSourceLocations`),
  // or nullptr if there is none.
  //
  // Precompiled header modules only contain documentation comments (`///`),
  // but Crubit also uses ordinary comments (`//`) as documentation (see
  // `-fparse-all-comments`). So for declarations in files that were loaded
  // from a module, this looks for the comment in `module_comments_` instead of
  // in `ctx_.Comments`.
  const clang::RawComment* _Nullable GetRawComment(
      const clang::Decl& decl) const;

  // Returns the comments in `file`, a file loaded from a precompiled header
  // module, collecting them first if necessary. See `module_comments_`.
  const std::
      map<unsigned, clang::RawComment*>* _Nullable GetModuleCommentsInFile(
          clang::FileID file) const;

  // Returns the copy of `file` loaded from a precompiled header module that
  // comes first in the translation unit, or an invalid FileID if `file` was
  // not loaded from any module.
  clang::FileID GetFirstLoadedFileID(clang::FileEntryRef file) const;

  // Returns whether any redeclaration of `decl` has an `annotate` attribute.
  // Memoized: with header modules, a namespace can have thousands of
  // redeclarations (one for each copy of each header that reopens it).
  bool NamespaceHasAnnotations(const clang::NamespaceDecl& decl);

  // Returns the location at the same position as `location` (i.e. at the same
  // offset in the same file) in the copy of the file that `comments_` are in.
  //
  // With header modules, a header can be in the translation unit several
  // times (e.g. parsed textually, and in several modules), and the
  // representative copies of declarations (see `GetDeclForSourceLocations`)
  // are not necessarily all in the same copy of the header as `comments_`.
  clang::SourceLocation TranslateToCommentFile(
      clang::SourceLocation location) const;

  // If the `macro_constants` feature is enabled, synthesizes `constexpr`
  // variables for the object-like macros of this target that expand to simple
  // constants (see `SynthesizeMacroConstant`). The variables are then imported
  // like any other constant.
  void ImportMacroConstants();

  // Returns false if `type` is a typedef whose declaration (or that of an alias
  // it refers to, or of an enclosing namespace) wasn't imported as a type alias
  // (or namespace), and so isn't in the IR.
  bool IsTypeDeclImported(clang::QualType type);

  clang::Decl* _Nullable CanonicalizeDecl(clang::Decl* _Nonnull decl) const;
  const clang::Decl* _Nullable CanonicalizeDecl(const clang::Decl& decl) const;
  // Like `CanonicalizeDecl`, but only considers the redeclaration chain of
  // `decl`, and not other declarations of the same entity that Clang did not
  // merge into it. See `CanonicalizeUnmergedDuplicates`.
  const clang::Decl* _Nullable CanonicalizeDeclInRedeclChain(
      const clang::Decl& decl) const;
  // Given the result of `CanonicalizeDeclInRedeclChain`, returns a single
  // representative of all the declarations of the same entity in the same
  // namespace, even if Clang didn't merge them into one redeclaration chain.
  // The representative is the same no matter which of them `decl` is.
  //
  // This happens when a header is both parsed textually and loaded from a
  // precompiled header module (e.g. because the header belongs to both the
  // current target and to a dependency): Clang merges declarations with
  // external linkage, but not e.g. typedefs, or variables with internal
  // linkage.
  const clang::Decl* _Nonnull CanonicalizeUnmergedDuplicates(
      const clang::Decl* _Nonnull decl) const;

  std::vector<clang::Decl*> GetCanonicalChildren(
      const clang::DeclContext& decl_context) const;
  // Converts a type to a CcType.
  // TODO(b/251045039): Return a `CcType`.
  llvm::Expected<CcType> ConvertType(
      const clang::Type& type,
      const clang::tidy::lifetimes::ValueLifetimes* _Nullable lifetimes,
      bool nullable, bool assume_lifetimes);
  // Converts a type, without processing attributes.
  // TODO(b/251045039): Return a `CcType`.
  llvm::Expected<CcType> ConvertUnattributedType(
      const clang::Type& type,
      const clang::tidy::lifetimes::ValueLifetimes* _Nullable lifetimes,
      bool nullable, bool assume_lifetimes);
  // Adds the lifetime parameter that a specialization takes for its template
  // argument (see `GetTemplateArgumentLifetimeParam`) to `cpp_type`, the
  // conversion of `type`: either bound to the lifetime written on the
  // argument, if `type` is a use of the specialization, or unbound, if `type`
  // is the template parameter inside it. `has_written_lifetimes` is whether
  // `type` itself was written with lifetimes.
  llvm::Error AddTemplateArgumentLifetime(const clang::Type& type,
                                          bool has_written_lifetimes,
                                          CcType& cpp_type);
  CcType ConvertTypeDecl(clang::NamedDecl* _Nonnull decl);

  // Converts `type` into a CcType, after first importing the Record behind
  // the template instantiation.
  CcType ConvertTemplateSpecializationType(
      const clang::TemplateSpecializationType& type, bool assume_lifetimes);

  // Converts `specialization_decl` into a CcType, instantiating and importing
  // it first if needed.
  CcType ConvertClassTemplateSpecializationDecl(
      clang::ClassTemplateSpecializationDecl& specialization_decl,
      llvm::StringRef type_string);

  // Returns an error `CcType` if `template_decl` belongs to a target that does
  // not support Crubit.
  std::optional<CcType> CheckTemplateCrubitEnabled(
      clang::TemplateDecl& template_decl, llvm::StringRef type_string);

  // Attaches the template arguments of `type` as written at this use site to
  // `converted`, so that per-use information the shared specialization decl
  // cannot carry (e.g. nullability or lifetimes) reaches codegen.
  //
  // Only a single written argument, which must be a type, is recorded, and
  // only if it carries an explicit lifetime or a known nullability.
  // Records nothing if it fails to convert, except that it returns an error
  // type if the argument carries an explicit lifetime annotation, because the
  // lifetime was written down in the source, so dropping it silently would
  // produce bindings that disagree with the header.
  CcType WithAsWrittenTemplateArgs(
      CcType converted, const clang::TemplateSpecializationType& type,
      bool assume_lifetimes);

  // Eagerly instantiates `specialization_decl` (and everything its template
  // arguments name), and returns the diagnostics emitted while doing so, or
  // `std::nullopt` if everything could be instantiated.
  //
  // The result is memoized in `instantiation_attempts_`, which is required for
  // correctness rather than just for speed -- see the comment there.
  std::optional<std::string> CheckSpecializationInstantiable(
      clang::ClassTemplateSpecializationDecl* _Nonnull specialization_decl);
  std::optional<std::string> CheckTemplateArgInstantiable(
      const clang::TemplateArgument& arg);

  bool RefersToOwnedDefinitionImpl(
      const clang::CXXRecordDecl& decl,
      llvm::DenseSet<const clang::CXXRecordDecl*>& visited) const;

  bool IsFeatureEnabledForTarget(const BazelLabel& label,
                                 llvm::StringRef feature) const override;

  llvm::Expected<std::optional<bool>> GetCrubitOverrideDisplayAnnotation(
      const clang::TypeDecl& decl) const;

  llvm::Expected<std::optional<bool>> DetectFormatterForType(
      clang::CanQualType lookup, clang::CanQualType target) const;

  // The different decl importers. Note that order matters: the first importer
  // to successfully match a decl "wins", and no other importers are tried.
  std::vector<std::unique_ptr<DeclImporter>> decl_importers_;
  std::unique_ptr<clang::MangleContext> mangler_;
  // Mangler used *only* for mangling tag type names (see `GetMangledName`).
  //
  // This is always an Itanium mangler, even when the target platform uses
  // another C++ ABI (e.g. the Microsoft ABI).  See `GetMangledName` for why.
  std::unique_ptr<clang::MangleContext> itanium_tag_name_mangler_;
  llvm::DenseMap<const clang::Decl*, ItemCacheEntry> import_cache_;
  // The keys of `import_cache_`, in the order they were inserted. Entries are
  // never removed from `import_cache_`. Its iteration order is randomized
  // between processes, so code whose result depends on the order in which it
  // visits the cache iterates this instead.
  std::vector<const clang::Decl*> import_cache_insertion_order_;
  llvm::DenseSet<const clang::ClassTemplateSpecializationDecl*>
      class_template_instantiations_;
  // Memoizes the outcome of the eager instantiation attempts performed by
  // `CheckSpecializationInstantiable`, keyed by the canonical decl of the
  // specialization. The value holds the diagnostics emitted by the (first and
  // only) instantiation attempt, or `std::nullopt` if it succeeded.
  //
  // This cache is required for correctness, not just for speed: Clang reports
  // the errors of a failed instantiation only once, and leaves behind a
  // complete but ill-formed definition, so later attempts to complete the same
  // type silently succeed.
  llvm::DenseMap<const clang::CXXRecordDecl*, std::optional<std::string>>
      instantiation_attempts_;

  std::vector<const clang::RawComment*> comments_;

  // The variables synthesized by `ImportMacroConstants`, mapped to whether
  // they are typed (see `MacroConstant::is_typed`).
  llvm::DenseMap<const clang::VarDecl*, bool> macro_constant_is_typed_;

  // The parser that parsed the translation unit (see `ImportMacroConstants`).
  clang::Parser& parser_;

  // The declarations that were added to the translation unit while parsing
  // macro constants, e.g. `struct S` for `#define FOO sizeof(struct S)`, or
  // lazily declared builtins. They aren't declared by the C++ headers, so they
  // are never imported (see `GetCanonicalChildren`).
  llvm::DenseSet<const clang::Decl*> decls_from_macro_parsing_;

  // The placeholders for the macros of this target that have no bindings (see
  // `CreateUnsupportedMacroPlaceholder`), mapped to the reason.
  llvm::DenseMap<const clang::VarDecl*, FormattedError>
      unsupported_macro_errors_;

  // The comments in files loaded from precompiled header modules, which Crubit
  // collects itself by lexing the files (whose contents are embedded in the
  // modules), because the modules don't contain ordinary comments. Only the
  // files in `module_comment_files_` have been lexed so far.
  //
  // Populated lazily by `GetModuleCommentsInFile`, hence `mutable`.
  mutable llvm::BumpPtrAllocator module_comments_allocator_;
  mutable clang::RawCommentList module_comments_;
  mutable llvm::DenseSet<clang::FileID> module_comment_files_;
  // With header modules, the copy of each public header that `comments_` are
  // in. Empty without header modules. See `TranslateToCommentFile`.
  llvm::DenseMap<const clang::FileEntry*, clang::FileID> comment_file_ids_;

  // Set of decls that have been successfully imported (i.e. that will be
  // present in the IR output / that will not produce dangling ItemIds in the IR
  // output).
  //
  // Note that this includes non-TypeDecls in the form of using decls.
  llvm::DenseSet<const clang::NamedDecl*> known_type_decls_;
  // Memoizes `CanonicalizeUnmergedDuplicates`.
  mutable llvm::DenseMap<const clang::Decl*, const clang::Decl*>
      unmerged_duplicates_cache_;
  // Memoizes the representative copy of each declaration (with header modules,
  // the copy whose source locations are used for comments and for ordering),
  // and the keys used for ordering locations in precompiled header modules.
  // See `GetRepresentativeCopy` and `GetLoadedPositionKey` in importer.cc.
  mutable SourceOrderCache source_order_cache_;
  // Memoizes `NamespaceHasAnnotations`, by canonical declaration.
  struct NamespaceAnnotations {
    // The most recent redeclaration when `has_annotations` was computed.
    const clang::Decl* _Nullable most_recent_decl = nullptr;
    bool has_annotations = false;
  };
  llvm::DenseMap<const clang::Decl*, NamespaceAnnotations>
      namespace_has_annotations_;

  clang::QualType rs_core_fmt_debug_;
  const clang::ClassTemplateDecl* _Nullable rs_impl_;
  const clang::ClassTemplateDecl* _Nullable rs_std_impl_;

  // Returns the nullability that `type` has in the absence of an explicit
  // annotation: the `#pragma nullability file_default` of the file in which
  // `type` was written, if any.
  //
  // This mirrors the "governing file" logic of the nullability library
  // (`getGoverningFile` in nullability/type_nullability.cc).
  std::optional<clang::NullabilityKind> GetDefaultNullability(
      const clang::Type& type) const;

  // Returns true if `type`, as written, contains a type whose nullability is
  // known: either annotated explicitly, or covered by a
  // `#pragma nullability file_default`. Without either, every nullability in
  // `type` is unspecified, which is exactly what the canonical type says.
  bool ContainsKnownNullability(clang::QualType type) const;

  // The file whose `#pragma nullability file_default` governs types that are
  // spelled directly in the decl currently being imported (i.e. not via a
  // typedef). Set by `ImportDecl`.
  clang::FileID governing_file_;

  // The inherited friend operator that is currently being imported by
  // `ImportInheritedFriendOperators`, if any. `GetOwningTarget` attributes it
  // to the current target, because it is imported as if it were a hidden
  // friend of a record from the current target.
  const clang::FunctionDecl* _Nullable inherited_friend_operator_ = nullptr;
};  // class Importer

}  // namespace crubit

#endif  // CRUBIT_RS_BINDINGS_FROM_CC_IMPORTER_H_
