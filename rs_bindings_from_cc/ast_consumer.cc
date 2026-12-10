// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#include "rs_bindings_from_cc/ast_consumer.h"

#include "common/check.h"
#include "rs_bindings_from_cc/bazel_types.h"
#include "rs_bindings_from_cc/importer.h"
#include "clang/AST/ASTContext.h"
#include "clang/AST/Decl.h"
#include "clang/AST/DeclBase.h"
#include "clang/AST/DeclCXX.h"
#include "clang/AST/DeclTemplate.h"
#include "clang/Basic/Diagnostic.h"
#include "clang/Basic/IdentifierTable.h"
#include "clang/Basic/SourceLocation.h"
#include "clang/Basic/SourceManager.h"
#include "clang/Basic/Specifiers.h"
#include "clang/Frontend/CompilerInstance.h"
#include "clang/Lex/MacroInfo.h"
#include "clang/Lex/Preprocessor.h"
#include "llvm/Support/Casting.h"

namespace crubit {

namespace {

// Returns whether the importer may import `decl` as part of the current target,
// which is also the case for declarations without a valid location.
bool MayBelongToCurrentTarget(const Invocation& invocation,
                              const clang::Decl& decl) {
  return decl.getLocation().isInvalid() ||
         GetOwningTarget(invocation, decl) == invocation.target_;
}

bool IsMemberOfClassTemplate(const clang::CXXMethodDecl& method) {
  for (const clang::DeclContext* dc = method.getDeclContext();
       dc != nullptr && dc->isRecord(); dc = dc->getParent()) {
    if (const auto* rd = clang::dyn_cast<clang::CXXRecordDecl>(dc)) {
      if (clang::isa<clang::ClassTemplatePartialSpecializationDecl>(rd) ||
          rd->getDescribedClassTemplate() != nullptr) {
        return true;
      }
    }
  }
  return false;
}

// Rejects non-inline function and variable definitions with external linkage
// inside an extracted `global_cpp!` header, which is included in multiple
// translation units and causes duplicate symbol errors under static linking.
void ValidateGlobalCppDeclContext(const clang::DeclContext& dc,
                                  const clang::SourceManager& sm,
                                  clang::DiagnosticsEngine& diags,
                                  const Invocation& invocation,
                                  clang::FileID extracted_file_id) {
  for (const clang::Decl* decl : dc.decls()) {
    if (decl->isImplicit() || decl->isInvalidDecl()) {
      continue;
    }
    if (const auto* ns = clang::dyn_cast<clang::NamespaceDecl>(decl)) {
      if (!ns->isAnonymousNamespace()) {
        ValidateGlobalCppDeclContext(*ns, sm, diags, invocation,
                                     extracted_file_id);
      }
      continue;
    }
    if (const auto* linkage = clang::dyn_cast<clang::LinkageSpecDecl>(decl)) {
      ValidateGlobalCppDeclContext(*linkage, sm, diags, invocation,
                                   extracted_file_id);
      continue;
    }

    const clang::SourceLocation loc = decl->getLocation();
    if (loc.isInvalid() ||
        sm.getFileID(sm.getExpansionLoc(loc)) != extracted_file_id ||
        !MayBelongToCurrentTarget(invocation, *decl)) {
      continue;
    }

    const auto* nd = clang::dyn_cast<clang::NamedDecl>(decl);
    if (nd == nullptr || !nd->hasExternalFormalLinkage() ||
        nd->isInAnonymousNamespace()) {
      continue;
    }

    if (const auto* fd = clang::dyn_cast<clang::FunctionDecl>(nd)) {
      if (!fd->isThisDeclarationADefinition() || fd->isDeleted() ||
          fd->isInlined() ||
          fd->getTemplatedKind() == clang::FunctionDecl::TK_FunctionTemplate ||
          fd->isTemplateInstantiation()) {
        continue;
      }
      if (const auto* md = clang::dyn_cast<clang::CXXMethodDecl>(fd);
          md != nullptr && IsMemberOfClassTemplate(*md)) {
        continue;
      }
      unsigned diag_id = diags.getCustomDiagID(
          clang::DiagnosticsEngine::Error,
          "non-inline function definition %0 in `global_cpp!` can cause "
          "duplicate symbol errors; mark it `inline` (or `static`)");
      diags.Report(loc, diag_id) << fd;
    } else if (const auto* vd = clang::dyn_cast<clang::VarDecl>(nd)) {
      if (!vd->isThisDeclarationADefinition() || vd->isInline() ||
          vd->getDescribedVarTemplate() != nullptr ||
          clang::isa<clang::VarTemplatePartialSpecializationDecl>(vd) ||
          clang::isTemplateInstantiation(vd->getTemplateSpecializationKind()) ||
          (vd->getDeclContext()->isDependentContext() &&
           vd->isStaticDataMember()) ||
          vd->hasLocalStorage() || vd->isStaticLocal()) {
        continue;
      }
      unsigned diag_id = diags.getCustomDiagID(
          clang::DiagnosticsEngine::Error,
          "non-inline variable definition %0 in `global_cpp!` can cause "
          "duplicate symbol errors; mark it `inline` (or `const`/`static`)");
      diags.Report(loc, diag_id) << vd;
    }
  }
}

void ValidateGlobalCppDefinitions(const clang::Preprocessor& pp,
                                  clang::ASTContext& ast_context,
                                  const Invocation& invocation) {
  const clang::IdentifierTable& id_table = pp.getIdentifierTable();
  const auto it = id_table.find("CRUBIT_EXTRACTED_GLOBAL_CPP_H_");
  if (it == id_table.end()) {
    return;
  }
  const clang::IdentifierInfo* guard_ii = it->second;
  if (guard_ii == nullptr || !guard_ii->hasMacroDefinition()) {
    return;
  }
  const clang::MacroInfo* macro_info = pp.getMacroInfo(guard_ii);
  if (macro_info == nullptr) {
    return;
  }
  const clang::SourceManager& sm = ast_context.getSourceManager();
  const clang::FileID extracted_file_id =
      sm.getFileID(macro_info->getDefinitionLoc());
  if (extracted_file_id.isInvalid()) {
    return;
  }
  ValidateGlobalCppDeclContext(*ast_context.getTranslationUnitDecl(), sm,
                               ast_context.getDiagnostics(), invocation,
                               extracted_file_id);
}

}  // namespace

bool AstConsumer::shouldSkipFunctionBody(clang::Decl* decl) {
  if (decl == nullptr) {
    return false;
  }
  // Keep templated function bodies (function templates, member functions of
  // class templates, friend functions defined in class templates) so Clang and
  // `GetInvalidCallTarget` / `EnsureFunctionDefined` can instantiate and
  // validate template bodies when needed (and `std::make_unique` lifetimebound
  // inference still sees its body).
  if (decl->isTemplated()) {
    return false;
  }
  const clang::FunctionDecl* fn = decl->getAsFunction();
  if (fn == nullptr || fn->isTemplated() || fn->isDependentContext()) {
    return false;
  }
  if (const clang::DeclContext* lexical_dc = fn->getLexicalDeclContext();
      lexical_dc != nullptr && lexical_dc->isDependentContext()) {
    return false;
  }
  // Keep the bodies of functions that the importer may import as part of the
  // current target, so that `GetMemberFuncSemantic`, `GetFunctionSourceText`
  // (`--carcinize`), and current-target diagnostics still see them. These
  // include the members of full class template specializations wherever they
  // are written (see `GetOwningTarget`). The importer usually imports the
  // canonical declaration, which can be in another header than the definition.
  //
  // This misses functions that are first declared as friends in another target
  // and redeclared at namespace scope in the current target: the importer can
  // import them from that redeclaration (see
  // `Importer::CanonicalizeDeclInRedeclChain`), which can come after the
  // definition, so it isn't known here. Such a function is still bound, but
  // without what its body provides, such as getter and setter detection.
  const clang::FunctionDecl* canonical = fn->getCanonicalDecl();
  return !MayBelongToCurrentTarget(invocation_, *fn) &&
         (canonical == fn ||
          !MayBelongToCurrentTarget(invocation_, *canonical));
}

void AstConsumer::HandleTranslationUnit(clang::ASTContext& ast_context) {
  if (ast_context.getDiagnostics().hasErrorOccurred()) {
    // We do not need to process partially incorrect headers, we assume all
    // input is valid C++. If there is an error Clang already printed it to
    // stderr; the user will be informed about the cause of the failure.
    // There is nothing more for us to do here.
    return;
  }
  CRUBIT_CHECK(instance_.hasSema());
  CRUBIT_CHECK(parser_ != nullptr);
  ValidateGlobalCppDefinitions(instance_.getPreprocessor(), ast_context,
                               invocation_);
  if (ast_context.getDiagnostics().hasErrorOccurred()) {
    return;
  }
  Importer importer(invocation_, ast_context, instance_.getSema(), *parser_);
  importer.Import(ast_context.getTranslationUnitDecl());
}

}  // namespace crubit
