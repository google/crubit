// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
#![allow(clippy::collapsible_else_if)]

use arc_anyhow::{Context, Result};
use code_gen_utils::{format_nonportable_cc_type_name, make_rs_ident, make_rs_lifetime_ident};
use cpp_type_name::{cpp_tagless_type_name_for_record, cpp_type_name_for_record};
use database::code_snippet::{
    ApiSnippets, AssertableTrait, Assertion, BitPadding, BitfieldComment, CfiEncodingAttr,
    CrubitAnnotateAttr, DeleteImpl, DeprecatedAttr, DeriveAttr, DisplayImpl, Feature,
    FieldDefinition, FieldType, GeneratedItem, MustUseAttr, NoUniqueAddressAccessor,
    RecursivelyPinnedAttr, SendSyncImpl, SizeofImpl, StructOrUnion, Thunk, ThunkImpl, UpcastImpl,
    UpcastImplBody, Visibility,
};
use database::rs_snippet::{
    should_derive_clone, should_suppress_all_inherent_methods_of_record, RsTypeKind,
};
use database::{intern, BindingsGenerator};
use error_report::ensure;
use flagset::FlagSet;
use generate_comment::{generate_doc_comment, generate_unsupported};
use ir::*;
use itertools::Itertools;
use proc_macro2::{Ident, TokenStream};
use quote::quote;
use quote::ToTokens;
use std::collections::HashMap;
use std::iter;
use std::num::NonZeroUsize;
use std::rc::Rc;

mod generate_customized_methods;

use crate::generate_customized_methods::generate_customized_methods;

/// Returns whether fields of type `ty` need to be wrapped in `ManuallyDrop<T>`
/// to prevent the fields from being destructed twice (once by the C++
/// destructor calkled from the `impl Drop` of the struct and once by `drop` on
/// the Rust side).
///
/// A type is safe to destroy twice if it implements `Copy`. Fields of such
/// don't need to be wrapped in `ManuallyDrop<T>` even if the struct
/// containing the fields provides an `impl Drop` that calles into a C++
/// destructor (in addition to dropping the fields on the Rust side).
///
/// Note that it is not enough to just be `!needs_drop<T>()`: Rust only
/// guarantees that it is safe to use-after-destroy for `Copy` types. See
/// e.g. the documentation for
/// [`drop_in_place`](https://doc.rust-lang.org/std/ptr/fn.drop_in_place.html):
///
/// > if `T` is not `Copy`, using the pointed-to value after calling
/// > `drop_in_place` can cause undefined behavior
///
/// For non-Copy union fields, failing to use `ManuallyDrop<T>` would
/// additionally cause a compile-time error until https://github.com/rust-lang/rust/issues/55149 is stabilized.
fn needs_manually_drop(ty: &RsTypeKind) -> bool {
    !ty.implements_copy()
}

