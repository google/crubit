// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

//! The types used to represent generated Rust functions.

use crate::code_snippet::ApiSnippets;
use crate::rs_snippet::{Lifetime, RsTypeKind};
use arc_anyhow::Result;
use ir::{FfiRc, Record};
use std::rc::Rc;
use syn::Ident;

#[derive(Clone)]
pub struct GeneratedFunction {
    /// The generated Rust function.
    pub snippets: ApiSnippets,
    /// The function's ID.
    pub id: Rc<FunctionId>,
    /// The status of function generation.
    /// If this is `Err`, the function or trait impl exists, but is not
    /// callable.
    pub status: Result<()>,
}

/// The Rust API shape (name and impl kind) for a generated function.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ApiFuncShape {
    /// The name of the generated Rust function.
    pub func_name: Ident,
    /// The impl block or module context in which the function is generated.
    pub impl_kind: ImplKind,
}

/// Binding metadata returned by `BindingsGenerator::get_binding`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FunctionBinding {
    /// The name of the generated Rust function.
    pub func_name: Ident,
    /// The impl block or module context in which the function is generated.
    pub impl_kind: ImplKind,
    /// The status of function generation (`Ok(())` if callable, `Err` if
    /// bindings generation encountered errors).
    pub status: Result<()>,
}

/// Uniquely identifies a generated Rust function.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct FunctionId {
    // If the function is on a trait impl, contains the canonical Rust Self type
    // for which the trait is being implemented.
    pub self_type: Option<syn::Type>,
    // Fully qualified path of the function. For functions in impl blocks, this
    // includes the name of the type or trait on which the function is being
    // implemented, e.g. `Default::default`.
    pub function_path: syn::Path,
}

/// The name of a one-function trait, with extra entries for
/// specially-understood traits and families of traits.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TraitName {
    /// The std::clone::Clone trait.
    Clone,
    /// The constructor trait for !Unpin types, with a list of parameter types.
    /// For example, `CtorNew(vec![])` is the default constructor.
    CtorNew(Rc<[RsTypeKind]>),
    Default,
    From(Rc<[RsTypeKind]>),
    /// The constructor trait for !Unpin types that are considered unsafe.
    UnsafeCtorNew(Rc<[RsTypeKind]>),
    /// The conversion trait for Unpin types that are considered unsafe.
    UnsafeFrom(Rc<[RsTypeKind]>),
    /// The PartialEq trait.
    PartialEq {
        param: Rc<RsTypeKind>,
        negate_thunk_result: bool,
    },
    /// The PartialOrd trait.
    PartialOrd {
        param: Rc<RsTypeKind>,
        /// The C++ comparison operator that the generated `PartialOrd` impl is backed by.
        op: PartialOrdOp,
    },
    /// The trait for the const C++ operator[] overload.
    CcIndex {
        index_type: Rc<RsTypeKind>,
        output_type: Rc<RsTypeKind>,
    },
    /// The trait for the mutable C++ operator[] overload.
    CcIndexMut {
        index_type: Rc<RsTypeKind>,
        output_type: Rc<RsTypeKind>,
    },
    /// The operator::Delete trait.
    Delete,
    /// Any other trait, e.g. Eq.
    Other {
        name: Rc<str>,
        params: Rc<[RsTypeKind]>,
        is_unsafe_fn: bool,
    },
}

impl std::fmt::Display for TraitName {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.name_str())
    }
}

/// A C++ comparison operator that can be used to implement `PartialOrd`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PartialOrdOp {
    /// `operator<=>` (the spaceship operator)
    Spaceship,
    /// `operator<`
    Lt,
    /// `operator>`
    Gt,
    /// `operator<=`
    Le,
    /// `operator>=`
    Ge,
}

impl PartialOrdOp {
    /// All comparison operators, in order of preference.
    ///
    /// Only one of these operators is used to implement `PartialOrd` for a given pair of operand
    /// types. If a type overloads several of them, the earliest entry in this list wins, and the
    /// remaining operators fall back on the default `PartialOrd` methods (which are derived from
    /// `partial_cmp`).
    pub const ALL: [PartialOrdOp; 5] = [
        PartialOrdOp::Spaceship,
        PartialOrdOp::Lt,
        PartialOrdOp::Gt,
        PartialOrdOp::Le,
        PartialOrdOp::Ge,
    ];

    /// Returns the `PartialOrdOp` corresponding to the given C++ operator name, if any.
    pub fn from_cc_name(cc_name: &str) -> Option<PartialOrdOp> {
        PartialOrdOp::ALL.into_iter().find(|op| op.cc_name() == cc_name)
    }

