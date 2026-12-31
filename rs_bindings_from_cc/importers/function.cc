// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#include "rs_bindings_from_cc/importers/function.h"

#include <cstddef>
#include <cstdint>
#include <iterator>
#include <memory>
#include <optional>
#include <set>
#include <string>
#include <string_view>
#include <utility>
#include <variant>
#include <vector>

#include "clang/Sema/Initialization.h"
#include "clang/Sema/Template.h"
#include "common/annotation_reader.h"
#include "common/check.h"
#include "lifetime_annotations/lifetime.h"
#include "lifetime_annotations/lifetime_annotations.h"
#include "lifetime_annotations/lifetime_error.h"
#include "lifetime_annotations/lifetime_symbol_table.h"
#include "lifetime_annotations/type_lifetimes.h"
#include "rs_bindings_from_cc/ast_util.h"
#include "rs_bindings_from_cc/clang_compat_macros.h"
#include "rs_bindings_from_cc/decl_importer.h"
#include "rs_bindings_from_cc/ir.h"
#include "rs_bindings_from_cc/ir_generated.h"
#include "rs_bindings_from_cc/recording_diagnostic_consumer.h"
#include "clang/AST/ASTContext.h"
#include "clang/AST/Attr.h"
#include "clang/AST/Attrs.inc"
#include "clang/AST/Decl.h"
#include "clang/AST/DeclBase.h"
#include "clang/AST/DeclCXX.h"
#include "clang/AST/DeclarationName.h"
#include "clang/AST/Expr.h"
#include "clang/AST/ExprCXX.h"
#include "clang/AST/OperationKinds.h"
#include "clang/AST/RecordLayout.h"
#include "clang/AST/Stmt.h"
#include "clang/AST/Type.h"
#include "clang/Basic/Diagnostic.h"
#include "clang/Basic/DiagnosticIDs.h"
#include "clang/Basic/LLVM.h"
#include "clang/Basic/OperatorKinds.h"
#include "clang/Basic/SourceLocation.h"
#include "clang/Basic/Specifiers.h"
#include "clang/Lex/Lexer.h"
#include "clang/Sema/Scope.h"
#include "clang/Sema/Sema.h"
#include "llvm/ADT/DenseSet.h"
#include "llvm/ADT/STLExtras.h"
#include "llvm/ADT/StringExtras.h"
#include "llvm/ADT/StringRef.h"
#include "llvm/ADT/Twine.h"
#include "llvm/Support/Error.h"
#include "llvm/Support/Path.h"
#include "llvm/Support/raw_ostream.h"

