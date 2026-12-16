// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#ifndef CRUBIT_RS_BINDINGS_FROM_CC_IR_FROM_CC_DEPENDENCY_H_
#define CRUBIT_RS_BINDINGS_FROM_CC_IR_FROM_CC_DEPENDENCY_H_

#include "common/ffi_types.h"
#include "rs_bindings_from_cc/cmdline.h"
#include "rs_bindings_from_cc/ir.h"
#include "llvm/ADT/StringRef.h"
#include "llvm/Support/Error.h"

namespace crubit {

// LINT.IfChange
inline constexpr llvm::StringRef kDependencyTarget = "//test:dependency";

inline constexpr llvm::StringRef kDependencyHeaderName =
    "test/dependency_header.h";
// LINT.ThenChange(//depot/rs_bindings_from_cc/ir_testing.rs)

// `extra_features` is a comma-separated list of Crubit feature names.
llvm::Expected<IR> IrFromCcDependency(
    FfiU8Slice target_triple, FfiU8Slice header_source,
    FfiU8Slice dependency_header_source, FfiU8Slice extra_features,
    bool kythe_annotations, CarcinizeMode carcinize_mode = CarcinizeMode::kOff,
    bool lazy_import_alien_decls = false,
    bool check_importer_invariants = false);

}  // namespace crubit

#endif  // CRUBIT_RS_BINDINGS_FROM_CC_IR_FROM_CC_DEPENDENCY_H_
