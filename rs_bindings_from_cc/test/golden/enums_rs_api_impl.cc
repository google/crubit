// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

// Automatically @generated Rust bindings for the following C++ target:
// //rs_bindings_from_cc/test/golden:enums_cc

#include "support/internal/cxx20_backports.h"
#include "support/internal/offsetof.h"

#include <memory>

// Public headers of the C++ library being wrapped.
#include "rs_bindings_from_cc/test/golden/enums.h"

#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Wthread-safety-analysis"
#pragma clang diagnostic ignored "-Wdeprecated-declarations"

extern "C" EnumToRename __rust_thunk___Z17pass_renamed_enum12EnumToRename(
    EnumToRename e) {
  return pass_renamed_enum(e);
}

static_assert((EnumToRename (*)(EnumToRename)) & ::pass_renamed_enum);

static_assert((void (*)(TypedefAnonEnum)) & ::consume_typedef_anon_enum);

static_assert((void (*)(TypedefAnonEnumAlias)) &
              ::consume_typedef_anon_enum_alias);

#pragma clang diagnostic pop
