// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use arc_anyhow::{bail, Result};
use crubit_abi_type::{
    CrubitAbiType, CrubitAbiTypeToCppExprTokens, CrubitAbiTypeToCppTokens,
    CrubitAbiTypeToRustExprTokens, CrubitAbiTypeToRustTokens,
};
use database::db::BindingsGenerator;
use database::rs_snippet::{BackingType, Callable, FnTrait, PassingConvention, RsTypeKind};
use ir::BazelLabel;
use proc_macro2::{Ident, TokenStream};
use quote::{format_ident, quote};

pub const CRUBIT_ANY_INVOCABLE_SUPPORT_HEADER: Option<&str> =
    option_env!("CRUBIT_ANY_INVOCABLE_SUPPORT_HEADER");

/// Generates the `CrubitAbiType` for callables.
pub fn callable_crubit_abi_type(
    db: &BindingsGenerator,
    callable: &Callable,
) -> Result<CrubitAbiType> {
    if let (BackingType::AnyInvocable { .. }, None) =
        (&callable.backing_type, CRUBIT_ANY_INVOCABLE_SUPPORT_HEADER)
    {
        bail!("absl::AnyInvocable appears in the C++ API, but CRUBIT_ANY_INVOCABLE_SUPPORT_HEADER is not set. It should be set as a path to a .h file.");
    }
    let dyn_fn_spelling = callable.dyn_fn_spelling(db);

    let any_invocable_crate = db
        .ir()
        .crate_name(&BazelLabel::from("@abseil-cpp//absl/functional:any_invocable"))
        .map(|ident| quote! { ::#ident })
        .unwrap_or_else(|| quote! { ::any_invocable });

    let rust_type_tokens = match &callable.backing_type {
        BackingType::DynCallable => quote! {
            ::dyn_callable_rs::DynCallableAbi<#dyn_fn_spelling>
        },
        BackingType::AnyInvocable { .. } => quote! {
            #any_invocable_crate::AnyInvocableAbi<#dyn_fn_spelling>
        },
        BackingType::FunctionRef { lifetime: _ }
        | BackingType::FnRef { lifetime: _ }
        | BackingType::StdFunctionRef { lifetime: _ } => {
            let dyn_fn_spelling_static = callable.dyn_fn_spelling_static(db);
            quote! {
                ::crubit_support::bridge::FunctionRefAbi<'static, #dyn_fn_spelling_static>
            }
        }
    };

    let on_empty_tokens = {
        let rust_return_type_fragment = callable.rust_return_type_fragment(db);
        let param_type_tokens =
            callable.param_types.iter().map(|param_ty| param_ty.to_token_stream(db));

        quote! {
            ::alloc::boxed::Box::new(|#(_: #param_type_tokens),*| #rust_return_type_fragment {
                ::core::panic!("moved-from value")
            })
        }
    };

    let rust_expr_tokens = match &callable.backing_type {
        BackingType::DynCallable => quote! {
            ::dyn_callable_rs::DynCallableAbi::<#dyn_fn_spelling>::new(
                #on_empty_tokens,
            )
        },
        BackingType::AnyInvocable { invoke_any_invocable_ident } => {
            let make_cpp_invoker_tokens =
                generate_make_cpp_invoker_tokens(db, callable, invoke_any_invocable_ident)?;
            quote! {
                #any_invocable_crate::AnyInvocableAbi::<#dyn_fn_spelling>::new(
                    #on_empty_tokens,
                    #make_cpp_invoker_tokens,
                )
            }
        }
        BackingType::FunctionRef { lifetime }
        | BackingType::FnRef { lifetime }
        | BackingType::StdFunctionRef { lifetime } => quote! {
            ::crubit_support::bridge::FunctionRefAbi::<#lifetime, #dyn_fn_spelling>::new()
        },
    };

    let qualifier = match callable.cpp_fn_trait {
        FnTrait::Fn => quote! { const },
        FnTrait::FnMut => quote! {},
        FnTrait::FnOnce => quote! { && },
    };

    let cpp_return_type =
        cpp_type_name::format_cpp_type_with_references(&callable.return_type, db)?;
    let cpp_param_types = callable
        .param_types
        .iter()
        .map(|param_ty| cpp_type_name::format_cpp_type_with_references(param_ty, db))
        .collect::<Result<Vec<_>>>()?;

    let noexcept = if callable.is_noexcept {
        quote! { noexcept }
    } else {
        quote! {}
    };

    let cpp_fn_sig = quote! {
        #cpp_return_type(#(#cpp_param_types),*) #qualifier #noexcept
    };
    let cpp_type_tokens = match &callable.backing_type {
        BackingType::DynCallable => quote! {
            ::rs::internal_dyn_callable::DynCallableAbi<#cpp_fn_sig>
        },
        BackingType::AnyInvocable { .. } => quote! {
            ::crubit::AnyInvocableAbi<#cpp_fn_sig>
        },
        BackingType::FunctionRef { .. } => quote! {
            ::crubit::CallableRefAbi<::absl::FunctionRef<#cpp_fn_sig>>
        },
        BackingType::FnRef { .. } => quote! {
            ::crubit::CallableRefAbi<::rs::FnRef<#cpp_fn_sig>>
        },
        BackingType::StdFunctionRef { .. } => quote! {
            ::crubit::CallableRefAbi<::std::function_ref<#cpp_fn_sig>>
        },
    };

    let cpp_expr_tokens = {
        let invoker_function_pointer =
            generate_invoker_function_pointer(db, callable, &cpp_param_types, &cpp_return_type)?;
        // Borrowed callables point directly at the Rust fat pointer stored in the bridge buffer,
        // which outlives the C++ call. The invoker is a stateless C++ lambda that calls the Rust
        // invoker directly, so every indirect call stays C++-to-C++ for CFI purposes.
        match &callable.backing_type {
            BackingType::FunctionRef { .. } => {
                return Ok(CrubitAbiType::Callable {
                    rust_type_tokens,
                    rust_expr_tokens,
                    cpp_expr_tokens: quote! {
                        #cpp_type_tokens(
                            [](const void* state) -> ::absl::FunctionRef<#cpp_fn_sig> {
                                static constexpr auto kInvoker = +#invoker_function_pointer;
                                return ::absl::FunctionRef<#cpp_fn_sig>(
                                    ::absl::nontype<kInvoker>,
                                    static_cast<const unsigned char*>(state));
                            }
                        )
                    },
                    cpp_type_tokens,
                });
            }
            BackingType::FnRef { .. } => {
                return Ok(CrubitAbiType::Callable {
                    rust_type_tokens,
                    rust_expr_tokens,
                    cpp_expr_tokens: quote! {
                        #cpp_type_tokens(
                            [](const void* state) -> ::rs::FnRef<#cpp_fn_sig> {
                                return ::rs::internal::MakeFnRef<#cpp_fn_sig>(
                                    const_cast<void*>(state),
                                    +#invoker_function_pointer);
                            }
                        )
                    },
                    cpp_type_tokens,
                });
            }
            BackingType::StdFunctionRef { .. } => {
                return Ok(CrubitAbiType::Callable {
                    rust_type_tokens,
                    rust_expr_tokens,
                    cpp_expr_tokens: quote! {
                        #cpp_type_tokens(
                            [](const void* state) -> ::std::function_ref<#cpp_fn_sig> {
                                static constexpr auto kInvoker = +#invoker_function_pointer;
                                return ::std::function_ref<#cpp_fn_sig>(
                                    ::std::constant_wrapper<kInvoker>{},
                                    static_cast<const unsigned char*>(state));
                            }
                        )
                    },
                    cpp_type_tokens,
                });
            }
            BackingType::DynCallable | BackingType::AnyInvocable { .. } => {}
        }
        let manager_ident = &callable.manager_ident;

        // As with the invoker, we cannot pass the Rust manager function pointer directly: C++
        // calls it indirectly through `ManagerType*`, and the CFI type id that rustc assigns to
        // the Rust definition does not match the one Clang expects for `ManagerType`. Wrapping it
        // in a C++ lambda gives the indirect call a C++ target, and the call into Rust becomes a
        // direct call, which CFI does not check.
        //
        // TODO(b/574602051): Once rustc can encode `dyn_callable_rs::FunctionToCall` to match
        // Clang's `absl::internal_any_invocable::FunctionToCall`, give it a `#[cfi_encoding]` and
        // pass `#manager_ident` directly instead of wrapping it.
        quote! {
            #cpp_type_tokens(
                [](
                    ::absl::internal_any_invocable::FunctionToCall operation,
                    ::absl::internal_any_invocable::TypeErasedState* from,
                    ::absl::internal_any_invocable::TypeErasedState* to
                ) noexcept {
                    #manager_ident(operation, from, to);
                },
                #invoker_function_pointer
            )
        }
    };

    Ok(CrubitAbiType::Callable {
        rust_type_tokens,
        rust_expr_tokens,
        cpp_type_tokens,
        cpp_expr_tokens,
    })
}