/// Generates Rust source code for a given incomplete record declaration.
pub fn generate_incomplete_record(
    db: &BindingsGenerator,
    incomplete_record: FfiRc<IncompleteRecord>,
) -> Result<ApiSnippets> {
    db.errors().add_category(error_report::Category::NonMovable);

    let cc_type = format_nonportable_cc_type_name(incomplete_record.cc_name().as_str())
        .expect("IncompleteRecord has invalid type name");
    let namespace_qualifier = db.cc_namespace_qualifier(&incomplete_record).format_for_cc()?;
    Ok(ApiSnippets {
        generated_items: HashMap::from([(
            incomplete_record.id(),
            GeneratedItem::ForwardDeclare {
                ident: make_rs_ident(incomplete_record.rs_name().as_str()),
                symbol: quote! {#namespace_qualifier #cc_type}.to_string(),
            },
        )]),
        ..Default::default()
    })
}

fn make_rs_field_ident(field: &Field, field_index: usize) -> Ident {
    match field.rust_identifier() {
        None => make_rs_ident(&format!("__unnamed_field{}", field_index)),
        Some(ident) => make_rs_ident(ident.as_str()),
    }
}

fn is_debug_formattable(db: &BindingsGenerator, ty: &ir::CcType) -> bool {
    match ty.variant() {
        ir::CcTypeVariant::Primitive(_)
        | ir::CcTypeVariant::Pointer(_)
        | ir::CcTypeVariant::FuncPointer(_) => true,
        ir::CcTypeVariant::Decl(id) => match db.find_decl::<ir::Item>(*id) {
            Ok(ir::Item::Record(rec)) => rec.impl_debug(),
            Ok(ir::Item::Enum(_)) => true,
            Ok(ir::Item::TypeAlias(alias)) => is_debug_formattable(db, alias.underlying_type()),
            Ok(ir::Item::ExistingRustType(existing_type)) => existing_type.impl_debug(),
            _ => false,
        },
        ir::CcTypeVariant::ConstantArray(arr) => is_debug_formattable(db, arr.element_type()),
        ir::CcTypeVariant::Error(_) => false,
    }
}

/// Returns whether the `impl Debug` generated for `record` prints its fields and base classes.
///
/// The `Debug` impl of a union doesn't print any fields. Fields of packed records may be
/// unaligned, so their `Debug` impl copies each field out instead of taking a reference to it.
/// Therefore, the `Debug` impl of a packed record only prints fields if every field that would be
/// printed is `Copy`; otherwise, like the `Debug` impl of a union, it doesn't print any fields.
fn debug_impl_prints_fields(db: &BindingsGenerator, record: &Record) -> bool {
    if record.is_union() {
        return false;
    }
    if !record.is_packed() {
        return true;
    }
    record.fields().iter().all(|field| {
        let Some(field_rs_type_kind) = debug_printed_field_rs_type_kind(db, record, field) else {
            return true;
        };
        // `mutable` fields are wrapped in a `Cell`, which is never `Copy`.
        !field.is_mutable() && field_rs_type_kind.implements_copy()
    })
}

/// If `field` is printed by the field-wise `Debug` impl generated for `record`, returns its type.
///
/// This is the single source of truth for which fields are printed: `field_definition` uses it to
/// set `FieldDefinition::Field::is_debug_formattable`, which `generate_record`'s `debug_impl` uses
/// to select the fields to print.
fn debug_printed_field_rs_type_kind(
    db: &BindingsGenerator,
    record: &Record,
    field: &Field,
) -> Option<RsTypeKind> {
    if field.size() == 0
        || field.is_bitfield()
        || field.cpp_identifier().is_none()
        || !is_debug_formattable(db, field.type_())
    {
        return None;
    }
    let field_rs_type_kind = get_field_rs_type_kind_for_layout(db, record, field).ok()?;
    if field.is_mutable() && !field_rs_type_kind.implements_copy() {
        // Crubit binds `mutable` fields to `Cell<T>`, which only implements `Debug` when
        // `T: Copy + Debug`.
        return None;
    }
    if record.is_packed() && type_has_repr_align(db, &field_rs_type_kind) {
        // Represented as a blob of bytes.
        return None;
    }
    Some(field_rs_type_kind)
}

/// Gets the type of `field` for layout purposes.
///
/// Note that `get_field_rs_type_kind_for_layout` may return Err even if
/// `rs_type_kind` returns Ok.
///
/// In particular, this happens if the field has an unknown size. For example,
/// if it is an error type, or uses an attribute which is not
/// supported (with the current Crubit features), such as
/// `[[no_unique_address]]`.
///
/// Such unsupported fields should be replaced with a typeless, unaligned block
/// of memory, of a size that can fill up space to the next field.
///
/// See docs/design/struct_layout.md
fn get_field_rs_type_kind_for_layout(
    db: &BindingsGenerator,
    record: &Record,
    field: &Field,
) -> Result<RsTypeKind> {
    let type_kind = db.field_rs_type_kind_for_layout(record, field)?;

    // In supported, we replace nontrivial fields with opaque blobs.
    // This is because we likely don't want the `ManuallyDrop<T>` solution to be the
    // one users get.
    //
    // Users can still work around this with accessor functions.
    if db.record_should_implement_drop(record)
        && !record.is_union()
        && needs_manually_drop(&type_kind)
    {
        for target in
            db.defining_target(record.id()).as_ref().into_iter().chain([record.owning_target()])
        {
            let enabled_features = db.ir().target_crubit_features(target);
            ensure!(
                enabled_features.contains(crubit_feature::CrubitFeature::Experimental),
                "nontrivial fields would be destroyed in the wrong order"
            );
        }
    }
    Ok(type_kind)
}

fn collect_unqualified_member_functions_from_all_bases(
    db: &BindingsGenerator,
    record: &Record,
) -> Vec<FfiRc<Func>> {
    record
        .unambiguous_public_bases()
        .iter()
        .flat_map(|base_class| {
            let Some(item) = db.ir().get_decl(base_class.base_record_id()) else {
                return vec![];
            };

            match item {
                Item::Record(base_record) => {
                    if !can_forward_inherited_members_from_base(db, record, base_record) {
                        return vec![];
                    }
                    // Constructors and destructors are not inherited as methods in C++ (even if
                    // renamed to an identifier via `CRUBIT_RUST_NAME`).
                    db.collect_unqualified_member_functions(base_record.clone())
                        .iter()
                        .filter(|func| {
                            !func.cc_name().is_constructor() && !func.cc_name().is_destructor()
                        })
                        .cloned()
                        .collect()
                }
                _ => vec![],
            }
        })
        .collect()
}

fn has_lifetime_params(db: &BindingsGenerator, record: &FfiRc<Record>) -> bool {
    let mut features = db.ir().target_crubit_features(record.as_ref().owning_target());
    if let Some(defining_target) = db.defining_target(record.id()) {
        features |= db.ir().target_crubit_features(&defining_target);
    }
    if !features.contains(crubit_feature::CrubitFeature::AssumeLifetimes) {
        return false;
    }
    db.lifetime_defaults_transform_record(record.clone())
        .is_ok_and(|r| !r.lifetime_inputs().is_empty())
}

/// Checks whether `record` can be upcast to its base class `base_record`, and if so returns the
/// `RsTypeKind` of `base_record` (or an explanatory error message if upcasting is blocked).
fn upcast_base(
    db: &BindingsGenerator,
    record: &Record,
    base_record: &FfiRc<Record>,
) -> std::result::Result<RsTypeKind, String> {
    let Ok(base_type) = db.rs_type_kind(base_record.as_ref().into()) else {
        // The base type is unknown to Crubit, so don't generate upcast code for it.
        return Err(format!(
            "'{}' cannot be upcasted to '{}' because the base type doesn't have Crubit bindings.",
            record.cc_name(),
            base_record.cc_name(),
        ));
    };
    if let RsTypeKind::Error { error, .. } = base_type {
        return Err(format!(
            "'{}' cannot be upcasted to '{}' because the base type doesn't have Crubit bindings: \
             {error}",
            record.cc_name(),
            base_record.cc_name(),
        ));
    }
    if base_type.is_bridge_type() {
        return Err(format!(
            "'{}' cannot be upcasted to '{}' because '{}' is a bridged type.",
            record.cc_name(),
            base_record.cc_name(),
            base_record.cc_name(),
        ));
    }
    if record.is_packed() {
        return Err(format!(
            "'{}' cannot be upcasted to '{}' because '{}' is packed, so its base class subobjects \
             may be misaligned.",
            record.cc_name(),
            base_record.cc_name(),
            record.cc_name(),
        ));
    }
    // A `Copy` record represents its base class subobjects as plain bytes, not `Cell`s
    // (b/481405536), so mutating a base class subobject through a `&Base` created from a `&Derived`
    // is UB. That is only possible if `Base` has interior mutability, which a `Copy` type can't.
    if record.should_derive_copy() && !base_record.should_derive_copy() {
        return Err(format!(
            "'{}' cannot be upcasted to '{}' because '{}' may have interior mutability, but '{}' \
             represents it as immutable bytes (b/481405536).",
            record.cc_name(),
            base_record.cc_name(),
            base_record.cc_name(),
            record.cc_name(),
        ));
    }
    if has_lifetime_params(db, base_record) {
        return Err(format!(
            "'{}' cannot be upcasted to '{}' because '{}' has lifetime parameters.",
            record.cc_name(),
            base_record.cc_name(),
            base_record.cc_name(),
        ));
    }
    // TODO(b/599419760): Support `oops::Inherits` for `UniformReprTemplateType` base classes.
    if matches!(base_type, RsTypeKind::Record { uniform_repr_template_type: Some(_), .. }) {
        return Err(format!(
            "'{}' cannot be upcasted to '{}' because '{}' is bound as a handwritten Rust type \
             (b/599419760).",
            record.cc_name(),
            base_record.cc_name(),
            base_record.cc_name(),
        ));
    }
    Ok(base_type)
}

/// Returns whether inherited member functions from `base_record` can be forwarded onto `record`.
fn can_forward_inherited_members_from_base(
    db: &BindingsGenerator,
    record: &Record,
    base_record: &FfiRc<Record>,
) -> bool {
    // Inherited methods are forwarded by upcasting `self`.
    let Ok(base_type) = upcast_base(db, record, base_record) else {
        return false;
    };
    // TODO(b/416658904): Support forwarding from base records owned by another target.
    // Base records owned by another target (such as `preferred_name` template specializations)
    // do not emit thunks in the current crate.
    if !db.ir().is_current_target(base_record.as_ref().owning_target()) {
        return false;
    }
    !should_suppress_all_inherent_methods_of_record(&base_type)
}

/// Implementation of `BindingsGenerator::collect_unqualified_member_functions`.
pub fn collect_unqualified_member_functions(
    _db: &BindingsGenerator,
    record: FfiRc<Record>,
) -> Vec<FfiRc<Func>> {
    record
        .children()
        .iter()
        .filter_map(|child_item| {
            if let Item::Func(member_function) = child_item
                // Hidden friends are children of the record, but not members of it.
                && member_function.adl_enclosing_record().is_none()
                && let UnqualifiedIdentifier::Identifier(_) = member_function.rs_name()
            {
                Some(member_function.clone())
            } else {
                None
            }
        })
        .collect()
}

/// Removes functions that are ambiguous from the list of inherited functions.
///
/// Ambiguous functions are functions that have the same name as a function in
/// the base class.
fn filter_out_ambiguous_member_functions(
    db: &BindingsGenerator,
    derived_record: FfiRc<Record>,
    inherited_functions: Vec<FfiRc<Func>>,
) -> Vec<FfiRc<Func>> {
    let derived_member_functions = db
        .collect_unqualified_member_functions(derived_record.clone())
        .iter()
        .map(|func| (func.rs_name().clone(), func.clone()))
        .collect::<HashMap<_, _>>();
    let mut func_counter = HashMap::<_, (&FfiRc<Func>, u32)>::new();
    for func in inherited_functions.iter() {
        let Ok(Some(_)) = db.generate_function(func.clone(), None) else {
            continue;
        };
        let unqualified_name = func.rs_name().clone();
        if derived_member_functions.contains_key(&unqualified_name) {
            continue;
        }
        func_counter.entry(unqualified_name).and_modify(|pair| pair.1 += 1).or_insert((func, 1));
    }
    func_counter
        .values()
        .filter_map(|(func, count)| if *count == 1 { Some((*func).clone()) } else { None })
        // `generate_function` doesn't check `has_bindings`: `generate_item` does that after the
        // fact. If the base class method has no bindings (e.g. because it uses a type from a
        // target without Crubit), then its thunk is not generated, so the derived class must not
        // forward to it either. This is checked after counting, so that a method without bindings
        // still makes its overloads ambiguous.
        .filter(|func| db.has_bindings(Item::Func(func.clone())).is_ok())
        // Sort by name to make the output deterministic.
        .sorted_by_key(|func| func.rs_name().identifier_as_str().unwrap().to_string())
        .collect()
}

/// Returns whether the generated Rust struct for `record` will have an explicit
/// `#[repr(align(N))]` attribute.
///
/// This is the single source of truth for the `align` field of
/// `database::code_snippet::Record` computed in `generate_record`.
///
/// It's also needed because Rust rejects `#[repr(packed)]` structs that contain
/// (directly or transitively) a `#[repr(align)]` type, so packed records must
/// know which of their fields to erase into opaque byte blobs.
fn record_has_repr_align(db: &BindingsGenerator, record: &Record) -> bool {
    // Packed records never get `#[repr(align)]`, and an alignment of 1 needs no
    // explicit attribute.
    if record.is_packed() || record.size_align().alignment() <= 1 {
        return false;
    }
    // The C++ record has an explicit alignment (e.g. `alignas`), or it is
    // thread-safe and represented by an opaque `UnsafeCell<[MaybeUninit<u8>; N]>`
    // body whose natural alignment is 1.
    if record.override_alignment() || record.is_thread_safe() {
        return true;
    }
    // Bitfields, zero-sized fields (e.g. `T[0]`, `T[]`, `int : 0;`, or empty
    // `[[no_unique_address]]` fields, which `generate_record` omits), and
    // fields whose type can't be represented in Rust (which are emitted as
    // unaligned byte blobs) mean the struct's alignment may no longer follow
    // from its emitted fields and must be set explicitly.
    // Empty types with `no_unique_address` would normally have an alignment of 1, but if the
    // empty type has an `alignas`, then alignment could be more than 1.
    for field in record.fields() {
        if field.is_bitfield()
            || field.size() == 0
            || get_field_rs_type_kind_for_layout(db, record, field).is_err()
        {
            return true;
        }
    }
    false
}

/// Returns whether `type_kind` is a record that has `#[repr(align)]`, or that
/// transitively contains a field of such a type.
///
/// Rust forbids such types as fields of a `#[repr(packed)]` struct (error
/// E0588), so fields of these types in packed records are represented as opaque
/// byte blobs instead.
fn type_has_repr_align(db: &BindingsGenerator, type_kind: &RsTypeKind) -> bool {
    match type_kind.unalias() {
        RsTypeKind::CArray { element_type, .. } => type_has_repr_align(db, element_type),
        RsTypeKind::Record { record, .. } => {
            if record_has_repr_align(db, record) {
                return true;
            }
            for field in record.fields() {
                if let Ok(field_type_kind) = db.rs_type_kind(field.type_().clone())
                    && type_has_repr_align(db, &field_type_kind)
                {
                    return true;
                }
            }
            false
        }
        _ => false,
    }
}

#[allow(clippy::too_many_arguments)]
fn field_definition(
    db: &BindingsGenerator,
    record: &Record,
    field: Option<&ir::Field>,
    field_index: usize,
    prev_end: usize,
    offset: usize,
    end: usize,
    desc: &[BitfieldComment],
    fields_that_must_be_copy: &mut Vec<TokenStream>,
) -> Result<FieldDefinition> {
    // TODO(b/481405536): we should do this unconditionally.
    let internally_mutable_unknown_fields = !record.should_derive_copy();

    // opaque blob representations are always unaligned, even though the actual C++
    // field might be aligned. To put the current field at the right offset, we
    // might need to insert some extra padding.
    //
    // No padding should be needed if the type of the current field is
    // known (i.e. if the current field is correctly aligned based on
    // its original type).
    //
    // We also don't need padding if we're in a union.
    let padding_size_in_bits = if record.is_union()
        || field.map(|f| get_field_rs_type_kind_for_layout(db, record, f).is_ok()).unwrap_or(false)
    {
        0
    } else {
        let padding_start = prev_end.div_ceil(8) * 8; // round up to byte boundary
        offset - padding_start
    };

    let padding = NonZeroUsize::new(padding_size_in_bits)
        .map(|size| BitPadding { size, internally_mutable: internally_mutable_unknown_fields });

    // Bitfields get represented by private padding to ensure overall
    // struct layout is compatible.
    let Some(field) = field else {
        return Ok(FieldDefinition::Bitfield {
            field_index,
            desc: desc.to_vec(),
            padding,
            bits: BitPadding {
                size: NonZeroUsize::new(end - offset)
                    .expect("Bit padding should always be greater than 0"),
                internally_mutable: internally_mutable_unknown_fields,
            },
        });
    };

    let deprecated_attr = field.deprecated().map(|s| DeprecatedAttr(Rc::from(s)));
    let ident = make_rs_field_ident(field, field_index);
    let field_rs_type_kind = get_field_rs_type_kind_for_layout(db, record, field);
    let field_has_repr_align_in_packed = record.is_packed()
        && field_rs_type_kind.as_ref().is_ok_and(|tk| type_has_repr_align(db, tk));
    let doc_comment = if field_has_repr_align_in_packed {
        generate_doc_comment(
            Some("Reason for representing this field as a blob of bytes:\nRust does not support packed structs containing `#[repr(align)]` types"),
            None,
            None,
            db.is_golden_test(),
            db.kythe_annotations(),
        )
    } else {
        match &field_rs_type_kind {
            Ok(_) => generate_doc_comment(
                field.doc_comment(),
                None,
                None,
                db.is_golden_test(),
                db.kythe_annotations(),
            ),
            Err(msg) => {
                use std::fmt::Write;

                let mut new_text = field
                    .doc_comment()
                    .map(|doc_comment| format!("{doc_comment}\n\n"))
                    .unwrap_or_default();
                let _ = write!(
                    &mut new_text,
                    "Reason for representing this field as a blob of bytes:\n{msg:#}"
                );
                generate_doc_comment(
                    Some(new_text.as_str()),
                    None,
                    None,
                    db.is_golden_test(),
                    db.kythe_annotations(),
                )
            }
        }
    };
    let visibility = if field.access() == AccessSpecifier::Public
        && field_rs_type_kind.is_ok()
        && !field_has_repr_align_in_packed
    {
        Visibility::Public
    } else {
        Visibility::PubCrate
    };

    let field_type = match field_rs_type_kind {
        Err(_) => FieldType::Erased(BitPadding {
            size: NonZeroUsize::new(end - field.offset())
                .expect("Bit padding should always be greater than 0"),
            internally_mutable: internally_mutable_unknown_fields,
        }),
        Ok(_) if field_has_repr_align_in_packed => FieldType::Erased(BitPadding {
            size: NonZeroUsize::new(end - field.offset())
                .expect("Bit padding should always be greater than 0"),
            internally_mutable: internally_mutable_unknown_fields,
        }),
        Ok(type_kind) => {
            let ty = type_kind.to_token_stream(db);
            let mut wrap_in_manually_drop = false;
            if db.record_should_implement_drop(record) || record.is_union() {
                if needs_manually_drop(&type_kind) {
                    // TODO(jeanpierreda): b/212690698 - Avoid (somewhat unergonomic)
                    // ManuallyDrop if we can ask Rust to preserve field destruction order
                    // if the destructor is the SpecialMemberFunc::NontrivialMembers case.
                    wrap_in_manually_drop = true;
                } else {
                    fields_that_must_be_copy.push(ty.clone());
                }
            };
            FieldType::Type {
                needs_manually_drop: wrap_in_manually_drop,
                needs_cell: field.is_mutable(),
                ty,
            }
        }
    };

    Ok(FieldDefinition::Field {
        field_index,
        padding,
        doc_comment,
        deprecated_attr,
        visibility,
        ident,
        field_type,
        is_debug_formattable: debug_printed_field_rs_type_kind(db, record, field).is_some(),
    })
}

/// Lists the C++ subobjects of `record` that are not represented as typed Rust fields, which
/// prevent `rustc` from inferring `Send` or `Sync`.
///
/// Returns markdown bullets, each on a new line, to follow "Cannot infer `Send` because:". Returns
/// `None` if every C++ subobject is represented as a typed Rust field (or is an integer/enum
/// bitfield), so `rustc` can safely infer `Send` and `Sync` on its own.
fn unrepresented_subobjects(
    record: &Record,
    head_padding_bytes: usize,
    field_definitions: &[FieldDefinition],
) -> Option<String> {
    use std::fmt::Write as _;
    fn quoted(fields: &[String]) -> impl std::fmt::Display + '_ {
        fields.iter().format_with(", ", |field, f| f(&format_args!("`{field}`")))
    }
    let mut reasons = String::new();

    // Base class subobjects (including empty bases with 0 bytes of head padding) are never emitted
    // as typed Rust fields, and an empty base may still opt out of `Send`/`Sync`.
    if record.is_derived_class() {
        reasons.push_str("\n* base class subobjects are not represented as Rust fields");
    } else if head_padding_bytes > 0
        && (!record.fields().is_empty() || record.size_align().size() > 1)
    {
        // Non-empty `__non_field_data` on a non-derived class (such as a vptr) holds C++ state
        // whose thread-safety `rustc` can't see. 0-byte `__non_field_data` on a non-derived
        // non-aggregate (emitted only to block direct initialization) and the single byte of an
        // empty non-derived class hold no C++ data.
        reasons.push_str(
            "\n* non-field data (such as a vtable pointer) is represented as opaque bytes",
        );
    }

    let erased_fields: Vec<String> = field_definitions
        .iter()
        .filter_map(|field_def| match field_def {
            FieldDefinition::Field { ident, field_type: FieldType::Erased(_), .. } => {
                Some(ident.to_string().trim_start_matches("r#").to_string())
            }
            _ => None,
        })
        .collect();
    match erased_fields.as_slice() {
        [] => {}
        [field] => write!(reasons, "\n* field `{field}` is represented as opaque bytes").unwrap(),
        fields => write!(reasons, "\n* fields {} are represented as opaque bytes", quoted(fields))
            .unwrap(),
    }

    // Zero-sized data members (e.g. `[[no_unique_address]]` empty members and zero-length arrays)
    // are skipped when building `fields_with_bounds`, so `rustc` never sees their types. Unnamed
    // zero-width bitfields (`int : 0;`) are alignment directives holding no subobject, so they are
    // excluded.
    let zero_sized_fields: Vec<String> = record
        .fields()
        .iter()
        .filter(|field| field.size() == 0 && !field.is_bitfield())
        .map(|field| field.cpp_identifier().map_or("<unnamed>", |id| id.as_str()).to_string())
        .collect();
    match zero_sized_fields.as_slice() {
        [] => {}
        [field] => {
            write!(reasons, "\n* zero-sized field `{field}` is not represented as a Rust field")
                .unwrap()
        }
        fields => write!(
            reasons,
            "\n* zero-sized fields {} are not represented as Rust fields",
            quoted(fields)
        )
        .unwrap(),
    }

    (!reasons.is_empty()).then_some(reasons)
}

