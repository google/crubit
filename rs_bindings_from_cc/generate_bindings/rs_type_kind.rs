// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use arc_anyhow::{anyhow, bail, ensure, Error, Result};
use database::code_snippet::{NoBindingsReason, Visibility};
use database::intern;
use database::rs_snippet::{
    BridgeRsTypeKind, Lifetime, LifetimeOptions, Mutability, ProtoBridgeKind, RsTypeKind,
    RustPtrKind,
};
use database::BindingsGenerator;
use ir::GenericItem;
use ir::{CcType, CcTypeVariant, PointerTypeKind};
use std::rc::Rc;
use std::sync::Arc;

fn pointee_is_string_view(db: &BindingsGenerator<'_>, ty: &CcType) -> bool {
    match ty.variant() {
        CcTypeVariant::Decl(id) => {
            let item = db.find_untyped_decl(*id);
            if let ir::Item::Record(record) = item {
                record.is_string_view()
            } else {
                false
            }
        }
        _ => false,
    }
}

fn item_is_or_aliases_string_view(db: &BindingsGenerator<'_>, item: &ir::Item) -> bool {
    match item {
        ir::Item::Record(record) => record.is_string_view(),
        ir::Item::TypeAlias(type_alias) => match type_alias.underlying_type().variant() {
            CcTypeVariant::Decl(id) => {
                item_is_or_aliases_string_view(db, db.find_untyped_decl(*id))
            }
            _ => false,
        },
        _ => false,
    }
}

/// Implementation of `BindingsGenerator::rs_type_kind`.
pub fn rs_type_kind_with_lifetime_elision(
    db: &BindingsGenerator,
    ty: std::rc::Rc<CcType>,
    lifetime_options: LifetimeOptions,
) -> Result<RsTypeKind> {
    rs_type_kind_with_lifetime_elision_impl(db, (*ty).clone(), lifetime_options)
}

