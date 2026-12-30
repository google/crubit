// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use arc_anyhow::{ensure, Context, Result};
use code_gen_utils::{make_rs_ident, make_rs_lifetime_ident};
use crubit_abi_type::{CrubitAbiTypeToRustExprTokens, CrubitAbiTypeToRustTokens};
use database::code_snippet::{
    ApiSnippets, DeprecatedAttr, Feature, GeneratedItem, MustUseAttr, Thunk, Visibility,
};
use database::function_types::{
    ApiFuncShape, FunctionBinding, FunctionId, GeneratedFunction, ImplFor, ImplKind, PartialOrdOp,
    TraitName,
};
use database::rs_snippet::{
    borrowed_callable_return_type_error, cc_type_contains_borrowed_callable, format_generic_params,
    format_generic_params_replacing_by_self, is_thread_safe_record,
    record_contains_borrowed_callable, should_derive_clone,
    should_suppress_all_inherent_methods_of_record, unique_lifetimes, BridgeRsTypeKind, CratePath,
    Lifetime, LifetimeOptions, Mutability, PassingConvention, ProtoBridgeKind, RsTypeKind,
    RustPtrKind, UniformReprTemplateType, ABSL_OPTIONAL_REF_RETURN_UNSUPPORTED_ERROR,
};
use database::{intern, BindingsGenerator};
use error_report::{anyhow, bail, ErrorList};
use errors::{bail_to_errors, Errors, ErrorsOr};
use flagset::FlagSet;
use generate_comment::{generate_doc_comment, kythe_name_location};
use generate_function_thunk::{
    generate_function_assertion, generate_function_thunk, generate_function_thunk_impl,
    generate_inline_cpp_call, ident_fragment_from_mangled_name, is_spaceship_operator,
    spaceship_thunk_return_type, thunk_ident,
};
use ir::*;
use itertools::Itertools;
use proc_macro2::{Ident, TokenStream};
use quote::{format_ident, quote, ToTokens};
use std::collections::{HashMap, HashSet};
use std::fmt::Write as _;
use std::rc::Rc;
use std::sync::LazyLock;

