// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#include "rs_bindings_from_cc/test/global/global_lifetimes.h"

#include <memory>
#include <optional>
#include <string_view>
#include <vector>

#include "absl/types/span.h"

static constexpr int kSpanData[] = {21, 22};
absl::Span<const int> extern_span = kSpanData;
const absl::Span<const int> kExternConstSpan = kSpanData;
absl::Span<const std::string_view> extern_string_view_span;
std::optional<absl::Span<const int>> extern_optional_span = kSpanData;
// Non-trivially-destructible globals are what this test is about: their
// bindings must carry `'static` lifetimes.
// NOLINTNEXTLINE(clang-diagnostic-exit-time-destructors,clang-diagnostic-global-constructors)
std::vector<absl::Span<const int>> extern_span_vector = {kSpanData};
// NOLINTNEXTLINE(clang-diagnostic-exit-time-destructors,clang-diagnostic-global-constructors)
std::unique_ptr<absl::Span<const int>> extern_span_ptr;
const IntRef kExternConstIntRef = {&kSpanData[1]};
// NOLINTNEXTLINE(clang-diagnostic-exit-time-destructors,clang-diagnostic-global-constructors)
const std::vector<IntRef> kExternConstIntRefVector = {IntRef{&kSpanData[0]}};
// NOLINTNEXTLINE(clang-diagnostic-exit-time-destructors,clang-diagnostic-global-constructors)
const std::unique_ptr<const IntRef> kExternConstIntRefPtr =
    std::make_unique<const IntRef>(IntRef{&kSpanData[0]});
const absl::Span<const IntRef> kExternConstIntRefSpan;
static constexpr char kByte = 'b';
const ByteRef kExternConstByteRef = {&kByte};

int GetExternSpanFront() { return extern_span.front(); }
