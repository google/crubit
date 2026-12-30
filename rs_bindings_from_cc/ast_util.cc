// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#include "rs_bindings_from_cc/ast_util.h"

#include <algorithm>
#include <cstddef>
#include <optional>
#include <string>
#include <string_view>
#include <utility>
#include <vector>

#include "common/annotation_reader.h"
#include "common/check.h"
#include "common/status.h"
#include "common/status_macros.h"
#include "rs_bindings_from_cc/clang_compat_macros.h"
#include "rs_bindings_from_cc/decl_importer.h"
#include "rs_bindings_from_cc/ir.h"
#include "rs_bindings_from_cc/recording_diagnostic_consumer.h"
#include "clang/AST/ASTConcept.h"
#include "clang/AST/ASTContext.h"
#include "clang/AST/Attr.h"
#include "clang/AST/Attrs.inc"
#include "clang/AST/Decl.h"
#include "clang/AST/DeclBase.h"
#include "clang/AST/DeclCXX.h"
#include "clang/AST/DeclTemplate.h"
#include "clang/AST/DeclarationName.h"
#include "clang/AST/Expr.h"
#include "clang/AST/ExprCXX.h"
#include "clang/AST/RecursiveASTVisitor.h"
#include "clang/AST/TemplateBase.h"
#include "clang/AST/Type.h"
#include "clang/Basic/AttrKinds.h"
#include "clang/Basic/LLVM.h"
#include "clang/Basic/Specifiers.h"
#include "clang/Sema/Scope.h"
#include "clang/Sema/Sema.h"
#include "llvm/ADT/DenseSet.h"
#include "llvm/ADT/STLFunctionalExtras.h"
#include "llvm/ADT/SmallPtrSet.h"
#include "llvm/ADT/StringRef.h"
#include "llvm/Support/Casting.h"
#include "llvm/Support/Error.h"

