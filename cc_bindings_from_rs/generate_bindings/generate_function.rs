// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#![feature(cfg_accessible)]
#![feature(rustc_private)]
#![feature(stmt_expr_attributes)]
#![feature(proc_macro_hygiene)]

#[rustversion::since(2026-09-27)]
extern crate rustc_attr_ir;
extern crate rustc_hir;
extern crate rustc_middle;
extern crate rustc_span;
use arc_anyhow::{Context, Result};
use code_gen_utils::{expect_format_cc_ident, make_rs_ident, CcInclude};
use crubit_abi_type::{CrubitAbiTypeToCppExprTokens, CrubitAbiTypeToCppTokens};
use database::code_snippet::{ApiSnippets, CcPrerequisites, CcSnippet, CcSnippets, RsSnippet};
use database::{
    ty_kind, AdtCategory, BindingsGenerator, GenericArgs, StaticMethodMode, TypeLocation,
};
use error_report::{anyhow, bail};
use format_type::CcType;
use format_type::{
    check_fn_sig, cpp_layout_equivalent_type, format_cc_ident, format_param_types_for_cc_api,
    format_region_as_cc_lifetime, format_top_level_ns_for_crate, has_elided_region,
    is_bridged_type, is_thunk_required, region_is_elided, should_wrap_in_movable, BridgedType,
    CallableInfo, CallableKind, CcParamTy,
};
use generate_comment::{
    capture_for_kythe, generate_deprecated_tag, generate_doc_comment, must_use_attr_of,
};
use generate_function_thunk::{
    by_pointer_param_abi, classify_param_abi, classify_value_abi, dyn_erased_future_output_ty,
    fn_arg_idents, format_dyn_erased_future_ty, function_symbol_name, generate_thunk_decl,
    generate_thunk_impl, make_thunk_name, returned_callable_passes_by_value, ByPointerParamAbi,
    ParamAbi, ThunkKind, ValueAbi,
};
use get_generic_args::GenericClausesExt;
use itertools::Itertools;
use proc_macro2::{Ident, Literal, TokenStream};
use query_compiler::{
    as_ref_or_pinned_ref, get_layout, is_c_abi_compatible_by_value, is_copy,
    liberate_and_deanonymize_late_bound_regions, normalize_ty,
};
use quote::quote;
use rustc_hir::def::DefKind;
use rustc_middle::mir::{self, Mutability};
use rustc_middle::ty::{self, TraitRef, Ty, TyCtxt};
use rustc_span::def_id::DefId;
use rustc_span::symbol::{sym, Symbol};
use std::collections::BTreeSet;

rustversion::select! {
    before(2026-09-27) => {
        use rustc_hir::Attribute;
        use rustc_hir::attrs::AttributeKind;
    }
    _ => {
        use rustc_attr_ir::{Attribute, AttributeKind};
    }
}

#[derive(Debug, Eq, PartialEq)]
enum FunctionKind<'tcx> {
    /// Free function (i.e. not a method).
    Free,

    /// Non-method associated function (i.e. the first parameter is not named `self`).
    AssociatedFn { self_ty: Ty<'tcx> },

    /// Instance method taking `self` by value (i.e. `self: Self`).
    MethodTakingSelfByValue { self_ty: Ty<'tcx> },

    /// Instance method taking `self` by reference (i.e. `&self` or `&mut
    /// self`).
    ///
    /// This also covers methods from an `impl Trait for &T` block: their `Self` type *is* the
    /// reference, so a by-value `self` is still a by-reference receiver. In that case `self_ty`
    /// is the referent `T` (the ADT the C++ method is generated on), not `&T`.
    MethodTakingSelfByRef { self_ty: Ty<'tcx> },
}

impl<'tcx> FunctionKind<'tcx> {
    /// Whether the function takes `self` as a parameter.
    /// Note that this is distinct from whether `self_ty` is present.
    fn has_self_param(&self) -> bool {
        use FunctionKind::*;
        match self {
            MethodTakingSelfByValue { .. } | MethodTakingSelfByRef { .. } => true,
            Free | AssociatedFn { .. } => false,
        }
    }

    /// `Self` type (present both for static and instance methods).
    fn self_ty(&self) -> Option<Ty<'tcx>> {
        match self {
            FunctionKind::AssociatedFn { self_ty }
            | FunctionKind::MethodTakingSelfByValue { self_ty }
            | FunctionKind::MethodTakingSelfByRef { self_ty } => Some(*self_ty),
            FunctionKind::Free => None,
        }
    }
}

fn thunk_name<'tcx>(
    db: &BindingsGenerator<'tcx>,
    def_id: DefId,
    export_name: Option<Symbol>,
    needs_thunk: bool,
    generic_args: GenericArgs<'tcx>,
) -> String {
    if needs_thunk {
        make_thunk_name(db, ThunkKind::Function { def_id, export_name, substs: generic_args })
    } else {
        function_symbol_name(db, def_id, export_name, generic_args)
    }
}

/// Returns a vector of identifiers `{prefix}_{i}` for `i` in `[0, n)`.
fn ident_for_each(prefix: &str, n: usize) -> Vec<Ident> {
    (0..n).map(|i| expect_format_cc_ident(&format!("{prefix}_{i}"))).collect()
}

/// Returns a `static_assert` verifying that a `cpp_layout_equivalent` type has the same size and
/// alignment in C++ as in Rust.
pub fn check_cpp_layout_equivalent_type_layout<'tcx>(
    db: &BindingsGenerator<'tcx>,
    ty: Ty<'tcx>,
) -> Result<CcSnippet<'tcx>> {
    let layout = get_layout(db.tcx(), ty)?;
    let size = Literal::u64_unsuffixed(layout.size().bytes());
    let align = Literal::u64_unsuffixed(layout.align().bytes());
    let mut prereqs = CcPrerequisites::default();
    let cpp_type_tokens = db.format_ty_for_cc(ty, TypeLocation::Other)?.into_tokens(&mut prereqs);
    let tokens = quote! {
        static_assert(
            sizeof(#cpp_type_tokens) == #size && alignof(#cpp_type_tokens) == #align,
            "Verify that C++ layout-equivalent type has the same size and alignment as the Rust type");
    };
    Ok(CcSnippet { tokens, prereqs })
}

