# Calling C++ from Rust with CMake

A CMake project whose C++ library, `greeter`, uses the C++ standard library and
Abseil. Rust code in `rust_app` calls it through Crubit-generated bindings.

```sh
cmake -S . -B build \
  -DCRUBIT_RS_BINDINGS_FROM_CC=/path/to/rs_bindings_from_cc \
  -DCRUBIT_CLANG_RESOURCE_DIR=/path/to/llvm/lib/clang/<version>
cmake --build build
ctest --test-dir build
```

`CRUBIT_CLANG_RESOURCE_DIR` is the Clang resource directory of the LLVM that
`rs_bindings_from_cc` was built with; it provides the builtin headers the tool
parses with. On macOS with the Command Line Tools, that is typically
`/Library/Developer/CommandLineTools/usr/lib/clang/<version>`.

On Linux, also pass
`-DCMAKE_CXX_COMPILER=clang++ -DCMAKE_CXX_FLAGS=-stdlib=libc++`.

See [Build System Integrations](../../../../docs/overview/build_systems.md) for
details.