/// Similar to to_tokens but removing a given record type from the list of
/// generic args
///
/// This is used to remove the record whose trait implementation is being
/// generated.
fn trait_name_to_token_stream_removing_trait_record(
    db: &BindingsGenerator,
    trait_name: &TraitName,
    self_type: Option<&RsTypeKind>,
) -> TokenStream {
    use TraitName::*;
    match trait_name {
        Clone => {
            quote! { Clone }
        }
        Default => {
            quote! { Default }
        }
        CtorNew(arg_types) => {
            let formatted_arg_types =
                format_tuple_except_singleton_replacing_by_self(db, arg_types, self_type);
            quote! { ::ctor::CtorNew < #formatted_arg_types > }
        }
        From(arg_types) => {
            let formatted_arg_types =
                format_tuple_except_singleton_replacing_by_self(db, arg_types, self_type);
            quote! { From < #formatted_arg_types > }
        }
        UnsafeCtorNew(arg_types) => {
            let formatted_arg_types =
                format_tuple_except_singleton_replacing_by_self(db, arg_types, self_type);
            quote! { ::ctor::UnsafeCtorNew < #formatted_arg_types > }
        }
        UnsafeFrom(arg_types) => {
            let formatted_arg_types =
                format_tuple_except_singleton_replacing_by_self(db, arg_types, self_type);
            quote! { ::ctor::UnsafeFrom < #formatted_arg_types > }
        }
        PartialEq { param, .. } => {
            if self_type.is_some_and(|self_type| param.as_ref() == self_type) {
                quote! {PartialEq}
            } else {
                let formatted_params = format_generic_params_replacing_by_self(
                    db,
                    core::slice::from_ref(&**param),
                    self_type,
                );
                quote! {PartialEq #formatted_params}
            }
        }
        PartialOrd { param, .. } => {
            if self_type.is_some_and(|self_type| param.as_ref() == self_type) {
                quote! {PartialOrd}
            } else {
                let formatted_params = format_generic_params_replacing_by_self(
                    db,
                    core::slice::from_ref(&**param),
                    self_type,
                );
                quote! {PartialOrd #formatted_params}
            }
        }
        CcIndex { index_type, .. } | CcIndexMut { index_type, .. } => {
            let trait_path = match trait_name {
                CcIndex { .. } => quote! { ::operator::CcIndex },
                CcIndexMut { .. } => quote! { ::operator::CcIndexMut },
                _ => unreachable!(),
            };
            if self_type.is_some_and(|self_type| index_type.as_ref() == self_type) {
                quote! {#trait_path}
            } else {
                let formatted_params = format_generic_params_replacing_by_self(
                    db,
                    core::slice::from_ref(&**index_type),
                    self_type,
                );
                quote! {#trait_path #formatted_params}
            }
        }
        Other { name, params, .. } => {
            let name_as_token_stream = name.parse::<TokenStream>().unwrap();
            let formatted_params = format_generic_params_replacing_by_self(db, params, self_type);
            quote! {#name_as_token_stream #formatted_params}
        }
        Delete => {
            quote! { ::operator::Delete }
        }
    }
}

fn trait_name_to_token_stream(db: &BindingsGenerator, trait_name: &TraitName) -> TokenStream {
    trait_name_to_token_stream_removing_trait_record(db, trait_name, None)
}

/// Returns whether an argument of this type causes ADL to include the `record`.
fn adl_expands_to(record: &Record, rs_type_kind: &RsTypeKind) -> bool {
    match rs_type_kind {
        RsTypeKind::Record { record: nested_record, .. } => record.id() == nested_record.id(),
        RsTypeKind::Reference { referent, .. } => adl_expands_to(record, referent),
        RsTypeKind::RvalueReference { referent, .. } => adl_expands_to(record, referent),
        RsTypeKind::BridgeType {
            bridge_type: BridgeRsTypeKind::AbslOptionalRef { inner, .. },
            ..
        } => match inner.unalias() {
            RsTypeKind::Reference { referent, .. }
            | RsTypeKind::Pointer { pointee: referent, .. } => adl_expands_to(record, referent),
            RsTypeKind::BridgeType {
                bridge_type: BridgeRsTypeKind::ProtoMessageBridge { .. },
                original_type,
            } => record.id() == original_type.id(),
            _ => false,
        },
        _ => false,
    }
}

/// Returns whether any type in `param_types` causes ADL to include `record`.
///
/// This is an under-approximation. Things not considered include class template
/// arguments and the parameters and return type of function types.
///
/// See https://en.cppreference.com/w/cpp/language/adl
fn is_visible_by_adl(enclosing_record: &Record, param_types: &[RsTypeKind]) -> bool {
    param_types.iter().any(|param_type| adl_expands_to(enclosing_record, param_type))
}

#[derive(Debug)]
struct OperatorMetadata {
    by_cc_name_and_params: HashMap<(&'static str, usize), OperatorMetadataEntry>,
}

#[derive(Clone, Copy, Debug)]
struct OperatorMetadataEntry {
    cc_name: &'static str,
    cc_params: usize,
    trait_name: &'static str,
    method_name: &'static str,
    is_compound_assignment: bool,
}

impl OperatorMetadataEntry {
    const fn unary(
        cc_name: &'static str,
        trait_name: &'static str,
        method_name: &'static str,
    ) -> Self {
        Self { cc_name, cc_params: 1, trait_name, method_name, is_compound_assignment: false }
    }

    const fn binary(
        cc_name: &'static str,
        trait_name: &'static str,
        method_name: &'static str,
    ) -> Self {
        Self { cc_name, cc_params: 2, trait_name, method_name, is_compound_assignment: false }
    }

    const fn assign(
        cc_name: &'static str,
        trait_name: &'static str,
        method_name: &'static str,
    ) -> Self {
        Self { cc_name, cc_params: 2, trait_name, method_name, is_compound_assignment: true }
    }
}

static OPERATOR_METADATA: LazyLock<OperatorMetadata> = LazyLock::new(|| {
    const ENTRIES: &[OperatorMetadataEntry] = &[
        OperatorMetadataEntry::unary("-", "Neg", "neg"),
        // The Rust `Not` trait matches with both the C++ `!` and `~` operators to some extent. The
        // two operators appear with similar frequency in our target codebase so it's not clear
        // which is better to map here. Mapping `operator!` to `Not` as chosen here means that a
        // C++ `!` matches up with a Rust `!`.
        OperatorMetadataEntry::unary("!", "Not", "not"),
        OperatorMetadataEntry::binary("+", "Add", "add"),
        OperatorMetadataEntry::binary("-", "Sub", "sub"),
        OperatorMetadataEntry::binary("*", "Mul", "mul"),
        OperatorMetadataEntry::binary("/", "Div", "div"),
        OperatorMetadataEntry::binary("%", "Rem", "rem"),
        OperatorMetadataEntry::binary("&", "BitAnd", "bitand"),
        OperatorMetadataEntry::binary("|", "BitOr", "bitor"),
        OperatorMetadataEntry::binary("^", "BitXor", "bitxor"),
        OperatorMetadataEntry::binary("<<", "Shl", "shl"),
        OperatorMetadataEntry::binary(">>", "Shr", "shr"),
        OperatorMetadataEntry::assign("+=", "AddAssign", "add_assign"),
        OperatorMetadataEntry::assign("-=", "SubAssign", "sub_assign"),
        OperatorMetadataEntry::assign("*=", "MulAssign", "mul_assign"),
        OperatorMetadataEntry::assign("/=", "DivAssign", "div_assign"),
        OperatorMetadataEntry::assign("%=", "RemAssign", "rem_assign"),
        OperatorMetadataEntry::assign("&=", "BitAndAssign", "bitand_assign"),
        OperatorMetadataEntry::assign("|=", "BitOrAssign", "bitor_assign"),
        OperatorMetadataEntry::assign("^=", "BitXorAssign", "bitxor_assign"),
        OperatorMetadataEntry::assign("<<=", "ShlAssign", "shl_assign"),
        OperatorMetadataEntry::assign(">>=", "ShrAssign", "shr_assign"),
        // NOTE: if adding an entry here, consider whether
        // `func_should_infer_lifetimes_of_references` is appropriate. If not, amend this
        // structure to include an `infer_lifetimes` field.
    ];
    OperatorMetadata {
        by_cc_name_and_params: ENTRIES.iter().map(|e| ((e.cc_name, e.cc_params), *e)).collect(),
    }
});

/// Whether the function is a friend of a record, but the record is not visible
/// by ADL.
///
/// This is a heuristic to avoid generating bindings for functions that are not
/// visible by ADL.
///
/// This is necessary because ADL is needed in order to find friend functions.
fn is_friend_of_record_not_visible_by_adl(
    db: &BindingsGenerator<'_>,
    func: &Func,
    param_types: &[RsTypeKind],
) -> bool {
    let Some(decl_id) = func.adl_enclosing_record() else { return false };
    let adl_enclosing_record = db
        .find_decl::<FfiRc<Record>>(decl_id)
        .with_context(|| format!("Failed to look up `adl_enclosing_record` of {:?}", func))
        .unwrap();
    !is_visible_by_adl(adl_enclosing_record, param_types)
}

/// An argument to a comparison operator.
struct ComparisonOperatorArg<'b> {
    /// The Rust type of the argument, with a reference removed, so `const T&` from C++ and `T`
    /// both become the corresponding rust type `T` here.
    unreferenced_type: &'b RsTypeKind,
    /// If the argument is a record type, this is the underlying [`Record`].
    record: Option<&'b FfiRc<Record>>,
}

/// Ensures that `kind` is a type that is accepted for a comparison operator (==, !=, <=>, <, <=,
/// >=, >).
///
/// Returns the `RsTypeKind` of the type with reference removed, along with the underlying
/// [`Record`] type, if it is a record.
fn comparison_operator_arg<'b>(
    db: &BindingsGenerator,
    kind: &'b mut RsTypeKind,
    value_desc: &str,
    errors: &Errors,
) -> ErrorsOr<ComparisonOperatorArg<'b>> {
    // Pre-record `kind_string` before any adjustments occur.
    let kind_string = kind.display(db).to_string();
    let unreferenced_type = match *kind {
        RsTypeKind::Reference { ref referent, ref mut mutability, .. } => {
            if !mutability.is_const() {
                // NOTE: bindings will never actually rely on this immutability, as we
                // the resulting generated code will always result in a compiler error if used
                // because of the `errors.add`.
                errors.add(anyhow!(
                    "Expected {value_desc} reference to be immutable, but found \
                    mutable reference: {kind_string}"
                ));
                *mutability = Mutability::Const;
            }
            referent
        }
        ref other => other,
    };
    match unreferenced_type.unalias() {
        RsTypeKind::Record { record, .. } => {
            Ok(ComparisonOperatorArg { unreferenced_type, record: Some(record) })
        }
        RsTypeKind::Primitive(_) => Ok(ComparisonOperatorArg { unreferenced_type, record: None }),
        _ => bail_to_errors!(
            errors,
            "Expected {value_desc} to be a record or primitive, or const reference to a record or \
            primitive, found {kind_string}"
        ),
    }
}

/// Ensures that the types of `param_types` are both types that are accepted for a comparison
/// operator (==, !=, <=>, <, <=, >=, >), and that at least one is a record type.
///
/// Returns the type kinds of the types along with the underlying `Record` types. At least one of
/// the two returned comparison operator args will have `record = Some(_)`.
///
/// Panics if param_types does not have exactly 2 elements.
fn comparison_operator_args<'b>(
    db: &BindingsGenerator,
    func: &Func,
    param_types: &'b mut [RsTypeKind],
    op_name: &str,
    errors: &Errors,
) -> ErrorsOr<(ComparisonOperatorArg<'b>, ComparisonOperatorArg<'b>)> {
    // C++ requires all comparison operators to be binary.
    let [param_1, param_2] = param_types else {
        panic!("Expected operator{op_name} to have exactly two parameters. Found: {func:?}");
    };
    // comparison_operator_arg may mutate the params, so record the original params ahead of time so
    // error messages correctly reflect the function being bound.
    let param_1_string = param_1.display(db).to_string();
    let param_2_string = param_2.display(db).to_string();
    let lhs =
        comparison_operator_arg(db, param_1, &format!("first operator{op_name} param"), errors);
    let rhs =
        comparison_operator_arg(db, param_2, &format!("second operator{op_name} param"), errors);
    let (lhs, rhs) = (lhs?, rhs?);
    if lhs.record.is_none() && rhs.record.is_none() {
        bail_to_errors!(
            errors,
            "operator{op_name} requires at least one of lhs or rhs to be a record type, got \
            {param_1_string} and {param_2_string}"
        );
    }
    Ok((lhs, rhs))
}

/// Create the ImplKind for one of the comparison operators (==, !=, <=>, <, <=, >=, >).
///
/// At least one of `lhs` or `rhs` must have `record = Some(_)`.
fn comparison_operator_impl_kind(
    trait_name: TraitName,
    lhs: ComparisonOperatorArg<'_>,
    rhs: ComparisonOperatorArg<'_>,
) -> ImplKind {
    ImplKind::Trait {
        record: lhs
            .record
            .or(rhs.record)
            .expect("comparison_operator_args requires at least one record operand")
            .clone(),
        trait_name,
        impl_for: if lhs.record.is_some() {
            ImplFor::T
        } else {
            ImplFor::Type(Rc::new(lhs.unreferenced_type.clone()))
        },
        format_first_param_as_self: true,
        force_const_reference_params: true,
        drop_return: false,
        associated_return_type: None,
    }
}

fn api_func_shape_for_operator_ne(
    db: &BindingsGenerator,
    func: &Func,
    param_types: &mut [RsTypeKind],
    errors: &Errors,
) -> ErrorsOr<Option<ApiFuncShape>> {
    // If operator== is present, don't generate ne, rely on rust's default ne.
    let eq_binding =
        db.get_binding(UnqualifiedIdentifier::Operator(Operator::new("==")), param_types.into());
    if let Some(FunctionBinding {
        impl_kind: ImplKind::Trait { trait_name: TraitName::PartialEq { .. }, .. },
        ..
    }) = eq_binding
    {
        // operator== is present, skipping bindings for operator!=
        return Ok(None);
    }
    let (lhs, rhs) = comparison_operator_args(db, func, param_types, "!=", errors)?;
    // We generate eq instead of ne by negating the call to thunk.
    let func_name = make_rs_ident("eq");
    let impl_kind = comparison_operator_impl_kind(
        TraitName::PartialEq {
            param: Rc::new(rhs.unreferenced_type.clone()),
            negate_thunk_result: true,
        },
        lhs,
        rhs,
    );
    Ok(Some(ApiFuncShape { func_name, impl_kind }))
}

fn api_func_shape_for_operator_eq(
    db: &BindingsGenerator,
    func: &Func,
    param_types: &mut [RsTypeKind],
    errors: &Errors,
) -> ErrorsOr<ApiFuncShape> {
    let (lhs, rhs) = comparison_operator_args(db, func, param_types, "==", errors)?;
    let func_name = make_rs_ident("eq");
    let impl_kind = comparison_operator_impl_kind(
        TraitName::PartialEq {
            param: Rc::new(rhs.unreferenced_type.clone()),
            negate_thunk_result: false,
        },
        lhs,
        rhs,
    );
    Ok(ApiFuncShape { func_name, impl_kind })
}

/// TODO: b/242938276 - For now, just emit one impl per overload, either CcIndex or CcIndexMut.
/// Do not generate native core::ops::Index or core::ops::IndexMut impls yet. This means that Rust
/// callers must call .cc_index and .cc_index_mut rather than use bracket syntax.
///
/// Other current limitations.
/// - Does not support C++ overloads that return items by value.
/// - Does not support C++ overloads that use multiple indices.
/// - Does not support C++ explicit object parameters, i.e. decltype(auto).
fn api_func_shape_for_operator_index(
    db: &BindingsGenerator,
    func: &Func,
    param_types: &mut [RsTypeKind],
    return_type: &RsTypeKind,
    errors: &Errors,
) -> ErrorsOr<ApiFuncShape> {
    let CcTypeVariant::Pointer(pointee) = func.return_type().variant() else {
        bail_to_errors!(
            errors,
            "operator[] should return a reference, found {}",
            db.cc_type_debug_name(func.return_type())
        )
    };
    let return_val_is_const = pointee.pointee_type().is_const();

    let Some(instance_method_metadata) = func.instance_method_metadata() else {
        panic!("cannot tell whether operator[] is const or not, shouldn't happen")
    };
    let method_is_const = instance_method_metadata.is_const();

    let [container_type, index_type] = param_types else {
        bail_to_errors!(
            errors,
            "Expected operator[] to have exactly two parameters. Found: {}.",
            param_types.len(),
        );
    };

    let (container_record, _is_ref) = match container_type {
        RsTypeKind::Reference { referent, .. } => {
            let RsTypeKind::Record { record, .. } = &**referent else {
                bail_to_errors!(
                    errors,
                    "Expected the 'this' parameter to refer to a record type, but found {}.",
                    referent.display(db)
                );
            };
            (record.clone(), true)
        }
        _ => {
            bail_to_errors!(
                errors,
                "Unexpected type for 'this' parameter of operator[]: {}.",
                container_type.display(db)
            );
        }
    };

    unelide_trait_param_lifetimes(std::slice::from_mut(index_type));
    let index_type_rc = Rc::new(index_type.clone());
    if return_val_is_const && method_is_const {
        generate_cc_operator_index_nonmut_impls(
            db,
            func,
            container_record,
            index_type_rc,
            return_type,
            errors,
        )
    } else if !return_val_is_const && !method_is_const {
        generate_cc_operator_index_mut_impls(
            db,
            func,
            container_record,
            index_type_rc,
            return_type,
            errors,
        )
    } else {
        bail_to_errors!(
            errors,
            "operator[] must either:\n\
            (a) be a const method that returns a const reference, or,\n\
            (b) be a non-const method that returns a non-const reference.\n\
            Instead found a method: (which is const?)={}, and (whose return value is const?)={}",
            method_is_const,
            return_val_is_const
        )
    }
}

fn generate_cc_operator_index_nonmut_impls(
    db: &BindingsGenerator,
    func: &Func,
    container_record: FfiRc<Record>,
    index_type: Rc<RsTypeKind>,
    return_type: &RsTypeKind,
    errors: &Errors,
) -> ErrorsOr<ApiFuncShape> {
    let func_name = make_rs_ident("cc_index");

    let output_type: Rc<RsTypeKind> = match return_type {
        RsTypeKind::Reference { referent, mutability, is_cref, .. } => {
            if *is_cref {
                // If operator[] maps natively to an incomplete/unsupported CRef type proxy, it
                // is fundamentally incompatible with the restrictive `std::ops::Index` trait which
                // statically dictates the return type must be a fully native `&Output` reference.
                bail_to_errors!(
                    errors,
                    "operator[] would, but cannot, return a CRef, as std::ops::Index requires returning a native Rust reference"
                );
            }
            if !mutability.is_const() {
                errors.add(anyhow!("operator[] must return a const value"));
            }
            referent.clone()
        }
        _ => {
            bail_to_errors!(
                errors,
                "In the return value of operator[], expected reference return type, found {}",
                db.cc_type_debug_name(func.return_type())
            )
        }
    };

    let impl_kind = ImplKind::Trait {
        record: container_record,
        trait_name: TraitName::CcIndex { index_type, output_type },
        impl_for: ImplFor::T,
        format_first_param_as_self: true,
        drop_return: false,
        associated_return_type: Some(make_rs_ident("Output")),
        force_const_reference_params: false,
    };
    Ok(ApiFuncShape { func_name, impl_kind })
}

fn generate_cc_operator_index_mut_impls(
    db: &BindingsGenerator,
    func: &Func,
    container_record: FfiRc<Record>,
    index_type: Rc<RsTypeKind>,
    return_type: &RsTypeKind,
    errors: &Errors,
) -> ErrorsOr<ApiFuncShape> {
    let func_name = make_rs_ident("cc_index_mut");

    let output_type: Rc<RsTypeKind> = match return_type {
        RsTypeKind::Reference { referent, mutability, is_cref, .. } => {
            if *is_cref {
                bail_to_errors!(
                    errors,
                    "operator[] would, but cannot, return a CRef, as std::ops::IndexMut requires returning a native Rust reference"
                );
            }
            if mutability.is_const() {
                errors.add(anyhow!("(mutable) operator[] must return a non-const value"));
            }
            referent.clone()
        }
        _ => {
            bail_to_errors!(
                errors,
                "In the return value of operator[], expected reference return type, found {}",
                db.cc_type_debug_name(func.return_type())
            )
        }
    };

    let impl_kind = ImplKind::Trait {
        record: container_record,
        trait_name: TraitName::CcIndexMut { index_type, output_type },
        impl_for: ImplFor::T,
        format_first_param_as_self: true,
        drop_return: false,
        associated_return_type: Some(make_rs_ident("Output")),
        force_const_reference_params: false,
    };
    Ok(ApiFuncShape { func_name, impl_kind })
}

/// Generates the shape of a `PartialOrd` impl backed by one of the C++ comparison operators
/// (`<=>`, `<`, `>`, `<=`, `>=`).
///
/// Rust only allows a single `PartialOrd` impl for a given pair of operand types, so if the C++
/// type overloads several comparison operators, only the most preferred one (see
/// [`PartialOrdOp::ALL`]) is bound. The remaining operators emit an explanatory error comment and
/// are served by the default `PartialOrd` methods, which are derived from `partial_cmp`.
/// `operator<=>` implements `partial_cmp` directly; for the other operators, `partial_cmp` is
/// synthesized.
fn api_func_shape_for_operator_partial_ord(
    db: &BindingsGenerator,
    func: &Func,
    param_types: &mut [RsTypeKind],
    op: PartialOrdOp,
    errors: &Errors,
) -> ErrorsOr<ApiFuncShape> {
    let op_name = op.cc_name();
    // If a more preferred relational operator already implements `PartialOrd` for these operand
    // types, rely on the default `PartialOrd` methods instead of generating a conflicting impl.
    for preferred_op in op.preferred_ops() {
        let preferred_op_name = preferred_op.cc_name();
        let preferred_binding = db.get_binding(
            UnqualifiedIdentifier::Operator(Operator::new(preferred_op_name)),
            param_types.into(),
        );
        if let Some(FunctionBinding {
            impl_kind: ImplKind::Trait { trait_name: TraitName::PartialOrd { .. }, .. },
            status: Ok(()),
            ..
        }) = preferred_binding
        {
            bail_to_errors!(
                errors,
                "Bindings for operator{op_name} were omitted because PartialOrd is already implemented via operator{preferred_op_name}"
            );
        }
    }

    // PartialOrd requires PartialEq, so we need to make sure operator== is
    // implemented for this Record type.
    let partialeq_binding =
        db.get_binding(UnqualifiedIdentifier::Operator(Operator::new("==")), param_types.into());
    match partialeq_binding {
        Some(FunctionBinding {
            impl_kind: ImplKind::Trait { trait_name: TraitName::PartialEq { .. }, .. },
            status: Ok(()),
            ..
        }) => {}
        _ => errors.add(anyhow!("operator{op_name} where operator== is missing.")),
    }

    let (lhs, rhs) = comparison_operator_args(db, func, param_types, op_name, errors)?;
    // `operator<=>` implements `partial_cmp` with a single call, so it can implement
    // `PartialOrd<Rhs>` for any `Rhs`. The relational operators can't, at this moment: our
    // implementation of `partial_cmp` for them calls the operator with the operands in both
    // orders, which would require checking that both lt(&T1, &T2) and lt(&T2, &T1) are
    // implemented. In other words, both lt implementations would need to query for the existence
    // of the other, which would create a cyclic dependency.
    //
    // Note that this only compares the record types. This is fine as long as we keep the
    // requirement that at least one side of the operator must be a record (which is enforced by
    // comparison_operator_args).
    if op != PartialOrdOp::Spaceship && lhs.record != rhs.record {
        bail_to_errors!(
            errors,
            "operator{op_name} where lhs and rhs are not the same type. This is not yet supported."
        );
    }
    let func_name = make_rs_ident(op.rs_method_name());
    let impl_kind = comparison_operator_impl_kind(
        TraitName::PartialOrd { param: Rc::new(rhs.unreferenced_type.clone()), op },
        lhs,
        rhs,
    );
    Ok(ApiFuncShape { func_name, impl_kind })
}

fn api_func_shape_for_operator_assign(
    db: &BindingsGenerator,
    func: &Func,
    maybe_record: Option<&FfiRc<Record>>,
    param_types: &mut [RsTypeKind],
    errors: &Errors,
) -> Option<ApiFuncShape> {
    assert_eq!(param_types.len(), 2, "Unexpected number of parameters in operator=: {func:?}");
    let Some(record) = maybe_record else {
        errors.add(anyhow!("operator= must be a member function"));
        return None;
    };
    materialize_ctor_in_caller(func, param_types);
    unelide_trait_param_lifetimes(&mut param_types[1..]);

    let rhs = &param_types[1];

    // Use `UnpinAssign` (`&mut self`) for `Unpin` records to avoid overlapping
    // `Assign`'s blanket `Unpin + CtorNew` impls in `ctor.rs`.
    let trait_name;
    let func_name;
    if record.is_unpin() {
        if rhs.is_ref_to(record) && record.should_derive_copy() {
            // `MoveAndAssignViaCopy` is derived for `Copy` types, so we don't need to generate
            // `UnpinAssign` explicitly.
            return None;
        }

        trait_name = intern!(db.interner(), "::ctor::UnpinAssign");
        func_name = make_rs_ident("unpin_assign");
    } else {
        trait_name = intern!(db.interner(), "::ctor::Assign");
        func_name = make_rs_ident("assign")
    };

    let impl_kind = ImplKind::Trait {
        record: record.clone(),
        trait_name: TraitName::Other {
            name: trait_name,
            params: Rc::new([rhs.clone()]),
            is_unsafe_fn: false,
        },
        impl_for: ImplFor::T,
        format_first_param_as_self: true,
        drop_return: true,
        associated_return_type: None,
        force_const_reference_params: false,
    };
    Some(ApiFuncShape { func_name, impl_kind })
}

fn api_func_shape_for_operator_unary_plus(
    db: &BindingsGenerator,
    param_type: &RsTypeKind,
    errors: &Errors,
) -> ErrorsOr<ApiFuncShape> {
    let (record, _) = extract_first_operator_parameter(db, param_type, errors)?;
    Ok(ApiFuncShape {
        func_name: make_rs_ident("unary_plus"),
        impl_kind: ImplKind::Struct {
            is_unsafe: false,
            record,
            format_first_param_as_self: true,
            is_renamed_unpin_constructor: false,
        },
    })
}

fn extract_first_operator_parameter(
    db: &BindingsGenerator,
    param_types: &RsTypeKind,
    errors: &Errors,
) -> ErrorsOr<(FfiRc<Record>, ImplFor)> {
    match param_types {
        RsTypeKind::Record { record, .. } => Ok((record.clone(), ImplFor::T)),
        RsTypeKind::IncompleteRecord { incomplete_record, .. } => {
            bail_to_errors!(
                            errors,
                            "Incomplete record types are not yet supported as first parameter of operator, found {cc_name}", cc_name=incomplete_record.cc_name(),
                        )
        }
        RsTypeKind::Reference { referent, .. } => Ok((
            expect_possibly_incomplete_record(db, referent, "first operator parameter", errors)?
                .clone(),
            ImplFor::RefT,
        )),
        RsTypeKind::RvalueReference { .. } => {
            bail_to_errors!(
                            errors,
                            "Rvalue reference types are not yet supported as first parameter of operators (b/219826128)",
                        )
        }
        _ => bail_to_errors!(
            errors,
            "Non-record-nor-reference operator parameters are not yet supported, found {}",
            param_types.display(db)
        ),
    }
}

fn expect_possibly_incomplete_record<'b>(
    db: &BindingsGenerator,
    type_kind: &'b RsTypeKind,
    value_desc: &str,
    errors: &Errors,
) -> ErrorsOr<&'b FfiRc<Record>> {
    match type_kind {
        RsTypeKind::Record { record, .. } => Ok(record),
        RsTypeKind::IncompleteRecord { .. } => bail_to_errors!(
            errors,
            "Incomplete record types are not yet supported as {value_desc}, found {}",
            type_kind.display(db),
        ),
        _ => bail_to_errors!(
            errors,
            "Expected {value_desc} to be a record or incomplete record, found {}",
            type_kind.display(db),
        ),
    }
}

fn record_type_of_compound_assignment<'b>(
    db: &BindingsGenerator,
    lhs_type: &'b mut RsTypeKind,
    errors: &Errors,
) -> ErrorsOr<&'b FfiRc<Record>> {
    let lhs_str = lhs_type.display(db).to_string();
    let fix_mutability = |mutability: &mut Mutability| {
        if mutability.is_const() {
            errors.add(anyhow!(
                "Compound assignment with const left-hand side is not supported, found {lhs_str}"
            ));
            *mutability = Mutability::Mut;
        }
    };

    let lhs_record_type: &FfiRc<Record> = match lhs_type {
        RsTypeKind::Record { record, .. } => {
            errors.add(anyhow!("Compound assignment with by-value left-hand side is not yet supported, found {lhs_str}"));
            record
        }
        RsTypeKind::IncompleteRecord { .. } => {
            bail_to_errors!(errors, "Compound assignment with incomplete record left-hand side is not yet supported, found {lhs_str}")
        }
        RsTypeKind::Reference { referent, mutability, .. } => {
            fix_mutability(mutability);
            expect_possibly_incomplete_record(db, referent, "compound assignment first parameter", errors)?
        }
        RsTypeKind::RvalueReference { referent, mutability, .. } => {
            errors.add(anyhow!("Compound assignment with rvalue reference is not yet supported (b/219826128), found {lhs_str}"));
            fix_mutability(mutability);
            expect_possibly_incomplete_record(db, referent, "compound assignment first parameter", errors)?
        }
        RsTypeKind::Pointer { pointee, mutability, .. } => {
            errors.add(anyhow!("Compound assignment operators are not yet supported for pointers with unknown lifetime (b/219826128), found {lhs_str}"));
            fix_mutability(mutability);
            expect_possibly_incomplete_record(db, pointee, "compound assignment first parameter", errors)?
        }
        _ => panic!("Compound assignment operator defined, but first parameter is not a record or reference: {lhs_str}"),
    };
    if !lhs_record_type.is_unpin() {
        // Note: we bail here to avoid generating an impl with `self: Pin<&mut Self>`
        // which will fail to compile. This could be relaxed in the future.
        bail_to_errors!(
            errors,
            "Compound assignment operators are not supported for non-Unpin types, found {lhs_str}"
        );
    }
    Ok(lhs_record_type)
}

/// Reports a fatal error generating bindings for a function.
/// Fatal errors should only be reported
fn report_fatal_func_error(db: &BindingsGenerator<'_>, func: &Func, msg: &str) {
    db.fatal_errors().report(&format!("{}: {}", DeclLocationOrUnknown(func.decl_loc()), msg));
}

fn api_func_shape_for_operator_call(
    db: &BindingsGenerator,
    func: &Func,
    maybe_record: Option<&FfiRc<Record>>,
    param_types: &mut [RsTypeKind],
    return_type: &RsTypeKind,
    errors: &Errors,
) -> Option<ApiFuncShape> {
    let Some(record) = maybe_record else {
        errors.add(anyhow!("operator() must be a member function"));
        return None;
    };
    if !func.is_instance_method() {
        errors.add(anyhow!("operator() must be a non-static member function"));
        return None;
    }
    let Some(instance_method_metadata) = func.instance_method_metadata() else {
        panic!("Missing instance method metadata in an instance method: {:?}", func);
    };
    let is_const = instance_method_metadata.is_const();
    // If the record already has an item sharing the Rust value namespace with this name (e.g. a
    // C++ `call()` method, constant, static data member, nested enum, inherited method, or
    // `[[no_unique_address]]` field accessor), append underscores until the name is free.
    // Otherwise, the generated method would collide or be dropped as an ambiguous overload set.
    let mut name = if is_const { "call" } else { "call_mut" }.to_string();
    while record_has_conflicting_rs_name(db, record, &name) {
        name.push('_');
    }
    Some(api_func_shape_for_identifier(db, func, Some(record), param_types, return_type, &name))
}

/// Returns true if `record` already exposes a value-namespace item with Rust name `name` in
/// `impl T` or `pub mod t`.
fn record_has_conflicting_rs_name(db: &BindingsGenerator, record: &Record, name: &str) -> bool {
    let has_direct_conflict = record.children().iter().any(|item| match item {
        Item::Func(f) => {
            // Hidden friend functions emit at namespace scope, not on the record.
            f.adl_enclosing_record().is_none()
                && matches!(f.rs_name(), UnqualifiedIdentifier::Identifier(id) if id.as_str() == name)
        }
        Item::Constant(c) => c.rs_name().as_str() == name,
        Item::GlobalVar(v) => v.rs_name().as_str() == name,
        Item::Enum(e) => e.rs_name().as_str() == name,
        _ => false,
    });
    if has_direct_conflict {
        return true;
    }
    // Regular struct fields live in a separate namespace from inherent methods, but public
    // `[[no_unique_address]]` fields generate inherent accessor methods in `impl T`.
    let has_no_unique_address_accessor = record.fields().iter().any(|field| {
        field.is_no_unique_address()
            && field.access() == ir::AccessSpecifier::Public
            && field.rust_identifier().is_some_and(|id| id.as_str() == name)
    });
    if has_no_unique_address_accessor {
        return true;
    }
    record.unambiguous_public_bases().iter().any(|base| {
        let Some(Item::Record(base_record)) = db.ir().get_decl(base.base_record_id()) else {
            return false;
        };
        db.collect_unqualified_member_functions(base_record.clone()).iter().any(|f| {
            !f.cc_name().is_constructor()
                && !f.cc_name().is_destructor()
                && f.adl_enclosing_record().is_none()
                && matches!(f.rs_name(), UnqualifiedIdentifier::Identifier(id) if id.as_str() == name)
        })
    })
}

fn api_func_shape_for_operator(
    db: &BindingsGenerator,
    func: &Func,
    maybe_record: Option<&FfiRc<Record>>,
    param_types: &mut [RsTypeKind],
    return_type: &RsTypeKind,
    op: &Operator,
    errors: &Errors,
) -> Option<ApiFuncShape> {
    // `operator()` binds as an inherent method (`call`/`call_mut`) via
    // `api_func_shape_for_identifier`, which supports `unsafe fn` directly.
    if op.name() != "()"
        && let SafetyAnnotation::Unsafe = func.safety_annotation()
    {
        report_fatal_func_error(db, func, "Unsafe annotations on operators are not supported");
    }
    match op.name() {
        "==" => api_func_shape_for_operator_eq(db, func, param_types, errors).ok(),
        "!=" => api_func_shape_for_operator_ne(db, func, param_types, errors).ok().flatten(),
        "<=>" | "<" | ">" | "<=" | ">=" => {
            let partial_ord_op = PartialOrdOp::from_cc_name(op.name())
                .expect("comparison operator should map to a PartialOrdOp");
            api_func_shape_for_operator_partial_ord(db, func, param_types, partial_ord_op, errors)
                .ok()
        }
        "=" => api_func_shape_for_operator_assign(db, func, maybe_record, param_types, errors),
        "+" if param_types.len() == 1 => {
            api_func_shape_for_operator_unary_plus(db, &param_types[0], errors).ok()
        }
        "[]" => api_func_shape_for_operator_index(db, func, param_types, return_type, errors).ok(),
        "()" => api_func_shape_for_operator_call(
            db,
            func,
            maybe_record,
            param_types,
            return_type,
            errors,
        ),
        _ => {
            let Some(op_metadata) =
                OPERATOR_METADATA.by_cc_name_and_params.get(&(op.name(), param_types.len()))
            else {
                errors.add(anyhow!(
                    "Bindings for this kind of operator (operator {op} with {n} parameter(s)) are not supported",
                    op = op.name(),
                    n = param_types.len(),
                ));
                return None;
            };
            materialize_ctor_in_caller(func, param_types);
            if param_types.len() > 1 {
                unelide_trait_param_lifetimes(&mut param_types[1..]);
            }
            let trait_name = op_metadata.trait_name;
            if op_metadata.is_compound_assignment {
                let record =
                    record_type_of_compound_assignment(db, &mut param_types[0], errors).ok()?;
                let func_name = make_rs_ident(op_metadata.method_name);
                let impl_kind = ImplKind::Trait {
                    record: record.clone(),
                    trait_name: TraitName::Other {
                        name: intern!(db.interner(), "::core::ops::{trait_name}"),
                        params: Rc::from(&param_types[1..]),
                        is_unsafe_fn: false,
                    },
                    impl_for: ImplFor::T,
                    format_first_param_as_self: true,
                    drop_return: true,
                    associated_return_type: None,
                    force_const_reference_params: false,
                };
                Some(ApiFuncShape { func_name, impl_kind })
            } else {
                let (record, impl_for) =
                    extract_first_operator_parameter(db, &param_types[0], errors).ok()?;
                let func_name = make_rs_ident(op_metadata.method_name);
                let impl_kind = ImplKind::Trait {
                    record,
                    trait_name: TraitName::Other {
                        name: intern!(db.interner(), "::core::ops::{trait_name}"),
                        params: Rc::from(&param_types[1..]),
                        is_unsafe_fn: false,
                    },
                    impl_for,
                    format_first_param_as_self: true,
                    drop_return: false,
                    associated_return_type: Some(make_rs_ident("Output")),
                    force_const_reference_params: false,
                };
                Some(ApiFuncShape { func_name, impl_kind })
            }
        }
    }
}

/// Returns whether `ty` contains a non-pointer projection where a record requiring lifetime
/// parameters was given the wrong number (formatted as `'static`).
fn has_static_projection(db: &BindingsGenerator, ty: &RsTypeKind) -> bool {
    find_static_projection(
        db, ty, /* callable_results_only= */ false, /* assuming_records_only= */ false,
    )
}

/// Returns whether `ty` contains a callable whose return type has a `'static` projection (see
/// `has_static_projection`).
///
/// Lifetimes cannot be written inside a callable signature, so such a projection never comes from
/// an explicit `$static`: the callable's results may borrow from data, such as the callable's own
/// state, that does not outlive them.
///
/// If `assuming_records_only` is true, only records whose own target uses `assume_lifetimes`
/// count.
fn has_callable_result_static_projection(
    db: &BindingsGenerator,
    ty: &RsTypeKind,
    assuming_records_only: bool,
) -> bool {
    find_static_projection(db, ty, /* callable_results_only= */ true, assuming_records_only)
}

/// Implementation of `has_static_projection` and `has_callable_result_static_projection`.
///
/// If `callable_results_only` is true, only projections in the return type of a callable count.
/// If `assuming_records_only` is true, only projections of records whose own target uses
/// `assume_lifetimes` count.
fn find_static_projection(
    db: &BindingsGenerator,
    ty: &RsTypeKind,
    callable_results_only: bool,
    assuming_records_only: bool,
) -> bool {
    let recurse = |t: &RsTypeKind| {
        find_static_projection(db, t, callable_results_only, assuming_records_only)
    };
    match ty {
        RsTypeKind::Record {
            record,
            uniform_repr_template_type,
            customize_methods,
            lifetimes,
            ..
        } => {
            if !callable_results_only
                && !record.is_raw_string_view()
                && (!assuming_records_only
                    || target_assumes_lifetimes(db, record.as_ref().owning_target()))
                && db
                    .decl_lifetime_arity(record.id())
                    .is_ok_and(|arity| arity > 0 && lifetimes.len() != arity)
            {
                return true;
            }
            database::rs_snippet::record_template_params(
                db,
                record.as_ref(),
                uniform_repr_template_type.as_deref(),
                customize_methods.as_deref(),
            )
            .is_ok_and(|params| params.iter().any(recurse))
        }
        RsTypeKind::TypeAlias { underlying_type: t, .. }
        | RsTypeKind::Reference { referent: t, .. }
        | RsTypeKind::RvalueReference { referent: t, .. }
        | RsTypeKind::CArray { element_type: t, .. } => recurse(t),
        RsTypeKind::BridgeType { bridge_type, .. } => {
            match bridge_type {
                BridgeRsTypeKind::Bridge { generic_types, .. } => generic_types.iter().any(recurse),
                BridgeRsTypeKind::StdOptional(t)
                | BridgeRsTypeKind::C9Co { result_type: t, .. }
                | BridgeRsTypeKind::AbslOptionalRef { inner: t, .. } => recurse(t),
                BridgeRsTypeKind::StdPair(t1, t2) => recurse(t1) || recurse(t2),
                // Any projection in a callable's return type counts, including one nested in a
                // further callable.
                BridgeRsTypeKind::Callable(c) if callable_results_only => find_static_projection(
                    db,
                    &c.return_type,
                    /* callable_results_only= */ false,
                    assuming_records_only,
                ),
                BridgeRsTypeKind::Callable(c) => {
                    c.param_types.iter().chain(std::iter::once(c.return_type.as_ref())).any(recurse)
                }
                BridgeRsTypeKind::StdString { .. }
                | BridgeRsTypeKind::ProtoMessageBridge { .. } => false,
            }
        }
        RsTypeKind::Box { pointee, .. } => pointee.as_deref().is_some_and(recurse),
        RsTypeKind::ExistingRustType { type_args, .. } => type_args.iter().any(recurse),
        RsTypeKind::FuncPtr { return_type, param_types, .. } => {
            param_types.iter().chain(std::iter::once(return_type.as_ref())).any(recurse)
        }
        RsTypeKind::Pointer { .. }
        | RsTypeKind::Error { .. }
        | RsTypeKind::IncompleteRecord { .. }
        | RsTypeKind::Enum { .. }
        | RsTypeKind::Primitive(..) => false,
    }
}

/// Returns whether the result of `func` carries unknown lifetimes that projected a record result
/// to `'static`, so the generated function must be `unsafe`: either explicit `$unknown` lifetimes,
/// or the lifetimes of a record returned by a returned callable, which cannot be written.
fn result_has_unknown_lifetime(
    db: &BindingsGenerator,
    func: &Func,
    return_type: &RsTypeKind,
) -> bool {
    result_has_explicit_unknown_lifetime(db, func, return_type)
        || result_has_callable_result_lifetime(db, func, return_type)
}

/// Returns whether `target` uses `assume_lifetimes`.
fn target_assumes_lifetimes(db: &BindingsGenerator, target: &BazelLabel) -> bool {
    db.ir().target_crubit_features(target).contains(crubit_feature::CrubitFeature::AssumeLifetimes)
}

/// Returns whether `func` is under `assume_lifetimes`.
fn assumes_lifetimes(db: &BindingsGenerator, func: &Func) -> bool {
    target_assumes_lifetimes(db, func.owning_target())
}

/// Returns whether the result of `func` carries explicit `$unknown` lifetimes that projected a
/// record result to `'static`.
fn result_has_explicit_unknown_lifetime(
    db: &BindingsGenerator,
    func: &Func,
    return_type: &RsTypeKind,
) -> bool {
    assumes_lifetimes(db, func)
        && has_static_projection(db, return_type)
        && lifetime_defaults_transform::result_has_explicit_unknown_lifetime(db, func)
}

/// Returns whether the result of `func` contains a callable whose results were projected to
/// `'static` because their lifetimes cannot be written.
///
/// A function in a target without `assume_lifetimes` can still return a callable whose results are
/// a record from a target with `assume_lifetimes`, bound as `'static`, so for such a function only
/// records whose own target uses `assume_lifetimes` count. Other types with lifetime parameters,
/// such as `absl::Span`, are not projected to `'static` there.
fn result_has_callable_result_lifetime(
    db: &BindingsGenerator,
    func: &Func,
    return_type: &RsTypeKind,
) -> bool {
    has_callable_result_static_projection(
        db,
        return_type,
        /* assuming_records_only= */ !assumes_lifetimes(db, func),
    )
}

/// Returns the parameters of `func` paired with `param_types`, which may omit the leading `this`
/// parameter.
fn params_with_types<'a>(
    func: &'a Func,
    param_types: &'a [RsTypeKind],
) -> impl Iterator<Item = (&'a FuncParam, &'a RsTypeKind)> {
    let params = func.params();
    debug_assert!(param_types.len() <= params.len());
    params[params.len().saturating_sub(param_types.len())..].iter().zip(param_types)
}

/// Returns whether the parameter `param` of `func`, bound as `param_type`, carries explicit
/// `$unknown` lifetimes that projected a record to `'static`, so the generated function must be
/// `unsafe`.
///
/// `rs_type_kind_safety` does not see every such projection (for example, it does not look into
/// the element of `std::optional`). For `std::optional<View $unknown>&`, the C++ function may
/// store a view of any lifetime that safe Rust would then read as `View<'static>`.
fn param_has_unknown_lifetime(
    db: &BindingsGenerator,
    func: &Func,
    param: &FuncParam,
    param_type: &RsTypeKind,
) -> bool {
    let assume_lifetimes = db
        .ir()
        .target_crubit_features(func.owning_target())
        .contains(crubit_feature::CrubitFeature::AssumeLifetimes);
    assume_lifetimes
        && has_static_projection(db, param_type)
        && lifetime_defaults_transform::type_has_explicit_unknown_lifetime(db, param.type_())
}

/// Returns whether `reason` is only the lifetime-arity reason that `rs_type_kind_safety` gives for
/// a record bound with `'static` in place of its lifetimes ("type V has 1 lifetime parameter, but
/// 0 were provided; ..."), as opposed to a combined or different reason.
fn is_lifetime_arity_reason(reason: &str) -> bool {
    reason.starts_with("type ")
        && reason.contains(" lifetime parameter")
        && reason.matches(';').count() == 1
        && reason.ends_with("; callers must ensure that arguments have the appropriate lifetime")
}

fn api_func_shape_for_identifier(
    db: &BindingsGenerator,
    func: &Func,
    maybe_record: Option<&FfiRc<Record>>,
    param_types: &mut [RsTypeKind],
    return_type: &RsTypeKind,
    name: &str,
) -> ApiFuncShape {
    let is_unsafe = match func.safety_annotation() {
        SafetyAnnotation::Unannotated => {
            let mut param_type_iter = param_types.iter();
            if func.cc_name().is_constructor() {
                // This is a renamed constructor.
                //
                // Discard the `this` parameter, as constructors of unsafe types are not
                // automatically considered unsafe. Similarly to Rust's raw pointer types, creating
                // an unsafe type is safe, but using one is not.
                let _ = param_type_iter.next();
            }
            param_type_iter.any(|p| db.rs_type_kind_safety(p.clone()).is_some())
                || params_with_types(func, param_types)
                    .any(|(param, ty)| param_has_unknown_lifetime(db, func, param, ty))
                || db.unknown_lifetime_safety(return_type.clone()).is_some()
                || result_has_unknown_lifetime(db, func, return_type)
        }
        SafetyAnnotation::Unsafe => true,
        SafetyAnnotation::DisableUnsafe => false,
    };

    let func_name = make_rs_ident(name);
    let Some(record) = maybe_record else {
        return ApiFuncShape { func_name, impl_kind: ImplKind::None { is_unsafe } };
    };
    let is_renamed_unpin_constructor = func.cc_name().is_constructor() && record.is_unpin();
    let format_first_param_as_self = if func.is_instance_method() {
        let Some(first_param) = param_types.first() else {
            panic!("Missing `__this` parameter in an instance method: {:?}", func);
        };
        first_param.is_ref_to(record)
    } else {
        false
    };
    ApiFuncShape {
        func_name,
        impl_kind: ImplKind::Struct {
            record: record.clone(),
            format_first_param_as_self,
            is_renamed_unpin_constructor,
            is_unsafe,
        },
    }
}

fn api_func_shape_for_destructor(
    db: &BindingsGenerator,
    func: &Func,
    maybe_record: Option<&FfiRc<Record>>,
    param_types: &mut [RsTypeKind],
) -> Option<ApiFuncShape> {
    if let SafetyAnnotation::Unsafe = func.safety_annotation() {
        report_fatal_func_error(db, func, "Unsafe annotations on destructors are not supported");
    }
    let Some(record) = maybe_record else {
        panic!("Destructors are always member functions, but found: {func:?}");
    };
    // Note: to avoid double-destruction of the fields, they are all wrapped in
    // ManuallyDrop in this case. See `generate_record`.
    if !db.record_should_implement_drop(record) {
        return None;
    }
    if record.is_unpin() {
        let func_name = make_rs_ident("drop");
        let impl_kind = ImplKind::Trait {
            record: record.clone(),
            trait_name: TraitName::Other {
                name: intern!(db.interner(), "Drop"),
                params: Rc::from([]),
                is_unsafe_fn: false,
            },
            impl_for: ImplFor::T,
            format_first_param_as_self: true,
            drop_return: false,
            associated_return_type: None,
            force_const_reference_params: false,
        };
        Some(ApiFuncShape { func_name, impl_kind })
    } else {
        materialize_ctor_in_caller(func, param_types);
        let func_name = make_rs_ident("pinned_drop");
        let impl_kind = ImplKind::Trait {
            record: record.clone(),
            trait_name: TraitName::Other {
                name: intern!(db.interner(), "::ctor::PinnedDrop"),
                params: Rc::from([]),
                is_unsafe_fn: true,
            },
            impl_for: ImplFor::T,
            format_first_param_as_self: true,
            drop_return: false,
            associated_return_type: None,
            force_const_reference_params: false,
        };
        Some(ApiFuncShape { func_name, impl_kind })
    }
}

/// Issue any errors related to unsafe constructors being unsupported.
/// Returns the unsafe parameters if any, instead of adding errors, when appropriate.
fn issue_unsafe_constructor_errors(
    db: &BindingsGenerator,
    func: &Func,
    record: &FfiRc<Record>,
    param_types: &[RsTypeKind],
    errors: &Errors,
) -> Option<String> {
    match func.safety_annotation() {
        SafetyAnnotation::DisableUnsafe => None,
        SafetyAnnotation::Unsafe => {
            errors.add(anyhow!(
                "Constructors cannot be `unsafe`, but an explicit unsafe annotation was provided. See b/216648347."));
            None
        }
        SafetyAnnotation::Unannotated => {
            // Move and copy constructors are excepted from this check, as Google C++ style
            // disallows move and copy constructors which require invariants to hold on public
            // fields of the source object.
            let is_move_or_copy_ctor = matches!(param_types, [_this, arg] if arg.is_ref_to(record));
            if is_move_or_copy_ctor {
                return None;
            }

            // We skip the first parameter because it's the implicit `this` parameter.
            // Constructors of unsafe types are not automatically considered unsafe.
            let unsafe_params = func
                .params()
                .iter()
                .zip(param_types)
                .skip(1)
                .filter_map(|(param, param_type)| {
                    let param_name = param.identifier();
                    let reason = if param_has_unknown_lifetime(db, func, param, param_type) {
                        "the C++ function does not say how long it keeps this value or what it may store into it (its lifetime is unknown), so it is bound as `'static`".to_string()
                    } else {
                        db.rs_type_kind_safety((*param_type).clone())?.to_string()
                    };
                    Some(format!("\n    `{param_name}`: {reason}"))
                })
                .collect::<Vec<String>>()
                .join("");
            if !unsafe_params.is_empty() {
                Some(unsafe_params)
            } else {
                None
            }
        }
    }
}

fn count_elided_uniform_repr_lifetimes(ty: &RsTypeKind) -> usize {
    match ty {
        RsTypeKind::Record { uniform_repr_template_type: Some(urt), .. } => match urt.as_ref() {
            UniformReprTemplateType::AbslSpan {
                include_lifetime, lifetime, element_type, ..
            } => {
                usize::from(*include_lifetime && lifetime.as_ref().is_none_or(Lifetime::is_elided))
                    + count_elided_uniform_repr_lifetimes(element_type)
            }
            UniformReprTemplateType::StdStringView { lifetime, .. } => {
                usize::from(lifetime.is_elided())
            }
            UniformReprTemplateType::StdVector { element_type }
            | UniformReprTemplateType::StdOptional { element_type }
            | UniformReprTemplateType::StdUniquePtr { element_type, .. }
            | UniformReprTemplateType::StdAtomic { element_type, .. }
            | UniformReprTemplateType::StdSharedPtr { element_type, .. } => {
                count_elided_uniform_repr_lifetimes(element_type)
            }
            UniformReprTemplateType::StdVariant { element_types } => {
                element_types.iter().map(count_elided_uniform_repr_lifetimes).sum()
            }
        },
        RsTypeKind::Pointer { pointee, .. } => count_elided_uniform_repr_lifetimes(pointee),
        RsTypeKind::Box { pointee: Some(pointee), .. } => {
            count_elided_uniform_repr_lifetimes(pointee)
        }
        RsTypeKind::ExistingRustType { type_args, .. } => {
            type_args.iter().map(count_elided_uniform_repr_lifetimes).sum()
        }
        RsTypeKind::BridgeType { bridge_type, .. } => match bridge_type {
            BridgeRsTypeKind::StdOptional(inner) => count_elided_uniform_repr_lifetimes(inner),
            BridgeRsTypeKind::StdPair(first, second) => {
                count_elided_uniform_repr_lifetimes(first)
                    + count_elided_uniform_repr_lifetimes(second)
            }
            _ => 0,
        },
        RsTypeKind::TypeAlias { lifetimes, underlying_type, .. } if lifetimes.is_empty() => {
            count_elided_uniform_repr_lifetimes(underlying_type)
        }
        _ => 0,
    }
}

fn unelide_uniform_repr_lifetimes(
    ty: &mut RsTypeKind,
    next_lifetime: &mut impl FnMut() -> Lifetime,
) {
    if count_elided_uniform_repr_lifetimes(ty) == 0 {
        return;
    }
    match ty {
        RsTypeKind::Record { uniform_repr_template_type: Some(urt), .. } => {
            match Rc::make_mut(urt) {
                UniformReprTemplateType::AbslSpan {
                    include_lifetime,
                    lifetime,
                    element_type,
                    ..
                } => {
                    if *include_lifetime && lifetime.as_ref().is_none_or(Lifetime::is_elided) {
                        *lifetime = Some(next_lifetime());
                    }
                    unelide_uniform_repr_lifetimes(element_type, next_lifetime);
                }
                UniformReprTemplateType::StdStringView { lifetime, .. } => {
                    if lifetime.is_elided() {
                        *lifetime = next_lifetime();
                    }
                }
                UniformReprTemplateType::StdVector { element_type }
                | UniformReprTemplateType::StdOptional { element_type }
                | UniformReprTemplateType::StdUniquePtr { element_type, .. }
                | UniformReprTemplateType::StdAtomic { element_type, .. }
                | UniformReprTemplateType::StdSharedPtr { element_type, .. } => {
                    unelide_uniform_repr_lifetimes(element_type, next_lifetime);
                }
                UniformReprTemplateType::StdVariant { element_types } => {
                    let mut updated: Vec<RsTypeKind> = element_types.iter().cloned().collect();
                    for elem in &mut updated {
                        unelide_uniform_repr_lifetimes(elem, next_lifetime);
                    }
                    *element_types = Rc::from(updated);
                }
            }
        }
        RsTypeKind::Pointer { pointee, .. } => {
            unelide_uniform_repr_lifetimes(Rc::make_mut(pointee), next_lifetime);
        }
        RsTypeKind::Box { pointee: Some(pointee), .. } => {
            unelide_uniform_repr_lifetimes(Rc::make_mut(pointee), next_lifetime);
        }
        RsTypeKind::ExistingRustType { type_args, .. } => {
            let mut updated: Vec<RsTypeKind> = type_args.iter().cloned().collect();
            for arg in &mut updated {
                unelide_uniform_repr_lifetimes(arg, next_lifetime);
            }
            *type_args = Rc::from(updated);
        }
        RsTypeKind::BridgeType { bridge_type, .. } => match bridge_type {
            BridgeRsTypeKind::StdOptional(inner) => {
                unelide_uniform_repr_lifetimes(Rc::make_mut(inner), next_lifetime);
            }
            BridgeRsTypeKind::StdPair(first, second) => {
                unelide_uniform_repr_lifetimes(Rc::make_mut(first), next_lifetime);
                unelide_uniform_repr_lifetimes(Rc::make_mut(second), next_lifetime);
            }
            _ => {}
        },
        RsTypeKind::TypeAlias { lifetimes, underlying_type, .. } if lifetimes.is_empty() => {
            unelide_uniform_repr_lifetimes(Rc::make_mut(underlying_type), next_lifetime);
        }
        _ => {}
    }
}

fn count_elided_trait_param_lifetimes(ty: &RsTypeKind) -> usize {
    match ty {
        RsTypeKind::BridgeType { bridge_type, .. } => match bridge_type {
            BridgeRsTypeKind::Callable(c) => {
                usize::from(c.lifetime().is_some_and(Lifetime::is_elided))
            }
            BridgeRsTypeKind::AbslOptionalRef { inner, .. } => match inner.as_ref() {
                RsTypeKind::Reference { referent, lifetime, .. } => {
                    usize::from(lifetime.is_elided())
                        + count_elided_uniform_repr_lifetimes(referent)
                }
                RsTypeKind::Pointer { pointee, .. } => count_elided_uniform_repr_lifetimes(pointee),
                RsTypeKind::BridgeType {
                    bridge_type:
                        BridgeRsTypeKind::ProtoMessageBridge {
                            kind: ProtoBridgeKind::View(lifetime) | ProtoBridgeKind::Mut(lifetime),
                            ..
                        },
                    ..
                } => usize::from(lifetime.is_elided()),
                _ => 0,
            },
            BridgeRsTypeKind::StdOptional(inner) => count_elided_trait_param_lifetimes(inner),
            BridgeRsTypeKind::StdPair(first, second) => {
                count_elided_trait_param_lifetimes(first)
                    + count_elided_trait_param_lifetimes(second)
            }
            _ => 0,
        },
        RsTypeKind::TypeAlias { underlying_type, .. } => {
            count_elided_trait_param_lifetimes(underlying_type)
        }
        _ => 0,
    }
}

fn unelide_trait_param_lifetimes_in_type(
    ty: &mut RsTypeKind,
    next_lifetime: &mut impl FnMut() -> Lifetime,
) {
    match ty {
        RsTypeKind::BridgeType { bridge_type, .. } => match bridge_type {
            BridgeRsTypeKind::Callable(c) => {
                if c.lifetime().is_some_and(Lifetime::is_elided)
                    && let Some(lt) = Rc::make_mut(c).lifetime_mut()
                {
                    *lt = next_lifetime();
                }
            }
            BridgeRsTypeKind::AbslOptionalRef { inner, .. } => match Rc::make_mut(inner) {
                RsTypeKind::Reference { referent, lifetime, .. } => {
                    if lifetime.is_elided() {
                        *lifetime = next_lifetime();
                    }
                    unelide_uniform_repr_lifetimes(Rc::make_mut(referent), next_lifetime);
                }
                RsTypeKind::Pointer { pointee, .. } => {
                    unelide_uniform_repr_lifetimes(Rc::make_mut(pointee), next_lifetime);
                }
                RsTypeKind::BridgeType {
                    bridge_type:
                        BridgeRsTypeKind::ProtoMessageBridge {
                            kind: ProtoBridgeKind::View(lifetime) | ProtoBridgeKind::Mut(lifetime),
                            ..
                        },
                    ..
                } if lifetime.is_elided() => {
                    *lifetime = next_lifetime();
                }
                _ => {}
            },
            BridgeRsTypeKind::StdOptional(inner) => {
                unelide_trait_param_lifetimes_in_type(Rc::make_mut(inner), next_lifetime);
            }
            BridgeRsTypeKind::StdPair(first, second) => {
                unelide_trait_param_lifetimes_in_type(Rc::make_mut(first), next_lifetime);
                unelide_trait_param_lifetimes_in_type(Rc::make_mut(second), next_lifetime);
            }
            _ => {}
        },
        RsTypeKind::TypeAlias { underlying_type, .. } => {
            unelide_trait_param_lifetimes_in_type(Rc::make_mut(underlying_type), next_lifetime);
        }
        _ => {}
    }
}

/// Replaces elided (`'_`) lifetimes on borrowed callables and `absl::optional_ref` inside `params`
/// with named lifetimes so they can appear in trait impl headers (`From<...>`, `CtorNew<...>`,
/// `UnpinAssign<...>`, `CcIndex<...>`, etc.), where an anonymous `&` or `'_` in a trait generic
/// argument fails to compile or breaks method signature matching.
fn unelide_trait_param_lifetimes(params: &mut [RsTypeKind]) {
    let count: usize = params.iter().map(count_elided_trait_param_lifetimes).sum();
    if count == 0 {
        return;
    }
    let mut used_names: HashSet<Rc<str>> = params
        .iter()
        .flat_map(|p| p.lifetimes())
        .filter(|lt| !lt.is_elided())
        .map(|lt| lt.0)
        .collect();
    let use_index = count > 1 || used_names.contains("__unelided");
    let mut next_index = 0usize;
    let mut next_lifetime = || {
        if !use_index && !used_names.contains("__unelided") {
            let lt = Lifetime::new("__unelided");
            used_names.insert(lt.0.clone());
            lt
        } else {
            loop {
                let idx = next_index;
                next_index += 1;
                let name = format!("__unelided_{idx}");
                if !used_names.contains(name.as_str()) {
                    let lt = Lifetime::new(&name);
                    used_names.insert(lt.0.clone());
                    return lt;
                }
            }
        }
    };
    for param in params {
        unelide_trait_param_lifetimes_in_type(param, &mut next_lifetime);
    }
}

fn api_func_shape_for_constructor(
    db: &BindingsGenerator,
    func: &Func,
    maybe_record: Option<&FfiRc<Record>>,
    param_types: &mut [RsTypeKind],
    errors: &Errors,
) -> Option<ApiFuncShape> {
    let Some(record) = maybe_record else {
        panic!("Constructors must be associated with a record.");
    };
    if let Err(err) = record.check_by_value() {
        errors.add(err);
    }
    materialize_ctor_in_caller(func, param_types);
    let unsafe_params = issue_unsafe_constructor_errors(db, func, record, param_types, errors);

    if !record.is_unpin() {
        let [_this, params @ ..] = param_types else {
            errors.add(anyhow!(
                "This is a bug in Crubit. Could not find `__this` parameter in a constructor: {}",
                db.debug_name(func.id())
            ));
            return None;
        };
        // Elided lifetimes won't "just work" when split across the `Ctor` trait impl, so we replace
        // them with a single named lifetime.
        // TODO(b/331685208): instead, return `impl Ctor` from `ctor_new`. It's infeasible (and
        // expensive) to deep-copy the RsTypeKind and mutate all sublifetimes.
        for param in &mut params[..] {
            match param {
                RsTypeKind::Reference { lifetime, .. }
                | RsTypeKind::RvalueReference { lifetime, .. }
                    if lifetime.is_elided() =>
                {
                    *lifetime = Lifetime::new("__unelided");
                }
                RsTypeKind::ExistingRustType { lifetimes, .. }
                | RsTypeKind::TypeAlias { lifetimes, .. }
                    if lifetimes.iter().any(Lifetime::is_elided) =>
                {
                    let new_lifetimes: Rc<[Lifetime]> = lifetimes
                        .iter()
                        .enumerate()
                        .map(|(i, lt)| {
                            if lt.is_elided() {
                                if lifetimes.len() == 1 {
                                    Lifetime::new("__unelided")
                                } else {
                                    Lifetime::new(&format!("__unelided_{i}"))
                                }
                            } else {
                                lt.clone()
                            }
                        })
                        .collect();
                    *lifetimes = new_lifetimes;
                }
                _ => {}
            }
        }
        // Run after the loop above so `unelide_trait_param_lifetimes` avoids colliding with any
        // `'__unelided` names just assigned to sibling reference/alias parameters.
        unelide_trait_param_lifetimes(params);
        // Check if there's still any elided lifetimes after the minimal transform above:
        for param in &params[..] {
            for lifetime in param.lifetimes() {
                if lifetime.is_elided() {
                    errors.add(anyhow!("b/331685208: Found a lifetime in a function parameter type {}, which prevents CtorNew bindings", param.display(db)));
                }
            }
        }

        let trait_name = if unsafe_params.is_some() {
            TraitName::UnsafeCtorNew(params.iter().cloned().collect())
        } else {
            TraitName::CtorNew(params.iter().cloned().collect())
        };

        let impl_kind = ImplKind::Trait {
            record: record.clone(),
            trait_name,
            impl_for: ImplFor::T,
            format_first_param_as_self: false,
            drop_return: false,
            associated_return_type: Some(make_rs_ident("CtorType")),
            force_const_reference_params: false,
        };
        return Some(ApiFuncShape { func_name: make_rs_ident("ctor_new"), impl_kind });
    }

    if param_types.len() > 1 {
        unelide_trait_param_lifetimes(&mut param_types[1..]);
    }

    if unsafe_params.is_some() {
        let func_name = make_rs_ident("unsafe_from");
        let impl_kind = ImplKind::new_trait(
            TraitName::UnsafeFrom(Rc::from(param_types[1..].to_vec())),
            record.clone(),
            /* format_first_param_as_self= */ false,
            /* force_const_reference_params= */ false,
        );
        return Some(ApiFuncShape { func_name, impl_kind });
    }

    match func.params().len() {
        0 => {
            errors.add(anyhow!(
                "This is a bug in Crubit. Could not find `__this` parameter in a constructor: {}",
                db.debug_name(func.id())
            ));
            None
        }
        1 => {
            let func_name = make_rs_ident("default");
            let impl_kind = ImplKind::new_trait(
                TraitName::Default,
                record.clone(),
                /* format_first_param_as_self= */ false,
                /* force_const_reference_params= */ false,
            );
            Some(ApiFuncShape { func_name, impl_kind })
        }
        2 if param_types[1].is_shared_ref_to(record) => {
            // Copy constructor.
            if should_derive_clone(record) {
                // `Clone` is derived, so we don't need to generate it explicitly.
                return None;
            }
            let func_name = make_rs_ident("clone");
            let impl_kind = ImplKind::new_trait(
                TraitName::Clone,
                record.clone(),
                /* format_first_param_as_self= */ true,
                /* force_const_reference_params= */ false,
            );
            Some(ApiFuncShape { func_name, impl_kind })
        }
        _ => {
            if param_types.len() == 2
                && param_types[1].is_rvalue_ref_to(record)
                && record.should_derive_copy()
            {
                // `MoveAndAssignViaCopy` is derived for `Copy` types, so we don't need to
                // generate move constructor bindings explicitly.
                return None;
            }
            let func_name = make_rs_ident("from");
            let impl_kind = ImplKind::new_trait(
                TraitName::From(Rc::from(param_types[1..].to_vec())),
                record.clone(),
                /* format_first_param_as_self= */ false,
                /* force_const_reference_params= */ false,
            );
            Some(ApiFuncShape { func_name, impl_kind })
        }
    }
}

fn api_func_shape_for_conversion_operator(
    func: &Func,
    maybe_record: Option<&FfiRc<Record>>,
    param_types: &mut [RsTypeKind],
    return_type: &RsTypeKind,
) -> Option<ApiFuncShape> {
    let Some(src_record) = maybe_record else {
        panic!("Conversion operators must be associated with a record.")
    };

    // src_type_kind is a reference type (`&Src` or `&mut Src`) on the Rust side.
    let src_type_kind = &param_types[0];
    let referent_type_kind = src_type_kind.referent().unwrap_or(src_type_kind);

    if matches!(return_type.unalias(), RsTypeKind::Error { .. })
        || matches!(src_type_kind.unalias(), RsTypeKind::Error { .. })
    {
        return None;
    }

    let is_rvalue = match func.instance_method_metadata() {
        Some(metadata) => metadata.reference() == ReferenceQualification::RValue,
        None => false,
    };

    let is_dst_unpin = return_type.is_unpin();

    let (trait_name, func_name, src_param_type) = if is_rvalue {
        if referent_type_kind.is_unpin() && is_dst_unpin {
            if return_type.canonical_for_function_id()
                == referent_type_kind.canonical_for_function_id()
            {
                // `core` provides a blanket `impl<T> From<T> for T`.
                return None;
            }
            (
                TraitName::From(Rc::new([referent_type_kind.clone()])),
                make_rs_ident("from"),
                referent_type_kind.clone(),
            )
        } else if referent_type_kind.is_unpin() && !is_dst_unpin {
            (
                TraitName::CtorNew(Rc::new([referent_type_kind.clone()])),
                make_rs_ident("ctor_new"),
                referent_type_kind.clone(),
            )
        } else {
            (
                TraitName::CtorNew(Rc::new([src_type_kind.clone()])),
                make_rs_ident("ctor_new"),
                src_type_kind.clone(),
            )
        }
    } else {
        if is_dst_unpin {
            (
                TraitName::From(Rc::new([src_type_kind.clone()])),
                make_rs_ident("from"),
                src_type_kind.clone(),
            )
        } else {
            (
                TraitName::CtorNew(Rc::new([src_type_kind.clone()])),
                make_rs_ident("ctor_new"),
                src_type_kind.clone(),
            )
        }
    };

    param_types[0] = src_param_type;

    let associated_return_type = if matches!(trait_name, TraitName::CtorNew(_)) {
        Some(make_rs_ident("CtorType"))
    } else {
        None
    };

    let impl_kind = ImplKind::Trait {
        record: src_record.clone(),
        trait_name,
        impl_for: ImplFor::Type(Rc::new(return_type.clone())),
        format_first_param_as_self: false,
        drop_return: false,
        associated_return_type,
        force_const_reference_params: false,
    };
    Some(ApiFuncShape { func_name, impl_kind })
}

/// Returns the shape of the generated Rust API for a given function definition.
///
/// If the shape is a trait, this also mutates the parameter types to be
/// trait-compatible. In particular, types which would be `Ctor![T]`
/// become a `RvalueReference<'_, T>`.
///
/// Returns:
///  * `None`: the function imported as "nothing". (For example, a defaulted destructor might be
///    mapped to no `Drop` impl at all.)
///  * `Some(ApiFuncShape)`: The function name and `ImplKind`.
fn api_func_shape(
    db: &BindingsGenerator,
    func: &Func,
    param_types: &mut [RsTypeKind],
    return_type: &RsTypeKind,
    errors: &Errors,
) -> Option<ApiFuncShape> {
    let maybe_record = match func.enclosing_item_id().map(|id| db.find_untyped_decl(id)) {
        None => None,
        Some(ir::Item::Namespace(_)) => None,
        Some(ir::Item::Record(record)) => Some(record),
        // If the record was replaced by an existing Rust type using `crubit_internal_rust_type`,
        // don't generate any bindings for its functions. (That can't work!)
        Some(ir::Item::ExistingRustType(_)) => return None,
        // (This case should be impossible.)
        // TODO(jeanpierreda): Add an error here.
        Some(_) => return None,
    };

    if is_friend_of_record_not_visible_by_adl(db, func, param_types) {
        return None;
    }

    match func.rs_name() {
        UnqualifiedIdentifier::Operator(op) => api_func_shape_for_operator(
            db,
            func,
            maybe_record,
            param_types,
            return_type,
            op,
            errors,
        ),
        UnqualifiedIdentifier::Identifier(id) => Some(api_func_shape_for_identifier(
            db,
            func,
            maybe_record,
            param_types,
            return_type,
            id.as_str(),
        )),
        UnqualifiedIdentifier::Destructor => {
            api_func_shape_for_destructor(db, func, maybe_record, param_types)
        }
        UnqualifiedIdentifier::Constructor => {
            api_func_shape_for_constructor(db, func, maybe_record, param_types, errors)
        }
        UnqualifiedIdentifier::ConversionOperator => {
            // Like constructors (see `issue_unsafe_constructor_errors`), an explicit unsafe
            // annotation on a conversion operator isn't supported, so it isn't bound.
            if let SafetyAnnotation::Unsafe = func.safety_annotation() {
                errors.add(anyhow!(
                    "Unsafe annotations on conversion operators are not supported. See b/216648347."
                ));
                return None;
            }
            api_func_shape_for_conversion_operator(func, maybe_record, param_types, return_type)
        }
    }
}

/// Returns the shape of the generated Rust API for a given function definition
/// or `None` if no function will be generated.
fn api_func_shape_if_some(
    db: &BindingsGenerator,
    func: &Func,
    param_types: &mut [RsTypeKind],
    return_type: &RsTypeKind,
) -> Option<ApiFuncShape> {
    let errors = Errors::new();
    let shape = api_func_shape(db, func, param_types, return_type, &errors);
    if !errors.is_empty() {
        errors.discard();
        return None;
    }
    shape
}

/// Implementation of `BindingsGenerator::get_binding`.
pub fn get_binding(
    db: &BindingsGenerator,
    expected_function_name: std::rc::Rc<UnqualifiedIdentifier>,
    expected_param_types: Rc<[RsTypeKind]>,
) -> Option<FunctionBinding> {
    // Lifetime names depend on the names of the C++ parameters (e.g. `&'__this T` in a member
    // function VS `&'lhs T` in a non-member function), so on `supported` targets, lifetimes are
    // ignored when finding the corresponding function. Lifetimes are not ignored when generating
    // the bindings of the found function (see `api_func_shape_if_some` below).
    let ignore_lifetimes = db
        .ir()
        .target_crubit_features(db.ir().current_target())
        .contains(crubit_feature::CrubitFeature::Supported);
    db.ir().get_functions_by_name(&expected_function_name).find_map(|function| {
        let generated_function = db.generate_function((*function).clone(), None).ok().flatten()?;
        let (mut function_param_types, return_type) =
            rs_type_kinds_for_func(db, function.clone()).ok()?;
        if function_param_types.len() != expected_param_types.len()
            || !function_param_types.iter().zip(expected_param_types.iter()).all(
                |(actual, expected)| {
                    if ignore_lifetimes {
                        actual.eq_ignoring_lifetimes(expected, false)
                    } else {
                        actual == expected
                    }
                },
            )
        {
            return None;
        }
        let ApiFuncShape { func_name, impl_kind } =
            api_func_shape_if_some(db, function, &mut function_param_types, &return_type)?;
        Some(FunctionBinding { func_name, impl_kind, status: generated_function.status.clone() })
    })
}

/// Implementation of `BindingsGenerator::is_record_clonable`.
pub fn is_record_clonable(db: &BindingsGenerator<'_>, record: FfiRc<Record>) -> bool {
    if !record.is_unpin() {
        return false;
    }
    should_derive_clone(&record)
        || db
            .ir()
            .get_functions_by_name(&UnqualifiedIdentifier::Constructor)
            .filter(|function| {
                // __this is always the first parameter of constructors
                function.params().len() == 2
            })
            .any(|function| {
                let Ok((mut function_param_types, return_type)) =
                    rs_type_kinds_for_func(db, function.clone())
                else {
                    return false;
                };
                if function.params().len() != 2
                    || !function_param_types[1].is_shared_ref_to(&record)
                {
                    return false;
                }
                api_func_shape_if_some(db, function, &mut function_param_types, &return_type)
                    .is_some_and(|shape| shape.func_name == *"clone")
            })
}

/// Mutates the provided parameters so that nontrivial by-value parameters are,
/// instead, materialized in the caller and passed by rvalue reference.
fn materialize_ctor_in_caller(func: &Func, params: &mut [RsTypeKind]) {
    let mut existing_lifetime_params: HashSet<Rc<str>> =
        params.iter().flat_map(|param| param.lifetimes().map(|lifetime| lifetime.0)).collect();
    let mut new_lifetime_param = |mut lifetime_name: String| {
        let suffix_start = lifetime_name.len();
        let mut next_suffix = 2;
        loop {
            if !existing_lifetime_params.contains(&*lifetime_name) {
                let lifetime_name = <Rc<str>>::from(lifetime_name);
                existing_lifetime_params.insert(lifetime_name.clone());
                return Lifetime(lifetime_name);
            }
            lifetime_name.truncate(suffix_start);
            write!(lifetime_name, "_{next_suffix}").unwrap();
            next_suffix += 1;
        }
    };
    for (func_param, param) in func.params().iter().zip(params.iter_mut()) {
        if param.is_unpin() {
            continue;
        }
        let value = std::mem::replace(param, RsTypeKind::Primitive(Primitive::Void)); // Temporarily
                                                                                      // swap in a garbage
                                                                                      // value.
        *param = RsTypeKind::RvalueReference {
            referent: Rc::new(value),
            mutability: Mutability::Mut,
            lifetime: new_lifetime_param(func_param.identifier().as_str().to_string()),
        };
    }
}

/// An adjustment applied to a parameter expression when passing it from a Rust
/// trait method to the C++ thunk.
#[derive(Clone, Copy)]
enum ParamValueAdjustment {
    None,
    /// Dereferences a `&T` parameter back to a `Copy` primitive value.
    Deref,
    /// Clones a `&T` record into a local variable during preparation, then moves it into a
    /// `MaybeUninit` temporary and passes its raw pointer, because `LayoutCompatible` thunks take
    /// ownership via `crubit::UnsafeTakeValue`.
    ///
    /// Cloning into locals before wrapping in `MaybeUninit` ensures that if a later argument's
    /// clone panics, earlier cloned arguments are still dropped rather than leaked, and keeps
    /// `Clone::clone` outside the `unsafe` block.
    CloneIntoMaybeUninitPtr,
}

impl ParamValueAdjustment {
    /// Takes a `TokenStream` representing the adjusted `arg` from the Rust trait arguments and
    /// returns two streams to use for adjusting that `arg` back to the type expected by C++.
    ///
    /// The first returned stream is the "prepare" step -- when necessary, this declares a new local
    /// variable to temporarily store the value before it is moved into the call. The second
    /// returned stream is the expression to use in the thunk call.
    ///
    /// The index is used to generate a unique local variable for each argument, if needed.
    fn apply(self, arg: TokenStream, index: usize) -> (TokenStream, TokenStream) {
        match self {
            Self::None => (quote! {}, arg),
            Self::Deref => (quote! {}, quote! { *#arg }),
            Self::CloneIntoMaybeUninitPtr => {
                let cloned_arg = format_ident!("__crubit_cloned_arg_{index}");
                (
                    quote! { let #cloned_arg = ::core::clone::Clone::clone(#arg); },
                    quote! { ::core::mem::MaybeUninit::new(#cloned_arg).as_mut_ptr() },
                )
            }
        }
    }
}

/// Applies adjustments to the `param_types` of a function to make it compatible
/// with the Rust trait signature.
///
/// If the Rust trait requires a function to take the params by const reference
/// and the thunk takes some of its params by value then we should add a const
/// reference around these Rust func params and clone the records when calling
/// the thunk. Because `LayoutCompatible` thunks take ownership of the value via
/// `crubit::UnsafeTakeValue`, each cloned record is wrapped in `MaybeUninit` so Rust does not
/// drop it a second time. For primitive types (which always implement Copy), we just dereference
/// the const reference when needed.
///
/// This function mutates `param_types` in-place and returns a
/// `param_types`-length list containing any necessary adjustments to the
/// parameter values.
fn adjust_param_types_for_trait_impl(
    db: &BindingsGenerator,
    impl_kind: &ImplKind,
    param_types: &mut [RsTypeKind],
    errors: &Errors,
) -> Vec<ParamValueAdjustment> {
    let ImplKind::Trait { trait_name, force_const_reference_params: true, .. } = impl_kind else {
        return vec![ParamValueAdjustment::None; param_types.len()];
    };
    param_types
        .iter_mut()
        .enumerate()
        .map(|(i, param_type)| match param_type.unalias() {
            RsTypeKind::Record { record: param_record, .. } => {
                if !is_record_clonable(db, param_record.clone()) {
                    errors.add(anyhow!(
                        "Argument {i} of Rust trait `{trait_name}` requires a const reference, but \
                        the C++ implementation takes non-cloneable record `{}` by value",
                        param_type.display(db),
                    ));
                    return ParamValueAdjustment::None;
                }
                *param_type = RsTypeKind::Reference {
                    referent: Rc::new(param_type.clone()),
                    mutability: Mutability::Const,
                    lifetime: Lifetime::new("_"),
                    // This is a parameter type, so we don't want to lower to CRef.
                    is_cref: false,
                };
                ParamValueAdjustment::CloneIntoMaybeUninitPtr
            }
            RsTypeKind::Primitive(_) => {
                *param_type = RsTypeKind::Reference {
                    referent: Rc::new(param_type.clone()),
                    mutability: Mutability::Const,
                    lifetime: Lifetime::new("_"),
                    // This is a parameter type, so we don't want to lower to CRef.
                    is_cref: false,
                };
                // All primitives are Copy, so we can just dereference them.
                ParamValueAdjustment::Deref
            }
            _ => ParamValueAdjustment::None,
        })
        .collect()
}

/// A function which can be implemented directly in Rust, instead of by calling a C++ thunk.
enum ThunklessImpl {
    /// A getter which reads the underlying field.
    Getter { offset: usize },
    /// A setter which writes the underlying field.
    Setter { field_type: RsTypeKind, offset: usize },
    /// A constructor which zero-fills the object.
    ZeroedConstructor,
}

/// Returns whether a getter returning `return_type` from a field of type `field_type` can be
/// emitted directly in Rust as a pointer read at the field offset without a C++ thunk.
fn can_use_thunkless_getter(field_type: &RsTypeKind, return_type: &RsTypeKind) -> bool {
    field_type.unalias() == return_type.unalias()
        && field_type.is_layout_compatible()
        && field_type.implements_copy()
        && field_type.is_unpin()
        && !field_type.is_owned_ptr()
}

/// Returns whether a setter assigning a value of type `param_type` to a field of type
/// `field_type` can be emitted directly in Rust as a pointer write at the field offset without a
/// C++ thunk.
///
/// The write is a bitwise copy, so it can only replace a C++ assignment which is itself a bitwise
/// copy: only primitives and plain C++ pointers qualify. (Assigning to a C++ reference member
/// assigns through the reference, whereas writing the field would rebind it; and the new value of
/// an owned pointer is passed as an owning wrapper type rather than as a raw pointer.) As for
/// getters, the two types must be the same up to type aliases: an `as` cast does not implement
/// C++'s conversions (e.g. C++ `char` is mapped to `u8`, which `as` zero-extends where C++
/// sign-extends).
fn can_use_thunkless_setter(field_type: &RsTypeKind, param_type: &RsTypeKind) -> bool {
    field_type.unalias() == param_type.unalias()
        && matches!(
            field_type.unalias(),
            RsTypeKind::Primitive(_)
                | RsTypeKind::Pointer {
                    kind: RustPtrKind::CcPtr(PointerTypeKind::Nullable | PointerTypeKind::NonNull),
                    ..
                }
        )
}

fn thunkless_impl(
    db: &BindingsGenerator,
    func: &Func,
    param_types: &[RsTypeKind],
    return_type: &RsTypeKind,
) -> Option<ThunklessImpl> {
    if !db
        .ir()
        .target_crubit_features(func.owning_target())
        .contains(crubit_feature::CrubitFeature::ThunklessAccessors)
    {
        return None;
    }
    match func.rust_body()? {
        RustBody::ReadField(getter) => {
            let field_type = db.rs_type_kind(getter.type_.clone()).ok()?;
            if !can_use_thunkless_getter(&field_type, return_type) {
                return None;
            }
            Some(ThunklessImpl::Getter { offset: getter.offset })
        }
        RustBody::WriteField(setter) => {
            let field_type = db.rs_type_kind(setter.type_.clone()).ok()?;
            if !can_use_thunkless_setter(&field_type, param_types.get(1)?) {
                return None;
            }
            Some(ThunklessImpl::Setter { field_type, offset: setter.offset })
        }
        RustBody::ZeroInit => Some(ThunklessImpl::ZeroedConstructor),
    }
}

/// Returns whether `func` returns `std::strong_ordering` or `std::weak_ordering`.
///
/// This only checks the name of the returned record. This is sufficient for `operator<=>`, because
/// the C++ importer only imports `operator<=>` if it returns a comparison category type from the
/// `std` namespace.
fn spaceship_implements_eq_and_ord(db: &BindingsGenerator<'_>, func: &Func) -> bool {
    let Ok(return_type) = db.rs_type_kind(func.return_type().clone()) else {
        return false;
    };
    let RsTypeKind::Record { record, .. } = return_type.unalias() else {
        return false;
    };
    matches!(record.cc_name().as_str(), "strong_ordering" | "weak_ordering")
}

/// Adjusts `thunk_result` (an expression that calls the C++ function, either through a thunk or
/// through `inline_cpp!`) to match the generated Rust function, if needed:
///
/// * Negates the result of `operator!=`, when it implements `PartialEq::eq`.
/// * Discards the result, if `drop_return` is set (e.g. for compound assignment operators).
/// * Decodes the result of `operator<=>` into an `Option<core::cmp::Ordering>`. See
///   `spaceship_thunk_return_type`.
fn adjust_thunk_result_if_needed(
    impl_kind: &ImplKind,
    return_type: &RsTypeKind,
    thunk_result: TokenStream,
) -> TokenStream {
    let ImplKind::Trait { trait_name, drop_return, .. } = impl_kind else {
        return thunk_result;
    };
    match trait_name {
        TraitName::PartialEq { negate_thunk_result: true, .. } => quote! { ! #thunk_result },
        TraitName::PartialOrd { op: PartialOrdOp::Spaceship, .. } => quote! {
            match #thunk_result {
                -1 => Some(core::cmp::Ordering::Less),
                0 => Some(core::cmp::Ordering::Equal),
                1 => Some(core::cmp::Ordering::Greater),
                _ => None,
            }
        },
        _ if *drop_return => {
            if return_type.is_unpin() {
                // The trailing `;` discards the result.
                quote! { #thunk_result; }
            } else {
                // A `!Unpin` result needs to be constructed before it can be discarded.
                quote! { let _ = ::ctor::emplace!(#thunk_result); }
            }
        }
        _ => thunk_result,
    }
}

#[allow(clippy::too_many_arguments)]
fn generate_func_body(
    db: &BindingsGenerator,
    impl_kind: &ImplKind,
    crate_root_path: &TokenStream,
    return_type: &RsTypeKind,
    param_types: &[RsTypeKind],
    param_value_adjustments: &[ParamValueAdjustment],
    thunkless_impl: Option<&ThunklessImpl>,
    thunk_ident: Ident,
    mut thunk_prepare: TokenStream,
    thunk_args: Vec<TokenStream>,
) -> Result<TokenStream> {
    // Note: for the time being, all !Unpin values are treated as if they were not
    // trivially relocatable. We could, in the special case of trivial !Unpin types,
    // not generate the thunk at all, but this would be a bit of extra work.
    //
    // TODO(jeanpierreda): separately handle non-Unpin and non-trivial types.
    let return_type_or_self = {
        let self_type = match impl_kind {
            // Only use `Self` inside trait impls, and then only if the `Self` type is the same
            // as the trait implementation record type.
            ImplKind::Trait { record, impl_for: ImplFor::T, .. } => {
                db.rs_type_kind((&**record).into()).ok()
            }
            _ => None,
        };
        return_type.to_token_stream_replacing_by_self(db, self_type.as_ref())
    };

    if let Some(thunkless_impl) = thunkless_impl {
        // The field is addressed by its offset rather than by name: the Rust struct may represent
        // it as an opaque blob of bytes, or it may belong to a base class.
        let byte_add = |offset: usize| {
            let offset_bytes = offset / 8;
            if offset_bytes == 0 {
                quote! {}
            } else {
                let offset_bytes = syn::Index::from(offset_bytes);
                quote! { .byte_add(#offset_bytes) }
            }
        };
        let body = match thunkless_impl {
            ThunklessImpl::Getter { offset } => {
                let self_arg = &thunk_args[0];
                let byte_add = byte_add(*offset);
                // `&raw const`, rather than `&*`, so as not to materialize a reference to the
                // whole record: `#self_arg` may be a raw pointer.
                quote! {
                    (&raw const *#self_arg) #byte_add .cast::<#return_type_or_self>().read()
                }
            }
            ThunklessImpl::Setter { field_type, offset } => {
                let self_arg = &thunk_args[0];
                let byte_add = byte_add(*offset);
                let val_arg = &thunk_args[1];
                let field_type_tokens = field_type.to_token_stream(db);
                let is_pinned_mut_ref = match param_types.first() {
                    Some(RsTypeKind::Reference {
                        mutability: Mutability::Mut, referent, ..
                    }) => !referent.is_unpin(),
                    _ => false,
                };
                let self_ref = if is_pinned_mut_ref {
                    quote! { ::core::pin::Pin::into_inner_unchecked(#self_arg) }
                } else {
                    quote! { #self_arg }
                };
                // `write`, rather than an assignment, which would first drop the old value.
                quote! {
                    (&raw mut *#self_ref) #byte_add .cast::<#field_type_tokens>().write(#val_arg)
                }
            }
            // The importer only marks a constructor as zeroed if it is a trivial default
            // constructor, and if zero-initializing the object produces all zero bytes. The C++
            // thunk value-initializes the object, which for such a constructor is the same as
            // zero-filling it.
            ThunklessImpl::ZeroedConstructor if return_type.is_unpin() => {
                quote! { ::core::mem::MaybeUninit::<#return_type_or_self>::zeroed().assume_init() }
            }
            ThunklessImpl::ZeroedConstructor => {
                quote! {
                    ::ctor::FnCtor::new(move |__crubit_dest: *mut #return_type_or_self| {
                        __crubit_dest.write_bytes(0, 1);
                    })
                }
            }
        };
        return Ok(quote! {
            #thunk_prepare
            unsafe { #body }
        });
    }

    match &impl_kind {
        ImplKind::Trait {
            trait_name:
                TraitName::Clone | TraitName::Default | TraitName::From(_) | TraitName::UnsafeFrom(_),
            impl_for: ImplFor::T,
            ..
        }
        | ImplKind::Struct { is_renamed_unpin_constructor: true, .. } => {
            // SAFETY: Constructors are guaranteed to run all subobject constructors, but primitive
            // fields are not necessarily initialized. By zeroing the memory first, we ensure that
            // all primitives are initialized to zero. All C++ primitives, when mapped to Rust
            // primitives, can accept a zero value (pointers, floats, bools, ints, etc.). One
            // notable exception is C++ references, but those cannot be default-initialized, so
            // we don't need to worry about them.
            Ok(quote! {
                #thunk_prepare
                let mut tmp = ::core::mem::MaybeUninit::<#return_type_or_self>::zeroed();
                unsafe {
                    #crate_root_path::detail::#thunk_ident( &raw mut tmp as *mut _ #( , #thunk_args )* );
                    tmp.assume_init()
                }
            })
        }
        _ => {
            let (arg_prepare, adjusted_thunk_args): (TokenStream, Vec<TokenStream>) = thunk_args
                .into_iter()
                .zip(param_value_adjustments)
                .enumerate()
                .map(|(index, (arg, adjustment))| adjustment.apply(arg, index))
                .unzip();
            thunk_prepare.extend(arg_prepare);
            let mut body = match return_type.passing_convention() {
                PassingConvention::AbiCompatible | PassingConvention::Void => {
                    quote! {
                        #crate_root_path::detail::#thunk_ident(
                            #( #adjusted_thunk_args ),*
                        )
                    }
                }
                PassingConvention::LayoutCompatible => {
                    quote! {
                        let mut __crubit_return = ::core::mem::MaybeUninit::<#return_type_or_self>::uninit();
                        #crate_root_path::detail::#thunk_ident(
                            &raw mut __crubit_return as *mut ::core::ffi::c_void
                            #( , #adjusted_thunk_args )*
                        );
                        __crubit_return.assume_init()
                    }
                }
                PassingConvention::ComposablyBridged => {
                    let crubit_abi_type = db.crubit_abi_type(return_type.clone())?;
                    let crubit_abi_type_tokens = CrubitAbiTypeToRustTokens(crubit_abi_type);
                    let crubit_abi_type_expr_tokens =
                        CrubitAbiTypeToRustExprTokens(crubit_abi_type);
                    quote! {
                        ::crubit_support::bridge::unstable_return!(@ #crubit_abi_type_expr_tokens, #crubit_abi_type_tokens, |__crubit_return_abi_buffer| {
                            #crate_root_path::detail::#thunk_ident(
                                __crubit_return_abi_buffer,
                                #(#adjusted_thunk_args ),*
                            );
                        })
                    }
                }
                PassingConvention::Ctor => {
                    // The thunk call is deferred into the closure, so the
                    // parameter preparation has to be deferred with it.
                    //
                    // `thunk_prepare` moves each by-value parameter into a
                    // `MaybeUninit`, whose drop is a no-op because C++ is
                    // expected to take the value. Running it eagerly would make
                    // the closure capture the `MaybeUninit` rather than the
                    // value itself, so dropping the returned `Ctor` without ever
                    // running it would leak the parameter instead of destroying
                    // it. Preparing inside the closure keeps the value owned
                    // (and therefore dropped) until the thunk actually runs.
                    let deferred_thunk_prepare = std::mem::take(&mut thunk_prepare);
                    quote! {
                        ::ctor::FnCtor::new(
                            move |__crubit_dest: *mut #return_type_or_self| {
                                #deferred_thunk_prepare
                                #crate_root_path::detail::#thunk_ident(
                                    __crubit_dest as *mut ::core::ffi::c_void
                                    #( , #adjusted_thunk_args )*
                                );
                            }
                        )
                    }
                }
                PassingConvention::OwnedPtr => {
                    quote! {
                        ::core::mem::transmute(
                            #crate_root_path::detail::#thunk_ident(
                                #( #adjusted_thunk_args ),*
                            )
                        )
                    }
                }
                PassingConvention::AbslOptionalRef => {
                    unreachable!("returning `absl::optional_ref` is not yet supported")
                }
            };
            body = adjust_thunk_result_if_needed(impl_kind, return_type, body);
            // Rust 2024 requires that bodies of unsafe functions are not exempt from having unsafe
            // blocks.
            body = quote! { unsafe { #body } };
            Ok(quote! {
                #thunk_prepare
                #body
            })
        }
    }
}

/// A structure describing how to represent any errors that occurred as an
/// unsatisfied trait bound. See `errors_as_unsatisfied_trait_bound` for more
/// details.
///
/// Note: a default value of this structure represents no errors.
#[derive(Default)]
struct ErrorsAsUnsatisfiedTraitBound {
    // like "where for<'error> &'error (): BindingGenerationFailure"
    unsatisfied_where_clause: TokenStream,
    // like `#[diagnostic::on_unimplemented(...)] trait BindingGenerationFailure {}`
    unimplemented_trait_def: TokenStream,
}

/// Represents `reportable_errors` as an unsatisfied trait bound which will
/// report the errors when a user attempts to compile a usage of the generated
/// function or trait that the `unsatisfied_where_clause` is attached to.
///
/// This generates code like:
///
/// ```
/// #[diagnostic::on_unimplemented(message = "binding generation for function failed\n...")]
/// pub trait BindingFailedFor{unique_id} {}
///
/// fn generated_api_func() where for<'error> &'error (): BindingFailedFor{unique_id} { unreachable!() }
/// ```
///
/// Note: the `for<'error> &'error` is only needed until the
/// `trivial_bounds` feature is stable, see: https://github.com/rust-lang/rust/issues/48214#issuecomment-2557829956
fn errors_as_unsatisfied_trait_bound(
    reportable_errors: &Result<(), ErrorList>,
    unique_id: &str,
) -> ErrorsAsUnsatisfiedTraitBound {
    let Err(reportable_errors) = reportable_errors else {
        return ErrorsAsUnsatisfiedTraitBound::default();
    };
    let lt = Lifetime::new("error");
    let trait_name = format_ident!("BindingFailedFor{}", unique_id);
    let unsatisfied_where_clause = quote! { where for<#lt> & #lt (): #trait_name, };
    let message = format!("binding generation for function failed\n{reportable_errors}");
    let unimplemented_trait_def = quote! {
        #[diagnostic::on_unimplemented(message = #message)]
        pub trait #trait_name {}
    };
    ErrorsAsUnsatisfiedTraitBound { unsatisfied_where_clause, unimplemented_trait_def }
}

/// Returns whether or not the given function should treat reference parameters with unannotated
/// lifetimes as having default/elision-provided lifetimes.
///
/// This is enabled for:
/// - Default constructors
/// - Copy constructors
/// - Move constructors
/// - Conversion operators
/// - Operators with default / basic lifetime behavior.
fn func_should_infer_lifetimes_of_references(func: &Func) -> bool {
    use ir::UnqualifiedIdentifier::*;
    match func.rs_name() {
        Destructor | Identifier(_) => false,
        Constructor | ConversionOperator => true,
        Operator(op_name) => {
            match op_name.name() {
                "==" | "!=" | "<=>" | "<" | ">" | "<=" | ">=" | "=" | "[]" => true,
                // TODO(b/333759161): Temporarily disable inference for `<<` and `>>`, as they
                // creates conflicting libc++ impls for `long` and `long long`.
                "<<" | ">>" => false,
                name => {
                    // Today, all entries in `OPERATOR_METADATA` are "simple" operators (i.e.
                    // they don't have any special lifetime behavior).
                    //
                    // Consider making this check more comprehensive if we ever need to support
                    // non-trivial lifetime behavior for some operator.
                    OPERATOR_METADATA
                        .by_cc_name_and_params
                        .keys()
                        .any(|(meta_name, _num_params)| *meta_name == name)
                }
            }
        }
    }
}

fn has_mutable_receiver(func: &Func) -> bool {
    // Constructors, destructors, assignment operators, compound assignment operators, and
    // non-const indexing operators are excluded from const-forcing on their first parameter.
    // Assignment and indexing operators must receive `self` by mutable reference (or pinned
    // mutable reference) to match the signature of the corresponding Rust traits (`Assign`,
    // `UnpinAssign`, `AddAssign`, `CcIndexMut`, etc.).
    func.cc_name().is_constructor()
        || func.cc_name().is_destructor()
        || func.cc_name().as_operator().is_some_and(|op| {
            op.name() == "="
                || (op.name() == "[]"
                    && func.instance_method_metadata().is_some_and(|m| !m.is_const()))
                || OPERATOR_METADATA
                    .by_cc_name_and_params
                    .get(&(op.name(), func.params().len()))
                    .is_some_and(|m| m.is_compound_assignment)
        })
}

fn rs_type_kinds_for_func(
    db: &BindingsGenerator,
    func: ir::FfiRc<ir::Func>,
) -> Result<(Vec<RsTypeKind>, RsTypeKind)> {

    let errors = Errors::new();
    let infer_lifetimes = func_should_infer_lifetimes_of_references(&func);
    let assume_lifetimes = db
        .ir()
        .target_crubit_features(func.as_ref().owning_target())
        .contains(crubit_feature::CrubitFeature::AssumeLifetimes);
    // We can only reliably generate conversion operators when `AssumeLifetimes` or
    // `AssumeThisLifetimes` is enabled, which allows the implicit `this` pointer to be mapped as a
    // reference rather than a raw pointer. We run the lifetime transform here to populate the
    // lifetimes of `this`.
    let run_lifetime_transform =
        assume_lifetimes || matches!(func.cc_name(), ir::UnqualifiedIdentifier::ConversionOperator);
    // Only indexing operators (`std::ops::Index`/`IndexMut`, which require native `&`/`&mut`
    // returns and separately enforce constness matching) and assignment/compound-assignment
    // operators (whose return values are discarded by `drop_return`) keep native reference return
    // types under `assume_lifetimes`. All other operators return `CRef`/`CMut` like regular
    // functions.
    let allow_native_reference_return = func.cc_name().as_operator().is_some_and(|op| {
        op.name() == "[]"
            || op.name() == "="
            || OPERATOR_METADATA
                .by_cc_name_and_params
                .get(&(op.name(), func.params().len()))
                .is_some_and(|m| m.is_compound_assignment)
    });

    let func =
        if run_lifetime_transform { db.lifetime_defaults_transform_func(func)? } else { func };
    let param_types: Vec<RsTypeKind> = func
        .params()
        .iter()
        .enumerate()
        .filter_map(|(i, param)| {
            let mut param_type = param.type_().clone();
            let mut infer_param_lifetimes = infer_lifetimes;
            let is_this = i == 0 && func.is_instance_method();
            if !(i == 0 && has_mutable_receiver(&func))
                && let CcTypeVariant::Pointer(ptr) = param_type.variant_mut()
                && (is_this || ptr.kind() == PointerTypeKind::LValueRef)
                && is_thread_safe_record(db, ptr.pointee_type())
            {
                // Types annotated with CRUBIT_THREAD_SAFE are treated as thread-safe,
                // meaning non-const references to them can be shared concurrently. This
                // requires mapping `this` receivers and lvalue reference parameters to
                // shared references (&T) rather than mutable references (&mut T or
                // Pin<&mut T>), which is achieved by forcing the pointee type to be const.
                let mut new_pointee = ptr.pointee_type().clone();
                new_pointee.set_is_const(true);
                *ptr = PointerType::new(
                    PointerTypeKind::LValueRef,
                    ptr.lifetime(),
                    FfiRc::new(new_pointee),
                );
                infer_param_lifetimes = true;
            }
            if is_this {
                // `param_type` is a `this` pointer, but its semantics are really that of
                // references. That is, `this` in these operators is non-null.
                let CcTypeVariant::Pointer(ptr) = param_type.variant_mut() else {
                    panic!(
                        "Expected first parameter of member function:\n`{func:?}`\n\
                        to be a `this` pointer, got:\n{param_type:?}",
                    )
                };
                let lifetime = ptr.lifetime();
                if db.ir()
                    .target_crubit_features(func.as_ref().owning_target())
                    .contains(crubit_feature::CrubitFeature::AssumeThisLifetimes) {
                    infer_param_lifetimes = true;
                }
                if infer_param_lifetimes || lifetime.is_some() {
                    match ptr.kind() {
                        PointerTypeKind::LValueRef | PointerTypeKind::RValueRef => {}
                        // Fixup pointer-like `this` values to instead be reference-like.
                        PointerTypeKind::Nullable | PointerTypeKind::NonNull => {
                            ptr.set_kind(PointerTypeKind::LValueRef);
                        }
                        PointerTypeKind::Owned => unreachable!("owned pointers require an annotation on the pointer, but there's nowhere to put an annotation for the `this` pointer")
                    }
                }
            }
            errors.consume_error(
                db.rs_type_kind_with_lifetime_elision(
                    param_type,
                    LifetimeOptions {
                        infer_lifetimes: infer_param_lifetimes,
                        is_return_type: false,
                        is_param: true,
                        is_callable_param: false,

                        // Only interesting for the return type.
                        have_reference_param: false,
                        assume_lifetimes: run_lifetime_transform,
                        allow_native_reference_return: false,

                        // A by-value parameter can hold a bridged type; whether it does is
                        // up to the target's features.
                        requires_layout_compatible: false,
                        is_optional_ref_element: false,
                    },
                )
                .and_then(|ty| {
                    // Keep in sync with `func_has_bindings` in `has_bindings.rs`: function codegen
                    // evaluates `rs_type_kind_with_lifetime_elision` directly before calling
                    // `func_has_bindings`, so reject C-style arrays here before thunk generation.
                    if let Some(c_array) = ty.contains_c_array() {
                        bail!(
                            "C-style array types are not supported in function signatures yet: \
                            {} (b/575922365)",
                            c_array.display_cc_type_name_for_rs_type(),
                        );
                    }
                    Ok(ty)
                })
                .map_err(|err| {
                    // Use a shared aggregation fmt key for all "parameter not supported" errors.
                    let fail = |parameter| {
                        error_report::because(
                            anyhow!("{parameter} is not supported: {err}"),
                            err.clone(),
                        )
                    };
                    if i == 0 && func.is_instance_method() {
                        fail(format_args!("`this` parameter"))
                    } else {
                        fail(format_args!("Parameter #{}", if func.is_instance_method() { i - 1 } else { i }))
                    }
                }),
            )
        })
        .collect();

    let return_type = if is_spaceship_operator(&func) {
        // The C++ comparison category type is not exposed to Rust. See
        // `spaceship_thunk_return_type`.
        Some(spaceship_thunk_return_type())
    } else {
        let mut return_cc_type = func.return_type().clone();
        let is_mutable_return_operator =
            func.cc_name().as_operator().is_some_and(|op| op.name() == "=" || op.name() == "[]");
        if !is_mutable_return_operator
            && let CcTypeVariant::Pointer(ptr) = return_cc_type.variant_mut()
            && ptr.kind() == PointerTypeKind::LValueRef
            && is_thread_safe_record(db, ptr.pointee_type())
        {
            let mut new_pointee = ptr.pointee_type().clone();
            new_pointee.set_is_const(true);
            *ptr = PointerType::new(
                PointerTypeKind::LValueRef,
                ptr.lifetime(),
                FfiRc::new(new_pointee),
            );
        }

        errors.consume_error(
            db.rs_type_kind_with_lifetime_elision(
                return_cc_type,
                LifetimeOptions {
                    infer_lifetimes,
                    is_return_type: true,
                    is_param: false,
                    is_callable_param: false,

                    have_reference_param: param_types.iter().any(|pt| match pt.unalias() {
                        RsTypeKind::Reference { .. } | RsTypeKind::RvalueReference { .. } => true,
                        _ => {
                            pt.as_absl_optional_ref().is_some_and(|(inner, _)| !inner.is_pointer())
                        }
                    }),
                    assume_lifetimes: run_lifetime_transform,
                    allow_native_reference_return,

                    // A by-value return type can hold a bridged type; whether it does is up to
                    // the target's features.
                    requires_layout_compatible: false,
                    is_optional_ref_element: false,
                },
            )
            .and_then(|ty| {
                if let Some(c_array) = ty.contains_c_array() {
                    bail!(
                        "C-style array types are not supported in function signatures yet: \
                        {} (b/575922365)",
                        c_array.display_cc_type_name_for_rs_type(),
                    );
                }
                if let Some(callable_name) =
                    cc_type_contains_borrowed_callable(db, func.return_type())
                {
                    let return_type_name = ty.display_cc_type_name_for_rs_type().to_string();
                    return Err(borrowed_callable_return_type_error(
                        &return_type_name,
                        &callable_name,
                    ));
                }
                if ty.contains_borrowed_callable().is_some() {
                    bail!(
                        "borrowed callable type `{}` cannot be used as a return type",
                        ty.display_cc_type_name_for_rs_type(),
                    );
                }
                if ty.contains_absl_optional_ref() {
                    bail!("{ABSL_OPTIONAL_REF_RETURN_UNSUPPORTED_ERROR}");
                }
                Ok(ty)
            })
            .map_err(|err| {
                error_report::because(anyhow!("Return type is not supported: {err}"), err)
            }),
        )
    };

    if *func.cc_name() == ir::UnqualifiedIdentifier::Constructor
        && let Some(enclosing_id) = func.enclosing_item_id()
        && let Item::Record(record) = db.find_untyped_decl(enclosing_id)
        && param_types.iter().skip(1).any(|pt| pt.contains_borrowed_callable().is_some())
        && let Some(callable_name) = record_contains_borrowed_callable(db, record)
    {
        let err = borrowed_callable_return_type_error(record.cc_name().as_str(), &callable_name);
        errors.add(error_report::because(anyhow!("Return type is not supported: {err}"), err));
    }

    errors.consolidate()?;
    Ok((param_types, return_type.unwrap()))
}

/// Returns the reserved names (`$solo`, ...) written on `func`, which the lifetime transform
/// ignores as if absent. Empty unless `assume_lifetimes` is on.
fn reserved_lifetime_names(db: &BindingsGenerator, func: &Func) -> Vec<Rc<str>> {
    let assume_lifetimes = db
        .ir()
        .target_crubit_features(func.owning_target())
        .contains(crubit_feature::CrubitFeature::AssumeLifetimes);
    if !assume_lifetimes {
        return vec![];
    }
    lifetime_defaults_transform::strip_reserved_from_func(func).reserved_names
}

/// Generate the safety documentation for an unsafe function.
///
/// Returns `None` if the function is not unsafe.
fn generate_func_safety_doc(
    db: &BindingsGenerator,
    func: &Func,
    impl_kind: &ImplKind,
    mut param_idents: &[Ident],
    param_types: &[RsTypeKind],
    return_type: &RsTypeKind,
) -> Option<String> {
    // The first param may have been removed from `param_types` due to
    // being a `this` pointer. Update `param_idents` to match.
    if param_idents.len() == param_types.len() + 1 {
        param_idents = &param_idents[1..];
    }
    assert_eq!(param_idents.len(), param_types.len());

    let mut param_unsafe_reasons = String::new();
    for (ident, (param, param_type)) in
        param_idents.iter().zip(params_with_types(func, param_types))
    {
        let has_unknown = param_has_unknown_lifetime(db, func, param, param_type);
        // An explicit `$unknown` explains the `'static` projection better than the generic
        // lifetime-arity reason that `rs_type_kind_safety` gives for it, so it replaces that
        // reason. Any other reason (e.g. a raw pointer next to it in a `std::pair`) is kept.
        if has_unknown {
            writeln!(
                &mut param_unsafe_reasons,
                "* `{ident}`: the C++ function does not say how long it keeps this value or what it may store into it (its lifetime is unknown), so it is bound as `'static`"
            )
            .unwrap();
        }
        if let Some(reason) = db.rs_type_kind_safety(param_type.clone())
            && !(has_unknown && is_lifetime_arity_reason(&reason.to_string()))
        {
            writeln!(&mut param_unsafe_reasons, "* `{ident}`: {reason}").unwrap();
        }
    }

    if impl_kind.is_unsafe()
        // Skip safety doc for trait impls other than `UnsafeCtorNew` and `UnsafeFrom`,
        // since the trait itself (e.g., `PinnedDrop`) documents its safety requirements.
        && !matches!(impl_kind, ImplKind::Trait { trait_name: TraitName::Other { .. }, .. })
    {
        let mut doc = String::new();
        if let SafetyAnnotation::Unsafe = func.safety_annotation() {
            // TODO(nicholasbishop): allow C++ annotations to provide a specific reason.
            doc += "The C++ function is explicitly annotated as unsafe. Ensure that its safety requirements are upheld.\n\n";
        }
        if !param_unsafe_reasons.is_empty() {
            write!(doc, "The caller must ensure that the following unsafe arguments are not misused by the function:\n{param_unsafe_reasons}").unwrap();
        }
        if let Some(reason) = db.unknown_lifetime_safety(return_type.clone()) {
            if !doc.is_empty() {
                doc += "\n";
            }
            if contains_unknown_existing_rust_type(return_type) {
                doc += "The return value borrows data whose lifetime Crubit does not know. The caller must ensure that the borrowed data outlives the return value: unwrap it (`::crubit_support::Unsafe::into_inner`) or drop it while that data is still alive.\n";
            } else {
                writeln!(
                    doc,
                    "The return value borrows data whose lifetime Crubit does not know: {reason}."
                )
                .unwrap();
            }
        }
        if result_has_explicit_unknown_lifetime(db, func, return_type) {
            if !doc.is_empty() {
                doc += "\n";
            }
            doc += "The C++ function does not say what the return value borrows from (its lifetime is unknown), so it is bound as `'static`. The caller must ensure that the data it borrows outlives it.\n";
        }
        if result_has_callable_result_lifetime(db, func, return_type) {
            if !doc.is_empty() {
                doc += "\n";
            }
            doc += "The returned callable's results have a lifetime that cannot be written in C++ (lifetimes cannot appear inside a callable signature), so they are bound as `'static`. They may borrow from the callable itself or from other data; the caller must ensure that each result does not outlive what it borrows from.\n";
        }
        // Verify that we didn't generate an empty safety doc.
        assert!(!doc.is_empty());
        Some(doc)
    } else {
        None
    }
}

/// Returns whether `rs_type_kind` directly or transitively contains an `ExistingRustType` with
/// unknown lifetimes (lowered to `::crubit_support::Unsafe<T<'static>>` or `T<'_>`).
fn contains_unknown_existing_rust_type(rs_type_kind: &RsTypeKind) -> bool {
    match rs_type_kind {
        RsTypeKind::ExistingRustType { lifetime_kind, type_args, .. } => {
            *lifetime_kind != database::rs_snippet::ExistingRustTypeLifetimes::Known
                || type_args.iter().any(contains_unknown_existing_rust_type)
        }
        RsTypeKind::TypeAlias { underlying_type: t, .. }
        | RsTypeKind::Reference { referent: t, .. }
        | RsTypeKind::RvalueReference { referent: t, .. }
        | RsTypeKind::Pointer { pointee: t, .. }
        | RsTypeKind::CArray { element_type: t, .. } => contains_unknown_existing_rust_type(t),
        RsTypeKind::Box { pointee, .. } => {
            pointee.as_deref().is_some_and(contains_unknown_existing_rust_type)
        }
        RsTypeKind::BridgeType { bridge_type, .. } => match bridge_type {
            BridgeRsTypeKind::Bridge { generic_types, .. } => {
                generic_types.iter().any(contains_unknown_existing_rust_type)
            }
            BridgeRsTypeKind::StdOptional(t)
            | BridgeRsTypeKind::C9Co { result_type: t, .. }
            | BridgeRsTypeKind::AbslOptionalRef { inner: t, .. } => {
                contains_unknown_existing_rust_type(t)
            }
            BridgeRsTypeKind::StdPair(t1, t2) => {
                contains_unknown_existing_rust_type(t1) || contains_unknown_existing_rust_type(t2)
            }
            BridgeRsTypeKind::Callable(c) => c
                .param_types
                .iter()
                .chain(std::iter::once(c.return_type.as_ref()))
                .any(contains_unknown_existing_rust_type),
            BridgeRsTypeKind::StdString { .. } | BridgeRsTypeKind::ProtoMessageBridge { .. } => {
                false
            }
        },
        RsTypeKind::FuncPtr { return_type, param_types, .. } => param_types
            .iter()
            .chain(std::iter::once(return_type.as_ref()))
            .any(contains_unknown_existing_rust_type),
        _ => false,
    }
}

/// Implementation of `BindingsGenerator::generate_function`.
#[cfg_attr(enable_heap_profiling, inline(never))]
pub fn generate_function(
    db: &BindingsGenerator,
    func: FfiRc<Func>,
    derived_record: Option<FfiRc<Record>>,
) -> Result<Option<GeneratedFunction>> {
    let enabled_features = db.ir().target_crubit_features(func.as_ref().owning_target());
    if matches!(func.cc_name(), ir::UnqualifiedIdentifier::ConversionOperator)
        && !enabled_features.contains(crubit_feature::CrubitFeature::AssumeLifetimes)
        && !enabled_features.contains(crubit_feature::CrubitFeature::AssumeThisLifetimes)
    {
        bail!(
            "Conversion operators are only supported when AssumeLifetimes or AssumeThisLifetimes is enabled"
        );
    }

    let _scope = db.error_scope(func.id());
    db.errors().add_category(error_report::Category::Function);
    let ir = db.ir();
    let crate_root_path = ir.crate_root_path_tokens();

    let (mut param_types, mut return_type) = rs_type_kinds_for_func(db, func.clone())?;

    let errors = Errors::new();
    let Some(ApiFuncShape { func_name, impl_kind }) =
        api_func_shape(db, &func, &mut param_types, &return_type, &errors)
    else {
        errors.consolidate()?;
        return Ok(None);
    };
    if impl_kind.is_unsafe() {
        db.errors().add_category(error_report::Category::Unsafe);
    }
    let namespace_qualifier = db.namespace_qualifier(&*func).format_for_rs();

    if let Err(err) = return_type.check_by_value() {
        // If the return type is not valid, we can't generate even a fake thunk, so we must return
        // immediately.
        errors.add(err);
        errors.consolidate()?;
    }
    let param_idents =
        func.params().iter().map(|p| make_rs_ident(p.identifier().as_str())).collect_vec();

    // Skip thunk generation if the function is a method on a public base class (as the base class
    // thunk will already have been generated), if we generate a direct Rust implementation
    // (`ThunklessImpl`), or if we embed the function body via `inline_cpp!`.
    //
    // Note that this must be computed before `param_types` and `return_type` are adjusted below
    // to match the shape of the generated API: the same value is passed to `generate_func_body`,
    // so that the body cannot end up calling a thunk which was never generated.
    let thunkless_impl = thunkless_impl(db, &func, &param_types, &return_type);
    // Constructors and destructors cannot be emitted as `inline_cpp!` expressions, so they always
    // use C++ thunks.
    let inline_cpp_tokens = if thunkless_impl.is_some()
        || func.cc_name().is_constructor()
        || func.cc_name().is_destructor()
    {
        None
    } else {
        func.source_text_as_token_stream()
    };
    let skip_thunk_generation: bool = thunkless_impl.is_some() || inline_cpp_tokens.is_some() || {
        || {
            let Some(derived) = &derived_record else { return false };
            let Some(enclosing_id) = func.enclosing_item_id() else { return false };
            if enclosing_id == derived.id() {
                return false;
            };
            let Some(base_item) = db.ir().get_decl(enclosing_id) else { return false };
            let Item::Record(_) = base_item else { return false };
            db.has_bindings(base_item.clone()).is_ok()
        }
    }(
    );

    let thunk: Option<Thunk> = if skip_thunk_generation {
        None
    } else {
        errors.consume_error(generate_function_thunk(
            db,
            func.clone(),
            &param_idents,
            &param_types,
            &return_type,
        ))
    };

    let param_value_adjustments =
        adjust_param_types_for_trait_impl(db, &impl_kind, &mut param_types, &errors);

    // TODO(b/454627672): Possibly amend the logic around lifetime binding here for
    // assume_lifetimes.

    let BindingsSignature {
        lifetimes,
        lifetimes_including_impl: _lifetimes_including_impl,
        params: api_params,
        return_type_fragment: mut quoted_return_type,
        thunk_prepare,
        thunk_args,
        mut features,
    } = errors.consolidate_on_err(function_signature(
        db,
        func.clone(),
        &impl_kind,
        &param_idents,
        &mut param_types,
        &mut return_type,
        derived_record.clone(),
        &errors,
    ))?;

    if let ImplKind::Trait { drop_return: true, ref record, .. } = impl_kind {
        let assume_lifetimes = db
            .ir()
            .target_crubit_features(func.as_ref().owning_target())
            .contains(crubit_feature::CrubitFeature::AssumeLifetimes);
        let mut self_type = db.rs_type_kind((&**record).into())?;
        if assume_lifetimes {
            let record = db.lifetime_defaults_transform_record(record.clone())?;
            if let RsTypeKind::Record { ref mut lifetimes, .. } = self_type {
                *lifetimes = record.lifetime_inputs().iter().map(|id| Lifetime::new(id)).collect();
            }
        }
        quoted_return_type = quote! {};
    }

    if !errors.is_empty() {
        if matches!(
            impl_kind,
            ImplKind::Trait { trait_name: TraitName::CtorNew(_) | TraitName::UnsafeCtorNew(_), .. }
        ) {
            // Generated CtorNew and UnsafeCtorNew functions return an `impl Trait` type which can't
            // use the `errors_as_unsatisfied_trait_bound` reporting system because
            // the `'error` lifetime causes an error when combined with `impl Trait due to
            // https://github.com/rust-lang/rust/issues/134804
            errors.consolidate()?;
        }
        if matches!(impl_kind, ImplKind::Trait { trait_name: TraitName::PartialOrd { .. }, .. }) {
            // If the reason PartialOrd doesn't get bindings is that there's no `operator==`, then
            // we can't use the `errors_as_unsatisfied_trait_bound` reporting system, as it will
            // fail to satisfy the preconditions for implementing PartialOrd.
            // TODO(jeanpierreda): implement the trait for all other cases.
            errors.consolidate()?;
        }
    }

    let reportable_status: Result<(), ErrorList> = errors.consolidate();
    let failed = reportable_status.is_err();

    let (derived_class_prefix, sep) = if let Some(ref derived_record) = derived_record {
        (derived_record.mangled_cc_name(), "_")
    } else {
        ("", "")
    };
    let ErrorsAsUnsatisfiedTraitBound { unsatisfied_where_clause, unimplemented_trait_def } =
        errors_as_unsatisfied_trait_bound(
            &reportable_status,
            &format!(
                "{sep}{derived_class_prefix}{sep}{}",
                ident_fragment_from_mangled_name(func.mangled_name())
            ),
        );

    let create_func_body = || -> Result<TokenStream> {
        if reportable_status.is_ok() {
            if let Some(body_tokens) = &inline_cpp_tokens {
                return Ok(adjust_thunk_result_if_needed(
                    &impl_kind,
                    &return_type,
                    generate_inline_cpp_call(
                        db,
                        &func,
                        &param_types,
                        &thunk_args,
                        body_tokens.clone(),
                    )?,
                ));
            }
            generate_func_body(
                db,
                &impl_kind,
                &crate_root_path,
                &return_type,
                &param_types,
                &param_value_adjustments,
                thunkless_impl.as_ref(),
                thunk_ident(db, &func),
                thunk_prepare.clone(),
                thunk_args.clone(),
            )
        } else {
            let mut result = quote! {
                #![allow(unused_variables)]
                unreachable!(
                    "This impl can never be instantiated. \
                    If this message appears at runtime, please report a crubit.rs-bug."
                )
            };
            if !return_type.is_unpin() {
                result.extend(quote! {
                    ; #[allow(unreachable_code)]
                    ::ctor::UnreachableCtor::new()
                });
            }
            Ok(result)
        }
    };

    // Check to see if we can get precise location information. If it's not available, emit a stub
    // capture tag so we don't ascribe definitions to the wrong location.
    let capture_tags = if db.kythe_annotations()
        && let Some((file_name, start, end)) = kythe_name_location(func.as_ref().decl_loc())
    {
        let (start, end) = (start.to_string(), end.to_string());
        quote! { __CAPTURE_TAG__ #file_name #start #end }
    } else if db.kythe_annotations() {
        quote! { __CAPTURE_TAG__ "" "0" "0" }
    } else {
        quote! {}
    };

    let doc_comment = generate_doc_comment(
        func.doc_comment(),
        generate_func_safety_doc(db, &func, &impl_kind, &param_idents, &param_types, &return_type)
            .as_deref(),
        func.as_ref().decl_loc(),
        db.is_golden_test(),
        db.kythe_annotations(),
    );
    // A reserved name (`$solo`, ...) is ignored as if absent; warn, and record it.
    let reserved_names = reserved_lifetime_names(db, &func);
    if !reserved_names.is_empty() {
        db.errors().add_category(error_report::Category::ReservedLifetimeName);
    }
    let warnings: Vec<String> = reserved_names
        .iter()
        .map(|name| lifetime_defaults_transform::reserved_lifetime_name_warning(name))
        .collect();
    let doc_comment = if warnings.is_empty() {
        quote! { #doc_comment }
    } else {
        quote! {
            #( __COMMENT__ #warnings )*
            #doc_comment
        }
    };

    let deprecated_attr = func.deprecated().map(|s| DeprecatedAttr(Rc::from(s)));
    let must_use_attr = func.nodiscard().map(|s| MustUseAttr(Rc::from(s)));

    let visibility = if func.is_pub_crate() { Visibility::PubCrate } else { Visibility::Public };
    let unsafety = if impl_kind.is_unsafe() {
        quote! { unsafe }
    } else {
        quote! {}
    };

    let bracketed_func_name = if db.kythe_annotations() {
        quote! { __CAPTURE_BEGIN__ #func_name __CAPTURE_END__ }
    } else {
        quote! { #func_name }
    };

    let arrow = if !quoted_return_type.is_empty() {
        quote! {->}
    } else {
        quote! {}
    };

    let api_func: TokenStream;
    let function_id: FunctionId;
    let mut member_functions_map = HashMap::new();
    let mut free_functions_map = HashMap::new();
    match impl_kind {
        ImplKind::None { .. } => {
            let func_body = create_func_body()?;
            let fn_generic_params = format_generic_params(&lifetimes, &[]);
            api_func = quote! {
                #unimplemented_trait_def
                #capture_tags
                #doc_comment
                #deprecated_attr
                #must_use_attr
                #[inline(always)]
                #visibility
                #unsafety
                fn #bracketed_func_name #fn_generic_params(
                    #( #api_params ),*
                ) #arrow #quoted_return_type #unsatisfied_where_clause {
                    #func_body
                }
            };
            function_id = FunctionId {
                self_type: None,
                function_path: syn::parse2(quote! { #namespace_qualifier #func_name }).unwrap(),
            };
        }
        ImplKind::Struct {
            ref record,
            format_first_param_as_self,
            is_renamed_unpin_constructor,
            is_unsafe,
        } => {
            let target_record = derived_record.as_ref().unwrap_or(record);
            if should_suppress_all_inherent_methods_of_record(
                &db.rs_type_kind((&**target_record).into())?,
            ) {
                return Ok(None);
            }

            let record_name = make_rs_ident(target_record.rs_name().as_str());
            let fn_generic_params = format_generic_params(&lifetimes, &[]);

            if target_record.is_rs_name_mangled() {
                // Unnameable template instantiations (`__CcTemplateInst...`) cannot have their
                // methods customized by handwritten Rust `srcs`, so skip emitting duplicate
                // free-function wrappers in `cc_template_inst_...` submodules and inline the body
                // directly into the inherent method.
                let func_body = create_func_body()?;
                member_functions_map.insert(
                    derived_record.as_deref().unwrap_or(record.as_ref()).id(),
                    vec![quote! {
                        #capture_tags
                        #doc_comment
                        #deprecated_attr
                        #must_use_attr
                        #[inline(always)]
                        #visibility
                        #unsafety
                        fn #bracketed_func_name #fn_generic_params(
                            #( #api_params ),*
                        ) #arrow #quoted_return_type #unsatisfied_where_clause {
                            #func_body
                        }
                    }],
                );
            } else {
                // Generate the free function.
                let free_param_idents = {
                    // Replace `self` with `__this`.
                    let mut idents = param_idents.clone();
                    if format_first_param_as_self {
                        idents[0] = make_rs_ident("__this");
                    }
                    if is_renamed_unpin_constructor {
                        idents[1..].to_vec()
                    } else {
                        idents
                    }
                };
                let mut free_param_types = param_types.clone();
                let mut free_return_type = return_type.clone();
                // When generating the free function, shift `ImplKind::Struct` to `ImplKind::None`.
                let free_impl_kind = ImplKind::None { is_unsafe };

                // Ignore `errors` because `function_signature` for the member method already
                // checked parameters.
                let free_errors = Errors::new();
                let BindingsSignature {
                    lifetimes: free_lifetimes,
                    lifetimes_including_impl: _,
                    params: free_api_params,
                    return_type_fragment: free_return_type_fragment,
                    thunk_prepare: free_thunk_prepare,
                    thunk_args: free_thunk_args,
                    features: free_features,
                } = free_errors.consolidate_on_err(function_signature(
                    db,
                    func.clone(),
                    &free_impl_kind,
                    &free_param_idents,
                    &mut free_param_types,
                    &mut free_return_type,
                    None,
                    &free_errors,
                ))?;
                free_errors.discard();

                // Update main features mapping
                features |= free_features;

                let free_func_body = if reportable_status.is_ok() {
                    if let Some(body_tokens) = &inline_cpp_tokens {
                        generate_inline_cpp_call(
                            db,
                            &func,
                            &free_param_types,
                            &free_thunk_args,
                            body_tokens.clone(),
                        )?
                    } else {
                        generate_func_body(
                            db,
                            &impl_kind,
                            &crate_root_path,
                            &free_return_type,
                            &free_param_types,
                            &param_value_adjustments,
                            thunkless_impl.as_ref(),
                            thunk_ident(db, &func),
                            free_thunk_prepare,
                            free_thunk_args,
                        )?
                    }
                } else {
                    // Use the `unreachable` body
                    create_func_body()?
                };

                let free_fn_generic_params = format_generic_params(&free_lifetimes, &[]);

                // Add the free method to the mapping, which we will extract and put into
                // snippets inside db later.
                free_functions_map.insert(
                    derived_record.as_deref().unwrap_or(record.as_ref()).id(),
                    vec![quote! {
                        #capture_tags
                        #doc_comment
                        #deprecated_attr
                        #must_use_attr
                        // C++ already has the original method, so `cc_bindings_from_rs` must not
                        // generate C++ bindings for this Rust-only free function (e.g. when it is
                        // reached through a `pub use` re-export).
                        #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
                        #[inline(always)]
                        #visibility
                        #unsafety
                        fn #bracketed_func_name #free_fn_generic_params(
                            #( #free_api_params ),*
                        ) #arrow #free_return_type_fragment {
                            #free_func_body
                        }
                    }],
                );

                // For constructors which have been renamed to methods, skip the `__this` parameter,
                // as it isn't accepted as an argument to the underlying function.
                let param_idents = if is_renamed_unpin_constructor {
                    param_idents[1..].to_vec()
                } else {
                    param_idents.clone()
                };

                // Delegate from the method to the free function.
                // When translating args, `__this` acts as the first arg.
                let method_delegation_args = param_idents
                    .iter()
                    .enumerate()
                    .map(|(i, ident)| -> Result<TokenStream> {
                        if i == 0 && impl_kind.format_first_param_as_self() {
                            if let Some(derived_record) = derived_record.as_deref() {
                                upcast_self_to_base(record, derived_record, &param_types[0])
                            } else {
                                Ok(quote! { self })
                            }
                        } else if i == 0
                            && let Some(upcast_this) = maybe_upcast_this_to_base(
                                &func,
                                &impl_kind,
                                derived_record.as_deref(),
                                &param_types,
                                &quote! { #ident },
                            )
                        {
                            Ok(upcast_this)
                        } else {
                            Ok(quote! { #ident })
                        }
                    })
                    .collect::<Result<Vec<_>>>()?;

                let mod_name = db.record_to_associated_module_name(target_record.clone())?;

                member_functions_map.insert(
                    derived_record.as_deref().unwrap_or(record.as_ref()).id(),
                    vec![quote! {
                        #capture_tags
                        #doc_comment
                        #deprecated_attr
                        #must_use_attr
                        #[inline(always)]
                        #visibility
                        #unsafety
                        fn #bracketed_func_name #fn_generic_params(
                            #( #api_params ),*
                        ) #arrow #quoted_return_type #unsatisfied_where_clause {
                            unsafe { self::#mod_name::#func_name(#( #method_delegation_args ),*) }
                        }
                    }],
                );
            }
            api_func = quote! {
                #unimplemented_trait_def
            };
            function_id = FunctionId {
                self_type: None,
                function_path: syn::parse2(quote! {
                    #namespace_qualifier #record_name :: #func_name
                })
                .unwrap(),
            };
        }
        ImplKind::Trait {
            record: ref trait_record,
            ref trait_name,
            ref impl_for,
            ref associated_return_type,
            ..
        } => {
            if visibility == Visibility::PubCrate {
                bail!("Implementation of {trait_name} cannot be restricted with pub(crate)")
            }
            // When the impl block is for some kind of reference to T, consider the lifetime
            // parameters on the self parameter to be trait lifetimes so they can be
            // introduced before they are used.
            let first_param_lifetimes = match (&impl_for, param_types.first()) {
                (ImplFor::RefT, Some(first_param)) => Some(first_param.lifetimes()),
                _ => None,
            };
            let target_type_lifetimes = match &impl_for {
                ImplFor::Type(target_type) => Some(target_type.lifetimes()),
                _ => None,
            };

            let trait_lifetimes: HashSet<Lifetime> = trait_name
                .lifetimes()
                .chain(first_param_lifetimes.into_iter().flatten())
                .chain(target_type_lifetimes.into_iter().flatten())
                .collect();
            let fn_lifetime_params: Vec<Lifetime> = lifetimes
                .iter()
                .filter(|lifetime| !trait_lifetimes.contains(lifetime))
                .cloned()
                .collect();
            let fn_generic_params = format_generic_params(&fn_lifetime_params, &[]);
            let trait_generic_params: Vec<Lifetime> = lifetimes
                .iter()
                .filter_map(|lifetime| {
                    if trait_lifetimes.contains(lifetime) {
                        Some(lifetime.clone())
                    } else {
                        None
                    }
                })
                .collect();

            let assume_lifetimes = db
                .ir()
                .target_crubit_features(trait_record.as_ref().owning_target())
                .contains(crubit_feature::CrubitFeature::AssumeLifetimes);
            let transformed_trait_record;
            let trait_record = if assume_lifetimes {
                transformed_trait_record =
                    db.lifetime_defaults_transform_record(trait_record.clone())?;
                &transformed_trait_record
            } else {
                trait_record
            };

            let mut trait_lifetime_params: Vec<Lifetime> = vec![];
            if assume_lifetimes && !matches!(impl_for, ImplFor::Type(_)) {
                trait_lifetime_params =
                    trait_record.lifetime_inputs().iter().map(|id| Lifetime::new(id)).collect();
            }

            let record_name = make_rs_ident(trait_record.rs_name().as_str());
            let qualified_record_name = if Some(trait_record.id()) == func.enclosing_item_id() {
                quote! { #record_name }
            } else {
                // If the trait is being implemented for a different record than its enclosing one
                // (e.g. for conversion operators) retrieve the fully qualified path without
                // lifetime arguments, since `#trait_record_param_tokens` will be
                // appended when generating the trait impl.
                let t = db.rs_type_kind((&**trait_record).into())?;
                t.to_token_stream_without_lifetimes(db)
            };

            let mut extra_body = if let Some(name) = associated_return_type {
                let associated_type;
                if matches!(trait_name, TraitName::CcIndex { .. } | TraitName::CcIndexMut { .. }) {
                    let is_rvalue = match func.instance_method_metadata() {
                        Some(metadata) => metadata.reference() == ReferenceQualification::RValue,
                        None => false,
                    };
                    if is_rvalue {
                        bail!("Rvalue-qualified operator[] is not supported");
                    }

                    let container_lifetime = Lifetime::new(CONTAINER_LIFETIME_NAME);
                    let referent = match &return_type {
                        RsTypeKind::Reference { referent, .. } => referent,
                        RsTypeKind::RvalueReference { referent, .. } => referent,
                        _ => bail!("Expected reference return type for indexing trait"),
                    };
                    let referent_tokens = referent.to_token_stream(db);
                    let mutability = match &return_type {
                        RsTypeKind::Reference { mutability, .. } => mutability,
                        RsTypeKind::RvalueReference { mutability, .. } => mutability,
                        _ => unreachable!(),
                    };
                    let mut_tokens = if *mutability == Mutability::Mut {
                        quote! {mut}
                    } else {
                        quote! {}
                    };

                    for lt in referent.lifetimes() {
                        if !lt.is_elided()
                            && &*lt.0 != "static"
                            && lt != container_lifetime
                            && !trait_lifetime_params.contains(&lt)
                        {
                            bail!(
                                "Cannot implement {} because the return type contains unbound lifetime '{}'",
                                match trait_name {
                                    TraitName::CcIndex { .. } => "CcIndex",
                                    TraitName::CcIndexMut { .. } => "CcIndexMut",
                                    _ => bail!("Unexpected indexing trait: {}", trait_name),
                                },
                                lt.0,
                            );
                        }
                    }

                    // Ascertain whether the returned value maps to an opaque proxy like CRef.
                    // This determines whether the output type uses native Rust references vs CRef
                    // wrapped ones.
                    let is_cref = match &return_type {
                        RsTypeKind::Reference { is_cref, .. } => *is_cref,
                        _ => false,
                    };

                    let is_item_unpin = referent.is_unpin();

                    associated_type = if is_cref {
                        quote! { type #name<#container_lifetime> = ::cref::CRef<#container_lifetime, #referent_tokens>; }
                    } else if is_item_unpin || matches!(trait_name, TraitName::CcIndex { .. }) {
                        quote! { type #name<#container_lifetime> = &#container_lifetime #mut_tokens #referent_tokens; }
                    } else {
                        quote! { type #name<#container_lifetime> = ::core::pin::Pin<&#container_lifetime #mut_tokens #referent_tokens>; }
                    };
                    quoted_return_type = quote! { Self::#name<#container_lifetime> };
                } else if quoted_return_type.is_empty() {
                    associated_type = quote! { type #name = (); };
                } else {
                    associated_type = quote! { type #name = #quoted_return_type; };
                    quoted_return_type = quote! { Self::#name };
                };
                associated_type
            } else if let TraitName::PartialOrd { param, op } = &trait_name
                && *op != PartialOrdOp::Spaceship
            {
                let mut self_type = db.rs_type_kind((&**trait_record).into())?;
                if let RsTypeKind::Record { ref mut lifetimes, .. } = self_type {
                    *lifetimes = trait_lifetime_params.clone().into();
                }
                let quoted_param_or_self = match &impl_for {
                    ImplFor::T => param.to_token_stream_replacing_by_self(db, Some(&self_type)),
                    ImplFor::RefT | ImplFor::Type(_) => param.to_token_stream(db),
                };
                // `partial_cmp` is synthesized from `==` and the single relational operator that
                // is bound. Equality is checked first, so for `<=` and `>=` the remaining checks
                // behave like the strict `<` and `>`.
                let (op_tokens, forward_ordering, reverse_ordering) = match op {
                    PartialOrdOp::Lt => (
                        quote! { < },
                        quote! { core::cmp::Ordering::Less },
                        quote! { core::cmp::Ordering::Greater },
                    ),
                    PartialOrdOp::Gt => (
                        quote! { > },
                        quote! { core::cmp::Ordering::Greater },
                        quote! { core::cmp::Ordering::Less },
                    ),
                    PartialOrdOp::Le => (
                        quote! { <= },
                        quote! { core::cmp::Ordering::Less },
                        quote! { core::cmp::Ordering::Greater },
                    ),
                    PartialOrdOp::Ge => (
                        quote! { >= },
                        quote! { core::cmp::Ordering::Greater },
                        quote! { core::cmp::Ordering::Less },
                    ),
                    PartialOrdOp::Spaceship => unreachable!("operator<=> implements partial_cmp"),
                };
                quote! {
                    #[inline(always)]
                    fn partial_cmp(&self, other: & #quoted_param_or_self) -> Option<core::cmp::Ordering> {
                        if self == other {
                            return Some(core::cmp::Ordering::Equal);
                        }
                        if self #op_tokens other {
                            return Some(#forward_ordering);
                        }
                        if other #op_tokens self {
                            return Some(#reverse_ordering);
                        }
                        None
                    }
                }
            } else {
                quote! {}
            };
            if matches!(trait_name, TraitName::CtorNew(_) | TraitName::UnsafeCtorNew(_)) {
                extra_body.extend(quote! {
                    type Error = ::ctor::Infallible;
                });
            }

            let mut assumed_lifetime_params = vec![];
            let mut trait_lifetime_params: Vec<Lifetime> = vec![];
            if assume_lifetimes && !matches!(impl_for, ImplFor::Type(_)) {
                assumed_lifetime_params = trait_record
                    .lifetime_inputs()
                    .iter()
                    .map(|id| make_rs_lifetime_ident(id))
                    .collect();
                trait_lifetime_params =
                    trait_record.lifetime_inputs().iter().map(|id| Lifetime::new(id)).collect();
            }
            let trait_record_param_tokens = if !assumed_lifetime_params.is_empty() {
                quote! { < #( #assumed_lifetime_params ),* > }
            } else {
                quote! {}
            };

            let trait_impl_lifetimes: Vec<Lifetime> =
                trait_lifetime_params.iter().cloned().chain(trait_generic_params).collect();
            let formatted_trait_generic_params = format_generic_params(&trait_impl_lifetimes, &[]);
            let mut self_type_for_extra = db.rs_type_kind((&**trait_record).into())?;
            if let RsTypeKind::Record { ref mut lifetimes, .. } = self_type_for_extra {
                *lifetimes = trait_lifetime_params.clone().into();
            }

            let (trait_name_without_trait_record, formatted_impl_for) = match &impl_for {
                ImplFor::T => (
                    trait_name_to_token_stream_removing_trait_record(
                        db,
                        trait_name,
                        Some(&self_type_for_extra),
                    ),
                    quote! { #qualified_record_name #trait_record_param_tokens },
                ),
                ImplFor::RefT => {
                    (trait_name_to_token_stream(db, trait_name), param_types[0].to_token_stream(db))
                }
                ImplFor::Type(target_type) => {
                    (trait_name_to_token_stream(db, trait_name), target_type.to_token_stream(db))
                }
            };

            let extra_items = match &trait_name {
                _ if matches!(impl_for, ImplFor::Type(_)) => quote! {},
                TraitName::CtorNew(params) if params.len() == 1 => {
                    let single_param_ = format_tuple_except_singleton_replacing_by_self(
                        db,
                        params,
                        Some(&self_type_for_extra),
                    );
                    quote! {
                        impl #formatted_trait_generic_params ::ctor::CtorNew<(#single_param_,)> for #formatted_impl_for #unsatisfied_where_clause {
                            #extra_body

                            #[inline (always)]
                            fn ctor_new(args: (#single_param_,)) -> Self::CtorType {
                                let (arg,) = args;
                                <Self as ::ctor::CtorNew<#single_param_>>::ctor_new(arg)
                            }
                        }
                    }
                }
                TraitName::UnsafeCtorNew(params) if params.len() == 1 => {
                    let single_param_ = format_tuple_except_singleton_replacing_by_self(
                        db,
                        params,
                        Some(&self_type_for_extra),
                    );
                    quote! {
                        impl #formatted_trait_generic_params ::ctor::UnsafeCtorNew<(#single_param_,)> for #formatted_impl_for #unsatisfied_where_clause {
                            #extra_body

                            #[inline (always)]
                            unsafe fn ctor_new(args: (#single_param_,)) -> Self::CtorType {
                                let (arg,) = args;
                                unsafe { <Self as ::ctor::UnsafeCtorNew<#single_param_>>::ctor_new(arg) }
                            }
                        }
                    }
                }
                TraitName::From(params) if reportable_status.is_ok() => {
                    let single_param_ = format_tuple_except_singleton_replacing_by_self(
                        db,
                        params,
                        Some(&self_type_for_extra),
                    );
                    quote! {
                        impl #formatted_trait_generic_params ::ctor::CtorNew<#single_param_> for #formatted_impl_for #unsatisfied_where_clause {
                            type CtorType = Self;
                            type Error = ::ctor::Infallible;

                            #[inline (always)]
                            fn ctor_new(args: #single_param_) -> Self::CtorType {
                                <Self as From<#single_param_>>::from(args)
                            }
                        }
                    }
                }
                TraitName::UnsafeFrom(params) if reportable_status.is_ok() => {
                    let single_param_ = format_tuple_except_singleton_replacing_by_self(
                        db,
                        params,
                        Some(&self_type_for_extra),
                    );
                    quote! {
                        impl #formatted_trait_generic_params ::ctor::UnsafeCtorNew<#single_param_> for #formatted_impl_for #unsatisfied_where_clause {
                            type CtorType = Self;
                            type Error = ::ctor::Infallible;

                            #[inline (always)]
                            unsafe fn ctor_new(args: #single_param_) -> Self::CtorType {
                                unsafe { <Self as ::ctor::UnsafeFrom<#single_param_>>::unsafe_from(args) }
                            }
                        }
                    }
                }
                TraitName::CcIndex { .. } | TraitName::CcIndexMut { .. } => {
                    generate_standard_indexing_impl(
                        db,
                        &func,
                        trait_record,
                        &record_name,
                        &unsatisfied_where_clause,
                        trait_name,
                    )?
                }
                // `std::strong_ordering` and `std::weak_ordering` both define a total ordering, so
                // the type also gets `Eq` and `Ord`.
                TraitName::PartialOrd { op: PartialOrdOp::Spaceship, param }
                    if reportable_status.is_ok()
                        && **param == self_type_for_extra
                        && spaceship_implements_eq_and_ord(db, &func) =>
                {
                    quote! {
                        impl #formatted_trait_generic_params Eq for #formatted_impl_for {}

                        impl #formatted_trait_generic_params Ord for #formatted_impl_for {
                            #[inline(always)]
                            fn cmp(&self, other: &Self) -> core::cmp::Ordering {
                                match self.partial_cmp(other) {
                                    Some(ordering) => ordering,
                                    None => unreachable!("total ordering is never unordered"),
                                }
                            }
                        }
                    }
                }
                _ => quote! {},
            };

            let extra_api_func_def = match &trait_name {
                // Check if the current function triggers Clone generation and if we also have a
                // copy assignment operator also generate clone_from.
                TraitName::Clone
                    if reportable_status.is_ok()
                        && has_copy_assignment_operator_from_const_reference(db, &func) =>
                {
                    Some(quote! {
                        fn clone_from(&mut self, other: &Self) {
                            use ::ctor::UnpinAssign;
                            self.unpin_assign(other);
                        }
                    })
                }
                _ => None,
            };

            let mut self_type = db.rs_type_kind((&**trait_record).into())?;
            if let RsTypeKind::Record { ref mut lifetimes, .. } = self_type {
                *lifetimes = trait_lifetime_params.clone().into();
            }

            let func_body = create_func_body()?;
            api_func = quote! {
                #unimplemented_trait_def
                #doc_comment
                impl #formatted_trait_generic_params #trait_name_without_trait_record for #formatted_impl_for #unsatisfied_where_clause {
                    #extra_body
                    #[inline(always)]
                    #unsafety
                    fn #bracketed_func_name #fn_generic_params(
                        #( #api_params ),*
                    ) #arrow #quoted_return_type {
                        #func_body
                    }
                    #extra_api_func_def
                }
                #extra_items
            };
            let canonical_self_type_tokens = match &impl_for {
                ImplFor::Type(target_type) => {
                    target_type.canonical_for_function_id().to_token_stream(db)
                }
                ImplFor::RefT => param_types[0].canonical_for_function_id().to_token_stream(db),
                ImplFor::T => {
                    if Some(trait_record.id()) == func.enclosing_item_id() {
                        let crate_path = CratePath::new(
                            db.ir(),
                            db.namespace_qualifier(trait_record),
                            rs_imported_crate_name(trait_record.as_ref().owning_target(), db.ir()),
                        );
                        let static_lifetimes = if trait_lifetime_params.is_empty()
                            || trait_record.is_raw_string_view()
                        {
                            quote! {}
                        } else {
                            let statics = std::iter::repeat_n(
                                quote! { 'static },
                                trait_lifetime_params.len(),
                            );
                            quote! { < #( #statics ),* > }
                        };
                        quote! { #crate_path #record_name #static_lifetimes }
                    } else {
                        self_type.canonical_for_function_id().to_token_stream(db)
                    }
                }
            };
            let canonical_trait_name =
                trait_name.map_args(&mut RsTypeKind::canonical_for_function_id);
            function_id = FunctionId {
                self_type: syn::parse2(canonical_self_type_tokens).ok(),
                function_path: {
                    let trait_name_tokens = trait_name_to_token_stream(db, &canonical_trait_name);
                    syn::parse2(quote! { #trait_name_tokens :: #func_name }).unwrap()
                },
            };
        }
    }

    // If we are generating bindings for a derived record, we reuse the base
    // record's thunks, so we don't need to generate thunks.
    let thunk_impl = if failed || skip_thunk_generation {
        None
    } else {
        generate_function_thunk_impl(db, &func)?
    };

    let function_assertation = if failed || skip_thunk_generation {
        None
    } else {
        generate_function_assertion(db, &func)?
    };

    let cc_details = [thunk_impl, function_assertation].into_iter().flatten().collect();

    let generated_item = ApiSnippets {
        generated_items: HashMap::from([(func.id(), GeneratedItem::Func(api_func))]),
        thunks: match thunk {
            Some(thunk) if !failed => vec![thunk],
            _ => vec![],
        },
        features,
        cc_details,
        member_functions: member_functions_map,
        free_functions: free_functions_map,
        ..Default::default()
    };

    Ok(Some(GeneratedFunction {
        snippets: generated_item,
        id: Rc::new(function_id),
        status: reportable_status.map_err(arc_anyhow::Error::from),
    }))
}

/// The function signature for a function's bindings.
struct BindingsSignature {
    /// The lifetime parameters for the Rust function.
    lifetimes: Vec<Lifetime>,

    /// The lifetime parameters for the Rust function, if it were a free function (e.g., rebinding
    /// the parameters that would be bound in an impl block).
    lifetimes_including_impl: Vec<Lifetime>,

    /// The parameter list for the Rust function.
    ///
    /// For example, `vec![quote!{self}, quote!{x: &i32}]`.
    params: Vec<TokenStream>,

    /// The return type fragment of the Rust function, as a token stream.
    ///
    /// This is the same as the actual return type, except that () is the empty
    /// tokens, non-Unpin by-value types are `Ctor![#return_type]`, and wherever
    /// the type is the type of `Self`, it gets replaced by literal `Self`.
    return_type_fragment: TokenStream,

    /// Any preparation code to define the arguments in `thunk_args`.
    thunk_prepare: TokenStream,

    /// A list of expressions that refer to arguments passed to the thunk.
    /// For example, if `params` is `vec![quote!{mut self}]`, this might be
    /// `vec![quote!{&mut self}]` since the thunk takes non-C-ABI values by reference.
    thunk_args: Vec<TokenStream>,

    /// Any features required by the function.
    features: FlagSet<Feature>,
}

fn collect_parent_lifetime_bindings(
    db: &BindingsGenerator,
    func: &Func,
    impl_kind: &ImplKind,
) -> Result<HashSet<String>> {
    if matches!(
        impl_kind,
        ImplKind::None { .. } | ImplKind::Trait { impl_for: ImplFor::Type(_), .. }
    ) {
        // This function isn't in an impl block for its enclosing record, so the enclosing
        // record's lifetime parameters are not bound by the impl header.
        return Ok(HashSet::new());
    }
    let mut unordered_lifetimes: HashSet<String> = HashSet::new();
    let mut parent_id = func.enclosing_item_id();
    loop {
        if let Some(parent) = parent_id {
            let decl = db.find_untyped_decl(parent);
            if let Item::Record(r) = decl {
                let assume_lifetimes = db
                    .ir()
                    .target_crubit_features(r.as_ref().owning_target())
                    .contains(crubit_feature::CrubitFeature::AssumeLifetimes);
                if assume_lifetimes {
                    let r = db.lifetime_defaults_transform_record(r.clone())?;
                    for lifetime in r.lifetime_inputs() {
                        unordered_lifetimes.insert(lifetime.to_string());
                    }
                }
            };
            parent_id = decl.enclosing_item_id();
        } else {
            return Ok(unordered_lifetimes);
        }
    }
}

/// Reformats API parameters and return values to match Rust conventions and the
/// trait requirements.
///
/// For example:
///
/// * Use the `self` keyword for the this pointer. Upcast to base classed as needed.
/// * Use `Self` for the return value of constructor traits.
/// * For C++ constructors, remove `self` from the Rust side (as it becomes the return value),
///   retaining it on the C++ side / thunk args.
/// * serialize a `()` as the empty string.
#[allow(clippy::too_many_arguments)]
fn function_signature(
    db: &BindingsGenerator,
    func: ir::FfiRc<ir::Func>,
    impl_kind: &ImplKind,
    param_idents: &[Ident],
    param_types: &mut Vec<RsTypeKind>,
    return_type: &mut RsTypeKind,
    derived_record: Option<FfiRc<Record>>,
    errors: &Errors,
) -> Result<BindingsSignature> {
    let mut features = FlagSet::<Feature>::empty();

    if let Some(derived_record) = derived_record.as_deref() {
        ensure!(
            db.ir()
                .target_crubit_features(derived_record.owning_target())
                .contains(crubit_feature::CrubitFeature::OoCasting),
            "upcasting requires //features:oo_casting, see b/216195042"
        );
    }

    let assume_lifetimes = db
        .ir()
        .target_crubit_features(func.as_ref().owning_target())
        .contains(crubit_feature::CrubitFeature::AssumeLifetimes);

    let is_indexing_trait = matches!(
        impl_kind,
        ImplKind::Trait {
            trait_name: TraitName::CcIndex { .. } | TraitName::CcIndexMut { .. },
            ..
        }
    );
    // Indexing trait impls always use the lifetime-transformed signature.
    let func = if assume_lifetimes || is_indexing_trait {
        db.lifetime_defaults_transform_func(func)?
    } else {
        func
    };
    if is_indexing_trait {
        adjust_signature_for_indexing_traits(db, &func, return_type, param_types)?;
    }

    // For an `ImplFor::RefT` impl block (`impl Trait for &T`), a non-`Unpin` return type becomes an
    // associated type `type Output = ::ctor::Ctor![...]`. For that opaque associated type to
    // capture the lifetime of `self`, the lifetime on `&T` must be declared in scope on the `impl`
    // block rather than elided (`'_`). So, as in `api_func_shape_for_constructor`, replace the
    // elided lifetime with a named one.
    // TODO(b/331685208): instead, return `impl Ctor` directly from the method.
    if matches!(impl_kind, ImplKind::Trait { impl_for: ImplFor::RefT, .. })
        && !return_type.is_unpin()
        && param_types.first().is_some_and(|p| {
            matches!(
                p,
                RsTypeKind::Reference { lifetime, .. }
                    | RsTypeKind::RvalueReference { lifetime, .. }
                    if lifetime.is_elided()
            )
        })
    {
        let self_lifetime =
            if param_types[1..].iter().flat_map(|p| p.lifetimes()).any(|lt| &*lt.0 == "__unelided")
            {
                Lifetime::new("__self_unelided")
            } else {
                Lifetime::new("__unelided")
            };
        if let Some(
            RsTypeKind::Reference { lifetime, .. } | RsTypeKind::RvalueReference { lifetime, .. },
        ) = param_types.first_mut()
        {
            *lifetime = self_lifetime;
        }
    }

    let mut api_params = Vec::with_capacity(func.params().len());
    let mut thunk_args = Vec::with_capacity(func.params().len());
    let mut thunk_prepare = quote! {};
    let impl_kind_record = match impl_kind {
        ImplKind::Struct { record, .. } | ImplKind::Trait { record, impl_for: ImplFor::T, .. } => {
            Some(record)
        }
        _ => None,
    };
    let self_type = if let Some(record) = impl_kind_record {
        let mut t = db.rs_type_kind((&**record).into())?;
        if assume_lifetimes {
            let record = db.lifetime_defaults_transform_record(record.clone())?;
            if let RsTypeKind::Record { ref mut lifetimes, .. } = t {
                *lifetimes = record.lifetime_inputs().iter().map(|id| Lifetime::new(id)).collect();
            }
        }
        Some(t)
    } else {
        None
    };

    for (i, (ident, type_)) in param_idents.iter().zip(param_types.iter()).enumerate() {
        // If we are generating bindings for a derived record, parameter types should be
        // kept the same because `Self` will refer to the derived record type.
        // One exception is the first parameter of an instance method, as it is the
        // `__this` pointer, which points to the derived record.
        let should_replace_by_self =
            derived_record.is_none() || (i == 0 && func.is_instance_method());
        if let Err(err) = type_.check_by_value() {
            errors.add(err);
        } else if let RsTypeKind::Record { record, .. } = type_.unalias()
            && record.is_unpin()
            && record.copy_constructor() == ir::SpecialMemberFunc::Unavailable
            && record.move_constructor() == ir::SpecialMemberFunc::Unavailable
        {
            errors.add(arc_anyhow::anyhow!("`{}` cannot be passed by value: it is Rust-movable but has no C++ copy or move constructor (for example because it contains an `rs::Box`), so the C++ thunk cannot relocate it. Pass it by reference or pointer instead. See crubit.rs/types/box#fields", record.cc_name()));
        }
        let quoted_type_or_self =
            if let (Some(self_type), true) = (self_type.as_ref(), should_replace_by_self) {
                type_.to_token_stream_replacing_by_self(db, Some(self_type))
            } else {
                type_.to_token_stream_with_owned_ptr_type(db)
            };

        match type_.passing_convention() {
            PassingConvention::AbiCompatible => {
                api_params.push(quote! {#ident: #quoted_type_or_self});
                thunk_args.push(quote! {#ident});
            }
            PassingConvention::LayoutCompatible => {
                // Hand the value over to C++ without dropping it here: the thunk
                // relocates or moves-and-destroys it via `crubit::UnsafeTakeValue`,
                // so `*#ident` is dead once the call returns.
                //
                // If this parameter is going to be rewritten into a by-value
                // `self` receiver below, then `#ident` will not be in scope in
                // the generated body, so read the value out of `self` instead.
                let value_expr = if i == 0
                    && impl_kind.format_first_param_as_self()
                    && matches!(
                        impl_kind,
                        ImplKind::Struct { .. } | ImplKind::Trait { impl_for: ImplFor::T, .. }
                    ) {
                    quote! {self}
                } else {
                    quote! {#ident}
                };
                api_params.push(quote! {#ident: #quoted_type_or_self});
                thunk_prepare.extend(quote! {
                    let mut #ident = ::core::mem::MaybeUninit::new(#value_expr);
                });
                thunk_args.push(quote! {#ident.as_mut_ptr()});
            }
            PassingConvention::ComposablyBridged => {
                let crubit_abi_type = db
                    .crubit_abi_type(type_.clone())
                    .with_context(|| format!("while generating bridge param '{ident}'"))?;
                let crubit_abi_type_tokens = CrubitAbiTypeToRustTokens(crubit_abi_type);
                let crubit_abi_type_expr_tokens = CrubitAbiTypeToRustExprTokens(crubit_abi_type);

                api_params.push(quote! {#ident: #quoted_type_or_self});
                thunk_args.push(quote! {::crubit_support::bridge::unstable_encode!(@ #crubit_abi_type_expr_tokens, #crubit_abi_type_tokens, #ident).as_ptr() as *const u8});
            }
            PassingConvention::Ctor => {
                // `impl Ctor` will fail to compile in a trait.
                // This will only be hit if there was a bug in api_func_shape.
                if let ImplKind::Trait { .. } = &impl_kind {
                    panic!(
                        "non-Unpin types cannot work by value in traits; this should have instead \
                        become an rvalue reference to force the caller to materialize the Ctor."
                    );
                }
                // The generated bindings require a move constructor.
                if !type_.is_move_constructible() {
                    errors.add(anyhow!("Non-movable, non-trivial_abi type '{}' is not supported by value as parameter #{i}", type_.display(db)));
                }
                features |= Feature::impl_trait_in_assoc_type;
                api_params.push(quote! {#ident: ::ctor::Ctor![#quoted_type_or_self]});
                thunk_args.push(
                    quote! {::core::pin::Pin::into_inner_unchecked(::ctor::emplace!(#ident))},
                );
            }
            PassingConvention::OwnedPtr => {
                api_params.push(quote! {#ident: #quoted_type_or_self});
                thunk_args.push(quote! {::core::mem::transmute(#ident)});
            }
            PassingConvention::AbslOptionalRef => {
                let Some((inner, cpp_element_is_const)) = type_.as_absl_optional_ref() else {
                    unreachable!(
                        "AbslOptionalRef passing convention requires AbslOptionalRef type"
                    );
                };
                api_params.push(quote! {#ident: #quoted_type_or_self});
                let thunk_arg = match inner.unalias() {
                    RsTypeKind::Pointer { .. }
                    | RsTypeKind::BridgeType {
                        bridge_type: BridgeRsTypeKind::ProtoMessageBridge { .. },
                        ..
                    } => quote! {#ident},
                    RsTypeKind::Reference { referent, mutability, is_cref, .. } => {
                        match (is_cref, mutability) {
                            (true, Mutability::Const) => {
                                if cpp_element_is_const {
                                    quote! { ::core::option::Option::map_or(#ident, ::core::ptr::null(), ::cref::CRef::as_ptr) }
                                } else {
                                    quote! { ::core::option::Option::map_or(#ident, ::core::ptr::null_mut(), |r| ::cref::CRef::as_ptr(r).cast_mut()) }
                                }
                            }
                            (true, Mutability::Mut) => {
                                quote! { ::core::option::Option::map_or(#ident, ::core::ptr::null_mut(), ::cref::CMut::as_mut_ptr) }
                            }
                            (false, Mutability::Const) => {
                                if cpp_element_is_const {
                                    quote! { ::core::option::Option::map_or(#ident, ::core::ptr::null(), ::core::ptr::from_ref) }
                                } else {
                                    quote! { ::core::option::Option::map_or(#ident, ::core::ptr::null_mut(), |r| ::core::ptr::from_ref(r).cast_mut()) }
                                }
                            }
                            (false, Mutability::Mut) => {
                                if referent.is_unpin() {
                                    quote! { ::core::option::Option::map_or(#ident, ::core::ptr::null_mut(), ::core::ptr::from_mut) }
                                } else {
                                    quote! { ::core::option::Option::map_or(#ident, ::core::ptr::null_mut(), |r| ::core::ptr::from_mut(::core::pin::Pin::into_inner_unchecked(r))) }
                                }
                            }
                        }
                    }
                    _ => unreachable!("unexpected inner type in AbslOptionalRef"),
                };
                thunk_args.push(thunk_arg);
            }
            PassingConvention::Void => {
                unreachable!("parameter types should never be void")
            }
        }
    }

    // We guarantee that all transformed lifetimes are unique, so all we need to do here is to
    // make sure that we don't rebind an existing lifetime.
    let parent_lifetimes = collect_parent_lifetime_bindings(db, &func, impl_kind)?;

    let mut all_types = param_types.clone();
    all_types.push(return_type.clone());

    let mut lifetimes: Vec<Lifetime> = unique_lifetimes(&all_types, func.lifetime_inputs())
        .into_iter()
        .filter(|lifetime| !parent_lifetimes.contains(lifetime.0.as_ref()))
        .collect();

    let mut lifetimes_including_impl: Vec<Lifetime> =
        unique_lifetimes(&all_types, func.lifetime_inputs());

    if matches!(
        impl_kind,
        ImplKind::Trait {
            trait_name: TraitName::CcIndex { .. } | TraitName::CcIndexMut { .. },
            ..
        }
    ) {
        // We manually set the container lifetime for indexing trait methods,
        // so remove the `'__this` lifetime in this case. When `assume_lifetimes` is off,
        // `func` was still lifetime-transformed for indexing, so drop any lifetimes from
        // `func.lifetime_inputs()` (such as an `absl::optional_ref` parameter's lifetime)
        // that do not appear in the lowered Rust signature.
        let used_lifetimes: Option<HashSet<Lifetime>> = (!assume_lifetimes).then(|| {
            param_types.iter().flat_map(|p| p.lifetimes()).chain(return_type.lifetimes()).collect()
        });
        let keep = |l: &Lifetime| {
            &*l.0 != "__this" && used_lifetimes.as_ref().is_none_or(|used| used.contains(l))
        };
        lifetimes.retain(keep);
        lifetimes_including_impl.retain(keep);
    } else if matches!(func.cc_name(), ir::UnqualifiedIdentifier::ConversionOperator) {
        let used_lifetimes: HashSet<Lifetime> =
            param_types.iter().flat_map(|p| p.lifetimes()).chain(return_type.lifetimes()).collect();
        lifetimes.retain(|l| used_lifetimes.contains(l));
        lifetimes_including_impl.retain(|l| used_lifetimes.contains(l));
    }

    let mut quoted_return_type = None;

    if let ImplKind::Struct { is_renamed_unpin_constructor: true, .. } = impl_kind {
        move_self_from_out_param_to_return_value(
            db,
            &func,
            return_type,
            &mut api_params,
            &mut thunk_args,
            param_types,
            &mut lifetimes,
        )?;
        quoted_return_type = Some(quote! { Self });
    }

    // TODO: b/389131731 - Unify adjustment of return and parameter types.
    let trait_name = match &impl_kind {
        ImplKind::Trait { trait_name, .. } => Some(trait_name),
        _ => None,
    };
    match trait_name {
        Some(TraitName::PartialOrd { op: PartialOrdOp::Spaceship, .. }) => {
            // The thunk returns an encoded comparison result, which is decoded in the function
            // body. See `spaceship_thunk_return_type`.
            quoted_return_type = Some(quote! { Option<core::cmp::Ordering> });
        }
        Some(TraitName::PartialOrd { .. } | TraitName::PartialEq { .. }) => {
            if *return_type != RsTypeKind::Primitive(Primitive::Bool) {
                errors.add(anyhow!(
                    "comparison operator return type must be `bool`, found: {}",
                    return_type.display(db),
                ));
                *return_type = RsTypeKind::Primitive(Primitive::Bool);
            }
        }
        Some(
            TraitName::Clone
            | TraitName::CtorNew(..)
            | TraitName::Default
            | TraitName::From(..)
            | TraitName::UnsafeCtorNew(..)
            | TraitName::UnsafeFrom(..),
        ) => {
            if func.cc_name().is_constructor() {
                move_self_from_out_param_to_return_value(
                    db,
                    &func,
                    return_type,
                    &mut api_params,
                    &mut thunk_args,
                    param_types,
                    &mut lifetimes,
                )?;
            }
            quoted_return_type = Some(quote! { Self });

            // CtorNew and From group parameters into a tuple.
            if let Some(
                TraitName::CtorNew(args_type)
                | TraitName::From(args_type)
                | TraitName::UnsafeCtorNew(args_type)
                | TraitName::UnsafeFrom(args_type),
            ) = trait_name
            {
                let args_type = if let Some(self_type) = self_type.as_ref() {
                    format_tuple_except_singleton_replacing_by_self(db, args_type, Some(self_type))
                } else {
                    format_tuple_except_singleton(
                        &mut args_type.iter().map(|rs_type_kind| rs_type_kind.to_token_stream(db)),
                    )
                };
                api_params = vec![quote! {args: #args_type}];
                let param_idents_for_unpack = if func.cc_name().is_constructor() {
                    param_idents.iter().skip(1).collect::<Vec<_>>()
                } else {
                    param_idents.iter().collect::<Vec<_>>()
                };
                let thunk_vars = format_tuple_except_singleton(
                    &mut param_idents_for_unpack.into_iter().map(|ts| quote! { mut #ts }),
                );
                // We must unpack the input args from a tuple before doing other preparation.
                thunk_prepare = {
                    let mut thunk_prepare_new = quote! {
                        let #thunk_vars = args;
                    };
                    thunk_prepare_new.extend(thunk_prepare);
                    thunk_prepare_new
                };
            }
        }
        Some(
            TraitName::CcIndex { .. }
            | TraitName::CcIndexMut { .. }
            | TraitName::Other { .. }
            | TraitName::Delete,
        )
        | None => {}
    }

    lifetimes.retain(|lifetime| !lifetime.is_elided());
    lifetimes_including_impl.retain(|lifetime| !lifetime.is_elided());

    let return_type_fragment =
        if matches!(return_type.unalias(), RsTypeKind::Primitive(Primitive::Void)) {
            quote! {}
        } else {
            let ty = quoted_return_type
                .unwrap_or_else(|| return_type.to_token_stream_with_owned_ptr_type(db));
            if return_type.is_unpin() {
                ty
            } else {
                // TODO(jeanpierreda): use `-> impl Ctor` instead of `-> Self::X` where `X = impl
                // Ctor`. The latter requires `impl_trait_in_assoc_type`, the former
                // was stabilized in 1.75. Directly returning an unnameable `impl
                // Ctor` is sufficient for us, and makes traits like `CtorNew` more
                // similar to top-level functions.)
                features |= Feature::impl_trait_in_assoc_type;
                quote! {::ctor::Ctor![#ty]}
            }
        };

    // Change `__this: &'a SomeStruct` into `&'a self` if needed.
    if impl_kind.format_first_param_as_self() {
        let Some(first_api_param) = param_types.first() else {
            panic!(
                "`format_first_param_self` to function with no parameter types:\n\
                Func: {func:?}\nParameter types: {param_types:?}"
            )
        };
        // If param_types[0] exists, so do api_params[0] and thunk_args[0].
        match impl_kind {
            ImplKind::None { .. } => unreachable!(),
            ImplKind::Struct { record, .. }
            | ImplKind::Trait { impl_for: ImplFor::T, record, .. } => {
                if matches!(
                    impl_kind,
                    ImplKind::Trait { trait_name: TraitName::CcIndexMut { .. }, .. }
                ) {
                    // Always use Pin<&mut Self> for CcIndexMut::cc_index_mut's receiver.
                    match first_api_param {
                        RsTypeKind::Reference { lifetime, referent, .. } => {
                            let lifetime_token = lifetime.format_for_reference();
                            api_params[0] =
                                quote! { self: ::core::pin::Pin< & #lifetime_token mut Self > };
                            if referent.is_unpin() {
                                thunk_args[0] = quote! { self.get_unchecked_mut() };
                            } else {
                                thunk_args[0] = quote! { self };
                            }
                        }
                        _ => unreachable!(),
                    };
                } else {
                    // In the ImplFor::T reference style (which is implied for ImplKind::Struct) the
                    // impl block is for `T`. The `self` parameter has a type determined by the
                    // first parameter (typically a reference of some kind) and can be passed to a
                    // thunk via the expression `self`.
                    if first_api_param.is_c_abi_compatible_by_value() {
                        let rs_snippet =
                            first_api_param.format_as_self_param().with_context(|| {
                                format!("for parameter type {}", first_api_param.display(db))
                            })?;
                        thunk_args[0] = if let Some(derived_record) = derived_record.as_deref() {
                            upcast_self_to_base(record, derived_record, first_api_param)?
                        } else {
                            quote! { self }
                        };
                        api_params[0] = rs_snippet.tokens;
                        features |= rs_snippet.features;
                    } else if first_api_param.passing_convention()
                        == PassingConvention::LayoutCompatible
                    {
                        // `thunk_prepare` already moved `self` into a
                        // `MaybeUninit` and `thunk_args[0]` already passes a
                        // pointer to it, handing the value over to C++, so
                        // `thunk_args[0]` needs no fixup here.
                        api_params[0] = quote! { self };
                        // Unlike the sibling branches, this one needs no
                        // derived-class upcast, because it cannot be reached
                        // with a derived record:
                        //  * `derived_record` is only `Some` for functions from
                        //    `collect_unqualified_member_functions`, which keeps only
                        //    `UnqualifiedIdentifier::Identifier` children.
                        //  * An identifier-named function only gets `format_first_param_as_self`
                        //    from `api_func_shape_for_identifier`, which requires
                        //    `is_instance_method() && first_param.is_ref_to(record)`.
                        //  * `is_ref_to` only matches `Reference` / `RvalueReference`, and both are
                        //    `is_c_abi_compatible_by_value()`, so such a receiver is handled by the
                        //    first branch above and never reaches `LayoutCompatible`.
                        // A by-value self receiver therefore only arises from
                        // operators (`UnqualifiedIdentifier::Operator`), which
                        // are never inherited. If that ever changes, this needs
                        // the same `oops::Upcast` treatment as the branches
                        // above.
                        debug_assert!(
                            derived_record.is_none(),
                            "a by-value self receiver cannot be inherited; \
                             see the comment above: {func:?}"
                        );
                    } else {
                        api_params[0] = quote! { mut self };
                        if derived_record.is_some() {
                            // NOTE: the round-trip through a raw pointer is
                            // load-bearing, not redundant. There is no
                            // `&mut T` upcast, so `&mut self` has to be
                            // laundered through `*mut _` and
                            // `oops::RawUpcast`, then reborrowed.
                            //
                            // SAFETY: Calling `raw_upcast` on `&mut self` is safe, as `self` is a
                            // valid reference to `Derived`, and dereferenced to a `Derived` object.
                            // Dereferencing the returned pointer from `raw_upcast` is safe, as it
                            // is a valid, properly aligned, and initialized pointer to the `base`
                            // subobject with the same lifetime as `self`.
                            thunk_args[0] = quote! {
                                unsafe { &mut *oops::RawUpcast::<_>::raw_upcast(&mut self as *mut _) }
                            };
                        } else {
                            thunk_args[0] = quote! { &mut self };
                        }
                    }
                }
            }
            ImplKind::Trait { impl_for: ImplFor::RefT, .. } => {
                // In the ImplFor::RefT reference style the impl block is for a reference type
                // referring to T (`&T`, `&mut T`, or `Pin<&mut T>` so a bare `self` parameter
                // has that type and can be passed to a thunk via the expression `self`.
                api_params[0] = quote! { self };
                if derived_record.is_some() {
                    thunk_args[0] = quote! {
                        oops::Upcast::<_>::upcast(self)
                    };
                } else {
                    thunk_args[0] = quote! { self };
                }
            }
            ImplKind::Trait { impl_for: ImplFor::Type(_), .. } => {
                // The impl is for a type other than `record` (see `ImplFor::Type`), e.g. the
                // primitive left-hand side of a comparison operator.
                // `adjust_param_types_for_trait_impl` has already made the first parameter a
                // reference if needed and supplied any necessary dereference of `self` for the
                // thunk call.
                let rs_snippet = first_api_param.format_as_self_param().with_context(|| {
                    format!("for parameter type {}", first_api_param.display(db))
                })?;
                api_params[0] = rs_snippet.tokens;
                features |= rs_snippet.features;
                thunk_args[0] = quote! { self };
            }
        }
    } else if let Some(arg_this) = thunk_args.first()
        && let Some(upcast_this) = maybe_upcast_this_to_base(
            &func,
            impl_kind,
            derived_record.as_deref(),
            param_types,
            arg_this,
        )
    {
        thunk_args[0] = upcast_this;
    } else if matches!(func.cc_name(), ir::UnqualifiedIdentifier::ConversionOperator)
        && !thunk_args.is_empty()
        && matches!(param_types.first(), Some(RsTypeKind::Record { .. }))
        // `LayoutCompatible` by-value params are already handed over to C++ as a pointer into
        // a `MaybeUninit`; see the parameter loop above.
        && param_types[0].passing_convention() != PassingConvention::LayoutCompatible
    {
        thunk_args[0] = quote! { &mut __this };
    }

    // Unknown attributes could affect ABI and should suppress bindings by default. Note that these
    // can be annotated around with `CRUBIT_UNSAFE_IGNORE_ATTR()`
    if let Some(unknown_attr) = func.unknown_attr() {
        let target = func.as_ref().owning_target();
        let enabled_features = db.ir().target_crubit_features(target);
        ensure!(
            enabled_features.contains(crubit_feature::CrubitFeature::Experimental),
            "crubit.rs/errors/unknown_attribute: unknown function attributes are only supported with experimental features enabled on \
            {target}\nUnknown attribute: {unknown_attr}`",
        );
    }

    Ok(BindingsSignature {
        lifetimes,
        lifetimes_including_impl,
        params: api_params,
        return_type_fragment,
        thunk_prepare,
        thunk_args,
        features,
    })
}

fn move_self_from_out_param_to_return_value(
    db: &BindingsGenerator,
    func: &Func,
    return_type: &mut RsTypeKind,
    api_params: &mut Vec<TokenStream>,
    thunk_args: &mut Vec<TokenStream>,
    param_types: &mut Vec<RsTypeKind>,
    lifetimes: &mut Vec<Lifetime>,
) -> Result<()> {
    // For constructors, we move the output parameter to be the return value.
    // The return value is "really" void.
    assert!(
        func.return_type().is_unit_type(),
        "Unexpectedly non-void return type of a constructor: {func:?}"
    );

    //  Presence of element #0 is indirectly verified by a `Constructor`-related
    // `match` branch a little bit above.
    *return_type = param_types[0]
        .referent()
        .ok_or_else(|| {
            anyhow!(
                "Expected pointer/reference for `__this` parameter, found {}",
                param_types[0].display(db)
            )
        })?
        .clone();

    // Grab the `__this` lifetime to remove it from the lifetime parameters.
    let this_lifetime = param_types[0].lifetime();

    // Drop `__this` parameter from the public Rust API.
    api_params.remove(0);
    thunk_args.remove(0);
    param_types.remove(0);
    // TODO(b/475407556): The __this lifetime is at least still valid if there are [[lifetimebound]]
    // parameters.
    if func.params().iter().any(|p| p.identifier() != "__this" && p.clang_lifetimebound()) {
        return Ok(());
    }

    // Remove the lifetime associated with `__this`.
    if let Some(this_lifetime) = this_lifetime {
        lifetimes.retain(|l| l != &this_lifetime);
        if let Some(type_still_dependent_on_removed_lifetime) = param_types
            .iter()
            .find(|t| t.lifetimes().filter(|lt| !lt.is_elided()).any(|lt| lt == this_lifetime))
        {
            bail!(
                "The lifetime of `__this` is unexpectedly also used by another \
            parameter: {}",
                type_still_dependent_on_removed_lifetime.display(db)
            );
        }
    }
    Ok(())
}

/// Formats singletons as themselves, and collections of n!=1 items as a tuple.
///
/// In other words, this formats a collection of things as if via `#(#items),*`,
/// but without lint warnings.
///
/// For example:
///
/// * [] => ()
/// * [x] => x  // equivalent to (x), but lint-free.
/// * [x, y] => (x, y)
fn format_tuple_except_singleton(items: &mut dyn Iterator<Item = TokenStream>) -> TokenStream {
    let Some(first) = items.next() else {
        return quote! { () };
    };

    let Some(second) = items.next() else {
        // If there's no second item, then return the first _without_ parens.
        return first;
    };

    quote! { (#first, #second #(, #items)*) }
}

fn format_tuple_except_singleton_replacing_by_self(
    db: &BindingsGenerator,
    items: &[RsTypeKind],
    self_type: Option<&RsTypeKind>,
) -> TokenStream {
    match items {
        [singleton] => singleton.to_token_stream_replacing_by_self(db, self_type),
        items => {
            let mut elements_of_tuple = quote! {};
            for (type_index, type_) in items.iter().enumerate() {
                let quoted_type_or_self = type_.to_token_stream_replacing_by_self(db, self_type);
                if type_index > 0 {
                    (quote! {, #quoted_type_or_self }).to_tokens(&mut elements_of_tuple);
                } else {
                    quoted_type_or_self.to_tokens(&mut elements_of_tuple);
                }
            }
            quote! { ( #elements_of_tuple ) }
        }
    }
}

/// Returns true if the copy constructor has the following form:
///
/// operator=(const SameType&);
///
/// where `SameType` is the same type as the class this function is declared in.
fn has_copy_assignment_operator_from_const_reference(
    db: &BindingsGenerator,
    copy_constructor: &Func,
) -> bool {
    let [_self, first_param] = copy_constructor.params() else {
        return false;
    };
    let first_param_type = db.rs_type_kind(first_param.type_().clone());
    if first_param_type.is_err() {
        return false;
    };
    let Some(parent_id) = copy_constructor.enclosing_item_id() else {
        return false;
    };
    let Ok(record) = db.find_decl::<FfiRc<Record>>(parent_id) else {
        return false;
    };
    record
        .children()
        .iter()
        .filter_map(|item| match item {
            Item::Func(func) => Some(func.clone()),
            _ => None,
        })
        .any(|func| {
            let operator_equals = matches!(func.cc_name(),
                    UnqualifiedIdentifier::Operator(op) if op.name() == "=");
            let same_as_self = matches!(func.params(),
                    [_self, other] if db.rs_type_kind(other.type_().clone()) == first_param_type);
            operator_equals && same_as_self
        })
}

/// Implementation of `BindingsGenerator::overload_sets`.
pub fn overload_sets(db: &BindingsGenerator) -> HashMap<Rc<FunctionId>, Option<ir::ItemId>> {
    #[derive(Copy, Clone)]
    struct CandidateFunction {
        item_id: ir::ItemId,
        rank: Rank,
        is_ambiguous: bool,
    }
    /// A quick and dirty total order over functions.
    ///
    /// If a single unique function in the overload set is the most canonical / highest rank, then
    /// it is unambiguous, and gets bindings.
    ///
    /// Using an enum, rather than a bool, because it is very predictable that we might
    /// add extra ranking factors. For example, a `CRUBIT_CANONICAL` attribute.
    // TODO(b/381931334): Allow explicitly marking functions as canonical,
    // adding e.g. `Canonical = 2`.
    #[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord)]
    #[repr(u8)]
    enum Rank {
        Deprecated = 0,
        Default = 1,
    }
    // Map from function name to the most canonical candidate function in that overload set.
    let mut overload_sets = HashMap::new();

    fn rank(func: &Func) -> Rank {
        if func.deprecated().is_some() {
            Rank::Deprecated
        } else {
            Rank::Default
        }
    }

    for func in db.ir().functions() {
        // TODO(b/251045039) This check shouldn't fail so eagerly.
        // Functions that fail to receive bindings may still
        // participate in a C++ overload set, and we must still detect the
        // overload.
        let Ok(Some(generated_function)) = db.generate_function(func.clone(), None) else {
            continue;
        };
        let new = CandidateFunction { item_id: func.id(), rank: rank(func), is_ambiguous: false };
        let value = overload_sets.entry(generated_function.id.clone()).or_insert(new);
        if value.item_id == new.item_id {
            continue;
        }
        if new.rank > value.rank {
            *value = new;
        } else if new.rank == value.rank {
            value.is_ambiguous = true;
        }
    }
    overload_sets
        .into_iter()
        .map(
            |(id, canonical)| {
                if canonical.is_ambiguous {
                    (id, None)
                } else {
                    (id, Some(canonical.item_id))
                }
            },
        )
        .collect()
}

pub const CONTAINER_LIFETIME_NAME: &str = "ctnr";

fn has_matching_cc_index(db: &BindingsGenerator, record: &Record, index_type: &RsTypeKind) -> bool {
    record.children().iter().any(|item| {
        if let Item::Func(f) = item
            && let Some(metadata) = f.instance_method_metadata()
            && metadata.is_const()
            && let UnqualifiedIdentifier::Operator(op) = f.cc_name()
            && op.name() == "[]"
        {
            let Ok((mut param_types, return_type)) = rs_type_kinds_for_func(db, f.clone()) else {
                return false;
            };
            let result = api_func_shape(db, f, &mut param_types, &return_type, &Errors::new());
            if let Some(ApiFuncShape {
                impl_kind:
                    ImplKind::Trait {
                        trait_name: TraitName::CcIndex { index_type: const_index_type, .. },
                        ..
                    },
                ..
            }) = result
            {
                return const_index_type.eq_ignoring_lifetimes(index_type, true);
            }
        }
        false
    })
}

/// Generates standard `std::ops::Index` and `std::ops::IndexMut`
/// implementations that forward to the GAT-based `CcIndex` and `CcIndexMut`
/// traits.
pub fn generate_standard_indexing_impl(
    db: &BindingsGenerator,
    func: &Func,
    trait_record: &Record,
    record_name: &Ident,
    unsatisfied_where_clause: &TokenStream,
    trait_name: &TraitName,
) -> Result<TokenStream> {
    Ok(match trait_name {
        TraitName::CcIndex { index_type, output_type } => {
            let is_rvalue = match func.instance_method_metadata() {
                Some(metadata) => metadata.reference() == ReferenceQualification::RValue,
                None => false,
            };
            if is_rvalue {
                quote! {}
            } else {
                let index_type_tokens = index_type.to_token_stream(db);
                let output_type_tokens = output_type.to_token_stream(db);
                let index_lifetimes = unique_lifetimes(core::slice::from_ref(&**index_type), &[]);
                if trait_record.is_unpin() {
                    let impl_generics = format_generic_params(&index_lifetimes, &[]);
                    quote! {
                        impl #impl_generics ::core::ops::Index<#index_type_tokens> for #record_name #unsatisfied_where_clause {
                            type Output = #output_type_tokens;
                            #[inline(always)]
                            fn index(&self, index: #index_type_tokens) -> &Self::Output {
                                ::operator::CcIndex::cc_index(self, index)
                            }
                        }
                    }
                } else {
                    let mut lifetimes = index_lifetimes;
                    if !lifetimes.iter().any(|l| l.0.as_ref() == CONTAINER_LIFETIME_NAME) {
                        lifetimes.push(Lifetime::new(CONTAINER_LIFETIME_NAME));
                    }
                    let impl_generics = format_generic_params(&lifetimes, &[]);
                    quote! {
                        impl #impl_generics ::core::ops::Index<#index_type_tokens> for ::core::pin::Pin<&'ctnr mut #record_name> #unsatisfied_where_clause {
                            type Output = #output_type_tokens;
                            #[inline(always)]
                            fn index(&self, index: #index_type_tokens) -> &Self::Output {
                                ::operator::CcIndex::cc_index(self.as_ref().get_ref(), index)
                            }
                        }
                    }
                }
            }
        }
        TraitName::CcIndexMut { index_type, output_type } => {
            let is_rvalue = match func.instance_method_metadata() {
                Some(metadata) => metadata.reference() == ReferenceQualification::RValue,
                None => false,
            };
            // Extract the unpin status accurately from the core referent, as wrapper references
            // (e.g. RsTypeKind::Reference) are inherently `Unpin` conceptually, while the payload
            // mapping must reflect the actual C++ type's pinned constraints.
            let is_item_unpin = match output_type.as_ref() {
                RsTypeKind::Reference { referent, .. } => referent.is_unpin(),
                RsTypeKind::RvalueReference { referent, .. } => referent.is_unpin(),
                _ => output_type.is_unpin(),
            };
            if is_rvalue || !is_item_unpin || !has_matching_cc_index(db, trait_record, index_type) {
                quote! {}
            } else {
                let index_type_tokens = index_type.to_token_stream(db);
                let index_lifetimes = unique_lifetimes(core::slice::from_ref(&**index_type), &[]);
                if trait_record.is_unpin() {
                    let impl_generics = format_generic_params(&index_lifetimes, &[]);
                    quote! {
                        impl #impl_generics ::core::ops::IndexMut<#index_type_tokens> for #record_name #unsatisfied_where_clause {
                            #[inline(always)]
                            fn index_mut(&mut self, index: #index_type_tokens) -> &mut Self::Output {
                                ::operator::CcIndexMut::cc_index_mut(::core::pin::Pin::new(self), index)
                            }
                        }
                    }
                } else {
                    let mut lifetimes = index_lifetimes;
                    if !lifetimes.iter().any(|l| l.0.as_ref() == CONTAINER_LIFETIME_NAME) {
                        lifetimes.push(Lifetime::new(CONTAINER_LIFETIME_NAME));
                    }
                    let impl_generics = format_generic_params(&lifetimes, &[]);
                    quote! {
                        impl #impl_generics ::core::ops::IndexMut<#index_type_tokens> for ::core::pin::Pin<&'ctnr mut #record_name> #unsatisfied_where_clause {
                            #[inline(always)]
                            fn index_mut(&mut self, index: #index_type_tokens) -> &mut Self::Output {
                                ::operator::CcIndexMut::cc_index_mut(self.as_mut(), index)
                            }
                        }
                    }
                }
            }
        }
        _ => quote! {},
    })
}

/// Adjusts the function signature for indexing traits (CcIndex/CcIndexMut).
///
/// `func` must already have default lifetimes filled in (see
/// `lifetime_defaults_transform_func`). This adjusts the lifetimes of the self
/// parameter and the return reference to use the unified container lifetime
/// ('ctnr).
pub fn adjust_signature_for_indexing_traits(
    db: &BindingsGenerator,
    func: &Func,
    return_type: &mut RsTypeKind,
    param_types: &mut [RsTypeKind],
) -> Result<()> {
    let is_rvalue = match func.instance_method_metadata() {
        Some(metadata) => metadata.reference() == ReferenceQualification::RValue,
        None => false,
    };
    if is_rvalue {
        bail!("R-value qualified operator[] is not supported");
    }

    let rs_return_type = db.rs_type_kind(func.return_type().clone()).ok();

    if let Some(rs_return_type) = rs_return_type {
        let rs_return_type = match rs_return_type {
            RsTypeKind::Pointer { pointee, mutability, .. } => RsTypeKind::Reference {
                referent: pointee.clone(),
                mutability,
                lifetime: Lifetime::new(CONTAINER_LIFETIME_NAME),
                is_cref: false,
            },
            _ => rs_return_type,
        };
        *return_type = rs_return_type;
    }

    if let Some(RsTypeKind::Reference { lifetime, .. }) = param_types.first_mut() {
        *lifetime = Lifetime::new(CONTAINER_LIFETIME_NAME);
    }

    Ok(())
}

/// This is an implementation of a method of `BindingsGenerator<'db>` - for more
/// information please see the corresponding doc comment in `db.rs`.
pub fn mangled_name_counts(db: &BindingsGenerator<'_>) -> HashMap<Rc<str>, usize> {
    db.ir().functions().map(|f| Rc::from(f.mangled_name())).counts()
}

/// If `arg_this` is the `__this` receiver of an inherited instance method, returns the expression
/// upcasting it from `derived_record` to its base record; otherwise returns `None`.
fn maybe_upcast_this_to_base(
    func: &Func,
    impl_kind: &ImplKind,
    derived_record: Option<&Record>,
    param_types: &[RsTypeKind],
    arg_this: &TokenStream,
) -> Option<TokenStream> {
    let derived_record = derived_record?;
    if func.cc_name().is_constructor() || !func.is_instance_method() {
        return None;
    }
    let (ImplKind::Struct { record, .. } | ImplKind::Trait { record, .. }) = impl_kind else {
        return None;
    };
    let this_param_type = param_types.first()?;
    if arg_this.to_string() != "__this" {
        return None;
    }
    if !this_param_type.is_pointer() {
        return Some(quote! { oops::Upcast::<_>::upcast(#arg_this) });
    }
    assert!(
        impl_kind.is_unsafe() || func.safety_annotation() == SafetyAnnotation::DisableUnsafe,
        "raw-pointer `this` upcast requires an `unsafe fn` or `CRUBIT_UNSAFE_MARK_SAFE`: {func:?}",
    );
    // SAFETY: `func` is an instance method (not a constructor) whose `this` is a raw pointer,
    // so the generated method is an `unsafe fn` (unless the C++ function is annotated
    // `CRUBIT_UNSAFE_MARK_SAFE`, which asserts the same thing) whose `# Safety` section
    // requires the caller to pass a valid pointer to an initialized `Derived`. That
    // satisfies the safety contract of `raw_upcast` / `virtual_upcast`.
    let use_virtual_upcast = derived_record
        .unambiguous_public_bases()
        .iter()
        .any(|x| x.base_record_id() == record.id() && x.offset().is_none());
    if use_virtual_upcast {
        Some(quote! { unsafe { oops::VirtualUpcast::<_>::virtual_upcast(#arg_this) } })
    } else {
        Some(quote! { unsafe { oops::RawUpcast::<_>::raw_upcast(#arg_this) } })
    }
}

fn upcast_self_to_base(
    record: &Record,
    derived_record: &Record,
    self_param_type: &RsTypeKind,
) -> Result<TokenStream> {
    let RsTypeKind::Reference { mutability, referent, .. } = self_param_type else {
        bail!("Expected reference type for `self` parameter of method");
    };
    let use_virtual_upcast = derived_record
        .unambiguous_public_bases()
        .iter()
        .any(|x| x.base_record_id() == record.id() && x.offset().is_none());
    let is_item_unpin = match referent.as_ref() {
        RsTypeKind::Record { record, .. } => record.is_unpin(),
        _ => true,
    };
    let is_mut = mutability == &Mutability::Mut;
    Ok(match (is_mut, is_item_unpin, use_virtual_upcast) {
        (true, false, true) => {
            // SAFETY: Calling `get_unchecked_mut` on `self` is safe, as `virtual_upcast` does not
            // move or copy the underlying object to a different memory address.
            // Calling `virtual_upcast` on `self` is safe, as `self` is a valid reference to
            // `Derived`, and dereferenced to a `Derived` object.
            // Dereferencing the returned pointer is safe, as it is a valid, properly aligned, and
            // initialized pointer to the `base` subobject with the same lifetime as `self`.
            // `Pin::new_unchecked` is safe because the underlying object `self` was already pinned.
            quote! {
                unsafe { ::core::pin::Pin::new_unchecked(&mut *oops::VirtualUpcast::<_>::virtual_upcast(self.get_unchecked_mut() as *mut _)) }
            }
        }
        (true, false, false) => {
            // SAFETY: Calling `get_unchecked_mut` on `self` is safe, as `raw_upcast` does not move
            // or copy the underlying object to a different memory address.
            // Calling `raw_upcast` on `self` is safe, as `self` is a valid reference to `Derived`,
            // and dereferenced to a `Derived` object.
            // Dereferencing the returned pointer is safe, as it is a valid, properly aligned, and
            // initialized pointer to the `base` subobject with the same lifetime as `self`.
            // `Pin::new_unchecked` is safe because the underlying object `self` was already pinned.
            quote! {
                unsafe { ::core::pin::Pin::new_unchecked(&mut *oops::RawUpcast::<_>::raw_upcast(self.get_unchecked_mut() as *mut _)) }
            }
        }
        (true, true, true) => {
            // SAFETY: Calling `virtual_upcast` on `self` is safe, as `self` is a valid reference to
            // `Derived`, and dereferenced to a `Derived` object.
            // Dereferencing the returned pointer from `virtual_upcast` is safe, as it is a valid,
            // properly aligned, and initialized pointer to the `base` subobject with the same
            // lifetime as `self`.
            quote! {
                unsafe { &mut *oops::VirtualUpcast::<_>::virtual_upcast(self as *mut _) }
            }
        }
        (true, true, false) => {
            // SAFETY: Calling `raw_upcast` on `self` is safe, as `self` is a valid reference to
            // `Derived`, and dereferenced to a `Derived` object.
            // Dereferencing the returned pointer from `raw_upcast` is safe, as it is a valid,
            // properly aligned, and initialized pointer to the `base` subobject with the same
            // lifetime as `self`.
            quote! {
                unsafe { &mut *oops::RawUpcast::<_>::raw_upcast(self as *mut _) }
            }
        }
        (false, _, true) => {
            // SAFETY: Calling `virtual_upcast` on `self` is safe, as `self` is a valid reference to
            // `Derived`, and dereferenced to a `Derived` object.
            // Dereferencing the returned pointer from `virtual_upcast` is safe, as it is a valid,
            // properly aligned, and initialized pointer to the `base` subobject with the same
            // lifetime as `self`.
            quote! {
                unsafe { & *oops::VirtualUpcast::<_>::virtual_upcast(self as *const _) }
            }
        }
        (false, _, false) => {
            quote! {
                oops::Upcast::<_>::upcast(self)
            }
        }
    })
}
