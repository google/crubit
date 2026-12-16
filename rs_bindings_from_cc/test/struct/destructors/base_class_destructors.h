// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#ifndef CRUBIT_RS_BINDINGS_FROM_CC_TEST_STRUCT_DESTRUCTORS_BASE_CLASS_DESTRUCTORS_H_
#define CRUBIT_RS_BINDINGS_FROM_CC_TEST_STRUCT_DESTRUCTORS_BASE_CLASS_DESTRUCTORS_H_

#include <memory>
#include <utility>

#include "absl/base/nullability.h"
#include "support/annotations.h"

// Rule-of-Zero base class: implicit non-trivial destructor via
// `std::shared_ptr<int>`.
class RuleOfZeroBase {
 public:
  RuleOfZeroBase() = default;
  explicit RuleOfZeroBase(absl_nonnull std::shared_ptr<int> base_token)
      : base_token_(std::move(base_token)) {}

 private:
  std::shared_ptr<int> base_token_;
};

// Private Rule-of-Zero base + 1 public layout-compatible non-trivial field
// (Unpin / `Drop`).
struct CRUBIT_UNSAFE_BITWISE_RELOCATABLE [[clang::trivial_abi]]
PrivateBaseDerived final : private RuleOfZeroBase {
  PrivateBaseDerived(absl_nonnull std::shared_ptr<int> base_token,
                     absl_nonnull std::shared_ptr<int> own_token)
      : RuleOfZeroBase(std::move(base_token)),
        own_token(std::move(own_token)) {}

  absl_nonnull std::shared_ptr<int> own_token;
};

// Private Rule-of-Zero base + 1 public layout-compatible non-trivial field
// (!Unpin / `PinnedDrop`).
struct CRUBIT_NEVER_BITWISE_RELOCATABLE PrivateBaseDerivedPinned
    : private RuleOfZeroBase {
  PrivateBaseDerivedPinned(absl_nonnull std::shared_ptr<int> base_token,
                           absl_nonnull std::shared_ptr<int> own_token)
      : RuleOfZeroBase(std::move(base_token)),
        own_token(std::move(own_token)) {}

  absl_nonnull std::shared_ptr<int> own_token;
};

// Protected Rule-of-Zero base + 1 public layout-compatible non-trivial field.
struct CRUBIT_UNSAFE_BITWISE_RELOCATABLE [[clang::trivial_abi]]
ProtectedBaseDerived final : protected RuleOfZeroBase {
  ProtectedBaseDerived(absl_nonnull std::shared_ptr<int> base_token,
                       absl_nonnull std::shared_ptr<int> own_token)
      : RuleOfZeroBase(std::move(base_token)),
        own_token(std::move(own_token)) {}

  absl_nonnull std::shared_ptr<int> own_token;
};

// Public Rule-of-Zero base + 1 public layout-compatible non-trivial field.
struct CRUBIT_UNSAFE_BITWISE_RELOCATABLE [[clang::trivial_abi]]
PublicBaseDerived final : public RuleOfZeroBase {
  PublicBaseDerived(absl_nonnull std::shared_ptr<int> base_token,
                    absl_nonnull std::shared_ptr<int> own_token)
      : RuleOfZeroBase(std::move(base_token)),
        own_token(std::move(own_token)) {}

  absl_nonnull std::shared_ptr<int> own_token;
};

// Private Rule-of-Zero base named through a type alias.
using RuleOfZeroBaseAlias = RuleOfZeroBase;

struct CRUBIT_UNSAFE_BITWISE_RELOCATABLE [[clang::trivial_abi]]
AliasBaseDerived final : private RuleOfZeroBaseAlias {
  AliasBaseDerived(absl_nonnull std::shared_ptr<int> base_token,
                   absl_nonnull std::shared_ptr<int> own_token)
      : RuleOfZeroBase(std::move(base_token)),
        own_token(std::move(own_token)) {}

  absl_nonnull std::shared_ptr<int> own_token;
};

// Rule-of-Zero base inherited indirectly through a private intermediate.
struct IndirectBaseMiddle : public RuleOfZeroBase {
  explicit IndirectBaseMiddle(absl_nonnull std::shared_ptr<int> base_token)
      : RuleOfZeroBase(std::move(base_token)) {}
};

struct CRUBIT_UNSAFE_BITWISE_RELOCATABLE [[clang::trivial_abi]]
IndirectBaseDerived final : private IndirectBaseMiddle {
  IndirectBaseDerived(absl_nonnull std::shared_ptr<int> base_token,
                      absl_nonnull std::shared_ptr<int> own_token)
      : IndirectBaseMiddle(std::move(base_token)),
        own_token(std::move(own_token)) {}

  absl_nonnull std::shared_ptr<int> own_token;
};

// Unimported class template specialization as a public Rule-of-Zero base.
template <typename T>
struct TemplateRuleOfZeroBase {
  explicit TemplateRuleOfZeroBase(T base_token)
      : base_token(std::move(base_token)) {}
  T base_token;
};

