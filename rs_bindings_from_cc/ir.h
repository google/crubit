// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

// This file defines an intermediate representation (IR) used between Clang AST
// and code generators that generate Rust bindings and C++ bindings
// implementation.
//
// All types in this file own their data. This IR is expected to outlive the
// Clang's AST context, therefore it cannot reference data owned by it.
#ifndef CRUBIT_RS_BINDINGS_FROM_CC_IR_H_
#define CRUBIT_RS_BINDINGS_FROM_CC_IR_H_

#include <stdint.h>

#include <cstddef>
#include <iomanip>
#include <memory>
#include <optional>
#include <ostream>
#include <string>
#include <string_view>
#include <utility>
#include <vector>

#include "common/check.h"
#include "common/status.h"
#include "common/strong_int.h"
#include "rs_bindings_from_cc/bazel_types.h"
#include "rs_bindings_from_cc/ir_generated.h"  // IWYU pragma: export
#include "clang/AST/DeclBase.h"
#include "clang/AST/RawCommentList.h"
#include "llvm/ADT/APFloat.h"
#include "llvm/ADT/APSInt.h"
#include "llvm/ADT/ArrayRef.h"
#include "llvm/ADT/DenseMapInfo.h"
#include "llvm/ADT/Hashing.h"
#include "llvm/ADT/SmallString.h"
#include "llvm/Support/Error.h"
#include "llvm/Support/FormatVariadic.h"
#include "llvm/Support/raw_ostream.h"

namespace crubit {

namespace internal {
inline constexpr int kJsonIndent = 2;
}  // namespace internal

// Name of the top-level namespace in which `IrFromCc` generates code that
// triggers `cc_template!` class template instantiations.
inline constexpr llvm::StringRef kInstantiationsNamespaceName =
    "__cc_template_instantiations";

inline std::string DebugStringFromDecl(const clang::Decl& decl) {
  auto canonical_decl_id = reinterpret_cast<uintptr_t>(decl.getCanonicalDecl());
  auto decl_id = reinterpret_cast<uintptr_t>(&decl);
  std::string decl_name;
  auto ostream = llvm::raw_string_ostream(decl_name);
  decl.print(ostream);
  ostream.flush();
  return llvm::formatv("Canonical DeclID: {0}; DeclID: {1}; decl: {2}",
                       canonical_decl_id, decl_id, decl_name)
      .str();
}

using ffi::AccessSpecifier;
using ffi::ArrayValue;
using ffi::BaseClass;
using ffi::Blocker;
using ffi::BridgeType;
using ffi::CallingConv;
using ffi::CcType;
using ffi::Comment;
using ffi::Constant;
using ffi::DeclLocation;
using ffi::Enum;
using ffi::Enumerator;
using ffi::ExistingRustType;
using ffi::Field;
using ffi::FloatConstant;
using ffi::FormattedError;
using ffi::Func;
using ffi::FuncParam;
using ffi::GenerateBindingsRequest;
using ffi::GenerateBindingsResponse;
using ffi::GlobalVar;
using ffi::HeaderName;
using ffi::Identifier;
using ffi::IncompleteRecord;
using ffi::InstanceMethodMetadata;
using ffi::IntegerConstant;
using ffi::IR;
using ffi::Item;
using ffi::ItemId;
using ffi::LifetimeId;
using ffi::LifetimeName;
using ffi::MemberFuncSemantic;
using ffi::Namespace;
using ffi::Operator;
using ffi::OwnedPtrConfig;
using ffi::PointerTypeKind;
using ffi::Primitive;
using ffi::Record;
using ffi::RecordType;
using ffi::SafetyAnnotation;
using ffi::SizeAlign;
using ffi::SourceLocation;
using ffi::SpecialMemberFunc;
using ffi::StatusOrOptionalString;
using ffi::TemplateArg;
using ffi::TemplateSpecialization;
using ffi::TraitDerives;
using ffi::TraitImplPolarity;
using ffi::TypeAlias;
using ffi::UnqualifiedIdentifier;
using ffi::UnsupportedItem;
using ffi::UseMod;

llvm::StringRef PrimitiveSpelling(Primitive primitive);
CcType CcTypeDecl(ItemId id);
CcType CcTypeError(FormattedError error,
                   std::optional<Blocker> blocked_by = std::nullopt);
CcType PointerTo(CcType pointee_type, std::optional<LifetimeId> lifetime,
                 bool nullable);
CcType OwnedPointerTo(CcType pointee_type, std::optional<LifetimeId> lifetime);
CcType LValueReferenceTo(CcType pointee_type,
                         std::optional<LifetimeId> lifetime);
CcType RValueReferenceTo(CcType pointee_type,
                         std::optional<LifetimeId> lifetime);

// Returns true if the members of `bridge_type` never get bindings, because the
// record is always mapped onto a handwritten Rust type or bridge without
// generating a Rust record or member bindings.
bool HasMembersWithoutBindings(const BridgeType& bridge_type);

// Returns true if the members of `template_specialization` never get bindings,
// because the specialization is always bound as a handwritten Rust type (e.g.
// `std::unique_ptr<T>` as `cc_std::std::unique_ptr<T>`).
bool HasMembersWithoutBindings(
    const TemplateSpecialization& template_specialization);

// Returns true if the members of `record` never get bindings.
bool HasMembersWithoutBindings(const Record& record);

// Returns true if `item` represents a record whose members never get bindings
// (e.g. `ExistingRustType` or a `Record` with `HasMembersWithoutBindings`).
bool HasMembersWithoutBindings(const Item& item);

llvm::Expected<IntegerConstant> IntegerConstantFromAPValue(
    const llvm::APSInt& value);

llvm::Expected<FloatConstant> FloatConstantFromAPValue(
    const llvm::APFloat& value);

struct TranslatedUnqualifiedIdentifier {
  UnqualifiedIdentifier cc_identifier;
  std::optional<UnqualifiedIdentifier> crubit_rust_name;

