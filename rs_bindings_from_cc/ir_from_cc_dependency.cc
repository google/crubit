// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#include "rs_bindings_from_cc/ir_from_cc_dependency.h"

#include <string>
#include <utility>

#include "common/ffi_types.h"
#include "rs_bindings_from_cc/bazel_types.h"
#include "rs_bindings_from_cc/cmdline.h"
#include "rs_bindings_from_cc/ir.h"
#include "rs_bindings_from_cc/ir_from_cc.h"
#include "llvm/ADT/SmallVector.h"
#include "llvm/ADT/StringRef.h"
#include "llvm/ADT/StringSet.h"
#include "llvm/Support/ErrorHandling.h"
#include "llvm/Support/FormatVariadic.h"

namespace crubit {

llvm::Expected<IR> IrFromCcDependency(
    FfiU8Slice target_triple, FfiU8Slice header_source,
    FfiU8Slice dependency_header_source, FfiU8Slice extra_features,
    bool kythe_annotations, CarcinizeMode carcinize_mode,
    bool lazy_import_alien_decls, bool check_importer_invariants) {
  llvm::StringSet<> features = {"supported"};
  if (extra_features.size != 0) {
    llvm::SmallVector<llvm::StringRef> parts;
    llvm::StringRef(StringViewFromFfiU8Slice(extra_features))
        .split(parts, ',', /*MaxSplit=*/-1, /*KeepEmpty=*/false);
    for (llvm::StringRef part : parts) {
      features.insert(part);
    }
  }
  auto ir_or = IrFromCc({
      .extra_source_code_for_testing = StringViewFromFfiU8Slice(header_source),
      .current_target = BazelLabel{"//test:testing_target"},
      .virtual_headers_contents_for_testing =
          {{HeaderName(std::string(kDependencyHeaderName)),
            std::string(StringViewFromFfiU8Slice(dependency_header_source))}},
      .headers_to_targets = {{HeaderName(std::string(kDependencyHeaderName)),
                              BazelLabel{std::string(kDependencyTarget)}}},
      .clang_args =
          {
              // The version should be consistent with the one passed by the C++
              // toolchain.
              "-std=gnu++20",
              "-target",
              StringViewFromFfiU8Slice(target_triple),
          },
      .crubit_features = {{BazelLabel{std::string(kDependencyTarget)},
                           features},
                          {BazelLabel{"//test:testing_target"},
                           std::move(features)}},
      .kythe_annotations = kythe_annotations,
      .carcinize_mode = carcinize_mode,
      .lazy_import_alien_decls = lazy_import_alien_decls,
      .check_importer_invariants = check_importer_invariants,
  });
  if (!ir_or) {
    return ir_or.takeError();
  }
  return std::move(*ir_or);
}

// This is intended to be called from Rust tests.
extern "C" ffi::IR ir_from_cc_dependency(FfiU8Slice target_triple,
                                         FfiU8Slice header_source,
                                         FfiU8Slice dependency_header_source,
                                         FfiU8Slice extra_features,
                                         bool kythe_annotations, bool carcinize,
                                         bool lazy_import_alien_decls,
                                         bool check_importer_invariants) {
  auto ir = IrFromCcDependency(
      target_triple, header_source, dependency_header_source, extra_features,
      kythe_annotations,
      carcinize ? CarcinizeMode::kStrict : CarcinizeMode::kOff,
      lazy_import_alien_decls, check_importer_invariants);

  if (!ir) {
    llvm::report_fatal_error(llvm::formatv("IrFromCc reported an error: {0}",
                                           llvm::toString(ir.takeError())));
  }
  return *std::move(ir);
}

extern "C" ffi::IR crubit_test_make_ffi_ir() {
  ffi::IR ir;
  ir.set_current_target(BazelLabel("//test:target"));
  *ir.add_public_headers() = HeaderName("foo.h");
  *ir.add_public_headers() = HeaderName("bar.h");
  auto& item = (*ir.mutable_top_level_items())["//test:target"].emplace_back();
  auto* func = item.mutable_func();
  func->set_id(ItemId(42));
  func->set_is_inline(true);
  func->set_unique_name("c:@F@root_node");
  func->mutable_rs_name()->mutable_oper()->set_name("+=");
  return ir;
}

}  // namespace crubit
