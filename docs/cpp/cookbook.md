# C++ Bindings Cookbook

This document presents a collection of techniques for creating Rust bindings for
C++ libraries.

These techniques are often *workarounds* for gaps in what Crubit can do. Expect
the recommended practices to evolve over time, as Crubit's capabilities expand!

> BEST PRACTICE: The tips below describe deviations from typical C++ style. (If
> typical C++ style worked, you wouldn't need a cookbook.) When you deviate from
> typical C++ style, **document why**, and try to keep changes limited in scope,
> close to the interop boundary.
>
> If possible, solve the same problem while staying within more typical C++
> style. For example: you may be able to [add
> `CRUBIT_UNSAFE_BITWISE_RELOCATABLE`](#bitwise_relocatable) to a type you
> control, instead of [boxing the type in a pointer](#boxing).

## Making types Rust-movable {#rust_movable}

As described in crubit.rs/cpp/classes_and_structs#rust_movable, types have a
more pleasant API when they are Rust-movable.

This can happen for a couple of easily fixable reasons, described in
subsections:

*   The type defines a destructor or move constructor. If it is in-principle
    still Rust-movable, and these functions do not care about the address of the
    object in memory, then the type can be [annotated with
    `CRUBIT_UNSAFE_BITWISE_RELOCATABLE`](#bitwise_relocatable).
*   The type has a field which is not Rust-movable. In that case, the field can
    be [boxed in a pointer](#boxing).

There are *other* reasons a type can become non-Rust-movable, which do not have
these easy fixes described below. For example, virtual methods, or
non-Rust-movable base classes. For those, your only option is the hard option of
more radically restructuring your code to avoid those patterns.

### `CRUBIT_UNSAFE_BITWISE_RELOCATABLE` {#bitwise_relocatable}

crubit.rs/cpp/cookbook#bitwise_relocatable

One of the ways a type can become non-Rust-movable is if it has a user-provided
move constructor or destructor. In that case, Crubit will assume that it cannot
be trivially relocated, **unless** it is annotated with
`CRUBIT_UNSAFE_BITWISE_RELOCATABLE` (from `support/annotations.h`). Previously,
[`ABSL_ATTRIBUTE_TRIVIAL_ABI`](https://github.com/abseil/abseil-cpp/blob/master/absl/base/attributes.h#:~:text=ABSL_ATTRIBUTE_TRIVIAL_ABI)
was recommended for this, but `trivial_abi` alters the C++ calling-convention
ABI and may not make a type Rust-movable when any of its members is not
bitwise-relocatable. New code should use `CRUBIT_UNSAFE_BITWISE_RELOCATABLE`
instead.

```c++ {.bad}
struct LogWhenDestroyed {
  ~LogWhenDestroyed() {
    std::cerr << "I was destroyed!\n";
  }
};
```

```c++ {.good}
struct CRUBIT_UNSAFE_BITWISE_RELOCATABLE LogWhenDestroyed {
  ~LogWhenDestroyed() {
    std::cerr << "I was destroyed!\n";
  }
};
```

> WARNING: Only use `CRUBIT_UNSAFE_BITWISE_RELOCATABLE` if changing the location
> of an object in memory via `memcpy` (without running the destructor on the old
> location) is safe. In particular, if the object is self-referential, using
> `CRUBIT_UNSAFE_BITWISE_RELOCATABLE` will result in Undefined Behavior (UB).
>
> ```c++ {.bad}
> class SelfReferential {
>  public:
>   SelfReferential(const SelfReferential& other) : x(other.x), x_ptr(&x) {}
>  private:
>   int x = 0;
>   int* x_ptr = &x;
> };
> ```
>
> Types like this, if Rust-moved, will contain invalid pointers. Carefully
> review any code adding `CRUBIT_UNSAFE_BITWISE_RELOCATABLE`.

### Boxing in a pointer {#boxing}

crubit.rs/cpp/cookbook#boxing

One of the ways a type can become non-Rust-movable is if it has a field, where
the type of that field is not Rust-movable. There is no way to override this:
there is nothing a type can do to make itself Rust-movable if one subobject is
not.

For example, consider a field like `std::string name;`. `std::string` defines a
custom destructor and copy / move constructor/assignment operator, in order to
correctly manage owned heap memory for the string. Because of this, it also is
not Rust-movable. And, at the time of writing, `std::string` currently cannot
use `ABSL_ATTRIBUTE_TRIVIAL_ABI` in any STL implementation. In the case of
libstdc++, for example, `std::string` contains a self-referential pointer: when
the string is small enough, the `data()` pointer refers to the inside of the
string. Rust-moving it would cause the pointer to refer back to the *old*
object, which would cause undefined behavior.

If a struct or class contains a `std::string` as a subobject by value, or any
other non-Rust-movable object, then that struct or class is itself also not
Rust-movable. (If you somehow were able to Rust-move the parent object, this
would also Rust-move the `string`, causing the very same issues.)

Instead, what you can do is change the type of the field, so that it doesn't
contain the problematic type *by value*. Instead, it can hold the
non-Rust-movable type by pointer.

BEST PRACTICE: Except where necessary for better Rust interop, this is **not**
good C++ style. When you use this trick, document why, and try to limit it to
types close to the interop boundary. If possible, instead of boxing `T`, make
`T` itself rust-movable. (This is not easy for standard library types, but if
the type is under your control, it *may* be as easy as adding
`CRUBIT_UNSAFE_BITWISE_RELOCATABLE`.)

#### `unique_ptr` {#unique_ptr}

NOTE: The following is non-portable, and only works in libc++ with the unstable
ABI. If you aren't sure about whether you are using the unstable ABI, it is likely that you are not, but you might want to check in with your local toolchain maintainer.

If you tightly control your dependencies, you might be using libc++'s unstable
ABI. The unstable ABI, among other things, makes `unique_ptr<T>` (and
`shared_ptr<T>`) Rust-movable. In fact, it is Rust-movable even if `T` itself is
not.

This means that if a particular field is making its parent type
non-Rust-movable, one fix is to wrap it in a `unique_ptr`:

```c++ {.bad}
struct Person {
  std::string name;
  int age;
};
```

```c++ {.good}
struct Person {
  // boxed to make Person rust-movable: crubit.rs/cpp/cookbook#boxing
  std::unique_ptr<std::string> name;
  int age;
};
```

#### Raw pointers {#raw_ptr}

BEST PRACTICE: This should only be used in codebases that do not use a
Rust-movable `unique_ptr` or `unique_ptr` equivalent. Consider wrapping this in
a `CRUBIT_UNSAFE_BITWISE_RELOCATABLE` type which resembles `unique_ptr`,
instead.

<section class="zippy" markdown="1">

When not using libc++'s unstable ABI, the most straightforward way to make a
field Rust-movable is to instead use a **raw** pointer, and delete it in the
destructor (as if it were held by a `unique_ptr`).

```c++ {.bad}
struct Person {
  std::string name;
  int age;
};
```

```c++ {.good}
struct CRUBIT_UNSAFE_BITWISE_RELOCATABLE Person {
  // Owned, boxed to make Person rust-movable: crubit.rs/cpp/cookbook#boxing
  std::string* name;
  int age;

  ~Person() {
    delete name;
  }
};
```

(Note the use of `CRUBIT_UNSAFE_BITWISE_RELOCATABLE` from
`support/annotations.h`: because we added a destructor, we
also need `CRUBIT_UNSAFE_BITWISE_RELOCATABLE` to indicate that the destructor
does not care about the address of `Person`.)

</section>

## Renaming functions for Rust {#renaming}

crubit.rs/cpp/cookbook#renaming

Overloaded functions cannot be called from Rust (yet: b/213280424). To make them
available anyway, you can use the `CRUBIT_RUST_NAME` attribute macro to specify
a unique Rust name for each overload:

```c++ {.bad}
void Foo(int x);
void Foo(float x);
```

```c++ {.good}
#include "support/annotations.h"

CRUBIT_RUST_NAME("FooInt")
void Foo(int x);
CRUBIT_RUST_NAME("FooFloat")
void Foo(float x);
```

## Thread-safety {#thread_safety}

WARNING: Thread-safety in interop is subtle. Ensure you understand the
implications before exposing mutating methods to Rust.

In C++, `const` vs. non-`const` methods express logical mutability, whereas in
Rust `&T` vs. `&mut T` express **shared** vs. **exclusive** aliasing:

*   Calling methods concurrently from multiple threads in Rust must go through a
    shared reference `&T` (requiring `T: Sync`), because `&mut T` requires
    exclusive access and cannot be aliased.
*   Mutating bytes behind `&T` in Rust is Undefined Behavior unless those bytes
    are inside an `UnsafeCell` (or `std::cell::Cell`) and any concurrent access
    is synchronized.

SUMMARY: Annotate thread-compatible C++ types that aren't inferred `Send + Sync`
with `CRUBIT_THREAD_COMPATIBLE`. Annotate internally synchronized, thread-safe
C++ types with `CRUBIT_THREAD_SAFE`, which also wraps the type in `UnsafeCell`
and allows non-const methods to be called via shared references (`&self`).

### `CRUBIT_THREAD_COMPATIBLE` {#crubit_thread_compatible}

WARNING: This is an unsafe operation. Crubit cannot verify that a C++ type is
thread-compatible.

A **thread-compatible** C++ type allows concurrent `const` reads, while mutation
requires external synchronization. This matches Rust's standard `Send + Sync`
contract, where `const` methods take `&self` and non-`const` methods require
exclusive access (`&mut self` or `Pin<&mut self>`).

For simple structs whose subobjects are all public fields of `Send + Sync`
types, Crubit lets `rustc` infer `Send` and `Sync` automatically. However, if a
type has private fields, base classes, virtual methods, or raw pointer / opaque
fields, Crubit emits `impl !Send` and `impl !Sync`. Annotate such a type with
`CRUBIT_THREAD_COMPATIBLE` to implement `Send + Sync`:

```c++
#include "support/annotations.h"

class CRUBIT_THREAD_COMPATIBLE Counter {
 public:
  void Increment() { ++count_; }      // Bound as `fn Increment(&mut self)`.
  int Get() const { return count_; }  // Bound as `fn Get(&self) -> i32`.
 private:
  int count_ = 0;
};
```

By adding `CRUBIT_THREAD_COMPATIBLE`, you promise that:

*   Values of the type can be transferred to and destroyed on any thread
    (`Send`: no thread-local state, held locks, or unsynchronized aliased
    state).
*   Concurrent `const` method calls (including any that mutate `mutable`
    members) are safe without external synchronization (`Sync`).

For types that are only `Send` or only `Sync`, use `CRUBIT_UNSAFE_IMPL("Send")`
or `CRUBIT_UNSAFE_IMPL("Sync")`. For thread-affine types where default inference
would be unsound, opt out with `CRUBIT_TRAIT_DERIVE("!Send", "!Sync")`.

### `CRUBIT_THREAD_SAFE` {#crubit_thread_safe}

WARNING: This is an unsafe operation. Only use this annotation on thread-safe
types which are never created as `const`, or else which mark all fields that can
be mutated as `mutable`, even if those fields can only be mutated from a
non-const method. The type's functions must also follow the [rules for
references and views](#thread_safe_views).

To make a C++ class that internally synchronizes access (e.g., using mutexes or
atomics) safe to use concurrently in Rust, annotate its definition with
`CRUBIT_THREAD_SAFE`:

```c++
#include "support/annotations.h"

class CRUBIT_THREAD_SAFE ThreadSafeCounter {
 public:
  void Increment();      // Can be called via `&self` in Rust.
  int Get() const;       // Can be called via `&self` in Rust.
 private:
   mutable std::atomic<int> counter_;
};
```

This annotation tells Crubit to:

1.  **Implement `Send` and `Sync`** for the type in Rust.
2.  **Wrap the Rust representation in `UnsafeCell`**, which permits shared
    mutation without undefined behavior in Rust.
3.  **Expose non-const C++ methods as taking `&self`** (shared reference)
    instead of `&mut self` or raw pointers.

This allows Rust callers to use the type concurrently across threads using
standard shared references.

Because `CRUBIT_THREAD_SAFE` makes the type internally mutable in Rust, the type
must either also be internally mutable in C++, by making all mutated fields
`mutable`, or else it must never be stored as a `const` object.

To help prevent accidentally passing in references to C++ objects with `const`
storage when calling back into Rust, Crubit automatically annotates generated
Rust bindings for `CRUBIT_THREAD_SAFE` types with a Rust-side attribute
(`#[crubit_annotate::cpp_thread_safe]`). When generating C++ bindings from Rust
(`cc_bindings_from_rs`) for functions that accept or return shared references
(`&MyThreadSafeType`) to these types, Crubit generates non-const references in
C++ (`MyThreadSafeType&` instead of `const MyThreadSafeType&`). This prevents
C++ callers from passing immutable `const` objects into Rust functions that
might internally mutate them through a shared reference.

#### Functions that return references or views {#thread_safe_views}

`CRUBIT_THREAD_SAFE` also makes a promise about what the type's functions
return.

For an ordinary type, Rust's borrow checker keeps a view valid. A method that
mutates the object takes `&mut self`, so Rust won't let you call it while a
result that borrows the object is still in use. For a `CRUBIT_THREAD_SAFE` type,
every method takes `&self`. So without `CRUBIT_UNSAFE` on `Label()` (as in the
example below), safe Rust can call a mutating method while it still holds a view
from an earlier call:

```rust
let label = counter.Label();  // A view of the label string.
counter.SetLabel(new_label);  // Compiles: both take `&self`. Frees the string.
use_label(label);             // Use-after-free.
```

Locking a mutex in both functions doesn't prevent this. `Label()` releases the
lock when it returns, but the caller still holds the view.

So, by adding the annotation, you promise that any of the type's functions is
safe to call through a shared reference while results of earlier calls are still
in use. The type's functions are its member functions, its friends, and the free
functions declared in its headers. In particular:

*   No function returns a reference or view into state that another function can
    free or reassign. A view into state that is set at construction and never
    changes is fine.
*   No function requires exclusive access to the object, such as a `Reset()`
    documented as "call only when idle".

Crubit doesn't check this promise. It binds these functions as safe. Rust's own
types with interior mutability follow the same rule: a `Mutex<String>` hands out
a guard, not a bare `&str`.

If a function breaks the promise, do one of these:

*   Return a copy instead of a view (`std::string Label() const`). This is
    usually the simplest fix.
*   Mark the function `CRUBIT_UNSAFE`, and say in a comment what Rust callers
    must ensure. You can mark either the function that returns the view or the
    function that invalidates it.
*   Remove `CRUBIT_THREAD_SAFE`. A type whose functions can't be called in any
    order from any thread is thread-compatible, not thread-safe.

`CRUBIT_UNSAFE` works on named functions and on `operator()`. Crubit can't bind
other operators, conversion operators or constructors as `unsafe`, so mark those
`CRUBIT_DO_NOT_BIND`.

```c++
class CRUBIT_THREAD_SAFE LabeledCounter {
 public:
  void Increment();
  int Get() const;  // Fine: returns a value.
  // `SetLabel` frees the string that this view points to, so Rust callers
  // must not call `SetLabel` while they still use the view.
  CRUBIT_UNSAFE std::string_view Label() const;
  void SetLabel(std::string label);
 private:
  mutable std::atomic<int> count_;
  mutable absl::Mutex mu_;
  mutable std::string label_ ABSL_GUARDED_BY(mu_);
};
```

Crubit doesn't check these related cases either:

*   **Functions declared in other headers.** The promise can't cover them, but
    Crubit binds them as safe too. If such a function returns a view into the
    object's state that can be invalidated, mark it `CRUBIT_UNSAFE`.
*   **Constructors.** A constructor of any type that takes the object by
    reference and keeps a view into its state has the same problem as a function
    that returns that view. Mark it `CRUBIT_DO_NOT_BIND`. Keeping a reference to
    the object itself is fine.
*   **Types with lifetime parameters (`$lifetime_param`).** A result annotated
    with one of the type's lifetimes must point into the outside storage that
    the lifetime names. It must not point into storage that the object owns and
    can free.

### Manual Approach (Legacy) {#manual_thread_safety}

<section class="zippy" markdown="1">

Before `CRUBIT_THREAD_SAFE` was available, or if you want the C++ compiler to
check that `const` methods only modify `mutable` fields (or want per-field
`std::cell::Cell` granularity instead of an opaque `UnsafeCell` struct), you can
expose a thread-safe `const` method manually:

1.  Ensure the class is genuinely thread-safe and mark it
    `CRUBIT_THREAD_COMPATIBLE`.
2.  Mark the mutated fields `mutable` (even if C++ callers normally invoke a
    non-`const` method), so that mutation behind `&self` in Rust does not cause
    UB in either C++ or Rust.
3.  Expose a `const` method (or wrap it in C++) so Crubit generates `&self` in
    Rust.

Public `mutable` fields and opaque byte blobs on non-`Copy` types are wrapped in
`std::cell::Cell` by Crubit.

Example of manual wrapping for a thread-safe counter:

```c++
#include <atomic>

#include "support/annotations.h"

class CRUBIT_THREAD_COMPATIBLE ThreadSafeFakeClock {
 public:
  CRUBIT_RUST_NAME("advance_mut")
  void Advance(int n) {
    InternalDoNotUseForRustOnlyAdvance(n);
  }

  CRUBIT_RUST_NAME("advance")
  void InternalDoNotUseForRustOnlyAdvance(int n) const {
    mytime_.fetch_add(n, std::memory_order_relaxed);
  }
 private:
  // Mutable for Rust; atomic so concurrent `&self` calls do not data-race.
  mutable std::atomic<int> mytime_{0};
};
```

</section>

## Behavior objects and dependency-injected interfaces {#behavior_objects}

C++ server code frequently defines an abstract interface (a "behavior object")
and passes ownership or shared ownership via `std::shared_ptr<Interface>` or
`std::unique_ptr<Interface>`, including across C++ -\> Rust -\> C++ boundaries:

```c++
#include <memory>

#include "third_party/absl/base/nullability.h"
#include "support/annotations.h"

// Thread-safe interface: implementations must allow concurrent calls.
class CRUBIT_THREAD_SAFE ThingDoer {
 public:
  virtual ~ThingDoer() = default;
  virtual int DoThing() = 0;
};
```

Even though Crubit infers `Send` and `Sync` for simple structs of public fields,
classes with virtual methods contain a vtable pointer (an unrepresented
subobject), so Crubit emits `impl !Send` and `impl !Sync` for them unless
explicitly annotated. Choose the pattern below based on how the interface is
synchronized and whether you control its definition:

### 1\. Thread-safe interfaces you control (recommended)

Annotate the interface class with `CRUBIT_THREAD_SAFE` (as in `ThingDoer`
above). This works for abstract classes with virtual destructors and pure
virtual methods:

*   It generates `unsafe impl Send` and `unsafe impl Sync` for `ThingDoer` (so
    `cpp_std::shared_ptr<ThingDoer>` and
    `cpp_std::virtual_unique_ptr<ThingDoer>` are also `Send + Sync`).
*   It wraps the Rust representation in `UnsafeCell` and binds non-`const`
    virtual methods as taking `&self`, allowing Rust to call
    `thing_doer.DoThing()` directly on a `cpp_std::shared_ptr<ThingDoer>` (which
    only implements `Deref<Target = ThingDoer>`, not `DerefMut`).
*   Remember the `CRUBIT_THREAD_SAFE` requirement: concrete subclasses must mark
    any mutated fields `mutable` or never be created as top-level `const`
    objects in C++.

Use `absl_nonnull` (or `ABSL_POINTERS_DEFAULT_NONNULL`) on smart-pointer
parameters and fields so C++ `absl_nonnull std::shared_ptr<ThingDoer>` maps
directly to `cpp_std::shared_ptr<ThingDoer>` (and
`absl_nonnull std::unique_ptr<ThingDoer>` maps to
`cpp_std::virtual_unique_ptr<ThingDoer>`) instead of `cpp_std::Nullable<...>`.
Both `cpp_std::shared_ptr<T>` and `cpp_std::virtual_unique_ptr<T>` also
round-trip through `cpp_api_from_rust` (`cc_bindings_from_rs`) back to C++ as
`std::shared_ptr<T>` and `std::unique_ptr<T>`.

### 2\. Non-thread-safe, exclusively owned interfaces

If the interface is **not** thread-safe (cannot safely receive concurrent
`&self` calls), do **not** mark it `CRUBIT_THREAD_SAFE`. Instead:

*   Pass exclusive ownership via `std::unique_ptr<ThingDoer>`, which binds as
    `cpp_std::virtual_unique_ptr<ThingDoer>` because of the virtual destructor.
*   Call non-`const` methods through `Pin<&mut ThingDoer>` (for example via
    `ptr.as_pin()` or `into_pin_box()`).
*   If `virtual_unique_ptr<ThingDoer>` must be sent across threads (for example,
    across `.await` points) and implementations are not thread-hostile, annotate
    the interface with `CRUBIT_UNSAFE_IMPL("Send")`.

### 3\. Interfaces you cannot modify

If you cannot add `CRUBIT_THREAD_SAFE` to the C++ interface itself (or if a
non-thread-safe interface is synchronized externally):

*   **Preferred:** Write a thin `CRUBIT_THREAD_SAFE` (or
    `CRUBIT_THREAD_COMPATIBLE`) C++ wrapper class at the interop boundary that
    holds the `std::shared_ptr<ThingDoer>` or `std::unique_ptr<ThingDoer>` and
    forwards the methods you need in Rust.
*   **Alternative (`unsafe` Rust):** When synchronization is handled externally,
    Rust code can hold `cpp_std::shared_ptr<ThingDoer>` only if `ThingDoer` (or
    a newtype wrapper) implements `Send + Sync`, and must never retain a `&T`
    across any C++ mutation window (see [Reference
    Safety](../overview/reference_safety.md#interior_mutability)).

To **implement** a C++ behavior interface in Rust (subclassing `ThingDoer` from
Rust), define a C++ subclass that forwards virtual calls to a Rust type; see
[Virtual methods](./classes_and_structs.md#virtual).

## Working around blocking bugs in Crubit {#blockers}

Crubit is still in development, and has bugs which can completely stop your work
if Crubit was in the critical path. These can take the form of parsing errors or
crashes when Crubit runs, or else generated bindings which do not compile.

The following workarounds can help get you moving again:

### Disable Crubit on a declaration {#disable-declaration}

If a declaration causes hard failures within Crubit, that declaration alone can
be disabled using the `CRUBIT_DO_NOT_BIND` attribute macro:

```c++
#include "support/annotations.h"

CRUBIT_DO_NOT_BIND  // b/123: Crubit crashes on std::crash_rust_plz_t
void foo(std::crash_rust_plz_t*);
```

> NOTE: By disabling Crubit on this declaration, items which depend on it may
> also, in turn, not receive bindings. For example, if it declares a type, then
> functions which accept or return that type will also not receive bindings.
>
> For that reason, except for functions, `CRUBIT_DO_NOT_BIND` requires modifying
> an allowlist at
> rs_bindings_from_cc/bazel_support/generate_bindings.bzl.
> Changes to that file are most easily mailed using <internal link>_manage: add
> `AUTO_MANAGE=testing:TGP` to the CL description.

### Disable Crubit on a header {#disable-header}

If an entire header is giving problems (e.g. is unparseable), then it can be
removed from consideration by Crubit. Once disabled, Crubit will avoid reading
the header directly, although it is still included via `#include` preprocessor
directives.

Add the target name and header name to `public_headers_to_remove` in
rs_bindings_from_cc/bazel_support/rust_bindings_from_cc_aspect.bzl.
See the example in
rs_bindings_from_cc/test/disable/disable_header/.

To mail the CL performing this change, use <internal link>_manage: add
`AUTO_MANAGE=testing:TGP` to the CL description.

> NOTE: By disabling Crubit on this header, items which are defined in that
> header will not receive bindings. For example, this means that functions which
> use types defined in that header will also not get bindings, even if the
> function was defined in a header that was not disabled.
>
> When possible, it's preferable to use a smaller fix. For example, if the same
> header is owned by two targets, it's preferable to move the header into a
> third target, depended on by both. That way, functions which use types defined
> in that header will still get bindings, in both targets.

## Making backwards-compatible changes to C++ code with Rust callers {#compatibility}

Because Rust does not have all the features C++ does, some changes that do not
*usually* break a C++ caller can break a Rust caller. For example, most C++
callers will not be broken by adding a new overload to an overload set, but that
does break Rust callers, because Rust doesn't have overloading.

Most of the time, you can think of Rust users (and Crubit) as the most
pathological possible C++ caller, relying on all the details of your API.

The following sections attempt to be an exhaustive list of the things you might
expect to be able to do if you only have C++ callers, but cannot do with Rust
callers.

### Making a type non-Rust-movable {#compatibility-non_movable}

If a type is made non-Rust-movable, when it was previously Rust-movable, this
will break all but the most trivial of Rust callers.

Specifically, the following operations are compatibility-breaking if the type
was Rust-movable:

*   Adding a virtual method.
*   Adding a user-defined copy constructor, move constructor, or destructor,
    without specifying `CRUBIT_UNSAFE_BITWISE_RELOCATABLE` (or legacy
    `ABSL_ATTRIBUTE_TRIVIAL_ABI`).
*   Adding a non-Rust-movable field or base class (such as `std::string`).

<!-- end list -->

```c++ {.no-copy}
struct Before {
  int x;
};
struct After {
  ~After() {}

  int x;
  std::string y;
};

Before ReturnBefore();
After ReturnAfter();
```

```rust {.no-copy}
#[derive(Copy, Clone)]
struct Before {...}
struct After {...}

pub fn ReturnBefore() -> Before {...}
pub fn ReturnAfter() -> Ctor![After] {...}
```

**Fix:** Preserve Rust-movability, as described above in [Making types
Rust-movable](#rust_movable)

```c++ {.good .no-copy}
struct CRUBIT_UNSAFE_BITWISE_RELOCATABLE CompatibleAfter {
  ~CompatibleAfter() {}

  int x;
  std::unique_ptr<std::string> y;
};
```

### Adding or removing virtual destructors {#compatibility-polymorphic}

If a type's destructor is made virtual, or was previously virtual and now
becomes nonvirtual, this changes how Rust callers invoke destruction. For
example, `unique_ptr<T>` becomes `virtual_unique_ptr<T>` if `T` has a virtual
destructor.

```c++ {.no-copy}
class Before {};
class After { public: virtual ~After() {} };

std::unique_ptr<Before> ReturnBefore();
std::unique_ptr<After> ReturnAfter();
```

```rust {.no-copy}
pub fn ReturnBefore() -> cpp_std::unique_ptr<Before> {...}
pub fn ReturnAfter() -> cpp_std::virtual_unique_ptr<After> {...}

let _: cpp_std::unique_ptr<_> = ReturnAfter();  // error[E0308]: mismatched types
```

**Fix:** Migrate callers that use heap allocated types such as `unique_ptr`.

```rust {.good .no-copy}
let _: cpp_std::virtual_unique_ptr<_> = ReturnAfter();
```

### Adding an overload {#compatibility-overload}

Except for constructors and operators, adding an overload to a C++ function will
cause it to no longer receive bindings, unless the overloads are given distinct
names in Rust (via `CRUBIT_RUST_NAME`).

```c++ {.no-copy}
void Before();

void After();
void After(int);
```

```rust {.no-copy}
pub fn Before() {...}
// No bindings for After.
```

**Fix:** Use `CRUBIT_RUST_NAME("NewName")` to specify a per-overload name.

```c++ {.good .no-copy}
void CompatibleAfter();

CRUBIT_RUST_NAME("CompatibleAfterInt")
void CompatibleAfter(int);
```

```rust {.good .no-copy}
pub fn CompatibleAfter() {...}
pub fn CompatibleAfterInt(_: c_int) {...}
```

### Changing types with implicit conversions {#compatibility-conversions}

In C++, it is often compatible to change from, for example, accepting an
`int32_t` to a `int64_t`, or similar. This is not a compatible change in Rust,
because implicit conversions do not exist.

```c++ {.no-copy}
void Before(int32_t);
void After(int64_t);
```

```rust {.no-copy}
pub fn Before(_: i32) {...}
pub fn After(_: i64) {...}

let x: i32 = ...;
After(x);  // error[E0308]: mismatched types
```

**Fix:** Migrate callers.

```rust {.good .no-copy}
After(x.into())
```

### Unsupported features {#compatibility-unsupported}

Use of other unsupported features of C++, such as `decltype` or various
unsupported clang attributes, will also cause breakages for Rust callers.

This is an open-ended failure category, and includes, at minimum:

*   Changing from a concrete function to a template function
*   Changing from an ordinary class to a type alias to a template specialization
*   Unrecognized attributes
*   Types that do not have Crubit support yet

For instance:

```c++ {.no-copy}
int Before(int x) {...}

[[clang::very_interesting_advanced_attribute]]
auto After(int x) -> decltype(x + std::declval<int>()) {...}
```

```rust {.no-copy}
pub fn Before(_: c_int) -> c_int {...}
// No bindings for After
```

**Fix:** Avoid the use of these features, or wrap with Rust-only functions that
avoid the use of these features.

```c++ {.good .no-copy}
int CompatibleAfter(int x) {return After(x);}
```

```rust {.good .no-copy}
pub fn CompatibleAfter(_: c_int) -> c_int {...}
```
