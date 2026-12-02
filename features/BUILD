load("@bazel_skylib//:bzl_library.bzl", "bzl_library")
load(
    "//features:global_features.bzl",
    "SUPPORTED_FEATURES",
)
load(
    ":crubit_feature_hint.bzl",
    "crubit_feature_hint",
)

package(
    default_applicable_licenses = ["//:license"],
    default_visibility = ["//visibility:private"],
)

_EXPERIMENTAL_CLIENTS = [
    "//:__subpackages__",
]

# A feature set containing all supported Crubit features.
#
# See crubit.rs-features#supported
#
# NOTE: using this directly outside of crubit/ is deprecated.
# Use `rust_api_from_cpp` instead of adding this to `aspect_hints`.
# See http://crubit.rs/cpp#use.
crubit_feature_hint(
    name = "supported",
    compatible_with = ["//buildenv/target:non_prod"],
    crubit_features = SUPPORTED_FEATURES,
    visibility = ["//visibility:public"],
)

# A feature set enabling forward declaration support.
crubit_feature_hint(
    name = "forward_declare",
    compatible_with = ["//buildenv/target:non_prod"],
    crubit_features = SUPPORTED_FEATURES + ["forward_declare"],
    visibility = _EXPERIMENTAL_CLIENTS,
)

# A rust_api_from_cpp feature which only enables bindings for types.
#
# If `types` is enabled, but `supported` is not, then named functions and methods will not receive
# bindings. However, constructors, destructors, and operators will still receive bindings, as these
# are essential for working with values of the provided type.
crubit_feature_hint(
    name = "types",
    compatible_with = ["//buildenv/target:non_prod"],
    crubit_features = ["types"],
    visibility = ["//visibility:public"],
)

# Explicitly disables assume_lifetimes for a target.
#
# See crubit.rs-features#other
crubit_feature_hint(
    name = "no_assume_lifetimes",
    compatible_with = ["//buildenv/target:non_prod"],
    crubit_features = SUPPORTED_FEATURES + ["no_assume_lifetimes"],
    visibility = ["//visibility:public"],
)

# A feature set enabling ergonomic lifetime defaults when interpreting lifetime annotations.
#
# See crubit.rs-features#other
crubit_feature_hint(
    name = "assume_lifetimes",
    compatible_with = ["//buildenv/target:non_prod"],
    crubit_features = SUPPORTED_FEATURES + ["assume_lifetimes"],
    visibility = ["//visibility:public"],
)

# A feature set containing experimental Crubit features, in addition to the officially supported
# features.
#
# This is only for Crubit's own tests and support libraries. Outside of Crubit, use `:supported`
# plus the individual feature hints below.
#
# See crubit.rs-features#experimental
crubit_feature_hint(
    name = "experimental",
    compatible_with = ["//buildenv/target:non_prod"],
    crubit_features = ["all"],
    visibility = [
        "//:__subpackages__",
    ],
)

# A feature set enabling the `this` pointer to be interpreted as a reference.
#
# See crubit.rs-features#other
crubit_feature_hint(
    name = "assume_this_lifetimes",
    compatible_with = ["//buildenv/target:non_prod"],
    crubit_features = SUPPORTED_FEATURES + ["assume_this_lifetimes"],
    visibility = ["//visibility:public"],
)

# A feature set marking C++ classes with `[[gsl::Pointer]]` as unsafe.
#
# See crubit.rs-features#other
crubit_feature_hint(
    name = "unsafe_view",
    compatible_with = ["//buildenv/target:non_prod"],
    crubit_features = SUPPORTED_FEATURES + ["unsafe_view"],
    visibility = ["//visibility:public"],
)

# A feature set where  C++ default constructors are checked to fully initialize all public fields.
#
# See crubit.rs-features#other
crubit_feature_hint(
    name = "check_default_initialized",
    compatible_with = ["//buildenv/target:non_prod"],
    crubit_features = SUPPORTED_FEATURES + ["check_default_initialized"],
    visibility = ["//visibility:public"],
)

# A feature set enabling leading colons for C++ type paths in annotations.
#
# See crubit.rs-features#other
crubit_feature_hint(
    name = "leading_colons_for_cpp_type",
    compatible_with = ["//buildenv/target:non_prod"],
    crubit_features = SUPPORTED_FEATURES + ["leading_colons_for_cpp_type"],
    visibility = ["//visibility:public"],
)

