// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#ifndef CRUBIT_RS_BINDINGS_FROM_CC_IR_FROM_CC_H_
#define CRUBIT_RS_BINDINGS_FROM_CC_IR_FROM_CC_H_

#include <optional>
#include <string>
#include <type_traits>

#include "rs_bindings_from_cc/bazel_types.h"
#include "rs_bindings_from_cc/cmdline.h"
#include "rs_bindings_from_cc/ir.h"
#include "rs_bindings_from_cc/profiling.h"
#include "llvm/ADT/ArrayRef.h"
#include "llvm/ADT/DenseMap.h"
#include "llvm/ADT/StringRef.h"
#include "llvm/ADT/StringSet.h"
#include "llvm/Support/Error.h"
#include "llvm/Support/Regex.h"

namespace crubit {

struct NonCopyable final {
  NonCopyable() = default;
  NonCopyable(const NonCopyable&) = delete;
};

struct IrFromCcOptions final {
  llvm::StringRef extra_source_code_for_testing = "";
  BazelLabel current_target = BazelLabel{"//test:testing_target"};
  llvm::ArrayRef<HeaderName> public_headers = {};
  // `{}` rather than `= {}` on each DenseMap: copy-initialization needs an
  // implicit default constructor, which DenseMap lacked before
  // https://github.com/llvm/llvm-project/commit/0a7dc5213f12d3acd69898efb2033f80530c785b
  llvm::DenseMap<HeaderName, std::string>
      virtual_headers_contents_for_testing{};
  llvm::DenseMap<HeaderName, BazelLabel> headers_to_targets{};
  llvm::ArrayRef<std::string> extra_rs_srcs = {};
  llvm::ArrayRef<std::string> extra_cpp_srcs = {};
  llvm::ArrayRef<std::string> reexported_namespaces = {};
  llvm::ArrayRef<std::string> unstable_rust_features = {};
  llvm::ArrayRef<llvm::StringRef> clang_args = {};
  llvm::ArrayRef<std::string> extra_instantiations = {};
  llvm::DenseMap<BazelLabel, llvm::StringSet<>> crubit_features{};
  llvm::DenseMap<BazelLabel, std::string> crate_names{};
  llvm::StringRef driver_path = "rs_bindings_from_cc_driver";

  // Note: an empty allowlist disables the allowlist, allowing usage of
  // CRUBIT_DO_NOT_BIND with arbitrary symbols.
  std::optional<llvm::StringSet<>> do_not_bind_allowlist = std::nullopt;

  // Not an argument, just here to prevent the options struct from being
  // copied/moved with nontrivial lifetime implications.
  NonCopyable do_not_copy = {};

  // Record additional source information for Kythe annotations.
  bool kythe_annotations = false;

  _Nullable std::shared_ptr<const llvm::Regex> template_blocklist_path_regex =
      nullptr;

  CarcinizeMode carcinize_mode = CarcinizeMode::kOff;

  // If true, declarations that are not from `current_target` are only imported
  // when referenced (transitively) from `current_target`.
  bool lazy_import_alien_decls = false;

  // If true, run (potentially expensive) consistency checks on the importer's
  // internal state, crashing if they fail.
  bool check_importer_invariants = false;

  // If true, don't parse the bodies of non-templated functions from other
  // targets that the importer doesn't need. This is a kill switch.
  bool skip_dependency_function_bodies = true;
};

static_assert(std::is_aggregate_v<IrFromCcOptions>);

// Parses C++ source code into IR.
//
// Parameters:
// * `extra_source_code_for_testing`: C++ source code to be written into a
//   virtual header and included in binding generation. Intended for testing
//   only.
// * `current_target`: full label of the target for which we generate bindings.
//   If not specified `//test:testing_target` is used.
// * `public_headers`: names of headers from which we build the Clang AST. If
//   `extra_source_code_for_testing` is specified its header will be added
//   automatically.
// * `virtual_headers_contents_for_testing`: names and contents of virtual
//   headers that will be created in the virtual filesystem. These headers have
//   to be manually added to `public_headers` if needed.
// * `headers_to_targets`: mapping of headers to the label of the owning target.
//   If `extra_source_code` is specified it's added automatically under
//   `//test:testing_target`. Headers from
//   `virtual_headers_contents_for_testing` are not added automatically.
// * `clang_args`: additional command line arguments for Clang
// * `extra_rs_srcs`: A list of paths for additional rust files to include into
//    the crate. This is done via `#[path="..."] mod <...>; pub use <...>::*;`.
// * `extra_instantiations`: names of full C++ class template specializations
//   to instantiate and generate bindings from.
// * `crubit_features`: The set of Crubit features to enable for each target.
//
CRUBIT_PROFILE_NOINLINE llvm::Expected<IR> IrFromCc(IrFromCcOptions options);

}  // namespace crubit

#endif  // CRUBIT_RS_BINDINGS_FROM_CC_IR_FROM_CC_H_