/// Lists the parts of `record` that Crubit wraps in `Cell`, which make it `!Sync` even when every
/// C++ subobject is represented as a Rust field.
///
/// Returns markdown bullets, each on a new line, to follow "Cannot infer `Sync` because:". Returns
/// `None` if nothing is wrapped in `Cell`.
fn interior_mutability(
    record: &Record,
    head_padding: Option<usize>,
    field_definitions: &[FieldDefinition],
) -> Option<String> {
    use std::fmt::Write as _;
    let mut reasons = String::new();

    // Records that aren't trivially copyable store the bytes Crubit doesn't model (including a
    // zero-length `__non_field_data`) in `Cell`, because they might hide `mutable` C++ state
    // (b/481405536).
    let has_cell_bytes = !record.should_derive_copy()
        && (head_padding.is_some()
            || field_definitions.iter().any(|field_def| match field_def {
                FieldDefinition::Bitfield { .. } => true,
                FieldDefinition::Field { padding, field_type, .. } => {
                    padding.is_some() || matches!(field_type, FieldType::Erased(_))
                }
            }));
    if has_cell_bytes {
        reasons.push_str(
            "\n* the type isn't trivially copyable, so C++ data that isn't represented as a Rust \
             field is stored in `Cell`s, in case it holds `mutable` state",
        );
    }

    let mutable_fields: Vec<String> = field_definitions
        .iter()
        .filter_map(|field_def| match field_def {
            FieldDefinition::Field {
                ident,
                field_type: FieldType::Type { needs_cell: true, .. },
                ..
            } => Some(ident.to_string().trim_start_matches("r#").to_string()),
            _ => None,
        })
        .collect();
    match mutable_fields.as_slice() {
        [] => {}
        [field] => write!(reasons, "\n* field `{field}` is `mutable`, so it is a `Cell`").unwrap(),
        fields => write!(
            reasons,
            "\n* fields {} are `mutable`, so they are `Cell`s",
            fields.iter().format_with(", ", |field, f| f(&format_args!("`{field}`")))
        )
        .unwrap(),
    }

    (!reasons.is_empty()).then_some(reasons)
}

