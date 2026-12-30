// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#include "rs_bindings_from_cc/ast_util.h"

#include <memory>
#include <optional>
#include <string>

#include "gmock/gmock.h"
#include "gtest/gtest.h"
#include "common/status.h"
#include "common/status_test_matchers.h"
#include "clang/AST/ASTContext.h"
#include "clang/AST/Decl.h"
#include "clang/AST/DeclTemplate.h"
#include "clang/AST/Type.h"
#include "clang/Frontend/ASTUnit.h"
#include "clang/Tooling/Tooling.h"
#include "llvm/Support/Casting.h"
#include "llvm/Support/Error.h"

namespace {

using ::crubit::StatusIs;

constexpr char kStdTemplates[] = R"(
  namespace std {
  inline namespace __u {
  template <typename T> struct char_traits {};
  template <typename T> struct allocator {};
  template <typename T, typename Traits = char_traits<T>>
  struct basic_string_view {};
  }  // namespace __u
  }  // namespace std
  template <typename T> struct char_traits {};
)";

// Returns the class template specialization that is the type of the global
// variable `x` in `ast_unit`, or null if there is none.
const clang::ClassTemplateSpecializationDecl* GetTypeOfX(
    clang::ASTUnit& ast_unit) {
  clang::ASTContext& ctx = ast_unit.getASTContext();
  for (const clang::Decl* decl : ctx.getTranslationUnitDecl()->decls()) {
    const auto* var = llvm::dyn_cast<clang::VarDecl>(decl);
    if (var == nullptr || var->getName() != "x") continue;
    return llvm::dyn_cast_or_null<clang::ClassTemplateSpecializationDecl>(
        var->getType()->getAsCXXRecordDecl());
  }
  return nullptr;
}

// Parses `kStdTemplates` followed by `code`.
std::unique_ptr<clang::ASTUnit> Parse(const std::string& code) {
  return clang::tooling::buildASTFromCodeWithArgs(kStdTemplates + code,
                                                  {"-std=c++17"});
}

TEST(ParameterizedByTAndStdTraitTTest, StdStringView) {
  std::unique_ptr<clang::ASTUnit> ast_unit =
      Parse("std::basic_string_view<char, std::char_traits<char>> x;");
  ASSERT_NE(ast_unit, nullptr);
  const clang::ClassTemplateSpecializationDecl* spec = GetTypeOfX(*ast_unit);
  ASSERT_NE(spec, nullptr);

  llvm::Expected<clang::QualType> t = crubit::ParameterizedByTAndStdTraitT(
      ast_unit->getASTContext(), spec, "char_traits");
  ASSERT_TRUE((bool)t) << llvm::toString(t.takeError());
  EXPECT_TRUE(ast_unit->getASTContext().hasSameType(
      *t, ast_unit->getASTContext().CharTy));
}

TEST(ParameterizedByTAndStdTraitTTest, WrongTraitName) {
  std::unique_ptr<clang::ASTUnit> ast_unit =
      Parse("std::basic_string_view<char, std::allocator<char>> x;");
  ASSERT_NE(ast_unit, nullptr);
  const clang::ClassTemplateSpecializationDecl* spec = GetTypeOfX(*ast_unit);
  ASSERT_NE(spec, nullptr);

  EXPECT_THAT(crubit::ParameterizedByTAndStdTraitT(ast_unit->getASTContext(),
                                                   spec, "char_traits"),
              StatusIs(crubit::StatusCode::kInvalidArgument));
}

TEST(ParameterizedByTAndStdTraitTTest, TraitNotInStd) {
  std::unique_ptr<clang::ASTUnit> ast_unit =
      Parse("std::basic_string_view<char, ::char_traits<char>> x;");
  ASSERT_NE(ast_unit, nullptr);
  const clang::ClassTemplateSpecializationDecl* spec = GetTypeOfX(*ast_unit);
  ASSERT_NE(spec, nullptr);

  EXPECT_THAT(crubit::ParameterizedByTAndStdTraitT(ast_unit->getASTContext(),
                                                   spec, "char_traits"),
              StatusIs(crubit::StatusCode::kInvalidArgument));
}

TEST(ParameterizedByTAndStdTraitTTest, MismatchedTraitArgument) {
  std::unique_ptr<clang::ASTUnit> ast_unit =
      Parse("std::basic_string_view<char, std::char_traits<wchar_t>> x;");
  ASSERT_NE(ast_unit, nullptr);
  const clang::ClassTemplateSpecializationDecl* spec = GetTypeOfX(*ast_unit);
  ASSERT_NE(spec, nullptr);

  EXPECT_THAT(crubit::ParameterizedByTAndStdTraitT(ast_unit->getASTContext(),
                                                   spec, "char_traits"),
              StatusIs(crubit::StatusCode::kInvalidArgument));
}

