// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#![feature(rustc_private)]
#![feature(stmt_expr_attributes)]

extern crate rustc_hir;
extern crate rustc_middle;
extern crate rustc_span;
use arc_anyhow::{Context, Result};
use code_gen_utils::{
    escape_non_identifier_chars, expect_format_cc_ident, make_rs_ident, CcInclude,
};
use crubit_abi_type::{
    CrubitAbiTypeToCppExprTokens, CrubitAbiTypeToCppTokens, CrubitAbiTypeToRustExprTokens,
};
use database::code_snippet::{CcPrerequisites, CcSnippet, CcSnippets, ExternCDecl, RsSnippet};
use database::{AdtCoreBindings, BindingsGenerator, GenericArgs, TypeLocation};
use error_report::{anyhow, bail, ensure};
use format_type::CcType;
use format_type::{
    alias_ty_as_opaque_def_id, cpp_layout_equivalent_type, format_cc_ident,
    format_param_types_for_cc_thunk, format_top_level_ns_for_crate, format_ty_for_closure_param_rs,
    is_bridged_type, replace_all_regions_with_static, should_wrap_in_movable, ty_as_alias_ty,
    BridgedType, CallableInfo, CallableKind, CcParamTy,
};
use itertools::Itertools;
use proc_macro2::{Ident, Literal, TokenStream};
use query_compiler::{
    as_ref_or_pinned_ref, get_layout, is_c_abi_compatible_by_value,
    liberate_and_deanonymize_late_bound_regions, matches_qualified_name, normalize_ty,
    try_normalize, try_normalize_non_body,
};
use quote::format_ident;
use quote::quote;
use rustc_hir::def::DefKind;
use rustc_middle::ty::{self, Flags, Mutability, Ty, TyCtxt, TypingEnv};
use rustc_span::def_id::DefId;
use rustc_span::symbol::{kw, sym, Symbol};
use std::collections::{BTreeSet, HashMap};

/// How a function parameter is passed across the `extern "C"` thunk ABI.
pub enum ParamAbi<'db, 'tcx> {
    Callable(CallableInfo<'tcx>),
    Value(ValueAbi<'db, 'tcx>),
}

pub fn classify_param_abi<'db, 'tcx>(
    db: &'db BindingsGenerator<'tcx>,
    ty: Ty<'tcx>,
) -> Result<ParamAbi<'db, 'tcx>> {
    if let Some(info) = format_type::get_callable_info(db.tcx(), ty)? {
        return Ok(ParamAbi::Callable(info));
    }
    Ok(ParamAbi::Value(classify_value_abi(db, ty, /* is_constructor= */ false)?))
}

/// How a non-callable value (parameter or return value) is passed across the `extern "C"` thunk
/// ABI.
pub enum ValueAbi<'db, 'tcx> {
    Bridged(BridgedType<'db>),
    ByValue,
    LegacyTuple(&'tcx ty::List<Ty<'tcx>>),
    Array,
    ByPointer,
}

pub fn classify_value_abi<'db, 'tcx>(
    db: &'db BindingsGenerator<'tcx>,
    ty: Ty<'tcx>,
    is_constructor: bool,
) -> Result<ValueAbi<'db, 'tcx>> {
    if is_constructor {
        return Ok(if is_c_abi_compatible_by_value(db, ty) {
            ValueAbi::ByValue
        } else {
            ValueAbi::ByPointer
        });
    }
    if let Some(bridged_type) = is_bridged_type(db, ty)? {
        return Ok(ValueAbi::Bridged(bridged_type));
    }
    if is_c_abi_compatible_by_value(db, ty) {
        return Ok(ValueAbi::ByValue);
    }
    if let ty::TyKind::Tuple(tuple_tys) = ty.kind()
        && !db
            .crate_features(db.source_crate_num())
            .contains(crubit_feature::CrubitFeature::LayoutCompatTuple)
    {
        return Ok(ValueAbi::LegacyTuple(tuple_tys));
    }
    if let ty::TyKind::Array(inner_ty, _) = ty.kind() {
        // TODO: b/451981992 - Nested arrays containing types that are Drop but not Default do not
        // behave well in std::arrays.
        if let ty::TyKind::Array(nested_ty, _) = inner_ty.kind()
            && is_drop_not_default(db, *nested_ty)
        {
            bail!(
                "b/260128806 - nested array {inner_ty} is not supported because it contains a type that implements Drop but not Default"
            );
        }
        return Ok(ValueAbi::Array);
    }
    Ok(ValueAbi::ByPointer)
}

/// Generates the C++ statement calling a constructor thunk to initialize `*this`.
pub fn generate_ctor_thunk_call<'tcx>(
    db: &BindingsGenerator<'tcx>,
    core: &AdtCoreBindings<'tcx>,
    thunk_name: &Ident,
    args: &[TokenStream],
) -> Result<TokenStream> {
    let thunk_qualifier = thunk_qualifier(core);
    Ok(
        if matches!(
            classify_value_abi(db, core.common.self_ty, /* is_constructor= */ true)?,
            ValueAbi::ByValue
        ) {
            quote! {
                *this = #thunk_qualifier::#thunk_name(#( #args ),*);
            }
        } else {
            let mut all_args = args.to_vec();
            all_args.push(quote! { this });
            quote! {
                #thunk_qualifier::#thunk_name(#( #all_args ),*);
            }
        },
    )
}

fn is_drop_not_default<'tcx>(db: &BindingsGenerator<'tcx>, ty: Ty<'tcx>) -> bool {
    let tcx = db.tcx();
    if !ty.needs_drop(tcx, TypingEnv::fully_monomorphized()) {
        return false;
    }
    let trait_id =
        tcx.get_diagnostic_item(sym::Default).expect("Couldn't find `core::default::Default`");
    !db.does_type_implement_trait(ty, trait_id)
}