namespace crubit {
namespace {

// A collection of `FormattedError` values that enforces uniqueness.
struct Errors {
  // `btree_set` is used to ensure stable ordering.
  std::set<FormattedError> error_set;
  void Add(FormattedError error) {
    auto result = error_set.insert(std::move(error));
    CRUBIT_CHECK(result.second) << "Duplicated error message";
  }
  void AddStatus(llvm::Error status) {
    Add(FormattedError::FromStatus(std::move(status)));
  }
};

// Appends to `out` the names of the fields of `record_decl` that are annotated
// with `[[clang::require_explicit_initialization]]`, qualified by `prefix`.
//
// This mirrors the propagation performed by Clang when it computes
// `RecordDecl::hasUninitializedExplicitInitFields()`: the bit is set by direct
// fields carrying the attribute, and propagated up from aggregate field types
// and aggregate base classes. Recursion terminates because value containment
// cannot be cyclic.
void CollectExplicitInitFieldNames(const clang::CXXRecordDecl& record_decl,
                                   std::string_view prefix,
                                   std::vector<std::string>& out) {
  // Returns the definition of `type`, if it is a record that (transitively) has
  // fields requiring explicit initialization.
  auto as_explicit_init_record =
      [](clang::QualType type) -> const clang::CXXRecordDecl* {
    const clang::CXXRecordDecl* decl = type->getAsCXXRecordDecl();
    if (decl != nullptr && decl->hasDefinition() &&
        decl->hasUninitializedExplicitInitFields()) {
      return decl;
    }
    return nullptr;
  };

  // Fields of a base class are accessed as if they were direct members, but
  // naming the base class makes the annotation easier to track down.
  for (const clang::CXXBaseSpecifier& base : record_decl.bases()) {
    if (const clang::CXXRecordDecl* decl =
            as_explicit_init_record(base.getType())) {
      CollectExplicitInitFieldNames(
          *decl,
          (llvm::Twine(prefix) + decl->getQualifiedNameAsString() + "::").str(),
          out);
    }
  }

  for (const clang::FieldDecl* field : record_decl.fields()) {
    // Members of an anonymous struct or union are named as if they were direct
    // members, so the prefix is unchanged.
    if (field->getName().empty()) {
      if (const clang::CXXRecordDecl* decl =
              as_explicit_init_record(field->getType())) {
        CollectExplicitInitFieldNames(*decl, prefix, out);
      }
      continue;
    }
    std::string name = (llvm::Twine(prefix) + field->getName()).str();
    if (field->hasAttr<clang::ExplicitInitAttr>()) {
      out.push_back(std::move(name));
      continue;
    }
    if (const clang::CXXRecordDecl* decl =
            as_explicit_init_record(field->getType())) {
      CollectExplicitInitFieldNames(*decl, (llvm::Twine(name) + ".").str(),
                                    out);
    }
  }
}

SafetyAnnotation GetCrubitSafetyAnnotation(const clang::Decl& decl,
                                           Errors& errors) {
  auto maybe_args = GetAnnotateAttrArgs(decl, "crubit_override_unsafe");
  if (!maybe_args) {
    errors.Add(FormattedError::FromStatus(maybe_args.takeError()));
    return SafetyAnnotation::SAFETY_ANNOTATION_UNANNOTATED;
  }
  if (!maybe_args->has_value()) {
    return SafetyAnnotation::SAFETY_ANNOTATION_UNANNOTATED;
  }
  const AnnotateArgs& args = **maybe_args;
  if (args.size() != 1) {
    errors.AddStatus(crubit::InvalidArgumentError(
        "`crubit_override_unsafe` annotation must have exactly one argument"));
    return SafetyAnnotation::SAFETY_ANNOTATION_UNANNOTATED;
  }
  auto is_unsafe = GetExprAsBool(*args[0], decl.getASTContext());
  if (!is_unsafe) {
    errors.Add(FormattedError::FromStatus(is_unsafe.takeError()));
    return SafetyAnnotation::SAFETY_ANNOTATION_UNANNOTATED;
  } else if (*is_unsafe) {
    return SafetyAnnotation::SAFETY_ANNOTATION_UNSAFE;
  } else {
    return SafetyAnnotation::SAFETY_ANNOTATION_DISABLE_UNSAFE;
  }
}

template <typename Attr>
void CollectUnsafeAttr(const clang::Decl& decl, Errors& errors, bool is_safe,
                       SafetyAnnotation& safety) {
  auto attrs = decl.specific_attrs<Attr>();
  if (attrs.empty()) {
    return;
  }
  if (is_safe) {
    errors.Add(
        FormattedError::Formatv("Function is annotated with both `{0}` and "
                                "`CRUBIT_OVERRIDE_UNSAFE(false)`",
                                attrs.begin()->getSpelling()));
    return;
  }
  safety = SafetyAnnotation::SAFETY_ANNOTATION_UNSAFE;
}

SafetyAnnotation GetSafetyAnnotation(const clang::Decl& decl, Errors& errors) {
  SafetyAnnotation safety = GetCrubitSafetyAnnotation(decl, errors);
  bool is_safe = safety == SafetyAnnotation::SAFETY_ANNOTATION_DISABLE_UNSAFE;
  CollectUnsafeAttr<clang::UnsafeBufferUsageAttr>(decl, errors, is_safe,
                                                  safety);

  CollectUnsafeAttr<clang::RequiresCapabilityAttr>(decl, errors, is_safe,
                                                   safety);
  return safety;
}

// Applies the ref qualifier to the `this` pointer.
//
// Assume `f` is a method in `void f() && $a`. Converting the `this` parameter
// type of `f` will result in a pointer type, even though the method is rvalue
// ref qualified and has a lifetime. This function will update the `this`
// parameter type to be an rvalue reference instead.
void ApplyRefQualifierToThisPointer(CcType& this_param_type,
                                    clang::RefQualifierKind ref_qualifier_kind,
                                    bool assumed_lifetimes_enabled) {
  // The CcType of `this` should always be a pointer.
  CRUBIT_CHECK(this_param_type.variant().has_pointer());
  auto* pointer = this_param_type.mutable_variant()->mutable_pointer();

  // Now we go back and fix the `this` parameter type to be a reference
  // if it was a rvalue ref qualified and had a lifetime.
  if ((assumed_lifetimes_enabled || pointer->has_lifetime()) &&
      ref_qualifier_kind == clang::RefQualifierKind::RQ_RValue) {
    // It was just a non null pointer, but because of the rvalue ref
    // qualification, it should be an rvalue reference.
    CRUBIT_CHECK(pointer->kind() == PointerTypeKind::NON_NULL);
    pointer->set_kind(PointerTypeKind::R_VALUE_REF);
  }
}

// Returns true if `type` is one of the C++ comparison category types:
// `std::strong_ordering`, `std::weak_ordering`, or `std::partial_ordering`.
// (Returns false for references to these types.)
bool IsComparisonCategoryType(clang::QualType type) {
  const clang::CXXRecordDecl* record_decl = type->getAsCXXRecordDecl();
  if (record_decl == nullptr || !record_decl->isInStdNamespace() ||
      !record_decl->getIdentifier()) {
    return false;
  }
  llvm::StringRef name = record_decl->getName();
  return name == "strong_ordering" || name == "weak_ordering" ||
         name == "partial_ordering";
}

}  // namespace

static bool IsInStdNamespace(const clang::FunctionDecl* decl) {
  const clang::DeclContext* context = decl->getDeclContext();
  while (context) {
    if (context->isStdNamespace()) {
      return true;
    }
    context = context->getParent();
  }
  return false;
}

Identifier FunctionDeclImporter::GetTranslatedParamName(
    const clang::ParmVarDecl* param_decl) {
  int param_pos = param_decl->getFunctionScopeIndex();
  llvm::Expected<TranslatedIdentifier> name =
      ictx_.GetTranslatedIdentifier(*param_decl);
  if (!name) {
    return {
        Identifier((llvm::Twine("__param_") + llvm::Twine(param_pos)).str())};
  }
  // Look through pointers, references and arrays: `const TArgs&... args` or
  // `TArgs*... args` expand to one parameter per pack element just like
  // `TArgs... args` does, and all of them would otherwise share a name.
  //
  // Check every layer, not only the innermost type: if a pack element is
  // itself a pointer (e.g. `TArgs... args` with `TArgs = {Foo*}`), the
  // substituted type is the pointer, and stripping it loses the substitution.
  clang::QualType type = param_decl->getType();
  while (true) {
    if (auto* sttpt = type->getAs<clang::SubstTemplateTypeParmType>();
        sttpt && sttpt->getReplacedParameter()->isParameterPack()) {
      // Avoid giving the same name to all parameters expanded from a pack.
      return {Identifier((llvm::Twine("__") + name->rs_identifier().Ident() +
                          "_" + llvm::Twine(param_pos))
                             .str())};
    }
    if (type->isPointerType() || type->isReferenceType()) {
      type = type->getPointeeType();
    } else if (const clang::ArrayType* array_type =
                   ictx_.ctx_.getAsArrayType(type)) {
      type = array_type->getElementType();
    } else {
      break;
    }
  }
  return Identifier(std::string((*name).rs_identifier().Ident()));
}

namespace {

// Whether pointer field protection (PFP) signs `field`'s pointer.
bool IsPFPField(const clang::FieldDecl& field) {
#if LLVM_DEV_DATE_GE(20260219)
  // Clang gained PFP in
  // https://github.com/llvm/llvm-project/commit/370d7ce58011eccfab8105eddbc028cc09c4c5e5
  //
  // Called through an instance, since isPFPField was a const member before
  // https://github.com/llvm/llvm-project/commit/79230407a26e8d7de47e4c8e7b7f7b0d63bee00c
  // made it static.
  return field.getASTContext().isPFPField(&field);
#else
  return false;
#endif
}

bool FunctionInStdOrSystemHeaderWithReservedName(
    const ImportContext& ictx, const clang::FunctionDecl& function_decl) {
  bool is_in_system_hdr = ictx.IsInSystemHeader(function_decl.getLocation());
  if (IsInStdNamespace(&function_decl) || is_in_system_hdr) {
    if (clang::IdentifierInfo* id = function_decl.getIdentifier()) {
      llvm::StringRef name = id->getName();
      bool underscore_underscore = name.starts_with("__");
      bool underscore_capital = name.starts_with("_") && name.size() > 1 &&
                                'A' <= name[1] && name[1] <= 'Z';
      if (underscore_underscore || underscore_capital) {
        return true;
      }
    }
  }
  return false;
}

bool FunctionNameIsIdentifier(clang::FunctionDecl& function_decl) {
  return function_decl.getDeclName().getNameKind() ==
         clang::DeclarationName::Identifier;
}

bool FunctionBodyIsDefinedInHeader(const ImportContext& ictx,
                                   const clang::FunctionDecl* function_decl) {
  if (function_decl == nullptr) {
    return false;
  }
  const clang::FunctionDecl* def = nullptr;
  if (!function_decl->hasBody(def) || def == nullptr) {
    return false;
  }
  const clang::FunctionDecl* pattern = def->getTemplateInstantiationPattern();
  const clang::FunctionDecl* target_decl = def;
  if (pattern != nullptr) {
    const clang::FunctionDecl* pattern_def = nullptr;
    if (pattern->hasBody(pattern_def) && pattern_def != nullptr) {
      target_decl = pattern_def;
    } else {
      target_decl = pattern;
    }
  }

  clang::SourceManager& source_manager =
      function_decl->getASTContext().getSourceManager();
  clang::SourceLocation loc = target_decl->getLocation();
  if (loc.isInvalid()) {
    return false;
  }
  if (loc.isMacroID()) {
    loc = source_manager.getExpansionLoc(loc);
  }
  if (source_manager.isInMainFile(loc) ||
      source_manager.isWrittenInMainFile(loc) ||
      source_manager.isWrittenInCommandLineFile(loc) ||
      source_manager.isWrittenInScratchSpace(loc)) {
    return false;
  }
  if (ictx.IsInSystemHeader(loc)) {
    return true;
  }
  std::optional<llvm::StringRef> filename =
      source_manager.getNonBuiltinFilenameForID(source_manager.getFileID(loc));
  if (!filename.has_value()) {
    return false;
  }
  llvm::StringRef ext = llvm::sys::path::extension(*filename);
  static constexpr llvm::StringRef kHeaderExtensions[] = {
      ".h", ".H", ".hh", ".hpp", ".hxx", ".h++", ".inc", ".inl", ".def", ".tcc",
  };
  return llvm::is_contained(kHeaderExtensions, ext);
}

struct PropertyFieldInfo {
  CcType type;
  size_t offset;
  clang::QualType qual_type;
};

std::optional<PropertyFieldInfo> GetPropertyFieldInfo(
    ImportContext& ictx, const clang::CXXRecordDecl* receiver_record,
    const clang::Expr* expr, const clang::ParmVarDecl* self_param = nullptr) {
  // Matches: `<a>.<b>` or `<a>-><b>` (or implicit `<b>` for `this-><b>`).
  auto* member_expr = clang::dyn_cast_or_null<clang::MemberExpr>(expr);
  if (!member_expr) {
    return std::nullopt;
  }

  if (!member_expr->isImplicitAccess()) {
    const clang::Expr* base = member_expr->getBase()->IgnoreParenImpCasts();
    if (self_param != nullptr) {
      // Matches free-function receiver access: `<self_param>.<b>`.
      const auto* decl_ref = clang::dyn_cast<clang::DeclRefExpr>(base);
      if (!decl_ref || decl_ref->getDecl() != self_param) {
        return std::nullopt;
      }
    } else if (!clang::isa<clang::CXXThisExpr>(base)) {
      // Matches explicit `this` access in a member function: `this-><b>`.
      return std::nullopt;
    }
  } else if (self_param != nullptr) {
    // Free functions cannot have implicit `this-><b>` member access.
    return std::nullopt;
  }

  // Matches direct non-bitfield data member access: `<a>.<field>`.
  auto* field_decl =
      clang::dyn_cast_or_null<clang::FieldDecl>(member_expr->getMemberDecl());
  if (!field_decl || field_decl->isBitField() ||
      field_decl->getType().isVolatileQualified() ||
      member_expr->getType().isVolatileQualified()) {
    return std::nullopt;
  }

  auto* record_decl = field_decl->getParent();
  if (!record_decl || record_decl->isDependentContext() ||
      !record_decl->isCompleteDefinition()) {
    return std::nullopt;
  }
  // The offset below is relative to the record that declares the field, so it
  // is only meaningful if that is also the receiver's record (not a base).
  if (receiver_record == nullptr ||
      record_decl->getCanonicalDecl() != receiver_record->getCanonicalDecl()) {
    return std::nullopt;
  }
  // Under pointer field protection (PFP), a protected field holds a signed
  // pointer: C++ loads authenticate it and C++ stores sign it. A direct access
  // from Rust would read the signed bits as a pointer, or store a pointer that
  // the next C++ load fails to authenticate. Such fields are only accessed
  // through a thunk. Bindings are generated with the same compiler flags as the
  // C++ code (in particular `-fexperimental-pointer-field-protection-abi`), so
  // this matches the layout that C++ uses.
  if (IsPFPField(*field_decl)) {
    return std::nullopt;
  }
  CcType type = ictx.ConvertQualType(field_decl->getType(),
                                     /*lifetimes=*/nullptr, /*nullable=*/true,
                                     ictx.AreAssumedLifetimesEnabledForTarget(
                                         ictx.GetOwningTarget(*record_decl)));

  const clang::ASTRecordLayout& layout =
      record_decl->getASTContext().getASTRecordLayout(record_decl);
  size_t offset = layout.getFieldOffset(field_decl->getFieldIndex());

  // A consumer of `RustBody` may read or write the field with a typed
  // access, which requires the field to be aligned for its type in every object
  // of this record type. That is the case only if both the offset of the field
  // and the alignment of the record are multiples of the alignment of the
  // field's type. Records with a packed layout (`__attribute__((packed))`, or a
  // `#pragma pack(N)` which lowers the alignment of a field) can break either
  // condition: a field at offset 0 is still misaligned whenever the packed
  // record that contains it is.
  //
  // The alignment of the field's type is taken from its canonical type, because
  // that is the type the field is accessed as in Rust: a typedef with an
  // `aligned` attribute can lower the alignment of a C++ type, but not of the
  // Rust type that the typedef is mapped to.
  clang::ASTContext& ast_context = record_decl->getASTContext();
  int64_t type_align_in_bits = static_cast<int64_t>(
      ast_context.getTypeAlign(field_decl->getType().getCanonicalType()));
  int64_t record_align_in_bits =
      static_cast<int64_t>(ast_context.toBits(layout.getAlignment()));
  if (type_align_in_bits <= 0 || offset % type_align_in_bits != 0 ||
      record_align_in_bits % type_align_in_bits != 0) {
    return std::nullopt;
  }

  return PropertyFieldInfo{
      .type = std::move(type),
      .offset = offset,
      .qual_type = field_decl->getType(),
  };
}

bool ZeroInitIsAllZeroBytes(const clang::ASTContext& ast_context,
                            const clang::CXXRecordDecl& record_decl);

// Returns true if zero-initializing an object of type `type` is known to
// produce all zero bytes. This is not the case for:
//
// * pointers to members, whose null value is not all zero bytes in common ABIs
//   (for example, a null pointer to data member is -1 in the Itanium C++ ABI),
// * pointers whose null value is not all zero bytes on the target, and
// * fields protected by pointer field protection, which are stored in an
//   encoded form.
//
// The check looks through arrays, fields, and base classes. It is similar to
// `clang::CodeGen::CodeGenTypes::isZeroInitializable`, which is not available
// outside of Clang's code generation, but conservatively treats all pointers to
// members as not zero-initializable.
bool ZeroInitIsAllZeroBytes(const clang::ASTContext& ast_context,
                            clang::QualType type) {
  type = ast_context.getBaseElementType(type).getCanonicalType();
  if (type->isMemberPointerType()) {
    return false;
  }
  if (type->isPointerType() || type->isNullPtrType()) {
    return ast_context.getTargetNullPointerValue(type) == 0;
  }
  const clang::CXXRecordDecl* record_decl = type->getAsCXXRecordDecl();
  if (record_decl == nullptr) {
    return true;
  }
  record_decl = record_decl->getDefinition();
  return record_decl != nullptr &&
         ZeroInitIsAllZeroBytes(ast_context, *record_decl);
}

bool ZeroInitIsAllZeroBytes(const clang::ASTContext& ast_context,
                            const clang::CXXRecordDecl& record_decl) {
  for (const clang::CXXBaseSpecifier& base : record_decl.bases()) {
    if (!ZeroInitIsAllZeroBytes(ast_context, base.getType())) {
      return false;
    }
  }
  for (const clang::FieldDecl* field : record_decl.fields()) {
    if (IsPFPField(*field) ||
        !ZeroInitIsAllZeroBytes(ast_context, field->getType())) {
      return false;
    }
  }
  return true;
}

// Returns the Rust body of a constructor, if any.
//
// A trivial default constructor leaves the object uninitialized. The C++ thunk
// for it value-initializes the object instead (`crubit::construct_at(p)`),
// which zero-initializes it. If that produces all zero bytes, the constructor
// can be implemented without a thunk, by filling the object with zero bytes.
std::optional<crubit::ffi::RustBody> GetConstructorRustBody(
    const clang::CXXConstructorDecl* ctor_decl) {
  if (!ctor_decl->isDefaultConstructor() || !ctor_decl->isTrivial() ||
      ctor_decl->isDeleted()) {
    return std::nullopt;
  }
  const clang::CXXRecordDecl* record_decl = ctor_decl->getParent();
  if (!ZeroInitIsAllZeroBytes(record_decl->getASTContext(), *record_decl)) {
    return std::nullopt;
  }
  crubit::ffi::RustBody rust_body;
  rust_body.set_zero_init();
  return rust_body;
}

std::optional<crubit::ffi::RustBody> GetRustBody(
    ImportContext& ictx, const clang::FunctionDecl* function_decl) {
  // A constructor initializes a new object rather than updating an existing
  // one, so it is never a getter or setter, even if its body has the same shape
  // as a setter's: `S(int x) { x_ = x; }`.
  if (const auto* ctor_decl =
          clang::dyn_cast<clang::CXXConstructorDecl>(function_decl)) {
    return GetConstructorRustBody(ctor_decl);
  }
  auto* method_decl = clang::dyn_cast<clang::CXXMethodDecl>(function_decl);
  bool is_instance_method = method_decl && method_decl->isInstance();
  // Matches single-parameter free functions taking a record reference:
  // `<T> f(const <R>& s)` or `<T> f(<R>& s)`.
  bool is_free_getter_candidate =
      !is_instance_method && function_decl->getNumParams() == 1 &&
      !function_decl->getReturnType()->isVoidType() &&
      function_decl->getParamDecl(0)->getType()->isReferenceType() &&
      function_decl->getParamDecl(0)
          ->getType()
          .getNonReferenceType()
          ->isRecordType();
  if (!is_instance_method && !is_free_getter_candidate) {
    return std::nullopt;
  }

  // A virtual accessor must be called through the vtable: the final overrider
  // may not read this field, or any field, at all. Describing it as a getter or
  // setter would let a consumer replace the call with a direct field access and
  // silently devirtualize it. (Compare `can_skip_cc_thunk`, which keeps a C++
  // thunk for virtual methods for the same reason.)
  if (method_decl != nullptr && method_decl->isVirtual()) {
    return std::nullopt;
  }

  // Matches zero-arg member getter `<T> get() const` or free getter `<T>
  // get(const <R>& s)`.
  bool is_getter_candidate =
      is_free_getter_candidate ||
      (is_instance_method && method_decl->param_empty() &&
       !method_decl->getReturnType()->isVoidType());
  // Matches single-arg non-const void member setter: `void set(<T> v)`.
  bool is_setter_candidate = is_instance_method && !method_decl->isConst() &&
                             method_decl->getNumParams() == 1 &&
                             method_decl->getReturnType()->isVoidType();
  if (!is_getter_candidate && !is_setter_candidate) {
    return std::nullopt;
  }

  const clang::FunctionDecl* def = nullptr;
  if (!function_decl->hasBody(def)) {
    return std::nullopt;
  }
  auto* method_def = clang::dyn_cast_or_null<clang::CXXMethodDecl>(def);
  if (is_instance_method && (!method_def || !method_def->isInstance())) {
    return std::nullopt;
  }

  // Extra checks against the definition.
  if (is_free_getter_candidate) {
    if (def->getNumParams() != 1 || def->getReturnType()->isVoidType() ||
        !def->getParamDecl(0)->getType()->isReferenceType() ||
        !def->getParamDecl(0)
             ->getType()
             .getNonReferenceType()
             ->isRecordType()) {
      return std::nullopt;
    }
  } else if (is_getter_candidate) {
    if (!method_def->param_empty() ||
        method_def->getReturnType()->isVoidType()) {
      return std::nullopt;
    }
  } else {
    if (method_def->isConst() || method_def->getNumParams() != 1 ||
        !method_def->getReturnType()->isVoidType()) {
      return std::nullopt;
    }
  }

  if (def->isWeak() || !FunctionBodyIsDefinedInHeader(ictx, def)) {
    return std::nullopt;
  }

  // Matches a single-statement function body: `{ <stmt>; }`.
  const clang::Stmt* body = def->getBody();
  auto* compound_stmt = clang::dyn_cast_or_null<clang::CompoundStmt>(body);
  if (!compound_stmt || compound_stmt->size() != 1) {
    return std::nullopt;
  }

  if (is_getter_candidate) {
    // Matches: `return <ret_expr>;`.
    auto* return_stmt =
        clang::dyn_cast<clang::ReturnStmt>(compound_stmt->body_back());
    if (!return_stmt || !return_stmt->getRetValue()) {
      return std::nullopt;
    }

    const clang::Expr* ret_expr =
        return_stmt->getRetValue()->IgnoreParenImpCasts();
    // Unwraps trivial copy/move construction when returning a class/struct
    // field by value: `return <T>(<a>.<b>);` -> `<a>.<b>`.
    if (const auto* ctor = clang::dyn_cast<clang::CXXConstructExpr>(ret_expr);
        ctor != nullptr && ctor->getNumArgs() == 1 &&
        ctor->getConstructor()->isCopyOrMoveConstructor() &&
        ctor->getConstructor()->isTrivial()) {
      ret_expr = ctor->getArg(0)->IgnoreParenImpCasts();
    }
    // Matches: `return <a>.<b>;` or `return this-><b>;` or `return <b>;`.
    const clang::ParmVarDecl* self_param =
        is_free_getter_candidate ? def->getParamDecl(0) : nullptr;
    const clang::CXXRecordDecl* receiver_record =
        self_param != nullptr
            ? self_param->getType().getNonReferenceType()->getAsCXXRecordDecl()
            : method_def->getParent();
    std::optional<PropertyFieldInfo> field_info =
        GetPropertyFieldInfo(ictx, receiver_record, ret_expr, self_param);
    if (!field_info) {
      return std::nullopt;
    }
    // TODO(b/482092715): relax this restriction and allow conversions where
    // possible.
    if (def->getReturnType().getCanonicalType() !=
        field_info->qual_type.getCanonicalType()) {
      return std::nullopt;
    }
    crubit::ffi::RustBody rust_body;
    *rust_body.mutable_read_field()->mutable_type() =
        std::move(field_info->type);
    rust_body.mutable_read_field()->set_offset(field_info->offset);
    return rust_body;
  } else {
    const clang::Expr* expr =
        clang::dyn_cast<clang::Expr>(compound_stmt->body_back());
    if (!expr) {
      return std::nullopt;
    }
    if (auto* ewc = clang::dyn_cast<clang::ExprWithCleanups>(expr)) {
      expr = ewc->getSubExpr();
    }
    if (!expr) {
      return std::nullopt;
    }
    expr = expr->IgnoreParenImpCasts();

    const clang::Expr* lhs = nullptr;
    const clang::Expr* rhs = nullptr;
    if (auto* bin_op = clang::dyn_cast<clang::BinaryOperator>(expr)) {
      // Matches built-in assignment: `<lhs> = <rhs>;`.
      if (bin_op->getOpcode() == clang::BO_Assign) {
        lhs = bin_op->getLHS()->IgnoreParenImpCasts();
        rhs = bin_op->getRHS()->IgnoreParenImpCasts();
      }
    } else if (auto* op_call =
                   clang::dyn_cast<clang::CXXOperatorCallExpr>(expr)) {
      // Matches overloaded assignment operator: `<lhs>.operator=(<rhs>);`.
      if (op_call->getOperator() == clang::OO_Equal &&
          op_call->getNumArgs() == 2) {
        lhs = op_call->getArg(0)->IgnoreParenImpCasts();
        rhs = op_call->getArg(1)->IgnoreParenImpCasts();
      }
    }
    if (!lhs || !rhs) {
      return std::nullopt;
    }

    // Matches `<rhs>` referencing the setter's parameter: `<lhs> = <param>;`.
    auto* decl_ref = clang::dyn_cast<clang::DeclRefExpr>(rhs);
    if (!decl_ref) {
      return std::nullopt;
    }
    if (decl_ref->getDecl() != method_def->getParamDecl(0) &&
        decl_ref->getDecl() != method_decl->getParamDecl(0)) {
      return std::nullopt;
    }

    // Matches `<lhs>` accessing a field on `this`: `this-><b> = <param>;` or
    // `<b> = <param>;`.
    std::optional<PropertyFieldInfo> field_info =
        GetPropertyFieldInfo(ictx, method_def->getParent(), lhs);
    if (!field_info) {
      return std::nullopt;
    }
    // TODO(b/482092715): relax this restriction and allow conversions where
    // possible.
    if (method_def->getParamDecl(0)->getType().getCanonicalType() !=
        field_info->qual_type.getCanonicalType()) {
      return std::nullopt;
    }
    crubit::ffi::RustBody rust_body;
    *rust_body.mutable_write_field()->mutable_type() =
        std::move(field_info->type);
    rust_body.mutable_write_field()->set_offset(field_info->offset);
    return rust_body;
  }
}

// Formats a C++ function declaration's signature and body for inline_cpp!
// token generation.
// Note: This does not return raw source text verbatim from the file, but
// rather a formatted string combining printed parameter types, return type,
// and body tokens so Rust macro codegen can parse it.
std::optional<std::string> GetFunctionSourceText(
    const clang::ASTContext& ast_ctx, const clang::SourceManager& sm,
    const clang::FunctionDecl* function_decl, bool carcinize) {
  const clang::Stmt* body = function_decl->getBody();
  if (!carcinize || body == nullptr || function_decl->isImplicit()) {
    return std::nullopt;
  }

  bool invalid = false;
  llvm::StringRef body_text =
      clang::Lexer::getSourceText(clang::CharSourceRange::getTokenRange(
                                      body->getBeginLoc(), body->getEndLoc()),
                                  sm, ast_ctx.getLangOpts(), &invalid);
  if (invalid) {
    return std::nullopt;
  }

  return body_text.str();
}

}  // namespace

std::unique_ptr<crubit::ffi::Item> FunctionDeclImporter::Import(
    clang::FunctionDecl* function_decl) {
  if (!ictx_.IsFromCurrentTarget(*function_decl)) return nullptr;
  if (function_decl->isDeleted()) return nullptr;
  // Like deduction guide templates (see FunctionTemplateDeclImporter), non-
  // template deduction guides aren't functions, and can't be mangled.
  if (clang::isa<clang::CXXDeductionGuideDecl>(function_decl)) return nullptr;
  const bool only_import_types =
      ictx_.IsFeatureEnabledForCurrentTarget("types") &&
      !ictx_.IsFeatureEnabledForCurrentTarget("supported");
  if (!must_bind_ && only_import_types &&
      FunctionNameIsIdentifier(*function_decl)) {
    return nullptr;
  }
  if (FunctionInStdOrSystemHeaderWithReservedName(ictx_, *function_decl)) {
    return ictx_.ImportUnsupportedItem(
        *function_decl, std::nullopt,
        {FormattedError::Static("Internal functions from the standard "
                                "library are not supported")},
        must_bind_);
  }
  // Method is private, we don't need to import it.
  if (auto* method_decl =
          clang::dyn_cast<clang::CXXMethodDecl>(function_decl)) {
    switch (method_decl->getAccess()) {
      case clang::AS_public:
        break;
      case clang::AS_protected:
      case clang::AS_private:
      case clang::AS_none:
        // No need for IR to include Func representing private methods.
        // TODO(b/475810473): Revisit this for protected methods.
        return nullptr;
    }
  }

  llvm::Expected<TranslatedUnqualifiedIdentifier> translated_name =
      ictx_.GetTranslatedName(*function_decl);
  if (!translated_name) {
    return ictx_.ImportUnsupportedItem(
        *function_decl, std::nullopt,
        {FormattedError::PrefixedStrCat(
            "Function name is not supported",
            llvm::toString(translated_name.takeError()))},
        must_bind_);
  }

  auto enclosing_item_id = ictx_.GetEnclosingItemId(function_decl);
  if (!enclosing_item_id) {
    return ictx_.ImportUnsupportedItem(
        *function_decl, std::nullopt,
        {FormattedError::FromStatus(enclosing_item_id.takeError())},
        must_bind_);
  }

  // Reports an unsupported function with the given error.
  //
  // This is preferred to invoking `ImportUnsupportedItem` directly because it
  // ensures that the path is set correctly. Note that this cannot be used above
  // because the enclosing item ID and translated name are not yet available.
  auto unsupported = [this, &translated_name = *translated_name,
                      &enclosing_item_id = *enclosing_item_id,
                      function_decl](FormattedError error) {
    return ictx_.ImportUnsupportedItem(
        *function_decl, translated_name.cc_identifier, enclosing_item_id,
        {std::move(error)}, must_bind_);
  };

  if (function_decl->isWeakImported()) {
    return unsupported(FormattedError::Static("Function is weakly imported"));
  }

  // A record that (transitively) has a field annotated
  // `[[clang::require_explicit_initialization]]` (e.g. via
  // `ABSL_REQUIRE_EXPLICIT_INIT`) cannot be default-constructed: the thunk we
  // would generate (`crubit::construct_at(__this)`) value-initializes the
  // record, which fails to compile with `-Wuninitialized-explicit-init`. Note
  // that Clang clears this bit for non-aggregates, where the attribute is
  // ignored.
  if (const auto* constructor_decl =
          clang::dyn_cast<clang::CXXConstructorDecl>(function_decl);
      constructor_decl != nullptr && constructor_decl->getNumParams() == 0 &&
      constructor_decl->getParent()->hasUninitializedExplicitInitFields()) {
    std::vector<std::string> field_names;
    CollectExplicitInitFieldNames(*constructor_decl->getParent(), "",
                                  field_names);
    return unsupported(FormattedError::Formatv(
        "Cannot be default-constructed: fields {0} require explicit "
        "initialization.",
        [&]() {
          std::string out;
          for (size_t i = 0; i < field_names.size(); ++i) {
            if (i > 0) out += ", ";
            out += "`" + field_names[i] + "`";
          }
          return out;
        }()));
  }

  // We should only import methods of class template specializations
  // that can be instantiated: the template may spell out the method,
  // but it's not guaranteed to be instantiable for the template parameter(s);
  // importing an un-instantiable method causes Crubit to generate a thunk to
  // invoke this method, which triggers instantiation when compiling the
  // generated bindings, which fails the build.
  clang::FunctionDecl* template_decl_for_method =
      function_decl->getInstantiatedFromMemberFunction();
  if (template_decl_for_method) {
    if (!ictx_.invocation_.should_instantiate_template_from_path(
            ictx_.sema_.getSourceManager(),
            template_decl_for_method->getLocation())) {
      return unsupported(FormattedError::Static(
          "Function template instantiation forbidden by blocklist"));
    }
    if (!AreFunctionConstraintsSatisfied(ictx_, function_decl)) {
      return unsupported(
          FormattedError::Static("Function constraints are not satisfied"));
    }
    // It turns out that some of the functions marked with
    // `__attribute__((exclude_from_explicit_instantiation))` can cause us to
    // generate invalid bindings. For example, std::forward_list::sort() is
    // marked with _LIBCPP_HIDE_FROM_ABI (which includes
    // exclude_from_explicit_instantiations); sort() does not compile for types
    // that don't work with __less<>(). Previously, we avoided instantiating
    // these entirely because of some alleged instability in clang (though we
    // still tried to generate bindings for them!).
    //
    // We can either instantiate these functions (as we do now) or possibly
    // allowlist them. We can't just unconditionally try to bind them because
    // we will generate bad code.
    //
    // Note that inline definitions (`void sort() { sort(__less<>()); }`)
    // are considered to be "defined" even if we don't try and instantiate
    // their dependencies.
    //
    // We attempt to instantiate as many transitive templates as we can.
    // The first time a template is instantiated, we'll get diagnostics from
    // Clang (for substitution failure, bad static_asserts, etc). We only get
    // these once. However, we can (and, as it turns out, we must) still crawl
    // the AST of already-instantiated templates to check for error conditions.
    //
    // We have also explored using typechecking functions in Sema directly to
    // detect bad instantiations (e.g., by building up a function definition
    // that looks exactly like a Crubit thunk and trying to typecheck that).
    // This does not work, presumably because Clang does not re-check for
    // deeply broken instantiations (like ones that have RecoveryExprs in them)
    // until some subsequent full AST traversal like lowering to LLVM.
    auto point_of_instantiation = function_decl->getPointOfInstantiation();
    // Point of instantiation is invalid if Crubit is eagerly
    // instantiating a method of a class template specialization.
    if (point_of_instantiation.isInvalid()) {
      point_of_instantiation = function_decl->getLocation();
    }
    crubit::RecordingDiagnosticConsumer diagnostic_recorder =
        crubit::RecordDiagnosticsAndMarkFailedInstantiations(ictx_, [&] {
          // Generally, clang is able to instantiate templates like this even
          // after parsing completes. However, in rare cases it accesses
          // transient parsing state (Scope) which was already cleaned up.
          //
          // HACK: We need to create a fake TU scope to avoid a crash in
          // `clang::Sema::InstantiateFunctionDefinition` when it tries to
          // access the translation unit scope, which it incorrectly assumes
          // is always non-null. This should be fixed in clang.
          //
          // Specifically, the crash happens when Crubit instantiates a
          // class template with a defaulted copy constructor, introducing
          // lazily-injected builtins such as `memcpy` to be introduced to the
          // TU scope.
          //
          // See b/401857961 where this was observed and cl/265779405 where a
          // similar issue was fixed in CLIF.
          FakeTUScope fake_tu_scope(ictx_);
          ictx_.sema_.InstantiateFunctionDefinition(point_of_instantiation,
                                                    function_decl);
          // Check that any newly discovered dependencies can be instantiated.
          ictx_.sema_.PerformPendingInstantiations();
        });
    std::string diagnostics =
        diagnostic_recorder.ConcatenatedDiagnostics("Diagnostics emitted:\n");
    if (diagnostic_recorder.getNumErrors() != 0) {
      // Clang considers the function decl valid even fatal diagnostics is
      // emitted during instantiation. However, such diagnostics would fail
      // compilation of generated bindings, so it's invalid as far as Crubit
      // is concerned, thus set it as invalid here.
      function_decl->setInvalidDecl();
      return unsupported(FormattedError::PrefixedStrCat(
          "Failed to instantiate the function/method template", diagnostics));
    } else if (auto invalid_decl_name =
                   GetInvalidCallTarget(ictx_, function_decl);
               !invalid_decl_name.empty()) {
      // TODO(zarko): This error message doesn't appear in the output code,
      return unsupported(FormattedError::PrefixedStrCat(
          "Instantiating this template relies on an invalid decl",
          invalid_decl_name));
    }
  }
  if (function_decl->isInvalidDecl()) {
    return unsupported(
        FormattedError::Static("Function declaration is considered invalid"));
  }
  // See DefineDefaultedFunction in SemaDeclCXX.cpp.
  // TODO(zarko): This is intentionally very narrow in scope (just for
  // copy assignments) right now. See b/436870965.
  if (auto defaulted_kind =
#if LLVM_DEV_DATE_GE(20260818)
          // The new API has been introduced in
          // https://github.com/llvm/llvm-project/commit/ab547095ead5464dc024d66264d9b8a987f429f3
      function_decl->getDefaultedFunctionKind();
#else
          ictx_.sema_.getDefaultedFunctionKind(function_decl);
#endif
      defaulted_kind.isSpecialMember()) {
    // TODO(zarko): Possibly eliminate a redundant check here (have we done this
    // already if function_decl is a function template that is also defaulted?)
    if (auto target = GetInvalidCallTarget(ictx_, function_decl);
        !target.empty()) {
      return unsupported(FormattedError::PrefixedStrCat(
          "Defaulted function relies on an invalid decl", target));
    }
  }

  bool assumed_lifetimes_enabled = ictx_.AreAssumedLifetimesEnabledForTarget(
      ictx_.GetOwningTarget(*function_decl));
  clang::tidy::lifetimes::LifetimeSymbolTable lifetime_symbol_table;
  std::optional<clang::tidy::lifetimes::FunctionLifetimes> lifetimes;
  std::vector<std::string> lifetime_inputs;
  Errors errors;

  if (assumed_lifetimes_enabled) {
    auto lifetime_inputs_or_err =
        CollectLifetimeInputs(ictx_.sema_.getASTContext(), function_decl);
    if (!lifetime_inputs_or_err) {
      errors.Add(
          FormattedError::FromStatus(lifetime_inputs_or_err.takeError()));
    } else {
      lifetime_inputs.reserve(lifetime_inputs_or_err->size());
      llvm::transform(*lifetime_inputs_or_err,
                      std::back_inserter(lifetime_inputs),
                      [](llvm::StringRef lifetime_view) {
                        return std::string(lifetime_view);
                      });
    }
  } else {
    llvm::Expected<clang::tidy::lifetimes::FunctionLifetimes> lifetimes_or_err =
        clang::tidy::lifetimes::GetLifetimeAnnotations(
            function_decl, *ictx_.invocation_.lifetime_context_,
            &lifetime_symbol_table);
    if (lifetimes_or_err) {
      lifetimes = std::move(*lifetimes_or_err);
    } else {
      using clang::tidy::lifetimes::LifetimeError;
      llvm::Error remaining_err = llvm::handleErrors(
          lifetimes_or_err.takeError(),
          [](std::unique_ptr<LifetimeError> lifetime_err) -> llvm::Error {
            switch (lifetime_err->type()) {
              case LifetimeError::Type::ElisionNotEnabled:
              case LifetimeError::Type::CannotElideOutputLifetimes:
                // If elision is not enabled or output lifetimes cannot be
                // elided, we want to import the function with raw lifetime-less
                // pointers. Just return success here; this will leave the
                // `lifetimes` optional empty, and we will then handle this
                // accordingly below.
                return llvm::Error::success();
                break;
              default:
                return llvm::Error(std::move(lifetime_err));
                break;
            }
          });
      if (remaining_err) {
        return unsupported(FormattedError::PrefixedStrCat(
            "Unable to get lifetime annotations",
            llvm::toString(std::move(remaining_err))));
      }
    }
  }

  std::vector<crubit::ffi::FuncParam> params;
  if (auto* method_decl =
          clang::dyn_cast<clang::CXXMethodDecl>(function_decl)) {
    if (!ictx_.HasBeenAlreadySuccessfullyImported(*method_decl->getParent())) {
      return unsupported(FormattedError::Static("Couldn't import the parent"));
    }

    // non-static member functions receive an implicit `this` parameter.
    if (method_decl->isInstance()) {
      const clang::tidy::lifetimes::ValueLifetimes* this_lifetimes = nullptr;
      if (lifetimes) {
        this_lifetimes = &lifetimes->GetThisLifetimes();
      }
      CcType this_param_type =
          ictx_.ConvertQualType(method_decl->getThisType(), this_lifetimes,
                                /*nullable=*/false, assumed_lifetimes_enabled);
      if (assumed_lifetimes_enabled) {
        if (auto qual_type = method_decl->getType(); !qual_type.isNull()) {
          // Since getThisType desugars `this` (among other nontrivial
          // transformations), we need to post-hoc crawl through annotations
          // on the CXXMethodDecl to collect lifetimes. For example, for a
          // function like `int* $b f() && $a [[clang::lifetimebound]]`, we'll
          // see a type like:
          //
          // (AttributedType (AttributedType (FunctionProtoType
          //     (AttributedType (PointerType ...)))))
          //
          // where the first two AttributedTypes are meant to bind to `this`.
          auto this_lifetime_views = CollectExplicitLifetimes(
              ictx_.sema_.getASTContext(), *qual_type.getTypePtr());
          if (!this_lifetime_views) {
            errors.Add(FormattedError::PrefixedStrCat(
                "Can't collect lifetimes for `this`",
                llvm::toString(this_lifetime_views.takeError())));
          } else if (!this_lifetime_views->empty() &&
                     !this_param_type.explicit_lifetimes().empty()) {
            errors.Add(FormattedError::PrefixedStrCat(
                "Extra explicit lifetimes on `this`",
                llvm::join(*this_lifetime_views, ", ")));
          } else {
            for (llvm::StringRef lifetime_view : *this_lifetime_views) {
              this_param_type.add_explicit_lifetimes(lifetime_view);
            }
          }
        }
      }
      ApplyRefQualifierToThisPointer(this_param_type,
                                     method_decl->getRefQualifier(),
                                     assumed_lifetimes_enabled);
      crubit::ffi::FuncParam this_param;
      *this_param.mutable_type() = std::move(this_param_type);
      this_param.mutable_identifier()->set_identifier("__this");
      // TODO(b/319524852): catch `[[clang::lifetimebound]]` on `this`.
      if (assumed_lifetimes_enabled && !method_decl->getType().isNull()) {
        auto clang_annotations =
            CollectClangLifetimeAnnotationsForMemberFunctionType(
                ictx_.sema_.getASTContext(),
                *method_decl->getType().getTypePtr());
        if (!clang_annotations) {
          errors.Add(FormattedError::PrefixedStrCat(
              "Can't collect clang lifetime annotations for `this`",
              llvm::toString(clang_annotations.takeError())));
        } else {
          if (clang_annotations->lifetimebound) {
            this_param.set_clang_lifetimebound(true);
          }
          for (const auto& cap : clang_annotations->lifetime_capture_by) {
            this_param.add_clang_lifetime_capture_by(cap);
          }
        }
      }
      params.push_back(std::move(this_param));
    }
  }

  if (lifetimes) {
    CRUBIT_CHECK(lifetimes->IsValidForDecl(function_decl));
  }

  for (unsigned i = 0; i < function_decl->getNumParams(); ++i) {
    const clang::ParmVarDecl* param = function_decl->getParamDecl(i);
    const clang::tidy::lifetimes::ValueLifetimes* param_lifetimes = nullptr;
    if (lifetimes) {
      param_lifetimes = &lifetimes->GetParamLifetimes(i);
    }
    CcType param_type =
        ictx_.ConvertQualType(param->getType(), param_lifetimes,
                              /*nullable=*/true, assumed_lifetimes_enabled);

    std::optional<Identifier> param_name = GetTranslatedParamName(param);
    CRUBIT_CHECK(param_name.has_value());  // No known failure cases.

    auto unknown_attr = CollectUnknownAttrs(
        *param, assumed_lifetimes_enabled
                    ? IsClangLifetimeAnnotation
                    : [](const clang::Attr& attr) { return false; });
    if (!unknown_attr) {
      errors.Add(FormattedError::FromStatus(unknown_attr.takeError()));
      continue;
    }

    crubit::ffi::FuncParam proto_param;
    *proto_param.mutable_type() = std::move(param_type);
    *proto_param.mutable_identifier() = *std::move(param_name);
    if (unknown_attr->has_value()) {
      proto_param.set_unknown_attr(std::move(**unknown_attr));
    }

    if (assumed_lifetimes_enabled) {
      auto lifetimebound = param->specific_attrs<clang::LifetimeBoundAttr>();
      if (!lifetimebound.empty()) {
        proto_param.set_clang_lifetimebound(true);
      }
      auto lifetime_capture_by =
          param->specific_attrs<clang::LifetimeCaptureByAttr>();
      if (!lifetime_capture_by.empty()) {
        for (const clang::LifetimeCaptureByAttr* attr : lifetime_capture_by) {
          for (const auto& p : attr->params()) {
            proto_param.add_clang_lifetime_capture_by(p);
          }
        }
      }
    }
    // `[[clang::noescape]]` is recorded as a fact, independently of
    // `assume_lifetimes`. Only attributes written in the source count.
    // Nothing reads it yet: the attribute is still also reported in
    // `unknown_attr` above.
    if (crubit::HasAttr<clang::NoEscapeAttr>(param)) {
      for (const clang::NoEscapeAttr* attr :
           param->specific_attrs<clang::NoEscapeAttr>()) {
        if (!attr->isImplicit()) {
          proto_param.set_clang_noescape(true);
          break;
        }
      }
    }
    params.push_back(std::move(proto_param));
  }

  bool undeduced_return_type =
      function_decl->getReturnType()->isUndeducedType();
  if (undeduced_return_type) {
    // Use a custom diagnoser as the `DeduceReturnType` call may fail, which
    // is OK if this is a method of a class template, since Crubit
    // instantiates the members of the class templates eagerly.
    crubit::RecordingDiagnosticConsumer diagnostic_recorder =
        crubit::RecordDiagnosticsAndMarkFailedInstantiations(ictx_, [&] {
          undeduced_return_type = ictx_.sema_.DeduceReturnType(
              function_decl, function_decl->getLocation());
        });
    if (undeduced_return_type) {
      errors.Add(FormattedError::PrefixedStrCat(
          "Couldn't deduce the return type",
          diagnostic_recorder.ConcatenatedDiagnostics(
              "Diagnostics emitted:\n")));
    }
  }
  llvm::Expected<CcType> return_type =
      crubit::InvalidArgumentError("uninitialized");
  if (!undeduced_return_type) {
    const clang::tidy::lifetimes::ValueLifetimes* return_lifetimes = nullptr;
    if (lifetimes) {
      return_lifetimes = &lifetimes->GetReturnLifetimes();
    }
    return_type =
        ictx_.ConvertQualType(function_decl->getReturnType(), return_lifetimes,
                              /*nullable=*/true, assumed_lifetimes_enabled);
    if (!return_type) {
      errors.Add(FormattedError::PrefixedStrCat(
          "Return type is not supported",
          llvm::toString(return_type.takeError())));
    }
    // The generated bindings convert the result of `operator<=>` into an
    // integer, which requires a comparison category type.
    if (function_decl->getOverloadedOperator() == clang::OO_Spaceship &&
        !IsComparisonCategoryType(function_decl->getReturnType())) {
      errors.Add(FormattedError::Static(
          "operator<=> is only supported if it returns std::strong_ordering, "
          "std::weak_ordering, or std::partial_ordering"));
    }
  }

  llvm::DenseSet<clang::tidy::lifetimes::Lifetime> all_free_lifetimes;
  if (lifetimes) {
    all_free_lifetimes = lifetimes->AllFreeLifetimes();
  }

  std::vector<crubit::ffi::LifetimeName> lifetime_params;
  lifetime_params.reserve(all_free_lifetimes.size());
  for (clang::tidy::lifetimes::Lifetime lifetime : all_free_lifetimes) {
    std::optional<llvm::StringRef> name =
        lifetime_symbol_table.LookupLifetime(lifetime);
    CRUBIT_CHECK(name.has_value());
    crubit::ffi::LifetimeName l_name;
    l_name.set_name(name->str());
    l_name.set_id(LifetimeId(lifetime.Id()));
    lifetime_params.push_back(std::move(l_name));
  }
  llvm::sort(lifetime_params, [](const crubit::ffi::LifetimeName& l1,
                                 const crubit::ffi::LifetimeName& l2) {
    return l1.name() < l2.name();
  });

  bool is_inline = false;
  bool is_always_inline = false;
  bool is_defined = false;
  for (auto* def : function_decl->redecls()) {
    if (def->isInlined()) is_inline = true;
    if (def->hasAttr<clang::AlwaysInlineAttr>()) is_always_inline = true;
    if (def->isThisDeclarationADefinition()) is_defined = true;
  }
  if (!is_defined) {
    // Template members may not be defined until instantiation.
    if (auto* pat = function_decl->getTemplateInstantiationPattern()) {
      if (pat->hasAttr<clang::AlwaysInlineAttr>()) is_always_inline = true;
      if (pat->isThisDeclarationADefinition()) {
        is_defined = true;
      }
    }
  }
  // It is valid to declare an inline function but not define it, as long as it
  // is not odr-used. Our thunk can't call it, so it is not callable from Rust.
  if (is_inline && !is_defined) {
    errors.Add(FormattedError::Static("Inline function is not defined"));
  }

  std::optional<crubit::ffi::InstanceMethodMetadata> instance_metadata;
  if (auto* method_decl =
          clang::dyn_cast<clang::CXXMethodDecl>(function_decl)) {
    if (method_decl->isInstance()) {
      crubit::ffi::InstanceMethodMetadata meta;
      switch (method_decl->getRefQualifier()) {
        case clang::RQ_LValue:
          meta.set_reference(crubit::ffi::InstanceMethodMetadata::L_VALUE);
          break;
        case clang::RQ_RValue:
          meta.set_reference(crubit::ffi::InstanceMethodMetadata::R_VALUE);
          break;
        case clang::RQ_None:
          meta.set_reference(crubit::ffi::InstanceMethodMetadata::UNQUALIFIED);
          break;
      }
      meta.set_is_const(method_decl->isConst());
      meta.set_is_virtual(method_decl->isVirtual());
      instance_metadata = std::move(meta);
    }
  }

  Errors safety_errors;
  SafetyAnnotation safety_annotation =
      GetSafetyAnnotation(*function_decl, safety_errors);
  if (!safety_errors.error_set.empty()) {
    // Misuse of a Crubit annotation fails bindings generation.
    return ictx_.ImportUnsupportedItem(
        *function_decl, translated_name->cc_identifier, *enclosing_item_id,
        std::vector(safety_errors.error_set.begin(),
                    safety_errors.error_set.end()),
        /*is_hard_error=*/true);
  }

  if (!errors.error_set.empty()) {
    return ictx_.ImportUnsupportedItem(
        *function_decl, translated_name->cc_identifier, *enclosing_item_id,
        std::vector(errors.error_set.begin(), errors.error_set.end()),
        must_bind_);
  }
  clang::CallingConv call_conv =
      function_decl->getType()->getAs<clang::FunctionType>()->getCallConv();

  auto cc_call_conv = ConvertCcCallConvToSupportedCallingConv(call_conv);

  bool is_member_or_descendant_of_class_template =
      IsFullClassTemplateSpecializationOrChild(function_decl);

  std::optional<std::string> doc_comment = ictx_.GetComment(*function_decl);
  if (!doc_comment.has_value() && is_member_or_descendant_of_class_template) {
    // Despite `is_member_or_descendant_of_class_template` check above, we are
    // not guaranteed that a `func_pattern` exists below.  For example, it may
    // be missing when `function_decl` is an implicitly defined constructor of
    // a class template -- such decls are generated, not instantiated.
    if (clang::FunctionDecl* func_pattern =
            function_decl->getTemplateInstantiationPattern()) {
      doc_comment = ictx_.GetComment(*func_pattern);
    }
  }

  std::optional<std::string> nodiscard;
  std::optional<std::string> deprecated;
  auto unknown_attr =
      CollectUnknownAttrs(*function_decl, [&](const clang::Attr& attr) {
        if (auto* unused_attr =
                clang::dyn_cast<clang::WarnUnusedResultAttr>(&attr)) {
          nodiscard.emplace(unused_attr->getMessage());
          return true;
        } else if (auto* deprecated_attr =
                       clang::dyn_cast<clang::DeprecatedAttr>(&attr)) {
          deprecated.emplace(deprecated_attr->getMessage());
          return true;
        } else if (clang::isa<clang::NoReturnAttr>(attr) ||
                   clang::isa<clang::CXX11NoReturnAttr>(attr) ||
                   clang::isa<clang::C11NoReturnAttr>(attr)) {
          return true;  // we call isNoReturn below, instead
        } else if (clang::isa<clang::UnsafeBufferUsageAttr>(attr) ||
                   clang::isa<clang::RequiresCapabilityAttr>(attr)) {
          return true;  // Handled in `GetSafetyAnnotation()`
        } else if (clang::isa<clang::AsmLabelAttr>(attr) ||
                   clang::isa<clang::ConstAttr>(attr) ||
                   clang::isa<clang::FinalAttr>(attr) ||
                   clang::isa<clang::ExcludeFromExplicitInstantiationAttr>(
                       attr) ||
                   clang::isa<clang::NoThrowAttr>(attr) ||
                   clang::isa<clang::OverrideAttr>(attr) ||
                   clang::isa<clang::PureAttr>(attr) ||
                   clang::isa<clang::ReinitializesAttr>(attr) ||
                   clang::isa<clang::UnusedAttr>(attr) ||
                   clang::isa<clang::AlwaysInlineAttr>(attr) ||
                   clang::isa<clang::NoInlineAttr>(attr) ||
                   clang::isa<clang::ColdAttr>(attr) ||
                   clang::isa<clang::HotAttr>(attr) ||
                   clang::isa<clang::AssertCapabilityAttr>(attr) ||
                   clang::isa<clang::AcquireCapabilityAttr>(attr) ||
                   clang::isa<clang::TryAcquireCapabilityAttr>(attr) ||
                   clang::isa<clang::ReleaseCapabilityAttr>(attr) ||
                   clang::isa<clang::NoThreadSafetyAnalysisAttr>(attr) ||
                   clang::isa<clang::NoSanitizeAttr>(attr) ||
                   clang::isa<clang::LockReturnedAttr>(attr) ||
                   clang::isa<clang::AbiTagAttr>(attr) ||
                   clang::isa<clang::LocksExcludedAttr>(attr) ||
                   clang::isa<clang::AvailabilityAttr>(attr) ||
                   IsIgnoredVisibilityAttr(attr)) {
          // These attributes don't affect Rust (`AvailabilityAttr` is already
          // checked via `Decl::isUnavailable` and `Decl::isWeakImported`).
          return true;
        }
        return false;
      });
  if (!unknown_attr) {
    return ictx_.ImportUnsupportedItem(
        *function_decl, translated_name->cc_identifier, *enclosing_item_id,
        {FormattedError::FromStatus(unknown_attr.takeError())}, must_bind_);
  }

  // Silence ClangTidy, checked above: calling `errors.Add` if
  // `!return_type` and returning early if `!errors.empty()`.
  CRUBIT_CHECK(return_type) << llvm::toString(return_type.takeError());

  // We should unify FunctionDecl* generated from friend declarations with the
  // correct enclosing record.
  std::optional<ItemId> adl_enclosing_record;
  if (function_decl->getFriendObjectKind() != clang::Decl::FOK_None) {
    if (auto* enclosing_record = clang::dyn_cast_or_null<clang::CXXRecordDecl>(
            function_decl->getLexicalDeclContext())) {
      adl_enclosing_record = ictx_.GenerateItemId(*enclosing_record);
    }
  }

  std::optional<std::string> source_text =
      GetFunctionSourceText(ictx_.ctx_, ictx_.ctx_.getSourceManager(),
                            function_decl, ictx_.invocation_.is_carcinize());

  auto name_info = function_decl->getNameInfo();
  auto item = std::make_unique<crubit::ffi::Item>();
  auto* func = item->mutable_func();
  *func->mutable_cc_name() = translated_name->cc_identifier;
  *func->mutable_rs_name() = translated_name->rs_identifier();
  func->set_unique_name(ictx_.GetUniqueName(*function_decl));
  func->set_owning_target(ictx_.GetOwningTarget(*function_decl));
  if (doc_comment.has_value()) {
    func->set_doc_comment(*doc_comment);
  }
  func->set_mangled_name(ictx_.GetMangledName(*function_decl));
  *func->mutable_return_type() = *std::move(return_type);
  for (auto& param : params) {
    *func->add_params() = std::move(param);
  }
  for (auto& l_param : lifetime_params) {
    *func->add_lifetime_params() = std::move(l_param);
  }
  func->set_is_inline(is_inline);
  func->set_is_always_inline(is_always_inline);
  if (instance_metadata.has_value()) {
    *func->mutable_instance_method_metadata() = std::move(*instance_metadata);
  }
  func->set_is_extern_c(function_decl->isExternC());
  func->set_is_noreturn(function_decl->isNoReturn());
  func->set_is_variadic(function_decl->isVariadic());
  func->set_is_consteval(function_decl->isConsteval());
  if (nodiscard.has_value()) {
    func->set_nodiscard(std::move(*nodiscard));
  }
  if (deprecated.has_value()) {
    func->set_deprecated(std::move(*deprecated));
  }
  if (unknown_attr->has_value()) {
    func->set_unknown_attr(std::move(**unknown_attr));
  }
  if ((bool)cc_call_conv) {
    func->set_call_conv((*cc_call_conv));
  }
  func->set_is_member_or_descendant_of_class_template(
      is_member_or_descendant_of_class_template);
  func->set_safety_annotation(safety_annotation);
  *func->mutable_decl_loc() =
      ictx_.ConvertDeclLocation(function_decl->getBeginLoc(), &name_info);
  func->set_id(ictx_.GenerateItemId(*function_decl));
  if (enclosing_item_id->has_value()) {
    func->set_enclosing_item_id(**enclosing_item_id);
  }
  if (adl_enclosing_record.has_value()) {
    func->set_adl_enclosing_record(*adl_enclosing_record);
  }
  for (const auto& lifetime_input : lifetime_inputs) {
    func->add_lifetime_inputs(lifetime_input);
  }
  if (source_text.has_value()) {
    func->set_inline_cpp_source_text(*source_text);
  }
  auto rust_body = GetRustBody(ictx_, function_decl);
  if (rust_body.has_value()) {
    *func->mutable_rust_body() = std::move(*rust_body);
  }
  return item;
}

}  // namespace crubit