# A feature set enabling bindings for arbitrary template instantiations.
#
# See crubit.rs-features#other
crubit_feature_hint(
    name = "template_instantiation",
    compatible_with = ["//buildenv/target:non_prod"],
    crubit_features = SUPPORTED_FEATURES + ["template_instantiation"],
    visibility = ["//visibility:public"],
)

# Explicitly disables template_instantiation for a target.
#
# See crubit.rs-features#other
crubit_feature_hint(
    name = "no_template_instantiation",
    compatible_with = ["//buildenv/target:non_prod"],
    crubit_features = SUPPORTED_FEATURES + ["no_template_instantiation"],
    visibility = ["//visibility:public"],
)

# A feature set enabling generating `rs_std::Tuple` everywhere.
#
# See crubit.rs-features#other
crubit_feature_hint(
    name = "layout_compat_tuple",
    compatible_with = ["//buildenv/target:non_prod"],
    crubit_features = SUPPORTED_FEATURES + ["layout_compat_tuple"],
    visibility = ["//visibility:public"],
)

# A feature set enabling generating the layout-compatible string type everywhere.
#
# See crubit.rs-features#other
crubit_feature_hint(
    name = "layout_compat_string",
    compatible_with = ["//buildenv/target:non_prod"],
    crubit_features = SUPPORTED_FEATURES + ["layout_compat_string"],
    visibility = ["//visibility:public"],
)

# A feature set enabling specialization of standard library generics (like Option/Result)
# everywhere instead of composable bridging. This flag only impacts cpp_api_from_rust users,
# and has no impact on rust_api_from_cpp users.
#
# See crubit.rs-features#other
crubit_feature_hint(
    name = "always_specialize_generics_in_cpp_api_from_rust",
    compatible_with = ["//buildenv/target:non_prod"],
    crubit_features = SUPPORTED_FEATURES + ["always_specialize_generics_in_cpp_api_from_rust"],
    visibility = ["//visibility:public"],
)

# A feature set enabling custom Debug impls for records.
#
# See crubit.rs-features#other
crubit_feature_hint(
    name = "record_impl_debug",
    compatible_with = ["//buildenv/target:non_prod"],
    crubit_features = SUPPORTED_FEATURES + ["record_impl_debug"],
    visibility = ["//visibility:public"],
)

# A feature set enabling converting `impl Ctor<Output=T>` parameters to plain `T` instead of `T&&`.
# This flag only impacts cpp_api_from_rust users.
#
# See crubit.rs-features#other
crubit_feature_hint(
    name = "ctor_plain_values",
    compatible_with = ["//buildenv/target:non_prod"],
    crubit_features = SUPPORTED_FEATURES + ["ctor_plain_values"],
    visibility = ["//visibility:public"],
)

# A feature set that reserves standard C/C++ macro names (such as `errno`, `stdin`, `stdout`, and
# `stderr`) as keywords so they are not emitted as C++ identifiers.
#
# See b/576606305
crubit_feature_hint(
    name = "reserve_standard_macros",
    compatible_with = ["//buildenv/target:non_prod"],
    crubit_features = SUPPORTED_FEATURES + ["reserve_standard_macros"],
    visibility = ["//visibility:public"],
)

# A feature set that emits some accessor code directly instead of using thunks.
#
# See b/482092715
crubit_feature_hint(
    name = "thunkless_accessors",
    compatible_with = ["//buildenv/target:non_prod"],
    crubit_features = SUPPORTED_FEATURES + ["thunkless_accessors"],
    visibility = ["//visibility:public"],
)

# A feature set enabling OO casting.
#
# See crubit.rs-features#other
crubit_feature_hint(
    name = "oo_casting",
    compatible_with = ["//buildenv/target:non_prod"],
    crubit_features = SUPPORTED_FEATURES + ["oo_casting"],
    visibility = ["//visibility:public"],
)

# A feature set enabling generating `*View` and `*Mut` directly for C++ proto references.
#
# See b/534900713
crubit_feature_hint(
    name = "proto_references",
    compatible_with = ["//buildenv/target:non_prod"],
    crubit_features = SUPPORTED_FEATURES + ["proto_references"],
    visibility = ["//visibility:public"],
)