    /// The C++ spelling of the operator, e.g. `<=`.
    pub fn cc_name(self) -> &'static str {
        match self {
            PartialOrdOp::Spaceship => "<=>",
            PartialOrdOp::Lt => "<",
            PartialOrdOp::Gt => ">",
            PartialOrdOp::Le => "<=",
            PartialOrdOp::Ge => ">=",
        }
    }

    /// The name of the `PartialOrd` method implemented by this operator, e.g. `le`.
    pub fn rs_method_name(self) -> &'static str {
        match self {
            PartialOrdOp::Spaceship => "partial_cmp",
            PartialOrdOp::Lt => "lt",
            PartialOrdOp::Gt => "gt",
            PartialOrdOp::Le => "le",
            PartialOrdOp::Ge => "ge",
        }
    }

    /// The comparison operators that take precedence over `self` when implementing `PartialOrd`.
    pub fn preferred_ops(self) -> &'static [PartialOrdOp] {
        let index = PartialOrdOp::ALL.iter().position(|op| *op == self).unwrap();
        &PartialOrdOp::ALL[..index]
    }
}

impl TraitName {
    fn name_str(&self) -> &str {
        match self {
            TraitName::Clone => "Clone",
            TraitName::CtorNew { .. } => "CtorNew",
            TraitName::Default => "Default",
            TraitName::From { .. } => "From",
            TraitName::UnsafeCtorNew { .. } => "UnsafeCtorNew",
            TraitName::UnsafeFrom { .. } => "UnsafeFrom",
            TraitName::PartialEq { .. } => "PartialEq",
            TraitName::PartialOrd { .. } => "PartialOrd",
            TraitName::CcIndex { .. } => "CcIndex",
            TraitName::CcIndexMut { .. } => "CcIndexMut",
            TraitName::Delete => "::operator::Delete",
            TraitName::Other { name, .. } => name,
        }
    }

    /// Returns the generic parameters in this trait name.
    fn params(&self) -> &[RsTypeKind] {
        match self {
            Self::Clone | Self::Default | Self::Delete => &[],
            Self::CtorNew(params)
            | Self::From(params)
            | Self::UnsafeCtorNew(params)
            | Self::UnsafeFrom(params)
            | Self::Other { params, .. } => params,
            Self::PartialEq { param, .. } | Self::PartialOrd { param, .. } => {
                core::slice::from_ref(param)
            }
            Self::CcIndex { index_type, .. } | Self::CcIndexMut { index_type, .. } => {
                core::slice::from_ref(index_type)
            }
        }
    }

    /// Returns the lifetimes used in this trait name.
    pub fn lifetimes(&self) -> impl Iterator<Item = Lifetime> + use<'_> {
        self.params().iter().flat_map(|p| p.lifetimes())
    }

    /// Returns a copy of `self` with every [`RsTypeKind`] argument transformed by `f`.
    pub fn map_args(&self, f: &mut dyn FnMut(&RsTypeKind) -> Rc<RsTypeKind>) -> Self {
        fn map_slice(
            params: &[RsTypeKind],
            f: &mut dyn FnMut(&RsTypeKind) -> Rc<RsTypeKind>,
        ) -> Rc<[RsTypeKind]> {
            params.iter().map(|p| f(p).as_ref().clone()).collect()
        }
        match self {
            Self::Clone => Self::Clone,
            Self::Default => Self::Default,
            Self::Delete => Self::Delete,
            Self::CtorNew(params) => Self::CtorNew(map_slice(params, f)),
            Self::From(params) => Self::From(map_slice(params, f)),
            Self::UnsafeCtorNew(params) => Self::UnsafeCtorNew(map_slice(params, f)),
            Self::UnsafeFrom(params) => Self::UnsafeFrom(map_slice(params, f)),
            Self::PartialEq { param, negate_thunk_result } => {
                Self::PartialEq { param: f(param), negate_thunk_result: *negate_thunk_result }
            }
            Self::PartialOrd { param, op } => Self::PartialOrd { param: f(param), op: *op },
            Self::CcIndex { index_type, output_type } => {
                Self::CcIndex { index_type: f(index_type), output_type: f(output_type) }
            }
            Self::CcIndexMut { index_type, output_type } => {
                Self::CcIndexMut { index_type: f(index_type), output_type: f(output_type) }
            }
            Self::Other { name, params, is_unsafe_fn } => Self::Other {
                name: name.clone(),
                params: map_slice(params, f),
                is_unsafe_fn: *is_unsafe_fn,
            },
        }
    }
}

