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
#include "clang/Frontend/CompilerInstance.h"

namespace crubit {

namespace {

// Returns whether the importer may import `decl` as part of the current target,
// which is also the case for declarations without a valid location.
bool MayBelongToCurrentTarget(const Invocation& invocation,
                              const clang::Decl& decl) {
  return decl.getLocation().isInvalid() ||
         GetOwningTarget(invocation, decl) == invocation.target_;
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
  Importer importer(invocation_, ast_context, instance_.getSema(), *parser_);
  importer.Import(ast_context.getTranslationUnitDecl());
}

}  // namespace crubit