clang::QualType GetQualTypeOfX(clang::ASTUnit& ast_unit) {
  clang::ASTContext& ctx = ast_unit.getASTContext();
  for (const clang::Decl* decl : ctx.getTranslationUnitDecl()->decls()) {
    const auto* var = llvm::dyn_cast<clang::VarDecl>(decl);
    if (var != nullptr && var->getName() == "x") {
      return var->getType();
    }
  }
  return clang::QualType();
}

constexpr char kAbslOptionalRefDecl[] = R"(
  namespace absl {
  inline namespace lts_20250127 {
  template <typename T>
  class optional_ref {
    T* ptr_;
  };
  }  // namespace lts_20250127
  }  // namespace absl
  namespace other {
  template <typename T>
  class optional_ref {};
  }  // namespace other
)";

TEST(AbslOptionalRefAstUtilTest, GetAbslOptionalRefElementType) {
  std::unique_ptr<clang::ASTUnit> ast_unit =
      Parse(std::string(kAbslOptionalRefDecl) + R"(
        using Alias = absl::optional_ref<const int>;
        Alias x;
      )");
  ASSERT_NE(ast_unit, nullptr);
  clang::QualType x_type = GetQualTypeOfX(*ast_unit);
  ASSERT_FALSE(x_type.isNull());

  std::optional<clang::QualType> elem =
      crubit::GetAbslOptionalRefElementType(x_type);
  ASSERT_TRUE(elem.has_value());
  EXPECT_TRUE(ast_unit->getASTContext().hasSameType(
      *elem, ast_unit->getASTContext().IntTy.withConst()));
}

TEST(AbslOptionalRefAstUtilTest, GetAbslOptionalRefElementTypeWrongNamespace) {
  std::unique_ptr<clang::ASTUnit> ast_unit =
      Parse(std::string(kAbslOptionalRefDecl) + "other::optional_ref<int> x;");
  ASSERT_NE(ast_unit, nullptr);
  EXPECT_EQ(crubit::GetAbslOptionalRefElementType(GetQualTypeOfX(*ast_unit)),
            std::nullopt);
}

TEST(AbslOptionalRefAstUtilTest, ContainsAbslOptionalRefDirectAndNested) {
  // Direct, array, struct field, base class, template arg, and parameter pack.
  for (const char* decl : {
           "absl::optional_ref<const int> x;",
           "absl::optional_ref<const int> x[2];",
           "struct State { absl::optional_ref<const int> ref; }; State x;",
           "struct Base { absl::optional_ref<const int> ref; }; "
           "struct Derived : Base {}; Derived x;",
           "template <typename T> struct Box {}; "
           "Box<absl::optional_ref<const int>> x;",
           "template <typename... Ts> struct Tuple {}; "
           "Tuple<int, absl::optional_ref<const int>> x;",
       }) {
    std::unique_ptr<clang::ASTUnit> ast_unit =
        Parse(std::string(kAbslOptionalRefDecl) + decl);
    ASSERT_NE(ast_unit, nullptr) << decl;
    EXPECT_TRUE(crubit::ContainsAbslOptionalRef(ast_unit->getASTContext(),
                                                GetQualTypeOfX(*ast_unit)))
        << decl;
  }
}

TEST(AbslOptionalRefAstUtilTest, ContainsAbslOptionalRefNegativeAndCyclic) {
  for (const char* decl : {
           "int x;",
           "struct Node { Node* next; int val; }; Node x;",
           "template <typename D> struct Base {}; "
           "struct Derived : Base<Derived> {}; Derived x;",
           "template <typename T> struct Ptr { T* p; }; "
           "struct Node { Ptr<Node> next; }; Node x;",
           "other::optional_ref<const int> x;",
           "template <typename T> struct Box { T* ptr; }; Box<int> x;",
       }) {
    std::unique_ptr<clang::ASTUnit> ast_unit =
        Parse(std::string(kAbslOptionalRefDecl) + decl);
    ASSERT_NE(ast_unit, nullptr) << decl;
    EXPECT_FALSE(crubit::ContainsAbslOptionalRef(ast_unit->getASTContext(),
                                                 GetQualTypeOfX(*ast_unit)))
        << decl;
  }
}

}  // namespace
