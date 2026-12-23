// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#ifndef THIRD_PARTY_CRUBIT_RS_BINDINGS_FROM_CC_TEST_GLOBAL_GLOBAL_LIFETIMES_H_
#define THIRD_PARTY_CRUBIT_RS_BINDINGS_FROM_CC_TEST_GLOBAL_GLOBAL_LIFETIMES_H_

#include <memory>
#include <optional>
#include <string_view>
#include <vector>

#include "absl/types/span.h"
#include "support/lifetime_annotations.h"

// Globals whose type carries a lifetime are bound with `'static` lifetimes,
// since a `static` cannot name an elided lifetime. Nothing guarantees that what
// they point at lives that long, so they are always bound as `static mut`, even
// when `const`, and every access is `unsafe`.
extern absl::Span<const int> extern_span;
extern const absl::Span<const int> kExternConstSpan;
extern absl::Span<const std::string_view> extern_string_view_span;
// Also when the span is nested in a template argument, where it would
// otherwise be spelled with an elided lifetime.
extern std::optional<absl::Span<const int>> extern_optional_span;
extern std::vector<absl::Span<const int>> extern_span_vector;
extern std::unique_ptr<absl::Span<const int>> extern_span_ptr;

// The same holds for a record with lifetime parameters.
struct $lifetime_params("a") IntRef final {
  const int* $a p;
};
extern const IntRef kExternConstIntRef;
// Also when the record is nested in a template argument.
extern const std::vector<IntRef> kExternConstIntRefVector;
extern const std::unique_ptr<const IntRef> kExternConstIntRefPtr;
extern const absl::Span<const IntRef> kExternConstIntRefSpan;

// And for a type mapped to an existing Rust type with a lifetime parameter.
struct $lifetime_params("a")
    [[clang::annotate("crubit_internal_rust_type", "&{'a} u8")]] ByteRef final {
  const char* p;
};
extern const ByteRef kExternConstByteRef;

int GetExternSpanFront();

#endif  // THIRD_PARTY_CRUBIT_RS_BINDINGS_FROM_CC_TEST_GLOBAL_GLOBAL_LIFETIMES_H_