/// Returns the `Send` or `Sync` impl to emit for a record, given the polarity from its C++
/// annotations.
///
/// Explicit annotations are always honored. Without one, `raw_string_view` is positively
/// implemented (it is a read-only byte slice view whose bytes can only be accessed via `unsafe`).
/// Other records get no impl if all C++ subobjects are represented as Rust fields, so that `rustc`
/// infers the trait from the fields; otherwise a documented negative impl is emitted explaining
/// what prevented inference.
fn send_sync_impl(
    db: &BindingsGenerator,
    record: &Record,
    trait_name: &str,
    annotated: TraitImplPolarity,
    unrepresented: Option<&str>,
) -> SendSyncImpl {
    match annotated {
        TraitImplPolarity::Positive => SendSyncImpl::Positive,
        TraitImplPolarity::Negative => SendSyncImpl::Negative { doc_comment: None },
        TraitImplPolarity::None if record.is_raw_string_view() => SendSyncImpl::Positive,
        TraitImplPolarity::None => match unrepresented {
            None => SendSyncImpl::None,
            Some(unrepresented) => SendSyncImpl::Negative {
                doc_comment: generate_doc_comment(
                    Some(&format!("Cannot infer `{trait_name}` because:{unrepresented}")),
                    None,
                    None,
                    db.is_golden_test(),
                    db.kythe_annotations(),
                ),
            },
        },
    }
}

