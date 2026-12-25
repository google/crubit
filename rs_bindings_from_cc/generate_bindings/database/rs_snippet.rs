// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
#![allow(clippy::collapsible_else_if)]
//! Vocabulary types and code generation functions for generating Rust code.

use crate::code_snippet::{Feature, Visibility};
use crate::BindingsGenerator;
use arc_anyhow::{anyhow, Error, Result};
use code_gen_utils::NamespaceQualifier;
use code_gen_utils::{make_rs_ident, make_rs_lifetime_ident};
use crubit_feature::CrubitFeature;
use error_report::{bail, ensure};
use flagset::FlagSet;
use ir::*;
use proc_macro2::{Delimiter, Group, Ident, Literal, Spacing, TokenStream, TokenTree};
use quote::{format_ident, quote, ToTokens};
use std::collections::{HashMap, HashSet};
use std::fmt::{Display, Formatter};
use std::rc::Rc;
use token_stream_printer::write_unformatted_tokens;

use std::ops::Deref;

const SLICE_REF_NAME_RS: &str = "&[]";
// The `CRUBIT_INTERNAL_RUST_TYPE` spellings of the `rs` box templates (see
// `support/rs/{box,pin_box,slice_box,str_box}.h` and crubit.rs/types/box).
const BOX_NAME_RS: &str = "::alloc::boxed::Box<{}>";
const PIN_BOX_NAME_RS: &str = "::core::pin::Pin<::alloc::boxed::Box<{}>>";
const SLICE_BOX_NAME_RS: &str = "::alloc::boxed::Box<[{}]>";
const STR_BOX_NAME_RS: &str = "::alloc::boxed::Box<str>";

/// A struct with information associated with the formatted Rust code snippet.
#[derive(Clone, Debug)]
pub struct RsSnippet {
    pub tokens: TokenStream,
    // The Rust features that are needed for `tokens` to work.
    pub features: FlagSet<Feature>,
}

impl RsSnippet {
    /// Convenience function to initialize RsSnippet with empty `features`.
    pub fn new(tokens: TokenStream) -> RsSnippet {
        RsSnippet { tokens, features: FlagSet::empty() }
    }
}

#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash)]
pub enum Mutability {
    Const,
    Mut,
}

impl Mutability {
    pub fn is_const(self) -> bool {
        match self {
            Mutability::Const => true,
            Mutability::Mut => false,
        }
    }

    pub fn format_for_pointer(self) -> TokenStream {
        match self {
            Mutability::Mut => quote! {mut},
            Mutability::Const => quote! {const},
        }
    }

    pub fn format_for_reference(self) -> TokenStream {
        match self {
            Mutability::Mut => quote! {mut},
            Mutability::Const => quote! {},
        }
    }
}

#[derive(Debug, PartialEq, Eq, Clone, Hash)]
pub struct UnsafeReason(pub Rc<str>);

impl Display for UnsafeReason {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        Display::fmt(&self.0, f)
    }
}

impl Deref for UnsafeReason {
    type Target = str;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

/// Either a named lifetime, or the magic `'_` elided lifetime.
///
/// Warning: elided lifetimes are not always valid, and sometimes named
/// lifetimes are required. In particular, this should never be used for
/// output lifetimes.
///
/// However, because output lifetimes are never elided, a lifetime that only
/// occurs in a single input position can always be elided.
#[derive(Debug, PartialEq, Eq, Hash, Clone)]
pub struct Lifetime(pub Rc<str>);

impl From<&ir::LifetimeName> for Lifetime {
    fn from(lifetime_name: &ir::LifetimeName) -> Self {
        let name = lifetime_name.name();
        Lifetime(Rc::from(name))
    }
}

impl Lifetime {
    pub fn new(name: &str) -> Self {
        Lifetime(Rc::from(name))
    }

    pub fn elided() -> Self {
        Lifetime(Rc::from("_"))
    }

    pub fn is_elided(&self) -> bool {
        &*self.0 == "_"
    }

    /// Formats a lifetime for use as a reference lifetime parameter.
    ///
    /// In this case, elided lifetimes are empty.
    pub fn format_for_reference(&self) -> TokenStream {
        match &*self.0 {
            "_" => quote! {},
            _ => quote! {#self},
        }
    }
}

/// Formats a lifetime for use anywhere.
///
/// For the specific context of references, prefer `format_for_reference`, as it
/// gives a more idiomatic formatting for elided lifetimes.
impl ToTokens for Lifetime {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        let Self(name) = self;
        let lifetime = make_rs_lifetime_ident(name);
        lifetime.to_tokens(tokens);
    }
}

/// Qualified path from the root of the crate to the module containing the type.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct CratePath {
    /// `Some("other_crate")` or `None` for paths within the current crate.
    crate_ident: Option<Ident>,

    crate_root_path: NamespaceQualifier,
    namespace_qualifier: NamespaceQualifier,
}

impl CratePath {
    pub fn new(
        ir: &IR,
        namespace_qualifier: NamespaceQualifier,
        crate_ident: Option<Ident>,
    ) -> CratePath {
        let use_leading_colons = ir
            .target_crubit_features(ir.current_target())
            .contains(CrubitFeature::LeadingColonsForCppType);
        let crate_root_path = NamespaceQualifier::new(ir.crate_root_path(), use_leading_colons);
        CratePath { crate_ident, crate_root_path, namespace_qualifier }
    }
}