struct CRUBIT_UNSAFE_BITWISE_RELOCATABLE [[clang::trivial_abi]]
UnimportedTemplateBaseDerived final
    : public TemplateRuleOfZeroBase<absl_nonnull std::shared_ptr<int>> {
  UnimportedTemplateBaseDerived(
      absl_nonnull std::shared_ptr<int> base_token_arg,
      absl_nonnull std::shared_ptr<int> own_token)
      : TemplateRuleOfZeroBase<absl_nonnull std::shared_ptr<int>>(
            std::move(base_token_arg)),
        own_token(std::move(own_token)) {}

  absl_nonnull std::shared_ptr<int> own_token;
};

// Unimported public Rule-of-Zero base (records named `Self` are unsupported
// and fail to import).
namespace unimported_base {
struct Self {
  explicit Self(absl_nonnull std::shared_ptr<int> base_token)
      : base_token(std::move(base_token)) {}
  absl_nonnull std::shared_ptr<int> base_token;
};
}  // namespace unimported_base

struct CRUBIT_UNSAFE_BITWISE_RELOCATABLE [[clang::trivial_abi]]
UnimportedUnsupportedBaseDerived final : public unimported_base::Self {
  UnimportedUnsupportedBaseDerived(
      absl_nonnull std::shared_ptr<int> base_token_arg,
      absl_nonnull std::shared_ptr<int> own_token)
      : unimported_base::Self(std::move(base_token_arg)),
        own_token(std::move(own_token)) {}

  absl_nonnull std::shared_ptr<int> own_token;
};

// Non-virtual diamond where the intermediate template bases are unimported and
// `RuleOfZeroBase` itself is ambiguous.
template <int Tag>
struct AmbiguousMiddle : public RuleOfZeroBase {
  explicit AmbiguousMiddle(absl_nonnull std::shared_ptr<int> base_token)
      : RuleOfZeroBase(std::move(base_token)) {}
};

struct CRUBIT_UNSAFE_BITWISE_RELOCATABLE [[clang::trivial_abi]]
AmbiguousBaseDerived final : public AmbiguousMiddle<1>,
                             public AmbiguousMiddle<2> {
  AmbiguousBaseDerived(absl_nonnull std::shared_ptr<int> base_token1,
                       absl_nonnull std::shared_ptr<int> base_token2,
                       absl_nonnull std::shared_ptr<int> own_token)
      : AmbiguousMiddle<1>(std::move(base_token1)),
        AmbiguousMiddle<2>(std::move(base_token2)),
        own_token(std::move(own_token)) {}

  absl_nonnull std::shared_ptr<int> own_token;
};

// Public unambiguous Rule-of-Zero base whose defaulted destructor is
// `protected` (so `destructor()` is `Unavailable` in IR).
class ProtectedDtorBase {
 public:
  explicit ProtectedDtorBase(absl_nonnull std::shared_ptr<int> base_token)
      : base_token_(std::move(base_token)) {}

 protected:
  ~ProtectedDtorBase() = default;

 private:
  std::shared_ptr<int> base_token_;
};

struct CRUBIT_UNSAFE_BITWISE_RELOCATABLE [[clang::trivial_abi]]
ProtectedDtorBaseDerived final : public ProtectedDtorBase {
  ProtectedDtorBaseDerived(absl_nonnull std::shared_ptr<int> base_token,
                           absl_nonnull std::shared_ptr<int> own_token)
      : ProtectedDtorBase(std::move(base_token)),
        own_token(std::move(own_token)) {}

  absl_nonnull std::shared_ptr<int> own_token;
};

// Direct private virtual Rule-of-Zero base + 1 public non-trivial field.
struct PrivateVirtualBaseDerived : private virtual RuleOfZeroBase {
  PrivateVirtualBaseDerived(absl_nonnull std::shared_ptr<int> base_token,
                            absl_nonnull std::shared_ptr<int> own_token)
      : RuleOfZeroBase(std::move(base_token)),
        own_token(std::move(own_token)) {}

  absl_nonnull std::shared_ptr<int> own_token;
};

// Indirect virtual Rule-of-Zero base inherited through a private intermediate.
struct VirtualBaseMiddle : public virtual RuleOfZeroBase {
  VirtualBaseMiddle() = default;
};

struct IndirectPrivateVirtualBaseDerived : private VirtualBaseMiddle {
  IndirectPrivateVirtualBaseDerived(
      absl_nonnull std::shared_ptr<int> base_token,
      absl_nonnull std::shared_ptr<int> own_token)
      : RuleOfZeroBase(std::move(base_token)),
        own_token(std::move(own_token)) {}

  absl_nonnull std::shared_ptr<int> own_token;
};

#endif  // CRUBIT_RS_BINDINGS_FROM_CC_TEST_STRUCT_DESTRUCTORS_BASE_CLASS_DESTRUCTORS_H_
