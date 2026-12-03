// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#include <cstddef>
#include <cstdint>
#include <string>
#include <string_view>

#include "benchmark/benchmark.h"
#include "support/rs_std/internal/is_utf8.h"

namespace rs::internal {
namespace {

void BM_IsUtf8_Ascii(benchmark::State& state) {
  const size_t size = static_cast<size_t>(state.range(0));
  std::string data(size, 'a');
  for (auto _ : state) {
    std::string_view sv = data;
    benchmark::DoNotOptimize(sv);
    bool ok = IsUtf8(sv);
    benchmark::DoNotOptimize(ok);
  }
  state.SetBytesProcessed(static_cast<int64_t>(state.iterations()) *
                          static_cast<int64_t>(data.size()));
}
BENCHMARK(BM_IsUtf8_Ascii)->Arg(16)->Arg(64)->Arg(1024)->Arg(65536);

void BM_IsUtf8_MostlyAsciiWithMultibyte(benchmark::State& state) {
  const size_t size = static_cast<size_t>(state.range(0));
  std::string data;
  data.reserve(size + 2);
  while (data.size() + 2 <= size) {
    // 62 ASCII bytes followed by a 2-byte UTF-8 sequence ("é").
    const size_t ascii_len =
        data.size() + 64 <= size ? 62 : size - data.size() - 2;
    data.append(ascii_len, 'a');
    data.append("\xc3\xa9");
  }
  for (auto _ : state) {
    std::string_view sv = data;
    benchmark::DoNotOptimize(sv);
    bool ok = IsUtf8(sv);
    benchmark::DoNotOptimize(ok);
  }
  state.SetBytesProcessed(static_cast<int64_t>(state.iterations()) *
                          static_cast<int64_t>(data.size()));
}
BENCHMARK(BM_IsUtf8_MostlyAsciiWithMultibyte)->Arg(64)->Arg(1024)->Arg(65536);

void BM_IsUtf8_NonAscii(benchmark::State& state) {
  const size_t size = static_cast<size_t>(state.range(0));
  std::string data;
  data.reserve(size);
  while (data.size() + 2 <= size) {
    data.append("\xc3\xa9");  // 2-byte UTF-8 ("é")
  }
  for (auto _ : state) {
    std::string_view sv = data;
    benchmark::DoNotOptimize(sv);
    bool ok = IsUtf8(sv);
    benchmark::DoNotOptimize(ok);
  }
  state.SetBytesProcessed(static_cast<int64_t>(state.iterations()) *
                          static_cast<int64_t>(data.size()));
}
BENCHMARK(BM_IsUtf8_NonAscii)->Arg(64)->Arg(1024);

}  // namespace
}  // namespace rs::internal

int main(int argc, char** argv) {
  benchmark::Initialize(&argc, argv);
  benchmark::RunSpecifiedBenchmarks();
  return 0;
}
