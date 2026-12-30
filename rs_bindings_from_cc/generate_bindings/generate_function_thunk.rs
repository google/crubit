// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use arc_anyhow::Result;
use code_gen_utils::{format_cc_ident, format_nonportable_cc_ident, make_rs_ident};
use crubit_abi_type::{CrubitAbiTypeToCppExprTokens, CrubitAbiTypeToCppTokens};
use database::code_snippet::{Thunk, ThunkImpl};
use database::db::BindingsGenerator;
use database::rs_snippet::{
    format_generic_params, unique_lifetimes, BridgeRsTypeKind, Lifetime, Mutability,
    PassingConvention, RsTypeKind, ABSL_OPTIONAL_REF_RETURN_UNSUPPORTED_ERROR,
};
use error_report::{anyhow, bail};
use ir::*;
use itertools::Itertools;
use proc_macro2::{Ident, TokenStream};
use quote::{format_ident, quote};
use std::borrow::Cow;
use std::fmt::{Display, Write};
use std::hash::{Hash, Hasher};
use std::rc::Rc;
use unicode_ident::is_xid_continue;

/// Returns whether `func` is a C++ spaceship operator (`operator<=>`) that hasn't been renamed
/// with `CRUBIT_RUST_NAME`.
pub fn is_spaceship_operator(func: &Func) -> bool {
    let is_spaceship = |name: &UnqualifiedIdentifier| matches!(name, UnqualifiedIdentifier::Operator(op) if op.name() == "<=>");
    is_spaceship(func.cc_name()) && is_spaceship(func.rs_name())
}

/// The return type of the thunk of a spaceship operator (see [`is_spaceship_operator`]).
///
/// The C++ comparison category types (e.g. `std::strong_ordering`) are not passed across the FFI
/// boundary, because Rust can't inspect them: their layout is implementation-specific, and they
/// can only be compared with a literal `0` (through a `consteval` constructor). Instead, the thunk
/// returns an integer that encodes the result of the comparison: -1 (less), 0 (equal or
/// equivalent), 1 (greater), or 2 (unordered). (This is the same encoding as used by
/// `cc_bindings_from_rs`.) The generated `PartialOrd::partial_cmp` decodes the result.
pub fn spaceship_thunk_return_type() -> RsTypeKind {
    RsTypeKind::Primitive(Primitive::SignedChar)
}

/// Returns the type returned by the thunk of `func`.
fn thunk_return_type_kind(db: &BindingsGenerator, func: &Func) -> Result<RsTypeKind> {
    if is_spaceship_operator(func) {
        Ok(spaceship_thunk_return_type())
    } else {
        db.rs_type_kind(func.return_type().clone())
    }
}

