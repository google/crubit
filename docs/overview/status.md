# Supported Features

NOTE: The bug links below, of the form `b/123456`, are for Google-internal
tracking purposes.

This page is a high-level summary of what Crubit does and does not support
today. See the per-feature pages linked from the sidebar for details.

## Types

The following table summarizes the mapping of types between C++ and Rust. Rows
link to more detailed documentation where available. Most of these types are
[layout-compatible](../types/index.md#abi-compatibility): they have the same
in-memory representation in both languages. Primitives and raw pointers are
additionally [ABI-compatible](../types/index.md#abi-compatibility), and
`std::string` and protocol buffers are
[bridged](../types/index.md#abi-compatibility) (converted by value). See
[Types](../types/index.md) for what each of these means in practice.

| Type                                       | C++                        | Rust                      |
| :----------------------------------------- | :------------------------- | :------------------------ |
| **Primitives**                             |                            |                           |
| Integers                                   | `int32_t`, `int64_t`, etc. | `i32`, `i64`, etc.        |
| Floating point                             | `float`, `double`          | `f32`, `f64`              |
| **Pointers & References**                  |                            |                           |
| Raw pointers                               | `T*`, `const T*`           | `*mut T`, `*const T`      |
| References                                 | `const T&`, `T&`           | `&T`, `&mut T`            |
| String slices                              | `rs::StrRef`               | `&str`                    |
| Slices                                     | `rs::SliceRef<T>`          | `&[T]`, `&mut [T]`        |
| **Smart Pointers**                         |                            |                           |
| [Unique pointer](../cpp/std.md#unique_ptr) | `std::unique_ptr<T>`       | `cpp_std::unique_ptr<T>`  |
| [Shared pointer](../cpp/std.md#shared_ptr) | `std::shared_ptr<T>`       | `cpp_std::shared_ptr<T>`  |
| [Rust `Box`](../types/box.md)              | `rs::Box<T>`               | `Box<T>`                  |
| **Containers**                             |                            |                           |
| [C++ vector](../cpp/std.md#vector)         | `std::vector<T>`           | `cpp_std::vector<T>`      |
| [Rust `Vec`](../rust/std.md#vec)           | `rs::Vec<T>`               | `Vec<T>`                  |
| Fixed-size array                           | `std::array<T, N>`, `T[N]` | `[T; N]`                  |
| **Strings**                                |                            |                           |
| [String view](../cpp/std.md#string_view)   | `std::string_view`         | `cpp_std::string_view`    |
| [C++ string](../cpp/std.md#string)         | `std::string`              | `cpp_std::string_wrapper` |
| [Rust `String`](../rust/std.md#string)     | `rs::String`               | `String`                  |
| **Option & Result**                        |                            |                           |
| [C++ optional](../cpp/std.md#optional)     | `std::optional<T>`         | `cpp_std::optional<T>`    |
| [Rust `Option`](../rust/std.md#option)     | `rs::Option<T>`            | `Option<T>`               |
| [Rust `Result`](../rust/std.md#result)     | `rs::Result<T, E>`         | `Result<T, E>`            |
| **Other**                                  |                            |                           |
| User-defined types                         | `struct`, `class`          | `struct`, `enum`, `union` |
| [Tuples](../rust/std.md#tuple)             | `rs::Tuple<T1, T2, ..>`    | `(T1, T2, ..)`            |
| Protocol Buffers                           | C++ proto                  | Rust proto                |
| Status                                     | `absl::Status`             | `status::Status`          |
| StatusOr                                   | `absl::StatusOr<T>`        | `status::StatusOr<T>`     |

Not yet supported: Rust `!` (b/254507801), `()` except as a return type or a
generic argument such as `Result<(), E>` (b/254099023), `std::byte`
(b/213960614), and Rust `i128`/`u128` when calling Rust from C++ (b/254094650;
C++ `__int128` is supported when calling C++ from Rust).

## Rust bindings for C++ libraries

Crubit generates Rust bindings for everyday C++ APIs:

*   Structs, unions, and enums, including
    [non-Rust-movable](../types/non_rust_movable/intro_short.md) (non-trivial)
    types.
*   Functions and methods, including overloaded constructors and assignment
    operators. Other overloads are supported when given distinct Rust names with
    [`CRUBIT_RUST_NAME`](../cpp/customizing.md).
*   `constexpr`/`const` integer, `bool`, `float`, `double`, C array of integer,
    `bool`, `float` or `double`, and `string_view` constants (at namespace scope
    or as [static data members](../cpp/static_data_members.md)), which become
    Rust `const`s; other global variables, which become Rust `static`s.
*   References, with lifetimes inferred by Rust's elision rules or given by
    [explicit lifetime annotations](../cpp/references_and_lifetimes.md).
*   Public inheritance: [inherited methods and
    upcasting](../cpp/classes_and_structs.md#inherited_methods) (`oops::Upcast`
    for `&Derived` and pinned `!Unpin` bases, `oops::RawUpcast` for raw
    pointers, and `oops::VirtualUpcast` for virtual bases).
*   Type aliases, forward-declared types, and concrete class template
    specializations such as `MyTemplate<int>`.
*   Object-like macros which expand to an integral, floating-point, or string
    constant expression, such as `#define FOO 4`, `#define BAR (FOO + kBar)`,
    `#define RATIO 1.5`, or `#define NAME "foo"`, with the `macro_constants`
    feature. They are bound as `macro_rules!`, so `FOO` is used as `FOO!()`.
    *   String macros (ordinary or UTF-8 string literals) expand to a string
        literal (`&'static str`), or to a byte string literal
        (`&'static [u8; N]`) if the string isn't valid UTF-8.
    *   If the macro (or a macro that it refers to) contains a literal with a
        suffix (e.g. `42u`, `1L`, or `2.5f`), a `u'x'` or `U'x'` character
        literal, or a cast (e.g. `(uint32_t)1` or `static_cast<short>(7)`),
        `FOO!()` has the type of the C++ constant (preserving typedefs, so
        `uint32_t` becomes `u32`), e.g. `u32`, `::ffi_11::c_uint`, or `f32`.
        Infinite values (e.g. `__builtin_inf()`) are always typed, e.g.
        `f64::INFINITY`.
    *   Otherwise, `FOO!()` is an untyped literal, which can be used as any
        integer (or, for floating-point macros, any floating-point) type, e.g.
        as an `i64` or `usize`, or as an array length. Values that don't fit the
        type are silently truncated, because rustc doesn't report overflowing
        literals from another crate's macros. To use it as an `ffi_11` type
        which isn't a primitive type (e.g. `c_char`, or `c_longlong` on Linux),
        convert it, e.g. with `ffi_11::new_c_longlong(FOO!())`.
    *   Other macros of the target (e.g. function-like macros, or macros that
        aren't constant expressions) are reported in the generated bindings,
        e.g. as ``error: macro `FOO` could not be bound``, followed by the
        reason. Include guards aren't reported.

Not yet supported: downcasting (b/216195042), automatic overload resolution
(b/213280424), virtual dispatch and overriding C++ methods from Rust
(b/313733992), checking that C++ code actually honors the elided or annotated
lifetimes, C++ templates with generic (non-concrete) type parameters (see
[Generics and Templates](limits.md#generics)), non-type `using` aliases,
constants of class or pointer type, `long double` constants, and macros other
than constants.

## C++ bindings for Rust libraries

Crubit generates C++ bindings for everyday Rust APIs:

*   Structs, `repr(C)` unions, and [enums](../rust/enums.md), which become C++
    `struct`s by default or C++ `enum`s with
    [`#[cpp_enum]`](../rust/cpp_enums.md). Other user-defined types get opaque
    bindings that can be passed around but not inspected from C++.
*   Functions, methods, and trait methods, along with associated types and
    constants.
*   Type aliases, `use` declarations, and simple `const`
    constants.

> [!NOTE]
> Well-known traits are mapped to their idiomatic C++ equivalents
> rather than exposed as plain methods: `Clone`, `Copy`, `Default`, and `Drop`
> become the special member functions; `PartialEq`, `PartialOrd`/`Ord`,
> `Index`/`IndexMut`, and the arithmetic and bitwise traits become operator
> overloads; `Hash` becomes `AbslHashValue`/`std::hash`; `Display` becomes
> `operator<<`; and `IntoIterator` becomes `begin`/`end`. See
> [Traits](../rust/traits.md).

Unreleased (behind feature flags): generic types (`generics`), and richer
bindings for non-`repr(C)` unions.

Not yet supported: `dyn Trait` objects, defining C++ abstractions from Rust
(inheriting from or defining a C++ base class), statics and complex `const`
constants, and macros.

## Usage outside of Google

Today:

*   **[Bazel](bazel.md):** `cpp_api_from_rust` and `rust_api_from_cpp` via the
    `rules_crubit` module.
*   **[CMake](cmake.md):** `cpp_api_from_rust` via Corrosion.
*   **[Cargo](build_systems.md#other-build-systems):** `cargo cpp_api_from_rust`
    builds a Cargo package and emits a C++ header and static library.

See [Build System Integrations](build_systems.md) for details.

Planned:

*   `rust_api_from_cpp` in CMake and Cargo builds (b/539627008).
*   Prebuilt Crubit binaries that work with public Clang and Rust releases, so
    that you don't need to build Crubit yourself against a matching toolchain.
