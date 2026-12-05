# Bazel

Crubit is a Bazel module named `rules_crubit`. It provides both directions of
bindings:

*   [`cpp_api_from_rust`](../rust/index.md) generates a C++ library from a
    `rust_library`. Load it from `@rules_crubit//bazel:cpp_api_from_rust.bzl`.
*   [`rust_api_from_cpp`](../cpp/index.md) generates a Rust library from a
    `cc_library`. Load it from `@rules_crubit//bazel:rust_api_from_cpp.bzl`.

The
[`examples/build_systems/bazel`](https://github.com/google/crubit/tree/main/examples/build_systems/bazel)
project is the reference setup. You can see Crubit in action by running:

```sh
git clone https://github.com/google/crubit.git
cd crubit/examples/build_systems/bazel
bazelisk run //:main
bazelisk run //:rust_main
```

## Set up your module

Add `rules_crubit` to your `MODULE.bazel`, together with the Rust and LLVM
toolchains. The example project's `MODULE.bazel` shows the exact versions that
Crubit is tested with:

```live-snippet
cs/file:examples/build_systems/bazel/MODULE.bazel
```

The example uses `local_path_override` because it lives inside the Crubit
repository. In your own project, use `git_override` instead, and pin a commit
(for example, the one the
[`latest`](https://github.com/google/crubit/tree/latest) tag points to):

<!-- TODO(b/574677342): Publish rules_crubit to BCR and remove git_override. -->

```python
git_override(
    module_name = "rules_crubit",
    remote = "https://github.com/google/crubit.git",
    commit = "<commit SHA>",
)
```

`crubit_toolchains.configure` configures the Rust and LLVM toolchains for the
build. See [Toolchain requirements](build_systems.md#toolchain-requirements) for
the versions that work.

Also copy the example's
[`.bazelrc`](https://github.com/google/crubit/blob/main/examples/build_systems/bazel/.bazelrc).
It sets the Rust channel and the C++20 and Clang flags that Crubit expects.

## C++ bindings for a Rust library {#cpp_api_from_rust}

Add a `cpp_api_from_rust` target for your `rust_library`, and depend on that
target from C++:

```live-snippet
cs/file:examples/build_systems/bazel/BUILD.bazel symbol:\bmain\b|\blib\b|\blib_cc_api\b
```

The header name is the Rust target's name with `.h` appended, and the
namespace is the target name:

```live-snippet
cs/file:examples/build_systems/bazel/main.cpp
```

See [C++ bindings for Rust libraries](../rust/index.md) for what the generated
API looks like, and how to customize it.

## Rust bindings for a C++ library {#rust_api_from_cpp}

Add a `rust_api_from_cpp` target pointing at a `cc_library` (either your own or
an unmodified third-party dependency), and depend on it from Rust. Supported
Crubit features are enabled by default in Bazel; you only need to attach the
generated `<name>.hint` target to `cc_library.aspect_hints` when customizing
bindings (for example, to pass `srcs`, `crubit_features`, or `types_only`):

```live-snippet
cs/file:examples/build_systems/bazel/BUILD.bazel symbol:\bcpp_lib\b|\bcpp_lib_rs_api\b|\babsl_time_rs_api\b|\bre2_rs_api\b|\brust_main\b
```

The Rust crate name matches the C++ target's name (`cpp_lib`, `time`, `re2`):

```live-snippet
cs/file:examples/build_systems/bazel/main.rs
```

See [Rust bindings for C++ libraries](../cpp/index.md) for what the generated
API looks like, and how to customize it.