  UnqualifiedIdentifier& rs_identifier();
};

struct TranslatedIdentifier {
  Identifier cc_identifier;
  std::optional<Identifier> crubit_rust_name;
  Identifier& rs_identifier();
};

// A complete intermediate representation of bindings for publicly accessible
// declarations of a single C++ library.
template <typename T>
const T* _Nullable get_item_if(const Item& item) {
  if constexpr (std::is_same_v<T, Record>) {
    return item.has_record() ? &item.record() : nullptr;
  } else if constexpr (std::is_same_v<T, Func>) {
    return item.has_func() ? &item.func() : nullptr;
  } else if constexpr (std::is_same_v<T, Enum>) {
    return item.has_enum_decl() ? &item.enum_decl() : nullptr;
  } else if constexpr (std::is_same_v<T, UnsupportedItem>) {
    return item.has_unsupported_item() ? &item.unsupported_item() : nullptr;
  } else if constexpr (std::is_same_v<T, IncompleteRecord>) {
    return item.has_incomplete_record() ? &item.incomplete_record() : nullptr;
  } else if constexpr (std::is_same_v<T, Namespace>) {
    return item.has_namespace_decl() ? &item.namespace_decl() : nullptr;
  } else if constexpr (std::is_same_v<T, TypeAlias>) {
    return item.has_type_alias() ? &item.type_alias() : nullptr;
  } else if constexpr (std::is_same_v<T, Constant>) {
    return item.has_constant() ? &item.constant() : nullptr;
  } else if constexpr (std::is_same_v<T, GlobalVar>) {
    return item.has_global_var() ? &item.global_var() : nullptr;
  } else if constexpr (std::is_same_v<T, Comment>) {
    return item.has_comment() ? &item.comment() : nullptr;
  } else if constexpr (std::is_same_v<T, ExistingRustType>) {
    return item.has_existing_rust_type() ? &item.existing_rust_type() : nullptr;
  } else if constexpr (std::is_same_v<T, UseMod>) {
    return item.has_use_mod() ? &item.use_mod() : nullptr;
  }
}

template <typename T>
T* _Nullable get_item_if(Item& item) {
  if constexpr (std::is_same_v<T, Record>) {
    return item.has_record() ? item.mutable_record() : nullptr;
  } else if constexpr (std::is_same_v<T, Func>) {
    return item.has_func() ? item.mutable_func() : nullptr;
  } else if constexpr (std::is_same_v<T, Enum>) {
    return item.has_enum_decl() ? item.mutable_enum_decl() : nullptr;
  } else if constexpr (std::is_same_v<T, UnsupportedItem>) {
    return item.has_unsupported_item() ? item.mutable_unsupported_item()
                                       : nullptr;
  } else if constexpr (std::is_same_v<T, IncompleteRecord>) {
    return item.has_incomplete_record() ? item.mutable_incomplete_record()
                                        : nullptr;
  } else if constexpr (std::is_same_v<T, Namespace>) {
    return item.has_namespace_decl() ? item.mutable_namespace_decl() : nullptr;
  } else if constexpr (std::is_same_v<T, TypeAlias>) {
    return item.has_type_alias() ? item.mutable_type_alias() : nullptr;
  } else if constexpr (std::is_same_v<T, Constant>) {
    return item.has_constant() ? item.mutable_constant() : nullptr;
  } else if constexpr (std::is_same_v<T, GlobalVar>) {
    return item.has_global_var() ? item.mutable_global_var() : nullptr;
  } else if constexpr (std::is_same_v<T, Comment>) {
    return item.has_comment() ? item.mutable_comment() : nullptr;
  } else if constexpr (std::is_same_v<T, ExistingRustType>) {
    return item.has_existing_rust_type() ? item.mutable_existing_rust_type()
                                         : nullptr;
  } else if constexpr (std::is_same_v<T, UseMod>) {
    return item.has_use_mod() ? item.mutable_use_mod() : nullptr;
  }
}

template <typename T>
std::vector<const T* _Nonnull> get_items_if(const IR& ir) {
  std::vector<const T* _Nonnull> filtered_items;
  auto process_item = [&](auto& self, const Item& item) -> void {
    if (const T* val = get_item_if<T>(item)) {
      filtered_items.push_back(val);
    }
    if (item.has_record()) {
      for (const auto& child : item.record().children()) {
        self(self, child);
      }
    } else if (item.has_namespace_decl()) {
      for (const auto& child : item.namespace_decl().children()) {
        self(self, child);
      }
    }
  };

  for (const auto& [target, item_list] : ir.top_level_items()) {
    for (const auto& item : item_list) {
      process_item(process_item, item);
    }
  }
  return filtered_items;
}

template <typename T>
std::vector<T* _Nonnull> get_items_if(IR& ir) {
  std::vector<T* _Nonnull> filtered_items;
  auto process_item = [&](auto& self, Item& item) -> void {
    if (T* val = get_item_if<T>(item)) {
      filtered_items.push_back(val);
    }
    if (item.has_record()) {
      for (auto& child : *item.mutable_record()->mutable_children()) {
        self(self, child);
      }
    } else if (item.has_namespace_decl()) {
      for (auto& child : *item.mutable_namespace_decl()->mutable_children()) {
        self(self, child);
      }
    }
  };

  for (auto& [target, item_list] : *ir.mutable_top_level_items()) {
    for (auto& item : item_list) {
      process_item(process_item, item);
    }
  }
  return filtered_items;
}

}  // namespace crubit

namespace llvm {

}  // namespace llvm
#endif  // CRUBIT_RS_BINDINGS_FROM_CC_IR_H_