/// Converts `expr` (the result of `operator<=>`) into the encoding described in
/// [`spaceship_thunk_return_type`].
///
/// The C++ importer only imports `operator<=>` if it returns one of the C++ comparison category
/// types, so `expr` can be compared with `0`.
fn encode_spaceship_result(expr: TokenStream) -> TokenStream {
    quote! {
        [](auto __crubit_ordering) -> signed char {
            if (__crubit_ordering < 0) return -1;
            if (__crubit_ordering == 0) return 0;
            if (__crubit_ordering > 0) return 1;
            return 2;
        }(#expr)
    }
}

/// If we know the original C++ function is codegenned and already compatible
/// with `extern "C"` calling convention we skip creating/calling the C++ thunk
/// since we can call the original C++ directly.
pub fn can_skip_cc_thunk(db: &BindingsGenerator, func: &Func) -> bool {
    // ## Spaceship operator
    //
    // The thunk converts the C++ comparison category type into an integer. See
    // `spaceship_thunk_return_type`.
    if is_spaceship_operator(func) {
        return false;
    }
    // ## Inline functions
    //
    // Inline functions may not be codegenned in the C++ library since Clang doesn't
    // know if Rust calls the function or not. Therefore in order to make inline
    // functions callable from Rust we need to generate a C++ file that defines
    // a thunk that delegates to the original inline function. When compiled,
    // Clang will emit code for this thunk and Rust code will call the
    // thunk when the user wants to call the original inline function.
    //
    // This is not great runtime-performance-wise in regular builds (inline function
    // will not be inlined, there will always be a function call), but it is
    // correct. ThinLTO builds will be able to see through the thunk and inline
    // code across the language boundary. For non-ThinLTO builds we plan to
    // implement <internal link> which removes the runtime performance overhead.
    if func.is_inline() {
        return false;
    }
    // ## Member functions (or descendants) of class templates
    //
    // A thunk is required to force/guarantee template instantiation.
    if func.is_member_or_descendant_of_class_template() {
        return false;
    }
    // ## Virtual functions
    //
    // When calling virtual `A::Method()`, it's not necessarily the case that we'll
    // specifically call the concrete `A::Method` impl. For example, if this is
    // called on something whose dynamic type is some subclass `B` with an
    // overridden `B::Method`, then we'll call that.
    //
    // We must reuse the C++ dynamic dispatching system. In this case, the easiest
    // way to do it is by resorting to a C++ thunk, whose implementation will do
    // the lookup.
    //
    // In terms of runtime performance, since this only occurs for virtual function
    // calls, which are already slow, it may not be such a big deal. We can
    // benchmark it later. :)
    if let Some(inst_meta) = func.instance_method_metadata()
        && inst_meta.is_virtual()
    {
        return false;
    }
    // ## Constructors and destructors of classes with virtual bases
    //
    // In the Microsoft C++ ABI, such constructors take an extra, hidden
    // `is_most_derived` parameter, and normally only the callers emit the
    // complete destructor ("vbase dtor").  A thunk lets the C++ compiler handle
    // this.  Thunks are used on all target platforms, so that the generated
    // bindings do not depend on the target platform.
    if (func.cc_name().is_constructor() || func.cc_name().is_destructor())
        && func
            .enclosing_item_id()
            .and_then(|id| db.find_decl::<FfiRc<Record>>(id).ok())
            .is_some_and(|record| record.has_virtual_bases())
    {
        return false;
    }
    // ## Custom calling convention requires a thunk.
    //
    // The thunk has the "C" calling convention, and internally can call the
    // C++ function using any of the calling conventions supported by the C++
    // compiler (which might not always match the set supported by Rust - e.g.,
    // abi.rs doesn't contain "swiftcall" from
    // clang::FunctionType::getNameForCallConv)
    if !func.has_c_calling_convention() {
        return false;
    }

    // ## Returning structs by value.
    //
    // Returning a struct by value requires an explicit thunk, because
    // `rs_bindings_from_cc` may not preserve the ABI of structs (e.g. when
    // replacing field types with an opaque blob of bytes - see b/270454629).
    //
    // Note: if the RsTypeKind cannot be parsed / rs_type_kind returns Err, then
    // bindings generation will fail for this function, so it doesn't really matter
    // what we do here.
    if let Ok(return_type) = db.rs_type_kind(func.return_type().clone())
        && !return_type.is_c_abi_compatible_by_value()
    {
        return false;
    }
    // ## Nontrivial parameter types.
    //
    // If the function accepts a struct by value, then in the underlying ABI, it is
    // actually passed by pointer.
    //
    // Because there's no way to upgrade an lvalue (e.g. pointer) to a prvalue, we
    // cannot implement guaranteed copy/move elision for inline functions for
    // now: any thunk we generate would need to invoke the correct function as
    // if by magic.
    //
    // And so for now, we always use C++11 semantics, via an intermediate thunk.
    //
    // (As a side effect, this, like return values, means that support is
    // ABI-agnostic.)
    for param in func.params() {
        if let Ok(param_type) = db.rs_type_kind(param.type_().clone())
            && !param_type.is_c_abi_compatible_by_value()
        {
            return false;
        }
    }

    // ## Conflicting mangled names.
    //
    // If there is another function that maps to the same mangled name (linker symbol),
    // we must generate a C++ thunk to avoid generating clashing Rust FFI declarations
    // that share the same `link_name` attribute.
    if db.has_conflicting_mangled_name(func) {
        return false;
    }

    true
}

#[cfg_attr(enable_heap_profiling, inline(never))]
pub fn generate_function_thunk(
    db: &BindingsGenerator,
    func: ir::FfiRc<ir::Func>,
    param_idents: &[Ident],
    param_types: &[RsTypeKind],
    return_type: &RsTypeKind,
) -> Result<Thunk> {
    let assume_lifetimes = db
        .ir()
        .target_crubit_features(func.as_ref().owning_target())
        .contains(crubit_feature::CrubitFeature::AssumeLifetimes);

    let func_rc = if assume_lifetimes { db.lifetime_defaults_transform_func(func)? } else { func };
    let func: &ir::Func = &func_rc;

    // The first parameter is the output parameter, if any.
    let mut param_types = param_types.iter();
    let mut param_idents = param_idents.iter();
    let mut out_param = None;
    let mut out_param_ident = None;

    // Elided lifetimes in return position are replaced with a named lifetime in order to avoid
    // errors in the case of multiple elided input lifetimes.
    //
    // Note: this transformation is not nested since thunk return types will only have lifetimes
    // in the case of references, as more complex lifetime types will be transformed to out-params.
    // This is somewhat fragile and could be corrected with a more complex `map` transformation
    // over `RsTypeKind`.
    let mut return_type = return_type.clone();
    let extra_return_lifetime = match &mut return_type {
        RsTypeKind::Reference { lifetime, .. } if lifetime.is_elided() => {
            *lifetime = Lifetime::new("__return_lifetime");
            Some(lifetime.clone())
        }
        _ => None,
    };

    let mut return_type_fragment = return_type.format_as_return_type_fragment(db, None);
    if *func.rs_name() == UnqualifiedIdentifier::Constructor {
        // For constructors, inject MaybeUninit into the type of `__this_` parameter.
        let Some(first_param) = param_types.next() else {
            bail!("Constructors should have at least one parameter (__this), but none were found.")
        };
        let RsTypeKind::Reference { mutability: Mutability::Mut, .. } = first_param else {
            bail!(
                "Expected first constructor parameter to be a mutable reference, got: {}",
                first_param.display(db)
            )
        };
        out_param = Some(quote! { *mut ::core::ffi::c_void });
        out_param_ident = Some(param_idents.next().unwrap().clone());
    } else {
        match return_type.passing_convention() {
            PassingConvention::ComposablyBridged => {
                out_param = Some(quote! { *mut ::core::ffi::c_uchar });
                out_param_ident = Some(make_rs_ident("__return_abi_buffer"));
                return_type_fragment = None;
            }
            // For return types that can't be passed by value, create a new out parameter.
            PassingConvention::LayoutCompatible | PassingConvention::Ctor => {
                out_param = Some(quote! { *mut ::core::ffi::c_void });
                out_param_ident = Some(make_rs_ident("__return"));
                return_type_fragment = None;
            }
            PassingConvention::AbiCompatible
            | PassingConvention::Void
            | PassingConvention::OwnedPtr => {}
            PassingConvention::AbslOptionalRef => {
                bail!("{ABSL_OPTIONAL_REF_RETURN_UNSUPPORTED_ERROR}");
            }
        }
    }

    let mut all_types: Vec<RsTypeKind> = param_types
        .clone()
        .map(|pt| match pt.as_absl_optional_ref() {
            Some((inner, _)) => match inner.unalias() {
                RsTypeKind::Reference { referent, .. }
                | RsTypeKind::Pointer { pointee: referent, .. } => referent.as_ref().clone(),
                _ => pt.clone(),
            },
            None => pt.clone(),
        })
        .collect();
    all_types.push(return_type.clone());

    // Of the remaining lifetimes, put them in the generic parameters.
    let mut lifetimes: Vec<_> = unique_lifetimes(&all_types, func.lifetime_inputs())
        .into_iter()
        .filter(|lifetime| !lifetime.is_elided())
        .collect();
    if let Some(extra) = extra_return_lifetime
        && !lifetimes.contains(&extra)
    {
        lifetimes.push(extra);
    }

    let thunk_ident = thunk_ident(db, func);

    let generic_params = format_generic_params(&lifetimes, &[]);
    let param_idents =
        out_param_ident.as_ref().into_iter().chain(param_idents).cloned().collect_vec();
    let param_types = out_param
        .into_iter()
        .chain(param_types.map(|param_type| match param_type.passing_convention() {
            PassingConvention::ComposablyBridged => quote! { *const ::core::ffi::c_uchar },
            // The callee takes ownership of a `LayoutCompatible` parameter, so it
            // is passed as a pointer to a `MaybeUninit` which Rust will not drop.
            PassingConvention::LayoutCompatible => {
                let param_type_tokens = param_type.to_token_stream(db);
                quote! {*mut #param_type_tokens}
            }
            PassingConvention::Ctor => {
                let param_type_tokens = param_type.to_token_stream(db);
                quote! {&mut #param_type_tokens}
            }
            PassingConvention::AbiCompatible
            | PassingConvention::Void
            | PassingConvention::OwnedPtr => param_type.to_token_stream(db),
            PassingConvention::AbslOptionalRef => {
                let Some((inner, cpp_element_is_const)) = param_type.as_absl_optional_ref() else {
                    unreachable!(
                        "AbslOptionalRef passing convention requires AbslOptionalRef type"
                    );
                };
                match inner.unalias() {
                    RsTypeKind::Reference { referent, .. }
                    | RsTypeKind::Pointer { pointee: referent, .. } => {
                        let referent_tokens = referent.to_token_stream(db);
                        if cpp_element_is_const {
                            quote! { *const #referent_tokens }
                        } else {
                            quote! { *mut #referent_tokens }
                        }
                    }
                    RsTypeKind::BridgeType {
                        bridge_type: BridgeRsTypeKind::ProtoMessageBridge { .. },
                        ..
                    } => {
                        // `MyMessageView`/`MyMessageMut` are `#[repr(transparent)]` over
                        // `NonNull`, so `Option<...>` has the same nullable pointer ABI as `T*`.
                        let inner_tokens = inner.to_token_stream(db);
                        quote! { ::core::option::Option<#inner_tokens> }
                    }
                    _ => unreachable!("unexpected inner type in AbslOptionalRef"),
                }
            }
        }))
        .collect_vec();

    Ok(Thunk::Function {
        mangled_name: can_skip_cc_thunk(db, func).then(|| Rc::from(func.mangled_name())),
        thunk_ident,
        generic_params,
        param_idents,
        param_types,
        return_type_fragment,
    })
}

/// Converts `mangled_name` into a string that can be used within an identifier.
/// All characters in the result are guaranteed to be from the XID_Continue class (though not
/// necessarily XID_Start, so the fragment can't be used at the start of an identifier).
///
/// The escaping scheme is not collision-free, i.e. two different inputs may map to the same output.
/// In practice, though, collisions are extremely unlikely, and other aspects of the way we create
/// thunk names may also cause (very unlikely) collisions.
pub fn ident_fragment_from_mangled_name(mangled_name: &str) -> Cow<'_, str> {
    // LLVM identifiers use the `\01` prefix to suppress mangling:
    // https://llvm.org/docs/LangRef.html#identifiers
    // We won't be passing the name to LLVM anyway, so we simply strip the prefix if present.
    let mangled_name = mangled_name.strip_prefix('\u{1}').unwrap_or(mangled_name);

    if mangled_name.chars().all(is_xid_continue) {
        return mangled_name.into();
    }

    let mut ident_name = String::new();

    for c in mangled_name.chars() {
        if is_xid_continue(c) {
            ident_name.push(c);
        } else {
            let _ = write!(ident_name, "_u{}_", c as u32);
        }
    }

    ident_name.into()
}

/// Hashes the `Display` output of `T`, without building a `String`.
///
/// The bytes are fed to the hasher as is: unlike `str`'s `Hash`, nothing marks where the text
/// ends, so hashing `HashDisplay(x)` is the same as `hasher.write(x.to_string().as_bytes())`.
struct HashDisplay<T: Display>(T);

impl<T: Display> Hash for HashDisplay<T> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        struct HasherWriter<'a, H: Hasher>(&'a mut H);
        impl<H: Hasher> Write for HasherWriter<'_, H> {
            fn write_str(&mut self, s: &str) -> std::fmt::Result {
                self.0.write(s.as_bytes());
                Ok(())
            }
        }
        write!(HasherWriter(state), "{}", self.0).expect("Display failed");
    }
}

/// Returns a string with a hash of the given function's mangled name and source location.
/// Using only 32 bits of the hash improves the readability of the resulting identifiers,
/// but should still keep collisions fairly unlikely.
fn compute_disambiguator_hash(func: &Func) -> String {
    use rustc_stable_hash::{FromStableHash, SipHasher128Hash, StableSipHasher128};

    struct Hash64(u64);
    impl FromStableHash for Hash64 {
        type Hash = SipHasher128Hash;
        fn from(SipHasher128Hash([low, high]): Self::Hash) -> Self {
            Hash64(low ^ high)
        }
    }

    let mut hasher = StableSipHasher128::new();
    hasher.write(func.owning_target().as_str().as_bytes());
    if let Some(decl_loc) = func.decl_loc() {
        // If the declaration begins with a macro, use the location where the macro is expanded:
        // the spelling location is then inside the macro's definition, so it can depend on
        // preprocessor flags. For example, `-D_LIBCPP_DISABLE_VISIBILITY_ANNOTATIONS` changes
        // which line of libc++'s `__configuration/attributes.h` the first token of
        // `_LIBCPP_HIDE_FROM_ABI` comes from.
        //
        // The location is hashed as it's displayed in a `DeclLocation` that only has a spelling
        // location, so that the hash (and the thunk names it's part of) stays stable. The name
        // range is left out, because it's only set when generating Kythe annotations.
        let mut location = DeclLocation::default();
        if let Some(source_loc) = decl_loc.expansion().or(decl_loc.spelling()) {
            location.set_spelling(source_loc.clone());
        }
        HashDisplay(&location).hash(&mut hasher);
    }
    let hash: Hash64 = hasher.finish();
    format!("{:08x}_", hash.0 as u32)
}

pub fn thunk_ident(db: &BindingsGenerator, func: &Func) -> Ident {
    let disambiguator = {
        // Functions imported from a `friend` declaration may also be declared in another
        // target's header which this target doesn't see (e.g. a header that includes this one),
        // so `has_conflicting_mangled_name` can't detect the conflict, and both targets would
        // emit a thunk with the same name.
        let need_disambiguation = db.has_conflicting_mangled_name(func)
            || func.is_member_or_descendant_of_class_template()
            || func.adl_enclosing_record().is_some();
        if need_disambiguation {
            compute_disambiguator_hash(func)
        } else {
            "".to_string()
        }
    };

    format_ident!(
        "__rust_thunk__{disambiguator}{}",
        ident_fragment_from_mangled_name(func.mangled_name())
    )
}

fn generate_function_assertion_thunk_impl(
    db: &BindingsGenerator,
    func: &Func,
    call_conv: CcCallingConv,
    unqualified_func_name: TokenStream,
) -> Result<ThunkImpl> {
    let mut namespace_qualifier = db.cc_namespace_qualifier(func);
    // Keep goldens the same.
    namespace_qualifier.use_leading_colons = true;
    let path_to_func = namespace_qualifier.format_for_cc()?;
    let implementation_function = quote! { #path_to_func #unqualified_func_name };
    let method_qualification;
    let member_function_prefix;
    let func_params;
    if let Some(instance_method_metadata) = func.instance_method_metadata() {
        let const_qualifier = if instance_method_metadata.is_const() {
            quote! {const}
        } else {
            quote! {}
        };

        method_qualification = match instance_method_metadata.reference() {
            ir::ReferenceQualification::Unqualified => const_qualifier,
            ir::ReferenceQualification::LValue => {
                quote! { #const_qualifier & }
            }
            ir::ReferenceQualification::RValue => {
                quote! { #const_qualifier && }
            }
        };
        member_function_prefix = path_to_func;
        // The first parameter of instance methods is `this`.
        func_params = &func.params()[1..];
    } else {
        method_qualification = quote! {};
        member_function_prefix = quote! {};
        func_params = func.params();
    }

    let mut cc_param_types = func_params
        .iter()
        .map(|p| {
            let mut tt = cpp_type_name::format_cpp_type_with_references(
                &db.rs_type_kind(p.type_().clone())?,
                db,
            )?;
            if p.type_().is_const() {
                tt = quote! { #tt const };
            }
            Ok(tt)
        })
        .collect::<Result<Vec<_>>>()?;
    if func.is_variadic() {
        cc_param_types.push(quote! { ... });
    }

    let mut return_type_name = cpp_type_name::format_cpp_type_with_references(
        &db.rs_type_kind(func.return_type().clone())?,
        db,
    )?;

    if func.return_type().is_const() {
        return_type_name = quote! { #return_type_name const };
    }

    let cc_calling_conv = match call_conv {
        CcCallingConv::C => quote! {},
        call_conv => quote! { __attribute__((#call_conv)) },
    };

    let cc_function_type = quote! {
        #return_type_name
        ( #cc_calling_conv #member_function_prefix* )
        ( #( #cc_param_types ),* )
        #method_qualification
    };

    Ok(ThunkImpl::FunctionTypeAssertion { cc_function_type, implementation_function })
}

fn generate_function_assertion_for_identifier(
    db: &BindingsGenerator,
    func: &Func,
    call_conv: CcCallingConv,
    id: &Identifier,
) -> Result<ThunkImpl> {
    let fn_ident = format_nonportable_cc_ident(id.as_str())?;
    generate_function_assertion_thunk_impl(db, func, call_conv, quote! { #fn_ident })
}

fn generate_function_assertion_for_operator(
    db: &BindingsGenerator,
    func: &Func,
    call_conv: CcCallingConv,
    op: &Operator,
) -> Result<ThunkImpl> {
    let op_cc_name = op.cc_name();
    let op_tokens = syn::parse_str::<TokenStream>(&op_cc_name)?;
    generate_function_assertion_thunk_impl(db, func, call_conv, op_tokens)
}

pub fn generate_function_assertion(
    db: &BindingsGenerator,
    func: &Func,
) -> Result<Option<ThunkImpl>> {
    if func.adl_enclosing_record().is_some() {
        // This is a friend function that is only reachable with ADL. We can't take the address.
        return Ok(None);
    }

    // A calling convention without a `CcCallingConv` mapping (e.g. `swiftcall`)
    // can't be spelled in the assertion.  The importer still imports such
    // functions (with `call_conv() == None`), and they get bindings when the
    // `experimental` feature is enabled.
    let Some(call_conv) = func.call_conv() else {
        return Ok(None);
    };

    match func.cc_name() {
        UnqualifiedIdentifier::Identifier(id) => {
            Ok(Some(generate_function_assertion_for_identifier(db, func, call_conv, id)?))
        }
        UnqualifiedIdentifier::Operator(op) => {
            Ok(Some(generate_function_assertion_for_operator(db, func, call_conv, op)?))
        }
        UnqualifiedIdentifier::Constructor => Ok(None),
        UnqualifiedIdentifier::Destructor => Ok(None),
        UnqualifiedIdentifier::ConversionOperator => Ok(None),
    }
}

// Returns whether `func` is a copy constructor of `record_id`, assuming that `func` is a
// constructor member function of `record_id`.
// TODO(zarko): do we need to distinguish between non-const and const ctors? See b/436870965.
fn is_copy_constructor(func: &Func, record_id: ItemId) -> bool {
    let [_, other] = func.params() else {
        return false;
    };
    let CcTypeVariant::Pointer(ptr) = other.type_().variant() else {
        return false;
    };
    if ptr.kind() != PointerTypeKind::LValueRef {
        return false;
    }
    let CcTypeVariant::Decl(id) = ptr.pointee_type().variant() else {
        return false;
    };
    *id == record_id
}

pub fn generate_function_thunk_impl(
    db: &BindingsGenerator,
    func: &Func,
) -> Result<Option<ThunkImpl>> {
    if can_skip_cc_thunk(db, func) {
        return Ok(None);
    }
    let thunk_ident = thunk_ident(db, func);
    let implementation_function = match func.cc_name() {
        UnqualifiedIdentifier::Operator(op) => {
            let name = syn::parse_str::<TokenStream>(op.name())?;
            quote! { operator #name }
        }
        UnqualifiedIdentifier::Identifier(id) => {
            let fn_ident = format_nonportable_cc_ident(id.as_str())?;
            let namespace_qualifier = db.cc_namespace_qualifier(func).format_for_cc()?;
            if func.instance_method_metadata().is_some() || func.adl_enclosing_record().is_some() {
                quote! {#fn_ident}
            } else {
                quote! { #namespace_qualifier #fn_ident }
            }
        }
        // Use `destroy_at` to avoid needing to spell out the class name. Destructor identiifers
        // use the name of the type itself, without namespace qualification, template
        // parameters, or aliases. We do not need to use that naming scheme anywhere else in
        // the bindings, and it can be difficult (impossible?) to spell in the general case. By
        // using destroy_at, we avoid needing to determine or remember what the correct spelling
        // is. Similar arguments apply to `construct_at`.
        UnqualifiedIdentifier::Constructor => {
            if let Some(parent_id) = func.enclosing_item_id() {
                let record: &ir::FfiRc<Record> = db.find_decl(parent_id)?;
                if is_copy_constructor(func, record.id())
                    && record.copy_constructor() == SpecialMemberFunc::Unavailable
                {
                    bail!(
                        "Would use an unavailable copy constructor for {}",
                        record.cc_name().as_str()
                    );
                }
            }
            quote! { crubit::construct_at }
        }
        UnqualifiedIdentifier::Destructor => quote! {std::destroy_at},
        UnqualifiedIdentifier::ConversionOperator => {
            let target_type_cpp = cpp_type_name::format_cpp_type_with_references(
                &db.rs_type_kind(func.return_type().clone())?,
                db,
            )?;
            quote! { operator #target_type_cpp }
        }
    };

    let CcThunkParts {
        return_type_name,
        param_types,
        param_idents,
        conversion_stmts,
        return_stmt,
        needs_slot_header,
    } = generate_cc_thunk_parts(db, func, ThunkCallKind::Normal(implementation_function))?;

    Ok(Some(ThunkImpl::Function {
        return_type_name,
        thunk_ident,
        param_types,
        param_idents,
        conversion_stmts,
        return_stmt,
        needs_slot_header,
        is_always_inline: func.is_always_inline(),
    }))
}

/// The lowered C++ components of a function thunk, including parameter types,
/// identifiers, conversion statements, and the return expression.
pub struct CcThunkParts {
    pub return_type_name: TokenStream,
    pub param_types: Vec<TokenStream>,
    pub param_idents: Vec<Ident>,
    pub conversion_stmts: TokenStream,
    pub return_stmt: TokenStream,
    /// Whether the emitted C++ references `crubit::UnsafeTakeValue`, and so
    /// requires `support/internal/slot.h` to be included.
    pub needs_slot_header: bool,
}

/// Specifies the type of C++ thunk invocation being lowered: a normal named C++
/// thunk function or an inline C++ body (`inline_cpp!`).
pub enum ThunkCallKind {
    Normal(TokenStream),
    InlineCpp(TokenStream),
}

/// Resolves `cc_type` through any chain of `Item::TypeAlias` declarations to an underlying
/// `Item::Record`, if any.
fn resolve_cc_type_record<'db>(
    db: &BindingsGenerator<'db>,
    cc_type: &CcType,
) -> Option<&'db Record> {
    let mut id = match cc_type.variant() {
        CcTypeVariant::Decl(id) => *id,
        _ => return None,
    };
    loop {
        match db.find_untyped_decl(id) {
            Item::Record(record) => return Some(record),
            Item::TypeAlias(ta) => match ta.underlying_type().variant() {
                CcTypeVariant::Decl(next_id) => id = *next_id,
                _ => return None,
            },
            _ => return None,
        }
    }
}

/// Formats the C++ nullable pointer type used to pass an `absl::optional_ref<T>` parameter
/// across the C-ABI thunk boundary.
fn format_absl_optional_ref_cpp_ptr_type(
    arg_type: &RsTypeKind,
    db: &BindingsGenerator,
) -> Result<TokenStream> {
    let RsTypeKind::BridgeType {
        bridge_type: BridgeRsTypeKind::AbslOptionalRef { inner, cpp_element_is_const },
        original_type,
    } = arg_type.unalias()
    else {
        unreachable!("AbslOptionalRef passing convention requires AbslOptionalRef type");
    };
    let nested = match inner.unalias() {
        RsTypeKind::Reference { referent, .. } | RsTypeKind::Pointer { pointee: referent, .. } => {
            // `generate_cc_thunk_parts` lowers parameters with default `LifetimeOptions`, so
            // `ProtoMessageBridge` elements arrive as `RsTypeKind::Error` with a tagless symbol;
            // recover the underlying record (looking through type aliases) to emit the tagged C++
            // type name (e.g. `class Msg`).
            if matches!(referent.as_ref(), RsTypeKind::Error { .. })
                && let Some(TemplateSpecializationKind::AbslOptionalRef(o)) =
                    original_type.template_specialization().map(|ts| ts.kind())
                && let Some(elem_record) = resolve_cc_type_record(db, &o.element_type)
            {
                cpp_type_name::cpp_type_name_for_record(elem_record, db)?
            } else {
                cpp_type_name::format_cpp_type(referent, db)?
            }
        }
        RsTypeKind::BridgeType {
            bridge_type: BridgeRsTypeKind::ProtoMessageBridge { .. },
            original_type: proto_record,
        } => cpp_type_name::cpp_type_name_for_record(proto_record, db)?,
        _ => unreachable!("unexpected inner type in AbslOptionalRef"),
    };
    let const_fragment = cpp_element_is_const.then(|| quote! { const });
    Ok(quote! { #nested #const_fragment * })
}

/// Lowers the parameters, return type, and C-ABI type conversions for a function
/// thunk, returning the structured C++ parts needed to emit a C++ thunk definition.
pub fn generate_cc_thunk_parts(
    db: &BindingsGenerator,
    func: &Func,
    kind: ThunkCallKind,
) -> Result<CcThunkParts> {
    let mut param_idents = Vec::new();
    let mut param_types = Vec::new();
    let mut conversion_stmts = quote! {};
    // Set at each site that emits `crubit::UnsafeTakeValue`, so that the
    // include is added exactly when it is used.
    let mut needs_slot_header = false;
    for p in func.params().iter() {
        let ident = format_nonportable_cc_ident(p.identifier().as_str())?;
        let arg_type = db.rs_type_kind(p.type_().clone())?;
        let cpp_type = cpp_type_name::format_cpp_type(&arg_type, db)?;

        let passing_convention = arg_type.passing_convention();

        if matches!(kind, ThunkCallKind::InlineCpp(_)) {
            match passing_convention {
                PassingConvention::ComposablyBridged => {
                    let ffi_ident = format_ident!("__{ident}");
                    let crubit_abi_type = db.crubit_abi_type(arg_type.clone())?;
                    let crubit_abi_type_tokens = CrubitAbiTypeToCppTokens(crubit_abi_type);
                    let crubit_abi_type_expr_tokens = CrubitAbiTypeToCppExprTokens(crubit_abi_type);
                    let decoder = format_ident!("__{ident}_decoder");
                    conversion_stmts.extend(quote! {
                        ::crubit::Decoder #decoder(#crubit_abi_type_tokens::kSize, #ffi_ident);
                        auto #ident = #crubit_abi_type_expr_tokens.Decode(#decoder);
                    });
                    param_idents.push(ffi_ident);
                    param_types.push(quote! { const unsigned char* });
                }
                PassingConvention::LayoutCompatible => {
                    let ffi_ident = format_ident!("__{ident}");
                    // Rust has given up ownership of `*__ident`, so this
                    // side takes the value and owns the resulting local.
                    needs_slot_header = true;
                    conversion_stmts.extend(quote! {
                        auto #ident = crubit::UnsafeTakeValue(#ffi_ident);
                    });
                    param_idents.push(ffi_ident);
                    param_types.push(quote! { #cpp_type * });
                }
                PassingConvention::Ctor => {
                    if arg_type.is_c_abi_compatible_by_value() {
                        param_idents.push(ident);
                        param_types.push(cpp_type);
                    } else {
                        let ffi_ident = format_ident!("__{ident}");
                        let move_expr = if matches!(
                            arg_type.unalias(),
                            RsTypeKind::ExistingRustType { existing_rust_type, .. }
                                if !existing_rust_type.is_trivially_copyable()
                        ) {
                            needs_slot_header = true;
                            quote! {
                                std::move(*reinterpret_cast<::crubit::Slot<#cpp_type>*>(#ffi_ident))
                                    .AssumeInitAndTakeValue()
                            }
                        } else {
                            quote! { std::move(*#ffi_ident) }
                        };
                        conversion_stmts.extend(quote! {
                            auto&& #ident = #move_expr;
                        });
                        param_idents.push(ffi_ident);
                        param_types.push(quote! { #cpp_type * });
                    }
                }
                PassingConvention::AbiCompatible
                | PassingConvention::Void
                | PassingConvention::OwnedPtr => {
                    // The `inline_cpp!` body is the original C++ source text, which refers to
                    // reference parameters using reference syntax (e.g. `p.x`). References are
                    // lowered to pointers for the C ABI, so bind a reference with the original
                    // parameter name to keep the body compiling.
                    let mut ffi_ident = ident.clone();
                    match p.type_().variant() {
                        CcTypeVariant::Pointer(pointer)
                            if pointer.kind() == PointerTypeKind::RValueRef =>
                        {
                            ffi_ident = format_ident!("__{ident}");
                            conversion_stmts.extend(quote! {
                                auto&& #ident = std::move(*#ffi_ident);
                            });
                        }
                        CcTypeVariant::Pointer(pointer)
                            if pointer.kind() == PointerTypeKind::LValueRef =>
                        {
                            ffi_ident = format_ident!("__{ident}");
                            conversion_stmts.extend(quote! {
                                auto&& #ident = *#ffi_ident;
                            });
                        }
                        _ => {}
                    }
                    param_idents.push(ffi_ident);
                    param_types.push(cpp_type);
                }
                PassingConvention::AbslOptionalRef => {
                    let ffi_ident = format_ident!("__{ident}");
                    let ptr_cpp_type = format_absl_optional_ref_cpp_ptr_type(&arg_type, db)?;
                    conversion_stmts.extend(quote! {
                        auto #ident = static_cast<#cpp_type>(#ffi_ident);
                    });
                    param_idents.push(ffi_ident);
                    param_types.push(ptr_cpp_type);
                }
            }
        } else {
            match passing_convention {
                PassingConvention::ComposablyBridged => {
                    let crubit_abi_type = db.crubit_abi_type(arg_type.clone())?;
                    let crubit_abi_type_tokens = CrubitAbiTypeToCppTokens(crubit_abi_type);
                    let decoder = format_ident!("__{ident}_decoder");
                    conversion_stmts.extend(quote! {
                        ::crubit::Decoder #decoder(#crubit_abi_type_tokens::kSize, #ident);
                    });
                    param_idents.push(ident);
                    param_types.push(quote! { const unsigned char* });
                }
                PassingConvention::LayoutCompatible | PassingConvention::Ctor => {
                    if arg_type.is_c_abi_compatible_by_value() {
                        param_idents.push(ident);
                        param_types.push(cpp_type);
                    } else {
                        param_idents.push(ident);
                        param_types.push(quote! { #cpp_type * });
                    }
                }
                PassingConvention::AbiCompatible
                | PassingConvention::Void
                | PassingConvention::OwnedPtr => {
                    param_idents.push(ident);
                    param_types.push(cpp_type);
                }
                PassingConvention::AbslOptionalRef => {
                    let ptr_cpp_type = format_absl_optional_ref_cpp_ptr_type(&arg_type, db)?;
                    param_idents.push(ident);
                    param_types.push(ptr_cpp_type);
                }
            }
        }
    }

    let arg_expressions = func
        .params()
        .iter()
        .map(|p| {
            let ident = format_nonportable_cc_ident(p.identifier().as_str())?;
            match p.type_().variant() {
                CcTypeVariant::Pointer(pointer) => match pointer.kind() {
                    PointerTypeKind::RValueRef => Ok(quote! { std::move(*#ident) }),
                    PointerTypeKind::LValueRef => Ok(quote! { *#ident }),
                    PointerTypeKind::Nullable
                    | PointerTypeKind::NonNull
                    | PointerTypeKind::Owned => Ok(quote! { #ident }),
                },
                CcTypeVariant::FuncPointer(FuncPointer { non_null, .. }) => {
                    if *non_null {
                        Ok(quote! { *#ident })
                    } else {
                        Ok(quote! { #ident })
                    }
                }
                _ => {
                    let rs_type_kind = db.rs_type_kind(p.type_().clone())?;
                    // non-Unpin types are wrapped by a pointer in the thunk.
                    match rs_type_kind.passing_convention() {
                        PassingConvention::ComposablyBridged => {
                            let crubit_abi_type = db.crubit_abi_type(rs_type_kind.clone())?;
                            let crubit_abi_type_expr_tokens =
                                CrubitAbiTypeToCppExprTokens(crubit_abi_type);
                            let decoder = format_ident!("__{ident}_decoder");
                            Ok(quote! {
                                #crubit_abi_type_expr_tokens.Decode(#decoder)
                            })
                        }
                        PassingConvention::LayoutCompatible => {
                            // Rust has given up ownership of `*#ident`, so the
                            // husk must be destroyed on this side. Passing a
                            // prvalue also means no move constructor is needed
                            // for types which are only Rust-movable.
                            needs_slot_header = true;
                            if matches!(func.cc_name(), UnqualifiedIdentifier::Constructor) {
                                // Constructors are called through
                                // `construct_at`, which would forward the
                                // prvalue by reference, and so need a move
                                // constructor. Forward a deferred take instead.
                                Ok(quote! { crubit::UnsafeTakeValueOnConversion( #ident) })
                            } else {
                                Ok(quote! { crubit::UnsafeTakeValue( #ident) })
                            }
                        }
                        PassingConvention::Ctor => {
                            if rs_type_kind.is_c_abi_compatible_by_value() {
                                Ok(quote! { std::move( #ident) })
                            } else if matches!(
                                rs_type_kind.unalias(),
                                RsTypeKind::ExistingRustType { existing_rust_type, .. }
                                    if !existing_rust_type.is_trivially_copyable()
                            ) {
                                needs_slot_header = true;
                                let cpp_type = cpp_type_name::format_cpp_type(&rs_type_kind, db)?;
                                Ok(quote! {
                                    std::move(*reinterpret_cast<::crubit::Slot<#cpp_type>*>(#ident))
                                        .AssumeInitAndTakeValue()
                                })
                            } else {
                                Ok(quote! { std::move(* #ident) })
                            }
                        }
                        PassingConvention::AbiCompatible | PassingConvention::OwnedPtr => {
                            match rs_type_kind {
                                RsTypeKind::RvalueReference { .. } => {
                                    Ok(quote! { std::move(*#ident) })
                                }
                                RsTypeKind::Reference { .. } => Ok(quote! { *#ident }),
                                _ => Ok(quote! { #ident }),
                            }
                        }
                        PassingConvention::AbslOptionalRef => {
                            let cpp_type = cpp_type_name::format_cpp_type(&rs_type_kind, db)?;
                            Ok(quote! { static_cast<#cpp_type>(#ident) })
                        }
                        PassingConvention::Void => unreachable!("parameter types cannot be void"),
                    }
                }
            }
        })
        .collect::<Result<Vec<_>>>()?;

    let return_type_kind = thunk_return_type_kind(db, func)?;
    let return_type_cpp_spelling = cpp_type_name::format_cpp_type(&return_type_kind, db)?;

    let return_type_name = match return_type_kind.passing_convention() {
        PassingConvention::ComposablyBridged => {
            // Here, we add a `__return_abi_buffer` parameter if the return type can't be passed by
            // value across `extern "C"` ABI.
            param_idents.insert(0, format_cc_ident("__return_abi_buffer")?);
            param_types.insert(0, quote! {unsigned char *});
            db.tokens().void.clone()
        }
        PassingConvention::LayoutCompatible | PassingConvention::Ctor => {
            // Here, we add a `__return` parameter if the return type can't be passed by
            // value across `extern "C"` ABI.
            param_idents.insert(0, format_cc_ident("__return")?);
            param_types.insert(0, quote! {#return_type_cpp_spelling *});
            db.tokens().void.clone()
        }
        PassingConvention::AbiCompatible
        | PassingConvention::OwnedPtr
        | PassingConvention::Void => return_type_cpp_spelling.clone(),
        PassingConvention::AbslOptionalRef => {
            bail!("{ABSL_OPTIONAL_REF_RETURN_UNSUPPORTED_ERROR}");
        }
    };

    let return_stmt = match kind {
        ThunkCallKind::InlineCpp(ref body_tokens) => match return_type_kind.passing_convention() {
            PassingConvention::ComposablyBridged => {
                let out_param = &param_idents[0];
                let crubit_abi_type = db.crubit_abi_type(return_type_kind)?;
                let crubit_abi_type_tokens = CrubitAbiTypeToCppTokens(crubit_abi_type);
                let crubit_abi_type_expr_tokens = CrubitAbiTypeToCppExprTokens(crubit_abi_type);
                let return_expr = quote! { ([&]() #body_tokens)() };
                quote! {
                    ::crubit::Encoder __return_encoder(#crubit_abi_type_tokens::kSize, #out_param);
                    #crubit_abi_type_expr_tokens.Encode(
                        #return_expr,
                        __return_encoder
                    )
                }
            }
            PassingConvention::LayoutCompatible | PassingConvention::Ctor => {
                let out_param = &param_idents[0];
                let return_expr = quote! { ([&]() #body_tokens)() };
                quote! { new(#out_param) #return_type_cpp_spelling(#return_expr) }
            }
            PassingConvention::Void
            | PassingConvention::AbiCompatible
            | PassingConvention::OwnedPtr => {
                if is_spaceship_operator(func) {
                    let encoded_result = encode_spaceship_result(quote! { ([&]() #body_tokens)() });
                    quote! { { return #encoded_result; } }
                } else {
                    quote! { #body_tokens }
                }
            }
            PassingConvention::AbslOptionalRef => {
                unreachable!("returning `absl::optional_ref` is not yet supported");
            }
        },
        ThunkCallKind::Normal(implementation_function) => {
            let (implementation_function, arg_expressions) = {
                let mut this_ref_qualification = match func.rs_name() {
                    UnqualifiedIdentifier::Constructor | UnqualifiedIdentifier::Destructor => None,
                    UnqualifiedIdentifier::Identifier(_)
                    | UnqualifiedIdentifier::Operator(_)
                    | UnqualifiedIdentifier::ConversionOperator => {
                        func.instance_method_metadata().as_ref().map(|meta| meta.reference())
                    }
                };
                if func.cc_name().is_constructor() {
                    this_ref_qualification = None;
                }
                if let Some(this_ref_qualification) = this_ref_qualification {
                    let this_param = func
                        .params()
                        .first()
                        .ok_or_else(|| anyhow!("Instance methods must have `__this` param."))?;

                    let this_arg = format_nonportable_cc_ident(this_param.identifier().as_str())?;
                    let this_dot = if this_ref_qualification == ir::ReferenceQualification::RValue {
                        quote! {std::move(*#this_arg).}
                    } else {
                        quote! {#this_arg->}
                    };
                    (quote! { #this_dot #implementation_function}, arg_expressions[1..].to_vec())
                } else {
                    (implementation_function, arg_expressions)
                }
            };
            let mut return_expr = quote! {#implementation_function( #( #arg_expressions ),* )};
            if is_spaceship_operator(func) {
                return_expr = encode_spaceship_result(return_expr);
            }
            match return_type_kind.passing_convention() {
                PassingConvention::ComposablyBridged => {
                    let out_param = &param_idents[0];
                    let crubit_abi_type = db.crubit_abi_type(return_type_kind.clone())?;
                    let crubit_abi_type_tokens = CrubitAbiTypeToCppTokens(crubit_abi_type);
                    let crubit_abi_type_expr_tokens = CrubitAbiTypeToCppExprTokens(crubit_abi_type);
                    quote! {
                        ::crubit::Encoder __return_encoder(#crubit_abi_type_tokens::kSize, #out_param);
                        #crubit_abi_type_expr_tokens.Encode(
                            #return_expr,
                            __return_encoder
                        )
                    }
                }
                PassingConvention::LayoutCompatible | PassingConvention::Ctor => {
                    let out_param = &param_idents[0];
                    quote! {new(#out_param) auto(#return_expr)}
                }
                PassingConvention::Void => return_expr,
                PassingConvention::AbiCompatible | PassingConvention::OwnedPtr => {
                    match func.return_type().variant() {
                        CcTypeVariant::Pointer(pointer)
                            if pointer.kind() == PointerTypeKind::LValueRef =>
                        {
                            quote! { return std::addressof( #return_expr ) }
                        }
                        CcTypeVariant::Pointer(pointer)
                            if pointer.kind() == PointerTypeKind::RValueRef =>
                        {
                            let nested_type = cpp_type_name::format_cpp_type_with_references(
                                &db.rs_type_kind(func.return_type().clone())?,
                                db,
                            )?;
                            quote! {
                                #nested_type lvalue = #return_expr;
                                return &lvalue
                            }
                        }
                        CcTypeVariant::FuncPointer(FuncPointer { non_null: true, .. }) => {
                            quote! { return & #return_expr }
                        }
                        _ => quote! { return #return_expr },
                    }
                }
                PassingConvention::AbslOptionalRef => {
                    unreachable!("returning `absl::optional_ref` is not yet supported");
                }
            }
        }
    };

    Ok(CcThunkParts {
        return_type_name,
        param_types,
        param_idents,
        conversion_stmts,
        return_stmt,
        needs_slot_header,
    })
}

/// Generates an `inline_cpp!` macro invocation expression in Rust for `func`,
/// reusing standard C-ABI parameter and return type lowering logic.
///
/// `body_tokens` is the source text of the function body.
pub fn generate_inline_cpp_call(
    db: &BindingsGenerator,
    func: &Func,
    param_types: &[RsTypeKind],
    thunk_args: &[TokenStream],
    body_tokens: TokenStream,
) -> Result<TokenStream> {
    let CcThunkParts {
        return_type_name,
        param_types: cc_param_types,
        param_idents,
        conversion_stmts,
        return_stmt,
        // The C++ here is emitted into an `inline_cpp!` macro in the Rust
        // output, not into the `_rs_api_impl.cc` translation unit, so it does
        // not affect that file's includes.
        needs_slot_header: _,
    } = generate_cc_thunk_parts(db, func, ThunkCallKind::InlineCpp(body_tokens))?;

    let adjusted_thunk_args = thunk_args
        .iter()
        .zip(param_types.iter())
        .map(|(arg, rs_type)| {
            if let Some((inner, _)) = rs_type.as_absl_optional_ref()
                && matches!(
                    inner.unalias(),
                    RsTypeKind::BridgeType {
                        bridge_type: BridgeRsTypeKind::ProtoMessageBridge { .. },
                        ..
                    }
                )
            {
                // `inline_cpp!` binds a `const Msg*` / `Msg*` parameter as a raw pointer,
                // while `Option<MsgView<'_>>` / `Option<MsgMut<'_>>` is `#[repr(transparent)]`
                // over a nullable pointer via niche optimization.
                return Ok(quote! { ::core::mem::transmute(#arg) });
            }
            Ok(match rs_type {
                RsTypeKind::Reference { mutability: Mutability::Mut, referent, .. }
                    if !referent.is_unpin() =>
                {
                    quote! { (::core::pin::Pin::into_inner_unchecked(#arg) as *const _) }
                }
                RsTypeKind::Record { .. }
                | RsTypeKind::Reference { .. }
                | RsTypeKind::Pointer { .. } => quote! { (#arg as *const _) },
                _ => quote! { #arg },
            })
        })
        .collect::<Result<Vec<_>>>()?;

    let return_type_kind = thunk_return_type_kind(db, func)?;
    let body_block = if conversion_stmts.is_empty() {
        match return_type_kind.passing_convention() {
            PassingConvention::ComposablyBridged
            | PassingConvention::LayoutCompatible
            | PassingConvention::Ctor => quote! { { #return_stmt; } },
            _ => quote! { #return_stmt },
        }
    } else {
        match return_type_kind.passing_convention() {
            PassingConvention::ComposablyBridged
            | PassingConvention::LayoutCompatible
            | PassingConvention::Ctor => quote! {
                {
                    #conversion_stmts
                    #return_stmt;
                }
            },
            _ => quote! {
                {
                    #conversion_stmts
                    #return_stmt
                }
            },
        }
    };

    Ok(quote! {
        unsafe {
            (::inline_cpp_macro::inline_cpp! {
                (
                #(#cc_param_types #param_idents), *)->#return_type_name
                #body_block
            })( #( #adjusted_thunk_args ),* )
        }
    })
}
