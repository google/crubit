# Rust bindings for C++ references and lifetimes

Rust references have lifetimes, which let the Rust compiler check that a
reference doesn't outlive the value it refers to. C++ references don't have
lifetimes. To generate Rust bindings for C++ functions and methods that take or
return C++ references (`T&` or `const T&`), Crubit needs to know their
lifetimes. Crubit gets them from:

*   [Rust's lifetime elision rules](#elision), or
*   [Explicit lifetime annotations](#explicit) in the C++ code.

This page also explains what happens if lifetime elision [doesn't
apply](#elision_fails) or [gives wrong lifetimes](#elision_wrong), and describes
the [`CRef` and `CMut` types](#cref_and_cmut) that Crubit uses for references
returned from C++.

NOTE: C++ pointers don't have lifetimes in the generated bindings. They map to
Rust raw pointers. See [Pointer types](../types/pointer.md).

## Lifetime elision {#elision}

Crubit applies [Rust's lifetime elision
rules](https://doc.rust-lang.org/reference/lifetime-elision.html) to C++
references. For example, given the following C++ header:

```live-snippet
cs/file:examples/cpp/references_and_lifetimes/example.h class:Counter
```

Crubit will generate the following bindings (notice the inferred `'__this`
lifetime):

```live-snippet
cs/file:examples/cpp/references_and_lifetimes/example_generated.rs content:"(?m)impl Counter.*?(^$|^    \})"
```

Reference parameters become Rust references, and each of them gets its own
lifetime (e.g. see `'x` below):

```live-snippet
cs/file:examples/cpp/references_and_lifetimes/example_generated.rs function:\bAddOne\b
```

## When lifetime elision doesn't apply {#elision_fails}

Lifetime elision doesn't apply to some functions. For example, in Rust, `fn
smaller(x: &i32, y: &i32) -> &i32` doesn't compile (error `E0106`), because the
result can refer to `x` or to `y`. See also ["Generic Lifetimes in
Functions"](https://doc.rust-lang.org/book/ch10-03-lifetime-syntax.html#generic-lifetimes-in-functions)
in the Rust Book.

For such C++ functions, Crubit generates bindings that return a raw pointer
instead of a reference. For example, given the following C++ function:

```live-snippet
cs/file:examples/cpp/references_and_lifetimes/example.h function:\bSmaller\b
```

Crubit will generate the following bindings:

```live-snippet
cs/file:examples/cpp/references_and_lifetimes/example_generated.rs function:\bSmaller\b
```

Rust code needs `unsafe` to dereference the returned pointer. To bind the result
as a reference, add [explicit lifetime annotations](#explicit) to the C++
function.

## Explicit lifetime annotations {#explicit}

C++ code can use explicit lifetime annotations (e.g. `$a`) to specify lifetimes
that lifetime elision can't infer. For example, given the following C++
function:

```live-snippet
cs/file:examples/cpp/references_and_lifetimes/example.h content:^inline\ const\ int&\ \$a\ SmallerWithLifetimes.*?^\}
```

Crubit will generate the following bindings:

```live-snippet
cs/file:examples/cpp/references_and_lifetimes/example_generated.rs function:SmallerWithLifetimes
```

Notes:

*   The `$a`, `$b`, etc. macros come from
    `"support/lifetime_annotations.h"` (BUILD target
    `//support:lifetime_annotations`).
*   `$a` annotates the lifetime of the reference or view type that precedes it
    (or use `$(name)` for arbitrary lifetime names).
*   In a method, `$a` after the parameter list (and after `const`, if present)
    annotates the lifetime of `this`. See [the example below](#elision_wrong).
*   `$static` annotates a `'static` lifetime.
*   `$lifetime_param("a")` (or `$lifetime_params("a", "b")`) on a `struct` or
    `class` declaration gives the generated Rust struct explicit lifetime
    parameters (`pub struct Foo<'a>`). See
    [Lifetime parameters on structs and classes](#struct_lifetimes) below.

### Lifetime parameters on structs and classes {#struct_lifetimes}

By default, a C++ `struct` or `class` does not get a lifetime parameter in Rust,
so view types in fields (such as `absl::string_view` or `std::string_view`) are
bound without a lifetime as `cpp_std::raw_string_view`.

To give a C++ `struct` or `class` a lifetime parameter in Rust, include
`"support/lifetime_annotations.h"` (from
`//support:lifetime_annotations`) and annotate the type with
`$lifetime_param("a")` (or `$lifetime_params("a", "b")` for multiple lifetime
parameters). You can then reference `$a` on fields, constructors, and methods:

```c++
#include "third_party/absl/strings/string_view.h"
#include "support/lifetime_annotations.h"

struct $lifetime_param("a") Foo {
  absl::string_view $a s;
};
```

See [`absl::SourceLocation`](/third_party/absl/types/source_location.h) for a
real-world example.

See [Lifetime Annotations for C++](../design/lifetime_annotations_cpp.md) for
more details and design discussions.

## When lifetime elision gives wrong lifetimes {#elision_wrong}

Lifetime elision is a good default for most C++ APIs, but neither the C++
compiler nor Crubit checks that the lifetimes match what the C++ code does. For
example, given the following C++ struct:

```live-snippet
cs/file:examples/cpp/references_and_lifetimes/example.h class:Number
```

Crubit will generate the following bindings:

```live-snippet
cs/file:examples/cpp/references_and_lifetimes/example_generated.rs content:"(?m)impl Number.*?(^$|^    \})"
```

Lifetime elision ties the result of `GetLarger` only to `self`. This is wrong,
because the result can refer to `other`. Rust code can keep the result after
`other` is dropped, and then the result is a dangling reference. This can cause
undefined behavior.

`GetLargerWithLifetimes` uses explicit lifetime annotations to tie the result to
both `self` and `other`. If lifetime elision gives wrong lifetimes, then please
add explicit lifetime annotations to the C++ API.

### Functions that keep a borrowed parameter {#elision_retained}

The lifetime of a parameter is also a promise about how long the function keeps
a pointer to it. An elided parameter lifetime (including the lifetime of `this`)
ends when the call returns, or when any returned borrow from it is dropped. So
the bindings are sound only if the function doesn't keep the reference, or a
pointer derived from it, past that point: for example in a global variable, a
static data member, a function-local `static`, or a `thread_local` variable.
Crubit doesn't check this. The same applies to parameters of view types that
have a lifetime in Rust, such as `std::string_view`.

For example, if `void SetName(std::string_view name)` stores `name.data()` in a
global variable, then Crubit still binds `SetName` as a safe function. Rust code
can drop the string after the call, while C++ still holds a pointer to it.
Reading through that pointer is undefined behavior.

If a C++ function keeps a borrowed parameter after it returns, then please do
one of the following:

*   Annotate the parameter with the lifetime that the function needs (e.g.
    `$static`, if the function keeps the pointer indefinitely).
*   Mark the function as [`CRUBIT_UNSAFE`](functions.md#unsafe) (from
    `"support/annotations.h"`), and document what the callers
    must guarantee.

### `const` methods that invalidate results {#const_invalidation}

With `assume_lifetimes` (on by default under
`//features:supported`), a result that borrows an object,
such as the result of a `const` method, is tied to the object as Rust lifetime
elision would tie it. Rust code can keep the result while it calls any function
that doesn't need a mutable reference to the object, for example a `const`
method (bound as `&self`) or a function that takes the object by `const`
reference. Crubit assumes that such calls don't break the result. What that
means depends on how the result is bound:

*   A view (e.g. `std::string_view`), or a result bound as a Rust reference:
    safe Rust can read through it, so nothing may free or modify what it
    points to while it is in use.
*   A returned `const T&`, bound as a [`CRef`](#cref_and_cmut) handle: safe
    Rust can't read through it, but where it can be passed to C++ or have
    methods called on it, those read the object. So nothing may free or move
    the object; modifying it is fine.

Some classes break this. For example, `std::string_view Entry() const` may
point into `mutable std::string entry_`, which `void Refresh() const` replaces.
If a class breaks this, then please do one of the following:

*   Return a copy instead.
*   Mark the returning or the invalidating method
    [`CRUBIT_UNSAFE`](functions.md#unsafe), so that its binding becomes an
    `unsafe fn`. `CRUBIT_UNSAFE` works on named functions and `operator()`
    only; for another operator, return a copy or mark it
    `CRUBIT_DO_NOT_BIND`.
*   Annotate the result with `$unknown` (from
    `"support/lifetime_annotations.h"`): a reference result
    becomes a raw pointer, and a `std::string_view` result becomes a
    `raw_string_view`. Safe Rust can't read through either.
*   As a last resort, add `//features:no_assume_lifetimes`
    to the target's `aspect_hints`.

`CRUBIT_THREAD_SAFE` types make the same promise for all their methods (see
its documentation in annotations.h).

## `CRef` and `CMut` {#cref_and_cmut}

C++ references returned from C++ functions and methods become `CRef<'a, T>` (for
`const T&`) or `CMut<'a, T>` (for `T&`). `CRef` and `CMut` are defined in the
`cref` crate (`//support:cref`).

Crubit uses `CRef` and `CMut` (rather than Rust references) to accurately
represent that C++ references don't offer the same guarantees as Rust
references. For example:

*   A Rust shared reference (`&T`) promises that nothing mutates the value while
    the reference is in use. On the other hand, `const T&` in C++ allows
    mutating the referenced value (e.g. through a `mutable` field, or through a
    `const_cast` if the referenced object itself is not `const`).
*   A Rust mutable reference (`&mut T`) promises that the reference is the only
    way to access the value while it is in use. On the other hand, C++ allows
    multiple `T&` (and/or `const T&`) to co-exist.

See the documentation of the `cref` crate for more details.

### Methods {#cref_and_cmut_methods}

Today Crubit binds `this` as `&self` or `&mut self` (rather than as `self:
CRef<Self>` or `self: CMut<Self>`).

Future Rust language features may make `CRef` and `CMut` more ergonomic to use
as method receivers (see [arbitrary self
types](https://rust-lang.github.io/rfcs/3519-arbitrary-self-types-v2.html) and
[autoref](https://rust-lang.github.io/beyond-refs/autoref.html) in the ["Beyond
Rust References"](https://rust-lang.github.io/beyond-refs/) initiative). Once
that happens, Crubit may start binding `this` as `CRef<Self>` or `CMut<Self>`
(at least for inherent methods - trait methods may still require `&self` or
`&mut self`).
