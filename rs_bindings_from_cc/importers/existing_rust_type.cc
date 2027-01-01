// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#include "rs_bindings_from_cc/importers/existing_rust_type.h"

#include <memory>
#include <optional>
#include <string>
#include <utility>
#include <vector>

#include "common/annotation_reader.h"
#include "common/status_macros.h"
#include "rs_bindings_from_cc/ast_util.h"
#include "rs_bindings_from_cc/decl_importer.h"
#include "rs_bindings_from_cc/importers/bitwise_relocatable.h"
#include "rs_bindings_from_cc/ir.h"
#include "rs_bindings_from_cc/ir_generated.h"
#include "clang/AST/ASTContext.h"
#include "clang/AST/Attr.h"
#include "clang/AST/Decl.h"
#include "clang/AST/DeclBase.h"
#include "clang/AST/DeclCXX.h"
#include "clang/AST/DeclTemplate.h"
#include "clang/AST/TemplateName.h"
#include "clang/AST/Type.h"
#include "clang/Sema/Sema.h"
#include "llvm/ADT/ArrayRef.h"
#include "llvm/ADT/StringRef.h"
#include "llvm/ADT/Twine.h"
#include "llvm/Support/Casting.h"
#include "llvm/Support/Error.h"

namespace crubit {
namespace {

// Gets the crubit_internal_same_abi attribute for `decl`.
// If the attribute is specified, returns true. If it's unspecified, returns
// false. If the attribute is malformed, returns a bad status.
//
// `decl` must not be null.
llvm::Expected<bool> GetIsSameAbiAttribute(const clang::Decl* decl) {
  CRUBIT_ASSIGN_OR_RETURN(
      std::optional<AnnotateArgs> args,
      GetAnnotateAttrArgs(*decl, "crubit_internal_same_abi"));
  if (args.has_value() && !args->empty()) {
    return crubit::InvalidArgumentError(
        "The `crubit_internal_same_abi` attribute takes no arguments.");
  }
  return args.has_value();
}

std::string_view ArgKindToString(clang::TemplateArgument::ArgKind kind) {
  switch (kind) {
    case clang::TemplateArgument::Null:
      return "Null";
    case clang::TemplateArgument::Type:
      return "Type";
    case clang::TemplateArgument::Declaration:
      return "Declaration";
    case clang::TemplateArgument::NullPtr:
      return "NullPtr";
    case clang::TemplateArgument::Integral:
      return "Integral";
    case clang::TemplateArgument::StructuralValue:
      return "StructuralValue";
    case clang::TemplateArgument::Template:
      return "Template";
    case clang::TemplateArgument::TemplateExpansion:
      return "TemplateExpansion";
    case clang::TemplateArgument::Expression:
      return "Expression";
    case clang::TemplateArgument::Pack:
      return "Pack";
    default:
      return "unknown";
  }
}

// Returns the ClassTemplateSpecializationDecl of `crubit::{name}` if `type` is
// an instantiation of it, or nullptr otherwise.
const clang::
    ClassTemplateSpecializationDecl* _Nullable GetCrubitClassTemplateSpecializationDecl(
        clang::QualType type, llvm::StringRef name) {
  const auto* record_type = type->getAs<clang::RecordType>();
  if (record_type == nullptr) {
    return nullptr;
  }
  const clang::RecordDecl* record_decl = record_type->getDecl();
  if (llvm::StringRef(record_decl->getName()) != name) {
    return nullptr;
  }
  if (!record_decl->getDeclContext()->isNamespace()) {
    return nullptr;
  }
  const clang::NamespaceDecl* rust_type_namespace_decl =
      llvm::cast<clang::NamespaceDecl>(record_decl->getDeclContext());
  if (rust_type_namespace_decl->getName() != "rust_type") {
    return nullptr;
  }
  if (!rust_type_namespace_decl->getParent()->isNamespace()) {
    return nullptr;
  }
  const clang::NamespaceDecl* crubit_namespace_decl =
      llvm::cast<clang::NamespaceDecl>(rust_type_namespace_decl->getParent());
  if (crubit_namespace_decl->getName() != "crubit") {
    return nullptr;
  }
  return llvm::dyn_cast<clang::ClassTemplateSpecializationDecl>(record_decl);
}

struct CrubitInternalRustType {
  std::string format_string;
  std::vector<TemplateArg> format_args;
};

// Gets the crubit_internal_rust_type attribute for `decl`.
llvm::Expected<std::optional<CrubitInternalRustType>>
GetCrubitInternalRustTypeAttr(ImportContext& ictx, const clang::Decl& decl) {
  CRUBIT_ASSIGN_OR_RETURN(
      std::optional<AnnotateArgs> opt_args,
      GetAnnotateAttrArgs(decl, "crubit_internal_rust_type"));
  if (!opt_args.has_value()) return std::nullopt;
  const AnnotateArgs& args = *opt_args;
  if (args.empty()) {
    return crubit::InvalidArgumentError(
        "crubit.rs-bug: Crubit expects the annotation to expand to the form "
        "`[[clang::annotate\"crubit_internal_rust_type\", \"RustType\", "
        "crubit::rust_type::Args<T1, T2, ...>())]]`, but instead only found "
        "`[[clang::annotate\"crubit_internal_rust_type\", \"RustType\")]]`");
  }
  CRUBIT_ASSIGN_OR_RETURN(
      llvm::StringRef format_string,
      GetExprAsStringLiteral(*args.front(), decl.getASTContext()));

  if (args.size() < 2) {
    return CrubitInternalRustType{.format_string = std::string(format_string)};
  }
  if (args.size() > 2) {
    return crubit::InvalidArgumentError(
        "crubit.rs-bug: Crubit expects the annotation to expand to the form "
        "`[[clang::annotate\"crubit_internal_rust_type\", \"RustType\", "
        "crubit::rust_type::Args<T1, T2, ...>())]]`, but instead found "
        "`[[clang::annotate\"crubit_internal_rust_type\", \"RustType\", /* "
        "more than 1 trailing argument */)]]`");
  }

  const clang::ClassTemplateSpecializationDecl* spec =
      GetCrubitClassTemplateSpecializationDecl(args[1]->getType(), "Args");
  if (spec == nullptr) {
    return crubit::InvalidArgumentError(
        "crubit.rs-bug: Crubit expects the annotation to expand to the form "
        "`[[clang::annotate\"crubit_internal_rust_type\", \"RustType\", "
        "crubit::rust_type::Args<T1, T2, ...>())]]`, but instead found "
        "`[[clang::annotate\"crubit_internal_rust_type\", \"RustType\", /* "
        "something other than `crubit::crubit_internal_rust_type_args<...>()` "
        "*/)]]`");
  }

  // In `crubit::crubit_internal_rust_type_args<A, B, C>`, there's only one
  // template argument: a Pack. To get A, B, and C, we need to call
  // `getPackAsArray()` on that template argument.
  if (spec->getTemplateArgs().size() != 1) {
    return crubit::InvalidArgumentError(
        (llvm::Twine(
             "crubit.rs-bug: Crubit expects the annotation to expand to the "
             "form "
             "`[[clang::annotate\"crubit_internal_rust_type\", \"RustType\", "
             "crubit::rust_type::Args<T1, T2, ...>())]]`, but instead found "
             "`[[clang::annotate\"crubit_internal_rust_type\", \"RustType\", "
             "crubit::crubit_internal_rust_type_args<...>())]]`, where the "
             "inner "
             "`<...>` has ") +
         llvm::Twine(spec->getTemplateArgs().size()) +
         " template arguments instead of a single pack argument.")
            .str());
  }

  const clang::TemplateArgument& spec_template_arg =
      spec->getTemplateArgs().get(0);
  if (spec_template_arg.getKind() != clang::TemplateArgument::Pack) {
    return crubit::InvalidArgumentError(
        (llvm::Twine(
             "crubit.rs-bug: Crubit expects the annotation to expand to the "
             "form "
             "`[[clang::annotate\"crubit_internal_rust_type\", \"RustType\", "
             "crubit::rust_type::Args<T1, T2, ...>())]]`, but instead found "
             "`[[clang::annotate\"crubit_internal_rust_type\", \"RustType\", "
             "crubit::rust_type::Args<...>())]]`, where the inner `<...>` has "
             "a "
             "single argument of kind ") +
         ArgKindToString(spec_template_arg.getKind()) +
         " instead of a Pack argument.")
            .str());
  }

  llvm::ArrayRef<clang::TemplateArgument> pack =
      spec_template_arg.getPackAsArray();

  std::vector<TemplateArg> format_args;
  format_args.reserve(pack.size());
  for (const auto& arg : pack) {
    if (arg.getKind() != clang::TemplateArgument::Type) {
      return crubit::InvalidArgumentError(
          (llvm::Twine(
               "The template arguments of `CRUBIT_INTERNAL_RUST_TYPE` must be "
               "types, found ") +
           ArgKindToString(arg.getKind()) +
           ". For const generics, use `crubit::rust_type::Const<N>`.")
              .str());
    }
    clang::QualType type = arg.getAsType();

    if (const auto* const_generic =
            GetCrubitClassTemplateSpecializationDecl(type, "Const")) {
      // The user wrote `crubit::const_generic<N>`, so we need to extract the
      // value of N from this.

      // Ensure that there is exactly one template argument (anything else
      // should be impossible).
      if (const_generic->getTemplateArgs().size() != 1) {
        return crubit::InvalidArgumentError(
            "crubit.rs-bug: `crubit::rust_type::Const` must have exactly one "
            "template argument.");
      }

      const clang::TemplateArgument& const_generic_arg =
          const_generic->getTemplateArgs().get(0);

      if (const_generic_arg.getKind() != clang::TemplateArgument::Integral) {
        return crubit::InvalidArgumentError(
            (llvm::Twine("`crubit::rust_type::Const` template argument must be "
                         "an integral "
                         "constant, found: ") +
             ArgKindToString(const_generic_arg.getKind()))
                .str());
      }
      TemplateArg template_arg;
      if (const_generic_arg.getIntegralType()->isBooleanType()) {
        template_arg.set_bool_value(
            const_generic_arg.getAsIntegral().getBoolValue());
      } else {
        template_arg.set_int_value(
            const_generic_arg.getAsIntegral().getExtValue());
      }
      format_args.push_back(std::move(template_arg));
    } else {
      // TODO(b/454627672): is specialization_decl the right decl to check
      // for assumed_lifetimes?
      TemplateArg template_arg;
      *template_arg.mutable_type() =
          ictx.ConvertQualType(type, /*lifetimes=*/nullptr, /*nullable=*/true,
                               ictx.AreAssumedLifetimesEnabledForTarget(
                                   ictx.GetOwningTarget(*spec)));
      format_args.push_back(std::move(template_arg));
    }
  }

  return CrubitInternalRustType{
      .format_string = std::string(format_string),
      .format_args = std::move(format_args),
  };
}
}  // namespace

std::unique_ptr<crubit::ffi::Item> ExistingRustTypeImporter::Import(
    clang::TypeDecl* type_decl) {
  llvm::Expected<std::optional<CrubitInternalRustType>> opt_attr =
      GetCrubitInternalRustTypeAttr(ictx_, *type_decl);
  if (!opt_attr) {
    return ictx_.HardError(
        *type_decl,
        // Failure here indicates that there was an incorrect attempt to use the
        // `crubit_internal_rust_type` attribute. This attribute should never
        // result in the generation of a Rust type, so we use the unnameable
        // kind.
        FormattedError::PrefixedStrCat(
            "Invalid CRUBIT_INTERNAL_RUST_TYPE attribute",
            llvm::toString(opt_attr.takeError())));
  }
  if (!opt_attr->has_value()) {
    return nullptr;
  }
  auto [format_string, format_args] = **std::move(opt_attr);
  llvm::Expected<bool> is_same_abi = GetIsSameAbiAttribute(type_decl);
  if (!is_same_abi) {
    return ictx_.HardError(*type_decl,
                           FormattedError::PrefixedStrCat(
                               "Invalid crubit_internal_is_same_abi attribute",
                               llvm::toString(is_same_abi.takeError())));
  }

  std::optional<std::string> label_hint;
  auto hint_val = GetAnnotationWithStringArg(
      *type_decl, "crubit_internal_rust_type_label_hint");
  if (!hint_val) {
    return ictx_.HardError(
        *type_decl,
        FormattedError::PrefixedStrCat(
            "Invalid crubit_internal_rust_type_label_hint attribute",
            llvm::toString(hint_val.takeError())));
  }
  if (hint_val->has_value()) {
    label_hint = **std::move(hint_val);
  }

  clang::ASTContext& context = type_decl->getASTContext();
  llvm::Expected<std::vector<llvm::StringRef>> lifetime_inputs =
      CollectLifetimeInputs(context, type_decl);
  if (!lifetime_inputs) {
    return ictx_.HardError(*type_decl,
                           FormattedError::PrefixedStrCat(
                               "Invalid lifetime_params attribute",
                               llvm::toString(lifetime_inputs.takeError())));
  }
  clang::QualType cc_qualtype = context.getTypeDeclType(type_decl);
  const clang::Type* cpp_type = cc_qualtype.getTypePtr();
  if (cpp_type == nullptr) return nullptr;
  // Tag keywords (e.g. `struct`, `class`, `union`) are suppressed so we get
  // `Foo` instead of `struct Foo`.
  clang::PrintingPolicy policy(context.getLangOpts());
  policy.SuppressTagKeyword = true;
  policy.FullyQualifiedName = true;
  std::string cc_name = cc_qualtype.getAsString(policy);

  llvm::Expected<std::optional<ItemId>> enclosing_item_id =
      ictx_.GetEnclosingItemId(type_decl);
  if (!enclosing_item_id) {
    return ictx_.ImportUnsupportedItem(
        *type_decl, std::nullopt,
        {FormattedError::FromStatus(enclosing_item_id.takeError())});
  }

  if (const clang::CXXRecordDecl* record_decl = cpp_type->getAsCXXRecordDecl();
      record_decl != nullptr && IsAnnotatedBitwiseRelocatable(*record_decl)) {
    BitwiseRelocatableResult result =
        relocatability_analysis_.GetBitwiseRelocatability(ictx_, record_decl);
    if (result.kind == BitwiseRelocatableResult::Kind::kError) {
      return ictx_.HardError(*type_decl, result.ToError());
    }
  }

  ictx_.MarkAsSuccessfullyImported(*type_decl);

  auto item = std::make_unique<crubit::ffi::Item>();
  auto* existing = item->mutable_existing_rust_type();
  existing->set_rs_name(std::move(format_string));
  existing->set_cc_name(std::move(cc_name));
  existing->set_unique_name(ictx_.GetUniqueName(*type_decl));
  for (auto& arg : format_args) {
    *existing->add_template_args() = std::move(arg);
  }
  for (llvm::StringRef lifetime : *lifetime_inputs) {
    existing->add_lifetime_inputs(std::string(lifetime));
  }
  existing->set_owning_target(ictx_.GetOwningTarget(*type_decl));
  if (!cpp_type->isIncompleteType()) {
    auto* size_align = existing->mutable_size_align();
    size_align->set_size(context.getTypeSizeInChars(cpp_type).getQuantity());
    size_align->set_alignment(
        context.getTypeAlignInChars(cpp_type).getQuantity());
    existing->set_is_trivially_copyable(
        cc_qualtype.isTriviallyCopyableType(context));
  }
  existing->set_is_same_abi(*is_same_abi);
  existing->set_id(ictx_.GenerateItemId(*type_decl));
  existing->set_impl_debug(ictx_.IsRecordImplDebugEnabledForTarget(
                               ictx_.GetOwningTarget(*type_decl)) &&
                           ictx_.ImplementsCoreFmtDebug(*type_decl));
  if (label_hint.has_value()) {
    existing->set_label_hint(*std::move(label_hint));
  }
  return item;
}

}  // namespace crubit