/// Generates the function pointer object that the callable will use in operator()().
///
/// This will often produce tokens of the form:
///
/// ```cpp
/// [](
///     ::absl::internal_any_invocable::TypeErasedState* state
///     ::absl::internal_any_invocable::ForwardedParameterType<P>...,
/// ) noexcept -> R {
///     // impl
/// }
/// ```
///
/// This lambda accepts and returns idiomatic C++ values, and is responsible for preparing arguments
/// to be passed to Rust via the C ABI, invoking a statically-known forward-declared thunk which
/// is linked to a Rust definition, and then converting the return value back into an idiomatic C++
/// value.
fn generate_invoker_function_pointer(
    db: &BindingsGenerator,
    callable: &Callable,
    cpp_param_types: &[TokenStream],
    cpp_return_type: &TokenStream,
) -> Result<TokenStream> {
    let invoker_ident = &callable.invoker_ident;
    // Even if the callable has all C ABI compatible inputs and outputs, we cannot pass the function
    // pointer directly because cfi doesn't recognize Rust function pointers as safe.
    let param_idents =
        (0..callable.param_types.len()).map(|i| format_ident!("param_{i}")).collect::<Vec<_>>();

    let mut arg_transforms = quote! {};
    let mut arg_exprs = Vec::with_capacity(param_idents.len());
    for (i, param_ty) in callable.param_types.iter().enumerate() {
        let param_ident = &param_idents[i];

        match param_ty.passing_convention() {
            PassingConvention::AbiCompatible | PassingConvention::OwnedPtr => {
                if param_ty.as_rvalue_referee().is_some() {
                    arg_exprs.push(quote! { std::move(#param_ident) });
                } else {
                    arg_exprs.push(quote! { #param_ident });
                }
            }
            PassingConvention::LayoutCompatible => {
                let arg_ident = format_ident!("stack_param_{i}");
                let cpp_param_type = &cpp_param_types[i];
                arg_transforms.extend(quote! {
                    ::crubit::Slot<#cpp_param_type> #arg_ident(std::move(#param_ident));
                });
                arg_exprs.push(quote! { #arg_ident.Get() });
            }
            PassingConvention::ComposablyBridged => {
                let crubit_abi_type = db.crubit_abi_type(param_ty.clone())?;
                let crubit_abi_type_tokens = CrubitAbiTypeToCppTokens(crubit_abi_type);
                let crubit_abi_type_expr_tokens = CrubitAbiTypeToCppExprTokens(crubit_abi_type);
                let arg_ident = format_ident!("bridge_param_{i}");
                arg_transforms.extend(quote! {
                    unsigned char #arg_ident[#crubit_abi_type_tokens::kSize];
                    ::crubit::internal::Encode(#crubit_abi_type_expr_tokens, #arg_ident, ::std::move(#param_ident));
                });
                arg_exprs.push(quote! { #arg_ident });
            }
            PassingConvention::Ctor => {
                bail!("Ctor not supported");
            }
            PassingConvention::AbslOptionalRef => {
                bail!("`absl::optional_ref` is not yet supported in callable signatures");
            }
            PassingConvention::Void => bail!("parameter types cannot be void"),
        }
    }

    let out_param_arg = match callable.return_type.passing_convention() {
        PassingConvention::AbiCompatible
        | PassingConvention::Void
        | PassingConvention::OwnedPtr => None,
        PassingConvention::LayoutCompatible => {
            arg_transforms.extend(quote! {
                ::crubit::Slot<#cpp_return_type> out;
            });
            Some(quote! { , out.Get() })
        }
        PassingConvention::ComposablyBridged => {
            let crubit_abi_type = db.crubit_abi_type(RsTypeKind::clone(&callable.return_type))?;
            let crubit_abi_type_tokens = CrubitAbiTypeToCppTokens(crubit_abi_type);
            arg_transforms.extend(quote! {
                unsigned char out[#crubit_abi_type_tokens::kSize];
            });
            Some(quote! { , out })
        }
        PassingConvention::Ctor => {
            bail!("Ctor not supported");
        }
        PassingConvention::AbslOptionalRef => {
            bail!("`absl::optional_ref` is not yet supported in callable signatures");
        }
    };

    let mut invoke_ffi_and_transform_to_cpp = quote! {
        #invoker_ident(state #(, #arg_exprs)* #out_param_arg);
    };

    match callable.return_type.passing_convention() {
        PassingConvention::AbiCompatible | PassingConvention::OwnedPtr => {
            // Return the result.
            invoke_ffi_and_transform_to_cpp = quote! {
                return #invoke_ffi_and_transform_to_cpp
            };
        }
        PassingConvention::LayoutCompatible => {
            // The caller has finished initializing the return value, so we just
            // need to take ownership of it.
            invoke_ffi_and_transform_to_cpp.extend(quote! {
                return std::move(out).AssumeInitAndTakeValue();
            });
        }
        PassingConvention::ComposablyBridged => {
            let crubit_abi_type = db.crubit_abi_type(RsTypeKind::clone(&callable.return_type))?;
            let crubit_abi_type_tokens = CrubitAbiTypeToCppTokens(crubit_abi_type);
            let crubit_abi_type_expr_tokens = CrubitAbiTypeToCppExprTokens(crubit_abi_type);
            invoke_ffi_and_transform_to_cpp.extend(quote! {
                // Because our bridge buffer is named `out`
                return ::crubit::internal::Decode<#crubit_abi_type_tokens>(#crubit_abi_type_expr_tokens, out);
            });
        }
        PassingConvention::Ctor => {
            bail!("Ctor not supported");
        }
        PassingConvention::AbslOptionalRef => {
            bail!("`absl::optional_ref` is not yet supported in callable signatures");
        }
        PassingConvention::Void => {
            // No need to return anything.
        }
    }

    match callable.backing_type {
        BackingType::DynCallable | BackingType::AnyInvocable { .. } => Ok(quote! {
            [](
                ::absl::internal_any_invocable::TypeErasedState* state
                #(
                    , ::absl::internal_any_invocable::ForwardedParameterType<#cpp_param_types> #param_idents
                )*
            ) noexcept -> #cpp_return_type {
                #arg_transforms

                #invoke_ffi_and_transform_to_cpp
            }
        }),
        BackingType::FunctionRef { .. } | BackingType::StdFunctionRef { .. } => Ok(quote! {
            [](
                const unsigned char* state
                #(
                    , #cpp_param_types #param_idents
                )*
            ) noexcept -> #cpp_return_type {
                #arg_transforms
                #invoke_ffi_and_transform_to_cpp
            }
        }),
        BackingType::FnRef { .. } => Ok(quote! {
            [](
                void* state
                #(
                    , #cpp_param_types #param_idents
                )*
            ) noexcept -> #cpp_return_type {
                #arg_transforms
                #invoke_ffi_and_transform_to_cpp
            }
        }),
    }
}

/// Generates the `make_cpp_invoker` function for AnyInvocable.
///
/// It's a closure that takes a manager and an invoker, and produces a boxed dyn fn that uses the
/// manager and invoker to do the actual work.
///
/// The produced function needs to know how to convert values to and from C++.
fn generate_make_cpp_invoker_tokens(
    db: &BindingsGenerator,
    callable: &Callable,
    invoke_any_invocable_ident: &Ident,
) -> Result<TokenStream> {
    let any_invocable_crate = db
        .ir()
        .crate_name(&BazelLabel::from("@abseil-cpp//absl/functional:any_invocable"))
        .map(|ident| quote! { ::#ident })
        .unwrap_or_else(|| quote! { ::any_invocable });

    let rust_return_type_fragment = callable.rust_return_type_fragment(db);

    let mut params = Vec::with_capacity(callable.param_types.len());
    let mut arg_exprs = Vec::with_capacity(callable.param_types.len());
    // We are the caller
    for (i, param_ty) in callable.param_types.iter().enumerate() {
        let param_ident = format_ident!("param_{i}");
        let rust_param_type = param_ty.to_token_stream(db);

        match param_ty.passing_convention() {
            PassingConvention::AbiCompatible => {
                params.push(quote! { #param_ident: #rust_param_type });
                arg_exprs.push(quote! { #param_ident });
            }
            PassingConvention::LayoutCompatible => {
                params.push(quote! { #param_ident: #rust_param_type });
                arg_exprs.push(quote! { ::core::mem::MaybeUninit::new(#param_ident).as_mut_ptr() });
            }
            PassingConvention::ComposablyBridged => {
                let crubit_abi_type = db.crubit_abi_type(param_ty.clone())?;
                let crubit_abi_type_tokens = CrubitAbiTypeToRustTokens(crubit_abi_type);
                let crubit_abi_type_expr_tokens = CrubitAbiTypeToRustExprTokens(crubit_abi_type);

                params.push(quote! { #param_ident: #rust_param_type });
                // For arguments that are bridge types, we encode the
                // Rust value into a buffer and then the argument is a pointer to that buffer.
                arg_exprs.push(quote! {
                    ::crubit_support::bridge::unstable_encode!(@ #crubit_abi_type_expr_tokens, #crubit_abi_type_tokens, #param_ident)
                        .as_ptr() as *const u8
                });
            }
            PassingConvention::Ctor => {
                bail!("Ctor not supported");
            }
            PassingConvention::OwnedPtr => {
                params.push(quote! { #param_ident: #rust_param_type });
                arg_exprs.push(quote! {
                    // SAFETY: Transmuting from a repr(transparent) struct that wraps the pointer.
                    unsafe { ::core::mem::transmute(#param_ident) }
                });
            }
            PassingConvention::AbslOptionalRef => {
                bail!("`absl::optional_ref` is not yet supported in callable signatures");
            }
            PassingConvention::Void => bail!("parameter types cannot be void"),
        }
    }

    // Prepare an out param for the return value.
    match callable.return_type.passing_convention() {
        PassingConvention::AbiCompatible => {}
        PassingConvention::Void => {}
        PassingConvention::LayoutCompatible => {
            arg_exprs.push(quote! { out.as_mut_ptr() });
        }
        PassingConvention::ComposablyBridged => {
            arg_exprs.push(quote! { out });
        }
        PassingConvention::Ctor => {
            bail!("Ctor not supported");
        }
        PassingConvention::OwnedPtr => {}
        PassingConvention::AbslOptionalRef => {
            bail!("`absl::optional_ref` is not yet supported in callable signatures");
        }
    };

    let mut invoke_ffi_and_transform_to_rust = quote! {
        unsafe {
            crate::detail::#invoke_any_invocable_ident(::cc_std::std::unique_ptr::as_ptr(&raw_any_invocable) as *mut _ #(, #arg_exprs)*)
        }
    };

    match callable.return_type.passing_convention() {
        PassingConvention::AbiCompatible => {
            // invoke_ffi_and_transform_to_rust is already a trailing expr.
        }
        PassingConvention::LayoutCompatible => {
            invoke_ffi_and_transform_to_rust = quote! {
                let mut out = ::core::mem::MaybeUninit::uninit();
                #invoke_ffi_and_transform_to_rust;
                unsafe { out.assume_init() }
            }
        }
        PassingConvention::ComposablyBridged => {
            let crubit_abi_type = db.crubit_abi_type(callable.return_type.as_ref().clone())?;
            let crubit_abi_type_tokens = CrubitAbiTypeToRustTokens(crubit_abi_type);
            let crubit_abi_type_expr_tokens = CrubitAbiTypeToRustExprTokens(crubit_abi_type);
            invoke_ffi_and_transform_to_rust = quote! {
                ::crubit_support::bridge::unstable_return!(@ #crubit_abi_type_expr_tokens, #crubit_abi_type_tokens, |out| {
                    #invoke_ffi_and_transform_to_rust
                })
            };
        }
        PassingConvention::Ctor => {
            bail!("Ctor not supported");
        }
        PassingConvention::OwnedPtr => {
            invoke_ffi_and_transform_to_rust = quote! {
                // SAFETY: Transmuting to a repr(transparent) struct that wraps the pointer.
                unsafe { ::core::mem::transmute(#invoke_ffi_and_transform_to_rust) }
            };
        }
        PassingConvention::Void => {
            // Append semicolon to the statement.
            invoke_ffi_and_transform_to_rust = quote! {
                #invoke_ffi_and_transform_to_rust;
            }
        }
        PassingConvention::AbslOptionalRef => {
            bail!("`absl::optional_ref` is not yet supported in callable signatures");
        }
    }

    let dyn_fn_spelling = callable.dyn_fn_spelling(db);

    Ok(quote! {
        |raw_any_invocable: ::cc_std::std::unique_ptr<#any_invocable_crate::RawAnyInvocable>|
            -> ::alloc::boxed::Box<#dyn_fn_spelling>
        {
            ::alloc::boxed::Box::new(
                move |#(#params),*|
                    #rust_return_type_fragment
                {
                    #invoke_ffi_and_transform_to_rust
                }
            )
         }
    })
}