/// The kind of the `impl` block the function needs to be generated in.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ImplKind {
    /// Used for free functions for which we don't want the `impl` block.
    None { is_unsafe: bool },
    /// Used for inherent methods for which we need an `impl SomeStruct { ... }`
    /// block.
    Struct {
        /// For example, `SomeStruct`.
        record: FfiRc<Record>,
        is_unsafe: bool,
        /// Whether to format the first parameter as "self" (e.g. `__this:
        /// &mut T` -> `&mut self`)
        format_first_param_as_self: bool,
        /// Whether this function wraps a C++ constructor for an `Unpin` type, so it has an
        /// implicit `out: *mut Self` parameter.
        is_renamed_unpin_constructor: bool,
    },
    /// Used for trait methods for which we need an `impl TraitName for
    /// SomeStruct { ... }` block.
    Trait {
        /// The record that the trait implementation belongs to.
        ///
        /// If `impl_for` is `ImplFor::T` or `ImplFor::RefT`, the trait will be implemented for
        /// this record type or a reference to it. If `impl_for` is `ImplFor::Type(target)`, the
        /// trait will be implemented for that `target` type, while `record` is the local type that
        /// the implementation belongs to, for example `SomeStruct` in `impl From<SomeStruct> for
        /// i32`.
        record: FfiRc<Record>,
        /// For example, `quote!{ From<i32> }`.
        trait_name: TraitName,
        /// Reference style for the `impl` block and self parameters.
        impl_for: ImplFor,

        /// Whether to format the first parameter as "self" (e.g. `__this:
        /// &mut T` -> `&mut self`)
        format_first_param_as_self: bool,
        /// Whether to drop the C++ function's return value and return unit
        /// instead.
        drop_return: bool,

        /// If this trait's method returns an associated type, it has this name.
        /// For example, this is `Output` on
        /// [`Add`](https://doc.rust-lang.org/std/ops/trait.Add.html).
        associated_return_type: Option<Ident>,

        /// Whether args should always be const references in Rust, even if they
        /// are by value in C++.
        ///
        /// For example, the traits for == and < only accept const reference
        /// parameters, but C++ allows values.
        force_const_reference_params: bool,
    },
}
impl ImplKind {
    pub fn new_trait(
        trait_name: TraitName,
        record: FfiRc<Record>,
        format_first_param_as_self: bool,
        force_const_reference_params: bool,
    ) -> Self {
        ImplKind::Trait {
            record,
            trait_name,
            impl_for: ImplFor::T,
            format_first_param_as_self,
            drop_return: false,
            associated_return_type: None,
            force_const_reference_params,
        }
    }
    pub fn format_first_param_as_self(&self) -> bool {
        matches!(
            self,
            Self::Trait { format_first_param_as_self: true, .. }
                | Self::Struct { format_first_param_as_self: true, .. }
        )
    }
    /// Returns whether the function is defined as `unsafe fn ...`.
    pub fn is_unsafe(&self) -> bool {
        matches!(
            self,
            Self::None { is_unsafe: true, .. }
                | Self::Struct { is_unsafe: true, .. }
                | Self::Trait { trait_name: TraitName::Other { is_unsafe_fn: true, .. }, .. }
                | Self::Trait { trait_name: TraitName::UnsafeCtorNew(_), .. }
                | Self::Trait { trait_name: TraitName::UnsafeFrom(_), .. }
        )
    }
}

/// Whether the impl block is for T, and the receivers take self by reference,
/// or the impl block is for a reference to T, and the method receivers take
/// self by value.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ImplFor {
    /// Implement the trait for `T` directly.
    ///
    /// ```
    /// impl Trait for T {
    ///     fn const_method<'a>(&'a self);
    ///     fn mut_method<'a>(&'a mut self);
    ///     fn pin_method<'a>(Pin<&'a mut self>);
    /// }
    /// ```
    T,
    /// Implement the trait for `&T`, `&mut T`, or `Pin<&mut T>`, depending on
    /// the Rust type of the self parameter.
    ///
    /// ```
    /// impl<'a> Trait for &'a T {
    ///     fn const_method(self);
    /// }
    /// impl<'a> Trait for &'a mut UnpinT {
    ///     fn mut_method(self);
    /// }
    /// impl<'a> Trait for Pin<&'a mut NonUnpinT> {
    ///     fn pin_method(self);
    /// }
    /// ```
    RefT,
    /// Implement the trait for an explicit type.
    Type(Rc<RsTypeKind>),
}