fn rs_type_kind_with_lifetime_elision_impl(
    db: &BindingsGenerator,
    ty: CcType,
    lifetime_options: LifetimeOptions,
) -> Result<RsTypeKind> {
    ensure!(
        ty.unknown_attr().is_empty(),
        "crubit.rs/errors/unknown_attribute: unknown attribute(s): {}",
        ty.unknown_attr()
    );
    match ty.variant() {
        CcTypeVariant::Primitive(primitive) => Ok(RsTypeKind::Primitive(*primitive)),
        CcTypeVariant::ConstantArray(array) => {
            let mut element_type = db.rs_type_kind_with_lifetime_elision(
                array.element_type().clone(),
                LifetimeOptions {
                    is_param: false,
                    requires_layout_compatible: true,
                    ..lifetime_options
                },
            )?;
            element_type.force_layout_compatible();
            if let RsTypeKind::Error { error, .. } = element_type.unalias() {
                return Err(error.clone());
            }
            // For now we only support fixed-size C arrays whose leaf element type is a
            // non-void primitive or enum. There is also some pre-filtering in `importer.cc` but
            // this provides a more localized check.
            let mut curr = &element_type;
            let has_supported_leaf_element = loop {
                match curr.unalias() {
                    RsTypeKind::CArray { element_type, .. } => {
                        curr = element_type;
                    }
                    RsTypeKind::Primitive(p) => break *p != ir::Primitive::Void,
                    RsTypeKind::Enum { .. } => break true,
                    _ => break false,
                }
            };
            ensure!(
                has_supported_leaf_element,
                "C-style array element type `{}` is not supported yet; only arrays of primitive or enum types are currently supported (b/575922365)",
                element_type.display(db),
            );
            Ok(RsTypeKind::CArray {
                element_type: Rc::new(element_type),
                num_elements: array.num_elements(),
            })
        }
        CcTypeVariant::Pointer(pointer) => {
            // In Rust, we have no such concept of a "const" type. All types can be either
            // mutable or immutable depending on the context. However, we do have mutable and
            // immutable references/pointers, where the mutability determines whether the pointee
            // can be mutated.
            // This is not the case in C++, where whether or not the pointee can be mutated is
            // a property of the mutability of the pointee, not the pointer. To map this logic into
            // Rust, we use the mutability of the C++ pointee to determine the mutability of the
            // Rust pointer (as opposed to the mutability of the C++ pointer to determine the
            // mutability of the Rust pointer, e.g. ty.is_const).
            let mutability =
                if pointer.pointee_type().is_const() { Mutability::Const } else { Mutability::Mut };
            let is_ref =
                matches!(pointer.kind(), PointerTypeKind::LValueRef | PointerTypeKind::RValueRef);
            let mut pointee = db.rs_type_kind_with_lifetime_elision(
                pointer.pointee_type().clone(),
                LifetimeOptions {
                    assume_lifetimes: lifetime_options.assume_lifetimes
                        && !pointee_is_string_view(db, pointer.pointee_type()),
                    // is_return_type is used in !assume_lifetimes contexts for absl::span
                    // to determine whether lifetimes should be provided.
                    is_return_type: lifetime_options.is_return_type
                        && lifetime_options.assume_lifetimes,
                    is_param: false,
                    is_callable_param: lifetime_options.is_callable_param && is_ref,
                    allow_native_reference_return: lifetime_options.allow_native_reference_return,
                    requires_layout_compatible: true,
                    ..LifetimeOptions::default()
                },
            )?;
            if let Some(c_array) = pointee.contains_c_array() {
                bail!(
                    "Pointers or references to C-style arrays are not yet supported: \
                    {} (b/575922365)",
                    c_array.display_cc_type_name_for_rs_type(),
                );
            }

            pointee.force_layout_compatible();

            let has_lifetime = lifetime_options.assume_lifetimes
                || pointer.lifetime().is_some()
                || lifetime_options.infer_lifetimes;

            let is_proto_lvalue_ref = has_lifetime
                && pointer.kind() == PointerTypeKind::LValueRef
                && pointee.is_proto_message_bridge_type()
                && db
                    .ir()
                    .target_crubit_features(db.ir().current_target())
                    .contains(crubit_feature::CrubitFeature::ProtoReferences);

            // Non-layout-compatible bridge types convert by value across FFI and are not supported
            // as pointee or referent types (except proto lvalue references handled above).
            if !is_proto_lvalue_ref
                && let RsTypeKind::BridgeType { bridge_type, original_type } = pointee.unalias()
                && !matches!(
                    bridge_type,
                    BridgeRsTypeKind::StdString { layout_compatible: true, .. }
                )
            {
                let visibility_override = if pointee.is_proto_message_bridge_type() {
                    Some(Visibility::Public)
                } else {
                    None
                };
                pointee = RsTypeKind::Error {
                    symbol: intern!(
                        db.interner(),
                        "{}",
                        cpp_type_name::cpp_tagless_type_name_for_record(original_type, db)?
                    ),
                    cc_name: db.debug_name(original_type.id()),
                    error: anyhow!("Bridging types are not supported as pointee/referent types."),
                    visibility_override,
                };
            }
            let pointee = Rc::new(pointee);

            let lifetime = if lifetime_options.assume_lifetimes {
                match ty.explicit_lifetimes() {
                    [] => Lifetime::elided(),
                    [name] => Lifetime::new(name),
                    _ => return Err(anyhow!("pointers may only have one lifetime")),
                }
            } else {
                match pointer.lifetime() {
                    Some(lifetime_id) => db
                        .ir()
                        .get_lifetime(lifetime_id)
                        .map(Lifetime::from)
                        .ok_or_else(|| anyhow!("no known lifetime with id {lifetime_id:?}"))?,
                    None if lifetime_options.infer_lifetimes || is_proto_lvalue_ref => {
                        Lifetime::elided()
                    }
                    None => {
                        return Ok(RsTypeKind::Pointer {
                            pointee,
                            kind: RustPtrKind::CcPtr(pointer.kind()),
                            mutability,
                        })
                    }
                }
            };

            if is_proto_lvalue_ref
                && let RsTypeKind::BridgeType {
                    bridge_type: BridgeRsTypeKind::ProtoMessageBridge { rust_name, .. },
                    original_type,
                } = pointee.unalias()
            {
                let kind = match mutability {
                    Mutability::Const => ProtoBridgeKind::View(lifetime),
                    Mutability::Mut => ProtoBridgeKind::Mut(lifetime),
                };
                return Ok(RsTypeKind::BridgeType {
                    bridge_type: BridgeRsTypeKind::ProtoMessageBridge {
                        rust_name: rust_name.clone(),
                        kind,
                    },
                    original_type: original_type.clone(),
                });
            }
            Ok(match pointer.kind() {
                PointerTypeKind::LValueRef => {
                    let is_thread_safe_ref = matches!(
                        pointee.unalias(),
                        RsTypeKind::Record { record, .. } if record.is_thread_safe()
                    );
                    let is_cref = lifetime_options.assume_lifetimes
                        && (!pointee.is_complete()
                            || (lifetime_options.is_callable_param && !is_thread_safe_ref)
                            || (lifetime_options.is_return_type
                                && !lifetime_options.allow_native_reference_return));
                    RsTypeKind::Reference {
                        referent: pointee,
                        mutability,
                        lifetime,
                        // lifetime_defaults_transform should never give us an LValueRef without
                        // a lifetime assignment.
                        is_cref,
                    }
                }
                PointerTypeKind::RValueRef => {
                    RsTypeKind::RvalueReference { referent: pointee, mutability, lifetime }
                }
                // Note: this conversion discards information about the nullability and lifetime
                // of the pointer. In the future, we may wish to consume this information along
                // with a user-provided annotation in order to convert some pointers into either
                // references or optional references.
                PointerTypeKind::NonNull | PointerTypeKind::Nullable | PointerTypeKind::Owned => {
                    RsTypeKind::Pointer {
                        pointee,
                        kind: RustPtrKind::CcPtr(pointer.kind()),
                        mutability,
                    }
                }
            })
        }
        CcTypeVariant::FuncPointer(fp) => {
            let (return_cc_type, param_cc_types) = fp
                .param_and_return_types()
                .split_last()
                .expect("In well-formed IR function pointers include at least the return type");
            let return_type = Rc::new(db.rs_type_kind_with_lifetime_elision(
                return_cc_type.clone(),
                LifetimeOptions {
                    assume_lifetimes: lifetime_options.assume_lifetimes,
                    ..LifetimeOptions::default()
                },
            )?);
            let param_types = param_cc_types
                .iter()
                .map(|param_type| {
                    db.rs_type_kind_with_lifetime_elision(
                        param_type.clone(),
                        LifetimeOptions {
                            assume_lifetimes: lifetime_options.assume_lifetimes,
                            ..LifetimeOptions::default()
                        },
                    )
                })
                .collect::<Result<Rc<[_]>>>()?;
            if let Some(c_array) = param_types
                .iter()
                .chain(Some(return_type.as_ref()))
                .find_map(RsTypeKind::contains_c_array)
            {
                bail!(
                    "C-style array types are not supported in function pointers yet: \
                    {} (b/575922365)",
                    c_array.display_cc_type_name_for_rs_type(),
                );
            }
            error_report::ensure!(
                return_type.is_c_abi_compatible_by_value(),
                "Function pointer return type `{}` requires an FFI thunk (and function pointers don't have a thunk)",
                db.cc_type_debug_name(return_cc_type),
            );
            for (i, (param_type, param_cc_type)) in
                param_types.iter().zip(param_cc_types).enumerate()
            {
                error_report::ensure!(
                    param_type.is_c_abi_compatible_by_value(),
                    "Function pointer parameter #{i} of type `{}` requires an FFI thunk (and function pointers don't have a thunk)",
                    db.cc_type_debug_name(param_cc_type),
                );
            }
            Ok(RsTypeKind::FuncPtr {
                option: !fp.non_null(),
                cc_calling_conv: fp.call_conv(),
                return_type,
                param_types,
            })
        }
        CcTypeVariant::Decl(id) => {
            let item = db.find_untyped_decl(*id);

            if let Err(no_bindings_reason) = db.has_bindings(item.clone()) {
                let error: Error;
                // This is where a decl without bindings becomes an error in its user, so record
                // that the error is caused by the decl. The decl's own errors are reported for
                // the decl itself.
                let unsupported_alias_error = |reason: Error| {
                    use ir::GenericItem;
                    let desc = reason.to_string().replace('\n', "\n  ");
                    error_report::blocked_by(
                        db.blocker(item.id()),
                        anyhow!(
                            "Unsupported type alias {name}:\n  {desc}",
                            name = db.debug_name(item.id())
                        ),
                    )
                };
                // Alias fallbacks: type aliases are unique among items, in that if the item
                // defining the alias fails to receive bindings, we can still use the aliased type.
                if let ir::Item::TypeAlias(alias) = item {
                    // Additionally, we should not "see through" type aliases that are specifically
                    // not on targets that intend to support Rust users of those type aliases.
                    // (If we did, then a C++ library owner could break Rust callers, which is a
                    // maintenance responsibility that they did not sign up for!)
                    error = if !matches!(
                        no_bindings_reason,
                        NoBindingsReason::MissingRequiredFeatures { .. }
                    ) {
                        let mut underlying_type = alias.underlying_type().clone();
                        if underlying_type.explicit_lifetimes().is_empty() {
                            *underlying_type.explicit_lifetimes_mut() =
                                ty.explicit_lifetimes().into();
                        }
                        match db
                            .rs_type_kind_with_lifetime_elision(underlying_type, lifetime_options)
                        {
                            Ok(ty) => return Ok(ty),
                            Err(err) => unsupported_alias_error(err),
                        }
                    } else {
                        // Preserve the underlying reason so callers know why the alias has no
                        // bindings (e.g., Crubit is not enabled on its defining target).
                        unsupported_alias_error(no_bindings_reason.into())
                    };
                } else {
                    error =
                        error_report::blocked_by(db.blocker(item.id()), no_bindings_reason.into());
                }
                // Comprehensive fallbacks: if we can delay reifying the error, delay it.
                if let Ok(symbol) = cpp_type_name::tagless_cpp_type_name_for_item(item, db) {
                    return Ok(RsTypeKind::Error {
                        symbol: intern!(db.interner(), "{symbol}"),
                        cc_name: db.debug_name(item.id()),
                        error,
                        visibility_override: None,
                    });
                }
                return Err(error);
            }

            let (decl_assumes_lifetimes, item) = {
                if let Some(owning_target) = item.owning_target() {
                    let decl_assumes_lifetimes = db
                        .ir()
                        .target_crubit_features(&owning_target)
                        .contains(crubit_feature::CrubitFeature::AssumeLifetimes)
                        && !item_is_or_aliases_string_view(db, item);
                    (
                        decl_assumes_lifetimes,
                        if decl_assumes_lifetimes {
                            db.lifetime_defaults_transform_item(item.clone())?
                        } else {
                            item.clone()
                        },
                    )
                } else {
                    (false, item.clone())
                }
            };

            let lifetimes: Vec<Lifetime> =
                if decl_assumes_lifetimes || lifetime_options.assume_lifetimes {
                    if ty.explicit_lifetimes().is_empty()
                        && lifetime_options.is_callable_param
                        && lifetime_options.assume_lifetimes
                    {
                        let arity = db.decl_lifetime_arity(item.id()).unwrap_or(0);
                        vec![Lifetime::elided(); arity]
                    } else {
                        ty.explicit_lifetimes().iter().map(|lt| Lifetime::new(lt)).collect()
                    }
                } else {
                    vec![]
                };

            let template_args: Option<Rc<[CcType]>> = ty.decl_template_args().map(Rc::from);

            // This is the implementation of `BindingsGenerator::rs_type_kind()`, so of
            // course we can't call `rs_type_kind` here, and instead reuse the raw construction
            // logic.
            let type_kind =
                RsTypeKind::from_item_raw(db, item, &lifetime_options, &template_args, &lifetimes)?;

            // A smart pointer is non-null (bare `Ptr`) only if its use site promises so; every
            // other use may be null (`Nullable<Ptr>`).
            Ok(if !ty.is_nonnull() { type_kind.into_nullable_smart_pointer() } else { type_kind })
        }
        CcTypeVariant::Error(e) => {
            let err: Error = error_report::FormattedError::new(
                e.error.fmt.to_string().into(),
                e.error.message.to_string().into(),
            )
            .into();
            let err = match e.blocked_by() {
                Some(blocker) => error_report::blocked_by(
                    error_report::Blocker {
                        name: Arc::from(blocker.name()),
                        unique_name: blocker.unique_name().map(Arc::from),
                        defining_target: blocker.defining_target().map(|t| Arc::from(t.as_str())),
                    },
                    err,
                ),
                None => err,
            };
            Err(err)
        }
    }
}