namespace crubit {

bool IsFullClassTemplateSpecializationOrChild(const clang::Decl* decl) {
  if (clang::isa<clang::ClassTemplatePartialSpecializationDecl>(decl)) {
    return false;
  }
  if (clang::isa<clang::ClassTemplateSpecializationDecl>(decl)) {
    return true;
  }

  if (const auto* decl_context = decl->getDeclContext()) {
    return IsFullClassTemplateSpecializationOrChild(
        clang::dyn_cast<clang::Decl>(decl_context));
  }

  return false;
}

std::optional<llvm::StringRef> AsTopLevelNamespace(
    const clang::DeclContext* context) {
  if (!context->isNamespace()) {
    return std::nullopt;
  }

  const auto* namespace_decl = clang::cast<clang::NamespaceDecl>(context);
  if (namespace_decl->isInline()) {
    return AsTopLevelNamespace(namespace_decl->getParent());
  }

  if (!context->getParent()->getRedeclContext()->isTranslationUnit()) {
    return std::nullopt;
  }

  const clang::IdentifierInfo* identifier_info =
      namespace_decl->getIdentifier();
  if (!identifier_info) {
    return std::nullopt;
  }
  return identifier_info->getName();
}

std::optional<clang::QualType> GetAbslOptionalRefElementType(
    clang::QualType type) {
  const auto* spec_decl =
      clang::dyn_cast_or_null<clang::ClassTemplateSpecializationDecl>(
          type.getCanonicalType()->getAsCXXRecordDecl());
  if (spec_decl == nullptr) return std::nullopt;
  const clang::CXXRecordDecl* templated_decl =
      spec_decl->getSpecializedTemplate()->getTemplatedDecl();
  if (templated_decl == nullptr ||
      AsTopLevelNamespace(templated_decl->getDeclContext()) != "absl" ||
      templated_decl->getName() != "optional_ref") {
    return std::nullopt;
  }
  const clang::TemplateArgumentList& args = spec_decl->getTemplateArgs();
  if (args.size() != 1 || args[0].getKind() != clang::TemplateArgument::Type) {
    return std::nullopt;
  }
  return args[0].getAsType();
}

namespace {

bool ContainsAbslOptionalRefImpl(
    const clang::ASTContext& ast_context, clang::QualType type,
    llvm::SmallPtrSetImpl<const clang::CXXRecordDecl*>& visited) {
  type = ast_context.getBaseElementType(type);
  if (GetAbslOptionalRefElementType(type).has_value()) {
    return true;
  }
  const clang::CXXRecordDecl* record =
      type.getCanonicalType()->getAsCXXRecordDecl();
  if (record == nullptr) {
    return false;
  }
  if (const clang::CXXRecordDecl* def = record->getDefinition()) {
    record = def;
  }
  if (!visited.insert(record).second) {
    return false;
  }
  if (const auto* spec =
          clang::dyn_cast<clang::ClassTemplateSpecializationDecl>(record)) {
    auto check_template_arg = [&](const auto& self,
                                  const clang::TemplateArgument& arg) -> bool {
      switch (arg.getKind()) {
        case clang::TemplateArgument::Type:
          return ContainsAbslOptionalRefImpl(ast_context, arg.getAsType(),
                                             visited);
        case clang::TemplateArgument::Pack:
          for (const clang::TemplateArgument& pack_arg : arg.pack_elements()) {
            if (self(self, pack_arg)) return true;
          }
          return false;
        default:
          return false;
      }
    };
    for (const clang::TemplateArgument& arg :
         spec->getTemplateArgs().asArray()) {
      if (check_template_arg(check_template_arg, arg)) {
        return true;
      }
    }
  }
  if (record->hasDefinition()) {
    for (const clang::CXXBaseSpecifier& base : record->bases()) {
      if (ContainsAbslOptionalRefImpl(ast_context, base.getType(), visited)) {
        return true;
      }
    }
    for (const clang::FieldDecl* field : record->fields()) {
      if (ContainsAbslOptionalRefImpl(ast_context, field->getType(), visited)) {
        return true;
      }
    }
  }
  return false;
}

}  // namespace

bool ContainsAbslOptionalRef(const clang::ASTContext& ast_context,
                             clang::QualType type) {
  llvm::SmallPtrSet<const clang::CXXRecordDecl*, 8> visited;
  return ContainsAbslOptionalRefImpl(ast_context, type, visited);
}

llvm::Expected<clang::QualType> ParameterizedByTAndStdTraitT(
    const clang::ASTContext& ast_context,
    const clang::ClassTemplateSpecializationDecl* spec_decl,
    llvm::StringRef std_trait_name) {
  const clang::TemplateArgumentList& args = spec_decl->getTemplateArgs();
  if (args.size() != 2) {
    return InvalidArgumentError((llvm::Twine("Template specialization \'") +
                                 spec_decl->getNameAsString() +
                                 "\' should have two template arguments")
                                    .str());
  }

  clang::QualType t = args[0].getAsType();
  clang::QualType std_trait_t = args[1].getAsType();

  const auto* std_trait_spec_decl =
      clang::dyn_cast_or_null<clang::ClassTemplateSpecializationDecl>(
          std_trait_t->getAsCXXRecordDecl());
  if (std_trait_spec_decl == nullptr ||
      std_trait_spec_decl->getTemplateArgs().size() != 1) {
    return InvalidArgumentError((llvm::Twine("Template specialization \'") +
                                 std_trait_t.getAsString() +
                                 "\' should have one template argument")
                                    .str());
  }

  const clang::CXXRecordDecl* std_trait_templated_decl =
      std_trait_spec_decl->getSpecializedTemplate()->getTemplatedDecl();
  if (std_trait_templated_decl == nullptr ||
      std_trait_templated_decl->getName() != std_trait_name ||
      !std_trait_templated_decl->getDeclContext()->isStdNamespace()) {
    return InvalidArgumentError(
        (llvm::Twine("Template specialization \'") + std_trait_t.getAsString() +
         "\' is not a specialization of std::" + std_trait_name)
            .str());
  }

  const clang::TemplateArgument& arg =
      std_trait_spec_decl->getTemplateArgs()[0];
  CRUBIT_CHECK(arg.getKind() == clang::TemplateArgument::Type)
      << "Expected type template argument on type trait '"
      << llvm::StringRef(std_trait_name).str() << "'";
  if (!ast_context.hasSameType(arg.getAsType(), t)) {
    return InvalidArgumentError((llvm::Twine("Template argument \'") +
                                 t.getAsString() +
                                 "\' does not match template argument \'" +
                                 arg.getAsType().getAsString() + "\'")
                                    .str());
  }

  return t;
}

bool IsClangLifetimeAnnotation(const clang::Attr& attr) {
  return clang::isa<clang::LifetimeBoundAttr>(attr) ||
         clang::isa<clang::LifetimeCaptureByAttr>(attr);
}

clang::QualType StripPointersReferencesAndArrays(
    const clang::ASTContext& ast_context, clang::QualType type) {
  while (true) {
    if (type->isPointerType() || type->isReferenceType()) {
      type = type->getPointeeType();
    } else if (const clang::ArrayType* array_type =
                   ast_context.getAsArrayType(type)) {
      type = array_type->getElementType();
    } else {
      return type;
    }
  }
}

bool IsTypeValueOrRefToConst(clang::QualType candidate,
                             clang::CanQualType target) {
  return candidate->getCanonicalTypeUnqualified() == target ||
         (candidate->isLValueReferenceType() &&
          candidate.getNonReferenceType().getCanonicalType() ==
              target.withConst());
}

bool IsClangCoroAnnotation(const clang::Attr& attr) {
  return clang::isa<clang::CoroReturnTypeAttr>(attr) ||
         clang::isa<clang::CoroWrapperAttr>(attr) ||
         clang::isa<clang::CoroLifetimeBoundAttr>(attr) ||
         clang::isa<clang::CoroDisableLifetimeBoundAttr>(attr) ||
         clang::isa<clang::CoroAwaitElidableAttr>(attr) ||
         clang::isa<clang::CoroAwaitElidableArgumentAttr>(attr) ||
         clang::isa<clang::CoroOnlyDestroyWhenCompleteAttr>(attr);
}

bool IsIgnoredVisibilityAttr(const clang::Attr& attr) {
  return clang::isa<clang::VisibilityAttr>(attr) ||
         clang::isa<clang::TypeVisibilityAttr>(attr) ||
         clang::isa<clang::DLLImportAttr>(attr) ||
         clang::isa<clang::DLLExportAttr>(attr) ||
         clang::isa<clang::DLLImportStaticLocalAttr>(attr) ||
         clang::isa<clang::DLLExportStaticLocalAttr>(attr) ||
         clang::isa<clang::DLLExportOnDeclAttr>(attr);
}

llvm::Expected<std::optional<std::string>> CollectUnknownAttrs(
    const clang::Decl& decl,
    llvm::function_ref<bool(const clang::Attr&)> is_known) {
  std::optional<std::string> unknown_attr;
  if (!decl.hasAttrs() && !clang::isa<clang::FieldDecl>(decl)) {
    // Surprisingly, getAttrs() does not return an empty vec if there are no
    // attrs, it crashes.
    return unknown_attr;
  }

  llvm::DenseSet<llvm::StringRef> ignored_attr_names;
  {
    CRUBIT_ASSIGN_OR_RETURN(
        std::optional<AnnotateArgs> args,
        GetAnnotateAttrArgs(decl, "crubit_unsafe_ignore_attr"));
    if (args.has_value()) {
      clang::ASTContext& ast_context = decl.getASTContext();
      for (const clang::Expr* arg : *args) {
        CRUBIT_ASSIGN_OR_RETURN(llvm::StringRef name,
                                GetExprAsStringLiteral(*arg, ast_context));
        ignored_attr_names.insert(name);
      }
    }
  }

  if (!decl.hasAttrs()) {
    return unknown_attr;
  }

  for (clang::Attr* attr : decl.getAttrs()) {
    if (is_known(*attr)) {
      continue;
    }
    if (IsClangCoroAnnotation(*attr)) {
      continue;
    }
    // Regardless of the callback, always ignore annotate attributes.
    if (clang::isa<clang::AnnotateAttr>(attr) ||
        clang::isa<clang::AnnotateTypeAttr>(attr)) {
      continue;
    }
    // The available attribute is handled centrally by importer.cc,
    // by checking Decl::isUnavailable.
    if (clang::isa<clang::UnavailableAttr>(attr)) {
      continue;
    }
    // Ignore attributes we have been instructed to ignore.
    std::string name_buf;
    llvm::StringRef name;
    if (attr->getAttrName()) {
      name_buf = attr->getNormalizedFullName();
      name = name_buf;
    } else {
      name = attr->getSpelling();
    }
    if (ignored_attr_names.contains(name)) {
      continue;
    }

    if (unknown_attr.has_value()) {
      *unknown_attr += ", ";
    } else {
      unknown_attr.emplace("");
    }
    *unknown_attr += name;
  }
  return unknown_attr;
}

llvm::StringRef DebugAttrName(clang::attr::Kind attr_kind) {
  // TODO(jeanpierreda): Give some more human-readable name, e.g. using
  // ParsedAttrInfo::getAllBuiltin.  Unfortunately, we don't have a TypeLoc,
  // so we only have access to a Kind, which doesn't specify how it is spelled.
  //
  // For now, we use the symbol name, and prefix it with `clang::attr` to make
  // it obvious it's an internal symbol and not something the user typed.
  switch (attr_kind) {
    // (Yes, the X-macro is really the only way to do it. Party like it's 1969!)
#define ATTR(X)        \
  case clang::attr::X: \
    return "clang::attr::Kind::" #X;
#include "clang/Basic/AttrList.inc"
#undef ATTR
  }
}

std::optional<std::string> CollectUnknownTypeAttrs(
    const clang::Type& t,
    llvm::function_ref<bool(clang::attr::Kind)> is_known) {
  std::optional<std::string> unknown_attr;
  const clang::Type* type = &t;
  while (const auto* attributed_type = type->getAs<clang::AttributedType>()) {
    clang::attr::Kind attr_kind = attributed_type->getAttrKind();
    if (!is_known(attr_kind)) {
      if (unknown_attr.has_value()) {
        *unknown_attr += ", ";
      } else {
        unknown_attr.emplace("");
      }
      *unknown_attr += DebugAttrName(attr_kind);
    }
    type = attributed_type->getEquivalentType().getTypePtr();
  }
  return unknown_attr;
}

llvm::Expected<CallingConv> ConvertCcCallConvToSupportedCallingConv(
    clang::CallingConv cc_call_conv) {
  switch (cc_call_conv) {
    case clang::CC_C:  // __attribute__((cdecl))
      return CallingConv::C_DECL;
    case clang::CC_X86FastCall:  // __attribute__((fastcall))
      return CallingConv::FAST_CALL;
    case clang::CC_X86VectorCall:  // __attribute__((vectorcall))
      return CallingConv::VECTOR_CALL;
    case clang::CC_X86ThisCall:  // __attribute__((thiscall))
      return CallingConv::THIS_CALL;
    case clang::CC_X86StdCall:  // __attribute__((stdcall))
      return CallingConv::STD_CALL;
    case clang::CC_Win64:  // __attribute__((ms_abi))
      return CallingConv::MS_ABI;
    case clang::CC_AAPCS:      // __attribute__((pcs("aapcs")))
    case clang::CC_AAPCS_VFP:  // __attribute__((pcs("aapcs-vfp")))
      // TODO(lukasza): Should both map to "aapcs"?
      break;
    case clang::CC_X86_64SysV:  // __attribute__((sysv_abi))
      // TODO(lukasza): Maybe this is "sysv64"?
      break;
    case clang::CC_X86Pascal:          // __attribute__((pascal))
    case clang::CC_X86RegCall:         // __attribute__((regcall))
    case clang::CC_IntelOclBicc:       // __attribute__((intel_ocl_bicc))
    case clang::CC_DeviceKernel:       // __attribute__((device_kernel))
    case clang::CC_Swift:              // __attribute__((swiftcall))
    case clang::CC_SwiftAsync:         // __attribute__((swiftasynccall))
    case clang::CC_PreserveMost:       // __attribute__((preserve_most))
    case clang::CC_PreserveAll:        // __attribute__((preserve_all))
    case clang::CC_AArch64VectorCall:  // __attribute__((aarch64_vector_pcs))
      // TODO(hlopko): Uncomment once we integrate the upstream change that
      // introduced it:
      // case clang::CC_AArch64SVEPCS: __attribute__((aarch64_sve_pcs))

      // These don't seem to have any Rust equivalents.
      break;
    default:
      break;
  }
  return UnimplementedError(
      (llvm::Twine("Unsupported calling convention: ") +
       clang::FunctionType::getNameForCallConv(cc_call_conv))
          .str());
}

// Attempts to evaluate and return the value of `expr` as a string literal under
// `ast_context`. The returned `string_view` is owned by the `ast_context`.
llvm::Expected<llvm::StringRef> EvaluateAsStringLiteral(
    const clang::ASTContext& ast_context, const clang::Expr* expr) {
  clang::Expr::EvalResult eval_result;
  if (!expr->EvaluateAsConstantExpr(eval_result, ast_context) ||
      !eval_result.Val.isLValue()) {
    return InvalidArgumentError("expression is not a string literal");
  }

  const auto* eval_result_expr =
      eval_result.Val.getLValueBase().dyn_cast<const clang::Expr*>();
  if (!eval_result_expr) {
    return InvalidArgumentError("expression is not a string literal");
  }

  const auto* strlit = clang::dyn_cast<clang::StringLiteral>(eval_result_expr);
  if (!strlit) {
    return InvalidArgumentError("expression is not a string literal");
  }

  return strlit->getString();
}

llvm::Expected<ClangLifetimeAnnotations>
CollectClangLifetimeAnnotationsForMemberFunctionType(
    const clang::ASTContext& ast_context, const clang::Type& t) {
  ClangLifetimeAnnotations annotations;
  const clang::Type* type = &t;
  while (const auto* attributed_type = type->getAs<clang::AttributedType>()) {
    if (auto lifetimebound_attr =
            clang::dyn_cast_or_null<clang::LifetimeBoundAttr>(
                attributed_type->getAttr());
        lifetimebound_attr != nullptr) {
      annotations.lifetimebound = true;
    } else if (auto lifetime_capture_by_attr =
                   clang::dyn_cast_or_null<clang::LifetimeCaptureByAttr>(
                       attributed_type->getAttr());
               lifetime_capture_by_attr != nullptr) {
      for (auto& param : lifetime_capture_by_attr->params()) {
        annotations.lifetime_capture_by.push_back(param);
      }
    }
    type = attributed_type->getEquivalentType().getTypePtr();
    if (type == nullptr) break;
  }
  return annotations;
}

llvm::Expected<std::vector<llvm::StringRef>> CollectLifetimeInputs(
    const clang::ASTContext& ast_context, const clang::Decl* decl) {
  // TODO(b/454627672): How do we reconcile multiple param binding lists
  // (possible with forward declarations)?
  std::vector<llvm::StringRef> lifetimes;
  // In contrast with type annotations, here the syntax tree looks like
  // (decl [($a, $b), ($c, $d)])
  for (const auto* attr : decl->specific_attrs<clang::AnnotateAttr>()) {
    if (attr == nullptr || attr->getAnnotation() != "lifetime_params") {
      continue;
    }
    for (const auto* arg : attr->args()) {
      CRUBIT_ASSIGN_OR_RETURN(llvm::StringRef lifetime,
                              EvaluateAsStringLiteral(ast_context, arg));
      lifetimes.push_back(lifetime);
    }
  }
  return lifetimes;
}

llvm::Expected<std::vector<llvm::StringRef>> CollectExplicitLifetimes(
    const clang::ASTContext& ast_context, const clang::Type& t) {
  std::vector<llvm::StringRef> lifetimes;
  const clang::Type* type = &t;
  // We're looking at ((t ($a, $b)) ($c, $d)) and want to get a flattened list
  // of [a; b; c; d].
  while (const auto* attributed_type = type->getAs<clang::AttributedType>()) {
    if (attributed_type->getAttr() == nullptr) {
      type = attributed_type->getEquivalentType().getTypePtr();
      if (type == nullptr) break;
      continue;
    }
    auto annotate_type_attr =
        clang::dyn_cast<clang::AnnotateTypeAttr>(attributed_type->getAttr());
    if (annotate_type_attr == nullptr ||
        annotate_type_attr->getAnnotation() != "lifetime") {
      type = attributed_type->getEquivalentType().getTypePtr();
      if (type == nullptr) break;
      continue;
    }
    if (size_t n_args = annotate_type_attr->args_size(); n_args != 0) {
      lifetimes.resize(lifetimes.size() + n_args);
      size_t arg_index = 0;
      for (const clang::Expr* arg : annotate_type_attr->args()) {
        CRUBIT_ASSIGN_OR_RETURN(llvm::StringRef lifetime,
                                EvaluateAsStringLiteral(ast_context, arg));
        lifetimes[lifetimes.size() - arg_index - 1] = lifetime;
        ++arg_index;
      }
    }
    type = attributed_type->getEquivalentType().getTypePtr();
    if (type == nullptr) break;
  }
  std::reverse(lifetimes.begin(), lifetimes.end());
  return lifetimes;
}

bool ContainsExplicitLifetimes(clang::QualType type) {
  // `RecursiveASTVisitor` walks the type as written: it descends into
  // pointees, template arguments, function parameter and return types, and the
  // modified type of each `AttributedType`, but not into the underlying type of
  // a typedef or using-declaration. Desugar both so template arguments such as
  // `Wrapper<OptStatic>` or `absl::optional_ref<const StaticView>` preserve
  // their as-written lifetime annotations.
  struct LifetimeFinder : public clang::RecursiveASTVisitor<LifetimeFinder> {
    bool found = false;
    bool VisitAttributedType(clang::AttributedType* attributed_type) {
      const auto* annotate_type_attr =
          clang::dyn_cast_or_null<clang::AnnotateTypeAttr>(
              attributed_type->getAttr());
      if (annotate_type_attr != nullptr &&
          annotate_type_attr->getAnnotation() == "lifetime") {
        found = true;
        // Returning false stops the traversal.
        return false;
      }
      return true;
    }
    bool VisitTypedefType(clang::TypedefType* typedef_type) {
      return TraverseType(typedef_type->desugar());
    }
    bool VisitUsingType(clang::UsingType* using_type) {
      return TraverseType(using_type->desugar());
    }
  };
  LifetimeFinder finder;
  finder.TraverseType(type);
  return finder.found;
}

llvm::Expected<std::vector<llvm::StringRef>> CollectAllExplicitLifetimes(
    const clang::ASTContext& ast_context, clang::QualType type) {
  struct LifetimeCollector
      : public clang::RecursiveASTVisitor<LifetimeCollector> {
    const clang::ASTContext& ast_context;
    std::vector<llvm::StringRef> lifetimes;
    llvm::Error error = llvm::Error::success();

    explicit LifetimeCollector(const clang::ASTContext& ast_context)
        : ast_context(ast_context) {}

    // Traverse inner types before outer attributes so nested attributes on the
    // same level (e.g. `int* $a $b`) and inner levels (e.g. `W<int* $a> $b`)
    // are collected in left-to-right source order.
    bool shouldTraversePostOrder() const { return true; }

    bool VisitAttributedType(clang::AttributedType* attributed_type) {
      const auto* annotate_type_attr =
          clang::dyn_cast_or_null<clang::AnnotateTypeAttr>(
              attributed_type->getAttr());
      if (annotate_type_attr == nullptr ||
          annotate_type_attr->getAnnotation() != "lifetime") {
        return true;
      }
      for (const clang::Expr* arg : annotate_type_attr->args()) {
        llvm::Expected<llvm::StringRef> lifetime =
            EvaluateAsStringLiteral(ast_context, arg);
        if (!lifetime) {
          error = lifetime.takeError();
          return false;
        }
        if (std::find(lifetimes.begin(), lifetimes.end(), *lifetime) ==
            lifetimes.end()) {
          lifetimes.push_back(*lifetime);
        }
      }
      return true;
    }
  };
  LifetimeCollector collector(ast_context);
  collector.TraverseType(type);
  if (collector.error) {
    return std::move(collector.error);
  }
  return collector.lifetimes;
}

bool IsProto2Message(const clang::Decl& decl) {
  const auto* cxx_record_decl = clang::dyn_cast<clang::CXXRecordDecl>(&decl);
  if (cxx_record_decl == nullptr) {
    return false;
  }
  if (const auto* def = cxx_record_decl->getDefinition()) {
    cxx_record_decl = def;
  }
  if (!cxx_record_decl->isCompleteDefinition()) {
    return false;
  }
  auto has_qualified_name = [](const clang::CXXRecordDecl* record,
                               llvm::StringRef expected_name) {
    std::string name_owned = record->getQualifiedNameAsString();
    llvm::StringRef name = name_owned;
    // It's not clear that the default formatting rules will give us an absolute
    // qualified name, but popping off the first :: is benign.
    if (name.starts_with("::")) {
      name = name.drop_front(2);
    }
    return name == expected_name;
  };
  // `google::protobuf::Message` derives from `google::protobuf::MessageLite`, but it is the
  // abstract base class of all full-runtime messages, not a generated message.
  // (This mirrors `proto2::is_concrete_proto_message`.)
  if (has_qualified_name(cxx_record_decl, "google::protobuf::Message")) {
    return false;
  }
  // A forward-compatible way to check this is to see whether the record derives
  // from google::protobuf::MessageLite. (Note that because the record is a complete
  // definition, we have the full inheritance hierarchy available.)
  return !cxx_record_decl->forallBases(
      [&has_qualified_name](const clang::CXXRecordDecl* base) {
        return !has_qualified_name(base, "google::protobuf::MessageLite");
      });
}

const clang::TagDecl* StripCStyleNameIntroducingTypedef(
    const clang::TypedefNameDecl* alias_decl) {
  if (alias_decl == nullptr) {
    return nullptr;
  }

  // If the typedef is giving a name to an anonymous tag type, then we just
  // return that anonymous tag type directly.
  // Example: typedef struct { ... } Foo;
  if (clang::TagDecl* anon_tag = alias_decl->getAnonDeclWithTypedefName()) {
    return anon_tag;
  }

  clang::QualType aliased_type = alias_decl->getASTContext().getTypedefType(
      clang::ElaboratedTypeKeyword::None, /*Qualifier=*/std::nullopt,
      const_cast<clang::TypedefNameDecl*>(alias_decl));

  if (aliased_type.isNull()) {
    return nullptr;
  }

  const clang::TagDecl* tag_decl = aliased_type->getAsTagDecl();

  if (tag_decl == nullptr) {
    // Not aliasing a tag type, not interested.
    return nullptr;
  }

  // Not interested in `typedef Bar Foo;`, so filter out cases where the alias
  // name is different from the tag name.
  if (tag_decl->getName() != alias_decl->getName()) {
    return nullptr;
  }

  // Not interested in `typedef other_context::Foo Foo;`, so filter out cases
  // where the tag decl is not in the same redecl context as the alias decl.
  if (tag_decl->getDeclContext()->getRedeclContext() !=
      alias_decl->getDeclContext()->getRedeclContext()) {
    return nullptr;
  }

  // The aliased type is a tag decl that has the same name and is in the same
  // redecl context as the alias decl, so we know it's shaped like
  // `typedef struct Foo Foo;`.
  return tag_decl;
}

RecordingDiagnosticConsumer RecordDiagnosticsAndMarkFailedInstantiations(
    ImportContext& ictx, llvm::function_ref<void()> callback) {
  llvm::DenseSet<const clang::ClassTemplateSpecializationDecl*> failed_classes;
  llvm::DenseSet<clang::FunctionDecl*> failed_functions;
  RecordingDiagnosticConsumer diagnostic_recorder =
      RecordDiagnostics(ictx.sema_.getDiagnostics(), callback, [&] {
        for (const clang::Sema::CodeSynthesisContext& context :
             ictx.sema_.CodeSynthesisContexts) {
          if (context.Kind ==
              clang::Sema::CodeSynthesisContext::ConstraintsCheck) {
            // `Entity` is the constrained declaration. Only functions are at
            // fault: for a template or a concept, `Entity` isn't specific to
            // the template arguments that failed.
            if (auto* fn = clang::dyn_cast_or_null<clang::FunctionDecl>(
                    context.Entity)) {
              failed_functions.insert(fn);
            }
            continue;
          }
          if (context.Kind !=
              clang::Sema::CodeSynthesisContext::TemplateInstantiation) {
            continue;
          }
          if (const auto* spec = clang::dyn_cast_or_null<
                  clang::ClassTemplateSpecializationDecl>(context.Entity)) {
            failed_classes.insert(spec);
          } else if (auto* fn = clang::dyn_cast_or_null<clang::FunctionDecl>(
                         context.Entity)) {
            failed_functions.insert(fn);
          }
        }
      });
  // Only mutate the AST once Clang is done with it.
  if (!failed_classes.empty()) {
    std::string reason = diagnostic_recorder.ConcatenatedDiagnostics();
    for (const clang::ClassTemplateSpecializationDecl* spec : failed_classes) {
      ictx.MarkAsInvalidTemplateSpecialization(*spec, reason);
    }
  }
  for (clang::FunctionDecl* fn : failed_functions) {
    // Clang considers the function valid even though its instantiation (or
    // the check of its constraints) failed. It is not valid as far as Crubit is
    // concerned: calling it from a generated thunk would fail to compile.
    fn->setInvalidDecl();
  }
  return diagnostic_recorder;
}

bool ForceDefineImplicitFunction(ImportContext& ictx,
                                 clang::FunctionDecl* function_decl) {
  if (auto defaulted_kind =
#if LLVM_DEV_DATE_GE(20260818)
          // The new API has been introduced in
          // https://github.com/llvm/llvm-project/commit/ab547095ead5464dc024d66264d9b8a987f429f3
      function_decl->getDefaultedFunctionKind();
#else
          ictx.sema_.getDefaultedFunctionKind(function_decl);
#endif
      defaulted_kind.isSpecialMember()) {
    auto special_member_kind = defaulted_kind.asSpecialMember();
    if (!function_decl->isDeleted() &&
        (function_decl->isImplicit() || function_decl->isDefaulted()) &&
        !function_decl->doesThisDeclarationHaveABody()) {
      crubit::RecordingDiagnosticConsumer diagnostic_recorder =
          crubit::RecordDiagnosticsAndMarkFailedInstantiations(ictx, [&] {
            FakeTUScope fake_tu_scope(ictx);
            clang::Sema::SynthesizedFunctionScope synthesized_function_scope(
                ictx.sema_, function_decl);
            // This is slightly different from DefineDefaultedFunction in that
            // we only consider certain special member kinds and we clear
            // the WillHaveBody flag. (We also run it in our diagnostic
            // sandbox.)
            switch (special_member_kind) {
              case clang::CXXSpecialMemberKind::CopyAssignment:
                function_decl->setWillHaveBody(false);
                ictx.sema_.DefineImplicitCopyAssignment(
                    function_decl->getLocation(),
                    llvm::cast<clang::CXXMethodDecl>(function_decl));
                break;
              case clang::CXXSpecialMemberKind::MoveAssignment:
                function_decl->setWillHaveBody(false);
                ictx.sema_.DefineImplicitMoveAssignment(
                    function_decl->getLocation(),
                    llvm::cast<clang::CXXMethodDecl>(function_decl));
                break;
              case clang::CXXSpecialMemberKind::MoveConstructor:
                function_decl->setWillHaveBody(false);
                ictx.sema_.DefineImplicitMoveConstructor(
                    function_decl->getLocation(),
                    llvm::cast<clang::CXXConstructorDecl>(function_decl));
                break;
              case clang::CXXSpecialMemberKind::CopyConstructor:
                function_decl->setWillHaveBody(false);
                ictx.sema_.DefineImplicitCopyConstructor(
                    function_decl->getLocation(),
                    llvm::cast<clang::CXXConstructorDecl>(function_decl));
                break;
              default:
                break;
            }
            ictx.sema_.PerformPendingInstantiations(/*LocalOnly=*/false,
                                                    /*AtEndOfTU=*/false);
          });
      if (diagnostic_recorder.getNumErrors() != 0) {
        return false;
      }
    }
  }
  return true;
}

bool EnsureFunctionDefined(ImportContext& ictx, clang::FunctionDecl* fn) {
  if (fn->isDeleted() || fn->getBody() != nullptr) {
    return true;
  }
  if (fn->isImplicit() || fn->isDefaulted()) {
    return ForceDefineImplicitFunction(ictx, fn);
  }
  if (fn->isTemplateInstantiation()) {
    crubit::RecordingDiagnosticConsumer diagnostic_recorder =
        crubit::RecordDiagnosticsAndMarkFailedInstantiations(ictx, [&] {
          FakeTUScope fake_tu_scope(ictx);
          auto poi = fn->getPointOfInstantiation();
          if (poi.isInvalid()) poi = fn->getLocation();
          ictx.sema_.InstantiateFunctionDefinition(poi, fn);
          ictx.sema_.PerformPendingInstantiations(/*LocalOnly=*/false,
                                                  /*AtEndOfTU=*/false);
        });
    if (diagnostic_recorder.getNumErrors() != 0) {
      return false;
    }
  }
  return true;
}

bool AreFunctionConstraintsSatisfied(ImportContext& ictx,
                                     clang::FunctionDecl* function_decl) {
  if (!function_decl->getTrailingRequiresClause()) {
    return true;
  }
  // TODO(b/416658904): Ensure that 1) *all* errors are detected here, and 2)
  // errors are attributed to the correct `FunctionDecl`. Known remaining
  // problems include:
  // * The check can queue instantiations. Running them later can attribute
  //   instantiation errors to the wrong function. cl/1053588747 addresses this
  //   by calling `PerformPendingInstantiations` eagerly.
  // * Clang does not report an error if another function already needed the
  //   same broken template (b/601240287).
  //   `Importer::CheckSpecializationInstantiable` has a TODO for a similar
  //   problem.
  clang::ConstraintSatisfaction satisfaction;
  bool check_failed = false;
  crubit::RecordingDiagnosticConsumer diagnostic_recorder =
      crubit::RecordDiagnosticsAndMarkFailedInstantiations(ictx, [&] {
        FakeTUScope fake_tu_scope(ictx);
        check_failed =
            ictx.sema_.CheckFunctionConstraints(function_decl, satisfaction);
      });
  return !check_failed && diagnostic_recorder.getNumErrors() == 0 &&
         satisfaction.IsSatisfied;
}

std::string GetInvalidCallTarget(ImportContext& ictx,
                                 clang::FunctionDecl* function_decl) {
  // TODO(zarko): Should we ForceDefineImplicitFunction each function we
  // encounter?
  std::string invalid_decl_name;
  llvm::DenseSet<clang::FunctionDecl*> visited_decls;
  struct BodyVisitor : public clang::RecursiveASTVisitor<BodyVisitor> {
    std::string& invalid_decl_name;
    llvm::DenseSet<clang::FunctionDecl*>& visited_decls;
    ImportContext& ictx;
    clang::NamedDecl* blame_decl;
    BodyVisitor(std::string& invalid_decl_name,
                llvm::DenseSet<clang::FunctionDecl*>& visited_decls,
                ImportContext& ictx, clang::NamedDecl* blame_decl)
        : invalid_decl_name(invalid_decl_name),
          visited_decls(visited_decls),
          ictx(ictx),
          blame_decl(blame_decl) {}
    bool CheckAndRecurse(clang::FunctionDecl* fn, bool force = false) {
      if (force || fn->isTemplateInstantiation() || fn->isDefaulted() ||
          fn->isImplicit()) {
        if (fn->isInvalidDecl() || fn->isDeleted() ||
            !AreFunctionConstraintsSatisfied(ictx, fn)) {
          invalid_decl_name = fn->getQualifiedNameAsString();
          return false;
        }
        if (fn->getBody() == nullptr) {
          // This must come before the next check: defining `fn` can make it
          // invalid, even if Clang doesn't report an error.
          if (!EnsureFunctionDefined(ictx, fn)) {
            invalid_decl_name = fn->getQualifiedNameAsString();
            return false;
          }
        }
        if (fn->isInvalidDecl() || fn->isDeleted()) {
          invalid_decl_name = fn->getQualifiedNameAsString();
          return false;
        }
        if (fn->getBody() != nullptr) {
          if (!visited_decls.insert(fn).second) {
            return true;
          }
          BodyVisitor really_recurse(invalid_decl_name, visited_decls, ictx,
                                     blame_decl);
          really_recurse.TraverseStmt(fn->getBody());
          if (auto* ctor = clang::dyn_cast<clang::CXXConstructorDecl>(fn)) {
            for (clang::CXXCtorInitializer* init : ctor->inits()) {
              if (init->getInit()) {
                really_recurse.TraverseStmt(init->getInit());
              }
            }
          }
        }
      }
      return true;
    }
    bool VisitCXXConstructExpr(clang::CXXConstructExpr* expr) {
      if (auto* mfn = clang::dyn_cast<clang::CXXConstructorDecl>(
              expr->getConstructor())) {
        return CheckAndRecurse(mfn);
      }
      return true;
    }
    bool VisitMemberExpr(clang::MemberExpr* expr) {
      if (auto* mfn =
              clang::dyn_cast<clang::CXXMethodDecl>(expr->getMemberDecl())) {
        return CheckAndRecurse(mfn);
      }
      return true;
    }
    bool VisitStaticAssertDecl(clang::StaticAssertDecl* decl) {
      if (decl->isFailed()) {
        invalid_decl_name = blame_decl->getQualifiedNameAsString();
        return false;
      }
      return true;
    }
    bool VisitRecoveryExpr(clang::RecoveryExpr* expr) {
      // Clang appears to insert a RecoveryExpr in template bodies that fail
      // to instantiate properly.
      if (expr->containsErrors()) {
        invalid_decl_name = blame_decl->getQualifiedNameAsString();
        return false;
      }
      return true;
    }
    bool VisitDeclRefExpr(clang::DeclRefExpr* expr) {
      if (auto* fn = clang::dyn_cast<clang::FunctionDecl>(expr->getDecl())) {
        return CheckAndRecurse(fn);
      }
      return true;
    }
  };
  BodyVisitor visitor(invalid_decl_name, visited_decls, ictx, function_decl);
  visitor.CheckAndRecurse(function_decl, /*force=*/true);
  return invalid_decl_name;
}

llvm::DenseSet<llvm::StringRef> GetIgnoredAttrs(const clang::Decl* decl) {
  llvm::DenseSet<llvm::StringRef> ignored_attr_names;
  if (!decl) return ignored_attr_names;

  auto args = GetAnnotateAttrArgs(*decl, "crubit_unsafe_ignore_attr");
  if (!args) {
    llvm::consumeError(args.takeError());
  } else if (args->has_value()) {
    clang::ASTContext& ast_context = decl->getASTContext();
    for (const clang::Expr* arg : **args) {
      if (auto name = GetExprAsStringLiteral(*arg, ast_context)) {
        ignored_attr_names.insert(llvm::StringRef(name->data(), name->size()));
      } else {
        llvm::consumeError(name.takeError());
      }
    }
  }
  return ignored_attr_names;
}

std::vector<clang::CXXConstructorDecl*> GetAllConstructors(
    const clang::CXXRecordDecl& record) {
  std::vector<clang::CXXConstructorDecl*> result;
  llvm::DenseSet<const clang::Decl*> seen;
  for (clang::CXXConstructorDecl* ctor : record.ctors()) {
    if (seen.insert(ctor->getCanonicalDecl()).second) result.push_back(ctor);
  }
  clang::ASTContext& ast_context = record.getASTContext();
  clang::DeclarationName ctor_name =
      ast_context.DeclarationNames.getCXXConstructorName(
          ast_context.getCanonicalTagType(&record));
  for (clang::NamedDecl* decl : record.lookup(ctor_name)) {
    auto* ctor = clang::dyn_cast<clang::CXXConstructorDecl>(decl);
    if (ctor == nullptr) continue;  // E.g. a constructor template.
    // Lookup returns the most recent redeclaration (e.g. an out-of-line
    // definition); return the canonical one, like `ctors()` would, because
    // only the declaration in the class carries some of the properties (e.g.
    // trivial-for-call from `[[clang::trivial_abi]]`).
    ctor = ctor->getCanonicalDecl();
    if (seen.insert(ctor).second) result.push_back(ctor);
  }
  return result;
}

}  // namespace crubit