# A feature set enabling generating bindings for generic types.
#
# See b/259749095
crubit_feature_hint(
    name = "generics",
    compatible_with = ["//buildenv/target:non_prod"],
    crubit_features = SUPPORTED_FEATURES + ["generics"],
    visibility = ["//visibility:public"],
)

# A feature set mapping `std::unique_ptr` and `std::shared_ptr` by nullability (crubit.rs-nullable):
# a smart pointer known to be non-null (`absl_nonnull`, or unannotated under
# `ABSL_POINTERS_DEFAULT_NONNULL`) is a bare Rust `Ptr`, and any other is `cc_std::std::Nullable<Ptr>`.
# In the other direction, a bare Rust `Ptr` is spelled `Ptr crubit_nonnull` in C++.
#
# Visible only to Crubit itself, and to targets migrated early (crubit.rs-nullable), until it becomes
# the default.
crubit_feature_hint(
    name = "nonnull_smart_pointers",
    compatible_with = ["//buildenv/target:non_prod"],
    crubit_features = SUPPORTED_FEATURES + ["nonnull_smart_pointers"],
    visibility = ["//:__subpackages__"],
)

# A feature set enabling `::cxx::ExternType` implementations for records.
crubit_feature_hint(
    name = "impl_cxx_extern_type",
    compatible_with = ["//buildenv/target:non_prod"],
    crubit_features = SUPPORTED_FEATURES + ["impl_cxx_extern_type"],
    visibility = ["//visibility:public"],
)

# Explicitly disables `impl_cxx_extern_type` for a target.
crubit_feature_hint(
    name = "no_impl_cxx_extern_type",
    compatible_with = ["//buildenv/target:non_prod"],
    crubit_features = SUPPORTED_FEATURES + ["no_impl_cxx_extern_type"],
    visibility = ["//visibility:public"],
)

# A feature set enabling the v2 C++ API for Rust enums: one nested struct per variant, built with
# `E::V::Make(...)` and inspected with `rs::get_if` and friends. This flag only impacts
# cpp_api_from_rust users.
#
# See crubit.rs-enum-api-v2 and b/489126000
crubit_feature_hint(
    name = "enum_api_v2",
    compatible_with = ["//buildenv/target:non_prod"],
    crubit_features = SUPPORTED_FEATURES + ["enum_api_v2"],
    visibility = ["//visibility:public"],
)

# Also gives `#[repr(C)]` enums the `enum_api_v2` bindings, instead of a public `tag` and a union of
# per-variant structs. This flag only impacts cpp_api_from_rust users.
#
# See crubit.rs-enum-api-v2 and b/489126000
crubit_feature_hint(
    name = "repr_c_enum_api_v2",
    compatible_with = ["//buildenv/target:non_prod"],
    crubit_features = SUPPORTED_FEATURES + [
        "enum_api_v2",
        "repr_c_enum_api_v2",
    ],
    visibility = ["//visibility:public"],
)

# A feature set enabling C++ references (`T const&` / `T&`) instead of pointers (`T const*` / `T*`)
# for `Iterator::Item` and `IntoIterator::Item` associated types. This flag only impacts
# cpp_api_from_rust users.
#
# See b/562051251
crubit_feature_hint(
    name = "iterator_item_references",
    compatible_with = ["//buildenv/target:non_prod"],
    crubit_features = SUPPORTED_FEATURES + ["iterator_item_references"],
    visibility = ["//visibility:public"],
)

# A feature set enabling `rs::Option<T const&>` / `rs::Option<T&>` (like C++26 `std::optional<T&>`)
# instead of `rs::Option<T const*>` / `rs::Option<T*>` for `Option<&T>` / `Option<&mut T>`. This
# flag only impacts cpp_api_from_rust users.
#
# See b/575916406
crubit_feature_hint(
    name = "option_references",
    compatible_with = ["//buildenv/target:non_prod"],
    crubit_features = SUPPORTED_FEATURES + ["option_references"],
    visibility = ["//visibility:public"],
)

# A feature set enabling bindings for operators that are hidden friends of base classes (e.g.
# defined by CRTP mixins), as if they were hidden friends of the derived class.
#
# See crubit.rs-features#other
crubit_feature_hint(
    name = "inherited_friend_operators",
    compatible_with = ["//buildenv/target:non_prod"],
    crubit_features = SUPPORTED_FEATURES + ["inherited_friend_operators"],
    visibility = ["//visibility:public"],
)