impl ToTokens for CratePath {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        let crate_ident = match self.crate_ident.as_ref() {
            None => quote! { crate },
            Some(ident) => quote! { :: #ident },
        };
        let crate_root_path = self.crate_root_path.format_for_rs();
        let namespace_qualifier = self.namespace_qualifier.format_for_rs();
        quote! { #crate_ident :: #crate_root_path #namespace_qualifier }.to_tokens(tokens)
    }
}

pub fn unique_lifetimes(types: &[RsTypeKind], assumed_inputs: &[ir::FfiString]) -> Vec<Lifetime> {
    let mut unordered_lifetimes = HashSet::new();
    let mut saved_assumed_inputs: Vec<Lifetime> = Vec::new();
    for lt in assumed_inputs {
        let rs_lt = Lifetime::new(lt.as_str());
        if unordered_lifetimes.insert(rs_lt.clone()) {
            saved_assumed_inputs.push(rs_lt);
        }
    }
    let mut all_lifetimes: Vec<Lifetime> = types
        .iter()
        .flat_map(|ty| ty.lifetimes())
        .filter(move |lifetime| unordered_lifetimes.insert(lifetime.clone()))
        .chain(saved_assumed_inputs)
        .collect();
    all_lifetimes.sort_by(|a, b| a.0.cmp(&b.0));
    all_lifetimes
}

pub fn format_generic_params(lifetimes: &[Lifetime], types: &[TokenStream]) -> TokenStream {
    // It is never valid to capture 'static as a lifetime parameter.
    let mut lifetimes = lifetimes
        .iter()
        .filter(|lifetime| &*lifetime.0 != "_" && &*lifetime.0 != "static")
        .peekable();
    if types.is_empty() {
        if lifetimes.peek().is_none() {
            quote! {}
        } else {
            quote! { < #( #lifetimes ),* > }
        }
    } else {
        // Note: the comma is inside the lifetimes glob because a trailing comma is
        // needed if there are types that follow.
        quote! { < #( #lifetimes, )* #( #types ),*> }
    }
}

pub fn format_generic_params_replacing_by_self(
    db: &BindingsGenerator<'_>,
    types: &[RsTypeKind],
    trait_type: Option<&RsTypeKind>,
) -> TokenStream {
    let formatted_types: Vec<TokenStream> =
        types.iter().map(|ty| ty.to_token_stream_replacing_by_self(db, trait_type)).collect();
    format_generic_params(&[], &formatted_types)
}

// TODO(jeanpierreda): These functions are at a weird level of abstraction (using
// ir::Record). It's possible that, instead, we should just ask "does the
// RsTypeKind implement clone" (etc.).
//
// Otherwise, these functions should be moved into a separate module.

pub fn should_derive_clone(record: &Record) -> bool {
    // Thread-safe types wrap their fields in UnsafeCell<[MaybeUninit<u8>; N]>,
    // which prevents them from deriving Clone.
    if record.is_thread_safe() {
        return false;
    }
    match record.trait_derives().clone {
        TraitImplPolarity::Positive => true,
        TraitImplPolarity::Negative => false,
        TraitImplPolarity::None => {
            if record.is_union() {
                // `union`s (unlike `struct`s) should only derive `Clone` if they are `Copy`.
                record.should_derive_copy()
            } else {
                record.is_unpin()
                    && record.copy_constructor() == SpecialMemberFunc::Trivial
                    && record.check_by_value().is_ok()
            }
        }
    }
}

/// Returns whether all raw C++ inherent methods of `record_type` should be suppressed.
///
/// Records with `customize_methods: Some(_)` (such as `absl::flat_hash_map`) have all raw C++
/// inherent methods suppressed in favor of handwritten/customized Rust methods emitted by
/// `generate_record`, so neither direct inherent-method generation (`generate_function`) nor
/// inherited-method forwarding (`generate_struct_and_union`) should emit raw C++ inherent methods
/// for them.
pub fn should_suppress_all_inherent_methods_of_record(record_type: &RsTypeKind) -> bool {
    matches!(record_type, RsTypeKind::Record { customize_methods: Some(_), .. })
}

/// Location where a type is used.
// TODO: Merge with `TypeLocation` in the other direction.
#[derive(PartialEq, Eq, Hash, Copy, Clone, Debug)]
pub enum TypeLocation {
    FnReturn,
    FnParam,
    Other,
}

/// Options for how lifetimes can be elided in function parameters.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct LifetimeOptions {
    /// If true, references lifetimes will be inferred. This option is only set for select function
    /// parameters and return types.
    pub infer_lifetimes: bool,

    /// Are there any reference parameters to the function whose return type we are interested in?
    pub have_reference_param: bool,

    /// Is the type we're lowering part of a type in return position?
    pub is_return_type: bool,

    /// Is the type we're lowering directly a top-level function parameter type (not a nested
    /// pointee, array element, or template argument)?
    pub is_param: bool,

    /// Is the type we're lowering a parameter type of a callable (e.g. `absl::AnyInvocable`)?
    ///
    /// An existing Rust type whose lifetimes are not known then gets elided lifetimes:
    /// `dyn Fn(&str)` means `for<'a> dyn Fn(&'a str)`, which is right because the argument only
    /// needs to live for the duration of the call.
    pub is_callable_param: bool,

    /// If true, assumed lifetimes are used. The item in question is expected to have undergone
    /// lifetime_defaults_transform.
    pub assume_lifetimes: bool,

    /// If true, return-position lvalue references to complete types are lowered as native Rust
    /// references (`&T` / `&mut T`) instead of `CRef` / `CMut` under `assume_lifetimes`.
    ///
    /// Only set for operators whose Rust trait requires native references (`operator[]`) or whose
    /// return value is discarded (`operator=` and compound assignment operators). Other operators
    /// return `CRef`/`CMut` like regular functions so that e.g. a `const` operator returning `T&`
    /// cannot produce aliased `&mut T` from `&self`.
    pub allow_native_reference_return: bool,

    /// Is the type we're lowering in a position which cannot accept a bridged representation,
    /// such as a struct field, a pointee, or a template argument?
    ///
    /// Types which have a layout-compatible representation in addition to a bridged one use it
    /// when this is set, regardless of which features the target enables. A target enables the
    /// corresponding feature (e.g. `layout_compat_tuple`) to additionally use it in
    /// positions where the type would otherwise be bridged.
    pub requires_layout_compatible: bool,
}

/// A type with template type arguments that has a uniform representation regardless of `T` and
/// should be mapped to a handwritten Rust type.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum UniformReprTemplateType {
    /// std::vector<T, std::allocator<T>>
    StdVector {
        // No lifetime: owned by the vector
        element_type: RsTypeKind,
    },
    /// std::optional<T>
    StdOptional {
        // No lifetime: owned by the optional
        element_type: RsTypeKind,
    },
    /// std::unique_ptr<T, std::default_delete<T>>
    StdUniquePtr {
        // No lifetime here: owned by the unique_ptr
        element_type: RsTypeKind,
        /// Whether the use site may be null, in which case this is spelled
        /// `Nullable<unique_ptr<T>>` rather than `unique_ptr<T>`.
        is_nullable: bool,
    },
    /// std::variant<Ts...>
    StdVariant { element_types: Rc<[RsTypeKind]> },
    /// std::atomic<T>
    StdAtomic {
        in_cc_std: bool,
        // No lifetime here: owned by the atomic
        element_type: RsTypeKind,
    },
    /// std::shared_ptr<T>
    StdSharedPtr {
        // No lifetime here: owned by the shared_ptr
        element_type: RsTypeKind,
        /// Whether the use site may be null, in which case this is spelled
        /// `Nullable<shared_ptr<T>>` rather than `shared_ptr<T>`.
        is_nullable: bool,
    },
    AbslSpan {
        is_const: bool,
        include_lifetime: bool,
        element_type: RsTypeKind,
        // The lifetime for the span, if assumed lifetimes are turned on.
        lifetime: Option<Lifetime>,
    },
    /// cc_std::string_view<'a>
    StdStringView { in_cc_std: bool, lifetime: Lifetime },
}

/// Wraps a smart pointer type in `cc_std::std::Nullable` if its use site may be null.
///
/// `Nullable` is `#[repr(transparent)]`, so this does not change the layout, ABI, or passing
/// convention of the type it wraps.
fn wrap_in_nullable(smart_pointer: TokenStream, is_nullable: bool) -> TokenStream {
    if is_nullable {
        quote! { ::cc_std::std::Nullable::<#smart_pointer> }
    } else {
        smart_pointer
    }
}

/// Chooses the first template argument: from `ts`, the arguments as written at the use site (see
/// `WithAsWrittenTemplateArgs` in `importer.cc`), if any were recorded, or `t` otherwise.
///
/// Only the first argument is used: the template specializations which call this (e.g.
/// `std::unique_ptr<T, Deleter>` or `std::vector<T, Allocator>`) take their element type first.
fn choose_one_type(t: &CcType, ts: &Option<Rc<[CcType]>>) -> Result<CcType> {
    match ts.as_deref() {
        Some([first, ..]) => Ok(first.clone()),
        Some([]) => Err(anyhow!("Internal error: overriding template arguments with wrong arity")),
        None => Ok(t.clone()),
    }
}

/// Chooses `N` `CcTypes` from successive elements of `fallback` and `preferred`. Each element is
/// taken from the `preferred` slice if within bounds, or from the `fallback` array otherwise.
///
/// It is not an error for `preferred` to have a length greater than `fallback`. Concretely, the
/// class template `absl::flat_hash_map` accepts more than two parameters, but we only track the
/// first two in the corresponding `TemplateSpecializationKind`, so `fallback` may be short.
fn choose_types<const N: usize>(
    fallback: &[&CcType; N],
    preferred: &Option<Rc<[CcType]>>,
) -> [CcType; N] {
    std::array::from_fn(|i| {
        preferred
            .as_ref()
            .and_then(|preferred| preferred.get(i).cloned())
            .unwrap_or_else(|| fallback[i].clone())
    })
}

impl UniformReprTemplateType {
    /// Returns the `UniformReprTemplateType` for a `TemplateSpecialization`.
    /// Returns an error if the template arguments (if any) fail to db.rs_type_kind(T).
    /// Returns none if the template specialization is not for a known type corresponding with
    /// one of `UniformReprTemplateType`s variants.
    fn new(
        db: &BindingsGenerator<'_>,
        container_name: &str,
        template_specialization_kind: Option<&TemplateSpecializationKind>,
        options: &LifetimeOptions,
        template_args: &Option<Rc<[CcType]>>,
        lifetimes: &[Lifetime],
        in_cc_std: bool,
    ) -> Result<Option<Rc<Self>>> {
        let type_arg = |template_arg: &CcType| -> Result<RsTypeKind> {
            // Importantly, `is_return_type` and `is_param` are not propagated through inner types.
            let mut arg_type_kind = db.rs_type_kind_with_lifetime_elision(
                template_arg.clone(),
                LifetimeOptions {
                    is_return_type: false,
                    is_param: false,
                    requires_layout_compatible: true,
                    ..*options
                },
            )?;
            arg_type_kind.force_layout_compatible();
            ensure!(
                !arg_type_kind.pass_by_value_bridges(),
                "`{}` cannot be used as a template argument because it is a non-layout-compatible bridged type\nSee crubit.rs/types.",
                arg_type_kind.display(db),
            );
            arg_type_kind.ensure_complete_type_arg(db, container_name)?;
            Ok(arg_type_kind)
        };
        match template_specialization_kind {
            Some(TemplateSpecializationKind::StdSharedPtr(p)) => {
                let element_type = choose_one_type(&p.element_type, template_args)?;
                let element_type_kind = type_arg(&element_type)?;
                Ok(Some(Rc::new(UniformReprTemplateType::StdSharedPtr {
                    element_type: element_type_kind,
                    // Set from the use site, which this function does not see.
                    is_nullable: false,
                })))
            }
            Some(TemplateSpecializationKind::StdUniquePtr(p)) => {
                let element_type = choose_one_type(&p.element_type, template_args)?;
                let element_type = type_arg(&element_type)?;
                ensure!(element_type.is_destructible(),
                    "`{}` can't be used in a Rust std::unique_ptr<T> because it has a deleted or non-public destructor",
                    element_type.display(db));
                ensure!(!element_type.has_private_or_deleted_operator_delete(),
                    "`{}` can't be used in a Rust std::unique_ptr<T> because it has a deleted or non-public operator delete",
                    element_type.display(db));
                Ok(Some(Rc::new(UniformReprTemplateType::StdUniquePtr {
                    element_type,
                    // Set from the use site, which this function does not see.
                    is_nullable: false,
                })))
            }
            Some(TemplateSpecializationKind::StdAtomic(a)) => {
                let element_type = choose_one_type(&a.element_type, template_args)?;
                let element_type = type_arg(&element_type)?;
                if Self::std_atomic_type(&element_type, db).is_none() {
                    return Ok(None);
                }
                Ok(Some(Rc::new(UniformReprTemplateType::StdAtomic { in_cc_std, element_type })))
            }
            Some(TemplateSpecializationKind::StdVector(v)) => {
                let element_type = choose_one_type(&v.element_type, template_args)?;
                let element_type = type_arg(&element_type)?;
                ensure!(element_type.is_destructible(),
                    "`{}` can't be used in a Rust std::vector<T> because it has a deleted or non-public destructor",
                    element_type.display(db));
                if element_type.overloads_operator_delete() {
                    return Ok(None);
                }
                if element_type.is_bool() {
                    // The rust implementation doesn't specialize bool like C++ does.
                    return Ok(None);
                }
                Ok(Some(Rc::new(UniformReprTemplateType::StdVector { element_type })))
            }
            Some(TemplateSpecializationKind::StdOptional(o)) => {
                let element_type = choose_one_type(&o.element_type, template_args)?;
                let element_type = type_arg(&element_type)?;
                ensure!(element_type.is_destructible(),
                    "`{}` can't be used in a Rust std::optional<T> because it has a deleted or non-public destructor",
                    element_type.display(db));
                Ok(Some(Rc::new(UniformReprTemplateType::StdOptional { element_type })))
            }
            Some(TemplateSpecializationKind::StdVariant(v)) => {
                let element_types: Result<Vec<_>> = template_args
                    .as_deref()
                    .unwrap_or(&v.element_types[..])
                    .iter()
                    .map(|t| {
                        let t = type_arg(t)?;
                        ensure!(t.is_destructible(),
                            "`{}` can't be used in a Rust std::variant<Ts...> because it has a deleted or non-public destructor",
                            t.display(db));
                        Ok(t)
                    })
                    .collect();
                Ok(Some(Rc::new(UniformReprTemplateType::StdVariant {
                    element_types: element_types?.into(),
                })))
            }
            Some(TemplateSpecializationKind::AbslSpan(s)) => {
                let element_type = choose_one_type(&s.element_type, template_args)?;
                let element_type_kind = type_arg(&element_type)?;
                let is_const = element_type.is_const();
                if lifetimes.len() > 1 {
                    bail!("Internal error: span was given too many lifetimes.")
                }
                Ok(Some(Rc::new(UniformReprTemplateType::AbslSpan {
                    is_const,

                    // We always accept lifetime-bound spans as parameters. A C++ function
                    // shouldn't be using an array referenced by a span after it returns.
                    //
                    // Spans returned by a C++ function have an unclear lifetime, and so must be
                    // returned as a raw span.
                    include_lifetime: !options.is_return_type,
                    element_type: element_type_kind,
                    lifetime: if lifetimes.is_empty() { None } else { Some(lifetimes[0].clone()) },
                })))
            }
            Some(TemplateSpecializationKind::StdStringView) if lifetimes.len() == 1 => {
                Ok(Some(Rc::new(UniformReprTemplateType::StdStringView {
                    in_cc_std,
                    lifetime: lifetimes[0].clone(),
                })))
            }
            Some(
                TemplateSpecializationKind::StdStringView
                | TemplateSpecializationKind::StdWStringView
                | TemplateSpecializationKind::C9Co(_)
                | TemplateSpecializationKind::AbslFlatHashMap(_)
                | TemplateSpecializationKind::AbslFlatHashSet(_)
                | TemplateSpecializationKind::NonSpecial,
            )
            | None => Ok(None),
        }
    }

    /// Whether this is a `std::optional<T>` whose Rust binding is `cc_std::std::optional<T>`
    /// rather than `cc_std::std::trivial_optional<T>`.
    ///
    /// Crubit maps `std::optional<T>` to `trivial_optional<T>` when `T` is `Copy`, mirroring C++,
    /// where `std::optional<T>` is trivially copyable and trivially destructible whenever `T` is.
    /// When `T` is not `Copy`, the binding is `optional<T>`, which has a `Drop` impl to destroy
    /// the engaged value and therefore cannot be `Copy` -- even if the C++ `std::optional<T>`
    /// happens to be trivially copyable and trivially destructible.
    ///
    /// `T` must also be Rust-movable. `Record::should_derive_copy` answers `true` for any record
    /// which forces the derive with `CRUBIT_DERIVE("Copy")`, without checking `is_unpin()`, so a
    /// `T` which is not Rust-movable can still be `Copy`. `trivial_optional<T>` is `Copy` and has
    /// no `Drop` impl, which would let Rust duplicate and discard such a `T` freely; `optional<T>`
    /// is the correct binding for it.
    ///
    /// This is the single source of truth for that choice: it decides both the type Crubit
    /// spells in `to_token_stream` and the `implements_copy`/`needs_destruction` answers for it.
    ///
    /// TODO(b/481398972): a C++ type can be trivially copyable while its Rust representation is
    /// not `Copy` -- a `mutable` field, for instance, becomes a `Cell<T>`. For such a `T`, Crubit
    /// correctly picks `optional<T>` here, but a record *containing* that `optional<T>` still
    /// looks trivially copyable to `Record::should_derive_copy`, so Crubit derives `Copy` for it
    /// and the generated code fails to compile. This is the same pre-existing bug that a plain
    /// `T` field already triggers, and the general fix -- making `implements_copy` recurse into
    /// fields, which subsumes `should_derive_copy`'s non-transitive `is_mutable` check -- covers
    /// both.
    pub fn is_non_trivial_optional(&self) -> bool {
        matches!(self, Self::StdOptional { element_type }
            if !(element_type.implements_copy() && element_type.is_unpin()))
    }

    pub fn is_non_trivial_variant(&self) -> bool {
        matches!(
            self,
            UniformReprTemplateType::StdVariant { element_types }
                if element_types.iter().any(|t| !(t.implements_copy() && t.is_unpin()))
        )
    }

    fn std_atomic_type(
        element_type: &RsTypeKind,
        db: &BindingsGenerator<'_>,
    ) -> Option<TokenStream> {
        match element_type.unalias() {
            RsTypeKind::Primitive(p) => match PrimitiveName::from_primitive(*p) {
                PrimitiveName::NativeType("bool") => {
                    Some(quote! { ::core::sync::atomic::AtomicBool })
                }
                PrimitiveName::Ffi11Type("c_char") => Some(quote! { ::ffi_11::c_atomic_char }),
                PrimitiveName::NativeType("i8") | PrimitiveName::Ffi11Type("c_schar") => {
                    Some(quote! { ::core::sync::atomic::AtomicI8 })
                }
                PrimitiveName::NativeType("u8") | PrimitiveName::Ffi11Type("c_uchar") => {
                    Some(quote! { ::core::sync::atomic::AtomicU8 })
                }
                PrimitiveName::NativeType("i16") | PrimitiveName::Ffi11Type("c_short") => {
                    Some(quote! { ::core::sync::atomic::AtomicI16 })
                }
                PrimitiveName::NativeType("u16") | PrimitiveName::Ffi11Type("c_ushort") => {
                    Some(quote! { ::core::sync::atomic::AtomicU16 })
                }
                PrimitiveName::NativeType("i32") | PrimitiveName::Ffi11Type("c_int") => {
                    Some(quote! { ::core::sync::atomic::AtomicI32 })
                }
                PrimitiveName::NativeType("u32") | PrimitiveName::Ffi11Type("c_uint") => {
                    Some(quote! { ::core::sync::atomic::AtomicU32 })
                }
                PrimitiveName::NativeType("i64") | PrimitiveName::Ffi11Type("c_longlong") => {
                    Some(quote! { ::core::sync::atomic::AtomicI64 })
                }
                PrimitiveName::NativeType("u64") | PrimitiveName::Ffi11Type("c_ulonglong") => {
                    Some(quote! { ::core::sync::atomic::AtomicU64 })
                }
                PrimitiveName::NativeType("isize") => {
                    Some(quote! { ::core::sync::atomic::AtomicIsize })
                }
                PrimitiveName::NativeType("usize") => {
                    Some(quote! { ::core::sync::atomic::AtomicUsize })
                }
                _ => None,
            },
            RsTypeKind::Pointer { pointee, mutability: Mutability::Mut, .. } => {
                let p_tok = pointee.to_token_stream(db);
                Some(quote! { ::core::sync::atomic::AtomicPtr<#p_tok> })
            }
            _ => None,
        }
    }

    pub fn to_token_stream(&self, db: &BindingsGenerator<'_>) -> TokenStream {
        match self {
            Self::StdVector { element_type } => {
                let element_type_tokens = element_type.to_token_stream(db);
                quote! { ::cc_std::std::vector::<#element_type_tokens> }
            }
            Self::StdOptional { element_type } => {
                let element_type_tokens = element_type.to_token_stream(db);
                if self.is_non_trivial_optional() {
                    quote! { ::cc_std::std::optional::<#element_type_tokens> }
                } else {
                    quote! { ::cc_std::std::trivial_optional::<#element_type_tokens> }
                }
            }
            Self::StdVariant { element_types } => {
                let iter = element_types.iter().map(|t| t.to_token_stream(db)).collect::<Vec<_>>();
                if self.is_non_trivial_variant() {
                    quote! { ::cc_std::variant![ #(#iter),* ] }
                } else {
                    quote! { ::cc_std::trivial_variant![ #(#iter),* ] }
                }
            }
            Self::StdUniquePtr { element_type, is_nullable } => {
                let element_type_tokens = element_type.to_token_stream(db);
                let unique_ptr = if element_type.overloads_operator_delete() {
                    quote! { ::cc_std::std::virtual_unique_ptr::<#element_type_tokens> }
                } else {
                    quote! { ::cc_std::std::unique_ptr::<#element_type_tokens> }
                };
                wrap_in_nullable(unique_ptr, *is_nullable)
            }
            Self::StdAtomic { in_cc_std: _, element_type } => {
                Self::std_atomic_type(element_type, db).expect(
                    "UniformReprTemplateType::StdAtomic should only be constructed for supported element types",
                )
            }
            Self::StdSharedPtr { element_type, is_nullable } => {
                let element_type_tokens = element_type.to_token_stream(db);
                wrap_in_nullable(
                    quote! { ::cc_std::std::shared_ptr::<#element_type_tokens> },
                    *is_nullable,
                )
            }
            Self::AbslSpan { is_const, include_lifetime, element_type, lifetime } => {
                let element_type_tokens = element_type.to_token_stream(db);
                // Use the custom name of the span crate, if configured (e.g. if
                // label-encoded names are used).
                let span_crate = db
                    .ir()
                    .crate_name(&BazelLabel::from("@abseil-cpp//absl/types:span"))
                    .map(|ident| quote! { ::#ident })
                    .unwrap_or_else(|| quote! { ::span });

                // Use Span when we have a lifetime parameter, and RawSpan otherwise.
                //
                // See http://<internal link>.
                match (*is_const, *include_lifetime, lifetime) {
                    (true, _, Some(lifetime)) => {
                        quote! { #span_crate::absl::Span<#lifetime, #element_type_tokens> }
                    }
                    (false, _, Some(lifetime)) => {
                        quote! { #span_crate::absl::SpanMut<#lifetime, #element_type_tokens> }
                    }
                    (true, true, _) => quote! { #span_crate::absl::Span<'_, #element_type_tokens> },
                    (false, true, _) => {
                        quote! { #span_crate::absl::SpanMut<'_, #element_type_tokens> }
                    }
                    (true, false, _) => quote! { #span_crate::absl::RawSpan<#element_type_tokens> },
                    (false, false, _) => {
                        quote! { #span_crate::absl::RawSpanMut<#element_type_tokens> }
                    }
                }
            }
            Self::StdStringView { in_cc_std, lifetime } => {
                // nb: shows up when we don't use a type alias
                if *in_cc_std {
                    quote! { crate::std::string_view<#lifetime> }
                } else {
                    quote! { ::cc_std::std::string_view<#lifetime> }
                }
            }
        }
    }

    pub fn lifetime(&self) -> Option<Lifetime> {
        match self {
            Self::StdVector { .. } => None,
            Self::StdOptional { .. } => None,
            Self::StdUniquePtr { .. } => None,
            Self::StdVariant { .. } => None,
            Self::StdAtomic { .. } => None,
            Self::StdSharedPtr { .. } => None,
            Self::AbslSpan { lifetime: Some(lifetime), .. } => Some(lifetime.clone()),
            Self::AbslSpan { include_lifetime: true, lifetime: None, .. } => {
                Some(Lifetime::elided())
            }
            Self::AbslSpan { include_lifetime: false, lifetime: None, .. } => None,
            Self::StdStringView { lifetime, .. } => Some(lifetime.clone()),
        }
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum RustPtrKind {
    /// The C++ pointer type that this was derived from, which is used for spelling the original
    /// C++ type back out even if we only treat it as a raw pointer in Rust.
    CcPtr(PointerTypeKind),
    /// This is the `rs::SliceRef` type.
    Slice,
}

/// Which Rust owning box type an `rs` box template maps to.
#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash)]
pub enum BoxKind {
    /// `rs::Box<T>` → `Box<T>`.
    Box,
    /// `rs::PinBox<T>` → `Pin<Box<T>>`.
    PinBox,
    /// `rs::SliceBox<T>` → `Box<[T]>`.
    SliceBox,
    /// `rs::StrBox` → `Box<str>`.
    StrBox,
}

/// How lifetime arguments on an [`RsTypeKind::ExistingRustType`] were resolved.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ExistingRustTypeLifetimes {
    /// The type either has no lifetime parameters, or every lifetime parameter was resolved from
    /// explicit or inferred C++ lifetime annotations.
    Known,
    /// The type has lifetime parameters whose C++ lifetimes are unknown, used directly as a
    /// top-level function parameter in a target without `assume_lifetimes`.
    ///
    /// Lowered to `T<'_>` (or named `__unelided` lifetimes in `CtorNew`) while marking the
    /// enclosing function `unsafe`, so callers can pass borrowed values directly without having
    /// to transmute to `'static` or wrap in `Unsafe`.
    UnknownElided,
    /// The type has lifetime parameters whose C++ lifetimes are unknown in any other position
    /// (return values, fields, type aliases, nested template arguments, pointees, or targets with
    /// `assume_lifetimes` missing an annotation / annotated `$unknown`).
    ///
    /// Lowered to `::crubit_support::Unsafe<T<'static>>` so Rust callers must explicitly claim
    /// knowledge of the lifetime via `unsafe` before accessing the inner value.
    UnknownWrapped,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum RsTypeKind {
    /// An error occurred while generating the type.
    ///
    /// Error types are only exposed where a visibility override is specified.
    Error {
        symbol: Rc<str>,
        /// A human-readable C++ name for diagnostics (e.g. `std::vector<int>`).
        /// This is distinct from `symbol`, which represents formatted C++ tokens
        /// for macro generation (e.g. `std :: vector < int >`).
        cc_name: Rc<str>,
        error: arc_anyhow::Error,
        visibility_override: Option<Visibility>,
    },
    Pointer {
        pointee: Rc<RsTypeKind>,
        kind: RustPtrKind,
        mutability: Mutability,
    },
    Reference {
        referent: Rc<RsTypeKind>,
        mutability: Mutability,
        lifetime: Lifetime,
        is_cref: bool,
    },
    RvalueReference {
        referent: Rc<RsTypeKind>,
        mutability: Mutability,
        lifetime: Lifetime,
    },
    FuncPtr {
        option: bool,
        cc_calling_conv: CcCallingConv,
        return_type: Rc<RsTypeKind>,
        param_types: Rc<[RsTypeKind]>,
    },
    /// An incomplete record type.
    IncompleteRecord {
        incomplete_record: FfiRc<IncompleteRecord>,
        crate_path: Rc<CratePath>,
    },
    /// A complete record type.
    Record {
        record: FfiRc<Record>,
        crate_path: Rc<CratePath>,
        /// If this record is an instantiation of a `UniformReprTemplateType`, this will be set.
        uniform_repr_template_type: Option<Rc<UniformReprTemplateType>>,
        owned_ptr_type: Option<Rc<str>>,
        lifetimes: Rc<[Lifetime]>,
        customize_methods: Option<Rc<CustomizeMethodsKind>>,
    },
    Enum {
        enum_: FfiRc<Enum>,
        crate_path: Rc<CratePath>,
    },
    TypeAlias {
        type_alias: FfiRc<TypeAlias>,
        underlying_type: Rc<RsTypeKind>,
        crate_path: Rc<CratePath>,
        lifetimes: Rc<[Lifetime]>,
    },
    Primitive(Primitive),
    CArray {
        element_type: Rc<RsTypeKind>,
        num_elements: usize,
    },
    /// Types that require custom logic to translate.
    BridgeType {
        bridge_type: BridgeRsTypeKind,
        original_type: FfiRc<Record>,
    },
    /// One of the `rs` box templates (`Box`, `PinBox`, `SliceBox`, `StrBox`), mapped to the
    /// corresponding Rust owning box type. See crubit.rs/types/box.
    ///
    /// Boxes are always `Unpin` (the payload lives out of line) and layout-compatible with their
    /// Rust counterparts, but not C-ABI-compatible by value, so they cross the FFI boundary with
    /// the `LayoutCompatible` passing convention.
    Box {
        kind: BoxKind,
        /// The pointee type. `None` only for `BoxKind::StrBox`.
        pointee: Option<Rc<RsTypeKind>>,
        existing_rust_type: FfiRc<ExistingRustType>,
    },
    /// Types that can be reinterpreted in place, e.g., signed char <-> i8
    /// This variant comes from the `CRUBIT_INTERNAL_RUST_TYPE` attribute macro in C++,
    /// which is used on types like `SliceRef`, `StrRef`, and C++ types generated from Rust
    /// types by cc_bindings_from_rs.
    ExistingRustType {
        existing_rust_type: FfiRc<ExistingRustType>,
        /// How the Rust type is spelled *before* interpolating `{}` type arguments and `{'a}`
        /// lifetime arguments (after resolving crate paths and label hints).
        /// This is the stringified TokenStream because TokenStream is not PartialEq + Eq + Hash.
        uninterpolated_rust_type: Rc<str>,
        /// The type arguments, for a generic such as `NewStatusOr<T>`.
        ///
        /// These are retained, rather than only being interpolated into `rust_type`, because a
        /// generic of this kind stores its payload in place and therefore inherits the payload's
        /// movability and destructor behavior. See [`RsTypeKind::inline_payloads`].
        type_args: Rc<[RsTypeKind]>,
        /// The use-site lifetime arguments for `$lifetime_params(...)` declared on this type.
        /// Empty when the type has no lifetime parameters, or when `lifetime_kind` is
        /// [`ExistingRustTypeLifetimes::UnknownWrapped`] (in which case
        /// `::crubit_support::Unsafe<T<'static>>` is emitted at codegen).
        lifetimes: Rc<[Lifetime]>,
        lifetime_kind: ExistingRustTypeLifetimes,
        is_complete: bool,
    },
}

/// Ways of customizing a type's methods rather than directly binding its C++ methods.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum CustomizeMethodsKind {
    AbslFlatHashMap { key_type: RsTypeKind, value_type: RsTypeKind },
}

impl CustomizeMethodsKind {
    /// Returns the `CustomizeMethodsKind` for a `TemplateSpecialization`.
    /// Returns an error if the template arguments (if any) fail to db.rs_type_kind(T).
    /// Returns none if the template specialization is not for a known type corresponding with one
    /// of `CustomizeMethodsKind`s variants.
    fn new(
        db: &BindingsGenerator<'_>,
        container_name: &str,
        template_specialization_kind: Option<&TemplateSpecializationKind>,
        options: &LifetimeOptions,
        template_args: &Option<Rc<[CcType]>>,
    ) -> Result<Option<Rc<Self>>> {
        let type_arg = |template_arg: &CcType| -> Result<RsTypeKind> {
            // Importantly, `is_return_type` and `is_param` are not propagated through inner types.
            let arg_type_kind = db.rs_type_kind_with_lifetime_elision(
                template_arg.clone(),
                LifetimeOptions { is_return_type: false, is_param: false, ..*options },
            )?;
            ensure!(
                !arg_type_kind.pass_by_value_bridges(),
                "`{}` cannot be used as a template argument because it is a non-layout-compatible bridged type\nSee crubit.rs/types.",
                arg_type_kind.display(db),
            );
            arg_type_kind.ensure_complete_type_arg(db, container_name)?;
            Ok(arg_type_kind)
        };
        match template_specialization_kind {
            Some(TemplateSpecializationKind::AbslFlatHashMap(m)) => {
                let [key_type, value_type] =
                    choose_types(&[&m.key_type, &m.value_type], template_args);
                let key_type = type_arg(&key_type)?;
                let value_type = type_arg(&value_type)?;
                ensure!(key_type.is_destructible(),
                    "`{}` can't be used in a Rust absl::flat_hash_map<K, _> because it has a deleted or non-public destructor",
                    key_type.display(db));
                ensure!(!key_type.has_private_or_deleted_operator_delete(),
                    "`{}` can't be used in a Rust absl::flat_hash_map<K, _> because it has a deleted or non-public operator delete",
                    key_type.display(db));
                ensure!(value_type.is_destructible(),
                    "`{}` can't be used in a Rust absl::flat_hash_map<_, V> because it has a deleted or non-public destructor",
                    value_type.display(db));
                ensure!(!value_type.has_private_or_deleted_operator_delete(),
                    "`{}` can't be used in a Rust absl::flat_hash_map<_, V> because it has a deleted or non-public operator delete",
                    value_type.display(db));
                Ok(Some(Rc::new(CustomizeMethodsKind::AbslFlatHashMap { key_type, value_type })))
            }
            Some(
                TemplateSpecializationKind::StdStringView
                | TemplateSpecializationKind::StdWStringView
                | TemplateSpecializationKind::StdVector(_)
                | TemplateSpecializationKind::StdOptional(_)
                | TemplateSpecializationKind::StdSharedPtr(_)
                | TemplateSpecializationKind::StdUniquePtr(_)
                | TemplateSpecializationKind::StdVariant(_)
                | TemplateSpecializationKind::StdAtomic(_)
                | TemplateSpecializationKind::C9Co(_)
                | TemplateSpecializationKind::AbslFlatHashSet(_)
                | TemplateSpecializationKind::AbslSpan(_)
                | TemplateSpecializationKind::NonSpecial,
            )
            | None => Ok(None),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum BackingType {
    DynCallable,
    AnyInvocable {
        /// The name of an extern "C" function that knows how to invoke this AnyInvocable.
        /// It is declared in Rust and defined in C++. It has the signature
        /// `extern "C" fn(*mut RawAnyInvocable, ...) -> ...`
        invoke_any_invocable_ident: Ident,
    },
    FunctionRef {
        lifetime: Lifetime,
    },
    FnRef {
        lifetime: Lifetime,
    },
    StdFunctionRef {
        lifetime: Lifetime,
    },
}

/// Information about how the owned function object may be called.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum FnTrait {
    /// A function object that may be called in any context, any number of times.
    Fn,

    /// A function object that requires mutable access in order to invoke, and may be called any
    /// number of times.
    FnMut,

    /// A function object that may be called at most once.
    FnOnce,
}

impl ToTokens for FnTrait {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        match self {
            FnTrait::Fn => quote! { ::core::ops::Fn },
            FnTrait::FnMut => quote! { ::core::ops::FnMut },
            FnTrait::FnOnce => quote! { ::core::ops::FnOnce },
        }
        .to_tokens(tokens);
    }
}

/// Information about a dyn callable type.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Callable {
    pub backing_type: BackingType,
    /// The trait bound that should be used when spelling out the C++ function type.
    pub cpp_fn_trait: FnTrait,
    /// The trait bound that should be used when spelling out the Rust function type.
    ///
    /// This may differ from `cpp_fn_trait` in cases where we need to convert a C++ non-const
    /// qualified function into a Rust `Fn`. This is because C++ does not maintain the same safety
    /// guarantees that Rust FnMut needs to be called, e.g. an exclusive mutable reference. C++
    /// allows for non-exclusive calls to mutable function objects.
    pub rust_fn_trait: FnTrait,
    pub is_noexcept: bool,
    pub return_type: Rc<RsTypeKind>,
    pub param_types: Rc<[RsTypeKind]>,
    /// Parallel to `param_types`: true when the C++ callable parameter is a non-const lvalue
    /// reference to a `CRUBIT_THREAD_SAFE` type (which binds as `&'__a T` in Rust, so its
    /// `RsTypeKind::Reference` has `Mutability::Const`, while the C++ callable signature must
    /// still spell `T&`).
    pub param_is_mut_thread_safe_ref: Rc<[bool]>,
    pub invoker_ident: Ident,
    pub manager_ident: Option<Ident>,
}

impl Callable {
    /// Returns the `RsTypeKind` of parameter `i` with its original C++ mutability restored for
    /// formatting C++ callable signatures and invoker declarations.
    pub fn cpp_param_type(&self, i: usize) -> RsTypeKind {
        let param_ty = &self.param_types[i];
        if self.param_is_mut_thread_safe_ref.get(i).copied().unwrap_or(false)
            && let RsTypeKind::Reference { referent, lifetime, is_cref, .. } = param_ty
        {
            return RsTypeKind::Reference {
                referent: referent.clone(),
                mutability: Mutability::Mut,
                lifetime: lifetime.clone(),
                is_cref: *is_cref,
            };
        }
        param_ty.clone()
    }
    pub fn is_borrowed(&self) -> bool {
        matches!(
            self.backing_type,
            BackingType::FunctionRef { .. }
                | BackingType::FnRef { .. }
                | BackingType::StdFunctionRef { .. }
        )
    }

    pub fn lifetime(&self) -> Option<&Lifetime> {
        match &self.backing_type {
            BackingType::FunctionRef { lifetime }
            | BackingType::FnRef { lifetime }
            | BackingType::StdFunctionRef { lifetime } => Some(lifetime),
            _ => None,
        }
    }

    pub fn lifetime_mut(&mut self) -> Option<&mut Lifetime> {
        match &mut self.backing_type {
            BackingType::FunctionRef { lifetime }
            | BackingType::FnRef { lifetime }
            | BackingType::StdFunctionRef { lifetime } => Some(lifetime),
            _ => None,
        }
    }

    /// Returns a `TokenStream` in the shape of `-> Output`, or None if the return type is void.
    pub fn rust_return_type_fragment(&self, db: &BindingsGenerator<'_>) -> Option<TokenStream> {
        if self.return_type.is_void() {
            None
        } else {
            let return_type_tokens = self.return_type.to_token_stream(db);
            Some(quote! { -> #return_type_tokens })
        }
    }

    /// Returns the `dyn Fn(...)` trait object spelling with `'static` substituted for any borrowed
    /// lifetime, for use in `const` size expressions where outer generic lifetimes cannot be named.
    pub fn dyn_fn_spelling_static(&self, db: &BindingsGenerator<'_>) -> TokenStream {
        self.dyn_fn_spelling_with_borrowed_lifetime(db, &Lifetime::new("static"))
    }

    /// Returns a `TokenStream` in the shape of `dyn Trait(Inputs) -> Output + ...`.
    pub fn dyn_fn_spelling(&self, db: &BindingsGenerator<'_>) -> TokenStream {
        match self.lifetime() {
            Some(lifetime) => self.dyn_fn_spelling_with_borrowed_lifetime(db, lifetime),
            None => self.dyn_fn_spelling_with_borrowed_lifetime(db, &Lifetime::new("static")),
        }
    }

    fn hrtb_depth(&self) -> usize {
        fn nested_depth(ty: &RsTypeKind) -> Option<usize> {
            match ty {
                RsTypeKind::BridgeType { bridge_type: BridgeRsTypeKind::Callable(c), .. } => {
                    Some(c.hrtb_depth())
                }
                RsTypeKind::Pointer { pointee: t, .. }
                | RsTypeKind::Reference { referent: t, .. }
                | RsTypeKind::RvalueReference { referent: t, .. }
                | RsTypeKind::CArray { element_type: t, .. }
                | RsTypeKind::TypeAlias { underlying_type: t, .. } => nested_depth(t),
                RsTypeKind::Box { pointee, .. } => pointee.as_deref().and_then(nested_depth),
                RsTypeKind::Record { uniform_repr_template_type: Some(template), .. } => {
                    match template.as_ref() {
                        UniformReprTemplateType::StdVector { element_type }
                        | UniformReprTemplateType::StdOptional { element_type }
                        | UniformReprTemplateType::StdUniquePtr { element_type, .. }
                        | UniformReprTemplateType::StdAtomic { element_type, .. }
                        | UniformReprTemplateType::StdSharedPtr { element_type, .. }
                        | UniformReprTemplateType::AbslSpan { element_type, .. } => {
                            nested_depth(element_type)
                        }
                        UniformReprTemplateType::StdVariant { element_types } => {
                            element_types.iter().filter_map(nested_depth).max()
                        }
                        UniformReprTemplateType::StdStringView { .. } => None,
                    }
                }
                RsTypeKind::BridgeType { bridge_type, .. } => match bridge_type {
                    BridgeRsTypeKind::Bridge { generic_types, .. } => {
                        generic_types.iter().filter_map(nested_depth).max()
                    }
                    BridgeRsTypeKind::StdOptional(t)
                    | BridgeRsTypeKind::C9Co { result_type: t, .. } => nested_depth(t),
                    BridgeRsTypeKind::StdPair(t1, t2) => {
                        nested_depth(t1).into_iter().chain(nested_depth(t2)).max()
                    }
                    BridgeRsTypeKind::StdString { .. }
                    | BridgeRsTypeKind::ProtoMessageBridge { .. } => None,
                    BridgeRsTypeKind::Callable(_) => unreachable!(),
                },
                RsTypeKind::ExistingRustType { type_args, .. } => {
                    type_args.iter().filter_map(nested_depth).max()
                }
                RsTypeKind::FuncPtr { return_type, param_types, .. } => param_types
                    .iter()
                    .chain(std::iter::once(return_type.as_ref()))
                    .filter_map(nested_depth)
                    .max(),
                RsTypeKind::Record { uniform_repr_template_type: None, .. }
                | RsTypeKind::Error { .. }
                | RsTypeKind::IncompleteRecord { .. }
                | RsTypeKind::Enum { .. }
                | RsTypeKind::Primitive(..) => None,
            }
        }

        self.param_types
            .iter()
            .chain(std::iter::once(self.return_type.as_ref()))
            .filter_map(nested_depth)
            .max()
            .map_or(0, |d| d + 1)
    }

    fn dyn_fn_spelling_with_borrowed_lifetime(
        &self,
        db: &BindingsGenerator<'_>,
        borrowed_lifetime: &Lifetime,
    ) -> TokenStream {
        let depth = self.hrtb_depth();
        let mut hrtb_lifetimes: Vec<Lifetime> = Vec::new();
        let mut next_lifetime = || {
            let idx = hrtb_lifetimes.len();
            let lt = Lifetime::new(&hrtb_lifetime_name(depth, idx));
            hrtb_lifetimes.push(lt.clone());
            lt
        };
        let rust_return_type_fragment = self.rust_return_type_fragment(db);
        let param_type_tokens: Vec<TokenStream> = self
            .param_types
            .iter()
            .map(|param_ty| {
                replace_elided_lifetimes_for_hrtb(param_ty, &mut next_lifetime).to_token_stream(db)
            })
            .collect();
        let for_binder = if hrtb_lifetimes.is_empty() {
            quote! {}
        } else {
            quote! { for<#(#hrtb_lifetimes),*> }
        };
        let fn_trait = self.rust_fn_trait;
        match &self.backing_type {
            // `absl::FunctionRef` and `std::function_ref` callees may invoke the callback
            // concurrently from multiple threads during the call (e.g. parallel-for APIs), so the
            // trait object requires `Sync` (`Send` is unnecessary because the closure is only
            // shared by reference, never moved, and `&F: Send` iff `F: Sync`).
            BackingType::FunctionRef { .. } | BackingType::StdFunctionRef { .. } => quote! {
                dyn #for_binder #fn_trait(#(#param_type_tokens),*) #rust_return_type_fragment + ::core::marker::Sync + #borrowed_lifetime
            },
            // `rs::FnRef` is Crubit's C++ form of Rust's `&dyn Fn` and must only be invoked on the
            // calling thread, so it omits `Sync` to accept closures capturing `!Sync` state.
            BackingType::FnRef { .. } => quote! {
                dyn #for_binder #fn_trait(#(#param_type_tokens),*) #rust_return_type_fragment + #borrowed_lifetime
            },
            BackingType::DynCallable | BackingType::AnyInvocable { .. } => {
                let sync_bound = match self.rust_fn_trait {
                    FnTrait::Fn | FnTrait::FnMut => Some(quote! { + ::core::marker::Sync }),
                    FnTrait::FnOnce => None,
                };
                quote! {
                    dyn #for_binder #fn_trait(#(#param_type_tokens),*) #rust_return_type_fragment + ::core::marker::Send #sync_bound + 'static
                }
            }
        }
    }

    /// Returns true if the function type signature is C ABI compatible.
    ///
    /// A function signature is C ABI compatible if and only if all of its parameters and the
    /// return type are C ABI compatible by value.
    pub fn is_c_abi_compatible(&self) -> bool {
        self.param_types.iter().all(|param_type| param_type.is_c_abi_compatible_by_value())
            && self.return_type.is_c_abi_compatible_by_value()
    }
}

fn cc_type_is_thread_safe_record(db: &BindingsGenerator<'_>, ty: &CcType) -> bool {
    match ty.variant() {
        CcTypeVariant::Decl(id) => match db.find_untyped_decl(*id) {
            Item::Record(record) => record.is_thread_safe(),
            Item::TypeAlias(alias) => cc_type_is_thread_safe_record(db, alias.underlying_type()),
            _ => false,
        },
        _ => false,
    }
}

/// Formats a higher-ranked lifetime name for a callable at nesting `depth` and slot `idx`.
///
/// Uses a `__` prefix to avoid shadowing outer function parameter lifetimes (such as `'a`),
/// and includes `depth` when nested inside another callable so inner and outer `for<...>`
/// binders never shadow each other (rustc E0496).
fn hrtb_lifetime_name(depth: usize, idx: usize) -> String {
    let suffix =
        if idx < 26 { ((b'a' + idx as u8) as char).to_string() } else { format!("a{}", idx - 26) };
    if depth == 0 {
        format!("__{suffix}")
    } else {
        format!("__{depth}_{suffix}")
    }
}

/// Replaces elided lifetimes (`'_`) in a callable parameter type with fresh named HRTB lifetimes
/// for emission under an explicit `for<...>` binder. Does not descend into nested callables or
/// function pointers, which introduce their own HRTB binders.
fn replace_elided_lifetimes_for_hrtb(
    ty: &RsTypeKind,
    next_lifetime: &mut impl FnMut() -> Lifetime,
) -> RsTypeKind {
    let replace_lt = |lt: &Lifetime, next: &mut dyn FnMut() -> Lifetime| -> Lifetime {
        if lt.is_elided() {
            next()
        } else {
            lt.clone()
        }
    };
    match ty {
        RsTypeKind::Reference { referent, mutability, lifetime, is_cref } => {
            let lifetime = replace_lt(lifetime, next_lifetime);
            let referent = Rc::new(replace_elided_lifetimes_for_hrtb(referent, next_lifetime));
            RsTypeKind::Reference { referent, mutability: *mutability, lifetime, is_cref: *is_cref }
        }
        RsTypeKind::RvalueReference { referent, mutability, lifetime } => {
            let lifetime = replace_lt(lifetime, next_lifetime);
            let referent = Rc::new(replace_elided_lifetimes_for_hrtb(referent, next_lifetime));
            RsTypeKind::RvalueReference { referent, mutability: *mutability, lifetime }
        }
        RsTypeKind::Pointer { pointee, kind, mutability } => RsTypeKind::Pointer {
            pointee: Rc::new(replace_elided_lifetimes_for_hrtb(pointee, next_lifetime)),
            kind: *kind,
            mutability: *mutability,
        },
        RsTypeKind::CArray { element_type, num_elements } => RsTypeKind::CArray {
            element_type: Rc::new(replace_elided_lifetimes_for_hrtb(element_type, next_lifetime)),
            num_elements: *num_elements,
        },
        RsTypeKind::Box { kind, pointee, existing_rust_type } => RsTypeKind::Box {
            kind: *kind,
            pointee: pointee
                .as_ref()
                .map(|p| Rc::new(replace_elided_lifetimes_for_hrtb(p, next_lifetime))),
            existing_rust_type: existing_rust_type.clone(),
        },
        RsTypeKind::Record {
            record,
            crate_path,
            uniform_repr_template_type,
            owned_ptr_type,
            lifetimes,
            customize_methods,
        } => {
            let uniform_repr_template_type = uniform_repr_template_type.as_ref().map(|template| {
                Rc::new(match template.as_ref() {
                    UniformReprTemplateType::StdStringView { in_cc_std, lifetime } => {
                        UniformReprTemplateType::StdStringView {
                            in_cc_std: *in_cc_std,
                            lifetime: replace_lt(lifetime, next_lifetime),
                        }
                    }
                    UniformReprTemplateType::AbslSpan {
                        is_const,
                        include_lifetime,
                        element_type,
                        lifetime,
                    } => {
                        let lifetime = if *include_lifetime {
                            match lifetime {
                                Some(lt) if !lt.is_elided() => Some(lt.clone()),
                                _ => Some(next_lifetime()),
                            }
                        } else {
                            lifetime.clone()
                        };
                        let element_type =
                            replace_elided_lifetimes_for_hrtb(element_type, next_lifetime);
                        UniformReprTemplateType::AbslSpan {
                            is_const: *is_const,
                            include_lifetime: *include_lifetime,
                            element_type,
                            lifetime,
                        }
                    }
                    UniformReprTemplateType::StdVector { element_type } => {
                        UniformReprTemplateType::StdVector {
                            element_type: replace_elided_lifetimes_for_hrtb(
                                element_type,
                                next_lifetime,
                            ),
                        }
                    }
                    UniformReprTemplateType::StdOptional { element_type } => {
                        UniformReprTemplateType::StdOptional {
                            element_type: replace_elided_lifetimes_for_hrtb(
                                element_type,
                                next_lifetime,
                            ),
                        }
                    }
                    UniformReprTemplateType::StdUniquePtr { element_type, is_nullable } => {
                        UniformReprTemplateType::StdUniquePtr {
                            element_type: replace_elided_lifetimes_for_hrtb(
                                element_type,
                                next_lifetime,
                            ),
                            is_nullable: *is_nullable,
                        }
                    }
                    UniformReprTemplateType::StdAtomic { in_cc_std, element_type } => {
                        UniformReprTemplateType::StdAtomic {
                            in_cc_std: *in_cc_std,
                            element_type: replace_elided_lifetimes_for_hrtb(
                                element_type,
                                next_lifetime,
                            ),
                        }
                    }
                    UniformReprTemplateType::StdSharedPtr { element_type, is_nullable } => {
                        UniformReprTemplateType::StdSharedPtr {
                            element_type: replace_elided_lifetimes_for_hrtb(
                                element_type,
                                next_lifetime,
                            ),
                            is_nullable: *is_nullable,
                        }
                    }
                    UniformReprTemplateType::StdVariant { element_types } => {
                        UniformReprTemplateType::StdVariant {
                            element_types: element_types
                                .iter()
                                .map(|t| replace_elided_lifetimes_for_hrtb(t, next_lifetime))
                                .collect(),
                        }
                    }
                })
            });
            // When `uniform_repr_template_type` is `Some`, formatting uses it rather than
            // `lifetimes`, so avoid minting duplicate HRTB lifetimes for `lifetimes`.
            let lifetimes = if uniform_repr_template_type.is_some() {
                lifetimes.clone()
            } else {
                lifetimes.iter().map(|lt| replace_lt(lt, next_lifetime)).collect()
            };
            RsTypeKind::Record {
                record: record.clone(),
                crate_path: crate_path.clone(),
                uniform_repr_template_type,
                owned_ptr_type: owned_ptr_type.clone(),
                lifetimes,
                customize_methods: customize_methods.clone(),
            }
        }
        RsTypeKind::TypeAlias { type_alias, crate_path, underlying_type, lifetimes } => {
            let lifetimes = lifetimes.iter().map(|lt| replace_lt(lt, next_lifetime)).collect();
            RsTypeKind::TypeAlias {
                type_alias: type_alias.clone(),
                crate_path: crate_path.clone(),
                underlying_type: underlying_type.clone(),
                lifetimes,
            }
        }
        RsTypeKind::ExistingRustType {
            existing_rust_type,
            uninterpolated_rust_type,
            type_args,
            lifetimes,
            lifetime_kind,
            is_complete,
        } => {
            let lifetimes = lifetimes.iter().map(|lt| replace_lt(lt, next_lifetime)).collect();
            let type_args = type_args
                .iter()
                .map(|t| replace_elided_lifetimes_for_hrtb(t, next_lifetime))
                .collect();
            RsTypeKind::ExistingRustType {
                existing_rust_type: existing_rust_type.clone(),
                uninterpolated_rust_type: uninterpolated_rust_type.clone(),
                type_args,
                lifetimes,
                lifetime_kind: *lifetime_kind,
                is_complete: *is_complete,
            }
        }
        RsTypeKind::BridgeType { bridge_type, original_type } => {
            let bridge_type = match bridge_type {
                BridgeRsTypeKind::Bridge {
                    rust_name,
                    abi_rust,
                    abi_cpp,
                    generic_types,
                    label_hint,
                } => BridgeRsTypeKind::Bridge {
                    rust_name: rust_name.clone(),
                    abi_rust: abi_rust.clone(),
                    abi_cpp: abi_cpp.clone(),
                    generic_types: generic_types
                        .iter()
                        .map(|t| replace_elided_lifetimes_for_hrtb(t, next_lifetime))
                        .collect(),
                    label_hint: label_hint.clone(),
                },
                BridgeRsTypeKind::ProtoMessageBridge { rust_name, kind } => {
                    BridgeRsTypeKind::ProtoMessageBridge {
                        rust_name: rust_name.clone(),
                        kind: match kind {
                            ProtoBridgeKind::Owned => ProtoBridgeKind::Owned,
                            ProtoBridgeKind::View(lt) => {
                                ProtoBridgeKind::View(replace_lt(lt, next_lifetime))
                            }
                            ProtoBridgeKind::Mut(lt) => {
                                ProtoBridgeKind::Mut(replace_lt(lt, next_lifetime))
                            }
                        },
                    }
                }
                BridgeRsTypeKind::StdOptional(t) => BridgeRsTypeKind::StdOptional(Rc::new(
                    replace_elided_lifetimes_for_hrtb(t, next_lifetime),
                )),
                BridgeRsTypeKind::StdPair(t1, t2) => BridgeRsTypeKind::StdPair(
                    Rc::new(replace_elided_lifetimes_for_hrtb(t1, next_lifetime)),
                    Rc::new(replace_elided_lifetimes_for_hrtb(t2, next_lifetime)),
                ),
                BridgeRsTypeKind::C9Co { has_reference_param, result_type, lifetime } => {
                    let lifetime = lifetime.as_ref().map(|lt| replace_lt(lt, next_lifetime));
                    let result_type =
                        Rc::new(replace_elided_lifetimes_for_hrtb(result_type, next_lifetime));
                    BridgeRsTypeKind::C9Co {
                        has_reference_param: *has_reference_param,
                        result_type,
                        lifetime,
                    }
                }
                BridgeRsTypeKind::StdString { .. } | BridgeRsTypeKind::Callable(_) => {
                    bridge_type.clone()
                }
            };
            RsTypeKind::BridgeType { bridge_type, original_type: original_type.clone() }
        }
        RsTypeKind::FuncPtr { .. }
        | RsTypeKind::Error { .. }
        | RsTypeKind::IncompleteRecord { .. }
        | RsTypeKind::Enum { .. }
        | RsTypeKind::Primitive(..) => ty.clone(),
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum ProtoBridgeKind {
    Owned,
    View(Lifetime),
    Mut(Lifetime),
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum BridgeRsTypeKind {
    Bridge {
        rust_name: Rc<str>,
        abi_rust: Rc<str>,
        abi_cpp: Rc<str>,
        generic_types: Rc<[RsTypeKind]>,
        label_hint: Option<BazelLabel>,
    },
    ProtoMessageBridge {
        rust_name: Rc<str>,
        kind: ProtoBridgeKind,
    },
    StdOptional(Rc<RsTypeKind>),
    StdPair(Rc<RsTypeKind>, Rc<RsTypeKind>),
    StdString {
        in_cc_std: bool,
        layout_compatible: bool,
    },
    Callable(Rc<Callable>),
    /// c9::Co<T>
    C9Co {
        // TODO(b/489098131): Remove has_reference_param after assume_lifetimes is supported.
        has_reference_param: bool,
        result_type: Rc<RsTypeKind>,
        lifetime: Option<Lifetime>,
    },
}

/// Validates that the first component of a Rust path in `CRUBIT_BRIDGE` (representing the crate
/// name) matches the target name of the provided Bazel label hint.
fn validate_bridge_path_prefix(path: &str, label: &BazelLabel, field_name: &str) -> Result<()> {
    validate_path_prefix(path, label, field_name, "CRUBIT_BRIDGE")
}

/// Validates that the first component of a Rust path (representing the crate name)
/// matches the target name of the provided Bazel label hint.
///
/// Returns an error if there is a mismatch, using `field_name` and `macro_name` to customize the
/// error message.
fn validate_path_prefix(
    path: &str,
    label: &BazelLabel,
    field_name: &str,
    macro_name: &str,
) -> Result<()> {
    let starts_with_colon2 = path.starts_with("::");
    let path_without_colon = if starts_with_colon2 { &path[2..] } else { path };
    let parts: Vec<&str> = path_without_colon.split("::").collect();
    if !parts.is_empty() {
        let crate_name = parts[0];
        let target_name = label.target_name();
        if crate_name != target_name {
            return Err(anyhow!(
                "{macro_name} error: crate name `{}` in {} `{}` does not match target name `{}` in hint `{}`",
                crate_name, field_name, path, target_name, label.as_str()
            ));
        }
    }
    Ok(())
}

impl BridgeRsTypeKind {
    /// If the record is a bridge type, returns the corresponding BridgeRsTypeKind.
    /// Otherwise, returns None. This may also return an error if db.rs_type_kind fails, or if the
    /// record has template parameters that cannot be translated.
    pub fn new(
        record: &Record,
        options: &LifetimeOptions,
        template_args: &Option<Rc<[CcType]>>,
        db: &BindingsGenerator<'_>,
        lifetimes: &[Lifetime],
    ) -> Result<Option<BridgeRsTypeKind>> {
        if let Some(c9_co) = new_c9_co_record(options, record, template_args, lifetimes, db)? {
            return Ok(Some(c9_co));
        }

        let Some(bridge_type) = record.bridge_type() else {
            return Ok(None);
        };

        let bridge_rs_type_kind = match bridge_type {
            BridgeType::ProtoMessageBridge(pmb) => BridgeRsTypeKind::ProtoMessageBridge {
                rust_name: Rc::from(pmb.rust_name()),
                kind: ProtoBridgeKind::Owned,
            },
            BridgeType::Bridge(b) => {
                // Prefer each argument as written at the use site (which carries e.g. its
                // nullability), falling back to the canonical one for trailing defaulted
                // arguments that were not written.
                let template_args: Vec<CcType> = b
                    .template_args()
                    .iter()
                    .enumerate()
                    .map(|(i, canonical)| {
                        template_args
                            .as_ref()
                            .and_then(|written| written.get(i).cloned())
                            .unwrap_or_else(|| canonical.clone())
                    })
                    .collect();
                let parsed_hint = if let Some(hint_str) = b.label_hint() {
                    if hint_str.starts_with("//") {
                        let label = BazelLabel::from(hint_str);
                        validate_bridge_path_prefix(b.rust_name(), &label, "Rust path")?;
                        validate_bridge_path_prefix(b.abi_rust(), &label, "Rust ABI path")?;
                        Some(label)
                    } else {
                        return Err(anyhow!(
                            "Invalid CRUBIT_BRIDGE label hint format: `{}`. Expected `//package:target` or `//package`",
                            hint_str
                        ));
                    }
                } else {
                    None
                };
                let generic_types = template_args
                    .iter()
                    .map(|template_arg| {
                        if options.is_callable_param && options.assume_lifetimes {
                            db.rs_type_kind_with_lifetime_elision(
                                template_arg.clone(),
                                LifetimeOptions {
                                    is_return_type: false,
                                    is_param: false,
                                    ..*options
                                },
                            )
                        } else {
                            db.rs_type_kind(template_arg.clone())
                        }
                    })
                    .collect::<Result<Rc<[RsTypeKind]>>>()?;
                if let Some(c_array) = generic_types.iter().find_map(RsTypeKind::contains_c_array) {
                    bail!(
                        "C-style array types are not supported in bridge type arguments yet: \
                        {} (b/575922365)",
                        c_array.display_cc_type_name_for_rs_type(),
                    );
                }
                BridgeRsTypeKind::Bridge {
                    rust_name: Rc::from(b.rust_name()),
                    abi_rust: Rc::from(b.abi_rust()),
                    abi_cpp: Rc::from(b.abi_cpp()),
                    generic_types,
                    label_hint: parsed_hint,
                }
            }
            BridgeType::StdOptional(t) => {
                // TODO(b/570673464): Eliminate composable bridging fallback once all inner types
                // support layout-compatible template arguments; see
                // `bridge_type_args_if_not_layout_compatible`.
                let Some([inner]) = Self::bridge_type_args_if_not_layout_compatible(
                    db,
                    record,
                    options,
                    /* layout_compat_feature= */ None,
                    [t.inner_type().clone()],
                )?
                else {
                    return Ok(None);
                };
                if inner.contains_borrowed_callable().is_some() {
                    bail!("borrowed callable type cannot be used inside std::optional");
                }
                BridgeRsTypeKind::StdOptional(Rc::new(inner))
            }
            BridgeType::StdPair(p) => {
                // Prefer the arguments as written at the use site (which carry e.g. their
                // nullability) over the specialization's.
                let [t1, t2] = choose_types(&[p.first_type(), p.second_type()], template_args);
                // TODO(b/570673464): Eliminate composable bridging fallback once all inner types
                // support layout-compatible template arguments; see
                // `bridge_type_args_if_not_layout_compatible`.
                let Some([inner1, inner2]) = Self::bridge_type_args_if_not_layout_compatible(
                    db,
                    record,
                    options,
                    Some(CrubitFeature::LayoutCompatTuple),
                    [t1.clone(), t2.clone()],
                )?
                else {
                    return Ok(None);
                };
                if inner1.contains_borrowed_callable().is_some()
                    || inner2.contains_borrowed_callable().is_some()
                {
                    bail!("borrowed callable type cannot be used inside std::pair");
                }
                BridgeRsTypeKind::StdPair(Rc::new(inner1), Rc::new(inner2))
            }
            BridgeType::StdString => {
                let in_cc_std = db.ir().is_current_target(record.owning_target())
                    && record.owning_target().is_cc_std();
                let layout_compatible = options.requires_layout_compatible
                    || db
                        .ir()
                        .target_crubit_features(db.ir().current_target())
                        .contains(CrubitFeature::LayoutCompatString);
                BridgeRsTypeKind::StdString { in_cc_std, layout_compatible }
            }
            BridgeType::Callable(c) => {
                let target_identifier = record.owning_target().convert_to_cc_identifier();
                let cpp_fn_trait = match c.fn_trait() {
                    ir::FnTrait::Fn => FnTrait::Fn,
                    ir::FnTrait::FnMut => FnTrait::FnMut,
                    ir::FnTrait::FnOnce => FnTrait::FnOnce,
                };

                let rust_fn_trait = if cpp_fn_trait == FnTrait::FnMut {
                    // C++ doesn't require exclusive access to invoke a mutable function,
                    // so to be safe we use the more conservative `Fn` trait in Rust, which
                    // because we mark it with Send + Sync, is safe to call anywhere in
                    // parallel.
                    FnTrait::Fn
                } else {
                    cpp_fn_trait
                };
                // Prefer the return and parameter types as written at the use site (recorded as
                // `[return_type, param_0, ...]` by `WithAsWrittenTemplateArgs` in `importer.cc`)
                // so per-use nullability annotations are preserved.
                let (return_cc_type, param_cc_types, has_written_signature) =
                    match template_args.as_deref() {
                        Some([ret, params @ ..]) if params.len() == c.param_types().len() => {
                            (ret, params, true)
                        }
                        _ => (c.return_type(), c.param_types(), false),
                    };
                let target_features = db.ir().target_crubit_features(record.owning_target());
                let assume_callable_lifetimes = target_features
                    .contains(CrubitFeature::AssumeLifetimes)
                    && target_features.contains(CrubitFeature::AssumeCallableLifetimes);
                let return_type = Rc::new(db.rs_type_kind(return_cc_type.clone())?);
                let mut param_is_mut_thread_safe_ref = Vec::with_capacity(param_cc_types.len());
                let param_types: Rc<[RsTypeKind]> = param_cc_types
                    .iter()
                    .map(|param_type| {
                        let mut param_type = param_type.clone();
                        let mut is_mut_thread_safe_ref = false;
                        if assume_callable_lifetimes
                            && let CcTypeVariant::Pointer(ptr) = param_type.variant_mut()
                            && ptr.kind() == ir::PointerTypeKind::LValueRef
                            && !ptr.pointee_type().is_const()
                            && cc_type_is_thread_safe_record(db, ptr.pointee_type())
                        {
                            let mut new_pointee = ptr.pointee_type().clone();
                            new_pointee.set_is_const(true);
                            *ptr = ir::PointerType::new(
                                ir::PointerTypeKind::LValueRef,
                                ptr.lifetime(),
                                FfiRc::new(new_pointee),
                            );
                            is_mut_thread_safe_ref = true;
                        }
                        param_is_mut_thread_safe_ref.push(is_mut_thread_safe_ref);
                        db.rs_type_kind_with_lifetime_elision(
                            param_type,
                            LifetimeOptions {
                                is_callable_param: true,
                                assume_lifetimes: assume_callable_lifetimes,
                                ..Default::default()
                            },
                        )
                    })
                    .collect::<Result<_>>()?;
                if let Some(c_array) = std::iter::once(return_type.as_ref())
                    .chain(param_types.iter())
                    .find_map(RsTypeKind::contains_c_array)
                {
                    bail!(
                        "C-style array types are not supported in callable signatures yet: \
                        {} (b/575922365)",
                        c_array.display_cc_type_name_for_rs_type(),
                    );
                }
                if std::iter::once(return_type.as_ref())
                    .chain(param_types.iter())
                    .find_map(RsTypeKind::contains_borrowed_callable)
                    .is_some()
                {
                    bail!("borrowed callable type cannot be used inside another callable");
                }
                // Multiple uses of the same canonical callable specialization can have different
                // Rust signatures (e.g. `unique_ptr<T>` vs `Nullable<unique_ptr<T>>`). When this
                // use differs from the canonical record's signature, append a deterministic hash
                // of its Rust signature so its thunk symbols do not collide with the canonical
                // record's thunks or with other nullability variants.
                let disambiguator = if has_written_signature {
                    let canonical_return = db.rs_type_kind(c.return_type().clone()).ok();
                    let canonical_params: Option<Vec<RsTypeKind>> = c
                        .param_types()
                        .iter()
                        .map(|param_type| {
                            db.rs_type_kind_with_lifetime_elision(
                                param_type.clone(),
                                LifetimeOptions { is_callable_param: true, ..Default::default() },
                            )
                            .ok()
                        })
                        .collect();
                    let differs_from_canonical = canonical_return.as_ref()
                        != Some(return_type.as_ref())
                        || canonical_params.as_deref() != Some(param_types.as_ref());
                    if differs_from_canonical {
                        // Deterministic 64-bit FNV-1a hash over the Rust signature token streams.
                        let mut hash: u64 = 0xcbf29ce484222325;
                        for ty in std::iter::once(return_type.as_ref()).chain(param_types.iter()) {
                            for byte in ty.to_token_stream_without_lifetimes(db).to_string().bytes()
                            {
                                hash ^= u64::from(byte);
                                hash = hash.wrapping_mul(0x100000001b3);
                            }
                            hash ^= 0xff;
                            hash = hash.wrapping_mul(0x100000001b3);
                        }
                        format!("_{hash:016x}")
                    } else {
                        String::new()
                    }
                } else {
                    String::new()
                };
                BridgeRsTypeKind::Callable(Rc::new(Callable {
                    is_noexcept: c.is_noexcept(),
                    backing_type: match c.backing_type() {
                        ir::BackingType::DynCallable => BackingType::DynCallable,
                        ir::BackingType::AnyInvocable => BackingType::AnyInvocable {
                            invoke_any_invocable_ident: format_ident!(
                                "__crubit_invoke_any_invocable_{}{target_identifier}{disambiguator}",
                                record.rs_name().as_str(),
                            ),
                        },
                        ir::BackingType::FunctionRef => {
                            let lifetime = match lifetimes {
                                [lt, ..] => lt.clone(),
                                [] => Lifetime::elided(),
                            };
                            BackingType::FunctionRef { lifetime }
                        }
                        ir::BackingType::FnRef => {
                            let lifetime = match lifetimes {
                                [lt, ..] => lt.clone(),
                                [] => Lifetime::elided(),
                            };
                            BackingType::FnRef { lifetime }
                        }
                        ir::BackingType::StdFunctionRef => {
                            let lifetime = match lifetimes {
                                [lt, ..] => lt.clone(),
                                [] => Lifetime::elided(),
                            };
                            BackingType::StdFunctionRef { lifetime }
                        }
                    },
                    cpp_fn_trait,
                    rust_fn_trait,
                    return_type,
                    param_types,
                    param_is_mut_thread_safe_ref: param_is_mut_thread_safe_ref.into(),
                    invoker_ident: format_ident!(
                        "__crubit_invoker_{}{target_identifier}{disambiguator}",
                        record.rs_name().as_str(),
                    ),
                    manager_ident: match c.backing_type() {
                        ir::BackingType::DynCallable | ir::BackingType::AnyInvocable => {
                            Some(format_ident!(
                                "__crubit_manager_{}{target_identifier}{disambiguator}",
                                record.rs_name().as_str(),
                            ))
                        }
                        ir::BackingType::FunctionRef
                        | ir::BackingType::FnRef
                        | ir::BackingType::StdFunctionRef => None,
                    },
                }))
            }
        };

        Ok(Some(bridge_rs_type_kind))
    }

    /// Resolves the template type arguments `type_args` for a vocabulary type (such as
    /// `std::optional<T>` or `std::pair<T1, T2>`) that has a layout-compatible Rust representation
    /// gated by `layout_compat_feature` (or always enabled if `None`), or returns `Ok(None)` when
    /// the type should use its
    /// layout-compatible representation instead of composable bridging.
    ///
    /// Returning `None` makes `BridgeRsTypeKind::new` return `Ok(None)`, so the caller falls back
    /// to the `RsTypeKind::Record` path, which maps `std::optional<T>` to
    /// `UniformReprTemplateType::StdOptional` (`cc_std::std::optional<T>` /
    /// `cc_std::std::trivial_optional<T>`) and `std::pair<T1, T2>` to its layout-compatible C++
    /// template specialization struct.
    ///
    /// This is unconditional in positions which cannot hold a bridged type
    /// (`options.requires_layout_compatible`), where the alternative is opaque padding bytes or no
    /// bindings at all. Elsewhere, an enabled feature replaces the composable bridging (to
    /// `(T1, T2)`) which targets may already depend on. `std::optional<T>` has completed that
    /// migration, so it no longer needs a feature.
    ///
    /// TODO(b/570673464): Eliminate the `keeps_bridging` fallback once all bridged
    /// types can be used as layout-compatible template arguments. Today, a type argument `T` can
    /// only be a template argument if it is layout-compatible. If any type argument is a bridged
    /// type with no layout-compatible form (e.g. an owned protobuf message, or a `CRUBIT_BRIDGE`
    /// type), the layout-compatible wrapper would have no bindings at all, so we keep the
    /// composable bridging instead.
    fn bridge_type_args_if_not_layout_compatible<const N: usize>(
        db: &BindingsGenerator<'_>,
        record: &Record,
        options: &LifetimeOptions,
        layout_compat_feature: Option<CrubitFeature>,
        type_args: [CcType; N],
    ) -> Result<Option<[RsTypeKind; N]>> {
        let inners = type_args.map(|t| db.rs_type_kind(t));
        for inner in &inners {
            if let Ok(inner) = inner
                && inner.contains_c_array().is_some()
            {
                inner.ensure_complete_type_arg(db, record.cc_name().as_str())?;
            }
        }
        if options.requires_layout_compatible {
            return Ok(None);
        }
        let layout_compat_enabled = layout_compat_feature.is_none_or(|feature| {
            db.ir().target_crubit_features(db.ir().current_target()).contains(feature)
        });
        if layout_compat_enabled {
            let keeps_bridging = inners.iter().any(|inner| {
                inner.as_ref().is_ok_and(|inner| {
                    let mut layout_compatible_inner = inner.clone();
                    layout_compatible_inner.force_layout_compatible();
                    layout_compatible_inner.pass_by_value_bridges()
                })
            });
            if !keeps_bridging {
                return Ok(None);
            }
        }
        let mut resolved = Vec::with_capacity(N);
        for inner in inners {
            let inner = inner?;
            inner.ensure_complete_type_arg(db, record.cc_name().as_str())?;
            resolved.push(inner);
        }
        Ok(Some(resolved.try_into().expect("collecting a vec of size N into a same-sized array")))
    }

    /// Returns true if a C++ type alias to this bridge type can be bound as a Rust type alias to
    /// the bridged type.
    ///
    /// Bridge types are "seen through" by [`RsTypeKind::new_type_alias`], so such an alias never
    /// appears in a generated signature: it exists purely so that a name for the bridged type is
    /// available to hand-written Rust. The cases below are the ones where introducing that name is
    /// both possible and unambiguous.
    pub fn is_aliasable(&self) -> bool {
        match self {
            // Owned callables (`Box<dyn Fn...>`) are anonymous, so the alias is the only way to
            // name the type. Borrowed callables carry a lifetime that the alias would have to
            // declare, which is currently unsupported.
            BridgeRsTypeKind::Callable(c) => !c.is_borrowed(),
            // These spell out either to a path in another crate, or to a structural type. Neither
            // can collide with the name of the alias itself.
            BridgeRsTypeKind::Bridge { .. }
            | BridgeRsTypeKind::ProtoMessageBridge { .. }
            | BridgeRsTypeKind::StdOptional(_)
            | BridgeRsTypeKind::StdPair(..) => true,
            // `std::string` bridges to `cc_std::std::string`, which is named after the C++ alias
            // itself. Binding the alias would define `string` twice in `cc_std`'s `std` module.
            BridgeRsTypeKind::StdString { .. } => false,
            // `c9::Co<'a, T>` carries a lifetime that the alias would have to declare. From an
            // alias, `have_reference_param` is always false, so we would silently pick `'static`.
            BridgeRsTypeKind::C9Co { .. } => false,
        }
    }
}

fn new_c9_co_record(
    options: &LifetimeOptions,
    record: &Record,
    template_args: &Option<Rc<[CcType]>>,
    lifetimes: &[Lifetime],
    db: &BindingsGenerator<'_>,
) -> Result<Option<BridgeRsTypeKind>> {
    let Some(ts) = record.template_specialization() else {
        return Ok(None);
    };
    let TemplateSpecializationKind::C9Co(c) = ts.kind() else {
        return Ok(None);
    };
    let element_type = choose_one_type(&c.element_type, template_args)?;
    let arg_type_kind = db.rs_type_kind_with_lifetime_elision(
        element_type.clone(),
        LifetimeOptions { have_reference_param: false, is_param: false, ..*options },
    )?;
    if let RsTypeKind::Error { error, .. } = arg_type_kind {
        let element_name = db.cc_type_debug_name(&element_type);
        let desc = error.to_string().replace("\n", "\n  ");
        return Err(error_report::because(
            anyhow!(
                "`c9::Co<{element_name}>` is unsupported because `{element_name}` is unavailable:\n\
                  {desc}"
            ),
            error.clone(),
        ));
    };
    if let Some(c_array) = arg_type_kind.contains_c_array() {
        bail!(
            "C-style array types are not supported in `c9::Co` yet: {} (b/575922365)",
            c_array.display_cc_type_name_for_rs_type(),
        );
    }
    if arg_type_kind.contains_borrowed_callable().is_some() {
        bail!("borrowed callable type cannot be used inside `c9::Co`");
    }
    let lifetime = if options.assume_lifetimes {
        if lifetimes.is_empty() {
            Some(Lifetime::new("static"))
        } else {
            Some(lifetimes[0].clone())
        }
    } else {
        None
    };
    Ok(Some(BridgeRsTypeKind::C9Co {
        has_reference_param: options.have_reference_param,
        result_type: Rc::new(arg_type_kind),
        lifetime,
    }))
}

impl RsTypeKind {
    /// Directly creates an `RsTypeKind` from an `Item` that defines a type.
    ///
    /// WARNING: this is a low-level function that bypasses the validity checks
    /// that are normally performed by `BindingsGenerator::rs_type_kind()`. In particular,
    /// this function should only be called by functions that are themselves called by
    /// `rs_type_kind()`, in order to avoid cycles while introspecting types.
    ///
    /// Returns an error if the item does not define a type (e.g. it is a function declaration),
    /// or if the `RsTypeKind` cannot be created (e.g. a type alias which points to a type that
    /// cannot receive an `RsTypeKind`).
    pub fn from_item_raw(
        db: &BindingsGenerator<'_>,
        item: Item,
        options: &LifetimeOptions,
        template_args: &Option<Rc<[CcType]>>,
        lifetimes: &[Lifetime],
    ) -> Result<Self> {
        match item {
            Item::IncompleteRecord(incomplete_record) => {
                RsTypeKind::new_incomplete_record(db, incomplete_record)
            }
            Item::Record(record) => {
                RsTypeKind::new_record(db, record, options, template_args, lifetimes)
            }
            Item::Enum(enum_) => RsTypeKind::new_enum(db, enum_),
            Item::TypeAlias(type_alias) => {
                RsTypeKind::new_type_alias(db, type_alias, options, lifetimes)
            }
            Item::ExistingRustType(existing_rust_type) => RsTypeKind::new_existing_rust_type(
                db,
                existing_rust_type,
                options,
                template_args,
                lifetimes,
            ),
            other_item => bail!("`{}` does not define a type", db.debug_name(other_item.id())),
        }
    }

    /// Records that this type's use site may be null, so that a `std::unique_ptr` or
    /// `std::shared_ptr` is spelled `Nullable<...>` in the generated bindings.
    ///
    /// This is applied after the fact rather than threaded through construction because the two
    /// facts come from different places: `unique_ptr`-ness is a property of the record, shared by
    /// every use of the instantiation, while nullability belongs to one particular use.
    ///
    /// Returns `self` unchanged for any other type: only smart pointers have a `Nullable` spelling.
    pub fn into_nullable_smart_pointer(mut self) -> Self {
        if let RsTypeKind::Record { uniform_repr_template_type: Some(template_type), .. } =
            &mut self
        {
            match Rc::make_mut(template_type) {
                UniformReprTemplateType::StdUniquePtr { is_nullable, .. }
                | UniformReprTemplateType::StdSharedPtr { is_nullable, .. } => *is_nullable = true,
                _ => {}
            }
        }
        self
    }

    fn new_type_alias(
        db: &BindingsGenerator<'_>,
        type_alias: FfiRc<TypeAlias>,
        options: &LifetimeOptions,
        lifetimes: &[Lifetime],
    ) -> Result<Self> {
        let ir = db.ir();
        let alias_assumes_lifetimes = ir
            .target_crubit_features(type_alias.as_ref().owning_target())
            .contains(crubit_feature::CrubitFeature::AssumeLifetimes);
        let alias_arity =
            if alias_assumes_lifetimes || type_alias.rs_name().as_str() == "raw_string_view" {
                db.decl_lifetime_arity(type_alias.id()).unwrap_or(0)
            } else {
                0
            };
        let mut underlying_cc_type = type_alias.underlying_type().clone();
        let formal_lifetimes = type_alias.lifetime_inputs();
        if underlying_cc_type.explicit_lifetimes().is_empty() {
            underlying_cc_type.set_explicit_lifetimes(
                lifetimes
                    .iter()
                    .map(|lt| ir_ffi_support::FfiString::from(lt.0.as_ref()))
                    .collect::<ir_ffi_support::FfiVec<_>>(),
            );
        } else if !formal_lifetimes.is_empty() {
            // Substitute formal alias lifetime parameters (such as `__alias0` synthesized by
            // `lifetime_defaults_transform`) with the actual lifetimes at this use site. If the
            // use site omits them, clear `explicit_lifetimes` so the underlying type resolves as
            // unknown rather than leaking formal alias lifetime names into callers.
            let substituted: Option<ir_ffi_support::FfiVec<ir_ffi_support::FfiString>> =
                underlying_cc_type
                    .explicit_lifetimes()
                    .iter()
                    .map(|lt| {
                        if let Some(idx) = formal_lifetimes.iter().position(|formal| formal == lt) {
                            lifetimes
                                .get(idx)
                                .map(|actual| ir_ffi_support::FfiString::from(actual.0.as_ref()))
                        } else {
                            Some(lt.clone())
                        }
                    })
                    .collect();
            underlying_cc_type.set_explicit_lifetimes(substituted.unwrap_or_default());
        }
        // If the generated Rust type alias declaration takes no lifetime parameters, its RHS was
        // lowered with `is_param: false` (e.g., `pub type Alias = Unsafe<Foo<'static>>;`), so
        // evaluate `underlying_type` with `is_param: false` to stay consistent with that spelling.
        let underlying_options = if alias_arity == 0 {
            LifetimeOptions { is_param: false, ..*options }
        } else {
            *options
        };
        let underlying_type =
            db.rs_type_kind_with_lifetime_elision(underlying_cc_type, underlying_options)?;
        // Note: we don't need to call `.unalias()` for these checks, because we already checked
        // this, recursively.

        // Bridge types cannot be aliased
        if underlying_type.is_bridge_type() {
            return Ok(underlying_type);
        }
        // Records cannot be aliased unless they are part of the same translation unit as the alias.
        // This is not for an especially principled reason: unless it's in the same translation
        // unit, we don't know if the record is incomplete from the point of view of the alias.
        // For example, perhaps the alias is to a forward declaration, and then later, we completed
        // the forward declaration.
        if let RsTypeKind::Record { record, .. } = &underlying_type
            && record.as_ref().owning_target() != type_alias.as_ref().owning_target()
            && db.defining_target(record.id()).as_ref() != Some(type_alias.as_ref().owning_target())
        {
            return Ok(underlying_type);
        }
        let crate_path = Rc::new(CratePath::new(
            ir,
            db.namespace_qualifier(&*type_alias),
            rs_imported_crate_name(type_alias.as_ref().owning_target(), ir),
        ));
        let alias_lifetimes: Rc<[Lifetime]> = if alias_arity > 0
            && lifetimes.len() != alias_arity
            && !options.assume_lifetimes
            && options.is_param
            && !options.is_return_type
            && matches!(
                underlying_type.unalias(),
                RsTypeKind::ExistingRustType {
                    lifetime_kind: ExistingRustTypeLifetimes::UnknownElided,
                    ..
                }
            ) {
            vec![Lifetime::elided(); alias_arity].into()
        } else {
            lifetimes.into()
        };
        Ok(RsTypeKind::TypeAlias {
            type_alias,
            crate_path,
            underlying_type: Rc::new(underlying_type),
            lifetimes: alias_lifetimes,
        })
    }

    fn new_record(
        db: &BindingsGenerator<'_>,
        record: FfiRc<Record>,
        options: &LifetimeOptions,
        template_args: &Option<Rc<[CcType]>>,
        lifetimes: &[Lifetime],
    ) -> Result<Self> {
        let ir = db.ir();
        if let Some(bridge_type) =
            BridgeRsTypeKind::new(&record, options, template_args, db, lifetimes)?
        {
            return Ok(RsTypeKind::BridgeType { bridge_type, original_type: record });
        }

        let crate_path = Rc::new(CratePath::new(
            ir,
            db.namespace_qualifier(&*record),
            rs_imported_crate_name(record.as_ref().owning_target(), ir),
        ));

        let in_cc_std = db.ir().is_current_target(record.as_ref().owning_target())
            && record.as_ref().owning_target().is_cc_std();

        let uniform_repr_template_type = UniformReprTemplateType::new(
            db,
            record.cc_name().as_str(),
            record.template_specialization().as_ref().map(|ts| ts.kind()),
            options,
            template_args,
            lifetimes,
            in_cc_std,
        )?;
        let customize_methods = CustomizeMethodsKind::new(
            db,
            record.cc_name().as_str(),
            record.template_specialization().as_ref().map(|ts| ts.kind()),
            options,
            template_args,
        )?;

        Ok(RsTypeKind::Record {
            uniform_repr_template_type,
            owned_ptr_type: record
                .owned_ptr_config()
                .as_ref()
                .map(|cfg| Rc::from(cfg.owned_ptr_type())),
            record,
            crate_path,
            lifetimes: lifetimes.into(),
            customize_methods,
        })
    }

    fn new_incomplete_record(
        db: &BindingsGenerator<'_>,
        incomplete_record: FfiRc<IncompleteRecord>,
    ) -> Result<Self> {
        let ir = db.ir();
        let crate_path = Rc::new(CratePath::new(
            ir,
            db.namespace_qualifier(&*incomplete_record),
            rs_imported_crate_name(incomplete_record.as_ref().owning_target(), ir),
        ));
        Ok(RsTypeKind::IncompleteRecord { incomplete_record, crate_path })
    }

    fn new_enum(db: &BindingsGenerator<'_>, enum_: FfiRc<Enum>) -> Result<Self> {
        let ir = db.ir();
        let crate_path = Rc::new(CratePath::new(
            ir,
            db.namespace_qualifier(enum_.as_ref()),
            rs_imported_crate_name(enum_.as_ref().owning_target(), ir),
        ));
        Ok(RsTypeKind::Enum { enum_, crate_path })
    }

    /// Resolves the single type template argument of a pointer-like `ExistingRustType` such as
    /// `rs::SliceRef<T>` or `rs::Box<T>` into a layout-compatible pointee `RsTypeKind`, returning
    /// it alongside the C++ argument type.
    fn layout_compatible_pointee_template_arg(
        db: &BindingsGenerator<'_>,
        existing_rust_type: &ExistingRustType,
        options: &LifetimeOptions,
    ) -> Result<(Self, CcType)> {
        let cc_name = existing_rust_type.cc_name();
        let [template_arg] = existing_rust_type.template_args() else {
            bail!(
                "`{cc_name}` has {} template arguments, expected 1",
                existing_rust_type.template_args().len()
            );
        };
        let TemplateArg::Type(inner_cc_type) = template_arg else {
            bail!("`{cc_name}` should have a type as its singular template argument");
        };

        let mut inner_rs_type_kind = db.rs_type_kind_with_lifetime_elision(
            inner_cc_type.clone(),
            LifetimeOptions {
                is_return_type: false,
                is_param: false,
                requires_layout_compatible: true,
                ..*options
            },
        )?;
        inner_rs_type_kind.force_layout_compatible();
        Ok((inner_rs_type_kind, inner_cc_type.clone()))
    }

    /// Creates an `RsTypeKind::Box` for `rs::Box<T>`, `rs::PinBox<T>`, `rs::SliceBox<T>`, or
    /// `rs::StrBox`, validating that the pointee `T` (if any) can be owned by the corresponding
    /// Rust box type.
    fn new_box(
        db: &BindingsGenerator<'_>,
        kind: BoxKind,
        existing_rust_type: FfiRc<ExistingRustType>,
        options: &LifetimeOptions,
    ) -> Result<Self> {
        let pointee = match kind {
            BoxKind::StrBox => None,
            BoxKind::Box | BoxKind::PinBox | BoxKind::SliceBox => {
                let (inner_rs_type_kind, _) =
                    Self::layout_compatible_pointee_template_arg(db, &existing_rust_type, options)?;
                if kind == BoxKind::SliceBox {
                    ensure!(
                        inner_rs_type_kind.allowed_behind_multi_element_ptr(),
                        "SliceBox pointee type is not allowed behind a multi element pointer: {}",
                        inner_rs_type_kind.display(db),
                    );
                } else {
                    ensure!(
                        inner_rs_type_kind.allowed_behind_single_element_ptr(),
                        "Box pointee type is not allowed behind a single element pointer: {}",
                        inner_rs_type_kind.display(db),
                    );
                }
                ensure!(
                    !inner_rs_type_kind.pass_by_value_bridges(),
                    "Box pointee type parameter `{}` is a bridged type and is not layout-compatible between Rust and C++.",
                    inner_rs_type_kind.display(db),
                );
                inner_rs_type_kind.ensure_complete_type_arg(db, existing_rust_type.cc_name())?;
                if (kind == BoxKind::Box || kind == BoxKind::SliceBox)
                    && !inner_rs_type_kind.is_unpin()
                {
                    let cc_name = inner_rs_type_kind.display(db);
                    if kind == BoxKind::Box {
                        bail!("`rs::Box<T>` cannot be used with `T` = `{cc_name}` because `T` is not Rust-movable (`!Unpin`): Rust could move the pointee out of the box, which would relocate a C++ object whose move constructor is non-trivial or deleted. Use `rs::PinBox<T>` (`Pin<Box<T>>`) instead. See crubit.rs/types/box#pinbox.");
                    } else {
                        bail!("`rs::SliceBox<T>` cannot be used with `T` = `{cc_name}` because `T` is not Rust-movable (`!Unpin`): Rust could move the pointee out of the box, which would relocate a C++ object whose move constructor is non-trivial or deleted. See crubit.rs/types/box#pinbox.");
                    }
                }
                Some(Rc::new(inner_rs_type_kind))
            }
        };
        Ok(RsTypeKind::Box { kind, pointee, existing_rust_type })
    }

    fn new_existing_rust_type(
        db: &BindingsGenerator<'_>,
        existing_rust_type: FfiRc<ExistingRustType>,
        options: &LifetimeOptions,
        template_args: &Option<Rc<[CcType]>>,
        lifetimes: &[Lifetime],
    ) -> Result<Self> {
        let box_kind = match existing_rust_type.rs_name() {
            BOX_NAME_RS => Some(BoxKind::Box),
            PIN_BOX_NAME_RS => Some(BoxKind::PinBox),
            SLICE_BOX_NAME_RS => Some(BoxKind::SliceBox),
            STR_BOX_NAME_RS => Some(BoxKind::StrBox),
            _ => None,
        };
        if let Some(kind) = box_kind {
            return Self::new_box(db, kind, existing_rust_type, options);
        }
        if existing_rust_type.rs_name() == SLICE_REF_NAME_RS {
            let (inner_rs_type_kind, inner_cc_type) =
                Self::layout_compatible_pointee_template_arg(db, &existing_rust_type, options)?;
            if let Some(c_array) = inner_rs_type_kind.contains_c_array() {
                bail!(
                    "SliceRef pointee type cannot contain a C-style array: {} (b/575922365)",
                    c_array.display_cc_type_name_for_rs_type(),
                );
            }
            ensure!(
                inner_rs_type_kind.allowed_behind_multi_element_ptr(),
                "SliceRef pointee type is not allowed behind a multi element pointer: {}",
                inner_rs_type_kind.display(db),
            );

            return Ok(RsTypeKind::Pointer {
                pointee: Rc::new(inner_rs_type_kind),
                kind: RustPtrKind::Slice,
                mutability: if inner_cc_type.is_const() {
                    Mutability::Const
                } else {
                    Mutability::Mut
                },
            });
        }

        // Determine the target owning the Rust type to support crate name remapping
        // when crate name mangling is enabled (e.g. `use_label_encoded_names_for_deps`).
        //
        // 1. Explicit hint: Specified via `CRUBIT_INTERNAL_RUST_TYPE_LABEL_HINT` (or
        //    `CRUBIT_INTERNAL_RUST_TYPE_WITH_HINT`). This is required when the C++ type's owning
        //    target differs from the target providing its Rust bindings (e.g. `absl::StatusOr` in
        //    `@abseil-cpp//absl/status:statusor` whose Rust type `NewStatusOr` is provided by
        //    `@abseil-cpp//absl/status:status`).
        // 2. Fallback heuristic: When no explicit hint is provided, infer the target from
        //    `existing_rust_type.owning_target()` if the crate prefix of `rs_name` matches
        //    `owning_target.target_name()` (e.g. `absl::Status` in
        //    `@abseil-cpp//absl/status:status` mapped to `::status::absl::NewStatus`).
        //
        //    The heuristic only applies to crate-absolute paths (those spelled
        //    `::the_crate::...`), because only those begin with a crate name. See
        //    `CRUBIT_INTERNAL_RUST_TYPE` in `support/annotations_internal.h` for how a path is
        //    spelled and `fully_qualify_type` below for how each spelling is resolved:
        //      * A path beginning with `crate::` is resolved against the crate root of the defining
        //        target, which `fully_qualify_type` already spells with that target's (possibly
        //        mangled) crate name, so no hint is needed.
        //      * Any other path is relative to that same crate root, so its first segment is a
        //        module. Rewriting it into a crate name would both drop the module and make
        //        `fully_qualify_type` prepend the crate a second time. For example, proto enums are
        //        imported as `ExistingRustType`s whose `rs_name` is a relative
        //        `my_message::MyEnum`, and `my_message` can coincidentally equal the
        //        `proto_library` target name.
        let label_hint = if let Some(hint_str) = existing_rust_type.label_hint() {
            ensure!(
                hint_str.starts_with("//"),
                "Invalid CRUBIT_INTERNAL_RUST_TYPE label hint format: `{}`. Expected `//package:target` or `//package`",
                hint_str
            );
            let label = BazelLabel::from(hint_str);
            validate_path_prefix(
                existing_rust_type.rs_name(),
                &label,
                "Rust path",
                "CRUBIT_INTERNAL_RUST_TYPE",
            )?;
            Some(label)
        } else if let Some(path_without_colon) = existing_rust_type.rs_name().strip_prefix("::") {
            let mut parts = path_without_colon.split("::");
            let first = parts.next();
            let has_remainder = parts.next().is_some();
            if has_remainder {
                existing_rust_type.owning_target().filter(|owning_target| {
                    first.is_some_and(|part| part == owning_target.target_name())
                })
            } else {
                None
            }
        } else {
            None
        };

        let uninterpolated_rust_type = if let Some(label) = label_hint {
            let resolved_rs_name =
                resolve_bridge_rust_name(existing_rust_type.rs_name(), &Some(label), db.ir());
            fully_qualify_type(
                db,
                ir::Item::ExistingRustType(existing_rust_type.clone()),
                &resolved_rs_name,
            )
        } else {
            fully_qualify_type(
                db,
                ir::Item::ExistingRustType(existing_rust_type.clone()),
                existing_rust_type.rs_name(),
            )
        };

        // The importer records the type argument as written at this use (see
        // `WithAsWrittenTemplateArgs` in `importer.cc`) when it says something the
        // specialization's own argument cannot, such as the nullability in
        // `absl::StatusOr<absl_nonnull std::unique_ptr<T>>`. Prefer it over the specialization's.
        let as_written_type_arg = match existing_rust_type.template_args() {
            [TemplateArg::Type(fallback)] if template_args.is_some() => {
                Some(choose_one_type(fallback, template_args)?)
            }
            _ => None,
        };
        let args = existing_rust_type
            .template_args()
            .iter()
            .map(|subst| {
                match subst {
                    TemplateArg::Type(type_param) => {
                        let type_param = as_written_type_arg.as_ref().unwrap_or(type_param);
                        let mut rs_type_kind = db.rs_type_kind_with_lifetime_elision(
                            type_param.clone(),
                            LifetimeOptions {
                                is_return_type: false,
                                is_param: false,
                                requires_layout_compatible: true,
                                ..*options
                            },
                        )?;
                        rs_type_kind.force_layout_compatible();
                        ensure!(
                            !rs_type_kind.pass_by_value_bridges(),
                            "Type parameter `{}` is a bridged type (such as a Protobuf message or std::string) and is not layout-compatible between Rust and C++. See crubit.rs/types.",
                            rs_type_kind.display(db),
                        );
                        rs_type_kind.ensure_complete_type_arg(db, existing_rust_type.cc_name())?;
                        Ok((
                            rs_type_kind.to_token_stream(db),
                            rs_type_kind.is_complete(),
                            Some(rs_type_kind),
                        ))
                    }
                    TemplateArg::Int(i) => {
                        let tokens = if *i < 0 {
                            let abs = Literal::u64_unsuffixed(i.unsigned_abs());
                            quote! { -#abs }
                        } else {
                            Literal::u64_unsuffixed(*i as u64).into_token_stream()
                        };
                        Ok((tokens, true, None))
                    }
                    TemplateArg::Bool(b) => Ok((b.to_token_stream(), true, None)),
                }
            })
            .collect::<Result<Vec<_>>>()?;

        let is_complete = args.iter().all(|(_, complete, _)| *complete);
        let type_args: Rc<[RsTypeKind]> =
            args.into_iter().filter_map(|(_, _, kind)| kind).collect();
        let uninterpolated_rust_type: Rc<str> = uninterpolated_rust_type.to_string().into();

        let arity = existing_rust_type.lifetime_inputs().len();
        let (resolved_lifetimes, lifetime_kind): (Rc<[Lifetime]>, ExistingRustTypeLifetimes) =
            if arity == 0 {
                (Rc::from([]), ExistingRustTypeLifetimes::Known)
            } else if lifetimes.len() == arity {
                (Rc::from(lifetimes), ExistingRustTypeLifetimes::Known)
            } else if options.is_callable_param {
                // A callable's parameter only needs to live for the duration of the call, which
                // elided lifetimes in `dyn Fn(..)` express (they are higher-ranked).
                (vec![Lifetime::elided(); arity].into(), ExistingRustTypeLifetimes::Known)
            } else if !options.assume_lifetimes && options.is_param && !options.is_return_type {
                // In targets without `assume_lifetimes`, top-level function parameters accept any
                // lifetime via `'_` (with the enclosing function marked `unsafe`), while return
                // types, fields, aliases, and nested positions wrap in
                // `::crubit_support::Unsafe<T<'static>>`.
                (vec![Lifetime::elided(); arity].into(), ExistingRustTypeLifetimes::UnknownElided)
            } else {
                (Rc::from([]), ExistingRustTypeLifetimes::UnknownWrapped)
            };

        // Validate interpolation eagerly so invalid `CRUBIT_INTERNAL_RUST_TYPE` annotations fail
        // during `rs_type_kind` / `has_bindings` rather than panicking in `to_token_stream`.
        let _ = interpolate_existing_rust_type(
            db,
            &existing_rust_type,
            &uninterpolated_rust_type,
            &type_args,
            &resolved_lifetimes,
            lifetime_kind,
        )?;

        Ok(RsTypeKind::ExistingRustType {
            existing_rust_type,
            uninterpolated_rust_type,
            type_args,
            lifetimes: resolved_lifetimes,
            lifetime_kind,
            is_complete,
        })
    }

    /// The types which this type stores *in place*, and whose properties it therefore inherits.
    ///
    /// For example, `absl::StatusOr<T>` and `std::optional<T>` stores `T` in place, so whether
    /// `std::optional<T>` is `Unpin` depends on whether `T` is `Unpin`.
    ///
    /// Generics which keep their payload behind indirection (`std::vector<T>`,
    /// `std::unique_ptr<T>`) or require it to be trivial (`std::atomic<T>`) are deliberately not
    /// included: their own behavior does not depend on `T`. Neither are bridged containers, whose
    /// payload already had to be Rust-movable to be memcpy'd through the bridge buffer, and whose
    /// Rust spelling is a native Rust type rather than the C++ one.
    pub fn inline_payloads(&self) -> &[RsTypeKind] {
        match self.unalias() {
            RsTypeKind::CArray { element_type, .. } => std::slice::from_ref(element_type),
            RsTypeKind::ExistingRustType { type_args, .. } => type_args,
            RsTypeKind::Box { .. } => &[],
            _ => &[],
        }
    }

    /// Returns true if the type is known to be `Unpin`, false otherwise.
    pub fn is_unpin(&self) -> bool {
        // A type which stores its payload in place is no more movable than the payload.
        if !self.inline_payloads().iter().all(RsTypeKind::is_unpin) {
            return false;
        }
        match self.unalias() {
            RsTypeKind::Error { .. } | RsTypeKind::IncompleteRecord { .. } => false,
            RsTypeKind::Record { record, uniform_repr_template_type, .. } => {
                match uniform_repr_template_type.as_deref() {
                    // `optional<T>` stores `T` inline, so it inherits `T`'s movability. Every
                    // other uniform-repr template stores its payload out of line (or has no
                    // payload at all), and so is `Unpin` regardless of its type arguments.
                    Some(UniformReprTemplateType::StdOptional { element_type }) => {
                        element_type.is_unpin()
                    }
                    Some(UniformReprTemplateType::StdVariant { element_types }) => {
                        element_types.iter().all(RsTypeKind::is_unpin)
                    }
                    Some(_) => true,
                    None => record.is_unpin(),
                }
            }
            RsTypeKind::BridgeType {
                bridge_type: BridgeRsTypeKind::StdString { layout_compatible, .. },
                ..
            } => !*layout_compatible,
            RsTypeKind::BridgeType {
                bridge_type: BridgeRsTypeKind::ProtoMessageBridge { .. },
                ..
            } => true,
            _ => true,
        }
    }

    /// Recursively follows type aliases until an underlying nonalias type is reached.
    pub fn unalias(&self) -> &Self {
        let mut unaliased = self;
        while let RsTypeKind::TypeAlias { underlying_type, .. } = unaliased {
            unaliased = underlying_type;
        }
        unaliased
    }

    /// Returns `self` with all [`Lifetime`]s replaced with `'static`.
    ///
    /// If `strip_aliases` is `true`, all [`RsTypeKind::TypeAlias`] variants
    /// are recursively replaced with their `underlying_type`.
    pub fn all_static_lifetimes(&self, strip_aliases: bool) -> Rc<RsTypeKind> {
        if self.lifetimes().all(|l| l.0.as_ref() == "static")
            && (!strip_aliases
                || !self.dfs_iter().any(|k| matches!(k, RsTypeKind::TypeAlias { .. })))
        {
            return Rc::new(self.clone());
        }
        all_static_lifetimes_internal(
            self,
            strip_aliases,
            /* canonicalize_primitives= */ false,
        )
    }

    /// Returns a canonicalized representation of `self` for [`crate::function_types::FunctionId`]
    /// deduplication: all lifetimes are replaced with `'static`, type aliases are stripped, and
    /// `ffi_11` primitive type aliases (such as `c_ushort` vs `u16` for `unsigned short` vs
    /// `char16_t`) are normalized to their underlying Rust primitive types.
    pub fn canonical_for_function_id(&self) -> Rc<RsTypeKind> {
        all_static_lifetimes_internal(
            self, /* strip_aliases= */ true, /* canonicalize_primitives= */ true,
        )
    }

    /// Returns `true` if `self` and `other` are the same type, ignoring all [`Lifetime`]s
    /// (see also `all_static_lifetimes`).
    ///
    /// This can be used to find a C++ function by its parameter types, because C++ functions
    /// can't be overloaded on lifetimes.
    ///
    /// If `strip_aliases` is `true`, [`RsTypeKind::TypeAlias`] variants are also ignored.
    pub fn eq_ignoring_lifetimes(&self, other: &RsTypeKind, strip_aliases: bool) -> bool {
        self.all_static_lifetimes(strip_aliases) == other.all_static_lifetimes(strip_aliases)
    }

    pub fn is_bridge_type(&self) -> bool {
        self.as_bridge_type().is_some()
    }

    /// Returns the [`BridgeRsTypeKind`] this type bridges to, looking through any type aliases.
    pub fn as_bridge_type(&self) -> Option<&BridgeRsTypeKind> {
        match self.unalias() {
            RsTypeKind::BridgeType { bridge_type, .. } => Some(bridge_type),
            _ => None,
        }
    }

    pub fn is_layout_compatible(&self) -> bool {
        match self.unalias() {
            RsTypeKind::BridgeType { bridge_type, .. } => match bridge_type {
                BridgeRsTypeKind::StdString { layout_compatible, .. } => *layout_compatible,
                BridgeRsTypeKind::ProtoMessageBridge { kind, .. } => match kind {
                    ProtoBridgeKind::Owned => false,
                    ProtoBridgeKind::View(_) | ProtoBridgeKind::Mut(_) => true,
                },
                _ => false,
            },
            _ => true,
        }
    }

    pub fn force_layout_compatible(&mut self) {
        match self {
            RsTypeKind::BridgeType {
                bridge_type: BridgeRsTypeKind::StdString { layout_compatible, .. },
                ..
            } => {
                *layout_compatible = true;
            }
            RsTypeKind::TypeAlias { underlying_type, .. } => {
                Rc::make_mut(underlying_type).force_layout_compatible();
            }
            RsTypeKind::CArray { element_type, .. } => {
                Rc::make_mut(element_type).force_layout_compatible();
            }
            _ => {}
        }
    }

    pub fn needs_destruction(&self) -> bool {
        // A type which stores its payload in place has to destroy it.
        if self.inline_payloads().iter().any(RsTypeKind::needs_destruction) {
            return true;
        }
        match self.unalias() {
            RsTypeKind::Record { record, uniform_repr_template_type, .. } => {
                // `cc_std::std::optional<T>` has a `Drop` impl which destroys the engaged
                // value, even when the C++ `std::optional<T>` is trivially destructible.
                // `cc_std::std::trivial_optional<T>` does not.
                if uniform_repr_template_type
                    .as_deref()
                    .is_some_and(|t| t.is_non_trivial_optional() || t.is_non_trivial_variant())
                {
                    return true;
                }
                !matches!(
                    record.destructor(),
                    ir::SpecialMemberFunc::Trivial | ir::SpecialMemberFunc::Unavailable
                )
            }
            RsTypeKind::BridgeType { original_type, .. } => !matches!(
                original_type.destructor(),
                ir::SpecialMemberFunc::Trivial | ir::SpecialMemberFunc::Unavailable
            ),
            RsTypeKind::Error { .. } => true,
            _ => false,
        }
    }

    pub fn pass_by_value_bridges(&self) -> bool {
        self.is_bridge_type() && !self.is_layout_compatible()
    }

    /// Ensures that this type is a complete type and does not contain an error.
    ///
    /// Generics such as `std::unique_ptr<T>`, `std::shared_ptr<T>`, `std::optional<T>`,
    /// `std::pair<T1, T2>`, or `ExistingRustType` generics (e.g. `NewStatusOr<T>`) require
    /// their type arguments to be complete types.
    pub fn ensure_complete_type_arg(
        &self,
        db: &BindingsGenerator<'_>,
        container_name: &str,
    ) -> Result<()> {
        if let RsTypeKind::Error { error, cc_name, .. } = self.unalias() {
            let desc = error.to_string().replace("\n", "\n  ");
            return Err(error_report::because(
                error_report::anyhow!("Type `{container_name}` has an unsupported template argument `{cc_name}`:\n  {desc}"),
                error.clone()
            ));
        }
        let type_name = self.display(db);
        ensure!(
            self.is_complete(),
            "Type `{container_name}` uses forward-declared type `{type_name}` as an argument to a layout-compatible generic type. This is not supported. For more on why, see crubit.rs/types#incomplete_types.",
        );
        if let Some(c_array) = self.contains_c_array() {
            bail!(
                "Type `{container_name}` uses C-style array type `{}` as \
            an argument to a generic type, which is not yet supported (b/575922365)",
                c_array.display_cc_type_name_for_rs_type(),
            );
        }
        Ok(())
    }

    /// If `self` is or contains a borrowed callable, returns the first such [`Callable`].
    pub fn contains_borrowed_callable(&self) -> Option<&Callable> {
        self.dfs_iter().find_map(|t| match t {
            RsTypeKind::BridgeType { bridge_type: BridgeRsTypeKind::Callable(c), .. }
                if c.is_borrowed() =>
            {
                Some(c.as_ref())
            }
            _ => None,
        })
    }

    /// If `self` is or contains a [`RsTypeKind::CArray`], returns the first such [`RsTypeKind`].
    pub fn contains_c_array(&self) -> Option<&RsTypeKind> {
        self.dfs_iter().find(|t| matches!(t, RsTypeKind::CArray { .. }))
    }

    /// Returns a [`Display`]able C++ type name reconstructed from this [`RsTypeKind`].
    ///
    /// Note: This is a simplified counterpart to [`BindingsGenerator::cc_type_debug_name`] for
    /// callers that only have an [`RsTypeKind`] rather than an [`ir::CcType`]; we may consider
    /// de-duplicating the two in the future.
    pub fn display_cc_type_name_for_rs_type<'b>(&'b self) -> impl Display + use<'b> {
        std::fmt::from_fn(move |f| {
            let mut cur = self;
            while let RsTypeKind::CArray { element_type, .. } = cur.unalias() {
                cur = element_type;
            }
            match cur.unalias() {
                RsTypeKind::Primitive(p) => f.write_str(p.as_str())?,
                RsTypeKind::Enum { enum_, crate_path } => write!(
                    f,
                    "{}{}",
                    crate_path.namespace_qualifier.format_for_cc_debug(),
                    enum_.cc_name()
                )?,
                RsTypeKind::Record { record, crate_path, .. } => {
                    // The C++ name of a class template instantiation is already fully qualified,
                    // and its Rust module is that of the alias that it is named after, or
                    // `TEMPLATE_INSTANTIATIONS_MODULE`.
                    if record.mangled_rs_name().is_some()
                        || (record.enclosing_item_id().is_none() && record.is_rs_name_mangled())
                    {
                        write!(f, "{}", record.cc_name())?
                    } else {
                        write!(
                            f,
                            "{}{}",
                            crate_path.namespace_qualifier.format_for_cc_debug(),
                            record.cc_name()
                        )?
                    }
                }
                RsTypeKind::IncompleteRecord { incomplete_record, crate_path } => write!(
                    f,
                    "{}{}",
                    crate_path.namespace_qualifier.format_for_cc_debug(),
                    incomplete_record.cc_name()
                )?,
                RsTypeKind::ExistingRustType { existing_rust_type, .. } => {
                    f.write_str(existing_rust_type.cc_name())?
                }
                RsTypeKind::BridgeType { original_type, .. } => {
                    write!(f, "{}", original_type.cc_name())?
                }
                RsTypeKind::Pointer { pointee, .. } => {
                    write!(f, "{}*", pointee.display_cc_type_name_for_rs_type())?
                }
                RsTypeKind::Reference { referent, .. } => {
                    write!(f, "{}&", referent.display_cc_type_name_for_rs_type())?
                }
                RsTypeKind::RvalueReference { referent, .. } => {
                    write!(f, "{}&&", referent.display_cc_type_name_for_rs_type())?
                }
                RsTypeKind::FuncPtr { .. } => f.write_str("function pointer")?,
                RsTypeKind::Error { cc_name, .. } => f.write_str(cc_name)?,
                RsTypeKind::TypeAlias { .. } | RsTypeKind::CArray { .. } => unreachable!(),
                RsTypeKind::Box { .. } => unreachable!(),
            }
            let mut cur = self;
            while let RsTypeKind::CArray { element_type, num_elements } = cur.unalias() {
                write!(f, "[{num_elements}]")?;
                cur = element_type;
            }
            Ok(())
        })
    }

    pub fn is_proto_message_bridge_type(&self) -> bool {
        matches!(
            self.unalias(),
            RsTypeKind::BridgeType { bridge_type: BridgeRsTypeKind::ProtoMessageBridge { .. }, .. }
        )
    }

    pub fn is_primitive(&self) -> bool {
        matches!(self.unalias(), RsTypeKind::Primitive(_))
    }

    /// Returns the features required to use this type which are not already
    /// enabled, which might depend on where the type is used.
    ///
    /// If a function accepts or returns this type, or an alias refers to this
    /// type, then the function or type alias will itself also require this
    /// feature. However, in the case of fields inside compound data types,
    /// only those fields require the feature, not the entire type.
    ///
    /// This isn't inlined into `db.rs_type_kind()` because `db.rs_type_kind()`
    /// does not know which target is requesting the type, and it's a bit
    /// tricky. Consider that a templated item needs to perform this check
    /// for both the template definition and its instantiation, and so both
    /// would need to be passed in to rs_type_kind() in order to be able to
    /// merge these two functions.
    pub fn missing_feature_descriptions_of_type(
        &self,
        target: &BazelLabel,
        enabled_features: flagset::FlagSet<CrubitFeature>,
        current_target: &BazelLabel,
    ) -> Vec<Error> {
        // Keyed by the error message, to deduplicate and sort the reasons.
        let mut reasons = std::collections::BTreeMap::<String, Error>::new();
        let mut require_any_feature =
            |any_required_feature: flagset::FlagSet<CrubitFeature>, reason: &dyn Fn() -> Error| {
                let missing = any_required_feature & enabled_features;
                if missing.is_empty() {
                    let reason = reason();
                    reasons.entry(reason.to_string()).or_insert(reason);
                }
            };

        if !enabled_features.contains(CrubitFeature::Types) {
            if let Some(header) = target.as_unknown_target_header() {
                require_any_feature(
                    <flagset::FlagSet<CrubitFeature>>::from(CrubitFeature::Types),
                    &|| {
                        error_report::anyhow!(
                            "crubit.rs/errors/unknown_target: the type is defined in\n  \
                        {header}\n\
                        which is not a public header of any Crubit-enabled target that\n  \
                        {current_target}\n\
                        depends on directly. Either enable Crubit on the library that provides \
                        the header,\n\
                        add that library as a direct dependency (and `#include` the header \
                        directly),\n\
                        or move the type to a public header."
                        )
                    },
                );
            } else {
                require_any_feature(
                    <flagset::FlagSet<CrubitFeature>>::from(CrubitFeature::Types),
                    &|| {
                        error_report::anyhow!(
                            "Crubit is not enabled on defining target:\n  {target}"
                        )
                    },
                );
            }
        }

        if let Some(c_array) = self.contains_c_array() {
            require_any_feature(
                <flagset::FlagSet<CrubitFeature>>::from(CrubitFeature::Supported),
                &|| {
                    error_report::anyhow!(
                        "C-style array types are not yet supported: {} (b/575922365)",
                        c_array.display_cc_type_name_for_rs_type(),
                    )
                },
            );
        }

        for rs_type_kind in self.dfs_iter() {
            match rs_type_kind {
                RsTypeKind::Error { error, visibility_override, .. } => {
                    if visibility_override.is_none() {
                        require_any_feature(flagset::FlagSet::empty(), &|| error.clone());
                    }
                }
                RsTypeKind::Reference { .. } | RsTypeKind::RvalueReference { .. } => {
                    require_any_feature(
                        CrubitFeature::Experimental | CrubitFeature::AssumeLifetimes,
                        &|| error_report::anyhow!("references are not yet supported"),
                    );
                }
                RsTypeKind::FuncPtr { cc_calling_conv, .. } => {
                    if *cc_calling_conv != CcCallingConv::C {
                        require_any_feature(
                            <flagset::FlagSet<CrubitFeature>>::from(CrubitFeature::Experimental),
                            &|| {
                                error_report::anyhow!("function pointers using a non-`C` calling convention are not yet supported")
                            },
                        );
                    }
                }
                RsTypeKind::IncompleteRecord { .. } => require_any_feature(
                    <flagset::FlagSet<CrubitFeature>>::from(CrubitFeature::ForwardDeclarations),
                    &|| error_report::anyhow!("forward declared types are not yet supported"),
                ),
                // Here, we can very carefully be non-recursive into the _structure_ of the type.
                //
                // Whether a record type is supported in rust does _not_ depend on whether each
                // field is supported in Rust -- we can, if those fields are unsupported, replace
                // them with opaque blobs.
                //
                // Instead, what matters is the abstract properties of the struct itself!
                RsTypeKind::Record { uniform_repr_template_type, record, .. } => {
                    // Types which aren't rust-movable, or which are general template
                    // instantiations, are only supported experimentally.
                    // But we do want to allow some commonly used template instantiations such as
                    // std::string_view so we create an allow list for them. This is just a
                    // temporary solution until we have a better way to handle template
                    // instantiations.

                    if uniform_repr_template_type.is_none() && !record.has_unique_owning_target() {
                        require_any_feature(
                            <flagset::FlagSet<CrubitFeature>>::from(
                                CrubitFeature::TemplateInstantiation,
                            ),
                            &|| {
                                error_report::anyhow!("template instantiation is not yet supported")
                            },
                        );
                    }
                }

                RsTypeKind::Pointer { .. }
                | RsTypeKind::BridgeType { .. }
                | RsTypeKind::ExistingRustType { .. }
                | RsTypeKind::Box { .. }
                | RsTypeKind::Enum { .. }
                | RsTypeKind::TypeAlias { .. }
                | RsTypeKind::Primitive { .. }
                | RsTypeKind::CArray { .. } => {}
            }
        }
        reasons.into_values().collect()
    }

    // If the type is pointer annotated with CRUBIT_OWNED_POINTER, returns the pointee type.
    // Otherwise, returns None.
    pub fn as_owned_ptr(&self) -> Option<&RsTypeKind> {
        match self.unalias() {
            RsTypeKind::Pointer {
                pointee,
                kind: RustPtrKind::CcPtr(PointerTypeKind::Owned),
                ..
            } => Some(pointee),
            _ => None,
        }
    }

    // Returns true if the type is a pointer annotated with CRUBIT_OWNED_POINTER.
    pub fn is_owned_ptr(&self) -> bool {
        self.as_owned_ptr().is_some()
    }

    /// Returns true if the type can be passed by value through `extern "C"` ABI
    /// thunks.
    pub fn is_c_abi_compatible_by_value(&self) -> bool {
        match self.unalias() {
            RsTypeKind::Error { .. } => true,
            RsTypeKind::Pointer { .. } => true,
            RsTypeKind::Reference { .. } => true,
            RsTypeKind::RvalueReference { .. } => true,
            RsTypeKind::FuncPtr { .. } => true,
            RsTypeKind::IncompleteRecord { .. } => {
                // Incomplete record (forward declaration) as parameter type or return type is
                // unusual but it's a valid cc_library and such a header can be made to work
                // when its user code includes headers that define the forward-declared type.
                // Thus we don't panic here and simply return false, to allow
                // Crubit to generate bindings for other un-impacted APIs.
                false
            }
            // `rs_bindings_from_cc` can change the type of fields (e.g. using a blob of bytes for
            // unsupported field types, or for no_unique_address fields).  Changing the type
            // of fields may change the ABI, which means that we can no longer assume
            // that `extern "C"` ABI thunks can pass such types by value.
            //
            // TODO(b/274177296): Return `true` for structs where bindings replicate the type of
            // all the fields. (This will have CFI implications: see b/526962187)
            RsTypeKind::Record { .. } => false,
            RsTypeKind::Enum { .. } => true,
            RsTypeKind::TypeAlias { .. } => unreachable!(),
            RsTypeKind::Primitive(_) => true,
            RsTypeKind::CArray { .. } => false,
            RsTypeKind::BridgeType { bridge_type, .. } => match bridge_type {
                BridgeRsTypeKind::ProtoMessageBridge { kind, .. } => match kind {
                    ProtoBridgeKind::Owned => false,
                    ProtoBridgeKind::View(_) | ProtoBridgeKind::Mut(_) => true,
                },
                _ => false,
            },
            RsTypeKind::ExistingRustType { existing_rust_type, .. } => {
                existing_rust_type.is_same_abi()
            }
            RsTypeKind::Box { .. } => false,
        }
    }

    /// Returns true if the type is known to be move-constructible, false
    /// otherwise.
    ///
    /// For the purposes of this method, references are considered
    /// move-constructible (as if they were pointers).
    pub fn is_move_constructible(&self) -> bool {
        match self.unalias() {
            RsTypeKind::IncompleteRecord { .. } => false,
            RsTypeKind::Record { record, .. } => {
                record.move_constructor() != ir::SpecialMemberFunc::Unavailable
            }
            RsTypeKind::BridgeType { .. } => true,
            _ => true,
        }
    }

    /// Returns Ok if the type can be used by value, or an error describing why
    /// it can't.
    pub fn check_by_value(&self) -> Result<()> {
        match self.unalias() {
            RsTypeKind::Error { error, cc_name, .. } => {
                let desc = error.to_string().replace("\n", "\n  ");
                Err(error_report::because(
                    error_report::anyhow!(
                        "Cannot use an error type `{cc_name}` by value:\n  {desc}"
                    ),
                    error.clone(),
                ))
            }
            RsTypeKind::Record { record, .. } => record.check_by_value(),
            RsTypeKind::IncompleteRecord { incomplete_record, .. } => {
                bail!(
                    "`{}` cannot be passed by-value because it is an incomplete type",
                    incomplete_record.cc_name()
                )
            }
            _ => Ok(()),
        }
    }

    /// Returns true if the type is allowed to be passed as an element behind a single-element
    /// pointer, otherwise false. The contrary to this is `allowed_behind_multi_element_pointer`,
    /// which is more restrictive because the side of the type must be known.
    pub fn allowed_behind_single_element_ptr(&self) -> bool {
        match self.unalias() {
            RsTypeKind::Error { .. } => false,
            RsTypeKind::Pointer { .. } => true,
            RsTypeKind::Reference { .. } => true,
            RsTypeKind::RvalueReference { .. } => true,
            RsTypeKind::FuncPtr { .. } => true,
            RsTypeKind::IncompleteRecord { .. } => true,
            RsTypeKind::Record { record, .. } => {
                // Records that are bridged do not support being passed behind a pointer.
                record.bridge_type().is_none()
            }
            RsTypeKind::Enum { .. } => true,
            RsTypeKind::TypeAlias { .. } => unreachable!(),
            RsTypeKind::Primitive(_) => true,
            RsTypeKind::CArray { .. } => true,
            RsTypeKind::BridgeType { .. } => false,
            RsTypeKind::ExistingRustType { .. } => true,
            RsTypeKind::Box { .. } => true,
        }
    }

    /// Returns true if the type is allowed to be passed as an element behind a multi-element
    /// pointer, otherwise false.
    pub fn allowed_behind_multi_element_ptr(&self) -> bool {
        match self.unalias() {
            RsTypeKind::IncompleteRecord { .. } => {
                // Incomplete records are disallowed because the stride is unknown.
                false
            }
            RsTypeKind::Primitive(Primitive::Void) => {
                // Void pointers are disallowed because they are type erased pointers,
                // so the stride is unknown.
                false
            }
            _ => self.allowed_behind_single_element_ptr(),
        }
    }

    pub fn format_as_return_type_fragment(
        &self,
        db: &BindingsGenerator<'_>,
        self_type: Option<&RsTypeKind>,
    ) -> Option<TokenStream> {
        match self.unalias() {
            RsTypeKind::Primitive(Primitive::Void) => None,
            _ => Some(self.to_token_stream_replacing_by_self(db, self_type)),
        }
    }

    /// Formats this RsTypeKind as the `self` parameter: usually, `&'a self` or
    /// `&'a mut self`.
    ///
    /// If this is !Unpin, however, it uses `self: Pin<&mut Self>` instead.
    ///
    /// If `self` is formatted as RvalueReference or ConstRvalueReference, then
    /// `arbitrary_self_types` feature flag is returned in the feature flags.
    pub fn format_as_self_param(&self) -> Result<RsSnippet> {
        match self {
            RsTypeKind::Pointer { .. } => {
                // TODO(jeanpierreda): provide end-user-facing docs, and insert a link to e.g.
                // something like crubit.rs-self-lifetime
                bail!(
                    "`self` has no lifetime. Use lifetime annotations to create bindings for this function."
                )
            }
            RsTypeKind::Reference { referent, lifetime, mutability, is_cref } => {
                if *is_cref {
                    bail!("Internal error (crubit.rs-bug): `self` should not be CRef/CMut.");
                };
                let mut_ = mutability.format_for_reference();
                let lifetime = lifetime.format_for_reference();
                if mutability == &Mutability::Mut && !referent.is_unpin() {
                    Ok(RsSnippet::new(quote! {self: ::core::pin::Pin< & #lifetime #mut_ Self>}))
                } else {
                    Ok(RsSnippet::new(quote! { & #lifetime #mut_ self }))
                }
            }
            RsTypeKind::RvalueReference { referent: _, lifetime, mutability } => {
                let lifetime = lifetime.format_for_reference();
                match mutability {
                    Mutability::Mut => Ok(RsSnippet {
                        tokens: quote! {self: ::ctor::RvalueReference<#lifetime, Self>},
                        features: Feature::arbitrary_self_types.into(),
                    }),
                    Mutability::Const => Ok(RsSnippet {
                        tokens: quote! {self: ::ctor::ConstRvalueReference<#lifetime, Self>},
                        features: Feature::arbitrary_self_types.into(),
                    }),
                }
            }
            RsTypeKind::Record { .. } => {
                // This case doesn't happen for methods, but is needed for free functions mapped
                // to a trait impl that take the first argument by value.
                Ok(RsSnippet::new(quote! { self }))
            }
            // The caller adds the type to the error: `RsTypeKind`'s `Debug` output contains item
            // IDs, which differ from run to run.
            _ => bail!("Unexpected type of `self` parameter"),
        }
    }

    /// Returns whether the type represented by `self` implements the `Copy`
    /// trait.
    pub fn implements_copy(&self) -> bool {
        match self {
            RsTypeKind::Error { .. } => false,
            RsTypeKind::Primitive { .. } => true,
            RsTypeKind::CArray { element_type, .. } => element_type.implements_copy(),
            RsTypeKind::Pointer { .. } => true,
            RsTypeKind::FuncPtr { .. } => true,
            RsTypeKind::Reference { mutability: Mutability::Const, .. } => true,
            RsTypeKind::Reference { mutability: Mutability::Mut, .. } => false,
            RsTypeKind::RvalueReference { .. } => false,
            RsTypeKind::IncompleteRecord { .. } => false,
            RsTypeKind::Record { record, uniform_repr_template_type, .. } => {
                // `cc_std::std::optional<T>` has a `Drop` impl (to destroy the engaged value),
                // and Rust forbids implementing both `Copy` and `Drop`. This holds even when the
                // C++ `std::optional<T>` is trivially copyable. `cc_std::std::trivial_optional<T>`
                // has no `Drop` impl, so it is `Copy` exactly when the C++ type is.
                if uniform_repr_template_type
                    .as_deref()
                    .is_some_and(|t| t.is_non_trivial_optional() || t.is_non_trivial_variant())
                {
                    return false;
                }
                record.should_derive_copy()
            }
            RsTypeKind::Enum { .. } => true,
            RsTypeKind::TypeAlias { underlying_type, .. } => underlying_type.implements_copy(),
            RsTypeKind::BridgeType { bridge_type, .. } => match bridge_type {
                // We cannot get the information of the Rust type so we assume it is not Copy.
                BridgeRsTypeKind::Bridge { .. } | BridgeRsTypeKind::ProtoMessageBridge { .. } => {
                    false
                }
                BridgeRsTypeKind::StdOptional(t) => t.implements_copy(),
                BridgeRsTypeKind::StdPair(t1, t2) => t1.implements_copy() && t2.implements_copy(),
                BridgeRsTypeKind::StdString { .. } => false,
                BridgeRsTypeKind::Callable { .. } => {
                    // Callables represent an owned function object, so they are not copyable.
                    false
                }
                BridgeRsTypeKind::C9Co { .. } => false,
            },
            RsTypeKind::ExistingRustType { existing_rust_type, .. } => {
                existing_rust_type.is_trivially_copyable()
            }
            RsTypeKind::Box { .. } => false,
        }
    }

    pub fn is_pointer(&self) -> bool {
        matches!(self.unalias(), RsTypeKind::Pointer { .. })
    }

    pub fn is_pointer_to(&self, expected_record: &Record) -> bool {
        match self.unalias() {
            RsTypeKind::Pointer { pointee, .. } => pointee.is_record(expected_record),
            _ => false,
        }
    }

    pub fn is_ref_to(&self, expected_record: &Record) -> bool {
        match self.unalias() {
            RsTypeKind::Reference { referent, .. } => referent.is_record(expected_record),
            RsTypeKind::RvalueReference { referent, .. } => referent.is_record(expected_record),
            _ => false,
        }
    }

    pub fn as_rvalue_referee(&self) -> Option<&Rc<RsTypeKind>> {
        // TODO(b/505098853): I have no idea why there are two rvalue ref types.
        // We need to unify them.
        match self.unalias() {
            RsTypeKind::RvalueReference { referent: p, .. }
            | RsTypeKind::Pointer {
                kind: RustPtrKind::CcPtr(PointerTypeKind::RValueRef),
                pointee: p,
                ..
            } => Some(p),
            _ => None,
        }
    }

    pub fn is_rvalue_ref(&self) -> bool {
        // TODO(b/505098853): I have no idea why there are two rvalue ref types.
        // We need to unify them.
        matches!(
            self.unalias(),
            RsTypeKind::RvalueReference { .. }
                | RsTypeKind::Pointer { kind: RustPtrKind::CcPtr(PointerTypeKind::RValueRef), .. }
        )
    }

    pub fn is_rvalue_ref_to(&self, expected_record: &Record) -> bool {
        match self.unalias() {
            RsTypeKind::RvalueReference { referent, .. } => referent.is_record(expected_record),
            _ => false,
        }
    }

    pub fn is_shared_ref_to(&self, expected_record: &Record) -> bool {
        match self.unalias() {
            RsTypeKind::Reference { referent, mutability: Mutability::Const, .. } => {
                referent.is_record(expected_record)
            }
            _ => false,
        }
    }

    pub fn is_record(&self, expected_record: &Record) -> bool {
        match self.unalias() {
            RsTypeKind::Record { record: actual_record, .. } => {
                actual_record.id() == expected_record.id()
            }
            _ => false,
        }
    }

    pub fn is_bool(&self) -> bool {
        matches!(self.unalias(), RsTypeKind::Primitive(Primitive::Bool))
    }

    pub fn is_char(&self) -> bool {
        matches!(self.unalias(), RsTypeKind::Primitive(Primitive::Char))
    }

    pub fn is_void(&self) -> bool {
        matches!(self.unalias(), RsTypeKind::Primitive(Primitive::Void))
    }

    pub fn is_complete(&self) -> bool {
        match self.unalias() {
            RsTypeKind::IncompleteRecord { .. } => false,
            RsTypeKind::ExistingRustType { is_complete, .. } => *is_complete,
            RsTypeKind::Box { .. } => true,
            RsTypeKind::BridgeType { bridge_type, .. } => match bridge_type {
                BridgeRsTypeKind::StdOptional(t) => t.is_complete(),
                BridgeRsTypeKind::StdPair(t1, t2) => t1.is_complete() && t2.is_complete(),
                BridgeRsTypeKind::C9Co { result_type, .. } => result_type.is_complete(),
                BridgeRsTypeKind::Bridge { generic_types, .. } => {
                    generic_types.iter().all(|t| t.is_complete())
                }
                BridgeRsTypeKind::Callable(callable) => {
                    callable.return_type.is_complete()
                        && callable.param_types.iter().all(|t| t.is_complete())
                }
                BridgeRsTypeKind::ProtoMessageBridge { .. }
                | BridgeRsTypeKind::StdString { .. } => true,
            },
            _ => true,
        }
    }

    pub fn is_destructible(&self) -> bool {
        match self.unalias() {
            RsTypeKind::Record { record, .. } => {
                record.destructor() != SpecialMemberFunc::Unavailable
            }
            RsTypeKind::IncompleteRecord { .. } => false,
            _ => true,
        }
    }

    /// Iterates over `self` and all the nested types (e.g. pointees, generic
    /// type args, etc.) in DFS order.
    pub fn dfs_iter(&self) -> impl Iterator<Item = &RsTypeKind> + use<'_> {
        RsTypeKindIter::new(self, false, false)
    }

    /// Iterates over all free `Lifetime`s in `self` and in all the nested types.
    /// Note that the results might contain duplicate Lifetime values (e.g.
    /// if the same Lifetime is used in two `type_args`).
    pub fn lifetimes(&self) -> impl Iterator<Item = Lifetime> + use<'_> {
        RsTypeKindIter::new(self, true, true).flat_map(|ty| -> Vec<Lifetime> {
            match ty {
                Self::ExistingRustType { lifetimes, type_args, .. } => lifetimes
                    .iter()
                    .cloned()
                    .chain(type_args.iter().flat_map(Self::lifetimes))
                    .collect(),
                Self::Record { uniform_repr_template_type: None, lifetimes, .. } => {
                    lifetimes.iter().cloned().collect()
                }
                _ => ty.lifetime().into_iter().collect(),
            }
        })
    }

    /// Returns true if formatting `self` as a field type emits an unbound elided lifetime (`'_`).
    pub fn has_elided_lifetime(&self) -> bool {
        match self {
            Self::Error { .. }
            | Self::Primitive(_)
            | Self::IncompleteRecord { .. }
            | Self::Enum { .. }
            // Function pointers introduce a higher-ranked `for<'a>` binder for elided lifetimes.
            | Self::FuncPtr { .. } => false,
            Self::Pointer { pointee, .. } | Self::CArray { element_type: pointee, .. } => {
                pointee.has_elided_lifetime()
            }
            Self::Box { pointee, .. } => {
                pointee.as_deref().is_some_and(Self::has_elided_lifetime)
            }
            Self::Reference { referent, lifetime, .. }
            | Self::RvalueReference { referent, lifetime, .. } => {
                lifetime.is_elided() || referent.has_elided_lifetime()
            }
            Self::Record { uniform_repr_template_type, lifetimes, .. } => {
                lifetimes.iter().any(Lifetime::is_elided)
                    || uniform_repr_template_type.as_deref().is_some_and(|template| {
                        template.lifetime().is_some_and(|lt| lt.is_elided())
                            || match template {
                                UniformReprTemplateType::StdVector { element_type }
                                | UniformReprTemplateType::StdOptional { element_type }
                                | UniformReprTemplateType::StdUniquePtr { element_type, .. }
                                | UniformReprTemplateType::StdAtomic { element_type, .. }
                                | UniformReprTemplateType::StdSharedPtr { element_type, .. }
                                | UniformReprTemplateType::AbslSpan { element_type, .. } => {
                                    element_type.has_elided_lifetime()
                                }
                                UniformReprTemplateType::StdVariant { element_types } => {
                                    element_types.iter().any(Self::has_elided_lifetime)
                                }
                                UniformReprTemplateType::StdStringView { .. } => false,
                            }
                    })
            }
            Self::TypeAlias { lifetimes, .. } => lifetimes.iter().any(Lifetime::is_elided),
            Self::BridgeType { bridge_type, .. } => match bridge_type {
                BridgeRsTypeKind::Bridge { generic_types, .. } => {
                    generic_types.iter().any(Self::has_elided_lifetime)
                }
                BridgeRsTypeKind::ProtoMessageBridge {
                    kind: ProtoBridgeKind::View(lt) | ProtoBridgeKind::Mut(lt),
                    ..
                } => lt.is_elided(),
                BridgeRsTypeKind::ProtoMessageBridge { kind: ProtoBridgeKind::Owned, .. }
                | BridgeRsTypeKind::StdString { .. }
                // `dyn Fn(...)` introduces a higher-ranked `for<'a>` binder for elided lifetimes.
                | BridgeRsTypeKind::Callable(_) => false,
                BridgeRsTypeKind::StdOptional(t) => t.has_elided_lifetime(),
                BridgeRsTypeKind::StdPair(t1, t2) => {
                    t1.has_elided_lifetime() || t2.has_elided_lifetime()
                }
                BridgeRsTypeKind::C9Co { has_reference_param, result_type, lifetime } => {
                    lifetime.as_ref().is_some_and(Lifetime::is_elided)
                        || (lifetime.is_none() && *has_reference_param)
                        || result_type.has_elided_lifetime()
                }
            },
            Self::ExistingRustType { type_args, .. } => {
                type_args.iter().any(Self::has_elided_lifetime)
            }
        }
    }

    /// Returns the pointer or reference target.
    pub fn referent(&self) -> Option<&RsTypeKind> {
        match self.unalias() {
            Self::Pointer { pointee: p, .. }
            | Self::Reference { referent: p, .. }
            | Self::RvalueReference { referent: p, .. } => Some(&**p),
            _ => None,
        }
    }

    /// Returns the reference lifetime, or None if this is not a reference.
    pub fn lifetime(&self) -> Option<Lifetime> {
        match self {
            Self::Reference { lifetime, .. } | Self::RvalueReference { lifetime, .. } => {
                Some(lifetime.clone())
            }
            Self::BridgeType { bridge_type: BridgeRsTypeKind::Callable(c), .. } => {
                c.lifetime().cloned()
            }
            Self::Record { uniform_repr_template_type: Some(template), .. } => template.lifetime(),
            // TODO(zarko): Extend to allow multiple lifetimes.
            Self::Record { lifetimes, .. } | Self::ExistingRustType { lifetimes, .. } => {
                if lifetimes.len() == 1 {
                    Some(lifetimes[0].clone())
                } else {
                    None
                }
            }
            Self::TypeAlias { lifetimes, underlying_type, .. } => {
                // TODO(b/517949862): this checks for a single lifetime because lifetime() can
                // only return a single lifetime, not for any inherent property of aliases; it
                // needs to be updated to fully support multiple lifetime parameters.
                if lifetimes.len() == 1 {
                    Some(lifetimes[0].clone())
                } else if lifetimes.is_empty() {
                    underlying_type.lifetime()
                } else {
                    None
                }
            }
            Self::BridgeType {
                bridge_type:
                    BridgeRsTypeKind::ProtoMessageBridge {
                        kind: ProtoBridgeKind::View(lifetime) | ProtoBridgeKind::Mut(lifetime),
                        ..
                    },
                ..
            } => Some(lifetime.clone()),
            _ => None,
        }
    }

    /// The same as [`RsTypeKind::to_token_stream`], except that types of
    /// `RsTypeKind::Pointer` with kind
    /// `RustPtrKind::CcPtr(PointerTypeKind::Owned)` will emit the corresponding
    /// owning Rust type rather than a raw pointer.
    pub fn to_token_stream_with_owned_ptr_type(&self, db: &BindingsGenerator<'_>) -> TokenStream {
        // If it's not an owned pointer, just use the default implementation.
        let Some(pointee) = self.as_owned_ptr() else {
            return self.to_token_stream(db);
        };

        let RsTypeKind::Record { ref record, ref crate_path, .. } = *pointee else {
            panic!(
                "CRUBIT_OWNED_POINTER annotated pointers should point to a struct with an associated CRUBIT_OWNED_POINTEE"
            )
        };

        let owned_ptr_type = record.owned_ptr_config().as_ref().map(|cfg| cfg.owned_ptr_type()).expect(
            "CRUBIT_OWNED_POINTER annotated pointers should point to a struct with an associated CRUBIT_OWNED_POINTEE",
        );

        let path: syn::Path = syn::parse_str(owned_ptr_type).expect("Couldn't parse path");
        quote! { #crate_path #path }
    }

    /// Similar to to_token_stream, but replacing RsTypeKind with Self
    /// when the underlying type matches the given one.
    pub fn to_token_stream_replacing_by_self(
        &self,
        db: &BindingsGenerator<'_>,
        self_type: Option<&RsTypeKind>,
    ) -> TokenStream {
        match self {
            RsTypeKind::Pointer { pointee, kind, mutability } => {
                let mutability = mutability.format_for_pointer();
                let pointee_ = pointee.to_token_stream_replacing_by_self(db, self_type);
                if let RustPtrKind::Slice = kind {
                    quote! {* #mutability [#pointee_] }
                } else {
                    quote! {* #mutability #pointee_ }
                }
            }
            RsTypeKind::Reference { referent, mutability, lifetime, is_cref } => {
                let mut_ = mutability.format_for_reference();
                let lifetime = lifetime.format_for_reference();
                let referent_ = referent.to_token_stream_replacing_by_self(db, self_type);
                let mut tokens = if *is_cref {
                    match mutability {
                        Mutability::Mut => quote! { ::cref::CMut<#lifetime, #referent_> },
                        Mutability::Const => quote! { ::cref::CRef<#lifetime, #referent_> },
                    }
                } else {
                    quote! {& #lifetime #mut_ #referent_ }
                };
                if mutability == &Mutability::Mut && !referent.is_unpin() && !is_cref {
                    // CRef/CMut imply Pin; Pin<CRef<...>>/Pin<CMut<...>> are meaningless.
                    tokens = quote! {::core::pin::Pin< #tokens >};
                }
                tokens
            }
            RsTypeKind::RvalueReference { referent, mutability, lifetime } => {
                let referent_ = referent.to_token_stream_replacing_by_self(db, self_type);
                if mutability == &Mutability::Mut {
                    quote! {::ctor::RvalueReference<#lifetime, #referent_>}
                } else {
                    quote! {::ctor::ConstRvalueReference<#lifetime, #referent_>}
                }
            }
            RsTypeKind::FuncPtr { option, cc_calling_conv, return_type, param_types } => {
                let param_types_ = param_types
                    .iter()
                    .map(|type_| type_.to_token_stream_replacing_by_self(db, self_type));
                let abi = cc_calling_conv.rs_extern_abi();
                let mut tokens = quote! { extern #abi fn( #( #param_types_ ),* ) };
                if let Some(return_frag) = return_type.format_as_return_type_fragment(db, self_type)
                {
                    quote! { -> #return_frag }.to_tokens(&mut tokens);
                }
                if param_types.iter().any(|p| db.rs_type_kind_safety(p.clone()).is_some()) {
                    tokens = quote! { unsafe #tokens }
                }
                if *option {
                    tokens = quote! {Option< #tokens >}
                }
                tokens
            }
            RsTypeKind::Record { .. } => {
                if Some(self) == self_type {
                    quote! { Self }
                } else {
                    self.to_token_stream(db)
                }
            }
            RsTypeKind::CArray { element_type, num_elements } => {
                let elem = element_type.to_token_stream_replacing_by_self(db, self_type);
                let len = Literal::usize_unsuffixed(*num_elements);
                quote! { [#elem; #len] }
            }
            RsTypeKind::BridgeType { .. } => self.to_token_stream(db),
            RsTypeKind::ExistingRustType { .. } => self.to_token_stream(db),
            _ => self.to_token_stream(db),
        }
    }

    /// Returns a `Display`able type for this `RsTypeKind`.
    ///
    /// Formats the token stream of the RsTypeKind to a string. Note that this can include extra
    /// whitespace, where we'd ideally remove it, but it is hard to remove whitespace without
    /// invoking rustfmt.
    pub fn display<'a, 'b>(
        &'b self,
        db: &'b BindingsGenerator<'a>,
    ) -> impl std::fmt::Display + use<'a, 'b> {
        std::fmt::from_fn(move |f| match write_unformatted_tokens(f, self.to_token_stream(db)) {
            Ok(_) => Ok(()),
            Err(e) => {
                // Honestly this should never happen, but we should spit out something.
                write!(f, "<error: {e}>")
            }
        })
    }

    pub fn overloads_operator_delete(&self) -> bool {
        match self.unalias() {
            RsTypeKind::Record { record, .. } => record.overloads_operator_delete(),
            // Unlikely to come up (usually a compilation error to even consider it), but
            // we should imagine that an incomplete type _might_ implement operator delete?
            // This is going to go poorly either way.
            RsTypeKind::IncompleteRecord { .. } => true,
            _ => false,
        }
    }

    pub fn has_private_or_deleted_operator_delete(&self) -> bool {
        match self.unalias() {
            RsTypeKind::Record { record, .. } => record.has_private_or_deleted_operator_delete(),
            RsTypeKind::IncompleteRecord { .. } => true,
            _ => false,
        }
    }

    /// Returns the passing convention for this `RsTypeKind`.
    ///
    /// This is used to determine how the type should be passed across the FFI boundary.
    pub fn passing_convention(&self) -> PassingConvention {
        if self.is_owned_ptr() {
            // owned_ptr is a subset of is_c_abi_compatible_by_value, so must be checked before.
            PassingConvention::OwnedPtr
        } else if self.is_void() {
            // void is a subset of is_c_abi_compatible_by_value, so must be checked before.
            PassingConvention::Void
        } else if self.pass_by_value_bridges() {
            PassingConvention::ComposablyBridged
        } else if !self.is_unpin() {
            PassingConvention::Ctor
        } else if self.is_c_abi_compatible_by_value() {
            PassingConvention::AbiCompatible
        } else {
            PassingConvention::LayoutCompatible
        }
    }
}

fn canonical_primitive_for_function_id(primitive: Primitive) -> Primitive {
    match primitive {
        Primitive::SignedChar | Primitive::Int8T | Primitive::StdInt8T => Primitive::Int8T,
        Primitive::UnsignedChar | Primitive::Uint8T | Primitive::StdUint8T => Primitive::Uint8T,
        Primitive::Short | Primitive::Int16T | Primitive::StdInt16T => Primitive::Int16T,
        Primitive::UnsignedShort
        | Primitive::Char16T
        | Primitive::Uint16T
        | Primitive::StdUint16T => Primitive::Uint16T,
        Primitive::Int | Primitive::Int32T | Primitive::StdInt32T => Primitive::Int32T,
        Primitive::UnsignedInt
        | Primitive::Char32T
        | Primitive::Uint32T
        | Primitive::StdUint32T => Primitive::Uint32T,
        Primitive::StdInt64T => Primitive::Int64T,
        Primitive::StdUint64T => Primitive::Uint64T,
        Primitive::PtrdiffT
        | Primitive::StdPtrdiffT
        | Primitive::IntptrT
        | Primitive::StdIntptrT => Primitive::PtrdiffT,
        Primitive::SizeT | Primitive::StdSizeT | Primitive::UintptrT | Primitive::StdUintptrT => {
            Primitive::SizeT
        }
        other => other,
    }
}

fn all_static_lifetimes_internal(
    t: &RsTypeKind,
    strip_aliases: bool,
    canonicalize_primitives: bool,
) -> Rc<RsTypeKind> {
    let recurse = |inner: &RsTypeKind| {
        all_static_lifetimes_internal(inner, strip_aliases, canonicalize_primitives)
    };
    match t {
        RsTypeKind::Error { .. } => Rc::new(t.clone()),
        RsTypeKind::Pointer { pointee, kind, mutability } => Rc::new(RsTypeKind::Pointer {
            pointee: recurse(pointee),
            kind: *kind,
            mutability: *mutability,
        }),
        RsTypeKind::Reference { referent, mutability, lifetime: _, is_cref } => {
            Rc::new(RsTypeKind::Reference {
                referent: recurse(referent),
                mutability: *mutability,
                lifetime: Lifetime::new("static"),
                is_cref: *is_cref,
            })
        }
        RsTypeKind::RvalueReference { referent, mutability, lifetime: _ } => {
            Rc::new(RsTypeKind::RvalueReference {
                referent: recurse(referent),
                mutability: *mutability,
                lifetime: Lifetime::new("static"),
            })
        }
        RsTypeKind::FuncPtr { option, cc_calling_conv, return_type, param_types } => {
            Rc::new(RsTypeKind::FuncPtr {
                option: *option,
                cc_calling_conv: *cc_calling_conv,
                return_type: recurse(return_type),
                param_types: param_types
                    .iter()
                    .map(|param_type| recurse(param_type).as_ref().clone())
                    .collect(),
            })
        }
        RsTypeKind::IncompleteRecord { .. } => Rc::new(t.clone()),
        RsTypeKind::Record {
            record,
            crate_path,
            uniform_repr_template_type,
            owned_ptr_type,
            lifetimes,
            customize_methods,
        } => Rc::new(RsTypeKind::Record {
            record: record.clone(),
            crate_path: crate_path.clone(),
            uniform_repr_template_type: uniform_repr_template_type.as_ref().map(|r| {
                Rc::new(match r.as_ref() {
                    UniformReprTemplateType::StdVector { element_type } => {
                        UniformReprTemplateType::StdVector {
                            element_type: recurse(element_type).as_ref().clone(),
                        }
                    }
                    UniformReprTemplateType::StdOptional { element_type } => {
                        UniformReprTemplateType::StdOptional {
                            element_type: recurse(element_type).as_ref().clone(),
                        }
                    }
                    UniformReprTemplateType::StdVariant { element_types } => {
                        UniformReprTemplateType::StdVariant {
                            element_types: element_types
                                .iter()
                                .map(|t| recurse(t).as_ref().clone())
                                .collect::<Rc<[_]>>(),
                        }
                    }
                    UniformReprTemplateType::StdSharedPtr { element_type, is_nullable } => {
                        UniformReprTemplateType::StdSharedPtr {
                            element_type: recurse(element_type).as_ref().clone(),
                            is_nullable: *is_nullable,
                        }
                    }
                    UniformReprTemplateType::StdUniquePtr { element_type, is_nullable } => {
                        UniformReprTemplateType::StdUniquePtr {
                            element_type: recurse(element_type).as_ref().clone(),
                            is_nullable: *is_nullable,
                        }
                    }
                    UniformReprTemplateType::StdAtomic { in_cc_std, element_type } => {
                        UniformReprTemplateType::StdAtomic {
                            in_cc_std: *in_cc_std,
                            element_type: recurse(element_type).as_ref().clone(),
                        }
                    }
                    UniformReprTemplateType::AbslSpan {
                        is_const,
                        include_lifetime,
                        element_type,
                        lifetime,
                    } => UniformReprTemplateType::AbslSpan {
                        is_const: *is_const,
                        include_lifetime: *include_lifetime,
                        element_type: recurse(element_type).as_ref().clone(),
                        lifetime: lifetime.as_ref().map(|_| Lifetime::new("static")),
                    },
                    UniformReprTemplateType::StdStringView { in_cc_std, lifetime: _ } => {
                        UniformReprTemplateType::StdStringView {
                            in_cc_std: *in_cc_std,
                            lifetime: Lifetime::new("static"),
                        }
                    }
                })
            }),
            owned_ptr_type: owned_ptr_type.clone(),
            lifetimes: lifetimes
                .iter()
                .map(|_| Lifetime::new("static"))
                .collect::<Rc<[Lifetime]>>(),
            customize_methods: customize_methods.as_ref().map(|customize_methods| {
                Rc::new(match customize_methods.as_ref() {
                    CustomizeMethodsKind::AbslFlatHashMap { key_type, value_type } => {
                        CustomizeMethodsKind::AbslFlatHashMap {
                            key_type: recurse(key_type).as_ref().clone(),
                            value_type: recurse(value_type).as_ref().clone(),
                        }
                    }
                })
            }),
        }),
        RsTypeKind::Enum { .. } => Rc::new(t.clone()),
        RsTypeKind::TypeAlias { type_alias, underlying_type, crate_path, lifetimes } => {
            if strip_aliases {
                recurse(underlying_type)
            } else {
                Rc::new(RsTypeKind::TypeAlias {
                    type_alias: type_alias.clone(),
                    underlying_type: recurse(underlying_type),
                    crate_path: crate_path.clone(),
                    lifetimes: lifetimes
                        .iter()
                        .map(|_| Lifetime::new("static"))
                        .collect::<Rc<[Lifetime]>>(),
                })
            }
        }
        RsTypeKind::Primitive(primitive) => {
            Rc::new(RsTypeKind::Primitive(if canonicalize_primitives {
                canonical_primitive_for_function_id(*primitive)
            } else {
                *primitive
            }))
        }
        RsTypeKind::CArray { element_type, num_elements } => Rc::new(RsTypeKind::CArray {
            element_type: recurse(element_type),
            num_elements: *num_elements,
        }),
        RsTypeKind::BridgeType { bridge_type, original_type } => Rc::new(RsTypeKind::BridgeType {
            bridge_type: match bridge_type {
                BridgeRsTypeKind::Bridge {
                    rust_name,
                    abi_rust,
                    abi_cpp,
                    generic_types,
                    label_hint,
                } => BridgeRsTypeKind::Bridge {
                    rust_name: rust_name.clone(),
                    abi_rust: abi_rust.clone(),
                    abi_cpp: abi_cpp.clone(),
                    generic_types: generic_types
                        .iter()
                        .map(|generic_type| recurse(generic_type).as_ref().clone())
                        .collect(),
                    label_hint: label_hint.clone(),
                },
                BridgeRsTypeKind::ProtoMessageBridge { rust_name, kind } => {
                    BridgeRsTypeKind::ProtoMessageBridge {
                        rust_name: rust_name.clone(),
                        kind: match kind {
                            ProtoBridgeKind::Owned => ProtoBridgeKind::Owned,
                            ProtoBridgeKind::View(_) => {
                                ProtoBridgeKind::View(Lifetime::new("static"))
                            }
                            ProtoBridgeKind::Mut(_) => {
                                ProtoBridgeKind::Mut(Lifetime::new("static"))
                            }
                        },
                    }
                }
                BridgeRsTypeKind::StdOptional(element_type) => {
                    BridgeRsTypeKind::StdOptional(recurse(element_type))
                }
                BridgeRsTypeKind::StdPair(first, second) => {
                    BridgeRsTypeKind::StdPair(recurse(first), recurse(second))
                }
                BridgeRsTypeKind::StdString { .. } => bridge_type.clone(),
                BridgeRsTypeKind::Callable(k) => {
                    let mut new_c = k.as_ref().clone();
                    if let Some(lifetime) = new_c.lifetime_mut() {
                        *lifetime = Lifetime::new("static");
                    }
                    new_c.return_type = Rc::new(recurse(&k.return_type).as_ref().clone());
                    // Lifetimes in `param_types` are bound by `dyn Fn(...)`'s HRTB (`for<'a>`),
                    // not free lifetimes, so preserve them when only erasing free lifetimes.
                    if strip_aliases || canonicalize_primitives {
                        new_c.param_types =
                            k.param_types.iter().map(|pt| recurse(pt).as_ref().clone()).collect();
                    }
                    BridgeRsTypeKind::Callable(Rc::new(new_c))
                }
                BridgeRsTypeKind::C9Co { has_reference_param, result_type, lifetime } => {
                    BridgeRsTypeKind::C9Co {
                        has_reference_param: *has_reference_param,
                        result_type: recurse(result_type),
                        lifetime: lifetime.as_ref().map(|_| Lifetime::new("static")),
                    }
                }
            },
            original_type: original_type.clone(),
        }),
        RsTypeKind::ExistingRustType {
            existing_rust_type,
            uninterpolated_rust_type,
            type_args,
            lifetimes,
            lifetime_kind,
            is_complete,
        } => Rc::new(RsTypeKind::ExistingRustType {
            existing_rust_type: existing_rust_type.clone(),
            uninterpolated_rust_type: uninterpolated_rust_type.clone(),
            type_args: type_args.iter().map(|arg| recurse(arg).as_ref().clone()).collect(),
            lifetimes: lifetimes.iter().map(|_| Lifetime::new("static")).collect(),
            lifetime_kind: *lifetime_kind,
            is_complete: *is_complete,
        }),
        RsTypeKind::Box { kind, pointee, existing_rust_type } => Rc::new(RsTypeKind::Box {
            kind: *kind,
            pointee: pointee.as_ref().map(|p| recurse(p)),
            existing_rust_type: existing_rust_type.clone(),
        }),
    }
}

/// Recursively interpolates a token stream that contains a spelled out Rust type.
///
/// Positional type/const interpolation placeholders are spelled `{}` and lifetime interpolation
/// placeholders are spelled `{'name}`.
pub fn interpolate_spelled_rust_type_with_lifetimes(
    rust_type: TokenStream,
    substs: &mut dyn Iterator<Item = Result<TokenStream>>,
    lifetime_substs: &HashMap<&str, TokenStream>,
    used_lifetime_placeholders: &mut bool,
) -> Result<TokenStream> {
    rust_type
        .into_iter()
        .map(|tt| -> Result<TokenStream> {
            let TokenTree::Group(group) = &tt else { return Ok(TokenStream::from(tt)) };

            if group.delimiter() != Delimiter::Brace {
                return Ok(TokenStream::from(TokenTree::Group(Group::new(
                    group.delimiter(),
                    interpolate_spelled_rust_type_with_lifetimes(
                        group.stream(),
                        substs,
                        lifetime_substs,
                        used_lifetime_placeholders,
                    )?,
                ))));
            }

            let tokens: Vec<TokenTree> = group.stream().into_iter().collect();
            if tokens.is_empty() {
                return substs.next().unwrap_or_else(|| {
                    bail!("Not enough interpolated arguments");
                });
            }
            if let [TokenTree::Punct(punct), TokenTree::Ident(ident)] = tokens.as_slice()
                && punct.as_char() == '\''
                && punct.spacing() == Spacing::Joint
            {
                let name = ident.to_string();
                let Some(lifetime_tokens) = lifetime_substs.get(name.as_str()) else {
                    bail!("Lifetime `'{name}` is not declared in `$lifetime_params(...)`");
                };
                *used_lifetime_placeholders = true;
                return Ok(lifetime_tokens.clone());
            }
            bail!("Interpolated arguments cannot be provided inline, found `{:?}`", group.stream());
        })
        .collect()
}

/// Recursively interpolates a token stream that contains a spelled out Rust type.
///
/// Interpolation variables are spelled `{}`.
pub fn interpolate_spelled_rust_type(
    rust_type: TokenStream,
    substs: &mut dyn Iterator<Item = Result<TokenStream>>,
) -> Result<TokenStream> {
    let mut used_lifetime_placeholders = false;
    interpolate_spelled_rust_type_with_lifetimes(
        rust_type,
        substs,
        &HashMap::new(),
        &mut used_lifetime_placeholders,
    )
}

fn interpolate_existing_rust_type(
    db: &BindingsGenerator<'_>,
    existing_rust_type: &ExistingRustType,
    uninterpolated_rust_type: &str,
    type_args: &[RsTypeKind],
    lifetimes: &[Lifetime],
    lifetime_kind: ExistingRustTypeLifetimes,
) -> Result<TokenStream> {
    let uninterpolated_tokens: TokenStream = uninterpolated_rust_type
        .parse()
        .map_err(|e| anyhow!("Failed to parse rust type `{uninterpolated_rust_type}`: {e}"))?;
    let mut type_arg_iter = type_args.iter();
    let mut substs =
        existing_rust_type.template_args().iter().map(|subst| -> Result<TokenStream> {
            match subst {
                TemplateArg::Type(_) => Ok(type_arg_iter
                    .next()
                    .expect("ExistingRustType::type_args should match TemplateArg::Type count")
                    .to_token_stream(db)),
                TemplateArg::Int(i) => {
                    if *i < 0 {
                        let abs = Literal::u64_unsuffixed(i.unsigned_abs());
                        Ok(quote! { -#abs })
                    } else {
                        Ok(Literal::u64_unsuffixed(*i as u64).into_token_stream())
                    }
                }
                TemplateArg::Bool(b) => Ok(b.to_token_stream()),
            }
        });

    let lifetime_inputs = existing_rust_type.lifetime_inputs();
    let fallback_static: Vec<Lifetime>;
    let effective_lifetimes: &[Lifetime] = if lifetimes.len() == lifetime_inputs.len() {
        lifetimes
    } else {
        fallback_static = vec![Lifetime::new("static"); lifetime_inputs.len()];
        &fallback_static
    };
    let lifetime_substs: HashMap<&str, TokenStream> = lifetime_inputs
        .iter()
        .zip(effective_lifetimes.iter())
        .map(|(name, lt)| (name.as_str(), lt.to_token_stream()))
        .collect();

    let mut used_lifetime_placeholders = false;
    let mut rust_type = interpolate_spelled_rust_type_with_lifetimes(
        uninterpolated_tokens,
        &mut substs,
        &lifetime_substs,
        &mut used_lifetime_placeholders,
    )
    .map_err(|e| {
        anyhow!("Failed to interpolate rust type {}: {e}", existing_rust_type.rs_name())
    })?;

    let remaining_template_args = substs.collect::<Vec<_>>();
    if !remaining_template_args.is_empty() {
        bail!("Unexpected template args: {:?}", remaining_template_args);
    }

    if !effective_lifetimes.is_empty() && !used_lifetime_placeholders {
        let ends_with_angle = matches!(
            rust_type.clone().into_iter().last(),
            Some(TokenTree::Punct(p)) if p.as_char() == '>'
        );
        ensure!(
            !ends_with_angle,
            "Failed to interpolate rust type {}: `$lifetime_params(...)` was provided on a \
             generic Rust type without `{{'name}}` lifetime placeholders in \
             `CRUBIT_INTERNAL_RUST_TYPE`",
            existing_rust_type.rs_name(),
        );
        rust_type = quote! { #rust_type < #(#effective_lifetimes),* > };
    }

    if lifetime_kind == ExistingRustTypeLifetimes::UnknownWrapped {
        rust_type = quote! { ::crubit_support::Unsafe<#rust_type> };
    }

    Ok(rust_type)
}

/// The classification of how a type should cross the FFI boundary.
///
/// Code that generates functions thunks and impls should match on this type instead of manually
/// checking properties of the RsTypeKind, which are subject to change or evolve over time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PassingConvention {
    /// ABI compatible types may be passed by value across the C boundary.
    AbiCompatible,

    /// Layout compatible types have the same layout, but may have different ABIs.
    /// Notably, a pointer to a Rust instance of this type may be reinterpreted as
    /// a pointer to a C++ instance of this type, and vice versa.
    ///
    /// As input: caller passes a pointer to value, callee does std::move/mem::take.
    /// As output: caller passes an outptr, callee moves value into it.
    LayoutCompatible,

    /// The type can engage in composable bridging, meaning it gets encoded/decoded into a bridge
    /// buffer when it crosses the boundary.
    ///
    /// As input: caller allocates a stack buffer, encodes the value, and passes
    ///           a pointer to the buffer, callee decodes from the buffer.
    /// As output: caller passes an outptr to a stack buffer, callee encodes the value,
    ///            caller decodes the result.
    ComposablyBridged,

    /// The type is not Rust movable, and instead must be moved using the `ctor` crate.
    ///
    /// As input: caller provides an `impl Ctor`, and we use
    ///           `Pin::into_inner_unchecked(ctor::emplace!(value))` to give C++ a pointer that it
    ///           can move the value out of.
    /// As output: The function is not actually called; instead, Rust immediately returns an
    ///            `FnCtor` which, when is a lazily invoked thunk that will call the function when
    ///            it is emplaced somewhere and has a pointer where it can store the result.
    Ctor,

    /// The type in Rust is represented as a heap allocated ptr to the C++ object.
    /// As input: the caller just passes the inner pointer, which can be done by just transmuting
    ///           the repr(transparent) Rust wrapper to the pointer.
    /// As output: the caller just receives the pointer and transmutes it to the owned ptr type.
    OwnedPtr,

    /// The `void` type.
    ///
    /// As input: this case is unreachable.
    /// As output: do nothing.
    Void,
}

pub enum PrimitiveName {
    NativeType(&'static str),
    Ffi11Type(&'static str),
}

impl PrimitiveName {
    pub fn from_primitive(primitive: Primitive) -> Self {
        use PrimitiveName::*;
        match primitive {
            Primitive::Bool => NativeType("bool"),
            Primitive::Void => Ffi11Type("c_void"),
            Primitive::Float => NativeType("f32"),
            Primitive::Double => NativeType("f64"),
            Primitive::Char => Ffi11Type("c_char"),
            Primitive::SignedChar => Ffi11Type("c_schar"),
            Primitive::UnsignedChar => Ffi11Type("c_uchar"),
            Primitive::Short => Ffi11Type("c_short"),
            Primitive::Int => Ffi11Type("c_int"),
            Primitive::Long => Ffi11Type("c_long"),
            Primitive::LongLong => Ffi11Type("c_longlong"),
            Primitive::Int128 => NativeType("i128"),
            Primitive::UnsignedShort => Ffi11Type("c_ushort"),
            Primitive::UnsignedInt => Ffi11Type("c_uint"),
            Primitive::UnsignedLong => Ffi11Type("c_ulong"),
            Primitive::UnsignedLongLong => Ffi11Type("c_ulonglong"),
            Primitive::UnsignedInt128 => NativeType("u128"),
            Primitive::PtrdiffT
            | Primitive::StdPtrdiffT
            | Primitive::IntptrT
            | Primitive::StdIntptrT => NativeType("isize"),
            Primitive::SizeT
            | Primitive::StdSizeT
            | Primitive::UintptrT
            | Primitive::StdUintptrT => NativeType("usize"),
            Primitive::Int8T | Primitive::StdInt8T => NativeType("i8"),
            Primitive::Int16T | Primitive::StdInt16T => NativeType("i16"),
            Primitive::Int32T | Primitive::StdInt32T => NativeType("i32"),
            Primitive::Int64T | Primitive::StdInt64T => NativeType("i64"),
            Primitive::Uint8T | Primitive::StdUint8T => NativeType("u8"),
            Primitive::Char16T | Primitive::Uint16T | Primitive::StdUint16T => NativeType("u16"),
            Primitive::Char32T | Primitive::Uint32T | Primitive::StdUint32T => NativeType("u32"),
            Primitive::Uint64T | Primitive::StdUint64T => NativeType("u64"),
        }
    }
}

impl ToTokens for PrimitiveName {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        fn ident(name: &'static str) -> Ident {
            Ident::new(name, proc_macro2::Span::call_site())
        }
        match self {
            PrimitiveName::NativeType(name) => ident(name).to_tokens(tokens),
            PrimitiveName::Ffi11Type(name) => {
                let name = ident(name);
                quote! { ::ffi_11::#name }.to_tokens(tokens)
            }
        }
    }
}

impl RsTypeKind {
    pub fn to_token_stream(&self, db: &BindingsGenerator<'_>) -> TokenStream {
        match self {
            // errors become opaque blobs
            RsTypeKind::Error { symbol, .. } => {
                // We use `()` as the crate identifier for convenience, and because
                // the only types using `()` like this are all pub(crate) (generated here.)
                quote! { ::forward_declare::Incomplete<::forward_declare::symbol!(#symbol), ()> }
            }
            RsTypeKind::Pointer { pointee, kind, mutability } => {
                let mutability = mutability.format_for_pointer();
                let pointee_tokens = pointee.to_token_stream(db);
                if let RustPtrKind::Slice = kind {
                    quote! {* #mutability [#pointee_tokens] }
                } else {
                    quote! {* #mutability #pointee_tokens }
                }
            }
            RsTypeKind::Reference { referent, mutability, lifetime, is_cref } => {
                let referent_tokens = referent.to_token_stream(db);
                let mut tokens = if *is_cref {
                    match mutability {
                        Mutability::Mut => quote! { ::cref::CMut<#lifetime, #referent_tokens> },
                        Mutability::Const => quote! { ::cref::CRef<#lifetime, #referent_tokens> },
                    }
                } else {
                    let lifetime = lifetime.format_for_reference();
                    let mut_ = mutability.format_for_reference();
                    quote! {& #lifetime #mut_ #referent_tokens}
                };
                if mutability == &Mutability::Mut && !referent.is_unpin() && !is_cref {
                    // CRef/CMut imply Pin; Pin<CRef<...>>/Pin<CMut<...>> are meaningless.
                    tokens = quote! { ::core::pin::Pin< #tokens > };
                }
                tokens
            }
            RsTypeKind::RvalueReference { referent, mutability, lifetime } => {
                let referent_tokens = referent.to_token_stream(db);
                if mutability == &Mutability::Mut {
                    quote! {::ctor::RvalueReference<#lifetime, #referent_tokens>}
                } else {
                    quote! {::ctor::ConstRvalueReference<#lifetime, #referent_tokens>}
                }
            }
            RsTypeKind::FuncPtr { option, cc_calling_conv, return_type, param_types } => {
                let param_types_tokens = param_types.iter().map(|ty| ty.to_token_stream(db));
                let abi = cc_calling_conv.rs_extern_abi();
                let mut tokens = quote! { extern #abi fn( #( #param_types_tokens ),* ) };
                if let Some(return_frag) = return_type.format_as_return_type_fragment(db, None) {
                    quote! { -> #return_frag }.to_tokens(&mut tokens);
                }
                if param_types.iter().any(|p| db.rs_type_kind_safety(p.clone()).is_some()) {
                    tokens = quote! { unsafe #tokens }
                }
                if *option {
                    tokens = quote! {Option< #tokens >}
                }
                tokens
            }
            RsTypeKind::IncompleteRecord { incomplete_record, crate_path } => {
                let record_ident = make_rs_ident(incomplete_record.rs_name().as_str());
                quote! { #crate_path #record_ident }
            }
            RsTypeKind::Record {
                record,
                crate_path,
                uniform_repr_template_type,
                owned_ptr_type: _,
                lifetimes,
                customize_methods: _,
            } => {
                if let Some(generic_monomorphization) = uniform_repr_template_type {
                    return generic_monomorphization.to_token_stream(db);
                }
                let arity = db
                    .decl_lifetime_arity(record.id())
                    .expect("RsTypeKind::to_token_stream: can't determine lifetime arity");
                if arity == 0 || lifetimes.len() == arity || record.is_raw_string_view() {
                    // Use the safe projection.
                    let lts = if lifetimes.is_empty() {
                        quote! {}
                    } else {
                        quote! { <#( #lifetimes ),* > }
                    };
                    let ident = make_rs_ident(record.rs_name().as_str());
                    quote! { #crate_path #ident #lts }
                } else {
                    // Until we can get unsafe binders, the unsafe projection of a type with
                    // lifetime parameters is that type instantiated at all 'static.
                    let statics = std::iter::repeat_n(make_rs_lifetime_ident("static"), arity);
                    let ident = make_rs_ident(record.rs_name().as_str());
                    quote! { #crate_path #ident <#( #statics ),* > }
                }
            }
            RsTypeKind::Enum { enum_, crate_path } => {
                let ident = make_rs_ident(enum_.rs_name().as_str());
                quote! { #crate_path #ident }
            }
            RsTypeKind::TypeAlias { type_alias, crate_path, lifetimes, .. } => {
                if let RsTypeKind::BridgeType {
                    bridge_type: BridgeRsTypeKind::StdString { layout_compatible: true, .. },
                    ..
                } = self.unalias()
                {
                    return self.unalias().to_token_stream(db);
                }
                let mut ident = make_rs_ident(type_alias.rs_name().as_str());
                let mut crate_path = crate_path.clone();
                // Check to see if the underlying type is a special template specialization kind
                // that we need to use an alternate name for if lifetimes are provided.
                if !lifetimes.is_empty()
                    && let RsTypeKind::Record { record, .. } = self.unalias()
                    && record.template_specialization().as_ref().is_some_and(|ts| {
                        matches!(ts.kind(), TemplateSpecializationKind::StdStringView)
                    })
                {
                    // Use the custom `string_view` implementation.
                    ident = make_rs_ident("string_view");
                    // Remove `__u`.
                    let mut new_crate_path: CratePath = (*crate_path).clone();
                    new_crate_path.namespace_qualifier.namespaces.pop();
                    crate_path = Rc::new(new_crate_path);
                };
                let assume_lifetimes = db
                    .ir()
                    .target_crubit_features(type_alias.as_ref().owning_target())
                    .contains(crubit_feature::CrubitFeature::AssumeLifetimes);
                let arity =
                    if assume_lifetimes || type_alias.rs_name().as_str() == "raw_string_view" {
                        db.decl_lifetime_arity(type_alias.id()).unwrap_or(0)
                    } else {
                        0
                    };
                let lts = if arity == 0 {
                    quote! {}
                } else if lifetimes.is_empty() {
                    let statics = std::iter::repeat_n(make_rs_lifetime_ident("static"), arity);
                    quote! { <#( #statics ),* > }
                } else {
                    quote! { <#( #lifetimes ),* > }
                };
                let alias_tokens = quote! { #crate_path #ident #lts };
                if arity > 0
                    && lifetimes.len() != arity
                    && matches!(
                        self.unalias(),
                        RsTypeKind::ExistingRustType {
                            lifetime_kind: ExistingRustTypeLifetimes::UnknownWrapped,
                            ..
                        }
                    )
                {
                    quote! { ::crubit_support::Unsafe<#alias_tokens> }
                } else {
                    alias_tokens
                }
            }
            RsTypeKind::Primitive(primitive) => {
                PrimitiveName::from_primitive(*primitive).to_token_stream()
            }
            RsTypeKind::CArray { element_type, num_elements } => {
                let elem = element_type.to_token_stream(db);
                let len = proc_macro2::Literal::usize_unsuffixed(*num_elements);
                quote! { [#elem; #len] }
            }
            RsTypeKind::BridgeType { bridge_type, original_type } => {
                match bridge_type {
                    BridgeRsTypeKind::Bridge { rust_name, generic_types, label_hint, .. } => {
                        let resolved_name =
                            resolve_bridge_rust_name(rust_name, label_hint, db.ir());
                        let path = fully_qualify_type(
                            db,
                            ir::Item::Record(original_type.clone()),
                            &resolved_name,
                        );

                        let arity = db.decl_lifetime_arity(original_type.id()).unwrap_or(0);
                        if generic_types.is_empty() && arity == 0 {
                            return path;
                        } else if generic_types.is_empty() && arity > 0 {
                            let statics =
                                std::iter::repeat_n(make_rs_lifetime_ident("static"), arity);
                            return quote! { #path< #( #statics ),* > };
                        }

                        let generic_types_tokens =
                            generic_types.iter().map(|t| t.to_token_stream(db));
                        quote! { #path<#(#generic_types_tokens),*> }
                    }
                    BridgeRsTypeKind::ProtoMessageBridge { rust_name, kind } => match kind {
                        ProtoBridgeKind::Owned => fully_qualify_type(
                            db,
                            ir::Item::Record(original_type.clone()),
                            rust_name,
                        ),
                        ProtoBridgeKind::View(lifetime) => {
                            let view_name = format!("{rust_name}View");
                            let type_tokens = fully_qualify_type(
                                db,
                                ir::Item::Record(original_type.clone()),
                                &view_name,
                            );
                            quote! { #type_tokens < #lifetime > }
                        }
                        ProtoBridgeKind::Mut(lifetime) => {
                            let mut_name = format!("{rust_name}Mut");
                            let type_tokens = fully_qualify_type(
                                db,
                                ir::Item::Record(original_type.clone()),
                                &mut_name,
                            );
                            quote! { #type_tokens < #lifetime > }
                        }
                    },
                    BridgeRsTypeKind::StdOptional(inner) => {
                        let inner = inner.to_token_stream(db);
                        quote! { ::core::option::Option< #inner > }
                    }
                    BridgeRsTypeKind::StdPair(first, second) => {
                        let first = first.to_token_stream(db);
                        let second = second.to_token_stream(db);
                        quote! { (#first, #second) }
                    }
                    BridgeRsTypeKind::StdString { in_cc_std, layout_compatible } => {
                        if *layout_compatible {
                            if *in_cc_std {
                                quote! { crate::std::string }
                            } else {
                                quote! { ::cc_std::std::string }
                            }
                        } else {
                            if *in_cc_std {
                                quote! { crate::std::string_wrapper }
                            } else {
                                quote! { ::cc_std::std::string_wrapper }
                            }
                        }
                    }
                    BridgeRsTypeKind::Callable(callable) => {
                        let callable_spelling = callable.dyn_fn_spelling(db);
                        if let Some(lifetime) = callable.lifetime() {
                            let ref_lt = lifetime.format_for_reference();
                            quote! { & #ref_lt ( #callable_spelling ) }
                        } else {
                            quote! { ::alloc::boxed::Box<#callable_spelling> }
                        }
                    }
                    BridgeRsTypeKind::C9Co {
                        has_reference_param, result_type, lifetime, ..
                    } => {
                        let co_crate = db
                            .ir()
                            .crate_name(&BazelLabel::from("//util/c9:co"))
                            .map(|ident| quote! { ::#ident })
                            .unwrap_or_else(|| quote! { ::co });
                        let result_type_tokens = if result_type.is_void() {
                            db.tokens().unit.clone()
                        } else {
                            result_type.to_token_stream(db)
                        };
                        // When there are reference parameters, the coroutine must finish before
                        // they are invalidated (http://shortn/_XPma06AwZh).
                        match (lifetime, has_reference_param) {
                            (Some(lt), _) => quote! { #co_crate::Co<#lt, #result_type_tokens> },
                            (_, false) => quote! { #co_crate::Co<'static, #result_type_tokens> },
                            (_, true) => quote! { #co_crate::Co<'_, #result_type_tokens> },
                        }
                    }
                }
            }
            RsTypeKind::ExistingRustType {
                existing_rust_type,
                uninterpolated_rust_type,
                type_args,
                lifetimes,
                lifetime_kind,
                ..
            } => interpolate_existing_rust_type(
                db,
                existing_rust_type,
                uninterpolated_rust_type,
                type_args,
                lifetimes,
                *lifetime_kind,
            )
            .expect("ExistingRustType interpolation was validated in new_existing_rust_type"),
            RsTypeKind::Box { kind, pointee, existing_rust_type: _ } => match kind {
                BoxKind::Box => {
                    let p = pointee
                        .as_ref()
                        .expect("non-StrBox box type must have a pointee")
                        .to_token_stream(db);
                    quote! { ::alloc::boxed::Box<#p> }
                }
                BoxKind::PinBox => {
                    let p = pointee
                        .as_ref()
                        .expect("non-StrBox box type must have a pointee")
                        .to_token_stream(db);
                    quote! { ::core::pin::Pin<::alloc::boxed::Box<#p>> }
                }
                BoxKind::SliceBox => {
                    let p = pointee
                        .as_ref()
                        .expect("non-StrBox box type must have a pointee")
                        .to_token_stream(db);
                    quote! { ::alloc::boxed::Box<[#p]> }
                }
                BoxKind::StrBox => {
                    quote! { ::alloc::boxed::Box<str> }
                }
            },
        }
    }

    pub fn to_token_stream_without_lifetimes(&self, db: &BindingsGenerator<'_>) -> TokenStream {
        match self {
            RsTypeKind::Record { record, crate_path, uniform_repr_template_type, .. } => {
                if let Some(generic_monomorphization) = uniform_repr_template_type {
                    return generic_monomorphization.to_token_stream(db);
                }
                let ident = make_rs_ident(record.rs_name().as_str());
                quote! { #crate_path #ident }
            }
            RsTypeKind::TypeAlias { type_alias, crate_path, lifetimes, .. } => {
                let mut ident = make_rs_ident(type_alias.rs_name().as_str());
                let mut crate_path = crate_path.clone();
                if !lifetimes.is_empty()
                    && let RsTypeKind::Record { record, .. } = self.unalias()
                    && record.template_specialization().as_ref().is_some_and(|ts| {
                        matches!(ts.kind(), TemplateSpecializationKind::StdStringView)
                    })
                {
                    ident = make_rs_ident("string_view");
                    // Remove `__u`.
                    let mut new_crate_path: CratePath = (*crate_path).clone();
                    new_crate_path.namespace_qualifier.namespaces.pop();
                    crate_path = Rc::new(new_crate_path);
                };
                quote! { #crate_path #ident }
            }
            RsTypeKind::BridgeType {
                bridge_type: BridgeRsTypeKind::ProtoMessageBridge { rust_name, kind },
                original_type,
            } => match kind {
                ProtoBridgeKind::Owned => {
                    fully_qualify_type(db, ir::Item::Record(original_type.clone()), rust_name)
                }
                ProtoBridgeKind::View(_) => {
                    let view_name = format!("{rust_name}View");
                    fully_qualify_type(db, ir::Item::Record(original_type.clone()), &view_name)
                }
                ProtoBridgeKind::Mut(_) => {
                    let mut_name = format!("{rust_name}Mut");
                    fully_qualify_type(db, ir::Item::Record(original_type.clone()), &mut_name)
                }
            },
            _ => self.to_token_stream(db),
        }
    }
}

/// Take a user defined path, like `foo`, `crate::foo`, or `::bar`, and convert
/// it to an absolute path.
///
/// Paths are spelled from the point of view of the crate defining the item, and
/// are resolved as follows:
///
/// * A path beginning with `::` is already crate-absolute: its first segment names a crate, and the
///   path is used as it is spelled (`::bar::Baz` stays `::bar::Baz`).
/// * A path beginning with the `crate` keyword is resolved against the root of the crate defining
///   the item: `crate::foo::Bar` becomes `crate::foo::Bar` if that crate is the one currently being
///   generated, and `::defining_crate::foo::Bar` otherwise.
/// * Any other path is relative to the root of the crate defining the item, so `foo::Bar` becomes
///   `crate::foo::Bar` or `::defining_crate::foo::Bar`. Its first segment therefore names a module,
///   not a crate.
///
/// This has _very_ limited support for other type expressions, like `&T`,
/// and special-cases well known builtin types like `char`.
fn fully_qualify_type(
    db: &BindingsGenerator<'_>,
    item: ir::Item,
    type_expression: &str,
) -> TokenStream {
    let root_crate = || {
        let target = db.defining_target(item.id()).or_else(|| item.owning_target()).unwrap();
        match rs_imported_crate_name(&target, db.ir()) {
            Some(ident) => quote! { :: #ident },
            None => quote! { crate },
        }
    };
    fully_qualify_type_impl(type_expression, &root_crate)
}

/// Broken out for testing :/
fn fully_qualify_type_impl(
    type_expression: &str,
    root_crate: &dyn Fn() -> TokenStream,
) -> TokenStream {
    let mut type_expression_suffix = type_expression;
    'fix: loop {
        type_expression_suffix = type_expression_suffix.trim_start();
        for prefix in ["&", "*", "const", "mut"] {
            if let Some(suffix) = type_expression_suffix.strip_prefix(prefix) {
                type_expression_suffix = suffix;
                continue 'fix;
            }
        }
        // A lifetime placeholder after `&`, as in `&{'a} str`.
        if let Some(suffix) = strip_lifetime_placeholder(type_expression_suffix) {
            type_expression_suffix = suffix;
            continue 'fix;
        }
        break;
    }

    let prefix = &type_expression[..type_expression.len() - type_expression_suffix.len()];
    let prefix: TokenStream = prefix.parse().unwrap();

    // Primitive types are special-cased.
    if matches!(
        type_expression_suffix.trim(),
        "char"
            | "bool"
            | "i8"
            | "u8"
            | "i16"
            | "u16"
            | "i32"
            | "u32"
            | "i64"
            | "u64"
            | "i128"
            | "u128"
            | "isize"
            | "usize"
            | "str"
            | "f32"
            | "f64"
    ) {
        let suffix: TokenStream = type_expression_suffix.parse().unwrap();
        return quote! { #prefix #suffix };
    }

    // A path beginning with the `crate` keyword is resolved against the root of the crate defining
    // the item, which is spelled `crate` only when that crate is the one currently being generated.
    if let Some(suffix) = strip_crate_keyword(type_expression_suffix) {
        let suffix =
            suffix.parse::<TokenStream>().expect("Type expression should parse as a TokenStream");
        let top_level_crate = root_crate();
        return quote! { #prefix #top_level_crate::#suffix };
    }

    let type_expression = type_expression_suffix
        .parse::<TokenStream>()
        .expect("Type expression should parse as a TokenStream");

    if type_expression_suffix.starts_with("::") {
        quote! { #prefix #type_expression }
    } else {
        let top_level_crate = root_crate();
        quote! { #prefix #top_level_crate::#type_expression }
    }
}

/// Strips a leading lifetime interpolation placeholder (`{'a}`) from `type_expression`, if present.
fn strip_lifetime_placeholder(type_expression: &str) -> Option<&str> {
    let rest = type_expression.strip_prefix('{')?.trim_start().strip_prefix('\'')?;
    let end = rest.find('}')?;
    let name = rest[..end].trim_end();
    if name.is_empty() || !name.chars().all(|c| c == '_' || c.is_ascii_alphanumeric()) {
        return None;
    }
    Some(&rest[end + 1..])
}

/// Strips a leading `crate::` from `type_expression`, if present.
///
/// Returns `None` if the first segment of the path is not the `crate` keyword, e.g. for
/// `crate_name::Foo`.
fn strip_crate_keyword(type_expression: &str) -> Option<&str> {
    Some(type_expression.strip_prefix("crate")?.trim_start().strip_prefix("::")?.trim_start())
}

struct RsTypeKindIter<'ty> {
    todo: Vec<&'ty RsTypeKind>,
    /// If true, traversal stops at type aliases and will not inspect their `underlying_type`.
    ignore_type_alias_underlying: bool,
    /// If true, traversal does not descend into a callable's parameter or return types, whose
    /// elided lifetimes are bound by `dyn Fn(...)`'s HRTB rather than free in the enclosing type.
    ignore_callable_signature: bool,
}

impl<'ty> RsTypeKindIter<'ty> {
    pub fn new(
        ty: &'ty RsTypeKind,
        ignore_type_alias_underlying: bool,
        ignore_callable_signature: bool,
    ) -> Self {
        Self { todo: vec![ty], ignore_type_alias_underlying, ignore_callable_signature }
    }
}

impl<'ty> Iterator for RsTypeKindIter<'ty> {
    type Item = &'ty RsTypeKind;

    fn next(&mut self) -> Option<Self::Item> {
        match self.todo.pop() {
            None => None,
            Some(curr) => {
                match curr {
                    RsTypeKind::Error { .. }
                    | RsTypeKind::Primitive { .. }
                    | RsTypeKind::IncompleteRecord { .. }
                    | RsTypeKind::Record { .. }
                    | RsTypeKind::Enum { .. } => {}
                    RsTypeKind::Pointer { pointee, .. } => self.todo.push(pointee),
                    RsTypeKind::CArray { element_type, .. } => self.todo.push(element_type),
                    RsTypeKind::Reference { referent, .. } => self.todo.push(referent),
                    RsTypeKind::RvalueReference { referent, .. } => self.todo.push(referent),
                    RsTypeKind::TypeAlias { underlying_type: t, .. } => {
                        if !self.ignore_type_alias_underlying {
                            self.todo.push(t);
                        }
                    }
                    RsTypeKind::FuncPtr { return_type, param_types, .. } => {
                        self.todo.push(return_type);
                        self.todo.extend(param_types.iter().rev());
                    }
                    RsTypeKind::BridgeType { bridge_type, .. } => match bridge_type {
                        BridgeRsTypeKind::ProtoMessageBridge { .. }
                        | BridgeRsTypeKind::Bridge { .. } => {}
                        BridgeRsTypeKind::StdOptional(t) => self.todo.push(t),
                        BridgeRsTypeKind::StdPair(t1, t2) => {
                            self.todo.push(t2);
                            self.todo.push(t1);
                        }
                        BridgeRsTypeKind::StdString { .. } => {}
                        BridgeRsTypeKind::Callable(callable) => {
                            if !self.ignore_callable_signature {
                                self.todo.push(&callable.return_type);
                                self.todo.extend(callable.param_types.iter().rev());
                            }
                        }
                        BridgeRsTypeKind::C9Co { result_type, .. } => {
                            self.todo.push(result_type);
                        }
                    },
                    RsTypeKind::ExistingRustType { .. } => {}
                    RsTypeKind::Box { pointee, .. } => {
                        if let Some(p) = pointee {
                            self.todo.push(p);
                        }
                    }
                };
                Some(curr)
            }
        }
    }
}

/// If `cc_type` is or transitively contains a borrowed callable — including through record
/// fields, nested records, base classes exposed in the IR, and template arguments of container or
/// bridge types — returns the C++ name of the first borrowed callable found.
pub fn cc_type_contains_borrowed_callable(
    db: &BindingsGenerator<'_>,
    cc_type: &CcType,
) -> Option<Rc<str>> {
    let mut visited = HashSet::new();
    cc_type_contains_borrowed_callable_impl(db, cc_type, &mut visited)
}

fn record_contains_borrowed_callable_impl(
    db: &BindingsGenerator<'_>,
    record: &Record,
    visited: &mut HashSet<ItemId>,
) -> Option<Rc<str>> {
    if let Some(ir::BridgeType::Callable(c)) = record.bridge_type()
        && matches!(
            c.backing_type(),
            ir::BackingType::FunctionRef | ir::BackingType::FnRef | ir::BackingType::StdFunctionRef
        )
    {
        return Some(Rc::from(record.cc_name().as_str()));
    }
    if !visited.insert(record.id()) {
        return None;
    }
    if let Some(bridge_type) = record.bridge_type() {
        match bridge_type {
            ir::BridgeType::Bridge(b) => {
                for arg in b.template_args().iter() {
                    if let Some(found) = cc_type_contains_borrowed_callable_impl(db, arg, visited) {
                        return Some(found);
                    }
                }
            }
            ir::BridgeType::StdOptional(o) => {
                if let Some(found) =
                    cc_type_contains_borrowed_callable_impl(db, o.inner_type(), visited)
                {
                    return Some(found);
                }
            }
            ir::BridgeType::StdPair(p) => {
                for arg in [p.first_type(), p.second_type()] {
                    if let Some(found) = cc_type_contains_borrowed_callable_impl(db, arg, visited) {
                        return Some(found);
                    }
                }
            }
            ir::BridgeType::Callable(c) => {
                if let Some(found) =
                    cc_type_contains_borrowed_callable_impl(db, c.return_type(), visited)
                {
                    return Some(found);
                }
                for arg in c.param_types().iter() {
                    if let Some(found) = cc_type_contains_borrowed_callable_impl(db, arg, visited) {
                        return Some(found);
                    }
                }
            }
            ir::BridgeType::StdString | ir::BridgeType::ProtoMessageBridge(_) => {}
        }
    }
    if let Some(ts) = record.template_specialization() {
        let mut check = |arg: &CcType| cc_type_contains_borrowed_callable_impl(db, arg, visited);
        let found = match ts.kind() {
            ir::TemplateSpecializationKind::StdVector(v) => check(&v.element_type),
            ir::TemplateSpecializationKind::StdOptional(o) => check(&o.element_type),
            ir::TemplateSpecializationKind::StdSharedPtr(p) => check(&p.element_type),
            ir::TemplateSpecializationKind::StdUniquePtr(p) => check(&p.element_type),
            ir::TemplateSpecializationKind::StdVariant(v) => {
                v.element_types.iter().find_map(&mut check)
            }
            ir::TemplateSpecializationKind::AbslSpan(s) => check(&s.element_type),
            ir::TemplateSpecializationKind::C9Co(c) => check(&c.element_type),
            ir::TemplateSpecializationKind::StdAtomic(a) => check(&a.element_type),
            ir::TemplateSpecializationKind::AbslFlatHashMap(m) => {
                check(&m.key_type).or_else(|| check(&m.value_type))
            }
            ir::TemplateSpecializationKind::AbslFlatHashSet(s) => check(&s.element_type),
            ir::TemplateSpecializationKind::StdStringView
            | ir::TemplateSpecializationKind::StdWStringView
            | ir::TemplateSpecializationKind::NonSpecial => None,
        };
        if found.is_some() {
            return found;
        }
    }
    for field in record.fields().iter() {
        if let Some(found) = cc_type_contains_borrowed_callable_impl(db, field.type_(), visited) {
            return Some(found);
        }
    }
    for base in record.unambiguous_public_bases().iter() {
        if let Some(Item::Record(base_record)) = db.ir().get_decl(base.base_record_id())
            && let Some(found) = record_contains_borrowed_callable_impl(db, base_record, visited)
        {
            return Some(found);
        }
    }
    None
}

fn cc_type_contains_borrowed_callable_impl(
    db: &BindingsGenerator<'_>,
    cc_type: &CcType,
    visited: &mut HashSet<ItemId>,
) -> Option<Rc<str>> {
    match cc_type.variant() {
        CcTypeVariant::Decl(id) => {
            match db.find_untyped_decl(*id) {
                Item::Record(record) => {
                    if let Some(found) = record_contains_borrowed_callable_impl(db, record, visited)
                    {
                        return Some(found);
                    }
                }
                Item::TypeAlias(alias) => {
                    if visited.insert(alias.id())
                        && let Some(found) = cc_type_contains_borrowed_callable_impl(
                            db,
                            alias.underlying_type(),
                            visited,
                        )
                    {
                        return Some(found);
                    }
                }
                _ => {}
            }
            for arg in cc_type.template_args().iter() {
                if let Some(found) = cc_type_contains_borrowed_callable_impl(db, arg, visited) {
                    return Some(found);
                }
            }
            None
        }
        CcTypeVariant::Pointer(ptr) => {
            cc_type_contains_borrowed_callable_impl(db, ptr.pointee_type(), visited)
        }
        CcTypeVariant::ConstantArray(arr) => {
            cc_type_contains_borrowed_callable_impl(db, arr.element_type(), visited)
        }
        CcTypeVariant::FuncPointer(fp) => fp
            .param_and_return_types()
            .iter()
            .find_map(|t| cc_type_contains_borrowed_callable_impl(db, t, visited)),
        CcTypeVariant::Primitive(_) | CcTypeVariant::Error(_) => None,
    }
}

/// Checks whether a `Record` contains a borrowed callable in its fields or base classes.
pub fn record_contains_borrowed_callable(
    db: &BindingsGenerator<'_>,
    record: &Record,
) -> Option<Rc<str>> {
    let mut visited = HashSet::new();
    record_contains_borrowed_callable_impl(db, record, &mut visited)
}

/// Formats the rejection error message when a function return type is or contains a borrowed
/// callable.
pub fn borrowed_callable_return_type_error(return_type_name: &str, callable_name: &str) -> Error {
    if return_type_name == callable_name {
        anyhow!("borrowed callable type `{callable_name}` cannot be used as a return type")
    } else {
        anyhow!(
            "return type `{return_type_name}` contains borrowed callable type `{callable_name}`, \
            which cannot be used in a return type"
        )
    }
}

/// Resolves a Rust path for a bridge type using a label hint.
///
/// If a hint is provided and the first part of the `rust_path` matches the hint's target name,
/// this function looks up the hint's `label` in the IR's `crate_names` to find the mangled
/// crate name. If found, it replaces the matching prefix in `rust_path` with the mangled name.
/// Otherwise, it returns the original `rust_path`.
pub fn resolve_bridge_rust_name(rust_path: &str, hint: &Option<BazelLabel>, ir: &IR) -> String {
    let starts_with_colon2 = rust_path.starts_with("::");
    let path_without_colon = if starts_with_colon2 { &rust_path[2..] } else { rust_path };

    if let Some(label) = hint {
        let parts: Vec<&str> = path_without_colon.split("::").collect();
        if parts.len() >= 2 {
            let crate_name = parts[0];
            let target_name = label.target_name();
            if crate_name == target_name {
                if label == ir.current_target() {
                    // If it points to the current target, we resolve it as a relative path
                    // (relative to the current crate root), so we strip the prefix and
                    // do not prepend "::".
                    return parts[1..].join("::");
                }
                if let Some(mangled_name) = ir.crate_name(label) {
                    let mangled_name_str = mangled_name.to_string();
                    let mut new_parts = vec![mangled_name_str.as_str()];
                    new_parts.extend_from_slice(&parts[1..]);
                    let resolved = new_parts.join("::");
                    return if starts_with_colon2 { format!("::{}", resolved) } else { resolved };
                }
            } else {
                panic!(
                    "Internal error: validated hint mismatch slipped through: crate name `{}` in Rust path `{}` does not match target name `{}` in hint `{}`",
                    crate_name, rust_path, target_name, label.as_str()
                );
            }
        }
    }

    rust_path.to_string()
}

/// Helper function to extract template parameters of a `Record`.
pub fn record_template_params<'a>(
    db: &BindingsGenerator<'a>,
    record: &Record,
    uniform_repr_template_type: Option<&UniformReprTemplateType>,
    customize_methods: Option<&CustomizeMethodsKind>,
) -> Result<Vec<RsTypeKind>> {
    if let Some(uniform_repr) = uniform_repr_template_type {
        return Ok(match uniform_repr {
            UniformReprTemplateType::StdVector { element_type }
            | UniformReprTemplateType::StdOptional { element_type }
            | UniformReprTemplateType::StdUniquePtr { element_type, .. }
            | UniformReprTemplateType::StdAtomic { element_type, .. }
            | UniformReprTemplateType::StdSharedPtr { element_type, .. }
            | UniformReprTemplateType::AbslSpan { element_type, .. } => {
                vec![element_type.clone()]
            }
            UniformReprTemplateType::StdVariant { element_types } => element_types.to_vec(),
            UniformReprTemplateType::StdStringView { .. } => vec![],
        });
    }

    if let Some(customize) = customize_methods {
        return Ok(match customize {
            CustomizeMethodsKind::AbslFlatHashMap { key_type, value_type } => {
                vec![key_type.clone(), value_type.clone()]
            }
        });
    }

    if let Some(ts) = record.template_specialization() {
        return match ts.kind() {
            TemplateSpecializationKind::StdVector(v) => {
                let ty = db.rs_type_kind(v.element_type().clone())?;
                Ok(vec![ty])
            }
            TemplateSpecializationKind::StdOptional(o) => {
                let ty = db.rs_type_kind(o.element_type().clone())?;
                Ok(vec![ty])
            }
            TemplateSpecializationKind::StdSharedPtr(p) => {
                let ty = db.rs_type_kind(p.element_type().clone())?;
                Ok(vec![ty])
            }
            TemplateSpecializationKind::StdUniquePtr(p) => {
                let ty = db.rs_type_kind(p.element_type().clone())?;
                Ok(vec![ty])
            }
            TemplateSpecializationKind::C9Co(c) => {
                let ty = db.rs_type_kind(c.element_type().clone())?;
                Ok(vec![ty])
            }
            TemplateSpecializationKind::StdAtomic(a) => {
                let ty = db.rs_type_kind(a.element_type().clone())?;
                Ok(vec![ty])
            }
            TemplateSpecializationKind::AbslSpan(s) => {
                let ty = db.rs_type_kind(s.element_type().clone())?;
                Ok(vec![ty])
            }
            TemplateSpecializationKind::StdVariant(v) => {
                v.element_types().iter().map(|elem| db.rs_type_kind(elem.clone())).collect()
            }
            TemplateSpecializationKind::AbslFlatHashSet(s) => {
                let ty = db.rs_type_kind(s.element_type().clone())?;
                Ok(vec![ty])
            }
            TemplateSpecializationKind::AbslFlatHashMap(m) => {
                let key_ty = db.rs_type_kind(m.key_type().clone())?;
                let val_ty = db.rs_type_kind(m.value_type().clone())?;
                Ok(vec![key_ty, val_ty])
            }
            TemplateSpecializationKind::StdStringView
            | TemplateSpecializationKind::StdWStringView
            | TemplateSpecializationKind::NonSpecial => Ok(vec![]),
        };
    }

    Ok(vec![])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::{CodegenFunctions, Interner};
    use arc_anyhow::Result;
    use code_gen_utils::CommonTokens;
    use error_report::{anyhow, FatalErrors, IgnoreErrors};
    use googletest::matchers::eq;
    use googletest::{expect_eq, expect_that, gtest};
    use token_stream_matchers::assert_rs_matches;

    struct EmptyDatabase {
        ir: IR,
        fatal_errors: FatalErrors,
        interner: Interner,
    }

    impl EmptyDatabase {
        fn new() -> Self {
            Self {
                ir: proto_to_ir(&proto!(ir_generated::IR {}))
                    .expect("empty IR proto should always convert to IR"),
                fatal_errors: FatalErrors::new(),
                interner: Interner::default(),
            }
        }

        fn make_db(&self) -> BindingsGenerator<'_> {
            macro_rules! unimplemented_query {
                ($($p:pat),*) => {
                    |$($p),*| panic!("Tried to use the empty bindings generator query group.")
                };
            }
            BindingsGenerator::new(
                &self.ir,
                &IgnoreErrors,
                &self.fatal_errors,
                /* is_golden_test= */ false,
                /* kythe_annotations= */ false,
                CodegenFunctions {
                    generate_enum: unimplemented_query!(_, _),
                    generate_item: unimplemented_query!(_, _),
                    generate_record: unimplemented_query!(_, _),
                },
                &self.interner,
                CommonTokens::new(),
                unimplemented_query!(_, _),
                unimplemented_query!(_, _),
                unimplemented_query!(_, _),
                unimplemented_query!(_, _),
                unimplemented_query!(_, _),
                unimplemented_query!(_, _),
                unimplemented_query!(_, _),
                unimplemented_query!(_, _, _),
                unimplemented_query!(_, _),
                unimplemented_query!(_, _),
                unimplemented_query!(_, _, _),
                unimplemented_query!(_, _, _),
                unimplemented_query!(_),
                unimplemented_query!(_, _),
                unimplemented_query!(_, _, _),
                unimplemented_query!(_, _),
                unimplemented_query!(_, _),
                unimplemented_query!(_, _),
                unimplemented_query!(_),
                unimplemented_query!(_, _),
            )
        }
    }

    fn existing_rust_type_proto_to_rs_type_kind(
        proto: &ir_generated::ExistingRustType,
    ) -> RsTypeKind {
        let empty_db = EmptyDatabase::new();
        RsTypeKind::new_existing_rust_type(
            &empty_db.make_db(),
            FfiRc::new(proto.clone()),
            &LifetimeOptions::default(),
            &None,
            &[],
        )
        .expect("Should succeed because crate-absolute paths do not query unimplemented BindingsGenerator functions.")
    }

    fn make_existing_rust_type_proto(
        name: &str,
        is_same_abi: bool,
    ) -> ir_generated::ExistingRustType {
        proto! {
            ir_generated::ExistingRustType {
                rs_name: name,
                unique_name: name,
                is_same_abi: is_same_abi,
                owning_target: "//new/for/testing",
            }
        }
    }

    #[gtest]
    fn test_dfs_iter_ordering_for_func_ptr() {
        // Set up a test input representing: fn(A, B) -> C
        let a_proto = make_existing_rust_type_proto("::A", true);
        let b_proto = make_existing_rust_type_proto("::B", true);
        let c_proto = make_existing_rust_type_proto("::C", true);

        let f = RsTypeKind::FuncPtr {
            option: false,
            cc_calling_conv: CcCallingConv::C,
            param_types: Rc::from([
                existing_rust_type_proto_to_rs_type_kind(&a_proto),
                existing_rust_type_proto_to_rs_type_kind(&b_proto),
            ]),
            return_type: Rc::new(existing_rust_type_proto_to_rs_type_kind(&c_proto)),
        };
        let dfs_names: Vec<String> = f
            .dfs_iter()
            .map(|t| match t {
                RsTypeKind::FuncPtr { .. } => "fn".to_string(),
                RsTypeKind::ExistingRustType { existing_rust_type, .. } => {
                    existing_rust_type.rs_name().to_string()
                }
                _ => unreachable!("Only FuncPtr and ExistingRustType kinds are used in this test"),
            })
            .collect();
        expect_eq!(vec!["fn", "::A", "::B", "::C"], dfs_names);
    }

    #[gtest]
    fn test_lifetime_elision_for_references() {
        let t_proto = make_existing_rust_type_proto("::T", true);
        let reference = RsTypeKind::Reference {
            referent: Rc::new(existing_rust_type_proto_to_rs_type_kind(&t_proto)),
            mutability: Mutability::Const,
            lifetime: Lifetime::new("_"),
            is_cref: false,
        };
        let empty_db = EmptyDatabase::new();
        assert_rs_matches!(reference.to_token_stream(&empty_db.make_db()), quote! {&::T});
    }

    #[gtest]
    fn test_lifetime_elision_for_rvalue_references() {
        let t_proto = make_existing_rust_type_proto("::T", true);
        let reference = RsTypeKind::RvalueReference {
            referent: Rc::new(existing_rust_type_proto_to_rs_type_kind(&t_proto)),
            mutability: Mutability::Mut,
            lifetime: Lifetime::new("_"),
        };
        let empty_db = EmptyDatabase::new();
        assert_rs_matches!(
            reference.to_token_stream(&empty_db.make_db()),
            quote! {RvalueReference<'_, ::T>}
        );
    }

    #[gtest]
    fn test_format_as_self_param_rvalue_reference() -> Result<()> {
        let t_proto = make_existing_rust_type_proto("::T", true);
        let result = RsTypeKind::RvalueReference {
            referent: Rc::new(existing_rust_type_proto_to_rs_type_kind(&t_proto)),
            mutability: Mutability::Mut,
            lifetime: Lifetime::new("a"),
        }
        .format_as_self_param()?;
        assert_rs_matches!(result.tokens, quote! {self: ::ctor::RvalueReference<'a, Self>});
        expect_eq!(result.features, Feature::arbitrary_self_types);
        Ok(())
    }

    #[gtest]
    fn test_format_as_self_param_const_rvalue_reference() -> Result<()> {
        let t_proto = make_existing_rust_type_proto("::T", true);
        let result = RsTypeKind::RvalueReference {
            referent: Rc::new(existing_rust_type_proto_to_rs_type_kind(&t_proto)),
            mutability: Mutability::Const,
            lifetime: Lifetime::new("a"),
        }
        .format_as_self_param()?;
        assert_rs_matches!(result.tokens, quote! {self: ::ctor::ConstRvalueReference<'a, Self>});
        expect_eq!(result.features, Feature::arbitrary_self_types);
        Ok(())
    }

    /// Basic unit test of required_crubit_features on a compound data type.
    ///
    /// If a nested type within it requires a feature, then the whole feature
    /// does. This is done automatically via dfs_iter().
    #[gtest]
    fn test_required_crubit_features() {
        let no_types: &[RsTypeKind] = &[];
        let int = RsTypeKind::Primitive(Primitive::Int32T);
        let reference = RsTypeKind::Reference {
            referent: Rc::new(int.clone()),
            mutability: Mutability::Const,
            lifetime: Lifetime::new("_"),
            is_cref: false,
        };
        for func_ptr in [
            RsTypeKind::FuncPtr {
                option: false,
                cc_calling_conv: CcCallingConv::C,
                return_type: Rc::new(reference.clone()),
                param_types: no_types.into(),
            },
            RsTypeKind::FuncPtr {
                option: false,
                cc_calling_conv: CcCallingConv::C,
                return_type: Rc::new(int),
                param_types: Rc::from([reference]),
            },
        ] {
            let reasons = func_ptr.missing_feature_descriptions_of_type(
                &BazelLabel::from("//fake"),
                CrubitFeature::Types.into(),
                &BazelLabel::from("//fake:current"),
            );
            let reasons: Vec<String> = reasons.iter().map(ToString::to_string).collect();
            expect_eq!(reasons, vec!["references are not yet supported"]);
        }
    }

    fn make_crate_path() -> Rc<CratePath> {
        let ns = NamespaceQualifier {
            namespaces: vec![],
            nested_records: vec![],
            use_leading_colons: true,
        };
        Rc::new(CratePath {
            crate_ident: None,
            crate_root_path: ns.clone(),
            namespace_qualifier: ns,
        })
    }

    #[gtest]
    fn test_simple_types_allowed_behind_single_and_multi_element_ptr() {
        let error = RsTypeKind::Error {
            symbol: "some error".into(),
            cc_name: "some error".into(),
            error: anyhow!("some error happened!"),
            visibility_override: None,
        };
        expect_that!(error.allowed_behind_single_element_ptr(), eq(false));
        expect_that!(error.allowed_behind_multi_element_ptr(), eq(false));

        let prim = RsTypeKind::Primitive(Primitive::Int32T);
        expect_that!(prim.allowed_behind_single_element_ptr(), eq(true));
        expect_that!(prim.allowed_behind_multi_element_ptr(), eq(true));

        let enum_proto = proto! {
            ir_generated::Enum {
                cc_name: ir_generated::Identifier { identifier: "MyEnum" },
                rs_name: ir_generated::Identifier { identifier: "MyEnum" },
                unique_name: "MyEnum",
                mangled_cc_name: "6MyEnum",
                id: 0u64,
                owning_target: "//foo/bar",
                underlying_type: ir_generated::CcType {
                    variant: __ { primitive: ir_generated::Primitive::Int },
                },
                enumerators: [],
            }
        };
        let enum_ =
            RsTypeKind::Enum { enum_: FfiRc::new(enum_proto), crate_path: make_crate_path() };

        expect_that!(enum_.allowed_behind_single_element_ptr(), eq(true));
        expect_that!(enum_.allowed_behind_multi_element_ptr(), eq(true));
    }

    fn make_incomplete_record_proto() -> ir_generated::IncompleteRecord {
        proto! {
            ir_generated::IncompleteRecord {
                cc_name: ir_generated::Identifier { identifier: "MyStruct" },
                rs_name: ir_generated::Identifier { identifier: "MyStruct" },
                unique_name: "MyStruct",
                id: 0u64,
                owning_target: "//foo/bar",
                record_type: ir_generated::RecordType::Class,
            }
        }
    }

    fn incomplete_record_proto_to_rs_type_kind(
        proto: &ir_generated::IncompleteRecord,
    ) -> RsTypeKind {
        RsTypeKind::IncompleteRecord {
            incomplete_record: FfiRc::new(proto.clone()),
            crate_path: make_crate_path(),
        }
    }

    #[gtest]
    fn test_incomplete_record_only_allowed_behind_single_element_ptr() {
        let proto = make_incomplete_record_proto();
        let incomplete_record = incomplete_record_proto_to_rs_type_kind(&proto);
        expect_that!(incomplete_record.allowed_behind_single_element_ptr(), eq(true));
        expect_that!(incomplete_record.allowed_behind_multi_element_ptr(), eq(false));
    }

    #[gtest]
    fn test_alias_incomplete_record_only_allowed_behind_single_element_ptr() {
        let proto = make_incomplete_record_proto();
        let alias_proto = proto! {
            ir_generated::TypeAlias {
                cc_name: ir_generated::Identifier { identifier: "MyAlias" },
                rs_name: ir_generated::Identifier { identifier: "MyAlias" },
                unique_name: "MyAlias",
                id: 1u64,
                owning_target: "//foo/bar",
                underlying_type: ir_generated::CcType {
                    variant: __ { primitive: ir_generated::Primitive::Int },
                },
            }
        };
        let alias_incomplete_record = RsTypeKind::TypeAlias {
            type_alias: FfiRc::new(alias_proto),
            underlying_type: Rc::new(incomplete_record_proto_to_rs_type_kind(&proto)),
            crate_path: make_crate_path(),
            lifetimes: Rc::new([]),
        };

        expect_that!(alias_incomplete_record.allowed_behind_single_element_ptr(), eq(true));
        expect_that!(alias_incomplete_record.allowed_behind_multi_element_ptr(), eq(false));
    }

    #[gtest]
    fn test_void_ptr_only_allowed_behind_single_element_ptr() {
        let void_ptr = RsTypeKind::Primitive(Primitive::Void);
        expect_that!(void_ptr.allowed_behind_single_element_ptr(), eq(true));
        expect_that!(void_ptr.allowed_behind_multi_element_ptr(), eq(false));
    }

    fn make_ref(referent: RsTypeKind, mutability: Mutability, lifetime: &str) -> RsTypeKind {
        RsTypeKind::Reference {
            referent: Rc::new(referent),
            mutability,
            lifetime: Lifetime::new(lifetime),
            is_cref: false,
        }
    }

    #[gtest]
    fn test_eq_ignoring_lifetimes() {
        let int = RsTypeKind::Primitive(Primitive::Int32T);
        let int_alias = RsTypeKind::TypeAlias {
            type_alias: FfiRc::new(proto! {
                ir_generated::TypeAlias {
                    cc_name: ir_generated::Identifier { identifier: "MyAlias" },
                    rs_name: ir_generated::Identifier { identifier: "MyAlias" },
                    unique_name: "MyAlias",
                    id: 1u64,
                    owning_target: "//foo/bar",
                    underlying_type: ir_generated::CcType {
                        variant: __ { primitive: ir_generated::Primitive::Int },
                    },
                }
            }),
            underlying_type: Rc::new(int.clone()),
            crate_path: make_crate_path(),
            lifetimes: Rc::from([]),
        };
        let ref_a = make_ref(int.clone(), Mutability::Const, "a");
        let ref_b = make_ref(int.clone(), Mutability::Const, "b");
        let mut_ref_a = make_ref(int.clone(), Mutability::Mut, "a");
        let alias_ref_b = make_ref(int_alias, Mutability::Const, "b");

        // Different lifetime names are ignored.
        expect_that!(ref_a == ref_b, eq(false));
        expect_that!(ref_a.eq_ignoring_lifetimes(&ref_b, false), eq(true));

        // Other differences are not ignored.
        expect_that!(ref_a.eq_ignoring_lifetimes(&mut_ref_a, false), eq(false));
        expect_that!(ref_a.eq_ignoring_lifetimes(&int, false), eq(false));

        // Type aliases are ignored only if `strip_aliases` is true.
        expect_that!(ref_a.eq_ignoring_lifetimes(&alias_ref_b, false), eq(false));
        expect_that!(ref_a.eq_ignoring_lifetimes(&alias_ref_b, true), eq(true));
    }

    #[gtest]
    fn test_fully_qualify_type() {
        assert_rs_matches!(
            fully_qualify_type_impl("A", &|| {
                quote! {crate}
            }),
            quote! {crate::A},
        );
    }

    /// A path beginning with the `crate` keyword resolves against the root of the crate defining
    /// the item, which is the crate being generated.
    #[gtest]
    fn test_fully_qualify_crate_relative_type() {
        assert_rs_matches!(
            fully_qualify_type_impl("crate::foo::A", &|| {
                quote! {crate}
            }),
            quote! {crate::foo::A},
        );
        // Generated paths may contain spaces around `::`.
        assert_rs_matches!(
            fully_qualify_type_impl("crate :: foo :: A", &|| {
                quote! {crate}
            }),
            quote! {crate::foo::A},
        );
    }

    /// The crate defining the item may be an imported crate, in which case the `crate` keyword
    /// resolves to that crate's (possibly mangled) name.
    #[gtest]
    fn test_fully_qualify_crate_relative_type_in_imported_crate() {
        assert_rs_matches!(
            fully_qualify_type_impl("crate::foo::A", &|| {
                quote! {::mangled_dependency}
            }),
            quote! {::mangled_dependency::foo::A},
        );
    }

    /// Only the `crate` keyword itself is special: a module whose name merely starts with `crate`
    /// is an ordinary relative path.
    #[gtest]
    fn test_fully_qualify_type_with_crate_like_module_name() {
        assert_rs_matches!(
            fully_qualify_type_impl("crate_like::A", &|| {
                quote! {crate}
            }),
            quote! {crate::crate_like::A},
        );
    }

    /// A lifetime placeholder after `&` is part of the prefix, so `&{'a} str` stays a reference
    /// to the primitive `str` and `&{'a} Foo` a reference to a crate-relative path.
    #[gtest]
    fn test_fully_qualify_reference_with_lifetime_placeholder() {
        assert_rs_matches!(
            fully_qualify_type_impl("&{'a} str", &|| {
                quote! {crate}
            }),
            quote! {&{'a} str},
        );
        assert_rs_matches!(
            fully_qualify_type_impl("& { 'a } mut Foo", &|| {
                quote! {crate}
            }),
            quote! {&{'a} mut crate::Foo},
        );
    }

    #[gtest]
    fn test_fully_qualify_i32() {
        assert_rs_matches!(
            fully_qualify_type_impl("i32", &|| {
                quote! {crate}
            }),
            quote! {i32},
        );
    }

    #[gtest]
    fn test_fully_qualify_ref() {
        assert_rs_matches!(
            fully_qualify_type_impl("&mut *const X", &|| {
                quote! {crate}
            }),
            quote! {&mut *const crate::X},
        );
    }

    #[gtest]
    fn test_resolve_bridge_rust_name_success() {
        let proto = proto!(ir_generated::IR {
            current_target: "//foo:bar",
            crate_names: [("@abseil-cpp//absl/status:status", "absl_status")]
        });
        let ir = proto_to_ir(&proto).unwrap();

        // 1. No hint
        expect_eq!(
            resolve_bridge_rust_name("::status::absl::StatusOr", &None, &ir),
            "::status::absl::StatusOr"
        );

        // 2. Hint present, crate_name matches, but label not in crate_names
        let hint_missing_label = Some(BazelLabel::from("//not/in/crate_names:status"));
        expect_eq!(
            resolve_bridge_rust_name("::status::absl::StatusOr", &hint_missing_label, &ir),
            "::status::absl::StatusOr"
        );

        // 3. Hint present, crate_name matches, label in crate_names
        let hint_ok = Some(BazelLabel::from("@abseil-cpp//absl/status:status"));
        expect_eq!(
            resolve_bridge_rust_name("::status::absl::StatusOr", &hint_ok, &ir),
            "::absl_status::absl::StatusOr"
        );

        // 4. Path doesn't start with :: and resolves
        expect_eq!(
            resolve_bridge_rust_name("status::absl::StatusOr", &hint_ok, &ir),
            "absl_status::absl::StatusOr"
        );

        // 5. Hint points to current target (resolves to relative path)
        let hint_current = Some(BazelLabel::from("//foo:bar"));
        expect_eq!(
            resolve_bridge_rust_name("::bar::absl::StatusOr", &hint_current, &ir),
            "absl::StatusOr"
        );
        expect_eq!(
            resolve_bridge_rust_name("bar::absl::StatusOr", &hint_current, &ir),
            "absl::StatusOr"
        );

        // 6. Shorthand hint (no :target, defaults to last package component)
        let hint_shorthand = Some(BazelLabel::from("@abseil-cpp//absl/status"));
        expect_eq!(
            resolve_bridge_rust_name("::status::absl::StatusOr", &hint_shorthand, &ir),
            "::absl_status::absl::StatusOr"
        );
    }

    #[gtest]
    #[should_panic(
        expected = "Internal error: validated hint mismatch slipped through: crate name `status` in Rust path `::status::absl::StatusOr` does not match target name `other` in hint `@abseil-cpp//absl/status:other`"
    )]
    fn test_resolve_bridge_rust_name_mismatch_panics() {
        let proto = proto!(ir_generated::IR {
            current_target: "//foo:bar",
            crate_names: [("@abseil-cpp//absl/status:other", "absl_status")]
        });
        let ir = proto_to_ir(&proto).unwrap();

        let hint_mismatch = Some(BazelLabel::from("@abseil-cpp//absl/status:other"));
        resolve_bridge_rust_name("::status::absl::StatusOr", &hint_mismatch, &ir);
    }

    #[gtest]
    fn test_validate_bridge_path_prefix() {
        assert!(validate_bridge_path_prefix(
            "::status::absl::StatusOr",
            &BazelLabel::from("@abseil-cpp//absl/status:status"),
            "Rust path"
        )
        .is_ok());

        assert!(validate_bridge_path_prefix(
            "status::absl::StatusOr",
            &BazelLabel::from("@abseil-cpp//absl/status:status"),
            "Rust path"
        )
        .is_ok());

        assert!(validate_bridge_path_prefix(
            "::status::absl::StatusOr",
            &BazelLabel::from("@abseil-cpp//absl/status"),
            "Rust path"
        )
        .is_ok());

        let err = validate_bridge_path_prefix(
            "::status::absl::StatusOr",
            &BazelLabel::from("@abseil-cpp//absl/status:other"),
            "Rust path",
        )
        .unwrap_err();
        assert_eq!(
            err.to_string(),
            "CRUBIT_BRIDGE error: crate name `status` in Rust path `::status::absl::StatusOr` does not match target name `other` in hint `@abseil-cpp//absl/status:other`"
        );

        let err2 = validate_bridge_path_prefix(
            "status::absl::StatusOr",
            &BazelLabel::from("@abseil-cpp//absl/status:other"),
            "Rust ABI path",
        )
        .unwrap_err();
        expect_eq!(
            err2.to_string(),
            "CRUBIT_BRIDGE error: crate name `status` in Rust ABI path `status::absl::StatusOr` does not match target name `other` in hint `@abseil-cpp//absl/status:other`"
        );
    }

    #[gtest]
    fn test_validate_path_prefix_for_internal_rust_type() {
        assert!(validate_path_prefix(
            "::status::absl::NewStatusOr",
            &BazelLabel::from("@abseil-cpp//absl/status:status"),
            "label_hint",
            "CRUBIT_INTERNAL_RUST_TYPE_LABEL_HINT",
        )
        .is_ok());

        assert!(validate_path_prefix(
            "::status::absl::NewStatusOr",
            &BazelLabel::from("@abseil-cpp//absl/status"),
            "label_hint",
            "CRUBIT_INTERNAL_RUST_TYPE_LABEL_HINT",
        )
        .is_ok());

        assert!(validate_path_prefix(
            "status::absl::NewStatusOr",
            &BazelLabel::from("@abseil-cpp//absl/status"),
            "label_hint",
            "CRUBIT_INTERNAL_RUST_TYPE_LABEL_HINT",
        )
        .is_ok());

        let err = validate_path_prefix(
            "::status::absl::NewStatusOr",
            &BazelLabel::from("@abseil-cpp//absl/status:other"),
            "label_hint",
            "CRUBIT_INTERNAL_RUST_TYPE_LABEL_HINT",
        )
        .unwrap_err();
        assert_eq!(
            err.to_string(),
            "CRUBIT_INTERNAL_RUST_TYPE_LABEL_HINT error: crate name `status` in label_hint `::status::absl::NewStatusOr` does not match target name `other` in hint `@abseil-cpp//absl/status:other`"
        );

        let err2 = validate_path_prefix(
            "status::absl::NewStatusOr",
            &BazelLabel::from("@abseil-cpp//absl/status:other"),
            "label_hint",
            "CRUBIT_INTERNAL_RUST_TYPE_LABEL_HINT",
        )
        .unwrap_err();
        expect_eq!(
            err2.to_string(),
            "CRUBIT_INTERNAL_RUST_TYPE_LABEL_HINT error: crate name `status` in label_hint `status::absl::NewStatusOr` does not match target name `other` in hint `@abseil-cpp//absl/status:other`"
        );
    }
}

impl memoized::CheapClone for UnsafeReason {}
impl memoized::CheapClone for RsTypeKind {}