/// Appends a thunk-level indirection `*` to `pointee`, adding `crubit_nonnull` when
/// `pointee_is_pointer` is true (since `#pragma clang assume_nonnull` does not infer outer
/// nullability on multi-level pointers).
fn format_thunk_ptr<'tcx>(
    db: &BindingsGenerator<'tcx>,
    prereqs: &mut CcPrerequisites<'tcx>,
    pointee: &TokenStream,
    pointee_is_pointer: bool,
) -> TokenStream {
    if pointee_is_pointer {
        prereqs.includes.insert(db.support_header("annotations_internal.h"));
        quote! { #pointee* crubit_nonnull }
    } else {
        quote! { #pointee* }
    }
}

/// Formats a C++ declaration of a C-ABI-compatible-function wrapper around a Rust function.
pub fn generate_thunk_decl<'tcx>(
    db: &BindingsGenerator<'tcx>,
    sig_mid: &ty::FnSig<'tcx>,
    thunk_name: &Ident,
    has_self_param: bool,
    is_constructor: bool,
    within_template: bool,
    is_async: bool,
) -> Result<CcSnippet<'tcx>> {
    let tcx = db.tcx();
    let mut prereqs = CcPrerequisites::default();

    let mut thunk_params = {
        let cpp_types = format_param_types_for_cc_thunk(db, sig_mid, has_self_param)?;
        sig_mid
            .inputs()
            .iter()
            .zip(cpp_types)
            .map(|(&ty, cpp_type)| -> Result<TokenStream> {
                match classify_param_abi(db, ty)? {
                    ParamAbi::Callable(info) => Ok(if info.kind.is_owning() {
                        prereqs.includes.insert(db.support_header("rs/fn.h"));
                        quote! { ::rs::internal::FnPayload }
                    } else {
                        prereqs.includes.insert(db.support_header("rs/fn_ref.h"));
                        quote! { ::rs::internal::FnRefPayload }
                    }),
                    ParamAbi::Value(ValueAbi::Bridged(bridged_type)) => match bridged_type {
                        BridgedType::ExternCFuncConverters {
                            cpp_type: bridged_cpp_type, ..
                        } => {
                            let is_pointer = cpp_type.is_pointer;
                            let cpp_type_tokens = cpp_type.into_tokens(&mut prereqs);
                            if matches!(bridged_cpp_type, CcType::Pointer { .. }) {
                                Ok(quote! { #cpp_type_tokens })
                            } else {
                                Ok(format_thunk_ptr(db, &mut prereqs, cpp_type_tokens, is_pointer))
                            }
                        }
                        BridgedType::Option(_) => Ok(quote! { unsigned char* }),
                    },
                    ParamAbi::Value(ValueAbi::ByValue) => {
                        let cpp_type = cpp_type.into_tokens(&mut prereqs);
                        Ok(quote! { #cpp_type })
                    }
                    ParamAbi::Value(ValueAbi::LegacyTuple(_)) => {
                        prereqs.includes.insert(db.support_header("annotations_internal.h"));
                        Ok(quote! { void* crubit_nonnull* crubit_nonnull })
                    }
                    ParamAbi::Value(ValueAbi::Array) => Ok(quote! { void* }),
                    ParamAbi::Value(ValueAbi::ByPointer) => {
                        let formatted =
                            if ty.ty_adt_def().is_some() && !db.is_cpp_move_constructible(ty) {
                                db.format_cc_type(ty, TypeLocation::Other)?
                            } else {
                                cpp_type
                            };
                        let pointee = formatted.into_tokens(&mut prereqs);
                        Ok(format_thunk_ptr(db, &mut prereqs, pointee, formatted.is_pointer))
                    }
                }
            })
            .collect::<Result<Vec<_>>>()?
    };

    // Types which are not C-ABI compatible by-value are returned via out-pointer parameters.
    let thunk_ret_type = if is_async {
        let actual_output_ty =
            dyn_erased_future_output_ty(tcx, sig_mid.output()).ok_or_else(|| {
                anyhow!(
                    "crubit.rs-bug: expected `impl Future`, `async`, or `Pin<Box<dyn Future>>`, \
                     found `{}`",
                    sig_mid.output()
                )
            })?;
        let future_ty = format_dyn_erased_future_ty(db, actual_output_ty, &mut prereqs)?;
        thunk_params.push(quote! { #future_ty* __ret_ptr });
        db.tokens().void.clone()
    } else {
        let ret_ty = sig_mid.output();
        let format_ret_ty = |location| {
            db.format_cc_type(ret_ty, location)
                .with_context(|| format!("Error formatting function return type `{ret_ty}`"))
        };
        let abi = classify_value_abi(db, ret_ty, is_constructor)?;
        match abi {
            ValueAbi::Bridged(BridgedType::ExternCFuncConverters { .. }) | ValueAbi::ByPointer => {
                let location = if matches!(abi, ValueAbi::ByPointer) {
                    TypeLocation::Other
                } else {
                    TypeLocation::FnReturn
                };
                let formatted = format_ret_ty(location)?;
                let pointee = formatted.into_tokens(&mut prereqs);
                let ret_ptr_ty = format_thunk_ptr(db, &mut prereqs, pointee, formatted.is_pointer);
                thunk_params.push(quote! { #ret_ptr_ty __ret_ptr });
                db.tokens().void.clone()
            }
            ValueAbi::Bridged(BridgedType::Option(_)) => {
                thunk_params.push(quote! { unsigned char * __ret_ptr });
                db.tokens().void.clone()
            }
            ValueAbi::ByValue => {
                let location = if is_constructor && !ret_ty.is_unit() {
                    TypeLocation::Other
                } else {
                    TypeLocation::FnReturn
                };
                format_ret_ty(location)?.into_tokens(&mut prereqs).clone()
            }
            ValueAbi::LegacyTuple(_) => {
                prereqs.includes.insert(db.support_header("annotations_internal.h"));
                thunk_params.push(quote! { void* crubit_nonnull* crubit_nonnull __ret_ptr });
                db.tokens().void.clone()
            }
            ValueAbi::Array => {
                thunk_params.push(quote! { void* __ret_ptr });
                db.tokens().void.clone()
            }
        }
    };

    let mut attributes = vec![];
    // Attribute: noreturn
    let rs_return_type = sig_mid.output();
    if *rs_return_type.kind() == ty::TyKind::Never {
        attributes.push(quote! {[[noreturn]]});
    }

    let mut tokens = quote! {
        extern "C" #(#attributes)* #thunk_ret_type #thunk_name ( #( #thunk_params ),* );
    };
    if !within_template {
        tokens = quote! {
            namespace __crubit_internal {
                #tokens
            }
        }
    }

    Ok(CcSnippet { prereqs, tokens })
}

/// Creates Rust code to convert a bridged C++ type from a C ABI type to a Rust type.
///
/// Expects an existing local of type `cpp_type` named `local_name` and shadows it
/// with a local of type `ty` named `local_name`.
fn convert_bridged_type_from_c_abi_to_rust<'tcx>(
    db: &BindingsGenerator<'tcx>,
    ty: Ty<'tcx>,
    bridged_type: &BridgedType,
    local_name: &Ident,
    extern_c_decls: &mut BTreeSet<ExternCDecl>,
) -> Result<TokenStream> {
    let rs_type = db
        .format_ty_for_rs(ty)
        .with_context(|| format!("Error handling parameter `{local_name}`"))?;

    match bridged_type {
        BridgedType::ExternCFuncConverters { cpp_to_rust_converter, .. } => {
            let cpp_to_rust_converter_ident = add_extern_c_decl(
                extern_c_decls,
                ExternCDeclKind::CppToRustConverter,
                *cpp_to_rust_converter,
            );
            // The generated block below declares a local named `__crubit_temp`, which would
            // shadow the parameter or the converter if either of them had the same name.
            // `thunk_param_names` never produces `__crubit_`-prefixed names, so this can
            // only fail for a converter function literally named `__crubit_temp`.
            ensure!(
                *local_name != "__crubit_temp" && cpp_to_rust_converter_ident != "__crubit_temp",
                "`__crubit_temp` is reserved and cannot be used as the name of a parameter \
                 or a `cpp_to_rust_converter`"
            );
            Ok(quote! {
                let #local_name = {
                    let mut __crubit_temp = ::core::mem::MaybeUninit::<#rs_type>::uninit();
                    #cpp_to_rust_converter_ident(#local_name, __crubit_temp.as_mut_ptr() as *mut core::ffi::c_void);
                    __crubit_temp.assume_init()
                };
            })
        }
        BridgedType::Option(crubit_abi_type) => {
            let crubit_abi_type_expr = CrubitAbiTypeToRustExprTokens(crubit_abi_type);
            // SAFETY: The buffer is the correct size, as determined by Crubit.
            Ok(quote! {
                let #local_name = unsafe {
                    ::crubit_support::bridge::internal::decode(#crubit_abi_type_expr, #local_name)
                };
            })
        }
    }
}

/// Converts a local named `local_name` from its C ABI-compatible type
/// `*const [*const core::ffi::c_void; <tuple_tys.len()>]` to a tuple of Rust types.
fn convert_tuple_from_c_abi_to_rust<'tcx>(
    db: &BindingsGenerator<'tcx>,
    tuple_tys: &[Ty<'tcx>],
    local_name: &Ident,
    extern_c_decls: &mut BTreeSet<ExternCDecl>,
) -> Result<TokenStream> {
    let mut read_elements = Vec::with_capacity(tuple_tys.len());
    for (i, element_type) in tuple_tys.iter().copied().enumerate() {
        let element_c_abi_type = c_abi_for_param_type(db, element_type)?;
        let element_local_name = format_ident!("{local_name}_{i}");
        let from_c_abi_to_rust = convert_value_from_c_abi_to_rust(
            db,
            element_type,
            &element_local_name,
            extern_c_decls,
        )?;
        read_elements.push(quote! { {
            let #element_local_name: #element_c_abi_type = ((*#local_name)[#i] as *const #element_c_abi_type).read();
            #from_c_abi_to_rust
            #element_local_name
        } });
    }
    Ok(quote! {
        let #local_name = (#(#read_elements,)*);
    })
}

/// Returns code to convert a local named `local_name` from its C ABI-compatible type to its Rust
/// type.
fn convert_value_from_c_abi_to_rust<'tcx>(
    db: &BindingsGenerator<'tcx>,
    ty: Ty<'tcx>,
    local_name: &Ident,
    extern_c_decls: &mut BTreeSet<ExternCDecl>,
) -> Result<TokenStream> {
    match classify_param_abi(db, ty)? {
        ParamAbi::Callable(_) | ParamAbi::Value(ValueAbi::ByValue) => Ok(quote! {}),
        ParamAbi::Value(ValueAbi::Bridged(bridged_type)) => {
            convert_bridged_type_from_c_abi_to_rust(
                db,
                ty,
                &bridged_type,
                local_name,
                extern_c_decls,
            )
        }
        ParamAbi::Value(ValueAbi::LegacyTuple(tuple_tys)) => {
            convert_tuple_from_c_abi_to_rust(db, tuple_tys, local_name, extern_c_decls)
        }
        ParamAbi::Value(ValueAbi::Array | ValueAbi::ByPointer) => {
            // Non-C-ABI-compatible-by-value types are passed by
            // `*mut T`, so we need to read out the value.
            Ok(quote! { let #local_name = #local_name.read(); })
        }
    }
}

fn c_abi_for_param_type<'tcx>(db: &BindingsGenerator<'tcx>, ty: Ty<'tcx>) -> Result<TokenStream> {
    match classify_param_abi(db, ty)? {
        ParamAbi::Callable(info) => Ok(if info.kind.is_owning() {
            quote! { ::crubit_support::bridge::FnPayload }
        } else {
            quote! { ::crubit_support::bridge::FnRefPayload }
        }),
        ParamAbi::Value(ValueAbi::Bridged(bridged_type)) => match bridged_type {
            BridgedType::ExternCFuncConverters { .. } => Ok(quote! { *const core::ffi::c_void }),
            BridgedType::Option(_) => Ok(quote! { *const core::ffi::c_uchar }),
        },
        ParamAbi::Value(ValueAbi::ByValue) => {
            let rs_type = db.format_ty_for_rs(ty)?;
            Ok(quote! { #rs_type })
        }
        ParamAbi::Value(ValueAbi::LegacyTuple(tuple_tys)) => {
            let num_elements = tuple_tys.len();
            Ok(quote! { *const [*const core::ffi::c_void; #num_elements] })
        }
        ParamAbi::Value(ValueAbi::Array | ValueAbi::ByPointer) => {
            let rs_type = db.format_ty_for_rs(ty)?;
            Ok(quote! { *mut #rs_type })
        }
    }
}

/// Returns an iterator which yields arbitrary unique names for the parameters
/// of the function identified by `fn_def_id`.
///
/// The returned names never start with `__crubit_`, which is reserved for locals introduced by
/// the generated thunk body.
fn thunk_param_names(tcx: TyCtxt<'_>, fn_def_id: DefId) -> impl Iterator<Item = Ident> + '_ {
    fn_arg_idents(tcx, fn_def_id).into_iter().enumerate().map(|(i, ident)| {
        let Some(ident) = ident.as_ref() else {
            return format_ident!("__param_{i}");
        };
        // TODO(jeanpierreda): Deduplicate the logic after the next rustc rollout.
        if ident.name == kw::Underscore
            || ident.name.is_empty()
            || ident.as_str().starts_with("__crubit_")
        {
            format_ident!("__param_{i}")
        } else if ident.name == kw::SelfLower {
            format_ident!("__self")
        } else {
            make_rs_ident(ident.as_str())
        }
    })
}

enum ExternCDeclKind {
    /// The function is a Rust to C++ converter.
    RustToCppConverter,
    /// The function is a C++ to Rust converter.
    CppToRustConverter,
}

fn add_extern_c_decl(
    extern_c_decls: &mut BTreeSet<ExternCDecl>,
    kind: ExternCDeclKind,
    symbol: Symbol,
) -> Ident {
    let converter_ident = make_rs_ident(symbol.as_str());
    let decl = match kind {
        ExternCDeclKind::RustToCppConverter => {
            quote! {
                fn #converter_ident(
                    rs_in: *const core::ffi::c_void,
                    cpp_out: *mut core::ffi::c_void);
            }
        }
        ExternCDeclKind::CppToRustConverter => {
            quote! {
                fn #converter_ident(
                    cpp_in: *const core::ffi::c_void,
                    rs_out: *mut core::ffi::c_void);
            }
        }
    };
    extern_c_decls.insert(ExternCDecl { symbol, decl });
    converter_ident
}

/// Writes a Rust value out into the memory pointed to a `*mut c_void` pointed to by `c_ptr`.
///
/// `local_name_prefix` is used to name any locals introduced to hold parts of `rs_value` (e.g.
/// the elements of a tuple). It must be unique within the scope of the generated code, so that
/// these locals do not shadow other locals (including those of enclosing tuples).
fn write_rs_value_to_c_abi_ptr<'tcx>(
    db: &BindingsGenerator<'tcx>,
    rs_value: &TokenStream,
    local_name_prefix: &Ident,
    c_ptr: &Ident,
    rs_type: Ty<'tcx>,
    extern_c_decls: &mut BTreeSet<ExternCDecl>,
    is_constructor: bool,
) -> Result<TokenStream> {
    let write_directly = || quote! { ::core::ptr::write(#c_ptr as *mut _, #rs_value); };
    Ok(match classify_value_abi(db, rs_type, is_constructor)? {
        ValueAbi::Bridged(bridged_type) => match bridged_type {
            BridgedType::ExternCFuncConverters { rust_to_cpp_converter, .. } => {
                let rust_to_cpp_converter_ident = add_extern_c_decl(
                    extern_c_decls,
                    ExternCDeclKind::RustToCppConverter,
                    rust_to_cpp_converter,
                );
                // The temporary holding `rs_value` lives until the end of the statement, so
                // it is dropped only after the converter has run.
                quote! {
                    #rust_to_cpp_converter_ident(
                        ::core::ptr::from_ref(&#rs_value) as *const ::core::ffi::c_void,
                        #c_ptr);
                }
            }
            BridgedType::Option(crubit_abi_type) => {
                let crubit_abi_type_expr = CrubitAbiTypeToRustExprTokens(crubit_abi_type);
                quote! {
                    // SAFETY: TODO(okabayashi)
                    unsafe {
                        ::crubit_support::bridge::internal::encode(
                            #crubit_abi_type_expr,
                            // TODO(okabayashi): This ptr case can be removed once tuple bridging is supported,
                            // as it only is required in the tuple recursive case.
                            #c_ptr as *mut core::ffi::c_uchar,
                            #rs_value
                        );
                    }
                }
            }
        },
        ValueAbi::LegacyTuple(tuple_tys) => {
            let num_elements = tuple_tys.len();
            let rs_element_names =
                (0..num_elements).map(|i| format_ident!("{local_name_prefix}_{i}")).collect_vec();
            let ptr_member_names =
                (0..num_elements).map(|i| format_ident!("{c_ptr}_{i}")).collect_vec();
            let unpack = quote! {
                let (#(#rs_element_names,)*) = #rs_value;
                let [#(#ptr_member_names),*] = *(#c_ptr as *mut [*mut core::ffi::c_void; #num_elements]);
            };
            let write_elements = (0..num_elements)
                .map(|i| {
                    let elem_ident = &rs_element_names[i];
                    write_rs_value_to_c_abi_ptr(
                        db,
                        &quote! { #elem_ident },
                        elem_ident,
                        &ptr_member_names[i],
                        tuple_tys[i],
                        extern_c_decls,
                        /* is_constructor= */ false,
                    )
                })
                .collect::<Result<TokenStream>>()?;
            quote! {
                #unpack
                #write_elements
            }
        }
        ValueAbi::ByValue | ValueAbi::Array | ValueAbi::ByPointer => write_directly(),
    })
}

/// Formats a thunk implementation in Rust that provides an `extern "C"` ABI for
/// calling a Rust function identified by `fn_def_id`.  `generate_thunk_impl`
/// may panic if `fn_def_id` doesn't identify a function.
///
/// `fully_qualified_fn_name` specifies how the thunk can identify the function
/// to call. Examples of valid arguments:
/// - `::crate_name::some_module::free_function`
/// - `::crate_name::some_module::SomeStruct::method`
/// - `<::crate_name::some_module::SomeStruct as ::core::default::Default>::default`
pub fn generate_thunk_impl<'tcx>(
    db: &BindingsGenerator<'tcx>,
    fn_def_id: DefId,
    sig: &ty::FnSig<'tcx>,
    thunk_name: &str,
    fully_qualified_fn_name: TokenStream,
    is_constructor: bool,
    is_async: bool,
) -> Result<RsSnippet> {
    let tcx = db.tcx();

    // We replace all regions with `'static`. C++ doesn't understand region constraints, so our FFI
    // thunk cannot be dependent upon a particular choice of lifetime parameters. Using `'static`
    // everywhere is the easiest way to allow the thunk to compile regardless of the specific
    // relationship between the lifetime parameters.
    let sig = replace_all_regions_with_static(tcx, *sig);

    let param_names_and_types: Vec<(Ident, Ty)> = {
        let param_names = thunk_param_names(tcx, fn_def_id);
        let param_types = sig.inputs().iter().copied();
        param_names
            .zip(param_types)
            .enumerate()
            .map(|(i, (name, ty))| {
                let has_collision = if let Some(adt_def) = ty.peel_refs().ty_adt_def()
                    && adt_def.is_enum()
                {
                    adt_def
                        .variants()
                        .iter()
                        .any(|v| v.name.as_str() == name.to_string().trim_start_matches("r#"))
                } else {
                    false
                };
                if has_collision {
                    (format_ident!("__param_{i}"), ty)
                } else {
                    (name, ty)
                }
            })
            .collect_vec()
    };

    let mut thunk_params = param_names_and_types
        .iter()
        .map(|(param_name, ty)| {
            let c_abi_type = c_abi_for_param_type(db, *ty)
                .with_context(|| format!("Error handling parameter `{param_name}`"))?;
            Ok(quote! { #param_name: #c_abi_type })
        })
        .collect::<Result<Vec<TokenStream>>>()?;

    let mut extern_c_decls = BTreeSet::new();

    // Convert all parameters from their C ABI types to their Rust types.
    let fn_args_conversions = param_names_and_types
        .iter()
        .map(|(param_name, ty)| {
            convert_value_from_c_abi_to_rust(db, *ty, param_name, &mut extern_c_decls)
        })
        .collect::<Result<Vec<TokenStream>>>()?;

    let uninstantiated_sig = liberate_and_deanonymize_late_bound_regions(
        tcx,
        tcx.fn_sig(fn_def_id).instantiate_identity(),
        fn_def_id,
    );
    let fn_args: Vec<TokenStream> = param_names_and_types
        .iter()
        .enumerate()
        .map(|(i, (rs_name, ty))| -> Result<TokenStream> {
            if let Some(info) = format_type::get_callable_info(db.tcx(), *ty)? {
                let is_generic_param = matches!(
                    uninstantiated_sig.inputs().get(i).map(|t| t.kind()),
                    Some(ty::TyKind::Param(_))
                );
                format_callable_thunk_arg(db, rs_name, is_generic_param, &info)
            } else {
                Ok(quote! { #rs_name })
            }
        })
        .collect::<Result<Vec<TokenStream>>>()?;
    let thunk_return_type;
    let thunk_return_expression;
    if is_async {
        let return_ptr_ident = format_ident!("__ret_ptr");
        thunk_return_type = &db.tokens().unit;
        thunk_params.push(quote! {
            #return_ptr_ident: *mut ::crubit_support::dyn_erased_future::DynErasedFuture<'_>
        });
        thunk_return_expression = quote! {
            // SAFETY: `__ret_ptr` points to a valid, uninitialized crubit::Slot.
            #return_ptr_ident.write(
                ::crubit_support::dyn_erased_future::DynErasedFuture::new(#fully_qualified_fn_name( #( #fn_args ),* ))
            );
        };
    } else {
        let return_abi = classify_value_abi(db, sig.output(), is_constructor)?;
        if matches!(return_abi, ValueAbi::ByValue) {
            // The output is not bridged and is C ABI compatible by-value, so we can just return
            // the result directly, and no out-param is needed.
            thunk_return_type = db.format_ty_for_rs(sig.output())?;
            thunk_return_expression = quote! {
                #fully_qualified_fn_name( #( #fn_args ),* )
            };
        } else {
            let return_ptr_ident = format_ident!("__ret_ptr");
            thunk_return_type = &db.tokens().unit;

            let fn_call_expr = quote! { #fully_qualified_fn_name( #( #fn_args ),* ) };
            match return_abi {
                ValueAbi::Array | ValueAbi::ByPointer => {
                    // Like by-pointer params (see `c_abi_for_param_type`), the out-param is
                    // typed as `*mut T`, so the call result can be written directly into it.
                    let rs_type = db.format_ty_for_rs(sig.output())?;
                    thunk_params.push(quote! { #return_ptr_ident: *mut #rs_type });
                    thunk_return_expression = quote! {
                        #return_ptr_ident.write(#fn_call_expr);
                    };
                }
                _ => {
                    let return_ptr_type = match return_abi {
                        ValueAbi::Bridged(BridgedType::Option(_)) => {
                            // Composable bridging writes its Crubit ABI form in an unsigned char
                            // array.
                            quote! { *mut core::ffi::c_uchar }
                        }
                        _ => quote! { *mut core::ffi::c_void },
                    };
                    thunk_params.push(quote! {
                        #return_ptr_ident: #return_ptr_type
                    });
                    thunk_return_expression = write_rs_value_to_c_abi_ptr(
                        db,
                        &fn_call_expr,
                        &format_ident!("__rs_return_value"),
                        &return_ptr_ident,
                        sig.output(),
                        &mut extern_c_decls,
                        is_constructor,
                    )?;
                }
            }
        }
    }

    let thunk_name = make_rs_ident(thunk_name);
    Ok(RsSnippet::with_extern_c_decls(
        quote! {
            #[unsafe(no_mangle)]
            unsafe extern "C" fn #thunk_name (
                #( #thunk_params ),*
            ) -> #thunk_return_type { unsafe {
                #(#fn_args_conversions)*
                #thunk_return_expression
            } }
        },
        extern_c_decls,
    ))
}

/// Returns the raw pointer spelling of `ty`, if `ty` is a thin Rust reference.
///
/// The `__invoker` of a callable is an `extern "C"` function pointer that is shared with
/// C++, so its signature has to be spelled in a way that both languages agree on for the
/// purposes of cross-language CFI. A Rust reference `&T` is ABI-identical to `*const T`,
/// but the two are *not* encoded identically in the CFI type id: rustc encodes references
/// using a Rust-specific vendor extension (`u3refI..E`), whereas Clang encodes the
/// corresponding C++ pointer as `P..`. Spelling references as raw pointers makes the two
/// sides agree, so that the CFI check on the indirect call through `__invoker` passes.
///
/// Returns `None` for non-references and for wide references (`&str`, `&[T]`,
/// `&dyn Trait`), which are not ABI-compatible with a thin pointer.
fn format_ref_as_raw_ptr_for_invoker<'tcx>(
    db: &BindingsGenerator<'tcx>,
    ty: Ty<'tcx>,
) -> Result<Option<(Mutability, TokenStream)>> {
    let ty::TyKind::Ref(_, referent_ty, mutability) = ty.kind() else {
        return Ok(None);
    };
    if matches!(
        referent_ty.kind(),
        ty::TyKind::Str | ty::TyKind::Slice(_) | ty::TyKind::Dynamic(..)
    ) {
        return Ok(None);
    }
    let referent = format_ty_for_closure_param_rs(db, *referent_ty)?;
    Ok(Some(match mutability {
        Mutability::Mut => (Mutability::Mut, quote! { *mut #referent }),
        Mutability::Not => (Mutability::Not, quote! { *const #referent }),
    }))
}

fn format_callable_thunk_arg<'tcx>(
    db: &BindingsGenerator<'tcx>,
    rs_name: &Ident,
    is_generic_param: bool,
    info: &CallableInfo<'tcx>,
) -> Result<TokenStream> {
    let rs_ret_ty = db.format_ty_for_rs(info.return_ty)?.clone();
    let is_ret_unit = info.return_ty.is_unit();
    let is_ret_c_abi_compat = is_c_abi_compatible_by_value(db, info.return_ty);

    let mut closure_params = Vec::new();
    let mut invoker_param_tys = Vec::new();
    let mut prep_stmts = Vec::new();
    let mut invoker_args = Vec::new();

    for (arg_idx, &param_ty) in info.param_tys.iter().enumerate() {
        let arg_name = format_ident!("__arg_{arg_idx}");
        let rs_param_ty = format_ty_for_closure_param_rs(db, param_ty)?;
        closure_params.push(quote! { #arg_name: #rs_param_ty });

        if is_c_abi_compatible_by_value(db, param_ty) {
            if let Some((mutability, raw_ptr_ty)) = format_ref_as_raw_ptr_for_invoker(db, param_ty)?
            {
                invoker_param_tys.push(raw_ptr_ty);
                invoker_args.push(match mutability {
                    Mutability::Mut => quote! { #arg_name as *mut _ },
                    Mutability::Not => quote! { #arg_name as *const _ },
                });
            } else {
                invoker_param_tys.push(quote! { #rs_param_ty });
                invoker_args.push(quote! { #arg_name });
            }
        } else {
            invoker_param_tys.push(quote! { *mut #rs_param_ty });
            prep_stmts.push(quote! {
                let mut #arg_name = ::core::mem::ManuallyDrop::new(#arg_name);
            });
            invoker_args.push(quote! { &mut *#arg_name as *mut _ });
        }
    }

    let mut full_invoker_param_tys = vec![quote! { *mut core::ffi::c_void }];
    full_invoker_param_tys.extend(invoker_param_tys);

    let mut full_invoker_call_args = vec![quote! { #rs_name.data() }];
    full_invoker_call_args.extend(invoker_args);

    let (invoker_ret_ty, call_body) = if is_ret_c_abi_compat {
        if is_ret_unit {
            (
                db.tokens().unit.clone(),
                quote! {
                    unsafe {
                        __invoker(#( #full_invoker_call_args ),*);
                    }
                },
            )
        } else if let Some((mutability, raw_ptr_ty)) =
            format_ref_as_raw_ptr_for_invoker(db, info.return_ty)?
        {
            let call = quote! { __invoker(#( #full_invoker_call_args ),*) };
            (
                raw_ptr_ty,
                match mutability {
                    Mutability::Mut => quote! { unsafe { &mut *#call } },
                    Mutability::Not => quote! { unsafe { &*#call } },
                },
            )
        } else {
            (
                rs_ret_ty,
                quote! {
                    unsafe {
                        __invoker(#( #full_invoker_call_args ),*)
                    }
                },
            )
        }
    } else {
        full_invoker_param_tys.push(quote! { *mut core::ffi::c_void });
        (
            db.tokens().unit.clone(),
            quote! {
                let mut __ret_storage = ::core::mem::MaybeUninit::<#rs_ret_ty>::uninit();
                unsafe {
                    __invoker(#( #full_invoker_call_args, )* __ret_storage.as_mut_ptr() as *mut _);
                    __ret_storage.assume_init()
                }
            },
        )
    };

    let closure = quote! {
        move |#( #closure_params ),*| {
            #( #prep_stmts )*
            let __invoker: unsafe extern "C" fn(#( #full_invoker_param_tys ),*) -> #invoker_ret_ty =
                unsafe { ::core::mem::transmute(#rs_name.invoker()) };
            #call_body
        }
    };
    if is_generic_param {
        Ok(quote! { #closure })
    } else {
        Ok(match info.kind {
            CallableKind::FnRef => quote! { &#closure },
            CallableKind::FnMutRef => quote! { &mut #closure },
            CallableKind::FnBox | CallableKind::FnMutBox | CallableKind::FnOnceBox => {
                quote! { ::alloc::boxed::Box::new(#closure) }
            }
        })
    }
}

pub struct TraitThunks<'tcx> {
    pub method_name_to_cc_thunk_name: HashMap<Symbol, Ident>,
    pub cc_thunk_decls: CcSnippet<'tcx>,
    pub rs_thunk_impls: RsSnippet,
}

#[allow(clippy::too_many_arguments)]
pub fn generate_trait_thunks<'tcx>(
    db: &BindingsGenerator<'tcx>,
    trait_id: DefId,
    // We do not support other generic args, yet.
    type_args: &[Ty<'tcx>],
    self_ty: Ty<'tcx>,
    def_id: Option<DefId>,
    rs_fully_qualified_name: &TokenStream,
    is_constructor: bool,
    within_template: bool,
) -> Result<TraitThunks<'tcx>> {
    let tcx = db.tcx();
    assert!(tcx.is_trait(trait_id));

    let is_drop_trait = Some(trait_id) == tcx.lang_items().drop_trait();
    if is_drop_trait {
        // To support "drop glue" we don't require that `self_ty` directly implements
        // the `Drop` trait.  Instead we require the caller to check
        // `needs_drop`.
        assert!(self_ty.needs_drop(tcx, TypingEnv::fully_monomorphized()));
    } else if !query_compiler::does_type_implement_trait_with_args(
        tcx,
        self_ty,
        trait_id,
        type_args.iter().copied().map(ty::GenericArg::from),
    ) {
        let display_name = def_id
            .and_then(|id| db.symbol_canonical_name(id).ok())
            .map(|canon| {
                let parts = canon.rs_name_parts().map(|s| format!("{}", s)).collect::<Vec<_>>();
                parts.join("::")
            })
            .unwrap_or_else(|| format!("{self_ty}"));
        let trait_name = tcx.item_name(trait_id);
        bail!("`{display_name}` doesn't implement the `{trait_name}` trait");
    }

    fn is_supported_trait_method<'tcx>(tcx: TyCtxt<'tcx>, method_def_id: DefId) -> bool {
        // We want to check the `self` type of the method (and not the enclosing impl) so that we
        // see Pin<Self>/Box<Self>.
        let fn_sig = normalize_ty(
            tcx,
            tcx.param_env(method_def_id),
            tcx.fn_sig(method_def_id).instantiate_identity(),
        )
        .skip_binder();
        // If our method has no parameters, we treat it as supported.
        let Some(self_ty) = fn_sig.inputs().first() else {
            return true;
        };
        // We don't support trait methods that use `Box<Self>` or `Pin<Self>` yet.
        self_ty.pinned_ty().is_none() && self_ty.boxed_ty().is_none()
    }
    let substs = tcx.mk_args_trait(self_ty, type_args.iter().copied().map(ty::GenericArg::from));

    let mut method_name_to_cc_thunk_name = HashMap::new();
    let mut cc_thunk_decls = CcSnippet::default();
    let mut rs_thunk_impls = RsSnippet::default();
    let methods = tcx
        .associated_items(trait_id)
        .in_definition_order()
        .filter(|item| matches!(item.kind, ty::AssocKind::Fn { .. }))
        .filter(|item| is_supported_trait_method(tcx, item.def_id));
    for method in methods {
        let generics = tcx.generics_of(method.def_id);
        if generics.own_params.iter().any(|p| p.kind.is_ty_or_const()) {
            // Note that lifetime-generic methods are ok:
            // * they are handled by `generate_thunk_decl` and `generate_thunk_impl`
            // * the lifetimes are erased by `ty::Instance::mono` and *seem* to be erased by
            //   `ty::Instance::new`
            panic!(
                "So far callers of `generate_trait_thunks` didn't need traits with \
                      methods that are type-generic or const-generic"
            );
        }
        assert!(generics.has_self);

        let thunk_name = make_thunk_name(db, ThunkKind::TraitMethod { method, substs });

        // We normalize here to expand associated types to their underlying type.
        let sig_mid = liberate_and_deanonymize_late_bound_regions(
            tcx,
            tcx.fn_sig(method.def_id).instantiate(tcx, substs),
            method.def_id,
        );
        let sig_mid = try_normalize(tcx, TypingEnv::non_body_analysis(tcx, method.def_id), sig_mid)
            .expect("Normalization should succeed since this code typechecked");

        let thunk_name_cc_ident = format_cc_ident(&thunk_name)?;
        let is_async = dyn_erased_future_output_ty(tcx, sig_mid.output()).is_some();
        cc_thunk_decls += generate_thunk_decl(
            db,
            &sig_mid,
            &thunk_name_cc_ident,
            /* has_self_param= */ method.is_method(),
            is_constructor,
            within_template,
            is_async,
        )?;
        method_name_to_cc_thunk_name.insert(method.name(), thunk_name_cc_ident);

        rs_thunk_impls += if is_drop_trait {
            // Manually formatting (instead of depending on `generate_thunk_impl`)
            // to avoid https://doc.rust-lang.org/error_codes/E0040.html
            let thunk_name = make_rs_ident(&thunk_name);
            let struct_name = &rs_fully_qualified_name;
            RsSnippet::new(quote! {
                #[unsafe(no_mangle)]
                extern "C" fn #thunk_name(__self: *mut #struct_name) {
                    unsafe { ::core::ptr::drop_in_place(__self) };
                }
            })
        } else {
            let fully_qualified_trait_name = db.symbol_canonical_name(trait_id)?.format_for_rs();
            let method_name = make_rs_ident(method.name().as_str());
            let args = type_args
                .iter()
                .map(|ty| {
                    let static_ty = replace_all_regions_with_static(tcx, *ty);
                    // Check our type has no variables.
                    assert!(
                        !static_ty.flags().contains(
                            ty::TypeFlags::HAS_PARAM
                                | ty::TypeFlags::HAS_INFER
                                | ty::TypeFlags::HAS_PLACEHOLDER
                                | ty::TypeFlags::HAS_FREE_REGIONS
                        ),
                        "Generic types are not supported in trait impls yet."
                    );
                    db.format_ty_for_rs(static_ty)
                })
                .collect::<Result<Vec<_>>>()?;
            let generics = if args.is_empty() {
                quote! {}
            } else {
                quote! { < #( #args ),* > }
            };

            let struct_name = &rs_fully_qualified_name;
            let fully_qualified_fn_name = quote! {
                <#struct_name as #fully_qualified_trait_name #generics >::#method_name
            };
            generate_thunk_impl(
                db,
                method.def_id,
                &sig_mid,
                &thunk_name,
                fully_qualified_fn_name,
                is_constructor,
                is_async,
            )?
            .into_deduplicated_thunk(Symbol::intern(&thunk_name))
        };
    }

    Ok(TraitThunks { method_name_to_cc_thunk_name, cc_thunk_decls, rs_thunk_impls })
}

pub enum ThunkKind<'tcx> {
    Function { def_id: DefId, export_name: Option<Symbol>, substs: GenericArgs<'tcx> },
    TraitMethod { method: &'tcx ty::AssocItem, substs: GenericArgs<'tcx> },
}

pub fn make_thunk_name<'tcx>(db: &BindingsGenerator<'tcx>, kind: ThunkKind<'tcx>) -> String {
    let tcx = db.tcx();
    let is_golden_test = db.is_golden_test();
    let target_path_mangled_hash = if is_golden_test {
        "".to_string()
    } else {
        format!("{:x}_", tcx.stable_crate_id(db.source_crate_num()))
    };

    let details = match kind {
        ThunkKind::Function { def_id, export_name, substs } => {
            function_symbol_name(db, def_id, export_name, substs)
        }
        ThunkKind::TraitMethod { method, substs } => {
            if is_golden_test {
                let trait_id = tcx.parent(method.def_id);
                let trait_name = db
                    .symbol_unqualified_name(trait_id)
                    .unwrap_or_else(|| {
                        panic!(
                            "Traits are assumed to always have a name {}",
                            tcx.def_path_str(trait_id)
                        )
                    })
                    .rs_name
                    .to_string();
                let method_symbol = method.name();
                let method_name = method_symbol.as_str();
                let args = substs.iter().map(|arg| arg.to_string()).collect_vec();
                format!("{}_{}_{}", trait_name, method_name, args.join("_"))
            } else {
                let instance = ty::Instance::new_raw(method.def_id, substs);

                let symbol = tcx.symbol_name(instance);
                symbol.name.to_string()
            }
        }
    };

    format!("__crubit_thunk_{}{}", target_path_mangled_hash, escape_non_identifier_chars(&details))
}

pub fn trait_method_thunk_name<'tcx>(
    db: &BindingsGenerator<'tcx>,
    trait_id: DefId,
    method_name: &str,
    self_ty: Ty<'tcx>,
    type_args: &[Ty<'tcx>],
) -> Result<String> {
    let tcx = db.tcx();
    let method = tcx
        .associated_items(trait_id)
        .in_definition_order()
        .find(|item| {
            item.name().as_str() == method_name && matches!(item.kind, ty::AssocKind::Fn { .. })
        })
        .ok_or_else(|| {
            anyhow!("Trait `{}` missing method `{method_name}`", tcx.def_path_str(trait_id))
        })?;
    let substs = tcx.mk_args_trait(self_ty, type_args.iter().copied().map(ty::GenericArg::from));
    Ok(make_thunk_name(db, ThunkKind::TraitMethod { method, substs }))
}

pub fn function_symbol_name<'tcx>(
    db: &BindingsGenerator<'tcx>,
    def_id: DefId,
    export_name: Option<Symbol>,
    generic_args: GenericArgs<'tcx>,
) -> String {
    let tcx = db.tcx();
    if db.is_golden_test() {
        if let Some(export_name) = export_name {
            export_name.to_string()
        } else {
            let def_name = db
                .symbol_unqualified_name(def_id)
                .unwrap_or_else(|| {
                    panic!(
                        "Functions are assumed to always have a name {}",
                        tcx.def_path_str(def_id)
                    )
                })
                .rs_name
                .to_string();
            let base_name = tcx
                .trait_impl_of_assoc(def_id)
                .map(|impl_id| {
                    let trait_ref = normalize_ty(
                        tcx,
                        tcx.param_env(impl_id),
                        tcx.impl_trait_ref(impl_id).instantiate_identity(),
                    );
                    let trait_id = trait_ref.def_id;
                    let trait_name = db
                        .symbol_unqualified_name(trait_id)
                        .unwrap_or_else(|| {
                            panic!(
                                "Traits are assumed to always have a name {}",
                                tcx.def_path_str(trait_id)
                            )
                        })
                        .rs_name
                        .to_string();
                    let trait_args =
                        trait_ref.args.iter().map(|arg| format!("{}", arg)).collect_vec();
                    if trait_args.is_empty() {
                        format!("{}_{}", trait_name, def_name)
                    } else {
                        format!("{}_{}_{}", trait_name, def_name, trait_args.join("_"))
                    }
                })
                .unwrap_or(def_name);

            let args = generic_args.iter().map(|arg| format!("{}", arg)).collect_vec();
            if args.is_empty() {
                base_name
            } else {
                format!("{}_{}", base_name, args.join("_"))
            }
        }
    } else {
        let typing_env = ty::TypingEnv::non_body_analysis(tcx, def_id);
        let span = tcx.def_span(def_id);
        let instance = ty::Instance::expect_resolve(tcx, typing_env, def_id, generic_args, span);
        tcx.symbol_name(instance).name.to_string()
    }
}

pub fn fn_arg_idents(tcx: TyCtxt, def_id: DefId) -> Vec<Option<rustc_span::Ident>> {
    match tcx.def_kind(def_id) {
        DefKind::Ctor { .. } => {
            // Documentation of `skip_binder` says that accessing generic args in the returned value
            // is generally incorrect, but specifically points out that it should be okay to use
            // it to get the number of arguments of an `FnSig`.
            let arg_count = tcx.fn_sig(def_id).skip_binder().inputs().skip_binder().len();
            vec![None; arg_count]
        }
        _ => tcx.fn_arg_idents(def_id).iter().cloned().collect_vec(),
    }
}

/// Formats `::crubit::DynErasedFuture<T>` for an async function whose future yields `output_ty`.
pub fn format_dyn_erased_future_ty<'tcx>(
    db: &BindingsGenerator<'tcx>,
    output_ty: Ty<'tcx>,
    prereqs: &mut CcPrerequisites<'tcx>,
) -> Result<TokenStream> {
    let cc_ret_ty =
        db.format_ty_for_cc(output_ty, TypeLocation::ClosureReturn)?.into_tokens(prereqs);
    prereqs.includes.insert(db.support_header("rs/dyn_erased_future.h"));
    Ok(quote! { ::crubit::DynErasedFuture<#cc_ret_ty> })
}

/// Returns `T` if Crubit binds `ty` as `crubit::DynErasedFuture<T>` in C++, i.e. if `ty` is
/// either:
///
/// * `impl Future<Output = T>`, which includes what `async fn f() -> T` returns, or
/// * `Pin<Box<dyn Future<Output = T>>>`.
pub fn dyn_erased_future_output_ty<'tcx>(tcx: TyCtxt<'tcx>, ty: Ty<'tcx>) -> Option<Ty<'tcx>> {
    impl_future_output_ty(tcx, ty).or_else(|| pinned_box_dyn_future_output_ty(tcx, ty))
}

/// Returns `T` if `ty` is `impl Future<Output = T>`.
fn impl_future_output_ty<'tcx>(tcx: TyCtxt<'tcx>, ty: Ty<'tcx>) -> Option<Ty<'tcx>> {
    // Check that `ty` is an `impl Trait` opaque type (from `-> impl ...` or `async fn`), and
    // look up the `DefId` of `core::future::Future::Output`.
    let alias_ty = ty_as_alias_ty(ty)?;
    let opaque_def_id = alias_ty_as_opaque_def_id(tcx, alias_ty)?;
    let future_output_id = tcx.lang_items().future_output()?;

    // Walk the bounds on `impl ...` (e.g. `Future`, `Future::Output = ...`, `Send`), substituting
    // concrete generic arguments (`alias_ty.args`) into each bound. For example, on `impl<U>
    // Foo<U>` with `fn get(self) -> impl Future<Output = U>`, instantiating `Foo<i32>::get`
    // substitutes `U = i32`, turning `Future::Output = U` into `Future::Output = i32`.
    tcx.explicit_item_bounds(opaque_def_id).iter_instantiated_copied(tcx, alias_ty.args).find_map(
        |unnormalized| {
            // Resolve any associated types inside the bound (e.g. turning
            // `Future::Output = <std::vec::IntoIter<i32> as Iterator>::Item` into
            // `Future::Output = i32`).
            let (clause, _span) = normalize_ty(tcx, tcx.param_env(opaque_def_id), unnormalized);

            // Match the associated-type bound `<_ as Future>::Output = T` (from
            // `impl Future<Output = T>`, as opposed to e.g. `<_ as FnOnce<()>>::Output = T`
            // from `impl FnOnce() -> T`) and return `T`.
            match clause.kind().skip_binder() {
                ty::ClauseKind::Projection(projection)
                    if projection.def_id() == future_output_id =>
                {
                    projection.term.as_type()
                }
                _ => None,
            }
        },
    )
}

/// Returns `T` if `ty` is `Pin<Box<dyn Future<Output = T>>>`.
fn pinned_box_dyn_future_output_ty<'tcx>(tcx: TyCtxt<'tcx>, ty: Ty<'tcx>) -> Option<Ty<'tcx>> {
    // Check that `ty` is `Pin<Box<dyn ...>>` and get the bounds of `dyn ...` (e.g. `Future`,
    // `Future::Output = T`, `Send`), and look up the `DefId` of `core::future::Future::Output`.
    let ty::TyKind::Dynamic(predicates, ..) = ty.pinned_ty()?.boxed_ty()?.kind() else {
        return None;
    };
    let future_output_id = tcx.lang_items().future_output()?;

    // Match the associated-type bound `Future::Output = T` (from `dyn Future<Output = T>`, as
    // opposed to e.g. `FnOnce::Output = T` from `dyn FnOnce() -> T`). Skipping the `for<'a>`
    // binder is fine because `Future` has no lifetime parameters, so rustc rejects
    // `dyn for<'a> Future<Output = &'a T>` (E0582) and `T` can't mention a bound lifetime.
    let unnormalized_output_ty = predicates.projection_bounds().find_map(|projection| {
        let projection = projection.skip_binder();
        if projection.def_id == future_output_id {
            projection.term.as_type()
        } else {
            None
        }
    })?;

    // Resolve any associated types in `T` (e.g. turning
    // `<std::vec::IntoIter<i32> as Iterator>::Item` into `i32`) so callers like `is_bridged_type`
    // see the concrete output type rather than an unnormalized projection.
    try_normalize_non_body(tcx, ty::ParamEnv::empty(), unnormalized_output_ty).ok()
}

pub fn thunk_qualifier(core: &AdtCoreBindings<'_>) -> TokenStream {
    if core.def_id.is_none() {
        quote! { ::__crubit_internal }
    } else {
        quote! { __crubit_internal }
    }
}

/// Returns a vector of identifiers `{prefix}_{i}` for `i` in `[0, n)`.
fn ident_for_each(prefix: &str, n: usize) -> Vec<Ident> {
    (0..n).map(|i| expect_format_cc_ident(&format!("{prefix}_{i}"))).collect()
}

/// Returns a `static_assert` verifying that a `cpp_layout_equivalent` type has the same size and
/// alignment in C++ as in Rust.
fn check_cpp_layout_equivalent_type_layout<'tcx>(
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
            if let ty::TyKind::Adt(adt, _) = ty.kind()
                && (matches_qualified_name(db, adt.did(), &["ctor", "RvalueReference"])
                    || matches_qualified_name(db, adt.did(), &["ctor", "ByValue"]))
            {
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
                    includes,
                    statements,
                )?;
                if matches!(tuple_tys[i].kind(), ty::TyKind::Tuple(_)) {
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
            if ty.ty_adt_def().is_some() && !db.is_cpp_move_constructible(ty) {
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
        if let Some((_region, target_ty, mutability)) = as_ref_or_pinned_ref(param.ty) {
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

    // Inherent methods become methods on a class with access to `this` (unlike trait methods), so
    // we handle them specially.
    pub fn is_inherent_self_method(&self) -> bool {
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
    } else if matches!(
        classify_value_abi(db, rs_return_type, /* is_constructor= */ false)?,
        ValueAbi::ByValue
    ) {
        // C++ compilers can emit diagnostics if a function marked [[noreturn]] looks like it
        // might return. In this scenario, we just call the (also [[noreturn]]) thunk.
        let return_expr = if rs_return_type.is_never() {
            quote! {}
        } else {
            quote! {return}
        };
        quote! {
            #return_expr #qualifier::#thunk_name(#( #thunk_args ),*);
        }
    } else {
        let ReturnConversion { storage_name, unpack_expr } = cc_return_value_from_c_abi(
            db,
            expect_format_cc_ident("return_value"),
            rs_return_type,
            &mut prereqs,
            &mut tokens,
            TypeLocation::FnReturn,
        )?;
        thunk_args.push(quote! { #storage_name });
        // We don't have to worry about the [[noreturn]] situation described above because all
        // [[noreturn]] functions will take that branch.
        quote! {
            #qualifier::#thunk_name(#( #thunk_args ),*);
            return #unpack_expr;
        }
    };

    tokens.extend(return_body);
    Ok(CcSnippet { prereqs, tokens })
}

pub fn format_variant_ctor_cc_name(variant_name: &str) -> String {
    format!("Make{variant_name}")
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