/// Converts a C++ value to a C-ABI-compatible type.
///
/// * `db` - the bindings generator
/// * `cc_ident` - the name of the C++ lvalue.
/// * `ty` - the Rust type of the parameter
/// * `includes` - an output parameter used to store the set of C++ includes required
/// * `statements` - an output parameter used to store the C++ statements performing the conversion
///
/// Returns a `TokenStream` containing an expression that evaluates to the
/// C-ABI-compatible version of the type.
pub fn cc_param_to_c_abi<'tcx>(
    db: &BindingsGenerator<'tcx>,
    cc_ident: Ident,
    ty: Ty<'tcx>,
    passes_cpp_this: bool,
    includes: &mut BTreeSet<CcInclude>,
    statements: &mut TokenStream,
) -> Result<TokenStream> {
    let typing_env = ty::TypingEnv::fully_monomorphized();
    Ok(match classify_param_abi(db, ty)? {
        ParamAbi::Callable(info) => {
            return cc_callable_param_to_c_abi(db, cc_ident, ty, &info, includes, statements);
        }
        ParamAbi::Value(ValueAbi::Bridged(bridged_type)) => match bridged_type {
            BridgedType::ExternCFuncConverters { cpp_type, .. } => {
                if let CcType::Pointer(_) = cpp_type {
                    quote! { #cc_ident }
                } else if !ty.needs_drop(db.tcx(), typing_env) {
                    quote! { & #cc_ident }
                } else {
                    includes.insert(db.support_header("internal/slot.h"));
                    let slot_name = expect_format_cc_ident(&format!("{cc_ident}_slot"));
                    statements.extend(quote! {
                        crubit::Slot #slot_name((::std::move(#cc_ident)));
                    });
                    quote! { #slot_name.Get() }
                }
            }
            BridgedType::Option(crubit_abi_type) => {
                // We're the library, and are about to send it over to Rust.
                // We need to encode it into a buffer, then send that over.
                includes.insert(db.support_header("bridge.h"));
                includes.insert(code_gen_utils::CcInclude::utility());
                let crubit_abi_type_tokens = CrubitAbiTypeToCppTokens(crubit_abi_type);
                let crubit_abi_type_expr = CrubitAbiTypeToCppExprTokens(crubit_abi_type);

                let buffer_name = expect_format_cc_ident(&format!("{cc_ident}_buffer"));
                // Create a buffer, encode it into the buffer, and then make the buffer be
                // what we sent to Rust across the C ABI.
                statements.extend(quote! {
                    unsigned char #buffer_name[#crubit_abi_type_tokens::kSize];
                    ::crubit::internal::Encode<#crubit_abi_type_tokens>(#crubit_abi_type_expr, #buffer_name, ::std::move(#cc_ident));
                });
                quote! { #buffer_name }
            }
        },
        ParamAbi::Value(ValueAbi::ByValue) => {
            if matches!(db.classify_ty(ty).adt_category(), Some(AdtCategory::CtorWrapper { .. })) {
                includes.insert(code_gen_utils::CcInclude::utility());
                quote! { ::std::move(#cc_ident) }
            } else {
                quote! { #cc_ident }
            }
        }
        ParamAbi::Value(ValueAbi::LegacyTuple(tuple_tys)) => {
            let n = tuple_tys.len();
            let c_abi_names = ident_for_each(&format!("{cc_ident}_cabi"), n);

            // Create a statement defining a local for the C ABI representation of each tuple
            // element. This is necessary in order to ensure that we have a
            // non-temporary value to point to in the `result_name` array below.
            //
            // Locals of unknown type use `auto&&` in order to avoid changing the type of the
            // expression.
            for (i, c_abi_name) in c_abi_names.iter().enumerate() {
                let tuple_element_name = expect_format_cc_ident(&format!("{cc_ident}_{i}"));
                // Needed to avoid `proc_macro2` interpolating `1usize` instead of `1`.
                let i_literal = Literal::usize_unsuffixed(i);
                statements.extend(quote! {
                    auto&& #tuple_element_name = ::std::get<#i_literal>(#cc_ident);
                });
                let converted_value = cc_param_to_c_abi(
                    db,
                    tuple_element_name.clone(),
                    tuple_tys[i],
                    /* passes_cpp_this= */ false,
                    includes,
                    statements,
                )?;
                if db.classify_ty(tuple_tys[i]).is_tuple() {
                    // Elements which are arrays must be referenced again in order
                    // to properly convert them to pointers.
                    //
                    // Note that `converted_value` here is a `result_name` array lvalue,
                    // never a temporary, so it's fine to take its address in the RHS.
                    statements.extend(quote! {
                        auto* #c_abi_name = &#converted_value;
                    });
                } else {
                    statements.extend(quote! {
                        auto&& #c_abi_name = #converted_value;
                    });
                }
            }
            let result_name = expect_format_cc_ident(&format!("{cc_ident}_cabi"));
            statements.extend(quote! {
                void* #result_name[] = { #(&#c_abi_names),* };
            });
            quote! {
                #result_name
            }
        }
        ParamAbi::Value(ValueAbi::Array | ValueAbi::ByPointer) => {
            if let Some((CcType::Other(_), _)) = cpp_layout_equivalent_type(db, ty)? {
                let snippet = check_cpp_layout_equivalent_type_layout(db, ty)?;
                includes.extend(snippet.prereqs.includes);
                statements.extend(snippet.tokens);
            }
            match by_pointer_param_abi(db, ty, passes_cpp_this) {
                ByPointerParamAbi::RawPtr => {
                    // C++ passes `this` directly without copying or moving into a `crubit::Slot`,
                    // and the Rust thunk takes `*mut T` + `.read()`.
                    quote! { & #cc_ident }
                }
                ByPointerParamAbi::ByPtr => {
                    if (ty.ty_adt_def().is_some()
                        || ty.is_array()
                        || matches!(ty_kind(ty), ty::TyKind::Tuple(_)))
                        && !db.is_cpp_move_constructible(ty)
                    {
                        // The parameter is an `rs::Movable` (see `format_ty_for_cc`).
                        includes.insert(db.support_header("internal/slot.h"));
                        let slot_name = &expect_format_cc_ident(&format!("{cc_ident}_slot"));
                        let CcSnippet { tokens: cc_type, prereqs: ty_prereqs } =
                            db.format_ty_for_cc(ty, TypeLocation::Other)?;
                        includes.extend(ty_prereqs.includes.iter().cloned());
                        statements.extend(quote! {
                            crubit::Slot<#cc_type> #slot_name;
                            ::std::move(#cc_ident).MoveToSlot(#slot_name);
                        });
                        quote! { #slot_name.Get() }
                    } else if !ty.needs_drop(db.tcx(), typing_env) {
                        // As an optimization, if the type is trivially destructible, we don't
                        // need to move it to a new NoDestructor location. We can directly copy the
                        // bytes.
                        quote! { & #cc_ident }
                    } else {
                        // The implementation will copy the bytes, we just need to leave the variable
                        // behind in a valid moved-from state.
                        // TODO(jeanpierreda): Ideally, the Rust code should C++-move instead of memcpy,
                        // allowing us to avoid one extra memcpy: we could move it directly into its
                        // target location, instead of moving to a temporary that we memcpy to its
                        // target location.
                        includes.insert(db.support_header("internal/slot.h"));
                        let slot_name = &expect_format_cc_ident(&format!("{cc_ident}_slot"));
                        statements.extend(quote! {
                            crubit::Slot #slot_name((::std::move(#cc_ident)));
                        });
                        quote! { #slot_name.Get() }
                    }
                }
            }
        }
    })
}

/// Returns a `TokenStream` containing an expression that evaluates to the
/// C-ABI-compatible version of a callable parameter.
fn cc_callable_param_to_c_abi<'tcx>(
    db: &BindingsGenerator<'tcx>,
    cc_ident: Ident,
    ty: Ty<'tcx>,
    info: &CallableInfo<'tcx>,
    includes: &mut BTreeSet<CcInclude>,
    statements: &mut TokenStream,
) -> Result<TokenStream> {
    let is_ret_unit = info.return_ty.is_unit();
    let is_ret_compat = is_c_abi_compatible_by_value(db, info.return_ty);
    let all_params_compat =
        info.param_tys.iter().all(|&p_ty| is_c_abi_compatible_by_value(db, p_ty));
    let needs_trampoline = !is_ret_compat || !all_params_compat;

    if !needs_trampoline {
        return Ok(if info.kind.is_owning() {
            includes.insert(db.support_header("rs/fn.h"));
            includes.insert(code_gen_utils::CcInclude::utility());
            quote! { ::std::move(#cc_ident).release_payload() }
        } else {
            includes.insert(db.support_header("rs/fn_ref.h"));
            quote! { #cc_ident.payload() }
        });
    }

    // When parameters or return values are not C-ABI compatible by value, we generate a
    // C++ trampoline lambda that adapts the C++ signature to the C ABI expected by Rust's
    // closure thunk: non-C-ABI parameters are passed as pointers (which we dereference
    // and std::move), and non-C-ABI return values are passed via an out-pointer (which we
    // placement-new into).
    includes.insert(code_gen_utils::CcInclude::utility());
    if !is_ret_compat {
        includes.insert(code_gen_utils::CcInclude::from_path("<new>"));
    }

    let CcSnippet { tokens: fn_type, prereqs: fn_prereqs } = db.format_ty_for_cc(
        ty,
        TypeLocation::FnParam { is_self_param: false, elided_is_output: false },
    )?;
    includes.extend(fn_prereqs.includes.iter().cloned());

    let CcSnippet { tokens: ret_cc_type, prereqs } =
        db.format_ty_for_cc(info.return_ty, TypeLocation::ClosureReturn)?;
    includes.extend(prereqs.includes.iter().cloned());

    let mut invoker_params = vec![quote! { void* __data }];
    let mut fn_call_args = Vec::new();

    for (i, &p_ty) in info.param_tys.iter().enumerate() {
        let arg_name = expect_format_cc_ident(&format!("__arg_{i}"));
        let CcSnippet { tokens: p_cc_tok, prereqs } =
            db.format_ty_for_cc(p_ty, TypeLocation::Other)?;
        includes.extend(prereqs.includes.iter().cloned());

        if is_c_abi_compatible_by_value(db, p_ty) {
            invoker_params.push(quote! { #p_cc_tok #arg_name });
            fn_call_args.push(quote! { ::std::move(#arg_name) });
        } else {
            includes.insert(db.support_header("internal/slot.h"));
            invoker_params.push(quote! { #p_cc_tok* #arg_name });
            fn_call_args.push(quote! { ::crubit::UnsafeTakeValue(#arg_name) });
        }
    }

    let fn_invocation = match info.kind {
        CallableKind::FnOnceBox => {
            quote! { ::std::move(*reinterpret_cast<#fn_type*>(__data))(#( #fn_call_args ),*) }
        }
        CallableKind::FnBox
        | CallableKind::FnMutBox
        | CallableKind::FnRef
        | CallableKind::FnMutRef => {
            quote! { (*reinterpret_cast<#fn_type*>(__data))(#( #fn_call_args ),*) }
        }
    };

    let (trampoline_ret_ty, invoke_stmt) = if is_ret_compat {
        (
            ret_cc_type,
            if is_ret_unit {
                quote! { #fn_invocation; }
            } else {
                quote! { return #fn_invocation; }
            },
        )
    } else {
        invoker_params.push(quote! { void* __ret_ptr });
        (&db.tokens().void, quote! { new (__ret_ptr) #ret_cc_type(#fn_invocation); })
    };

    let invoker_name = expect_format_cc_ident(&format!("__{cc_ident}_invoker"));
    let payload_name = expect_format_cc_ident(&format!("__{cc_ident}_payload"));

    if info.kind.is_owning() {
        includes.insert(db.support_header("rs/fn.h"));
        let heap_fn_name = expect_format_cc_ident(&format!("__{cc_ident}_heap_fn"));
        let destroyer_name = expect_format_cc_ident(&format!("__{cc_ident}_destroyer"));

        statements.extend(quote! {
            auto* #heap_fn_name = new #fn_type(::std::move(#cc_ident));
            auto #invoker_name = [](#( #invoker_params ),*) -> #trampoline_ret_ty {
                #invoke_stmt
            };
            auto #destroyer_name = [](void* __data) noexcept {
                delete reinterpret_cast<#fn_type*>(__data);
            };
            ::rs::internal::FnPayload #payload_name{
                #heap_fn_name,
                reinterpret_cast<void (*)()>(+#invoker_name),
                +#destroyer_name,
            };
        });
    } else {
        includes.insert(db.support_header("rs/fn_ref.h"));

        statements.extend(quote! {
            auto #invoker_name = [](#( #invoker_params ),*) -> #trampoline_ret_ty {
                #invoke_stmt
            };
            ::rs::internal::FnRefPayload #payload_name{
                const_cast<void*>(reinterpret_cast<const void*>(&#cc_ident)),
                reinterpret_cast<void (*)()>(+#invoker_name),
            };
        });
    }

    Ok(quote! { #payload_name })
}

struct ReturnConversion {
    /// The name of a variable holding a pointer to storage of the C-ABI-compatible version of
    /// the return type.
    storage_name: Ident,
    /// An expression that unpacks the return value from the storage location.
    unpack_expr: TokenStream,
}

fn cc_return_value_from_c_abi<'tcx>(
    db: &BindingsGenerator<'tcx>,
    ident: Ident,
    ty: Ty<'tcx>,
    prereqs: &mut CcPrerequisites<'tcx>,
    storage_statements: &mut TokenStream,
    location: TypeLocation,
) -> Result<ReturnConversion> {
    let storage_name = &expect_format_cc_ident(&format!("__{ident}_storage"));
    match classify_value_abi(db, ty, /* is_constructor= */ false)? {
        ValueAbi::Bridged(bridged_type) => match bridged_type {
            BridgedType::ExternCFuncConverters { .. } => {
                let cpp_type =
                    db.format_ty_for_cc(ty, TypeLocation::FnReturn)?.into_tokens(prereqs);
                prereqs.includes.insert(CcInclude::utility()); // for `std::move`
                prereqs.includes.insert(db.support_header("internal/slot.h"));
                let local_name = expect_format_cc_ident(&format!("__{ident}_ret_val_holder"));
                storage_statements.extend(quote! {
                    crubit::Slot<#cpp_type> #local_name;
                    auto* #storage_name = #local_name.Get();
                });
                Ok(ReturnConversion {
                    storage_name: storage_name.clone(),
                    unpack_expr: quote! {
                        ::std::move(#local_name).AssumeInitAndTakeValue()
                    },
                })
            }
            BridgedType::Option(crubit_abi_type) => {
                // make the buffer space for it, then decode the buffer into a value
                // ::crubit::internal::Decode<T>(buffer);
                prereqs.includes.insert(db.support_header("bridge.h"));
                let crubit_abi_type_tokens = CrubitAbiTypeToCppTokens(crubit_abi_type);
                let crubit_abi_type_expr = CrubitAbiTypeToCppExprTokens(crubit_abi_type);
                storage_statements.extend(quote! {
                    unsigned char #storage_name[#crubit_abi_type_tokens::kSize];
                });
                Ok(ReturnConversion {
                    storage_name: storage_name.clone(),
                    unpack_expr: quote! {
                        ::crubit::internal::Decode<#crubit_abi_type_tokens>(#crubit_abi_type_expr, #storage_name)
                    },
                })
            }
        },
        ValueAbi::ByValue => {
            let cc_type = db.format_ty_for_cc(ty, TypeLocation::Other)?.into_tokens(prereqs);
            let local_name = &expect_format_cc_ident(&format!("__{ident}_ret_val_holder"));
            storage_statements.extend(quote! {
                #cc_type #local_name;
                #cc_type* #storage_name = &#local_name;
            });
            Ok(ReturnConversion {
                storage_name: storage_name.clone(),
                unpack_expr: quote! { *#storage_name },
            })
        }
        ValueAbi::LegacyTuple(tuple_tys) => {
            let n = tuple_tys.len();
            let mut storage_names = Vec::with_capacity(n);
            let mut unpack_exprs = Vec::with_capacity(n);
            for i in 0..n {
                let tuple_element_ident = expect_format_cc_ident(&format!("{ident}_{i}"));
                let ReturnConversion {
                    storage_name: element_storage_name,
                    unpack_expr: element_unpack_expr,
                } = cc_return_value_from_c_abi(
                    db,
                    tuple_element_ident,
                    tuple_tys[i],
                    prereqs,
                    storage_statements,
                    TypeLocation::NestedBridgeable,
                )?;
                storage_names.push(element_storage_name);
                unpack_exprs.push(element_unpack_expr);
            }
            storage_statements.extend(quote! {
                void* #storage_name[] = { #(#storage_names),* };
            });
            Ok(ReturnConversion {
                storage_name: storage_name.clone(),
                unpack_expr: quote! { ::std::make_tuple(#(#unpack_exprs),*) },
            })
        }
        ValueAbi::Array | ValueAbi::ByPointer => {
            if let Some((CcType::Other(_), _)) = cpp_layout_equivalent_type(db, ty)? {
                let snippet = check_cpp_layout_equivalent_type_layout(db, ty)?;
                storage_statements.extend(snippet.into_tokens(prereqs));
            }
            let local_name = expect_format_cc_ident(&format!("__{ident}_ret_val_holder"));
            let cc_type = db.format_ty_for_cc(ty, TypeLocation::Other)?.into_tokens(prereqs);
            storage_statements.extend(quote! {
                crubit::Slot<#cc_type> #local_name;
                auto* #storage_name = #local_name.Get();
            });
            prereqs.includes.insert(CcInclude::utility()); // for `std::move`
            prereqs.includes.insert(db.support_header("internal/slot.h"));
            // Non-C++-movable ADTs (including `rs_std` template specializations) nested in a
            // compound return value (e.g. a `std::tuple` element) are always wrapped in
            // `::rs::Movable`; top-level ones only under the `movable_return_values` feature.
            let wrap_in_movable = should_wrap_in_movable(db, ty, location);
            let unpack_expr = if wrap_in_movable {
                prereqs.includes.insert(db.support_header("movable.h"));
                quote! {
                    ::rs::Movable<#cc_type>::TakeFromSlot(::std::move(#local_name))
                }
            } else {
                quote! {
                    ::std::move(#local_name).AssumeInitAndTakeValue()
                }
            };
            Ok(ReturnConversion { storage_name: storage_name.clone(), unpack_expr })
        }
    }
}

/// Generates the C++ statements that invoke `qualifier::thunk_name` via `::crubit::ReturnVia` for a
/// thunk returning `ty` through a single out-pointer (`ValueAbi::Array` or `ValueAbi::ByPointer`).
fn generate_return_via_call<'tcx>(
    db: &BindingsGenerator<'tcx>,
    ty: Ty<'tcx>,
    leading_template_arg: CcSnippet<'tcx>,
    qualifier: &TokenStream,
    thunk_name: &Ident,
    thunk_args: &[TokenStream],
) -> Result<CcSnippet<'tcx>> {
    let mut prereqs = CcPrerequisites::default();
    let mut tokens = TokenStream::new();
    if let Some((CcType::Other(_), _)) = cpp_layout_equivalent_type(db, ty)? {
        let snippet = check_cpp_layout_equivalent_type_layout(db, ty)?;
        tokens.extend(snippet.into_tokens(&mut prereqs));
    }
    prereqs.includes.insert(db.support_header("internal/slot.h"));
    let leading_arg = leading_template_arg.into_tokens(&mut prereqs);
    let leading_arg = if leading_arg.is_empty() {
        quote! {}
    } else {
        quote! { #leading_arg, }
    };
    // Pass the thunk as a function-reference non-type template argument (`auto&`) rather than a
    // function pointer parameter so Clang emits a direct call without `-fsanitize=cfi-icall`
    // checks across the C++/Rust FFI boundary.
    tokens.extend(quote! {
        return ::crubit::ReturnVia<#leading_arg #qualifier::#thunk_name>(#( #thunk_args ),*);
    });
    Ok(CcSnippet { prereqs, tokens })
}

/// Returns the kind of a function (free, method, etc.) or an error if the self type is unsupported.
fn function_kind<'tcx>(
    tcx: TyCtxt<'tcx>,
    def_id: DefId,
    sig: &ty::FnSig<'tcx>,
    generic_args: GenericArgs<'tcx>,
) -> Result<FunctionKind<'tcx>> {
    match tcx.def_kind(def_id) {
        DefKind::Fn => Ok(FunctionKind::Free),
        DefKind::AssocFn => {
            // The type the enclosing `impl` block is for. For `impl Trait for &T` this is `&T`.
            let impl_self_ty = self_ty_of_method(tcx, def_id, generic_args);
            // There is no C++ class for `&T`, so bind such items to the referent `T` instead.
            let self_ty = match ty_kind(impl_self_ty) {
                ty::TyKind::Ref(_, referent_ty, _) => referent_ty,
                _ => impl_self_ty,
            };
            if !tcx.associated_item(def_id).is_method() {
                return Ok(FunctionKind::AssociatedFn { self_ty });
            }
            let param_types = sig.inputs();
            if param_types[0] == self_ty {
                return Ok(FunctionKind::MethodTakingSelfByValue { self_ty });
            }
            match ty_kind(param_types[0]) {
                ty::TyKind::Ref(_, referent_ty, _) if referent_ty == self_ty => {
                    Ok(FunctionKind::MethodTakingSelfByRef { self_ty })
                }
                _ => bail!("Unsupported `self` type `{}`", param_types[0]),
            }
        }
        DefKind::Ctor { .. } => Ok(FunctionKind::AssociatedFn { self_ty: sig.output() }),
        other => panic!("Unexpected HIR node kind: {other:?}"),
    }
}

fn self_ty_of_method<'tcx>(
    tcx: TyCtxt<'tcx>,
    def_id: DefId,
    generic_args: GenericArgs<'tcx>,
) -> Ty<'tcx> {
    let impl_id = tcx.impl_of_assoc(def_id);

    let impl_id = impl_id.expect("`def_id` is not a method or an associated function");

    let impl_generics = tcx.generics_of(impl_id);
    let num_impl_params = impl_generics.count();
    let impl_args = tcx.mk_args(&generic_args.as_slice()[..num_impl_params]);

    normalize_ty(tcx, tcx.param_env(impl_id), tcx.type_of(impl_id).instantiate(tcx, impl_args))
}

fn export_name_and_no_mangle_attrs_of<'tcx>(
    tcx: TyCtxt<'tcx>,
    def_id: DefId,
) -> (Option<Symbol>, bool) {
    let mut export_name: Option<Symbol> = None;
    let mut no_mangle = false;
    #[allow(deprecated)]
    for attr in tcx.get_all_attrs(def_id) {
        match attr {
            Attribute::Parsed(AttributeKind::ExportName { name, .. }) => {
                export_name = Some(*name);
            }
            Attribute::Parsed(AttributeKind::NoMangle(..)) => {
                no_mangle = true;
            }
            _ => {}
        }
    }
    (export_name, no_mangle)
}

pub struct Param<'db, 'tcx> {
    pub cc_name: Ident,
    pub cpp_type: CcParamTy<'db, 'tcx>,
    pub ty: Ty<'tcx>,
}

fn can_shared_refs_to_ty_alias_mut_refs<'tcx>(tcx: TyCtxt<'tcx>, target_ty: Ty<'tcx>) -> bool {
    let is_zero_sized =
        query_compiler::get_layout(tcx, target_ty).map(|layout| layout.is_zst()).unwrap_or(false);
    if is_zero_sized {
        return true;
    }

    // Shared references to types which contain `UnsafeCell` may alias with mutable references.
    if !target_ty.is_freeze(tcx, ty::TypingEnv::fully_monomorphized()) {
        return true;
    }

    false
}

#[derive(Default)]
struct RefsToCheckForAliasing<'a, 'db, 'tcx> {
    mutable: Vec<&'a Param<'db, 'tcx>>,
    shared: Vec<&'a Param<'db, 'tcx>>,
}

/// Returns function parameters which need to be checked for possible illegal mutable aliasing.
///
/// Rust does not allow mutable references to alias with other references (shared or mutable).
/// C++ does not have this requirement, so we insert checks in the generated bindings to ensure that
/// this requirement is not violated.
fn refs_to_check_for_aliasing<'tcx, 'db, 'a>(
    db: &BindingsGenerator<'tcx>,
    params: &'a [Param<'db, 'tcx>],
) -> Option<RefsToCheckForAliasing<'a, 'db, 'tcx>> {
    let tcx = db.tcx();
    let mut refs = RefsToCheckForAliasing::default();
    // TODO: b/351876244 - Apply this check to public reference fields of ADTs, not just top-level
    // reference function parameters.
    //
    // TODO: b/351876244 - Apply this check to reference-like types such as
    // `cpp_std::string_view` and `absl::Span`.
    for param in params {
        if matches!(format_type::get_callable_info(tcx, param.ty), Ok(Some(_))) {
            continue;
        }
        if let Some((_region, target_ty, mutability)) = as_ref_or_pinned_ref(db, param.ty) {
            if mutability.is_mut() {
                refs.mutable.push(param);
            } else if !can_shared_refs_to_ty_alias_mut_refs(tcx, target_ty) {
                refs.shared.push(param);
            }
        }
    }
    if refs.mutable.is_empty() || (refs.shared.len() + refs.mutable.len() < 2) {
        return None;
    }
    Some(refs)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Receiver {
    SelfByCopy,
    SelfByRef,
    /// Caller already bound the first parameter variable to `*this` (e.g. `into_iter() &&`).
    PreboundSelfByValue,
}

/// Information about our self parameter from our function signature that we need when generating a
/// thunk for that function.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ThunkSelfParameter {
    pub is_trait_method: bool,
    receiver: Option<Receiver>,
}
impl ThunkSelfParameter {
    pub fn new(has_self: bool, by_copy: bool, is_trait_method: bool) -> Self {
        Self {
            is_trait_method,
            receiver: has_self.then_some({
                if by_copy {
                    Receiver::SelfByCopy
                } else {
                    Receiver::SelfByRef
                }
            }),
        }
    }

    pub fn prebound_cpp_this() -> Self {
        Self { is_trait_method: false, receiver: Some(Receiver::PreboundSelfByValue) }
    }

    // Inherent methods become methods on a class with access to `this` (unlike trait methods), so
    // we handle them specially.
    pub fn is_inherent_self_method(&self) -> bool {
        matches!(self.receiver, Some(Receiver::SelfByCopy | Receiver::SelfByRef))
            && !self.is_trait_method
    }

    /// Whether parameter 0 in the generated C++ wrapper comes from `*this` rather than a
    /// wrapper-owned parameter.
    pub fn passes_cpp_this(&self) -> bool {
        self.receiver.is_some() && !self.is_trait_method
    }

    pub fn takes_self_by_copy(&self) -> bool {
        self.receiver.is_some_and(|receiver| receiver == Receiver::SelfByCopy)
    }
}

/// Generates the wrapping code to call a thunk and return its result.
/// This can be checking parameter invariants or creating a slot to pass as an output pointer.
pub fn generate_thunk_call<'tcx>(
    db: &BindingsGenerator<'tcx>,
    thunk_name: Ident,
    rs_return_type: Ty<'tcx>,
    self_param: ThunkSelfParameter,
    params: &[Param<'_, 'tcx>],
    is_async: bool,
) -> Result<CcSnippet<'tcx>> {
    let mut prereqs = CcPrerequisites::default();
    let mut tokens = TokenStream::new();

    let mut thunk_args = params
        .iter()
        .enumerate()
        .map(|(i, Param { cc_name, ty, .. })| {
            if i == 0 && self_param.is_inherent_self_method() {
                if !self_param.takes_self_by_copy() && !db.is_cpp_move_constructible(*ty) {
                    bail!("Can't pass `self` by value for an unmovable type without a move constructor.");
                }
                if self_param.takes_self_by_copy() {
                    // Self-by-copy methods are `const` qualified. The Rust thunk does not
                    // accept a const pointer, but we can just const_cast since underlying C++
                    // object is not modified: Rust copies the object before passing it into
                    // the by-value method.
                    tokens.extend(quote! {
                        auto& #cc_name = const_cast<
                            ::std::remove_cvref_t<decltype(*this)>&>(*this);
                    });
                } else {
                    tokens.extend(quote! { auto&& #cc_name = *this; });
                }
            }
            cc_param_to_c_abi(
                db,
                cc_name.clone(),
                *ty,
                i == 0 && self_param.passes_cpp_this(),
                &mut prereqs.includes,
                &mut tokens,
            )
        })
        .collect::<Result<Vec<TokenStream>>>()?;

    if let Some(refs_to_check) = refs_to_check_for_aliasing(db, params) {
        let mut_cpp_tys = refs_to_check
            .mutable
            .iter()
            .map(|param| (&param.cpp_type.snippet).into_tokens(&mut prereqs))
            .collect::<Vec<_>>();
        let mut_cpp_names = refs_to_check.mutable.iter().map(|param| &param.cc_name);
        let shared_cpp_tys = refs_to_check
            .shared
            .iter()
            .map(|param| (&param.cpp_type.snippet).into_tokens(&mut prereqs))
            .collect::<Vec<_>>();
        let shared_cpp_names = refs_to_check.shared.iter().map(|param| &param.cc_name);
        prereqs.includes.insert(db.support_header("internal/check_no_mutable_aliasing.h"));
        tokens.extend(quote! {
            __NEWLINE__
            crubit::internal::CheckNoMutableAliasing(
                crubit::internal::AsMutPtrDatas<#( #mut_cpp_tys ),*>( #( #mut_cpp_names ),* ),
                crubit::internal::AsPtrDatas<#( #shared_cpp_tys ),*>(
                    #( #shared_cpp_names ),* )
            );
            __NEWLINE__
        });
    }

    let qualifier = if self_param.is_trait_method {
        // Trait implementations don't live alongside their callsite so we have to be more specific
        // about namespaces when we invoke them.
        let cpp_top_level_ns = format_top_level_ns_for_crate(db, db.source_crate_num())
            .iter()
            .map(|ns| db.format_cc_ident(*ns))
            .collect::<Result<Vec<_>>>()?;
        quote! { #(#cpp_top_level_ns)::* :: __crubit_internal }
    } else {
        quote! { __crubit_internal }
    };

    let return_body = if is_async {
        let future_ty = format_dyn_erased_future_ty(db, rs_return_type, &mut prereqs)?;
        let local_name = expect_format_cc_ident("__return_value_ret_val_holder");
        prereqs.includes.insert(CcInclude::utility()); // for `std::move`
        prereqs.includes.insert(db.support_header("internal/slot.h"));
        thunk_args.push(quote! { #local_name.Get() });
        quote! {
            ::crubit::Slot<#future_ty> #local_name;
            #qualifier::#thunk_name(#( #thunk_args ),*);
            return ::std::move(#local_name).AssumeInitAndTakeValue();
        }
    } else if let Some(info) = format_type::get_callable_info(db.tcx(), rs_return_type)? {
        // The thunk returns the pointer that owns the Rust callable; the `rs::Fn` takes
        // ownership of it.
        let cc_return_type =
            db.format_ty_for_cc(rs_return_type, TypeLocation::FnReturn)?.into_tokens(&mut prereqs);
        // Check that C++ passes each argument and the return value of the callable the way
        // that the Rust invoker expects.
        let mut checked_tys =
            info.param_tys.iter().map(|&param_ty| (param_ty, TypeLocation::Other)).collect_vec();
        if !info.return_ty.is_unit() && !info.return_ty.is_never() {
            checked_tys.push((info.return_ty, TypeLocation::ClosureReturn));
        }
        let mut by_value_checks = quote! {};
        let mut seen_checks = BTreeSet::new();
        for (ty, location) in checked_tys {
            let cc_type = db.format_ty_for_cc(ty, location)?.into_tokens(&mut prereqs);
            let negation = if returned_callable_passes_by_value(db, ty, location)? {
                quote! {}
            } else {
                quote! { ! }
            };
            let check = quote! {
                static_assert(#negation ::rs::internal::kPassedToRustByValue<#cc_type>);
            };
            if seen_checks.insert(check.to_string()) {
                by_value_checks.extend(check);
            }
        }
        quote! {
            #by_value_checks
            return #cc_return_type(::rs::internal::RustCallable{
                #qualifier::#thunk_name(#( #thunk_args ),*)
            });
        }
    } else {
        match classify_value_abi(db, rs_return_type, /* is_constructor= */ false)? {
            ValueAbi::ByValue => {
                // C++ compilers can emit diagnostics if a function marked [[noreturn]] looks like
                // it might return. In this scenario, we just call the (also [[noreturn]]) thunk.
                let return_expr = if rs_return_type.is_never() {
                    quote! {}
                } else {
                    quote! {return}
                };
                quote! {
                    #return_expr #qualifier::#thunk_name(#( #thunk_args ),*);
                }
            }
            ValueAbi::ByPointer => {
                // Omit the explicit `<R>` template argument (or pass only `<::rs::Movable, ...>`
                // when wrapped) so `ReturnVia` deduces `R` from the thunk's out-pointer
                // parameter. That avoids repeating potentially huge C++ return types at every
                // call site and keeps `clang-format` fast on large generated headers.
                let leading_template_arg =
                    if should_wrap_in_movable(db, rs_return_type, TypeLocation::FnReturn) {
                        CcSnippet::with_include(
                            quote! { ::rs::Movable },
                            db.support_header("movable.h"),
                        )
                    } else {
                        CcSnippet::default()
                    };
                generate_return_via_call(
                    db,
                    rs_return_type,
                    leading_template_arg,
                    &qualifier,
                    &thunk_name,
                    &thunk_args,
                )?
                .into_tokens(&mut prereqs)
            }
            ValueAbi::Array => {
                let leading_template_arg =
                    db.format_ty_for_cc(rs_return_type, TypeLocation::FnReturn)?.clone();
                generate_return_via_call(
                    db,
                    rs_return_type,
                    leading_template_arg,
                    &qualifier,
                    &thunk_name,
                    &thunk_args,
                )?
                .into_tokens(&mut prereqs)
            }
            ValueAbi::Bridged(_) | ValueAbi::LegacyTuple(_) => {
                let ReturnConversion { storage_name, unpack_expr } = cc_return_value_from_c_abi(
                    db,
                    expect_format_cc_ident("return_value"),
                    rs_return_type,
                    &mut prereqs,
                    &mut tokens,
                    TypeLocation::FnReturn,
                )?;
                thunk_args.push(quote! { #storage_name });
                // We don't have to worry about the [[noreturn]] situation described above because
                // all [[noreturn]] functions will take that branch.
                quote! {
                    #qualifier::#thunk_name(#( #thunk_args ),*);
                    return #unpack_expr;
                }
            }
        }
    };

    tokens.extend(return_body);
    Ok(CcSnippet { prereqs, tokens })
}

pub fn format_variant_ctor_cc_name(variant_name: &str) -> String {
    format!("Make{variant_name}")
}

fn get_function_cc_name(db: &BindingsGenerator, def_id: DefId) -> Result<Ident> {
    let tcx = db.tcx();
    let Some(unqualified_fn_name) = db.symbol_unqualified_name(def_id) else {
        panic!("`generate_function` called on unnamed function {}", tcx.def_path_str(def_id));
    };
    let cc_name = unqualified_fn_name.cpp_name.as_str();
    match tcx.def_kind(def_id) {
        DefKind::Ctor { .. } => format_cc_ident(&format_variant_ctor_cc_name(cc_name)),
        _ => format_cc_ident(cc_name),
    }
    .context("Error formatting function name")
}

fn format_trait_ref_for_cc<'tcx>(
    db: &BindingsGenerator<'tcx>,
    trait_ref: &TraitRef<'tcx>,
) -> Result<CcSnippet<'tcx>> {
    let trait_name = db
        .symbol_canonical_name(trait_ref.def_id)
        .and_then(|fully_qualified_name| fully_qualified_name.format_for_cc(db))?;
    let mut trait_args =
        trait_ref.args.as_slice()[1..].iter().filter_map(|arg| arg.as_type()).peekable();
    let mut prereqs = CcPrerequisites::default();
    let tokens = if trait_args.peek().is_none() {
        quote! { #trait_name }
    } else {
        let arg_tokens = trait_args
            .map(|ty_arg| {
                Ok(db.format_ty_for_cc(ty_arg, TypeLocation::Other)?.into_tokens(&mut prereqs))
            })
            .collect::<Result<Vec<_>>>()?;
        quote! { #trait_name<#(#arg_tokens),*> }
    };
    Ok(CcSnippet { prereqs, tokens })
}

fn format_trait_ref_for_rs<'tcx>(
    db: &BindingsGenerator<'tcx>,
    trait_ref: &TraitRef<'tcx>,
) -> Result<TokenStream> {
    let trait_name = db
        .symbol_canonical_name(trait_ref.def_id)
        .map(|fully_qualified_name| fully_qualified_name.format_for_rs())?;
    let mut trait_args =
        trait_ref.args.as_slice()[1..].iter().filter_map(|arg| arg.as_type()).peekable();
    if trait_args.peek().is_none() {
        Ok(quote! { #trait_name })
    } else {
        let arg_tokens = trait_args
            .map(|ty_arg| {
                let static_ty_arg = format_type::replace_all_regions_with_static(db.tcx(), ty_arg);
                db.format_ty_for_rs(static_ty_arg)
            })
            .collect::<Result<Vec<_>>>()?;
        Ok(quote! { #trait_name<#(#arg_tokens),*> })
    }
}

/// Returns `template <typename __CrubitBoolT> requires(::std::is_same_v<__CrubitBoolT, bool>)`
/// to prevent C++ standard conversions (e.g. from `const char*` or `int` to `bool`) from
/// hijacking overload resolution on constructors and overloaded operators.
pub fn bool_constraint_template_prefix() -> TokenStream {
    quote! {
        template <typename __CrubitBoolT>
          requires(::std::is_same_v<__CrubitBoolT, bool>)
    }
}

/// Implementation of `BindingsGenerator::generate_function`.
pub fn generate_function<'tcx>(
    db: &BindingsGenerator<'tcx>,
    def_id: DefId,
    self_generic_args: Option<GenericArgs<'tcx>>,
    method_name_override: Option<&'static str>,
    static_method_mode: StaticMethodMode,
) -> Result<ApiSnippets<'tcx>> {
    let tcx = db.tcx();

    if fn_has_unreturnable_const(tcx, def_id) {
        bail!("Function contains a const block that cannot return");
    }

    let generic_args = match self_generic_args {
        Some(args) => {
            let generics = tcx.generics_of(def_id);
            if !matches!(tcx.def_kind(def_id), DefKind::Ctor(..)) && !generics.is_own_empty() {
                bail!("Generic methods are not supported");
            }
            // Suppress inherent methods on generic types that have their own predicates (e.g.,
            // `where` clause)
            if tcx.trait_impl_of_assoc(def_id).is_none() {
                #[cfg_accessible(rustc_middle::ty::GenericPredicates)]
                let explicit_predicates = tcx.explicit_predicates_of(def_id);
                #[cfg_accessible(rustc_middle::ty::GenericClauses)]
                let explicit_predicates = tcx.explicit_clauses_of(def_id);
                if !explicit_predicates.clauses().is_empty() {
                    bail!("Inherent methods with their own predicates are not supported");
                }
            }
            args
        }
        None => db.get_generic_args(def_id)?,
    };

    let sig_mid = {
        let sig_mid = liberate_and_deanonymize_late_bound_regions(
            tcx,
            tcx.fn_sig(def_id).instantiate(tcx, generic_args),
            def_id,
        );
        if tcx.trait_impl_of_assoc(def_id).is_some() || self_generic_args.is_some() {
            query_compiler::try_normalize(
                tcx,
                ty::TypingEnv::non_body_analysis(tcx, def_id),
                sig_mid,
            )
            .map_err(|_| anyhow!("Failed to normalize fn sig for {}", tcx.def_path_str(def_id)))?
        } else {
            sig_mid
        }
    };
    check_fn_sig(&sig_mid)?;

    // For `fn f() -> impl Future<Output = T>`, `async fn f() -> T`, or
    // `fn f() -> Pin<Box<dyn Future<Output = T>>>`:
    //   * `rs_return_type` is `impl Future<Output = T>` or `Pin<Box<dyn Future<Output = T>>>`
    //   * `future_output_ty` is `Some(T)`
    //   * `is_async` is true
    let rs_return_type = sig_mid.output();
    let future_output_ty = dyn_erased_future_output_ty(tcx, rs_return_type);
    let is_async = future_output_ty.is_some();

    // Unwrap `T` for `DynErasedFuture<T>` (or keep `R` for a synchronous `fn f() -> R`), after
    // checking `DynErasedFuture`'s two requirements:
    //   * the future must be `Send`, because `DynErasedFuture` wraps
    //     `Pin<Box<dyn ErasedFuture + Send>>` so C++ coroutines can poll it across threads (see
    //     http://b/453897096 and http://b/527855222);
    //   * `T` cannot be a bridged type (e.g. `#[crubit_annotate::cpp_convertible]`), because
    //     `ErasedFuture::poll_erased` writes `T` straight into a C++ `T*` slot without running a
    //     conversion thunk (see http://b/453897096#comment10 and http://b/523234159).
    let actual_rs_return_type = if let Some(future_output_ty) = future_output_ty {
        let send_trait_id = tcx
            .get_diagnostic_item(sym::Send)
            .ok_or_else(|| anyhow!("crubit.rs-bug: Send trait not found"))?;
        if !db.does_type_implement_trait(rs_return_type, send_trait_id) {
            bail!("Crubit currently only supports async functions that return a Send future.");
        }
        if is_bridged_type(db, future_output_ty)?.is_some() {
            bail!(
                "Crubit currently does not support async functions returning bridged types that require conversion thunks, found `{future_output_ty}`."
            );
        }
        future_output_ty
    } else {
        rs_return_type
    };
    check_callable_params_not_borrowed_in_return(tcx, &sig_mid, actual_rs_return_type)?;

    let trait_ref = tcx
        .impl_of_assoc(def_id)
        .and_then(|impl_id| tcx.impl_opt_trait_ref(impl_id))
        .map(|trait_ref| {
            normalize_ty(tcx, tcx.param_env(def_id), trait_ref.instantiate(tcx, generic_args))
        });
    let function_kind = function_kind(tcx, def_id, &sig_mid, generic_args)?;
    let self_ty = function_kind.self_ty();
    // TODO(b/262904507): Don't require thunks for mangled extern "C" functions.
    let (export_name, has_no_mangle) = export_name_and_no_mangle_attrs_of(tcx, def_id);
    let has_export_name = export_name.is_some();
    let needs_thunk =
        is_thunk_required(db, &sig_mid).is_err() || (!has_no_mangle && !has_export_name);
    let thunk_name = thunk_name(db, def_id, export_name, needs_thunk, generic_args);

    let Some(unqualified_fn_name) = db.symbol_unqualified_name(def_id) else {
        panic!("`generate_function` called on unnamed function {}", tcx.def_path_str(def_id));
    };
    let unqualified_rust_fn_name = unqualified_fn_name.rs_name;
    let main_api_fn_name = match method_name_override {
        Some(name) => name.parse().unwrap(),
        None => {
            let cc_name = get_function_cc_name(db, def_id)?;
            quote! { #cc_name }
        }
    };
    let bracketed_decl_name = capture_for_kythe(db, &main_api_fn_name);

    let returned_callable_regions = if !is_async
        && format_type::get_callable_info(db.tcx(), sig_mid.output())
            .ok()
            .flatten()
            .is_some_and(|info| info.kind.is_owning())
    {
        format_type::returned_callable_captured_regions(tcx, sig_mid.output())
    } else {
        vec![]
    };

    let mut main_api_prereqs = CcPrerequisites::default();
    let main_api_ret_type = if is_async {
        format_dyn_erased_future_ty(db, actual_rs_return_type, &mut main_api_prereqs)?
    } else {
        let output_ty = sig_mid.output();
        let ret_tokens = db
            .format_ty_for_cc(output_ty, TypeLocation::FnReturn)
            .with_context(|| format!("Error formatting function return type `{output_ty}`"))?
            .into_tokens(&mut main_api_prereqs)
            .clone();
        if returned_callable_regions.is_empty() {
            ret_tokens
        } else {
            let lifetimes = returned_callable_regions
                .iter()
                .map(|&region| format_region_as_cc_lifetime(db, region, &mut main_api_prereqs))
                .collect_vec();
            quote! { #ret_tokens #( #lifetimes )* }
        }
    };

    let has_self_param = function_kind.has_self_param();

    let params = {
        let names = fn_arg_idents(tcx, def_id);
        let cpp_types = format_param_types_for_cc_api(db, &sig_mid, has_self_param)?;
        names
            .into_iter()
            .enumerate()
            .zip(sig_mid.inputs())
            .zip(cpp_types)
            .map(|(((i, name), ty), cpp_type)| {
                // TODO(jeanpierreda): deduplicate this with thunk_param_names.
                let mut cc_name = None;
                if let Some(ident) = name.as_ref()
                    && ident.name.as_str() != "_"
                    && let Ok(name) = format_cc_ident(ident.name.as_str())
                {
                    cc_name = Some(name);
                }
                let cc_name = if let Some(cc_name) = cc_name {
                    cc_name
                } else {
                    expect_format_cc_ident(&format!("__param_{i}"))
                };
                Param { cc_name, cpp_type, ty: *ty }
            })
            .collect_vec()
    };

    let takes_self_by_copy = matches!(function_kind, FunctionKind::MethodTakingSelfByValue { .. } if is_copy(tcx, params[0].ty));
    let mut method_qualifiers = quote! {};
    if static_method_mode != StaticMethodMode::ForceStaticMethod {
        match function_kind {
            FunctionKind::Free | FunctionKind::AssociatedFn { .. } => {}
            FunctionKind::MethodTakingSelfByValue { self_ty } => {
                assert_eq!(self_ty, params[0].ty);
                method_qualifiers = if is_copy(tcx, self_ty) {
                    quote! { const }
                } else {
                    quote! { && }
                };
            }
            FunctionKind::MethodTakingSelfByRef { .. } => {
                let ty::TyKind::Ref(region, _, mutability) = ty_kind(params[0].ty) else {
                    panic!("Expecting TyKind::Ref for MethodKind...Self...Ref")
                };
                let tcx = db.tcx();
                // Ref-qualify if the lifetime of `&self` is a named lifetime or if the elided
                // lifetime appears in the return type.
                // See crubit.rs-special-lifetimes for more details on the motivation.
                let ref_qualifier = if !region_is_elided(tcx, region) {
                    let lifetime_annotation =
                        format_region_as_cc_lifetime(db, region, &mut main_api_prereqs);
                    if returned_callable_regions.contains(&region) {
                        main_api_prereqs
                            .includes
                            .insert(db.support_header("annotations_internal.h"));
                        quote! { & #lifetime_annotation CRUBIT_LIFETIME_BOUND }
                    } else {
                        quote! { & #lifetime_annotation }
                    }
                } else if has_elided_region(tcx, sig_mid.output()) {
                    let lifetime_annotation =
                        format_region_as_cc_lifetime(db, region, &mut main_api_prereqs);
                    main_api_prereqs.includes.insert(db.support_header("annotations_internal.h"));
                    quote! { & #lifetime_annotation CRUBIT_LIFETIME_BOUND }
                } else {
                    quote! {}
                };
                let mutability = match mutability {
                    Mutability::Mut => quote! {},
                    Mutability::Not => quote! { const },
                };
                method_qualifiers = quote! { #mutability #ref_qualifier }
            }
        }
    }

    let thunk_self = ThunkSelfParameter::new(
        function_kind.has_self_param(),
        takes_self_by_copy,
        static_method_mode == StaticMethodMode::ForceStaticMethod,
    );

    let struct_name = self_ty
        .and_then(|ty| match ty_kind(ty) {
            ty::TyKind::Adt(adt, _) => Some(adt.did()),
            _ => None,
        })
        .ok_or_else(|| anyhow!("Non-ADT `impl`s should be filtered by caller"))
        .and_then(|def_id| db.symbol_canonical_name(def_id));
    let needs_definition = unqualified_rust_fn_name.as_str() != thunk_name;
    let constrain_bool_param = method_name_override.is_some()
        && params.iter().skip(if thunk_self.is_inherent_self_method() { 1 } else { 0 }).any(
            |Param { ty, .. }| match ty_kind(*ty) {
                ty::TyKind::Bool => true,
                ty::TyKind::Ref(_, inner, Mutability::Not) => inner.is_bool(),
                _ => false,
            },
        );
    if constrain_bool_param {
        main_api_prereqs.includes.insert(CcInclude::type_traits());
    }
    let main_api_params = params
        .iter()
        // Include self param for a trait method.
        .skip(if thunk_self.is_inherent_self_method() { 1 } else { 0 })
        .map(|Param { cc_name, cpp_type, ty }| {
            let is_lifetime_bound = cpp_type.is_lifetime_bound
                || (!returned_callable_regions.is_empty()
                    && ty_contains_any_region(*ty, &returned_callable_regions));
            let annotation = if is_lifetime_bound {
                main_api_prereqs.includes.insert(db.support_header("annotations_internal.h"));
                quote! { CRUBIT_LIFETIME_BOUND }
            } else {
                quote! {}
            };
            let cpp_type = if constrain_bool_param && ty.is_bool() {
                &db.tokens().crubit_bool_t
            } else if constrain_bool_param
                && matches!(ty_kind(*ty), ty::TyKind::Ref(_, inner, Mutability::Not) if inner.is_bool())
            {
                &db.tokens().crubit_bool_t_const_ref
            } else {
                (&cpp_type.snippet).into_tokens(&mut main_api_prereqs)
            };
            quote! { #cpp_type #cc_name #annotation }
        })
        .collect_vec();
    let template_prefix = if constrain_bool_param {
        bool_constraint_template_prefix()
    } else {
        quote! {}
    };
    let thunk_name_cc = format_cc_ident(&thunk_name).context("Error formatting thunk name")?;
    let impl_body = generate_thunk_call(
        db,
        thunk_name_cc.clone(),
        actual_rs_return_type,
        thunk_self,
        &params,
        is_async,
    )?
    .into_tokens(&mut main_api_prereqs);

    let main_api = {
        let doc_comment = {
            let doc_comment = generate_doc_comment(db, def_id);
            quote! { __NEWLINE__ #doc_comment }
        };

        let mut prereqs = main_api_prereqs.clone();
        prereqs.move_defs_to_fwd_decls();

        let static_ = if matches!(function_kind, FunctionKind::AssociatedFn { .. })
            || thunk_self.is_trait_method
        {
            quote! { static }
        } else {
            quote! {}
        };
        let extern_c = if !needs_definition {
            quote! { extern "C" }
        } else {
            quote! {}
        };

        let mut attributes = vec![];
        // Attribute: must_use
        if let Some(must_use_attr) = must_use_attr_of(tcx, def_id) {
            match must_use_attr.reason {
                None => attributes.push(quote! {[[nodiscard]]}),
                Some(symbol) => {
                    let message = symbol.as_str();
                    attributes.push(quote! {[[nodiscard(#message)]]});
                }
            };
        }
        // Attribute: deprecated
        if let Some(cc_deprecated_tag) = generate_deprecated_tag(tcx, def_id) {
            attributes.push(cc_deprecated_tag);
        }
        // Also check the impl block to which this function belongs (if there is one).
        // Note: parent_def_id can be Some(...) even if the function is not inside an
        // impl block.
        if let Some(cc_deprecated_tag) = tcx
            .opt_parent(def_id)
            .and_then(|parent_def_id| generate_deprecated_tag(tcx, parent_def_id))
        {
            attributes.push(cc_deprecated_tag);
        }
        // Attribute: noreturn
        if rs_return_type.is_never() {
            attributes.push(quote! {[[noreturn]]});
        }

        CcSnippet {
            prereqs,
            tokens: quote! {
                __NEWLINE__
                #doc_comment
                #template_prefix
                #extern_c #(#attributes)* #static_
                    #main_api_ret_type #bracketed_decl_name (
                        #( #main_api_params ),*
                    ) #method_qualifiers ;
                __NEWLINE__
            },
        }
    };
    let cc_details = if !needs_definition {
        CcSnippet::default()
    } else {
        let mut prereqs = main_api_prereqs;
        let mut thunk_decl = generate_thunk_decl(
            db,
            &sig_mid,
            &thunk_name_cc,
            has_self_param,
            /* is_constructor= */ false,
            /* within_template= */ false,
            is_async,
        )?
        .into_tokens(&mut prereqs);
        if static_method_mode == StaticMethodMode::ForceStaticMethod {
            let cpp_top_level_ns = format_top_level_ns_for_crate(db, db.source_crate_num())
                .iter()
                .map(|ns| db.format_cc_ident(*ns))
                .collect::<Result<Vec<_>>>()?;
            thunk_decl = quote! {
                namespace #(#cpp_top_level_ns)::* {
                  #thunk_decl
                }
            };
        }

        let decl_name = match static_method_mode {
            StaticMethodMode::ForceStaticMethod => {
                let trait_ref = trait_ref
                    .as_ref()
                    .ok_or_else(|| anyhow!("ForceStaticMethod requires a trait method"))?;
                let struct_name = struct_name
                    .clone()
                    .and_then(|fully_qualified_name| fully_qualified_name.format_for_cc(db))?;
                let trait_name_with_args =
                    format_trait_ref_for_cc(db, trait_ref)?.into_tokens(&mut prereqs);
                quote! { ( ::rs::impl <#struct_name, #trait_name_with_args> :: #bracketed_decl_name ) }
            }
            StaticMethodMode::Infer => {
                if let Some(self_ty_val) = self_ty.filter(|ty| {
                    ty.ty_adt_def().is_some_and(|adt| {
                        query_compiler::has_non_lifetime_generics(db.tcx(), adt.did())
                    })
                }) {
                    let qualifier = db
                        .format_ty_for_cc(self_ty_val, TypeLocation::Other)?
                        .into_tokens(&mut prereqs);
                    quote! { (#qualifier :: #bracketed_decl_name) }
                } else if let Ok(fully_qualified_name) = struct_name.as_ref() {
                    let name = fully_qualified_name.unqualified.cpp_name;
                    let name = format_cc_ident(name.as_str())?;
                    quote! { (#name :: #bracketed_decl_name) }
                } else {
                    quote! { #bracketed_decl_name }
                }
            }
        };
        let tokens = quote! {
            __NEWLINE__
            #thunk_decl

            __NEWLINE__
            #template_prefix
            inline #main_api_ret_type #decl_name (
                    #( #main_api_params ),* ) #method_qualifiers {
                #impl_body
            }
            __NEWLINE__
        };

        CcSnippet { prereqs, tokens }
    };

    let rs_details = if !needs_thunk {
        RsSnippet::default()
    } else {
        // Trait method
        let struct_name_tokens = if let Some(self_ty) = self_ty {
            let static_self_ty = format_type::replace_all_regions_with_static(db.tcx(), self_ty);
            Some(db.format_ty_for_rs(static_self_ty)?)
        } else {
            None
        };

        let fully_qualified_fn_name = if let Some(trait_ref) = trait_ref.as_ref() {
            let struct_name_for_trait = if let Some(tokens) = struct_name_tokens {
                tokens.clone()
            } else {
                struct_name.as_ref().map_err(Clone::clone)?.format_for_rs()
            };
            // `struct_name` names the ADT, which is what the C++ class is generated for. But for
            // an `impl Trait for &T` block the trait is implemented on the reference type, so
            // that is what the qualified call has to name. Regions are `'static` here because
            // `generate_thunk_impl` erases all regions in the thunk signature to `'static`.
            let rs_self_ty = match ty_kind(trait_ref.self_ty()) {
                ty::TyKind::Ref(_, _, Mutability::Not) => {
                    quote! { & 'static #struct_name_for_trait }
                }
                ty::TyKind::Ref(_, _, Mutability::Mut) => {
                    quote! { & 'static mut #struct_name_for_trait }
                }
                _ => struct_name_for_trait,
            };
            let fn_name = make_rs_ident(unqualified_rust_fn_name.as_str());
            let trait_name_with_args = format_trait_ref_for_rs(db, trait_ref)?;
            quote! { <#rs_self_ty as #trait_name_with_args>::#fn_name }
        } else if let Ok(struct_name) = struct_name.as_ref() {
            let fn_name = make_rs_ident(unqualified_rust_fn_name.as_str());
            if self_ty.is_some_and(|ty| {
                ty.ty_adt_def().is_some_and(|adt| {
                    query_compiler::has_non_lifetime_generics(db.tcx(), adt.did())
                })
            }) && let Some(struct_name_tokens) = struct_name_tokens.as_ref()
            {
                quote! { <#struct_name_tokens>::#fn_name }
            } else {
                let struct_name = struct_name.format_for_rs();
                quote! { #struct_name :: #fn_name }
            }
        } else if let Ok(canonical) = db.symbol_canonical_name(def_id) {
            canonical.format_for_rs()
        } else {
            panic!(
                "`generate_function` called on unreachable top-level function {}",
                tcx.def_path_str(def_id)
            )
        };
        generate_thunk_impl(
            db,
            def_id,
            &sig_mid,
            &thunk_name,
            fully_qualified_fn_name,
            /* is_constructor= */ false,
            is_async,
            thunk_self.passes_cpp_this(),
        )?
    };

    Ok(ApiSnippets { main_api, cc_details, rs_details })
}

fn check_callable_params_not_borrowed_in_return<'tcx>(
    tcx: TyCtxt<'tcx>,
    sig_mid: &ty::FnSig<'tcx>,
    actual_return_ty: Ty<'tcx>,
) -> Result<()> {
    use rustc_middle::ty::TypeVisitor;
    use std::collections::HashSet;

    struct RegionCollector<'tcx> {
        regions: HashSet<ty::Region<'tcx>>,
    }

    impl<'tcx> TypeVisitor<TyCtxt<'tcx>> for RegionCollector<'tcx> {
        fn visit_region(&mut self, region: ty::Region<'tcx>) {
            self.regions.insert(region);
        }
    }

    let mut return_regions = RegionCollector { regions: HashSet::new() };
    return_regions.visit_ty(sig_mid.output());
    return_regions.visit_ty(actual_return_ty);

    if return_regions.regions.is_empty() {
        return Ok(());
    }

    for (i, &param_ty) in sig_mid.inputs().iter().enumerate() {
        if let ty::TyKind::Ref(region, _, _) = ty_kind(param_ty)
            && return_regions.regions.contains(&region)
            && let Ok(Some(info)) = format_type::get_callable_info(tcx, param_ty)
            && !info.kind.is_owning()
        {
            bail!(
                "Function parameter #{i} is a borrowed callable (`{param_ty}`), \
                whose lifetime is captured by the return type `{actual_return_ty}`. \
                This is not supported because callable trampoline closures are \
                temporary and cannot outlive the function call."
            );
        }
    }

    Ok(())
}

/// Returns whether `ty` mentions any of the regions in `target_regions`.
fn ty_contains_any_region<'tcx>(ty: Ty<'tcx>, target_regions: &[ty::Region<'tcx>]) -> bool {
    use core::ops::ControlFlow;
    use rustc_middle::ty::TypeVisitor;

    struct Searcher<'a, 'tcx> {
        target_regions: &'a [ty::Region<'tcx>],
    }
    impl<'tcx> TypeVisitor<TyCtxt<'tcx>> for Searcher<'_, 'tcx> {
        type Result = ControlFlow<()>;
        fn visit_region(&mut self, region: ty::Region<'tcx>) -> ControlFlow<()> {
            if self.target_regions.contains(&region) {
                ControlFlow::Break(())
            } else {
                ControlFlow::Continue(())
            }
        }
    }
    (Searcher { target_regions }).visit_ty(ty).is_break()
}

fn def_id_from_const_alias<'tcx>(_: TyCtxt<'tcx>, con: ty::Const<'tcx>) -> Option<DefId> {
    let ty::ConstKind::Alias(_, alias_const) = con.kind() else {
        return None;
    };
    rustversion::select! {
        before(2026-09-19) => alias_const.kind.opt_def_id(),
        _ => Some(match alias_const.kind {
            ty::AliasConstKind::Projection { def_id } => def_id,
            ty::AliasConstKind::InherentSelf { def_id } => def_id,
            ty::AliasConstKind::InherentImpl { def_id } => def_id,
            ty::AliasConstKind::Free { def_id } => def_id,
            ty::AliasConstKind::Anon { def_id } => def_id,
        }),
    }
}

fn fn_has_unreturnable_const<'tcx>(tcx: TyCtxt<'tcx>, def_id: DefId) -> bool {
    if !tcx.is_mir_available(def_id) {
        return false;
    }
    let body = tcx.optimized_mir(def_id);

    let Some(req_consts) = &body.required_consts else {
        return false;
    };
    rustversion::select! {
        before(2026-07-04) => {
            use ty::AnonConstKind::NonTypeSystem as NonTypeSystemInline;
        }
        _ => {
            use ty::AnonConstKind::NonTypeSystemInline;
        }
    }
    req_consts
        .iter()
        .filter_map(|req_const| match req_const.const_ {
            mir::Const::Unevaluated(uneval, _) => Some(uneval.def),
            mir::Const::Ty(_, ct) => def_id_from_const_alias(tcx, ct),
            _ => None,
        })
        .filter(|const_def_id| {
            matches!(tcx.def_kind(*const_def_id), DefKind::AnonConst)
                && tcx.anon_const_kind(*const_def_id) == NonTypeSystemInline
                && !tcx.is_trivial_const(*const_def_id)
        })
        .any(|const_def_id| {
            let const_mir = tcx.mir_for_ctfe(const_def_id);
            !const_mir.basic_blocks.iter().any(|bb| {
                let terminator = rustversion::select! {
                    before(2026-11-27) => bb.terminator(),
                    _ => &bb.terminator,
                };
                matches!(terminator.kind, mir::TerminatorKind::Return)
            })
        })
}
