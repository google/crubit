# CMake

CMake projects can use Crubit in both directions:

*   **C++ calling Rust** ([`cpp_api_from_rust`](../rust/index.md)): Crubit
    generates a C++ header for a Rust crate, through
    [Corrosion](https://github.com/corrosion-rs/corrosion). See
    [below](#cpp_api_from_rust).
*   **Rust calling C++** ([`rust_api_from_cpp`](../cpp/index.md)): Crubit
    generates a Rust crate for a C++ library target, with the
    `crubit_rust_bindings()` CMake function. See [below](#rust_api_from_cpp).

There are example projects for each direction:

*   [`examples/build_systems/cmake/rust_to_cc`](https://github.com/google/crubit/tree/main/examples/build_systems/cmake/rust_to_cc):
    C++ calling Rust, the minimal setup walked through below.
*   [`examples/build_systems/cmake_demo`](https://github.com/google/crubit/tree/main/examples/build_systems/cmake_demo):
    C++ calling Rust, a slightly larger demo that uses several crates.io
    dependencies.
*   [`examples/build_systems/cmake/cc_to_rust`](https://github.com/google/crubit/tree/main/examples/build_systems/cmake/cc_to_rust):
    Rust calling a C++ library that uses the C++ standard library and Abseil.

## C++ bindings for a Rust library {#cpp_api_from_rust}

Corrosion, the standard way to combine CMake and Cargo, builds your crate with
Cargo, runs Crubit on it, and gives you a CMake target that contains the
generated header and a static library with the Rust code.

Rust bindings for C++ libraries (`rust_api_from_cpp`) aren't available in CMake
yet. <!-- TODO(b/539627008) --> You can build the `rs_bindings_from_cc` tool
itself with CMake, though; see [Building with CMake](cargo_build.md#building-with-cmake).
 
There are two example projects, and CI builds both on every change to Crubit:

*   [`examples/build_systems/cmake`](https://github.com/google/crubit/tree/main/examples/build_systems/cmake):
    the minimal setup walked through below.
*   [`examples/build_systems/cmake_demo`](https://github.com/google/crubit/tree/main/examples/build_systems/cmake_demo):
    a slightly larger demo that uses several crates.io dependencies.

To run the minimal example, you need CMake 3.22 or later, Ninja, Clang, and
`rustup` (it installs the Rust toolchain from Crubit's `rust-toolchain.toml`):

```sh
git clone https://github.com/google/crubit.git
cd crubit/examples/build_systems/cmake/rust_to_cc
cmake -B build -S . -G Ninja
cmake --build build
./build/main
```

### Build configuration

Crubit uses Cargo to build your Rust library. Changes to your `Cargo.toml` are
respected when the Crubit CMake targets are built. Your project needs to provide
a library package, because Crubit needs it to produce an `.rlib` or `.rmeta`
file.

On the CMake side, Corrosion has many options for tuning the Cargo build. See
the [Corrosion usage docs](https://corrosion-rs.github.io/corrosion/usage.html)
for details. Most of these options are passed through to the underlying Cargo
build, with a few exceptions:

*   `CRATES` doesn't work, because `cargo cpp_api_from_rust` generates bindings
    for the single library package in the root manifest. Cargo workspaces aren't
    supported yet. <!-- TODO(b/574506047) -->
*   `CRATE_TYPES` has no effect, because Crubit always imports a lib/rlib.
*   `OVERRIDE_CRATE_TYPE` has no effect, because Crubit must use
    `--crate-type=lib`.

The CMake target that Corrosion creates is an interface library. It contains the
generated header and a static library with the Rust code and the generated FFI
bindings.

### Example setup

First, create a CMake project. See the [CMake
documentation](https://cmake.org/cmake/help/latest/guide/tutorial/Getting%20Started%20with%20CMake.html)
for help. At a minimum, you need a directory (ours is named `rust_to_cc`) with a
`CMakeLists.txt` at its root that contains:

```cmake
cmake_minimum_required(VERSION 3.22)

set(CMAKE_CXX_STANDARD 20)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_C_COMPILER clang)
set(CMAKE_CXX_COMPILER clang++)

project(example_project
  VERSION 0.1.0
  LANGUAGES CXX)
```

Next, create a [Cargo
project](https://doc.rust-lang.org/book/ch01-03-hello-cargo.html) with this
shell command:

```sh
rust_to_cc/$ cargo new --lib rust_lib
```

C++ calls this code through Crubit, so the Cargo project must produce a normal
Rust library. A binary, static library, or cdylib won't work.

Corrosion connects the two projects. In `CMakeLists.txt`, fetch Crubit and
Corrosion, then turn on Crubit for the `rust_lib` package:

```cmake
include(FetchContent)

FetchContent_Declare(
  crubit
  GIT_REPOSITORY https://github.com/google/crubit
  GIT_TAG <commit SHA>  # If omitted, Corrosion fetches Crubit's latest version.
)

FetchContent_Declare(
  Corrosion
  GIT_REPOSITORY https://github.com/corrosion-rs/corrosion
  GIT_TAG master  # RESPECTFUL_TERMS_EXCEPTION: upstream Corrosion branch name.
)

FetchContent_MakeAvailable(Corrosion)

corrosion_experimental_crubit(rust_lib)
corrosion_import_crate(MANIFEST_PATH rust_lib/Cargo.toml)
```

`rust_lib` is the name of the library package in the Cargo project. By default,
it's the same as the crate name. If you rename the package, update this line to
use the package name, not the crate or directory name. Corrosion reads the
project's `Cargo.toml` to get the metadata it needs.

Corrosion creates a CMake library target named after the Rust package. C++ code
uses that target to depend on the Rust code. For example, to make a CMake
executable `main` depend on it, add the following to `CMakeLists.txt`:

```cmake
add_executable(main main.cpp)
target_link_libraries(main PRIVATE rust_lib)
```

Crubit names the generated C++ header after the library package. In `main.cpp`,
include `crubit/rust_lib.h`:

```live-snippet
cs/file:examples/build_systems/cmake/rust_to_cc/main.cpp
```

Now C++ can call the Rust code. See [C++ bindings for Rust
libraries](../rust/index.md) for what the generated API looks like. The CMake
integration has the same [limitations](limits.md) as Crubit's other build
integrations.

## Rust bindings for a C++ library {#rust_api_from_cpp}

Crubit's CMake module generates a Rust crate for an existing C++ library
target. Rust code built by Corrosion can then depend on that crate like any
other.

### Requirements

*   CMake 3.22 or later.
*   Clang, with **libc++**. All C++ code in the build, including dependencies
    such as Abseil, must use libc++. On Linux, pass
    `-DCMAKE_CXX_COMPILER=clang++ -DCMAKE_CXX_FLAGS=-stdlib=libc++`.
*   `rustup` with a [compatible Rust
    toolchain](build_systems.md#toolchain-requirements). Crubit sets
    `RUSTC_BOOTSTRAP=1` for the crates that use the bindings, because the
    generated code uses a few [unstable features](unstable_features.md).
*   [Corrosion](https://github.com/corrosion-rs/corrosion).
*   The `rs_bindings_from_cc` tool, which the `CRUBIT_RS_BINDINGS_FROM_CC`
    cache variable selects:
    *   **Unset** (the default): Crubit builds it from source, including
        downloading LLVM. This takes a while the first time; see [Building
        with CMake](cargo_build.md#building-with-cmake) for the options.
    *   **Empty** (`-DCRUBIT_RS_BINDINGS_FROM_CC=`): Crubit finds
        `rs_bindings_from_cc` on the `PATH`.
    *   **A path**: Crubit uses the binary at that path.

    When you provide the binary yourself (empty or a path), also set
    `CRUBIT_CLANG_RESOURCE_DIR` to the Clang resource directory
    (`<llvm>/lib/clang/<version>`) of the LLVM that `rs_bindings_from_cc` was
    built with. The tool parses headers with that directory's builtin headers,
    not your compiler's. With Apple's Command Line Tools, this is usually
    `/Library/Developer/CommandLineTools/usr/lib/clang/<version>`.

To run the example with a prebuilt `rs_bindings_from_cc`:

```sh
git clone https://github.com/google/crubit.git
cd crubit/examples/build_systems/cmake/cc_to_rust
cmake -S . -B build -G Ninja \
  -DCRUBIT_RS_BINDINGS_FROM_CC=/path/to/rs_bindings_from_cc \
  -DCRUBIT_CLANG_RESOURCE_DIR=/path/to/llvm/lib/clang/<version>
cmake --build build
ctest --test-dir build
```

### Example setup

Fetch Crubit and Corrosion, and make them available. Making Crubit available
defines the `crubit_rust_bindings()` and `crubit_link_rust_bindings()`
functions:

```cmake
include(FetchContent)

FetchContent_Declare(
  crubit
  GIT_REPOSITORY https://github.com/google/crubit
  GIT_TAG <commit SHA>
)
FetchContent_Declare(
  Corrosion
  GIT_REPOSITORY https://github.com/corrosion-rs/corrosion
  GIT_TAG v0.6.1
)
FetchContent_MakeAvailable(crubit Corrosion)
```

Then, for the C++ library target you want to call from Rust, generate a Rust
crate with `crubit_rust_bindings()`:

```cmake
add_library(greeter STATIC greeter/greeter.cc)
target_include_directories(greeter PUBLIC greeter)

crubit_rust_bindings(greeter_rs CC_TARGET greeter HEADERS greeter/greeter.h)
```

`crubit_rust_bindings(<crate> CC_TARGET <target> [HEADERS <header>...]
[FEATURES <feature>...] [RUST_SRCS <file>...]
[RUST_SRCS_MOD <namespace>] [CARGO_DEPS <dependency>...])` takes:

*   `<crate>`: the name of the generated Rust crate.
*   `CC_TARGET`: the C++ library target to generate bindings for. Crubit uses
    its include directories, compile definitions and options, and those of its
    dependencies, to parse the headers.
*   `HEADERS`: the public headers to generate bindings for, relative to the
    current source directory. If omitted, Crubit uses the target's `HEADERS`
    file set (CMake 3.23 or later).
*   `FEATURES`: the [Crubit features](status.md) to enable. The default is
    `supported`.
*   `RUST_SRCS`, `RUST_SRCS_MOD` and `CARGO_DEPS`: handwritten Rust code to
    include in the crate, the module to add it to, and extra Rust dependencies.
    See [below](#rust_srcs_and_cargo_deps).

If the target's dependencies also have bindings from `crubit_rust_bindings()`,
the generated crate uses those crates for their types. Types from libraries
without bindings, such as Abseil in the example, are skipped, along with the
functions that use them.

Next, import your Rust crate with Corrosion and give it the bindings with
`crubit_link_rust_bindings()`:

```cmake
corrosion_import_crate(MANIFEST_PATH rust_app/Cargo.toml)
crubit_link_rust_bindings(rust_app greeter_rs)
```

`crubit_link_rust_bindings(<rust_target> <crate>...)` makes each generated
crate, and `cc_std` (the bindings for the C++ standard library), available to
the Corrosion target `<rust_target>`. It also links the C++ side of the
bindings into that target. In the crate's `Cargo.toml`, depend on the
generated crates by name, with version `0.0.0` and no path; Crubit's Cargo
configuration tells Cargo where the build put them:

```toml
[dependencies]
greeter_rs = "0.0.0"
cc_std = "0.0.0"
```

Now Rust can call the C++ code:

```live-snippet
cs/file:examples/build_systems/cmake/cc_to_rust/rust_app/src/lib.rs
```

### Handwritten Rust code and extra Rust dependencies {#rust_srcs_and_cargo_deps}

`RUST_SRCS`, `RUST_SRCS_MOD` and `CARGO_DEPS` correspond to `srcs`, `srcs_mod`
and `deps` of Bazel's `rust_api_from_cpp`:

```cmake
crubit_rust_bindings(shapes_rs CC_TARGET shapes HEADERS shapes.h
  RUST_SRCS
    shapes_ext.rs
    detail_ext.rs
  RUST_SRCS_MOD shapes::detail
  CARGO_DEPS
    "itoa = \"1\""
    "helper = { path = \"${CMAKE_CURRENT_SOURCE_DIR}/helper\" }"
    "other_rs = \"0.0.0\"")
```

*   `RUST_SRCS` are Rust files, relative to the current source directory, to
    include in the generated crate. Bindings crates don't have the `std`
    prelude, so import what you need: `extern crate std; use
    std::string::String;`.
*   `RUST_SRCS_MOD` is the existing C++ namespace whose module all of
    `RUST_SRCS` are added to. The default is the root of the crate.
*   `CARGO_DEPS` are Rust dependencies of the generated crate, for use by
    `RUST_SRCS` or by Rust types that annotations in the headers name. Each is a
    line of a `Cargo.toml` `[dependencies]` table. Paths must be absolute. To
    depend on another bindings crate, use version `0.0.0`.

`CARGO_DEPS` only apply to the crate they're given for. If another bindings crate
needs the same dependency, list it there too.

See [Rust bindings for C++ libraries](../cpp/index.md) for what the generated
API looks like. Crubit's interop with the `cxx` crate isn't supported in CMake.

## Limitations

The CMake integration has the same [limitations](limits.md) as Crubit's other
build integrations.
