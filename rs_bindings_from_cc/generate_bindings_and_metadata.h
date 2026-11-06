// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#ifndef CRUBIT_RS_BINDINGS_FROM_CC_GENERATE_BINDINGS_AND_METADATA_H_
#define CRUBIT_RS_BINDINGS_FROM_CC_GENERATE_BINDINGS_AND_METADATA_H_

#include <string>
#include <vector>

#include "rs_bindings_from_cc/cmdline.h"
#include "rs_bindings_from_cc/collect_namespaces.h"
#include "rs_bindings_from_cc/ir.h"
#include "rs_bindings_from_cc/profiling.h"
#include "llvm/ADT/DenseMap.h"
#include "llvm/Support/Error.h"

namespace crubit {
// Contains generated bindings and all related metadata, such as the IR.
struct BindingsAndMetadata {
  // Intermediate representation of the Clang AST from which we generated
  // bindings.
  IR ir;
  // Generated Rust source code.
  std::string rs_api;
  // Generated C++ source code.
  std::string rs_api_impl;
  // A hierarchy tree for all C++ namespaces used in the target.
  NamespacesHierarchy namespaces;
  // C++ class templates explicitly instantiated in this TU and their Rust
  // struct name.
  llvm::DenseMap<Identifier, Identifier> instantiations;
  // A JSON error report, if requested.
  std::string error_report;
};

// Returns `BindingsAndMetadata` as requested by the user on the command line.
CRUBIT_PROFILE_NOINLINE
llvm::Expected<BindingsAndMetadata> GenerateBindingsAndMetadata(
    Cmdline& cmdline, std::vector<std::string> clang_args,
    // Not `= {}`: copy-initialization needs an implicit default constructor,
    // which DenseMap lacked before
    // https://github.com/llvm/llvm-project/commit/0a7dc5213f12d3acd69898efb2033f80530c785b
    llvm::DenseMap<HeaderName, std::string>
        virtual_headers_contents_for_testing =
            llvm::DenseMap<HeaderName, std::string>());

}  // namespace crubit

#endif  // CRUBIT_RS_BINDINGS_FROM_CC_GENERATE_BINDINGS_AND_METADATA_H_