/// Implementation of `BindingsGenerator::generate_record`.
#[cfg_attr(enable_heap_profiling, inline(never))]
pub fn generate_record(db: &BindingsGenerator, record: FfiRc<Record>) -> Result<ApiSnippets> {
    use error_report::Category;
    db.errors().add_category(Category::Type);
    let record_safety = db.record_safety(record.clone());
    if record_safety.is_some() {
        db.errors().add_category(Category::Unsafe);
    }
    if !record.is_unpin() {
        db.errors().add_category(Category::NonMovable);
    }
    if record.template_specialization().is_some() {
        db.errors().add_category(Category::GenericInstantiation);
    }

    let mut record_rs_type_kind = db.rs_type_kind(record.as_ref().into())?;
    if matches!(
        &record_rs_type_kind,
        RsTypeKind::Record { uniform_repr_template_type: Some(_), .. }
    ) {
        db.errors().add_category(Category::GenericInstantiation);
        return Ok(ApiSnippets::default());
    }
    if record_rs_type_kind.is_bridge_type() {
        // std::pair is a bridge type, but it can fall back to a layout-compatible
        // C++ struct representation (e.g., inside std::optional). Therefore, its
        // struct definition must be generated.
        let is_std_pair = matches!(
            record_rs_type_kind.unalias(),
            RsTypeKind::BridgeType {
                bridge_type: database::rs_snippet::BridgeRsTypeKind::StdPair(..),
                ..
            }
        );
        if !is_std_pair {
            db.errors().add_category(Category::Bridge);
            return Ok(ApiSnippets::default());
        }
        // Force the type to be evaluated in a layout-compatible context. This ensures
        // that its `to_token_stream()` yields the C++ struct name (e.g., `__CcTemplateInst...`)
        // instead of the bridged type (e.g., `(T1, T2)`), which prevents assertions
        // (like size, align, or Drop) from failing when tested against the Rust tuple.
        record_rs_type_kind = db.rs_type_kind_with_lifetime_elision(
            record.as_ref().into(),
            database::rs_snippet::LifetimeOptions {
                requires_layout_compatible: true,
                ..database::rs_snippet::LifetimeOptions::default()
            },
        )?;
    }

    let ir = db.ir();
    let crate_root_path = ir.crate_root_path_tokens();
    let ident = make_rs_ident(record.rs_name().as_str());
    let namespace_qualifier = db.namespace_qualifier(&record).format_for_rs();
    let qualified_ident = {
        quote! { #crate_root_path:: #namespace_qualifier #ident }
    };

    struct FieldWithLayout<'a> {
        /// The IR field. Note that bitfields are represented as `None`.
        ir: Option<&'a ir::Field>,
        /// The offset of the field in the struct.
        offset: usize,
        /// The offset of the end of the field or `None` for opaque fields.
        end: Option<usize>,
        description: Vec<BitfieldComment>,
    }

    let fields_with_bounds: Vec<FieldWithLayout> = record
        .fields()
        .iter()
        .filter_map(|field| {
            let size = NonZeroUsize::new(field.size())?;

            Some(FieldWithLayout {
                // We don't represent bitfields directly in Rust. We drop the field itself here
                // and only retain the offset information. Adjacent bitfields then get merged in
                // the next step.
                ir: if field.is_bitfield() { None } else { Some(field) },
                offset: field.offset(),
                // We retain the end offset of fields only if we have a matching Rust type
                // to represent them. Otherwise we'll fill up all the space to the next field.
                // See: docs/design/struct_layout.md
                end: match get_field_rs_type_kind_for_layout(db, &record, field) {
                    // Regular field
                    Ok(_rs_type) => Some(field.offset() + field.size()),
                    // Opaque field
                    Err(_error) => {
                        if record.is_union() {
                            Some(field.size())
                        } else {
                            None
                        }
                    }
                },
                description: vec![BitfieldComment {
                    field_name: field.rust_identifier().map(|i| Rc::from(i.as_str())),
                    bits: size,
                }],
            })
        })
        // Merge consecutive bitfields. This is necessary because they may share storage in the
        // same byte.
        .coalesce(|first, second| {
            if first.ir.is_none() && second.ir.is_none() {
                Ok(FieldWithLayout {
                    ir: None,
                    offset: first.offset,
                    end: second.end,
                    description: [first.description, second.description].concat(),
                })
            } else {
                Err((first, second))
            }
        })
        .collect();

    let mut fields_that_must_be_copy = vec![];

    // Pair up fields with the preceding and following fields (if any):
    // - the end offset of the previous field determines if we need to insert padding.
    // - the start offset of the next field may be need to grow the current field to there.
    // This uses two separate `map` invocations on purpose to limit available state.
    let field_definitions = iter::once(None)
        .chain(fields_with_bounds.iter().map(Some))
        .chain(iter::once(None))
        .tuple_windows()
        .enumerate()
        .map(|(index, (prev, cur, next))| {
            let cur = cur.unwrap();
            let prev_end = prev.and_then(|p| p.end).unwrap_or(cur.offset);
            let next_offset = next.map(|n| n.offset);
            let end = cur.end.or(next_offset).unwrap_or(record.size_align().size() * 8);

            if let Some(&FieldWithLayout { ir: Some(prev_ir), end: Some(prev_end), .. }) = prev {
                assert!(
                    record.is_union() || prev_end <= cur.offset,
                    "Unexpected offset+size for field {:?} in record {}",
                    prev_ir,
                    record.cc_name()
                );
            }
            field_definition(
                db,
                &record,
                cur.ir,
                index,
                prev_end,
                cur.offset,
                end,
                &cur.description,
                &mut fields_that_must_be_copy,
            )
        })
        .collect::<Result<Vec<_>>>()?;

    let field_offset_assertions = Assertion::FieldOffsets {
        qualified_ident: qualified_ident.clone(),
        fields_and_expected_offsets: fields_with_bounds
            .iter()
            .enumerate()
            .filter_map(|(field_index, field_with_layout)| {
                let field = field_with_layout.ir?;
                let field_ident = make_rs_field_ident(field, field_index);

                // The assertion below reinforces that the division by 8 on the next line is
                // justified (because the bitfields have been coallesced / filtered out
                // earlier).
                assert_eq!(field.offset() % 8, 0);
                let expected_offset = field.offset() / 8;

                Some((field_ident, expected_offset))
            })
            .collect(),
    };
    let mut api_snippets = ApiSnippets::default();
    let recursively_pinned_attr = if record.is_unpin() {
        None
    } else {
        // negative_impls are necessary for universal initialization due to Rust's
        // coherence rules: PhantomPinned isn't enough to prove to Rust that a
        // blanket impl that requires Unpin doesn't apply. See http://<internal link>=h.f6jp8ifzgt3n
        api_snippets.features |= Feature::negative_impls;
        Some(RecursivelyPinnedAttr { pinned_drop: db.record_should_implement_drop(&record) })
    };

    let needs_explicit_unpin_impl = record.is_unpin()
        && record
            .fields()
            .iter()
            .any(|f| db.field_rs_type_kind_for_layout(&record, f).is_ok_and(|k| !k.is_unpin()));

    // Adjust the struct to also include base class subobjects, vtables, etc.
    let head_padding_bytes = if let Some(first_field) = fields_with_bounds.first() {
        first_field.offset / 8
    } else if let Some(first_field) = record.fields().first()
        && !record.has_virtual_bases()
    {
        first_field.offset() / 8
    } else {
        record.size_align().size()
    };
    // Prevent direct initialization for non-aggregate structs.
    //
    // Technically, any implicit-lifetime type is going to be fine to initialize
    // using direct initialization of the fields, even if it is not an aggregate,
    // because this is "just" setting memory to the appropriate values, and
    // implicit-lifetime types can automatically begin their lifetime without
    // running a constructor at all.
    //
    // However, not all types used in interop are implicit-lifetime. For example,
    // while any `Unpin` C++ value is, some `!Unpin` structs (e.g. `std::list`)
    // will not be. So for consistency, we apply the same rule for both
    // implicit-lifetime and non-implicit-lifetime types: the C++ rule, that the
    // type must be an *aggregate* type.
    //
    // TODO(b/232969667): Protect unions from direct initialization, too.
    let allow_direct_init = record.is_aggregate() || record.is_union();
    let head_padding =
        if head_padding_bytes > 0 || !allow_direct_init { Some(head_padding_bytes) } else { None };
    // Virtual base class subobjects are laid out after the direct non-static data
    // members. When the last emitted field has a known end (so it was not already
    // stretched to `record.size_align().size()` as an opaque blob), cover the
    // trailing virtual base subobjects and padding explicitly.
    let tail_padding = if record.has_virtual_bases()
        && let Some(last_field) = fields_with_bounds.last()
        && let Some(last_field_end) = last_field.end
    {
        let fields_end_bytes = last_field_end.div_ceil(8);
        let tail_padding_bytes = record
            .size_align()
            .size()
            .checked_sub(fields_end_bytes)
            .expect("end of last field cannot exceed record size");
        (tail_padding_bytes > 0).then_some(tail_padding_bytes)
    } else {
        None
    };
    let unrepresented = unrepresented_subobjects(&record, head_padding_bytes, &field_definitions);
    // `Cell`s make the record `!Sync` but not `!Send`. They're only worth documenting when nothing
    // else already prevents `Sync` from being inferred. The resulting `impl !Sync` doesn't change
    // what rustc infers; it's emitted so that the reason shows up in the generated docs.
    let sync_unrepresented = unrepresented
        .clone()
        .or_else(|| interior_mutability(&record, head_padding, &field_definitions));

    api_snippets.cc_details.push(cc_struct_layout_assertion(db, &record)?);

    let fully_qualified_cc_name = cpp_tagless_type_name_for_record(&record, db)?.to_string();

    let mut items = vec![];
    let mut nested_items = vec![];
    let mut associated_consts = vec![];
    for child_item in child_items(&record, db) {
        let id = child_item.item.id();
        api_snippets.append(db.generate_item(child_item.item.clone())?);
        if child_item.is_nested {
            nested_items.push(id);
        } else if matches!(child_item.item, Item::Constant(_)) {
            associated_consts.push(id);
        } else {
            items.push(id);
        }
    }

    let mut indirect_functions = vec![];
    let mut operator_delete_impl = None;
    filter_out_ambiguous_member_functions(
        db,
        record.clone(),
        collect_unqualified_member_functions_from_all_bases(db, &record),
    )
    .iter()
    .filter_map(|unambiguous_base_class_member_function| -> Option<ApiSnippets> {
        let item = db.find_untyped_decl(unambiguous_base_class_member_function.id());
        let _scope = db.error_scope(item.id());
        let Item::Func(ir_func) = item else { panic!("Unexpected item type: {:?}", item) };
        match db.generate_function(ir_func.clone(), Some(record.clone())) {
            Ok(Some(generated_func)) => Some(generated_func.snippets.clone()),
            Ok(None) => None,
            Err(err) => {
                if error_report::is_fatal(&err) {
                    let unsupported_item = db.new_unsupported_item_with_cause(
                        ir_func.as_ref(),
                        /* path= */ None,
                        err,
                    );
                    let _ = generate_unsupported(db, unsupported_item.into());
                }
                None
            }
        }
    })
    .for_each(|mut func_snippets| {
        // After generating the functions pertaining to our record, we pull them out of the
        // generated_items list and add them to the indirect_functions list.
        assert_eq!(
            func_snippets.generated_items.len(),
            1,
            "Expected exactly one generated item per function"
        );
        for (_itemid, generated_item) in func_snippets.generated_items.drain() {
            let GeneratedItem::Func(generated_func) = generated_item else {
                unreachable!("generate_function only creates GeneratedItem::Func");
            };
            indirect_functions.push(generated_func);
        }
        api_snippets.append(func_snippets);
    });

    // Both the template definition and its instantiation should enable experimental
    // features.
    let mut crubit_features = ir.target_crubit_features(record.as_ref().owning_target());
    if let Some(defining_target) = db.defining_target(record.id()) {
        crubit_features |= ir.target_crubit_features(&defining_target);
    }
    let mut upcast_impls = vec![];
    let assume_lifetimes = crubit_features.contains(crubit_feature::CrubitFeature::AssumeLifetimes);
    // Computed before `record` is shadowed by its lifetime-transformed copy, so that it agrees
    // with `type_has_repr_align`, which sees the untransformed record.
    let has_repr_align = record_has_repr_align(db, &record);
    // A reserved name (`$solo`, ...) in the record's lifetime parameters or field types is ignored
    // as if absent; warn, and record it.
    let warning_comments: Vec<String> = if assume_lifetimes {
        let reserved_names =
            lifetime_defaults_transform::strip_reserved_from_record(&record).reserved_names;
        if !reserved_names.is_empty() {
            db.errors().add_category(error_report::Category::ReservedLifetimeName);
        }
        reserved_names
            .iter()
            .map(|name| lifetime_defaults_transform::reserved_lifetime_name_warning(name))
            .collect()
    } else {
        vec![]
    };
    let record = if assume_lifetimes {
        db.lifetime_defaults_transform_record(record.clone())?
    } else {
        record
    };
    let mut lifetime_params = vec![];
    let mut invariant_lifetime_params = vec![];
    if assume_lifetimes {
        lifetime_params =
            record.lifetime_inputs().iter().map(|id| make_rs_lifetime_ident(id)).collect();
        invariant_lifetime_params =
            lifetime_defaults_transform::invariant_record_lifetimes(&record)
                .iter()
                .map(|id| make_rs_lifetime_ident(id))
                .collect();
    }
    let type_param_tokens = if lifetime_params.is_empty() {
        quote! {}
    } else {
        quote! { < #( #lifetime_params ),* > }
    };
    let mut upcastable_bases = vec![];
    if crubit_features.contains(crubit_feature::CrubitFeature::OoCasting) {
        let implementation: UpcastImplementation =
            cc_struct_upcast_impl(db, &record, ir, &qualified_ident, &type_param_tokens)?;
        upcast_impls = implementation.upcast_impls;
        upcastable_bases = implementation.upcastable_bases;
        api_snippets.thunks.extend(implementation.thunks);
        api_snippets.cc_details.extend(implementation.thunk_impls);
    }
    if record.overloads_operator_delete()
        && !record.has_private_or_deleted_operator_delete()
        && record.destructor() != SpecialMemberFunc::Unavailable
    {
        let (delete, thunk, thunk_impl) = cc_struct_operator_delete_impl(db, &record)?;
        api_snippets.thunks.push(thunk);
        api_snippets.cc_details.push(thunk_impl);
        operator_delete_impl = Some(delete);
    }
    let stubbed_lifetime_params = if lifetime_params.is_empty() {
        quote! {}
    } else {
        let anonymous_lifetime = quote! { '_ };
        let stubs = lifetime_params.iter().map(|_| &anonymous_lifetime).collect::<Vec<_>>();
        quote! { < #( #stubs ),* > }
    };
    let display_impl = if record.detected_formatter() {
        let fmt_fn_name = record_thunk_ident(&record, "fmt");
        let thunk =
            Thunk::Fmt { fmt_fn_name: fmt_fn_name.clone(), param_type: qualified_ident.clone() };
        api_snippets.thunks.push(thunk);
        api_snippets.cc_details.push(ThunkImpl::Fmt {
            fmt_fn_name: fmt_fn_name.clone(),
            param_type: cpp_type_name_for_record(&record, db)?,
        });
        Some(DisplayImpl { type_name: quote! { #ident #stubbed_lifetime_params }, fmt_fn_name })
    } else {
        None
    };
    let hash_impl = if record.detected_hasher() == DetectedHasher::AbslHashValue
        && crubit_features.contains(crubit_feature::CrubitFeature::AbslHashValue)
    {
        let hash_fn_name = record_thunk_ident(&record, "hash");
        api_snippets.thunks.push(Thunk::Hash {
            hash_fn_name: hash_fn_name.clone(),
            param_type: qualified_ident.clone(),
        });
        api_snippets.cc_details.push(ThunkImpl::Hash {
            hash_fn_name: hash_fn_name.clone(),
            param_type: cpp_type_name_for_record(&record, db)?,
        });
        Some(quote! {
            impl ::core::hash::Hash for #ident #stubbed_lifetime_params {
                fn hash<H: ::core::hash::Hasher>(&self, state: &mut H) {
                    state.write_u64(unsafe { #crate_root_path::detail::#hash_fn_name(self) });
                }
            }
        })
    } else {
        None
    };
    let debug_impl = if record.impl_debug() &&
    // Keep the `impl Debug for raw_string_view` string_view.rs already defines.
    !record.is_raw_string_view()
    {
        let mut fields: Vec<database::code_snippet::DebugField> = vec![];
        let prints_fields = debug_impl_prints_fields(db, &record);
        if prints_fields {
            // Base class subobjects of packed records may be unaligned, so they are not printed.
            // This is fine because the impl of a derived class is never exhaustive anyway.
            let debug_bases: &[UpcastableBase] =
                if record.is_packed() { &[] } else { &upcastable_bases };
            for UpcastableBase {
                record: base_record,
                needs_virtual_upcast: should_virtual_upcast,
            } in debug_bases
            {
                if !base_record.impl_debug() {
                    continue;
                }
                let base_type = db.rs_type_kind(base_record.as_ref().into())?;
                let base_name = base_type.to_token_stream(db);
                fields.push(database::code_snippet::DebugField {
                    name: "".to_string(),
                    expr: if *should_virtual_upcast {
                        quote! {
                            // SAFETY: Calling `upcast` on self is safe, as self is a valid reference to `Derived`, and dereferenced to a
                            // `Derived` object.
                            // Dereferencing the returned pointer from `virtual_upcast` is safe, as it is a valid, properly aligned,
                            // and initialized pointer the `base` subobject with the same lifetime as `self`.
                            unsafe { &*::oops::VirtualUpcast::<*const #base_name>::virtual_upcast(self as *const _) }
                        }
                    } else {
                        quote! {
                            ::oops::Upcast::<&#base_name>::upcast(self)
                        }
                    },
                });
            }

            for field_def in &field_definitions {
                let FieldDefinition::Field {
                    ident,
                    field_type: FieldType::Type { .. },
                    is_debug_formattable: true,
                    ..
                } = field_def
                else {
                    continue;
                };
                let field_name_str = ident.to_string();
                let clean_field_name_str = field_name_str.trim_start_matches("r#");
                let expr = if record.is_packed() {
                    // Fields of packed records may be unaligned, so references to them are not
                    // allowed (E0793). Copy the field out instead. `debug_impl_prints_fields`
                    // ensures that every printed field is `Copy`.
                    quote! { &{ self.#ident } }
                } else {
                    quote! { &self.#ident }
                };
                fields.push(database::code_snippet::DebugField {
                    name: clean_field_name_str.to_string(),
                    expr,
                });
            }
        }

        let fields_exhaustive = field_definitions.iter().all(|field_def| {
            matches!(
                field_def,
                FieldDefinition::Field {
                    field_type: FieldType::Type { .. },
                    is_debug_formattable: true,
                    ..
                }
            )
        });

        Some(database::code_snippet::DebugImpl {
            type_name: record.cc_name().to_string(),
            ident: ident.clone(),
            stubbed_lifetime_params: stubbed_lifetime_params.clone(),
            fields,
            is_exhaustive: prints_fields && !record.is_derived_class() && fields_exhaustive,
        })
    } else {
        None
    };

    let no_unique_address_accessors =
        if crubit_features.contains(crubit_feature::CrubitFeature::Experimental) {
            cc_struct_no_unique_address_impl(db, &record)?
        } else {
            vec![]
        };
    let incomplete_definition = if crubit_features
        .contains(crubit_feature::CrubitFeature::ForwardDeclarations)
    {
        Some(quote! {
            forward_declare::unsafe_define!(forward_declare::symbol!(#fully_qualified_cc_name), #qualified_ident #stubbed_lifetime_params);
        })
    } else {
        None
    };

    let cxx_impl = if !ir
        .target_crubit_features(record.as_ref().owning_target())
        .contains(crubit_feature::CrubitFeature::ImplCxxExternType)
        || fully_qualified_cc_name.contains('<')
    {
        // cxx can't parse templated type names.
        // In particular, it can only parse ::-delimited idents.
        None
    } else {
        Some(database::code_snippet::CxxExternTypeImpl {
            id: intern!(db.interner(), "{fully_qualified_cc_name}"),
            kind: if record.is_unpin() {
                database::code_snippet::CxxKind::Trivial
            } else {
                database::code_snippet::CxxKind::Opaque
            },
        })
    };

    let trait_impls =
        if let RsTypeKind::Record { customize_methods: Some(customize_methods), .. } =
            &record_rs_type_kind
        {
            generate_customized_methods(
                db,
                &mut api_snippets,
                &record,
                &qualified_ident,
                customize_methods,
            )
            .into_iter()
            .collect()
        } else {
            vec![]
        };

    let owned_ptr_config =
        record.owned_ptr_config().as_ref().map(|cfg| database::code_snippet::OwnedPtrConfig {
            owned_type_name: make_rs_ident(cfg.owned_ptr_type()),
            drop_impl: make_rs_ident(cfg.drop_impl()),
        });
    let member_methods = api_snippets.member_functions.remove(&record.id()).unwrap_or_default();
    let free_functions = api_snippets.free_functions.remove(&record.id()).unwrap_or_default();

    let mut full_doc = record.doc_comment().map(|s| s.to_string()).unwrap_or_default();
    if !record.is_unpin() {
        if !full_doc.is_empty() {
            full_doc.push_str("\n\n");
        }
        full_doc.push_str(&format!(
            "Not Rust-movable: {}",
            record.not_rust_movable_reason().unwrap_or_default()
        ));
    } else {
        let libcxx_only = record.libcxx_only_fields();
        if !libcxx_only.is_empty() {
            if !full_doc.is_empty() {
                full_doc.push_str("\n\n");
            }
            let fields = libcxx_only
                .iter()
                .map(|s| format!("`{}`", s.as_ref()))
                .collect::<Vec<_>>()
                .join(", ");
            full_doc.push_str(&format!(
                "Rust-movable only when built against libc++ (via field {}).",
                fields
            ));
        }
    }
    let full_doc_opt = if full_doc.is_empty() { None } else { Some(full_doc.as_str()) };

    let record_tokens = database::code_snippet::Record {
        warning_comments,
        doc_comment_attr: generate_doc_comment(
            full_doc_opt,
            record_safety.as_deref(),
            record.as_ref().decl_loc(),
            db.is_golden_test(),
            db.kythe_annotations(),
        ),
        derive_attr: generate_derives(&record),
        recursively_pinned_attr,
        must_use_attr: record.nodiscard().map(|s| MustUseAttr(Rc::from(s))),
        deprecated_attr: record.deprecated().map(|s| DeprecatedAttr(Rc::from(s))),
        cfi_encoding_attr: CfiEncodingAttr(record.mangled_cc_name().into()),
        align: has_repr_align.then(|| record.size_align().alignment()),
        pack: record.pack(),
        // TODO(b/481405536): we should do this unconditionally.
        internally_mutable_unknown_fields: !record.should_derive_copy(),
        crubit_annotations: {
            let mut annotations = vec![CrubitAnnotateAttr(intern!(
                db.interner(),
                "CRUBIT_ANNOTATE: cpp_type={fully_qualified_cc_name}"
            ))];
            if record.is_thread_safe() {
                annotations.push(CrubitAnnotateAttr(intern!(
                    db.interner(),
                    "CRUBIT_ANNOTATE: cpp_thread_safe="
                )));
            }
            if record.move_constructor() != SpecialMemberFunc::Unavailable {
                annotations.push(CrubitAnnotateAttr(intern!(
                    db.interner(),
                    "CRUBIT_ANNOTATE: cpp_move_constructible="
                )));
            }
            annotations
        },
        struct_or_union: if record.is_union() {
            StructOrUnion::Union
        } else {
            StructOrUnion::Struct
        },
        ident,
        id: record.id(),
        head_padding,
        field_definitions,
        tail_padding,
        send: send_sync_impl(
            db,
            &record,
            "Send",
            record.trait_derives().send,
            unrepresented.as_deref(),
        ),
        sync: send_sync_impl(
            db,
            &record,
            "Sync",
            record.trait_derives().sync,
            sync_unrepresented.as_deref(),
        ),
        cxx_impl,
        incomplete_definition,
        upcast_impls,
        display_impl,
        hash_impl,
        debug_impl,
        no_unique_address_accessors,
        items,
        nested_items,
        associated_consts,
        indirect_functions,
        owned_ptr_config,
        member_methods,
        trait_impls,
        free_functions,
        delete: operator_delete_impl,
        lifetime_params,
        invariant_lifetime_params,
        is_thread_safe: record.is_thread_safe(),
        needs_explicit_unpin_impl,
        size: record.size_align().size(),
    };

    api_snippets.features |= Feature::negative_impls | Feature::cfi_encoding;
    let record_trait_assertions = {
        let mut assert_impls = FlagSet::empty();
        let mut assert_not_impls = FlagSet::empty();
        if should_derive_clone(&record) {
            assert_impls |= AssertableTrait::Clone;
        } else {
            // Can't `assert_not_impl_any!` here, because `Clone` may be
            // implemented rather than derived.
        }
        if record.should_derive_copy() {
            assert_impls |= AssertableTrait::Copy;
        } else {
            assert_not_impls |= AssertableTrait::Copy;
        }
        if db.record_should_implement_drop(&record) {
            assert_impls |= AssertableTrait::Drop;
        } else {
            assert_not_impls |= AssertableTrait::Drop;
        }
        // Assert `Send`/`Sync` when they are explicitly annotated (or special-cased for
        // `raw_string_view`), rather than inferred.
        if record.is_raw_string_view() {
            assert_impls |= AssertableTrait::Send | AssertableTrait::Sync;
        }
        for (polarity, assertable) in [
            (record.trait_derives().send, AssertableTrait::Send),
            (record.trait_derives().sync, AssertableTrait::Sync),
        ] {
            match polarity {
                TraitImplPolarity::Positive => assert_impls |= assertable,
                TraitImplPolarity::Negative => assert_not_impls |= assertable,
                TraitImplPolarity::None => {}
            }
        }
        Assertion::Impls {
            type_name: record_rs_type_kind.to_token_stream(db),
            all_of: assert_impls,
            none_of: assert_not_impls,
        }
    };

    api_snippets.assertions.push(rs_size_align_assertions(qualified_ident, &record.size_align()));
    api_snippets.assertions.push(record_trait_assertions);
    // For thread-safe types, the struct body is opaque (UnsafeCell), so the original
    // field names don't exist. Skip field offset assertions and field copy assertions.
    if !record.is_thread_safe() {
        api_snippets.assertions.push(field_offset_assertions);
        api_snippets.assertions.extend(fields_that_must_be_copy.into_iter().map(
            |formatted_field_type| Assertion::Impls {
                type_name: formatted_field_type,
                all_of: AssertableTrait::Copy.into(),
                none_of: FlagSet::empty(),
            },
        ));
    }

    api_snippets
        .generated_items
        .insert(record.id(), GeneratedItem::Record(Box::new(record_tokens)));
    Ok(api_snippets)
}

/// Returns an iterator over the child items of this record, including
/// whether each child item should be nested in a module.
pub fn child_items<'a>(
    record: &'a Record,
    db: &'a BindingsGenerator<'_>,
) -> impl Iterator<Item = ChildItem> + 'a {
    record.children().iter().map(move |item| {
        let is_nested = item.place_in_nested_module_if_nested_in_record()
            && db.has_bindings(item.clone()).is_ok();
        ChildItem { is_nested, item: item.clone() }
    })
}

/// A child item of a record.
pub struct ChildItem {
    /// Whether the child item should be nested in a module.
    pub is_nested: bool,
    /// The child item.
    pub item: Item,
}

pub fn rs_size_align_assertions(type_name: TokenStream, size_align: &ir::SizeAlign) -> Assertion {
    Assertion::SizeAlign { type_name, size: size_align.size(), alignment: size_align.alignment() }
}

pub fn generate_derives(record: &Record) -> DeriveAttr {
    // Thread-safe types wrap their fields in UnsafeCell<[MaybeUninit<u8>; N]>.
    // This opaque byte array doesn't support useful standard derives, and Clone/Copy
    // are explicitly prevented to support interior mutability anyway.
    if record.is_thread_safe() {
        return DeriveAttr(vec![]);
    }
    let mut derives = vec![];
    if should_derive_clone(record) {
        derives.push(quote! { Clone });
    }
    if record.should_derive_copy() {
        derives.push(quote! { Copy });
        derives.push(quote! { ::ctor::MoveAndAssignViaCopy });
    }
    if !record.is_packed() && record.trait_derives().debug == TraitImplPolarity::Positive {
        derives.push(quote! { Debug });
    }
    for custom_trait in &record.trait_derives().custom {
        // Breaks for paths right now...
        derives.push(make_rs_ident(custom_trait).to_token_stream());
    }
    DeriveAttr(derives)
}

fn cc_struct_layout_assertion(db: &BindingsGenerator, record: &Record) -> Result<ThunkImpl> {
    let namespace_qualifier = db.cc_namespace_qualifier(record).format_for_cc()?;
    let fields_and_expected_offsets: Vec<(TokenStream, usize)> = record
        .fields()
        .iter()
        .filter_map(|field| {
            if field.access() != AccessSpecifier::Public {
                return None;
            }

            // https://en.cppreference.com/w/cpp/types/offsetof points out that "if member is [...]
            // a bit-field [...] the behavior [of `offsetof` macro] is undefined.".  In such
            // scenario clang reports an error: cannot compute offset of bit-field 'field_name'.
            if field.is_bitfield() {
                return None;
            }

            // The IR contains the offset in bits, while `CRUBIT_OFFSET_OF` returns the
            // offset in bytes, so we need to convert.  We can assert that
            // `field.offset` is always at field boundaries, because the
            // bitfields have been filtered out earlier.
            assert_eq!(field.offset() % 8, 0);
            let expected_offset = field.offset() / 8;
            let field_ident =
                format_nonportable_cc_type_name(field.cpp_identifier().as_ref()?.as_str())
                    .expect("field has invalid type name");
            Some((field_ident, expected_offset))
        })
        .collect();

    // only use CRUBIT_SIZEOF for alignment > 1, so as to simplify the generated
    // code.
    let sizeof_impl = if record.size_align().alignment() > 1 {
        SizeofImpl::RoundUpToAlignment
    } else {
        SizeofImpl::Builtin
    };

    Ok(ThunkImpl::LayoutAssertion {
        tag_kind: if record.is_canonical_alias() { None } else { Some(record.record_type()) },
        namespace_qualifier,
        record_ident: Rc::from(record.cc_name().as_str()),
        sizeof_impl,
        size: record.size_align().size(),
        alignment: record.size_align().alignment(),
        fields_and_expected_offsets,
    })
}

/// Returns the accessor functions for no_unique_address member variables.
fn cc_struct_no_unique_address_impl(
    db: &BindingsGenerator,
    record: &Record,
) -> Result<Vec<NoUniqueAddressAccessor>> {
    let mut no_unique_address_accessors = vec![];
    for field in record.fields() {
        if field.access() != AccessSpecifier::Public || !field.is_no_unique_address() {
            continue;
        }
        // `[[no_unique_address]]` cannot be applied to a bitfield.
        // See e.g. https://en.cppreference.com/w/cpp/language/attributes/no_unique_address
        // Indeed, this is a compilation error in Clang.
        assert_eq!(field.offset() % 8, 0, "invalid subobject: [[no_unique_address]] on a bitfield");

        // Can't use `get_field_rs_type_kind_for_layout` here, because we want to dig
        // into no_unique_address fields, despite laying them out as opaque
        // blobs of bytes.
        let type_ident = db.rs_type_kind(field.type_().clone()).with_context(|| {
            format!(
                "Failed to format type for field `{}` on record `{}`",
                field.cpp_identifier().map_or_else(|| "<unnamed>".to_string(), |id| id.to_string()),
                db.debug_name(record.id())
            )
        })?;
        no_unique_address_accessors.push(NoUniqueAddressAccessor {
            doc_comment: if field.size() == 0 {
                // These fields are not generated at all, so they need to be documented here.
                generate_doc_comment(
                    field.doc_comment(),
                    None,
                    None,
                    db.is_golden_test(),
                    db.kythe_annotations(),
                )
            } else {
                // all other fields already have a doc-comment at the point they were defined.
                None
            },
            field: make_rs_ident(
                field
                    .rust_identifier()
                    .as_ref()
                    .expect("Unnamed fields can't be annotated with [[no_unique_address]]")
                    .as_str(),
            ),
            type_: type_ident.to_token_stream(db),
            byte_offset: field.offset() / 8,
        });
    }
    Ok(no_unique_address_accessors)
}

type UpcastImplResult = Result<UpcastImpl, String>;

struct UpcastableBase {
    pub record: FfiRc<Record>,
    pub needs_virtual_upcast: bool,
}

struct UpcastImplementation {
    upcast_impls: Vec<UpcastImplResult>,
    thunks: Vec<Thunk>,
    thunk_impls: Vec<ThunkImpl>,
    upcastable_bases: Vec<UpcastableBase>,
}

/// Returns the implementation of base class conversions, for converting a type
/// to its unambiguous public base classes.
fn cc_struct_upcast_impl(
    db: &BindingsGenerator,
    record: &FfiRc<Record>,
    ir: &IR,
    qualified_ident: &TokenStream,
    type_param_tokens: &TokenStream,
) -> Result<UpcastImplementation> {
    let mut thunks = vec![];
    let mut thunk_impls = vec![];
    let mut upcast_impls = vec![];
    let mut upcastable_bases = vec![];
    let derived_name = if type_param_tokens.is_empty() {
        db.rs_type_kind(record.as_ref().into())?.to_token_stream(db)
    } else {
        quote! { #qualified_ident #type_param_tokens }
    };
    for base in record.unambiguous_public_bases() {
        let Some(Item::Record(base_record)) = db.ir().get_decl(base.base_record_id()) else {
            continue;
        };
        let base_type = match upcast_base(db, record, base_record) {
            Ok(base_type) => base_type,
            Err(reason) => {
                upcast_impls.push(Err(reason));
                continue;
            }
        };
        let base_name = base_type.to_token_stream(db);
        let body = if let Some(offset) = base.offset() {
            upcastable_bases
                .push(UpcastableBase { record: base_record.clone(), needs_virtual_upcast: false });
            UpcastImplBody::PointerOffset {
                offset,
                impl_inherits_pinned: !base_record.is_unpin() && !record.is_unpin(),
            }
        } else {
            let cast_fn_name = make_rs_ident(&format!(
                "__crubit_dynamic_upcast__{derived}__to__{base}_{odr_suffix}",
                derived = record.mangled_cc_name(),
                base = base_record.mangled_cc_name(),
                odr_suffix = record.as_ref().owning_target().convert_to_cc_identifier(),
            ));
            let base_cc_name = cpp_type_name_for_record(base_record.as_ref(), db)?;
            let derived_cc_name = cpp_type_name_for_record(record.as_ref(), db)?;

            thunks.push(Thunk::Upcast {
                cast_fn_name: cast_fn_name.clone(),
                type_param_tokens: type_param_tokens.clone(),
                derived_name: derived_name.clone(),
                base_name: base_name.clone(),
            });
            thunk_impls.push(ThunkImpl::Upcast {
                base_cc_name: base_cc_name.clone(),
                cast_fn_name: cast_fn_name.clone(),
                derived_cc_name: derived_cc_name.clone(),
            });

            upcastable_bases
                .push(UpcastableBase { record: base_record.clone(), needs_virtual_upcast: true });
            UpcastImplBody::CastThunk {
                crate_root_path: ir.crate_root_path().map(make_rs_ident),
                cast_fn_name,
            }
        };

        upcast_impls.push(Ok(UpcastImpl {
            base_name: base_name.clone(),
            derived_name: derived_name.clone(),
            body,
        }));
    }

    Ok(UpcastImplementation { upcast_impls, thunks, thunk_impls, upcastable_bases })
}

/// Returns the name of a `kind` thunk (e.g. `"fmt"`) for `record`. The name includes the owning
/// target, so that the thunks of different targets don't collide (ODR).
fn record_thunk_ident(record: &Record, kind: &str) -> Ident {
    make_rs_ident(&format!(
        "__crubit_{kind}__{}_{}",
        record.mangled_cc_name(),
        record.owning_target().convert_to_cc_identifier(),
    ))
}

fn cc_struct_operator_delete_impl(
    db: &BindingsGenerator,
    record: &FfiRc<Record>,
) -> Result<(DeleteImpl, Thunk, ThunkImpl)> {
    let ir = db.ir();
    let crate_root_path = ir.crate_root_path_tokens();
    let record_type = db.rs_type_kind(record.as_ref().into())?.to_token_stream(db);

    let thunk_ident = record_thunk_ident(record, "operator_delete");

    let thunk = Thunk::Function {
        mangled_name: None,
        thunk_ident: thunk_ident.clone(),
        generic_params: quote! {},
        param_idents: vec![make_rs_ident("ptr")],
        param_types: vec![quote! { *mut #record_type }],
        return_type_fragment: None,
    };

    let cc_record_name = cpp_type_name_for_record(record.as_ref(), db)?;
    let thunk_impl = ThunkImpl::Function {
        return_type_name: db.tokens().void.clone(),
        thunk_ident: thunk_ident.clone(),
        param_types: vec![quote! { #cc_record_name* }],
        param_idents: vec![make_rs_ident("ptr")],
        conversion_stmts: quote! {},
        return_stmt: quote! { delete ptr },
        needs_slot_header: false,
        is_always_inline: false,
    };

    let operator_delete = DeleteImpl { record_type, thunk_ident, crate_root_path };

    Ok((operator_delete, thunk, thunk_impl))
}