# A feature set enabling Rust constants for object-like C++ macros that expand to simple constant
# expressions, e.g. `#define FOO 4` or `#define BAR (FOO + 3)`.
#
# See crubit.rs-features#other
crubit_feature_hint(
    name = "macro_constants",
    compatible_with = ["//buildenv/target:non_prod"],
    crubit_features = SUPPORTED_FEATURES + ["macro_constants"],
    visibility = ["//visibility:public"],
)

# A feature set where parameter types with unsafe template arguments are treated as unsafe.
#
# See b/573613918
crubit_feature_hint(
    name = "unsafe_template_params",
    compatible_with = ["//buildenv/target:non_prod"],
    crubit_features = SUPPORTED_FEATURES + ["unsafe_template_params"],
    visibility = ["//visibility:public"],
)

# A feature set under which Rust functions returning a non-C++-movable type by value return
# `rs::Movable<T>` (the wrapper already used for by-value parameters) instead of a bare `T`.
# `rs::Movable<T>` implicitly converts to `T`, so `T x = f();` keeps compiling, and the result
# can be passed directly to a function accepting `rs::Movable<T>`. This flag only impacts
# cpp_api_from_rust users.
#
# See crubit.rs/rust/movable_types
crubit_feature_hint(
    name = "movable_return_values",
    compatible_with = ["//buildenv/target:non_prod"],
    crubit_features = SUPPORTED_FEATURES + ["movable_return_values"],
    visibility = ["//visibility:public"],
)

# A feature set under which C++ types whose `operator<=>` returns `std::strong_ordering` also
# implement `Eq` and `Ord` (in addition to `PartialOrd`). This flag only impacts rust_api_from_cpp
# users.
#
# See crubit.rs/cpp/operator_overloading
crubit_feature_hint(
    name = "strong_ordering_traits",
    compatible_with = ["//buildenv/target:non_prod"],
    crubit_features = SUPPORTED_FEATURES + ["strong_ordering_traits"],
    visibility = ["//visibility:public"],
)

# A feature set enabling generating Rust bindings for constant-size C-style arrays (`T[N]`).
#
# See b/575922365
crubit_feature_hint(
    name = "constant_arrays",
    compatible_with = ["//buildenv/target:non_prod"],
    crubit_features = SUPPORTED_FEATURES + ["constant_arrays"],
    visibility = ["//visibility:public"],
)

# A feature set under which an operator binding finds a related operator (e.g. `operator<=>` and
# `operator!=` find `operator==`) even if the names of their C++ parameters differ. This can
# generate new `PartialEq` and `PartialOrd` impls, which can conflict with manual impls. This flag
# only impacts rust_api_from_cpp users.
#
# See b/570103121
crubit_feature_hint(
    name = "param_name_insensitive_operator_lookup",
    compatible_with = ["//buildenv/target:non_prod"],
    crubit_features = SUPPORTED_FEATURES + ["param_name_insensitive_operator_lookup"],
    visibility = ["//visibility:public"],
)

# A feature set under which C++ types that provide `AbslHashValue` implement `Hash`. This can
# conflict with manual `Hash` impls. This flag only impacts rust_api_from_cpp users.
#
# See b/566184826
crubit_feature_hint(
    name = "absl_hash_value",
    compatible_with = ["//buildenv/target:non_prod"],
    crubit_features = SUPPORTED_FEATURES + ["absl_hash_value"],
    visibility = ["//visibility:public"],
)

# A feature set under which const references with a lifetime to complete `CRUBIT_THREAD_SAFE` types
# bind as `&'a T` instead of `CRef<'a, T>` under `assume_lifetimes`. This flag only impacts
# rust_api_from_cpp users.
#
# See b/590917101
crubit_feature_hint(
    name = "cref_to_threadsafe_is_ref",
    compatible_with = ["//buildenv/target:non_prod"],
    crubit_features = SUPPORTED_FEATURES + ["cref_to_threadsafe_is_ref"],
    visibility = ["//visibility:public"],
)

# Implementation details follow.

bzl_library(
    name = "crubit_feature_hint_bzl",
    srcs = ["crubit_feature_hint.bzl"],
    visibility = [
        "//:__subpackages__",
    ],
    deps = [":global_features_bzl"],
)

bzl_library(
    name = "global_features_bzl",
    srcs = ["global_features.bzl"],
    visibility = [
        "//:__subpackages__",
    ],
)
