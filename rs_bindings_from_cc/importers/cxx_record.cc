// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#include "rs_bindings_from_cc/importers/cxx_record.h"

#include <algorithm>
#include <array>
#include <cctype>
#include <cstddef>
#include <cstdint>
#include <iterator>
#include <memory>
#include <optional>
#include <string>
#include <utility>
#include <variant>
#include <vector>

#include "clang/Basic/SourceLocation.h"
#include "common/annotation_reader.h"
#include "common/check.h"
#include "common/status.h"
#include "common/status_macros.h"
#include "lifetime_annotations/type_lifetimes.h"
#include "rs_bindings_from_cc/ast_convert.h"
#include "rs_bindings_from_cc/ast_util.h"
#include "rs_bindings_from_cc/bazel_types.h"
#include "rs_bindings_from_cc/decl_importer.h"
#include "rs_bindings_from_cc/ir.h"
#include "rs_bindings_from_cc/ir_generated.h"
#include "clang/AST/ASTContext.h"
#include "clang/AST/Attr.h"
#include "clang/AST/Attrs.inc"
#include "clang/AST/CXXInheritance.h"
#include "clang/AST/CanonicalType.h"
#include "clang/AST/Decl.h"
#include "clang/AST/DeclBase.h"
#include "clang/AST/DeclCXX.h"
#include "clang/AST/DeclFriend.h"
#include "clang/AST/DeclTemplate.h"
#include "clang/AST/PrettyPrinter.h"
#include "clang/AST/RecordLayout.h"
#include "clang/AST/Type.h"
#include "clang/Basic/LLVM.h"
#include "clang/Basic/OperatorKinds.h"
#include "clang/Basic/Specifiers.h"
#include "clang/Sema/Lookup.h"
#include "llvm/ADT/DenseSet.h"
#include "llvm/ADT/FunctionExtras.h"
#include "llvm/ADT/STLExtras.h"
#include "llvm/Support/Error.h"
#include "llvm/Support/ErrorHandling.h"
#include "llvm/Support/MD5.h"
namespace crubit {

namespace {

// Returns true if `#pragma pack(N)` reduces the alignment of any field or base
// of `record_decl` below its natural alignment.
//
// `#pragma pack(N)` does not attach a `PackedAttr`; instead, Sema attaches an
// implicit `MaxFieldAlignmentAttr`. Like `packed`, this can produce layouts
// (e.g. under-aligned fields) that cannot be expressed with standard
// `#[repr(C)]`, so such records must be treated like packed records. A
// `#pragma pack(N)` that does not actually lower any alignment does not affect
// the layout and is ignored.
bool HasLayoutReducedByPragmaPack(const clang::ASTContext& ctx,
                                  const clang::RecordDecl& record_decl) {
  const auto* max_field_alignment =
      record_decl.getAttr<clang::MaxFieldAlignmentAttr>();
  if (max_field_alignment == nullptr) {
    return false;
  }
  // `MaxFieldAlignmentAttr::getAlignment()` is in bits.
  const uint64_t max_alignment_in_bits = max_field_alignment->getAlignment();
  for (const clang::FieldDecl* field_decl : record_decl.fields()) {
    if (ctx.getTypeAlign(field_decl->getType()) > max_alignment_in_bits) {
      return true;
    }
  }
  if (const auto* cxx_record_decl =
          clang::dyn_cast<clang::CXXRecordDecl>(&record_decl);
      cxx_record_decl != nullptr && cxx_record_decl->hasDefinition()) {
    for (const clang::CXXBaseSpecifier& base : cxx_record_decl->bases()) {
      if (ctx.getTypeAlign(base.getType()) > max_alignment_in_bits) {
        return true;
      }
    }
  }
  return false;
}

// Returns the packing alignment (in bytes) if `record_decl` has packed layout.
//
// In C++, packing can come from:
// 1. `__attribute__((packed))` on the record: packs all fields with
// alignment 1.
// 2. `#pragma pack(N)` (represented by `MaxFieldAlignmentAttr`).
//
// Returns std::nullopt if the record is not packed.
std::optional<int64_t> GetPack(const clang::ASTContext& ctx,
                               const clang::RecordDecl& record_decl) {
  if (crubit::HasAttr<clang::PackedAttr>(&record_decl)) {
    return 1;
  }
  if (const auto* max_field_alignment =
          record_decl.getAttr<clang::MaxFieldAlignmentAttr>();
      max_field_alignment != nullptr &&
      HasLayoutReducedByPragmaPack(ctx, record_decl)) {
    return ctx.toCharUnitsFromBits(max_field_alignment->getAlignment())
        .getQuantity();
  }
  return std::nullopt;
}

// Returns true if the given declaration is publicly accessible, i.e. if it and
// all its enclosing records and namespaces are not private.
bool IsDeclPubliclyAccessible(const clang::Decl* decl) {
  while (decl) {
    if (clang::isa<clang::TranslationUnitDecl>(decl)) {
      return true;
    }
    if (decl->isInAnonymousNamespace()) {
      return false;
    }
    switch (decl->getAccess()) {
      case clang::AS_private:
      case clang::AS_protected:
        return false;
      case clang::AS_public:
        break;
      case clang::AS_none:
        if (const auto* rd =
                clang::dyn_cast<clang::RecordDecl>(decl->getDeclContext())) {
          if (rd->isClass()) {
            return false;
          }
        }
        break;
    }
    decl = clang::dyn_cast<clang::Decl>(decl->getDeclContext());
  }
  return true;
}

// Checks that the given template argument is publicly accessible.
llvm::Error CheckTemplateArgIsPublic(const clang::TemplateArgument& arg);

// Checks that the given type is publicly accessible.
llvm::Error CheckQualTypeIsPublic(clang::QualType type) {
  if (type.isNull()) {
    return llvm::Error::success();
  }
  type = type.getCanonicalType();

  // Look through pointers and references.
  while (type->isPointerType() || type->isReferenceType()) {
    type = type->getPointeeType();
  }

  // Some function pointers have __attribute__((preserve_none)), which doesn't
  // get formatted in a way that clang likes to read back in. For now, such
  // pointers are conservatively disallowed.
  if (const clang::FunctionProtoType* fpt =
          type->getAs<clang::FunctionProtoType>()) {
    if (fpt->getCallConv() == clang::CallingConv::CC_PreserveNone) {
      return crubit::FailedPreconditionError(
          (llvm::Twine("Type '") + type.getAsString() +
           "' has unsupported calling convention preserve_none")
              .str());
    }
  }

  if (const clang::TagType* tag_type = type->getAs<clang::TagType>()) {
    if (!IsDeclPubliclyAccessible(tag_type->getDecl())) {
      return crubit::FailedPreconditionError(
          (llvm::Twine("Type '") + type.getAsString() +
           "' uses non-public declaration '" +
           tag_type->getDecl()->getQualifiedNameAsString() +
           "', which cannot be spelled in C++ by generated code.")
              .str());
    }
  }

  if (const auto* tst = type->getAs<clang::TemplateSpecializationType>()) {
    for (const auto& arg : tst->template_arguments()) {
      CRUBIT_RETURN_IF_ERROR(CheckTemplateArgIsPublic(arg));
    }
  } else if (const clang::RecordType* rt = type->getAs<clang::RecordType>()) {
    // If it's a specialization, it might be handled as TagType,
    // but if it's RecordType we can get template args too.
    if (auto* spec = clang::dyn_cast<clang::ClassTemplateSpecializationDecl>(
            rt->getDecl())) {
      for (const auto& arg : spec->getTemplateArgs().asArray()) {
        CRUBIT_RETURN_IF_ERROR(CheckTemplateArgIsPublic(arg));
      }
    }
  }

  return llvm::Error::success();
}

llvm::Error CheckTemplateArgIsPublic(const clang::TemplateArgument& arg) {
  switch (arg.getKind()) {
    case clang::TemplateArgument::ArgKind::Type:
      return CheckQualTypeIsPublic(arg.getAsType());
    case clang::TemplateArgument::ArgKind::Declaration: {
      clang::NamedDecl* decl = arg.getAsDecl();
      if (!IsDeclPubliclyAccessible(decl)) {
        return crubit::FailedPreconditionError(
            (llvm::Twine("Declaration template argument '") +
             decl->getQualifiedNameAsString() + "' is not publicly accessible")
                .str());
      }
      if (clang::ValueDecl* vd = clang::dyn_cast<clang::ValueDecl>(decl)) {
        CRUBIT_RETURN_IF_ERROR(CheckQualTypeIsPublic(vd->getType()));
      }
      return llvm::Error::success();
    }
    case clang::TemplateArgument::ArgKind::Template: {
      clang::TemplateDecl* decl = arg.getAsTemplate().getAsTemplateDecl();
      if (!IsDeclPubliclyAccessible(decl)) {
        return crubit::FailedPreconditionError(
            (llvm::Twine("Template template argument '") +
             decl->getQualifiedNameAsString() + "' is not publicly accessible")
                .str());
      }
      return llvm::Error::success();
    }
    case clang::TemplateArgument::ArgKind::Pack:
      for (const auto& pack_arg : arg.pack_elements()) {
        CRUBIT_RETURN_IF_ERROR(CheckTemplateArgIsPublic(pack_arg));
      }
      return llvm::Error::success();
    case clang::TemplateArgument::ArgKind::Expression:
    case clang::TemplateArgument::ArgKind::Integral:
    case clang::TemplateArgument::ArgKind::NullPtr:
    case clang::TemplateArgument::ArgKind::TemplateExpansion:
    case clang::TemplateArgument::ArgKind::StructuralValue:
    case clang::TemplateArgument::ArgKind::Null:
      return llvm::Error::success();
  }
}

llvm::Expected<std::string> CcName(
    const clang::ASTContext& ast_context,
    const clang::ClassTemplateSpecializationDecl* specialization_decl) {
  if (!IsDeclPubliclyAccessible(
          specialization_decl->getSpecializedTemplate()->getTemplatedDecl())) {
    return crubit::FailedPreconditionError(
        (llvm::Twine("Template '") +
         specialization_decl->getSpecializedTemplate()
             ->getTemplatedDecl()
             ->getQualifiedNameAsString() +
         "' is not publicly accessible")
            .str());
  }
  for (const auto& arg : specialization_decl->getTemplateArgs().asArray()) {
    CRUBIT_RETURN_IF_ERROR(CheckTemplateArgIsPublic(arg));
  }

  clang::PrintingPolicy policy(ast_context.getLangOpts());
  policy.IncludeTagDefinition = false;
  // Canonicalize types -- in particular, the template parameter types must be
  // desugared out of an `ElaboratedType` so that their namespaces are written
  // down.
  policy.PrintAsCanonical = true;
  policy.UsePreferredNames = false;
  // Include tag keywords (e.g. `struct`, `class`, `union`, `enum`) for template
  // arguments so that tag types shadowed by functions or variables with the
  // same name in the same scope can still be spelled in C++.
  policy.SuppressTagKeyword = false;
  // Use type suffix (e.g. `123u` rather than just `123`) to avoid the
  // `-Wimplicitly-unsigned-literal` warning.  See also b/244616557.
  policy.AlwaysIncludeTypeForTemplateArgument = true;

  std::string type_string =
      clang::QualType(ast_context.getCanonicalTagType(specialization_decl))
          .getAsString(policy);
  llvm::StringRef type_ref = type_string;
  type_ref.consume_front(
      (llvm::Twine(std::string_view(specialization_decl->getKindName())) + " ")
          .str());
  return type_ref.str();
}

crubit::ffi::AccessSpecifier TranslateAccessSpecifier(
    clang::AccessSpecifier access) {
  switch (access) {
    case clang::AS_public:
      return crubit::ffi::PUBLIC;
    case clang::AS_protected:
      return crubit::ffi::PROTECTED;
    case clang::AS_private:
      return crubit::ffi::PRIVATE;
    case clang::AS_none:
      CRUBIT_FATAL()
          << "We should never be encoding a 'none' access specifier in IR.";
      // We have to return something. Conservatively return private so we don't
      // inadvertently make a private member variable accessible in Rust.
      return crubit::ffi::PRIVATE;
  }
}

llvm::Expected<crubit::ffi::RecordType> TranslateRecordType(
    const clang::RecordDecl& record_decl) {
  switch (record_decl.getTagKind()) {
    case clang::TagTypeKind::Struct:
      return crubit::ffi::STRUCT;
    case clang::TagTypeKind::Union:
      return crubit::ffi::UNION;
    case clang::TagTypeKind::Class:
      return crubit::ffi::CLASS;
    case clang::TagTypeKind::Enum:
      llvm::report_fatal_error(
          "clang::RecordDecl::getTagKind shouldn't return TagTypeKind::Enum");
    case clang::TagTypeKind::Interface:
      // Some docs about `__interface` can be found here:
      // https://docs.microsoft.com/en-us/cpp/cpp/interface?view=msvc-170
      return crubit::UnimplementedError(
          "`__interface` / clang::TagTypeKind::Interface is not supported");
  }

  llvm::report_fatal_error("Unrecognized clang::TagKind");
}

// Returns the values of the given keys in `record_decl` if they all exist and
// are strings. Otherwise, returns `std::nullopt`.
template <size_t N>
std::optional<std::array<std::string, N>> GetKeyValues(
    const clang::RecordDecl& record_decl, std::array<llvm::StringRef, N> keys) {
  std::array<std::string, N> values;
  for (size_t i = 0; i < N; ++i) {
    auto value = GetAnnotationWithStringArg(record_decl, keys[i]);
    CRUBIT_CHECK(value) << llvm::toString(value.takeError());
    if (!value->has_value()) {
      CRUBIT_CHECK(i == 0)
          << "Missing value for key: '" << keys[i].str()
          << "'; use the provided annotation to ensure that all "
             "keys are present";
      return std::nullopt;
    }
    values[i] = **std::move(value);
  }
  return values;
}

std::string ToSnakeCase(llvm::StringRef input) {
  std::string result;
  for (size_t i = 0; i < input.size(); ++i) {
    if (std::isupper(input[i])) {
      if (i > 0 && input[i - 1] != '_') {
        result += '_';
      }
      result += static_cast<char>(std::tolower(input[i]));
    } else {
      result += static_cast<char>(std::tolower(input[i]));
    }
  }
  return result;
}

std::string GetProto2MessageRustName(ImportContext& ictx,
                                     const clang::RecordDecl& record_decl) {
  const clang::DeclContext* dc = record_decl.getDeclContext();
  return internal::GetProto2MessageRustNameImpl(
      record_decl.getNameAsString(), [&ictx, dc](llvm::StringRef prefix) {
        clang::IdentifierInfo& ii = ictx.ctx_.Idents.get(prefix);
        for (clang::NamedDecl* decl : dc->lookup(&ii)) {
          if (auto* outer_record =
                  clang::dyn_cast<clang::CXXRecordDecl>(decl)) {
            if (crubit::IsProto2Message(*outer_record)) {
              return true;
            }
          }
        }
        return false;
      });
}

// Returns the bridge type annotation for the given `record_decl` if it exists.
std::optional<BridgeType> GetBridgeTypeAnnotation(
    ImportContext& ictx, const clang::RecordDecl& record_decl) {
  auto crubit_abi_values = GetKeyValues<3>(
      record_decl, {"crubit_bridge_rust_name", "crubit_bridge_abi_rust",
                    "crubit_bridge_abi_cpp"});

  if (crubit::IsProto2Message(record_decl)) {
    BridgeType result;
    result.mutable_proto_message_bridge()->set_rust_name(
        GetProto2MessageRustName(ictx, record_decl));
    return result;
  }

  if (crubit_abi_values.has_value()) {
    BridgeType result;
    auto* b = result.mutable_bridge();
    // If this is a template specialization, need to iterate through the
    // template args
    if (const clang::ClassTemplateSpecializationDecl* specialization_decl =
            clang::dyn_cast<clang::ClassTemplateSpecializationDecl>(
                &record_decl)) {
      for (const clang::TemplateArgument& template_arg :
           specialization_decl->getTemplateArgs().asArray()) {
        if (template_arg.getKind() == clang::TemplateArgument::ArgKind::Type) {
          *b->add_template_args() =
              ictx.ConvertQualType(template_arg.getAsType(),
                                   /*lifetimes=*/nullptr, /*nullable=*/true,
                                   ictx.AreAssumedLifetimesEnabledForTarget(
                                       ictx.GetOwningTarget(record_decl)));
        }
      }
    }
    auto [rust_name, abi_rust, abi_cpp] = *crubit_abi_values;
    b->set_rust_name(std::move(rust_name));
    b->set_abi_rust(std::move(abi_rust));
    b->set_abi_cpp(std::move(abi_cpp));
    auto hint_val =
        GetAnnotationWithStringArg(record_decl, "crubit_bridge_label_hint");
    CRUBIT_CHECK(hint_val) << llvm::toString(hint_val.takeError());
    if (hint_val->has_value()) {
      b->set_label_hint(**std::move(hint_val));
    }
    return result;
  }
  return std::nullopt;
}

std::optional<TraitImplPolarity> GetTraitPolarity(const TraitDerives& derives,
                                                  llvm::StringRef trait) {
  // <internal link> start
  if (trait == "Clone") return derives.clone();
  if (trait == "Copy") return derives.copy();
  if (trait == "Debug") return derives.debug();
  // <internal link> end
  return std::nullopt;
}

void SetTraitPolarity(TraitDerives& derives, llvm::StringRef trait,
                      TraitImplPolarity polarity) {
  // <internal link> start
  if (trait == "Clone") derives.set_clone(polarity);
  if (trait == "Copy") derives.set_copy(polarity);
  if (trait == "Debug") derives.set_debug(polarity);
  // <internal link> end
}

// Helper function for `GetTraitDerives` to populate the derived traits in
// `TraitDerives`.
llvm::Error AddTraitDerives(const clang::Decl& decl, TraitDerives& result) {
  CRUBIT_ASSIGN_OR_RETURN(
      std::optional<AnnotateArgs> args,
      GetAnnotateAttrArgs(decl, "crubit_internal_trait_derive"));

  if (!args.has_value()) return llvm::Error::success();
  clang::ASTContext& ast_context = decl.getASTContext();

  llvm::DenseSet<llvm::StringRef> custom_traits;
  for (const clang::Expr* arg : *args) {
    CRUBIT_ASSIGN_OR_RETURN(const llvm::StringRef derived_trait,
                            GetExprAsStringLiteral(*arg, ast_context));
    llvm::StringRef trait;
    TraitImplPolarity polarity;
    if (derived_trait.starts_with('!')) {
      trait = derived_trait.substr(1);
      polarity = TraitImplPolarity::NEGATIVE;
    } else {
      trait = derived_trait;
      polarity = TraitImplPolarity::POSITIVE;
    }

    if (trait == "Send" || trait == "Sync") {
      if (polarity == TraitImplPolarity::NEGATIVE) {
        // An explicit opt-out of `Send` / `Sync` inference.
        TraitImplPolarity selected =
            trait == "Send" ? result.send() : result.sync();
        if (selected != TraitImplPolarity::NONE) {
          return crubit::InvalidArgumentError(
              (llvm::Twine("Trait '") + trait + "' is derived multiple times.")
                  .str());
        }
        if (trait == "Send") {
          result.set_send(TraitImplPolarity::NEGATIVE);
        } else {
          result.set_sync(TraitImplPolarity::NEGATIVE);
        }
        continue;
      }
      return crubit::InvalidArgumentError(
          (llvm::Twine("Trait '") + trait +
           "' is an unsafe trait, and must be implemented with the "
           "`CRUBIT_UNSAFE_IMPL(\"" +
           trait + "\")` macro.")
              .str());
    }

    std::optional<TraitImplPolarity> selected = GetTraitPolarity(result, trait);
    if (!selected.has_value()) {
      // Custom (unrecognized) trait.
      if (polarity == TraitImplPolarity::NEGATIVE) {
        return crubit::InvalidArgumentError((llvm::Twine("Custom trait '") +
                                             trait +
                                             "' cannot be negatively derived.")
                                                .str());
      }
      auto [it, did_insert] = custom_traits.insert(trait);
      if (did_insert) {
        // Keep the order in which the traits were written: iterating
        // `custom_traits` would make the generated `#[derive(...)]` order
        // depend on the per-process hash seed.
        result.add_custom(trait);
        continue;
      }

      return crubit::InvalidArgumentError((llvm::Twine("Custom trait '") +
                                           trait +
                                           "' is derived multiple times.")
                                              .str());
    }

    if (*selected == TraitImplPolarity::NONE) {
      // Trait is not yet derived, happy path :)
      SetTraitPolarity(result, trait, polarity);
      continue;
    }

    if (*selected != polarity) {
      return crubit::InvalidArgumentError(
          (llvm::Twine("Trait '") + trait +
           "' is derived both positively and negatively.")
              .str());
    }
    return crubit::InvalidArgumentError(
        (llvm::Twine("Trait '") + trait + "' is derived multiple times.")
            .str());
  }
  return llvm::Error::success();
}

// Helper function for `GetTraitDerives` to populate the unsafe implementation
// fields in `TraitDerives`.
llvm::Error AddUnsafeImpls(const clang::Decl& decl, TraitDerives& result) {
  CRUBIT_ASSIGN_OR_RETURN(
      std::optional<AnnotateArgs> args,
      GetAnnotateAttrArgs(decl, "crubit_internal_unsafe_impl"));

  if (!args.has_value()) return llvm::Error::success();
  clang::ASTContext& ast_context = decl.getASTContext();

  for (const clang::Expr* arg : *args) {
    CRUBIT_ASSIGN_OR_RETURN(const llvm::StringRef unsafe_impl,
                            GetExprAsStringLiteral(*arg, ast_context));
    if (unsafe_impl == "Send" || unsafe_impl == "Sync") {
      TraitImplPolarity selected =
          unsafe_impl == "Send" ? result.send() : result.sync();
      if (selected == TraitImplPolarity::POSITIVE) {
        return crubit::InvalidArgumentError(
            (llvm::Twine("Unsafe implementation '") + unsafe_impl +
             "' is derived multiple times.")
                .str());
      }
      if (selected == TraitImplPolarity::NEGATIVE) {
        return crubit::InvalidArgumentError(
            (llvm::Twine("Trait '") + unsafe_impl +
             "' is derived both positively and negatively.")
                .str());
      }
      if (unsafe_impl == "Send") {
        result.set_send(TraitImplPolarity::POSITIVE);
      } else {
        result.set_sync(TraitImplPolarity::POSITIVE);
      }
    } else {
      return crubit::InvalidArgumentError(
          (llvm::Twine("Unsafe implementation '") + unsafe_impl +
           "' is not supported.")
              .str());
    }
  }
  return llvm::Error::success();
}

// Returns the set of traits to derive on the Rust type.
llvm::Expected<TraitDerives> GetTraitDerives(const clang::Decl& decl) {
  TraitDerives result;
  result.set_clone(TraitImplPolarity::NONE);
  result.set_copy(TraitImplPolarity::NONE);
  result.set_debug(TraitImplPolarity::NONE);
  result.set_send(TraitImplPolarity::NONE);
  result.set_sync(TraitImplPolarity::NONE);
  CRUBIT_RETURN_IF_ERROR(AddTraitDerives(decl, result));
  CRUBIT_RETURN_IF_ERROR(AddUnsafeImpls(decl, result));
  return result;
}

std::optional<Identifier> StringRefToOptionalIdentifier(llvm::StringRef name) {
  if (name.empty()) {
    return std::nullopt;
  }
  return Identifier(std::string(name));
}

// Returns true if the given record (or any of its bases) has an overloaded
// operator delete.
bool OverloadsOperatorDelete(clang::CXXRecordDecl& record_decl) {
  for (const clang::CXXMethodDecl* method : record_decl.methods()) {
    if (method->getOverloadedOperator() == clang::OO_Delete) {
      return true;
    }
  }
  for (const clang::CXXBaseSpecifier& base : record_decl.bases()) {
    if (OverloadsOperatorDelete(*base.getType()->getAsCXXRecordDecl())) {
      return true;
    }
  }
  return false;
}

// Returns true if the given record is, or could have, an overloaded operator
// delete.
//
// Note: we implement this here, instead of as a query, so that this works even
// in the face of ambiguous bases, bases that don't get bindings, methods
// that don't get bindings, etc.
bool MayOverloadOperatorDelete(clang::CXXRecordDecl& record_decl) {
  // If it has a virtual destructor, then operator delete may be
  // overloaded by a derived class, regardless of whether it is defined
  // in the base.
  // NOTE: we may want to relax this in the case of e.g. std::vector<T> for
  // non-final T.
  if (record_decl.getDestructor()->isVirtual() &&
      !record_decl.isEffectivelyFinal()) {
    return true;
  }
  return OverloadsOperatorDelete(record_decl);
}

// Returns true if the given record (or any of its bases) has a private,
// protected, or deleted operator delete.
bool HasPrivateOrDeletedOperatorDelete(clang::CXXRecordDecl& record_decl) {
  for (const clang::CXXMethodDecl* method : record_decl.methods()) {
    if (method->getOverloadedOperator() == clang::OO_Delete) {
      return method->getAccess() == clang::AS_private ||
             method->getAccess() == clang::AS_protected || method->isDeleted();
    }
  }
  for (const clang::CXXBaseSpecifier& base : record_decl.bases()) {
    if (HasPrivateOrDeletedOperatorDelete(
            *base.getType()->getAsCXXRecordDecl())) {
      return true;
    }
  }
  return false;
}

// Returns true if `decl` is an `AbslHashValue` function template for
// `hashed_type`: `template <typename H> H AbslHashValue(H, const T&)` (or with
// `T` taken by value).
bool IsAbslHashValueFunction(const clang::Decl& decl,
                             clang::CanQualType hashed_type) {
  const auto* function_template_decl =
      clang::dyn_cast<clang::FunctionTemplateDecl>(&decl);
  if (function_template_decl == nullptr ||
      !function_template_decl->getDeclName().isIdentifier() ||
      function_template_decl->getName() != "AbslHashValue" ||
      // Constraints (including SFINAE via extra template parameters) usually
      // depend on the hash state `H`, so Crubit can't check them.
      // TODO(b/584427138): Support constrained `AbslHashValue` overloads.
      function_template_decl->hasAssociatedConstraints() ||
      function_template_decl->getTemplateParameters()->size() != 1) {
    return false;
  }
  const clang::FunctionDecl* function_decl =
      function_template_decl->getTemplatedDecl();
  return !function_decl->isDeleted() && function_decl->getNumParams() == 2 &&
         function_decl->getParamDecl(0)->getType()->isTemplateTypeParmType() &&
         IsTypeValueOrRefToConst(
             /*candidate=*/function_decl->getParamDecl(1)->getType(),
             /*target=*/hashed_type);
}

// Returns how `record_decl` can be hashed.
crubit::ffi::DetectedHasher DetectHasher(
    const clang::CXXRecordDecl& record_decl) {
  // Skip class template instantiations: their `AbslHashValue` may need the
  // template arguments to be hashable, and then the generated C++ thunk fails
  // to compile (e.g. for `Wrapper<NotHashable>`).
  // TODO(b/584427138): Support class template instantiations.
  if (record_decl.getTemplateInstantiationPattern() != nullptr) {
    return crubit::ffi::DETECTED_HASHER_NONE;
  }
  clang::ASTContext& ast_context = record_decl.getASTContext();
  clang::CanQualType type = ast_context.getCanonicalTypeDeclType(&record_decl);
  // Hidden friends are only found by argument-dependent lookup, so they are
  // checked separately. The namespace `lookup` below also returns hidden
  // friends of other classes, which are skipped.
  for (const clang::FriendDecl* _Nonnull friend_decl : record_decl.friends()) {
    const clang::NamedDecl* friend_function = friend_decl->getFriendDecl();
    if (friend_function != nullptr &&
        IsAbslHashValueFunction(*friend_function, type)) {
      return crubit::ffi::DETECTED_HASHER_ABSL_HASH_VALUE;
    }
  }
  const clang::DeclContext* _Nonnull context =
      record_decl.getDeclContext()->getEnclosingNamespaceContext();
  for (const clang::NamedDecl* _Nonnull candidate :
       context->lookup(&ast_context.Idents.get("AbslHashValue"))) {
    if (candidate->isInIdentifierNamespace(clang::Decl::IDNS_Ordinary) &&
        IsAbslHashValueFunction(*candidate, type)) {
      return crubit::ffi::DETECTED_HASHER_ABSL_HASH_VALUE;
    }
  }
  return crubit::ffi::DETECTED_HASHER_NONE;
}

llvm::Error PopulateTemplateSpecializationKind(
    ImportContext& ictx,
    const clang::ClassTemplateSpecializationDecl* specialization_decl,
    TemplateSpecialization& ts) {
  auto& kind = *ts.mutable_kind();
  const clang::CXXRecordDecl* templated_decl =
      specialization_decl->getSpecializedTemplate()->getTemplatedDecl();

  std::optional<llvm::StringRef> top_level_namespace =
      AsTopLevelNamespace(templated_decl->getDeclContext());
  if (top_level_namespace == "std") {
    if (templated_decl->getName() == "basic_string_view") {
      CRUBIT_ASSIGN_OR_RETURN(
          clang::QualType t,
          ParameterizedByTAndStdTraitT(ictx.ctx_, specialization_decl,
                                       "char_traits"));
      if (t->isCharType()) {
        kind.set_std_string_view();
        return llvm::Error::success();
      } else if (t->isWideCharType()) {
        kind.set_std_w_string_view();
        return llvm::Error::success();
      }
      // Other character types do not get special support.
    } else if (templated_decl->getName() == "unique_ptr") {
      CRUBIT_ASSIGN_OR_RETURN(
          clang::QualType t,
          ParameterizedByTAndStdTraitT(ictx.ctx_, specialization_decl,
                                       "default_delete"));
      // TODO(b/454627672): is specialization_decl the right decl to check
      // for assumed_lifetimes?
      *kind.mutable_std_unique_ptr()->mutable_element_type() =
          ictx.ConvertQualType(t, /*lifetimes=*/nullptr, /*nullable=*/true,
                               ictx.AreAssumedLifetimesEnabledForTarget(
                                   ictx.GetOwningTarget(*specialization_decl)));
      return llvm::Error::success();
    } else if (templated_decl->getName() == "shared_ptr") {
      if (specialization_decl->getTemplateArgs().size() != 1) {
        return crubit::InvalidArgumentError(
            "std::shared_ptr must have exactly one template argument");
      }
      clang::QualType t = specialization_decl->getTemplateArgs()[0].getAsType();
      // TODO(b/454627672): is specialization_decl the right decl to check
      // for assumed_lifetimes?
      *kind.mutable_std_shared_ptr()->mutable_element_type() =
          ictx.ConvertQualType(t, /*lifetimes=*/nullptr, /*nullable=*/true,
                               ictx.AreAssumedLifetimesEnabledForTarget(
                                   ictx.GetOwningTarget(*specialization_decl)));
      return llvm::Error::success();
    } else if (templated_decl->getName() == "optional") {
      if (specialization_decl->getTemplateArgs().size() != 1) {
        return crubit::InvalidArgumentError(
            "std::optional must have exactly one template argument");
      }
      clang::QualType t = specialization_decl->getTemplateArgs()[0].getAsType();
      // TODO(b/454627672): is specialization_decl the right decl to check
      // for assumed_lifetimes?
      *kind.mutable_std_optional()->mutable_element_type() =
          ictx.ConvertQualType(t, /*lifetimes=*/nullptr, /*nullable=*/true,
                               ictx.AreAssumedLifetimesEnabledForTarget(
                                   ictx.GetOwningTarget(*specialization_decl)));
      return llvm::Error::success();
    } else if (templated_decl->getName() == "variant") {
      if (specialization_decl->getTemplateArgs().size() != 1) {
        return crubit::InvalidArgumentError(
            "std::variant must have exactly one template argument (the pack)");
      }
      const clang::TemplateArgument& pack_arg =
          specialization_decl->getTemplateArgs()[0];
      if (pack_arg.getKind() != clang::TemplateArgument::Pack) {
        return crubit::InvalidArgumentError(
            "std::variant template argument must be a pack");
      }
      llvm::ArrayRef<clang::TemplateArgument> pack = pack_arg.getPackAsArray();
      if (pack.size() == 0 || pack.size() >= 255) {
        return crubit::InvalidArgumentError(
            "std::variant must have between 1 and 254 types");
      }
      // Under the Itanium C++ ABI, if alternative 0 starts with an empty base
      // class at offset 0 of the same type as one of libc++ std::variant's
      // internal empty bases (such as std::optional<T> inheriting from
      // __optional_sfinae_ctor_base_t), the Itanium non-virtual union EBO
      // exclusion rule places the union at offset 1 instead of 0. In that case,
      // we fall back to normal opaque record bindings instead of StdVariant.
      // We also check field_empty() to allow empty mock std::variant
      // declarations in unit tests.
      if (!specialization_decl->isDependentContext() &&
          specialization_decl->isCompleteDefinition() &&
          !specialization_decl->field_empty() &&
          ictx.ctx_.getASTRecordLayout(specialization_decl).getFieldOffset(0) !=
              0) {
        return crubit::InvalidArgumentError(
            "std::variant fails Itanium ABI empty base optimization");
      }
      auto* std_variant = kind.mutable_std_variant();
      for (const clang::TemplateArgument& arg : pack) {
        if (arg.getKind() != clang::TemplateArgument::Type) {
          return crubit::InvalidArgumentError(
              "std::variant pack arguments must be types");
        }
        *std_variant->add_element_types() = ictx.ConvertQualType(
            arg.getAsType(), /*lifetimes=*/nullptr, /*nullable=*/true,
            ictx.AreAssumedLifetimesEnabledForTarget(
                ictx.GetOwningTarget(*specialization_decl)));
      }
      return llvm::Error::success();
    } else if (templated_decl->getName() == "vector") {
      CRUBIT_ASSIGN_OR_RETURN(clang::QualType t,
                              ParameterizedByTAndStdTraitT(
                                  ictx.ctx_, specialization_decl, "allocator"));
      // TODO(b/454627672): is specialization_decl the right decl to check for
      // assumed_lifetimes?
      *kind.mutable_std_vector()->mutable_element_type() =
          ictx.ConvertQualType(t, /*lifetimes=*/nullptr, /*nullable=*/true,
                               ictx.AreAssumedLifetimesEnabledForTarget(
                                   ictx.GetOwningTarget(*specialization_decl)));
      return llvm::Error::success();
    }
    if (templated_decl->getName() == "atomic") {
      if (specialization_decl->getTemplateArgs().size() != 1) {
        return crubit::InvalidArgumentError(
            "std::atomic should have 1 template arg");
      }
      clang::QualType t = specialization_decl->getTemplateArgs()[0].getAsType();

      bool supported = false;
      if (auto* builtin = t->getAsAdjusted<clang::BuiltinType>()) {
        switch (builtin->getKind()) {
          case clang::BuiltinType::Bool:
          case clang::BuiltinType::Char_S:
          case clang::BuiltinType::Char_U:
          case clang::BuiltinType::SChar:
          case clang::BuiltinType::UChar:
          case clang::BuiltinType::Short:
          case clang::BuiltinType::UShort:
          case clang::BuiltinType::Int:
          case clang::BuiltinType::UInt:
          case clang::BuiltinType::LongLong:
          case clang::BuiltinType::ULongLong:
          case clang::BuiltinType::Char16:
          case clang::BuiltinType::Char32:
            supported = true;
            break;
          default:
            break;
        }
      } else if (t->isPointerType() && !t->isFunctionPointerType() &&
                 !t->getPointeeType().isConstQualified()) {
        supported = true;
      }

      if (!supported) {
        kind.set_non_special();
        return llvm::Error::success();
      }

      *kind.mutable_std_atomic()->mutable_element_type() =
          ictx.ConvertQualType(t, /*lifetimes=*/nullptr, /*nullable=*/true,
                               ictx.AreAssumedLifetimesEnabledForTarget(
                                   ictx.GetOwningTarget(*specialization_decl)));
      return llvm::Error::success();
    }
  } else if (top_level_namespace == "absl") {
    if (templated_decl->getName() == "flat_hash_map") {
      CRUBIT_CHECK(!(specialization_decl->getTemplateArgs().size() < 2))
          << "absl::flat_hash_map should have at least two template args";
      clang::QualType k = specialization_decl->getTemplateArgs()[0].getAsType();
      clang::QualType v = specialization_decl->getTemplateArgs()[1].getAsType();
      // TODO(b/454627672): is specialization_decl the right decl to check for
      // assumed_lifetimes?
      auto* map = kind.mutable_absl_flat_hash_map();
      *map->mutable_key_type() =
          ictx.ConvertQualType(k,
                               /*lifetimes=*/nullptr, /*nullable=*/true,
                               ictx.AreAssumedLifetimesEnabledForTarget(
                                   ictx.GetOwningTarget(*specialization_decl)));
      *map->mutable_value_type() =
          ictx.ConvertQualType(v,
                               /*lifetimes=*/nullptr, /*nullable=*/true,
                               ictx.AreAssumedLifetimesEnabledForTarget(
                                   ictx.GetOwningTarget(*specialization_decl)));
      return llvm::Error::success();
    } else if (templated_decl->getName() == "flat_hash_set") {
      CRUBIT_CHECK(!(specialization_decl->getTemplateArgs().size() < 1))
          << "absl::flat_hash_set should have at least one template arg";
      clang::QualType t = specialization_decl->getTemplateArgs()[0].getAsType();
      // TODO(b/454627672): is specialization_decl the right decl to check for
      // assumed_lifetimes?
      *kind.mutable_absl_flat_hash_set()->mutable_element_type() =
          ictx.ConvertQualType(t,
                               /*lifetimes=*/nullptr, /*nullable=*/true,
                               ictx.AreAssumedLifetimesEnabledForTarget(
                                   ictx.GetOwningTarget(*specialization_decl)));
      return llvm::Error::success();
    }
  } else if (top_level_namespace == "c9") {
    if (templated_decl->getName() == "Co") {
      if (specialization_decl->getTemplateArgs().size() != 1) {
        return crubit::InvalidArgumentError(
            "c9::Co should have one template arg");
      }
      // TODO(b/454627672): is specialization_decl the right decl to check for
      // assumed_lifetimes?
      clang::QualType t = specialization_decl->getTemplateArgs()[0].getAsType();
      // Check that t is completable, or void (which is always incomplete).
      if (!t->isVoidType() &&
          !ictx.sema_.isCompleteType(specialization_decl->getLocation(), t)) {
        return crubit::InvalidArgumentError(
            (llvm::Twine("c9::Co return type is incomplete: ") +
             t.getAsString())
                .str());
      }
      *kind.mutable_c9_co()->mutable_element_type() =
          ictx.ConvertQualType(t,
                               /*lifetimes=*/nullptr, /*nullable=*/true,
                               ictx.AreAssumedLifetimesEnabledForTarget(
                                   ictx.GetOwningTarget(*specialization_decl)));
      return llvm::Error::success();
    }
  }

  kind.set_non_special();
  return llvm::Error::success();
}

// Returns the `DynCallable` information for the given `specialization_decl`.
//
// If the given `specialization_decl` is not a `rs::DynCallable`, returns
// `std::nullopt`. If it is a `rs::DynCallable` but has other errors,
// returns an error.
std::optional<llvm::Expected<BridgeType>> ExtractCallable(
    ImportContext& ictx,
    const clang::ClassTemplateSpecializationDecl& specialization_decl) {
  const clang::CXXRecordDecl* templated_decl =
      specialization_decl.getSpecializedTemplate()->getTemplatedDecl();

  auto top_level_namespace =
      AsTopLevelNamespace(templated_decl->getDeclContext());
  BridgeType::Callable::BackingType backing_type;
  if ((top_level_namespace == "rs" || top_level_namespace == "rs_std") &&
      templated_decl->getName() == "DynCallable") {
    backing_type = BridgeType::Callable::DYN_CALLABLE;
  } else if (top_level_namespace == "absl" &&
             templated_decl->getName() == "AnyInvocable") {
    backing_type = BridgeType::Callable::ANY_INVOCABLE;
  } else if (top_level_namespace == "absl" &&
             templated_decl->getName() == "FunctionRef") {
    backing_type = BridgeType::Callable::FUNCTION_REF;
  } else if ((top_level_namespace == "rs" || top_level_namespace == "rs_std") &&
             templated_decl->getName() == "FnRef") {
    backing_type = BridgeType::Callable::FN_REF;
  } else if (top_level_namespace == "std" &&
             templated_decl->getName() == "function_ref") {
    backing_type = BridgeType::Callable::STD_FUNCTION_REF;
  } else {
    return std::nullopt;
  }

  // `std::function_ref` is declared as `template <class... S>`, so its single
  // signature argument arrives wrapped in a parameter pack.
  llvm::ArrayRef<clang::TemplateArgument> template_args =
      specialization_decl.getTemplateArgs().asArray();
  if (template_args.size() == 1 &&
      template_args[0].getKind() == clang::TemplateArgument::Pack) {
    template_args = template_args[0].getPackAsArray();
  }
  if (template_args.size() != 1 ||
      template_args[0].getKind() != clang::TemplateArgument::Type) {
    return crubit::InvalidArgumentError(
        "Callable template specialization must have exactly one template "
        "argument");
  }
  const clang::FunctionProtoType* sig_fn_type =
      template_args[0]
          .getAsType()
          .getTypePtr()
          ->getAs<clang::FunctionProtoType>();

  if (sig_fn_type == nullptr) {
    return crubit::InvalidArgumentError(
        "Failed to get function signature for DynCallable");
  }

  // Extract the function kind based on the qualifiers.
  BridgeType::Callable::FnTrait fn_trait;
  if (sig_fn_type->getRefQualifier() == clang::RQ_RValue) {
    // Regardless of whether it's && or const &&, it's a FnOnce.
    fn_trait = BridgeType::Callable::FN_ONCE;
  } else if (sig_fn_type->getMethodQuals().hasConst()) {
    fn_trait = BridgeType::Callable::FN;
  } else {
    fn_trait = BridgeType::Callable::FN_MUT;
  }

  if ((backing_type == BridgeType::Callable::FUNCTION_REF ||
       backing_type == BridgeType::Callable::FN_REF ||
       backing_type == BridgeType::Callable::STD_FUNCTION_REF) &&
      fn_trait == BridgeType::Callable::FN_ONCE) {
    return crubit::InvalidArgumentError(
        "FunctionRef/FnRef does not support && qualifier");
  }

  // Convert the return type, ensuring that it is complete first.
  if (sig_fn_type->getReturnType()->isIncompleteType()) {
    // void is always considered incomplete, but is valid.
    bool ok = sig_fn_type->getReturnType()->isVoidType() ||
              ictx.sema_.isCompleteType(specialization_decl.getLocation(),
                                        sig_fn_type->getReturnType());
    if (!ok) {
      return crubit::InvalidArgumentError(
          (llvm::Twine("Return type of callable is incomplete: ") +
           sig_fn_type->getReturnType().getAsString())
              .str());
    }
  }
  // TODO(b/454627672): is templated_decl the right decl to check for
  // assumed_lifetimes?
  CcType return_type =
      ictx.ConvertQualType(sig_fn_type->getReturnType(),
                           /*lifetimes=*/nullptr,
                           /*nullable=*/true,
                           ictx.AreAssumedLifetimesEnabledForTarget(
                               ictx.GetOwningTarget(*templated_decl)));

  std::vector<CcType> param_types;
  // Convert the parameter types, ensuring that they are complete first.
  param_types.reserve(sig_fn_type->getNumParams());
  for (clang::QualType param_type : sig_fn_type->getParamTypes()) {
    if (param_type->isIncompleteType()) {
      bool ok = ictx.sema_.isCompleteType(specialization_decl.getLocation(),
                                          param_type);
      if (!ok) {
        return crubit::InvalidArgumentError(
            (llvm::Twine("Parameter type of callable is incomplete: ") +
             param_type.getAsString())
                .str());
      }
    }
    // TODO(b/454627672): is specialization_decl the right decl to check for
    // assumed_lifetimes?
    CcType param_cc_type =
        ictx.ConvertQualType(param_type, /*lifetimes=*/nullptr,
                             /*nullable=*/true,
                             ictx.AreAssumedLifetimesEnabledForTarget(
                                 ictx.GetOwningTarget(specialization_decl)));
    param_types.push_back(std::move(param_cc_type));
  }

  BridgeType result;
  auto* c = result.mutable_callable();
  c->set_backing_type(backing_type);
  c->set_fn_trait(fn_trait);
  c->set_is_noexcept(sig_fn_type->isNothrow());
  *c->mutable_return_type() = std::move(return_type);
  for (auto& param : param_types) {
    *c->add_param_types() = std::move(param);
  }
  return result;
}

}  // namespace

llvm::Expected<SafetyAnnotation> CXXRecordDeclImporter::GetSafetyAnnotation(
    const clang::Decl& decl) {
  CRUBIT_ASSIGN_OR_RETURN(std::optional<AnnotateArgs> args,
                          GetAnnotateAttrArgs(decl, "crubit_override_unsafe"));
  if (args.has_value()) {
    if (args->size() != 1) {
      return crubit::InvalidArgumentError(
          "`crubit_override_unsafe` annotation must have exactly one argument");
    }

    auto is_unsafe = GetExprAsBool(*args->front(), decl.getASTContext());
    if (!is_unsafe) {
      llvm::consumeError(is_unsafe.takeError());
      return crubit::InvalidArgumentError(
          "`crubit_override_unsafe` annotation must have a bool argument");
    }
    if (*is_unsafe) {
      return SafetyAnnotation::SAFETY_ANNOTATION_UNSAFE;
    } else {
      return SafetyAnnotation::SAFETY_ANNOTATION_DISABLE_UNSAFE;
    }
  }

  // Enable `unsafe_view` if either the view's owning target or the current
  // API-owning target opts in: preserving owning-target opt-in avoids
  // downgrading views owned by `unsafe_view` targets, while checking the
  // current target still applies `unsafe_view` to views from targets like
  // `cc_std`.
  if (crubit::HasAttr<clang::PointerAttr>(&decl) &&
      (ictx_.IsUnsafeViewEnabledForTarget(ictx_.GetOwningTarget(decl)) ||
       ictx_.IsUnsafeViewEnabledForTarget(ictx_.invocation_.target_))) {
    return SafetyAnnotation::SAFETY_ANNOTATION_UNSAFE;
  }

  return SafetyAnnotation::SAFETY_ANNOTATION_UNANNOTATED;
}

std::optional<Identifier> CXXRecordDeclImporter::GetTranslatedFieldName(
    const clang::FieldDecl* field_decl) {
  if (field_decl->getName().empty()) {
    CRUBIT_CHECK(
        !field_decl->hasAttr<clang::NoUniqueAddressAttr>() &&
        "Unnamed fields can't be annotated with [[no_unique_address]]");
    // We don't just conjure an artificial name for an unnamed field, because
    // in the future such fields may be elided entirely - see unnamed members
    // in:
    // - https://en.cppreference.com/w/c/language/struct
    // - https://rust-lang.github.io/rfcs/2102-unnamed-fields.html
    return std::nullopt;
  }

  llvm::Expected<TranslatedIdentifier> name =
      ictx_.GetTranslatedIdentifier(*field_decl);
  if (!name) {
    unsigned field_pos = field_decl->getFieldIndex();
    return {
        Identifier((llvm::Twine("__field_") + llvm::Twine(field_pos)).str())};
  }
  return (*name).rs_identifier();
}

bool IsKnownAttr(const clang::Attr& attr) {
  return clang::isa<clang::AlignedAttr>(attr) ||
         clang::isa<clang::EmptyBasesAttr>(attr) ||
         clang::isa<clang::FinalAttr>(attr) ||
         clang::isa<clang::OwnerAttr>(attr) ||
         clang::isa<clang::PointerAttr>(attr) ||
         clang::isa<clang::PreferredNameAttr>(attr) ||
         clang::isa<clang::TrivialABIAttr>(attr) ||
         clang::isa<clang::TypeNullableAttr>(attr) ||
         clang::isa<clang::ScopedLockableAttr>(attr) ||
         clang::isa<clang::CapabilityAttr>(attr) ||
         clang::isa<clang::ReentrantCapabilityAttr>(attr) ||
         clang::isa<clang::UnusedAttr>(attr) ||
         clang::isa<clang::WarnUnusedAttr>(attr) ||
         clang::isa<clang::PackedAttr>(attr) ||
         clang::isa<clang::MaxFieldAlignmentAttr>(attr);
}

static crubit::ffi::StatusOrOptionalString ToFlatProto(
    llvm::Expected<std::optional<std::string>>& unknown_attr) {
  crubit::ffi::StatusOrOptionalString proto;
  if (!unknown_attr) {
    proto.set_err(llvm::toString(unknown_attr.takeError()));
  } else if (unknown_attr->has_value()) {
    proto.set_ok_value(**unknown_attr);
  }
  return proto;
}

std::unique_ptr<crubit::ffi::Item> CXXRecordDeclImporter::Import(
    clang::CXXRecordDecl* record_decl) {
  const clang::DeclContext* decl_context = record_decl->getDeclContext();
  if (decl_context->isFunctionOrMethod()) {
    return nullptr;
  }
  if (ictx_.HasBeenAlreadySuccessfullyImported(*record_decl)) {
    CRUBIT_FATAL()
        << ("THIS IS A BUG: the type was marked as imported, so we "
            "short-circuited evaluation here. However, instead of the fully "
            "imported type being used, apparently this empty stub was used "
            "instead. Report this upstream.");
  }
  if (record_decl->isInjectedClassName()) {
    return nullptr;
  }
  if (record_decl->isImplicit()) {
    return nullptr;
  }
  if (clang::isa<clang::ClassTemplatePartialSpecializationDecl>(record_decl)) {
    return ictx_.ImportUnsupportedItem(
        *record_decl, std::nullopt,
        {FormattedError::Static(
            "Partially-specialized class templates are not supported")});
  }

  if (ictx_.IsInvalidTemplateSpecialization(*record_decl)) {
    return nullptr;
  }

  std::optional<std::string> nodiscard;
  std::optional<std::string> deprecated;
  auto unknown_attr =
      CollectUnknownAttrs(*record_decl, [&](const clang::Attr& attr) {
        if (IsKnownAttr(attr) || IsIgnoredVisibilityAttr(attr)) {
          return true;
        } else if (auto* unused_attr =
                       clang::dyn_cast<clang::WarnUnusedResultAttr>(&attr)) {
          nodiscard.emplace(unused_attr->getMessage());
          return true;
        } else if (auto* deprecated_attr =
                       clang::dyn_cast<clang::DeprecatedAttr>(&attr)) {
          deprecated.emplace(deprecated_attr->getMessage());
          return true;
        }
        return false;
      });
  if (!unknown_attr) {
    return ictx_.ImportUnsupportedItem(
        *record_decl, std::nullopt,
        {FormattedError::FromStatus(unknown_attr.takeError())});
  }

  std::string rs_name, cc_name;
  clang::SourceLocation source_loc;
  std::optional<std::string> doc_comment;
  bool is_explicit_class_template_instantiation_definition = false;
  std::optional<TemplateSpecialization> template_specialization;
  std::optional<BridgeType> bridge_type =
      GetBridgeTypeAnnotation(ictx_, *record_decl);

  auto args = GetAnnotationWithStringArgs(*record_decl, "crubit_owned_pointee");
  if (!args) {
    return ictx_.ImportUnsupportedItem(
        *record_decl, std::nullopt,
        {FormattedError::FromStatus(args.takeError())});
  }

  std::optional<OwnedPtrConfig> owned_ptr_config;

  if (args->has_value()) {
    const auto& args_vec = **args;
    if (args_vec.empty() || args_vec.size() > 2) {
      return ictx_.ImportUnsupportedItem(
          *record_decl, std::nullopt,
          {FormattedError::Static(
              "crubit_owned_pointee takes 1 or 2 arguments")});
    }

    std::string owned_ptr_type = args_vec[0];
    std::string drop_impl = "DropImpl";

    if (args_vec.size() == 2) {
      drop_impl = args_vec[1];
    }

    OwnedPtrConfig cfg;
    cfg.set_owned_ptr_type(std::move(owned_ptr_type));
    cfg.set_drop_impl(std::move(drop_impl));
    owned_ptr_config = std::move(cfg);
  }

  BazelLabel owning_target = ictx_.GetOwningTarget(*record_decl);
  std::optional<ItemId> enclosing_item_id = std::nullopt;

  // Reports an unsupported type with the given error.
  //
  // This is preferred to invoking `ImportUnsupportedItem` directly because it
  // ensures that the path is set correctly. Note that this cannot be used above
  // because the enclosing item ID and translated name are not yet available.
  auto unsupported = [this, &record_decl, &rs_name,
                      &enclosing_item_id](FormattedError error) {
    return ictx_.ImportUnsupportedItem(*record_decl, Identifier(rs_name),
                                       enclosing_item_id, {std::move(error)});
  };

  llvm::Expected<crubit::ffi::RecordType> record_type =
      TranslateRecordType(*record_decl);
  if (!record_type) {
    return unsupported(FormattedError::FromStatus(record_type.takeError()));
  }
  bool is_canonical_template_alias = false;
  if (auto* specialization_decl =
          clang::dyn_cast<clang::ClassTemplateSpecializationDecl>(
              record_decl)) {
    is_explicit_class_template_instantiation_definition =
        specialization_decl->getSpecializationKind() ==
        clang::TSK_ExplicitInstantiationDefinition;
    rs_name = ictx_.GetMangledName(*specialization_decl);
    llvm::Expected<std::string> status_or_cc_name =
        CcName(ictx_.ctx_, specialization_decl);
    if (!status_or_cc_name) {
      return ictx_.ImportUnsupportedItem(
          *record_decl, std::nullopt,
          {FormattedError::FromStatus(status_or_cc_name.takeError())});
    }
    cc_name = *std::move(status_or_cc_name);

    TemplateSpecialization& ts = template_specialization.emplace();

    llvm::Error ts_status =
        PopulateTemplateSpecializationKind(ictx_, specialization_decl, ts);
    if (ts_status) {
      return ictx_.ImportUnsupportedItem(
          *record_decl, std::nullopt,
          {FormattedError::FromStatus(std::move(ts_status))});
    }

    doc_comment = ictx_.GetComment(*specialization_decl);
    if (!doc_comment.has_value()) {
      doc_comment =
          ictx_.GetComment(*specialization_decl->getSpecializedTemplate());
    }
    source_loc = specialization_decl->getBeginLoc();
    // Specify defining_target if it's a template instantiation.
    auto instantiation_source =
        specialization_decl->getSpecializedTemplateOrPartial();
    clang::NamedDecl* decl;
    if (auto* template_decl =
            llvm::dyn_cast_if_present<clang::ClassTemplateDecl*>(
                instantiation_source)) {
      // `getSpecializedTemplateOrPartial()` can return a ClassTemplateDecl
      // corresponding to a forward declaration, even if a definition is
      // available elsewhere. If we have a forward declaration, we need to
      // navigate to the definition's ClassTemplateDecl to ensure we generate
      // bindings against the full definition of the template instead of just
      // the forward declaration.
      if (clang::CXXRecordDecl* definition =
              template_decl->getTemplatedDecl()->getDefinition()) {
        if (auto* definition_template_decl =
                definition->getDescribedClassTemplate()) {
          template_decl = definition_template_decl;
        }
      }
      decl = template_decl;
    } else {
      decl = llvm::dyn_cast_if_present<
          clang::ClassTemplatePartialSpecializationDecl*>(instantiation_source);
    }
    if (!ictx_.invocation_.should_instantiate_template_from_path(
            ictx_.sema_.getSourceManager(), decl->getLocation())) {
      return ictx_.ImportUnsupportedItem(
          *record_decl, std::nullopt,
          {FormattedError::PrefixedStrCat(
              "Class template instantiation forbidden by blocklist",
              record_decl->getQualifiedNameAsString())});
    }
    ts.set_defining_target(ictx_.GetOwningTarget(*decl));
    if (clang::TypedefNameDecl* alias_decl =
            ictx_.GetTemplateSpecializationAlias(specialization_decl)) {
      llvm::Expected<TranslatedIdentifier> alias_name =
          ictx_.GetTranslatedIdentifier(*alias_decl);
      if (!alias_name) {
        return ictx_.ImportUnsupportedItem(
            *record_decl, std::nullopt,
            {FormattedError::PrefixedStrCat(
                "preferred_name is not supported",
                llvm::toString(alias_name.takeError()))});
      }
      rs_name = alias_name->rs_identifier().Ident();
      cc_name = alias_name->cc_identifier.Ident();
      is_canonical_template_alias = true;
      llvm::Expected<std::optional<ItemId>> alias_enclosing_item_id =
          ictx_.GetEnclosingItemId(alias_decl);
      if (!alias_enclosing_item_id) {
        return ictx_.ImportUnsupportedItem(
            *record_decl, std::nullopt,
            {FormattedError::FromStatus(alias_enclosing_item_id.takeError())});
      }
      enclosing_item_id = *std::move(alias_enclosing_item_id);
    }

    if (std::optional<llvm::Expected<BridgeType>> extracted_callable =
            ExtractCallable(ictx_, *specialization_decl)) {
      if (!(*extracted_callable)) {
        return ictx_.ImportUnsupportedItem(
            *record_decl, std::nullopt,
            {FormattedError::FromStatus(extracted_callable->takeError())});
      }
      bridge_type = **std::move(extracted_callable);
    }

    if (!bridge_type.has_value()) {
      llvm::Expected<std::optional<BridgeType>> builtin_bridge_type =
          GetBuiltinBridgeType(specialization_decl);
      if (!builtin_bridge_type) {
        return ictx_.ImportUnsupportedItem(
            *record_decl, std::nullopt,
            {FormattedError::FromStatus(builtin_bridge_type.takeError())});
      }
      bridge_type = *std::move(builtin_bridge_type);
    }
  } else {
    const clang::NamedDecl* named_decl = record_decl;
    if (record_decl->getName().empty()) {
      if (auto* typedef_decl = record_decl->getTypedefNameForAnonDecl()) {
        named_decl = typedef_decl;
      } else {
        // Skip anonymous structs that don't get a name via typedecl.
        return nullptr;
      }
    }
    CRUBIT_CHECK(!named_decl->getName().empty());

    llvm::Expected<TranslatedIdentifier> record_name =
        ictx_.GetTranslatedIdentifier(*named_decl);
    if (!record_name) {
      return ictx_.ImportUnsupportedItem(
          *record_decl, std::nullopt,
          {FormattedError::PrefixedStrCat(
              "Record name is not supported",
              llvm::toString(record_name.takeError()))});
    }
    rs_name = record_name->rs_identifier().Ident();
    cc_name = record_name->cc_identifier.Ident();
    doc_comment = ictx_.GetComment(*record_decl);
    source_loc = record_decl->getBeginLoc();
  }

  if (rs_name.size() > 160) {
    // rustdoc generates filenames using these names, so they can't be too long.
    // Preserve the prefix of the name for debugging. The hash must be stable
    // across runs. (llvm::MD5Hash returns the lower 64 bits of the MD5 hash,
    // and we need some extra headroom for the full file name.)
    rs_name = (llvm::Twine(rs_name.substr(0, 160 - 17)) + "_" +
               llvm::Twine::utohexstr(llvm::MD5Hash(rs_name)).str())
                  .str();
  }

  if (!enclosing_item_id.has_value()) {
    llvm::Expected<std::optional<ItemId>> real_enclosing_item_id =
        ictx_.GetEnclosingItemId(record_decl);
    if (!real_enclosing_item_id) {
      return ictx_.ImportUnsupportedItem(
          *record_decl, std::nullopt,
          {FormattedError::FromStatus(real_enclosing_item_id.takeError())});
    }
    enclosing_item_id = *std::move(real_enclosing_item_id);
  }
  if (record_decl->isDependentContext()) {
    // We can't pass this to getASTRecordLayout() or it'll segfault.
    // TODO(jeanpierreda): investigate what we can do to support dependent records?
    // All I know is that I saw other code calling getASTRecordLayout() do the
    // same check. But getASTRecordLayout() itself doesn't actually document
    // this.
    return unsupported(
        FormattedError::Static("Dependent records are not supported"));
  }

  if (record_decl->isCompleteDefinition() &&
      std::any_of(record_decl->field_begin(), record_decl->field_end(),
                  [](const clang::FieldDecl* field_decl) {
                    return crubit::HasAttr<clang::PackedAttr>(field_decl);
                  })) {
    return unsupported(
        FormattedError::Static("Records with packed fields are not supported"));
  }

  auto pack = GetPack(ictx_.ctx_, *record_decl);
  if (pack.has_value()) {
    // An explicit alignment on the record itself, or on the typedef naming an
    // anonymous record, is applied on top of the packed layout.
    const clang::Decl* align_sources[] = {
        record_decl, record_decl->getTypedefNameForAnonDecl()};
    for (const clang::Decl* decl : align_sources) {
      const auto* aligned =
          decl == nullptr ? nullptr : decl->getAttr<clang::AlignedAttr>();
      if (aligned != nullptr &&
          ictx_.ctx_.toCharUnitsFromBits(aligned->getAlignment(ictx_.ctx_))
                  .getQuantity() > *pack) {
        return unsupported(FormattedError::Static(
            "Records with packed layout and explicit alignment greater than "
            "packed alignment are not supported"));
      }
    }
  }

  ictx_.MarkAsSuccessfullyImported(*record_decl);
  // With precompiled header modules, the definition may come from a module
  // that was loaded (because the include scanner found an `#include` of its
  // header), but that isn't imported by the headers of the current target.
  // Such a definition is not reachable, and the generated C++ code can't use
  // it, so the record is treated as incomplete. Without modules, every
  // definition is reachable.
  if (!record_decl->isCompleteDefinition() ||
      !ictx_.sema_.hasReachableDefinition(record_decl)) {
    auto item = std::make_unique<crubit::ffi::Item>();
    auto* incomplete = item->mutable_incomplete_record();
    incomplete->mutable_cc_name()->set_identifier(cc_name);
    incomplete->mutable_rs_name()->set_identifier(rs_name);
    incomplete->set_unique_name(ictx_.GetUniqueName(*record_decl));
    incomplete->set_id(ictx_.GenerateItemId(*record_decl));
    incomplete->set_owning_target(std::move(owning_target));
    if (unknown_attr->has_value()) {
      incomplete->set_unknown_attr(std::move(**unknown_attr));
    }
    incomplete->set_record_type(*record_type);
    if (enclosing_item_id.has_value()) {
      incomplete->set_enclosing_item_id(*enclosing_item_id);
    }
    return item;
  }

  ictx_.sema_.ForceDeclarationOfImplicitMembers(record_decl);

  const clang::ASTRecordLayout& layout =
      ictx_.ctx_.getASTRecordLayout(record_decl);

  bool is_derived_class = record_decl->getNumBases() != 0;
  bool override_alignment = record_decl->hasAttr<clang::AlignedAttr>() ||
                            is_derived_class || layout.hasOwnVFPtr();

  bool is_effectively_final =
      record_decl->isEffectivelyFinal() || record_decl->isUnion();

  // The members of a record that is always bound as a handwritten Rust type or
  // bridged type never get bindings, so they are not imported. Importing them
  // would also import the types they mention (e.g. `std::default_delete<T>` for
  // `std::unique_ptr<T>::deleter_type`), which would get bindings.
  const bool has_members_without_bindings =
      (bridge_type.has_value() && HasMembersWithoutBindings(*bridge_type)) ||
      (template_specialization.has_value() &&
       HasMembersWithoutBindings(*template_specialization));
  std::vector<ItemId> item_ids;
  if (!has_members_without_bindings) {
    item_ids = ictx_.GetItemIdsInSourceOrder(record_decl);
  }
  // Hidden friends of base classes are found by ADL, too. Import operators
  // defined this way (e.g. by CRTP mixins) as if they were hidden friends of
  // this record.
  if (!has_members_without_bindings &&
      owning_target == ictx_.invocation_.target_) {
    std::vector<ItemId> inherited_operator_ids =
        ictx_.ImportInheritedFriendOperators(record_decl);
    item_ids.insert(item_ids.end(), inherited_operator_ids.begin(),
                    inherited_operator_ids.end());
  }
  const clang::TypedefNameDecl* anon_typedef =
      record_decl->getTypedefNameForAnonDecl();

  auto is_thread_safe =
      HasAnnotationWithoutArgs(*record_decl, "crubit_thread_safe");
  if (!is_thread_safe) {
    return unsupported(FormattedError::FromStatus(is_thread_safe.takeError()));
  }

  // Automatically treat std::atomic<T> as CRUBIT_THREAD_SAFE so that its
  // generated methods take &self (interior mutability) and it derives
  // Send+Sync.
  if (template_specialization.has_value() &&
      template_specialization->kind().has_std_atomic()) {
    *is_thread_safe = true;
  }

  llvm::Expected<TraitDerives> trait_derives = GetTraitDerives(*record_decl);
  if (!trait_derives) {
    return unsupported(FormattedError::FromStatus(trait_derives.takeError()));
  }

  if (*is_thread_safe) {
    if (trait_derives->send() == TraitImplPolarity::NEGATIVE ||
        trait_derives->sync() == TraitImplPolarity::NEGATIVE) {
      return unsupported(FormattedError::Static(
          "CRUBIT_THREAD_SAFE types cannot opt out of `Send` or `Sync`."));
    }
    trait_derives->set_send(TraitImplPolarity::POSITIVE);
    trait_derives->set_sync(TraitImplPolarity::POSITIVE);
  }

  llvm::Expected<SafetyAnnotation> safety_annotation =
      GetSafetyAnnotation(*record_decl);
  if (!safety_annotation) {
    return unsupported(
        FormattedError::FromStatus(safety_annotation.takeError()));
  }

  std::vector<std::string> lifetime_inputs;
  bool has_template_argument_lifetime = false;
  if (ictx_.AreAssumedLifetimesEnabledForTarget(
          ictx_.GetOwningTarget(*record_decl))) {
    auto lifetime_inputs_or_err =
        CollectLifetimeInputs(ictx_.sema_.getASTContext(), record_decl);
    if (!lifetime_inputs_or_err) {
      return unsupported(
          FormattedError::FromStatus(lifetime_inputs_or_err.takeError()));
    } else {
      lifetime_inputs.reserve(lifetime_inputs_or_err->size());
      llvm::transform(*lifetime_inputs_or_err,
                      std::back_inserter(lifetime_inputs),
                      [](llvm::StringRef lifetime_view) {
                        return std::string(lifetime_view);
                      });
    }
    if (const auto* specialization_decl =
            clang::dyn_cast<clang::ClassTemplateSpecializationDecl>(
                record_decl)) {
      if (std::optional<std::string> lifetime =
              ictx_.GetTemplateArgumentLifetimeParam(*specialization_decl)) {
        lifetime_inputs.push_back(*std::move(lifetime));
        has_template_argument_lifetime = true;
      }
    }
  }

  llvm::Expected<bool> detected_formatter = ictx_.DetectFormatter(*record_decl);
  if (!detected_formatter) {
    return unsupported(
        FormattedError::FromStatus(detected_formatter.takeError()));
  }

  ItemId id = ictx_.GenerateItemId(*record_decl);
  ictx_.invocation_.child_item_ids_[id] = std::move(item_ids);

  bool record_impl_debug_enabled = ictx_.IsRecordImplDebugEnabledForTarget(
      ictx_.GetOwningTarget(*record_decl));

  bool impl_debug = false;
  if (record_impl_debug_enabled) {
    if (trait_derives->debug() != TraitImplPolarity::NONE) {
      return unsupported(FormattedError::Static(
          "derive(Debug) is deprecated when record_impl_debug is enabled. "
          "Debug is implemented by default; use CRUBIT_OVERRIDE_DEBUG(false) "
          "to opt out."));
    }
    llvm::Expected<std::optional<bool>> override_debug =
        ictx_.GetCrubitOverrideDebugAnnotation(*record_decl);
    if (!override_debug) {
      return unsupported(
          FormattedError::FromStatus(override_debug.takeError()));
    }
    impl_debug = override_debug->value_or(!record_decl->isAbstract());
  }
  bool has_private_pointer_or_reference_fields = false;
  std::vector<std::string> field_explicit_lifetimes;
  bool assumed_lifetimes_enabled = ictx_.AreAssumedLifetimesEnabledForTarget(
      ictx_.GetOwningTarget(*record_decl));
  for (const clang::FieldDecl* field : record_decl->fields()) {
    if (field->getAccess() != clang::AS_public) {
      clang::QualType t = field->getType();
      if (t->isPointerType() || t->isReferenceType()) {
        has_private_pointer_or_reference_fields = true;
      }
    }
    if (assumed_lifetimes_enabled) {
      llvm::Expected<std::vector<llvm::StringRef>> field_lifetimes =
          CollectAllExplicitLifetimes(ictx_.sema_.getASTContext(),
                                      field->getType());
      if (!field_lifetimes) {
        return unsupported(
            FormattedError::FromStatus(field_lifetimes.takeError()));
      }
      for (llvm::StringRef lifetime : *field_lifetimes) {
        if (!llvm::is_contained(field_explicit_lifetimes, lifetime)) {
          field_explicit_lifetimes.emplace_back(lifetime);
        }
      }
    }
  }

  auto fields = ImportFields(record_decl);

  auto item = std::make_unique<crubit::ffi::Item>();
  auto* record = item->mutable_record();
  record->mutable_rs_name()->set_identifier(rs_name);
  record->mutable_cc_name()->set_identifier(cc_name);
  record->set_unique_name(ictx_.GetUniqueName(*record_decl));
  record->set_mangled_cc_name(ictx_.GetMangledName(*record_decl));
  record->set_id(id);
  record->set_owning_target(std::move(owning_target));
  if (template_specialization.has_value()) {
    *record->mutable_template_specialization() =
        *std::move(template_specialization);
  }
  if (unknown_attr->has_value()) {
    record->set_unknown_attr(std::move(**unknown_attr));
  }
  if (doc_comment.has_value()) {
    record->set_doc_comment(std::move(*doc_comment));
  }
  if (bridge_type.has_value()) {
    *record->mutable_bridge_type() = *std::move(bridge_type);
  }
  if (owned_ptr_config.has_value()) {
    *record->mutable_owned_ptr_config() = *std::move(owned_ptr_config);
  }
  *record->mutable_decl_loc() = ictx_.ConvertDeclLocation(source_loc, nullptr);
  for (auto& base : GetUnambiguousPublicBases(*record_decl)) {
    *record->add_unambiguous_public_bases() = std::move(base);
  }
  for (auto& field : fields) {
    *record->add_fields() = std::move(field);
  }
  record->mutable_size_align()->set_size(layout.getSize().getQuantity());
  record->mutable_size_align()->set_alignment(
      layout.getAlignment().getQuantity());
  if (pack.has_value()) {
    record->set_pack(*pack);
  }
  *record->mutable_trait_derives() = *std::move(trait_derives);
  record->set_is_derived_class(is_derived_class);
  record->set_has_virtual_bases(record_decl->getNumVBases() != 0);
  record->set_override_alignment(override_alignment);
  record->set_safety_annotation(*safety_annotation);
  record->set_copy_constructor(
      GetCopyCtorSpecialMemberFunc(ictx_, *record_decl));
  record->set_move_constructor(
      GetMoveCtorSpecialMemberFunc(ictx_, *record_decl));
  record->set_destructor(GetDestructorSpecialMemberFunc(*record_decl));
  auto br_result =
      relocatability_analysis_.GetBitwiseRelocatability(ictx_, record_decl);
  if (br_result.kind == BitwiseRelocatableResult::Kind::kError) {
    return ictx_.HardError(
        *record_decl, FormattedError::PrefixedStrCat(
                          "Type is not bitwise-relocatable, but was annotated "
                          "with CRUBIT_UNSAFE_BITWISE_RELOCATABLE",
                          br_result.reason));
  }
  record->set_is_rust_movable(br_result.kind ==
                              BitwiseRelocatableResult::Kind::kYes);
  if (br_result.kind != BitwiseRelocatableResult::Kind::kYes) {
    record->set_not_rust_movable_reason(br_result.reason);
  }
  for (const std::string& field : br_result.libcxx_only_fields) {
    record->add_libcxx_only_fields(field);
  }
  record->set_is_inheritable(!is_effectively_final);
  record->set_is_abstract(record_decl->isAbstract());
  if (nodiscard.has_value()) {
    record->set_nodiscard(std::move(*nodiscard));
  }
  record->set_record_type(*record_type);
  record->set_is_aggregate(record_decl->isAggregate());
  record->set_is_canonical_alias(anon_typedef != nullptr ||
                                 is_canonical_template_alias);
  record->set_is_explicit_class_template_instantiation_definition(
      is_explicit_class_template_instantiation_definition);
  if (enclosing_item_id.has_value()) {
    record->set_enclosing_item_id(*enclosing_item_id);
  }
  record->set_overloads_operator_delete(
      MayOverloadOperatorDelete(*record_decl));
  record->set_has_private_or_deleted_operator_delete(
      HasPrivateOrDeletedOperatorDelete(*record_decl));
  record->set_detected_formatter(*detected_formatter);
  record->set_detected_hasher(DetectHasher(*record_decl));
  record->set_impl_debug(impl_debug);
  record->set_has_private_pointer_or_reference_fields(
      has_private_pointer_or_reference_fields);
  for (const auto& lifetime : field_explicit_lifetimes) {
    record->add_field_explicit_lifetimes(lifetime);
  }
  record->set_has_template_argument_lifetime(has_template_argument_lifetime);
  record->set_is_thread_safe(*is_thread_safe);
  for (const auto& lifetime_input : lifetime_inputs) {
    record->add_lifetime_inputs(lifetime_input);
  }
  if (deprecated.has_value()) {
    record->set_deprecated(std::move(*deprecated));
  }

  // If the align attribute was attached to the typedef decl, we should
  // apply it to the generated record.
  //
  // TODO(jeanpierreda): We also need this logic for non-anonymous structs, where we
  // instead copy the struct into a new decl with this typedef's decl id.
  // So this part probably needs to be factored out somewhere that
  // typedef_name.cc can get at it.
  if (anon_typedef != nullptr) {
    auto* aligned = anon_typedef->getAttr<clang::AlignedAttr>();
    if (aligned) {
      int64_t size = record->size_align().size();
      int64_t alignment =
          ictx_.ctx_.toCharUnitsFromBits(aligned->getAlignment(ictx_.ctx_))
              .getQuantity();
      record->mutable_size_align()->set_alignment(alignment);
      record->set_override_alignment(true);
      // If it has alignment, update the `record->size` to the aligned
      // one, because that size is going to be used as this record's
      // canonical size in IR and in the binding code.

      // Make sure that `alignment` is a power of 2.
      CRUBIT_CHECK(!(alignment & (alignment - 1)));

      // Given that `alignment` is a power of 2, we can round it up by
      // a bit arithmetic: `alignment - 1` clears the single bit of it
      // while turning all the zeros in the right to 1s. Adding
      // `alignment - 1` and doing &~ with it effectively rounds it up
      // to the next multiple of the alignment.
      size = (size + alignment - 1) & ~(alignment - 1);
      record->mutable_size_align()->set_size(size);
    }
  }
  return item;
}

std::vector<crubit::ffi::Field> CXXRecordDeclImporter::ImportFields(
    clang::CXXRecordDecl* record_decl) {
  clang::AccessSpecifier default_access =
      record_decl->isClass() ? clang::AS_private : clang::AS_public;
  std::vector<crubit::ffi::Field> fields;
  const clang::ASTRecordLayout& layout =
      ictx_.ctx_.getASTRecordLayout(record_decl);
  for (const clang::FieldDecl* field_decl : record_decl->fields()) {
    clang::AccessSpecifier access = field_decl->getAccess();
    if (access == clang::AS_none) {
      access = default_access;
    }

    const clang::tidy::lifetimes::ValueLifetimes* no_lifetimes = nullptr;
    CcType type = [&]() {
      switch (access) {
        case clang::AS_public:
          // TODO(mboehme): Once lifetime_annotations supports retrieving
          // lifetimes in field types, pass these to ConvertQualType().
          // TODO(b/454627672): is record_decl the right decl to check for
          // assumed_lifetimes?
          return ictx_.ConvertQualType(
              field_decl->getType(), no_lifetimes,
              /*nullable=*/true,
              ictx_.AreAssumedLifetimesEnabledForTarget(
                  ictx_.GetOwningTarget(*record_decl)));
        case clang::AS_protected:
        case clang::AS_private:
        case clang::AS_none:
          // As a performance optimization (i.e. to keep the generated code
          // small) we can emit private fields as opaque blobs of bytes.  This
          // may avoid the need to include supporting types in the generated
          // code (e.g. avoiding extra template instantiations).  See also
          // b/226580208 and <internal link>.
          return CcTypeError(FormattedError::Static(
              "Types of non-public C++ fields can be elided away"));
      }
    }();

    bool is_inheritable = false;
    auto* field_record = field_decl->getType()->getAsCXXRecordDecl();
    if (field_record) {
      // If it is a record as a direct member, its item must be already
      // imported.
      const auto* item = ictx_.GetImportedItem(*field_record);
      if (item && item->has_record()) {
        is_inheritable = item->record().is_inheritable();
      }
    }

    uint64_t size;
    if (field_decl->isZeroSize(ictx_.ctx_)) {
      size = 0;
    } else if (field_decl->isBitField()) {
      size = field_decl->getBitWidthValue();
    } else {
      size = ictx_.ctx_.getTypeSize(field_decl->getType());
    }

    std::optional<std::string> deprecated;
    auto unknown_attr = [&]() -> llvm::Expected<std::optional<std::string>> {
      // Rust does not support per-field `#[repr(align(N))]` or alignment on
      // `type` aliases, so fields with explicit alignment must be replaced with
      // opaque byte blobs (with padding up to their Clang AST offset) to
      // preserve struct layout. We return an error here rather than relying on
      // `CollectUnknownAttrs` because:
      // 1. Targets with `:experimental` enabled ignore `Ok(Some(attr))` from
      //    `CollectUnknownAttrs`, whereas an `Err` status unconditionally
      //    forces opaque-blob fallback in `field_rs_type_kind_for_layout`.
      // 2. Alignment inherited from a `typedef` or `using` alias is recorded on
      //    the field's `TypeInfo` (`RequiredByTypedef`), not in `field_decl`'s
      //    attribute list.
      if (field_decl->hasAttr<clang::AlignedAttr>() ||
          ictx_.ctx_.getTypeInfo(field_decl->getType()).AlignRequirement ==
              clang::AlignRequirementKind::RequiredByTypedef) {
        return crubit::UnimplementedError(llvm::Twine(
            "Fields with explicit alignment attributes are not supported"));
      } else {
        return CollectUnknownAttrs(*field_decl, [&](const clang::Attr& attr) {
          if (auto* deprecated_attr =
                  clang::dyn_cast<clang::DeprecatedAttr>(&attr)) {
            deprecated.emplace(deprecated_attr->getMessage());
            return true;
          } else if (clang::isa<clang::UnusedAttr>(attr)) {
            return true;
          } else if (clang::isa<clang::ExplicitInitAttr>(attr)) {
            return true;
          }
          return false;
        });
      }
    }();
    crubit::ffi::Field proto_field;
    if (auto rust_id = GetTranslatedFieldName(field_decl);
        rust_id.has_value()) {
      *proto_field.mutable_rust_identifier() = *std::move(rust_id);
    }
    if (auto cpp_id = StringRefToOptionalIdentifier(field_decl->getName());
        cpp_id.has_value()) {
      *proto_field.mutable_cpp_identifier() = *std::move(cpp_id);
    }
    if (auto comment = ictx_.GetComment(*field_decl); comment.has_value()) {
      proto_field.set_doc_comment(*comment);
    }
    *proto_field.mutable_type() = std::move(type);
    proto_field.set_access(TranslateAccessSpecifier(access));
    proto_field.set_offset(layout.getFieldOffset(field_decl->getFieldIndex()));
    proto_field.set_size(size);
    if (!unknown_attr || unknown_attr->has_value()) {
      *proto_field.mutable_unknown_attr() = ToFlatProto(unknown_attr);
    }
    proto_field.set_is_no_unique_address(
        field_decl->hasAttr<clang::NoUniqueAddressAttr>());
    proto_field.set_is_bitfield(field_decl->isBitField());
    proto_field.set_is_inheritable(is_inheritable);
    proto_field.set_is_mutable(field_decl->isMutable());
    if (deprecated.has_value()) {
      proto_field.set_deprecated(std::move(*deprecated));
    }
    fields.push_back(std::move(proto_field));
  }
  return fields;
}

// Returns true if C++ name lookup in `derived` doesn't find `method`, a public
// method of a base class, because it is hidden, ambiguous, or inaccessible.
static bool IsHiddenInDerivedClass(clang::Sema& sema,
                                   const clang::CXXMethodDecl& method,
                                   clang::CXXRecordDecl& derived) {
  clang::LookupResult result(sema, method.getDeclName(), derived.getLocation(),
                             clang::Sema::LookupMemberName);
  result.suppressDiagnostics();
  sema.LookupQualifiedName(result, &derived);
  if (result.isAmbiguous()) return true;
  for (auto it = result.begin(); it != result.end(); ++it) {
    // `getUnderlyingDecl` looks through `using Base::Method;`.
    if (it.getAccess() == clang::AS_public &&
        (*it)->getUnderlyingDecl()->getCanonicalDecl() ==
            method.getCanonicalDecl()) {
      return false;
    }
  }
  return true;
}

std::vector<crubit::ffi::BaseClass>
CXXRecordDeclImporter::GetUnambiguousPublicBases(
    clang::CXXRecordDecl& record_decl) const {
  // This function is unfortunate: the only way to correctly get information
  // about the bases is lookupInBases. It runs a complex O(N^3) algorithm for
  // e.g. correctly determining virtual base paths, etc.
  //
  // However, lookupInBases does not recurse into a class once it's found.
  // So we need to call lookupInBases once per class, making this O(N^4).

  // Only the target of `record_decl` generates its upcasts and its inherited
  // methods.
  const bool supports_template_bases =
      ictx_.IsOoCastingTemplateBaseEnabledForCurrentTarget() &&
      ictx_.IsFromCurrentTarget(record_decl);
  llvm::SmallPtrSet<const clang::CXXRecordDecl*, 4> seen;
  std::vector<crubit::ffi::BaseClass> bases;
  clang::CXXBasePaths paths;
  paths.setOrigin(&record_decl);

  auto next_class = [&]() {
    const clang::CXXRecordDecl* found = nullptr;

    // Matches the first new class it encounters (and adds it to `seen`, so
    // that future runs don't rediscover it.)
    auto is_new_class = [&](const clang::CXXBaseSpecifier* base_specifier,
                            clang::CXXBasePath&) {
      const auto* record_decl = base_specifier->getType()->getAsCXXRecordDecl();
      if (found) {
        return record_decl == found;
      }

      if (record_decl && seen.insert(record_decl).second) {
        found = record_decl;
        return true;
      }
      return false;
    };
    return record_decl.lookupInBases(is_new_class, paths);
  };

  for (; next_class(); paths.clear()) {
    for (const clang::CXXBasePath& path : paths) {
      if (path.Access != clang::AS_public) {
        continue;
      }
      const clang::CXXBaseSpecifier& base_specifier =
          *path[path.size() - 1].Base;
      const clang::QualType& base = base_specifier.getType();
      if (paths.isAmbiguous(ictx_.ctx_.getCanonicalType(base))) {
        continue;
      }

      clang::CXXRecordDecl* base_record_decl =
          CRUBIT_DIE_IF_NULL(base_specifier.getType()->getAsCXXRecordDecl());
      if (!clang::isa<clang::ClassTemplateSpecializationDecl>(
              base_record_decl)) {
        if (!ictx_.EnsureSuccessfullyImported(base_record_decl)) continue;
      } else if (!supports_template_bases &&
                 !ictx_.HasBeenAlreadySuccessfullyImported(*base_record_decl)) {
        // If `supports_template_bases` is false, then a template base class is
        // only used if an earlier declaration already made Crubit import it.
        // Otherwise, `Importer::ImportTemplateBases` might import
        // `base_record_decl` later, and the bindings generator ignores base
        // classes that are not in the IR.
        continue;
      }

      std::optional<int64_t> offset = {0};
      for (const clang::CXXBasePathElement& base_path_element : path) {
        if (base_path_element.Base->isVirtual()) {
          offset.reset();
          break;
        }
        *offset +=
            ictx_.ctx_.getASTRecordLayout(base_path_element.Class)
                .getBaseClassOffset(CRUBIT_DIE_IF_NULL(
                    base_path_element.Base->getType()->getAsCXXRecordDecl()))
                .getQuantity();
      }
      CRUBIT_CHECK((!offset.has_value() || *offset >= 0) &&
                   "Concrete base classes should have non-negative offsets.");
      crubit::ffi::BaseClass base_class;
      base_class.set_base_record_id(ictx_.GenerateItemId(*base_record_decl));
      if (offset.has_value()) {
        base_class.set_offset(*offset);
      }
      // TODO(b/601822849): Remove this check if inherited methods are forwarded
      // across targets.
      if (ictx_.IsFromCurrentTarget(*base_record_decl)) {
        for (const clang::CXXMethodDecl* method : base_record_decl->methods()) {
          // Constructors and destructors aren't inherited. Looking up a
          // conversion function can instantiate the conversion function
          // templates of `record_decl`, which can fail.
          if (method->isImplicit() || method->getAccess() != clang::AS_public ||
              clang::isa<clang::CXXConstructorDecl, clang::CXXDestructorDecl,
                         clang::CXXConversionDecl>(method)) {
            continue;
          }
          if (IsHiddenInDerivedClass(ictx_.sema_, *method, record_decl)) {
            base_class.add_hidden_methods(ictx_.GenerateItemId(*method));
          }
        }
      }
      bases.push_back(std::move(base_class));
      break;
    }
  }
  return bases;
}

llvm::Expected<std::optional<BridgeType>>
CXXRecordDeclImporter::GetBuiltinBridgeType(
    const clang::ClassTemplateSpecializationDecl* decl) {
  const clang::CXXRecordDecl* cxx_record_decl =
      decl->getSpecializedTemplate()->getTemplatedDecl();
  const clang::DeclContext* context = cxx_record_decl->getDeclContext();
  bool is_std_namespace = false;
  while (context) {
    if (context->isStdNamespace()) {
      is_std_namespace = true;
      break;
    }
    context = context->getParent();
  }

  if (!is_std_namespace) {
    return std::nullopt;
  }

  clang::StringRef name = cxx_record_decl->getName();
  // TODO(b/454627672): is cxx_record_decl the right decl to check for
  // assumed_lifetimes?
  auto cc_type_of_arg = [&](unsigned int index) {
    return ictx_.ConvertQualType(
        /*qual_type=*/decl->getTemplateArgs()[index].getAsType(),
        /*lifetimes=*/nullptr, /*nullable=*/true,
        ictx_.AreAssumedLifetimesEnabledForTarget(
            ictx_.GetOwningTarget(*cxx_record_decl)));
  };

  // Both `BridgeType::StdOptional` and `TemplateSpecialization::StdOptional`
  // are recorded for `std::optional`; the bindings generator uses the latter
  // unless the inner type has no layout-compatible form (b/570673464).
  if (name == "optional") {
    BridgeType result;
    *result.mutable_std_optional()->mutable_inner_type() = cc_type_of_arg(0);
    return result;
  }

  if (name == "pair") {
    BridgeType result;
    auto* p = result.mutable_std_pair();
    *p->mutable_first_type() = cc_type_of_arg(0);
    *p->mutable_second_type() = cc_type_of_arg(1);
    return result;
  }

  if (name == "basic_string") {
    const clang::TemplateArgumentList& args = decl->getTemplateArgs();
    if (args.size() >= 3) {
      clang::QualType char_type = args[0].getAsType();
      clang::QualType traits_type = args[1].getAsType();
      clang::QualType allocator_type = args[2].getAsType();

      auto is_char = [](clang::QualType t) {
        if (const auto* builtin = t->getAs<clang::BuiltinType>()) {
          return builtin->getKind() == clang::BuiltinType::Char_S ||
                 builtin->getKind() == clang::BuiltinType::Char_U;
        }
        return false;
      };

      auto is_std_specialization = [](clang::QualType t, llvm::StringRef name,
                                      auto check_arg) {
        const auto* spec =
            clang::dyn_cast_or_null<clang::ClassTemplateSpecializationDecl>(
                t->getAsCXXRecordDecl());
        if (spec == nullptr) return false;
        const clang::CXXRecordDecl* templated =
            spec->getSpecializedTemplate()->getTemplatedDecl();
        if (templated == nullptr || templated->getName() != name ||
            !templated->getDeclContext()->isStdNamespace()) {
          return false;
        }
        if (spec->getTemplateArgs().size() != 1) return false;
        return check_arg(spec->getTemplateArgs()[0]);
      };

      auto is_char_arg = [&](const clang::TemplateArgument& arg) {
        if (arg.getKind() != clang::TemplateArgument::Type) return false;
        return is_char(arg.getAsType());
      };

      if (is_char(char_type) &&
          is_std_specialization(traits_type, "char_traits", is_char_arg) &&
          is_std_specialization(allocator_type, "allocator", is_char_arg)) {
        BridgeType result;
        result.set_std_string();
        return result;
      }
    }
    // HACK: restoring old behavior that hid a bug in our logic for std::wstring
    // TODO(b/468093766): Fail in the ordinary Record handling logic, not here.
    CcType char_type = cc_type_of_arg(0);
    if (char_type.variant().has_error()) {
      return crubit::InternalError(
          char_type.variant().error().error().message());
    }
  }
  // Add builtin bridge types here as needed.

  return std::nullopt;
}

namespace internal {

// Determines the Rust bridge path for a given Proto2 message declaration.
// Protobuf messages can be nested, resulting in C++ names like `Outer_Inner`.
// This function resolves the nesting by looking up the parent messages in the
// C++ AST, and formats the resulting path as `outer::Inner` in Rust.
std::string GetProto2MessageRustNameImpl(
    llvm::StringRef message_name,
    llvm::unique_function<bool(llvm::StringRef)> is_parent_proto) {
  llvm::StringRef current = message_name;
  std::vector<llvm::StringRef> path;

  // Traverse nested protobuf messages by searching for '_' in the name and
  // checking if the prefix corresponds to an enclosing protobuf message.
  while (true) {
    bool found = false;
    // Search for '_' from right to left to handle multiple levels of nesting.
    for (size_t last_underscore = current.rfind('_');
         !found && last_underscore != llvm::StringRef::npos &&
         last_underscore > 0;
         last_underscore = current.rfind('_', last_underscore - 1)) {
      llvm::StringRef prefix = current.substr(0, last_underscore);
      if (is_parent_proto(prefix)) {
        // Found the parent proto message. The suffix is the inner message
        // name. Add it to our path and continue with the parent.
        path.push_back(current.substr(last_underscore + 1));
        current = prefix;
        found = true;
      }
    }
    // If no valid parent proto message was found by splitting at '_',
    // the current string is the outermost message name. Add it and stop.
    if (!found) {
      path.push_back(current);
      break;
    }
  }

  std::string rust_name = std::string(path.back());
  if (path.size() > 1) {
    rust_name = ToSnakeCase(rust_name);
    for (size_t i = path.size() - 2; i > 0; --i) {
      rust_name += "::";
      rust_name += ToSnakeCase(path[i]);
    }
    rust_name += "::";
    rust_name += std::string(path.front());
  }
  return rust_name;
}

}  // namespace internal

}  // namespace crubit
